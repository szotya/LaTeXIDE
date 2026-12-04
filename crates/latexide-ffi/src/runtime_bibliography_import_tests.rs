//! Eight first combined Runtime binder methods, never old component replay.
use super::{Runtime,RuntimeBibImportService as Service,RuntimeImportToken,Error};
use latexide_core::{Workspace,Position,TextEdit,CapturedSaveBaselines,LineEnding,
    contracts::WorkspaceSnapshot,recovery::durable::raw_digest,
    services::bibliography::{import_plan::{ImportPlanLimits as Limits,PlanError,PlanRefusal,PlanKind},import_preview::ImportRefusal as PreviewRefusal},
    workspace_bibliography_import::{ImportPreconditions,ImportError as CoreImportError,ImportRefusal as CoreRefusal}};
use latexide_protocol::Request;
use std::{cell::Cell,fs,io::Write,os::unix::fs::MetadataExt,path::{Path,PathBuf},sync::{Arc,Mutex},time::{Duration,Instant}};
unsafe extern "C" {fn getppid()->i32;fn getuid()->u32;}
const BUILD:Option<&str>=option_env!("P12_RUNTIME_IMPORT_BUILD_NONCE");
const SOURCE:Option<&str>=option_env!("P12_RUNTIME_IMPORT_SOURCE_SHA256");
const OLD:&str="@book{old,title={Original}}";
const NEW:&str="@book{new,title={Incoming}}";
type Owner=Arc<Mutex<Runtime>>;
type Disk=Vec<(String,bool,u32,u32,(u64,u64),u64,u64,i64,i64,i64,i64,Vec<u8>)>;
fn disk(root:&Path)->Disk {
    fn walk(root:&Path,at:&Path,rows:&mut Disk) {
        let mut paths=fs::read_dir(at).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();paths.sort();
        for path in paths {let m=fs::symlink_metadata(&path).unwrap();assert!(!m.file_type().is_symlink());assert!(m.is_dir()||m.is_file());assert_eq!(m.uid(),unsafe{getuid()});let name=path.strip_prefix(root).unwrap().to_str().unwrap().to_owned();let raw=if m.is_file(){fs::read(&path).unwrap()}else{vec![]};
            if name.starts_with(".latexide/"){assert!(name==".latexide/recovery"||name.starts_with(".latexide/recovery/")||name==".latexide/recovery-project-id");}
            if name==".latexide/recovery-project-id"{assert_eq!(m.mode()&0o777,0o600);assert_eq!(m.nlink(),1);assert_eq!(raw.len(),64);assert!(raw.iter().all(u8::is_ascii_hexdigit));}
            rows.push((name,m.is_dir(),m.mode()&0o7777,m.uid(),(m.dev(),m.ino()),m.nlink(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec(),raw));if m.is_dir(){walk(root,&path,rows);}}
    }
    let mut rows=vec![];walk(root,root,&mut rows);rows
}
#[derive(Debug,PartialEq)]
struct Facts {memory:WorkspaceSnapshot,baselines:Vec<CapturedSaveBaselines>,public:serde_json::Value,source:Disk,recovery:Disk,extra_recovery:Disk}
struct Fixture {project:PathBuf,evidence:PathBuf,extra:PathBuf,logical:String,sequence:Cell<usize>}
impl Fixture {
    fn new(label:&str,bytes:&[u8],logical:&str)->Self {
        let admitted=crate::runtime_import_compose_tests::maintained_entry::admit("P12_RUNTIME_IMPORT",BUILD,SOURCE,raw_digest(include_bytes!("runtime_bibliography_import_tests.rs")));let base=admitted.root;
        let root=base.join(label);fs::create_dir(&root).unwrap();let project=root.join("project");let evidence=root.join("evidence");for path in [&project,&evidence]{fs::create_dir(path).unwrap();}
        fs::write(project.join("refs.bib"),bytes).unwrap();fs::write(project.join("main.tex"),"\\cite{old}\n").unwrap();fs::write(project.join("notes.tex"),"note").unwrap();fs::write(project.join("closed.tex"),"diskA").unwrap();
        Self{project,evidence,extra:root.join("generation-recovery"),logical:logical.into(),sequence:Cell::new(0)}
    }
    fn owner(&self)->Owner {let mut r=Runtime::open_project(self.project.clone()).unwrap();assert!(r.workspace.recovery_status().enabled&&!r.workspace.recovery_status().blocked&&r.workspace.recovery_status().last_error.is_none());for id in ["refs.bib","main.tex","notes.tex"]{r.workspace.open_document(id).unwrap();}assert_eq!(r.workspace.snapshot("refs.bib").unwrap().text,self.logical);assert!(disk(&self.project).iter().any(|r|r.0.ends_with("runtime-state.bin")&&r.11.contains(&0)));Arc::new(Mutex::new(r))}
    fn record(&self,name:&str,value:&impl std::fmt::Debug){let mut f=fs::OpenOptions::new().create_new(true).write(true).open(self.evidence.join(name)).unwrap();f.write_all(format!("{value:#?}").as_bytes()).unwrap();}
    fn readonly<T>(&self,o:&Owner,label:&str,op:impl FnOnce()->T)->T {let n=self.sequence.get();self.sequence.set(n+1);let before=facts(o,self);self.record(&format!("{n:03}-{label}-before"),&before);let result=op();let after=facts(o,self);self.record(&format!("{n:03}-{label}-after"),&after);assert_eq!(before,after,"readonly/refusal/noop mutated actual Runtime or storage");result}
    fn changed(&self,label:&str,before:&Facts,o:&Owner){let after=facts(o,self);assert_eq!(before.source,after.source,"source Save must stay0");assert_eq!(before.baselines,after.baselines);assert_ne!(before.memory,after.memory);assert_ne!(before.recovery,after.recovery,"normal Core persistence must be real");self.record(&format!("{label}-before"),before);self.record(&format!("{label}-after"),&after);}
    fn close(&self,o:Owner){assert_eq!(Arc::strong_count(&o),1);let before=disk(&self.project);let weak=Arc::downgrade(&o);drop(o);assert!(weak.upgrade().is_none());assert_eq!(before,disk(&self.project));}
}
fn facts(o:&Owner,f:&Fixture)->Facts {let r=o.lock().unwrap();let memory=r.workspace.transaction_snapshot().unwrap();let baselines=r.workspace.snapshots().iter().map(|d|r.workspace.save_baselines_for_capture(&memory,&d.id).unwrap()).collect();let all=disk(&f.project);let (recovery,source)=all.into_iter().partition(|r|r.0==".latexide/recovery"||r.0.starts_with(".latexide/recovery/"));Facts{memory,baselines,public:serde_json::json!({"documents":r.workspace.snapshots(),"undo":r.workspace.can_undo(),"redo":r.workspace.can_redo(),"recovery":r.workspace.recovery_status(),"composition":r.composition,"session":r.session_descriptor,"compiler":r.compiler.as_ref().map(|c|(&c.path,&c.cache,&c.output,c.timeout)),"builds":r.build_revisions}),source,recovery,extra_recovery:if f.extra.exists(){disk(&f.extra)}else{vec![]}}}
struct Pins {revision:u64,target:String,incoming:String}
impl Pins {fn new(revision:u64,logical:&str,incoming:&str)->Self{Self{revision,target:raw_digest(logical.as_bytes()),incoming:raw_digest(incoming.as_bytes())}}fn request<'a>(&'a self,keys:&'a[&'a str])->ImportPreconditions<'a>{ImportPreconditions{document_id:"refs.bib",acknowledged_revision:self.revision,target_sha256:&self.target,incoming_sha256:&self.incoming,selection:keys}}}
fn prepared(f:&Fixture,o:&Owner,s:&Service,logical:&str,incoming:&str,keys:&[&str])->RuntimeImportToken {let d=o.lock().unwrap().workspace.snapshot("refs.bib").unwrap();assert_eq!(d.text,logical);let p=Pins::new(d.revision,logical,incoming);f.readonly(o,"prepare",||s.prepare(incoming,p.request(keys),Limits::default())).unwrap()}
fn runtime_code<T>(value:Result<T,Error>,expected:&str){match value{Err(Error::Runtime(e))=>assert_eq!(e.code,expected),_=>panic!("expected Runtime refusal {expected}")}}
fn core_plan<T>(value:Result<T,Error>,predicate:impl FnOnce(&PlanError)->bool){match value{Err(Error::Core(CoreImportError::Plan(e)))=>assert!(predicate(&e),"wrong plan refusal {e:?}"),_=>panic!("expected Core plan refusal")}}
fn core_refusal<T>(value:Result<T,Error>,expected:CoreRefusal){match value{Err(Error::Core(CoreImportError::Refused(e)))=>assert_eq!(e,expected),_=>panic!("expected Core import refusal {expected:?}")}}
fn send(o:&Owner,request:Request){let reply=o.lock().unwrap().dispatch(request,"agent");assert!(reply.ok,"{:?}",reply.error);}
fn append(o:&Owner,id:&str,text:&str){let d=o.lock().unwrap().workspace.snapshot(id).unwrap();let mut end=Position{line:0,character:0};for c in d.text.chars(){if c=='\n'{end.line+=1;end.character=0}else{end.character+=c.len_utf16() as u32}}send(o,Request::ApplyEdits{document_id:id.into(),expected_revision:d.revision,edits:vec![TextEdit{start:end,end,text:text.into()}]});}
fn text(o:&Owner)->String{o.lock().unwrap().workspace.snapshot("refs.bib").unwrap().text}
fn done(name:&str){crate::runtime_import_compose_tests::maintained_entry::finish("P12_RUNTIME_IMPORT",name,"P12_RUNTIME_BINDER_DONE");}

#[test]fn rb01_readonly_preview_is_not_edit_authority(){
    let f=Fixture::new("readonly",OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);let t=prepared(&f,&o,&s,OLD,NEW,&["new"]);let original=f.readonly(&o,"preview",||s.preview(&t,NEW,&["new"])).unwrap();assert_eq!(original.plan.kind,PlanKind::Append);assert_eq!(original.document_id,"refs.bib");let mut copied=original.clone();copied.document_id="notes.tex".into();copied.logical_insertion=Some("forged".into());assert_eq!(f.readonly(&o,"preview-again",||s.preview(&t,NEW,&["new"])).unwrap(),original);assert_ne!(copied,original);assert!(!o.lock().unwrap().workspace.can_undo());f.close(o);done("rb01_readonly_preview_is_not_edit_authority");
}
#[test]fn rb02_exact_append_one_shared_undo_redo_and_source_save_zero(){
    let f=Fixture::new("append",OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);let mut t=prepared(&f,&o,&s,OLD,NEW,&["new"]);let before=facts(&o,&f);let ack=s.apply(&mut t,NEW,&["new"],"agent").unwrap();assert_eq!(ack.kind,PlanKind::Append);assert_eq!(ack.document.text,[OLD,"\n",NEW].concat());assert_eq!(ack.document.revision,2);assert!(t.is_consumed());{let r=o.lock().unwrap();assert!(r.workspace.can_undo()&&!r.workspace.can_redo());}send(&o,Request::Undo);assert_eq!(text(&o),OLD);{let r=o.lock().unwrap();assert!(!r.workspace.can_undo()&&r.workspace.can_redo());}send(&o,Request::Redo);assert_eq!(text(&o),[OLD,"\n",NEW].concat());f.changed("append-undo-redo",&before,&o);runtime_code(f.readonly(&o,"consumed",||s.apply(&mut t,NEW,&["new"],"agent")),"runtime_import_consumed");f.close(o);done("rb02_exact_append_one_shared_undo_redo_and_source_save_zero");
}
#[test]fn rb03_noop_preserves_existing_history_redo_and_recovery(){
    let f=Fixture::new("noop",OLD.as_bytes(),OLD);let o=f.owner();append(&o,"notes.tex"," plus");send(&o,Request::Undo);assert!(o.lock().unwrap().workspace.can_redo());let s=Service::new(&o);let mut t=prepared(&f,&o,&s,OLD,OLD,&["old"]);let ack=f.readonly(&o,"noop-apply",||s.apply(&mut t,OLD,&["old"],"agent")).unwrap();assert_eq!(ack.kind,PlanKind::Noop);assert_eq!(ack.document.revision,1);assert!(t.is_consumed());send(&o,Request::Redo);assert_eq!(o.lock().unwrap().workspace.snapshot("notes.tex").unwrap().text,"note plus");f.close(o);done("rb03_noop_preserves_existing_history_redo_and_recovery");
}
#[test]fn rb04_whole_conflict_duplicate_and_partial_nonmutation(){
    let f=Fixture::new("conflict",OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);append(&o,"notes.tex"," plus");send(&o,Request::Undo);
    for incoming in ["@book{new}\n@book{old,title={Conflict}}","@book{x,title={A}}\n@book{x,title={B}}","@book{new}\n@book{broken,title={unterminated"]{let p=Pins::new(1,OLD,incoming);core_plan(f.readonly(&o,"whole-refusal",||s.prepare(incoming,p.request(&["new"]),Limits::default())),|e|matches!(e,PlanError::Refused(PlanRefusal::ExistingConflict{..})|PlanError::Preview(PreviewRefusal::DuplicateKeys{..})|PlanError::Preview(PreviewRefusal::Malformed{..})));}
    f.close(o);done("rb04_whole_conflict_duplicate_and_partial_nonmutation");
}
#[test]fn rb05_revision_edit_undo_aba_full_capture_and_consumption(){
    for variant in ["revision","aba","membership","closed","unrelated"]{let f=Fixture::new(variant,OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);let mut t=prepared(&f,&o,&s,OLD,NEW,&["new"]);
        match variant{"revision"=>append(&o,"refs.bib","\n%later"),"aba"=>{append(&o,"refs.bib","\n%later");send(&o,Request::Undo);assert_eq!(text(&o),OLD);assert!(o.lock().unwrap().workspace.snapshot("refs.bib").unwrap().revision>1);},"membership"=>fs::write(f.project.join("added.bib"),"@book{added}").unwrap(),"closed"=>{let p=f.project.join("closed.tex");let m=fs::metadata(&p).unwrap();fs::write(&p,"diskB").unwrap();fs::File::options().write(true).open(p).unwrap().set_times(fs::FileTimes::new().set_modified(m.modified().unwrap())).unwrap();},"unrelated"=>append(&o,"notes.tex"," plus"),_=>unreachable!()}
        runtime_code(f.readonly(&o,"stale-capture",||s.apply(&mut t,NEW,&["new"],"agent")),"stale_analysis_snapshot");assert!(t.is_consumed());runtime_code(f.readonly(&o,"consumed-after-refusal",||s.apply(&mut t,NEW,&["new"],"agent")),"runtime_import_consumed");f.close(o);
    }done("rb05_revision_edit_undo_aba_full_capture_and_consumption");
}
#[test]fn rb06_workspace_generation_weak_teardown_and_foreign_owner(){
    let f=Fixture::new("generation",OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);let mut old=prepared(&f,&o,&s,OLD,NEW,&["new"]);
    // Controlled lifecycle replacement under the one authoritative Runtime,
    // with real recovery enabled on both generations; no alternate service store.
    {let mut r=o.lock().unwrap();let mut replacement=Workspace::open_recoverable(f.project.clone(),f.extra.clone()).unwrap();for id in ["refs.bib","main.tex","notes.tex"]{replacement.open_document(id).unwrap();}assert!(replacement.recovery_status().enabled);r.workspace=replacement;}
    assert_eq!(text(&o),OLD);assert_eq!(o.lock().unwrap().workspace.snapshot("refs.bib").unwrap().revision,1);runtime_code(f.readonly(&o,"workspace-generation",||s.apply(&mut old,NEW,&["new"],"agent")),"stale_analysis_snapshot");assert!(old.is_consumed());
    let mut gone=prepared(&f,&o,&s,OLD,NEW,&["new"]);let mut foreign=prepared(&f,&o,&s,OLD,NEW,&["new"]);let weak=Arc::downgrade(&o);f.close(o);assert!(weak.upgrade().is_none());let storage=disk(&f.project);runtime_code(s.apply(&mut gone,NEW,&["new"],"agent"),"runtime_unavailable");assert!(gone.is_consumed());assert_eq!(storage,disk(&f.project));let fresh=f.owner();let other=Service::new(&fresh);runtime_code(f.readonly(&fresh,"foreign-owner",||other.apply(&mut foreign,NEW,&["new"],"agent")),"runtime_analysis_owner_mismatch");assert!(foreign.is_consumed());f.close(fresh);done("rb06_workspace_generation_weak_teardown_and_foreign_owner");
}
#[test]fn rb07_unicode_raw_logical_feff_bom_crlf_exact_application(){
    let physical="\u{feff}\u{feff}% header 😀\r\n@book{old,title={Ő 😀}}";let logical="\u{feff}% header 😀\n@book{old,title={Ő 😀}}";let incoming="\u{feff}% 😀\r\n@book{new,title={β 😀}}\r\n";let f=Fixture::new("unicode",physical.as_bytes(),logical);let o=f.owner();let s=Service::new(&o);let mut t=prepared(&f,&o,&s,logical,incoming,&["new"]);let v=f.readonly(&o,"encoding-preview",||s.preview(&t,incoming,&["new"])).unwrap();assert!(v.bom);assert_eq!(v.line_ending,LineEnding::Crlf);assert_eq!(v.raw_insertion,Some(["\n",incoming].concat()));assert_eq!(v.logical_insertion,Some(["\n",incoming.replace("\r\n","\n").as_str()].concat()));let before=facts(&o,&f);let ack=s.apply(&mut t,incoming,&["new"],"agent").unwrap();assert!(ack.normalized_crlf&&ack.document.bom);assert_eq!(ack.document.line_ending,LineEnding::Crlf);assert_eq!(ack.document.text,[logical,"\n",incoming.replace("\r\n","\n").as_str()].concat());assert_eq!(fs::read(f.project.join("refs.bib")).unwrap(),physical.as_bytes());f.changed("unicode-apply",&before,&o);f.close(o);done("rb07_unicode_raw_logical_feff_bom_crlf_exact_application");
}
#[test]fn rb08_quota_and_late_core_context_composition_busy_refusals(){
    let f=Fixture::new("quota",OLD.as_bytes(),OLD);let o=f.owner();let s=Service::new(&o);let p=Pins::new(1,OLD,NEW);core_plan(f.readonly(&o,"quota",||s.prepare(NEW,p.request(&["new"]),Limits{max_append_bytes:1,..Limits::default()})),|e|matches!(e,PlanError::Refused(PlanRefusal::AppendQuota{..})));let huge="x".repeat(262145);let p=Pins::new(1,OLD,&huge);runtime_code(f.readonly(&o,"request-quota",||s.prepare(&huge,p.request(&["new"]),Limits::default())),"runtime_import_request_quota");
    let incoming="@book{a}\n@book{b}";let mut selected=prepared(&f,&o,&s,OLD,incoming,&["a"]);core_refusal(f.readonly(&o,"late-selection",||s.apply(&mut selected,incoming,&["b"],"agent")),CoreRefusal::SelectionMismatch);assert!(selected.is_consumed());
    let mut raw=prepared(&f,&o,&s,OLD,NEW,&["new"]);core_refusal(f.readonly(&o,"late-incoming",||s.apply(&mut raw,"@book{new,title={Replaced}}",&["new"],"agent")),CoreRefusal::IncomingHash);assert!(raw.is_consumed());
    let mut busy=prepared(&f,&o,&s,OLD,NEW,&["new"]);let before=facts(&o,&f);let guard=o.lock().unwrap();let start=Instant::now();runtime_code(s.apply(&mut busy,NEW,&["new"],"agent"),"runtime_busy");assert!(start.elapsed()<Duration::from_secs(1));drop(guard);assert_eq!(before,facts(&o,&f));f.record("busy-before",&before);f.record("busy-after",&facts(&o,&f));assert!(busy.is_consumed());
    let mut composed=prepared(&f,&o,&s,OLD,NEW,&["new"]);o.lock().unwrap().composition=Some("refs.bib".into());runtime_code(f.readonly(&o,"composition",||s.apply(&mut composed,NEW,&["new"],"agent")),"composition_active");assert!(composed.is_consumed());o.lock().unwrap().composition=None;
    let mut configured=prepared(&f,&o,&s,OLD,NEW,&["new"]);o.lock().unwrap().compiler=Some(crate::runtime::CompilerSettings{path:f.project.join("synthetic-compiler-not-run"),cache:f.project.join("cache-data-only"),output:f.project.join("output-data-only"),backend:latexide_build::Backend::Tectonic,timeout:Duration::from_secs(3)});runtime_code(f.readonly(&o,"changed-config",||s.apply(&mut configured,NEW,&["new"],"agent")),"stale_runtime_analysis");assert!(configured.is_consumed());f.close(o);done("rb08_quota_and_late_core_context_composition_busy_refusals");
}
