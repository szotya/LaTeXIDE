//! Explicit same-field literal inheritance over one genuine Workspace capture.
//! No schema mapping, string expansion, mutable index, extra FS access or edit
//! authority. Raw is the exact literal span, excluding trailing field trivia; cooked removes ONE pair of literal
//! delimiters (or retains decimal digits). Nested braces remain literal content.
//! Backslash/TeX, expression concatenation and references are refused here.
use super::{parse_bibliography, parser::{SourceSpan, ValueLexer},
    workspace_adapter::{BibliographyTarget, WorkspaceBibliography}};
use crate::{CoreError, Workspace, contracts::{SnapshotFile, SourceAnchor, WorkspaceSnapshot}};
use std::fmt;

#[derive(Debug, Clone, Copy)]
pub struct CrossrefValueLimits {
    /// Parent edges, excluding the child. Callers can only lower four.
    pub max_parent_depth: usize,
    /// Sum of returned dynamic raw/cooked/provenance string bytes, not source.
    pub max_output_bytes: usize,
}
impl Default for CrossrefValueLimits {
    fn default() -> Self { Self { max_parent_depth: 4, max_output_bytes: 64 * 1024 } }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossrefRefusalKind {
    InvalidRequest, MissingEntry, AmbiguousEntry, MalformedSource, MissingField,
    AmbiguousField, MissingParent, AmbiguousParent, Cycle, DepthQuota, OutputQuota,
    UnsupportedXdata, UnsupportedDynamicCrossref, UnsupportedValue,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CrossrefRefusal {
    pub kind: CrossrefRefusalKind,
    pub anchor: Option<SourceAnchor>,
    pub related: Vec<SourceAnchor>,
}
#[derive(Debug, Clone)]
pub enum CrossrefValueError { Capture(CoreError), Refused(CrossrefRefusal) }
type Result<T> = std::result::Result<T, CrossrefValueError>;
use CrossrefRefusalKind as Kind;
fn refused(kind: Kind, anchor: Option<SourceAnchor>) -> CrossrefValueError {
    CrossrefValueError::Refused(CrossrefRefusal { kind, anchor, related: Vec::new() })
}
fn binding_error() -> CrossrefValueError {
    CrossrefValueError::Capture(CoreError::new("bibliography_crossref_binding", "Crossref provenance differs from captured canonical source"))
}

/// Historical display data; cloning it never makes an observation current.
#[derive(Debug, Clone, PartialEq)]
pub struct CrossrefStep {
    pub child: BibliographyTarget,
    pub parent: BibliographyTarget,
    pub parent_key_raw: String,
    pub crossref_anchor: SourceAnchor,
    pub parent_key_anchor: SourceAnchor,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CrossrefValue {
    pub child: BibliographyTarget,
    pub field_name: String,
    pub origin: BibliographyTarget,
    pub raw_value: String,
    pub cooked_value: String,
    pub value_anchor: SourceAnchor,
    pub content_anchor: SourceAnchor,
    /// Complete validated path, including ancestors beyond the winning field.
    pub path: Vec<CrossrefStep>,
    pub capture_id: String,
    pub capture_epoch: u64,
    pub limitations: &'static [&'static str],
}
/// No public constructor, Clone, unchecked getter, apply or Save operation.
pub struct CrossrefValueView<'a> {
    capture: &'a WorkspaceBibliography,
    data: CrossrefValue,
}
impl fmt::Debug for CrossrefValueView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CrossrefValueView").finish_non_exhaustive()
    }
}
impl CrossrefValueView<'_> {
    pub fn revalidate(&self, workspace: &mut Workspace) -> Result<()> {
        self.capture.revalidate(workspace).map_err(CrossrefValueError::Capture)
    }
    pub fn data(&self, workspace: &mut Workspace) -> Result<&CrossrefValue> {
        self.revalidate(workspace)?;
        Ok(&self.data)
    }
}

struct Literal { raw: String, cooked: String, whole: SourceAnchor, content: SourceAnchor }
struct Node { field: Option<Literal>, parent: Option<Literal> }
fn bind(mut anchor: SourceAnchor, file: &SnapshotFile, snapshot: &WorkspaceSnapshot) -> Result<SourceAnchor> {
    if anchor.document_id != "bibliography.bib" || anchor.revision.is_some() || anchor.content_sha256 != file.content_sha256 {
        return Err(binding_error());
    }
    anchor.document_id = file.path.clone(); anchor.revision = file.revision;
    anchor.validate_in(snapshot).map_err(|_| binding_error())?;
    Ok(anchor)
}
fn literal(source: &str, span: &SourceSpan, lexer: &ValueLexer<'_>, file: &SnapshotFile,
    snapshot: &WorkspaceSnapshot, kind: Kind, preserve_escapes: bool) -> Result<Literal>
{
    let mut bytes = span.bytes.clone();
    let refusal_anchor = bind(lexer.anchor(bytes.clone()), file, snapshot)?;
    let delimited = matches!(source.as_bytes().get(bytes.start), Some(b'{' | b'"'));
    let end = if delimited {
        lexer.literal_end(bytes.start, bytes.end)
    } else {
        let digits = source[bytes.clone()].bytes().take_while(|b| b.is_ascii_digit()).count();
        (digits > 0).then_some(bytes.start + digits)
    }.ok_or_else(|| refused(kind, Some(refusal_anchor.clone())))?;
    // Reuse the parser's exact trivia scanner; no concatenation or suffix token
    // may follow the closed literal, even after an intervening line comment.
    if lexer.skip(end, bytes.end) != bytes.end { return Err(refused(kind, Some(refusal_anchor))); }
    bytes.end = end;
    let content = if delimited { bytes.start + 1..end - 1 } else { bytes.clone() };
    let anchor = bind(lexer.anchor(bytes.clone()), file, snapshot)?;
    if !preserve_escapes && source[content.clone()].contains('\\') { return Err(refused(kind, Some(anchor))); }
    Ok(Literal { raw: source[bytes].into(), cooked: source[content.clone()].into(), whole: anchor,
        content: bind(lexer.anchor(content), file, snapshot)? })
}
fn node(capture: &WorkspaceBibliography, target: &BibliographyTarget, field: &str, preserve_escapes: bool) -> Result<Node> {
    let snapshot = capture.snapshot();
    let file = snapshot.files.iter().find(|f| f.path == target.anchor.document_id).ok_or_else(binding_error)?;
    target.anchor.validate_in(snapshot).map_err(|_| binding_error())?;
    let source = file.text().map_err(|_| binding_error())?;
    let parsed = parse_bibliography(source);
    if parsed.digest != file.content_sha256 { return Err(binding_error()); }
    if parsed.report().diagnostics.iter().any(|d| d.severity == crate::contracts::DiagnosticSeverity::Error) {
        return Err(refused(Kind::MalformedSource, Some(target.anchor.clone())));
    }
    let (entry, spans) = parsed.report().entries.iter().zip(&parsed.entry_spans)
        .find(|(e, s)| e.key == target.key && s.key.range == target.anchor.range).ok_or_else(binding_error)?;
    if entry.fields.len() != spans.fields.len() { return Err(binding_error()); }
    let lexer = ValueLexer::new(source, &parsed.digest);
    let mut value = None; let mut parent = None;
    for (f, s) in entry.fields.iter().zip(&spans.fields) {
        if f.name.eq_ignore_ascii_case("xdata") {
            return Err(refused(Kind::UnsupportedXdata, Some(bind(lexer.anchor(s.value.bytes.clone()), file, snapshot)?)));
        }
        if f.name.eq_ignore_ascii_case("crossref") {
            if parent.is_some() { return Err(refused(Kind::AmbiguousField, Some(target.anchor.clone()))); }
            let key = literal(source, &s.value, &lexer, file, snapshot, Kind::UnsupportedDynamicCrossref, false)?;
            if key.cooked.len() > 256 || !crate::tex_scan::valid_key(&key.cooked) {
                return Err(refused(Kind::UnsupportedDynamicCrossref, Some(key.whole)));
            }
            parent = Some(key);
        }
        if f.name.eq_ignore_ascii_case(field) {
            if value.is_some() { return Err(refused(Kind::AmbiguousField, Some(target.anchor.clone()))); }
            value = Some(literal(source, &s.value, &lexer, file, snapshot, Kind::UnsupportedValue, preserve_escapes)?);
        }
    }
    Ok(Node { field: value, parent })
}
fn unique(entries: &[BibliographyTarget], key: &str, parent: bool, anchor: Option<SourceAnchor>) -> Result<BibliographyTarget> {
    let matches: Vec<_> = entries.iter().filter(|e| e.key == key).collect();
    if matches.is_empty() { return Err(refused(if parent { Kind::MissingParent } else { Kind::MissingEntry }, anchor)); }
    if matches.len() != 1 {
        let mut error = CrossrefRefusal { kind: if parent { Kind::AmbiguousParent } else { Kind::AmbiguousEntry },
            anchor, related: matches.into_iter().take(2).map(|e| e.anchor.clone()).collect() };
        if error.anchor.is_none() { error.anchor = error.related.first().cloned(); }
        return Err(CrossrefValueError::Refused(error));
    }
    Ok(matches[0].clone())
}
fn anchor_bytes(a: &SourceAnchor) -> usize { a.document_id.len() + a.content_sha256.len() }
fn target_bytes(t: &BibliographyTarget) -> usize { t.key.len() + t.entry_type.len() + anchor_bytes(&t.anchor) }
fn output_bytes(v: &CrossrefValue) -> usize {
    let fixed = target_bytes(&v.child) + target_bytes(&v.origin) + v.field_name.len() + v.raw_value.len()
        + v.cooked_value.len() + anchor_bytes(&v.value_anchor) + anchor_bytes(&v.content_anchor) + v.capture_id.len();
    v.path.iter().fold(fixed, |n, p| n.saturating_add(target_bytes(&p.child) + target_bytes(&p.parent)
        + p.parent_key_raw.len() + anchor_bytes(&p.crossref_anchor) + anchor_bytes(&p.parent_key_anchor)))
}
impl WorkspaceBibliography {
    pub fn crossref_value_view<'a>(&'a self, workspace: &mut Workspace, key: &str, field: &str)
        -> Result<CrossrefValueView<'a>>
    { self.crossref_value_view_with_limits(workspace, key, field, &CrossrefValueLimits::default()) }

    pub fn crossref_value_view_with_limits<'a>(&'a self, workspace: &mut Workspace, key: &str, field: &str,
        limits: &CrossrefValueLimits) -> Result<CrossrefValueView<'a>>
    {
        self.revalidate(workspace).map_err(CrossrefValueError::Capture)?;
        let result = self.crossref_value_data(key, field, limits, false);
        // The complete original input set must remain current even for a typed
        // refusal. A stale diagnostic is never returned as a current diagnosis.
        self.revalidate(workspace).map_err(CrossrefValueError::Capture)?;
        result.map(|data| CrossrefValueView { capture: self, data })
    }
    // Internal raw-token copy for the explicit materializer only. The public
    // read-only API above retains its strict refusal of backslash/TeX bytes.
    pub(super) fn materializable_raw_field(&self, workspace: &mut Workspace, key: &str,
        field: &str, limits: &CrossrefValueLimits) -> Result<CrossrefValue> {
        self.revalidate(workspace).map_err(CrossrefValueError::Capture)?;
        let result = self.crossref_value_data(key, field, limits, true);
        self.revalidate(workspace).map_err(CrossrefValueError::Capture)?;
        result
    }
    fn crossref_value_data(&self, key: &str, field: &str, limits: &CrossrefValueLimits, preserve_escapes: bool) -> Result<CrossrefValue> {
        if key.len() > 256 || field.is_empty() || field.len() > 256
            || !field.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            || field.eq_ignore_ascii_case("crossref") || field.eq_ignore_ascii_case("xdata") {
            return Err(refused(Kind::InvalidRequest, None));
        }
        let depth = limits.max_parent_depth.min(4);
        let budget = limits.max_output_bytes.min(64 * 1024);
        if budget == 0 { return Err(refused(Kind::OutputQuota, None)); }
        let entries = self.rename_declarations().map_err(CrossrefValueError::Capture)?;
        let child = unique(&entries, key, false, None)?;
        let mut current = child.clone(); let mut visited = vec![child.key.clone()];
        let mut path = Vec::new(); let mut selected = None;
        loop {
            let n = node(self, &current, field, preserve_escapes)?;
            if selected.is_none() { if let Some(value) = n.field { selected = Some((current.clone(), value)); } }
            let Some(link) = n.parent else { break; };
            if visited.contains(&link.cooked) { return Err(refused(Kind::Cycle, Some(link.whole))); }
            if path.len() == depth { return Err(refused(Kind::DepthQuota, Some(link.whole))); }
            let parent = unique(&entries, &link.cooked, true, Some(link.whole.clone()))?;
            visited.push(parent.key.clone());
            path.push(CrossrefStep { child: current, parent: parent.clone(), parent_key_raw: link.raw,
                crossref_anchor: link.whole, parent_key_anchor: link.content });
            current = parent;
        }
        let (origin, value) = selected.ok_or_else(|| refused(Kind::MissingField, Some(child.anchor.clone())))?;
        let snapshot = self.snapshot();
        let data = CrossrefValue { child, field_name: field.into(), origin, raw_value: value.raw,
            cooked_value: value.cooked, value_anchor: value.whole, content_anchor: value.content, path,
            capture_id: snapshot.id.clone(), capture_epoch: snapshot.epoch,
            limitations: &["same_field_only", "literal_only", "no_biblatex_schema", "no_xdata", "no_TeX_or_string_expansion", "no_edit_authority"] };
        if output_bytes(&data) > budget { return Err(refused(Kind::OutputQuota, Some(data.value_anchor.clone()))); }
        Ok(data)
    }
}


#[cfg(test)]
mod trailing_trivia_tests {
    use super::*;

    fn observed(value: &str) -> (String, WorkspaceSnapshot, SourceSpan) {
        // SnapshotFile contains canonical logical LF, never physical CRLF.
        let value = value.replace("\r\n", "\n");
        let source = format!("% 😀\n@book{{c,title={value}\n}}");
        let parsed = parse_bibliography(&source);
        assert!(parsed.report().diagnostics.is_empty());
        let span = parsed.entry_spans[0].fields[0].value.clone();
        let file = SnapshotFile { path: "refs.bib".into(), revision: Some(7),
            content_sha256: parsed.digest.clone(), utf8: source.as_bytes().to_vec(), dirty: false };
        let snapshot = WorkspaceSnapshot { id: "crossref-literal-trivia".into(), epoch: 1, files: vec![file] };
        (source, snapshot, span)
    }

    #[test]
    fn literal_trailing_trivia_keeps_exact_anchors_and_refuses_expressions() {
        for (input, raw, cooked) in [
            ("{p}", "{p}", "p"),
            ("{p} % 😀 tail\r\n", "{p}", "p"),
            ("\"p\" \t% tail\n", "\"p\"", "p"),
            ("2026 % year\n", "2026", "2026"),
            ("{P % literal} % trailing\n", "{P % literal}", "P % literal"),
        ] {
            let (source, snapshot, span) = observed(input);
            let file = &snapshot.files[0];
            let lexer = ValueLexer::new(&source, &file.content_sha256);
            let result = literal(&source, &span, &lexer, file, &snapshot, Kind::UnsupportedValue, false).unwrap();
            assert_eq!(result.raw, raw); assert_eq!(result.cooked, cooked);
            for anchor in [&result.whole, &result.content] { anchor.validate_in(&snapshot).unwrap(); }
            let slice = |anchor: &SourceAnchor| String::from_utf16(&source.encode_utf16()
                .skip(anchor.range.start as usize).take(anchor.range.length as usize).collect::<Vec<_>>()).unwrap();
            assert_eq!(slice(&result.whole), raw); assert_eq!(slice(&result.content), cooked);
            assert_eq!(result.whole.range.start, "% 😀\n@book{c,title=".encode_utf16().count() as u32);
        }
        // The lossless parser accepts physical CRLF. That does not make CRLF
        // a valid logical SnapshotFile: keep the v1 source guard rejecting it.
        let physical = "% 😀\r\n@book{c,title={p} % note\r\n}\r\n";
        let parsed = parse_bibliography(physical);
        assert!(parsed.report().diagnostics.is_empty());
        let span = &parsed.entry_spans[0].fields[0].value;
        let lexer = ValueLexer::new(physical, &parsed.digest);
        let end = lexer.literal_end(span.bytes.start, span.bytes.end).unwrap();
        assert_eq!(&physical[span.bytes.start..end], "{p}");
        assert_eq!(lexer.skip(end, span.bytes.end), span.bytes.end);
        let invalid = SnapshotFile { path: "refs.bib".into(), revision: Some(7),
            content_sha256: parsed.digest.clone(), utf8: physical.as_bytes().to_vec(), dirty: false };
        assert!(matches!(invalid.text(), Err(crate::contracts::ContractError::InvalidPayload)));
        for input in ["{p} # {q}", "\"p\" suffix", "{p} % note\n # {q}", "2026suffix", "macro", "{p} \\%tail"] {
            let (source, snapshot, span) = observed(input);
            let file = &snapshot.files[0];let lexer = ValueLexer::new(&source, &file.content_sha256);
            assert!(matches!(literal(&source, &span, &lexer, file, &snapshot, Kind::UnsupportedValue, false),
                Err(CrossrefValueError::Refused(CrossrefRefusal { kind: Kind::UnsupportedValue, .. }))));
        }
    }
}
