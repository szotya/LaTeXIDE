//! Self-contained maintained Session fixtures. Optional external input is all-or-refuse.
use std::{fs::{self,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf}};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt,DirBuilderExt};
use serde_json::json;
unsafe extern "C"{fn getppid()->i32;fn geteuid()->u32;}
pub(crate) fn own_uid()->u32{unsafe{geteuid()}}
pub(crate) const OPTIONAL_BUILD_NONCE:Option<&str>=option_env!("LATEXIDE_SESSION_BUILD_NONCE");
pub(crate) struct Fixture{pub root:PathBuf,pub nonce:String,pub mode:&'static str}
fn invalid(message:&str)->io::Error{io::Error::new(io::ErrorKind::InvalidInput,message)}
fn private_dir(path:&Path,create:bool)->io::Result<()>{if create{match fs::DirBuilder::new().mode(0o700).create(path){Ok(())=>(),Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>(),Err(e)=>return Err(e)}}let m=fs::symlink_metadata(path)?;if !m.is_dir()||m.file_type().is_symlink()||m.uid()!=unsafe{geteuid()}||m.mode()&0o777!=0o700{return Err(invalid("unsafe own fixture directory"));}Ok(())}
fn new_file(path:&Path,bytes:&[u8])->io::Result<()>{let mut f=OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;f.write_all(bytes)?;f.sync_all()}
fn validate(root:&Path,nonce:&str)->io::Result<()>{private_dir(root,false)?;if !root.is_absolute()||root.canonicalize()?!=root||nonce.len()!=64||!nonce.bytes().all(|b|b.is_ascii_hexdigit()){return Err(invalid("invalid fixture root/nonce"));}let path=root.join("NONCE");let named=fs::symlink_metadata(&path)?;if !named.is_file()||named.file_type().is_symlink()||named.nlink()!=1||named.uid()!=unsafe{geteuid()}||named.mode()&0o777!=0o600{return Err(invalid("unsafe nonce file"));}let mut f=OpenOptions::new().read(true).custom_flags(0x100).open(path)?;let held=f.metadata()?;if(named.dev(),named.ino(),named.uid())!=(held.dev(),held.ino(),held.uid()){return Err(invalid("nonce identity changed"));}let mut actual=String::new();f.read_to_string(&mut actual)?;if actual!=nonce{return Err(invalid("nonce mismatch"));}private_dir(&root.join("project"),false)?;if !fs::symlink_metadata(root.join("project/main.tex"))?.is_file(){return Err(invalid("missing project fixture"));}Ok(())}
fn external_parts(root:Option<PathBuf>,nonce:Option<String>,parent:Option<String>,uid:Option<String>)->io::Result<Option<(PathBuf,String)>>{if root.is_none()&&nonce.is_none()&&parent.is_none()&&uid.is_none(){return Ok(None)}let root=root.ok_or_else(||invalid("external root missing"))?;let nonce=nonce.ok_or_else(||invalid("external nonce missing"))?;if parent.ok_or_else(||invalid("external parent missing"))?!=unsafe{getppid()}.to_string()||uid.ok_or_else(||invalid("external uid missing"))?!=unsafe{geteuid()}.to_string(){return Err(invalid("external parent/uid mismatch"));}validate(&root,&nonce)?;Ok(Some((root,nonce)))}
pub(crate) fn optional_compile_binding(name:&str)->io::Result<()>{if let Some(expected)=std::env::var_os(name){if OPTIONAL_BUILD_NONCE!=expected.to_str(){return Err(invalid("requested external compile binding unavailable/mismatch"));}}Ok(())}
impl Fixture{
 pub(crate) fn enter(label:&str,prefix:&str)->io::Result<Self>{
  let root=std::env::var_os(format!("{prefix}_ROOT")).map(PathBuf::from);let read=|suffix:&str|std::env::var(format!("{prefix}_{suffix}")).map(Some).or_else(|e|match e{std::env::VarError::NotPresent=>Ok(None),_=>Err(invalid("non-UTF8 external fixture field"))});
  let external=external_parts(root,read("NONCE")?,read("PARENT")?,read("UID")?)?;
  let(root,nonce,mode)=if let Some((root,nonce))=external{(root,nonce,"external_validated")}else{
   let exe=std::env::current_exe()?.canonicalize()?;let parent=exe.parent().ok_or_else(||invalid("image has no directory"))?;let base=parent.join(".latexide-session-fixtures");private_dir(&base,true)?;let mut random=[0u8;32];getrandom::fill(&mut random).map_err(|e|io::Error::other(e.to_string()))?;let nonce:String=random.iter().map(|b|format!("{b:02x}")).collect();let root=base.join(format!("{}-{label}-{nonce}",std::process::id()));fs::DirBuilder::new().mode(0o700).create(&root)?;fs::DirBuilder::new().mode(0o700).create(root.join("project"))?;new_file(&root.join("NONCE"),nonce.as_bytes())?;new_file(&root.join("project/main.tex"),b"\xef\xbb\xbfMaintained Session own fixture \xf0\x9f\x98\x80\r\n")?;validate(&root,&nonce)?;(root,nonce,"default_owned")
  };
  let meta=json!({"label":label,"root":root,"nonce":nonce,"pid":std::process::id(),"parent":unsafe{getppid()},"uid":unsafe{geteuid()},"mode":mode,"recipe":"session_fixture_v1","optional_build_nonce":OPTIONAL_BUILD_NONCE,"token_logged":false});new_file(&root.join("FIXTURE.json"),&serde_json::to_vec_pretty(&meta).map_err(io::Error::other)?)?;
  let own=Self{root,nonce,mode};if label=="G06"{own.missing_inputs_refused()?;}println!("LATEXIDE_SESSION_FIXTURE\t{meta}");Ok(own)
 }
 fn missing_inputs_refused(&self)->io::Result<()>{
  let uid=unsafe{geteuid()}.to_string();let parent=unsafe{getppid()}.to_string();if external_parts(Some(self.root.clone()),None,Some(parent),Some(uid)).is_ok(){return Err(invalid("partial external input accepted"));}
  let original=self.root.join("NONCE");let moved=self.root.join("NONCE.owned-refusal");let before=fs::symlink_metadata(&original)?;fs::rename(&original,&moved)?;let refused=validate(&self.root,&self.nonce).is_err();fs::rename(&moved,&original)?;let after=fs::symlink_metadata(&original)?;if !refused||(before.dev(),before.ino())!=(after.dev(),after.ino())||validate(&self.root.join("missing-own-fixture"),&self.nonce).is_ok(){return Err(invalid("missing fixture/nonce did not refuse"));}validate(&self.root,&self.nonce)?;new_file(&self.root.join("FAULT-REFUSALS.json"),b"{\"missing_nonce_file\":true,\"partial_external_fields\":true,\"missing_fixture\":true,\"nonce_identity_restored\":true}\n")
 }
}
