//! A bounded source-outline projection of unchanged P05 symbol/scope data.
//! This is neither a TeX lexer/expander nor an include-order or UI authority.
use super::{AdapterError, CapturedWorkspaceSnapshot, VerifiedAnchor, WorkspaceControl};
use crate::{Workspace, services::language::workspace_adapter::{WorkspaceAnalysisHost, WorkspaceOwner}};
use latexide_contracts::{SnapshotFile, SnapshotLimits, SourceAnchor, Utf16Range, WorkspaceSnapshot,
    language::{AnalysisBudget, AnalysisResult, Coverage, LanguageError}};
use std::cell::RefCell;

const MAX_FILES: usize = 32;
const MAX_BYTES: usize = 1024 * 1024;
const MAX_ITEMS: usize = 1024;
const MAX_TITLE_BYTES: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutlineBudget {
    pub max_files: usize, pub max_bytes: usize, pub max_items: usize,
    pub max_title_bytes: usize, pub deadline_ms: u64,
}
impl Default for OutlineBudget {
    fn default() -> Self { Self { max_files:16, max_bytes:256*1024, max_items:256, max_title_bytes:512, deadline_ms:5000 } }
}
#[derive(Debug, Clone, PartialEq)]
pub enum OutlineError { Adapter(AdapterError), Language(LanguageError), Quota, InvalidProjection, InvalidItem, InvalidCaret }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineKind { Section, Subsection, Subsubsection, Label }
impl OutlineKind {
    fn level(self) -> Option<usize> {
        match self { Self::Section=>Some(1), Self::Subsection=>Some(2), Self::Subsubsection=>Some(3), Self::Label=>None }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedTitle { Dynamic, MissingOrUnsupportedArgument, RedefinedCommand }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineTitle { Static(String), Unsupported(UnsupportedTitle) }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineProvenance { pub snapshot_id: String, pub epoch: u64 }
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineItem {
    pub path: String, pub kind: OutlineKind, pub title: OutlineTitle,
    /// Exact logical source content span; an unsupported missing argument uses
    /// its actual command token instead. This is not expanded display text.
    pub anchor: SourceAnchor, pub command_anchor: SourceAnchor,
    pub parent: Option<usize>, pub scope: String, pub provenance: OutlineProvenance,
}
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineScope { pub path: String, pub coverage: Coverage, pub consulted_symbols: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceOutline {
    captured: CapturedWorkspaceSnapshot, items: Vec<OutlineItem>, scopes: Vec<OutlineScope>,
    frontiers: std::collections::BTreeMap<String, crate::services::language::ScanFrontier>,
}
impl WorkspaceOutline {
    pub fn captured(&self) -> &CapturedWorkspaceSnapshot { &self.captured }
    pub fn items(&self) -> &[OutlineItem] { &self.items }
    pub fn scopes(&self) -> &[OutlineScope] { &self.scopes }
    pub(crate) fn scan_frontier(&self, path: &str) -> Option<(u32,bool)> {
        self.frontiers.get(path).map(|f|(f.end_utf16,f.complete))
    }
}

/// Borrowed current heading and root-first ancestors, excluding the current
/// heading. All references point into the same immutable WorkspaceOutline.
#[derive(Debug, PartialEq)]
pub struct CurrentSection<'a> {
    pub index: usize,
    pub current: &'a OutlineItem,
    pub ancestors: Vec<&'a OutlineItem>,
}

// A loan of the existing owner, not another Workspace or document store.
struct BorrowedOwner<'a>(RefCell<&'a mut Workspace>);
impl WorkspaceOwner for BorrowedOwner<'_> {
    fn with_workspace<T>(&self, operation: impl FnOnce(&mut Workspace) -> T) -> Result<T, LanguageError> {
        let mut w = self.0.try_borrow_mut().map_err(|_| LanguageError::StaleSnapshot)?;
        Ok(operation(&mut **w))
    }
}
fn eligible(path: &str) -> bool {
    std::path::Path::new(path).extension().and_then(|s|s.to_str()).is_some_and(|s|
        ["tex","ltx","sty","cls"].iter().any(|e|s.eq_ignore_ascii_case(e)))
}
fn selected<'a>(file: &'a SnapshotFile, anchor: &SourceAnchor, snapshot: &WorkspaceSnapshot) -> Result<&'a str, OutlineError> {
    anchor.validate_in(snapshot).map_err(|_| OutlineError::InvalidProjection)?;
    if anchor.document_id != file.path { return Err(OutlineError::InvalidProjection); }
    let text = file.text().map_err(|_| OutlineError::InvalidProjection)?;
    let end = anchor.range.start.checked_add(anchor.range.length).ok_or(OutlineError::InvalidProjection)?;
    let begin = super::byte_at(text, anchor.range.start).ok_or(OutlineError::InvalidProjection)?;
    let end = super::byte_at(text, end).ok_or(OutlineError::InvalidProjection)?;
    Ok(&text[begin..end])
}
fn kind(command: &str) -> Option<OutlineKind> {
    match command { "\\section"=>Some(OutlineKind::Section), "\\subsection"=>Some(OutlineKind::Subsection),
        "\\subsubsection"=>Some(OutlineKind::Subsubsection), "\\label"=>Some(OutlineKind::Label), _=>None }
}
fn short_title_end(gap: &str) -> Option<usize> {
    if !gap.starts_with('[') { return None; }
    let mut depth = 0usize; let mut braces = 0usize; let mut escaped = false;
    for (byte,ch) in gap.char_indices() {
        if escaped { escaped = false; continue; }
        if ch == '\\' { escaped = true; continue; }
        if ch == '%' { return None; }
        match ch {
            '{' => braces += 1,
            '}' if braces > 0 => braces -= 1,
            '}' => return None,
            '[' if braces == 0 => depth += 1,
            ']' if braces == 0 => {
                if depth == 0 { return None; }
                depth -= 1;
                if depth == 0 { return Some(byte+1); }
            }
            _ => {}
        }
    }
    None
}
fn title_gap(gap: &str, kind: OutlineKind) -> bool {
    let mut gap = gap.trim();
    if kind == OutlineKind::Label { return gap.is_empty(); }
    if let Some(rest) = gap.strip_prefix('*') { gap = rest.trim_start(); }
    gap.is_empty() || short_title_end(gap).is_some_and(|end|gap[end..].trim().is_empty())
}
fn short_title_span(text: &str, from: usize, kind: OutlineKind) -> Option<(u32,u32)> {
    if kind == OutlineKind::Label { return None; }
    let tail=text.get(from..)?;let mut gap=tail.trim_start();
    if let Some(rest)=gap.strip_prefix('*') {gap=rest.trim_start();}
    let start=from+tail.len()-gap.len();let end=start+short_title_end(gap)?;
    Some((u32::try_from(text[..start].encode_utf16().count()).ok()?,
          u32::try_from(text[..end].encode_utf16().count()).ok()?))
}
fn project(file: &SnapshotFile, snapshot: &WorkspaceSnapshot, data: &AnalysisResult,
           budget: &OutlineBudget, output: &mut Vec<OutlineItem>) -> Result<(), OutlineError> {
    if data.snapshot_id != snapshot.id { return Err(OutlineError::InvalidProjection); }
    for symbol in &data.symbols {
        if symbol.scope != file.path || symbol.definition.validate_in(snapshot).is_err() {
            return Err(OutlineError::InvalidProjection);
        }
    }
    let mut scopes: Vec<_> = data.diagnostics.iter().filter(|d|d.anchor.document_id==file.path).collect();
    scopes.sort_by_key(|d|d.anchor.range.start);
    let mut parents = [None;3];
    for (position, diagnostic) in scopes.iter().enumerate() {
        if diagnostic.code != "unexpanded_command" { continue; }
        let command = selected(file, &diagnostic.anchor, snapshot)?;
        let Some(kind) = kind(command) else { continue; };
        let mut anchor = diagnostic.anchor.clone();
        let mut title = OutlineTitle::Unsupported(UnsupportedTitle::MissingOrUnsupportedArgument);
        let text = file.text().map_err(|_| OutlineError::InvalidProjection)?;
        let command_end=diagnostic.anchor.range.start.checked_add(diagnostic.anchor.range.length)
            .ok_or(OutlineError::InvalidProjection)?;
        let from=super::byte_at(text,command_end).ok_or(OutlineError::InvalidProjection)?;
        let optional=short_title_span(text,from,kind);
        // P05 already identified the command and the complete opaque brace
        // scope. Only project their source span; do not tokenize TeX again.
        for group in scopes.iter().skip(position+1) {
            let end=group.anchor.range.start.checked_add(group.anchor.range.length)
                .ok_or(OutlineError::InvalidProjection)?;
            if optional.is_some_and(|(start,stop)|group.anchor.range.start>=start && end<=stop) {
                continue;
            }
            // Skip only diagnostics contained in a verified complete optional
            // argument. The first outside diagnostic must be the title group.
            if group.code!="group_scope" {break;}
            let raw = selected(file, &group.anchor, snapshot)?;
            let to = super::byte_at(text, group.anchor.range.start).ok_or(OutlineError::InvalidProjection)?;
            if from > to { return Err(OutlineError::InvalidProjection); }
            let gap = text[from..to].trim();
            if title_gap(gap,kind) && raw.starts_with('{') && raw.ends_with('}') {
                let content = &raw[1..raw.len()-1];
                if content.len() > budget.max_title_bytes { return Err(OutlineError::Quota); }
                let length = group.anchor.range.length.checked_sub(2).ok_or(OutlineError::InvalidProjection)?;
                anchor = SourceAnchor { document_id:file.path.clone(), revision:group.anchor.revision,
                    content_sha256:group.anchor.content_sha256.clone(), line:group.anchor.line,
                    character:group.anchor.character+1,
                    range:Utf16Range { start:group.anchor.range.start+1, length } };
                anchor.validate_in(snapshot).map_err(|_| OutlineError::InvalidProjection)?;
                title = if content.chars().any(|c| "\\%{}$#^~&".contains(c)) {
                    OutlineTitle::Unsupported(UnsupportedTitle::Dynamic)
                } else { OutlineTitle::Static(content.to_owned()) };
                break;
            }
            break;
        }
        // Consult the actual P05 declaration/scope data. A syntactic command
        // redefined earlier in this source is not claimed to have TeX semantics.
        if data.symbols.iter().any(|s|s.scope==file.path && s.definition.document_id==file.path
            && s.name==command && s.definition.range.start<diagnostic.anchor.range.start) {
            title = OutlineTitle::Unsupported(UnsupportedTitle::RedefinedCommand);
        }
        if output.len() >= budget.max_items { return Err(OutlineError::Quota); }
        let index = output.len();
        let parent = if let Some(level) = kind.level() {
            let parent = parents[..level-1].iter().rev().copied().flatten().next();
            parents[level-1..].fill(None); parents[level-1]=Some(index); parent
        } else { parents.iter().rev().copied().flatten().next() };
        output.push(OutlineItem { path:file.path.clone(), kind, title, anchor, command_anchor:diagnostic.anchor.clone(),
            parent, scope:file.path.clone(), provenance:OutlineProvenance { snapshot_id:snapshot.id.clone(), epoch:snapshot.epoch } });
    }
    Ok(())
}

pub(super) fn capture(workspace: &mut Workspace, control: &WorkspaceControl<'_>, requested: &SnapshotLimits,
                       budget: OutlineBudget) -> Result<WorkspaceOutline, OutlineError> {
    let budget = OutlineBudget { max_files:budget.max_files.min(MAX_FILES), max_bytes:budget.max_bytes.min(MAX_BYTES),
        max_items:budget.max_items.min(MAX_ITEMS), max_title_bytes:budget.max_title_bytes.min(MAX_TITLE_BYTES), deadline_ms:budget.deadline_ms.min(10000) };
    if budget.max_files==0 || budget.max_bytes==0 || budget.max_items==0 || budget.max_title_bytes==0 || budget.deadline_ms==0 { return Err(OutlineError::Quota); }
    let limits = SnapshotLimits { max_files:requested.max_files.min(budget.max_files), max_file_bytes:requested.max_file_bytes,
        max_total_bytes:requested.max_total_bytes.min(budget.max_bytes) };
    if limits.max_files==0 || limits.max_file_bytes==0 || limits.max_total_bytes==0 { return Err(OutlineError::Quota); }
    let captured = super::capture_analysis(workspace, control, &limits).map_err(OutlineError::Adapter)?;
    let mut roots: Vec<_> = captured.snapshot().files.iter().filter(|f|eligible(&f.path)).collect();
    roots.sort_by(|a,b|a.path.cmp(&b.path));
    let mut items = Vec::new(); let mut scopes = Vec::new(); let mut frontiers = std::collections::BTreeMap::new();
    {
        let owner = BorrowedOwner(RefCell::new(&mut *workspace));
        let language_budget = AnalysisBudget { max_files:limits.max_files as u32, max_bytes:limits.max_total_bytes as u64, deadline_ms:budget.deadline_ms };
        let host = WorkspaceAnalysisHost::capture(&owner, &language_budget, |_|(control.observe)()).map_err(OutlineError::Language)?;
        if host.captured_snapshot() != captured.snapshot() { return Err(OutlineError::Adapter(AdapterError::StaleSnapshot)); }
        for file in roots {
            let detailed = host.analyze_detailed(file.path.clone(), language_budget.clone()).map_err(OutlineError::Language)?;
            let frontier = *detailed.frontiers.get(&file.path).ok_or(OutlineError::InvalidProjection)?;
            frontiers.insert(file.path.clone(),frontier);
            let data = detailed.result;
            project(file, captured.snapshot(), &data, &budget, &mut items)?;
            scopes.push(OutlineScope { path:file.path.clone(), coverage:data.coverage, consulted_symbols:data.symbols.len() });
        }
    }
    super::current_analysis(workspace, control, &limits, &captured).map_err(OutlineError::Adapter)?;
    Ok(WorkspaceOutline { captured, items, scopes, frontiers })
}
pub(super) fn revalidate(workspace: &mut Workspace, control: &WorkspaceControl<'_>, limits: &SnapshotLimits,
                          outline: &WorkspaceOutline, index: usize) -> Result<VerifiedAnchor, OutlineError> {
    let item = outline.items.get(index).ok_or(OutlineError::InvalidItem)?;
    if item.path!=item.anchor.document_id || item.provenance.snapshot_id!=outline.captured.snapshot().id
        || item.provenance.epoch!=outline.captured.snapshot().epoch { return Err(OutlineError::InvalidProjection); }
    super::revalidate_analysis_anchor(workspace, control, limits, &outline.captured, &item.anchor).map_err(OutlineError::Adapter)
}

pub(super) fn current_section<'a>(workspace: &mut Workspace, control: &WorkspaceControl<'_>,
    limits: &SnapshotLimits, outline: &'a WorkspaceOutline, path: &str, caret_utf16: u32)
    -> Result<Option<CurrentSection<'a>>, OutlineError>
{
    // Revalidate the complete disk+dirty frame before interpreting any offset.
    // The returned frame is a temporary validation, never another document store.
    let current_frame = super::current_analysis(workspace, control, limits, &outline.captured)
        .map_err(OutlineError::Adapter)?;
    let snapshot = current_frame.snapshot();
    let file = snapshot.files.iter().find(|file|file.path==path).ok_or(OutlineError::InvalidCaret)?;
    let text = file.text().map_err(|_|OutlineError::InvalidProjection)?;
    if super::byte_at(text, caret_utf16).is_none() { return Err(OutlineError::InvalidCaret); }
    let Some((index,current)) = outline.items.iter().enumerate().rev().find(|(_,item)|
        item.path==path && item.kind.level().is_some() && item.command_anchor.range.start<=caret_utf16)
    else {
        super::guard(control, Some(&snapshot.id), true).map_err(OutlineError::Adapter)?;
        return Ok(None);
    };
    let validate = |item: &OutlineItem| -> Result<(),OutlineError> {
        if item.path!=path || item.scope!=path || item.kind.level().is_none()
            || item.title == OutlineTitle::Unsupported(UnsupportedTitle::RedefinedCommand)
            || item.provenance.snapshot_id!=snapshot.id || item.provenance.epoch!=snapshot.epoch {
            return Err(OutlineError::InvalidProjection);
        }
        item.anchor.validate_in(snapshot).map_err(|_|OutlineError::InvalidProjection)?;
        item.command_anchor.validate_in(snapshot).map_err(|_|OutlineError::InvalidProjection)?;
        Ok(())
    };
    validate(current)?;
    let mut ancestors=Vec::new();
    let mut cursor=index;
    let mut level=current.kind.level().ok_or(OutlineError::InvalidProjection)?;
    while let Some(parent)=outline.items[cursor].parent {
        if parent>=cursor || ancestors.len()>=3 { return Err(OutlineError::InvalidProjection); }
        let item=outline.items.get(parent).ok_or(OutlineError::InvalidProjection)?;
        validate(item)?;
        let parent_level=item.kind.level().ok_or(OutlineError::InvalidProjection)?;
        if parent_level>=level { return Err(OutlineError::InvalidProjection); }
        ancestors.push(item);cursor=parent;level=parent_level;
    }
    ancestors.reverse();
    super::guard(control, Some(&snapshot.id), true).map_err(OutlineError::Adapter)?;
    Ok(Some(CurrentSection{index,current,ancestors}))
}

#[cfg(test)]
mod optional_title_review_tests {
    use super::*;
    use crate::services::language::{AnalysisHost,LanguageService,logical_sha256};
    use latexide_contracts::{CallContext,language::LanguagePort};
    struct Host<'a>(&'a WorkspaceSnapshot);
    impl AnalysisHost for Host<'_> {
        fn context(&self,_:crate::services::language::Checkpoint)->CallContext {
            CallContext {active_snapshot:Some(self.0.id.clone()),..CallContext::default()}
        }
        fn is_current(&self,expected:&WorkspaceSnapshot)->bool {expected==self.0}
    }
    #[test]
    fn optional_title_commands_do_not_hide_the_mandatory_title_or_cross_its_boundary() {
        for (text,expected) in [
            (r"\section[\emph{Short}]{Long}",Some("Long")),
            (r"\section[Plain {nested}]{Long}",Some("Long")),
            (r"\section* [\emph{Short}]{Long}",Some("Long")),
            (r"\section{Plain}",Some("Plain")),
            (r"\label{label}",Some("label")),
            (r"\section[\emph{Short}{Long}",None),
            (r"\section[Short]\unexpected{Wrong}",None),
            (r"\section[Short]text{Wrong}",None),
            (r"\section[bad}]{Wrong}",None),
        ] {
            let snapshot=WorkspaceSnapshot {id:"optional-title-owned-model".into(),epoch:1,files:vec![SnapshotFile {
                path:"main.tex".into(),revision:Some(1),utf8:text.as_bytes().to_vec(),dirty:false,
                content_sha256:logical_sha256(text.as_bytes()),
            }]};
            let host=Host(&snapshot);let result=LanguageService::new(&host).analyze(&snapshot,"main.tex".into(),
                AnalysisBudget {max_files:1,max_bytes:4096,deadline_ms:1000}).unwrap();
            let mut items=Vec::new();project(&snapshot.files[0],&snapshot,&result,&OutlineBudget::default(),&mut items).unwrap();
            assert_eq!(items.len(),1,"{text}");
            if let Some(expected)=expected {
                assert_eq!(items[0].title,OutlineTitle::Static(expected.into()),"{text}");
                assert_eq!(selected(&snapshot.files[0],&items[0].anchor,&snapshot).unwrap(),expected);
            } else {
                assert!(matches!(&items[0].title,OutlineTitle::Unsupported(UnsupportedTitle::MissingOrUnsupportedArgument)),"{text}");
            }
        }
    }
}
