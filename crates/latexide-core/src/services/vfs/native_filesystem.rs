//! Read-only native ingress for an immutable, explicit analysis-source name set.
//! Reuses the existing no-follow descriptor/stat/byte capture; never walks a tree.
//! Identity and digests are observations, not editor revisions or Save/host authority.
//! Sequential checked reads are not an atomic workspace snapshot or OS confinement.
use super::{Observation, ObservationProducer, filesystem::{BoundedFilesystemProducer,
    CaptureReceipt, HostOverlays, TraversalLimits}};
use latexide_contracts::{SnapshotLimits, vfs::VfsError};
use std::path::PathBuf;
pub use super::filesystem::{NativeCapture, NativeFileBytes, NativePrefixIdentity};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativePlatform { MacOS, Unsupported }
#[derive(Debug, Clone, PartialEq)]
pub enum NativeFilesystemError { UnsupportedPlatform, Capture(VfsError) }
#[derive(Clone)]
struct DiskOnly;
impl HostOverlays for DiskOnly {
    fn snapshot(&self, _: &SnapshotLimits) -> Result<Vec<super::OverlayObservation>, VfsError> {
        Ok(Vec::new())
    }
}
/// Only construction through the explicit selected-path constructor is available.
/// At most128 exact .tex/.ltx/.sty/.cls/.bib names; missing names mean absence.
/// Reads cap raw bytes at1MiB/file and the caller's bounded total/entry limits.
/// Read-only regular files are allowed. Symlinks and hardlink aliases refuse.
#[derive(Clone)]
pub struct NativeFilesystemProducer { inner: BoundedFilesystemProducer<DiskOnly> }
impl NativeFilesystemProducer {
    pub const fn platform() -> NativePlatform {
        if cfg!(target_os="macos") { NativePlatform::MacOS } else { NativePlatform::Unsupported }
    }
    pub fn new(root: PathBuf, paths: Vec<String>, traversal: TraversalLimits)
        -> Result<Self, NativeFilesystemError>
    {
        if Self::platform()==NativePlatform::Unsupported {
            return Err(NativeFilesystemError::UnsupportedPlatform);
        }
        let inner=BoundedFilesystemProducer::for_paths(root,DiskOnly,traversal,paths)
            .map_err(NativeFilesystemError::Capture)?;
        Ok(Self{inner})
    }
    pub fn selected_paths(&self) -> &[String] {
        self.inner.selected_paths().expect("native producer has a fixed selected path set")
    }
    pub fn capture(&self, limits:&SnapshotLimits) -> Result<NativeCapture,NativeFilesystemError> {
        if Self::platform()==NativePlatform::Unsupported {
            return Err(NativeFilesystemError::UnsupportedPlatform);
        }
        self.inner.capture_with_raw(limits).map_err(NativeFilesystemError::Capture)
    }
    /// A failed attempt is incomplete with no raw records; counters are diagnostics.
    pub fn last_capture(&self) -> Result<CaptureReceipt,VfsError> {self.inner.last_capture()}
}
impl ObservationProducer for NativeFilesystemProducer {
    fn observe(&self,limits:&SnapshotLimits)->Result<Observation,VfsError> {
        self.capture(limits).map(|capture|capture.observation).map_err(|error|match error {
            NativeFilesystemError::Capture(error)=>error,
            // Frozen v1 has no unsupported variant. Construction already refuses
            // explicitly; no weaker native or model provider is substituted.
            NativeFilesystemError::UnsupportedPlatform=>VfsError::OutsideRoot,
        })
    }
}


/// Read refusal is distinct from an unchanged observation. No frozen v1 change.
#[derive(Debug, Clone, PartialEq)]
pub enum RevalidationRefusal {
    Capture(NativeFilesystemError),
    Incomplete,
    SelectionMismatch,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectedChangeKind { Appeared, Missing, FileIdentity, RawBytes, LogicalBytes, PrefixIdentity }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedPathChange { pub path:String, pub kind:SelectedChangeKind }
#[derive(Debug, Clone, PartialEq)]
pub enum CaptureFreshness {
    Unchanged,
    Changed(Vec<SelectedPathChange>),
    Refused(RevalidationRefusal),
}
/// A sealed actual capture plus its original producer/root anchor, names and limits.
/// There is no constructor from caller-supplied NativeCapture and no mutable view.
/// This is not an editor revision, Save permission, continuous lease or OS snapshot.
pub struct SelectedCapture {
    origin:NativeFilesystemProducer,
    original:NativeCapture,
    limits:SnapshotLimits,
    // Own read-only file/root/prefix descriptors pin original objects against inode reuse.
    // Never exposed, never used as the fresh data source; Drop closes only these own FDs.
    _held:Vec<std::sync::Arc<std::fs::File>>,
}
/// The original endpoint is borrowed; a successful fresh sequential observation
/// is separate. Refusal has no fresh usable capture and can never be Unchanged.
#[derive(Debug)]
pub struct CaptureRevalidation<'a> {
    original:&'a NativeCapture,
    fresh:Option<NativeCapture>,
    freshness:CaptureFreshness,
}
impl CaptureRevalidation<'_> {
    pub fn original(&self)->&NativeCapture {self.original}
    pub fn fresh(&self)->Option<&NativeCapture> {self.fresh.as_ref()}
    pub fn freshness(&self)->&CaptureFreshness {&self.freshness}
}
fn selected_complete(capture:&NativeCapture,paths:&[String])->Result<(),RevalidationRefusal> {
    if capture.selected_paths!=paths {return Err(RevalidationRefusal::SelectionMismatch)}
    if !capture.observation.complete || !capture.receipt.complete || capture.receipt.failure.is_some()
        || !capture.observation.overlays.is_empty() || !capture.prefixes.iter().any(|p|p.path.is_empty())
        || capture.raw_files.len()!=capture.observation.disk.len()
        || capture.raw_files.len()!=capture.receipt.raw_files.len()
    {return Err(RevalidationRefusal::Incomplete)}
    for raw in &capture.raw_files {
        let Some(disk)=capture.observation.disk.iter().find(|d|d.path==raw.record.path) else {return Err(RevalidationRefusal::Incomplete)};
        if raw.record.identity!=disk.identity || raw.record.raw_size!=raw.raw_bytes.len() as u64
            || raw.record.logical_size!=disk.utf8.len() as u64 || !capture.receipt.raw_files.contains(&raw.record)
        {return Err(RevalidationRefusal::Incomplete)}
    }
    Ok(())
}
impl NativeFilesystemProducer {
    pub fn capture_selected(&self,limits:&SnapshotLimits)->Result<SelectedCapture,RevalidationRefusal> {
        if Self::platform()==NativePlatform::Unsupported {
            return Err(RevalidationRefusal::Capture(NativeFilesystemError::UnsupportedPlatform));
        }
        let held=self.inner.capture_with_held_identities(limits)
            .map_err(|error|RevalidationRefusal::Capture(NativeFilesystemError::Capture(error)))?;
        let original=held.capture;
        selected_complete(&original,self.selected_paths())?;
        if held.held.len()!=original.raw_files.len()+original.prefixes.len() {return Err(RevalidationRefusal::Incomplete)}
        Ok(SelectedCapture { origin:self.clone(),original,_held:held.held,limits:SnapshotLimits {
            max_files:limits.max_files,max_file_bytes:limits.max_file_bytes,max_total_bytes:limits.max_total_bytes } })
    }
}
impl SelectedCapture {
    pub fn original(&self)->&NativeCapture {&self.original}
    pub fn limits(&self)->SnapshotLimits {SnapshotLimits {
        max_files:self.limits.max_files,max_file_bytes:self.limits.max_file_bytes,max_total_bytes:self.limits.max_total_bytes }}
    pub fn selected_paths(&self)->&[String] {&self.original.selected_paths}
    pub fn revalidate(&self)->CaptureRevalidation<'_> {
        let refusal=|reason|CaptureRevalidation {original:&self.original,fresh:None,freshness:CaptureFreshness::Refused(reason)};
        let fresh=match self.origin.capture(&self.limits) {Ok(capture)=>capture,Err(error)=>return refusal(RevalidationRefusal::Capture(error))};
        if let Err(error)=selected_complete(&fresh,self.origin.selected_paths()) {return refusal(error)}
        use std::collections::{BTreeMap,BTreeSet};
        let before:BTreeMap<_,_>=self.original.raw_files.iter().map(|r|(r.record.path.as_str(),r)).collect();
        let after:BTreeMap<_,_>=fresh.raw_files.iter().map(|r|(r.record.path.as_str(),r)).collect();
        let old_logical:BTreeMap<_,_>=self.original.observation.disk.iter().map(|d|(d.path.as_str(),&d.utf8)).collect();
        let new_logical:BTreeMap<_,_>=fresh.observation.disk.iter().map(|d|(d.path.as_str(),&d.utf8)).collect();
        let mut changes=Vec::new();
        for path in &self.original.selected_paths {
            let mut record=|kind|changes.push(SelectedPathChange {path:path.clone(),kind});
            match (before.get(path.as_str()),after.get(path.as_str())) {
                (None,None)=>{},(None,Some(_))=>record(SelectedChangeKind::Appeared),
                (Some(_),None)=>record(SelectedChangeKind::Missing),
                (Some(a),Some(b))=>{
                    if a.record.identity!=b.record.identity {record(SelectedChangeKind::FileIdentity)}
                    if a.raw_bytes!=b.raw_bytes || a.record.raw_sha256!=b.record.raw_sha256
                        || a.record.raw_size!=b.record.raw_size || a.record.physical_bom!=b.record.physical_bom || a.record.crlf!=b.record.crlf
                    {record(SelectedChangeKind::RawBytes)}
                    if a.record.logical_sha256!=b.record.logical_sha256 || a.record.logical_size!=b.record.logical_size
                        || old_logical.get(path.as_str())!=new_logical.get(path.as_str())
                    {record(SelectedChangeKind::LogicalBytes)}
                }
            }
        }
        let old_prefix:BTreeMap<_,_>=self.original.prefixes.iter().map(|p|(p.path.as_str(),p)).collect();
        let new_prefix:BTreeMap<_,_>=fresh.prefixes.iter().map(|p|(p.path.as_str(),p)).collect();
        let prefixes:BTreeSet<_>=old_prefix.keys().chain(new_prefix.keys()).copied().collect();
        for path in prefixes {
            if old_prefix.get(path)!=new_prefix.get(path) {changes.push(SelectedPathChange {path:path.into(),kind:SelectedChangeKind::PrefixIdentity});}
        }
        let freshness=if changes.is_empty(){CaptureFreshness::Unchanged}else{CaptureFreshness::Changed(changes)};
        CaptureRevalidation {original:&self.original,fresh:Some(fresh),freshness}
    }
}
