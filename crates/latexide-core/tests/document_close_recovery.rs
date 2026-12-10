//! BUG274 recovery-compatibility controls for the released-document revision floor.
//!
//! These are normal-library integration tests. They exercise the public Workspace
//! API and construct only own, checksum-correct private recovery fixtures.
#![cfg(target_os = "macos")]

use latexide_core::{
    Position, TextEdit, Workspace,
    contracts::recovery::Checkpoint,
    recovery::durable::{JournalStore, StoreScope, raw_digest},
};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, OpenOptions},
    io::Write,
    ops::Range,
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

const TASK_ID: &str = "BUG274-DIRECT-EDIT-GUARD-20261204-73b2d8a4";
const STATE_MAGIC: &[u8; 8] = b"LXSTATE1";
const LEGACY_SELECTOR_MAGIC: &[u8; 8] = b"LXPTR001";
const FLOOR_TAG: &[u8] = b"document-revision-floor-v1";

struct Fixture {
    parent: PathBuf,
    base: PathBuf,
    project: PathBuf,
    storage: PathBuf,
    marker: Vec<u8>,
}

impl Fixture {
    fn new(case: &str, initial: &[u8]) -> Self {
        assert!(
            case.bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'),
            "case name must remain a fixed portable component"
        );
        let nonce = env::var("BUG274_COMPAT_NONCE").expect("BUG274_COMPAT_NONCE is required");
        assert!(
            nonce.len() == 64
                && nonce
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "nonce must be 64 lowercase hex characters"
        );
        let parent = PathBuf::from(
            env::var_os("BUG274_COMPAT_ROOT").expect("BUG274_COMPAT_ROOT is required"),
        )
        .canonicalize()
        .expect("fixture parent must already exist");
        let parent_metadata = fs::symlink_metadata(&parent).expect("fixture parent metadata");
        assert!(parent_metadata.file_type().is_dir());
        assert_eq!(parent_metadata.mode() & 0o777, 0o700);

        let base = parent.join(format!("{case}-{nonce}"));
        fs::create_dir(&base).expect("exclusive case root");
        fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
        let base_metadata = fs::symlink_metadata(&base).unwrap();
        assert!(base_metadata.file_type().is_dir());
        assert_eq!(base_metadata.uid(), parent_metadata.uid());
        assert_eq!(base_metadata.mode() & 0o777, 0o700);

        let marker = format!("{TASK_ID}\n{nonce}\n{case}\n").into_bytes();
        create_private_file(&base.join("owner.marker"), &marker);
        let project = base.join("project");
        fs::create_dir(&project).unwrap();
        fs::set_permissions(&project, fs::Permissions::from_mode(0o700)).unwrap();
        create_private_file(&project.join("main.tex"), initial);
        let storage = base.join("recovery");
        println!(
            "BUG274_COMPAT_START\ttask={TASK_ID}\tcase={case}\tnonce={nonce}\tpid={}",
            std::process::id()
        );
        Self {
            parent,
            base,
            project,
            storage,
            marker,
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let marker_matches =
            fs::read(self.base.join("owner.marker")).is_ok_and(|bytes| bytes == self.marker);
        let exact_parent = self.base.parent() == Some(self.parent.as_path());
        if marker_matches && exact_parent {
            match fs::remove_dir_all(&self.base) {
                Ok(()) => println!(
                    "BUG274_COMPAT_CLEANUP\ttask={TASK_ID}\tpath={}\tstatus=PASS",
                    self.base.display()
                ),
                Err(error) => eprintln!(
                    "BUG274_COMPAT_CLEANUP\ttask={TASK_ID}\tpath={}\tstatus=FAIL\terror={error}",
                    self.base.display()
                ),
            }
        } else {
            eprintln!(
                "BUG274_COMPAT_CLEANUP\ttask={TASK_ID}\tpath={}\tstatus=REFUSED",
                self.base.display()
            );
        }
    }
}

fn create_private_file(path: &Path, bytes: &[u8]) {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .unwrap();
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
}

fn overwrite_private_file(path: &Path, bytes: &[u8]) {
    let metadata = fs::symlink_metadata(path).unwrap();
    assert!(metadata.file_type().is_file());
    assert_eq!(metadata.mode() & 0o777, 0o600);
    assert_eq!(metadata.nlink(), 1);
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(path)
        .unwrap();
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
}

fn replace_disk_file(project: &Path, bytes: &[u8]) {
    let path = project.join("main.tex");
    let before = fs::metadata(&path).unwrap();
    fs::rename(&path, project.join("retired-main.tex")).unwrap();
    create_private_file(&path, bytes);
    let after = fs::metadata(path).unwrap();
    assert_ne!((before.dev(), before.ino()), (after.dev(), after.ino()));
}

fn insert_at_start() -> Vec<TextEdit> {
    vec![TextEdit {
        start: Position {
            line: 0,
            character: 0,
        },
        end: Position {
            line: 0,
            character: 0,
        },
        text: "stale-".into(),
    }]
}

fn replace_all(workspace: &mut Workspace, replacement: &str) -> u64 {
    let before = workspace.snapshot("main.tex").unwrap();
    assert!(!before.text.contains('\n'));
    workspace
        .apply_edits(
            "main.tex",
            before.revision,
            vec![TextEdit {
                start: Position {
                    line: 0,
                    character: 0,
                },
                end: Position {
                    line: 0,
                    character: before.text.encode_utf16().count() as u32,
                },
                text: replacement.into(),
            }],
            "agent",
        )
        .unwrap()
        .revision
}

fn seal(magic: &[u8; 8], body: &[u8]) -> Vec<u8> {
    let mut bytes = magic.to_vec();
    bytes.extend(1u64.to_le_bytes());
    bytes.extend(u64::try_from(body.len()).unwrap().to_le_bytes());
    bytes.extend(body);
    bytes.extend(raw_digest(&bytes).as_bytes());
    bytes
}

fn unseal<'a>(bytes: &'a [u8], magic: &[u8; 8]) -> &'a [u8] {
    assert!(bytes.len() >= 88);
    assert_eq!(&bytes[..8], magic);
    assert_eq!(u64::from_le_bytes(bytes[8..16].try_into().unwrap()), 1);
    let length = usize::try_from(u64::from_le_bytes(bytes[16..24].try_into().unwrap())).unwrap();
    assert_eq!(length.checked_add(88), Some(bytes.len()));
    assert_eq!(
        raw_digest(&bytes[..bytes.len() - 64]).as_bytes(),
        &bytes[bytes.len() - 64..]
    );
    &bytes[24..bytes.len() - 64]
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn u64(&mut self) -> u64 {
        let end = self.offset.checked_add(8).unwrap();
        let value = u64::from_le_bytes(self.bytes[self.offset..end].try_into().unwrap());
        self.offset = end;
        value
    }

    fn bytes_range(&mut self, maximum: usize) -> Range<usize> {
        let length = usize::try_from(self.u64()).unwrap();
        assert!(length <= maximum);
        let start = self.offset;
        let end = start.checked_add(length).unwrap();
        assert!(end <= self.bytes.len());
        self.offset = end;
        start..end
    }

    fn end(&self) {
        assert_eq!(self.offset, self.bytes.len());
    }
}

struct SelectorFields {
    body: Vec<u8>,
    current: String,
    state_sha: Range<usize>,
}

fn parse_selector(bytes: &[u8]) -> SelectorFields {
    let magic: &[u8; 8] = bytes[..8].try_into().unwrap();
    assert!(magic == b"LXPTR001" || magic == b"LXPTR002");
    let body = unseal(bytes, magic).to_vec();
    let mut cursor = Cursor::new(&body);
    assert_ne!(cursor.u64(), 0, "selected sequence must be nonzero");
    let current = cursor.bytes_range(64);
    let previous = cursor.bytes_range(64);
    let state_sha = cursor.bytes_range(64);
    let ack = cursor.bytes_range(8192);
    assert!(previous.len() <= 64 && ack.len() <= 8192);
    cursor.end();
    assert_eq!(state_sha.len(), 64);
    SelectorFields {
        current: std::str::from_utf8(&body[current]).unwrap().to_owned(),
        body,
        state_sha,
    }
}

#[derive(Clone, Copy)]
enum FloorMutation {
    Zero,
    MaximumMinusOne,
    Maximum,
    Truncated,
}

fn floor_offset(body: &[u8]) -> usize {
    let tag_at = body
        .windows(FLOOR_TAG.len())
        .position(|window| window == FLOOR_TAG)
        .expect("recognized floor extension must exist");
    assert!(tag_at >= 8);
    assert_eq!(
        u64::from_le_bytes(body[tag_at - 8..tag_at].try_into().unwrap()),
        FLOOR_TAG.len() as u64
    );
    let floor_at = tag_at + FLOOR_TAG.len();
    assert_eq!(floor_at.checked_add(8), Some(body.len()));
    floor_at
}

fn bind_legacy_selector(storage: &Path, mutation: Option<FloorMutation>) -> PathBuf {
    let selector_path = storage.join("current");
    let selector_bytes = fs::read(&selector_path).unwrap();
    assert_eq!(&selector_bytes[..8], b"LXPTR002");
    let mut selector = parse_selector(&selector_bytes);
    assert!(selector.current.starts_with("cohort-"));
    let cohort = storage.join(&selector.current);
    let state_path = cohort.join("runtime-state.bin");
    let state_bytes = fs::read(&state_path).unwrap();
    let mut state_body = unseal(&state_bytes, STATE_MAGIC).to_vec();

    match mutation {
        None => assert!(
            !state_body
                .windows(FLOOR_TAG.len())
                .any(|window| window == FLOOR_TAG),
            "legacy fixture must not contain the new floor extension"
        ),
        Some(FloorMutation::Zero) => {
            let offset = floor_offset(&state_body);
            state_body[offset..offset + 8].copy_from_slice(&0u64.to_le_bytes());
        }
        Some(FloorMutation::MaximumMinusOne) => {
            let offset = floor_offset(&state_body);
            state_body[offset..offset + 8].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
        }
        Some(FloorMutation::Maximum) => {
            let offset = floor_offset(&state_body);
            state_body[offset..offset + 8].copy_from_slice(&u64::MAX.to_le_bytes());
        }
        Some(FloorMutation::Truncated) => {
            let offset = floor_offset(&state_body);
            state_body.truncate(offset + 4);
        }
    }

    let state_bytes = seal(STATE_MAGIC, &state_body);
    overwrite_private_file(&state_path, &state_bytes);
    let state_sha = raw_digest(&state_bytes);
    selector.body[selector.state_sha.clone()].copy_from_slice(state_sha.as_bytes());
    overwrite_private_file(&selector_path, &seal(LEGACY_SELECTOR_MAGIC, &selector.body));

    // LXPTR001 deliberately models the maintained legacy checkpoint/journal
    // reader. Its selected state has no incremental-log dependency.
    for name in ["runtime-head.rec", "runtime-edits.rec"] {
        let path = cohort.join(name);
        if path.exists() {
            fs::remove_file(path).unwrap();
        }
    }
    cohort
}

fn bind_max_next_transaction_selector(storage: &Path) -> PathBuf {
    let selector_path = storage.join("current");
    let selector_bytes = fs::read(&selector_path).unwrap();
    assert_eq!(&selector_bytes[..8], b"LXPTR002");
    let mut selector = parse_selector(&selector_bytes);
    assert!(selector.current.starts_with("cohort-"));
    let cohort = storage.join(&selector.current);
    let state_path = cohort.join("runtime-state.bin");
    let state_bytes = fs::read(&state_path).unwrap();
    let mut state_body = unseal(&state_bytes, STATE_MAGIC).to_vec();
    assert!(state_body.len() >= 8);
    state_body[..8].copy_from_slice(&u64::MAX.to_le_bytes());

    let state_bytes = seal(STATE_MAGIC, &state_body);
    overwrite_private_file(&state_path, &state_bytes);
    let state_sha = raw_digest(&state_bytes);
    selector.body[selector.state_sha.clone()].copy_from_slice(state_sha.as_bytes());
    overwrite_private_file(&selector_path, &seal(LEGACY_SELECTOR_MAGIC, &selector.body));

    for name in ["runtime-head.rec", "runtime-edits.rec"] {
        let path = cohort.join(name);
        if path.exists() {
            fs::remove_file(path).unwrap();
        }
    }
    cohort
}

fn push_bytes(body: &mut Vec<u8>, bytes: &[u8]) {
    body.extend(u64::try_from(bytes.len()).unwrap().to_le_bytes());
    body.extend(bytes);
}

fn empty_runtime_state() -> Vec<u8> {
    let mut body = Vec::new();
    body.extend(1u64.to_le_bytes()); // next transaction
    push_bytes(&mut body, b""); // no pending Save
    body.extend(0u64.to_le_bytes()); // no open documents
    body.extend(0u64.to_le_bytes()); // empty Undo
    body.extend(0u64.to_le_bytes()); // empty Redo
    seal(STATE_MAGIC, &body)
}

fn install_legacy_sequence_selector(fixture: &Fixture, sequence: u64) {
    let workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    assert!(workspace.recovery_status().enabled);
    assert!(!workspace.recovery_status().restored);
    assert_eq!(workspace.recovery_status().sequence, 0);
    drop(workspace);

    let project_id =
        String::from_utf8(fs::read(fixture.project.join(".latexide/recovery-project-id")).unwrap())
            .unwrap();
    assert_eq!(project_id.len(), 64);
    let digest = raw_digest(&sequence.to_le_bytes());
    let cohort = format!("cohort-{}", &digest[..32]);
    let scope = StoreScope {
        project_id,
        session_id: "single-workspace-v1".into(),
        nonce: raw_digest(format!("{TASK_ID}:{sequence}").as_bytes()),
    };
    let (store, ack) = JournalStore::create(
        &fixture.storage,
        &cohort,
        scope,
        Checkpoint {
            schema: 1,
            sequence,
            documents: Vec::new(),
        },
        Vec::new(),
    )
    .unwrap();
    assert_eq!(ack.sequence, sequence);
    let state = empty_runtime_state();
    create_private_file(&store.root().join("runtime-state.bin"), &state);

    let mut selector = Vec::new();
    selector.extend(sequence.to_le_bytes());
    push_bytes(&mut selector, cohort.as_bytes());
    push_bytes(&mut selector, b"");
    push_bytes(&mut selector, raw_digest(&state).as_bytes());
    push_bytes(&mut selector, &ack.encode().unwrap());
    create_private_file(
        &fixture.storage.join("current"),
        &seal(LEGACY_SELECTOR_MAGIC, &selector),
    );
}

fn tree_bytes(root: &Path) -> BTreeMap<String, (u32, Vec<u8>)> {
    fn visit(root: &Path, path: &Path, out: &mut BTreeMap<String, (u32, Vec<u8>)>) {
        let mut entries: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap())
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).unwrap();
            assert!(!metadata.file_type().is_symlink());
            if metadata.file_type().is_dir() {
                visit(root, &path, out);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                assert!(
                    out.insert(relative, (metadata.mode() & 0o777, fs::read(path).unwrap()))
                        .is_none()
                );
            }
        }
    }

    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

#[test]
fn r1_legacy_checkpoint_without_revision_floor_remains_readable() {
    let fixture = Fixture::new("r1", b"legacy");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let opened = workspace.open_document("main.tex").unwrap();
    assert_eq!(opened.revision, 1);
    drop(workspace);

    let cohort = bind_legacy_selector(&fixture.storage, None);
    assert_eq!(
        &fs::read(fixture.storage.join("current")).unwrap()[..8],
        b"LXPTR001"
    );
    assert!(!cohort.join("runtime-head.rec").exists());
    assert!(!cohort.join("runtime-edits.rec").exists());

    let workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    assert!(workspace.recovery_status().restored);
    let restored = workspace.snapshot("main.tex").unwrap();
    assert_eq!(restored.text, "legacy");
    assert_eq!(restored.revision, opened.revision);
    assert!(!restored.dirty);
    println!("BUG274_COMPAT_RESULT\tcase=R1\tstatus=PASS\tlegacy=LXPTR001\tfloor=absent");
}

#[test]
fn r2_released_replacement_keeps_old_revision_stale_across_recovery() {
    let fixture = Fixture::new("r2", b"old");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let old = workspace.open_document("main.tex").unwrap();
    let lifecycle = workspace.document_lifecycle();
    workspace
        .close_document("main.tex", old.revision, &lifecycle)
        .unwrap();
    assert!(workspace.document_infos().is_empty());
    drop(workspace);

    replace_disk_file(&fixture.project, b"fresh");
    let mut recovered =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    assert!(recovered.recovery_status().restored);
    assert!(recovered.document_infos().is_empty());
    let fresh = recovered.open_document("main.tex").unwrap();
    assert_eq!(fresh.text, "fresh");
    assert!(fresh.revision > old.revision);
    let error = recovered
        .apply_edits("main.tex", old.revision, insert_at_start(), "stale")
        .unwrap_err();
    assert_eq!(error.code, "revision_conflict");
    assert_eq!(recovered.snapshot("main.tex").unwrap().text, "fresh");
    assert_eq!(
        fs::read(fixture.project.join("main.tex")).unwrap(),
        b"fresh"
    );
    drop(recovered);

    let mut restarted =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let after_restart = restarted.snapshot("main.tex").unwrap();
    assert_eq!(after_restart.text, "fresh");
    assert_eq!(after_restart.revision, fresh.revision);
    let error = restarted
        .apply_edits("main.tex", old.revision, insert_at_start(), "stale")
        .unwrap_err();
    assert_eq!(error.code, "revision_conflict");
    assert_eq!(restarted.snapshot("main.tex").unwrap().text, "fresh");
    assert_eq!(
        fs::read(fixture.project.join("main.tex")).unwrap(),
        b"fresh"
    );
    println!(
        "BUG274_COMPAT_RESULT\tcase=R2\tstatus=PASS\told_revision={}\tfresh_revision={}",
        old.revision, fresh.revision
    );
}

#[test]
fn r3_retained_recovery_reopen_preserves_semantic_revision_and_shared_undo() {
    let fixture = Fixture::new("r3", b"original");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    workspace.open_document("main.tex").unwrap();
    let changed_revision = replace_all(&mut workspace, "saved");
    let saved = workspace
        .save_document("main.tex", changed_revision)
        .unwrap();
    assert!(!saved.dirty);
    assert!(workspace.can_undo());
    let lifecycle = workspace.document_lifecycle();
    workspace
        .close_document("main.tex", saved.revision, &lifecycle)
        .unwrap();
    assert!(workspace.document_infos().is_empty());
    assert!(workspace.can_undo());
    drop(workspace);

    let mut recovered =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    assert!(recovered.recovery_status().restored);
    assert!(recovered.document_infos().is_empty());
    assert!(recovered.can_undo());
    let reopened = recovered.open_document("main.tex").unwrap();
    assert_eq!(reopened.text, "saved");
    assert_eq!(reopened.revision, saved.revision);
    let undone = recovered.undo().unwrap();
    assert_eq!(undone.text, "original");
    assert!(undone.dirty);
    assert!(undone.revision > reopened.revision);
    assert_eq!(
        fs::read(fixture.project.join("main.tex")).unwrap(),
        b"saved"
    );
    // Implicit Undo reopen must restore the qualified saved baseline even
    // though its resulting buffer is dirty. Recovery did not mint a Save ACK.
    let redone = recovered.redo().unwrap();
    assert_eq!(redone.text, "saved");
    assert!(!redone.dirty);
    let lifecycle = recovered.document_lifecycle();
    recovered.close_document("main.tex", redone.revision, &lifecycle).unwrap();
    let implicit_undo = recovered.undo().unwrap();
    assert_eq!(implicit_undo.text, "original");
    assert!(implicit_undo.dirty);
    assert!(implicit_undo.revision > redone.revision);
    let capture = recovered.transaction_snapshot().unwrap();
    let baselines = recovered.save_baselines_for_capture(&capture, "main.tex").unwrap();
    assert_eq!(baselines.qualified_vfs_baseline().unwrap().content_sha256, raw_digest(b"saved"));
    assert!(baselines.successful_save_ack().is_none());
    let analysis = recovered.analysis_snapshot().unwrap();
    let main = analysis.files.iter().find(|file| file.path == "main.tex").unwrap();
    assert_eq!(main.utf8, b"original");
    assert!(main.dirty);
    assert_eq!(fs::read(fixture.project.join("main.tex")).unwrap(), b"saved");

    // A real explicit Save preserves redo. Implicit Redo then reopens dirty
    // text against that saved baseline without minting another Save event.
    let saved_original = recovered.save_document("main.tex", implicit_undo.revision).unwrap();
    assert!(!saved_original.dirty);
    assert!(recovered.can_redo());
    let capture = recovered.transaction_snapshot().unwrap();
    let save_ack = recovered.save_baselines_for_capture(&capture, "main.tex")
        .unwrap().successful_save_ack().cloned();
    assert!(save_ack.is_some());
    let lifecycle = recovered.document_lifecycle();
    recovered.close_document("main.tex", saved_original.revision, &lifecycle).unwrap();
    let implicit_redo = recovered.redo().unwrap();
    assert_eq!(implicit_redo.text, "saved");
    assert!(implicit_redo.dirty);
    assert!(implicit_redo.revision > saved_original.revision);
    let capture = recovered.transaction_snapshot().unwrap();
    let baselines = recovered.save_baselines_for_capture(&capture, "main.tex").unwrap();
    assert_eq!(baselines.qualified_vfs_baseline().unwrap().content_sha256, raw_digest(b"original"));
    assert_eq!(baselines.successful_save_ack(), save_ack.as_ref());
    let analysis = recovered.analysis_snapshot().unwrap();
    let main = analysis.files.iter().find(|file| file.path == "main.tex").unwrap();
    assert_eq!(main.utf8, b"saved");
    assert!(main.dirty);
    assert_eq!(fs::read(fixture.project.join("main.tex")).unwrap(), b"original");
    println!(
        "BUG274_COMPAT_RESULT\tcase=R3\tstatus=PASS\tretained_revision={}\tundo_revision={}",
        reopened.revision, undone.revision
    );
}

#[test]
fn r4_invalid_floor_forms_refuse_without_state_or_disk_mutation() {
    for (name, mutation) in [
        ("zero", FloorMutation::Zero),
        ("truncated", FloorMutation::Truncated),
        ("overflow", FloorMutation::Maximum),
    ] {
        let fixture = Fixture::new(&format!("r4-{name}"), b"disk-sentinel");
        let mut workspace =
            Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
        let opened = workspace.open_document("main.tex").unwrap();
        let lifecycle = workspace.document_lifecycle();
        workspace
            .close_document("main.tex", opened.revision, &lifecycle)
            .unwrap();
        drop(workspace);

        bind_legacy_selector(&fixture.storage, Some(mutation));
        let before = tree_bytes(&fixture.base);
        let result = Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone());
        let code = match result {
            Err(error) => error.code,
            Ok(workspace) => {
                let status = workspace.recovery_status();
                drop(workspace);
                assert_eq!(
                    tree_bytes(&fixture.base),
                    before,
                    "even an incorrectly accepted fixture must not be rewritten by open"
                );
                panic!(
                    "recognized {name} document-revision-floor-v1 was accepted: restored={} sequence={}",
                    status.restored, status.sequence
                );
            }
        };
        assert_eq!(code, "recovery_corrupt", "{name} must be a typed refusal");
        assert_eq!(
            tree_bytes(&fixture.base),
            before,
            "{name} refusal mutated own fixture bytes"
        );
        assert_eq!(
            fs::read(fixture.project.join("main.tex")).unwrap(),
            b"disk-sentinel"
        );
        println!("BUG274_COMPAT_SUBRESULT\tcase=R4\tform={name}\tstatus=PASS\terror={code}");
    }

    for (name, sequence) in [
        ("sequence-max", u64::MAX),
        ("sequence-max-minus-one", u64::MAX - 1),
    ] {
        let fixture = Fixture::new(&format!("r4-{name}"), b"disk-sentinel");
        install_legacy_sequence_selector(&fixture, sequence);
        let before = tree_bytes(&fixture.base);
        let result = Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone());
        let code = match result {
            Err(error) => error.code,
            Ok(workspace) => {
                let status = workspace.recovery_status();
                drop(workspace);
                panic!(
                    "legacy {name} was accepted: restored={} sequence={}",
                    status.restored, status.sequence
                );
            }
        };
        assert_eq!(code, "recovery_corrupt", "{name} must be a typed refusal");
        assert_eq!(
            tree_bytes(&fixture.base),
            before,
            "{name} refusal mutated own fixture bytes"
        );
        assert_eq!(
            fs::read(fixture.project.join("main.tex")).unwrap(),
            b"disk-sentinel"
        );
        println!("BUG274_COMPAT_SUBRESULT\tcase=R4\tform={name}\tstatus=PASS\terror={code}");
    }

    let fixture = Fixture::new("r4-floor-max-minus-one", b"disk-sentinel");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let opened = workspace.open_document("main.tex").unwrap();
    let lifecycle = workspace.document_lifecycle();
    workspace
        .close_document("main.tex", opened.revision, &lifecycle)
        .unwrap();
    drop(workspace);
    bind_legacy_selector(&fixture.storage, Some(FloorMutation::MaximumMinusOne));

    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let reopened = workspace.open_document("main.tex").unwrap();
    assert_eq!(reopened.revision, u64::MAX - 1);
    let sequence_before = workspace.recovery_status().sequence;
    let lifecycle = workspace.document_lifecycle();
    let state_before = workspace.transaction_snapshot().unwrap();
    let tree_before = tree_bytes(&fixture.base);
    let error = workspace
        .close_document("main.tex", reopened.revision, &lifecycle)
        .unwrap_err();
    assert_eq!(error.code, "revision_conflict");
    assert_eq!(workspace.transaction_snapshot().unwrap(), state_before);
    assert_eq!(workspace.recovery_status().sequence, sequence_before);
    assert_eq!(tree_bytes(&fixture.base), tree_before);
    assert_eq!(
        fs::read(fixture.project.join("main.tex")).unwrap(),
        b"disk-sentinel"
    );
    println!(
        "BUG274_COMPAT_SUBRESULT\tcase=R4\tform=floor-max-minus-one-close\tstatus=PASS\terror={}",
        error.code
    );
    println!("BUG274_COMPAT_RESULT\tcase=R4\tstatus=PASS\tforms=6");
}

#[test]
fn r5_max_revision_first_edit_succeeds_then_next_edit_refuses_without_mutation() {
    let fixture = Fixture::new("r5-revision-exhaustion", b"disk-sentinel");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let opened = workspace.open_document("main.tex").unwrap();
    let lifecycle = workspace.document_lifecycle();
    workspace
        .close_document("main.tex", opened.revision, &lifecycle)
        .unwrap();
    drop(workspace);
    bind_legacy_selector(&fixture.storage, Some(FloorMutation::MaximumMinusOne));

    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    let reopened = workspace.open_document("main.tex").unwrap();
    assert_eq!(reopened.revision, u64::MAX - 1);
    let acknowledged = workspace
        .apply_edits(
            "main.tex",
            reopened.revision,
            insert_at_start(),
            "revision-boundary",
        )
        .unwrap();
    assert_eq!(acknowledged.revision, u64::MAX);

    let visible_before = workspace.snapshot("main.tex").unwrap();
    let capture_before = workspace.transaction_snapshot().unwrap();
    let undo_before = workspace.can_undo();
    let redo_before = workspace.can_redo();
    let sequence_before = workspace.recovery_status().sequence;
    let tree_before = tree_bytes(&fixture.base);
    let disk_before = fs::read(fixture.project.join("main.tex")).unwrap();

    let error = workspace
        .apply_edits(
            "main.tex",
            acknowledged.revision,
            insert_at_start(),
            "must-refuse",
        )
        .unwrap_err();
    assert_eq!(error.code, "revision_conflict");

    let visible_after = workspace.snapshot("main.tex").unwrap();
    assert_eq!(visible_after.id, visible_before.id);
    assert_eq!(visible_after.text, visible_before.text);
    assert_eq!(visible_after.revision, visible_before.revision);
    assert_eq!(visible_after.dirty, visible_before.dirty);
    assert_eq!(visible_after.bom, visible_before.bom);
    assert_eq!(visible_after.line_ending, visible_before.line_ending);
    assert_eq!(visible_after.last_origin, visible_before.last_origin);
    assert_eq!(visible_after.transaction_id, visible_before.transaction_id);
    assert_eq!(workspace.transaction_snapshot().unwrap(), capture_before);
    assert_eq!(workspace.can_undo(), undo_before);
    assert_eq!(workspace.can_redo(), redo_before);
    assert_eq!(workspace.recovery_status().sequence, sequence_before);
    assert_eq!(tree_bytes(&fixture.base), tree_before);
    assert_eq!(fs::read(fixture.project.join("main.tex")).unwrap(), disk_before);
    println!(
        "BUG274_COMPAT_RESULT\tcase=R5\tstatus=PASS\tack_revision={}\terror={}",
        acknowledged.revision, error.code
    );
}

#[test]
fn r6_max_next_transaction_refuses_edit_without_mutation() {
    let fixture = Fixture::new("r6-transaction-exhaustion", b"disk-sentinel");
    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    workspace.open_document("main.tex").unwrap();
    drop(workspace);
    bind_max_next_transaction_selector(&fixture.storage);

    let mut workspace =
        Workspace::open_recoverable(fixture.project.clone(), fixture.storage.clone()).unwrap();
    assert!(workspace.recovery_status().restored);
    let visible_before = workspace.snapshot("main.tex").unwrap();
    let capture_before = workspace.transaction_snapshot().unwrap();
    let undo_before = workspace.can_undo();
    let redo_before = workspace.can_redo();
    let sequence_before = workspace.recovery_status().sequence;
    let tree_before = tree_bytes(&fixture.base);
    let disk_before = fs::read(fixture.project.join("main.tex")).unwrap();

    let error = workspace
        .apply_edits(
            "main.tex",
            visible_before.revision,
            insert_at_start(),
            "must-refuse",
        )
        .unwrap_err();
    assert_eq!(error.code, "history_limit");

    let visible_after = workspace.snapshot("main.tex").unwrap();
    assert_eq!(visible_after.id, visible_before.id);
    assert_eq!(visible_after.text, visible_before.text);
    assert_eq!(visible_after.revision, visible_before.revision);
    assert_eq!(visible_after.dirty, visible_before.dirty);
    assert_eq!(visible_after.bom, visible_before.bom);
    assert_eq!(visible_after.line_ending, visible_before.line_ending);
    assert_eq!(visible_after.last_origin, visible_before.last_origin);
    assert_eq!(visible_after.transaction_id, visible_before.transaction_id);
    assert_eq!(workspace.transaction_snapshot().unwrap(), capture_before);
    assert_eq!(workspace.can_undo(), undo_before);
    assert_eq!(workspace.can_redo(), redo_before);
    assert_eq!(workspace.recovery_status().sequence, sequence_before);
    assert_eq!(tree_bytes(&fixture.base), tree_before);
    assert_eq!(fs::read(fixture.project.join("main.tex")).unwrap(), disk_before);
    println!(
        "BUG274_COMPAT_RESULT\tcase=R6\tstatus=PASS\terror={}",
        error.code
    );
}
