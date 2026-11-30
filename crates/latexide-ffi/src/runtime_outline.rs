//! Internal outline over the existing Runtime and canonical Core projection.
//!
//! Only Weak/context/capture observations are retained. Core's synchronous
//! outline API needs one scoped mutable Workspace loan; no guard escapes it.
//! The result is the unchanged Core model, never another editable source store.
use super::{Runtime, analysis_capture::{RuntimeAnalysisCapture, RuntimeAnalysisGate}};
use latexide_core::{CoreError, Result, MAX_FILE_BYTES, contracts::{
    CallContext, SnapshotLimits, WorkspaceSnapshot, language::LanguageError,
}, services::navigation::workspace_adapter::{
    self as api, AdapterError, OutlineBudget, OutlineError, VerifiedAnchor,
    WorkspaceControl, WorkspaceOutline,
}};
use std::{sync::{Arc, Mutex, MutexGuard, TryLockError, Weak}, time::Instant};

pub(crate) struct RuntimeOutlineService {
    owner: Weak<Mutex<Runtime>>,
    gate: RuntimeAnalysisGate,
    limits: SnapshotLimits,
    budget: OutlineBudget,
}
pub(crate) struct RuntimeOutlineResult {
    capture: RuntimeAnalysisCapture,
    outline: WorkspaceOutline,
}
impl RuntimeOutlineResult {
    pub(crate) fn snapshot(&self) -> &WorkspaceSnapshot { self.capture.snapshot() }
    pub(crate) fn outline(&self) -> &WorkspaceOutline { &self.outline }
}
/// Opaque Runtime binding over the original immutable Core preview. Display
/// copies cannot construct this value or replace its original owner/capture.
pub(crate) struct RuntimeSectionReplacePreview<'a> {
    frame: &'a RuntimeOutlineResult,
    preview: api::SectionReplacePreview<'a>,
}
impl RuntimeSectionReplacePreview<'_> {
    pub(crate) fn description(&self) -> &api::ReplacePreviewDescription { self.preview.description() }
    pub(crate) fn captured(&self) -> &api::CapturedWorkspaceSnapshot { self.preview.captured() }
}
fn limits() -> SnapshotLimits {
    SnapshotLimits { max_files:32, max_file_bytes:MAX_FILE_BYTES, max_total_bytes:1024*1024 }
}
fn unavailable() -> CoreError {
    CoreError::new("runtime_unavailable", "Outline Runtime owner is gone or poisoned")
}
fn try_runtime(owner: &Arc<Mutex<Runtime>>) -> Result<MutexGuard<'_, Runtime>> {
    owner.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => CoreError::new("runtime_busy", "Outline Runtime is busy"),
        TryLockError::Poisoned(_) => unavailable(),
    })
}
fn outline_error(error: OutlineError) -> CoreError {
    let code = match &error {
        OutlineError::Quota | OutlineError::Adapter(AdapterError::Quota)
            | OutlineError::Language(LanguageError::Quota) => "outline_quota",
        OutlineError::Adapter(AdapterError::StaleSnapshot | AdapterError::ChangedOnRead | AdapterError::ForeignWorkspace)
            | OutlineError::Language(LanguageError::StaleSnapshot) => "stale_analysis_snapshot",
        OutlineError::Adapter(AdapterError::Cancelled) | OutlineError::Language(LanguageError::Cancelled) => "outline_cancelled",
        OutlineError::Adapter(AdapterError::OutsideRoot) => "analysis_outside_root",
        OutlineError::Adapter(AdapterError::IncompleteAnalysis) => "analysis_incomplete",
        OutlineError::InvalidItem => "outline_invalid_item",
        OutlineError::InvalidCaret => "outline_invalid_caret",
        _ => "outline_invalid_result",
    };
    CoreError::new(code, format!("Canonical outline provider refused: {error:?}"))
}
fn section_search_error(error: api::SectionSearchError) -> CoreError {
    match error {
        api::SectionSearchError::Outline(error) => outline_error(error),
        api::SectionSearchError::Anchor(error) => outline_error(OutlineError::Adapter(error)),
        api::SectionSearchError::Search(error) => {
            use latexide_core::contracts::navigation::SearchError;
            let code = match &error {
                SearchError::Quota => "outline_search_quota",
                SearchError::Cancelled => "outline_cancelled",
                SearchError::StaleCursor => "stale_analysis_snapshot",
                SearchError::InvalidRegex => "outline_search_invalid_query",
            };
            CoreError::new(code, format!("Canonical section search refused: {error:?}"))
        }
        api::SectionSearchError::InvalidWindow => CoreError::new(
            "outline_search_invalid_window", "Canonical section body window is invalid"),
    }
}
fn replace_preview_error(error: api::ReplacePreviewError) -> CoreError {
    match error {
        api::ReplacePreviewError::Search(error) => section_search_error(error),
        api::ReplacePreviewError::Anchor(error) => outline_error(OutlineError::Adapter(error)),
        api::ReplacePreviewError::Quota => CoreError::new("outline_preview_quota", "Replacement preview exceeds its whole-result budget"),
        api::ReplacePreviewError::Overlap => CoreError::new("outline_preview_overlap", "Replacement preview edits overlap"),
        api::ReplacePreviewError::InvalidResult => CoreError::new("outline_preview_invalid_result", "Canonical replacement preview is invalid"),
        api::ReplacePreviewError::InvalidDescription => CoreError::new("outline_preview_invalid_description", "Display data differs from the opaque replacement preview"),
    }
}
impl RuntimeOutlineService {
    pub(crate) fn new(owner: &Arc<Mutex<Runtime>>) -> Self {
        Self::with_limits(owner, limits(), OutlineBudget::default())
    }
    /// Internal callers can lower capture ceilings; Core applies its original
    /// outline budget caps. No wire-supplied quota or host identity is accepted.
    pub(crate) fn with_limits(owner: &Arc<Mutex<Runtime>>, requested: SnapshotLimits, budget: OutlineBudget) -> Self {
        let ceiling = limits();
        Self { owner:Arc::downgrade(owner), gate:RuntimeAnalysisGate::new(owner),
            limits:SnapshotLimits { max_files:requested.max_files.min(ceiling.max_files),
                max_file_bytes:requested.max_file_bytes.min(ceiling.max_file_bytes),
                max_total_bytes:requested.max_total_bytes.min(ceiling.max_total_bytes) }, budget }
    }
    pub(crate) fn capture(&self) -> Result<RuntimeOutlineResult> {
        let capture = self.gate.capture_with_limits(&self.limits)?;
        self.gate.revalidate(&capture)?;
        let outline = {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(capture.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(capture.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            let outline = api::workspace_outline(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, self.budget).map_err(outline_error)?;
            if outline.captured().snapshot() != capture.snapshot() {
                return Err(CoreError::new("stale_analysis_snapshot", "Core outline differs from this Runtime capture"));
            }
            outline
        };
        // The Core loan, mutex guard and temporary strong owner are all gone.
        self.gate.revalidate(&capture)?;
        Ok(RuntimeOutlineResult { capture, outline })
    }
    pub(crate) fn revalidate(&self, value: &RuntimeOutlineResult) -> Result<()> {
        self.gate.revalidate(&value.capture)?;
        if value.outline.captured().snapshot() != value.snapshot() {
            return Err(CoreError::new("stale_analysis_snapshot", "Outline capture binding changed"));
        }
        Ok(())
    }
    pub(crate) fn select_item(&self, value: &RuntimeOutlineResult, index: usize) -> Result<VerifiedAnchor> {
        self.revalidate(value)?;
        let selected = {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(value.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(value.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            api::revalidate_outline_item(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, &value.outline, index).map_err(outline_error)?
        };
        self.gate.revalidate(&value.capture)?;
        Ok(selected)
    }
    /// Read-only path + absolute logical UTF16 caret lookup in this exact frame.
    /// Core returns borrowed items/ancestors; no source serialization or parser,
    /// Save/apply, editor open, or second outline model is introduced here.
    pub(crate) fn current_section<'a>(&self, value: &'a RuntimeOutlineResult, path: &str, caret_utf16: u32)
        -> Result<Option<api::CurrentSection<'a>>>
    {
        self.revalidate(value)?;
        let section = {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(value.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(value.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            api::current_outline_section(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, &value.outline, path, caret_utf16).map_err(outline_error)?
        };
        self.gate.revalidate(&value.capture)?;
        Ok(section)
    }

    /// Literal body search in this exact Runtime-outline frame. Both section
    /// selection and hits borrow/bind the canonical Core capture, not a recapture
    /// model. This read-only query never opens, edits, saves or serializes source.
    pub(crate) fn search_current_section<'a>(&self, value: &'a RuntimeOutlineResult,
        path: &str, caret_utf16: u32, needle: &str, max_hits: u32)
        -> Result<Option<api::CurrentSectionSearch<'a>>>
    {
        self.revalidate(value)?;
        let result = {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(value.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(value.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            api::search_current_section(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, &value.outline, path, caret_utf16, needle, max_hits)
                .map_err(section_search_error)?
        };
        self.gate.revalidate(&value.capture)?;
        Ok(result)
    }
    /// Preview only. The original Core object and Runtime frame stay private;
    /// no editable display row or checked description becomes edit authority.
    pub(crate) fn preview_current_section_replace<'a>(&self, value: &'a RuntimeOutlineResult,
        path: &str, caret_utf16: u32, needle: &str, replacement: &str, budget: api::ReplacePreviewLimits)
        -> Result<Option<RuntimeSectionReplacePreview<'a>>>
    {
        self.revalidate(value)?;
        let preview = {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(value.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(value.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            let preview = api::preview_current_section_replace(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, &value.outline, path, caret_utf16, needle, replacement, budget).map_err(replace_preview_error)?;
            if preview.as_ref().is_some_and(|p| !std::ptr::eq(p.captured(), value.outline.captured())) {
                return Err(CoreError::new("outline_preview_invalid_result", "Preview belongs to another outline capture"));
            }
            preview
        };
        self.gate.revalidate(&value.capture)?;
        Ok(preview.map(|preview| RuntimeSectionReplacePreview { frame:value, preview }))
    }
    /// Validation only, including detached display consistency. Success returns
    /// no transaction, token, apply handle or Save authority.
    pub(crate) fn revalidate_section_replace_preview(&self, value: &RuntimeSectionReplacePreview<'_>,
        display: &api::ReplacePreviewDescription) -> Result<()>
    {
        self.revalidate(value.frame)?;
        {
            let owner = self.owner.upgrade().ok_or_else(unavailable)?;
            let mut runtime = try_runtime(&owner)?;
            runtime.workspace.revalidate_analysis_snapshot(value.frame.snapshot())?;
            let start = Instant::now();
            let observe = || CallContext { active_snapshot:Some(value.frame.snapshot().id.clone()),
                elapsed_ms:u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
                deadline_ms:Some(self.budget.deadline_ms.min(10000)), ..CallContext::default() };
            api::revalidate_section_replace_preview(&mut runtime.workspace, &WorkspaceControl { observe:&observe },
                &self.limits, &value.preview, display).map_err(replace_preview_error)?;
        }
        self.gate.revalidate(&value.frame.capture)
    }
}

#[path = "runtime_section_replace_apply.rs"]
mod section_apply;
pub(crate) use section_apply::{RuntimeSectionReplaceBound, RuntimeSectionReplaceAckToken, RuntimeSectionReplaceCommit};
