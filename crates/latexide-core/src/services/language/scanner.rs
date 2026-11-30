//! Single forward scalar walk with bounded item count and cooperative checkpoints.
use super::*;
use latexide_contracts::{DiagnosticSeverity, Utf16Range};

#[derive(Clone, Copy, Default)]
struct Mark { byte: usize, units: u32, line: u32, column: u32 }
impl Mark {
    fn step(&mut self, ch: char) {
        self.byte += ch.len_utf8(); self.units += ch.len_utf16() as u32;
        if ch == '\n' { self.line += 1; self.column = 0; } else { self.column += ch.len_utf16() as u32; }
    }
    fn after(mut self, text: &str) -> Self { for ch in text.chars() { self.step(ch); } self }
}
#[derive(Clone, Copy)]
struct Span { start: Mark, end: Mark }
struct Group { full: Span, content: Span, closed: bool, commands: bool }
struct Scanner<'a, H: AnalysisHost + ?Sized> {
    text: &'a str, file: &'a SnapshotFile, snapshot: &'a WorkspaceSnapshot,
    host: &'a H, budget: &'a AnalysisBudget, work: &'a mut Work, root: &'a str,
    at: Mark, next_check: usize, stop: bool, document: bool, document_end: Option<u32>, parsed: Parsed,
}
impl<H: AnalysisHost + ?Sized> Scanner<'_, H> {
    fn peek(&self) -> Option<char> { self.text[self.at.byte..].chars().next() }
    fn bump(&mut self) -> Result<Option<char>, LanguageError> {
        let Some(ch) = self.peek() else { return Ok(None); };
        if self.at.byte >= self.next_check {
            guard(self.host, self.snapshot, self.budget, Checkpoint::Scan)?;
            self.next_check = self.at.byte + 256;
        }
        self.at.step(ch); Ok(Some(ch))
    }
    fn comment(&mut self) -> Result<(), LanguageError> {
        while self.peek().is_some_and(|ch| ch != '\n') { self.bump()?; }
        Ok(())
    }
    fn space(&mut self) -> Result<(), LanguageError> {
        loop {
            match self.peek() {
                Some(ch) if ch.is_whitespace() => { self.bump()?; }
                Some('%') => self.comment()?,
                _ => return Ok(()),
            }
        }
    }
    fn source(&self, span: Span) -> &str { &self.text[span.start.byte..span.end.byte] }
    fn anchor(&self, span: Span) -> SourceAnchor {
        SourceAnchor { document_id: self.file.path.clone(), revision: self.file.revision,
            content_sha256: self.file.content_sha256.clone(), line: span.start.line, character: span.start.column,
            range: Utf16Range { start: span.start.units, length: span.end.units - span.start.units } }
    }
    fn diagnostic(&mut self, span: Span, code: &str, message: &str, coverage: Coverage) -> Result<(), LanguageError> {
        self.work.item()?;
        self.parsed.diagnostics.push(SourceDiagnostic {
            anchor: self.anchor(span), severity: DiagnosticSeverity::Warning, code: code.into(), message: message.into(),
        });
        merge_coverage(&mut self.parsed.coverage, coverage);
        Ok(())
    }
    fn incomplete(&mut self, span: Span) -> Result<(), LanguageError> {
        self.diagnostic(span, "incomplete_structure", "Incomplete structural syntax; no complete definition is claimed.", Coverage::Partial)
    }
    fn command(&mut self) -> Result<(String, Span), LanguageError> {
        let start = self.at;
        self.bump()?;
        let name = self.at.byte;
        if self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) {
            while self.peek().is_some_and(|ch| ch.is_ascii_alphabetic()) { self.bump()?; }
        } else { self.bump()?; }
        Ok((self.text[name..self.at.byte].into(), Span { start, end: self.at }))
    }
    fn group(&mut self, open: char, close: char) -> Result<Option<Group>, LanguageError> {
        self.space()?;
        if self.peek() != Some(open) { return Ok(None); }
        let start = self.at; self.bump()?; let content_start = self.at;
        let mut depth = 1usize; let mut braces = 0usize; let mut commands = false;
        while let Some(ch) = self.peek() {
            if ch == '\\' { commands = true; self.bump()?; self.bump()?; continue; }
            if ch == '%' { self.comment()?; continue; }
            if open == '[' && ch == '{' { braces += 1; }
            else if open == '[' && ch == '}' { braces = braces.saturating_sub(1); }
            else if braces == 0 && ch == open { depth += 1; }
            else if braces == 0 && ch == close {
                depth -= 1;
                if depth == 0 {
                    let content_end = self.at; self.bump()?;
                    return Ok(Some(Group { full: Span { start, end: self.at },
                        content: Span { start: content_start, end: content_end }, closed: true, commands }));
                }
            }
            self.bump()?;
        }
        Ok(Some(Group { full: Span { start, end: self.at }, content: Span { start: content_start, end: self.at },
            closed: false, commands }))
    }
    fn trimmed(&self, span: Span) -> Span {
        let raw = self.source(span); let trimmed = raw.trim();
        let left = raw.len() - raw.trim_start().len();
        let start = span.start.after(&raw[..left]);
        Span { start, end: start.after(trimmed) }
    }
    fn include(&mut self, command: Span, append_tex: bool) -> Result<(), LanguageError> {
        let Some(group) = self.group('{', '}')? else {
            return self.diagnostic(command, "dynamic_include", "Only a braced literal include is in scope.", Coverage::Partial);
        };
        if !group.closed { return self.incomplete(command); }
        let span = self.trimmed(group.content);
        let literal = self.source(span);
        if literal.is_empty() || group.commands || literal.chars().any(|ch| "%#$^~&".contains(ch))
            || !is_relative_path(literal, false)
        {
            let span = if literal.is_empty() { command } else { span };
            return self.diagnostic(span, "dynamic_include", "Dynamic or unsupported include path; no target is guessed.", Coverage::Partial);
        }
        let literal = literal.to_owned();
        self.work.item()?;
        self.parsed.events.push(Event::Include { literal, append_tex, anchor: self.anchor(span) });
        Ok(())
    }
    fn macro_name(&mut self) -> Result<Option<Span>, LanguageError> {
        self.space()?;
        if self.peek() == Some('{') {
            let g = self.group('{', '}')?.expect("opening checked");
            if !g.closed { return Ok(None); }
            let span = self.trimmed(g.content); let value = self.source(span);
            if value.starts_with('\\') && value.len() > 1 && value.len() <= 65
                && value[1..].bytes().all(|b| b.is_ascii_alphabetic())
            { return Ok(Some(span)); }
            return Ok(None);
        }
        if self.peek() != Some('\\') { return Ok(None); }
        let (name, span) = self.command()?;
        Ok((!name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphabetic())).then_some(span))
    }
    fn definition(&mut self, kind: &str, command: Span) -> Result<(), LanguageError> {
        self.space()?;
        let starred = self.peek() == Some('*');
        let invalid_primitive_star = matches!(kind, "def" | "gdef") && starred;
        // Consume an invalid primitive star only for opaque recovery, never as a declaration.
        if starred { self.bump()?; }
        let mut invalid_classic_star = false;
        // Keep malformed star runs in this recovery. Otherwise a leftover
        // star hides the target and the outer scan may reinterpret it as an include.
        if starred {
            loop {
                self.space()?;
                if self.peek() != Some('*') { break; }
                invalid_classic_star |= !invalid_primitive_star;
                self.bump()?;
            }
        }
        let Some(name) = self.macro_name()? else { return self.incomplete(command); };
        if invalid_classic_star {
            self.diagnostic(command, "invalid_definition_star",
                "Classic macro declarations do not accept repeated stars; this body is recovery-only.", Coverage::Partial)?;
        }
        if invalid_primitive_star {
            self.diagnostic(command, "invalid_definition_star",
                "Primitive def/gdef do not accept a star; this declaration is recovery-only.", Coverage::Partial)?;
            if structural_name(self.source(name).strip_prefix('\\').expect("macro token")) {
                self.stop = true;
                return self.diagnostic(name, "structural_redefinition",
                    "Invalid starred structural assignment; subsequent file syntax is unknown.", Coverage::Unknown);
            }
        }
        if matches!(kind, "def" | "gdef") {
            self.space()?; let start = self.at;
            while self.peek().is_some_and(|ch| ch != '{') { self.bump()?; }
            let params = self.text[start.byte..self.at.byte].trim();
            if !params.as_bytes().chunks(2).enumerate().all(|(i, p)| i < 9 && p == [b'#', b'1' + i as u8]) {
                // Unsupported parameter syntax can still redefine a structural command.
                if structural_name(self.source(name).strip_prefix('\\').expect("macro token")) {
                    self.stop = true;
                    return self.diagnostic(name, "structural_redefinition",
                        "Delimited structural assignment is opaque; subsequent file syntax is unknown.", Coverage::Unknown);
                }
                return self.diagnostic(command, "unsupported_definition", "Delimited macro parameters are not interpreted.", Coverage::Partial);
            }
        } else {
            for _ in 0..2 {
                if let Some(g) = self.group('[', ']')? {
                    if !g.closed { return self.incomplete(command); }
                } else { break; }
            }
        }
        let Some(body) = self.group('{', '}')? else { return self.incomplete(command); };
        if !body.closed { return self.incomplete(command); }
        if invalid_primitive_star || invalid_classic_star { return Ok(()); }
        self.work.item()?;
        self.parsed.events.push(Event::Symbol(ScopedSymbol {
            name: self.source(name).to_owned(), definition: self.anchor(name), scope: self.root.to_owned(),
        }));
        let defined = self.source(name).strip_prefix('\\').expect("macro token");
        if structural_name(defined) {
            self.diagnostic(name, "structural_redefinition", "Structural command was redefined; subsequent file syntax is unknown.", Coverage::Unknown)?;
            self.stop = true;
        }
        if body.commands {
            self.diagnostic(name, "unexpanded_body", "Macro body is opaque; nested definitions/includes/recursion are not expanded.", Coverage::Partial)?;
        }
        Ok(())
    }
    fn verb(&mut self, command: Span) -> Result<(), LanguageError> {
        if self.peek() == Some('*') { self.bump()?; }
        let Some(delimiter) = self.peek().filter(|ch| !ch.is_whitespace()) else { return self.incomplete(command); };
        self.bump()?;
        while let Some(ch) = self.peek() {
            if ch == '\n' { return self.incomplete(command); }
            self.bump()?;
            if ch == delimiter { return Ok(()); }
        }
        self.incomplete(command)
    }
    fn environment(&mut self, command: Span) -> Result<bool, LanguageError> {
        let Some(group) = self.group('{', '}')? else { self.incomplete(command)?; return Ok(false); };
        if !group.closed { self.incomplete(command)?; return Ok(false); }
        let env = self.source(group.content).trim();
        if env == "document" && !self.document {
            self.document = true;
            return Ok(true);
        }
        if !matches!(env, "verbatim" | "verbatim*" | "Verbatim" | "lstlisting" | "minted" | "comment") {
            self.diagnostic(command, "unexpanded_command", "Environment semantics are outside this structural slice.", Coverage::Partial)?;
            return Ok(false);
        }
        let closing = format!("\\end{{{env}}}");
        while self.peek().is_some() {
            if self.text[self.at.byte..].starts_with(&closing) {
                for _ in closing.chars() { self.bump()?; }
                return Ok(true);
            }
            self.bump()?;
        }
        self.incomplete(command)?; Ok(false)
    }
    fn scan(&mut self) -> Result<(), LanguageError> {
        while !self.stop {
            let Some(ch) = self.peek() else { break; };
            match ch {
                '%' => self.comment()?,
                '\\' => {
                    let (name, span) = self.command()?;
                    match name.as_str() {
                        "input" | "include" => self.include(span, name == "include")?,
                        "def" | "gdef" | "newcommand" | "renewcommand" | "providecommand" | "DeclareRobustCommand" =>
                            self.definition(&name, span)?,
                        "verb" => self.verb(span)?,
                        "begin" => if !self.environment(span)? { break; },
                        "end" if self.document => {
                            let Some(group) = self.group('{', '}')? else { self.incomplete(span)?; break; };
                            if !group.closed { self.incomplete(span)?; break; }
                            if self.source(group.content).trim() == "document" {
                                self.document_end = Some(span.start.units);
                                break;
                            }
                            self.diagnostic(span, "unknown_tex", "Unmatched environment end; discovery stops.", Coverage::Unknown)?;
                            break;
                        }
                        n if n.starts_with("if") || matches!(n, "else" | "fi" | "unless") => {
                            self.diagnostic(span, "conditional_tex", "Conditional TeX is not expanded; the remainder of this file is not discovered.", Coverage::Partial)?;
                            break;
                        }
                        "catcode" | "makeatletter" | "makeatother" | "csname" | "endcsname" | "expandafter" |
                        "edef" | "xdef" | "let" | "futurelet" | "scantokens" | "inputlineno" | "endinput" |
                        "includeonly" | "read" | "write" | "openin" | "openout" => {
                            self.diagnostic(span, "unknown_tex", "Expansion, altered tokenization or external TeX state is unknown; file discovery stops.", Coverage::Unknown)?;
                            break;
                        }
                        n if n.len() == 1 && !n.as_bytes()[0].is_ascii_alphabetic() => {}
                        _ => self.diagnostic(span, "unexpanded_command", "Command is not expanded or semantically resolved.", Coverage::Partial)?,
                    }
                }
                '{' => {
                    let group = self.group('{', '}')?.expect("opening checked");
                    if group.closed {
                        self.diagnostic(group.full, "group_scope", "Grouped content is opaque; group-local definitions are not promoted.", Coverage::Partial)?;
                    } else { self.incomplete(group.full)?; }
                }
                '}' => {
                    let start = self.at; self.bump()?;
                    self.incomplete(Span { start, end: self.at })?;
                }
                _ => { self.bump()?; }
            }
        }
        Ok(())
    }
}
fn structural_name(name: &str) -> bool {
    name.starts_with("if") || matches!(name,
        "input" | "include" | "def" | "gdef" | "newcommand" | "renewcommand" |
        "providecommand" | "DeclareRobustCommand" | "verb" | "begin" | "end" |
        "else" | "fi" | "unless" | "catcode" | "makeatletter" | "makeatother" |
        "csname" | "endcsname" | "expandafter" | "edef" | "xdef" | "let" |
        "futurelet" | "scantokens" | "endinput" | "includeonly")
}
pub(super) fn parse<H: AnalysisHost + ?Sized>(
    snapshot: &WorkspaceSnapshot, file: &SnapshotFile, root: &str,
    host: &H, budget: &AnalysisBudget, work: &mut Work,
) -> Result<Parsed, LanguageError> {
    let text = file.text().map_err(|_| LanguageError::StaleSnapshot)?;
    let mut scanner = Scanner { text, file, snapshot, host, budget, work, root, at: Mark::default(), next_check: 0, stop: false,
        document: false, document_end: None,
        parsed: Parsed { events: Vec::new(), diagnostics: Vec::new(), coverage: Coverage::Complete,
            frontier: ScanFrontier { end_utf16: 0, complete: false } } };
    scanner.scan()?;
    scanner.parsed.frontier = ScanFrontier {
        end_utf16: scanner.document_end.unwrap_or(scanner.at.units),
        complete: scanner.document_end.is_some() || scanner.at.byte == text.len(),
    };
    Ok(scanner.parsed)
}
