//! First synchronous filesystem producer for controlled local project roots.
//! Raw fingerprints remain separate from canonical logical UTF-8. This is not
//! an OS watcher, handle-rooted hostile-race confinement, or a save authority.
//! A complete receipt means bounded enumeration and individually checked reads.
//! Reads are sequential per-file observations, not one atomic workspace state;
//! an earlier file may change after its read without changing the root identity.

use super::{DiskObservation, EntryAccess, Observation, ObservationProducer, OverlayObservation};
use latexide_contracts::{SnapshotLimits, common::MAX_FILE_BYTES, vfs::VfsError};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const MAX_ENTRIES: usize = 4096;
const MAX_DEPTH: usize = 64;
const MAX_RAW_BYTES: usize = 64 * 1024 * 1024;

/// Explicit disk-content selection. Default construction still reads every
/// regular file. Analysis selection matches the P00 extension projection using
/// ASCII extension comparison only; exact path bytes are never case-folded.
/// Every object is still traversed, counted and checked before payload reading.
/// HostOverlays remains independently authoritative and bounded, not filtered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSelection {
    AllRegularFiles,
    AnalysisSources,
}
impl FileSelection {
    pub fn includes(self, path: &str) -> bool {
        match self {
            Self::AllRegularFiles => true,
            Self::AnalysisSources => Path::new(path).extension().and_then(|ext| ext.to_str())
                .is_some_and(|ext| ["tex", "ltx", "sty", "cls", "bib"].iter()
                    .any(|selected| ext.eq_ignore_ascii_case(selected))),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TraversalLimits {
    pub max_entries: usize,
    pub max_depth: usize,
    pub max_raw_bytes: usize,
}
impl Default for TraversalLimits {
    fn default() -> Self {
        Self {
            max_entries: MAX_ENTRIES,
            max_depth: MAX_DEPTH,
            max_raw_bytes: MAX_RAW_BYTES,
        }
    }
}

/// Must return the authoritative host's bounded immutable dirty snapshot.
/// This producer neither synthesizes revisions nor mutates or saves overlays.
pub trait HostOverlays {
    fn snapshot(&self, limits: &SnapshotLimits) -> Result<Vec<OverlayObservation>, VfsError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawFileRecord {
    pub path: String,
    pub identity: String,
    pub raw_size: u64,
    pub raw_sha256: String,
    pub logical_size: u64,
    pub logical_sha256: String,
    pub physical_bom: bool,
    pub crlf: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureFailure {
    pub error: VfsError,
    pub operation: &'static str,
    pub path: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureReceipt {
    pub attempt: u64,
    /// All entries were observed within budget; this is not cross-file atomicity.
    /// Completeness is scoped to this explicit disk-content policy.
    pub selection: FileSelection,
    pub complete: bool,
    /// Includes selected and skipped regular files; max_files bounds both.
    pub regular_files_seen: usize,
    pub skipped_files: usize,
    pub entries_seen: usize,
    pub files_read: usize,
    pub raw_bytes_read: usize,
    /// Always empty on failure: incomplete raw records are not a snapshot.
    pub raw_files: Vec<RawFileRecord>,
    pub failure: Option<CaptureFailure>,
}
impl CaptureReceipt {
    fn empty(attempt: u64, selection: FileSelection) -> Self {
        Self {
            attempt,
            selection,
            complete: false,
            regular_files_seen: 0,
            skipped_files: 0,
            entries_seen: 0,
            files_read: 0,
            raw_bytes_read: 0,
            raw_files: vec![],
            failure: None,
        }
    }
}
/// Actual descriptor-read bytes; never reconstructed from logical text or metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeFileBytes {
    pub record: RawFileRecord,
    pub raw_bytes: Vec<u8>,
}
/// Native identity of the selected root/ancestor prefix. Empty path is the root.
/// Mode/uid are observed metadata, never editor or host authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativePrefixIdentity {
    pub path: String,
    pub identity: String,
    pub uid: u32,
    pub mode: u32,
}
/// Complete immutable native read, including the selected absence domain.
/// A failure returns no observation/raw payload; last_capture is diagnostic only.
#[derive(Debug, Clone)]
pub struct NativeCapture {
    pub observation: Observation,
    pub receipt: CaptureReceipt,
    pub selected_paths: Vec<String>,
    pub raw_files: Vec<NativeFileBytes>,
    pub prefixes: Vec<NativePrefixIdentity>,
}
struct NativeReadback {
    receipt: CaptureReceipt,
    selected_paths: Vec<String>,
    raw_files: Vec<NativeFileBytes>,
    prefixes: Vec<NativePrefixIdentity>,
    held: Vec<Arc<File>>,
}

pub(super) struct HeldNativeCapture {
    pub(super) capture: NativeCapture,
    pub(super) held: Vec<Arc<File>>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RootIdentity {
    device: u64,
    inode: u64,
    uid: u32,
}

#[derive(Clone)]
pub struct BoundedFilesystemProducer<H> {
    root: PathBuf,
    root_identity: RootIdentity,
    overlays: H,
    traversal: TraversalLimits,
    selection: FileSelection,
    known_paths: Option<Arc<[String]>>,
    last: Arc<Mutex<CaptureReceipt>>,
}
impl<H: HostOverlays> BoundedFilesystemProducer<H> {
    /// A canonical, non-symlink directory is supplied by the host. No live user
    /// project is discovered, and no authority token is inferred from this path.
    pub fn new(root: PathBuf, overlays: H, traversal: TraversalLimits) -> Result<Self, VfsError> {
        Self::new_with_selection(root, overlays, traversal, FileSelection::AllRegularFiles)
    }
    /// Opt-in only: skipped regular objects retain metadata/no-follow checks but
    /// consume no payload read/decode/byte budget. Traversal and object quotas
    /// include them. Unknown unreadable/special/symlink objects still refuse.
    pub fn new_with_selection(root: PathBuf, overlays: H, traversal: TraversalLimits,
        selection: FileSelection) -> Result<Self, VfsError>
    {
        let root_identity = platform::root_identity(&root)?;
        Ok(Self {
            root,
            root_identity,
            overlays,
            traversal: TraversalLimits {
                max_entries: traversal.max_entries.min(MAX_ENTRIES),
                max_depth: traversal.max_depth.min(MAX_DEPTH),
                max_raw_bytes: traversal.max_raw_bytes.min(MAX_RAW_BYTES),
            },
            selection,
            known_paths: None,
            last: Arc::new(Mutex::new(CaptureReceipt::empty(0, selection))),
        })
    }
    // A scoped host adapter retains the original root identity and receipt.
    // Rebinding overlays does not re-authorize a replaced project root.
    pub(super) fn with_overlays<Q: HostOverlays>(&self, overlays: Q) -> BoundedFilesystemProducer<Q> {
        BoundedFilesystemProducer {
            root: self.root.clone(), root_identity: self.root_identity,
            overlays, traversal: self.traversal, selection: self.selection, known_paths: self.known_paths.clone(), last: self.last.clone(),
        }
    }
    /// Internal known-source mode: at most128 immutable exact relative names.
    /// Default/full-walk constructors retain their previous behavior unchanged.
    pub(super) fn for_paths(root: PathBuf, overlays: H, traversal: TraversalLimits,
        mut paths: Vec<String>) -> Result<Self, VfsError>
    {
        if paths.is_empty() || paths.len() > 128 { return Err(VfsError::Quota); }
        for path in &paths {
            super::path(path)?;
            if !FileSelection::AnalysisSources.includes(path) { return Err(VfsError::OutsideRoot); }
        }
        paths.sort();
        if paths.windows(2).any(|pair| pair[0] == pair[1]) { return Err(VfsError::IdentityConflict); }
        let mut producer = Self::new_with_selection(root, overlays, traversal, FileSelection::AnalysisSources)?;
        producer.known_paths = Some(paths.into());
        Ok(producer)
    }
    pub(super) fn root(&self) -> &Path { &self.root }
    pub(super) fn selected_paths(&self) -> Option<&[String]> { self.known_paths.as_deref() }

    pub fn last_capture(&self) -> Result<CaptureReceipt, VfsError> {
        self.last
            .lock()
            .map(|last| last.clone())
            .map_err(|_| VfsError::IdentityConflict)
    }
}
impl<H: HostOverlays> BoundedFilesystemProducer<H> {
    pub(super) fn capture_with_raw(&self, limits: &SnapshotLimits) -> Result<NativeCapture, VfsError> {
        let (observation, native) = self.observe_inner(limits, true, false)?;
        let native = native.ok_or(VfsError::IdentityConflict)?;
        Ok(NativeCapture { observation, receipt: native.receipt,
            selected_paths: native.selected_paths, raw_files: native.raw_files, prefixes: native.prefixes })
    }
    pub(super) fn capture_with_held_identities(&self, limits:&SnapshotLimits) -> Result<HeldNativeCapture,VfsError> {
        let (observation,native)=self.observe_inner(limits,true,true)?;
        let native=native.ok_or(VfsError::IdentityConflict)?;
        Ok(HeldNativeCapture { capture:NativeCapture {observation,receipt:native.receipt,
            selected_paths:native.selected_paths,raw_files:native.raw_files,prefixes:native.prefixes},held:native.held })
    }
    fn observe_inner(&self, limits: &SnapshotLimits, native: bool, hold:bool)
        -> Result<(Observation, Option<NativeReadback>), VfsError>
    {
        let mut receipt = self.last.lock().map_err(|_| VfsError::IdentityConflict)?;
        let attempt = receipt.attempt.checked_add(1).ok_or(VfsError::Quota)?;
        *receipt = CaptureReceipt::empty(attempt, self.selection);
        let result = (|| {
            let overlays = self
                .overlays
                .snapshot(limits)
                .map_err(|error| failure(error, "host-overlays", None))?;
            if let Some(paths) = self.known_paths.as_deref() {
                if overlays.iter().any(|overlay| paths.binary_search(&overlay.path).is_err()) {
                    return Err(failure(VfsError::IdentityConflict, "unselected-host-overlay", None));
                }
            }
            if overlays.len() > limits.max_files.min(latexide_core::MAX_OPEN_DOCUMENTS) {
                return Err(failure(VfsError::Quota, "overlay-count", None));
            }
            let mut bytes = 0usize;
            for overlay in &overlays {
                super::path(&overlay.path)
                    .map_err(|error| failure(error, "overlay-path", Some(&overlay.path)))?;
                let size = super::content_size(&overlay.utf8, limits)
                    .map_err(|error| failure(error, "overlay-bytes", Some(&overlay.path)))?;
                bytes = bytes
                    .checked_add(size)
                    .ok_or_else(|| failure(VfsError::Quota, "overlay-total", None))?;
                if bytes > limits.max_total_bytes {
                    return Err(failure(VfsError::Quota, "overlay-total", None));
                }
            }
            let (disk, raw_files, native_files, native_prefixes, held) = platform::capture(
                &self.root,
                self.root_identity,
                limits,
                self.traversal,
                self.selection,
                self.known_paths.as_deref(),
                native,
                hold,
                &mut receipt,
            )?;
            receipt.raw_files = raw_files;
            receipt.complete = true;
            let observation = Observation { complete: true, disk, overlays };
            let native = if native { Some(NativeReadback {
                receipt: receipt.clone(),
                selected_paths: self.known_paths.as_deref().unwrap_or(&[]).to_vec(),
                raw_files: native_files,
                prefixes: native_prefixes,
                held,
            }) } else { None };
            Ok((observation, native))
        })();
        match result {
            Ok(observation) => Ok(observation),
            Err(error) => {
                receipt.complete = false;
                receipt.raw_files.clear();
                receipt.failure = Some(error.clone());
                Err(error.error)
            }
        }
    }
}

impl<H: HostOverlays> ObservationProducer for BoundedFilesystemProducer<H> {
    fn observe(&self, limits: &SnapshotLimits) -> Result<Observation, VfsError> {
        self.observe_inner(limits, false, false).map(|(observation, _)| observation)
    }
}

fn failure(error: VfsError, operation: &'static str, path: Option<&str>) -> CaptureFailure {
    CaptureFailure {
        error,
        operation,
        path: path.map(str::to_owned),
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs::{self, Metadata, OpenOptions},
        io::Read,
        os::unix::fs::{MetadataExt, OpenOptionsExt},
    };

    // Named installed SDK sys/fcntl.h: O_NONBLOCK, O_NOFOLLOW, O_NOFOLLOW_ANY.
    // Unsupported OS flag behavior fails capture; there is no weaker retry.
    const OPEN_FLAGS: i32 = 0x00000004 | 0x20000000;

    fn read_raw(reader: impl Read, raw: &mut Vec<u8>, cap: usize, remaining: usize) -> std::io::Result<usize> {
        // One probe byte detects growth without reading a whole per-file cap
        // when the aggregate budget is almost exhausted.
        reader.take(cap.min(remaining) as u64 + 1).read_to_end(raw)
    }

    #[test]
    fn raw_reader_stops_at_remaining_budget_plus_one_probe_byte() {
        use std::io::Cursor;
        for (available, cap, remaining, expected) in [
            (8192, MAX_FILE_BYTES, 4096, 4097), // file grew after metadata admission
            (4096, MAX_FILE_BYTES, 4096, 4096), // exact aggregate fit
            (8192, 2, 4096, 3),                 // per-file cap still applies
            (8192, MAX_FILE_BYTES, 0, 1),      // only the overflow probe remains
        ] {
            let mut reader = Cursor::new(vec![b'x'; available]);
            let mut raw = Vec::new();
            assert_eq!(read_raw(&mut reader, &mut raw, cap, remaining).unwrap(), expected);
            assert_eq!(raw.len(), expected);
            assert_eq!(reader.position(), expected as u64);
        }
    }


    #[derive(Debug, PartialEq, Eq)]
    struct Stamp {
        device: u64,
        inode: u64,
        uid: u32,
        mode: u32,
        links: u64,
        size: u64,
        mtime: i64,
        mtime_nsec: i64,
        ctime: i64,
        ctime_nsec: i64,
    }
    fn stamp(meta: &Metadata) -> Stamp {
        Stamp {
            device: meta.dev(),
            inode: meta.ino(),
            uid: meta.uid(),
            mode: meta.mode(),
            links: meta.nlink(),
            size: meta.len(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
        }
    }
    fn identity(meta: &Metadata) -> RootIdentity {
        RootIdentity {
            device: meta.dev(),
            inode: meta.ino(),
            uid: meta.uid(),
        }
    }
    pub(super) fn root_identity(root: &Path) -> Result<RootIdentity, VfsError> {
        if !root.is_absolute() {
            return Err(VfsError::OutsideRoot);
        }
        let meta = fs::symlink_metadata(root).map_err(|_| VfsError::IdentityConflict)?;
        if !meta.is_dir()
            || meta.file_type().is_symlink()
            || fs::canonicalize(root).map_err(|_| VfsError::OutsideRoot)? != root
        {
            return Err(VfsError::OutsideRoot);
        }
        Ok(identity(&meta))
    }
    pub(super) fn capture(
        root: &Path,
        anchor: RootIdentity,
        limits: &SnapshotLimits,
        traversal: TraversalLimits,
        selection: FileSelection,
        known_paths: Option<&[String]>,
        native: bool,
        hold: bool,
        receipt: &mut CaptureReceipt,
    ) -> Result<(Vec<DiskObservation>, Vec<RawFileRecord>, Vec<NativeFileBytes>, Vec<NativePrefixIdentity>, Vec<Arc<File>>), CaptureFailure> {
        if root_identity(root).map_err(|error| failure(error, "project-root", None))? != anchor {
            return Err(failure(
                VfsError::IdentityConflict,
                "project-root-changed",
                None,
            ));
        }
        let mut scan = Scan {
            root,
            anchor,
            limits,
            traversal,
            selection,
            native,
            hold,
            identities: BTreeSet::new(),
            receipt,
            disk: vec![],
            raw: vec![],
            native_files: vec![],
            native_prefixes: vec![],
            held: vec![],
        };
        match known_paths {
            Some(paths) => scan.known_paths(paths)?,
            None => scan.directory(root, "", 0)?,
        }
        if root_identity(root).map_err(|error| failure(error, "project-root", None))? != anchor {
            return Err(failure(
                VfsError::IdentityConflict,
                "project-root-changed",
                None,
            ));
        }
        scan.disk.sort_by(|a, b| a.path.cmp(&b.path));
        scan.raw.sort_by(|a, b| a.path.cmp(&b.path));
        scan.native_files.sort_by(|a, b| a.record.path.cmp(&b.record.path));
        scan.native_prefixes.sort_by(|a, b| a.path.cmp(&b.path));
        Ok((scan.disk, scan.raw, scan.native_files, scan.native_prefixes, scan.held))
    }
    struct Scan<'a> {
        root: &'a Path,
        anchor: RootIdentity,
        limits: &'a SnapshotLimits,
        traversal: TraversalLimits,
        selection: FileSelection,
        native: bool,
        hold: bool,
        identities: BTreeSet<(u64, u64)>,
        receipt: &'a mut CaptureReceipt,
        disk: Vec<DiskObservation>,
        raw: Vec<RawFileRecord>,
        native_files: Vec<NativeFileBytes>,
        native_prefixes: Vec<NativePrefixIdentity>,
        held: Vec<Arc<File>>,
    }
    impl Scan<'_> {
        // Validate/count all requested prefixes before any payload allocation.
        // No directory enumeration occurs in this branch. Absent known names
        // remain observations of absence, not a traversal/permission fallback.
        fn known_paths(&mut self, paths: &[String]) -> Result<(), CaptureFailure> {
            let mut prefixes = BTreeSet::new();
            for rel in paths {
                let parts: Vec<_> = rel.split('/').collect();
                if parts.len().saturating_sub(1) > self.traversal.max_depth {
                    return Err(failure(VfsError::Quota, "directory-depth", Some(rel)));
                }
                let mut prefix = String::new();
                for part in parts {
                    if !prefix.is_empty() { prefix.push('/'); }
                    prefix.push_str(part);
                    if prefixes.insert(prefix.clone()) {
                        self.receipt.entries_seen = self.receipt.entries_seen.checked_add(1)
                            .ok_or_else(|| failure(VfsError::Quota, "entry-count", None))?;
                        if self.receipt.entries_seen > self.traversal.max_entries {
                            return Err(failure(VfsError::Quota, "entry-count", Some(rel)));
                        }
                    }
                }
            }
            let mut parents = BTreeMap::new();
            let root = fs::symlink_metadata(self.root).map_err(|_|
                failure(VfsError::IdentityConflict, "directory-stat", None))?;
            parents.insert(self.root.to_path_buf(), root);
            for rel in paths { self.known_path(rel, &mut parents)?; }
            for (path, before) in parents {
                let after = fs::symlink_metadata(&path).map_err(|_|
                    failure(VfsError::IdentityConflict, "directory-readback", None))?;
                if !after.is_dir() || after.file_type().is_symlink() || stamp(&before) != stamp(&after) {
                    return Err(failure(VfsError::IdentityConflict, "directory-changed", None));
                }
                if self.hold {
                    let directory=OpenOptions::new().read(true).custom_flags(OPEN_FLAGS).open(&path)
                        .map_err(|_|failure(VfsError::IdentityConflict,"prefix-open",None))?;
                    let opened=directory.metadata().map_err(|_|failure(VfsError::IdentityConflict,"prefix-fstat",None))?;
                    let named=fs::symlink_metadata(&path).map_err(|_|failure(VfsError::IdentityConflict,"prefix-readback",None))?;
                    if !opened.is_dir() || stamp(&after)!=stamp(&opened) || stamp(&opened)!=stamp(&named) {
                        return Err(failure(VfsError::IdentityConflict,"prefix-replaced",None));
                    }
                    self.held.push(Arc::new(directory));
                }
                if self.native {
                    let rel=path.strip_prefix(self.root).map_err(|_|failure(VfsError::OutsideRoot,"prefix-path",None))?
                        .to_str().ok_or_else(||failure(VfsError::OutsideRoot,"prefix-utf8",None))?;
                    self.native_prefixes.push(NativePrefixIdentity { path:rel.into(),
                        identity:format!("unix:{}:{}",after.dev(),after.ino()),uid:after.uid(),mode:after.mode() });
                }
            }
            Ok(())
        }
        fn known_path(&mut self, rel: &str, parents: &mut BTreeMap<PathBuf, Metadata>)
            -> Result<(), CaptureFailure>
        {
            let parts: Vec<_> = rel.split('/').collect();
            let mut path = self.root.to_path_buf();
            for (index, part) in parts.iter().enumerate() {
                path.push(part);
                let before = match fs::symlink_metadata(&path) {
                    Ok(meta) => meta,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                    Err(_) => return Err(failure(VfsError::IdentityConflict, "entry-stat", Some(rel))),
                };
                if before.file_type().is_symlink() {
                    return Err(failure(VfsError::OutsideRoot, "symlink", Some(rel)));
                }
                if before.dev() != self.anchor.device {
                    return Err(failure(VfsError::OutsideRoot, "entry-device", Some(rel)));
                }
                let canonical = fs::canonicalize(&path).map_err(|_|
                    failure(VfsError::IdentityConflict, "entry-path", Some(rel)))?;
                if canonical != path || !canonical.starts_with(self.root) {
                    return Err(failure(VfsError::OutsideRoot, "entry-path", Some(rel)));
                }
                if index + 1 == parts.len() {
                    if !before.is_file() {
                        return Err(failure(VfsError::OutsideRoot, "entry-kind", Some(rel)));
                    }
                    self.file(&path, rel, &before)?;
                } else {
                    if !before.is_dir() {
                        return Err(failure(VfsError::OutsideRoot, "directory-kind", Some(rel)));
                    }
                    if let Some(original) = parents.get(&path) {
                        if stamp(original) != stamp(&before) {
                            return Err(failure(VfsError::IdentityConflict, "directory-changed", Some(rel)));
                        }
                    } else { parents.insert(path.clone(), before); }
                }
            }
            Ok(())
        }
        fn directory(
            &mut self,
            directory: &Path,
            relative: &str,
            depth: usize,
        ) -> Result<(), CaptureFailure> {
            let before = fs::symlink_metadata(directory).map_err(|_| {
                failure(VfsError::IdentityConflict, "directory-stat", Some(relative))
            })?;
            if !before.is_dir()
                || before.file_type().is_symlink()
                || before.dev() != self.anchor.device
            {
                return Err(failure(
                    VfsError::OutsideRoot,
                    "directory-kind",
                    Some(relative),
                ));
            }
            let canonical = fs::canonicalize(directory).map_err(|_| {
                failure(VfsError::IdentityConflict, "directory-path", Some(relative))
            })?;
            if canonical != directory || !canonical.starts_with(self.root) {
                return Err(failure(
                    VfsError::OutsideRoot,
                    "directory-path",
                    Some(relative),
                ));
            }
            let entries = fs::read_dir(directory).map_err(|_| {
                failure(VfsError::IdentityConflict, "directory-read", Some(relative))
            })?;
            let mut names = Vec::new();
            for item in entries {
                let item = item.map_err(|_| {
                    failure(
                        VfsError::IdentityConflict,
                        "directory-entry",
                        Some(relative),
                    )
                })?;
                self.receipt.entries_seen = self
                    .receipt
                    .entries_seen
                    .checked_add(1)
                    .ok_or_else(|| failure(VfsError::Quota, "entry-count", None))?;
                if self.receipt.entries_seen > self.traversal.max_entries {
                    return Err(failure(VfsError::Quota, "entry-count", Some(relative)));
                }
                let name = item
                    .file_name()
                    .into_string()
                    .map_err(|_| failure(VfsError::OutsideRoot, "filename-utf8", Some(relative)))?;
                let rel = if relative.is_empty() {
                    name
                } else {
                    format!("{relative}/{name}")
                };
                super::super::path(&rel)
                    .map_err(|error| failure(error, "relative-path", Some(&rel)))?;
                names.push((rel, item.path()));
            }
            names.sort_by(|a, b| a.0.cmp(&b.0));
            for (rel, path) in names {
                let meta = fs::symlink_metadata(&path)
                    .map_err(|_| failure(VfsError::IdentityConflict, "entry-stat", Some(&rel)))?;
                if meta.file_type().is_symlink() {
                    return Err(failure(VfsError::OutsideRoot, "symlink", Some(&rel)));
                }
                if meta.is_dir() {
                    if depth >= self.traversal.max_depth {
                        return Err(failure(VfsError::Quota, "directory-depth", Some(&rel)));
                    }
                    self.directory(&path, &rel, depth + 1)?;
                } else if meta.is_file() {
                    self.file(&path, &rel, &meta)?;
                } else {
                    return Err(failure(VfsError::OutsideRoot, "entry-kind", Some(&rel)));
                }
            }
            let after = fs::symlink_metadata(directory).map_err(|_| {
                failure(
                    VfsError::IdentityConflict,
                    "directory-readback",
                    Some(relative),
                )
            })?;
            if stamp(&before) != stamp(&after) {
                return Err(failure(
                    VfsError::IdentityConflict,
                    "directory-changed",
                    Some(relative),
                ));
            }
            Ok(())
        }
        fn file(
            &mut self,
            path: &Path,
            rel: &str,
            before: &Metadata,
        ) -> Result<(), CaptureFailure> {
            if self.receipt.regular_files_seen >= self.limits.max_files {
                return Err(failure(VfsError::Quota, "file-count", Some(rel)));
            }
            self.receipt.regular_files_seen = self.receipt.regular_files_seen.checked_add(1)
                .ok_or_else(|| failure(VfsError::Quota, "file-count", Some(rel)))?;
            let selected = self.selection.includes(rel);
            if before.dev() != self.anchor.device {
                return Err(failure(VfsError::OutsideRoot, "file-device", Some(rel)));
            }
            // Strict selected-native ingress refuses aliases, foreign-owner files,
            // and missing owner-read permission even for a privileged caller.
            // This is a read admission rule, never editor/Save authority.
            if self.native && (before.nlink() != 1 || before.uid() != self.anchor.uid) {
                return Err(failure(VfsError::IdentityConflict, "native-file-alias-owner", Some(rel)));
            }
            if self.native && before.mode() & 0o400 == 0 {
                return Err(failure(VfsError::IdentityConflict, "native-file-read-mode", Some(rel)));
            }
            let cap = self.limits.max_file_bytes.min(MAX_FILE_BYTES);
            if selected && before.len() > cap as u64 {
                return Err(failure(VfsError::Quota, "file-bytes", Some(rel)));
            }
            let total_cap = self
                .limits
                .max_total_bytes
                .min(self.traversal.max_raw_bytes);
            if selected && self
                .receipt
                .raw_bytes_read
                .checked_add(before.len() as usize)
                .is_none_or(|n| n > total_cap)
            {
                return Err(failure(VfsError::Quota, "total-bytes", Some(rel)));
            }
            let mut file = OpenOptions::new()
                .read(true)
                .custom_flags(OPEN_FLAGS)
                .open(path)
                .map_err(|_| failure(VfsError::IdentityConflict, "file-open", Some(rel)))?;
            let opened = file
                .metadata()
                .map_err(|_| failure(VfsError::IdentityConflict, "file-fstat", Some(rel)))?;
            if !opened.is_file() || stamp(before) != stamp(&opened) {
                return Err(failure(
                    VfsError::IdentityConflict,
                    "file-replaced",
                    Some(rel),
                ));
            }
            let canonical = fs::canonicalize(path)
                .map_err(|_| failure(VfsError::IdentityConflict, "file-path", Some(rel)))?;
            if canonical != path || !canonical.starts_with(self.root) {
                return Err(failure(VfsError::OutsideRoot, "file-path", Some(rel)));
            }
            // Selection never bypasses native identity checks, including an
            // alias hidden behind a skipped filename. Default capture retains
            // the original VFS-side duplicate-identity check unchanged.
            if self.selection == FileSelection::AnalysisSources
                && !self.identities.insert((opened.dev(), opened.ino()))
            {
                return Err(failure(VfsError::IdentityConflict, "file-identity-alias", Some(rel)));
            }
            if !selected {
                let after = file.metadata().map_err(|_| failure(
                    VfsError::IdentityConflict, "skipped-file-fstat", Some(rel)))?;
                let named = fs::symlink_metadata(path).map_err(|_| failure(
                    VfsError::IdentityConflict, "skipped-file-readback", Some(rel)))?;
                if stamp(before) != stamp(&after) || stamp(&after) != stamp(&named) {
                    return Err(failure(VfsError::IdentityConflict, "skipped-file-changed", Some(rel)));
                }
                self.receipt.skipped_files += 1;
                return Ok(());
            }
            // No payload allocation/read/decode occurs above this point.
            let mut raw = Vec::with_capacity(before.len() as usize);
            let read = read_raw(&mut file, &mut raw, cap, total_cap - self.receipt.raw_bytes_read);
            self.receipt.raw_bytes_read = self
                .receipt
                .raw_bytes_read
                .checked_add(raw.len())
                .ok_or_else(|| failure(VfsError::Quota, "total-bytes", Some(rel)))?;
            read.map_err(|_| failure(VfsError::IdentityConflict, "file-read", Some(rel)))?;
            if raw.len() > cap || self.receipt.raw_bytes_read > total_cap {
                return Err(failure(VfsError::Quota, "read-bytes", Some(rel)));
            }
            let after = file
                .metadata()
                .map_err(|_| failure(VfsError::IdentityConflict, "file-readback", Some(rel)))?;
            let named = fs::symlink_metadata(path).map_err(|_| {
                failure(VfsError::IdentityConflict, "file-name-readback", Some(rel))
            })?;
            if stamp(before) != stamp(&after)
                || stamp(&after) != stamp(&named)
                || raw.len() as u64 != after.len()
            {
                return Err(failure(
                    VfsError::IdentityConflict,
                    "file-changed",
                    Some(rel),
                ));
            }
            self.receipt.files_read += 1;
            let bom = raw.starts_with(&[0xef, 0xbb, 0xbf]);
            let text = std::str::from_utf8(if bom { &raw[3..] } else { &raw })
                .map_err(|_| failure(VfsError::IdentityConflict, "logical-utf8", Some(rel)))?;
            let crlf = text.contains("\r\n");
            let logical = text.replace("\r\n", "\n");
            if logical.contains(['\r', '\0']) || (crlf && text.replace("\r\n", "").contains('\n')) {
                return Err(failure(
                    VfsError::IdentityConflict,
                    "logical-text",
                    Some(rel),
                ));
            }
            let identity = format!("unix:{}:{}", after.dev(), after.ino());
            let record = RawFileRecord {
                path: rel.into(),
                identity: identity.clone(),
                raw_size: raw.len() as u64,
                raw_sha256: super::super::digest::sha256(&raw),
                logical_size: logical.len() as u64,
                logical_sha256: super::super::digest::sha256(logical.as_bytes()),
                physical_bom: bom,
                crlf,
            };
            if self.native {
                self.native_files.push(NativeFileBytes { record: record.clone(), raw_bytes: raw });
            }
            self.raw.push(record);
            if self.hold { self.held.push(Arc::new(file)); }
            self.disk.push(DiskObservation {
                path: rel.into(),
                identity,
                utf8: logical.into_bytes(),
                mtime_ns: 0,
                access: EntryAccess::RegularWithinRoot,
            });
            Ok(())
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::*;
    pub(super) fn root_identity(_: &Path) -> Result<RootIdentity, VfsError> {
        Err(VfsError::OutsideRoot)
    }
    pub(super) fn capture(
        _: &Path,
        _: RootIdentity,
        _: &SnapshotLimits,
        _: TraversalLimits,
        _: FileSelection,
        _: Option<&[String]>,
        _: bool,
        _: bool,
        _: &mut CaptureReceipt,
    ) -> Result<(Vec<DiskObservation>, Vec<RawFileRecord>, Vec<NativeFileBytes>, Vec<NativePrefixIdentity>, Vec<Arc<File>>), CaptureFailure> {
        Err(failure(VfsError::OutsideRoot, "unsupported-platform", None))
    }
}
