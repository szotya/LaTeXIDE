//! Trusted Core apply consumer of the opaque section replacement preview.
//! Caller retains the actual exclusive Workspace/Runtime owner guard throughout.
use super::workspace_adapter::{self as api,WorkspaceControl,SectionReplacePreview,
    ReplacePreviewError,ReplacePreviewKind};
use crate::{Workspace,DocumentInfo,services::transactions::{TransactionService,WorkspaceTransactionError}};
use latexide_contracts::{SnapshotLimits,RevisionedEdit};
#[derive(Debug)]
pub enum SectionReplaceApplyError {Preview(ReplacePreviewError),Transaction(WorkspaceTransactionError),NotRetained,InvalidPlan}
#[derive(Debug)]
pub enum SectionReplaceApplyOutcome {
    NoChanges{kind:ReplacePreviewKind},
    Applied{documents:Vec<DocumentInfo>,edit_count:usize},
}
/// No display DTO or arbitrary edit vector is accepted. The real mutable owner
/// is the authority, while the consumed private preview supplies exact bindings.
pub fn apply_current_section_replace(workspace:&mut Workspace,control:&WorkspaceControl<'_>,
    limits:&SnapshotLimits,plan:SectionReplacePreview<'_>,origin:&str)
    ->Result<SectionReplaceApplyOutcome,SectionReplaceApplyError> {
    api::revalidate_section_replace_preview(workspace,control,limits,&plan,plan.description())
        .map_err(SectionReplaceApplyError::Preview)?;
    let d=plan.description();
    if d.edits.is_empty() || d.needle==d.replacement {
        return Ok(SectionReplaceApplyOutcome::NoChanges{kind:d.kind});
    }
    let revision=d.window.revision.ok_or(SectionReplaceApplyError::NotRetained)?;
    let mut edits=Vec::with_capacity(d.edits.len());
    for edit in &d.edits {
        if edit.anchor.document_id!=d.window.document_id || edit.anchor.revision!=Some(revision)
            || edit.anchor.content_sha256!=d.window.content_sha256
            || edit.expected_old_text!=d.needle || edit.replacement!=d.replacement {
            return Err(SectionReplaceApplyError::InvalidPlan);
        }
        edits.push(RevisionedEdit{document_id:edit.anchor.document_id.clone(),expected_revision:revision,
            start_utf16:edit.anchor.range.start,length_utf16:edit.anchor.range.length,replacement:edit.replacement.clone()});
    }
    let service=TransactionService::new(limits.clone());
    let prepared=service.prepare_workspace_transaction(workspace,edits)
        .map_err(SectionReplaceApplyError::Transaction)?;
    // The retained transaction capture and the analysis capture have distinct
    // scopes. Recheck the original complete analysis frame as the last host read.
    api::revalidate_section_replace_preview(workspace,control,limits,&plan,plan.description())
        .map_err(SectionReplaceApplyError::Preview)?;
    let documents=service.commit_workspace_transaction(workspace,prepared,origin)
        .map_err(SectionReplaceApplyError::Transaction)?;
    Ok(SectionReplaceApplyOutcome::Applied{documents,edit_count:d.edits.len()})
}
