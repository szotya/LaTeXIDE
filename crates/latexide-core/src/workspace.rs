use crate::{
    CoreError, DocumentInfo, DocumentSnapshot, MAX_OPEN_DOCUMENTS, Result, TextEdit,
    document::{Document, Patch},
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs::{self, OpenOptions},
    io::Write,
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_ID: AtomicU64 = AtomicU64::new(1);
#[path = "workspace_capture.rs"]
mod capture;
pub use self::capture::CapturedSaveBaselines;
#[path = "workspace_analysis_capture.rs"]
mod analysis;
#[path = "workspace_document_close.rs"]
mod document_close;
pub(crate) use self::document_close::SOURCE_MEMORY_BYTES;
pub(crate) const HISTORY_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const HISTORY_ENTRIES: usize = 256;

fn validate_document_name(id: &str) -> Result<()> {
    if !crate::contracts::integration::is_relative_path(id, false) {
        return Err(CoreError::new("invalid_path", format!("Unsupported document name: {id:?}")));
    }
    Ok(())
}

#[derive(Clone, PartialEq)]
pub(crate) struct HistoryEntry {
    pub document_id: String,
    pub patches: Vec<Patch>,
    pub origin: String,
    pub transaction_id: u64,
}
impl HistoryEntry {
    fn bytes(&self) -> usize {
        self.patches
            .iter()
            .map(|patch| patch.before.len() + patch.after.len())
            .sum()
    }
}

#[derive(Debug, Serialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
}

pub struct Workspace {
    root: PathBuf,
    documents: BTreeMap<String, Document>,
    closed_documents: BTreeMap<String, Document>,
    fresh_revision_floor: u64,
    undo: VecDeque<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    next_transaction: u64,
    completion_index: crate::project_index::ProjectIndex,
    recovery: Option<crate::runtime_recovery::RuntimeRecovery>,
    recovery_error: Option<String>,
    capture: capture::CaptureState,
    analysis: analysis::AnalysisState,
}

impl Workspace {
    pub fn open(root: PathBuf) -> Result<Self> {
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err(CoreError::new(
                "invalid_project",
                "A projektgyökér nem mappa.",
            ));
        }
        let capture = capture::CaptureState::new(&root)?;
        let analysis = analysis::AnalysisState::new(&root)?;
        Ok(Self {
            root,
            documents: BTreeMap::new(),
            closed_documents: BTreeMap::new(),
            fresh_revision_floor: 1,
            undo: VecDeque::new(),
            redo: Vec::new(),
            next_transaction: 1,
            completion_index: Default::default(),
            recovery: None,
            recovery_error: None,
            capture,
            analysis,
        })
    }
    /// Open with durable recovery in a caller-selected private storage root.
    pub fn open_recoverable(root: PathBuf, storage: PathBuf) -> Result<Self> {
        Self::open_recoverable_with_observer(
            root,
            storage,
            Box::new(crate::runtime_recovery::NoObserver),
        )
    }
    pub fn open_recoverable_with_observer(
        root: PathBuf,
        storage: PathBuf,
        observer: Box<dyn crate::RecoveryObserver>,
    ) -> Result<Self> {
        Self::open_recovery(root, storage, observer, true)
    }
    /// The default runtime can remain usable when private recovery setup is
    /// unavailable. Verification errors after setup are always propagated.
    pub fn open_with_optional_recovery(root: PathBuf, storage: PathBuf) -> Result<Self> {
        Self::open_recovery(
            root,
            storage,
            Box::new(crate::runtime_recovery::NoObserver),
            false,
        )
    }
    fn open_recovery(
        root: PathBuf,
        storage: PathBuf,
        observer: Box<dyn crate::RecoveryObserver>,
        strict: bool,
    ) -> Result<Self> {
        let mut workspace = Self::open(root)?;
        let (recovery, state) = match crate::runtime_recovery::RuntimeRecovery::open(
            &workspace.root,
            storage,
            observer,
        )? {
            crate::runtime_recovery::OpenRecovery::Enabled(recovery, state) => (recovery, state),
            crate::runtime_recovery::OpenRecovery::Unavailable(e) => {
                if strict {
                    return Err(e);
                }
                workspace.recovery_error = Some(e.code);
                return Ok(workspace);
            }
        };
        workspace.recovery = Some(recovery);
        if let Some(mut state) = state {
            // Legacy checkpoints predate the constant-size close high-water.
            // Their selected durable sequence is already monotonic across every
            // acknowledged mutation, so it safely seeds a later fresh load.
            let recovered_floor = workspace
                .recovery_status()
                .sequence
                .checked_add(1)
                .filter(|floor| *floor != u64::MAX)
                .ok_or_else(|| {
                    CoreError::new(
                        "recovery_corrupt",
                        "Recovery sequence cannot seed a usable fresh document revision",
                    )
                })?;
            state.fresh_revision_floor = state.fresh_revision_floor.max(recovered_floor);
            let pending = state.pending_save.take();
            if let Some(id) = pending.as_ref() {
                let d = state.documents.get_mut(id).ok_or_else(|| {
                    CoreError::new("recovery_corrupt", "Missing pending-save document")
                })?;
                if let Ok(path) = workspace.resolve(id) {
                    if path == d.path {
                        if let Ok((bytes, identity)) = read_saved_intent_target(&path) {
                            if bytes == d.bytes_for(&d.text) {
                                d.saved_text = d.text.clone();
                                d.disk_identity = identity;
                            }
                        }
                    }
                }
            }
            workspace.restore_state(state);
            let recovered:Vec<_>=workspace.documents.keys().cloned().collect();
            for id in recovered { workspace.qualify_open_baseline(&id); }
            workspace.completion_index.force_refresh();
            if pending.is_some() {
                workspace.persist_recovery(None)?;
            }
        }
        Ok(workspace)
    }
    pub fn recovery_status(&self) -> crate::RecoveryStatus {
        self.recovery
            .as_ref()
            .map(|r| r.status())
            .unwrap_or_else(|| crate::RecoveryStatus {
                last_error: self.recovery_error.clone(),
                ..Default::default()
            })
    }
    fn recovery_state(&self, pending_save: Option<String>) -> crate::runtime_recovery::State {
        crate::runtime_recovery::State {
            documents: self.documents.clone(),
            closed_documents: self.closed_documents.clone(),
            fresh_revision_floor: self.fresh_revision_floor,
            undo: self.undo.clone(),
            redo: self.redo.clone(),
            next_transaction: self.next_transaction,
            pending_save,
        }
    }
    fn restore_state(&mut self, s: crate::runtime_recovery::State) {
        self.documents = s.documents;
        self.closed_documents = s.closed_documents;
        self.fresh_revision_floor = s.fresh_revision_floor;
        self.undo = s.undo;
        self.redo = s.redo;
        self.next_transaction = s.next_transaction;
    }
    fn persist_recovery(&mut self, pending: Option<String>) -> Result<()> {
        let state = self.recovery_state(pending);
        if let Some(r) = self.recovery.as_mut() {
            r.commit(&state)?;
        }
        Ok(())
    }
    fn durable_change<T>(&mut self, action: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.observe_capture_change(|workspace| workspace.durable_change_inner(action))
    }
    fn durable_change_inner<T>(&mut self, action: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        if self.recovery.is_none() {
            return action(self);
        }
        self.recovery.as_ref().unwrap().writable()?;
        let before = self.recovery_state(None);
        let value = match action(self) {
            Ok(v) => v,
            Err(e) => {
                self.restore_state(before);
                return Err(e);
            }
        };
        let after = self.recovery_state(None);
        if after == before {
            return Ok(value);
        }
        if let Err(e) = self
            .recovery
            .as_mut()
            .unwrap()
            .commit_change(&before, &after)
        {
            if e.code != "recovery_commit_uncertain" {
                self.restore_state(before);
            }
            return Err(e);
        }
        Ok(value)
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn snapshots(&self) -> Vec<DocumentSnapshot> {
        self.documents.values().map(Document::snapshot).collect()
    }
    pub fn document_infos(&self) -> Vec<DocumentInfo> {
        self.documents.values().map(Document::info).collect()
    }
    pub fn syntax_window(
        &self,
        id: &str,
        expected_revision: u64,
        offset_utf16: u32,
        length_utf16: u32,
    ) -> Result<Vec<[u32; 3]>> {
        let document = self
            .documents
            .get(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if document.revision != expected_revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A dokumentum közben megváltozott.",
            ));
        }
        Ok(crate::syntax::syntax_spans(
            &document.text,
            offset_utf16,
            length_utf16,
        ))
    }

    pub fn completions(
        &mut self,
        id: &str,
        expected_revision: u64,
        caret_utf16: u32,
    ) -> Result<crate::completion::CompletionSet> {
        let document = self
            .documents
            .get(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if document.revision != expected_revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A dokumentum közben megváltozott.",
            ));
        }
        let context = crate::completion::context(&document.text, caret_utf16)?;
        if !context.needs_index() {
            return Ok(context.set);
        }
        self.completion_index
            .refresh(&self.root, &self.documents, id);
        Ok(crate::completion::with_index(
            context,
            &self.completion_index,
        ))
    }
    pub fn refresh_completion_index(&mut self) {
        self.completion_index.force_refresh();
    }

    pub fn definition(
        &mut self,
        id: &str,
        expected_revision: u64,
        offset_utf16: u32,
    ) -> Result<crate::definition::DefinitionSet> {
        let document = self
            .documents
            .get(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if document.revision != expected_revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A dokumentum közben megváltozott.",
            ));
        }
        let context = crate::definition::context(&document.text, offset_utf16)?;
        if context.symbol.is_none() {
            return Ok(context);
        }
        self.completion_index.force_refresh();
        self.completion_index
            .refresh(&self.root, &self.documents, id);
        Ok(crate::definition::with_index(
            context,
            &self.completion_index,
            &self.documents,
        ))
    }

    fn resolve(&self, relative: &str) -> Result<PathBuf> {
        let relative_path = Path::new(relative);
        if relative_path.is_absolute()
            || relative_path.components().any(|component| {
                matches!(
                    component,
                    Component::ParentDir | Component::Prefix(_) | Component::RootDir
                )
            })
        {
            return Err(CoreError::new(
                "path_escape",
                "Csak a projektgyökéren belüli relatív útvonal használható.",
            ));
        }
        validate_document_name(relative)?;
        let canonical = self.root.join(relative_path).canonicalize()?;
        if !canonical.starts_with(&self.root) {
            return Err(CoreError::new(
                "path_escape",
                "A fájl a projektgyökéren kívülre mutat.",
            ));
        }
        if !canonical.is_file() {
            return Err(CoreError::new("not_file", "A kijelölt útvonal nem fájl."));
        }
        Ok(canonical)
    }

    pub fn open_document(&mut self, relative: &str) -> Result<DocumentSnapshot> {
        let result=self.durable_change(|w| w.open_document_memory(relative));
        let (document,adopted)=result?;
        if adopted { self.qualify_open_baseline(&document.id); }
        Ok(document)
    }
    fn open_document_memory(&mut self, relative: &str) -> Result<(DocumentSnapshot,bool)> {
        let path = self.resolve(relative)?;
        let id = path
            .strip_prefix(&self.root)
            .expect("validated root")
            .to_str()
            .ok_or_else(|| CoreError::new("invalid_path", "A fájlnév nem UTF-8."))?
            .replace('\\', "/");
        validate_document_name(&id)?;
        let reopened = self.closed_documents.contains_key(&id);
        if reopened {
            if self.documents.len() >= MAX_OPEN_DOCUMENTS {
                return Err(CoreError::new("document_limit", "Legfeljebb 10 szövegfájl lehet nyitva."));
            }
            let document = self.closed_documents.remove(&id).expect("closed target");
            self.documents.insert(id.clone(), document);
        }
        if let Some(document) = self.documents.get_mut(&id) {
            let mut adopted=reopened;
            // Explicit reopen may adopt a replaced file's identity, but only
            // when its exact physical bytes still equal the saved baseline.
            // Dirty text, revision, origin and undo/redo are never reset.
            if let Some(recovery) = self.recovery.as_ref() {
                if crate::document::file_identity(&path)? != document.disk_identity {
                    recovery.verify_project_scope(&self.root)?;
                    if let Ok((bytes, identity)) = read_saved_intent_target(&path) {
                        if bytes == document.bytes_for(&document.saved_text)
                            && crate::document::file_identity(&path)? == identity
                        {
                            recovery.verify_project_scope(&self.root)?;
                            document.disk_identity = identity;
                            adopted=true;
                        }
                    }
                }
            }
            return Ok((document.snapshot(),adopted));
        }
        if self.documents.len() >= MAX_OPEN_DOCUMENTS {
            return Err(CoreError::new(
                "document_limit",
                "Legfeljebb 10 szövegfájl lehet nyitva.",
            ));
        }
        if fs::metadata(&path)?.len() > crate::MAX_FILE_BYTES as u64 {
            return Err(CoreError::new(
                "file_too_large",
                "A fájl meghaladja az 1 MiB határt.",
            ));
        }
        let bytes = fs::read(&path)?;
        let mut document = Document::load(id.clone(), path, bytes)?;
        // A released document is a new incarnation even when its path is the
        // same. Never let a pre-close expected_revision bind to new disk bytes.
        document.revision = self.fresh_revision_floor;
        self.check_source_budget(&[(&id, &document.text, &document.saved_text)])?;
        let snapshot = document.snapshot();
        self.documents.insert(id, document);
        Ok((snapshot,true))
    }

    pub fn snapshot(&self, id: &str) -> Result<DocumentSnapshot> {
        self.documents
            .get(id)
            .map(Document::snapshot)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))
    }

    pub fn apply_edits(
        &mut self,
        id: &str,
        expected_revision: u64,
        edits: Vec<TextEdit>,
        origin: &str,
    ) -> Result<DocumentInfo> {
        self.durable_change(|w| w.apply_edits_memory(id, expected_revision, edits, origin))
    }
    /// One memory/history transaction over the existing retained Documents.
    /// Every target, revision, range and candidate is checked before any assignment.
    /// Save remains explicit; existing durable/uncertain recovery semantics remain.
    pub fn apply_edit_group(
        &mut self,
        batches: Vec<(String, u64, Vec<TextEdit>)>,
        origin: &str,
    ) -> Result<Vec<DocumentInfo>> {
        self.durable_change(|workspace| workspace.apply_edit_group_memory(batches, origin))
    }
    fn apply_edit_group_memory(
        &mut self,
        batches: Vec<(String, u64, Vec<TextEdit>)>,
        origin: &str,
    ) -> Result<Vec<DocumentInfo>> {
        if batches.is_empty() || batches.len() > MAX_OPEN_DOCUMENTS || origin.len() > 16384 {
            return Err(CoreError::new("invalid_edit_group", "Invalid group size or origin"));
        }
        let mut seen = BTreeSet::new();
        let mut prepared = Vec::with_capacity(batches.len());
        let mut edit_count = 0usize;
        let mut group_bytes = 0usize;
        for (id, revision, edits) in batches {
            if !seen.insert(id.clone()) {
                return Err(CoreError::new("invalid_edit_group", "Duplicate group document"));
            }
            edit_count = edit_count.checked_add(edits.len()).ok_or_else(|| CoreError::new("too_many_edits", "Edit count overflow"))?;
            if edit_count > 1000 { return Err(CoreError::new("too_many_edits", "At most 1000 edits per group")); }
            let document = self.documents.get(&id).ok_or_else(|| CoreError::new("document_not_open", "Group document is not open"))?;
            if document.revision != revision {
                return Err(CoreError::new("revision_conflict", "Group document revision changed"));
            }
            let (text, patches) = document.prepare_edits(edits)?;
            let next_revision = if patches.is_empty() { revision } else {
                revision.checked_add(1).ok_or_else(|| CoreError::new("revision_conflict", "Revision exhausted"))?
            };
            for patch in &patches {
                group_bytes = group_bytes.checked_add(patch.before.len() + patch.after.len())
                    .ok_or_else(|| CoreError::new("history_limit", "Group history overflow"))?;
            }
            prepared.push((id, next_revision, text, patches));
        }
        if group_bytes > HISTORY_BYTES {
            return Err(CoreError::new("history_limit", "Group exceeds the existing history budget"));
        }
        self.check_source_budget(&prepared.iter().map(|(id, _, text, _)|
            (id.as_str(), text.as_str(), self.documents[id].saved_text.as_str())).collect::<Vec<_>>())?;
        if prepared.iter().all(|(_, _, _, patches)| patches.is_empty()) {
            return Ok(prepared.iter().map(|(id, _, _, _)| self.documents[id].info()).collect());
        }
        let transaction_id = self.next_transaction;
        let next_transaction = transaction_id.checked_add(1)
            .ok_or_else(|| CoreError::new("history_limit", "Transaction sequence exhausted"))?;
        let mut infos = Vec::with_capacity(prepared.len());
        let mut entries = Vec::with_capacity(prepared.len());
        // All fallible validation is complete. No per-document apply call or rollback.
        self.next_transaction = next_transaction;
        for (id, revision, text, patches) in prepared {
            let document = self.documents.get_mut(&id).expect("group target prevalidated under exclusive borrow");
            if !patches.is_empty() {
                document.text = text;
                document.revision = revision;
                document.last_origin = origin.into();
                document.transaction_id = transaction_id;
                entries.push(HistoryEntry {document_id: id.clone(), patches, origin: origin.into(), transaction_id});
            }
            infos.push(document.info());
        }
        self.redo.clear();
        self.undo.extend(entries);
        self.trim_undo_groups();
        Ok(infos)
    }
    fn trim_undo_groups(&mut self) {
        let mut bytes: usize = self.undo.iter().map(HistoryEntry::bytes).sum();
        while bytes > HISTORY_BYTES || self.undo.len() > HISTORY_ENTRIES {
            let first = self.undo.front().expect("history over budget is nonempty").transaction_id;
            if self.undo.back().is_some_and(|entry| entry.transaction_id == first) { break; }
            while self.undo.front().is_some_and(|entry| entry.transaction_id == first) {
                bytes -= self.undo.pop_front().expect("group row exists").bytes();
            }
        }
        self.prune_closed_documents();
    }
    fn apply_edits_memory(
        &mut self,
        id: &str,
        expected_revision: u64,
        edits: Vec<TextEdit>,
        origin: &str,
    ) -> Result<DocumentInfo> {
        let document = self
            .documents
            .get(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if document.revision != expected_revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A dokumentum közben megváltozott; olvasd újra az aktuális revíziót.",
            ));
        }
        let (text, patches) = document.prepare_edits(edits)?;
        if patches.is_empty() {
            return Ok(document.info());
        }
        self.check_source_budget(&[(id, &text, &document.saved_text)])?;
        let next_revision = document.revision.checked_add(1)
            .ok_or_else(|| CoreError::new("revision_conflict", "Revision exhausted"))?;
        let transaction_id = self.next_transaction;
        let next_transaction = transaction_id.checked_add(1)
            .ok_or_else(|| CoreError::new("history_limit", "Transaction sequence exhausted"))?;
        let document = self.documents.get_mut(id).expect("validated edit target");
        self.next_transaction = next_transaction;
        document.text = text;
        document.revision = next_revision;
        document.last_origin = origin.into();
        document.transaction_id = transaction_id;
        let snapshot = document.info();
        self.redo.clear();
        self.undo.push_back(HistoryEntry {
            document_id: id.into(),
            patches,
            origin: origin.into(),
            transaction_id,
        });
        self.trim_undo_groups();
        Ok(snapshot)
    }

    /// Failed history calls retain the previously acknowledged editor state.
    /// An uncertain provider publication remains selected and blocked; restoring
    /// caller memory here is deliberately not a durable rollback or a retry.
    fn history_change<T>(&mut self, action: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let open_before: BTreeSet<_> = self.documents.keys().cloned().collect();
        let result = self.observe_capture_change(|workspace| {
            let before = if workspace.recovery.is_some() {
                Some(workspace.recovery_state(None))
            } else {
                None
            };
            let result = workspace.durable_change_inner(action);
            if let Err(error) = &result {
                if error.code == "recovery_commit_uncertain" {
                    if let Some(before) = before {
                        workspace.restore_state(before);
                    }
                }
            }
            result
        });
        if result.is_ok() {
            // As with explicit Open, qualify saved disk metadata only after the
            // durable history change succeeds. This never publishes a Save ACK.
            let reopened: Vec<_> = self.documents.keys()
                .filter(|id| !open_before.contains(*id)).cloned().collect();
            for id in reopened { self.qualify_open_baseline(&id); }
        }
        result
    }

    pub fn undo(&mut self) -> Result<DocumentSnapshot> {
        self.history_change(|w| w.undo_memory())
    }
    fn undo_memory(&mut self) -> Result<DocumentSnapshot> {
        self.replay_history_group(true)
    }

    pub fn redo(&mut self) -> Result<DocumentSnapshot> {
        self.history_change(|w| w.redo_memory())
    }
    fn redo_memory(&mut self) -> Result<DocumentSnapshot> {
        self.replay_history_group(false)
    }
    fn replay_history_group(&mut self, undo: bool) -> Result<DocumentSnapshot> {
        let last = if undo { self.undo.back() } else { self.redo.last() };
        let transaction_id = last.map(|entry| entry.transaction_id).ok_or_else(|| {
            if undo { CoreError::new("nothing_to_undo", "Nincs visszavonható módosítás.") }
            else { CoreError::new("nothing_to_redo", "Nincs megismételhető módosítás.") }
        })?;
        let mut group: Vec<_> = if undo {
            self.undo.iter().rev().take_while(|entry| entry.transaction_id == transaction_id).cloned().collect()
        } else {
            self.redo.iter().rev().take_while(|entry| entry.transaction_id == transaction_id).cloned().collect()
        };
        group.reverse();
        let anchor = group.last().expect("nonempty history group").document_id.clone();
        let mut seen = BTreeSet::new();
        let mut prepared = Vec::with_capacity(group.len());
        for entry in &group {
            if !seen.insert(entry.document_id.clone()) { return Err(CoreError::new("history_invalid", "Repeated document in group")); }
            let document = self.documents.get(&entry.document_id).or_else(|| self.closed_documents.get(&entry.document_id))
                .ok_or_else(|| CoreError::new("history_invalid", "History document is not open"))?;
            let revision = document.revision.checked_add(1)
                .ok_or_else(|| CoreError::new("revision_conflict", "Revision exhausted"))?;
            let mut text = document.text.clone();
            let patches: Vec<_> = if undo { entry.patches.iter().rev().collect() } else { entry.patches.iter().collect() };
            for patch in patches {
                let (from, to) = if undo { (&patch.after, &patch.before) } else { (&patch.before, &patch.after) };
                let end = patch.start.checked_add(from.len()).ok_or_else(|| CoreError::new("history_invalid", "Patch overflow"))?;
                if text.get(patch.start..end) != Some(from.as_str()) {
                    return Err(CoreError::new("history_invalid", "History text/scalar binding differs"));
                }
                text.replace_range(patch.start..end, to);
            }
            if document.bytes_for(&text).len() > crate::MAX_FILE_BYTES {
                return Err(CoreError::new("file_too_large", "History result exceeds the existing encoding limit"));
            }
            // The original history origin stays intact, including legacy entries.
            // Only the derived presentation label is bounded at a UTF8 boundary.
            let prefix = if undo { "undo:" } else { "redo:" };
            let mut end = entry.origin.len().min(16384 - prefix.len());
            while !entry.origin.is_char_boundary(end) { end -= 1; }
            let origin = format!("{prefix}{}", &entry.origin[..end]);
            prepared.push((entry.document_id.clone(), text, revision, origin));
        }
        let reopening = prepared.iter().filter(|(id, _, _, _)| self.closed_documents.contains_key(id)).count();
        if self.documents.len() + reopening > MAX_OPEN_DOCUMENTS {
            return Err(CoreError::new("document_limit", "A visszavonáshoz előbb zárj be egy mentett fájlt."));
        }
        self.check_source_budget(&prepared.iter().map(|(id, text, _, _)| {
            let d = self.documents.get(id).or_else(|| self.closed_documents.get(id)).expect("history target");
            (id.as_str(), text.as_str(), d.saved_text.as_str())
        }).collect::<Vec<_>>())?;
        // Admission and all history/encoding/quota validation precede mutation.
        for (id, _, _, _) in &prepared {
            if let Some(document) = self.closed_documents.remove(id) { self.documents.insert(id.clone(), document); }
        }
        for (id, text, revision, origin) in prepared {
            let document = self.documents.get_mut(&id).expect("history target prevalidated");
            document.text = text; document.revision = revision;
            document.last_origin = origin; document.transaction_id = transaction_id;
        }
        if undo {
            for _ in 0..group.len() { self.undo.pop_back(); }
            self.redo.extend(group);
        } else {
            self.redo.truncate(self.redo.len() - group.len());
            self.undo.extend(group);
        }
        // Legacy v1 callers still receive one anchor snapshot; all group members
        // have changed together and remain observable through existing WorkspaceInfo.
        Ok(self.documents[&anchor].snapshot())
    }

    pub fn save_document(&mut self, id: &str, expected_revision: u64) -> Result<DocumentSnapshot> {
        let pending = self.prepare_save_ack(id, expected_revision);
        let result = self.observe_capture_change(|workspace| workspace.save_document_inner(id, expected_revision));
        if let (Some(pending), Ok(saved)) = (pending, &result) {
            // Includes durable recovery finalization; an Err never publishes ACK.
            self.confirm_save_ack(pending, saved);
        }
        result
    }
    fn save_document_inner(&mut self, id: &str, expected_revision: u64) -> Result<DocumentSnapshot> {
        if self.recovery.is_none() {
            return self.save_document_memory(id, expected_revision);
        }
        self.recovery.as_ref().unwrap().writable()?;
        // Validate before publishing intent. No recovery file grants Save permission.
        let path = self.resolve(id)?;
        let d = self
            .documents
            .get(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if d.revision != expected_revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A mentés várt revíziója elavult.",
            ));
        }
        if path != d.path
            || crate::document::file_identity(&path)? != d.disk_identity
            || fs::read(&path)? != d.bytes_for(&d.saved_text)
        {
            return Err(CoreError::new(
                "external_change",
                "A lemezbeli alapállapot megváltozott; nem történt írás.",
            ));
        }
        if d.text == d.saved_text {
            return Ok(d.snapshot());
        }
        self.persist_recovery(Some(id.into()))?;
        match self.save_document_memory(id, expected_revision) {
            Ok(snapshot) => {
                if let Err(e) = self.persist_recovery(None) {
                    return Err(CoreError::new(
                        "save_completed_recovery_failed",
                        format!("Document saved; undo retained; recovery finalization failed: {e}"),
                    ));
                }
                Ok(snapshot)
            }
            Err(error) => {
                let _ = self.persist_recovery(None);
                Err(error)
            }
        }
    }
    fn save_document_memory(
        &mut self,
        id: &str,
        expected_revision: u64,
    ) -> Result<DocumentSnapshot> {
        let path = self.resolve(id)?;
        let document = self
            .documents
            .get_mut(id)
            .ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
        if path != document.path {
            return Err(CoreError::new(
                "external_change",
                "A fájl útvonala másik célra mutat; nem írtuk felül.",
            ));
        }
        if expected_revision != document.revision {
            return Err(CoreError::new(
                "revision_conflict",
                "A mentendő revízió közben megváltozott.",
            ));
        }
        let baseline = document.bytes_for(&document.saved_text);
        if crate::document::file_identity(&path)? != document.disk_identity
            || fs::read(&path)? != baseline
        {
            return Err(CoreError::new(
                "external_change",
                "A fájlt másik program módosította; nem írtuk felül.",
            ));
        }
        if document.text == document.saved_text {
            return Ok(document.snapshot());
        }
        let bytes = document.bytes_for(&document.text);
        let permissions = fs::metadata(&path)?.permissions();
        if permissions.readonly() {
            return Err(CoreError::new("read_only", "A fájl írásvédett."));
        }
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document");
        let temporary = path.with_file_name(format!(
            ".{filename}.latexide-{}-{}.tmp",
            std::process::id(),
            TEMP_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let result = (|| -> Result<()> {
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)?;
            output.write_all(&bytes)?;
            output.set_permissions(permissions)?;
            output.sync_all()?;
            if crate::document::file_identity(&path)? != document.disk_identity
                || fs::read(&path)? != baseline
            {
                return Err(CoreError::new(
                    "external_change",
                    "A fájl mentés közben megváltozott; nem írtuk felül.",
                ));
            }
            fs::rename(&temporary, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        document.saved_text = document.text.clone();
        document.disk_identity = crate::document::file_identity(&path)?;
        Ok(document.snapshot())
    }

    pub fn list_files(&self) -> Result<Vec<FileEntry>> {
        let mut files = Vec::new();
        let mut pending = vec![self.root.clone()];
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                let kind = entry.file_type()?;
                if kind.is_symlink() {
                    continue;
                }
                if kind.is_dir() {
                    pending.push(entry.path());
                } else if kind.is_file() {
                    let path = entry
                        .path()
                        .strip_prefix(&self.root)
                        .expect("project entry")
                        .to_string_lossy()
                        .replace('\\', "/");
                    files.push(FileEntry {
                        path,
                        size: entry.metadata()?.len(),
                    });
                }
                if files.len() + pending.len() > 10_000 {
                    return Err(CoreError::new(
                        "project_too_large",
                        "A projekt fájllistája meghaladja a kezdeti korlátot.",
                    ));
                }
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(files)
    }
}

// Pending Save reconciliation uses the same project confinement and a bounded,
// nofollow file descriptor. Outside bytes cannot establish a new saved baseline.
fn read_saved_intent_target(path: &Path) -> Result<(Vec<u8>, Option<(u64, u64)>)> {
    use std::io::Read;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0x20000000);
    }
    let file = options.open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > crate::MAX_FILE_BYTES as u64 {
        return Err(CoreError::new(
            "external_change",
            "Pending Save target is not a bounded regular file",
        ));
    }
    #[cfg(unix)]
    let identity = {
        use std::os::unix::fs::MetadataExt;
        Some((metadata.dev(), metadata.ino()))
    };
    #[cfg(not(unix))]
    let identity = None;
    let mut bytes = Vec::new();
    file.take(crate::MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > crate::MAX_FILE_BYTES {
        return Err(CoreError::new(
            "external_change",
            "Pending Save target exceeded byte limit",
        ));
    }
    Ok((bytes, identity))
}
