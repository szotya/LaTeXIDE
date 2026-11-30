//! Disk+dirty analysis through the existing authoritative Workspace owner.
//! Mutable access is scoped to capture and full P00 revalidation, never scanning.
//! The snapshot is read-only input, not a second document store or host authority.
//! The caller owns synchronization/authentication and must revalidate again at
//! later acceptance. Synchronous capture/checkpoints are no hard deadline or
//! filesystem race isolation. No Save, TeX launch, watcher or Runtime is added.
use super::{AnalysisHost, Checkpoint, LanguageService, MAX_BYTES, MAX_FILES};
use latexide_contracts::{
    CallContext, SnapshotLimits, WorkspaceSnapshot, common::MAX_FILE_BYTES,
    language::{AnalysisBudget, AnalysisResult, LanguageError, LanguagePort},
};
use latexide_core::Workspace;


use std::cell::RefCell;

/// A trusted owner lends its actual Workspace only for this operation. Runtime
/// consumers can implement this trait on their existing owner/lock wrapper;
/// copying a disk tree does not establish the required host ownership.
pub trait WorkspaceOwner {
    fn with_workspace<R>(
        &self, operation: impl FnOnce(&mut Workspace) -> R,
    ) -> Result<R, LanguageError>;
}

impl WorkspaceOwner for RefCell<Workspace> {
    fn with_workspace<R>(
        &self, operation: impl FnOnce(&mut Workspace) -> R,
    ) -> Result<R, LanguageError> {
        let mut workspace = self.try_borrow_mut().map_err(|_| LanguageError::StaleSnapshot)?;
        Ok(operation(&mut workspace))
    }
}

/// The owner is borrowed, while its mutable Workspace loan is released before
/// callbacks and scanning. Caller-provided snapshot IDs never supply authority.
pub struct WorkspaceAnalysisHost<'owner, O: ?Sized, F> {
    owner: &'owner O,
    snapshot: WorkspaceSnapshot,
    observe: F,
}

impl<'owner, O: WorkspaceOwner + ?Sized, F: Fn(Checkpoint) -> CallContext>
    WorkspaceAnalysisHost<'owner, O, F>
{
    pub fn capture(owner: &'owner O, budget: &AnalysisBudget, observe: F)
        -> Result<Self, LanguageError>
    {
        let limits = SnapshotLimits {
            max_files: (budget.max_files as usize).min(MAX_FILES),
            max_file_bytes: MAX_FILE_BYTES,
            max_total_bytes: budget.max_bytes.min(MAX_BYTES) as usize,
        };
        let snapshot = owner.with_workspace(|workspace|
            workspace.analysis_snapshot_with_limits(&limits))?
            .map_err(|error| if error.code == "analysis_quota" {
                LanguageError::Quota
            } else { LanguageError::StaleSnapshot })?;
        Ok(Self { owner, snapshot, observe })
    }

    pub fn captured_snapshot(&self) -> &WorkspaceSnapshot { &self.snapshot }

    pub fn analyze(&self, root: String, budget: AnalysisBudget)
        -> Result<AnalysisResult, LanguageError>
    {
        LanguageService::new(self).analyze(&self.snapshot, root, budget)
    }

    pub(crate) fn analyze_detailed(&self, root: String, budget: AnalysisBudget)
        -> Result<super::DetailedAnalysis, LanguageError>
    { LanguageService::new(self).analyze_detailed(&self.snapshot, root, budget) }
}

impl<O: WorkspaceOwner + ?Sized, F: Fn(Checkpoint) -> CallContext>
    AnalysisHost for WorkspaceAnalysisHost<'_, O, F>
{
    fn context(&self, at: Checkpoint) -> CallContext {
        let mut context = (self.observe)(at);
        context.active_snapshot = Some(self.snapshot.id.clone());
        context
    }

    fn is_current(&self, expected: &WorkspaceSnapshot) -> bool {
        self.owner.with_workspace(|workspace|
            workspace.revalidate_analysis_snapshot(expected).is_ok()).unwrap_or(false)
    }
}

// Explicit legacy retained-buffer adapter for the unchanged eight bridge
// regression bodies. It is never a fallback for failed disk capture.
/// The observation callback supplies fresh trusted-caller cancellation/time
/// observations. Its active_snapshot field is ignored: identity comes only from
/// the actual Workspace capture. The callback is not decoded client authority.
pub struct RetainedWorkspaceAnalysisHost<'workspace, F> {
    workspace: &'workspace Workspace,
    snapshot: WorkspaceSnapshot,
    observe: F,
}

impl<'workspace, F: Fn(Checkpoint) -> CallContext> RetainedWorkspaceAnalysisHost<'workspace, F> {
    /// Lower the capture budgets before cloning retained logical UTF8.
    /// Existing Workspace open-document/file limits remain authoritative.
    pub fn capture(
        workspace: &'workspace Workspace, budget: &AnalysisBudget, observe: F,
    ) -> Result<Self, LanguageError> {
        let limits = SnapshotLimits {
            max_files: (budget.max_files as usize).min(MAX_FILES),
            max_file_bytes: MAX_FILE_BYTES,
            max_total_bytes: budget.max_bytes.min(MAX_BYTES) as usize,
        };
        let snapshot = workspace.transaction_snapshot_with_limits(&limits).map_err(|error| {
            if error.code == "snapshot_quota" { LanguageError::Quota }
            else { LanguageError::StaleSnapshot }
        })?;
        Ok(Self { workspace, snapshot, observe })
    }

    pub fn captured_snapshot(&self) -> &WorkspaceSnapshot { &self.snapshot }

    /// Analyze this host capture. A caller does not provide the snapshot here.
    pub fn analyze(&self, root: String, budget: AnalysisBudget) -> Result<AnalysisResult, LanguageError> {
        LanguageService::new(self).analyze(&self.snapshot, root, budget)
    }
}

impl<F: Fn(Checkpoint) -> CallContext> AnalysisHost for RetainedWorkspaceAnalysisHost<'_, F> {
    fn context(&self, at: Checkpoint) -> CallContext {
        let mut observed = (self.observe)(at);
        observed.active_snapshot = Some(self.snapshot.id.clone());
        observed
    }

    fn is_current(&self, expected: &WorkspaceSnapshot) -> bool {
        self.workspace.revalidate_transaction_snapshot(expected).is_ok()
    }
}
