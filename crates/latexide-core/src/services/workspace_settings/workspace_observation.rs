//! Read-only command facts from the authoritative, already-open Workspace.
//!
//! A borrowed Workspace proves the workspace is open, even with no retained
//! documents. The caller supplies the active retained document ID and all host
//! identity/focus/composition/compiler/build facts explicitly. This observation
//! neither opens documents nor authorizes execution: Runtime guards still apply.

use crate::Workspace;

use super::command_registry::{
    BuildPhase, Capability, CommandCapabilities, CommandId, CommandSnapshot, FocusTarget,
    RuntimeCommandState, RuntimeIdentity,
};

/// Trusted host observation, with no inferred owner or default-available state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostCommandState {
    pub identity: RuntimeIdentity,
    pub focus: FocusTarget,
    pub composition_active: bool,
    pub compiler_configured: bool,
    pub busy: bool,
    pub build_phase: BuildPhase,
    pub has_build_operation: bool,
    pub capabilities: CommandCapabilities,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveDocumentObservation {
    pub id: String,
    pub revision: u64,
    pub dirty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceObservation {
    pub open_document_count: usize,
    pub active_document: Option<ActiveDocumentObservation>,
    pub any_dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub commands: CommandSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationError {
    /// An ID supplied as active must already be retained in this Workspace.
    ActiveDocumentNotOpen,
}

pub fn observe_workspace_commands(
    workspace: &Workspace,
    active_id: Option<&str>,
    host: HostCommandState,
) -> Result<WorkspaceObservation, ObservationError> {
    let documents = workspace.document_infos();
    let active_document = match active_id {
        None => None,
        Some(id) => {
            let document = documents
                .iter()
                .find(|document| document.id == id)
                .ok_or(ObservationError::ActiveDocumentNotOpen)?;
            Some(ActiveDocumentObservation {
                id: document.id.clone(),
                revision: document.revision,
                dirty: document.dirty,
            })
        }
    };
    let any_dirty = documents.iter().any(|document| document.dirty);
    let can_undo = workspace.can_undo();
    let can_redo = workspace.can_redo();
    let capabilities = CommandCapabilities::new(CommandId::ALL.map(|id| {
        let host_capability = host.capabilities.get(id);
        let history_available = match id {
            CommandId::Undo => can_undo,
            CommandId::Redo => can_redo,
            _ => true,
        };
        // History only narrows an explicit host grant. It never promotes an
        // unsupported/unavailable capability, including when history exists.
        if host_capability == Capability::Available && !history_available {
            Capability::Unavailable
        } else {
            host_capability
        }
    }));
    let commands = CommandSnapshot {
        runtime: RuntimeCommandState {
            identity: host.identity,
            workspace_open: true,
            has_active_document: active_document.is_some(),
            has_dirty_documents: any_dirty,
            compiler_configured: host.compiler_configured,
            busy: host.busy,
            build_phase: host.build_phase,
            has_build_operation: host.has_build_operation,
            capabilities,
        },
        focus: host.focus,
        composition_active: host.composition_active,
    };
    Ok(WorkspaceObservation {
        open_document_count: documents.len(),
        active_document,
        any_dirty,
        can_undo,
        can_redo,
        commands,
    })
}
