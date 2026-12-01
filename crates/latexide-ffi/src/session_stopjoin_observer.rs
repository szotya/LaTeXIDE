//! Private per-owner observation; never an authority provider or normal product policy.
use super::Runtime;
use serde_json::{json,Value};
use std::{cell::RefCell,fs::File,path::{Path,PathBuf},sync::{Arc,Mutex,Weak,OnceLock,Condvar},time::{Duration,Instant}};
use std::os::unix::fs::MetadataExt;
#[derive(Default)]struct Log{events:Vec<Value>,resume:bool,overflow:bool}
pub(crate) struct Observer{log:Mutex<Log>,changed:Condvar,pause_auth:bool}
#[derive(Default)]struct Registry{owners:Vec<(Weak<Mutex<Runtime>>,Weak<Observer>)>,paths:Vec<(PathBuf,Weak<Observer>)>}
static REGISTRY:OnceLock<Mutex<Registry>>=OnceLock::new();
thread_local!{static ACTIVE:RefCell<Option<Arc<Observer>>>=const{RefCell::new(None)};}
fn registry()->&'static Mutex<Registry>{REGISTRY.get_or_init(||Mutex::new(Registry::default()))}
impl Observer{
 fn record(&self,kind:&str,detail:Value){let mut log=self.log.lock().unwrap();if (kind=="read_would_block"||kind=="read_would_block_empty")&&log.events.iter().any(|e|e["kind"]==kind){return;}
  if log.events.len()>=64{log.overflow=true;}else{let seq=log.events.len()+1;log.events.push(json!({"seq":seq,"kind":kind,"thread":format!("{:?}",std::thread::current().id()),"detail":detail}));}self.changed.notify_all();}
 pub(crate) fn wait(&self,kind:&str)->bool{let deadline=Instant::now()+Duration::from_secs(2);let mut l=self.log.lock().unwrap();loop{if l.events.iter().any(|e|e["kind"]==kind){return true;}let Some(remaining)=deadline.checked_duration_since(Instant::now())else{return false};let(g,t)=self.changed.wait_timeout(l,remaining).unwrap();l=g;if t.timed_out(){return l.events.iter().any(|e|e["kind"]==kind);}}}
 pub(crate) fn events(&self)->Vec<Value>{let l=self.log.lock().unwrap();assert!(!l.overflow,"own observer overflow");l.events.clone()}
 fn stop(&self){self.record("stop_requested",json!({"after_actual_atomic_store":true}));let mut l=self.log.lock().unwrap();l.resume=true;self.changed.notify_all();}
 fn authenticated(&self,stopped:bool){self.record("authenticated_before_runtime_gate",json!({"stopped":stopped}));if self.pause_auth{let deadline=Instant::now()+Duration::from_secs(2);let mut l=self.log.lock().unwrap();while !l.resume{let Some(remaining)=deadline.checked_duration_since(Instant::now())else{drop(l);self.record("observer_gate_timeout",json!({}));return};let(g,t)=self.changed.wait_timeout(l,remaining).unwrap();l=g;if t.timed_out()&&!l.resume{drop(l);self.record("observer_gate_timeout",json!({}));return;}}}}
}
pub(crate) struct Capture{owner:Weak<Mutex<Runtime>>,pub(crate) observer:Arc<Observer>}
impl Capture{pub(crate) fn new(owner:&Arc<Mutex<Runtime>>,pause_auth:bool)->Self{let observer=Arc::new(Observer{log:Mutex::new(Log::default()),changed:Condvar::new(),pause_auth});let weak=Arc::downgrade(owner);let mut r=registry().lock().unwrap();assert!(!r.owners.iter().any(|(w,_)|Weak::ptr_eq(w,&weak)));r.owners.push((weak.clone(),Arc::downgrade(&observer)));Self{owner:weak,observer}}}
impl Drop for Capture{fn drop(&mut self){let mut l=self.observer.log.lock().unwrap();l.resume=true;self.observer.changed.notify_all();drop(l);let mut r=registry().lock().unwrap();r.owners.retain(|(w,_)|!Weak::ptr_eq(w,&self.owner));let selected=Arc::downgrade(&self.observer);r.paths.retain(|(_,w)|!Weak::ptr_eq(w,&selected));}}
fn for_owner(owner:&Arc<Mutex<Runtime>>)->Option<Arc<Observer>>{let r=registry().lock().unwrap();let weak=Arc::downgrade(owner);r.owners.iter().find(|(w,_)|Weak::ptr_eq(w,&weak)).and_then(|(_,v)|v.upgrade())}
fn for_path(path:&Path)->Option<Arc<Observer>>{registry().lock().unwrap().paths.iter().find(|(p,_)|p==path).and_then(|(_,v)|v.upgrade())}
pub(super) fn bind(owner:&Arc<Mutex<Runtime>>,path:&Path)->Option<Arc<Observer>>{let selected=for_owner(owner);if let Some(o)=selected.as_ref(){registry().lock().unwrap().paths.push((path.to_owned(),Arc::downgrade(o)));o.record("descriptor_bound",json!({"path":path}));}selected}
pub(super) struct WorkerScope{observer:Option<Arc<Observer>>}
pub(super) fn enter_worker(observer:Option<Arc<Observer>>)->WorkerScope{if let Some(o)=observer.as_ref(){ACTIVE.with(|s|{assert!(s.borrow().is_none());*s.borrow_mut()=Some(Arc::clone(o));});o.record("worker_started",json!({}));}WorkerScope{observer}}
impl Drop for WorkerScope{fn drop(&mut self){if let Some(o)=self.observer.take(){o.record("worker_done",json!({"actual_worker_closure_exiting":true,"panicking":std::thread::panicking()}));ACTIVE.with(|s|{s.borrow_mut().take();});}}}
fn active(kind:&str,detail:Value){ACTIVE.with(|s|{if let Some(o)=s.borrow().as_ref(){o.record(kind,detail);}})}
pub(super) fn accepted(){active("connection_accepted",json!({"actual_listener_accept":true}));}
pub(super) fn read_progress(length:usize,frame:usize){active("read_progress",json!({"read_returned_bytes":length,"frame_bytes":frame}));}
pub(super) fn read_pending(kind:std::io::ErrorKind,frame:usize){active(if kind==std::io::ErrorKind::WouldBlock{if frame>0{"read_would_block"}else{"read_would_block_empty"}}else{"read_timeout"},json!({"actual_read_error":format!("{kind:?}"),"frame_bytes":frame}));}
pub(super) fn authenticated(owner:&Arc<Mutex<Runtime>>,stopped:bool){if let Some(o)=for_owner(owner){o.authenticated(stopped);}}
pub(super) fn dispatch(owner:&Arc<Mutex<Runtime>>,stopped:bool){if let Some(o)=for_owner(owner){o.record("dispatch_entry",json!({"stopped":stopped}));}}
pub(super) fn stopped(path:&Path){if let Some(o)=for_path(path){o.stop();}}
pub(super) fn joined(path:&Path){if let Some(o)=for_path(path){o.record("join_returned",json!({"actual_JoinHandle_join_returned":true}));}}
pub(super) fn cleanup_begin(path:&Path,file:&File){if let Some(o)=for_path(path){let m=file.metadata().unwrap();o.record("owned_descriptor_cleanup",json!({"phase":"guard_drop_before_identity_checked_rollback","held_identity":[m.dev(),m.ino(),m.uid()],"path":path}));}}
pub(super) fn cleanup_finished(path:&Path,result:&std::io::Result<super::startup_rollback::Outcome>){if let Some(o)=for_path(path){o.record("owned_descriptor_cleanup_result",match result{Ok(v)=>json!({"outcome":v.label()}),Err(e)=>json!({"error_kind":format!("{:?}",e.kind())})});}}
