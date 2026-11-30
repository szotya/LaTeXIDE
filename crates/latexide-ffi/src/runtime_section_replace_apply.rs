//! Trusted Runtime commit boundary over the frozen immutable Core preview.
use super::{api,replace_preview_error,RuntimeOutlineService,RuntimeSectionReplacePreview};
use latexide_core::{CoreError,Result,services::transactions::WorkspaceTransactionError};
use std::{sync::{Arc,Weak},time::Instant};

/// Original sealed preview plus a private per-binding identity. No DTO/string
/// can construct, clone or deserialize either the plan or its matching ACK.
pub(crate) struct RuntimeSectionReplaceBound<'a> {
    owner:Weak<std::sync::Mutex<super::Runtime>>,
    preview:RuntimeSectionReplacePreview<'a>,
    identity:Arc<()>,
}
pub(crate) struct RuntimeSectionReplaceAckToken {
    owner:Weak<std::sync::Mutex<super::Runtime>>,
    identity:Weak<()>,
}
pub(crate) struct RuntimeSectionReplaceCommit {outcome:api::SectionReplaceApplyOutcome}
impl RuntimeSectionReplaceBound<'_> {
    pub(crate) fn description(&self)->&api::ReplacePreviewDescription {self.preview.description()}
}
impl RuntimeSectionReplaceCommit {
    pub(crate) fn outcome(&self)->&api::SectionReplaceApplyOutcome {&self.outcome}
}
fn apply_error(error:api::SectionReplaceApplyError)->CoreError {
    match error {
        api::SectionReplaceApplyError::Preview(e)=>replace_preview_error(e),
        api::SectionReplaceApplyError::Transaction(WorkspaceTransactionError::Workspace(e))=>e,
        api::SectionReplaceApplyError::Transaction(e)=>CoreError::new("section_apply_transaction",format!("Canonical memory transaction refused: {e:?}")),
        api::SectionReplaceApplyError::NotRetained=>CoreError::new("section_apply_not_retained","An edited target must already be retained by this Workspace"),
        api::SectionReplaceApplyError::InvalidPlan=>CoreError::new("section_apply_invalid_plan","Canonical section apply plan is invalid"),
    }
}
impl RuntimeOutlineService {
    /// Pure binding only; this is not approval, a commit lease or a Session token.
    pub(crate) fn bind_section_replace<'a>(&self,preview:RuntimeSectionReplacePreview<'a>,
        display:&api::ReplacePreviewDescription)->Result<(RuntimeSectionReplaceBound<'a>,RuntimeSectionReplaceAckToken)> {
        self.revalidate_section_replace_preview(&preview,display)?;
        let identity=Arc::new(());
        let ack=RuntimeSectionReplaceAckToken{owner:self.owner.clone(),identity:Arc::downgrade(&identity)};
        Ok((RuntimeSectionReplaceBound{owner:self.owner.clone(),preview,identity},ack))
    }
    /// Consume the exact opaque plan and ACK once. The final Runtime context,
    /// display/anchor checks, Core typed binding and one atomic memory commit all
    /// execute under the one original MutexGuard. No Save or wire is introduced.
    pub(crate) fn commit_section_replace(&self,bound:RuntimeSectionReplaceBound<'_>,
        ack:RuntimeSectionReplaceAckToken,display:&api::ReplacePreviewDescription,origin:&str)
        ->Result<RuntimeSectionReplaceCommit> {
        if !Weak::ptr_eq(&self.owner,&bound.owner) || !Weak::ptr_eq(&self.owner,&ack.owner) {
            return Err(CoreError::new("runtime_analysis_owner_mismatch","Section plan or ACK belongs to another Runtime"));
        }
        if !Weak::ptr_eq(&ack.identity,&Arc::downgrade(&bound.identity)) {
            return Err(CoreError::new("runtime_section_apply_ack_mismatch","ACK does not belong to this opaque binding"));
        }
        let frame=bound.preview.frame;
        self.gate.with_revalidated_runtime(&frame.capture,|runtime| {
            let start=Instant::now();
            let observe=||latexide_core::contracts::CallContext{active_snapshot:Some(frame.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)),..Default::default()};
            let control=api::WorkspaceControl{observe:&observe};
            api::revalidate_section_replace_preview(&mut runtime.workspace,&control,&self.limits,
                &bound.preview.preview,display).map_err(replace_preview_error)?;
            let outcome=api::apply_current_section_replace(&mut runtime.workspace,&control,&self.limits,
                bound.preview.preview,origin).map_err(apply_error)?;
            Ok(RuntimeSectionReplaceCommit{outcome})
        })
    }
}
