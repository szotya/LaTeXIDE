use super::*;
use crate::runtime::Runtime;
use latexide_core::{Position, TextEdit};
use latexide_protocol::Request;
use serde_json::Value;
use std::{sync::atomic::{AtomicU64, Ordering}, time::{Duration, Instant}, thread};
static NEXT:AtomicU64=AtomicU64::new(1);
struct Fixture { root:PathBuf, runtime:Runtime }
impl Fixture {
    fn new()->Self {Self::with_private_spelling(None)}
    fn with_private_spelling(private:Option<&str>)->Self {
        let root=std::env::temp_dir().join(format!("runtime-build-inputs-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();fs::create_dir(root.join("project")).unwrap();
        let root=root.canonicalize().unwrap(); // same physical spelling as Workspace and supervisor, including system temp aliases
        fs::write(root.join("project/main.tex"),"\\input{chapter}\n").unwrap();
        fs::write(root.join("project/chapter.tex"),b"\xef\xbb\xbfOld\r\n").unwrap();
        fs::write(root.join("project/image.bin"),[0,255,1,2]).unwrap();
        if let Some(name)=private {fs::create_dir(root.join("project").join(name)).unwrap();}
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
    assert_eq!(inputs.state.as_ref().unwrap().input_count.load(Ordering::Acquire),3);assert!(!inputs.stale(&f.runtime.workspace,"fixture"));
    f.open("chapter.tex");assert!(!inputs.stale(&f.runtime.workspace,"fixture"));
    fs::write(f.root.join("output/new.pdf"),b"generated").unwrap();
    fs::create_dir_all(f.root.join("project/.latexide")).unwrap();
    fs::write(f.root.join("project/.latexide/session.json"),b"private").unwrap();
    wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
}
#[test]
fn unopened_mcp_edit_save_and_shared_undo_cannot_refresh_old_input_binding() {
    let mut f=Fixture::new();let inputs=f.capture();f.open("chapter.tex");
    f.edit(1,"New");f.save(2);
    assert!(!f.runtime.workspace.snapshot("chapter.tex").unwrap().dirty);
    assert_eq!(fs::read(f.root.join("project/chapter.tex")).unwrap(),b"\xef\xbb\xbfNew\r\n");
    assert!(inputs.stale(&f.runtime.workspace,"fixture"));
    f.call(Request::Undo);f.save(3);assert!(inputs.stale(&f.runtime.workspace,"fixture"));
    f.call(Request::Redo);assert!(inputs.stale(&f.runtime.workspace,"fixture"));
}
#[test]
fn unopened_edit_undo_aba_is_stale_even_before_any_poll_or_save() {
    let mut f=Fixture::new();let inputs=f.capture();f.open("chapter.tex");
    f.edit(1,"New");f.call(Request::Undo);
    assert!(!f.runtime.workspace.snapshot("chapter.tex").unwrap().dirty);
    assert!(inputs.stale(&f.runtime.workspace,"fixture"));
}
#[test]
fn binary_hidden_added_missing_and_replaced_inputs_are_not_fresh() {
    for action in 0..5 {
        let f=Fixture::new();let inputs=f.capture();let p=f.root.join("project/image.bin");
        match action {
            0=>fs::write(&p,[0,255,3,4]).unwrap(),
            1=>fs::write(f.root.join("project/.hidden.tex"),b"new").unwrap(),
            2=>fs::remove_file(&p).unwrap(),
            3=>{
                let staged=f.root.join("replacement.bin");fs::write(&staged,[0,255,1,2]).unwrap();
                let state=inputs.state.as_ref().unwrap();
                // Pause only at the observer's between-walk boundary: no owned
                // Windows file handle may overlap this fixture's replacement.
                state.pause.store(true,Ordering::Release);wait_flag(&state.paused);
                let replaced=replace_fixture_file_atomically(&staged,&p);
                state.pause.store(false,Ordering::Release);inputs.worker.as_ref().unwrap().thread().unpark();
                replaced.unwrap();
                assert_eq!(fs::read(&p).unwrap(),[0,255,1,2]);
            },
            _=>{fs::create_dir(f.root.join("project/new")).unwrap();}
        }
        wait_stale(&inputs,&f.runtime.workspace);
    }
}
#[test]
fn foreign_workspace_same_root_owner_and_input_scope_refuse_freshness() {
    let f=Fixture::new();let inputs=f.capture();
    let replaced=Workspace::open(f.root.join("project")).unwrap();
    assert!(inputs.stale(&replaced,"fixture"));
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
    wait_stale(&inputs,&f.runtime.workspace);
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),"main.tex").is_err());
    let g=Fixture::new();let inputs=g.capture();
    fs::rename(g.root.join("project"),g.root.join("old-project")).unwrap();
    symlink(g.root.join("old-project"),g.root.join("project")).unwrap();
    wait_stale(&inputs,&g.runtime.workspace);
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

fn wait_stale(inputs:&BuildInputs,workspace:&Workspace) {
    let deadline=Instant::now()+Duration::from_secs(2);
    while !inputs.stale(workspace,"fixture") {
        assert!(Instant::now()<deadline,"owned metadata observer did not report the actual change");
        thread::sleep(Duration::from_millis(5));
    }
}
fn wait_flag(flag:&AtomicBool) {
    let deadline=Instant::now()+Duration::from_secs(1);
    while !flag.load(Ordering::Acquire) {assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
}
#[test]
fn late_foreign_or_older_observations_cannot_restore_stale_and_observer_joins() {
    let f=Fixture::new();let inputs=f.capture();let state=Arc::clone(inputs.state.as_ref().unwrap());
    state.pause.store(true,Ordering::Release);inputs.worker.as_ref().unwrap().thread().unpark();wait_flag(&state.paused);
    state.started.store(100,Ordering::Release);state.stale.store(true,Ordering::Release);
    let foreign=ObservationBinding{operation:"foreign".into(),owner:state.binding.owner.clone()};
    assert!(!state.publish(&foreign,100,true));assert!(!state.publish(&state.binding,99,true));
    assert!(state.publish(&state.binding,100,true));assert!(!state.publish(&state.binding,100,true));
    assert!(inputs.stale(&f.runtime.workspace,"fixture"));
    drop(inputs);assert!(state.finished.load(Ordering::Acquire));
}
#[test]
fn build_retention_follows_admission_fifo_even_when_clock_ids_sort_backwards() {
    let mut f=Fixture::new();let ids=["9","8","7","6","5","4","3","2","1","0"];
    for id in ids {
        let(inputs,admission)=BuildInputs::prepare(&f.runtime.workspace,&f.settings(),"main.tex");
        let reservation=f.runtime.reserve_build_retirement().unwrap();
        drop(f.runtime.remember_build(id.into(),inputs,Vec::new(),reservation).unwrap());
        admission.wait(&AtomicBool::new(false),&f.root.join("project/main.tex"),Instant::now()+Duration::from_secs(2)).unwrap();
    }
    assert_eq!(f.runtime.build_order.iter().map(String::as_str).collect::<Vec<_>>(),ids[2..]);
    assert_eq!(f.runtime.build_inputs.len(),8);assert_eq!(f.runtime.build_revisions.len(),8);
    for id in &ids[2..] {assert!(f.runtime.build_inputs.contains_key(*id));assert!(f.runtime.build_revisions.contains_key(*id));}
    assert!(!f.runtime.build_inputs.contains_key("9"));assert!(!f.runtime.build_revisions.contains_key("8"));
}
#[cfg(unix)]
#[test]
fn status_reads_cached_state_without_hashing_or_waiting_for_paused_observer() {
    let mut f=Fixture::new();let id=f.build();let state=Arc::clone(f.runtime.build_inputs[&id].state.as_ref().unwrap());
    state.pause.store(true,Ordering::Release);f.runtime.build_inputs[&id].worker.as_ref().unwrap().thread().unpark();wait_flag(&state.paused);
    let captures=state.raw_captures.load(Ordering::Acquire);assert_eq!(captures,1);
    let completed=state.completed.load(Ordering::Acquire);
    let(tx,rx)=std::sync::mpsc::channel();
    thread::scope(|scope| {
        let worker=scope.spawn(|| {
            for _ in 0..100 {assert_eq!(f.call(Request::GetOperation{id:id.clone()})["stale"],false);}
            tx.send(()).unwrap();
        });
        let responsive=rx.recv_timeout(Duration::from_secs(1)).is_ok();
        state.pause.store(false,Ordering::Release);
        assert!(responsive,"status waited on a paused observation worker");worker.join().unwrap();
    });
    let deadline=Instant::now()+Duration::from_secs(2);
    while state.completed.load(Ordering::Acquire)<=completed {
        assert!(Instant::now()<deadline,"resumed background observer did not complete a new generation");
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(state.raw_captures.load(Ordering::Acquire),captures,"status or unchanged observation re-read raw inputs");
}
#[cfg(unix)]
fn blocked_admission(f:&mut Fixture,timeout:Duration)->(String,Arc<ObserverState>) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(f.root.join("compiler"),"#!/bin/sh\nprintf started > compiler-started\nexit 1\n").unwrap();
    fs::set_permissions(f.root.join("compiler"),fs::Permissions::from_mode(0o700)).unwrap();
    let mut settings=f.settings();settings.timeout=timeout;f.runtime.compiler=Some(settings);
    f.runtime.test_pause_build_observer=true;
    let id=f.call(Request::RequestBuild{main_file:"main.tex".into()})["id"].as_str().unwrap().to_owned();
    let state=Arc::clone(f.runtime.build_inputs[&id].state.as_ref().unwrap());wait_flag(&state.paused);
    assert_eq!(f.call(Request::GetOperation{id:id.clone()})["state"],"queued");
    assert_eq!(f.call(Request::GetOperation{id:id.clone()})["stale"],true);
    assert!(!f.root.join("project/compiler-started").exists());(id,state)
}
#[cfg(unix)]
#[test]
fn pending_admission_does_not_block_status_or_cancel_and_never_starts_compiler() {
    let mut f=Fixture::new();let(id,state)=blocked_admission(&mut f,Duration::from_secs(2));
    f.call(Request::CancelBuild{id:id.clone()});let deadline=Instant::now()+Duration::from_secs(1);
    loop {
        let status=f.call(Request::GetOperation{id:id.clone()});
        if status["state"]=="cancelled" {break;}
        assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(5));
    }
    wait_flag(&state.finished);assert!(!state.ready.load(Ordering::Acquire));
    assert!(!f.root.join("project/compiler-started").exists());
}
#[cfg(unix)]
#[test]
fn input_admission_uses_existing_build_deadline_and_cannot_launch_after_timeout() {
    let mut f=Fixture::new();let(id,state)=blocked_admission(&mut f,Duration::from_secs(2));
    let deadline=Instant::now()+Duration::from_secs(3);
    loop {
        let status=f.call(Request::GetOperation{id:id.clone()});
        if status["state"]=="timed_out" {break;}
        assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(5));
    }
    wait_flag(&state.finished);assert!(!state.ready.load(Ordering::Acquire));
    assert!(!f.root.join("project/compiler-started").exists());
}


#[cfg(unix)]
#[test]
fn configured_output_cache_alias_roles_admit_but_retarget_or_other_links_refuse() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let out=f.root.join("actual-output");let cache=f.root.join("actual-cache");
    fs::create_dir(&out).unwrap();fs::create_dir(&cache).unwrap();
    let output_alias=f.root.join("project/output-alias");let cache_alias=f.root.join("project/cache-alias");
    symlink(&out,&output_alias).unwrap();symlink(&cache,&cache_alias).unwrap();
    let mut settings=f.settings();settings.output=output_alias.join("nested");settings.cache=cache_alias.clone();
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    assert!(!inputs.stale(&f.runtime.workspace,"fixture"));
    fs::write(out.join("nested/generated.pdf"),b"generated").unwrap();
    wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
    let source_alias=f.root.join("project/source-alias");symlink(f.root.join("project/chapter.tex"),&source_alias).unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
    fs::remove_file(&source_alias).unwrap();
    let after=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    fs::remove_file(&cache_alias).unwrap();symlink(&out,&cache_alias).unwrap();
    wait_stale(&after,&f.runtime.workspace);
    // A fresh admitted fixture prevents the earlier cache retarget from
    // masking the independent same-target output-alias replacement guard.
    let same=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    let replacement=f.root.join("replacement-output-alias");symlink(&out,&replacement).unwrap();
    fs::rename(&replacement,&output_alias).unwrap(); // same filesystem, no missing-name interval
    wait_stale(&same,&f.runtime.workspace);
}

fn wait_fresh_observation_after_write(inputs:&BuildInputs,workspace:&Workspace,operation:&str) {
    let state=inputs.state.as_ref().unwrap();let before=state.started.load(Ordering::Acquire);
    inputs.worker.as_ref().unwrap().thread().unpark();let deadline=Instant::now()+Duration::from_secs(2);
    while state.completed.load(Ordering::Acquire)<=before {
        assert!(!state.stale.load(Ordering::Acquire),"generated/private write invalidated admitted sources");
        assert!(Instant::now()<deadline,"no observation started after the generated write");
        thread::sleep(Duration::from_millis(1));
    }
    assert!(!inputs.stale(workspace,operation),"generated/private write changed input freshness");
}

#[test]
fn shared_dispatch_releases_authoritative_lock_before_retired_observer_join() {
    for origin in ["user","agent"] {
        let f=Fixture::new();let shared=Arc::new(std::sync::Mutex::new(Runtime::new(Workspace::open(f.root.join("project")).unwrap())));
        let observed=Arc::new(AtomicBool::new(false));let weak=Arc::downgrade(&shared);
        let(entered_tx,entered_rx)=std::sync::mpsc::channel();let(release_tx,release_rx)=std::sync::mpsc::channel();
        let mut entered_tx=Some(entered_tx);let mut release_rx=Some(release_rx);let mut first_state=None;
        {
            let mut runtime=shared.lock().unwrap();
            for index in 0..9 {
                let reservation=runtime.reserve_build_retirement().unwrap();
                let(mut inputs,admission)=BuildInputs::prepare(&runtime.workspace,&f.settings(),"main.tex");
                if index==0 {
                    let weak=weak.clone();let observed=Arc::clone(&observed);let entered=entered_tx.take().unwrap();let release=release_rx.take().unwrap();
                    inputs.retirement_probe=Some(Box::new(move|| {
                        // Report to the explicit test assertion; never panic
                        // from Drop while an earlier assertion is unwinding.
                        let unlocked=weak.upgrade().is_some_and(|runtime|runtime.try_lock().is_ok());
                        observed.store(unlocked,Ordering::Release);let _=entered.send(());
                        if release.recv_timeout(Duration::from_secs(3)).is_err(){observed.store(false,Ordering::Release);}
                    }));
                }
                let retired=runtime.remember_build(index.to_string(),inputs,Vec::new(),reservation).unwrap();runtime.retired_build_inputs.extend(retired);
                admission.wait(&AtomicBool::new(false),&f.root.join("project/main.tex"),Instant::now()+Duration::from_secs(2)).unwrap();
                if index==0 {first_state=Some(Arc::clone(runtime.build_inputs["0"].state.as_ref().unwrap()));}
            }
            assert_eq!(runtime.build_order.len(),8);assert_eq!(runtime.retired_build_inputs.len(),1);
            assert_eq!(runtime.build_inputs.len(),8);assert_eq!(runtime.build_revisions.len(),8);assert!(!observed.load(Ordering::Acquire));
        }
        let(call_tx,call_rx)=std::sync::mpsc::channel();let caller=Arc::clone(&shared);
        let worker=thread::spawn(move||{let reply=Runtime::dispatch_locked(caller.lock().unwrap(),Request::WorkspaceInfo,origin);call_tx.send(reply.ok).unwrap();});
        let entered=entered_rx.recv_timeout(Duration::from_secs(1)).is_ok();
        let returned=call_rx.recv_timeout(Duration::from_secs(1)).ok();
        // Release even a failed counterexample before asserting, so its known
        // own threads are joined rather than left behind by the test harness.
        let released=release_tx.send(()).is_ok();worker.join().unwrap();
        assert!(released && entered && returned==Some(true),"request waited for background cleanup");assert!(observed.load(Ordering::Acquire));
        let deadline=Instant::now()+Duration::from_secs(2);
        while shared.lock().unwrap().retirement_queue.pending()!=0 {assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
        assert!(first_state.unwrap().finished.load(Ordering::Acquire));assert!(shared.lock().unwrap().retired_build_inputs.is_empty());
    }
}

#[test]
fn retirement_capacity_is_reserved_and_refuses_unbounded_cleanup() {
    let queue=RetirementQueue::new();let mut permits=Vec::new();
    for _ in 0..RETIREMENT_LIMIT {permits.push(queue.reserve().unwrap());}
    assert_eq!(queue.pending(),RETIREMENT_LIMIT);assert_eq!(queue.reserve().err().unwrap().code,"build_cleanup_busy");
    drop(permits.pop());let replacement=queue.reserve().unwrap();assert_eq!(queue.pending(),RETIREMENT_LIMIT);
    drop(replacement);drop(permits);assert_eq!(queue.pending(),0);
}

#[cfg(unix)]
#[test]
fn excluded_main_route_refuses_before_resolving_an_ordinary_source() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();fs::create_dir(f.root.join("project/.latexide")).unwrap();
    symlink("../main.tex",f.root.join("project/.latexide/main.tex")).unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),".latexide/main.tex").is_err());
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),".latexide/../main.tex").is_err());
    // On equivalent-name filesystems this reaches the same private directory;
    // case-sensitive hosts instead verify ordinary missing-route refusal.
    assert!(BuildInputs::capture(&f.runtime.workspace,&f.settings(),".LaTeXiDe/main.tex").is_err());
    let admitted=f.capture();assert!(!admitted.stale(&f.runtime.workspace,"fixture"));
}

#[cfg(unix)]
#[test]
fn unsuccessful_compiler_outcomes_stop_the_observer_but_success_keeps_it() {
    use std::os::unix::fs::PermissionsExt;
    for code in [7,0] {
        let mut f=Fixture::new();fs::write(f.root.join("compiler"),format!("#!/bin/sh\nexit {code}\n")).unwrap();
        fs::set_permissions(f.root.join("compiler"),fs::Permissions::from_mode(0o700)).unwrap();f.runtime.compiler=Some(f.settings());
        let id=f.call(Request::RequestBuild{main_file:"main.tex".into()})["id"].as_str().unwrap().to_owned();
        let state=Arc::clone(f.runtime.build_inputs[&id].state.as_ref().unwrap());let deadline=Instant::now()+Duration::from_secs(2);
        loop {let result=f.call(Request::GetOperation{id:id.clone()});if result["state"]=="failed" {
            assert_eq!(result["exit_code"],code,"fixture must reach the compiler");
            assert!(state.ready.load(Ordering::Acquire),"fixture must pass input admission");
            break;
        }assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
        wait_flag(&state.finished);assert!(state.stop.load(Ordering::Acquire));assert!(f.runtime.build_inputs[&id].stale(&f.runtime.workspace,&id));
    }
    let mut f=Fixture::new();let id=f.build();let state=f.runtime.build_inputs[&id].state.as_ref().unwrap();
    assert!(!state.stop.load(Ordering::Acquire));assert!(!state.finished.load(Ordering::Acquire));
}


#[test]
fn cleanup_shutdown_predicate_is_serialized_with_wait_and_drains_owned_queue() {
    let queue=RetirementQueue::new();let state=Arc::clone(&queue.state);
    let guard=state.queue.lock().unwrap();
    let(started_tx,started_rx)=std::sync::mpsc::channel();let(done_tx,done_rx)=std::sync::mpsc::channel();
    let closer=thread::spawn(move||{started_tx.send(()).unwrap();drop(queue);done_tx.send(()).unwrap();});
    started_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let blocked=done_rx.recv_timeout(Duration::from_millis(100)).is_err();
    let unchanged=!state.closing.load(Ordering::Acquire);drop(guard);
    let finished=done_rx.recv_timeout(Duration::from_secs(2)).is_ok();
    if !finished {
        // Rescue even the old lost-notify counterexample before assertion so
        // the fixture never abandons its own joinable thread.
        {let _guard=state.queue.lock().unwrap();state.closing.store(true,Ordering::Release);}
        state.wake.notify_all();done_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    }
    closer.join().unwrap();assert!(blocked && unchanged && finished);
    assert!(state.closing.load(Ordering::Acquire));assert!(!state.available.load(Ordering::Acquire));
    let f=Fixture::new();let queue=RetirementQueue::new();let drained=Arc::new(AtomicU64::new(0));
    for _ in 0..2 {
        let mut input=f.capture();let drained=Arc::clone(&drained);
        input.retirement_probe=Some(Box::new(move||{drained.fetch_add(1,Ordering::AcqRel);}));
        queue.sender().enqueue(RetiredInputs::new(input,queue.reserve().unwrap()));
    }
    drop(queue);assert_eq!(drained.load(Ordering::Acquire),2);
}

#[test]
fn expired_absolute_admission_refuses_even_an_already_successful_capture() {
    let f=Fixture::new();let expected=f.root.join("project/main.tex");
    for expired in [true,false] {
        let(tx,receiver)=std::sync::mpsc::sync_channel(1);let stop=Arc::new(AtomicBool::new(false));
        tx.send(Ok(expected.clone())).unwrap();drop(tx);
        let admission=Admission{receiver,stop:Arc::clone(&stop),stale:Arc::new(AtomicBool::new(false))};
        let deadline=if expired {Instant::now()} else {Instant::now()+Duration::from_secs(1)};
        let result=admission.wait(&AtomicBool::new(false),&expected,deadline);
        if expired {assert_eq!(result.err().unwrap().code,"build_input_timeout");assert!(stop.load(Ordering::Acquire));}
        else {assert!(result.is_ok());assert!(!stop.load(Ordering::Acquire));}
    }
}


#[cfg(unix)]
#[test]
fn external_configured_alias_identity_is_observed_without_exempting_source_links() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let out=f.root.join("outside-output");fs::create_dir(&out).unwrap();
    let alias=f.root.join("outside-alias");symlink(&out,&alias).unwrap();
    let mut settings=f.settings();settings.output=alias.clone();
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    fs::write(out.join("generated.pdf"),b"generated").unwrap();wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
    let replacement=f.root.join("replacement-outside-alias");symlink(&out,&replacement).unwrap();
    fs::rename(replacement,&alias).unwrap();wait_stale(&inputs,&f.runtime.workspace);
    symlink(f.root.join("project/chapter.tex"),f.root.join("project/unrelated-source-link")).unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
}

#[cfg(unix)]
#[test]
fn selected_main_mismatch_refuses_regular_replacement_before_admission() {
    use std::os::unix::fs::{symlink,PermissionsExt};
    let mut f=Fixture::new();let compiler=f.root.join("compiler");
    fs::write(&compiler,"#!/bin/sh\nprintf launched > should-not-launch\n").unwrap();
    fs::set_permissions(&compiler,fs::Permissions::from_mode(0o700)).unwrap();
    let project=f.root.join("project");let draft=project.join("draft.tex");fs::write(&draft,b"draft").unwrap();
    fs::remove_file(project.join("main.tex")).unwrap();symlink("draft.tex",project.join("main.tex")).unwrap();
    let settings=f.settings();let(inputs,admission)=BuildInputs::prepare(&f.runtime.workspace,&settings,"main.tex");
    let(tx,rx)=std::sync::mpsc::channel();
    let id=f.runtime.supervisor.start_with_preflight_and_terminal(latexide_build::BuildRequest{root:project.clone(),main_file:"main.tex".into(),compiler_path:compiler,cache_directory:settings.cache,output_directory:settings.output,timeout:settings.timeout,backend:settings.backend},move|cancel,source,deadline|{tx.send(source.to_owned()).unwrap();admission.wait(cancel,source,deadline)},|_|{}).unwrap();
    assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(),draft);
    let replacement=f.root.join("replacement-main");fs::write(&replacement,b"regular main").unwrap();fs::rename(replacement,project.join("main.tex")).unwrap();
    f.runtime.register_started_build(id.clone(),inputs,Vec::new(),None).unwrap();
    let deadline=Instant::now()+Duration::from_secs(2);
    loop {let status=f.runtime.supervisor.status(&id).unwrap();if status.state.is_terminal(){assert_eq!(status.state,latexide_build::BuildState::Failed);assert!(status.log.contains("build_inputs_unavailable"));break;}assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
    assert!(!project.join("should-not-launch").exists());
}

#[cfg(unix)]
#[test]
fn refused_observer_registration_preserves_all_previous_operation_statuses() {
    let mut f=Fixture::new();let mut old=Vec::new();for _ in 0..8 {old.push(f.build());}
    let settings=f.settings();let prebound=f.capture();let retirement=f.runtime.reserve_build_retirement().unwrap();
    let id=f.runtime.supervisor.start_with_preflight_and_terminal(latexide_build::BuildRequest{root:f.root.join("project"),main_file:"main.tex".into(),compiler_path:settings.path,cache_directory:settings.cache,output_directory:settings.output,timeout:settings.timeout,backend:settings.backend},|_,_,_|Err(refusal()),|_|{}).unwrap();
    // A real bind refusal on an already-bound observer exercises the same host
    // rollback as OS observer-spawn failure, without exhausting OS resources.
    assert!(f.runtime.register_started_build(id.clone(),prebound,Vec::new(),retirement).is_err());
    assert!(f.runtime.supervisor.status(&id).is_none());assert_eq!(f.runtime.build_order.len(),8);
    for operation in &old {assert!(f.runtime.supervisor.status(operation).is_some());assert!(f.runtime.operation(operation).is_ok());}
    assert_eq!(f.runtime.build_order.iter().cloned().collect::<Vec<_>>(),old);
    assert_eq!(f.runtime.retirement_queue.pending(),0);
}


#[test]
fn configured_route_queries_use_complete_named_ancestors() {
    #[cfg(windows)] {
        let routes=declared_route_entries(Path::new(r"\\?\C:\owned\output")).unwrap();
        assert_eq!(routes,vec![PathBuf::from(r"\\?\C:\owned"),PathBuf::from(r"\\?\C:\owned\output")]);
        let unc=declared_route_entries(Path::new(r"\\?\UNC\server\share\owned\output")).unwrap();
        assert_eq!(unc,vec![PathBuf::from(r"\\?\UNC\server\share\owned"),PathBuf::from(r"\\?\UNC\server\share\owned\output")]);
    }
    #[cfg(unix)] {
        assert_eq!(declared_route_entries(Path::new("/owned/output")).unwrap(),vec![PathBuf::from("/owned"),PathBuf::from("/owned/output")]);
    }
    let f=Fixture::new();let settings=f.settings();fs::create_dir(&settings.output).unwrap();
    let entries=declared_route_entries(&settings.output).unwrap();assert_eq!(entries.last(),Some(&settings.output));
    for path in &entries {assert!(path.is_absolute() && path.file_name().is_some());assert!(path_metadata(path).is_ok(),"invalid named query {path:?}");}
    let capture=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();assert!(!capture.stale(&f.runtime.workspace,"fixture"));
}


#[test]
fn private_directory_exclusion_follows_entry_identity_without_casefolding_sources() {
    let f=Fixture::with_private_spelling(Some(".LaTeXiDe"));let project=f.root.join("project");
    let alternate=project.join(".LaTeXiDe");let normal=project.join(".latexide");fs::create_dir_all(&normal).unwrap();
    let equivalent=same_entry(&path_metadata(&alternate).unwrap(),&alternate,&path_metadata(&normal).unwrap(),&normal).unwrap();
    let inputs=f.capture();fs::write(alternate.join("private-or-source"),b"new").unwrap();
    if equivalent {wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");assert!(!inputs.stale(&f.runtime.workspace,"fixture"));}
    else {wait_stale(&inputs,&f.runtime.workspace);}
}

#[cfg(unix)]
#[test]
fn configured_route_entering_below_root_binds_only_its_actual_local_entry() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let project=f.root.join("project");let sub=project.join("sub");let out=f.root.join("nested-output");
    fs::create_dir(&sub).unwrap();fs::create_dir(&out).unwrap();let entry=f.root.join("outside-entry");symlink(&sub,&entry).unwrap();symlink(&out,sub.join("out")).unwrap();
    let mut settings=f.settings();settings.output=entry.join("out");let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    fs::write(out.join("generated.pdf"),b"generated").unwrap();wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
    symlink(&out,sub.join("unrelated")).unwrap();assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());fs::remove_file(sub.join("unrelated")).unwrap();
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();let replacement=f.root.join("entry-replacement");symlink(&sub,&replacement).unwrap();fs::rename(replacement,&entry).unwrap();wait_stale(&inputs,&f.runtime.workspace);
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();let replacement=f.root.join("out-replacement");symlink(&out,&replacement).unwrap();fs::rename(replacement,sub.join("out")).unwrap();wait_stale(&inputs,&f.runtime.workspace);
}

#[cfg(unix)]
#[test]
fn configured_alias_uses_on_disk_name_without_granting_same_target_links() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let project=f.root.join("project");let out=f.root.join("case-output");fs::create_dir(&out).unwrap();
    let actual=project.join("Generated");let supplied=project.join("generated");symlink(&out,&actual).unwrap();
    let mut settings=f.settings();settings.output=supplied.clone();
    if path_metadata(&supplied).is_ok() {
        let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();fs::write(out.join("generated.pdf"),b"generated").unwrap();wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
        symlink(&out,project.join("other-link")).unwrap();assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());fs::remove_file(project.join("other-link")).unwrap();
        let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();let replacement=f.root.join("case-replacement");symlink(&out,&replacement).unwrap();fs::rename(replacement,&actual).unwrap();wait_stale(&inputs,&f.runtime.workspace);
    } else {
        assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
        settings.output=actual;let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
        fs::write(supplied.join("ordinary-source"),b"new").unwrap();wait_stale(&inputs,&f.runtime.workspace);
    }
}


fn replace_fixture_file_atomically(staged:&Path,destination:&Path)->std::io::Result<()> {
    #[cfg(unix)] {return fs::rename(staged,destination);}
    #[cfg(windows)] {
        use std::os::windows::ffi::OsStrExt;
        #[link(name="kernel32")]
        unsafe extern "system" {fn MoveFileExW(from:*const u16,to:*const u16,flags:u32)->i32;}
        let from:Vec<u16>=staged.as_os_str().encode_wide().chain(Some(0)).collect();
        let to:Vec<u16>=destination.as_os_str().encode_wide().chain(Some(0)).collect();
        // Same-volume owned regular files; REPLACE_EXISTING keeps the pathname present.
        if unsafe {MoveFileExW(from.as_ptr(),to.as_ptr(),1)}==0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(unix)]
#[test]
fn external_output_parent_needs_traversal_not_directory_listing() {
    use std::os::unix::fs::PermissionsExt;
    let f=Fixture::new();let parent=f.root.join("external-parent");let output=parent.join("output");
    fs::create_dir_all(&output).unwrap();let mut settings=f.settings();settings.output=output.clone();
    fs::set_permissions(&parent,fs::Permissions::from_mode(0o300)).unwrap();
    let listing_refused=fs::read_dir(&parent).is_err();
    let can_write=fs::write(output.join("own-output-probe"),b"owned").is_ok();
    let result=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex");
    fs::set_permissions(&parent,fs::Permissions::from_mode(0o700)).unwrap();
    assert!(listing_refused && can_write,"the own fixture must expose traversal without listing");
    assert!(result.is_ok(),"external parent listing must not be required: {:?}",result.as_ref().err());
    let inputs=result.unwrap();assert!(!inputs.stale(&f.runtime.workspace,"fixture"));
    // The accessible project-local exclusion path remains a separate required case.
    drop(inputs);settings.output=f.root.join("project/generated");fs::create_dir(&settings.output).unwrap();
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    fs::write(settings.output.join("new.pdf"),b"generated").unwrap();
    wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
}

#[test]
fn external_volume_root_does_not_require_a_named_entry() {
    let f=Fixture::new();let root=f.root.join("project");
    let anchor=f.root.ancestors().last().unwrap();
    // No directory is created at the anchor: only the existing destination identity is read.
    let identity=directory_identity(&path_metadata(anchor).unwrap(),anchor).unwrap();
    assert!(!identity.is_empty() && anchor.parent().is_none());
    assert!(matches!(configured_local_entry(anchor,&root,&AtomicBool::new(false),MAX_ENTRIES),Ok(None)));
    #[cfg(windows)] {
        // Parser/role controls only; no I/O to an unowned drive or network share.
        for anchor in [r"D:\",r"\\?\D:\",r"\\server\share\"] {
            assert!(matches!(configured_local_entry(Path::new(anchor),&root,&AtomicBool::new(false),MAX_ENTRIES),Ok(None)));
        }
    }
}

#[test]
fn pre_cancelled_admission_starts_no_filesystem_setup() {
    let f=Fixture::new();let settings=f.settings();
    let (mut value,admission)=BuildInputs::prepare(&f.runtime.workspace,&settings,"main.tex");
    value.pause_on_bind=true;value.bind("pre-cancelled").unwrap();
    let state=Arc::clone(value.state.as_ref().unwrap());wait_flag(&state.paused);
    value.signal_stop();wait_flag(&state.finished);
    assert!(admission.receiver.recv_timeout(Duration::from_secs(1)).unwrap().is_err());
    assert!(!state.ready.load(Ordering::Acquire));assert_eq!(state.raw_captures.load(Ordering::Acquire),0);
    assert!(!settings.output.exists() && !settings.cache.exists(),"cancelled worker started filesystem setup");
    drop(value);
    let stop=AtomicBool::new(true);let captures=AtomicU64::new(0);
    assert!(capture_domain(f.runtime.workspace.root(),&settings.output,&settings.cache,"main.tex",&stop,&captures).is_err());
    assert!(!settings.output.exists() && !settings.cache.exists(),"cancelled direct admission started setup");
}


#[test]
fn source_quota_excludes_private_roles_and_rejects_an_extra_source() {
    // Exact production policy: 10000 source entries plus authorized excluded
    // roles fit; the 10001st source and excess enumeration both refuse.
    let mut exact=EntryBudget::<MAX_ENTRIES>::new(2).unwrap();
    for _ in 0..10_000 {exact.scanned_entry().unwrap();exact.source_entry().unwrap();}
    exact.scanned_entry().unwrap();exact.scanned_entry().unwrap();
    assert!(exact.scanned_entry().is_err());
    let mut extra_source=EntryBudget::<MAX_ENTRIES>::new(2).unwrap();
    for _ in 0..10_000 {extra_source.scanned_entry().unwrap();extra_source.source_entry().unwrap();}
    extra_source.scanned_entry().unwrap();assert!(extra_source.source_entry().is_err());
    let f=Fixture::new();let settings=f.settings();let stop=AtomicBool::new(false);let captures=AtomicU64::new(0);
    let (excluded,_,_)=capture_domain(f.runtime.workspace.root(),&settings.output,&settings.cache,"main.tex",&stop,&captures).unwrap();
    fs::create_dir_all(f.root.join("project/.git")).unwrap();fs::create_dir_all(f.root.join("project/.latexide")).unwrap();
    // Same production walks at a smaller compile-time boundary, without ten
    // thousand physical files or a timing-dependent large filesystem test.
    let admitted=observe_with_limit::<3>(f.runtime.workspace.root(),&excluded,&stop,&captures);
    assert!(admitted.is_ok(),"excluded entries consumed the source quota: {:?}",admitted.as_ref().err());
    let admitted=admitted.unwrap();assert_eq!(admitted.files.len(),3);
    assert!(metadata_with_limit::<3>(f.runtime.workspace.root(),&excluded,&admitted,&stop).unwrap());
    fs::write(f.root.join("project/fourth"),b"").unwrap();
    assert!(observe_with_limit::<3>(f.runtime.workspace.root(),&excluded,&stop,&captures).is_err());
    let four=observe_with_limit::<4>(f.runtime.workspace.root(),&excluded,&stop,&captures).unwrap();
    assert_eq!(four.files.len(),4);
    assert!(metadata_with_limit::<4>(f.runtime.workspace.root(),&excluded,&four,&stop).unwrap());
    let quota=metadata_with_limit::<3>(f.runtime.workspace.root(),&excluded,&four,&stop).unwrap_err();
    assert_eq!(quota.code,"build_inputs_unavailable");
}

#[test]
fn pending_host_registration_is_hidden_from_normal_supervisor_latest() {
    use latexide_build::{Backend,BuildRequest,BuildSupervisor};
    let f=Fixture::new();let compiler=f.root.join("never-launched-compiler");
    fs::write(&compiler,b"sentinel only: every preflight must refuse before launch").unwrap();
    let request=BuildRequest{root:f.root.join("project"),main_file:"main.tex".into(),compiler_path:compiler,
        cache_directory:f.root.join("cache"),output_directory:f.root.join("output"),timeout:Duration::from_secs(2),backend:Backend::Tectonic};
    let refuse=|_:&AtomicBool,_:&Path,_:Instant|Err(latexide_core::CoreError::new("fixture_preflight","owned refusal before compiler"));
    let mut supervisor=BuildSupervisor::new();
    let id=supervisor.start_with_preflight_and_terminal(request.clone(),refuse,|_|{}).unwrap();
    let hidden=supervisor.latest().is_none();supervisor.finish_registration(&id,false).unwrap();
    assert!(hidden,"latest exposed a private pending registration");assert!(supervisor.latest().is_none());
    let committed=supervisor.start_with_preflight(request.clone(),|_,_|Err(latexide_core::CoreError::new("fixture_preflight","owned refusal"))).unwrap();
    let deadline=Instant::now()+Duration::from_secs(1);
    while !supervisor.status(&committed).unwrap().state.is_terminal() {assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
    let id=supervisor.start_with_preflight_and_terminal(request.clone(),refuse,|_|{}).unwrap();
    let before=supervisor.latest().unwrap().id;supervisor.finish_registration(&id,false).unwrap();
    assert_eq!(before,committed);assert_eq!(supervisor.latest().unwrap().id,committed);
    let id=supervisor.start_with_preflight_and_terminal(request,refuse,|_|{}).unwrap();
    supervisor.finish_registration(&id,true).unwrap();assert_eq!(supervisor.latest().unwrap().id,id);
}


#[cfg(windows)]
#[test]
fn windows_metadata_admission_needs_attributes_not_directory_listing() {
    use std::{ffi::c_void,os::windows::ffi::OsStrExt};
    #[link(name="advapi32")]
    unsafe extern "system" {
        fn GetFileSecurityW(path:*const u16,information:u32,descriptor:*mut c_void,length:u32,needed:*mut u32)->i32;
        fn SetFileSecurityW(path:*const u16,information:u32,descriptor:*const c_void)->i32;
        fn GetSecurityDescriptorControl(descriptor:*const c_void,control:*mut u16,revision:*mut u32)->i32;
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(text:*const u16,revision:u32,descriptor:*mut *mut c_void,size:*mut u32)->i32;
    }
    #[link(name="kernel32")]
    unsafe extern "system" {fn LocalFree(memory:*mut c_void)->*mut c_void;}
    struct OwnDacl {path:Vec<u16>,original:Vec<u64>,information:u32,armed:bool}
    impl OwnDacl {
        fn restore(&mut self)->bool {
            self.armed=false;
            unsafe {SetFileSecurityW(self.path.as_ptr(),self.information,self.original.as_ptr().cast())!=0}
        }
    }
    impl Drop for OwnDacl {
        fn drop(&mut self) {
            if self.armed && !self.restore() {eprintln!("own fixture DACL restoration failed: {}",std::io::Error::last_os_error());}
        }
    }
    let f=Fixture::new();let parent=f.root.join("attribute-parent");let output=parent.join("output");
    fs::create_dir_all(&output).unwrap();
    let path:Vec<u16>=parent.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut needed=0;
    unsafe {GetFileSecurityW(path.as_ptr(),4,std::ptr::null_mut(),0,&mut needed);}
    assert!(needed>0);
    let mut original=vec![0u64;(needed as usize+7)/8];
    assert_ne!(unsafe {GetFileSecurityW(path.as_ptr(),4,original.as_mut_ptr().cast(),needed,&mut needed)},0,"{}",std::io::Error::last_os_error());
    let(mut control,mut revision)=(0u16,0u32);
    assert_ne!(unsafe {GetSecurityDescriptorControl(original.as_ptr().cast(),&mut control,&mut revision)},0);
    let information=4|if control&0x1000!=0 {0x80000000} else {0x20000000};
    let mut guard=OwnDacl{path,original,information,armed:false};
    // Deny only this directory's listing to Everyone; the existing owner
    // retains other rights. No child inheritance, token query or global ACL.
    let text:Vec<u16>=std::ffi::OsStr::new("D:P(D;;0x1;;;WD)(A;;FA;;;OW)").encode_wide().chain(Some(0)).collect();
    let mut descriptor=std::ptr::null_mut();
    assert_ne!(unsafe {ConvertStringSecurityDescriptorToSecurityDescriptorW(text.as_ptr(),1,&mut descriptor,std::ptr::null_mut())},0);
    let applied=unsafe {SetFileSecurityW(guard.path.as_ptr(),4|0x80000000,descriptor)};
    unsafe {LocalFree(descriptor);}
    assert_ne!(applied,0,"{}",std::io::Error::last_os_error());guard.armed=true;
    let listing_refused=match fs::read_dir(&parent) {Err(_)=>true,Ok(mut entries)=>matches!(entries.next(),Some(Err(_)))};
    let can_write=fs::write(output.join("own-output-probe"),b"owned").is_ok();
    let attributes=path_metadata(&parent).and_then(|m|directory_identity(&m,&parent));
    let mut settings=f.settings();settings.output=output;
    let admitted=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex");
    assert!(guard.restore(),"own fixture DACL restoration failed: {}",std::io::Error::last_os_error());
    assert!(listing_refused && can_write,"the own fixture must deny listing while preserving traversal/write");
    assert!(attributes.is_ok(),"metadata-only access unexpectedly required listing: {attributes:?}");
    assert!(admitted.is_ok(),"configured external ancestor refused: {:?}",admitted.as_ref().err());
    assert!(!admitted.unwrap().stale(&f.runtime.workspace,"fixture"));
}


#[test]
fn completed_capture_changed_before_ready_refuses_admission() {
    let f=Fixture::new();let settings=f.settings();
    let (mut value,admission)=BuildInputs::prepare(&f.runtime.workspace,&settings,"main.tex");
    value.pause_before_ready=true;value.bind("completed-capture").unwrap();
    let state=Arc::clone(value.state.as_ref().unwrap());wait_flag(&state.paused);
    assert_eq!(state.raw_captures.load(Ordering::Acquire),1);
    fs::write(f.root.join("project/chapter.tex"),b"changed after complete raw capture").unwrap();
    state.pause.store(false,Ordering::Release);value.worker.as_ref().unwrap().thread().unpark();
    let result=admission.wait(&AtomicBool::new(false),&f.root.join("project/main.tex"),Instant::now()+Duration::from_secs(2));
    wait_flag(&state.finished);let ready=state.ready.load(Ordering::Acquire);drop(value);
    assert!(result.is_err(),"changed completed capture was admitted before the first metadata observation");
    assert_eq!(result.unwrap_err().code,"build_inputs_unavailable");assert!(!ready);
    let fresh=Fixture::new();let current=fresh.capture();
    assert!(current.state.as_ref().unwrap().ready.load(Ordering::Acquire));
    assert!(!current.stale(&fresh.runtime.workspace,"fixture"));
}

#[cfg(unix)]
#[test]
fn configured_route_binds_links_reached_through_another_links_target() {
    use std::os::unix::fs::symlink;
    let f=Fixture::new();let project=f.root.join("project");let actual=f.root.join("actual-output");
    fs::create_dir(&actual).unwrap();let local=project.join("generated");let outside=f.root.join("outside-output");
    symlink(&actual,&local).unwrap();symlink(&local,&outside).unwrap();
    let mut settings=f.settings();settings.output=outside.clone();
    let result=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex");
    assert!(result.is_ok(),"configured link target chain was treated as unrelated source: {:?}",result.as_ref().err());
    let inputs=result.unwrap();fs::write(actual.join("generated.pdf"),b"own generated output").unwrap();
    wait_fresh_observation_after_write(&inputs,&f.runtime.workspace,"fixture");
    // A caller-supplied trailing separator must still bind the link node, not
    // turn its no-follow metadata query into an implicit target-directory query.
    settings.output=outside.join("");
    let trailing=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    assert!(!trailing.stale(&f.runtime.workspace,"fixture"));drop(trailing);
    settings.output=outside.clone();
    let sibling=project.join("unrelated");symlink(&actual,&sibling).unwrap();
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
    fs::remove_file(sibling).unwrap();drop(inputs);
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    let replacement=f.root.join("local-link-replacement");symlink(&actual,&replacement).unwrap();
    fs::rename(replacement,&local).unwrap();wait_stale(&inputs,&f.runtime.workspace);drop(inputs);
    let cycle_a=f.root.join("cycle-a");let cycle_b=f.root.join("cycle-b");
    symlink(&cycle_b,&cycle_a).unwrap();symlink(&cycle_a,&cycle_b).unwrap();settings.output=cycle_a;
    assert!(BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").is_err());
}


#[test]
fn queued_admission_refuses_an_already_invalidated_capture() {
    let f=Fixture::new();let settings=f.settings();
    let (mut value,admission)=BuildInputs::prepare(&f.runtime.workspace,&settings,"main.tex");
    value.bind("queued-invalidated").unwrap();let state=Arc::clone(value.state.as_ref().unwrap());
    wait_flag(&state.ready);
    fs::write(f.root.join("project/chapter.tex"),b"changed while ready result was queued").unwrap();
    wait_flag(&state.stale);wait_flag(&state.finished);
    let result=admission.wait(&AtomicBool::new(false),&f.root.join("project/main.tex"),Instant::now()+Duration::from_secs(2));
    drop(value);
    assert!(result.is_err(),"already invalidated queued admission was accepted");
    assert_eq!(result.unwrap_err().code,"build_inputs_unavailable");
    let good=Fixture::new();let settings=good.settings();
    let(mut value,admission)=BuildInputs::prepare(&good.runtime.workspace,&settings,"main.tex");
    value.bind("queued-unchanged").unwrap();wait_flag(&value.state.as_ref().unwrap().ready);
    admission.wait(&AtomicBool::new(false),&good.root.join("project/main.tex"),Instant::now()+Duration::from_secs(2)).unwrap();
}

#[test]
fn first_open_clean_generated_revision_does_not_invalidate_admitted_sources() {
    let mut f=Fixture::new();let mut settings=f.settings();settings.output=f.root.join("project/generated");
    let inputs=BuildInputs::capture(&f.runtime.workspace,&settings,"main.tex").unwrap();
    fs::write(settings.output.join("notes.tex"),b"Old").unwrap();
    f.call(Request::OpenDocument{path:"generated/notes.tex".into()});
    f.call(Request::ApplyEdits{document_id:"generated/notes.tex".into(),expected_revision:1,
        edits:vec![TextEdit{start:Position{line:0,character:0},end:Position{line:0,character:3},text:"New".into()}]});
    f.call(Request::SaveDocument{document_id:"generated/notes.tex".into(),expected_revision:2});
    let info=f.runtime.workspace.snapshot("generated/notes.tex").unwrap();assert_eq!(info.revision,2);assert!(!info.dirty);
    let stale=inputs.stale(&f.runtime.workspace,"fixture");drop(inputs);
    assert!(!stale,"new clean generated revision was incorrectly treated as admitted source");
    // A real admitted chapter first opened after capture still has immediate
    // revision/Undo invalidation even though disk bytes never changed.
    let mut g=Fixture::new();let inputs=g.capture();g.open("chapter.tex");g.edit(1,"New");g.call(Request::Undo);
    assert!(!g.runtime.workspace.snapshot("chapter.tex").unwrap().dirty);
    assert!(inputs.stale(&g.runtime.workspace,"fixture"));
}
