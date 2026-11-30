//! Bounded, read-only literal search over the trusted runtime's immutable v1 snapshot.
//!
//! This is an unregistered local Rust port, not an IPC handler, crawler or second
//! document authority. The caller supplies already captured canonical logical
//! UTF-8 (physical BOM/CRLF belong to the runtime). Digests are recomputed here
//! for integrity/binding, not authentication or OS file identity.
//!
//! Order is exact UTF-8 path, then ascending scalar-safe UTF-16 start, including
//! overlapping occurrences. Case-insensitive mode compares each Unicode scalar's
//! Rust lowercase sequence; it does not normalize, perform full case folding, or
//! match part of a scalar's expansion. Regex always returns InvalidRegex.
//!
//! Cursors are bounded, service-local issued records, not client-supplied offsets
//! or authentication tokens. Their binding includes actual content hashes,
//! snapshot ID/epoch, every path/revision/dirty flag and the exact query/mode.
//! Replays are stable; max_results may change. New services do not restore cursors.
//! No snapshot text is retained. The host still revalidates anchors before use.
//!
//! Cancellation/deadline checks are cooperative. Work units bound input bytes,
//! scalars and comparisons, not CPU instructions or hard process isolation.

mod digest;
pub mod workspace_adapter;
pub mod history;
mod current_section_search;
mod current_section_replace_preview;
mod current_section_replace_apply;

use latexide_contracts::{
    SnapshotFile, SnapshotLimits, SourceAnchor, Utf16Range, WorkspaceSnapshot,
    navigation::{NavigationPort, SearchError, SearchHit, SearchPage, SearchQuery},
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Mutex, atomic::{AtomicU64, Ordering}},
    time::Instant,
};

const MAX_QUERY_BYTES: usize = 4096;
const MAX_RESULTS: u32 = 100;
const MAX_PREVIEW_BYTES: usize = 160;
const MAX_PATH_BYTES: usize = 4096;
const MAX_CURSOR_BYTES: usize = 256;
const MAX_CURSORS: usize = 256;
const MAX_WORK: usize = 64 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
static NEXT_SERVICE: AtomicU64 = AtomicU64::new(1);

/// Local search budgets, independently bounded below existing transport quotas.
/// Trusted callers may lower these caps; this does not change editor/IPC limits.
#[derive(Clone, Copy, Debug)]
pub struct SearchBudget {
    pub max_work: usize,
    pub max_output_bytes: usize,
    pub max_cursors: usize,
}
impl Default for SearchBudget {
    fn default() -> Self {
        Self { max_work: MAX_WORK, max_output_bytes: MAX_OUTPUT_BYTES, max_cursors: MAX_CURSORS }
    }
}

struct CursorEntry { binding: String, after: usize }
#[derive(Default)]
struct Cursors { issued: BTreeMap<String, CursorEntry>, next: u64 }

pub struct NavigationService<'a> {
    limits: SnapshotLimits,
    budget: SearchBudget,
    cancelled: Option<&'a dyn Fn() -> bool>,
    deadline: Option<Instant>,
    instance: Option<u64>,
    cursors: Mutex<Cursors>,
}
impl NavigationService<'static> {
    pub fn new(limits: SnapshotLimits) -> Self {
        Self::make(limits, SearchBudget::default(), None, None)
    }
}
impl<'a> NavigationService<'a> {
    /// Control comes from the trusted host (e.g. an AtomicBool-backed closure),
    /// never from a decoded request. Keep the callback bounded and nonblocking.
    pub fn with_control(limits: SnapshotLimits, budget: SearchBudget,
                        cancelled: &'a dyn Fn() -> bool, deadline: Option<Instant>) -> Self {
        Self::make(limits, budget, Some(cancelled), deadline)
    }

    fn make(limits: SnapshotLimits, budget: SearchBudget,
            cancelled: Option<&'a dyn Fn() -> bool>, deadline: Option<Instant>) -> Self {
        let instance = NEXT_SERVICE.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                                |n| n.checked_add(1)).ok();
        Self { limits, budget, cancelled, deadline, instance, cursors: Mutex::new(Cursors::default()) }
    }

    fn binding<'s>(&self, snapshot: &'s WorkspaceSnapshot, query: &SearchQuery, work: &mut Work<'_>)
               -> Result<(String, Vec<&'s SnapshotFile>), SearchError> {
        // Length/count preflight precedes text validation, sorting and hashing.
        let limits = SnapshotLimits {
            max_files: self.limits.max_files.min(128),
            max_file_bytes: self.limits.max_file_bytes.min(latexide_core::MAX_FILE_BYTES),
            max_total_bytes: self.limits.max_total_bytes.min(8 * 1024 * 1024),
        };
        if snapshot.id.len() > 256 || snapshot.files.len() > limits.max_files {
            return Err(SearchError::Quota);
        }
        let mut total = 0usize;
        let mut dirty = 0usize;
        for file in &snapshot.files {
            work.charge(1)?;
            if file.path.len() > MAX_PATH_BYTES || file.content_sha256.len() != 64
                || file.utf8.len() > limits.max_file_bytes { return Err(SearchError::Quota); }
            total = total.checked_add(file.utf8.len()).ok_or(SearchError::Quota)?;
            dirty += usize::from(file.dirty);
            if total > limits.max_total_bytes || dirty > latexide_core::MAX_OPEN_DOCUMENTS {
                return Err(SearchError::Quota);
            }
        }
        work.charge(total)?;
        snapshot.validate(&limits).map_err(|_| SearchError::Quota)?;
        let mut files: Vec<_> = snapshot.files.iter().collect();
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let mut bytes = b"p06-literal-binding-v1\0".to_vec();
        field(&mut bytes, snapshot.id.as_bytes());
        bytes.extend_from_slice(&snapshot.epoch.to_be_bytes());
        bytes.extend_from_slice(&(files.len() as u64).to_be_bytes());
        field(&mut bytes, query.text.as_bytes());
        bytes.extend_from_slice(&[u8::from(query.regex), u8::from(query.case_sensitive)]);
        for file in &files {
            work.charge(file.path.len() + 80)?;
            let actual = logical_sha256(&file.utf8);
            work.charge(0)?;
            if actual != file.content_sha256 { return Err(SearchError::Quota); }
            field(&mut bytes, file.path.as_bytes());
            match file.revision {
                Some(revision) => { bytes.push(1); bytes.extend_from_slice(&revision.to_be_bytes()); }
                None => bytes.push(0),
            }
            bytes.push(u8::from(file.dirty));
            field(&mut bytes, actual.as_bytes());
        }
        work.charge(bytes.len())?;
        Ok((logical_sha256(&bytes), files))
    }

    fn resume(&self, cursor: Option<&str>, binding: &str) -> Result<usize, SearchError> {
        let Some(cursor) = cursor else { return Ok(0); };
        if cursor.len() > MAX_CURSOR_BYTES { return Err(SearchError::StaleCursor); }
        let state = self.cursors.lock().map_err(|_| SearchError::Quota)?;
        let entry = state.issued.get(cursor).ok_or(SearchError::StaleCursor)?;
        if entry.binding != binding { return Err(SearchError::StaleCursor); }
        Ok(entry.after)
    }

    fn issue(&self, binding: String, after: usize) -> Result<String, SearchError> {
        let mut state = self.cursors.lock().map_err(|_| SearchError::Quota)?;
        if let Some((cursor, _)) = state.issued.iter().find(|(_, v)| v.binding == binding && v.after == after) {
            return Ok(cursor.clone());
        }
        if state.issued.len() >= self.budget.max_cursors.min(MAX_CURSORS) { return Err(SearchError::Quota); }
        let instance = self.instance.ok_or(SearchError::Quota)?;
        let next = state.next.checked_add(1).ok_or(SearchError::Quota)?;
        let cursor = format!("p06-v1-{instance}-{next}-{binding}");
        state.next = next;
        state.issued.insert(cursor.clone(), CursorEntry { binding, after });
        Ok(cursor)
    }
}

impl NavigationPort for NavigationService<'_> {
    fn search(&self, snapshot: &WorkspaceSnapshot, query: SearchQuery) -> Result<SearchPage, SearchError> {
        self.search_scoped(snapshot, query, None)
    }
}

impl NavigationService<'_> {
    // One literal engine. The private scope is a validated anchor in the same
    // complete snapshot; no sliced or caller-invented document is substituted.
    fn search_scoped(&self, snapshot: &WorkspaceSnapshot, query: SearchQuery,
                     window: Option<&SourceAnchor>) -> Result<SearchPage, SearchError> {
        let mut work = Work { used: 0, cap: self.budget.max_work.min(MAX_WORK),
                              cancelled: self.cancelled, deadline: self.deadline };
        work.charge(0)?;
        if query.regex { return Err(SearchError::InvalidRegex); }
        if query.max_results == 0 || query.max_results > MAX_RESULTS || query.text.len() > MAX_QUERY_BYTES {
            return Err(SearchError::Quota);
        }
        work.charge(query.text.len())?;
        let (mut binding, files) = self.binding(snapshot, &query, &mut work)?;
        if let Some(scope) = window {
            scope.validate_in(snapshot).map_err(|_|SearchError::Quota)?;
            let mut material=b"p06-section-window-v1\0".to_vec();
            field(&mut material,binding.as_bytes());
            field(&mut material,scope.document_id.as_bytes());
            material.extend_from_slice(&scope.range.start.to_be_bytes());
            material.extend_from_slice(&scope.range.length.to_be_bytes());
            work.charge(material.len())?;
            binding=logical_sha256(&material);
        }
        let after = self.resume(query.cursor.as_deref(), &binding)?;
        // Conservative JSON upper bound (six bytes per potentially escaped byte).
        // This is a local page budget, not a new serialized transport contract.
        let mut output = 256 + snapshot.id.len() * 6 + MAX_CURSOR_BYTES * 6;
        if output > self.budget.max_output_bytes.min(MAX_OUTPUT_BYTES) { return Err(SearchError::Quota); }
        let mut hits = Vec::new();
        let mut seen = 0usize;
        let mut last = after;
        let mut more = false;
        if !query.text.is_empty() {
            let pattern: Vec<_> = query.text.chars().collect();
            let prefix = prefix_table(&pattern, query.case_sensitive, &mut work)?;
            'files: for file in files {
                work.charge(0)?;
                if window.is_some_and(|scope|scope.document_id!=file.path) {continue;}
                let text = file.text().map_err(|_| SearchError::Quota)?;
                let (start_byte,end_byte,mut units,mut line,mut character)=if let Some(scope)=window {
                    let end=scope.range.start.checked_add(scope.range.length).ok_or(SearchError::Quota)?;
                    (workspace_adapter::byte_at(text,scope.range.start).ok_or(SearchError::Quota)?,
                     workspace_adapter::byte_at(text,end).ok_or(SearchError::Quota)?,
                     scope.range.start,scope.line,scope.character)
                } else {(0,text.len(),0u32,0u32,0u32)};
                if end_byte<start_byte {return Err(SearchError::Quota);}
                let mut matched = 0;
                let mut positions = VecDeque::with_capacity(pattern.len());
                for (offset, scalar) in text[start_byte..end_byte].char_indices() {
                    let byte=start_byte+offset;
                    work.charge(1)?;
                    positions.push_back(Position { byte, units, line, character });
                    if positions.len() > pattern.len() { positions.pop_front(); }
                    while matched > 0 && !equal(pattern[matched], scalar, query.case_sensitive) {
                        work.charge(1)?;
                        matched = prefix[matched - 1];
                    }
                    if equal(pattern[matched], scalar, query.case_sensitive) { matched += 1; }
                    units += scalar.len_utf16() as u32;
                    if scalar == '\n' { line += 1; character = 0; }
                    else { character += scalar.len_utf16() as u32; }
                    if matched == pattern.len() {
                        seen += 1;
                        if seen > after {
                            if hits.len() == query.max_results as usize { more = true; break 'files; }
                            let start = positions.front().ok_or(SearchError::Quota)?;
                            let preview = preview(&text[start.byte..end_byte]);
                            output = output.checked_add(256 + 64 + 6 * (file.path.len() + preview.len()))
                                .ok_or(SearchError::Quota)?;
                            if output > self.budget.max_output_bytes.min(MAX_OUTPUT_BYTES) { return Err(SearchError::Quota); }
                            hits.push(SearchHit { anchor: SourceAnchor {
                                document_id: file.path.clone(), revision: file.revision,
                                content_sha256: file.content_sha256.clone(), line: start.line, character: start.character,
                                range: Utf16Range { start: start.units, length: units - start.units },
                            }, preview });
                            last = seen;
                        }
                        matched = prefix[matched - 1];
                    }
                }
            }
        }
        work.charge(0)?;
        let next_cursor = if more { Some(self.issue(binding, last)?) } else { None };
        Ok(SearchPage { snapshot_id: snapshot.id.clone(), hits, next_cursor })
    }
}

struct Position { byte: usize, units: u32, line: u32, character: u32 }
struct Work<'a> { used: usize, cap: usize, cancelled: Option<&'a dyn Fn() -> bool>, deadline: Option<Instant> }
impl Work<'_> {
    fn charge(&mut self, units: usize) -> Result<(), SearchError> {
        if self.cancelled.is_some_and(|c| c()) || self.deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(SearchError::Cancelled);
        }
        self.used = self.used.checked_add(units).ok_or(SearchError::Quota)?;
        if self.used > self.cap { return Err(SearchError::Quota); }
        Ok(())
    }
}
fn equal(a: char, b: char, sensitive: bool) -> bool {
    a == b || (!sensitive && a.to_lowercase().eq(b.to_lowercase()))
}
fn prefix_table(pattern: &[char], sensitive: bool, work: &mut Work<'_>) -> Result<Vec<usize>, SearchError> {
    let mut table = vec![0; pattern.len()];
    let mut matched = 0;
    for index in 1..pattern.len() {
        work.charge(1)?;
        while matched > 0 && !equal(pattern[index], pattern[matched], sensitive) {
            work.charge(1)?;
            matched = table[matched - 1];
        }
        if equal(pattern[index], pattern[matched], sensitive) { matched += 1; }
        table[index] = matched;
    }
    Ok(table)
}
fn preview(text: &str) -> String {
    let mut end = text.len().min(MAX_PREVIEW_BYTES);
    while !text.is_char_boundary(end) { end -= 1; }
    text[..end].to_owned()
}
fn field(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.extend_from_slice(&(value.len() as u64).to_be_bytes());
    bytes.extend_from_slice(value);
}
pub(crate) fn logical_sha256(bytes: &[u8]) -> String { digest::hex(bytes) }
