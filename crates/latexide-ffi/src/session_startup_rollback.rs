//! Owned-file startup rollback. Windows declarations are bound to pinned windows-sys0.61.2.
use std::{fs::{self,File,OpenOptions},io,path::{Path,PathBuf},ops::{Deref,DerefMut}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Identity{
 #[cfg(unix)] dev:u64,
 #[cfg(unix)] ino:u64,
 #[cfg(unix)] uid:u32,
 #[cfg(windows)] windows:windows::WinIdentity,
}
impl Identity{
 fn capture(file:&File)->io::Result<Self>{
  #[cfg(unix)]{
   use std::os::unix::fs::MetadataExt;
   let m=file.metadata()?;
   if !m.is_file(){return Err(io::Error::new(io::ErrorKind::InvalidData,"Startup descriptor is not a regular file"));}
   Ok(Self{dev:m.dev(),ino:m.ino(),uid:m.uid()})
  }
  #[cfg(windows)]{Ok(Self{windows:windows::capture(file)?})}
  #[cfg(not(any(unix,windows)))]{let _=file;Err(io::Error::new(io::ErrorKind::Unsupported,"Startup descriptor identity backend unavailable"))}
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Outcome{Removed,Missing,IdentityChanged}
impl Outcome{pub(super) fn label(self)->&'static str{match self{Self::Removed=>"removed",Self::Missing=>"missing",Self::IdentityChanged=>"identity_changed"}}}
pub(super) struct OwnCreatedDescriptor{path:PathBuf,file:File,identity:Option<Identity>,armed:bool}
impl OwnCreatedDescriptor{
 pub(super) fn create_new(path:&Path)->io::Result<Self>{
  if !cfg!(any(unix,windows)){return Err(io::Error::new(io::ErrorKind::Unsupported,"Startup descriptor identity backend unavailable"));}
  let mut options=OpenOptions::new();options.write(true).create_new(true);
  #[cfg(unix)]{use std::os::unix::fs::OpenOptionsExt;options.mode(0o600);}
  #[cfg(windows)]windows::configure_create(&mut options);
  let file=options.open(path)?;
  // Arm before the first fallible identity query. The fresh handle has not escaped.
  let mut owned=Self{path:path.to_owned(),file,identity:None,armed:true};
  #[cfg(all(test,target_os="macos"))]
  super::session_startup_tests::identity_checkpoint(path,&owned.file)?;
  owned.identity=Some(Identity::capture(&owned.file)?);
  Ok(owned)
 }
 pub(super) fn disarm(&mut self){self.armed=false;}
 fn rollback(&self)->io::Result<Outcome>{
  #[cfg(windows)]
  if self.identity.is_none(){
   // Identity admission failed before this create_new handle could escape.
   // Delete only that handle's object, never an unverified pathname.
   windows::require_disk(&self.file)?;
   windows::mark_delete(&self.file)?;
   return Ok(Outcome::Removed);
  }
  let held=Identity::capture(&self.file)?;
  if self.identity.is_some_and(|original|original!=held){return Err(io::Error::new(io::ErrorKind::InvalidData,"Startup descriptor owned handle identity changed"));}
  #[cfg(unix)]{
   use std::os::unix::fs::MetadataExt;
   let metadata=match fs::symlink_metadata(&self.path){Ok(m)=>m,Err(e)if e.kind()==io::ErrorKind::NotFound=>return Ok(Outcome::Missing),Err(e)=>return Err(e)};
   if metadata.file_type().is_symlink()||!metadata.is_file(){return Ok(Outcome::IdentityChanged);}
   let current=Identity{dev:metadata.dev(),ino:metadata.ino(),uid:metadata.uid()};
   if current!=held{return Ok(Outcome::IdentityChanged);}
  }
  #[cfg(windows)]{
   let current=match windows::path_identity(&self.path){
    Ok(id)=>id,
    Err(e)if e.kind()==io::ErrorKind::NotFound=>return Ok(Outcome::Missing),
    Err(e)if e.kind()==io::ErrorKind::InvalidData=>return Ok(Outcome::IdentityChanged),
    Err(e)=>return Err(e),
   };
   if current!=held.windows{return Ok(Outcome::IdentityChanged);}
  }
  #[cfg(all(test,target_os="macos"))]
  super::session_startup_tests::cleanup_checkpoint(&self.path)?;
  #[cfg(unix)]fs::remove_file(&self.path)?;
  #[cfg(windows)]windows::mark_delete(&self.file)?;
  #[cfg(not(any(unix,windows)))]return Err(io::Error::new(io::ErrorKind::Unsupported,"Startup descriptor identity backend unavailable"));
  Ok(Outcome::Removed)
 }
}
impl Deref for OwnCreatedDescriptor{type Target=File;fn deref(&self)->&File{&self.file}}
impl DerefMut for OwnCreatedDescriptor{fn deref_mut(&mut self)->&mut File{&mut self.file}}
impl Drop for OwnCreatedDescriptor{
 fn drop(&mut self){
  if self.armed{
   #[cfg(all(test,target_os="macos"))]
    super::stopjoin_observer::cleanup_begin(&self.path,&self.file);
    let result=self.rollback();
    #[cfg(all(test,target_os="macos"))]
    super::stopjoin_observer::cleanup_finished(&self.path,&result);
   #[cfg(all(test,target_os="macos"))]
   super::session_startup_tests::cleanup_result(&self.path,&result);
   // Preserve the original identity/write/sync/spawn failure.
   let _=result;
  }
 }
}
#[cfg(any(windows,all(test,target_os="macos")))]
mod windows{
 use std::io;
 #[derive(Clone,Copy,Debug,PartialEq,Eq)]
 pub(super) struct WinIdentity{pub volume:u64,pub file_id:[u8;16]}
 // repr(C), field order/types and constants from pinned windows-sys bindings.
 #[repr(C)]#[derive(Clone,Copy)]
 pub(super) struct FileId128{pub identifier:[u8;16]}
 #[repr(C)]#[derive(Clone,Copy)]
 pub(super) struct FileIdInfo{pub volume_serial:u64,pub file_id:FileId128}
 #[repr(C)]#[derive(Clone,Copy)]
 pub(super) struct AttributeTagInfo{pub attributes:u32,pub reparse_tag:u32}
 #[repr(C)]#[derive(Clone,Copy)]
 pub(super) struct DispositionInfo{pub delete_file:bool}
 pub(super) const TYPE_DISK:u32=1;
 pub(super) const DIRECTORY:u32=16;
 pub(super) const DEVICE:u32=64;
 pub(super) const REPARSE:u32=1024;
 pub(super) fn validate(kind:u32,attrs:u32,id:FileIdInfo)->io::Result<WinIdentity>{
  if kind!=TYPE_DISK||attrs&(DIRECTORY|DEVICE|REPARSE)!=0{return Err(io::Error::new(io::ErrorKind::InvalidData,"Startup descriptor is not a regular non-reparse disk file"));}
  Ok(WinIdentity{volume:id.volume_serial,file_id:id.file_id.identifier})
 }
 #[cfg(windows)]use std::{fs::{File,OpenOptions},path::Path,os::windows::{fs::OpenOptionsExt,io::AsRawHandle},ffi::c_void};
 #[cfg(windows)]
 #[link(name="kernel32.dll",kind="raw-dylib",modifiers="+verbatim")]
 unsafe extern "system"{
  fn GetFileInformationByHandleEx(file:*mut c_void,class:i32,buffer:*mut c_void,bytes:u32)->i32;
  fn SetFileInformationByHandle(file:*mut c_void,class:i32,buffer:*const c_void,bytes:u32)->i32;
  fn GetFileType(file:*mut c_void)->u32;
 }
 #[cfg(windows)]const OPEN_REPARSE_POINT:u32=2097152;
 #[cfg(windows)]const GENERIC_WRITE:u32=1073741824;
 #[cfg(windows)]const DELETE:u32=65536;
 #[cfg(windows)]const READ_ATTRIBUTES:u32=128;
 #[cfg(windows)]const SHARE_ALL:u32=1|2|4;
 #[cfg(windows)]
 pub(super) fn configure_create(options:&mut OpenOptions){
  options.access_mode(GENERIC_WRITE|DELETE|READ_ATTRIBUTES).share_mode(SHARE_ALL).custom_flags(OPEN_REPARSE_POINT);
 }
 #[cfg(windows)]
 pub(super) fn require_disk(file:&File)->io::Result<()>{
  if unsafe{GetFileType(file.as_raw_handle())}!=TYPE_DISK{return Err(io::Error::new(io::ErrorKind::InvalidData,"Startup descriptor is not a disk handle"));}Ok(())
 }
 #[cfg(windows)]
 pub(super) fn capture(file:&File)->io::Result<WinIdentity>{
  require_disk(file)?;
  let mut tag=AttributeTagInfo{attributes:0,reparse_tag:0};
  if unsafe{GetFileInformationByHandleEx(file.as_raw_handle(),9,&mut tag as *mut _ as *mut c_void,std::mem::size_of_val(&tag)as u32)}==0{return Err(io::Error::last_os_error());}
  let mut id=FileIdInfo{volume_serial:0,file_id:FileId128{identifier:[0;16]}};
  if unsafe{GetFileInformationByHandleEx(file.as_raw_handle(),18,&mut id as *mut _ as *mut c_void,std::mem::size_of_val(&id)as u32)}==0{return Err(io::Error::last_os_error());}
  validate(TYPE_DISK,tag.attributes,id)
 }
 #[cfg(windows)]
 pub(super) fn path_identity(path:&Path)->io::Result<WinIdentity>{
  let file=OpenOptions::new().read(true).access_mode(READ_ATTRIBUTES).share_mode(SHARE_ALL).custom_flags(OPEN_REPARSE_POINT).open(path)?;
  capture(&file)
 }
 #[cfg(windows)]
 pub(super) fn mark_delete(file:&File)->io::Result<()>{
  let disposition=DispositionInfo{delete_file:true};
  if unsafe{SetFileInformationByHandle(file.as_raw_handle(),4,&disposition as *const _ as *const c_void,std::mem::size_of_val(&disposition)as u32)}==0{return Err(io::Error::last_os_error());}
  Ok(())
 }
}
#[cfg(all(test,target_os="macos"))]
pub(super) fn windows_host_model_contract(){
 use std::mem::{size_of,align_of,offset_of};
 assert_eq!((size_of::<windows::FileId128>(),align_of::<windows::FileId128>()),(16,1));
 assert_eq!((size_of::<windows::FileIdInfo>(),align_of::<windows::FileIdInfo>()),(24,8));
 assert_eq!(offset_of!(windows::FileIdInfo,file_id),8);
 assert_eq!((size_of::<windows::AttributeTagInfo>(),align_of::<windows::AttributeTagInfo>()),(8,4));
 assert_eq!((size_of::<windows::DispositionInfo>(),align_of::<windows::DispositionInfo>()),(1,1));
 let id=windows::FileIdInfo{volume_serial:7,file_id:windows::FileId128{identifier:[3;16]}};
 let same=windows::validate(1,0,id).unwrap();assert_eq!(same,windows::WinIdentity{volume:7,file_id:[3;16]});
 assert_ne!(same,windows::validate(1,0,windows::FileIdInfo{volume_serial:8,..id}).unwrap());
 assert_ne!(same,windows::validate(1,0,windows::FileIdInfo{file_id:windows::FileId128{identifier:[4;16]},..id}).unwrap());
 for attrs in [windows::DIRECTORY,windows::DEVICE,windows::REPARSE]{assert!(windows::validate(1,attrs,id).is_err());}
 assert!(windows::validate(3,0,id).is_err());
}
