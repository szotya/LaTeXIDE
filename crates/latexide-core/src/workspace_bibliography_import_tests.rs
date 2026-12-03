//! Standalone cfg(false) consumer of normal Core; actual recoverable Workspace.
use latexide_core::{Workspace,DocumentSnapshot,Position,TextEdit,CapturedSaveBaselines,LineEnding,
    contracts::WorkspaceSnapshot,recovery::durable::raw_digest,
    services::bibliography::{import_plan::{ImportPlanLimits as Limits,PlanError,PlanRefusal,PlanKind},import_preview::ImportRefusal as PreviewRefusal},
    workspace_bibliography_import::{prepare,ImportPreconditions,WorkspaceImportTransaction,ImportError,ImportRefusal}};
use std::{cell::Cell,fs,io::Write,os::unix::fs::MetadataExt,path::{Path,PathBuf}};
unsafe extern "C" {fn getppid()->i32;fn getuid()->u32;}
const COMPILED_SOURCE:&str=env!("P12_PLAN_COMPILED_SOURCE_SHA256");
const BUILD_TRACE:&str=env!("P12_PLAN_BUILD_NONCE");
const OLD:&str="@book{old,title={Original}}";
const NEW:&str="@book{new,title={Incoming}}";
type Disk=Vec<(String,bool,u32,u32,(u64,u64),u64,u64,i64,i64,i64,i64,Vec<u8>)>;
fn disk(root:&Path)->Disk {
    fn walk(root:&Path,at:&Path,rows:&mut Disk) {
        let mut paths=fs::read_dir(at).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();paths.sort();
        for path in paths {
            let m=fs::symlink_metadata(&path).unwrap();assert!(!m.file_type().is_symlink());assert!(m.is_dir()||m.is_file());assert_eq!(m.uid(),unsafe{getuid()});
            let name=path.strip_prefix(root).unwrap().to_str().unwrap().to_owned();let raw=if m.is_file(){fs::read(&path).unwrap()}else{vec![]};
            if name==".latexide/recovery-project-id" {assert_eq!(m.mode()&0o777,0o600);assert_eq!(m.nlink(),1);assert_eq!(raw.len(),64);assert!(raw.iter().all(u8::is_ascii_hexdigit));}
            rows.push((name,m.is_dir(),m.mode()&0o7777,m.uid(),(m.dev(),m.ino()),m.nlink(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec(),raw));
            if m.is_dir(){walk(root,&path,rows);}
        }
    }
    let mut rows=vec![];walk(root,root,&mut rows);rows
}
#[derive(Debug,PartialEq)]
struct Facts {memory:WorkspaceSnapshot,baselines:Vec<CapturedSaveBaselines>,public:String,project:Disk,recovery:Disk}
struct Fixture {project:PathBuf,recovery:PathBuf,evidence:PathBuf,logical:String,sequence:Cell<usize>}
impl Fixture {
    fn new(label:&str,bytes:&[u8],logical:&str)->Self {
        let base=PathBuf::from(std::env::var("P12_WS_IMPORT_ROOT").unwrap());let m=fs::symlink_metadata(&base).unwrap();assert!(base.is_absolute()&&m.is_dir()&&!m.file_type().is_symlink());assert_eq!(m.mode()&0o777,0o700);assert_eq!(m.uid(),unsafe{getuid()});
        let parent=std::env::var("P12_PLAN_PARENT").unwrap().parse::<i32>().unwrap();assert_eq!(parent,unsafe{getppid()});
        let root=base.join(label);fs::create_dir(&root).unwrap();let project=root.join("project");let recovery=root.join("recovery");let evidence=root.join("evidence");for path in [&project,&recovery,&evidence]{fs::create_dir(path).unwrap();}
        fs::write(project.join("refs.bib"),bytes).unwrap();fs::write(project.join("notes.tex"),"note").unwrap();fs::write(project.join("closed.bib"),OLD).unwrap();fs::write(project.join("unopened.bib"),[0xff,0x00,0x81]).unwrap();
        Self{project,recovery,evidence,logical:logical.into(),sequence:Cell::new(0)}
    }
    fn workspace(&self)->Workspace {
        let mut w=Workspace::open_recoverable(self.project.clone(),self.recovery.clone()).unwrap();assert!(w.recovery_status().enabled&&!w.recovery_status().blocked&&w.recovery_status().last_error.is_none());
        let d=w.open_document("refs.bib").unwrap();assert_eq!(d.text,self.logical);assert_eq!(d.revision,1);w.open_document("notes.tex").unwrap();
        assert!(disk(&self.recovery).iter().any(|r|r.0.ends_with("runtime-state.bin")&&r.11.contains(&0)));w
    }
    fn record(&self,name:&str,value:&impl std::fmt::Debug) {let mut f=fs::OpenOptions::new().create_new(true).write(true).open(self.evidence.join(name)).unwrap();f.write_all(format!("{value:#?}").as_bytes()).unwrap();}
    fn readonly<T>(&self,w:&mut Workspace,label:&str,op:impl FnOnce(&mut Workspace)->T)->T {
        let n=self.sequence.get();self.sequence.set(n+1);let before=facts(w,self);self.record(&format!("{n:03}-{label}-before"),&before);let result=op(w);let after=facts(w,self);self.record(&format!("{n:03}-{label}-after"),&after);assert_eq!(before,after,"guard/prepare/noop changed memory/history/recovery/source");result
    }
    fn changed(&self,label:&str,before:&Facts,w:&Workspace) {
        let after=facts(w,self);assert_eq!(before.project,after.project,"source disk Save must remain0");assert_eq!(before.baselines,after.baselines);assert_ne!(before.memory,after.memory);assert_ne!(before.recovery,after.recovery,"normal transaction must durably persist");self.record(&format!("{label}-before"),before);self.record(&format!("{label}-after"),&after);
    }
}
fn facts(w:&Workspace,f:&Fixture)->Facts {
    let memory=w.transaction_snapshot().unwrap();let baselines=w.snapshots().iter().map(|d|w.save_baselines_for_capture(&memory,&d.id).unwrap()).collect();
    Facts{memory,baselines,public:format!("documents={:?} undo={} redo={} recovery={:?}",w.snapshots(),w.can_undo(),w.can_redo(),w.recovery_status()),project:disk(&f.project),recovery:disk(&f.recovery)}
}
struct Pins {id:String,revision:u64,target:String,incoming:String}
impl Pins {
    // Hashes bind declared fixture/oracle text, not expected=observed aliases.
    fn new(id:&str,revision:u64,expected_text:&str,incoming:&str)->Self {Self{id:id.into(),revision,target:raw_digest(expected_text.as_bytes()),incoming:raw_digest(incoming.as_bytes())}}
    fn request<'a>(&'a self,selection:&'a[&'a str])->ImportPreconditions<'a> {ImportPreconditions{document_id:&self.id,acknowledged_revision:self.revision,target_sha256:&self.target,incoming_sha256:&self.incoming,selection}}
}
fn prepared(f:&Fixture,w:&mut Workspace,old:&str,incoming:&str,keys:&[&str])->WorkspaceImportTransaction {
    assert_eq!(w.snapshot("refs.bib").unwrap().text,old);let pins=Pins::new("refs.bib",w.snapshot("refs.bib").unwrap().revision,old,incoming);f.readonly(w,"prepare",|w|prepare(w,incoming,pins.request(keys),Limits::default())).unwrap()
}
fn code<T>(result:Result<T,ImportError>,wanted:&str){match result{Err(ImportError::Workspace(e))=>assert_eq!(e.code,wanted),_=>panic!("expected exact Workspace error {wanted}")}}
fn refused<T>(result:Result<T,ImportError>,wanted:ImportRefusal){match result{Err(ImportError::Refused(e))=>assert_eq!(e,wanted),_=>panic!("expected import refusal {wanted:?}")}}
fn plan_refused<T>(result:Result<T,ImportError>,predicate:impl FnOnce(&PlanError)->bool){match result{Err(ImportError::Plan(e))=>assert!(predicate(&e),"wrong plan refusal {e:?}"),_=>panic!("expected canonical plan refusal")}}
fn append(w:&mut Workspace,id:&str,text:&str) {let d=w.snapshot(id).unwrap();let mut end=Position{line:0,character:0};for c in d.text.chars(){if c=='\n'{end.line+=1;end.character=0}else{end.character+=c.len_utf16() as u32}}w.apply_edits(id,d.revision,vec![TextEdit{start:end,end,text:text.into()}],"agent").unwrap();}
fn snapshot(w:&Workspace)->DocumentSnapshot {w.snapshot("refs.bib").unwrap()}
fn done(name:&str){let nonce=std::env::var("P12_PLAN_NONCE").unwrap();assert_eq!(nonce.len(),32);assert!(nonce.bytes().all(|b|b.is_ascii_hexdigit()));assert_ne!(nonce,BUILD_TRACE);assert_eq!(std::env::var("P12_PLAN_SOURCE_SHA256").unwrap(),COMPILED_SOURCE);let parent=std::env::var("P12_PLAN_PARENT").unwrap().parse::<i32>().unwrap();assert_eq!(parent,unsafe{getppid()});println!("P12_WS_IMPORT_DONE method={name} source={COMPILED_SOURCE} build={BUILD_TRACE} nonce={nonce} pid={} parent={parent}",std::process::id());}

fn wi01_new_append_is_one_real_memory_edit() {
    let f=Fixture::new("one",OLD.as_bytes(),OLD);let mut w=f.workspace();let mut t=prepared(&f,&mut w,OLD,NEW,&["new"]);let display=f.readonly(&mut w,"description",|w|t.description(w,NEW,&["new"])).unwrap();assert_eq!(display.raw_insertion.as_deref(),Some(["\n",NEW].concat().as_str()));
    let before=facts(&w,&f);let ack=t.apply(&mut w,NEW,&["new"],"agent").unwrap();assert!(t.is_consumed());assert_eq!(ack.kind,PlanKind::Append);assert_eq!(ack.inserted_keys,vec!["new"]);assert_eq!(ack.document.text,[OLD,"\n",NEW].concat());assert_eq!(ack.document.revision,2);assert!(ack.document.dirty&&!ack.normalized_crlf);assert_eq!(ack.document.last_origin,"agent");f.changed("append",&before,&w);
    refused(f.readonly(&mut w,"consumed",|w|t.apply(w,NEW,&["new"],"agent")),ImportRefusal::Consumed);done("wi01_new_append_is_one_real_memory_edit");
}
fn wi02_multiappend_preserves_order_and_other_document() {
    let f=Fixture::new("multi",OLD.as_bytes(),OLD);let mut w=f.workspace();let incoming="%head\n@book{a,title={A}}\n@article{b,title=\"B\"}\n";let keys=["a","b"];let notes=format!("{:?}",w.snapshot("notes.tex").unwrap());let mut t=prepared(&f,&mut w,OLD,incoming,&keys);let before=facts(&w,&f);let ack=t.apply(&mut w,incoming,&keys,"agent").unwrap();assert_eq!(ack.document.text,[OLD,"\n",incoming].concat());assert_eq!(ack.inserted_keys,vec!["a","b"]);assert_eq!(format!("{:?}",w.snapshot("notes.tex").unwrap()),notes);f.changed("multi",&before,&w);done("wi02_multiappend_preserves_order_and_other_document");
}
fn wi03_noop_preserves_history_redo_and_recovery() {
    for history in [false,true] {
        let f=Fixture::new(if history{"redo"}else{"empty-history"},OLD.as_bytes(),OLD);let mut w=f.workspace();if history{append(&mut w,"notes.tex"," plus");w.undo().unwrap();assert!(w.can_redo());}else{assert!(!w.can_undo()&&!w.can_redo());}
        let mut t=prepared(&f,&mut w,OLD,OLD,&["old"]);let ack=f.readonly(&mut w,"noop",|w|t.apply(w,OLD,&["old"],"agent")).unwrap();assert_eq!(ack.kind,PlanKind::Noop);assert_eq!(ack.document.text,OLD);assert_eq!(ack.document.revision,1);assert!(ack.inserted_keys.is_empty()&&t.is_consumed());
    }done("wi03_noop_preserves_history_redo_and_recovery");
}
fn wi04_conflict_and_partial_are_atomic_refusals() {
    let f=Fixture::new("conflict",OLD.as_bytes(),OLD);let mut w=f.workspace();append(&mut w,"notes.tex"," plus");w.undo().unwrap();assert!(w.can_redo());
    for incoming in ["@book{new}\n@book{old,title={Conflict}}","@book{x,title={A}}\n@book{x,title={B}}","@book{new}\n@book{broken,title={unterminated"] {
        let pins=Pins::new("refs.bib",1,OLD,incoming);let result=f.readonly(&mut w,"whole-refusal",|w|prepare(w,incoming,pins.request(&["new"]),Limits::default()));
        plan_refused(result,|e|matches!(e,PlanError::Refused(PlanRefusal::ExistingConflict{..})|PlanError::Preview(PreviewRefusal::DuplicateKeys{..})|PlanError::Preview(PreviewRefusal::Malformed{..})));
    }done("wi04_conflict_and_partial_are_atomic_refusals");
}
fn wi05_wrong_acknowledgement_and_stale_revision_refuse() {
    let f=Fixture::new("revision",OLD.as_bytes(),OLD);let mut w=f.workspace();let pins=Pins::new("refs.bib",0,OLD,NEW);code(f.readonly(&mut w,"wrong-ack",|w|prepare(w,NEW,pins.request(&["new"]),Limits::default())),"revision_conflict");
    let mut t=prepared(&f,&mut w,OLD,NEW,&["new"]);append(&mut w,"refs.bib","\n%later");code(f.readonly(&mut w,"stale-revision",|w|t.apply(w,NEW,&["new"],"agent")),"revision_conflict");assert!(t.is_consumed());done("wi05_wrong_acknowledgement_and_stale_revision_refuse");
}
fn wi06_wrong_target_candidate_hash_and_changed_candidate_refuse() {
    let f=Fixture::new("hash",OLD.as_bytes(),OLD);let mut w=f.workspace();let mut bad=Pins::new("refs.bib",1,OLD,NEW);bad.target="0".repeat(64);refused(f.readonly(&mut w,"target-hash",|w|prepare(w,NEW,bad.request(&["new"]),Limits::default())),ImportRefusal::TargetHash);
    let mut bad=Pins::new("refs.bib",1,OLD,NEW);bad.incoming="0".repeat(64);refused(f.readonly(&mut w,"candidate-hash",|w|prepare(w,NEW,bad.request(&["new"]),Limits::default())),ImportRefusal::IncomingHash);
    let mut t=prepared(&f,&mut w,OLD,NEW,&["new"]);refused(f.readonly(&mut w,"changed-candidate",|w|t.apply(w,"@book{new,title={Replaced}}",&["new"],"agent")),ImportRefusal::IncomingHash);assert!(t.is_consumed());done("wi06_wrong_target_candidate_hash_and_changed_candidate_refuse");
}
fn wi07_missing_closed_and_wrong_type_never_open_implicitly() {
    let f=Fixture::new("missing",OLD.as_bytes(),OLD);let mut w=f.workspace();let count=w.document_infos().len();
    for id in ["missing.bib","closed.bib"] {let pins=Pins::new(id,1,OLD,NEW);code(f.readonly(&mut w,"not-open",|w|prepare(w,NEW,pins.request(&["new"]),Limits::default())),"document_not_open");}
    let pins=Pins::new("notes.tex",1,"note",NEW);refused(f.readonly(&mut w,"wrong-type",|w|prepare(w,NEW,pins.request(&["new"]),Limits::default())),ImportRefusal::WrongType);assert_eq!(w.document_infos().len(),count);done("wi07_missing_closed_and_wrong_type_never_open_implicitly");
}
fn wi08_lower_quota_refuses_without_edit_or_persistence() {
    let f=Fixture::new("quota",OLD.as_bytes(),OLD);let mut w=f.workspace();let pins=Pins::new("refs.bib",1,OLD,NEW);
    plan_refused(f.readonly(&mut w,"append-quota",|w|prepare(w,NEW,pins.request(&["new"]),Limits{max_append_bytes:1,..Limits::default()})),|e|matches!(e,PlanError::Refused(PlanRefusal::AppendQuota{..})));
    plan_refused(f.readonly(&mut w,"zero-quota",|w|prepare(w,NEW,pins.request(&["new"]),Limits{max_result_bytes:0,..Limits::default()})),|e|matches!(e,PlanError::Refused(PlanRefusal::MissingQuota)));
    let huge="x".repeat(262145);let pins=Pins::new("refs.bib",1,OLD,&huge);plan_refused(f.readonly(&mut w,"byte-quota",|w|prepare(w,&huge,pins.request(&["new"]),Limits::default())),|e|matches!(e,PlanError::Preview(PreviewRefusal::ByteQuota{limit:262144,..})));
    done("wi08_lower_quota_refuses_without_edit_or_persistence");
}
fn wi09_selection_mismatch_and_display_copy_cannot_change_target() {
    let f=Fixture::new("selection",OLD.as_bytes(),OLD);let mut w=f.workspace();let incoming="@book{a}\n@book{b}";let pins=Pins::new("refs.bib",1,OLD,incoming);
    plan_refused(f.readonly(&mut w,"bad-selection",|w|prepare(w,incoming,pins.request(&["b","a"]),Limits::default())),|e|matches!(e,PlanError::Refused(PlanRefusal::SelectionMismatch)));
    let mut t=prepared(&f,&mut w,OLD,incoming,&["a"]);let mut copied=f.readonly(&mut w,"display",|w|t.description(w,incoming,&["a"])).unwrap();copied.document_id="notes.tex".into();copied.logical_insertion=Some("forged".into());
    refused(f.readonly(&mut w,"bad-apply-selection",|w|t.apply(w,incoming,&["b"],"agent")),ImportRefusal::SelectionMismatch);assert!(t.is_consumed());assert_eq!(snapshot(&w).text,OLD);done("wi09_selection_mismatch_and_display_copy_cannot_change_target");
}
fn wi10_raw_unicode_feff_bom_crlf_and_logical_edit_are_separate() {
    let physical="\u{feff}\u{feff}% header 😀\r\n@book{old,title={Ő 😀}}";let logical="\u{feff}% header 😀\n@book{old,title={Ő 😀}}";let f=Fixture::new("unicode",physical.as_bytes(),logical);let mut w=f.workspace();let before_doc=snapshot(&w);assert!(before_doc.bom);assert_eq!(before_doc.line_ending,LineEnding::Crlf);
    let incoming="\u{feff}% 😀\r\n@book{new,title={β 😀}}\r\n";let mut t=prepared(&f,&mut w,logical,incoming,&["new"]);let view=f.readonly(&mut w,"encoding-view",|w|t.description(w,incoming,&["new"])).unwrap();assert_eq!(view.raw_insertion,Some(["\n",incoming].concat()));assert_eq!(view.logical_insertion,Some(["\n",incoming.replace("\r\n","\n").as_str()].concat()));
    let before=facts(&w,&f);let ack=t.apply(&mut w,incoming,&["new"],"agent").unwrap();assert!(ack.normalized_crlf&&ack.document.bom);assert_eq!(ack.document.line_ending,LineEnding::Crlf);assert_eq!(ack.document.text,[logical,"\n",incoming.replace("\r\n","\n").as_str()].concat());assert_eq!(fs::read(f.project.join("refs.bib")).unwrap(),physical.as_bytes());f.changed("unicode",&before,&w);done("wi10_raw_unicode_feff_bom_crlf_and_logical_edit_are_separate");
}
fn wi11_import_is_exactly_one_shared_undo_redo_group() {
    let f=Fixture::new("undo",OLD.as_bytes(),OLD);let mut w=f.workspace();let incoming="@book{a}\n@book{b}";let keys=["a","b"];let mut t=prepared(&f,&mut w,OLD,incoming,&keys);let before=facts(&w,&f);assert!(!w.can_undo()&&!w.can_redo());t.apply(&mut w,incoming,&keys,"agent").unwrap();let appended=[OLD,"\n",incoming].concat();assert_eq!(snapshot(&w).text,appended);assert!(w.can_undo()&&!w.can_redo());let r=snapshot(&w).revision;
    w.undo().unwrap();assert_eq!(snapshot(&w).text,OLD);assert!(!w.can_undo()&&w.can_redo());assert!(snapshot(&w).revision>r);w.redo().unwrap();assert_eq!(snapshot(&w).text,appended);assert!(w.can_undo()&&!w.can_redo());f.changed("undo-redo",&before,&w);done("wi11_import_is_exactly_one_shared_undo_redo_group");
}
fn wi12_source_save_zero_existing_history_and_no_fs_capture() {
    let f=Fixture::new("history",OLD.as_bytes(),OLD);let mut w=f.workspace();let original_project=disk(&f.project);append(&mut w,"notes.tex"," plus");let mut t=prepared(&f,&mut w,OLD,NEW,&["new"]);let before=facts(&w,&f);t.apply(&mut w,NEW,&["new"],"agent").unwrap();f.changed("history-import",&before,&w);assert_eq!(w.document_infos().len(),2);assert_eq!(fs::read(f.project.join("unopened.bib")).unwrap(),[0xff,0x00,0x81]);
    w.undo().unwrap();assert_eq!(snapshot(&w).text,OLD);assert_eq!(w.snapshot("notes.tex").unwrap().text,"note plus");assert!(w.can_undo());w.undo().unwrap();assert_eq!(w.snapshot("notes.tex").unwrap().text,"note");assert!(!w.can_undo());w.redo().unwrap();assert_eq!(w.snapshot("notes.tex").unwrap().text,"note plus");assert_eq!(snapshot(&w).text,OLD);w.redo().unwrap();assert_eq!(snapshot(&w).text,[OLD,"\n",NEW].concat());assert_eq!(disk(&f.project),original_project);assert!(w.recovery_status().enabled&&!w.recovery_status().blocked);
    f.record("final-project",&disk(&f.project));f.record("final-recovery",&disk(&f.recovery));done("wi12_source_save_zero_existing_history_and_no_fs_capture");
}
const CASES:[&str;12]=[
    "wi01_new_append_is_one_real_memory_edit","wi02_multiappend_preserves_order_and_other_document","wi03_noop_preserves_history_redo_and_recovery","wi04_conflict_and_partial_are_atomic_refusals","wi05_wrong_acknowledgement_and_stale_revision_refuse","wi06_wrong_target_candidate_hash_and_changed_candidate_refuse","wi07_missing_closed_and_wrong_type_never_open_implicitly","wi08_lower_quota_refuses_without_edit_or_persistence","wi09_selection_mismatch_and_display_copy_cannot_change_target","wi10_raw_unicode_feff_bom_crlf_and_logical_edit_are_separate","wi11_import_is_exactly_one_shared_undo_redo_group","wi12_source_save_zero_existing_history_and_no_fs_capture",
];
fn main(){let args=std::env::args().skip(1).collect::<Vec<_>>();assert_eq!(args.len(),1,"one exact case or --list required");if args[0]=="--list"{for n in CASES{println!("{n}");}return;}match args[0].as_str(){
    "wi01_new_append_is_one_real_memory_edit"=>wi01_new_append_is_one_real_memory_edit(),"wi02_multiappend_preserves_order_and_other_document"=>wi02_multiappend_preserves_order_and_other_document(),"wi03_noop_preserves_history_redo_and_recovery"=>wi03_noop_preserves_history_redo_and_recovery(),"wi04_conflict_and_partial_are_atomic_refusals"=>wi04_conflict_and_partial_are_atomic_refusals(),"wi05_wrong_acknowledgement_and_stale_revision_refuse"=>wi05_wrong_acknowledgement_and_stale_revision_refuse(),"wi06_wrong_target_candidate_hash_and_changed_candidate_refuse"=>wi06_wrong_target_candidate_hash_and_changed_candidate_refuse(),"wi07_missing_closed_and_wrong_type_never_open_implicitly"=>wi07_missing_closed_and_wrong_type_never_open_implicitly(),"wi08_lower_quota_refuses_without_edit_or_persistence"=>wi08_lower_quota_refuses_without_edit_or_persistence(),"wi09_selection_mismatch_and_display_copy_cannot_change_target"=>wi09_selection_mismatch_and_display_copy_cannot_change_target(),"wi10_raw_unicode_feff_bom_crlf_and_logical_edit_are_separate"=>wi10_raw_unicode_feff_bom_crlf_and_logical_edit_are_separate(),"wi11_import_is_exactly_one_shared_undo_redo_group"=>wi11_import_is_exactly_one_shared_undo_redo_group(),"wi12_source_save_zero_existing_history_and_no_fs_capture"=>wi12_source_save_zero_existing_history_and_no_fs_capture(),_=>panic!("unknown case; no fallback"),}}
