//! Private startup fault controls with actual owned files; no C API or fake dispatcher.
use super::{Session,Runtime};
use super::startup_rollback::{OwnCreatedDescriptor as Guard,Outcome};
use latexide_core::Workspace;
use latexide_protocol::SessionDescriptor;
use serde_json::{json,Value};
use std::{cell::RefCell,rc::Rc,fs::{self,File,OpenOptions},io::{self,Read,Write},os::unix::fs::{MetadataExt,OpenOptionsExt,FileTypeExt,symlink},path::{Path,PathBuf},sync::{Arc,Mutex}};
unsafe extern "C"{fn getppid()->i32;}
#[derive(Clone)]
struct Created{path:PathBuf,id:(u64,u64,u32),mode:u32}
#[derive(Default)]
struct Log{created:Option<Created>,stages:Vec<&'static str>,cleanup:Vec<Value>,failure_bytes:Option<u64>}
#[derive(Clone)]
struct Control{fail:&'static str,cleanup_fail:bool,root:PathBuf,log:Rc<RefCell<Log>>}
thread_local!{static CONTROL:RefCell<Option<Control>>=RefCell::new(None);}
fn control()->Option<Control>{CONTROL.with(|x|x.borrow().clone())}
fn identity(m:&fs::Metadata)->(u64,u64,u32){(m.dev(),m.ino(),m.uid())}
fn absent(p:&Path)->bool{match fs::symlink_metadata(p){Err(e)if e.kind()==io::ErrorKind::NotFound=>true,Ok(_)=>false,Err(_)=>panic!("unknown own path metadata error")}}
pub(super) fn checkpoint(stage:&'static str,path:&Path,file:&File)->io::Result<()>{
 if let Some(c)=control(){
  c.log.borrow_mut().stages.push(stage);
  if stage=="created"{
   let m=file.metadata()?;let uid=crate::session_test_support::own_uid();let parent=PathBuf::from(format!("/private/tmp/latexide-{uid}"));
   assert_eq!(path.parent(),Some(parent.as_path()));let pm=fs::symlink_metadata(&parent)?;assert!(pm.is_dir()&&pm.uid()==uid&&(pm.mode()&0o777)==0o700);
   let stem=path.file_stem().unwrap().to_str().unwrap();let(pid,suffix)=stem.split_once('-').unwrap();assert_eq!(pid,std::process::id().to_string());assert!(suffix.len()==16&&suffix.bytes().all(|b|b.is_ascii_hexdigit()));
   let at=fs::symlink_metadata(path)?;assert!(m.is_file()&&at.is_file()&&!at.file_type().is_symlink()&&identity(&m)==identity(&at)&&m.uid()==uid&&m.nlink()==1&&(m.mode()&0o777)==0o600);
   let socket=path.with_extension("sock");let sm=fs::symlink_metadata(&socket)?;assert!(sm.file_type().is_socket()&&sm.uid()==uid&&(sm.mode()&0o077)==0);
   let record=Created{path:path.to_owned(),id:identity(&m),mode:m.mode()};
   fs::write(c.root.join("OWNED.json"),serde_json::to_vec_pretty(&json!({"pid":std::process::id(),"parent":unsafe{getppid()},"uid":uid,"paths":[path,socket],"descriptor_identity":record.id,"descriptor_mode":record.mode,"token_logged":false})).unwrap())?;
   c.log.borrow_mut().created=Some(record);
  }
  if c.fail==stage{
   if stage=="write"{let mut writer=file;writer.write_all(b"{")?;}
   c.log.borrow_mut().failure_bytes=Some(file.metadata()?.len());
   return Err(io::Error::other(format!("p03_injected_{stage}")));
  }
 }
 Ok(())
}
pub(super) fn cleanup_checkpoint(path:&Path)->io::Result<()>{
 if let Some(c)=control(){if c.cleanup_fail{
  c.log.borrow_mut().cleanup.push(json!({"path":path,"checkpoint":"injected_remove_failure","kind":"PermissionDenied"}));
  return Err(io::Error::new(io::ErrorKind::PermissionDenied,"p03_cleanup_injected"));
 }}
 Ok(())
}
pub(super) fn cleanup_result(path:&Path,result:&io::Result<Outcome>){
 if let Some(c)=control(){c.log.borrow_mut().cleanup.push(match result{Ok(x)=>json!({"path":path,"outcome":x.label()}),Err(e)=>json!({"path":path,"error_kind":format!("{:?}",e.kind())})});}
}
struct Scope{log:Rc<RefCell<Log>>}
impl Scope{
 fn new(root:&Path,fail:&'static str,cleanup_fail:bool)->Self{
  let log=Rc::new(RefCell::new(Log::default()));CONTROL.with(|slot|{let mut s=slot.borrow_mut();assert!(s.is_none());*s=Some(Control{fail,cleanup_fail,root:root.to_owned(),log:Rc::clone(&log)});});Self{log}
 }
 fn created(&self)->Created{self.log.borrow().created.clone().expect("actual create_new File identity")}
 fn proof(&self)->Value{
  let l=self.log.borrow();json!({"stages":l.stages,"cleanup":l.cleanup,"failure_bytes":l.failure_bytes,"token_logged":false,"created":l.created.as_ref().map(|x|json!({"path":x.path,"identity":x.id,"mode":x.mode}))})
 }
}
impl Drop for Scope{fn drop(&mut self){CONTROL.with(|x|{x.borrow_mut().take();});}}
struct Case{root:PathBuf,nonce:String,label:&'static str,fixture_mode:&'static str}
impl Case{
 fn enter(label:&'static str)->Self{let f=crate::session_test_support::Fixture::enter(label,"P03_START").unwrap();Self{root:f.root,nonce:f.nonce,label,fixture_mode:f.mode}}
 fn state(&self)->Arc<Mutex<Runtime>>{Arc::new(Mutex::new(Runtime::new(Workspace::open(self.root.join("project")).unwrap())))}
 fn done(&self,mut p:Value){p["label"]=json!(self.label);p["nonce"]=json!(self.nonce);p["pid"]=json!(std::process::id());p["parent"]=json!(unsafe{getppid()});p["fixture_mode"]=json!(self.fixture_mode);fs::write(self.root.join("PROOF.json"),serde_json::to_vec_pretty(&p).unwrap()).unwrap();println!("P03_START_DONE\t{}\t{}",self.nonce,self.label);}
}
fn error(result:io::Result<Session>,stage:&str)->io::Error{match result{Err(e)=>{assert_eq!(e.kind(),io::ErrorKind::Other);assert_eq!(e.to_string(),format!("p03_injected_{stage}"));e},Ok(s)=>{drop(s);panic!("expected owned startup fault")}}}
fn remove_original(x:&Created){
 let m=fs::symlink_metadata(&x.path).unwrap();assert!(m.is_file()&&!m.file_type().is_symlink()&&identity(&m)==x.id);fs::remove_file(&x.path).unwrap();
}
fn fault(stage:&'static str,label:&'static str){
 let c=Case::enter(label);let before=fs::read(c.root.join("project/main.tex")).unwrap();let scope=Scope::new(&c.root,stage,false);let _=error(Session::start(c.state()),stage);let created=scope.created();
 assert!(absent(&created.path)&&absent(&created.path.with_extension("sock")));assert_eq!(fs::read(c.root.join("project/main.tex")).unwrap(),before);
 let l=scope.log.borrow();assert!(l.cleanup.iter().any(|v|v["outcome"]=="removed"));assert_eq!(l.stages[0],"created");if stage=="write"{assert_eq!(l.failure_bytes,Some(1));}else{assert!(l.failure_bytes.unwrap()>1);}drop(l);
 c.done(json!({"status":"PASS","role":"actual Session factory with private injected startup boundary error","fault":stage,"own_descriptor_socket_absent":true,"normal_worker_spawn":false,"kernel_error_forced":false,"log":scope.proof()}));
}
#[test]
fn r00_write_fault_must_not_leave_own_descriptor(){
 let c=Case::enter("R00");let scope=Scope::new(&c.root,"write",false);let _=error(Session::start(c.state()),"write");let own=scope.created();let leaked=!absent(&own.path);assert!(absent(&own.path.with_extension("sock")));
 if leaked{remove_original(&own);}assert!(absent(&own.path));
 c.done(json!({"classification":if leaked{"EXPECTED_RED"}else{"GAP_NOT_ESTABLISHED"},"own_descriptor_leaked":leaked,"own_identity_checked_before_manual_cleanup":leaked,"manual_cleanup":leaked,"known_own_endpoints_absent":true,"log":scope.proof()}));
 assert!(!leaked,"P03_EXPECTED_RED_STARTUP_STALE_DESCRIPTOR");
}
#[test]fn g01_write_error_rolls_back(){fault("write","G01");}
#[test]fn g02_sync_error_rolls_back(){fault("sync","G02");}
#[test]fn g03_spawn_error_rolls_back(){fault("spawn","G03");}
#[test]
fn g04_create_new_collision_preserves_existing(){
 let c=Case::enter("G04");let path=c.root.join("collision.descriptor");fs::write(&path,b"own existing").unwrap();let before=fs::symlink_metadata(&path).unwrap();let before_id=identity(&before);
 let e=match Guard::create_new(&path){Err(e)=>e,Ok(g)=>{drop(g);panic!("collision admitted")}};assert_eq!(e.kind(),io::ErrorKind::AlreadyExists);
 assert_eq!(identity(&fs::symlink_metadata(&path).unwrap()),before_id);assert_eq!(fs::read(&path).unwrap(),b"own existing");
 c.done(json!({"status":"PASS","role":"real-file RAII seam","collision":"AlreadyExists","existing_identity_and_bytes_preserved":true}));
}
#[test]
fn g05_replacement_identity_and_symlink_preserved(){
 let c=Case::enter("G05");let scope=Scope::new(&c.root,"none",false);let path=c.root.join("replacement.descriptor");let mut own=Guard::create_new(&path).unwrap();own.write_all(b"same own bytes").unwrap();let original=identity(&own.metadata().unwrap());fs::remove_file(&path).unwrap();fs::write(&path,b"same own bytes").unwrap();let replacement=identity(&fs::symlink_metadata(&path).unwrap());assert_ne!(original,replacement);drop(own);
 assert_eq!(identity(&fs::symlink_metadata(&path).unwrap()),replacement);assert_eq!(fs::read(&path).unwrap(),b"same own bytes");
 let link=c.root.join("replacement-link.descriptor");let guard=Guard::create_new(&link).unwrap();fs::remove_file(&link).unwrap();let target=c.root.join("own-link-target");fs::write(&target,b"own target").unwrap();symlink(&target,&link).unwrap();let link_id=identity(&fs::symlink_metadata(&link).unwrap());drop(guard);
 assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());assert_eq!(identity(&fs::symlink_metadata(&link).unwrap()),link_id);assert_eq!(fs::read(&target).unwrap(),b"own target");
 assert_eq!(scope.log.borrow().cleanup.iter().filter(|v|v["outcome"]=="identity_changed").count(),2);
 c.done(json!({"status":"PASS","role":"real-file RAII seam","identical_bytes_different_inode_not_alias":true,"replacement_and_symlink_preserved":true,"original_identity":original,"replacement_identity":replacement,"log":scope.proof()}));
}
#[test]
fn g06_success_transfers_guard_then_normal_session_drop_cleans(){
 let c=Case::enter("G06");let scope=Scope::new(&c.root,"none",false);let session=Session::start(c.state()).unwrap();let own=scope.created();assert_eq!(session.descriptor_path,own.path);assert_eq!(identity(&fs::symlink_metadata(&own.path).unwrap()),own.id);assert!(scope.log.borrow().cleanup.is_empty());
 let mut file=OpenOptions::new().read(true).custom_flags(0x100).open(&own.path).unwrap();assert_eq!(identity(&file.metadata().unwrap()),own.id);let mut bytes=Vec::new();file.read_to_end(&mut bytes).unwrap();let descriptor:SessionDescriptor=serde_json::from_slice(&bytes).unwrap();assert!(descriptor.version==1&&descriptor.token.len()==64&&descriptor.project_root==c.root.join("project").to_string_lossy().as_ref());drop(bytes);drop(file);drop(descriptor);
 assert_eq!(identity(&session.owned_descriptor.metadata().unwrap()),own.id);drop(session);assert!(absent(&own.path)&&absent(&own.path.with_extension("sock")));{let log=scope.log.borrow();assert_eq!(log.cleanup.len(),1);assert_eq!(log.cleanup[0]["path"],json!(own.path));assert_eq!(log.cleanup[0]["outcome"],"removed");}
 c.done(json!({"status":"PASS","role":"actual normal Session startup/handoff/Drop, no fault","armed_guard_preserved_descriptor_until_StopJoin":true,"worker_StopJoin_endpoints_absent":true,"identity_checked_cleanup_after_StopJoin":true,"log":scope.proof()}));
}
#[test]
fn g07_rollback_and_disarm_isolate_owned_files(){
 let c=Case::enter("G07");let scope=Scope::new(&c.root,"none",false);let a=c.root.join("a.descriptor");let b=c.root.join("b.descriptor");let unrelated=c.root.join("unrelated.fixture");fs::write(&unrelated,b"keep").unwrap();let keep=identity(&fs::symlink_metadata(&unrelated).unwrap());
 let ga=Guard::create_new(&a).unwrap();let mut gb=Guard::create_new(&b).unwrap();gb.write_all(b"other own").unwrap();let b_id=identity(&gb.metadata().unwrap());drop(ga);assert!(absent(&a));assert_eq!(identity(&fs::symlink_metadata(&b).unwrap()),b_id);gb.disarm();drop(gb);
 assert_eq!(identity(&fs::symlink_metadata(&b).unwrap()),b_id);assert_eq!(fs::read(&b).unwrap(),b"other own");assert_eq!(identity(&fs::symlink_metadata(&unrelated).unwrap()),keep);assert_eq!(fs::read(&unrelated).unwrap(),b"keep");assert_eq!(scope.log.borrow().cleanup.len(),1);
 c.done(json!({"status":"PASS","role":"real-file RAII seam","other_own_and_unrelated_preserved":true,"disarm_preserved_identity":true,"log":scope.proof()}));
}
#[test]
fn g08_cleanup_error_preserves_original_error(){
 let c=Case::enter("G08");let scope=Scope::new(&c.root,"write",true);let original=error(Session::start(c.state()),"write");let own=scope.created();assert!(!absent(&own.path)&&absent(&own.path.with_extension("sock")));
 let l=scope.log.borrow();assert!(l.cleanup.iter().any(|v|v["checkpoint"]=="injected_remove_failure"));assert!(l.cleanup.iter().any(|v|v["error_kind"]=="PermissionDenied"));drop(l);
 remove_original(&own);assert!(absent(&own.path));assert_eq!(original.to_string(),"p03_injected_write");
 c.done(json!({"status":"PASS","role":"actual Session with injected write and cleanup boundary faults","original_error_retained":true,"cleanup_error_kind":"PermissionDenied","manual_identity_checked_own_cleanup":true,"known_own_endpoints_absent":true,"kernel_error_forced":false,"log":scope.proof()}));
}

// New identity-query and owned-handle controls. Legacy G01-G08 bodies above remain unchanged.
pub(super) fn identity_checkpoint(path:&Path,file:&File)->io::Result<()>{
 if let Some(c)=control(){if c.fail=="identity"{
  let m=file.metadata()?;assert!(m.is_file());let own=Created{path:path.to_owned(),id:identity(&m),mode:m.mode()};
  c.log.borrow_mut().created=Some(own);
  c.log.borrow_mut().cleanup.push(json!({"checkpoint":"identity_query_injected","path":path}));
  return Err(io::Error::other("p03_injected_identity"));
 }}
 Ok(())
}
fn identity_error(result:io::Result<Guard>)->io::Error{
 match result{Err(e)=>{assert_eq!(e.kind(),io::ErrorKind::Other);assert_eq!(e.to_string(),"p03_injected_identity");e},Ok(g)=>{drop(g);panic!("identity error admitted")}}
}
#[test]
fn n01_identity_query_error_rolls_back_actual_create_new(){
 let c=Case::enter("N01");let scope=Scope::new(&c.root,"identity",false);let path=c.root.join("identity-failure.descriptor");
 let _=identity_error(Guard::create_new(&path));assert!(absent(&path));let own=scope.created();assert_eq!(own.path,path);
 assert!(scope.log.borrow().cleanup.iter().any(|v|v["outcome"]=="removed"));
 c.done(json!({"status":"PASS","role":"native Mac real-file identity-query boundary seam","no_accepted_residual":true,"original_identity_error":true,"log":scope.proof()}));
}
#[test]
fn n02_changed_owned_handle_cannot_delete_original_path(){
 let c=Case::enter("N02");let scope=Scope::new(&c.root,"none",false);let a=c.root.join("owned-a.descriptor");let b=c.root.join("other-b.fixture");
 let mut guard=Guard::create_new(&a).unwrap();guard.write_all(b"own-a").unwrap();let id_a=identity(&guard.metadata().unwrap());
 let other=OpenOptions::new().write(true).create_new(true).open(&b).unwrap();let id_b=identity(&other.metadata().unwrap());assert_ne!(id_a,id_b);
 let original=std::mem::replace(&mut *guard,other);drop(guard);
 assert_eq!(identity(&fs::symlink_metadata(&a).unwrap()),id_a);assert_eq!(identity(&fs::symlink_metadata(&b).unwrap()),id_b);assert_eq!(fs::read(&a).unwrap(),b"own-a");
 assert!(scope.log.borrow().cleanup.iter().any(|v|v["error_kind"]=="InvalidData"));drop(original);
 c.done(json!({"status":"PASS","role":"native Mac real-file owned-handle mutation seam","held_handle_revalidation_refused":true,"both_owned_paths_preserved":true,"log":scope.proof()}));
}
#[test]
fn n03_identity_error_precedes_cleanup_error(){
 let c=Case::enter("N03");let scope=Scope::new(&c.root,"identity",true);let path=c.root.join("identity-cleanup-failure.descriptor");
 let original=identity_error(Guard::create_new(&path));let own=scope.created();assert!(!absent(&path));
 assert!(scope.log.borrow().cleanup.iter().any(|v|v["error_kind"]=="PermissionDenied"));
 remove_original(&own);assert!(absent(&path));assert_eq!(original.to_string(),"p03_injected_identity");
 c.done(json!({"status":"PASS","role":"native Mac real-file identity/cleanup fault seam","original_identity_error_retained":true,"residual_not_accepted":true,"manual_identity_checked_own_cleanup":true,"log":scope.proof()}));
}
#[test]
fn n04_windows_binding_layout_and_policy_host_model(){
 let c=Case::enter("N04");super::startup_rollback::windows_host_model_contract();
 c.done(json!({"status":"PASS","role":"inert Mac host layout/Windows-identity-policy model","binding_layout_and_reparse_regular_identity_policy":true,"Windows_runtime":false,"Windows_typecheck":false}));
}
