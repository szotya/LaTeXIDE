//! Immutable local-text append planning on the canonical import preview.
//! This Rust library surface is not a v1 DTO, Runtime lease or apply API.
//! Target bytes are an exact prefix. All candidate trivia stays byte-identical;
//! only unselected/identical entry fragments are omitted. No-op adds no trivia.
use super::{LosslessBibliography, import_preview::{self as preview, ImportPreviewLimits,
    ImportRefusal, EntryClassification}};
use std::collections::BTreeSet;

pub const MAX_APPEND_BYTES:usize=preview::MAX_CANDIDATE_BYTES+2;
#[derive(Debug,Clone,Copy)]
pub struct ImportPlanLimits {
    pub preview:ImportPreviewLimits, pub max_append_bytes:usize, pub max_result_bytes:usize,
}
impl Default for ImportPlanLimits {
    fn default()->Self {Self{preview:ImportPreviewLimits::default(),max_append_bytes:MAX_APPEND_BYTES,max_result_bytes:crate::MAX_FILE_BYTES}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct BoundLimits {
    pub candidate_bytes:usize,pub entries:usize,pub preview_bytes:usize,pub append_bytes:usize,pub result_bytes:usize,
}
impl BoundLimits {
    fn request(self)->ImportPlanLimits {ImportPlanLimits{preview:ImportPreviewLimits{max_candidate_bytes:self.candidate_bytes,max_entries:self.entries,max_preview_bytes:self.preview_bytes},max_append_bytes:self.append_bytes,max_result_bytes:self.result_bytes}}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum PlanRefusal {
    MissingQuota, SelectionMismatch, SelectionQuota, ExistingConflict{keys:Vec<String>},
    StaleTarget, StaleIncoming, AppendQuota{observed:usize,limit:usize},
    ResultByteQuota{observed:usize,limit:usize},ResultEntryQuota{observed:usize,limit:usize},Binding,
}
#[derive(Debug,Clone,PartialEq)]
pub enum PlanError { Preview(ImportRefusal), Refused(PlanRefusal) }
type Result<T>=std::result::Result<T,PlanError>;
fn refusal<T>(kind:PlanRefusal)->Result<T> {Err(PlanError::Refused(kind))}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PlanKind {Append,Noop}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum BoundaryNewline {None,Lf,Crlf}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Preconditions {
    target_sha256:String,incoming_sha256:String,selected:Vec<String>,limits:BoundLimits,
    at_byte:usize,at_utf16:u32,
}
impl Preconditions {
    pub fn target_sha256(&self)->&str {&self.target_sha256}
    pub fn incoming_sha256(&self)->&str {&self.incoming_sha256}
    pub fn selected_keys(&self)->&[String] {&self.selected}
    pub fn limits(&self)->BoundLimits {self.limits}
}
/// Copyable description, never an accepted constructor or validation input.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PlanDisplay {
    pub kind:PlanKind,pub target_sha256:String,pub incoming_sha256:String,pub selected_keys:Vec<String>,
    pub inserted_keys:Vec<String>,pub identical_noop_keys:Vec<String>,pub append_bytes:usize,
    pub boundary_newline:BoundaryNewline,pub preserves_candidate_trivia:bool,
}
/// An optimistic append description only. A future host must separately bind
/// document/revision/encoding and revalidate the opaque plan under its owner.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct AppendEdit {preconditions:Preconditions,insertion:String}
impl AppendEdit {
    pub fn at_byte(&self)->usize {self.preconditions.at_byte}
    pub fn at_utf16(&self)->u32 {self.preconditions.at_utf16}
    pub fn insertion(&self)->&str {&self.insertion}
    pub fn preconditions(&self)->&Preconditions {&self.preconditions}
}
pub struct ImportPlan<'e,'i> {
    target:&'e str,incoming:&'i str,preconditions:Preconditions,
    insertion:Option<String>,display:PlanDisplay,
}
impl<'e,'i> ImportPlan<'e,'i> {
    pub fn description(&self)->PlanDisplay {self.display.clone()}
    pub fn preconditions(&self)->&Preconditions {&self.preconditions}
    pub fn revalidate(&self,target:&LosslessBibliography<'_>,incoming:&str,selected:&[&str])->Result<()> {
        // Exact bytes are checked as well as recomputed canonical digests.
        if target.source()!=self.target {return refusal(PlanRefusal::StaleTarget);}
        if incoming!=self.incoming {return refusal(PlanRefusal::StaleIncoming);}
        if !selected.iter().copied().eq(self.preconditions.selected.iter().map(String::as_str)) {return refusal(PlanRefusal::SelectionMismatch);}
        let fresh=plan_import(target,incoming,selected,self.preconditions.limits.request())?;
        if fresh.preconditions!=self.preconditions||fresh.insertion!=self.insertion||fresh.display!=self.display {return refusal(PlanRefusal::Binding);}
        Ok(())
    }
    pub fn validated_edit(&self,target:&LosslessBibliography<'_>,incoming:&str,selected:&[&str])->Result<Option<AppendEdit>> {
        self.revalidate(target,incoming,selected)?;
        Ok(self.insertion.as_ref().map(|text|AppendEdit{preconditions:self.preconditions.clone(),insertion:text.clone()}))
    }
}
fn bound(request:ImportPlanLimits)->Result<BoundLimits> {
    let p=request.preview;
    if p.max_candidate_bytes==0||p.max_entries==0||p.max_preview_bytes==0 {return Err(PlanError::Preview(ImportRefusal::MissingQuota));}
    if request.max_append_bytes==0||request.max_result_bytes==0 {return refusal(PlanRefusal::MissingQuota);}
    Ok(BoundLimits{candidate_bytes:p.max_candidate_bytes.min(preview::MAX_CANDIDATE_BYTES),entries:p.max_entries.min(preview::MAX_IMPORT_ENTRIES),preview_bytes:p.max_preview_bytes.min(preview::MAX_PREVIEW_BYTES),append_bytes:request.max_append_bytes.min(MAX_APPEND_BYTES),result_bytes:request.max_result_bytes.min(crate::MAX_FILE_BYTES)})
}
fn newline(target:&str,incoming:&str)->(&'static str,BoundaryNewline) {
    if target.is_empty()||target.ends_with('\n') {return ("",BoundaryNewline::None);}
    let first=target.find('\n').map(|at|(target,at)).or_else(||incoming.find('\n').map(|at|(incoming,at)));
    if first.is_some_and(|(source,at)|at>0&&source.as_bytes()[at-1]==b'\r') {("\r\n",BoundaryNewline::Crlf)} else {("\n",BoundaryNewline::Lf)}
}
/// Selected keys must be unique and in candidate source order. Every existing
/// conflict (even unselected) refuses wholly. Existing raw-identical entries
/// may be selected but are no-ops; incoming duplicates keep Core's refusal.
///
/// If any new entry is selected, keep every candidate trivia byte and omit only
/// other entry fragments. Add one boundary newline only when nonempty target
/// lacks final LF (first target newline style, then candidate, then LF). Never
/// normalize candidate trivia or add a trailing newline. After removing entry
/// fragments, the reduced raw body determines the final bytes (an exposed
/// inter-entry newline is retained even if the omitted last entry had no LF).
pub fn plan_import<'e,'i>(target:&LosslessBibliography<'e>,incoming:&'i str,selected:&[&str],request:ImportPlanLimits)->Result<ImportPlan<'e,'i>> {
    let limits=bound(request)?;
    if selected.len()>limits.entries||selected.iter().any(|k|k.len()>256) {return refusal(PlanRefusal::SelectionQuota);}
    let view=preview::preview_import_with_limits(target,incoming,limits.request().preview).map_err(PlanError::Preview)?;
    let conflicts:Vec<_>=view.entries().iter().filter(|e|e.classification==EntryClassification::ExistingConflict).map(|e|e.key.to_owned()).collect();
    if !conflicts.is_empty() {return refusal(PlanRefusal::ExistingConflict{keys:conflicts});}
    let keys:BTreeSet<_>=selected.iter().copied().collect();
    let canonical:Vec<_>=view.entries().iter().filter(|e|keys.contains(e.key)).map(|e|e.key).collect();
    if keys.len()!=selected.len()||canonical.as_slice()!=selected {return refusal(PlanRefusal::SelectionMismatch);}
    let inserted:Vec<_>=view.entries().iter().filter(|e|keys.contains(e.key)&&e.classification==EntryClassification::Addable).map(|e|e.key.to_owned()).collect();
    let identical:Vec<_>=view.entries().iter().filter(|e|keys.contains(e.key)&&e.classification==EntryClassification::ExistingIdentical).map(|e|e.key.to_owned()).collect();
    let count=target.report().entries.len().checked_add(inserted.len()).ok_or(PlanError::Refused(PlanRefusal::Binding))?;
    if count>limits.entries {return refusal(PlanRefusal::ResultEntryQuota{observed:count,limit:limits.entries});}
    let (insertion,boundary)=if inserted.is_empty() {(None,BoundaryNewline::None)} else {
        let mut body=String::new();let mut end=0;
        for entry in view.entries() {
            let span=&entry.span.bytes;
            if span.start<end||incoming.get(span.clone())!=Some(entry.raw) {return refusal(PlanRefusal::Binding);}
            body.push_str(&incoming[end..span.start]);
            if keys.contains(entry.key)&&entry.classification==EntryClassification::Addable {body.push_str(entry.raw);}
            end=span.end;
        }
        body.push_str(&incoming[end..]);
        let (separator,boundary)=newline(target.source(),incoming);
        let size=separator.len().checked_add(body.len()).ok_or(PlanError::Refused(PlanRefusal::Binding))?;
        if size>limits.append_bytes {return refusal(PlanRefusal::AppendQuota{observed:size,limit:limits.append_bytes});}
        (Some([separator,body.as_str()].concat()),boundary)
    };
    let append_bytes=insertion.as_ref().map_or(0,String::len);
    let result_bytes=target.source().len().checked_add(append_bytes).ok_or(PlanError::Refused(PlanRefusal::Binding))?;
    if result_bytes>limits.result_bytes {return refusal(PlanRefusal::ResultByteQuota{observed:result_bytes,limit:limits.result_bytes});}
    let at_utf16=u32::try_from(target.source().encode_utf16().count()).map_err(|_|PlanError::Refused(PlanRefusal::Binding))?;
    let preconditions=Preconditions{target_sha256:view.existing_sha256().into(),incoming_sha256:view.candidate_sha256().into(),selected:selected.iter().map(|s|(*s).into()).collect(),limits,at_byte:target.source().len(),at_utf16};
    let display=PlanDisplay{kind:if insertion.is_some(){PlanKind::Append}else{PlanKind::Noop},target_sha256:preconditions.target_sha256.clone(),incoming_sha256:preconditions.incoming_sha256.clone(),selected_keys:preconditions.selected.clone(),inserted_keys:inserted,identical_noop_keys:identical,append_bytes,boundary_newline:boundary,preserves_candidate_trivia:insertion.is_some()};
    Ok(ImportPlan{target:target.source(),incoming,preconditions,insertion,display})
}
