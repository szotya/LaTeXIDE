//! Immutable data-only replacement preview over the existing section search.
use super::workspace_adapter::{self as api,AdapterError,CapturedWorkspaceSnapshot,
    SectionSearchError,WorkspaceControl,WorkspaceOutline};
use crate::Workspace;
use latexide_contracts::{SnapshotLimits,SourceAnchor};
const MAX_REPLACEMENT:u32=4096;
const MAX_BYTES:u32=1024*1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ReplacePreviewLimits {
    pub max_hits:u32,
    pub max_replacement_bytes:u32,
    pub max_total_replacement_bytes:u32,
    pub max_result_file_bytes:u32,
}
impl Default for ReplacePreviewLimits {
    fn default()->Self {Self{max_hits:100,max_replacement_bytes:MAX_REPLACEMENT,
        max_total_replacement_bytes:MAX_BYTES,max_result_file_bytes:MAX_BYTES}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ReplacePreviewKind {Matches,NoHits,EmptyNeedle}
#[derive(Debug,Clone,PartialEq)]
pub enum ReplacePreviewError {Search(SectionSearchError),Anchor(AdapterError),Quota,Overlap,InvalidResult,InvalidDescription}
/// Editable display data only. No transaction token, Deserialize or commit API.
#[derive(Debug,Clone,PartialEq)]
pub struct ReplacePreviewEdit {
    pub anchor:SourceAnchor,
    pub expected_old_text:String,
    pub replacement:String,
}
#[derive(Debug,Clone,PartialEq)]
pub struct ReplacePreviewDescription {
    pub snapshot_id:String,
    pub epoch:u64,
    pub window:SourceAnchor,
    pub needle:String,
    pub replacement:String,
    pub kind:ReplacePreviewKind,
    pub edits:Vec<ReplacePreviewEdit>,
    pub result_file_utf8_bytes:u64,
    pub result_file_utf16_units:u32,
}
/// The original authoritative owner/capture remains private and borrowed.
/// Returning or revalidating this value never grants transaction authority.
#[derive(Debug,PartialEq)]
pub struct SectionReplacePreview<'a> {
    captured:&'a CapturedWorkspaceSnapshot,
    description:ReplacePreviewDescription,
}
impl SectionReplacePreview<'_> {
    pub fn captured(&self)->&CapturedWorkspaceSnapshot {self.captured}
    pub fn description(&self)->&ReplacePreviewDescription {&self.description}
}
#[allow(clippy::too_many_arguments)]
pub fn preview_current_section_replace<'a>(workspace:&mut Workspace,control:&WorkspaceControl<'_>,
    limits:&SnapshotLimits,outline:&'a WorkspaceOutline,path:&str,caret:u32,
    needle:&str,replacement:&str,budget:ReplacePreviewLimits)
    ->Result<Option<SectionReplacePreview<'a>>,ReplacePreviewError> {
    if replacement.len()>MAX_REPLACEMENT as usize*2 { return Err(ReplacePreviewError::Quota); }
    let normalized=replacement.replace("\r\n","\n");
    if normalized.contains('\r') || normalized.contains('\0') { return Err(ReplacePreviewError::InvalidResult); }
    let replacement=normalized.as_str();
    if budget.max_hits==0 || budget.max_hits>100 || budget.max_replacement_bytes>MAX_REPLACEMENT
        || budget.max_total_replacement_bytes>MAX_BYTES || budget.max_result_file_bytes>MAX_BYTES
        || replacement.len()>budget.max_replacement_bytes as usize {
        return Err(ReplacePreviewError::Quota);
    }
    let found=api::search_current_section(workspace,control,limits,outline,path,caret,needle,budget.max_hits)
        .map_err(ReplacePreviewError::Search)?;
    let Some(found)=found else {return Ok(None)};
    let captured=outline.captured();
    if !std::ptr::eq(captured,found.captured()) {return Err(ReplacePreviewError::InvalidResult);}
    let file=captured.snapshot().files.iter().find(|f|f.path==path).ok_or(ReplacePreviewError::InvalidResult)?;
    let text=file.text().map_err(|_|ReplacePreviewError::InvalidResult)?;
    let mut edits=Vec::with_capacity(found.hits.len());
    let mut previous_end=found.body.range.start;
    let body_end=found.body.range.start.checked_add(found.body.range.length).ok_or(ReplacePreviewError::Quota)?;
    let mut removed_bytes=0usize;let mut removed_units=0u32;
    let anchors:Vec<_>=found.hits.iter().map(|hit|&hit.anchor).collect();
    let verified=api::revalidate_analysis_anchors(workspace,control,limits,captured,&anchors)
        .map_err(ReplacePreviewError::Anchor)?;
    for (hit,verified) in found.hits.iter().zip(&verified) {
        let a=&hit.anchor;
        let end=a.range.start.checked_add(a.range.length).ok_or(ReplacePreviewError::InvalidResult)?;
        if a.document_id!=found.body.document_id || a.range.length==0 || a.range.start<found.body.range.start || end>body_end {
            return Err(ReplacePreviewError::InvalidResult);
        }
        if a.range.start<previous_end {return Err(ReplacePreviewError::Overlap);}
        if verified.selected_text()!=needle || a.range.length!=needle.encode_utf16().count() as u32 {
            return Err(ReplacePreviewError::InvalidResult);
        }
        removed_bytes=removed_bytes.checked_add(verified.selected_text().len()).ok_or(ReplacePreviewError::Quota)?;
        removed_units=removed_units.checked_add(a.range.length).ok_or(ReplacePreviewError::Quota)?;
        edits.push(ReplacePreviewEdit{anchor:a.clone(),expected_old_text:verified.selected_text().to_owned(),replacement:replacement.to_owned()});
        previous_end=end;
    }
    let added=replacement.len().checked_mul(edits.len()).ok_or(ReplacePreviewError::Quota)?;
    let result_bytes=text.len().checked_sub(removed_bytes).and_then(|n|n.checked_add(added)).ok_or(ReplacePreviewError::Quota)?;
    let original_units=u32::try_from(text.encode_utf16().count()).map_err(|_|ReplacePreviewError::Quota)?;
    let new_units=u32::try_from(replacement.encode_utf16().count()).map_err(|_|ReplacePreviewError::Quota)?
        .checked_mul(edits.len() as u32).ok_or(ReplacePreviewError::Quota)?;
    let result_units=original_units.checked_sub(removed_units).and_then(|n|n.checked_add(new_units)).ok_or(ReplacePreviewError::Quota)?;
    if added>budget.max_total_replacement_bytes as usize || result_bytes>budget.max_result_file_bytes as usize || result_bytes>limits.max_file_bytes {
        return Err(ReplacePreviewError::Quota);
    }
    if let Some(encoding)=captured.encoding(path) {
        let removed=needle.bytes().filter(|b|*b==b'\n').count().checked_mul(edits.len()).ok_or(ReplacePreviewError::Quota)?;
        let added=replacement.bytes().filter(|b|*b==b'\n').count().checked_mul(edits.len()).ok_or(ReplacePreviewError::Quota)?;
        let newlines=text.bytes().filter(|b|*b==b'\n').count().checked_sub(removed)
            .and_then(|n|n.checked_add(added)).ok_or(ReplacePreviewError::InvalidResult)?;
        let physical=result_bytes.checked_add(if encoding.crlf {newlines}else{0})
            .and_then(|n|n.checked_add(if encoding.bom {3}else{0})).ok_or(ReplacePreviewError::Quota)?;
        if physical>crate::MAX_FILE_BYTES { return Err(ReplacePreviewError::Quota); }
    }
    if file.revision.is_some() && !edits.is_empty() && needle!=replacement {
        // Apply's quota covers retained documents, excluding closed analysis files.
        let retained=workspace.transaction_snapshot_with_limits(limits).map_err(|error|
            if error.code=="snapshot_quota" {ReplacePreviewError::Quota}else{ReplacePreviewError::InvalidResult})?;
        let target=retained.files.iter().find(|f|f.path==path).ok_or(ReplacePreviewError::InvalidResult)?;
        if target.revision!=file.revision || target.utf8!=file.utf8 { return Err(ReplacePreviewError::InvalidResult); }
        let total=retained.files.iter().try_fold(0usize,|sum,f|sum.checked_add(f.utf8.len())).ok_or(ReplacePreviewError::Quota)?;
        let projected=total.checked_sub(target.utf8.len()).and_then(|n|n.checked_add(result_bytes)).ok_or(ReplacePreviewError::Quota)?;
        if projected>limits.max_total_bytes { return Err(ReplacePreviewError::Quota); }
    }
    let kind=if needle.is_empty(){ReplacePreviewKind::EmptyNeedle}else if edits.is_empty(){ReplacePreviewKind::NoHits}else{ReplacePreviewKind::Matches};
    let plan=SectionReplacePreview{captured,description:ReplacePreviewDescription{
        snapshot_id:captured.snapshot().id.clone(),epoch:captured.snapshot().epoch,
        window:found.body,needle:needle.to_owned(),replacement:replacement.to_owned(),kind,edits,
        result_file_utf8_bytes:result_bytes as u64,result_file_utf16_units:result_units}};
    revalidate_section_replace_preview(workspace,control,limits,&plan,plan.description())?;
    Ok(Some(plan))
}
/// Validation only: even an unchanged checked description cannot commit edits.
pub fn revalidate_section_replace_preview(workspace:&mut Workspace,control:&WorkspaceControl<'_>,
    limits:&SnapshotLimits,plan:&SectionReplacePreview<'_>,description:&ReplacePreviewDescription)
    ->Result<(),ReplacePreviewError> {
    let anchors:Vec<_>=std::iter::once(&plan.description.window)
        .chain(plan.description.edits.iter().map(|edit|&edit.anchor)).collect();
    let verified=api::revalidate_analysis_anchors(workspace,control,limits,plan.captured,&anchors)
        .map_err(ReplacePreviewError::Anchor)?;
    if description!=&plan.description {return Err(ReplacePreviewError::InvalidDescription);}
    for (edit,checked) in plan.description.edits.iter().zip(verified.iter().skip(1)) {
        if checked.selected_text()!=edit.expected_old_text || checked.selected_text()!=plan.description.needle {
            return Err(ReplacePreviewError::InvalidResult);
        }
    }
    Ok(())
}
