//! Actual normal Session lifetime controls; private cfg(test), no alternate Runtime.
use super::{Session,Runtime};
use super::startup_rollback::OwnCreatedDescriptor;
use latexide_core::Workspace;
use latexide_protocol::SessionDescriptor;
use serde_json::{json,Value};
use std::{fs::{self,OpenOptions,Metadata},io::Write,path::{Path,PathBuf},sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}},thread};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt,FileTypeExt,symlink};
unsafe extern "C" {fn getppid()->i32;fn geteuid()->u32;}
const COMPILE_NONCE:Option<&str>=crate::session_test_support::OPTIONAL_BUILD_NONCE;
fn id(m:&Metadata)->(u64,u64,u32){(m.dev(),m.ino(),m.uid())}
fn absent(p:&Path)->bool{match fs::symlink_metadata(p){Err(e)if e.kind()==std::io::ErrorKind::NotFound=>true,Err(e)=>panic!("unknown own metadata failure: {e}"),Ok(_)=>false}}
struct Case{root:PathBuf,nonce:String,label:&'static str,owned:Vec<Value>,before:Vec<u8>,fixture_mode:&'static str}
impl Case{
 fn enter(label:&'static str)->Self{let f=crate::session_test_support::Fixture::enter(label,"P03_START").unwrap();crate::session_test_support::optional_compile_binding("P03_LIFE_EXPECT_COMPILE").unwrap();let before=fs::read(f.root.join("project/main.tex")).unwrap();Self{root:f.root,nonce:f.nonce,label,owned:vec![],before,fixture_mode:f.mode}}
 fn track(&mut self,path:&Path,kind:&str){
  let m=fs::symlink_metadata(path).unwrap();assert_eq!(m.uid(),unsafe{geteuid()});
  self.owned.push(json!({"path":path,"kind":kind,"identity":id(&m),"mode":m.mode()&0o777,"linktext":if m.file_type().is_symlink(){Some(fs::read_link(path).unwrap())}else{None}}));
  fs::write(self.root.join("OWNED.json"),serde_json::to_vec_pretty(&json!({"pid":std::process::id(),"parent":unsafe{getppid()},"nonce":self.nonce,"uid":unsafe{geteuid()},"entries":self.owned,"token_logged":false})).unwrap()).unwrap();
 }
 fn start(&mut self)->(Session,PathBuf,(u64,u64,u32)){
  let state=Arc::new(Mutex::new(Runtime::new(Workspace::open(self.root.join("project")).unwrap())));let session=Session::start(state).unwrap();let path=session.descriptor_path.clone();
  let parent=PathBuf::from(format!("/private/tmp/latexide-{}",unsafe{geteuid()}));assert_eq!(path.parent().unwrap(),parent);let pm=fs::symlink_metadata(&parent).unwrap();assert!(pm.is_dir()&&!pm.file_type().is_symlink()&&pm.uid()==unsafe{geteuid()}&&pm.mode()&0o077==0);
  let held=session.owned_descriptor.metadata().unwrap();let named=fs::symlink_metadata(&path).unwrap();assert!(named.is_file()&&!named.file_type().is_symlink()&&named.nlink()==1&&named.mode()&0o777==0o600);assert_eq!(id(&held),id(&named));self.track(&path,"regular");
  let sock=path.with_extension("sock");let sm=fs::symlink_metadata(&sock).unwrap();assert!(sm.file_type().is_socket()&&sm.uid()==unsafe{geteuid()}&&sm.mode()&0o077==0);self.track(&sock,"socket");
  let descriptor:SessionDescriptor=serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();assert_eq!(descriptor.version,1);assert_eq!(descriptor.token.len(),64);assert_eq!(descriptor.project_root,self.root.join("project").to_string_lossy());drop(descriptor);
  (session,path,id(&held))
 }
 fn remove_known(&self,path:&Path,identity:(u64,u64,u32),link:bool){let m=fs::symlink_metadata(path).unwrap();assert_eq!(id(&m),identity);assert_eq!(m.file_type().is_symlink(),link);assert!(link||m.is_file());fs::remove_file(path).unwrap();assert!(absent(path));}
 fn done(&self,mut proof:Value){assert_eq!(fs::read(self.root.join("project/main.tex")).unwrap(),self.before);proof["label"]=json!(self.label);proof["nonce"]=json!(self.nonce);proof["compile_nonce"]=json!(COMPILE_NONCE);proof["pid"]=json!(std::process::id());proof["parent"]=json!(unsafe{getppid()});proof["token_logged"]=json!(false);proof["fixture_mode"]=json!(self.fixture_mode);proof["project_disk_unchanged"]=json!(true);fs::write(self.root.join("PROOF.json"),serde_json::to_vec_pretty(&proof).unwrap()).unwrap();println!("P03_LIFETIME_DONE\t{}\t{}",self.nonce,self.label);}
}
#[test]
fn l01_normal_cleanup_after_join(){
 let mut c=Case::enter("L01");let(mut session,path,original)=c.start();let worker=session.thread.take().unwrap();let witness=Arc::new(AtomicBool::new(false));let w=Arc::clone(&witness);let p=path.clone();
 session.thread=Some(thread::spawn(move||{assert!(worker.join().is_ok());let m=fs::symlink_metadata(&p).unwrap();assert!(m.is_file()&&id(&m)==original);w.store(true,Ordering::SeqCst);}));
 drop(session);assert!(witness.load(Ordering::SeqCst));assert!(absent(&path)&&absent(&path.with_extension("sock")));
 // Separate real-file Drop seam: a completed panicked own worker must not skip guard cleanup.
 let panic_path=c.root.join("own-panic-guard.fixture");let mut guard=OwnCreatedDescriptor::create_new(&panic_path).unwrap();guard.write_all(b"own panic seam").unwrap();c.track(&panic_path,"regular");
 let pp=panic_path.clone();let marker=Arc::new(AtomicBool::new(false));let m=Arc::clone(&marker);let stop=Arc::new(AtomicBool::new(false));let observed=Arc::clone(&stop);
 let panicked=thread::Builder::new().name("p03-own-expected-panic".into()).spawn(move||{assert!(fs::symlink_metadata(pp).unwrap().is_file());m.store(true,Ordering::SeqCst);panic!("P03_OWN_EXPECTED_WORKER_PANIC");}).unwrap();
 let seam=Session{descriptor_path:panic_path.clone(),stop,thread:Some(panicked),owned_descriptor:guard};assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||drop(seam))).is_ok());assert!(marker.load(Ordering::SeqCst)&&observed.load(Ordering::SeqCst)&&absent(&panic_path));
 c.done(json!({"status":"PASS","actual_normal_Session":true,"real_worker_joined_before_descriptor_cleanup":true,"join_witness":"own wrapper joins actual normal worker and observes original descriptor before returning","worker_panic_branch":"separate actual Session::Drop/real-file seam; not Runtime worker panic or process abort","worker_panic_join_error_does_not_skip_cleanup":true,"endpoints_absent":true}));
}
#[test]
fn l02_regular_replacement_preserved(){
 let mut c=Case::enter("L02");let(session,path,original)=c.start();c.remove_known(&path,original,false);let mut sentinel=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).unwrap();sentinel.write_all(b"own replacement sentinel").unwrap();sentinel.sync_all().unwrap();let replacement=id(&sentinel.metadata().unwrap());assert_ne!(original,replacement);drop(sentinel);c.track(&path,"regular");
 drop(session);assert!(absent(&path.with_extension("sock")));assert_eq!(id(&fs::symlink_metadata(&path).unwrap()),replacement);assert_eq!(fs::read(&path).unwrap(),b"own replacement sentinel");c.remove_known(&path,replacement,false);
 c.done(json!({"status":"PASS","original_identity":original,"replacement_identity":replacement,"replacement_preserved_after_normal_Drop":true,"known_own_cleanup_complete":true}));
}
#[test]
fn l03_rename_then_sentinel_preserved(){
 let mut c=Case::enter("L03");let(session,path,original)=c.start();let renamed=path.with_file_name(format!("{}-{}-retained.json",path.file_stem().unwrap().to_str().unwrap(),&c.nonce[..16]));assert!(absent(&renamed));fs::rename(&path,&renamed).unwrap();c.track(&renamed,"regular");assert_eq!(id(&fs::symlink_metadata(&renamed).unwrap()),original);
 let mut sentinel=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).unwrap();sentinel.write_all(b"own rename sentinel").unwrap();sentinel.sync_all().unwrap();let replacement=id(&sentinel.metadata().unwrap());assert_ne!(original,replacement);drop(sentinel);c.track(&path,"regular");
 drop(session);assert!(absent(&path.with_extension("sock")));assert_eq!(id(&fs::symlink_metadata(&renamed).unwrap()),original);assert_eq!(id(&fs::symlink_metadata(&path).unwrap()),replacement);assert_eq!(fs::read(&path).unwrap(),b"own rename sentinel");c.remove_known(&path,replacement,false);c.remove_known(&renamed,original,false);
 c.done(json!({"status":"PASS","renamed_original_preserved":true,"new_sentinel_preserved":true,"original_identity":original,"replacement_identity":replacement,"known_own_cleanup_complete":true}));
}
#[test]
fn l04_link_replacement_refused(){
 let mut c=Case::enter("L04");let(session,path,original)=c.start();let target=c.root.join("own-link-target.fixture");let mut t=OpenOptions::new().write(true).create_new(true).mode(0o600).open(&target).unwrap();t.write_all(b"own link target").unwrap();let target_id=id(&t.metadata().unwrap());drop(t);c.track(&target,"regular");
 c.remove_known(&path,original,false);symlink(&target,&path).unwrap();let link_id=id(&fs::symlink_metadata(&path).unwrap());c.track(&path,"symlink");drop(session);
 assert!(absent(&path.with_extension("sock")));assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());assert_eq!(id(&fs::symlink_metadata(&path).unwrap()),link_id);assert_eq!(fs::read_link(&path).unwrap(),target);assert_eq!(id(&fs::symlink_metadata(&target).unwrap()),target_id);assert_eq!(fs::read(&target).unwrap(),b"own link target");c.remove_known(&path,link_id,true);
 c.done(json!({"status":"PASS","symlink_and_target_preserved":true,"target_identity":target_id,"known_own_session_cleanup_complete":true,"Windows_reparse_runtime":"UNRUN"}));
}
