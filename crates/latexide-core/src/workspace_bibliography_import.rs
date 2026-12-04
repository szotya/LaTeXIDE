//! Open-document memory adapter for the canonical immutable import plan.
//! The retained Workspace capture is data/instance correlation, not Runtime
//! Weak ownership, trust or Session authority. No filesystem analysis or Save.
use crate::{Workspace,CoreError,DocumentSnapshot,LineEnding,Position,TextEdit,
    contracts::WorkspaceSnapshot,
    services::bibliography::{parse_bibliography,import_preview::ImportPreviewLimits,
        import_plan::{plan_import,ImportPlanLimits,PlanError,PlanDisplay,PlanKind,BoundLimits,AppendEdit}}};
use std::path::Path;

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ImportRefusal {RequestQuota,WrongType,DocumentMismatch,TargetHash,IncomingHash,SelectionMismatch,Consumed,Binding}
#[derive(Debug)]
pub enum ImportError {Workspace(CoreError),Plan(PlanError),Refused(ImportRefusal)}
type Result<T>=std::result::Result<T,ImportError>;
fn refused<T>(kind:ImportRefusal)->Result<T> {Err(ImportError::Refused(kind))}
/// Caller acknowledgement/pins only; these fields never mint host authority.
pub struct ImportPreconditions<'a> {
    pub document_id:&'a str,pub acknowledged_revision:u64,
    pub target_sha256:&'a str,pub incoming_sha256:&'a str,pub selection:&'a[&'a str],
}
#[derive(Debug,Clone,PartialEq)]
pub struct ImportDisplay {
    pub document_id:String,pub revision:u64,pub plan:PlanDisplay,
    pub raw_insertion:Option<String>,pub logical_insertion:Option<String>,
    pub bom:bool,pub line_ending:LineEnding,
}
pub struct ImportApplied {
    pub document:DocumentSnapshot,pub kind:PlanKind,pub inserted_keys:Vec<String>,pub normalized_crlf:bool,
}
struct Prepared {
    document_id:String,revision:u64,target_sha256:String,incoming_sha256:String,
    incoming:String,selection:Vec<String>,limits:BoundLimits,retained:WorkspaceSnapshot,
    raw_edit:Option<AppendEdit>,logical_insertion:Option<String>,description:PlanDisplay,bom:bool,line_ending:LineEnding,
}
/// Consumed on every application attempt, including refused/no-op attempts.
/// Holds no live Workspace, owner lock or alternate mutable document/history.
pub struct WorkspaceImportTransaction {pending:Option<Prepared>}
fn request(limits:BoundLimits)->ImportPlanLimits {
    ImportPlanLimits{preview:ImportPreviewLimits{max_candidate_bytes:limits.candidate_bytes,max_entries:limits.entries,max_preview_bytes:limits.preview_bytes},max_append_bytes:limits.append_bytes,max_result_bytes:limits.result_bytes}
}
fn revision(document:&DocumentSnapshot,expected:u64)->Result<()> {
    if document.revision!=expected {return Err(ImportError::Workspace(CoreError::new("revision_conflict","Acknowledged bibliography revision changed")));}Ok(())
}
fn end_position(text:&str)->Position {
    let mut at=Position{line:0,character:0};
    for c in text.chars(){if c=='\n'{at.line+=1;at.character=0;}else{at.character+=c.len_utf16() as u32;}}
    at
}
fn logical(document:&DocumentSnapshot,raw:&Option<AppendEdit>)->Result<Option<String>> {
    let Some(edit)=raw else {return Ok(None)};
    if edit.at_byte()!=document.text.len()||edit.at_utf16() as usize!=document.text.encode_utf16().count(){return refused(ImportRefusal::Binding);}
    // Exactly the existing Document::prepare_edits normalization, exposed
    // separately from the byte-preserving raw plan rather than silently hidden.
    let insertion=edit.insertion().replace("\r\n","\n");
    if insertion.contains(['\r','\0']) {return Err(ImportError::Workspace(CoreError::new("invalid_edit","Import insertion is outside the logical Document edit subset")));}
    let result=[document.text.as_str(),insertion.as_str()].concat();
    crate::document::validate_encoded_size(&result,document.line_ending,document.bom).map_err(ImportError::Workspace)?;
    Ok(Some(insertion))
}
pub fn prepare(workspace:&Workspace,incoming:&str,expected:ImportPreconditions<'_>,limits:ImportPlanLimits)->Result<WorkspaceImportTransaction> {
    if expected.document_id.len()>4096 {return refused(ImportRefusal::RequestQuota);}
    if !Path::new(expected.document_id).extension().is_some_and(|e|e.eq_ignore_ascii_case("bib")){return refused(ImportRefusal::WrongType);}
    // snapshot never opens a missing/closed document or reads its disk bytes.
    let document=workspace.snapshot(expected.document_id).map_err(ImportError::Workspace)?;
    if document.id!=expected.document_id {return refused(ImportRefusal::DocumentMismatch);}
    revision(&document,expected.acknowledged_revision)?;
    let canonical=parse_bibliography(&document.text);
    let plan=plan_import(&canonical,incoming,expected.selection,limits).map_err(ImportError::Plan)?;
    let pins=plan.preconditions();
    if pins.target_sha256()!=expected.target_sha256 {return refused(ImportRefusal::TargetHash);}
    if pins.incoming_sha256()!=expected.incoming_sha256 {return refused(ImportRefusal::IncomingHash);}
    let raw_edit=plan.validated_edit(&canonical,incoming,expected.selection).map_err(ImportError::Plan)?;
    let logical_insertion=logical(&document,&raw_edit)?;
    let retained=workspace.transaction_snapshot().map_err(ImportError::Workspace)?;
    workspace.revalidate_transaction_snapshot(&retained).map_err(ImportError::Workspace)?;
    Ok(WorkspaceImportTransaction{pending:Some(Prepared{
        document_id:document.id,revision:document.revision,target_sha256:pins.target_sha256().into(),incoming_sha256:pins.incoming_sha256().into(),incoming:incoming.into(),selection:expected.selection.iter().map(|k|(*k).into()).collect(),limits:pins.limits(),retained,raw_edit,logical_insertion,description:plan.description(),bom:document.bom,line_ending:document.line_ending,
    })})
}
fn current(workspace:&Workspace,p:&Prepared,incoming:&str,selection:&[&str])->Result<DocumentSnapshot> {
    if incoming!=p.incoming {return refused(ImportRefusal::IncomingHash);}
    if !selection.iter().copied().eq(p.selection.iter().map(String::as_str)){return refused(ImportRefusal::SelectionMismatch);}
    let document=workspace.snapshot(&p.document_id).map_err(ImportError::Workspace)?;
    revision(&document,p.revision)?;
    workspace.revalidate_transaction_snapshot(&p.retained).map_err(ImportError::Workspace)?;
    if document.bom!=p.bom||document.line_ending!=p.line_ending {return refused(ImportRefusal::Binding);}
    let canonical=parse_bibliography(&document.text);
    let plan=plan_import(&canonical,&p.incoming,selection,request(p.limits)).map_err(ImportError::Plan)?;
    if plan.preconditions().target_sha256()!=p.target_sha256 {return refused(ImportRefusal::TargetHash);}
    if plan.preconditions().incoming_sha256()!=p.incoming_sha256 {return refused(ImportRefusal::IncomingHash);}
    let raw=plan.validated_edit(&canonical,incoming,selection).map_err(ImportError::Plan)?;
    if raw!=p.raw_edit||logical(&document,&raw)?!=p.logical_insertion||plan.description()!=p.description {return refused(ImportRefusal::Binding);}
    Ok(document)
}
impl WorkspaceImportTransaction {
    pub fn is_consumed(&self)->bool {self.pending.is_none()}
    pub fn description(&self,workspace:&Workspace,incoming:&str,selection:&[&str])->Result<ImportDisplay> {
        let p=self.pending.as_ref().ok_or(ImportError::Refused(ImportRefusal::Consumed))?;current(workspace,p,incoming,selection)?;
        Ok(ImportDisplay{document_id:p.document_id.clone(),revision:p.revision,plan:p.description.clone(),raw_insertion:p.raw_edit.as_ref().map(|e|e.insertion().to_owned()),logical_insertion:p.logical_insertion.clone(),bom:p.bom,line_ending:p.line_ending})
    }
    pub fn apply(&mut self,workspace:&mut Workspace,incoming:&str,selection:&[&str],origin:&str)->Result<ImportApplied> {
        let p=self.pending.take().ok_or(ImportError::Refused(ImportRefusal::Consumed))?;
        let document=current(workspace,&p,incoming,selection)?;
        let Some(raw)=p.raw_edit.as_ref() else {return Ok(ImportApplied{document,kind:PlanKind::Noop,inserted_keys:vec![],normalized_crlf:false})};
        let at=end_position(&document.text);
        // Existing one-transaction history/recovery path; no source Save or
        // filesystem analysis. Core's durable/uncertain errors pass through.
        workspace.apply_edit_group(vec![(p.document_id.clone(),p.revision,vec![TextEdit{start:at,end:at,text:raw.insertion().into()}])],origin).map_err(ImportError::Workspace)?;
        Ok(ImportApplied{document:workspace.snapshot(&p.document_id).map_err(ImportError::Workspace)?,kind:PlanKind::Append,inserted_keys:p.description.inserted_keys,normalized_crlf:p.logical_insertion.as_deref()!=Some(raw.insertion())})
    }
}
