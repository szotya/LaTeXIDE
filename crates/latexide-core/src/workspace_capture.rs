//! Host-owned immutable capture of retained documents only.
//!
//! The identity is a project/process/instance/epoch correlation label. Neither
//! the label nor a SHA256 digest grants authentication, edit or Save authority.
//! Revalidate while holding the same Workspace owner/borrow as the consumer.
//! Unopened disk files and physical compiler-input capture are outside this API.
use super::Workspace;
use crate::{CoreError, MAX_FILE_BYTES, MAX_OPEN_DOCUMENTS, Result};
use crate::contracts::{ContractError, SnapshotFile, SnapshotLimits, WorkspaceSnapshot};
use crate::recovery::durable::raw_digest;
use std::{
    collections::{BTreeMap, hash_map::RandomState},
    hash::BuildHasher,
    path::{Path, PathBuf},
    sync::{OnceLock, atomic::{AtomicU64, Ordering}},
};

static INSTANCE_GENERATION: AtomicU64 = AtomicU64::new(1);
static PROCESS_GENERATION: OnceLock<String> = OnceLock::new();
const MAX_CAPTURE_BYTES: usize = MAX_OPEN_DOCUMENTS * MAX_FILE_BYTES;

/// Owner-revalidated Save metadata, not a Save result, lease or close permission.
/// Historical conflict metadata and an actual complete-Save ACK stay distinct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedSaveBaselines {
    qualified_vfs_baseline: Option<crate::services::vfs::DiskBaseline>,
    successful_save_ack: Option<crate::services::vfs::DiskBaseline>,
}
impl CapturedSaveBaselines {
    /// Last successful owner Open or natively confirmed complete Save.
    /// Failed finalization may change saved fields without advancing this value.
    pub fn qualified_vfs_baseline(&self) -> Option<&crate::services::vfs::DiskBaseline> {
        self.qualified_vfs_baseline.as_ref()
    }
    /// Complete explicit Save Ok plus native confirmation, still matching the
    /// retained saved fields. A clean Open, poll or failed Save cannot mint it.
    pub fn successful_save_ack(&self) -> Option<&crate::services::vfs::DiskBaseline> {
        self.successful_save_ack.as_ref()
    }
}

pub(super) struct CaptureState {
    project: String,
    process: &'static str,
    instance: u64,
    epoch: u64,
    successful_saves: BTreeMap<String, SuccessfulSave>,
    vfs_baselines: BTreeMap<String, QualifiedBaseline>,
}
impl CaptureState {
    pub(super) fn new(root: &Path) -> Result<Self> {
        let instance = INSTANCE_GENERATION.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
            |value| value.checked_add(1)).map_err(|_| CoreError::new(
                "snapshot_generation_exhausted", "Workspace instance generation exhausted"))?;
        // Std's process-local randomized hash state separates process lifetimes;
        // the checked counter prevents instance reuse within this process.
        // This is deliberately not an authentication token or a CSPRNG API.
        let process = PROCESS_GENERATION.get_or_init(|| {
            let state = RandomState::new();
            format!("{:016x}{:016x}",
                state.hash_one(("latexide-workspace-process-v1",std::process::id(),0u8)),
                state.hash_one(("latexide-workspace-process-v1",std::process::id(),1u8)))
        });
        Ok(Self {
            project: raw_digest(root.as_os_str().as_encoded_bytes()),
            process,
            instance,
            epoch: 0,
            successful_saves: BTreeMap::new(),
            vfs_baselines: BTreeMap::new(),
        })
    }
    fn owner_id(&self) -> String {
        format!("ws-{}-{}-{:016x}", self.project, self.process, self.instance)
    }
    fn id(&self) -> String {
        format!("ws-{}-{}-{:016x}-{:016x}",self.project,self.process,self.instance,self.epoch)
    }
}

fn host_limits(limits: &SnapshotLimits) -> SnapshotLimits {
    SnapshotLimits {
        max_files: limits.max_files.min(MAX_OPEN_DOCUMENTS),
        max_file_bytes: limits.max_file_bytes.min(MAX_FILE_BYTES),
        max_total_bytes: limits.max_total_bytes.min(MAX_CAPTURE_BYTES),
    }
}
fn default_limits() -> SnapshotLimits {
    SnapshotLimits { max_files:MAX_OPEN_DOCUMENTS, max_file_bytes:MAX_FILE_BYTES,
        max_total_bytes:MAX_CAPTURE_BYTES }
}
fn quota() -> CoreError {
    CoreError::new("snapshot_quota", "Opened-document snapshot exceeds the host capture budget")
}

impl Workspace {
    // Internal host label only; analysis keeps an independent observation epoch.
    pub(super) fn analysis_host_identity(&self) -> String { self.capture.id() }

    /// Capture exact logical UTF8 from the actual retained documents.
    ///
    /// IDs, revisions, dirty flags and the generation/epoch are host observations;
    /// no caller supplies an identity or epoch. There is no disk read or Save.
    /// Physical BOM/CRLF remains in Document and is never serialized into utf8.
    pub fn transaction_snapshot(&self) -> Result<WorkspaceSnapshot> {
        self.transaction_snapshot_with_limits(&default_limits())
    }

    /// A consumer may lower capture budgets, never raise the host's existing
    /// per-file/open-document ceilings. Check sizes before cloning text bytes.
    pub fn transaction_snapshot_with_limits(&self, limits: &SnapshotLimits) -> Result<WorkspaceSnapshot> {
        let limits=host_limits(limits);
        if self.documents.len()>limits.max_files { return Err(quota()); }
        let mut total=0usize;
        for document in self.documents.values() {
            if document.text.len()>limits.max_file_bytes { return Err(quota()); }
            total=total.checked_add(document.text.len()).ok_or_else(quota)?;
            if total>limits.max_total_bytes { return Err(quota()); }
        }
        let files=self.documents.values().map(|document| SnapshotFile {
            path:document.id.clone(), revision:Some(document.revision),
            content_sha256:raw_digest(document.text.as_bytes()),
            utf8:document.text.as_bytes().to_vec(), dirty:document.text!=document.saved_text,
        }).collect();
        let snapshot=WorkspaceSnapshot { id:self.capture.id(),epoch:self.capture.epoch,files };
        snapshot.validate(&limits).map_err(|error| {
            if error==ContractError::Quota { quota() }
            else { CoreError::new("snapshot_invalid","Opened document cannot satisfy the v1 snapshot contract") }
        })?;
        Ok(snapshot)
    }

    /// Reject stale generations/epochs and compare every retained logical byte,
    /// path, revision, dirty flag and digest against a fresh owner capture.
    /// Equality is a data match, never authentication of an external caller.
    pub fn revalidate_transaction_snapshot(&self, expected: &WorkspaceSnapshot) -> Result<()> {
        if expected.epoch!=self.capture.epoch || expected.id!=self.capture.id()
            || self.transaction_snapshot()?!=*expected
        {
            return Err(CoreError::new("stale_snapshot","Workspace capture no longer matches this host"));
        }
        Ok(())
    }
    pub fn transaction_snapshot_matches(&self, expected: &WorkspaceSnapshot) -> bool {
        self.revalidate_transaction_snapshot(expected).is_ok()
    }

    // Revision binds all text mutations in the existing private Document API.
    // Dirty also observes Save, which changes no document revision. Keep only
    // small metadata here: never clone retained text or the undo history.
    fn capture_stamp(&self) -> Vec<(String,u64,bool)> {
        self.documents.values().map(|d|(d.id.clone(),d.revision,d.text!=d.saved_text)).collect()
    }
    pub(super) fn observe_capture_change<T>(&mut self, action: impl FnOnce(&mut Self)->Result<T>) -> Result<T> {
        let next=self.capture.epoch.checked_add(1).ok_or_else(|| CoreError::new(
            "snapshot_epoch_exhausted","Workspace capture epoch exhausted"))?;
        let before=self.capture_stamp();
        let result=action(self);
        if self.capture_stamp()!=before { self.capture.epoch=next; }
        // Only a fully successful first retention/Open establishes a baseline.
        // A later failed finalization may already have changed saved fields.
        let documents = &self.documents;
        self.capture.vfs_baselines.retain(|id, _| documents.contains_key(id));
        if result.is_ok() {
            let owner = self.capture.owner_id();
            for document in self.documents.values() {
                if before.iter().any(|(id, _, _)| id == &document.id)
                    || document.text != document.saved_text { continue; }
                let Some((device, inode)) = document.disk_identity else { continue; };
                self.capture.vfs_baselines.insert(document.id.clone(), QualifiedBaseline {
                    owner: owner.clone(), path: document.path.clone(), revision: document.revision,
                    baseline: crate::services::vfs::DiskBaseline {
                        identity: format!("unix:{device}:{inode}"),
                        content_sha256: raw_digest(document.saved_text.as_bytes()),
                    },
                });
            }
        }
        // Preserve existing durable rollback/uncertain-commit and completed-save
        // error behavior. Any retained visible change must invalidate old data,
        // even if an existing recovery-finalization error is returned.
        result
    }
}

// Metadata from an actual successful explicit Save, never from a VFS poll.
// The saved payload is represented by hashes, not a second document/history.
pub(super) struct PendingSave {
    document_id: String,
    path: PathBuf,
    owner: String,
    epoch: u64,
    revision: u64,
    logical_sha256: String,
    physical_sha256: String,
    physical_len: usize,
}
struct SuccessfulSave {
    target: PendingSave,
    acknowledged_epoch: u64,
    identity: (u64, u64),
}

// One metadata record per retained document, bounded by the host document cap.
// No payload/history copy, persistence schema or new Save authority.
struct QualifiedBaseline {
    owner: String,
    path: PathBuf,
    revision: u64,
    baseline: crate::services::vfs::DiskBaseline,
}

// VFS's native filesystem producer is currently macOS-only. Unsupported
// platforms keep their original Save result but cannot mint a native VFS ACK.
#[cfg(target_os = "macos")]
fn confirm_disk(path: &Path, expected: (u64, u64), length: usize, digest: &str) -> Option<(u64, u64)> {
    use std::{fs, io::Read, os::unix::fs::{MetadataExt, OpenOptionsExt}};
    let stamp = |meta: &fs::Metadata| (
        meta.dev(), meta.ino(), meta.len(), meta.mode(), meta.uid(), meta.gid(),
        meta.nlink(), meta.mtime(), meta.mtime_nsec(), meta.ctime(), meta.ctime_nsec(),
    );
    let before = fs::symlink_metadata(path).ok()?;
    if !before.is_file() || before.file_type().is_symlink()
        || (before.dev(), before.ino()) != expected || before.len() != length as u64
    {
        return None;
    }
    // Same installed Darwin flags as the existing bounded VFS reader:
    // O_NONBLOCK | O_NOFOLLOW_ANY. No weaker retry on unsupported behavior.
    let mut file = fs::OpenOptions::new().read(true)
        .custom_flags(0x00000004 | 0x20000000).open(path).ok()?;
    if stamp(&file.metadata().ok()?) != stamp(&before) { return None; }
    let mut bytes = Vec::with_capacity(length);
    (&mut file).take(length as u64 + 1).read_to_end(&mut bytes).ok()?;
    if stamp(&file.metadata().ok()?) != stamp(&before)
        || stamp(&fs::symlink_metadata(path).ok()?) != stamp(&before)
        || bytes.len() != length || raw_digest(&bytes) != digest
    {
        return None;
    }
    Some(expected)
}
#[cfg(not(target_os = "macos"))]
fn confirm_disk(_: &Path, _: (u64, u64), _: usize, _: &str) -> Option<(u64, u64)> { None }

impl Workspace {
    // Stable for this owner, unlike a capture ID which includes its epoch.
    /// Opaque observation identity, not an edit capability or wire authority.
    pub fn capture_owner_identity(&self) -> String { self.capture.owner_id() }

    // Preparation does not validate/mutate Save or change its original error
    // ordering. Only the complete existing Save Ok path may confirm this target.
    pub(super) fn prepare_save_ack(&self, id: &str, revision: u64) -> Option<PendingSave> {
        let document = self.documents.get(id)?;
        if document.revision != revision || document.text.len() > MAX_FILE_BYTES { return None; }
        let physical = document.bytes_for(&document.text);
        Some(PendingSave {
            document_id: document.id.clone(), path: document.path.clone(),
            owner: self.capture.owner_id(), epoch: self.capture.epoch, revision,
            logical_sha256: raw_digest(document.text.as_bytes()),
            physical_sha256: raw_digest(&physical), physical_len: physical.len(),
        })
    }

    pub(super) fn confirm_save_ack(&mut self, target: PendingSave, saved: &crate::DocumentSnapshot) {
        // A successful later Save supersedes its former event even if its new
        // physical confirmation cannot be established. Preserve the Save reply.
        self.capture.successful_saves.remove(&target.document_id);
        let Some(document) = self.documents.get(&target.document_id) else { return; };
        if target.owner != self.capture.owner_id()
            || self.capture.epoch < target.epoch
            || self.capture.epoch > target.epoch.saturating_add(1)
            || saved.id != target.document_id || saved.revision != target.revision || saved.dirty
            || document.id != target.document_id || document.path != target.path
            || document.revision != target.revision || document.text != document.saved_text
            || raw_digest(document.saved_text.as_bytes()) != target.logical_sha256
        {
            return;
        }
        let physical = document.bytes_for(&document.saved_text);
        if physical.len() != target.physical_len || raw_digest(&physical) != target.physical_sha256 { return; }
        let Some(expected) = document.disk_identity else { return; };
        let Some(identity) = confirm_disk(&target.path, expected, target.physical_len, &target.physical_sha256) else { return; };
        self.capture.successful_saves.retain(|id, _| self.documents.contains_key(id));
        if self.capture.successful_saves.len() < MAX_OPEN_DOCUMENTS {
            // The complete Save Ok and native confirmation have succeeded.
            // Err/uncertain Save never reaches this baseline insertion.
            self.capture.vfs_baselines.insert(target.document_id.clone(), QualifiedBaseline {
                owner: target.owner.clone(), path: target.path.clone(), revision: target.revision,
                baseline: crate::services::vfs::DiskBaseline {
                    identity: format!("unix:{}:{}", identity.0, identity.1),
                    content_sha256: target.logical_sha256.clone(),
                },
            });
            self.capture.successful_saves.insert(target.document_id.clone(), SuccessfulSave {
                target, acknowledged_epoch: self.capture.epoch, identity,
            });
        }
    }

    /// One policy entry for VFS consumers and the close/admission retention oracle.
    /// Validate the entire current capture under this same Workspace borrow.
    /// No disk read, Save, history change or acknowledgement is performed here.
    /// Returned values are metadata; close/admission must keep their own guards.
    pub fn save_baselines_for_capture(&self, expected: &WorkspaceSnapshot,
        document_id: &str) -> Result<CapturedSaveBaselines>
    {
        self.revalidate_transaction_snapshot(expected)?;
        Ok(self.current_save_baselines(document_id))
    }

    pub(crate) fn save_baselines_batch_for_capture(&self, expected: &WorkspaceSnapshot,
        document_ids: &[&str]) -> Result<BTreeMap<String,CapturedSaveBaselines>>
    {
        self.revalidate_transaction_snapshot(expected)?;
        Ok(document_ids.iter().map(|id|((*id).to_owned(),self.current_save_baselines(id))).collect())
    }

    fn current_save_baselines(&self, document_id: &str) -> CapturedSaveBaselines {
        let Some(document) = self.documents.get(document_id) else {
            return CapturedSaveBaselines {
                qualified_vfs_baseline: None, successful_save_ack: None,
            };
        };
        let owner = self.capture.owner_id();
        // Deliberately do not compare this historical record to mutable
        // saved_text/disk_identity: late finalization Err may already change both.
        let qualified_vfs_baseline = self.capture.vfs_baselines.get(document_id)
            .filter(|record| record.owner == owner && record.path == document.path
                && document.id == document_id && document.revision >= record.revision)
            .map(|record| record.baseline.clone());
        // A successful Save event has a stricter current saved-field binding.
        // Its presence never follows from the historical baseline above.
        let successful_save_ack = self.capture.successful_saves.get(document_id)
            .and_then(|event| {
                let target = &event.target;
                if target.owner != owner || target.epoch > event.acknowledged_epoch
                    || event.acknowledged_epoch > self.capture.epoch
                    || document.id != target.document_id || document.path != target.path
                    || document.revision < target.revision
                    || document.disk_identity != Some(event.identity)
                    || raw_digest(document.saved_text.as_bytes()) != target.logical_sha256
                {
                    return None;
                }
                let physical = document.bytes_for(&document.saved_text);
                if physical.len() != target.physical_len
                    || raw_digest(&physical) != target.physical_sha256 { return None; }
                Some(crate::services::vfs::DiskBaseline {
                    identity: format!("unix:{}:{}", event.identity.0, event.identity.1),
                    content_sha256: target.logical_sha256.clone(),
                })
            });
        CapturedSaveBaselines { qualified_vfs_baseline, successful_save_ack }
    }

    // Explicit Open/reopen and recovery adoption establish only a verified
    // saved disk baseline. They never create a successful explicit-Save event.
    pub(super) fn qualify_open_baseline(&mut self, id: &str) {
        let Some(document)=self.documents.get(id) else { return; };
        let Some(identity)=document.disk_identity else { return; };
        let physical=document.bytes_for(&document.saved_text);
        if confirm_disk(&document.path,identity,physical.len(),&raw_digest(&physical)).is_none() { return; }
        let owner=self.capture.owner_id();
        self.capture.vfs_baselines.insert(id.to_owned(),QualifiedBaseline {
            owner,path:document.path.clone(),revision:document.revision,
            baseline:crate::services::vfs::DiskBaseline {
                identity:format!("unix:{}:{}",identity.0,identity.1),
                content_sha256:raw_digest(document.saved_text.as_bytes()),
            },
        });
    }

    // Compatibility projections share the canonical policy; neither mints ACKs.
    pub(crate) fn qualified_vfs_baseline_for_capture(&self, expected: &WorkspaceSnapshot,
        document_id: &str) -> Result<Option<crate::services::vfs::DiskBaseline>>
    {
        Ok(self.save_baselines_for_capture(expected, document_id)?.qualified_vfs_baseline)
    }

    /// Compatibility with the pinned RecoveryACK public signature and semantics.
    pub fn successful_save_baseline_for_capture(&self, expected: &WorkspaceSnapshot,
        document_id: &str) -> Result<Option<crate::services::vfs::DiskBaseline>>
    {
        Ok(self.save_baselines_for_capture(expected, document_id)?.successful_save_ack)
    }
}

impl Workspace {
    /// Trusted internal projection from a genuine selected-path native capture.
    /// Retained bytes/revision/owner/epoch and canonical disk baseline remain
    /// Workspace-owned; absent editor revisions are never minted from stat.
    /// The caller retains the real Runtime lease for this synchronous projection.
    pub fn compiler_inputs_from_native(&self,
        native: &crate::services::vfs::native_filesystem::NativeCapture, main: &str)
        -> std::result::Result<crate::services::security::generation::HostSnapshot,
            crate::services::security::generation::GenerationError>
    {
        use crate::services::security::generation::{GenerationError as E, HostInput, HostSnapshot, Digest};
        let selected = &native.selected_paths;
        if selected.is_empty() || selected.len() > MAX_OPEN_DOCUMENTS { return Err(E::Quota); }
        if !native.receipt.complete || !native.observation.complete || native.receipt.failure.is_some()
            || !native.observation.overlays.is_empty() || native.raw_files.len() != selected.len()
            || native.observation.disk.len() != selected.len() || !selected.iter().any(|p|p==main)
        { return Err(E::SourceChanged); }
        let retained = self.transaction_snapshot().map_err(|_|E::InvalidInput)?;
        let mut inputs = Vec::new();
        for name in selected {
            let raw = native.raw_files.iter().find(|f|&f.record.path==name).ok_or(E::SourceChanged)?;
            let disk = native.observation.disk.iter().find(|f|&f.path==name).ok_or(E::SourceChanged)?;
            if raw_digest(&raw.raw_bytes) != raw.record.raw_sha256
                || raw.raw_bytes.len() as u64 != raw.record.raw_size
                || raw_digest(&disk.utf8) != raw.record.logical_sha256
                || disk.identity != raw.record.identity
                || disk.access != crate::services::vfs::EntryAccess::RegularWithinRoot
            { return Err(E::SourceChanged); }
            let input = if let Some(document) = self.documents.get(name) {
                let baseline = self.save_baselines_for_capture(&retained,name).map_err(|_|E::StaleHost)?;
                let baseline = baseline.qualified_vfs_baseline().ok_or(E::SourceChanged)?;
                if baseline.identity != raw.record.identity || baseline.content_sha256 != raw.record.logical_sha256 {
                    return Err(E::SourceChanged);
                }
                // Compiler bytes preserve the real editor encoding only for an
                // actual dirty overlay. A clean/unopened file uses real raw IO.
                if document.text != document.saved_text {
                    HostInput::buffer(name,document.revision,document.bytes_for(&document.text),Digest::of(&raw.raw_bytes)?)?
                } else { HostInput::disk(name,document.revision,raw.raw_bytes.clone())? }
            } else { HostInput::unopened_disk(name,raw.raw_bytes.clone())? };
            inputs.push(input);
        }
        let label = raw_digest(self.capture.owner_id().as_bytes());
        let mut owner = [0u8;16];
        for (i,byte) in owner.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&label[i*2..i*2+2],16).map_err(|_|E::InvalidInput)?;
        }
        let generation = self.capture.epoch.checked_add(1).ok_or(E::Quota)?;
        HostSnapshot::new(owner,generation,self.root.clone(),main.into(),inputs)
    }
}
