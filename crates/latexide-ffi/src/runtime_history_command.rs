//! Private trusted Rust admission for Undo/Redo on the existing Runtime owner.
//!
//! Read-only observations cannot construct a ticket. A genuine ticket is opaque,
//! non-Clone and consumed before every apply attempt, including all refusals.
//! Fresh explicit host facts and the original Workspace capture are revalidated
//! under the same nonblocking owner guard as one existing Workspace Undo/Redo.
//! This is not Session authentication, a native command route or a wire DTO.

use super::{Runtime, command_observation::{Fact, HostFocus, HostView}};
use latexide_core::{CoreError, DocumentSnapshot, Result, contracts::WorkspaceSnapshot};
use latexide_core::services::workspace_settings::{
    command_registry::{BuildPhase, Capability, CommandId, CommandRegistry, RuntimeIdentity},
    workspace_observation::{HostCommandState, observe_workspace_commands},
};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError, Weak, atomic::{AtomicU64, Ordering}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HistoryCommand { Undo, Redo }
impl HistoryCommand {
    fn id(self) -> CommandId { match self { Self::Undo=>CommandId::Undo, Self::Redo=>CommandId::Redo } }
}

/// Current facts from a trusted in-process host, not a copied observation/grant.
/// Host generation must change when its active/focus/capability context changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TrustedHistoryContext<'a> {
    pub(crate) view: HostView<'a>,
    pub(crate) expected_revision: Fact<u64>,
    pub(crate) host_generation: Fact<u64>,
    pub(crate) composition_active: Fact<bool>,
}

#[derive(PartialEq, Eq)]
struct HostBinding {
    active_document: String,
    expected_revision: u64,
    host_generation: u64,
    focus: HostFocus,
    capability: Capability,
    composition_active: bool,
    busy: bool,
}

struct BoundHistoryCommand {
    owner: Weak<Mutex<Runtime>>,
    workspace: WorkspaceSnapshot,
    command: HistoryCommand,
    host: HostBinding,
}

/// Private fields, no public constructor, Clone, serializer or mutable payload.
pub(crate) struct RuntimeHistoryTicket { pending: Option<BoundHistoryCommand> }
impl RuntimeHistoryTicket {
    pub(crate) fn is_consumed(&self) -> bool { self.pending.is_none() }
}

pub(crate) struct RuntimeHistoryCommands { owner: Weak<Mutex<Runtime>>, correlation: u64 }

fn unavailable() -> CoreError { CoreError::new("runtime_unavailable", "History command owner is gone or poisoned") }
fn try_runtime(owner: &Arc<Mutex<Runtime>>) -> Result<MutexGuard<'_, Runtime>> {
    owner.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock=>CoreError::new("runtime_busy", "History command never waits for its Runtime owner"),
        TryLockError::Poisoned(_)=>unavailable(),
    })
}
fn known<T>(fact: Fact<T>, field: &str) -> Result<T> {
    match fact { Fact::Known(value)=>Ok(value), Fact::Unknown=>Err(CoreError::new("history_host_unknown",format!("Missing trusted host fact: {field}"))) }
}

fn validate_locked(runtime: &Runtime, command: HistoryCommand, host: TrustedHistoryContext<'_>, identity: RuntimeIdentity) -> Result<HostBinding> {
    // The source-pinned history_change provider restores caller state on failed
    // Undo/Redo, while uncertain storage publication stays selected and blocked.
    // Healthy recovery is admitted; no flag/error is cleared and this layer
    // neither rolls storage back nor retries an uncertain operation.
    let recovery=runtime.workspace.recovery_status();
    if recovery.blocked || recovery.last_error.as_deref()==Some("recovery_commit_uncertain") {
        return Err(CoreError::new("recovery_commit_uncertain", "Recovery remains blocked after uncertain publication; no command retry is permitted"));
    }
    if let Some(error)=recovery.last_error {
        return Err(CoreError::new("history_recovery_error", format!("Recovery is not healthy: {error}")));
    }
    if recovery.restored {
        return Err(CoreError::new("history_restored_unqualified", "Restored history command admission requires separate qualification"));
    }
    if runtime.composition.is_some() { return Err(CoreError::new("composition_active", "History waits for the actual Runtime composition to end")); }
    let composition_active=known(host.composition_active,"composition")?;
    if composition_active { return Err(CoreError::new("history_host_composition_active", "Trusted host still reports composition")); }
    let active=known(host.view.active_id,"active_document")?
        .ok_or_else(||CoreError::new("history_active_required", "History needs an explicit active retained document"))?;
    let revision=known(host.expected_revision,"expected_revision")?;
    let host_generation=known(host.host_generation,"host_generation")?;
    let focus=known(host.view.focus,"focus")?;
    let capabilities=known(host.view.capabilities,"capabilities")?;
    let busy=known(host.view.busy,"busy")?;
    // Correlation only: actual owner authority uses the ticket's private Weak,
    // and Workspace generation uses the original opaque snapshot, not numbers.
    let focus_target=match focus {
        HostFocus::SourceEditor=>latexide_core::services::workspace_settings::command_registry::FocusTarget::SourceEditor(identity),
        HostFocus::Workspace=>latexide_core::services::workspace_settings::command_registry::FocusTarget::Workspace(identity),
        HostFocus::OtherTextInput=>latexide_core::services::workspace_settings::command_registry::FocusTarget::OtherTextInput(identity),
        HostFocus::None=>latexide_core::services::workspace_settings::command_registry::FocusTarget::None,
        HostFocus::Foreign=>latexide_core::services::workspace_settings::command_registry::FocusTarget::Foreign,
    };
    let observation=observe_workspace_commands(&runtime.workspace,Some(active),HostCommandState {
        identity,focus:focus_target,composition_active,compiler_configured:runtime.compiler.is_some(),busy,
        capabilities,build_phase:BuildPhase::Idle,has_build_operation:false,
    }).map_err(|_|CoreError::new("active_document_not_open", "Active history document is not retained"))?;
    let document=observation.active_document.as_ref().expect("explicit retained ID validated");
    if document.revision!=revision { return Err(CoreError::new("revision_conflict", "Active document revision differs from trusted host")); }
    let command_state=CommandRegistry::default().resolve(command.id(),&observation.commands);
    if let Some(reason)=command_state.disabled_reason() {
        return Err(CoreError::new(&format!("history_command_{}",reason.code()),"Canonical history command gate refused"));
    }
    Ok(HostBinding {active_document:active.to_owned(),expected_revision:revision,host_generation,focus,
        capability:capabilities.get(command.id()),composition_active,busy})
}

impl RuntimeHistoryCommands {
    pub(crate) fn new(owner: &Arc<Mutex<Runtime>>) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let correlation=NEXT.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|value|value.checked_add(1))
            .map_err(|_|CoreError::new("history_correlation_exhausted","History presentation correlation exhausted"))?;
        Ok(Self {owner:Arc::downgrade(owner),correlation})
    }

    pub(crate) fn admit(&self, command: HistoryCommand, host: TrustedHistoryContext<'_>) -> Result<RuntimeHistoryTicket> {
        let owner=self.owner.upgrade().ok_or_else(unavailable)?;
        let runtime=try_runtime(&owner)?;
        let workspace=runtime.workspace.transaction_snapshot()?;
        let host=validate_locked(&runtime,command,host,RuntimeIdentity {owner:self.correlation,generation:workspace.epoch})?;
        Ok(RuntimeHistoryTicket {pending:Some(BoundHistoryCommand {owner:self.owner.clone(),workspace,command,host})})
    }

    pub(crate) fn apply(&self, ticket: &mut RuntimeHistoryTicket, host: TrustedHistoryContext<'_>) -> Result<DocumentSnapshot> {
        let bound=ticket.pending.take().ok_or_else(||CoreError::new("history_ticket_consumed", "History ticket already used, including a refused apply"))?;
        if !Weak::ptr_eq(&self.owner,&bound.owner) {
            return Err(CoreError::new("history_owner_mismatch", "History ticket belongs to another Runtime allocation"));
        }
        let owner=self.owner.upgrade().ok_or_else(unavailable)?;
        let mut runtime=try_runtime(&owner)?;
        runtime.workspace.revalidate_transaction_snapshot(&bound.workspace)?;
        let current=validate_locked(&runtime,bound.command,host,RuntimeIdentity {owner:self.correlation,generation:bound.workspace.epoch})?;
        if current.active_document!=bound.host.active_document {
            return Err(CoreError::new("history_active_changed", "Trusted active document changed after admission"));
        }
        if current.host_generation!=bound.host.host_generation {
            return Err(CoreError::new("history_host_generation_changed", "Trusted host generation changed after admission"));
        }
        if current!=bound.host { return Err(CoreError::new("history_host_binding_changed", "Trusted command facts differ from the admitted binding")); }
        // No history/edit reimplementation, implicit Save or recursive Runtime
        // lock: the existing all-target-prevalidated Workspace provider owns it.
        match bound.command {
            HistoryCommand::Undo=>runtime.workspace.undo(),
            HistoryCommand::Redo=>runtime.workspace.redo(),
        }
    }
}
