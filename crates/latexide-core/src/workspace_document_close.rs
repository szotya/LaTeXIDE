//! Active slots and history retention belong to the same authoritative Workspace.
//! Closed clean documents without history are released, never cached indefinitely.
use super::{Workspace, HISTORY_ENTRIES};
use crate::{CoreError, Result, MAX_FILE_BYTES, MAX_OPEN_DOCUMENTS};

pub(crate) const SOURCE_MEMORY_BYTES: usize = MAX_OPEN_DOCUMENTS * MAX_FILE_BYTES;

impl Workspace {
    /// Correlation with this owner/epoch, not an authentication capability.
    pub fn document_lifecycle(&self) -> String { self.analysis_host_identity() }

    pub fn close_document(&mut self, id: &str, expected_revision: u64, expected_lifecycle: &str) -> Result<()> {
        self.durable_change(|w| {
            let d = w.documents.get(id).ok_or_else(|| CoreError::new("document_not_open", "A dokumentum nincs megnyitva."))?;
            if d.revision != expected_revision {
                return Err(CoreError::new("revision_conflict", "A dokumentum közben megváltozott; próbáld újra a bezárást."));
            }
            if w.document_lifecycle() != expected_lifecycle {
                return Err(CoreError::new("stale_snapshot", "A munkaterület közben megváltozott; próbáld újra a bezárást."));
            }
            if d.text != d.saved_text {
                return Err(CoreError::new("document_dirty", "Bezárás előtt mentsd a dokumentum módosításait."));
            }
            let fresh_revision = d.revision
                .checked_add(1)
                .filter(|revision| *revision != u64::MAX)
                .ok_or_else(|| CoreError::new("revision_conflict", "A dokumentum revíziója kimerült; a bezárás nem történt meg."))?;
            let retained = w.undo.iter().chain(w.redo.iter()).any(|h| h.document_id == id);
            // One u64 covers every released path; this is not a hidden document
            // cache. A history-retained Document keeps its semantic revision.
            w.fresh_revision_floor = w.fresh_revision_floor.max(fresh_revision);
            let d = w.documents.remove(id).expect("validated close target");
            if retained { w.closed_documents.insert(id.to_owned(), d); }
            w.prune_closed_documents();
            Ok(())
        })
    }

    pub(super) fn prune_closed_documents(&mut self) {
        let undo = &self.undo; let redo = &self.redo;
        self.closed_documents.retain(|id, _| undo.iter().chain(redo.iter()).any(|h| &h.document_id == id));
        debug_assert!(self.closed_documents.len() <= HISTORY_ENTRIES);
    }

    /// Charge max(current,saved) for every active and history-retained document.
    /// Thus both source strings together remain <=20 MiB, plus unchanged bounded
    /// delta history. Overrides are prepared values, never partially applied edits.
    pub(super) fn check_source_budget(&self, overrides: &[(&str, &str, &str)]) -> Result<()> {
        let mut total = 0usize;
        for (id, d) in self.documents.iter().chain(self.closed_documents.iter()) {
            let (text, saved) = overrides.iter().find(|(name, _, _)| *name == id.as_str())
                .map(|(_, text, saved)| (*text, *saved)).unwrap_or((&d.text, &d.saved_text));
            total = total.saturating_add(text.len().max(saved.len()));
        }
        for (id, text, saved) in overrides {
            if !self.documents.contains_key(*id) && !self.closed_documents.contains_key(*id) {
                total = total.saturating_add(text.len().max(saved.len()));
            }
        }
        if total > SOURCE_MEMORY_BYTES {
            return Err(CoreError::new("source_memory_quota", "A megnyitott és visszavonáshoz megtartott források elérték a 10 MiB memóriakeretet."));
        }
        Ok(())
    }
}
