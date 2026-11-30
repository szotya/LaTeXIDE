//! Navigation over actual host-owned retained or disk+dirty Workspace captures.
//!
//! Snapshot ID/epoch are never supplied by this adapter's caller. The unchanged
//! P00 Workspace API captures them and revalidates each returned frame against
//! the same owner. CallContext supplies only fresh host activity/cancellation
//! observations; its strings do not grant authority or mint a capture.
//! Analysis entry points borrow the same Workspace mutably for P00's analysis
//! epoch; they never open an editor buffer or create a second document store.
//! Physical BOM/CRLF observations remain separate from canonical logical UTF8.
//! Closed analysis rows have no exposed physical receipt: encoding is unknown.
//! This backend returns checked data, not UI navigation, authentication or Save.

use latexide_core::{CoreError, DocumentSnapshot, LineEnding, Workspace};
use latexide_contracts::{CallContext, SnapshotLimits, SourceAnchor, WorkspaceSnapshot,
    navigation::{NavigationPort, SearchError, SearchPage, SearchQuery}};
use super::history::{HistoryError, NavigationHistory};
use std::{collections::BTreeMap, path::PathBuf};
pub use super::current_section_search::{CurrentSectionSearch, SectionSearchError};
pub use super::current_section_replace_apply::{apply_current_section_replace,SectionReplaceApplyError,SectionReplaceApplyOutcome};
pub use super::current_section_replace_preview::{preview_current_section_replace, revalidate_section_replace_preview,
    SectionReplacePreview, ReplacePreviewDescription, ReplacePreviewEdit, ReplacePreviewKind, ReplacePreviewLimits, ReplacePreviewError};

/// Complete literal, case-sensitive search in the current heading's contiguous
/// body, including nested source and stopping before the next peer/ancestor.
/// Preamble is None; empty needle/body has no hits. A page overflow is a whole
/// quota refusal. All anchors and previews are confined to the same captured body.
pub fn search_current_section<'a>(workspace: &mut Workspace, control: &WorkspaceControl<'_>,
    limits: &SnapshotLimits, outline: &'a WorkspaceOutline, path: &str,
    caret_utf16: u32, needle: &str, max_hits: u32)
    -> Result<Option<CurrentSectionSearch<'a>>, SectionSearchError> {
    super::current_section_search::search(workspace,control,limits,outline,path,caret_utf16,needle,max_hits)
}

#[path = "outline.rs"]
mod outline;
pub use outline::{CurrentSection, OutlineBudget, OutlineError, OutlineItem, OutlineKind, OutlineProvenance,
    OutlineScope, OutlineTitle, UnsupportedTitle, WorkspaceOutline};

/// Static source-outline over this owner's whole disk+dirty analysis capture.
pub fn workspace_outline(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                         budget: OutlineBudget) -> Result<WorkspaceOutline, OutlineError> {
    outline::capture(workspace, control, limits, budget)
}
/// Item selection revalidates the same complete capture, not only that file.
pub fn revalidate_outline_item(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                               outline: &WorkspaceOutline, index: usize) -> Result<VerifiedAnchor, OutlineError> {
    outline::revalidate(workspace, control, limits, outline, index)
}

/// Current static heading at an absolute, scalar-safe logical UTF16 caret.
/// A heading starts inclusively at its command anchor; EOF is allowed. Before
/// the first heading in this captured file return None. Labels are skipped.
/// Unknown paths, beyond-EOF and surrogate-splitting carets are InvalidCaret.
/// Full capture/limit/staleness refusal precedes caret validation. Unsupported
/// titles remain the original borrowed items; no expanded title is invented.
pub fn current_outline_section<'a>(workspace: &mut Workspace, control: &WorkspaceControl<'_>,
                                  limits: &SnapshotLimits, outline: &'a WorkspaceOutline,
                                  path: &str, caret_utf16: u32)
    -> Result<Option<CurrentSection<'a>>, OutlineError> {
    outline::current_section(workspace, control, limits, outline, path, caret_utf16)
}

/// Trusted host observations only. There is no caller snapshot ID/epoch field.
pub struct WorkspaceControl<'a> {
    pub observe: &'a dyn Fn() -> CallContext,
}
#[derive(Debug, Clone, PartialEq)]
pub enum AdapterError {
    Quota, Cancelled, StaleSnapshot, MissingDocument, ForeignWorkspace,
    ChangedOnRead, InvalidAnchor, InvalidResult, Search(SearchError), History(HistoryError),
    OutsideRoot, IncompleteAnalysis,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalEncoding { pub bom: bool, pub crlf: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaptureKind { Retained, Analysis }
#[derive(Debug, Clone, PartialEq)]
pub struct CapturedWorkspaceSnapshot {
    root: PathBuf,
    kind: CaptureKind,
    snapshot: WorkspaceSnapshot,
    encodings: BTreeMap<String, PhysicalEncoding>,
}
impl CapturedWorkspaceSnapshot {
    pub fn snapshot(&self) -> &WorkspaceSnapshot { &self.snapshot }
    /// Retained Document serialization metadata only. None is unknown, not
    /// proof that a closed file lacks a physical BOM or uses LF line endings.
    pub fn encoding(&self, id: &str) -> Option<PhysicalEncoding> { self.encodings.get(id).copied() }
}
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceSearchPage { captured: CapturedWorkspaceSnapshot, page: SearchPage }
impl WorkspaceSearchPage {
    pub fn captured(&self) -> &CapturedWorkspaceSnapshot { &self.captured }
    pub fn page(&self) -> &SearchPage { &self.page }
}
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedAnchor { anchor: SourceAnchor, selected_text: String }
impl VerifiedAnchor {
    pub fn anchor(&self) -> &SourceAnchor { &self.anchor }
    pub fn selected_text(&self) -> &str { &self.selected_text }
}
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceHistorySelection { captured: CapturedWorkspaceSnapshot, selected: VerifiedAnchor }
impl WorkspaceHistorySelection {
    pub fn captured(&self) -> &CapturedWorkspaceSnapshot { &self.captured }
    pub fn selected(&self) -> &VerifiedAnchor { &self.selected }
}
fn guard(control: &WorkspaceControl<'_>, id: Option<&str>, reading: bool) -> Result<(), AdapterError> {
    let context = (control.observe)();
    if context.cancelled || context.deadline_ms.is_some_and(|end| context.elapsed_ms >= end) {
        return Err(AdapterError::Cancelled);
    }
    if id.is_some_and(|id| context.active_snapshot.as_deref() != Some(id)) {
        return Err(if reading { AdapterError::ChangedOnRead } else { AdapterError::StaleSnapshot });
    }
    Ok(())
}
fn encoding(document: &DocumentSnapshot) -> PhysicalEncoding {
    PhysicalEncoding { bom: document.bom, crlf: matches!(document.line_ending, LineEnding::Crlf) }
}
fn bounded(limits: &SnapshotLimits) -> SnapshotLimits {
    SnapshotLimits {
        max_files: limits.max_files.min(latexide_core::MAX_OPEN_DOCUMENTS),
        max_file_bytes: limits.max_file_bytes.min(latexide_core::MAX_FILE_BYTES),
        max_total_bytes: limits.max_total_bytes.min(8 * 1024 * 1024),
    }
}
fn capture_error(error: CoreError) -> AdapterError {
    if error.code == "snapshot_quota" { AdapterError::Quota } else { AdapterError::InvalidResult }
}

pub fn capture(workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
    -> Result<CapturedWorkspaceSnapshot, AdapterError>
{
    guard(control, None, false)?;
    let snapshot = workspace.transaction_snapshot_with_limits(&bounded(limits)).map_err(capture_error)?;
    guard(control, Some(&snapshot.id), false)?;
    let mut encodings = BTreeMap::new();
    for file in &snapshot.files {
        if file.path.len() > 4096 { return Err(AdapterError::Quota); }
        let document = workspace.snapshot(&file.path).map_err(|_| AdapterError::MissingDocument)?;
        if document.id != file.path || Some(document.revision) != file.revision
            || document.dirty != file.dirty || document.text.as_bytes() != file.utf8
        { return Err(AdapterError::ChangedOnRead); }
        encodings.insert(file.path.clone(), encoding(&document));
        guard(control, Some(&snapshot.id), true)?;
    }
    workspace.revalidate_transaction_snapshot(&snapshot).map_err(|_| AdapterError::ChangedOnRead)?;
    guard(control, Some(&snapshot.id), true)?;
    Ok(CapturedWorkspaceSnapshot { root: workspace.root().to_path_buf(), kind: CaptureKind::Retained, snapshot, encodings })
}
fn current_capture(workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                   expected: &CapturedWorkspaceSnapshot) -> Result<CapturedWorkspaceSnapshot, AdapterError> {
    guard(control, None, false)?;
    if workspace.root() != expected.root { return Err(AdapterError::ForeignWorkspace); }
    if expected.kind != CaptureKind::Retained { return Err(AdapterError::StaleSnapshot); }
    workspace.revalidate_transaction_snapshot(&expected.snapshot).map_err(|_| AdapterError::StaleSnapshot)?;
    let current = capture(workspace, control, limits)?;
    if current.snapshot != expected.snapshot || current.encodings != expected.encodings {
        return Err(AdapterError::StaleSnapshot);
    }
    Ok(current)
}

fn analysis_limits(limits: &SnapshotLimits) -> SnapshotLimits {
    // The unchanged literal provider accepts at most128 files/8MiB. Disk rows
    // do not consume the editor's ten retained-document slots.
    SnapshotLimits { max_files: limits.max_files.min(128),
        max_file_bytes: limits.max_file_bytes.min(latexide_core::MAX_FILE_BYTES),
        max_total_bytes: limits.max_total_bytes.min(8 * 1024 * 1024) }
}
fn analysis_error(error: CoreError) -> AdapterError {
    match error.code.as_str() {
        "analysis_quota" => AdapterError::Quota,
        "analysis_outside_root" => AdapterError::OutsideRoot,
        "analysis_incomplete" => AdapterError::IncompleteAnalysis,
        _ => AdapterError::InvalidResult,
    }
}

/// Complete selected disk+dirty capture from P00's actual Workspace producer.
/// Host activity must observe this owner's analysis ID, not a retained ID or
/// caller-minted label. The returned capture is data, not future edit authority.
pub fn capture_analysis(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
    -> Result<CapturedWorkspaceSnapshot, AdapterError>
{
    guard(control, None, false)?;
    let snapshot = workspace.analysis_snapshot_with_limits(&analysis_limits(limits)).map_err(analysis_error)?;
    guard(control, Some(&snapshot.id), false)?;
    let mut encodings = BTreeMap::new();
    for file in &snapshot.files {
        if file.path.len() > 4096 { return Err(AdapterError::Quota); }
        // Only a real retained revision permits an editor metadata observation.
        // revisionNone stays None; no open_document call, revision synthesis or
        // BOM/CRLF inference from logical UTF8 is allowed for closed files.
        if let Some(revision) = file.revision {
            let document = workspace.snapshot(&file.path).map_err(|_| AdapterError::MissingDocument)?;
            if document.id != file.path || document.revision != revision
                || document.dirty != file.dirty || document.text.as_bytes() != file.utf8
            { return Err(AdapterError::ChangedOnRead); }
            encodings.insert(file.path.clone(), encoding(&document));
        }
        guard(control, Some(&snapshot.id), true)?;
    }
    workspace.revalidate_analysis_snapshot(&snapshot).map_err(|_| AdapterError::ChangedOnRead)?;
    guard(control, Some(&snapshot.id), true)?;
    Ok(CapturedWorkspaceSnapshot { root: workspace.root().to_path_buf(), kind: CaptureKind::Analysis, snapshot, encodings })
}
fn current_analysis(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                    expected: &CapturedWorkspaceSnapshot) -> Result<CapturedWorkspaceSnapshot, AdapterError> {
    guard(control, None, false)?;
    if workspace.root() != expected.root { return Err(AdapterError::ForeignWorkspace); }
    if expected.kind != CaptureKind::Analysis { return Err(AdapterError::StaleSnapshot); }
    workspace.revalidate_analysis_snapshot(&expected.snapshot).map_err(|_| AdapterError::StaleSnapshot)?;
    let current = capture_analysis(workspace, control, limits)?;
    if current.snapshot != expected.snapshot || current.encodings != expected.encodings {
        return Err(AdapterError::StaleSnapshot);
    }
    Ok(current)
}

/// Re-read the whole selected analysis set before returning a checked anchor.
pub fn revalidate_analysis_anchor(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                                  captured: &CapturedWorkspaceSnapshot, anchor: &SourceAnchor) -> Result<VerifiedAnchor, AdapterError> {
    let current = current_analysis(workspace, control, limits, captured)?;
    let verified = checked_anchor(captured, &current, anchor, true)?;
    workspace.revalidate_analysis_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
    guard(control, Some(&current.snapshot.id), true)?;
    Ok(verified)
}

/// One immutable full-frame validation per batch, with every anchor checked
/// against that exact frame and a final whole-frame/control check retained.
pub(super) fn revalidate_analysis_anchors(workspace: &mut Workspace, control: &WorkspaceControl<'_>,
    limits: &SnapshotLimits, captured: &CapturedWorkspaceSnapshot, anchors: &[&SourceAnchor])
    -> Result<Vec<VerifiedAnchor>, AdapterError>
{
    let current = current_analysis(workspace, control, limits, captured)?;
    let mut verified = Vec::with_capacity(anchors.len());
    for anchor in anchors {
        guard(control, Some(&current.snapshot.id), true)?;
        verified.push(checked_anchor(captured, &current, anchor, true)?);
    }
    workspace.revalidate_analysis_snapshot(current.snapshot()).map_err(|_|AdapterError::StaleSnapshot)?;
    guard(control, Some(&current.snapshot.id), true)?;
    Ok(verified)
}

/// Literal search through the existing port over the actual complete analysis
/// capture. No disk crawler, source store, or fabricated hits live in this adapter.
pub fn search_analysis_workspace(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                                 port: &impl NavigationPort, query: SearchQuery) -> Result<WorkspaceSearchPage, AdapterError> {
    let captured = capture_analysis(workspace, control, limits)?;
    let requested_max_results = query.max_results as usize;
    let page = port.search(captured.snapshot(), query).map_err(AdapterError::Search)?;
    checked_page(&captured, &page, requested_max_results)?;
    let current = current_analysis(workspace, control, limits, &captured)?;
    for hit in &page.hits {
        guard(control, Some(&current.snapshot.id), true)?;
        checked_anchor(&captured, &current, &hit.anchor, false)?;
    }
    workspace.revalidate_analysis_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
    guard(control, Some(&current.snapshot.id), true)?;
    Ok(WorkspaceSearchPage { captured, page })
}

fn checked_page(captured: &CapturedWorkspaceSnapshot, page: &SearchPage, requested_max_results: usize)
    -> Result<(), AdapterError> {
    if page.snapshot_id != captured.snapshot.id || page.hits.len() > 100
        || page.hits.len() > requested_max_results
        || page.next_cursor.as_ref().is_some_and(|c| c.len() > 256)
        || page.hits.iter().any(|h| h.preview.len() > 160)
    { return Err(AdapterError::InvalidResult); }
    Ok(())
}
fn checked_anchor(expected: &CapturedWorkspaceSnapshot, current: &CapturedWorkspaceSnapshot,
                  anchor: &SourceAnchor, allow_empty: bool) -> Result<VerifiedAnchor, AdapterError> {
    if !current.snapshot.files.iter().any(|file| file.path == anchor.document_id) {
        return Err(AdapterError::MissingDocument);
    }
    if (!allow_empty && anchor.range.length == 0)
        || anchor.validate_in(&expected.snapshot).is_err() || anchor.validate_in(&current.snapshot).is_err()
    { return Err(AdapterError::InvalidAnchor); }
    let file = current.snapshot.files.iter().find(|file| file.path == anchor.document_id)
        .ok_or(AdapterError::MissingDocument)?;
    let text = std::str::from_utf8(&file.utf8).map_err(|_| AdapterError::InvalidAnchor)?;
    let end = anchor.range.start.checked_add(anchor.range.length).ok_or(AdapterError::InvalidAnchor)?;
    let start = byte_at(text, anchor.range.start).ok_or(AdapterError::InvalidAnchor)?;
    let end = byte_at(text, end).ok_or(AdapterError::InvalidAnchor)?;
    Ok(VerifiedAnchor { anchor: anchor.clone(), selected_text: text[start..end].to_owned() })
}
pub(super) fn byte_at(text: &str, target: u32) -> Option<usize> {
    let mut units = 0u32;
    for (byte, scalar) in text.char_indices() {
        if units == target { return Some(byte); }
        units += scalar.len_utf16() as u32;
        if units > target { return None; }
    }
    (units == target).then_some(text.len())
}
pub fn revalidate_anchor(workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                         captured: &CapturedWorkspaceSnapshot, anchor: &SourceAnchor) -> Result<VerifiedAnchor, AdapterError> {
    let current = current_capture(workspace, control, limits, captured)?;
    let verified = checked_anchor(captured, &current, anchor, true)?;
    workspace.revalidate_transaction_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
    guard(control, Some(&current.snapshot.id), true)?;
    Ok(verified)
}
pub fn search_workspace(workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                        port: &impl NavigationPort, query: SearchQuery) -> Result<WorkspaceSearchPage, AdapterError> {
    let captured = capture(workspace, control, limits)?;
    let requested_max_results = query.max_results as usize;
    let page = port.search(captured.snapshot(), query).map_err(AdapterError::Search)?;
    checked_page(&captured, &page, requested_max_results)?;
    let current = current_capture(workspace, control, limits, &captured)?;
    for hit in &page.hits {
        guard(control, Some(&current.snapshot.id), true)?;
        checked_anchor(&captured, &current, &hit.anchor, false)?;
    }
    workspace.revalidate_transaction_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
    guard(control, Some(&current.snapshot.id), true)?;
    Ok(WorkspaceSearchPage { captured, page })
}

/// Metadata-only per-service history. The existing pure history remains unchanged.
/// Stage mutations until the same authoritative Workspace and host control pass.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceNavigationHistory { history: NavigationHistory }
impl WorkspaceNavigationHistory {
    pub fn new(capacity: usize) -> Result<Self, AdapterError> {
        NavigationHistory::new(capacity).map(|history| Self { history }).map_err(AdapterError::History)
    }
    pub fn len(&self) -> usize { self.history.len() }
    pub fn is_empty(&self) -> bool { self.history.is_empty() }

    pub fn record(&mut self, workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                  captured: &CapturedWorkspaceSnapshot, anchor: &SourceAnchor) -> Result<(), AdapterError> {
        let current = current_capture(workspace, control, limits, captured)?;
        let checked = checked_anchor(captured, &current, anchor, true)?;
        let mut staged = self.history.clone();
        staged.record(&project_key(workspace), current.snapshot(), checked.anchor()).map_err(AdapterError::History)?;
        workspace.revalidate_transaction_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
        guard(control, Some(&current.snapshot.id), true)?;
        self.history = staged;
        Ok(())
    }
    pub fn back(&mut self, workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        self.move_to(workspace, control, limits, true)
    }
    pub fn forward(&mut self, workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        self.move_to(workspace, control, limits, false)
    }
    pub fn record_analysis(&mut self, workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                           captured: &CapturedWorkspaceSnapshot, anchor: &SourceAnchor) -> Result<(), AdapterError> {
        let current = current_analysis(workspace, control, limits, captured)?;
        let checked = checked_anchor(captured, &current, anchor, true)?;
        let mut staged = self.history.clone();
        staged.record(&project_key(workspace), current.snapshot(), checked.anchor()).map_err(AdapterError::History)?;
        workspace.revalidate_analysis_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
        guard(control, Some(&current.snapshot.id), true)?;
        self.history = staged;
        Ok(())
    }
    pub fn back_analysis(&mut self, workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        self.move_analysis(workspace, control, limits, true)
    }
    pub fn forward_analysis(&mut self, workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        self.move_analysis(workspace, control, limits, false)
    }
    fn move_analysis(&mut self, workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits, back: bool)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        let current = capture_analysis(workspace, control, limits)?;
        let mut staged = self.history.clone();
        let key = project_key(workspace);
        let anchor = if back { staged.back(&key, current.snapshot()) } else { staged.forward(&key, current.snapshot()) }
            .map_err(AdapterError::History)?;
        let selected = checked_anchor(&current, &current, &anchor, true)?;
        workspace.revalidate_analysis_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
        guard(control, Some(&current.snapshot.id), true)?;
        self.history = staged;
        Ok(WorkspaceHistorySelection { captured: current, selected })
    }
    fn move_to(&mut self, workspace: &Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits, back: bool)
        -> Result<WorkspaceHistorySelection, AdapterError> {
        let current = capture(workspace, control, limits)?;
        let mut staged = self.history.clone();
        let key = project_key(workspace);
        let anchor = if back { staged.back(&key, current.snapshot()) } else { staged.forward(&key, current.snapshot()) }
            .map_err(AdapterError::History)?;
        let selected = checked_anchor(&current, &current, &anchor, true)?;
        workspace.revalidate_transaction_snapshot(current.snapshot()).map_err(|_| AdapterError::StaleSnapshot)?;
        guard(control, Some(&current.snapshot.id), true)?;
        self.history = staged;
        Ok(WorkspaceHistorySelection { captured: current, selected })
    }
}
fn project_key(workspace: &Workspace) -> String {
    super::logical_sha256(workspace.root().as_os_str().as_encoded_bytes())
}
