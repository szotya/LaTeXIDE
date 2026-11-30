//! Private observations from the same Runtime allocation used by its callers.
//!
//! No guard escapes, no dispatch occurs, and no editable document copy is kept.
//! The opaque lease binds the genuine Weak owner and existing retained Workspace
//! generation/epoch, not a caller-provided numeric stamp or credential. Existing
//! Runtime guards remain mandatory when any command is later executed.

use super::Runtime;
use latexide_core::{CoreError, Result, contracts::WorkspaceSnapshot};
use latexide_core::services::workspace_settings::{
    command_registry::{BuildPhase, Capability, CommandCapabilities, CommandId, CommandRegistry,
        CommandState, DisabledReason, FocusTarget, RuntimeIdentity},
    workspace_observation::{ActiveDocumentObservation, HostCommandState, WorkspaceObservation,
        observe_workspace_commands},
};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError, Weak, atomic::{AtomicU64, Ordering}};

/// Unknown is retained as data, never converted into a positive capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fact<T> { Known(T), Unknown }

/// Relative to the opaque lease's genuine owner, never a global focus query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HostFocus { SourceEditor, Workspace, OtherTextInput, None, Foreign }

/// Runtime has no active-document, native-focus or host-busy/capability fields.
/// A trusted in-process host must supply these explicitly; missing providers
/// use Unknown. None means an explicitly observed lack of active document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HostView<'a> {
    pub(crate) active_id: Fact<Option<&'a str>>,
    pub(crate) focus: Fact<HostFocus>,
    pub(crate) busy: Fact<bool>,
    pub(crate) capabilities: Fact<CommandCapabilities>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnknownReason { HostCapabilities, HostFocus, HostBusy, ActiveDocument, BuildState }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandObservation { Known(CommandState), Unknown(UnknownReason), Refused(HistoryRecoveryRefusal) }

/// A structural history entry is not proof that its recovery provider can apply
/// it. Keep this read-only decision separate from can_undo/can_redo and from the
/// opaque admission ticket. Existing apply guards remain authoritative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HistoryRecoveryRefusal { RecoveryBlocked, RecoveryError, RecoveryRestored }

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeCommandObservation {
    /// Service correlation label plus actual Workspace epoch; not authentication.
    pub(crate) identity: RuntimeIdentity,
    pub(crate) open_document_count: usize,
    pub(crate) active_document: Fact<Option<ActiveDocumentObservation>>,
    pub(crate) any_dirty: bool,
    pub(crate) can_undo: bool,
    pub(crate) can_redo: bool,
    pub(crate) composition_active: bool,
    pub(crate) compiler_configured: bool,
    pub(crate) host_busy: Fact<bool>,
    pub(crate) build_phase: Fact<BuildPhase>,
    pub(crate) has_build_operation: Fact<bool>,
    pub(crate) commands: [CommandObservation; 6],
}

pub(crate) struct RuntimeObservationLease {
    owner: Weak<Mutex<Runtime>>,
    workspace: WorkspaceSnapshot,
}

pub(crate) struct RuntimeCommandObservationBridge {
    owner: Weak<Mutex<Runtime>>,
    correlation: u64,
}

fn unavailable() -> CoreError {
    CoreError::new("runtime_unavailable", "Command observation owner is gone or poisoned")
}

fn try_runtime(owner: &Arc<Mutex<Runtime>>) -> Result<MutexGuard<'_, Runtime>> {
    owner.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => CoreError::new("runtime_busy", "Command observation never waits for the Runtime lock"),
        TryLockError::Poisoned(_) => unavailable(),
    })
}

impl RuntimeCommandObservationBridge {
    /// The trusted caller passes its existing owner, never constructs a Runtime.
    pub(crate) fn new(owner: &Arc<Mutex<Runtime>>) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let correlation = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .map_err(|_| CoreError::new("observation_identity_exhausted", "Command observation correlation exhausted"))?;
        Ok(Self { owner: Arc::downgrade(owner), correlation })
    }

    /// Bounded retained-document capture only: no filesystem scan or analysis I/O.
    pub(crate) fn lease(&self) -> Result<RuntimeObservationLease> {
        let owner = self.owner.upgrade().ok_or_else(unavailable)?;
        let runtime = try_runtime(&owner)?;
        let workspace = runtime.workspace.transaction_snapshot()?;
        Ok(RuntimeObservationLease { owner: self.owner.clone(), workspace })
    }

    pub(crate) fn observe(&self, lease: &RuntimeObservationLease, host: HostView<'_>) -> Result<RuntimeCommandObservation> {
        if !Weak::ptr_eq(&self.owner, &lease.owner) {
            return Err(CoreError::new("runtime_observation_owner_mismatch", "Lease belongs to another Runtime allocation"));
        }
        let owner = self.owner.upgrade().ok_or_else(unavailable)?;
        let runtime = try_runtime(&owner)?;
        runtime.workspace.revalidate_transaction_snapshot(&lease.workspace)?;
        let identity = RuntimeIdentity { owner: self.correlation, generation: lease.workspace.epoch };
        let focus = match host.focus {
            Fact::Known(HostFocus::SourceEditor) => FocusTarget::SourceEditor(identity),
            Fact::Known(HostFocus::Workspace) => FocusTarget::Workspace(identity),
            Fact::Known(HostFocus::OtherTextInput) => FocusTarget::OtherTextInput(identity),
            Fact::Known(HostFocus::Foreign) => FocusTarget::Foreign,
            Fact::Known(HostFocus::None) | Fact::Unknown => FocusTarget::None,
        };
        let active = match host.active_id { Fact::Known(id) => id, Fact::Unknown => None };
        let capabilities = match host.capabilities {
            Fact::Known(value) => value,
            Fact::Unknown => CommandCapabilities::default(),
        };
        let composition_active = runtime.composition.is_some();
        let compiler_configured = runtime.compiler.is_some();
        let core = observe_workspace_commands(&runtime.workspace, active, HostCommandState {
            identity, focus, composition_active, compiler_configured,
            busy: match host.busy { Fact::Known(value) => value, Fact::Unknown => true },
            capabilities,
            // These local resolver placeholders are never exposed as facts.
            // BuildSupervisor::latest() blocks and conflates poison with no job;
            // do not call it inside this nonblocking Runtime loan. Build/Cancel
            // remain Unknown unless an independent earlier guard proves refusal.
            build_phase: BuildPhase::Idle, has_build_operation: false,
        }).map_err(|_| CoreError::new("active_document_not_open", "Active ID is not retained in this Runtime Workspace"))?;
        let recovery = runtime.workspace.recovery_status();
        let history_refusal = if recovery.blocked || recovery.last_error.as_deref() == Some("recovery_commit_uncertain") {
            Some(HistoryRecoveryRefusal::RecoveryBlocked)
        } else if recovery.last_error.is_some() {
            Some(HistoryRecoveryRefusal::RecoveryError)
        } else if recovery.restored {
            Some(HistoryRecoveryRefusal::RecoveryRestored)
        } else {
            None
        };
        let commands = CommandId::ALL.map(|id| {
            let projected = project(id, &core, host);
            // Preserve canonical refusals and explicit Unknown host facts. Only
            // a would-be enabled history command needs the provider overlay.
            match (id, projected, history_refusal) {
                (CommandId::Undo | CommandId::Redo, CommandObservation::Known(state), Some(reason))
                    if state.is_enabled() => CommandObservation::Refused(reason),
                _ => projected,
            }
        });
        Ok(RuntimeCommandObservation {
            identity,
            open_document_count: core.open_document_count,
            active_document: match host.active_id {
                Fact::Known(_) => Fact::Known(core.active_document.clone()),
                Fact::Unknown => Fact::Unknown,
            },
            any_dirty: core.any_dirty, can_undo: core.can_undo, can_redo: core.can_redo,
            composition_active, compiler_configured, host_busy: host.busy,
            build_phase: Fact::Unknown, has_build_operation: Fact::Unknown, commands,
        })
    }
}

fn project(id: CommandId, core: &WorkspaceObservation, host: HostView<'_>) -> CommandObservation {
    let capabilities = match host.capabilities {
        Fact::Unknown => return CommandObservation::Unknown(UnknownReason::HostCapabilities),
        Fact::Known(value) => value,
    };
    let state = CommandRegistry::default().resolve(id, &core.commands);
    if capabilities.get(id) == Capability::Unsupported { return CommandObservation::Known(state); }
    if matches!(host.focus, Fact::Unknown) { return CommandObservation::Unknown(UnknownReason::HostFocus); }
    // These known refusals precede busy/capability/build in the unchanged registry.
    if matches!(state.disabled_reason(), Some(DisabledReason::NoFocus | DisabledReason::ForeignFocus | DisabledReason::Composition)) {
        return CommandObservation::Known(state);
    }
    if matches!(host.busy, Fact::Unknown) { return CommandObservation::Unknown(UnknownReason::HostBusy); }
    if matches!(state.disabled_reason(), Some(DisabledReason::Busy | DisabledReason::CapabilityUnavailable)) {
        return CommandObservation::Known(state);
    }
    if matches!(id, CommandId::Undo | CommandId::Redo | CommandId::Find) && matches!(host.active_id, Fact::Unknown) {
        return CommandObservation::Unknown(UnknownReason::ActiveDocument);
    }
    if matches!(id, CommandId::Build | CommandId::Cancel) {
        return CommandObservation::Unknown(UnknownReason::BuildState);
    }
    CommandObservation::Known(state)
}
