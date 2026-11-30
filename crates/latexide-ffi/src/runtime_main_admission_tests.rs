//! Six first-admission workflows on the immutable b653 main plus exact scoped donor closure.
//! Fixture setup is adapted from the pinned P00/P08 synthetic helpers; these oracles are new P00 work.
//! Host facts are explicit trusted in-process fixtures, never native focus/auth/build evidence.
use super::{Runtime,
 analysis_capture::RuntimeAnalysisGate,
 outline::{RuntimeOutlineService,RuntimeOutlineResult,RuntimeSectionReplaceBound,RuntimeSectionReplaceAckToken},
 command_observation::{RuntimeCommandObservationBridge,RuntimeCommandObservation,HostView,HostFocus,Fact,CommandObservation,HistoryRecoveryRefusal,UnknownReason},
 history_command::{RuntimeHistoryCommands,RuntimeHistoryTicket,HistoryCommand,TrustedHistoryContext},
 native_inputs::{RuntimeNativeInputGate,RuntimeNativeInputPlan,RuntimeNativeRevalidationError as NativeError}};
use latexide_core::{Workspace,DocumentSnapshot,CapturedSaveBaselines,Position,TextEdit,LineEnding,RecoveryObserver,RecoveryPhase,
 contracts::{SnapshotLimits,WorkspaceSnapshot},
 services::{navigation::workspace_adapter::{ReplacePreviewLimits,ReplacePreviewDescription,SectionReplaceApplyOutcome},
 vfs::native_filesystem::CaptureFreshness,
 security::generation::{CapturedInputs,GenerationError},
 workspace_settings::command_registry::{CommandId,CommandCapabilities,Capability}}};
use latexide_protocol::{Request,Reply};
use std::{fs,path::{Path,PathBuf},sync::{Arc,Mutex,OnceLock,atomic::{AtomicBool,AtomicU8,AtomicUsize,Ordering}},
 os::unix::fs::{DirBuilderExt,PermissionsExt}};
const ID:&str="main.tex";
const TEXT:&str="\\section{Intro}\n😀 \u{feff}cafe\u{301} needle \\cite{old}\n\\section{Other}\nneedle stays\n";
fn private(p:&Path){let mut d=fs::DirBuilder::new();d.mode(0o700);d.create(p).unwrap();}
fn physical(text:&str)->Vec<u8>{format!("\u{feff}{}",text.replace('\n',"\r\n")).into_bytes()}
fn scope()->&'static(PathBuf,String){
 static S:OnceLock<(PathBuf,String)>=OnceLock::new();S.get_or_init(||{
  let p=PathBuf::from(std::env::var_os("P00_MAIN_ADMISSION_FIXTURES").expect("caller-pinned fixture root"));
  assert!(p.is_absolute()&&p.canonicalize().unwrap()==p);
  let m=fs::symlink_metadata(&p).unwrap();assert!(m.is_dir()&&!m.file_type().is_symlink());assert_eq!(m.permissions().mode()&0o777,0o700);
  let nonce=std::env::var("P00_MAIN_ADMISSION_NONCE").expect("caller nonce");assert_eq!(nonce.len(),64);assert!(nonce.bytes().all(|b|b.is_ascii_hexdigit()));
  unsafe extern "C"{fn getppid()->i32;}
  let parent=unsafe{getppid()};assert_eq!(parent.to_string(),std::env::var("P00_MAIN_EXPECTED_PARENT").expect("exact launched parent"));
  let source=std::env::var("P00_MAIN_SOURCE_SHA256").expect("external compiled-source binding");assert_eq!(source.len(),64);
  println!("P00_MAIN_PARENT {nonce} {} {parent}",std::process::id());
  println!("P00_MAIN_SOURCE {nonce} {source}");
  (p,nonce)
 })
}
struct Fixture{base:PathBuf,root:PathBuf,recovery:PathBuf,bom:bool}
impl Fixture{
 fn new(label:&str,bom:bool)->Self{
  let(base,nonce)=scope();println!("P00_MAIN_FIXTURE {nonce} {label}");let base=base.join(label);private(&base);
  let root=base.join("project");private(&root);let recovery=base.join("recovery");
  fs::write(root.join(ID),if bom{physical(TEXT)}else{TEXT.as_bytes().to_vec()}).unwrap();
  fs::write(root.join("other.tex"),b"retained sentinel\n").unwrap();
  Self{base,root,recovery,bom}
 }
 fn raw(&self,text:&str)->Vec<u8>{if self.bom{physical(text)}else{text.as_bytes().to_vec()}}
 fn owner(&self)->Arc<Mutex<Runtime>>{self.with_workspace(Workspace::open(self.root.clone()).unwrap())}
 fn recoverable(&self,fault:Fault)->Arc<Mutex<Runtime>>{
  self.with_workspace(Workspace::open_recoverable_with_observer(self.root.clone(),self.recovery.clone(),Box::new(fault)).unwrap())
 }
 fn with_workspace(&self,w:Workspace)->Arc<Mutex<Runtime>>{
  let o=Arc::new(Mutex::new(Runtime::new(w)));ok(send(&o,Request::OpenDocument{path:ID.into()},"agent"));o
 }
 fn target(&self,n:&str)->PathBuf{self.base.join(n)}
}
fn send(o:&Arc<Mutex<Runtime>>,q:Request,origin:&str)->Reply{o.lock().unwrap().dispatch(q,origin)}
fn ok(r:Reply){assert!(r.ok,"{:?}",r.error);}
fn doc(o:&Arc<Mutex<Runtime>>)->DocumentSnapshot{o.lock().unwrap().workspace.snapshot(ID).unwrap()}
fn whole(d:&DocumentSnapshot,text:&str)->TextEdit{
 let lines:Vec<_>=d.text.split('\n').collect();
 TextEdit{start:Position{line:0,character:0},end:Position{line:(lines.len()-1)as u32,character:lines.last().unwrap().encode_utf16().count()as u32},text:text.into()}
}
fn edit(o:&Arc<Mutex<Runtime>>,text:&str){
 let d=doc(o);ok(send(o,Request::ApplyEdits{document_id:ID.into(),expected_revision:d.revision,edits:vec![whole(&d,text)]},"agent"));
}
fn host()->HostView<'static>{
 HostView{active_id:Fact::Known(Some(ID)),focus:Fact::Known(HostFocus::SourceEditor),busy:Fact::Known(false),
  capabilities:Fact::Known(CommandCapabilities::new([Capability::Available;6]))}
}
fn context(o:&Arc<Mutex<Runtime>>)->TrustedHistoryContext<'static>{
 TrustedHistoryContext{view:host(),expected_revision:Fact::Known(doc(o).revision),host_generation:Fact::Known(73),composition_active:Fact::Known(false)}
}
fn admit(s:&RuntimeHistoryCommands,c:HistoryCommand,h:TrustedHistoryContext<'_>)->RuntimeHistoryTicket{
 let t=s.admit(c,h).unwrap();assert!(!t.is_consumed());t
}
fn apply(s:&RuntimeHistoryCommands,t:&mut RuntimeHistoryTicket,h:TrustedHistoryContext<'_>)->latexide_core::Result<DocumentSnapshot>{
 let r=s.apply(t,h);assert!(t.is_consumed());
 println!("P00_MAIN_ATTEMPT {}",match &r{Ok(_)=>"ACK",Err(e)=>e.code.as_str()});r
}
fn code<T>(r:latexide_core::Result<T>,wanted:&str){match r{Err(e)=>assert_eq!(e.code,wanted),Ok(_)=>panic!("expected {wanted}")}}
fn ncode<T>(r:Result<T,NativeError>,wanted:NativeError){match r{Err(e)=>assert_eq!(e,wanted),Ok(_)=>panic!("expected {wanted:?}")}}
fn used(s:&RuntimeHistoryCommands,t:&mut RuntimeHistoryTicket,h:TrustedHistoryContext<'_>){code(apply(s,t,h),"history_ticket_consumed");}
fn history(o:&Arc<Mutex<Runtime>>,s:&RuntimeHistoryCommands,c:HistoryCommand)->DocumentSnapshot{
 let h=context(o);let mut t=admit(s,c,h);let d=apply(s,&mut t,h).unwrap();used(s,&mut t,context(o));d
}
fn baseline(o:&Arc<Mutex<Runtime>>)->CapturedSaveBaselines{
 let r=o.lock().unwrap();r.workspace.save_baselines_for_capture(&r.workspace.transaction_snapshot().unwrap(),ID).unwrap()
}
type State=(WorkspaceSnapshot,CapturedSaveBaselines,serde_json::Value,Vec<u8>);
fn state(o:&Arc<Mutex<Runtime>>,f:&Fixture)->State{
 let r=o.lock().unwrap();let snap=r.workspace.transaction_snapshot().unwrap();
 let base=r.workspace.save_baselines_for_capture(&snap,ID).unwrap();
 let j=serde_json::json!({"documents":r.workspace.snapshots(),"undo":r.workspace.can_undo(),"redo":r.workspace.can_redo(),
  "composition":r.composition,"compiler":r.compiler.is_some(),"build_revisions":r.build_revisions,"session_descriptor":r.session_descriptor});
 (snap,base,j,fs::read(f.root.join(ID)).unwrap())
}
fn current(b:&RuntimeCommandObservationBridge)->RuntimeCommandObservation{b.observe(&b.lease().unwrap(),host()).unwrap()}
fn command(v:&RuntimeCommandObservation,id:CommandId)->CommandObservation{v.commands[CommandId::ALL.into_iter().position(|x|x==id).unwrap()]}
fn enabled(v:&RuntimeCommandObservation,id:CommandId,yes:bool){
 match command(v,id){CommandObservation::Known(s)=>assert_eq!(s.is_enabled(),yes),x=>panic!("known command expected: {x:?}")}
}
fn limits()->SnapshotLimits{SnapshotLimits{max_files:10,max_file_bytes:1024*1024,max_total_bytes:10*1024*1024}}
fn plan(g:&RuntimeNativeInputGate)->RuntimeNativeInputPlan{g.prepare(ID,vec![ID.into()],&limits()).unwrap()}
fn unchanged(g:&RuntimeNativeInputGate,p:&RuntimeNativeInputPlan){
 let r=g.revalidate_selected(p).unwrap();assert_eq!(r.freshness(),&CaptureFreshness::Unchanged);assert!(r.payload().is_some());
}
fn capture(g:&RuntimeNativeInputGate,p:&RuntimeNativeInputPlan,path:&Path,wanted:&[u8])->CapturedInputs{
 let c=g.capture(p,path,&AtomicBool::new(false)).unwrap();assert_eq!(c.binding(),p.binding());
 assert_eq!(fs::read(c.input_root().join(ID)).unwrap(),wanted);c
}
fn fresh_capture(g:&RuntimeNativeInputGate,f:&Fixture,label:&str,text:&str)->RuntimeNativeInputPlan{
 let p=plan(g);unchanged(g,&p);let raw=f.raw(text);
 let captured=capture(g,&p,&f.target(label),&raw);drop(captured);p
}
fn bind<'a>(s:&RuntimeOutlineService,frame:&'a RuntimeOutlineResult,replacement:&str)
 ->(RuntimeSectionReplaceBound<'a>,RuntimeSectionReplaceAckToken,ReplacePreviewDescription){
 let text=frame.snapshot().files.iter().find(|v|v.path==ID).unwrap().text().unwrap();
 let caret=text[..text.find("needle").unwrap()].encode_utf16().count()as u32;
 let p=s.preview_current_section_replace(frame,ID,caret,"needle",replacement,ReplacePreviewLimits::default()).unwrap().unwrap();
 let d=p.description().clone();let(b,a)=s.bind_section_replace(p,&d).unwrap();(b,a,d)
}
fn replace(o:&Arc<Mutex<Runtime>>,replacement:&str)->String{
 let s=RuntimeOutlineService::new(o);let f=s.capture().unwrap();let(b,a,d)=bind(&s,&f,replacement);
 let r=s.commit_section_replace(b,a,&d,"agent").unwrap();
 match r.outcome(){SectionReplaceApplyOutcome::Applied{documents,edit_count}=>{
  assert_eq!(*edit_count,1);assert_eq!(documents.len(),1);assert_eq!(documents[0].last_origin,"agent");assert!(documents[0].dirty);
 },_=>panic!("one retained replacement required")}
 doc(o).text
}
fn done(id:&str,proof:&str){println!("P00_MAIN_ORACLE {id} {proof}");println!("P00_MAIN_DONE {} {id}",scope().1);}
fn tree(root:&Path)->Vec<(String,Vec<u8>)>{
 fn walk(root:&Path,p:&Path,out:&mut Vec<(String,Vec<u8>)>){
  let mut entries=fs::read_dir(p).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();entries.sort();
  for q in entries{let m=fs::symlink_metadata(&q).unwrap();assert!(!m.file_type().is_symlink());
   if m.is_dir(){walk(root,&q,out)}else{assert!(m.is_file());out.push((q.strip_prefix(root).unwrap().to_string_lossy().into(),fs::read(q).unwrap()));}}
 }
 let mut out=vec![];walk(root,root,&mut out);out
}
struct Fault{armed:Arc<AtomicU8>,fired:Arc<AtomicUsize>,phases:Arc<AtomicUsize>}
impl RecoveryObserver for Fault{
 fn phase(&mut self,p:RecoveryPhase)->std::io::Result<()>{
  self.phases.fetch_add(1,Ordering::SeqCst);
  let target=match p{RecoveryPhase::BeforePublish=>1,RecoveryPhase::SelectorRenamed=>2,_=>0};
  if target!=0&&self.armed.compare_exchange(target,0,Ordering::SeqCst,Ordering::SeqCst).is_ok(){
   self.fired.fetch_add(1,Ordering::SeqCst);println!("P00_MAIN_FAULT {target}");
   return Err(std::io::Error::other("caller-owned single-shot recovery fixture fault"));
  }Ok(())
 }
}

#[test]
fn main_admission_retained_replace_apply_undo_redo(){
 let f=Fixture::new("ma01",false);let o=f.owner();
 let s=RuntimeHistoryCommands::new(&o).unwrap();let b=RuntimeCommandObservationBridge::new(&o).unwrap();let g=RuntimeNativeInputGate::new(&o);
 let old=fresh_capture(&g,&f,"before",TEXT);let base=baseline(&o);let rev=doc(&o).revision;enabled(&current(&b),CommandId::Undo,false);
 let expected=TEXT.replacen("needle","replacement🚀",1);assert_eq!(replace(&o,"replacement🚀"),expected);
 assert_eq!(doc(&o).revision,rev+1);assert_eq!(doc(&o).last_origin,"agent");enabled(&current(&b),CommandId::Undo,true);
 assert_eq!(fs::read(f.root.join(ID)).unwrap(),TEXT.as_bytes());ncode(g.revalidate_selected(&old),NativeError::StaleHost);
 let changed=fresh_capture(&g,&f,"after-replace",&expected);
 let u=history(&o,&s,HistoryCommand::Undo);assert_eq!(u.text,TEXT);assert_eq!(u.last_origin,"undo:agent");assert_eq!(u.revision,rev+2);
 enabled(&current(&b),CommandId::Redo,true);ncode(g.revalidate_selected(&changed),NativeError::StaleHost);
 let undone=fresh_capture(&g,&f,"after-undo",TEXT);
 let d=history(&o,&s,HistoryCommand::Redo);assert_eq!(d.text,expected);assert_eq!(d.last_origin,"redo:agent");assert_eq!(d.revision,rev+3);
 ncode(g.revalidate_selected(&undone),NativeError::StaleHost);fresh_capture(&g,&f,"after-redo",&expected);
 assert_eq!(baseline(&o),base);assert_eq!(fs::read(f.root.join(ID)).unwrap(),TEXT.as_bytes());assert_eq!(Arc::strong_count(&o),1);
 done("ma01","retained_ReplaceApply_single_shared_Undo_Redo_fresh_native_capture_and_original_disk");
}
#[test]
fn main_admission_dirty_capture_explicit_save(){
 let f=Fixture::new("ma02",false);let o=f.owner();let g=RuntimeNativeInputGate::new(&o);let b=RuntimeCommandObservationBridge::new(&o).unwrap();
 let s=RuntimeHistoryCommands::new(&o).unwrap();let clean=fresh_capture(&g,&f,"clean",TEXT);let text=TEXT.replacen("needle","dirty 日本語",1);
 edit(&o,&text);assert!(doc(&o).dirty);ncode(g.revalidate_selected(&clean),NativeError::StaleHost);
 let dirty=fresh_capture(&g,&f,"dirty",&text);assert_eq!(dirty.raw_files()[0].raw_bytes,TEXT.as_bytes());assert_eq!(fs::read(f.root.join(ID)).unwrap(),TEXT.as_bytes());
 assert!(baseline(&o).successful_save_ack().is_none());let revision=doc(&o).revision;let lease=b.lease().unwrap();
 ok(send(&o,Request::SaveDocument{document_id:ID.into(),expected_revision:revision},"agent"));
 assert_eq!(doc(&o).revision,revision);assert!(!doc(&o).dirty);assert_eq!(fs::read(f.root.join(ID)).unwrap(),text.as_bytes());
 let saved=baseline(&o);assert!(saved.successful_save_ack().is_some());assert!(saved.qualified_vfs_baseline().is_some());
 code(b.observe(&lease,host()),"stale_snapshot");ncode(g.revalidate_selected(&dirty),NativeError::StaleHost);
 let c=fresh_capture(&g,&f,"saved",&text);assert_eq!(c.raw_files()[0].raw_bytes,text.as_bytes());enabled(&current(&b),CommandId::Undo,true);
 let u=history(&o,&s,HistoryCommand::Undo);assert_eq!(u.text,TEXT);assert!(u.dirty);fresh_capture(&g,&f,"undo-after-save",TEXT);
 assert_eq!(fs::read(f.root.join(ID)).unwrap(),text.as_bytes());assert_eq!(baseline(&o),saved);
 done("ma02","dirty_overlay_actual_native_bytes_explicit_complete_Save_ACK_then_shared_Undo_preserves_diskbaseline");
}
#[test]
fn main_admission_composition_refusal_consumption(){
 let f=Fixture::new("ma03",false);let o=f.owner();let text=TEXT.replacen("needle","draft needle",1);edit(&o,&text);
 let h=context(&o);let history=RuntimeHistoryCommands::new(&o).unwrap();let mut ticket=admit(&history,HistoryCommand::Undo,h);
 let g=RuntimeNativeInputGate::new(&o);let native=plan(&g);let outline=RuntimeOutlineService::new(&o);let frame=outline.capture().unwrap();
 let(bound,ack,display)=bind(&outline,&frame,"composed-result");
 ok(send(&o,Request::BeginComposition{document_id:ID.into(),expected_revision:doc(&o).revision},"user"));let during=state(&o,&f);
 code(apply(&history,&mut ticket,h),"composition_active");used(&history,&mut ticket,h);
 code(outline.commit_section_replace(bound,ack,&display,"agent"),"composition_active");
 ncode(g.revalidate_selected(&native),NativeError::StaleHost);assert_eq!(state(&o,&f),during);
 ok(send(&o,Request::EndComposition{document_id:ID.into(),expected_revision:doc(&o).revision,edits:vec![]},"user"));
 let after=state(&o,&f);used(&history,&mut ticket,context(&o));assert_eq!(state(&o,&f),after);
 let wanted=text.replacen("needle","composed-result",1);assert_eq!(replace(&o,"composed-result"),wanted);
 fresh_capture(&g,&f,"fresh-after-end",&wanted);assert_eq!(fs::read(f.root.join(ID)).unwrap(),TEXT.as_bytes());
 done("ma03","genuine_user_native_composition_refuses_and_consumes_both_bound_paths_fresh_plan_required");
}
#[test]
fn main_admission_observer_history_pending_failure(){
 for mode in [1u8,2u8]{
  let f=Fixture::new(if mode==1{"ma04-definite"}else{"ma04-uncertain"},false);
  let armed=Arc::new(AtomicU8::new(0));let fired=Arc::new(AtomicUsize::new(0));let phases=Arc::new(AtomicUsize::new(0));
  let o=f.recoverable(Fault{armed:armed.clone(),fired:fired.clone(),phases:phases.clone()});
  let text=TEXT.replacen("needle","pending😀",1);edit(&o,&text);
  let g=RuntimeNativeInputGate::new(&o);let native=fresh_capture(&g,&f,"before",&text);let b=RuntimeCommandObservationBridge::new(&o).unwrap();
  let s=RuntimeHistoryCommands::new(&o).unwrap();let lease=b.lease().unwrap();let before=state(&o,&f);let stored=tree(&f.recovery);
  let observed=b.observe(&lease,host()).unwrap();enabled(&observed,CommandId::Undo,true);
  assert!(matches!(observed.build_phase,Fact::Unknown));assert!(matches!(command(&observed,CommandId::Build),CommandObservation::Unknown(UnknownReason::BuildState)));
  assert_eq!(state(&o,&f),before);assert_eq!(tree(&f.recovery),stored);
  let unknown=HostView{focus:Fact::Unknown,..host()};
  assert!(matches!(command(&b.observe(&lease,unknown).unwrap(),CommandId::Undo),CommandObservation::Unknown(UnknownReason::HostFocus)));
  let h=context(&o);let mut first=admit(&s,HistoryCommand::Undo,h);let mut pending=admit(&s,HistoryCommand::Undo,h);
  let seq=o.lock().unwrap().workspace.recovery_status().sequence;armed.store(mode,Ordering::SeqCst);
  code(apply(&s,&mut first,h),if mode==1{"recovery_io"}else{"recovery_commit_uncertain"});used(&s,&mut first,h);
  assert_eq!(fired.load(Ordering::SeqCst),1);assert_eq!(state(&o,&f),before);
  let status=o.lock().unwrap().workspace.recovery_status();
  if mode==1{assert!(!status.blocked);assert_eq!(status.sequence,seq);}else{assert!(status.blocked);assert!(status.sequence>seq);assert_ne!(tree(&f.recovery),stored);}
  let refusal=if mode==1{HistoryRecoveryRefusal::RecoveryError}else{HistoryRecoveryRefusal::RecoveryBlocked};
  assert_eq!(command(&b.observe(&lease,host()).unwrap(),CommandId::Undo),CommandObservation::Refused(refusal));
  let after_storage=tree(&f.recovery);let count=phases.load(Ordering::SeqCst);
  code(apply(&s,&mut pending,h),if mode==1{"history_recovery_error"}else{"recovery_commit_uncertain"});used(&s,&mut pending,h);
  code(s.admit(HistoryCommand::Undo,h),if mode==1{"history_recovery_error"}else{"recovery_commit_uncertain"});
  unchanged(&g,&native);capture(&g,&native,&f.target("readonly-after-refusal"),&f.raw(&text));
  assert_eq!(state(&o,&f),before);assert_eq!(tree(&f.recovery),after_storage);assert_eq!(phases.load(Ordering::SeqCst),count);
  assert!(baseline(&o).successful_save_ack().is_none());assert!(o.lock().unwrap().compiler.is_none());assert_eq!(Arc::strong_count(&o),1);
 }
 done("ma04","observation_unknown_pending_ticket_definite_error_and_uncertain_advanced_blocked_storage_distinct_no_write_grant");
}
#[test]
fn main_admission_stale_foreign_aba_preservation(){
 let f=Fixture::new("ma05",false);let o=f.owner();let text=TEXT.replacen("needle","ABA needle",1);edit(&o,&text);
 let s=RuntimeHistoryCommands::new(&o).unwrap();let b=RuntimeCommandObservationBridge::new(&o).unwrap();let g=RuntimeNativeInputGate::new(&o);
 let old=plan(&g);let lease=b.lease().unwrap();let h=context(&o);let mut stale=admit(&s,HistoryCommand::Undo,h);
 let a=RuntimeAnalysisGate::new(&o);let analysis=a.capture().unwrap();let outline=RuntimeOutlineService::new(&o);let frame=outline.capture().unwrap();let(bound,ack,display)=bind(&outline,&frame,"stale");
 let revision=doc(&o).revision;edit(&o,&text.replacen("needle","temporary",1));assert_eq!(history(&o,&s,HistoryCommand::Undo).text,text);
 assert!(doc(&o).revision>revision);let after=state(&o,&f);
 code(apply(&s,&mut stale,context(&o)),"stale_snapshot");used(&s,&mut stale,context(&o));
 code(b.observe(&lease,host()),"stale_snapshot");code(a.revalidate(&analysis),"stale_analysis_snapshot");
 code(outline.commit_section_replace(bound,ack,&display,"agent"),"stale_analysis_snapshot");
 ncode(g.revalidate_selected(&old),NativeError::StaleHost);assert_eq!(state(&o,&f),after);
 let foreign=f.owner();let fs=RuntimeHistoryCommands::new(&foreign).unwrap();let fb=RuntimeCommandObservationBridge::new(&foreign).unwrap();let fg=RuntimeNativeInputGate::new(&foreign);
 let h=context(&o);let mut t=admit(&s,HistoryCommand::Undo,h);let current_native=plan(&g);let current_lease=b.lease().unwrap();let other=state(&foreign,&f);
 code(apply(&fs,&mut t,context(&foreign)),"history_owner_mismatch");used(&s,&mut t,h);
 code(fb.observe(&current_lease,host()),"runtime_observation_owner_mismatch");ncode(fg.revalidate_selected(&current_native),NativeError::ForeignOwner);
 assert_eq!(state(&o,&f),after);assert_eq!(state(&foreign,&f),other);drop(foreign);
 let mut t=admit(&s,HistoryCommand::Undo,h);let changed=TrustedHistoryContext{host_generation:Fact::Known(74),..h};
 code(apply(&s,&mut t,changed),"history_host_generation_changed");used(&s,&mut t,h);assert_eq!(state(&o,&f),after);
 let mut t=admit(&s,HistoryCommand::Undo,h);let held=o.lock().unwrap();
 code(apply(&s,&mut t,h),"runtime_busy");used(&s,&mut t,h);ncode(g.revalidate_selected(&current_native),NativeError::Busy);
 code(b.observe(&current_lease,host()),"runtime_busy");drop(held);assert_eq!(state(&o,&f),after);
 let mut t=admit(&s,HistoryCommand::Undo,h);let disk=fs::read(f.root.join(ID)).unwrap();let weak=Arc::downgrade(&o);assert_eq!(Arc::strong_count(&o),1);drop(o);assert!(weak.upgrade().is_none());
 code(apply(&s,&mut t,h),"runtime_unavailable");used(&s,&mut t,h);ncode(g.revalidate_selected(&current_native),NativeError::Unavailable);
 assert_eq!(fs::read(f.root.join(ID)).unwrap(),disk);
 done("ma05","same_byte_ABA_stale_foreign_owner_host_generation_nonblocking_contention_Weak_teardown_state_preserved");
}
#[test]
fn main_admission_bom_crlf_unicode_save_history(){
 let f=Fixture::new("ma06",true);let o=f.owner();let g=RuntimeNativeInputGate::new(&o);let s=RuntimeHistoryCommands::new(&o).unwrap();
 let b=RuntimeCommandObservationBridge::new(&o).unwrap();let original=doc(&o);
 assert_eq!(original.text,TEXT);assert!(original.bom);assert_eq!(original.line_ending,LineEnding::Crlf);
 assert!(original.text.contains('\u{feff}')&&original.text.contains("e\u{301}"));let base=baseline(&o);let before=state(&o,&f);
 let bad=send(&o,Request::ApplyEdits{document_id:ID.into(),expected_revision:original.revision,
  edits:vec![TextEdit{start:Position{line:1,character:1},end:Position{line:1,character:1},text:"invalid".into()}]},"agent");
 assert!(!bad.ok);assert_eq!(bad.error.unwrap().code,"invalid_position");assert_eq!(state(&o,&f),before);
 let expected=TEXT.replacen("needle","新🚀 e\u{301}",1);assert_eq!(replace(&o,"新🚀 e\u{301}"),expected);
 let p=fresh_capture(&g,&f,"dirty-encoded",&expected);assert_eq!(p.raw_files()[0].raw_bytes,physical(TEXT));
 assert_eq!(fs::read(f.root.join(ID)).unwrap(),physical(TEXT));assert_eq!(baseline(&o),base);
 let revision=doc(&o).revision;ok(send(&o,Request::SaveDocument{document_id:ID.into(),expected_revision:revision},"agent"));
 let saved=baseline(&o);assert!(saved.successful_save_ack().is_some());assert_eq!(fs::read(f.root.join(ID)).unwrap(),physical(&expected));
 ncode(g.revalidate_selected(&p),NativeError::StaleHost);fresh_capture(&g,&f,"saved-encoded",&expected);
 let u=history(&o,&s,HistoryCommand::Undo);assert_eq!(u.text,TEXT);assert!(u.bom&&u.dirty);assert_eq!(u.line_ending,LineEnding::Crlf);assert_eq!(u.last_origin,"undo:agent");
 fresh_capture(&g,&f,"undo-encoded",TEXT);assert_eq!(baseline(&o),saved);assert_eq!(fs::read(f.root.join(ID)).unwrap(),physical(&expected));
 let redo=history(&o,&s,HistoryCommand::Redo);assert_eq!(redo.text,expected);assert!(redo.bom&&!redo.dirty);assert_eq!(redo.line_ending,LineEnding::Crlf);assert_eq!(redo.last_origin,"redo:agent");
 assert!(redo.revision>u.revision);fresh_capture(&g,&f,"redo-encoded",&expected);enabled(&current(&b),CommandId::Undo,true);
 assert_eq!(baseline(&o),saved);assert_eq!(fs::read(f.root.join(ID)).unwrap(),physical(&expected));
 done("ma06","actual_UTF16_surrogate_refusal_logical_FEFF_combining_astral_physical_BOMCRLF_explicit_Save_Undo_Redo_baseline");
}
