//! The five PR271 Workspace regressions run against the normal Core library.
//! Their bodies and canonical method IDs are unchanged from the Core unit module.
#![cfg(target_os = "macos")]

pub use latexide_core::{contracts, services, TextEdit, Position, MAX_FILE_BYTES, Workspace};
use latexide_core::{contracts::SnapshotLimits, recovery::durable::raw_digest};
use std::fs;

mod workspace {
    use super::*;
    mod analysis {
        use super::*;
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

    }
}
