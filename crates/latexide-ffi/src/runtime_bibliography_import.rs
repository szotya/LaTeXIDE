//! Private binder over the genuine Runtime Weak owner and published main gate.
//! Main freshness checks and Core apply may retain the owner guard. Recovery
//! persistence is real IO; no off-lock/latency/public ABI claim is made here.
use super::{Runtime,analysis_capture::{RuntimeAnalysisGate,RuntimeAnalysisCapture}};
use latexide_core::{CoreError,contracts::SnapshotLimits,MAX_FILE_BYTES,
    services::bibliography::{import_plan::ImportPlanLimits,import_preview::MAX_CANDIDATE_BYTES},
    workspace_bibliography_import::{self as core,WorkspaceImportTransaction,ImportPreconditions,ImportDisplay,ImportApplied,ImportError}};
use std::sync::{Arc,Mutex};

#[derive(Debug)]
pub(crate) enum Error {Runtime(CoreError),Core(ImportError)}
type Result<T>=std::result::Result<T,Error>;
pub(crate) struct RuntimeImportToken {frame:RuntimeAnalysisCapture,pending:Option<WorkspaceImportTransaction>}
impl RuntimeImportToken {pub(crate) fn is_consumed(&self)->bool {self.pending.is_none()}}
pub(crate) struct RuntimeBibImportService {gate:RuntimeAnalysisGate}
fn consumed()->Error {Error::Runtime(CoreError::new("runtime_import_consumed","Runtime import token already consumed"))}
impl RuntimeBibImportService {
    pub(crate) fn new(owner:&Arc<Mutex<Runtime>>)->Self {Self{gate:RuntimeAnalysisGate::new(owner)}}
    pub(crate) fn prepare(&self,incoming:&str,expected:ImportPreconditions<'_>,limits:ImportPlanLimits)->Result<RuntimeImportToken> {
        if incoming.len()>MAX_CANDIDATE_BYTES {return Err(Error::Runtime(CoreError::new("runtime_import_request_quota","Incoming import text exceeds 256 KiB")));}
        let frame=self.gate.capture_with_limits(&SnapshotLimits{max_files:128,max_file_bytes:MAX_FILE_BYTES,max_total_bytes:8*MAX_FILE_BYTES}).map_err(Error::Runtime)?;
        let pending=self.gate.with_revalidated_runtime(&frame,|runtime| {
            // Genuine current open memory; no filesystem capture or Save is
            // initiated by Core preparation. Display data cannot enter here.
            Ok(core::prepare(&runtime.workspace,incoming,expected,limits))
        }).map_err(Error::Runtime)?.map_err(Error::Core)?;
        Ok(RuntimeImportToken{frame,pending:Some(pending)})
    }
    pub(crate) fn preview(&self,token:&RuntimeImportToken,incoming:&str,selection:&[&str])->Result<ImportDisplay> {
        let pending=token.pending.as_ref().ok_or_else(consumed)?;
        self.gate.with_revalidated_runtime(&token.frame,|runtime| {
            Ok(pending.description(&runtime.workspace,incoming,selection))
        }).map_err(Error::Runtime)?.map_err(Error::Core)
    }
    pub(crate) fn apply(&self,token:&mut RuntimeImportToken,incoming:&str,selection:&[&str],origin:&str)->Result<ImportApplied> {
        // Consume before owner/busy/context/full-capture checks, even on failure.
        let mut pending=token.pending.take().ok_or_else(consumed)?;
        self.gate.with_revalidated_runtime(&token.frame,|runtime| {
            // One existing Core transaction/Undo group. Its durable recovery
            // IO is allowed; do not describe the entire callback as off-lock.
            Ok(pending.apply(&mut runtime.workspace,incoming,selection,origin))
        }).map_err(Error::Runtime)?.map_err(Error::Core)
    }
}
#[cfg(all(test,target_os="macos"))]
#[path="runtime_bibliography_import_tests.rs"]
mod tests;
