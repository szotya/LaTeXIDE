//! Internal explicit read-only crossref values on the one actual Runtime owner.
//! The opaque request binds the complete genuine input, not value support or
//! edit/Save/ACK authority. The existing gate uses Weak + nonblocking try_lock.
//! Owned values/diagnostics are historical display after the call returns.
//! Every observation and provenance read revalidates the original full capture.
use super::{Runtime, analysis_capture::{RuntimeAnalysisCapture, RuntimeAnalysisGate}};
use latexide_core::{CoreError, MAX_FILE_BYTES, contracts::{SnapshotLimits, WorkspaceSnapshot},
    services::bibliography::{LocalBibliographyProvider, workspace_adapter::WorkspaceBibliography,
        crossref_value_view::{CrossrefValue, CrossrefValueError, CrossrefValueLimits}}};
use std::sync::{Arc, Mutex, Weak};

#[derive(Debug)]
pub(crate) enum RuntimeCrossrefValueError {
    Runtime(CoreError),
    Value(CrossrefValueError),
}
type Result<T> = std::result::Result<T, RuntimeCrossrefValueError>;

pub(crate) struct RuntimeCrossrefValueCapture {
    owner: Weak<Mutex<Runtime>>,
    runtime_capture: RuntimeAnalysisCapture,
    bibliography: WorkspaceBibliography,
    key: String,
    field: String,
    limits: CrossrefValueLimits,
}
pub(crate) struct RuntimeBibliographyCrossrefValues {
    owner: Weak<Mutex<Runtime>>,
    gate: RuntimeAnalysisGate,
}
impl RuntimeBibliographyCrossrefValues {
    pub(crate) fn new(owner: &Arc<Mutex<Runtime>>) -> Self {
        Self { owner: Arc::downgrade(owner), gate: RuntimeAnalysisGate::new(owner) }
    }
    pub(crate) fn prepare(&self, key: &str, field: &str) -> Result<RuntimeCrossrefValueCapture> {
        self.prepare_with_limits(key, field, &CrossrefValueLimits::default())
    }
    pub(crate) fn prepare_with_limits(&self, key: &str, field: &str, limits: &CrossrefValueLimits)
        -> Result<RuntimeCrossrefValueCapture>
    {
        // Admission bound only, not a diagnosis of unavailable input or value.
        if key.len() > 256 || field.len() > 256 {
            return Err(RuntimeCrossrefValueError::Runtime(CoreError::new("runtime_crossref_request_quota",
                "Crossref request key/field must fit the existing Core byte bound")));
        }
        let runtime_capture = self.gate.capture_with_limits(&SnapshotLimits {
            max_files: 128, max_file_bytes: MAX_FILE_BYTES, max_total_bytes: 8 * MAX_FILE_BYTES,
        }).map_err(RuntimeCrossrefValueError::Runtime)?;
        let bibliography = self.gate.with_revalidated_runtime(&runtime_capture, |runtime| {
            let bibliography = LocalBibliographyProvider.inspect_workspace(&mut runtime.workspace)?;
            if bibliography.snapshot() != runtime_capture.snapshot() {
                return Err(CoreError::new("runtime_crossref_capture_mismatch",
                    "Canonical bibliography differs from the complete Runtime capture"));
            }
            Ok(bibliography)
        }).map_err(RuntimeCrossrefValueError::Runtime)?;
        self.gate.revalidate(&runtime_capture).map_err(RuntimeCrossrefValueError::Runtime)?;
        Ok(RuntimeCrossrefValueCapture { owner: self.owner.clone(), runtime_capture, bibliography,
            key: key.into(), field: field.into(), limits: *limits })
    }
    fn check_owner(&self, capture: &RuntimeCrossrefValueCapture) -> Result<()> {
        if !Weak::ptr_eq(&self.owner, &capture.owner) {
            return Err(RuntimeCrossrefValueError::Runtime(CoreError::new("runtime_crossref_owner_mismatch",
                "Crossref capture belongs to another Runtime allocation")));
        }
        Ok(())
    }
    pub(crate) fn observe(&self, capture: &RuntimeCrossrefValueCapture) -> Result<CrossrefValue> {
        self.check_owner(capture)?;
        self.gate.with_revalidated_runtime(&capture.runtime_capture, |runtime| {
            let result = capture.bibliography.crossref_value_view_with_limits(&mut runtime.workspace,
                &capture.key, &capture.field, &capture.limits)
                .and_then(|view| view.data(&mut runtime.workspace).cloned());
            Ok(result)
        }).map_err(RuntimeCrossrefValueError::Runtime)?.map_err(RuntimeCrossrefValueError::Value)
    }
    pub(crate) fn source_snapshot<'a>(&self, capture: &'a RuntimeCrossrefValueCapture) -> Result<&'a WorkspaceSnapshot> {
        self.check_owner(capture)?;
        self.gate.with_revalidated_runtime(&capture.runtime_capture, |runtime| {
            capture.bibliography.revalidate(&mut runtime.workspace)?;
            Ok(capture.bibliography.snapshot())
        }).map_err(RuntimeCrossrefValueError::Runtime)
    }
    pub(crate) fn revalidate(&self, capture: &RuntimeCrossrefValueCapture) -> Result<()> {
        self.source_snapshot(capture).map(|_| ())
    }
}
