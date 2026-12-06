//! Supervised local compiler processes and immutable PDF generations.

extern crate self as latexide_build;
pub use latexide_contracts as contracts;

mod process;
use latexide_core::{CoreError, Result};
use serde::Serialize;
use std::{collections::VecDeque, fs::{self, File}, io::{Read, Write}, path::{Component, Path, PathBuf},
    process::{Command, Stdio}, sync::{Arc, Mutex, Condvar, atomic::{AtomicBool, AtomicU64, Ordering}},
    thread::{self, JoinHandle}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

static NEXT: AtomicU64 = AtomicU64::new(1);
const PREVIEW_LIMIT: usize = 128 * 1024;
const LOG_LIMIT: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
pub enum Backend { Tectonic, LatexMk { engine: Engine } }
#[derive(Debug, Clone, Copy)]
pub enum Engine { PdfLaTex, XeLaTex, LuaLaTex }

#[derive(Clone)]
pub struct BuildRequest {
    pub root: PathBuf,
    pub main_file: String,
    pub compiler_path: PathBuf,
    pub cache_directory: PathBuf,
    pub output_directory: PathBuf,
    pub timeout: Duration,
    pub backend: Backend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildState { Queued, Running, Succeeded, Failed, Cancelled, TimedOut }
impl BuildState { pub fn is_terminal(self) -> bool { matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled | Self::TimedOut) } }

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic { pub severity: String, pub file: Option<String>, pub line: Option<u32>, pub message: String }

#[derive(Debug, Clone, Serialize)]
pub struct BuildStatus {
    pub id: String,
    pub state: BuildState,
    pub exit_code: Option<i32>,
    pub pdf_path: Option<PathBuf>,
    pub log_path: PathBuf,
    pub log: String,
    pub log_truncated: bool,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Default)]
struct State { records: VecDeque<BuildStatus>, last_success: Option<PathBuf> }
pub struct BuildSupervisor { shared: Arc<Mutex<State>>, worker: Option<JoinHandle<()>>, cancel: Option<(String, Arc<AtomicBool>)>, pending_registration: Option<(String,Arc<Registration>)> }
#[derive(Clone,Copy,PartialEq,Eq)]
enum RegistrationState {Pending,Committed,Aborted}
struct Registration {state:Mutex<RegistrationState>,changed:Condvar}
impl Registration {
    fn wait(&self,cancel:&AtomicBool,deadline:Instant)->Result<()> {
        let mut state=self.state.lock().map_err(|_|CoreError::new("build_unavailable","Registration state is unavailable"))?;
        loop {
            if cancel.load(Ordering::Acquire) || *state==RegistrationState::Aborted {
                return Err(CoreError::new("build_cancelled","Host registration aborted"));
            }
            let remaining=deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero(){return Err(CoreError::new("build_input_timeout","Host registration exceeded the original deadline"));}
            if *state==RegistrationState::Committed {return Ok(());}
            state=self.changed.wait_timeout(state,remaining.min(Duration::from_millis(10)))
                .map_err(|_|CoreError::new("build_unavailable","Registration state is unavailable"))?.0;
        }
    }
}
impl Default for BuildSupervisor { fn default() -> Self { Self::new() } }

impl BuildSupervisor {
    pub fn new() -> Self { Self { shared: Arc::new(Mutex::new(State::default())), worker: None, cancel: None, pending_registration: None } }
    pub fn status(&self, id: &str) -> Option<BuildStatus> { self.shared.lock().ok()?.records.iter().find(|record| record.id == id).cloned() }
    pub fn latest(&self) -> Option<BuildStatus> {
        let pending=self.pending_registration.as_ref().map(|(id,_)|id.as_str());
        self.shared.lock().ok()?.records.iter().rev()
            .find(|record|Some(record.id.as_str())!=pending).cloned()
    }
    pub fn last_successful_pdf(&self) -> Option<PathBuf> { self.shared.lock().ok()?.last_success.clone() }

    pub fn start(&mut self, request: BuildRequest) -> Result<String> {
        self.start_with_preflight(request,|_,_|Ok(()))
    }

    /// Host-owned admission runs on the compiler worker while status is queued.
    /// It shares the original deadline/cancellation; no new wire authority.
    pub fn start_with_preflight<F>(&mut self, request: BuildRequest, preflight:F) -> Result<String>
    where F:FnOnce(&AtomicBool,Duration)->Result<()>+Send+'static {
        let id=self.start_with_preflight_and_terminal(request,move|cancel,_,deadline|preflight(cancel,deadline.saturating_duration_since(Instant::now())),|_|{})?;
        self.finish_registration(&id,true)?;Ok(id)
    }

    /// The host receives one terminal successful-output signal without joining its
    /// observer. This callback must only signal, without blocking or joining.
    /// Admission, registration, setup and execution share this absolute deadline.
    /// The host must finish_registration for the returned ID. Execution waits
    /// for commit; abort preserves the previous last-successful PDF.
    pub fn start_with_preflight_and_terminal<F,T>(&mut self,request:BuildRequest,preflight:F,terminal:T)->Result<String>
    where F:FnOnce(&AtomicBool,&std::path::Path,Instant)->Result<()>+Send+'static,T:FnOnce(bool)+Send+'static {
        let deadline=Instant::now().checked_add(request.timeout)
            .ok_or_else(||CoreError::new("invalid_timeout","Build deadline is not representable"))?;
        if self.pending_registration.is_some() {
            return Err(CoreError::new("build_registration_pending","The previous host registration is incomplete"));
        }
        if self.latest().is_some_and(|record| !record.state.is_terminal()) {
            return Err(CoreError::new("build_busy", "Ehhez a projekthez már fut fordítás."));
        }
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
        let root = request.root.canonicalize()?;
        let relative = std::path::Path::new(&request.main_file);
        if relative.is_absolute() || relative.components().any(|component| matches!(component, Component::ParentDir | Component::Prefix(_) | Component::RootDir)) {
            return Err(CoreError::new("path_escape", "A főfájlnak a projekten belül kell lennie."));
        }
        let source = root.join(relative).canonicalize()?;
        if !source.starts_with(&root) || !source.is_file() { return Err(CoreError::new("path_escape", "A főfájl nem a projekt része.")); }
        if !request.compiler_path.is_file() { return Err(CoreError::new("compiler_missing", "A beállított fordító nem található.")); }
        let id = format!("{}-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos(), NEXT.fetch_add(1, Ordering::Relaxed));
        let output = request.output_directory.join(&id);
        fs::create_dir_all(&output)?;
        fs::create_dir_all(&request.cache_directory)?;
        let record = BuildStatus { id: id.clone(), state: BuildState::Queued, exit_code: None, pdf_path: None,
            log_path: output.join("compiler-output.log"), log: String::new(), log_truncated: false, diagnostics: Vec::new() };
        {
            let mut state = self.shared.lock().map_err(|_| CoreError::new("build_unavailable", "A fordítás állapota nem érhető el."))?;
            // Keep the previous eight statuses until host registration commits.
            // latest() hides the pending record; the host may inspect its returned ID.
            state.records.push_back(record);
        }
        let registration=Arc::new(Registration{state:Mutex::new(RegistrationState::Pending),changed:Condvar::new()});
        self.pending_registration=Some((id.clone(),Arc::clone(&registration)));
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some((id.clone(), Arc::clone(&cancel)));
        let shared = Arc::clone(&self.shared);
        let build_id = id.clone();
        let terminal=Arc::new(Mutex::new(Some(terminal)));
        let worker_terminal=Arc::clone(&terminal);
        let worker=thread::Builder::new().name("latexide-compiler".into()).spawn(move || {
            let result=if Instant::now()>=deadline {
                Err(CoreError::new("build_input_timeout","Build deadline expired before admission"))
            } else {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(||preflight(&cancel,&source,deadline)))
                    .unwrap_or_else(|_|Err(CoreError::new("build_preflight_panicked","Host admission unwound"))).and_then(|()| {
                    // Preflight may prepare inputs while the host registers,
                    // but no compiler/result/last-PDF success precedes commit.
                    registration.wait(&cancel,deadline)?;
                    if cancel.load(Ordering::Acquire) {
                        return Err(CoreError::new("build_cancelled","Build admission cancelled"));
                    }
                    if Instant::now()>=deadline {
                        return Err(CoreError::new("build_input_timeout","Build admission exceeded the existing deadline"));
                    }
                    if let Ok(mut state)=shared.lock() {
                        if let Some(record)=state.records.iter_mut().find(|record|record.id==build_id) {record.state=BuildState::Running;}
                    }
                    execute(&request,&root,&source,&output,&cancel,deadline)
                })
            };
            let mut state=match shared.lock() {
                Ok(state)=>state,Err(_)=>{notify_terminal(&worker_terminal,false);return;}
            };
            let mut usable_pdf=false;
            if let Some(record)=state.records.iter_mut().find(|record|record.id==build_id) {
                match result {
                    Ok(outcome)=>{
                        record.state=outcome.state;record.exit_code=outcome.exit_code;
                        record.log=outcome.log;record.log_truncated=outcome.log_truncated;
                        record.diagnostics=parse_diagnostics(&record.log);
                        if outcome.state==BuildState::Succeeded {record.pdf_path=Some(pdf_output(&output,&source));}
                    }
                    Err(error)=>{
                        record.state=if cancel.load(Ordering::Acquire)||error.code=="build_cancelled" {BuildState::Cancelled}
                            else if error.code=="build_input_timeout" {BuildState::TimedOut} else {BuildState::Failed};
                        record.log=error.to_string();
                    }
                }
                let success=record.pdf_path.clone();usable_pdf=record.state==BuildState::Succeeded && success.is_some();
                if success.is_some(){state.last_success=success;}
            }
            drop(state);
            notify_terminal(&worker_terminal,usable_pdf);
        });
        match worker {
            Ok(worker)=>self.worker=Some(worker),
            Err(error)=>{
                if let Ok(mut state)=self.shared.lock() {
                    if let Some(record)=state.records.iter_mut().find(|record|record.id==id) {record.state=BuildState::Failed;record.log=error.to_string();}
                }
                notify_terminal(&terminal,false);self.finish_registration(&id,false)?;return Err(CoreError::from(error));
            }
        }
        Ok(id)
    }

    /// Complete the exact pending host registration. Failure removes only the
    /// unreturned new record; successful admission commits the shared FIFO.
    pub fn finish_registration(&mut self,id:&str,commit:bool)->Result<()> {
        if self.pending_registration.as_ref().map(|(active,_)|active.as_str())!=Some(id) {
            return Err(CoreError::new("build_registration_mismatch","No matching pending host registration"));
        }
        if !commit {
            if let Some((active,flag))=&self.cancel {if active==id {flag.store(true,Ordering::Release);}}
        }
        let registration=Arc::clone(&self.pending_registration.as_ref().expect("checked registration").1);
        let mut state=self.shared.lock().map_err(|_|CoreError::new("build_unavailable","Build state is unavailable"))?;
        let mut gate=registration.state.lock().map_err(|_|CoreError::new("build_unavailable","Registration state is unavailable"))?;
        if commit {while state.records.len()>8 {state.records.pop_front();}}
        else {state.records.retain(|record|record.id!=id);}
        *gate=if commit {RegistrationState::Committed} else {RegistrationState::Aborted};
        drop(state);drop(gate);registration.changed.notify_all();
        self.pending_registration=None;Ok(())
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        if self.status(id).is_none_or(|record| record.state.is_terminal()) { return Err(CoreError::new("build_not_running", "A fordítás már nem fut.")); }
        if let Some((active_id, flag)) = &self.cancel {
            if active_id == id { flag.store(true, Ordering::Release); return Ok(()); }
        }
        Err(CoreError::new("build_not_running", "Nincs ilyen futó fordítás."))
    }
}

fn notify_terminal<T:FnOnce(bool)>(terminal:&Mutex<Option<T>>,usable_pdf:bool) {
    let callback=terminal.lock().unwrap_or_else(|e|e.into_inner()).take();
    if let Some(callback)=callback {callback(usable_pdf);}
}

impl Drop for BuildSupervisor {
    fn drop(&mut self) {
        if let Some((_, flag)) = &self.cancel { flag.store(true, Ordering::Release); }
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}

struct OutputLog { preview: VecDeque<u8>, file: File, written: usize, truncated: bool }
fn drain(input: impl Read + Send + 'static, log: Arc<Mutex<OutputLog>>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut input = input;
        let mut buffer = [0; 8192];
        loop {
            let length = match input.read(&mut buffer) { Ok(0) => break, Ok(length) => length, Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue, Err(_) => break };
            let mut log = match log.lock() { Ok(log) => log, Err(_) => break };
            let keep = length.min(LOG_LIMIT.saturating_sub(log.written));
            if log.file.write_all(&buffer[..keep]).is_err() { log.truncated = true; }
            log.written += keep;
            if keep < length { log.truncated = true; }
            log.preview.extend(&buffer[..length]);
            let excess = log.preview.len().saturating_sub(PREVIEW_LIMIT);
            log.preview.drain(..excess);
        }
    })
}

struct Outcome { state: BuildState, exit_code: Option<i32>, log: String, log_truncated: bool }
fn execute(request: &BuildRequest, root: &std::path::Path, source: &std::path::Path, output: &std::path::Path, cancel: &AtomicBool,deadline:Instant) -> Result<Outcome> {
    execute_prepared(request,root,source,output,cancel,deadline,||{})
}
fn execute_prepared<P:FnOnce()>(request:&BuildRequest,root:&Path,source:&Path,output:&Path,cancel:&AtomicBool,deadline:Instant,before_spawn:P)->Result<Outcome> {
    if cancel.load(Ordering::Acquire) { return Ok(Outcome { state: BuildState::Cancelled, exit_code: None, log: String::new(), log_truncated: false }); }
    let output_file = File::create(output.join("compiler-output.log"))?;
    let mut command = Command::new(&request.compiler_path);
    command.current_dir(root).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    process::environment(&mut command, &request.compiler_path, &request.cache_directory)?;
    match request.backend {
        Backend::Tectonic => { command.args(["-X", "compile", "--untrusted", "--keep-logs", "--outdir"]).arg(output).arg(source)
            .env("TECTONIC_CACHE_DIR", &request.cache_directory).env("TECTONIC_UNTRUSTED_MODE", "1"); }
        Backend::LatexMk { engine } => { command.args(["-norc", match engine { Engine::PdfLaTex => "-pdf", Engine::XeLaTex => "-xelatex", Engine::LuaLaTex => "-lualatex" }, "-interaction=nonstopmode", "-file-line-error", "-synctex=1", "-no-shell-escape"])
            .arg(format!("-outdir={}", output.display())).arg(source); }
    }
    process::prepare(&mut command);
    before_spawn(); // Private setup-boundary seam; production is a no-op.
    if cancel.load(Ordering::Acquire) {return Ok(Outcome{state:BuildState::Cancelled,exit_code:None,log:String::new(),log_truncated:false});}
    if Instant::now()>=deadline {return Ok(Outcome{state:BuildState::TimedOut,exit_code:None,log:String::new(),log_truncated:false});}
    let mut tree = process::Tree::attach(command.spawn()?)?;
    let log = Arc::new(Mutex::new(OutputLog { preview: VecDeque::new(), file: output_file, written: 0, truncated: false }));
    let stdout = drain(tree.child.stdout.take().expect("piped stdout"), Arc::clone(&log));
    let stderr = drain(tree.child.stderr.take().expect("piped stderr"), Arc::clone(&log));
    let (exit_code, mut state) = loop {
        if cancel.load(Ordering::Acquire) {
            tree.terminate();
            break (tree.child.wait()?.code(), BuildState::Cancelled);
        }
        if Instant::now() >= deadline {
            tree.terminate();
            break (tree.child.wait()?.code(), BuildState::TimedOut);
        }
        if let Some(status) = tree.child.try_wait()? {
            break (status.code(), if status.success() { BuildState::Succeeded } else { BuildState::Failed });
        }
        thread::sleep(Duration::from_millis(15));
    };
    // Kill any descendants remaining after the main compiler exited before joining inherited pipes.
    tree.terminate();
    let _ = stdout.join();
    let _ = stderr.join();
    let log = log.lock().map_err(|_| CoreError::new("log_unavailable", "A fordítási napló nem érhető el."))?;
    let bytes: Vec<u8> = log.preview.iter().copied().collect();
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    let pdf = pdf_output(&output, &source);
    if state == BuildState::Succeeded && (!pdf.is_file() || fs::metadata(&pdf)?.len() < 5) {
        state = BuildState::Failed;
        text.push_str("\nA fordító nem hozott létre PDF-et.\n");
    }
    Ok(Outcome { state, exit_code, log: text, log_truncated: log.truncated })
}

fn pdf_output(output: &Path, source: &Path) -> PathBuf {
    // Replace the original filename's extension exactly once (thesis.final.tex).
    output.join(source.file_name().unwrap_or_default()).with_extension("pdf")
}

fn file_line_message(text: &str) -> Option<(&str, u32, &str)> {
    // Search rather than split once: Windows drive letters also contain a colon.
    text.match_indices(':').find_map(|(index, _)| {
        let (number, message) = text[index + 1..].split_once(':')?;
        let number = number.trim().parse::<u32>().ok()?;
        Some((&text[..index], number, message.trim()))
    })
}
fn parse_diagnostics(log: &str) -> Vec<Diagnostic> {
    log.lines().filter_map(|line| {
        let explicit = line.strip_prefix("error: ").map(|body| ("error", body))
            .or_else(|| line.strip_prefix("warning: ").map(|body| ("warning", body)))
            .or_else(|| line.strip_prefix("! ").map(|body| ("error", body)));
        let body = explicit.map_or(line, |(_, body)| body);
        let located = file_line_message(body);
        let lower = body.to_ascii_lowercase();
        let severity = explicit.map(|(severity, _)| severity).or_else(|| {
            if lower.contains("warning:") { Some("warning") }
            else if located.is_some() { Some("error") } else { None }
        })?;
        let (file, number, message) = match located {
            Some((file, number, message)) => (Some(file.into()), Some(number), message),
            None => (None, None, body.trim()),
        };
        Some(Diagnostic { severity: severity.into(), file, line: number, message: message.into() })
    }).take(200).collect()
}

#[cfg(all(test,unix))]
mod deadline_review_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    struct Fixture{root:PathBuf,request:BuildRequest,output:PathBuf}
    impl Fixture {
        fn new()->Self {
            let root=std::env::temp_dir().join(format!("build-deadline-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
            fs::create_dir(&root).unwrap();fs::create_dir(root.join("cache")).unwrap();let output=root.join("output");fs::create_dir(&output).unwrap();
            fs::write(root.join("main.tex"),"bounded test").unwrap();
            let compiler=root.join("compiler");fs::write(&compiler,"#!/bin/sh\nprintf started > compiler-started\nout=''\nwhile [ \"$#\" -gt 0 ]; do if [ \"$1\" = '--outdir' ]; then shift; out=\"$1\"; fi; shift; done\n/bin/sleep 1.6\nprintf '%%PDF-1.5\\n' > \"$out/main.pdf\"\n").unwrap();
            fs::set_permissions(&compiler,fs::Permissions::from_mode(0o700)).unwrap();
            let request=BuildRequest{root:root.clone(),main_file:"main.tex".into(),compiler_path:compiler,cache_directory:root.join("cache"),output_directory:output.clone(),timeout:Duration::from_secs(2),backend:Backend::Tectonic};
            Self{root,request,output}
        }
    }
    impl Drop for Fixture{fn drop(&mut self){let _=fs::remove_dir_all(&self.root);}}
    #[test]
    fn setup_delay_cannot_launch_after_absolute_deadline() {
        let f=Fixture::new();let deadline=Instant::now()+Duration::from_millis(10);
        let result=execute_prepared(&f.request,&f.root,&f.root.join("main.tex"),&f.output,&AtomicBool::new(false),deadline,||thread::sleep(Duration::from_millis(30))).unwrap();
        assert_eq!(result.state,BuildState::TimedOut);assert_eq!(result.exit_code,None);assert!(!f.root.join("compiler-started").exists());
    }
    #[test]
    fn child_wait_keeps_the_same_absolute_setup_deadline() {
        // The child's 1.6s finishes after the original 2s budget (including
        // 0.8s setup), but before a reset 2s child-only budget. Run that reset
        // countermodel too: both sides must genuinely distinguish the bug.
        for reset_countermodel in [false,true] {
            let f=Fixture::new();let setup=Duration::from_millis(800);
            let deadline=Instant::now()+f.request.timeout+if reset_countermodel {setup} else {Duration::ZERO};
            let result=execute_prepared(&f.request,&f.root,&f.root.join("main.tex"),&f.output,&AtomicBool::new(false),deadline,||thread::sleep(setup)).unwrap();
            assert!(f.root.join("compiler-started").exists());
            if reset_countermodel {
                assert_eq!(result.state,BuildState::Succeeded);assert!(f.output.join("main.pdf").exists());
            } else {
                assert_eq!(result.state,BuildState::TimedOut);assert!(!f.output.join("main.pdf").exists());
            }
        }
    }

    fn terminal(supervisor:&BuildSupervisor,id:&str)->BuildStatus {
        let deadline=Instant::now()+Duration::from_secs(2);
        loop {let status=supervisor.status(id).unwrap();if status.state.is_terminal(){return status;}assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
    }
    fn fast_fixture()->Fixture {
        let fixture=Fixture::new();let script=fs::read_to_string(&fixture.request.compiler_path).unwrap();
        fs::write(&fixture.request.compiler_path,script.replace("/bin/sleep 1.6",":")).unwrap();fixture
    }
    #[test]
    fn unwinding_preflight_is_terminal_and_does_not_leave_build_busy() {
        let f=fast_fixture();let mut supervisor=BuildSupervisor::new();let signal=Arc::new(Mutex::new(None));let observed=Arc::clone(&signal);
        let id=supervisor.start_with_preflight_and_terminal(f.request.clone(),|_,_,_|->Result<()>{panic!("owned expected preflight unwind")},move|success|{*observed.lock().unwrap()=Some(success);}).unwrap();
        supervisor.finish_registration(&id,true).unwrap();assert_eq!(terminal(&supervisor,&id).state,BuildState::Failed);
        let deadline=Instant::now()+Duration::from_secs(1);while signal.lock().unwrap().is_none(){assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
        assert_eq!(*signal.lock().unwrap(),Some(false));assert!(!f.root.join("compiler-started").exists());
        let next=supervisor.start(f.request.clone()).unwrap();assert_ne!(next,id);assert_eq!(terminal(&supervisor,&next).state,BuildState::Succeeded);
    }
    #[test]
    fn pending_registration_cannot_publish_or_replace_success_until_commit() {
        let a=fast_fixture();let mut supervisor=BuildSupervisor::new();let aid=supervisor.start(a.request.clone()).unwrap();let previous=terminal(&supervisor,&aid).pdf_path.unwrap();
        assert_eq!(supervisor.last_successful_pdf(),Some(previous.clone()));
        let b=fast_fixture();let(tx,rx)=std::sync::mpsc::channel();let aborted=Arc::new(Mutex::new(None));let observed=Arc::clone(&aborted);
        let bid=supervisor.start_with_preflight_and_terminal(b.request.clone(),move|_,_,_|{tx.send(()).unwrap();Ok(())},move|success|{*observed.lock().unwrap()=Some(success);}).unwrap();
        rx.recv_timeout(Duration::from_secs(1)).unwrap();thread::sleep(Duration::from_millis(30));
        assert!(!b.root.join("compiler-started").exists());assert_eq!(supervisor.last_successful_pdf(),Some(previous.clone()));
        supervisor.finish_registration(&bid,false).unwrap();assert!(supervisor.status(&bid).is_none());
        let deadline=Instant::now()+Duration::from_secs(1);while aborted.lock().unwrap().is_none(){assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
        assert_eq!(*aborted.lock().unwrap(),Some(false));assert_eq!(supervisor.last_successful_pdf(),Some(previous));assert!(!b.root.join("compiler-started").exists());
        let c=fast_fixture();let(tx,rx)=std::sync::mpsc::channel();let committed=Arc::new(Mutex::new(None));let observed=Arc::clone(&committed);
        let cid=supervisor.start_with_preflight_and_terminal(c.request.clone(),move|_,_,_|{tx.send(()).unwrap();Ok(())},move|success|{*observed.lock().unwrap()=Some(success);}).unwrap();
        rx.recv_timeout(Duration::from_secs(1)).unwrap();assert!(!c.root.join("compiler-started").exists());supervisor.finish_registration(&cid,true).unwrap();
        let result=terminal(&supervisor,&cid);assert_eq!(result.state,BuildState::Succeeded);assert_eq!(supervisor.last_successful_pdf(),result.pdf_path);
        let deadline=Instant::now()+Duration::from_secs(1);while committed.lock().unwrap().is_none(){assert!(Instant::now()<deadline);thread::sleep(Duration::from_millis(1));}
        assert_eq!(*committed.lock().unwrap(),Some(true));
    }
    #[test]
    fn pending_registration_uses_the_original_deadline_without_launch() {
        let mut f=fast_fixture();f.request.timeout=Duration::from_millis(40);let mut supervisor=BuildSupervisor::new();
        let id=supervisor.start_with_preflight_and_terminal(f.request.clone(),|_,_,_|Ok(()),|_|{}).unwrap();
        assert_eq!(terminal(&supervisor,&id).state,BuildState::TimedOut);assert!(!f.root.join("compiler-started").exists());
        supervisor.finish_registration(&id,false).unwrap();assert!(supervisor.status(&id).is_none());
        let next=supervisor.start(f.request.clone()).unwrap();let _=terminal(&supervisor,&next);
    }
}
