//! Bounded analysis over the frozen P04 real filesystem producer and this host.
//! No second document store: only an identity/digest/epoch is retained here.
//! Disk rows have revisionNone; matching clean open rows revisionSome/dirtyfalse;
//! dirty host shadows revisionSome/dirtytrue. Physical data stays in P04 receipts.
//! This synchronous producer is sequential local observation, not race isolation.
use super::Workspace;
use crate::services::vfs::{
    ObservationProducer, OverlayObservation,
    filesystem::{BoundedFilesystemProducer, HostOverlays, TraversalLimits},
};
use crate::{CoreError, Result, MAX_FILE_BYTES, contracts::{
    SnapshotFile, SnapshotLimits, WorkspaceSnapshot, vfs::VfsError,
}};
use crate::recovery::durable::raw_digest;
use std::{collections::BTreeMap, fs, path::Path};

const MAX_FILES: usize = 1024;
const MAX_BYTES: usize = 16 * 1024 * 1024;
type RootAnchor = Option<(u64,u64,u32)>;
fn root_anchor(root: &Path) -> Result<RootAnchor> {
    #[cfg(target_os="macos")] {
        use std::os::unix::fs::MetadataExt;
        let m=fs::symlink_metadata(root)?;
        if !m.is_dir() || m.file_type().is_symlink() {
            return Err(CoreError::new("analysis_outside_root","Analysis project root is no longer a directory"));
        }
        Ok(Some((m.dev(),m.ino(),m.uid())))
    }
    #[cfg(not(target_os="macos"))] { let _=root; Ok(None) }
}
pub(super) struct AnalysisState {
    root: RootAnchor,
    epoch: u64,
    binding: Option<String>,
}
impl AnalysisState {
    pub(super) fn new(root: &Path) -> Result<Self> {
        Ok(Self {root:root_anchor(root)?,epoch:0,binding:None})
    }
}
fn eligible(path: &str) -> bool {
    Path::new(path).extension().and_then(|x|x.to_str()).is_some_and(|ext|
        ["tex","ltx","sty","cls","bib"].iter().any(|e|ext.eq_ignore_ascii_case(e)))
}
fn limits(limits: &SnapshotLimits) -> SnapshotLimits {
    SnapshotLimits {max_files:limits.max_files.min(MAX_FILES),
        max_file_bytes:limits.max_file_bytes.min(MAX_FILE_BYTES),
        max_total_bytes:limits.max_total_bytes.min(MAX_BYTES)}
}
fn defaults() -> SnapshotLimits {
    SnapshotLimits {max_files:MAX_FILES,max_file_bytes:MAX_FILE_BYTES,max_total_bytes:MAX_BYTES}
}
fn error(e: VfsError) -> CoreError {
    let code=match e {VfsError::Quota=>"analysis_quota",VfsError::OutsideRoot=>"analysis_outside_root",
        _=>"analysis_incomplete"};
    CoreError::new(code,format!("Complete P04 analysis observation refused: {e:?}"))
}
struct DirtyHost<'a>(&'a Workspace);
impl HostOverlays for DirtyHost<'_> {
    fn snapshot(&self, limits: &SnapshotLimits) -> std::result::Result<Vec<OverlayObservation>,VfsError> {
        let mut size=0usize;let mut count=0usize;
        for d in self.0.documents.values().filter(|d|eligible(&d.id) && d.text!=d.saved_text) {
            count+=1;size=size.checked_add(d.text.len()).ok_or(VfsError::Quota)?;
            if count>limits.max_files || d.text.len()>limits.max_file_bytes || size>limits.max_total_bytes {
                return Err(VfsError::Quota);
            }
        }
        // Owner validation uses host limits; the analysis limits above apply
        // only to eligible dirty overlays, not unrelated retained buffers.
        let capture=self.0.transaction_snapshot().map_err(|error|
            if error.code=="snapshot_quota" {VfsError::Quota} else {VfsError::IdentityConflict})?;
        let ids:Vec<_>=self.0.documents.values().filter(|d|eligible(&d.id) && d.text!=d.saved_text)
            .map(|d|d.id.as_str()).collect();
        let baselines=self.0.save_baselines_batch_for_capture(&capture,&ids).map_err(|_|VfsError::IdentityConflict)?;
        self.0.documents.values().filter(|d|eligible(&d.id) && d.text!=d.saved_text).map(|d| {
            // Use the same owner-qualified policy as observation/overlay. A late
            // failed finalization must not promote mutable saved_text to ACK.
            let base=baselines.get(&d.id).and_then(|row|row.qualified_vfs_baseline()).cloned();
            if base.is_none() {return Err(VfsError::IdentityConflict);}
            Ok(OverlayObservation {path:d.id.clone(),revision:d.revision,
                utf8:d.text.as_bytes().to_vec(),base})
        }).collect()
    }
}
fn field(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_be_bytes());out.extend_from_slice(bytes);
}
impl Workspace {
    /// Exact selected logical input set; editor buffer slots are never allocated.
    /// Bounded, sequential per-file analysis input, not a point-in-time disk view.
    /// `complete` means enumeration and each individual read completed; external
    /// writes between files may yield a mixed-time set. Its ID/revalidation bind
    /// the observed bytes only. Read-only analysis must tolerate that contract;
    /// edits use retained-document `transaction_snapshot` under the owner borrow.
    /// This API is not compiler-input, edit, Save or cross-file consistency authority.
    /// The P04 producer reads all regular files before projection:
    /// unsupported binary/nontext assets therefore refuse the WHOLE capture.
    pub fn analysis_snapshot(&mut self) -> Result<WorkspaceSnapshot> {
        self.analysis_snapshot_with_limits(&defaults())
    }
    pub fn analysis_snapshot_with_limits(&mut self, requested: &SnapshotLimits) -> Result<WorkspaceSnapshot> {
        let limits=limits(requested);
        if self.analysis.root!=root_anchor(&self.root)? {
            return Err(CoreError::new("analysis_outside_root","Workspace project identity changed"));
        }
        let (observation,receipt)={
            let producer=BoundedFilesystemProducer::new(self.root.clone(),DirtyHost(self),TraversalLimits::default()).map_err(error)?;
            let observation=producer.observe(&limits).map_err(error)?;
            let receipt=producer.last_capture().map_err(error)?;
            (observation,receipt)
        };
        if !observation.complete || !receipt.complete || receipt.failure.is_some() {
            return Err(CoreError::new("analysis_incomplete","Partial observation is not a snapshot"));
        }
        if self.analysis.root!=root_anchor(&self.root)? {
            return Err(CoreError::new("analysis_outside_root","Workspace project identity changed during observation"));
        }
        let raw: BTreeMap<_,_>=receipt.raw_files.iter().map(|f|(f.path.as_str(),f)).collect();
        let mut files=BTreeMap::new();
        for disk in observation.disk.into_iter().filter(|d|eligible(&d.path)) {
            let physical=raw.get(disk.path.as_str()).ok_or_else(||CoreError::new("analysis_incomplete","Missing raw provenance"))?;
            let revision=self.documents.get(&disk.path).filter(|d|
                d.text==d.saved_text && d.text.as_bytes()==disk.utf8 &&
                d.bom==physical.physical_bom &&
                (d.line_ending==crate::LineEnding::Crlf)==physical.crlf).map(|d|d.revision);
            files.insert(disk.path.clone(),SnapshotFile {path:disk.path,revision,
                content_sha256:raw_digest(&disk.utf8),utf8:disk.utf8,dirty:false});
        }
        for overlay in observation.overlays {
            files.insert(overlay.path.clone(),SnapshotFile {path:overlay.path,revision:Some(overlay.revision),
                content_sha256:raw_digest(&overlay.utf8),utf8:overlay.utf8,dirty:true});
        }
        let host=self.analysis_host_identity();
        let mut snapshot=WorkspaceSnapshot {id:format!("analysis-{host}"),epoch:self.analysis.epoch,files:files.into_values().collect()};
        snapshot.validate(&limits).map_err(|e|CoreError::new(
            if e==crate::contracts::ContractError::Quota {"analysis_quota"} else {"analysis_incomplete"},
            "Merged analysis snapshot violates its v1 limits"))?;
        let mut material=b"latexide-workspace-analysis-v1\0".to_vec();field(&mut material,host.as_bytes());
        for f in &snapshot.files {
            field(&mut material,f.path.as_bytes());material.push(u8::from(f.revision.is_some()));
            material.extend_from_slice(&f.revision.unwrap_or(0).to_be_bytes());material.push(u8::from(f.dirty));
            field(&mut material,&f.utf8);field(&mut material,f.content_sha256.as_bytes());
        }
        for f in receipt.raw_files.iter().filter(|f|eligible(&f.path)) {
            field(&mut material,f.path.as_bytes());field(&mut material,f.identity.as_bytes());
            material.extend_from_slice(&f.raw_size.to_be_bytes());field(&mut material,f.raw_sha256.as_bytes());
            material.push(u8::from(f.physical_bom));material.push(u8::from(f.crlf));
        }
        let binding=raw_digest(&material);
        if self.analysis.binding.as_ref()!=Some(&binding) {
            let next=self.analysis.epoch.checked_add(1).ok_or_else(||CoreError::new("analysis_quota","Analysis epoch exhausted"))?;
            self.analysis.binding=Some(binding);self.analysis.epoch=next;
        }
        snapshot.epoch=self.analysis.epoch;snapshot.id=format!("analysis-{host}-{:016x}",snapshot.epoch);
        Ok(snapshot)
    }
    pub fn revalidate_analysis_snapshot(&mut self, expected: &WorkspaceSnapshot) -> Result<()> {
        // A matching second sequential observation is a freshness check, not
        // proof that every disk file existed in this state at one instant.
        if self.analysis_snapshot()?!=*expected {
            return Err(CoreError::new("stale_analysis_snapshot","Complete analysis input no longer matches this Workspace"));
        }
        Ok(())
    }
    pub fn analysis_snapshot_matches(&mut self, expected: &WorkspaceSnapshot) -> bool {
        self.revalidate_analysis_snapshot(expected).is_ok()
    }
}

#[cfg(all(test,target_os="macos"))]
mod publication_review_tests {
    use super::*;
    use crate::{TextEdit,Position};
    use crate::contracts::CallContext;
    use crate::services::navigation::workspace_adapter as nav;
    use std::{path::PathBuf,os::unix::fs::{PermissionsExt,MetadataExt},sync::atomic::{AtomicU64,Ordering}};
    static NEXT:AtomicU64=AtomicU64::new(1);
    struct Fixture { base:PathBuf, project:PathBuf }
    impl Fixture {
        fn new() -> Self {
            let base=std::env::temp_dir().join(format!("latexide-pr271-review-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
            fs::create_dir(&base).unwrap();fs::set_permissions(&base,fs::Permissions::from_mode(0o700)).unwrap();
            let base=fs::canonicalize(base).unwrap();let project=base.join("project");
            fs::create_dir(&project).unwrap();fs::set_permissions(&project,fs::Permissions::from_mode(0o700)).unwrap();
            Self {base,project}
        }
        fn write(&self,name:&str,bytes:&[u8]) {fs::write(self.project.join(name),bytes).unwrap();}
    }
    impl Drop for Fixture {fn drop(&mut self) {let _=fs::remove_dir_all(&self.base);}}
    fn limits() -> SnapshotLimits {SnapshotLimits {max_files:10,max_file_bytes:crate::MAX_FILE_BYTES,max_total_bytes:crate::MAX_FILE_BYTES}}
    fn edit(workspace:&mut Workspace,id:&str,replacement:&str) {
        let doc=workspace.snapshot(id).unwrap();
        workspace.apply_edits(id,doc.revision,vec![TextEdit {start:Position {line:0,character:0},
            end:Position {line:0,character:0},text:replacement.into()}],"agent".into()).unwrap();
    }
    fn make_outline(workspace:&mut Workspace,limits:&SnapshotLimits) -> (nav::WorkspaceOutline,String) {
        let id=workspace.analysis_snapshot_with_limits(limits).unwrap().id;
        let observe=||CallContext {active_snapshot:Some(id.clone()),..CallContext::default()};
        let budget=nav::OutlineBudget {max_files:10,max_bytes:crate::MAX_FILE_BYTES,max_items:256,max_title_bytes:512,deadline_ms:10000};
        let outline=nav::workspace_outline(workspace,&nav::WorkspaceControl {observe:&observe},limits,budget).unwrap();
        (outline,id)
    }
    #[test]
    fn publication_unrelated_dirty_buffer_does_not_consume_analysis_overlay_budget() {
        let f=Fixture::new();f.write("main.tex",b"\\section{A}\nbody");f.write("notes.txt",b"n");
        let mut workspace=Workspace::open(f.project.clone()).unwrap();
        workspace.open_document("main.tex").unwrap();workspace.open_document("notes.txt").unwrap();
        edit(&mut workspace,"notes.txt",&"x".repeat(2048));edit(&mut workspace,"main.tex","% dirty\n");
        let limits=SnapshotLimits {max_files:4,max_file_bytes:1024,max_total_bytes:4096};
        let capture=workspace.analysis_snapshot_with_limits(&limits).unwrap();
        assert_eq!(capture.files.len(),1);assert!(capture.files[0].dirty);
        assert_eq!(capture.files[0].path,"main.tex");
    }
    #[test]
    fn publication_recovery_and_explicit_reopen_qualify_saved_baseline_without_save_ack() {
        let f=Fixture::new();f.write("main.tex",b"saved");let storage=f.base.join("recovery");
        let mut workspace=Workspace::open_recoverable(f.project.clone(),storage.clone()).unwrap();
        workspace.open_document("main.tex").unwrap();edit(&mut workspace,"main.tex","dirty ");drop(workspace);
        let mut workspace=Workspace::open_recoverable(f.project.clone(),storage).unwrap();
        let before=workspace.snapshot("main.tex").unwrap();assert!(before.dirty);
        let retained=workspace.transaction_snapshot().unwrap();
        let recovered=workspace.save_baselines_for_capture(&retained,"main.tex").unwrap();
        assert!(recovered.successful_save_ack().is_none());
        assert_eq!(recovered.qualified_vfs_baseline().unwrap().content_sha256,raw_digest(b"saved"));
        workspace.analysis_snapshot().unwrap();
        f.write("replacement",b"saved");fs::rename(f.project.join("replacement"),f.project.join("main.tex")).unwrap();
        let reopened=workspace.open_document("main.tex").unwrap();assert_eq!(reopened.text,before.text);
        assert_eq!(reopened.revision,before.revision);assert!(reopened.dirty);
        let retained=workspace.transaction_snapshot().unwrap();let baseline=workspace.save_baselines_for_capture(&retained,"main.tex").unwrap();
        let metadata=fs::metadata(f.project.join("main.tex")).unwrap();
        assert_eq!(baseline.qualified_vfs_baseline().unwrap().identity,format!("unix:{}:{}",metadata.dev(),metadata.ino()));
        assert_ne!(baseline.qualified_vfs_baseline(),recovered.qualified_vfs_baseline());
        assert!(baseline.successful_save_ack().is_none());workspace.analysis_snapshot().unwrap();
    }
    #[test]
    fn publication_section_windows_require_a_verified_frontier_and_mandatory_title() {
        for (text,allowed) in [
            ("\\begin{document}\\section[Short]{Long}\nneedle\\end{document}outside needle",true),
            ("\\section{A}\n\\begin{itemize}\n\\section{B}\nneedle",false),
            ("\\section{A}\nneedle\\renewcommand{\\section}[1]{#1}\\section{B}\nneedle",false),
        ] {
            let f=Fixture::new();f.write("main.tex",text.as_bytes());let mut workspace=Workspace::open(f.project.clone()).unwrap();
            let (outline,id)=make_outline(&mut workspace,&limits());
            let observe=||CallContext {active_snapshot:Some(id.clone()),..CallContext::default()};
            let caret=text.find("needle").unwrap() as u32;
            let result=nav::search_current_section(&mut workspace,&nav::WorkspaceControl {observe:&observe},&limits(),&outline,"main.tex",caret,"needle",10);
            if allowed {let result=result.unwrap().unwrap();assert_eq!(result.hits.len(),1);assert_eq!(result.section.current.title,nav::OutlineTitle::Static("Long".into()));}
            else {assert!(result.is_err());}
        }
    }
    #[test]
    fn publication_preview_normalizes_crlf_and_rejects_invalid_text_and_retained_total() {
        let f=Fixture::new();let text="\\section{A}\nx";f.write("main.tex",text.as_bytes());
        let mut workspace=Workspace::open(f.project.clone()).unwrap();workspace.open_document("main.tex").unwrap();
        let (outline,id)=make_outline(&mut workspace,&limits());let observe=||CallContext {active_snapshot:Some(id.clone()),..CallContext::default()};
        let control=nav::WorkspaceControl {observe:&observe};let caret=text.len() as u32;
        let preview=nav::preview_current_section_replace(&mut workspace,&control,&limits(),&outline,"main.tex",caret,"x","a\r\nb",nav::ReplacePreviewLimits::default()).unwrap().unwrap();
        assert_eq!(preview.description().replacement,"a\nb");assert_eq!(workspace.snapshot("main.tex").unwrap().text,text);
        for replacement in ["a\rb","a\0b"] {
            assert!(nav::preview_current_section_replace(&mut workspace,&control,&limits(),&outline,"main.tex",caret,"x",replacement,nav::ReplacePreviewLimits::default()).is_err());
        }
        drop(preview);
        let f=Fixture::new();let text=format!("\\section{{A}}\nx{}","a".repeat(47));assert_eq!(text.len(),60);
        f.write("main.tex",text.as_bytes());f.write("notes.txt",&[b'b';40]);
        let mut workspace=Workspace::open(f.project.clone()).unwrap();workspace.open_document("main.tex").unwrap();workspace.open_document("notes.txt").unwrap();
        let limits=SnapshotLimits {max_files:10,max_file_bytes:100,max_total_bytes:100};
        let (outline,id)=make_outline(&mut workspace,&limits);let observe=||CallContext {active_snapshot:Some(id.clone()),..CallContext::default()};
        let result=nav::preview_current_section_replace(&mut workspace,&nav::WorkspaceControl {observe:&observe},&limits,&outline,"main.tex",text.len() as u32,"x","xx",nav::ReplacePreviewLimits::default());
        assert!(matches!(result,Err(nav::ReplacePreviewError::Quota)));
    }
    #[test]
    fn publication_preview_accounts_for_encoded_bom_crlf_result_size() {
        let f=Fixture::new();let mut physical=b"\xef\xbb\xbf\\section{A}\r\nx".to_vec();
        physical.extend_from_slice(&b"\r\n".repeat((crate::MAX_FILE_BYTES-physical.len())/2));
        f.write("main.tex",&physical);let mut workspace=Workspace::open(f.project.clone()).unwrap();
        let doc=workspace.open_document("main.tex").unwrap();assert!(doc.bom);
        let (outline,id)=make_outline(&mut workspace,&limits());let observe=||CallContext {active_snapshot:Some(id.clone()),..CallContext::default()};
        let result=nav::preview_current_section_replace(&mut workspace,&nav::WorkspaceControl {observe:&observe},&limits(),&outline,"main.tex",doc.text.len() as u32,"x","yyy",nav::ReplacePreviewLimits::default());
        assert!(matches!(result,Err(nav::ReplacePreviewError::Quota)));
        assert_eq!(workspace.snapshot("main.tex").unwrap().text,doc.text);
    }
}
