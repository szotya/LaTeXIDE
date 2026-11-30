//! Bounded, service-owned back/forward location history.
//!
//! Trusted host project labels and immutable snapshots come from its one real
//! workspace. Labels/digests bind data; they do not authenticate a caller or OS
//! identity. This local backend neither navigates UI nor stores document text.
//! There is no history-index, caller-token, deserialize or restore API.
//! Stale/missing resolution leaves the cursor and forward branch unchanged.
//! Valid navigation removes the forward tail; an equal complete current target
//! coalesces after tail removal. Capacity evicts the oldest entry.
//! The host must revalidate again at the eventual navigation operation.

use latexide_contracts::{ContractError, SnapshotLimits, SourceAnchor, WorkspaceSnapshot};

pub const MAX_HISTORY_CAPACITY: usize = 128;
const MAX_LABEL_BYTES: usize = 256;
const MAX_PATH_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    Empty, AtStart, AtEnd, Quota, InvalidSnapshot, InvalidAnchor,
    ForeignProject, StaleSnapshot, StaleGeneration, StaleRevision, StaleContent, MissingDocument,
}
#[derive(Debug, Clone, PartialEq)]
struct HistoryTarget {
    project: String,
    snapshot: String,
    generation: u64,
    anchor: SourceAnchor,
}
#[derive(Debug, Clone, PartialEq)]
pub struct NavigationHistory {
    capacity: usize,
    entries: Vec<HistoryTarget>,
    position: Option<usize>,
}
impl NavigationHistory {
    pub fn new(capacity: usize) -> Result<Self, HistoryError> {
        if capacity == 0 || capacity > MAX_HISTORY_CAPACITY { return Err(HistoryError::Quota); }
        Ok(Self { capacity, entries: Vec::with_capacity(capacity), position: None })
    }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn capacity(&self) -> usize { self.capacity }

    /// Validate before changing position, branch, capacity or duplicate state.
    pub fn record(&mut self, project: &str, snapshot: &WorkspaceSnapshot, anchor: &SourceAnchor)
        -> Result<(), HistoryError>
    {
        validate_context(project, snapshot)?;
        let anchor = validate_anchor(snapshot, anchor)?;
        let target = HistoryTarget {
            project: project.to_owned(), snapshot: snapshot.id.clone(),
            generation: snapshot.epoch, anchor,
        };
        if let Some(position) = self.position { self.entries.truncate(position + 1); }
        if self.entries.last() != Some(&target) {
            if self.entries.len() == self.capacity { self.entries.remove(0); }
            self.entries.push(target);
        }
        self.position = Some(self.entries.len() - 1);
        Ok(())
    }

    pub fn resolve_current(&self, project: &str, snapshot: &WorkspaceSnapshot)
        -> Result<SourceAnchor, HistoryError>
    {
        let position = self.position.ok_or(HistoryError::Empty)?;
        resolve(&self.entries[position], project, snapshot)
    }
    pub fn back(&mut self, project: &str, snapshot: &WorkspaceSnapshot)
        -> Result<SourceAnchor, HistoryError>
    {
        let position = self.position.ok_or(HistoryError::Empty)?;
        let previous = position.checked_sub(1).ok_or(HistoryError::AtStart)?;
        let anchor = resolve(&self.entries[previous], project, snapshot)?;
        self.position = Some(previous);
        Ok(anchor)
    }
    pub fn forward(&mut self, project: &str, snapshot: &WorkspaceSnapshot)
        -> Result<SourceAnchor, HistoryError>
    {
        let position = self.position.ok_or(HistoryError::Empty)?;
        let next = position + 1;
        if next >= self.entries.len() { return Err(HistoryError::AtEnd); }
        let anchor = resolve(&self.entries[next], project, snapshot)?;
        self.position = Some(next);
        Ok(anchor)
    }
}

fn validate_context(project: &str, snapshot: &WorkspaceSnapshot) -> Result<(), HistoryError> {
    if project.len() > MAX_LABEL_BYTES || snapshot.id.len() > MAX_LABEL_BYTES || snapshot.files.len() > 128 {
        return Err(HistoryError::Quota);
    }
    if project.is_empty() || project.chars().any(char::is_control) { return Err(HistoryError::InvalidSnapshot); }
    let mut total = 0usize;
    let mut dirty = 0usize;
    for file in &snapshot.files {
        if file.path.len() > MAX_PATH_BYTES || file.utf8.len() > latexide_core::MAX_FILE_BYTES {
            return Err(HistoryError::Quota);
        }
        total = total.checked_add(file.utf8.len()).ok_or(HistoryError::Quota)?;
        dirty += usize::from(file.dirty);
        if total > 8 * 1024 * 1024 || dirty > latexide_core::MAX_OPEN_DOCUMENTS {
            return Err(HistoryError::Quota);
        }
    }
    snapshot.validate(&SnapshotLimits {
        max_files: 128, max_file_bytes: latexide_core::MAX_FILE_BYTES, max_total_bytes: 8 * 1024 * 1024,
    }).map_err(|error| match error {
        ContractError::Quota => HistoryError::Quota,
        _ => HistoryError::InvalidSnapshot,
    })
}
fn validate_anchor(snapshot: &WorkspaceSnapshot, anchor: &SourceAnchor) -> Result<SourceAnchor, HistoryError> {
    if anchor.document_id.len() > MAX_PATH_BYTES || anchor.content_sha256.len() > 64 { return Err(HistoryError::Quota); }
    let file = snapshot.files.iter().find(|file| file.path == anchor.document_id).ok_or(HistoryError::MissingDocument)?;
    if file.revision != anchor.revision { return Err(HistoryError::StaleRevision); }
    if super::logical_sha256(&file.utf8) != file.content_sha256 { return Err(HistoryError::InvalidSnapshot); }
    if file.content_sha256 != anchor.content_sha256 { return Err(HistoryError::StaleContent); }
    anchor.validate_in(snapshot).map_err(|error| match error {
        ContractError::StaleRevision => HistoryError::StaleRevision,
        ContractError::StaleSnapshot => HistoryError::StaleContent,
        _ => HistoryError::InvalidAnchor,
    })?;
    Ok(anchor.clone())
}
fn resolve(target: &HistoryTarget, project: &str, snapshot: &WorkspaceSnapshot) -> Result<SourceAnchor, HistoryError> {
    if project != target.project { return Err(HistoryError::ForeignProject); }
    if snapshot.id != target.snapshot { return Err(HistoryError::StaleSnapshot); }
    if snapshot.epoch != target.generation { return Err(HistoryError::StaleGeneration); }
    validate_context(project, snapshot)?;
    validate_anchor(snapshot, &target.anchor)
}
