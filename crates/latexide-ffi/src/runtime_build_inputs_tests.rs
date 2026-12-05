use super::*;
use crate::runtime::Runtime;
use latexide_core::{Position, TextEdit};
use latexide_protocol::Request;
use serde_json::Value;
use std::{sync::atomic::{AtomicU64, Ordering}, time::{Duration, Instant}, thread};
static NEXT:AtomicU64=AtomicU64::new(1);
struct Fixture { root:PathBuf, runtime:Runtime }
impl Fixture {
    fn new()->Self {
        let root=std::env::temp_dir().join(format!("runtime-build-inputs-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();fs::create_dir(root.join("project")).unwrap();
        fs::write(root.join("project/main.tex"),"\\input{chapter}\n").unwrap();
        fs::write(root.join("project/chapter.tex"),b"\xef\xbb\xbfOld\r\n").unwrap();
        fs::write(root.join("project/image.bin"),[0,255,1,2]).unwrap();
        let runtime=Runtime::new(Workspace::open(root.join("project")).unwrap());
        Self {root,runtime}
    }
    fn settings(&self)->CompilerSettings {
        CompilerSettings{path:self.root.join("compiler"),cache:self.root.join("cache"),output:self.root.join("output"),
            backend:latexide_build::Backend::Tectonic,timeout:Duration::from_secs(2)}
    }
    fn capture(&self)->BuildInputs {
        BuildInputs::capture(&self.runtime.workspace,&self.settings(),"main.tex").unwrap()
    }
    fn call(&mut self,request:Request)->Value {
        let reply=self.runtime.dispatch(request,"agent:test");assert!(reply.ok,"{:?}",reply.error);reply.result.unwrap()
    }
    fn open(&mut self,name:&str) {self.call(Request::OpenDocument{path:name.into()});}
    fn edit(&mut self,revision:u64,text:&str) {
        self.call(Request::ApplyEdits{document_id:"chapter.tex".into(),expected_revision:revision,
            edits:vec![TextEdit{start:Position{line:0,character:0},end:Position{line:0,character:3},text:text.into()}]});
    }
    fn save(&mut self,revision:u64) {self.call(Request::SaveDocument{document_id:"chapter.tex".into(),expected_revision:revision});}
    #[cfg(unix)]
    fn build(&mut self)->String {
        use std::os::unix::fs::PermissionsExt;
        // A deterministic controlled compiler consumes the still-unopened chapter
        // and emits bounded PDF fixture bytes. This is not a real TeX acceptance.
        let script=r#"#!/bin/sh
out=''
while [ "$#" -gt 0 ]; do
 if [ "$1" = '--outdir' ]; then shift; out="$1"; fi
 shift
done
printf '%%PDF-1.5\n' > "$out/main.pdf"
/bin/cat chapter.tex >> "$out/main.pdf"
"#;
        fs::write(self.root.join("compiler"),script).unwrap();
        fs::set_permissions(self.root.join("compiler"),fs::Permissions::from_mode(0o700)).unwrap();
        self.runtime.compiler=Some(self.settings());
        let id=self.call(Request::RequestBuild{main_file:"main.tex".into()})["id"].as_str().unwrap().to_owned();
        let deadline=Instant::now()+Duration::from_secs(3);
        loop {
            let status=self.call(Request::GetOperation{id:id.clone()});
            if status["state"]=="succeeded" {assert_eq!(status["stale"],false);return id;}
            assert!(status["state"]=="queued" || status["state"]=="running","{status}");
            assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(5));
        }
    }
}
impl Drop for Fixture {fn drop(&mut self){let _=fs::remove_dir_all(&self.root);}}

#[test]
fn unopened_inputs_readonly_open_and_generated_output_stay_current() {
    let mut f=Fixture::new();let inputs=f.capture();
    assert_eq!(inputs.admitted.files.len(),3);assert!(!inputs.stale(&f.runtime.workspace));
    f.open("chapter.tex");assert!(!inputs.stale(&f.runtime.workspace));
    fs::write(f.root.join("output/new.pdf"),b"generated").unwrap();
    fs::create_dir_all(f.root.join("project/.latexide")).unwrap();
    fs::write(f.root.join("project/.latexide/session.json"),b"private").unwrap();
    assert!(!inputs.stale(&f.runtime.workspace));
}
#[test]
fn unopened_mcp_edit_save_and_shared_undo_cannot_refresh_old_input_binding() {
    let mut f=Fixture::new();let inputs=f.capture();f.open("chapter.tex");
    f.edit(1,"New");f.save(2);
    assert!(!f.runtime.workspace.snapshot("chapter.tex").unwrap().dirty);
    assert_eq!(fs::read(f.root.join("project/chapter.tex")).unwrap(),b"\xef\xbb\xbfNew\r\n");
    assert!(inputs.stale(&f.runtime.workspace));
    f.call(Request::Undo);f.save(3);assert!(inputs.stale(&f.runtime.workspace));
    f.call(Request::Redo);assert!(inputs.stale(&f.runtime.workspace));
}
#[test]
fn unopened_edit_undo_aba_is_stale_even_before_any_poll_or_save() {
    let mut f=Fixture::new();let inputs=f.capture();f.open("chapter.tex");
    f.edit(1,"New");f.call(Request::Undo);
    assert!(!f.runtime.workspace.snapshot("chapter.tex").unwrap().dirty);
    assert!(inputs.stale(&f.runtime.workspace));
}
#[test]
fn binary_hidden_added_missing_and_replaced_inputs_are_not_fresh() {
    for action in 0..5 {
        let f=Fixture::new();let inputs=f.capture();let p=f.root.join("project/image.bin");
        match action {
            0=>fs::write(&p,[0,255,3,4]).unwrap(),
            1=>fs::write(f.root.join("project/.hidden.tex"),b"new").unwrap(),
            2=>fs::remove_file(&p).unwrap(),
            3=>{fs::rename(&p,f.root.join("original.bin")).unwrap();fs::write(&p,[0,255,1,2]).unwrap();},
            _=>{fs::create_dir(f.root.join("project/new")).unwrap();}
        }
        assert!(inputs.stale(&f.runtime.workspace),"action{action}");
    }
}
#[test]
fn foreign_workspace_same_root_owner_and_input_scope_refuse_freshness() {
    let f=Fixture::new();let inputs=f.capture();
    let replaced=Workspace::open(f.root.join("project")).unwrap();
    assert!(inputs.stale(&replaced));
    let mut settings=f.settings();settings.output=f.root.join("project");
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
    settings=f.settings();settings.output=f.root.join("project/generated");
    fs::create_dir_all(&settings.output).unwrap();fs::write(settings.output.join("main.tex"),b"not an input").unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"generated/main.tex").is_err());
}
#[test]
fn oversized_input_refuses_instead_of_silently_truncating_the_domain() {
    let f=Fixture::new();let large=File::create(f.root.join("project/large.bin")).unwrap();
    large.set_len(MAX_FILE_BYTES+1).unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),"main.tex").is_err());
}
#[cfg(unix)]
#[test]
fn symlink_input_and_retargeted_parent_refuse_instead_of_following() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let inputs=f.capture();
    symlink(f.root.join("project/chapter.tex"),f.root.join("project/alias.tex")).unwrap();
    assert!(inputs.stale(&f.runtime.workspace));
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),"main.tex").is_err());
    let g=Fixture::new();let inputs=g.capture();
    fs::rename(g.root.join("project"),g.root.join("old-project")).unwrap();
    symlink(g.root.join("old-project"),g.root.join("project")).unwrap();
    assert!(inputs.stale(&g.runtime.workspace));
}
#[cfg(unix)]
#[test]
fn operation_binds_completed_pdf_to_unopened_mcp_saved_input_and_new_generation() {
    let mut f=Fixture::new();let old=f.build();
    let old_status=f.call(Request::GetOperation{id:old.clone()});
    let pdf=PathBuf::from(old_status["pdf_path"].as_str().unwrap());let old_bytes=fs::read(&pdf).unwrap();
    f.open("chapter.tex");assert_eq!(f.call(Request::GetOperation{id:old.clone()})["stale"],false);
    f.edit(1,"New");
    let refused=f.runtime.dispatch(Request::RequestBuild{main_file:"main.tex".into()},"agent:test");
    assert_eq!(refused.error.unwrap().code,"needs_save");
    f.save(2);assert_eq!(f.call(Request::GetOperation{id:old.clone()})["stale"],true);
    assert_eq!(fs::read(&pdf).unwrap(),old_bytes);
    let fresh=f.build();assert_ne!(fresh,old);
    let current=f.call(Request::GetOperation{id:fresh});
    assert_ne!(fs::read(current["pdf_path"].as_str().unwrap()).unwrap(),old_bytes);
    assert_eq!(f.call(Request::GetOperation{id:old})["stale"],true);
}
