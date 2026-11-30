//! Planning over the real Workspace owner capture; no mutation or retained lease.
use super::TransactionService;
use crate::{CoreError, Workspace};
use latexide_contracts::{RevisionedEdit, WorkspaceSnapshot};
use latexide_contracts::transactions::{PreparedTransaction, TransactionError, TransactionsPort};

/// Owned immutable planning data captured by this bridge from an actual Workspace.
///
/// The fields are private to preserve the capture/plan pairing through this API.
/// This Rust-only value has no serialization, authentication or apply authority.
/// It retains no Workspace borrow or Runtime lock after a method returns.
#[derive(Debug)]
pub struct WorkspaceTransaction {
    snapshot: WorkspaceSnapshot,
    plan: PreparedTransaction,
}

impl WorkspaceTransaction {
    pub fn snapshot(&self) -> &WorkspaceSnapshot {
        &self.snapshot
    }

    pub fn plan(&self) -> &PreparedTransaction {
        &self.plan
    }
}

/// Preserve the real owner error separately from v1 planning refusal.
/// This is an in-process Rust error, not a new contract/wire DTO.
#[derive(Debug)]
pub enum WorkspaceTransactionError {
    Workspace(CoreError),
    Transaction(TransactionError),
}

impl std::fmt::Display for WorkspaceTransactionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Workspace(error) => write!(formatter, "Workspace capture: {error}"),
            Self::Transaction(error) => write!(formatter, "Transaction planning: {error:?}"),
        }
    }
}

impl std::error::Error for WorkspaceTransactionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Workspace(error) => Some(error),
            Self::Transaction(_) => None,
        }
    }
}

impl TransactionService {
    /// Capture retained documents from their actual owner and validate the whole plan.
    /// Caller edits provide expected revisions/ranges; the owner supplies identity/epoch.
    /// Capture budgets may lower the host limits and cannot raise the editor ceilings.
    pub fn prepare_workspace_transaction(
        &self,
        workspace: &Workspace,
        edits: Vec<RevisionedEdit>,
    ) -> Result<WorkspaceTransaction, WorkspaceTransactionError> {
        let snapshot = workspace
            .transaction_snapshot_with_limits(&self.limits)
            .map_err(WorkspaceTransactionError::Workspace)?;
        let plan = self
            .prepare_transaction(&snapshot, edits)
            .map_err(WorkspaceTransactionError::Transaction)?;
        workspace
            .revalidate_transaction_snapshot(&snapshot)
            .map_err(WorkspaceTransactionError::Workspace)?;
        Ok(WorkspaceTransaction { snapshot, plan })
    }

    /// Recheck the owner generation/epoch/content and the entire v1 plan binding.
    ///
    /// The shared Workspace borrow covers only this call. A future mutating Runtime
    /// caller must keep its real owner lock/lease across revalidation and mutation;
    /// this successful read does not create or retain that critical section.
    pub fn revalidate_workspace_transaction(
        &self,
        workspace: &Workspace,
        transaction: &WorkspaceTransaction,
    ) -> Result<(), WorkspaceTransactionError> {
        workspace
            .revalidate_transaction_snapshot(&transaction.snapshot)
            .map_err(WorkspaceTransactionError::Workspace)?;
        self.revalidate_transaction(&transaction.snapshot, &transaction.plan)
            .map_err(WorkspaceTransactionError::Transaction)
    }
}


// A minimal typed Core commit adapter over PR211's existing one-group primitive.
// The caller's exclusive &mut Workspace borrow spans validation and mutation;
// a Runtime caller must retain its original Arc<Mutex<Runtime>> guard around it.
fn transaction_position_map(text:&str,endpoints:&std::collections::BTreeSet<u32>)
    ->Result<std::collections::BTreeMap<u32,crate::Position>,WorkspaceTransactionError> {
    let invalid=||WorkspaceTransactionError::Transaction(TransactionError::InvalidRange);
    let mut wanted=endpoints.iter().copied().peekable();let mut mapped=std::collections::BTreeMap::new();
    let (mut offset,mut line,mut column)=(0u32,0u32,0u32);
    for ch in text.chars() {
        if wanted.peek()==Some(&offset) {mapped.insert(offset,crate::Position{line,character:column});wanted.next();}
        if wanted.peek().is_some_and(|target|*target<offset) {return Err(invalid());}
        if wanted.peek().is_none() {return Ok(mapped);}
        offset=offset.checked_add(ch.len_utf16() as u32).ok_or_else(invalid)?;
        if ch=='\n' {line=line.checked_add(1).ok_or_else(invalid)?;column=0;}
        else {column=column.checked_add(ch.len_utf16() as u32).ok_or_else(invalid)?;}
    }
    if wanted.peek()==Some(&offset) {mapped.insert(offset,crate::Position{line,character:column});wanted.next();}
    if wanted.peek().is_some() {Err(invalid())}else{Ok(mapped)}
}
impl TransactionService {
    /// Consume the genuine owner-captured typed plan and commit all validated
    /// original-coordinate edits once. This does not save or acquire another owner.
    pub fn commit_workspace_transaction(&self,workspace:&mut Workspace,transaction:WorkspaceTransaction,origin:&str)
        ->Result<Vec<crate::DocumentInfo>,WorkspaceTransactionError> {
        self.revalidate_workspace_transaction(workspace,&transaction)?;
        let invalid=||WorkspaceTransactionError::Transaction(TransactionError::InvalidRange);
        let mut grouped:std::collections::BTreeMap<&str,Vec<&RevisionedEdit>>=std::collections::BTreeMap::new();
        for e in &transaction.plan.edits {grouped.entry(&e.document_id).or_default().push(e);}
        if grouped.is_empty() {return Err(WorkspaceTransactionError::Workspace(CoreError::new("transaction_empty","No edited target")));}
        let mut batches=Vec::with_capacity(grouped.len());
        for (id,edits) in grouped {
            let file=transaction.snapshot.files.iter().find(|f|f.path==id).ok_or_else(invalid)?;
            let revision=file.revision.ok_or_else(invalid)?;
            let text=file.text().map_err(|_|invalid())?;
            let mut endpoints=std::collections::BTreeSet::new();
            for e in &edits {endpoints.insert(e.start_utf16);endpoints.insert(e.start_utf16.checked_add(e.length_utf16).ok_or_else(invalid)?);}
            let positions=transaction_position_map(text,&endpoints)?;
            let mut converted=Vec::with_capacity(edits.len());
            for e in edits {
                let end=e.start_utf16.checked_add(e.length_utf16).ok_or_else(invalid)?;
                converted.push(crate::TextEdit{start:*positions.get(&e.start_utf16).ok_or_else(invalid)?,
                    end:*positions.get(&end).ok_or_else(invalid)?,text:e.replacement.clone()});
            }
            batches.push((id.to_owned(),revision,converted));
        }
        // All target conversions complete before this last typed owner check.
        self.revalidate_workspace_transaction(workspace,&transaction)?;
        workspace.apply_edit_group(batches,origin).map_err(WorkspaceTransactionError::Workspace)
    }
}
