//! Six first composition workflows. Existing product APIs only; no Save.
use crate::runtime::{Runtime,bibliography::RuntimeCiteCompletion as Rename,
    bibliography::rename_preview::{RuntimeBibRenamePlan,RuntimeBibRenameError},
    bibliography::rename_preview::rename_apply::RuntimeBibRenameApply,
    bibliography_import::{RuntimeBibImportService as Import,RuntimeImportToken,Error as ImportError},
    bibliography_crossref_values::{RuntimeBibliographyCrossrefValues as Values,RuntimeCrossrefValueError}};
use latexide_core::{CapturedSaveBaselines,LineEnding,contracts::WorkspaceSnapshot,
    recovery::durable::raw_digest,workspace_bibliography_import::{ImportPreconditions,ImportError as CoreImportError},
    services::bibliography::{import_plan::{ImportPlanLimits,PlanKind,PlanError,PlanRefusal},key_rename::RenameSiteKind}};
use latexide_protocol::Request;
use std::{cell::Cell,fs,io::Write,os::unix::fs::MetadataExt,path::{Path,PathBuf},sync::{Arc,Mutex}};
unsafe extern "C" {fn getppid()->i32;fn getuid()->u32;}
const BUILD:Option<&str>=option_env!("P12_COMPOSE_BUILD_NONCE");
const SOURCE:Option<&str>=option_env!("P12_COMPOSE_SOURCE_SHA256");
const P:&str="@book{p,title={Parent}}";
const CHILD:&str="@book{child,crossref={p}}";
const RENAMED:&str="@book{renamed,crossref={p}}";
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
    let mut result=vec![];walk(root,root,&mut result);result
}
#[derive(Debug,PartialEq)]
struct Facts {memory:WorkspaceSnapshot,baselines:Vec<CapturedSaveBaselines>,documents:String,public:serde_json::Value,source:Disk,recovery:Disk}
struct Fixture {project:PathBuf,evidence:PathBuf,initial:Vec<(String,String)>,physical:bool,sequence:Cell<usize>}
impl Fixture {
    fn new(label:&str,files:&[(&str,&str)],physical:bool)->Self {
        let admitted=maintained_entry::admit("P12_COMPOSE",BUILD,SOURCE,raw_digest(include_bytes!("runtime_import_compose_tests.rs")));let root=admitted.root;
        let root=root.join(label);fs::create_dir(&root).unwrap();let project=root.join("project");let evidence=root.join("evidence");for p in [&project,&evidence]{fs::create_dir(p).unwrap();}
        for (name,text) in files {let mut raw=if physical{vec![0xef,0xbb,0xbf]}else{vec![]};raw.extend(if physical{text.replace('\n',"\r\n").into_bytes()}else{text.as_bytes().to_vec()});fs::write(project.join(name),raw).unwrap();}
        Self{project,evidence,initial:files.iter().map(|(p,t)|(p.to_string(),t.to_string())).collect(),physical,sequence:Cell::new(0)}
    }
    fn owner(&self)->Owner {let mut runtime=Runtime::open_project(self.project.clone()).unwrap();let status=runtime.workspace.recovery_status();assert!(status.enabled&&!status.blocked&&status.last_error.is_none());for (id,text) in &self.initial{assert_eq!(runtime.workspace.open_document(id).unwrap().text,*text);}assert!(disk(&self.project).iter().any(|r|r.0.ends_with("runtime-state.bin")&&r.11.contains(&0)));Arc::new(Mutex::new(runtime))}
    fn record(&self,label:&str,value:&impl std::fmt::Debug) {let n=self.sequence.get();self.sequence.set(n+1);let mut f=fs::OpenOptions::new().create_new(true).write(true).open(self.evidence.join(format!("{n:03}-{label}"))).unwrap();f.write_all(format!("{value:#?}").as_bytes()).unwrap();}
    fn readonly<T>(&self,o:&Owner,label:&str,op:impl FnOnce()->T)->T {let before=facts(self,o);self.record(&format!("{label}-before"),&before);let result=op();let after=facts(self,o);self.record(&format!("{label}-after"),&after);assert_eq!(before,after,"read/refusal/noop changed full observed state");result}
    fn changed(&self,o:&Owner,label:&str,op:impl FnOnce()) {let before=facts(self,o);self.record(&format!("{label}-before"),&before);op();let after=facts(self,o);assert_eq!(before.source,after.source,"SourceSave must stay0");assert_eq!(before.baselines,after.baselines);assert_ne!(before.memory,after.memory);assert_ne!(before.recovery,after.recovery,"normal recovery persist must be real");self.record(&format!("{label}-after"),&after);}
    fn exact(&self,o:&Owner,expected:&[(&str,&str,u64)],undo:bool,redo:bool) {let r=o.lock().unwrap();let docs=r.workspace.snapshots();assert_eq!(docs.len(),expected.len());for (id,text,revision) in expected{let d=docs.iter().find(|d|d.id==*id).unwrap();assert_eq!(d.text,*text);assert_eq!(d.revision,*revision);assert_eq!(d.bom,self.physical);assert_eq!(d.line_ending,if self.physical{LineEnding::Crlf}else{LineEnding::Lf});let original=&self.initial.iter().find(|(n,_)|n==id).unwrap().1;assert_eq!(d.dirty,d.text!=*original);}assert_eq!(r.workspace.can_undo(),undo);assert_eq!(r.workspace.can_redo(),redo);}
    fn close(&self,o:Owner){assert_eq!(Arc::strong_count(&o),1);let before=disk(&self.project);let weak=Arc::downgrade(&o);drop(o);assert!(weak.upgrade().is_none());assert_eq!(before,disk(&self.project));}
}
fn facts(f:&Fixture,o:&Owner)->Facts {let mut r=o.lock().unwrap();let memory=r.workspace.transaction_snapshot().unwrap();let baselines=r.workspace.snapshots().iter().map(|d|r.workspace.save_baselines_for_capture(&memory,&d.id).unwrap()).collect();let documents=format!("{:?}",r.workspace.snapshots());let public=r.dispatch(Request::WorkspaceInfo,"observer");assert!(public.ok);let all=disk(&f.project);let (recovery,source)=all.into_iter().partition(|r|r.0==".latexide/recovery"||r.0.starts_with(".latexide/recovery/"));Facts{memory,baselines,documents,public:serde_json::to_value(public).unwrap(),source,recovery}}
fn imported(f:&Fixture,o:&Owner,id:&str,incoming:&str,keys:&[&str],expected:&str) {let s=Import::new(o);let d=o.lock().unwrap().workspace.snapshot(id).unwrap();let target=raw_digest(d.text.as_bytes());let hash=raw_digest(incoming.as_bytes());let mut token=f.readonly(o,"import-prepare",||s.prepare(incoming,ImportPreconditions{document_id:id,acknowledged_revision:d.revision,target_sha256:&target,incoming_sha256:&hash,selection:keys},ImportPlanLimits::default())).unwrap();let preview=f.readonly(o,"import-preview",||s.preview(&token,incoming,keys)).unwrap();assert_eq!(preview.plan.kind,PlanKind::Append);assert_eq!([d.text.as_str(),preview.logical_insertion.as_ref().unwrap()].concat(),expected);f.changed(o,"import-apply",||{let ack=s.apply(&mut token,incoming,keys,"compose:import").unwrap();assert_eq!(ack.kind,PlanKind::Append);assert_eq!(ack.document.text,expected);assert_eq!(ack.document.revision,d.revision+1);});assert!(token.is_consumed());}
fn preview(f:&Fixture,o:&Owner,old:&str,new:&str,sites:usize)->(Rename,RuntimeBibRenamePlan) {let s=Rename::new(o);let p=f.readonly(o,"rename-preview",||s.preview_bib_rename(old,new)).unwrap();assert_eq!(p.edits().len(),sites);assert_eq!(p.edits().iter().filter(|e|e.kind==RenameSiteKind::Declaration).count(),1);(s,p)}
fn apply_rename(f:&Fixture,o:&Owner,s:&Rename,p:RuntimeBibRenamePlan,sites:usize)->u64 {let mut t=f.readonly(o,"rename-prepare",||s.prepare_bib_rename_apply(p)).unwrap();let mut group=0;f.changed(o,"rename-apply",||{let docs=s.apply_bib_rename(&mut t,"compose:rename").unwrap();assert_eq!(docs.len(),sites);group=docs[0].transaction_id;assert!(group>0);assert!(docs.iter().all(|d|d.transaction_id==group&&d.last_origin=="compose:rename"));});assert!(t.is_consumed());group}
fn send(o:&Owner,request:Request){let reply=o.lock().unwrap().dispatch(request,"user");assert!(reply.ok,"{:?}",reply.error);}
fn history(f:&Fixture,o:&Owner,undo:bool) {f.changed(o,if undo{"Undo"}else{"Redo"},||send(o,if undo{Request::Undo}else{Request::Redo}));}
fn group(o:&Owner,ids:&[&str],transaction:u64,origin:&str){let r=o.lock().unwrap();for id in ids{let d=r.workspace.snapshot(id).unwrap();assert_eq!(d.transaction_id,transaction);assert_eq!(d.last_origin,origin);}}
fn value(f:&Fixture,o:&Owner,key:&str,parent_doc:&str,child_doc:&str) {let v=Values::new(o);let c=f.readonly(o,"value-prepare",||v.prepare(key,"title")).unwrap();let data=f.readonly(o,"value-observe",||v.observe(&c)).unwrap();assert_eq!(data.child.key,key);assert_eq!(data.child.anchor.document_id,child_doc);assert_eq!(data.origin.key,"p");assert_eq!(data.origin.anchor.document_id,parent_doc);assert_eq!(data.raw_value,"{Parent}");assert_eq!(data.cooked_value,"Parent");assert_eq!(data.path.len(),1);assert_eq!(data.path[0].parent_key_raw,"{p}");let snapshot=f.readonly(o,"value-source",||v.source_snapshot(&c).cloned()).unwrap();for a in [&data.child.anchor,&data.origin.anchor,&data.value_anchor,&data.content_anchor,&data.path[0].crossref_anchor,&data.path[0].parent_key_anchor]{a.validate_in(&snapshot).unwrap();let file=snapshot.files.iter().find(|d|d.path==a.document_id).unwrap();assert_eq!(a.revision,file.revision);assert_eq!(a.content_sha256,file.content_sha256);}let file=snapshot.files.iter().find(|x|x.path==data.value_anchor.document_id).unwrap();let units=std::str::from_utf8(&file.utf8).unwrap().encode_utf16().collect::<Vec<_>>();let a=&data.value_anchor;assert_eq!(String::from_utf16(&units[a.range.start as usize..(a.range.start+a.range.length) as usize]).unwrap(),"{Parent}");f.record("value-provenance",&data);}
fn rename_code<T>(result:Result<T,RuntimeBibRenameError>,expected:&str) {match result{Err(RuntimeBibRenameError::Runtime(e))=>assert_eq!(e.code,expected),_=>panic!("expected rename refusal {expected}")}}
fn done(name:&str){maintained_entry::finish("P12_COMPOSE",name,"P12_COMPOSE_DONE");}

#[test]
fn rc01_import_rename_current_value_two_transactions_shared_undo_redo(){
    let f=Fixture::new("rc01",&[("refs.bib",P),("main.tex","\\cite{child}\n")],false);let o=f.owner();let imported_text=format!("{P}\n{CHILD}");let renamed_text=format!("{P}\n{RENAMED}");imported(&f,&o,"refs.bib",CHILD,&["child"],&imported_text);let import_group=o.lock().unwrap().workspace.snapshot("refs.bib").unwrap().transaction_id;
    let values=Values::new(&o);let old=f.readonly(&o,"old-value-prepare",||values.prepare("child","title")).unwrap();value(&f,&o,"child","refs.bib","refs.bib");let (s,p)=preview(&f,&o,"child","renamed",2);let rg=apply_rename(&f,&o,&s,p,2);assert_ne!(rg,import_group);f.exact(&o,&[("refs.bib",&renamed_text,3),("main.tex","\\cite{renamed}\n",2)],true,false);value(&f,&o,"renamed","refs.bib","refs.bib");match f.readonly(&o,"stale-old-value",||values.observe(&old)){Err(RuntimeCrossrefValueError::Runtime(e))=>assert_eq!(e.code,"stale_analysis_snapshot"),_=>panic!("old value must be stale")}
    history(&f,&o,true);f.exact(&o,&[("refs.bib",&imported_text,4),("main.tex","\\cite{child}\n",3)],true,true);group(&o,&["refs.bib","main.tex"],rg,"undo:compose:rename");value(&f,&o,"child","refs.bib","refs.bib");history(&f,&o,true);f.exact(&o,&[("refs.bib",P,5),("main.tex","\\cite{child}\n",3)],false,true);group(&o,&["refs.bib"],import_group,"undo:compose:import");history(&f,&o,false);f.exact(&o,&[("refs.bib",&imported_text,6),("main.tex","\\cite{child}\n",3)],true,true);group(&o,&["refs.bib"],import_group,"redo:compose:import");history(&f,&o,false);f.exact(&o,&[("refs.bib",&renamed_text,7),("main.tex","\\cite{renamed}\n",4)],true,false);group(&o,&["refs.bib","main.tex"],rg,"redo:compose:rename");value(&f,&o,"renamed","refs.bib","refs.bib");f.close(o);done("rc01_import_rename_current_value_two_transactions_shared_undo_redo");
}
#[test]
fn rc02_import_nonbmp_logical_feff_physical_bom_crlf_rename_ranges(){
    const BASE:&str="\u{feff}😀\n@book{p,title={P}}\n";const IN:&str="\u{feff}%in😀\r\n@book{réf𝒜,crossref={p}}\r\n";const LOG:&str="\u{feff}%in😀\n@book{réf𝒜,crossref={p}}\n";
    let f=Fixture::new("rc02",&[("refs.bib",BASE),("main.tex","\u{feff}😀\n\\cite{réf𝒜}\n")],true);let o=f.owner();let old=format!("{BASE}{LOG}");let new=format!("{BASE}\u{feff}%in😀\n@book{{új𝒜,crossref={{p}}}}\n");imported(&f,&o,"refs.bib",IN,&["réf𝒜"],&old);let (s,p)=preview(&f,&o,"réf𝒜","új𝒜",2);for e in p.edits(){assert_eq!(e.source.range.length,5);assert_eq!(e.source.character,6);if e.source.document_id=="refs.bib"{assert_eq!(e.source.range.start,36);assert_eq!(e.source.line,3);assert_eq!(e.source.revision,Some(2));}else{assert_eq!(e.source.document_id,"main.tex");assert_eq!(e.source.range.start,10);assert_eq!(e.source.line,1);assert_eq!(e.source.revision,Some(1));}}f.record("literal-UTF16-ranges",&p.edits());apply_rename(&f,&o,&s,p,2);f.exact(&o,&[("refs.bib",&new,3),("main.tex","\u{feff}😀\n\\cite{új𝒜}\n",2)],true,false);history(&f,&o,true);f.exact(&o,&[("refs.bib",&old,4),("main.tex","\u{feff}😀\n\\cite{réf𝒜}\n",3)],true,true);history(&f,&o,true);f.exact(&o,&[("refs.bib",BASE,5),("main.tex","\u{feff}😀\n\\cite{réf𝒜}\n",3)],false,true);f.close(o);done("rc02_import_nonbmp_logical_feff_physical_bom_crlf_rename_ranges");
}
#[test]
fn rc03_noop_import_preserves_existing_rename_redo_branch(){
    let f=Fixture::new("rc03",&[("refs.bib",P),("main.tex","\\cite{p}\n")],false);let o=f.owner();let(s,p)=preview(&f,&o,"p","q",2);let rg=apply_rename(&f,&o,&s,p,2);history(&f,&o,true);f.exact(&o,&[("refs.bib",P,3),("main.tex","\\cite{p}\n",3)],false,true);let s=Import::new(&o);let h=raw_digest(P.as_bytes());let mut t=f.readonly(&o,"noop-prepare",||s.prepare(P,ImportPreconditions{document_id:"refs.bib",acknowledged_revision:3,target_sha256:&h,incoming_sha256:&h,selection:&["p"]},ImportPlanLimits::default())).unwrap();let d=f.readonly(&o,"noop-preview",||s.preview(&t,P,&["p"])).unwrap();assert_eq!(d.plan.kind,PlanKind::Noop);assert!(d.logical_insertion.is_none());let a=f.readonly(&o,"noop-apply",||s.apply(&mut t,P,&["p"],"compose:noop")).unwrap();assert_eq!(a.kind,PlanKind::Noop);assert!(t.is_consumed());history(&f,&o,false);f.exact(&o,&[("refs.bib","@book{q,title={Parent}}",4),("main.tex","\\cite{q}\n",4)],true,false);group(&o,&["refs.bib","main.tex"],rg,"redo:compose:rename");history(&f,&o,true);f.exact(&o,&[("refs.bib",P,5),("main.tex","\\cite{p}\n",5)],false,true);f.close(o);done("rc03_noop_import_preserves_existing_rename_redo_branch");
}
#[test]
fn rc04_conflict_import_nonmutation_then_explicit_valid_rename(){
    let f=Fixture::new("rc04",&[("refs.bib",P),("main.tex","\\cite{p}\n")],false);let o=f.owner();let s=Import::new(&o);let h=raw_digest(P.as_bytes());let bad="@book{p,title={COLLISION}}";let ih=raw_digest(bad.as_bytes());let result=f.readonly(&o,"whole-conflict",||s.prepare(bad,ImportPreconditions{document_id:"refs.bib",acknowledged_revision:1,target_sha256:&h,incoming_sha256:&ih,selection:&["p"]},ImportPlanLimits::default()));match result{Err(ImportError::Core(CoreImportError::Plan(PlanError::Refused(PlanRefusal::ExistingConflict{keys}))))=>assert_eq!(keys,vec!["p"]),_=>panic!("typed whole existing conflict required")};f.exact(&o,&[("refs.bib",P,1),("main.tex","\\cite{p}\n",1)],false,false);let (s,p)=preview(&f,&o,"p","q",2);apply_rename(&f,&o,&s,p,2);f.exact(&o,&[("refs.bib","@book{q,title={Parent}}",2),("main.tex","\\cite{q}\n",2)],true,false);history(&f,&o,true);f.exact(&o,&[("refs.bib",P,3),("main.tex","\\cite{p}\n",3)],false,true);f.close(o);done("rc04_conflict_import_nonmutation_then_explicit_valid_rename");
}
#[test]
fn rc05_two_bib_crossref_import_one_multidocument_rename_group(){
    let incoming="@book{child,crossref={p}}\n@book{sibling,crossref={p}}";let final_bib="%target\n@book{renamed,crossref={p}}\n@book{sibling,crossref={p}}";
    let f=Fixture::new("rc05",&[("refs.bib","%target\n"),("parents.bib",P),("main.tex","\\cite{child,sibling}\n"),("part.tex","\\autocite{child}\n")],false);let o=f.owner();let imported_bib=format!("%target\n{incoming}");imported(&f,&o,"refs.bib",incoming,&["child","sibling"],&imported_bib);let ig=o.lock().unwrap().workspace.snapshot("refs.bib").unwrap().transaction_id;value(&f,&o,"child","parents.bib","refs.bib");value(&f,&o,"sibling","parents.bib","refs.bib");let(s,p)=preview(&f,&o,"child","renamed",3);let rg=apply_rename(&f,&o,&s,p,3);assert_ne!(ig,rg);f.exact(&o,&[("refs.bib",final_bib,3),("parents.bib",P,1),("main.tex","\\cite{renamed,sibling}\n",2),("part.tex","\\autocite{renamed}\n",2)],true,false);group(&o,&["refs.bib","main.tex","part.tex"],rg,"compose:rename");value(&f,&o,"renamed","parents.bib","refs.bib");value(&f,&o,"sibling","parents.bib","refs.bib");history(&f,&o,true);f.exact(&o,&[("refs.bib",&imported_bib,4),("parents.bib",P,1),("main.tex","\\cite{child,sibling}\n",3),("part.tex","\\autocite{child}\n",3)],true,true);history(&f,&o,true);f.exact(&o,&[("refs.bib","%target\n",5),("parents.bib",P,1),("main.tex","\\cite{child,sibling}\n",3),("part.tex","\\autocite{child}\n",3)],false,true);history(&f,&o,false);history(&f,&o,false);f.exact(&o,&[("refs.bib",final_bib,7),("parents.bib",P,1),("main.tex","\\cite{renamed,sibling}\n",4),("part.tex","\\autocite{renamed}\n",4)],true,false);f.close(o);done("rc05_two_bib_crossref_import_one_multidocument_rename_group");
}
#[test]
fn rc06_import_stales_old_rename_token_then_explicit_fresh_preview(){
    let f=Fixture::new("rc06",&[("refs.bib",P),("main.tex","\\cite{p}\n")],false);let o=f.owner();let(s,p)=preview(&f,&o,"p","q",2);let mut old:RuntimeBibRenameApply=f.readonly(&o,"old-rename-prepare",||s.prepare_bib_rename_apply(p)).unwrap();let incoming="@book{added,title={New}}";let appended=format!("{P}\n{incoming}");imported(&f,&o,"refs.bib",incoming,&["added"],&appended);rename_code(f.readonly(&o,"old-rename-stale",||s.apply_bib_rename(&mut old,"compose:old")),"stale_snapshot");assert!(old.is_consumed());rename_code(f.readonly(&o,"old-rename-consumed",||s.apply_bib_rename(&mut old,"compose:old")),"runtime_bib_apply_consumed");f.exact(&o,&[("refs.bib",&appended,2),("main.tex","\\cite{p}\n",1)],true,false);let(s,p)=preview(&f,&o,"p","q",2);apply_rename(&f,&o,&s,p,2);let final_bib=format!("@book{{q,title={{Parent}}}}\n{incoming}");f.exact(&o,&[("refs.bib",&final_bib,3),("main.tex","\\cite{q}\n",2)],true,false);history(&f,&o,true);f.exact(&o,&[("refs.bib",&appended,4),("main.tex","\\cite{p}\n",3)],true,true);history(&f,&o,true);f.exact(&o,&[("refs.bib",P,5),("main.tex","\\cite{p}\n",3)],false,true);f.close(o);done("rc06_import_stales_old_rename_token_then_explicit_fresh_preview");
}

/// Test-only entry shared by the two maintained Mac workflow modules.
/// Explicit private proof is all-or-nothing. Ordinary Cargo tests own their
/// private fixture and bind the actual image, module bytes and parent instead.
pub(crate) mod maintained_entry {
    use std::{cell::RefCell, fs::{self, File, OpenOptions}, io::Write,
        os::unix::{fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},},
        path::PathBuf, sync::mpsc, thread, time::{Duration, Instant}};
    use latexide_core::recovery::durable::raw_digest;
    unsafe extern "C" { fn getppid() -> i32; fn getuid() -> u32; }
    thread_local! { static CURRENT: RefCell<Option<Entry>> = const { RefCell::new(None) }; }
    struct Deadline { stop: Option<mpsc::Sender<()>>, worker: Option<thread::JoinHandle<()>> }
    impl Deadline {
        fn new() -> Self {
            let (stop, receiver) = mpsc::channel();
            let worker = thread::spawn(move || {
                if matches!(receiver.recv_timeout(Duration::from_secs(10)), Err(mpsc::RecvTimeoutError::Timeout)) {
                    // This is the current test image only, never another PID.
                    std::process::abort();
                }
            });
            Self { stop: Some(stop), worker: Some(worker) }
        }
    }
    impl Drop for Deadline {
        fn drop(&mut self) {
            if let Some(stop) = self.stop.take() { let _ = stop.send(()); }
            if let Some(worker) = self.worker.take() { let _ = worker.join(); }
        }
    }
    #[derive(Clone)]
    pub(crate) struct View { pub root: PathBuf }
    struct Entry {
        family: &'static str, root: PathBuf, held: File, identity: (u64, u64, u32),
        nonce: String, source: String, build: Option<String>, parent: u32,
        image_path: PathBuf, image: String, image_identity: (u64, u64, u64),
        started: Instant, _deadline: Deadline,
    }
    fn hex(value: &str, len: usize) -> bool {
        value.len() == len && value.bytes().all(|v| v.is_ascii_hexdigit())
    }
    fn random_nonce() -> String {
        let mut bytes = [0u8; 16]; getrandom::fill(&mut bytes).unwrap();
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn proof_shape(build: Option<&str>, source: Option<&str>, values: &[Option<String>; 4]) -> Result<bool, &'static str> {
        if build.is_none() && source.is_none() && values.iter().all(Option::is_none) { return Ok(false); }
        if !build.is_some_and(|v| hex(v, 32)) || !source.is_some_and(|v| hex(v, 64)) || values.iter().any(Option::is_none) {
            return Err("partial or malformed explicit P12 proof");
        }
        if !hex(values[2].as_ref().unwrap(), 32) || values[2].as_deref() == build || values[3].as_deref() != source {
            return Err("wrong explicit P12 source/nonce");
        }
        Ok(true)
    }
    fn shape_guards() {
        let empty = [None, None, None, None];
        assert_eq!(proof_shape(None, None, &empty), Ok(false));
        assert!(proof_shape(Some(""), None, &empty).is_err());
        assert!(proof_shape(Some(&"a".repeat(32)), Some(&"b".repeat(64)), &empty).is_err());
        let valid = [Some("/owned".to_owned()), Some("1".to_owned()), Some("c".repeat(32)), Some("b".repeat(64))];
        assert_eq!(proof_shape(Some(&"a".repeat(32)), Some(&"b".repeat(64)), &valid), Ok(true));
        let mut partial = valid.clone(); partial[0] = None;
        assert!(proof_shape(Some(&"a".repeat(32)), Some(&"b".repeat(64)), &partial).is_err());
        let mut wrong = valid; wrong[3] = Some("d".repeat(64));
        assert!(proof_shape(Some(&"a".repeat(32)), Some(&"b".repeat(64)), &wrong).is_err());
    }
    impl Entry {
        fn new(family: &'static str, build: Option<&str>, source: Option<&str>, module_source: String) -> Self {
            assert!(matches!(family, "P12_RUNTIME_IMPORT" | "P12_COMPOSE"));
            shape_guards();
            let values = ["ROOT", "PARENT", "NONCE", "SOURCE"].map(|key| std::env::var_os(format!("{family}_{key}")).map(|value| value.into_string().expect("non-UTF8 explicit P12 proof")));
            let explicit = proof_shape(build, source, &values).expect("invalid explicit P12 proof");
            let parent = unsafe { getppid() } as u32; assert!(parent > 0);
            let nonce = if explicit { values[2].clone().unwrap() } else { random_nonce() };
            let root = if explicit {
                assert_eq!(values[1].as_deref(), Some(parent.to_string().as_str()));
                PathBuf::from(values[0].as_ref().unwrap())
            } else {
                let base = fs::canonicalize(std::env::temp_dir()).unwrap();
                let root = base.join(format!("latexide-p12-{}-{nonce}", std::process::id()));
                fs::DirBuilder::new().mode(0o700).create(&root).unwrap(); root
            };
            assert!(root.is_absolute() && root.components().all(|p| !matches!(p, std::path::Component::ParentDir)));
            assert_eq!(fs::canonicalize(&root).unwrap(), root);
            let before = fs::symlink_metadata(&root).unwrap();
            assert!(before.is_dir() && !before.file_type().is_symlink());
            assert_eq!(before.mode() & 0o777, 0o700); assert_eq!(before.uid(), unsafe { getuid() });
            let held = File::open(&root).unwrap(); let after = held.metadata().unwrap();
            assert_eq!((before.dev(), before.ino(), before.uid()), (after.dev(), after.ino(), after.uid()));
            let image_path = fs::canonicalize(std::env::current_exe().unwrap()).unwrap();
            let im = fs::symlink_metadata(&image_path).unwrap();
            assert!(im.is_file() && !im.file_type().is_symlink() && im.mode() & 0o022 == 0);
            let image = raw_digest(&fs::read(&image_path).unwrap());
            let image_identity = (im.dev(), im.ino(), im.len());
            let entry = Self { family, root, held, identity: (before.dev(), before.ino(), before.uid()),
                nonce, source: if explicit { source.unwrap().to_owned() } else { module_source },
                build: if explicit { Some(build.unwrap().to_owned()) } else { None }, parent,
                image_path, image, image_identity, started: Instant::now(), _deadline: Deadline::new() };
            entry.validate();
            if !explicit {
                let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(entry.root.join("ENTRY.json")).unwrap();
                let proof = serde_json::json!({"schema":1,"variant":"owned-default","family":entry.family,
                    "module_source_sha256":entry.source,"image_sha256":entry.image,"nonce32":entry.nonce,
                    "pid":std::process::id(),"parent":entry.parent,"root":entry.root,"case_deadline_seconds":10});
                file.write_all(&serde_json::to_vec(&proof).unwrap()).unwrap(); file.sync_all().unwrap();
            }
            entry
        }
        fn validate(&self) {
            assert!(self.started.elapsed() < Duration::from_secs(10));
            assert_eq!(unsafe { getppid() } as u32, self.parent);
            let live = fs::symlink_metadata(&self.root).unwrap(); let held = self.held.metadata().unwrap();
            assert!(live.is_dir() && !live.file_type().is_symlink());
            assert_eq!(live.mode() & 0o777, 0o700); assert_eq!(fs::canonicalize(&self.root).unwrap(), self.root);
            assert_eq!((live.dev(), live.ino(), live.uid()), self.identity);
            assert_eq!((held.dev(), held.ino(), held.uid()), self.identity);
            let image = fs::symlink_metadata(&self.image_path).unwrap();
            assert!(image.is_file() && !image.file_type().is_symlink());
            assert_eq!((image.dev(), image.ino(), image.len()), self.image_identity);
            assert_eq!(raw_digest(&fs::read(&self.image_path).unwrap()), self.image);
        }
    }
    pub(crate) fn admit(family: &'static str, build: Option<&str>, source: Option<&str>, module_source: String) -> View {
        CURRENT.with_borrow_mut(|current| {
            if current.is_none() { *current = Some(Entry::new(family, build, source, module_source)); }
            let entry = current.as_ref().unwrap(); assert_eq!(entry.family, family); entry.validate();
            View { root: entry.root.clone() }
        })
    }
    pub(crate) fn finish(family: &'static str, method: &str, explicit_marker: &str) {
        CURRENT.with_borrow_mut(|current| {
            let entry = current.take().expect("missing maintained P12 test entry");
            assert_eq!(entry.family, family); entry.validate();
            if let Some(build) = &entry.build {
                println!("{explicit_marker} method={method} source={} build={build} nonce={} pid={} parent={}",
                    entry.source, entry.nonce, std::process::id(), entry.parent);
            } else {
                println!("P12_DEFAULT_DONE family={family} method={method} module_source={} image={} nonce={} pid={} parent={} root={}",
                    entry.source, entry.image, entry.nonce, std::process::id(), entry.parent, entry.root.display());
            }
            // Evidence stays in the own private fixture; only the own watchdog is joined.
        });
    }
}
