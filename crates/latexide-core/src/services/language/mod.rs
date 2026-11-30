//! Bounded, immutable structural discovery, not TeX expansion or semantic resolution.
//! The scanner performs no I/O, editable indexing, Save or document publication.
//! The explicit Workspace bridge uses frozen owner capture and full revalidation.
mod digest;
mod scanner;
pub mod workspace_adapter;
// No public main export or Runtime publication/auth boundary is added here.

use latexide_contracts::{
    CallContext, ContractError, SnapshotFile, SourceAnchor, SourceDiagnostic, WorkspaceSnapshot,
    common::MAX_FILE_BYTES, integration::is_relative_path,
    language::{AnalysisBudget, AnalysisResult, Coverage, LanguageError, LanguagePort, ScopedSymbol},
};
use std::collections::{BTreeMap, BTreeSet};

/// Local observations only; these are not protocol fields or client capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checkpoint { Start, Validate, Scan, Publish }

/// The host is the existing authoritative runtime, never a client-decoded snapshot.
/// is_current must compare the complete captured generation/epoch, file membership,
/// exact paths, revisions, logical bytes/digests and overlay metadata, even if IDs match.
/// context supplies fresh cancellation and monotonic elapsed/deadline observations.
/// The host must hold its own authority lease when accepting a returned result:
/// a final synchronous check is not an atomic cross-thread publication primitive.
pub trait AnalysisHost {
    fn context(&self, at: Checkpoint) -> CallContext;
    fn is_current(&self, expected: &WorkspaceSnapshot) -> bool;
}

/// Contains only a borrowed host: every analysis builds a temporary derived result.
pub struct LanguageService<'a, H: AnalysisHost + ?Sized> { host: &'a H }
impl<'a, H: AnalysisHost + ?Sized> LanguageService<'a, H> {
    pub fn new(host: &'a H) -> Self { Self { host } }
}

// Existing lexical-index admission ceilings, without increasing file/editor/IPC quotas.
// Request budgets cover the entire supplied snapshot, including validation and hashing.
const MAX_FILES: usize = 128;
const MAX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ITEMS: usize = 8192;
pub(crate) fn logical_sha256(bytes: &[u8]) -> String { digest::hex(bytes) }

fn guard<H: AnalysisHost + ?Sized>(
    host: &H, snapshot: &WorkspaceSnapshot, budget: &AnalysisBudget, at: Checkpoint,
) -> Result<(), LanguageError> {
    let context = host.context(at);
    if context.cancelled || context.elapsed_ms >= budget.deadline_ms
        || context.deadline_ms.is_some_and(|end| context.elapsed_ms >= end)
    { return Err(LanguageError::Cancelled); }
    if context.active_snapshot.as_deref() != Some(snapshot.id.as_str()) {
        return Err(LanguageError::StaleSnapshot);
    }
    // Scalar checkpoints observe cancellation/time without re-reading the whole
    // project. Full freshness is mandatory at admission and before publication.
    if matches!(at, Checkpoint::Start | Checkpoint::Publish) {
        if !host.is_current(snapshot) { return Err(LanguageError::StaleSnapshot); }
        let after = host.context(at);
        if after.cancelled || after.elapsed_ms >= budget.deadline_ms
            || after.deadline_ms.is_some_and(|end| after.elapsed_ms >= end)
        { return Err(LanguageError::Cancelled); }
        if after.active_snapshot.as_deref() != Some(snapshot.id.as_str()) {
            return Err(LanguageError::StaleSnapshot);
        }
    }
    Ok(())
}
#[derive(Default)]
struct Work { items: usize }
impl Work {
    fn item(&mut self) -> Result<(), LanguageError> {
        if self.items >= MAX_ITEMS { return Err(LanguageError::Quota); }
        self.items += 1;
        Ok(())
    }
}
enum Event {
    Symbol(ScopedSymbol),
    Include { literal: String, append_tex: bool, anchor: SourceAnchor },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScanFrontier { pub end_utf16: u32, pub complete: bool }
pub(crate) struct DetailedAnalysis {
    pub result: AnalysisResult, pub frontiers: BTreeMap<String, ScanFrontier>,
}
struct Parsed {
    events: Vec<Event>, diagnostics: Vec<SourceDiagnostic>, coverage: Coverage,
    frontier: ScanFrontier,
}
enum Task { Enter(usize), Exit(usize), Event(Event) }

fn merge_coverage(current: &mut Coverage, other: Coverage) {
    if *current == Coverage::Unknown || other == Coverage::Unknown { *current = Coverage::Unknown; }
    else if other == Coverage::Partial { *current = Coverage::Partial; }
}
fn validate_snapshot<H: AnalysisHost + ?Sized>(
    host: &H, snapshot: &WorkspaceSnapshot, budget: &AnalysisBudget,
) -> Result<BTreeMap<String, usize>, LanguageError> {
    if budget.max_files == 0 || budget.max_bytes == 0
        || snapshot.files.len() > (budget.max_files as usize).min(MAX_FILES)
    { return Err(LanguageError::Quota); }
    if snapshot.id.is_empty() || snapshot.id.len() > 256 || snapshot.id.chars().any(char::is_control) {
        return Err(LanguageError::StaleSnapshot);
    }
    // Size preflight precedes text validation/hash work.
    let mut total = 0u64;
    for file in &snapshot.files {
        if file.utf8.len() > MAX_FILE_BYTES { return Err(LanguageError::Quota); }
        total = total.checked_add(file.utf8.len() as u64).ok_or(LanguageError::Quota)?;
        if total > budget.max_bytes.min(MAX_BYTES) { return Err(LanguageError::Quota); }
    }
    let mut files = BTreeMap::new();
    for (index, file) in snapshot.files.iter().enumerate() {
        guard(host, snapshot, budget, Checkpoint::Validate)?;
        file.text().map_err(|e| if e == ContractError::Quota { LanguageError::Quota } else { LanguageError::StaleSnapshot })?;
        if files.insert(file.path.clone(), index).is_some()
            || logical_sha256(&file.utf8) != file.content_sha256
        { return Err(LanguageError::StaleSnapshot); }
        guard(host, snapshot, budget, Checkpoint::Validate)?;
    }
    Ok(files)
}
fn target(files: &BTreeMap<String, usize>, job_dir: &str, literal: &str, append_tex: bool) -> Option<usize> {
    // LaTeX include appends .tex even when its literal argument has an extension.
    let path = if append_tex { format!("{job_dir}{literal}.tex") } else { format!("{job_dir}{literal}") };
    if !is_relative_path(&path, false) { return None; }
    if append_tex { return files.get(&path).copied(); }
    files.get(&path).copied().or_else(|| {
        (!literal.rsplit('/').next().unwrap_or("").contains('.'))
            .then(|| files.get(&format!("{path}.tex")).copied()).flatten()
    })
}
impl<H: AnalysisHost + ?Sized> LanguageService<'_, H> {
    pub(crate) fn analyze_detailed(&self, snapshot: &WorkspaceSnapshot, root: String, budget: AnalysisBudget)
        -> Result<DetailedAnalysis, LanguageError>
    {
        guard(self.host, snapshot, &budget, Checkpoint::Start)?;
        let files = validate_snapshot(self.host, snapshot, &budget)?;
        if !is_relative_path(&root, false) { return Err(LanguageError::StaleSnapshot); }
        let root_index = *files.get(&root).ok_or(LanguageError::StaleSnapshot)?;
        // Literal inputs are resolved relative to the selected job root's directory,
        // never to the including file and never through the OS/search path.
        let job_dir = root.rfind('/').map_or("", |p| &root[..=p]);
        let mut result = AnalysisResult {
            snapshot_id: snapshot.id.clone(), symbols: Vec::new(), diagnostics: Vec::new(), coverage: Coverage::Complete,
        };
        let mut work = Work::default();
        let mut frontiers = BTreeMap::new();
        let mut active = BTreeSet::new();
        let mut visited = BTreeSet::new();
        let mut pending = vec![Task::Enter(root_index)];
        while let Some(task) = pending.pop() {
            guard(self.host, snapshot, &budget, Checkpoint::Validate)?;
            match task {
                Task::Enter(index) => {
                    if !visited.insert(index) { continue; }
                    active.insert(index);
                    let parsed = scanner::parse(snapshot, &snapshot.files[index], &root, self.host, &budget, &mut work)?;
                    frontiers.insert(snapshot.files[index].path.clone(), parsed.frontier);
                    merge_coverage(&mut result.coverage, parsed.coverage);
                    result.diagnostics.extend(parsed.diagnostics);
                    pending.push(Task::Exit(index));
                    pending.extend(parsed.events.into_iter().rev().map(Task::Event));
                }
                Task::Exit(index) => { active.remove(&index); }
                Task::Event(Event::Symbol(symbol)) => result.symbols.push(symbol),
                Task::Event(Event::Include { literal, append_tex, anchor }) => {
                    let found = target(&files, job_dir, &literal, append_tex);
                    let code = if found.is_some_and(|index| active.contains(&index)) { Some("include_cycle") }
                        else if found.is_none() { Some("missing_include") } else { None };
                    if let Some(code) = code {
                        work.item()?;
                        result.diagnostics.push(SourceDiagnostic {
                            anchor, severity: latexide_contracts::DiagnosticSeverity::Warning, code: code.into(),
                            message: if code == "include_cycle" { "Literal include cycle; not expanded." }
                                else { "Literal include is absent from the immutable snapshot." }.into(),
                        });
                        merge_coverage(&mut result.coverage, Coverage::Partial);
                    } else if let Some(index) = found {
                        if !visited.contains(&index) { pending.push(Task::Enter(index)); }
                    }
                }
            }
        }
        // Mandatory final rejection point; no result escapes on stale/cancel/deadline.
        guard(self.host, snapshot, &budget, Checkpoint::Publish)?;
        Ok(DetailedAnalysis { result, frontiers })
    }
}
impl<H: AnalysisHost + ?Sized> LanguagePort for LanguageService<'_, H> {
    fn analyze(&self, snapshot: &WorkspaceSnapshot, root: String, budget: AnalysisBudget)
        -> Result<AnalysisResult, LanguageError>
    { self.analyze_detailed(snapshot, root, budget).map(|data| data.result) }
}

#[cfg(test)]
mod publication_review_tests {
    use super::*;
    use std::cell::Cell;
    struct Host { id: String, full: Cell<usize>, scans: Cell<usize>, late: u8 }
    impl AnalysisHost for Host {
        fn context(&self, at: Checkpoint) -> CallContext {
            if at==Checkpoint::Scan { self.scans.set(self.scans.get()+1); }
            CallContext { active_snapshot:Some(self.id.clone()),
                cancelled:self.full.get()==2 && self.late==1,
                elapsed_ms:if self.full.get()==2 && self.late==2 {100}else{0},
                ..CallContext::default() }
        }
        fn is_current(&self, _: &WorkspaceSnapshot) -> bool {
            self.full.set(self.full.get()+1);true
        }
    }
    fn snapshot(text: &str) -> WorkspaceSnapshot {
        WorkspaceSnapshot {id:"review-owned-capture".into(),epoch:1,files:vec![SnapshotFile {
            path:"main.tex".into(),revision:Some(0),utf8:text.as_bytes().to_vec(),dirty:false,
            content_sha256:logical_sha256(text.as_bytes()),
        }]}
    }
    #[test]
    fn publication_guard_rechecks_late_cancel_deadline_without_scalar_project_reads() {
        let snapshot=snapshot(&"x".repeat(16384));
        for late in 0..3 {
            let host=Host {id:snapshot.id.clone(),full:Cell::new(0),scans:Cell::new(0),late};
            let result=LanguageService::new(&host).analyze(&snapshot,"main.tex".into(),
                AnalysisBudget {max_files:1,max_bytes:32768,deadline_ms:100});
            if late==0 {assert!(result.is_ok());}else{assert_eq!(result,Err(LanguageError::Cancelled));}
            assert_eq!(host.full.get(),2);assert!(host.scans.get()>=64);
        }
    }
    #[test]
    fn publication_scan_frontier_distinguishes_document_end_and_opaque_environment() {
        for (text,complete) in [("\\begin{document}\\section{Intro}body\\end{document}ignored",true),
            ("\\section{A}\\begin{itemize}\\section{B}needle",false)] {
            let snapshot=snapshot(text);
            let host=Host {id:snapshot.id.clone(),full:Cell::new(0),scans:Cell::new(0),late:0};
            let data=LanguageService::new(&host).analyze_detailed(&snapshot,"main.tex".into(),
                AnalysisBudget {max_files:1,max_bytes:4096,deadline_ms:100}).unwrap();
            let frontier=data.frontiers["main.tex"];
            assert_eq!(frontier.complete,complete);
            assert!(frontier.end_utf16<(text.encode_utf16().count() as u32));
            assert!(data.result.diagnostics.iter().any(|d|d.code=="unexpanded_command"));
        }
    }
}
