//! Operation-owned observations of the project-local build input domain.
//! This deliberately includes unused project files: staleness may be conservative.
//! It is neither a TeX dependency parser nor a sandbox/atomic filesystem snapshot.
//! Compiler output/cache and IDE/VCS private storage are not source inputs. A main
//! file in those domains refuses admission. All other names, including hidden and
//! binary files, are bound before start; no missing/symlink/quota fallback.
use super::CompilerSettings;
use latexide_core::{CoreError, Result, Workspace, services::vfs::raw_content_fingerprint};
use std::{cell::Cell, collections::BTreeMap, fs::{self, File, Metadata, OpenOptions},
    io::Read, path::{Path, PathBuf}, time::SystemTime};

const MAX_ENTRIES: usize = 10_000;
const MAX_DEPTH: usize = 64;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;

fn refusal() -> CoreError {
    CoreError::new("build_inputs_unavailable", "A fordítás bemenetei nem köthetők biztonságosan a projekthez.")
}
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    size: u64,
    modified: SystemTime,
    #[cfg(unix)] identity: (u64, u64, u32, u32, i64, i64),
    #[cfg(windows)] identity: (u32, u64, u64),
}
impl Stamp {
    fn of(m: &Metadata) -> Result<Self> {
        #[cfg(unix)] use std::os::unix::fs::MetadataExt;
        #[cfg(windows)] use std::os::windows::fs::MetadataExt;
        Ok(Self { size:m.len(), modified:m.modified()?,
            #[cfg(unix)] identity:(m.dev(),m.ino(),m.mode(),m.uid(),m.ctime(),m.ctime_nsec()),
            #[cfg(windows)] identity:(m.file_attributes(),m.creation_time(),m.last_write_time()),
        })
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Input {
    stamp:Stamp, sha256:String,
    #[cfg(windows)] identity:WindowsIdentity,
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    // Directory identity only: ignored output creation must not invalidate sources.
    directories:BTreeMap<PathBuf, String>,
    files:BTreeMap<PathBuf, Input>,
}
// These are stable Windows ABI calls, deliberately scoped to an own opened
// file/directory handle. A failed identity/change query refuses observation.
#[cfg(windows)]
#[derive(Debug,PartialEq,Eq)]
struct WindowsIdentity {volume:u32,index:u64,created:u64,change:i64,attributes:u32}
#[cfg(windows)]
fn windows_identity(file:&File)->Result<WindowsIdentity> {
    use std::{ffi::c_void,os::windows::io::AsRawHandle};
    #[repr(C)]
    #[derive(Default)]
    struct Information {
        attributes:u32,created:[u32;2],accessed:[u32;2],written:[u32;2],
        volume:u32,size_high:u32,size_low:u32,links:u32,index_high:u32,index_low:u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Basic {times:[i64;4],attributes:u32}
    #[link(name="kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(handle:*mut c_void,information:*mut Information)->i32;
        fn GetFileInformationByHandleEx(handle:*mut c_void,class:i32,information:*mut c_void,size:u32)->i32;
    }
    let mut information=Information::default();let mut basic=Basic::default();
    // Both output structs have their documented repr(C) layout and remain live
    // throughout the synchronous calls; file owns the non-null handle.
    if unsafe {GetFileInformationByHandle(file.as_raw_handle(),&mut information)}==0
        || unsafe {GetFileInformationByHandleEx(file.as_raw_handle(),0,(&mut basic as *mut Basic).cast(),std::mem::size_of::<Basic>() as u32)}==0
    {return Err(std::io::Error::last_os_error().into());}
    Ok(WindowsIdentity {volume:information.volume,index:(u64::from(information.index_high)<<32)|u64::from(information.index_low),
        created:(u64::from(information.created[1])<<32)|u64::from(information.created[0]),change:basic.times[3],attributes:information.attributes})
}
fn path_metadata(path:&Path)->Result<Metadata> {
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        return Ok(OpenOptions::new().read(true).custom_flags(0x02200000).open(path)?.metadata()?);
    }
    #[cfg(not(windows))] { Ok(fs::symlink_metadata(path)?) }
}
fn directory_identity(m:&Metadata,path:&Path)->Result<String> {
    if !m.is_dir() || m.file_type().is_symlink() { return Err(refusal()); }
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        let _=path;
        Ok(format!("{}:{}:{}:{}",m.dev(),m.ino(),m.uid(),m.mode()))
    }
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        use std::os::windows::fs::OpenOptionsExt;
        let file=OpenOptions::new().read(true).custom_flags(0x02200000).open(path)?;
        let identity=windows_identity(&file)?;
        Ok(format!("{}:{}:{}:{}",identity.volume,identity.index,identity.created,identity.attributes))
    }
    #[cfg(not(any(unix,windows)))] { let _=m; Err(refusal()) }
}
fn read_input(path:&Path, metadata:&Metadata, total:&mut u64)->Result<Input> {
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len()>MAX_FILE_BYTES {
        return Err(refusal());
    }
    *total=total.checked_add(metadata.len()).filter(|n|*n<=MAX_TOTAL_BYTES).ok_or_else(refusal)?;
    let before=Stamp::of(metadata)?;
    let mut options=OpenOptions::new();options.read(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os="macos")] options.custom_flags(0x100 | 0x4); // O_NOFOLLOW | O_NONBLOCK
        #[cfg(not(target_os="macos"))] options.custom_flags(0x20000 | 0x800);
    }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let mut file:File=options.open(path)?;
    let opened=file.metadata()?;
    #[cfg(windows)] let identity=windows_identity(&file)?;
    if !opened.is_file() || before!=Stamp::of(&opened)? { return Err(refusal()); }
    let mut bytes=Vec::new();(&mut file).take(metadata.len()+1).read_to_end(&mut bytes)?;
    if bytes.len() as u64!=metadata.len() || before!=Stamp::of(&file.metadata()?)?
        || before!=Stamp::of(&path_metadata(path)?)? || path.canonicalize()?!=path
    { return Err(refusal()); }
    #[cfg(windows)] {
        // Stable APIs on the actual held handles; no nightly MetadataExt identity
        // methods and no missing-ID fallback. Reopening also detects replacement.
        if identity!=windows_identity(&file)? || identity!=windows_identity(&options.open(path)?)? {
            return Err(refusal());
        }
    }
    Ok(Input{stamp:before,sha256:raw_content_fingerprint(&bytes),
        #[cfg(windows)] identity,
    })
}
fn observe(root:&Path,excluded:&[PathBuf])->Result<Snapshot> {
    let mut result=Snapshot{directories:BTreeMap::new(),files:BTreeMap::new()};
    let mut pending=vec![(root.to_owned(),0usize)];let mut entries=0;let mut total=0;
    while let Some((directory,depth))=pending.pop() {
        if depth>MAX_DEPTH || directory.canonicalize()?!=directory { return Err(refusal()); }
        let before=directory_identity(&path_metadata(&directory)?,&directory)?;
        for entry in fs::read_dir(&directory)? {
            let entry=entry?; entries+=1;
            if entries>MAX_ENTRIES { return Err(refusal()); }
            let path=entry.path();
            if excluded.iter().any(|p|path.starts_with(p)) { continue; }
            let metadata=path_metadata(&path)?;
            if metadata.file_type().is_symlink() { return Err(refusal()); }
            if metadata.is_dir() { pending.push((path,depth+1)); }
            else { result.files.insert(path.clone(),read_input(&path,&metadata,&mut total)?); }
        }
        if directory_identity(&path_metadata(&directory)?,&directory)?!=before { return Err(refusal()); }
        result.directories.insert(directory,before);
    }
    Ok(result)
}
pub(super) struct BuildInputs {
    root:PathBuf, owner:String, excluded:Vec<PathBuf>, admitted:Snapshot,
    revisions:BTreeMap<String,u64>, stale:Cell<bool>,
}
impl BuildInputs {
    pub(super) fn capture(workspace:&Workspace,compiler:&CompilerSettings,main:&str)->Result<Self> {
        let root=workspace.root().canonicalize()?;
        let mut excluded=vec![root.join(".git"),root.join(".latexide")];
        for directory in [&compiler.output,&compiler.cache] {
            fs::create_dir_all(directory)?;
            let path=directory.canonicalize()?;
            if root.starts_with(&path) { return Err(refusal()); }
            excluded.push(path);
        }
        let main_path=root.join(main).canonicalize()?;
        if !main_path.starts_with(&root) || excluded.iter().any(|p|main_path.starts_with(p)) { return Err(refusal()); }
        let admitted=observe(&root,&excluded)?;
        if !admitted.files.contains_key(&main_path) { return Err(refusal()); }
        Ok(Self {root,owner:workspace.capture_owner_identity(),excluded,admitted,
            revisions:workspace.document_infos().into_iter().map(|d|(d.id,d.revision)).collect(),stale:Cell::new(false)})
    }
    pub(super) fn stale(&self,workspace:&Workspace)->bool {
        // A newly opened untouched document starts at revision1; read-only tab
        // changes are harmless. Edit/Undo ABA still advances its real revision.
        let changed= self.stale.get() || workspace.root()!=self.root
            || workspace.capture_owner_identity()!=self.owner
            || workspace.document_infos().iter().any(|d| d.dirty
                || self.revisions.get(&d.id).map_or(d.revision!=1,|r|*r!=d.revision))
            || observe(&self.root,&self.excluded).map_or(true,|current|current!=self.admitted);
        self.stale.set(changed);changed
    }
}

#[cfg(test)]
#[path = "runtime_build_inputs_tests.rs"]
mod tests;
