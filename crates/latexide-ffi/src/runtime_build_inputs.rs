//! Operation-owned observations of the project-local build input domain.
//! This deliberately includes unused project files: staleness may be conservative.
//! It is neither a TeX dependency parser nor a sandbox/atomic filesystem snapshot.
//! Compiler output/cache and IDE/VCS private storage are not source inputs. A main
//! file in those domains refuses admission. All other names, including hidden and
//! binary files, are bound before start; no missing/symlink/quota fallback.
use super::CompilerSettings;
use latexide_core::{CoreError, Result, Workspace, services::vfs::raw_content_fingerprint};
use std::{collections::{BTreeMap, BTreeSet}, fs::{self, File, Metadata, OpenOptions},
    io::Read, path::{Path, PathBuf}, time::{Duration, Instant, SystemTime},
    sync::{Arc, OnceLock, mpsc::{self, Receiver, SyncSender, RecvTimeoutError}, atomic::{AtomicBool, AtomicU64, Ordering}}, thread::{self, JoinHandle}};

const MAX_ENTRIES: usize = 10_000;
const MAX_DEPTH: usize = 64;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024;

fn check_observation_active(stop:&AtomicBool)->Result<()> {
    if stop.load(Ordering::Acquire) {Err(refusal())} else {Ok(())}
}
fn refusal() -> CoreError {
    CoreError::new("build_inputs_unavailable", "A fordítás bemenetei nem köthetők biztonságosan a projekthez.")
}
#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    size: u64,
    modified: SystemTime,
    #[cfg(unix)] identity: (u64, u64, u32, u32, i64, i64),
    #[cfg(windows)] identity: (u32, u64, u64),
}
impl Stamp {
    fn of(m: &Metadata) -> Result<Self> {
        #[cfg(unix)] use std::os::unix::fs::MetadataExt;
        #[cfg(windows)] use std::os::windows::fs::MetadataExt;
        Ok(Self { size:m.len(), modified:m.modified()?,
            #[cfg(unix)] identity:(m.dev(),m.ino(),m.mode(),m.uid(),m.ctime(),m.ctime_nsec()),
            #[cfg(windows)] identity:(m.file_attributes(),m.creation_time(),m.last_write_time()),
        })
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Input {
    stamp:Stamp, sha256:String,
    #[cfg(windows)] identity:WindowsIdentity,
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    // Directory identity only: ignored output creation must not invalidate sources.
    directories:BTreeMap<PathBuf, String>,
    files:BTreeMap<PathBuf, Input>,
}
// These are stable Windows ABI calls, deliberately scoped to an own opened
// file/directory handle. A failed identity/change query refuses observation.
#[cfg(windows)]
#[derive(Debug,PartialEq,Eq)]
struct WindowsIdentity {volume:u32,index:u64,created:u64,change:i64,attributes:u32}
#[cfg(windows)]
fn windows_identity(file:&File)->Result<WindowsIdentity> {
    use std::{ffi::c_void,os::windows::io::AsRawHandle};
    #[repr(C)]
    #[derive(Default)]
    struct Information {
        attributes:u32,created:[u32;2],accessed:[u32;2],written:[u32;2],
        volume:u32,size_high:u32,size_low:u32,links:u32,index_high:u32,index_low:u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Basic {times:[i64;4],attributes:u32}
    #[link(name="kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(handle:*mut c_void,information:*mut Information)->i32;
        fn GetFileInformationByHandleEx(handle:*mut c_void,class:i32,information:*mut c_void,size:u32)->i32;
    }
    let mut information=Information::default();let mut basic=Basic::default();
    // Both output structs have their documented repr(C) layout and remain live
    // throughout the synchronous calls; file owns the non-null handle.
    if unsafe {GetFileInformationByHandle(file.as_raw_handle(),&mut information)}==0
        || unsafe {GetFileInformationByHandleEx(file.as_raw_handle(),0,(&mut basic as *mut Basic).cast(),std::mem::size_of::<Basic>() as u32)}==0
    {return Err(std::io::Error::last_os_error().into());}
    Ok(WindowsIdentity {volume:information.volume,index:(u64::from(information.index_high)<<32)|u64::from(information.index_low),
        created:(u64::from(information.created[1])<<32)|u64::from(information.created[0]),change:basic.times[3],attributes:information.attributes})
}
#[cfg(windows)]
fn open_metadata(path:&Path)->Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_READ_ATTRIBUTES only; keep BACKUP_SEMANTICS and OPEN_REPARSE_POINT.
    Ok(OpenOptions::new().access_mode(0x0080).custom_flags(0x02200000).open(path)?)
}
fn path_metadata(path:&Path)->Result<Metadata> {
    #[cfg(windows)] {return Ok(open_metadata(path)?.metadata()?);}
    #[cfg(not(windows))] { Ok(fs::symlink_metadata(path)?) }
}
fn directory_identity(m:&Metadata,path:&Path)->Result<String> {
    if !m.is_dir() || m.file_type().is_symlink() { return Err(refusal()); }
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        let _=path;
        Ok(format!("{}:{}:{}:{}",m.dev(),m.ino(),m.uid(),m.mode()))
    }
    #[cfg(windows)] {
        let file=open_metadata(path)?;
        let identity=windows_identity(&file)?;
        Ok(format!("{}:{}:{}:{}",identity.volume,identity.index,identity.created,identity.attributes))
    }
    #[cfg(not(any(unix,windows)))] { let _=m; Err(refusal()) }
}
struct ExcludedRoute {
    declared:PathBuf,canonical:PathBuf,identity:String,links:Vec<(PathBuf,Stamp,PathBuf)>,
}
#[derive(Clone)]
struct ExcludedEntry {parent_identity:String,name:std::ffi::OsString,identity:String}
struct Exclusions {root:PathBuf,paths:Vec<PathBuf>,routes:Vec<ExcludedRoute>,entries:Vec<ExcludedEntry>,role_budget:usize}
struct EntryBudget<const SOURCE_LIMIT:usize> {scanned:usize,sources:usize,scan_limit:usize}
impl<const SOURCE_LIMIT:usize> EntryBudget<SOURCE_LIMIT> {
    fn new(excluded_roles:usize)->Result<Self> {
        Ok(Self{scanned:0,sources:0,scan_limit:SOURCE_LIMIT.checked_add(excluded_roles).ok_or_else(refusal)?})
    }
    fn scanned_entry(&mut self)->Result<()> {
        self.scanned=self.scanned.checked_add(1).filter(|n|*n<=self.scan_limit).ok_or_else(refusal)?;Ok(())
    }
    fn source_entry(&mut self)->Result<()> {
        self.sources=self.sources.checked_add(1).filter(|n|*n<=SOURCE_LIMIT).ok_or_else(refusal)?;Ok(())
    }
}
fn is_link(metadata:&Metadata)->bool {
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        metadata.file_type().is_symlink() || metadata.file_attributes()&0x400!=0
    }
    #[cfg(not(windows))] {metadata.file_type().is_symlink()}
}
impl Exclusions {
    fn scan_limit(&self)->Result<usize> {MAX_ENTRIES.checked_add(self.role_budget).ok_or_else(refusal)}
    fn contains(&self,path:&Path)->bool {self.paths.iter().any(|p|path.starts_with(p))}
    fn entry_bindings(&self,stop:&AtomicBool)->Result<Vec<ExcludedEntry>> {
        let mut entries=self.entries.clone();
        // Resolve current private entries too: adding a file within private
        // storage, or creating it after admission, must not become source input.
        for name in [".git",".latexide"] {
            check_observation_active(stop)?;
            let path=self.root.join(name);
            match fs::symlink_metadata(&path) {
                Ok(_)=>entries.push(resolve_entry(&path,stop,self.scan_limit()?)?.1),
                Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
                Err(error)=>return Err(error.into()),
            }
        }
        Ok(entries)
    }
    fn matches_entry(&self,path:&Path,metadata:&Metadata,entries:&[ExcludedEntry])->Result<bool> {
        let Some(name)=path.file_name() else{return Ok(false)};
        for entry in entries.iter().filter(|entry|entry.name==name) {
            let parent=path.parent().ok_or_else(refusal)?;
            if directory_identity(&path_metadata(parent)?,parent)?==entry.parent_identity
                && entry_identity(metadata,path)?==entry.identity {return Ok(true);}
        }
        Ok(false)
    }
    fn unchanged(&self,stop:&AtomicBool)->Result<bool> {
        for route in &self.routes {
            check_observation_active(stop)?;
            if route.declared.canonicalize()?!=route.canonical
                || directory_identity(&path_metadata(&route.canonical)?,&route.canonical)?!=route.identity {return Ok(false);}
            for(path,stamp,target) in &route.links {
                check_observation_active(stop)?;
                let metadata=path_metadata(path)?;
                if !is_link(&metadata) || Stamp::of(&metadata)?!=*stamp || fs::read_link(path)?!=*target {return Ok(false);}
            }
        }
        Ok(true)
    }
}
fn read_input(path:&Path, metadata:&Metadata, total:&mut u64,stop:&AtomicBool)->Result<Input> {
    check_observation_active(stop)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len()>MAX_FILE_BYTES {
        return Err(refusal());
    }
    *total=total.checked_add(metadata.len()).filter(|n|*n<=MAX_TOTAL_BYTES).ok_or_else(refusal)?;
    let before=Stamp::of(metadata)?;
    let mut options=OpenOptions::new();options.read(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os="macos")] options.custom_flags(0x100 | 0x4); // O_NOFOLLOW | O_NONBLOCK
        #[cfg(not(target_os="macos"))] options.custom_flags(0x20000 | 0x800);
    }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let mut file:File=options.open(path)?;
    let opened=file.metadata()?;
    #[cfg(windows)] let identity=windows_identity(&file)?;
    if !opened.is_file() || before!=Stamp::of(&opened)? { return Err(refusal()); }
    let mut bytes=Vec::new();
    {
        let mut reader=(&mut file).take(metadata.len()+1);let mut block=[0u8;64*1024];
        loop {
            if stop.load(Ordering::Acquire) {return Err(refusal());}
            let read=reader.read(&mut block)?;if read==0 {break;}bytes.extend_from_slice(&block[..read]);
        }
    }
    if bytes.len() as u64!=metadata.len() || before!=Stamp::of(&file.metadata()?)?
        || before!=Stamp::of(&path_metadata(path)?)? || path.canonicalize()?!=path
    { return Err(refusal()); }
    #[cfg(windows)] {
        // Stable APIs on the actual held handles; no nightly MetadataExt identity
        // methods and no missing-ID fallback. Reopening also detects replacement.
        if identity!=windows_identity(&file)? || identity!=windows_identity(&options.open(path)?)? {
            return Err(refusal());
        }
    }
    Ok(Input{stamp:before,sha256:raw_content_fingerprint(&bytes),
        #[cfg(windows)] identity,
    })
}
fn observe(root:&Path,excluded:&Exclusions,stop:&AtomicBool,captures:&AtomicU64)->Result<Snapshot> {
    observe_with_limit::<MAX_ENTRIES>(root,excluded,stop,captures)
}
fn observe_with_limit<const SOURCE_LIMIT:usize>(root:&Path,excluded:&Exclusions,stop:&AtomicBool,captures:&AtomicU64)->Result<Snapshot> {
    check_observation_active(stop)?;
    if !excluded.unchanged(stop)? {return Err(refusal());}
    let bindings=excluded.entry_bindings(stop)?;
    captures.fetch_add(1,Ordering::Relaxed);
    let mut result=Snapshot{directories:BTreeMap::new(),files:BTreeMap::new()};
    let mut pending=vec![(root.to_owned(),0usize)];let mut budget=EntryBudget::<SOURCE_LIMIT>::new(excluded.role_budget)?;let mut total=0;
    while let Some((directory,depth))=pending.pop() {
        if stop.load(Ordering::Acquire) {return Err(refusal());}
        if depth>MAX_DEPTH || directory.canonicalize()?!=directory { return Err(refusal()); }
        let before=directory_identity(&path_metadata(&directory)?,&directory)?;
        for entry in fs::read_dir(&directory)? {
            check_observation_active(stop)?;
            let entry=entry?;budget.scanned_entry()?;
            let path=entry.path();
            if excluded.contains(&path) { continue; }
            let metadata=path_metadata(&path)?;
            if excluded.matches_entry(&path,&metadata,&bindings)? {continue;}
            budget.source_entry()?;
            if metadata.file_type().is_symlink() { return Err(refusal()); }
            if metadata.is_dir() { pending.push((path,depth+1)); }
            else { result.files.insert(path.clone(),read_input(&path,&metadata,&mut total,stop)?); }
        }
        if directory_identity(&path_metadata(&directory)?,&directory)?!=before { return Err(refusal()); }
        result.directories.insert(directory,before);
    }
    if !excluded.unchanged(stop)? {return Err(refusal());}
    Ok(result)
}
/// Cached raw admission remains valid until a filesystem change signal. This
/// bounded background walk checks names, object IDs and OS change stamps only;
/// unchanged large assets are not repeatedly read or hashed. It is an eventual
/// local-filesystem observer, not an atomic snapshot or hostile-process watcher.
fn metadata_unchanged(root:&Path,excluded:&Exclusions,admitted:&Snapshot,stop:&AtomicBool)->Result<bool> {
    metadata_with_limit::<MAX_ENTRIES>(root,excluded,admitted,stop)
}
fn metadata_with_limit<const SOURCE_LIMIT:usize>(root:&Path,excluded:&Exclusions,admitted:&Snapshot,stop:&AtomicBool)->Result<bool> {
    check_observation_active(stop)?;
    if !excluded.unchanged(stop)? {return Ok(false);}
    let bindings=excluded.entry_bindings(stop)?;
    let mut pending=vec![(root.to_owned(),0usize)];let mut names=BTreeSet::new();
    let mut directories=BTreeSet::new();let mut budget=EntryBudget::<SOURCE_LIMIT>::new(excluded.role_budget)?;
    while let Some((directory,depth))=pending.pop() {
        if stop.load(Ordering::Acquire) {return Ok(false);}
        if depth>MAX_DEPTH || directory.canonicalize()?!=directory {return Ok(false);}
        let identity=directory_identity(&path_metadata(&directory)?,&directory)?;
        if admitted.directories.get(&directory)!=Some(&identity) {return Ok(false);}
        directories.insert(directory.clone());
        for entry in fs::read_dir(&directory)? {
            if stop.load(Ordering::Acquire) {return Ok(false);}
            let path=entry?.path();budget.scanned_entry()?;
            if excluded.contains(&path) {continue;}
            let metadata=path_metadata(&path)?;
            if excluded.matches_entry(&path,&metadata,&bindings)? {continue;}
            budget.source_entry()?;
            if metadata.file_type().is_symlink() {return Ok(false);}
            if metadata.is_dir() {pending.push((path,depth+1));continue;}
            let Some(original)=admitted.files.get(&path) else {return Ok(false)};
            if !metadata.is_file() || original.stamp!=Stamp::of(&metadata)? {return Ok(false);}
            #[cfg(windows)] {
                use std::os::windows::fs::OpenOptionsExt;
                let file=OpenOptions::new().access_mode(0x0080).custom_flags(0x00200000).open(&path)?;
                if original.identity!=windows_identity(&file)? {return Ok(false);}
            }
            names.insert(path);
        }
        if directory_identity(&path_metadata(&directory)?,&directory)?!=identity {return Ok(false);}
    }
    Ok(names.len()==admitted.files.len() && directories.len()==admitted.directories.len() && excluded.unchanged(stop)?)
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct ObservationBinding {operation:String,owner:String}
struct ObserverState {
    binding:ObservationBinding,stale:Arc<AtomicBool>,stop:Arc<AtomicBool>,ready:AtomicBool,
    admitted:OnceLock<Arc<Snapshot>>,
    started:AtomicU64,completed:AtomicU64,finished:AtomicBool,input_count:AtomicU64,raw_captures:AtomicU64,
    #[cfg(test)] pause:AtomicBool,#[cfg(test)] paused:AtomicBool,
}
impl ObserverState {
    fn publish(&self,binding:&ObservationBinding,generation:u64,unchanged:bool)->bool {
        if &self.binding!=binding || generation!=self.started.load(Ordering::Acquire)
            || generation<=self.completed.load(Ordering::Acquire) {return false;}
        if !unchanged {self.stale.store(true,Ordering::Release);}
        self.completed.store(generation,Ordering::Release);true
    }
}
pub(super) struct Admission {receiver:Receiver<Result<PathBuf>>,stop:Arc<AtomicBool>,stale:Arc<AtomicBool>}
impl Admission {
    pub(super) fn wait(self,cancel:&AtomicBool,expected_main:&Path,deadline:Instant)->Result<()> {
        loop {
            if cancel.load(Ordering::Acquire) || self.stop.load(Ordering::Acquire) {
                self.stop.store(true,Ordering::Release);
                return Err(CoreError::new("build_cancelled","Build input admission cancelled"));
            }
            if Instant::now()>=deadline {
                self.stop.store(true,Ordering::Release);
                return Err(CoreError::new("build_input_timeout","Build input admission exceeded the existing deadline"));
            }
            // The observer can invalidate a completed message while its caller
            // is waiting to run. Stale input is a refusal, never cancellation.
            if self.stale.load(Ordering::Acquire) {
                self.stop.store(true,Ordering::Release);return Err(refusal());
            }
            match self.receiver.recv_timeout(Duration::from_millis(5).min(deadline.saturating_duration_since(Instant::now()))) {
                Ok(result)=>{
                    // A ready message does not renew an expired/cancelled call
                    // if this thread was descheduled while waking from recv.
                    if cancel.load(Ordering::Acquire) || self.stop.load(Ordering::Acquire) || Instant::now()>=deadline {continue;}
                    if self.stale.load(Ordering::Acquire) {
                        self.stop.store(true,Ordering::Release);return Err(refusal());
                    }
                    return result.and_then(|main|if main==expected_main {Ok(())} else {
                        self.stop.store(true,Ordering::Release);Err(refusal())
                    });
                },
                Err(RecvTimeoutError::Disconnected)=>return Err(refusal()),
                Err(RecvTimeoutError::Timeout)=>{},
            }
        }
    }
}
const RETIREMENT_LIMIT:usize=8;
struct CleanupState {
    queue:std::sync::Mutex<std::collections::VecDeque<RetiredInputs>>,
    wake:std::sync::Condvar,closing:AtomicBool,available:AtomicBool,
    pending:std::sync::atomic::AtomicUsize,
}
pub(super) struct RetirementPermit { state:Arc<CleanupState> }
impl Drop for RetirementPermit {fn drop(&mut self){self.state.pending.fetch_sub(1,Ordering::AcqRel);}}
pub(super) struct RetiredInputs { _input:BuildInputs,_permit:RetirementPermit }
impl RetiredInputs {
    pub(super) fn new(input:BuildInputs,permit:RetirementPermit)->Self {
        input.signal_stop();Self{_input:input,_permit:permit}
    }
}
pub(super) struct RetirementSender { state:Arc<CleanupState> }
impl RetirementSender {
    pub(super) fn enqueue(&self,input:RetiredInputs) {
        // This private queue lock only protects push/pop. The cleanup worker
        // always releases it before any observer join or filesystem wait.
        let mut queue=self.state.queue.lock().unwrap_or_else(|e|e.into_inner());
        queue.push_back(input);drop(queue);self.state.wake.notify_one();
    }
}
pub(super) struct RetirementQueue {state:Arc<CleanupState>,worker:Option<JoinHandle<()>>}
impl RetirementQueue {
    pub(super) fn new()->Self {
        let state=Arc::new(CleanupState{queue:std::sync::Mutex::new(std::collections::VecDeque::with_capacity(RETIREMENT_LIMIT)),
            wake:std::sync::Condvar::new(),closing:AtomicBool::new(false),available:AtomicBool::new(true),
            pending:std::sync::atomic::AtomicUsize::new(0)});
        let owned=Arc::clone(&state);
        let worker=thread::Builder::new().name("latexide-input-cleanup".into()).spawn(move|| {
            struct Available(Arc<CleanupState>);
            impl Drop for Available {fn drop(&mut self){self.0.available.store(false,Ordering::Release);}}
            let _available=Available(Arc::clone(&owned));
            loop {
                let input={
                    let mut queue=owned.queue.lock().unwrap_or_else(|e|e.into_inner());
                    while queue.is_empty() && !owned.closing.load(Ordering::Acquire) {
                        queue=owned.wake.wait(queue).unwrap_or_else(|e|e.into_inner());
                    }
                    match queue.pop_front(){Some(input)=>input,None=>break}
                };
                drop(input); // Owned Stop/Join, with neither request nor Runtime lock.
            }
        }).ok();
        if worker.is_none(){state.available.store(false,Ordering::Release);}
        Self{state,worker}
    }
    pub(super) fn reserve(&self)->Result<RetirementPermit> {
        if !self.state.available.load(Ordering::Acquire) || self.state.closing.load(Ordering::Acquire) {
            return Err(CoreError::new("build_cleanup_unavailable","Build input cleanup is unavailable"));
        }
        self.state.pending.fetch_update(Ordering::AcqRel,Ordering::Acquire,|n|(n<RETIREMENT_LIMIT).then_some(n+1))
            .map_err(|_|CoreError::new("build_cleanup_busy","Build input cleanup capacity is full"))?;
        Ok(RetirementPermit{state:Arc::clone(&self.state)})
    }
    pub(super) fn sender(&self)->RetirementSender {RetirementSender{state:Arc::clone(&self.state)}}
    #[cfg(test)] fn pending(&self)->usize {self.state.pending.load(Ordering::Acquire)}
}
impl Drop for RetirementQueue {
    fn drop(&mut self) {
        // The predicate and Condvar wait must use the same mutex. Otherwise
        // notify can fall between the empty check and actually entering wait.
        {
            let _queue=self.state.queue.lock().unwrap_or_else(|e|e.into_inner());
            self.state.closing.store(true,Ordering::Release);
        }
        self.state.wake.notify_all();
        if let Some(worker)=self.worker.take(){let _=worker.join();}
        // A panicked cleanup worker cannot lose ownership of a bounded batch.
        let pending={let mut queue=self.state.queue.lock().unwrap_or_else(|e|e.into_inner());std::mem::take(&mut *queue)};
        drop(pending);
    }
}

pub(super) struct BuildInputs {
    root:PathBuf,owner:String,output:PathBuf,cache:PathBuf,main:String,
    revisions:BTreeMap<String,u64>,state:Option<Arc<ObserverState>>,worker:Option<JoinHandle<()>>,
    sender:Option<SyncSender<Result<PathBuf>>>,stop:Arc<AtomicBool>,stale:Arc<AtomicBool>,
    #[cfg(test)] pub(super) pause_on_bind:bool,
    #[cfg(test)] pause_before_ready:bool,
    #[cfg(test)] retirement_probe:Option<Box<dyn FnOnce()+Send>>,
}
fn declared_route_entries(directory:&Path)->Result<Vec<PathBuf>> {
    let absolute:PathBuf=std::path::absolute(directory)?.components().collect();
    // Enumerate complete named entries, never a partial Windows prefix. A
    // verbatim drive prefix alone has an implicit root in Rust path parsing.
    // The volume/destination anchor remains bound by directory_identity.
    let mut entries:Vec<_>=absolute.ancestors().filter(|path|path.file_name().is_some()).map(Path::to_owned).collect();
    entries.reverse();Ok(entries)
}
fn configured_route_links(directory:&Path,stop:&AtomicBool)->Result<Vec<(PathBuf,Stamp,PathBuf)>> {
    let mut pending=std::path::absolute(directory)?;let mut links=Vec::new();let mut queried=0usize;
    loop {
        check_observation_active(stop)?;let mut next=None;
        for declared in declared_route_entries(&pending)? {
            check_observation_active(stop)?;
            queried=queried.checked_add(1).filter(|n|*n<=MAX_DEPTH*MAX_DEPTH).ok_or_else(refusal)?;
            let metadata=path_metadata(&declared)?;
            if is_link(&metadata) {
                if links.len()>=MAX_DEPTH {return Err(refusal());}
                let target=fs::read_link(&declared)?;let stamp=Stamp::of(&metadata)?;
                let mut resolved=if target.is_absolute() {target.clone()}
                    else {declared.parent().ok_or_else(refusal)?.join(&target)};
                let remainder=pending.strip_prefix(&declared).map_err(|_|refusal())?;
                if !remainder.as_os_str().is_empty() {resolved.push(remainder);}
                links.push((declared,stamp,target));next=Some(resolved);break;
            }
        }
        match next {Some(path)=>pending=path,None=>return Ok(links)}
    }
}
fn entry_identity(metadata:&Metadata,path:&Path)->Result<String> {
    #[cfg(unix)] {use std::os::unix::fs::MetadataExt;let _=path;Ok(format!("{}:{}:{}:{}",metadata.dev(),metadata.ino(),metadata.uid(),metadata.mode()))}
    #[cfg(windows)] {
        let _=metadata;
        let file=open_metadata(path)?;let id=windows_identity(&file)?;
        Ok(format!("{}:{}:{}:{}",id.volume,id.index,id.created,id.attributes))
    }
    #[cfg(not(any(unix,windows)))] {let _=(metadata,path);Err(refusal())}
}
fn resolve_entry(path:&Path,stop:&AtomicBool,scan_limit:usize)->Result<(PathBuf,ExcludedEntry)> {
    check_observation_active(stop)?;
    let parent=path.parent().ok_or_else(refusal)?.canonicalize()?;
    let wanted=path.file_name().ok_or_else(refusal)?;let metadata=path_metadata(path)?;
    let identity=entry_identity(&metadata,path)?;let mut equivalent=None;let mut matches=0;
    check_observation_active(stop)?;
    for (count,item) in fs::read_dir(&parent)?.enumerate() {
        check_observation_active(stop)?;
        if count>=scan_limit {return Err(refusal());}
        let item=item?;let candidate=item.path();let current=path_metadata(&candidate)?;
        if entry_identity(&current,&candidate)?!=identity {continue;}
        if item.file_name()==wanted {
            let binding=ExcludedEntry{parent_identity:directory_identity(&path_metadata(&parent)?,&parent)?,name:item.file_name(),identity};
            return Ok((candidate,binding));
        }
        matches+=1;equivalent=Some((candidate,item.file_name()));
    }
    if matches!=1 {return Err(refusal());}
    let (candidate,name)=equivalent.ok_or_else(refusal)?;
    Ok((candidate,ExcludedEntry{parent_identity:directory_identity(&path_metadata(&parent)?,&parent)?,name,identity}))
}
fn parent_is_within_root(parent:&Path,root:&Path,stop:&AtomicBool)->Result<bool> {
    check_observation_active(stop)?;
    if parent.starts_with(root){return Ok(true);}
    let root_identity=directory_identity(&path_metadata(root)?,root)?;
    for (depth,ancestor) in parent.ancestors().enumerate() {
        check_observation_active(stop)?;
        if ancestor.file_name().is_none(){continue;}
        if depth>MAX_DEPTH {return Err(refusal());}
        if directory_identity(&path_metadata(ancestor)?,ancestor)?==root_identity {return Ok(true);}
    }
    Ok(false)
}
fn configured_local_entry(path:&Path,root:&Path,stop:&AtomicBool,scan_limit:usize)->Result<Option<(PathBuf,ExcludedEntry)>> {
    check_observation_active(stop)?;
    // The destination identity and declared links are already bound by capture.
    // A volume/share anchor has no named directory entry to exclude.
    if path.file_name().is_none() {
        return if path.has_root() {Ok(None)} else {Err(refusal())};
    }
    let parent=path.parent().ok_or_else(refusal)?.canonicalize()?;
    check_observation_active(stop)?;
    // External output/cache parents need traversal, never directory listing.
    // Resolve the on-disk entry only when its parent is inside this project.
    if !parent_is_within_root(&parent,root,stop)? {return Ok(None);}
    check_observation_active(stop)?;
    Ok(Some(resolve_entry(path,stop,scan_limit)?))
}
fn same_entry(a:&Metadata,ap:&Path,b:&Metadata,bp:&Path)->Result<bool> {
    #[cfg(unix)] {use std::os::unix::fs::MetadataExt;let _=(ap,bp);Ok(a.dev()==b.dev() && a.ino()==b.ino())}
    #[cfg(windows)] {
        let _=(a,b);
        let left=open_metadata(ap)?;
        let right=open_metadata(bp)?;
        let left=windows_identity(&left)?;let right=windows_identity(&right)?;
        Ok(left.volume==right.volume && left.index==right.index && left.created==right.created)
    }
    #[cfg(not(any(unix,windows)))] {let _=(a,ap,b,bp);Err(refusal())}
}
fn refuse_excluded_main_route(root:&Path,relative:&Path,excluded:&Exclusions,stop:&AtomicBool)->Result<()> {
    let mut route=root.to_owned();
    for component in relative.components() {
        check_observation_active(stop)?;
        route.push(component.as_os_str());let metadata=path_metadata(&route)?;
        // Compare actual entries, never casefold names. This also covers a
        // differently spelled private/configured alias on equivalent volumes.
        for protected in &excluded.paths {
            check_observation_active(stop)?;
            match fs::symlink_metadata(protected) {
                Ok(other) if same_entry(&metadata,&route,&other,protected)?=>return Err(refusal()),
                Ok(_)=>{},Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
                Err(error)=>return Err(error.into()),
            }
        }
        if is_link(&metadata) {return Err(refusal());}
    }
    Ok(())
}
fn capture_domain(root:&Path,output:&Path,cache:&Path,main:&str,stop:&AtomicBool,captures:&AtomicU64)->Result<(Exclusions,Snapshot,PathBuf)> {
    check_observation_active(stop)?;
    if root.canonicalize()?!=root {return Err(refusal());}
    // Extra enumeration work is bounded by the two caller-configured route
    // shapes plus the two private roles, never by observed source contents.
    let mut role_budget=2usize;
    for directory in [output,cache] {
        check_observation_active(stop)?;
        role_budget=role_budget.checked_add(declared_route_entries(directory)?.len()).and_then(|n|n.checked_add(1)).ok_or_else(refusal)?;
    }
    let mut excluded=Exclusions{root:root.to_owned(),paths:vec![root.join(".git"),root.join(".latexide")],routes:Vec::new(),entries:Vec::new(),role_budget};
    for directory in [output,cache] {
        check_observation_active(stop)?;
        fs::create_dir_all(directory)?;
        check_observation_active(stop)?;
        let canonical=directory.canonicalize()?;
        if root.starts_with(&canonical) {return Err(refusal());}
        check_observation_active(stop)?;
        let identity=directory_identity(&path_metadata(&canonical)?,&canonical)?;
        let links=configured_route_links(directory,stop)?;
        // Only this bounded, caller-configured link closure adds excluded-role
        // work. Source contents never change the fixed source-entry quota.
        excluded.role_budget=excluded.role_budget.checked_add(links.len()).ok_or_else(refusal)?;
        // A declared route may enter a subdirectory through an outside alias.
        // Bind each actual local entry by parent, on-disk name and node identity.
        for declared in links.iter().map(|(path,_,_)|path).chain(std::iter::once(&canonical)) {
            check_observation_active(stop)?;
            if let Some((physical,entry))=configured_local_entry(declared,root,stop,excluded.scan_limit()?)? {
                excluded.paths.push(physical);excluded.entries.push(entry);
            }
        }
        excluded.paths.push(canonical.clone());
        excluded.routes.push(ExcludedRoute{declared:directory.to_owned(),canonical,identity,links});
    }
    let relative=Path::new(main);
    if relative.is_absolute() || relative.components().any(|part|matches!(part,std::path::Component::ParentDir|std::path::Component::Prefix(_)|std::path::Component::RootDir)) {return Err(refusal());}
    let main_route=root.join(relative);
    if excluded.contains(&main_route) {return Err(refusal());}
    check_observation_active(stop)?;
    refuse_excluded_main_route(root,relative,&excluded,stop)?;
    let main_path=main_route.canonicalize()?;
    if !main_path.starts_with(root) || excluded.contains(&main_path) {return Err(refusal());}
    let admitted=observe(root,&excluded,stop,captures)?;
    if !admitted.files.contains_key(&main_path) {return Err(refusal());}
    Ok((excluded,admitted,main_path))
}
impl BuildInputs {
    /// Memory-only preparation under the Runtime lock. Raw-byte admission and
    /// all later filesystem observations happen on the owned observer worker.
    pub(super) fn prepare(workspace:&Workspace,compiler:&CompilerSettings,main:&str)->(Self,Admission) {
        let (sender,receiver)=mpsc::sync_channel(1);let stop=Arc::new(AtomicBool::new(false));let stale=Arc::new(AtomicBool::new(false));
        (Self{root:workspace.root().to_owned(),owner:workspace.capture_owner_identity(),output:compiler.output.clone(),
            cache:compiler.cache.clone(),main:main.into(),revisions:workspace.document_infos().into_iter().map(|d|(d.id,d.revision)).collect(),
            state:None,worker:None,sender:Some(sender),stop:Arc::clone(&stop),stale:Arc::clone(&stale),#[cfg(test)] pause_on_bind:false,#[cfg(test)] pause_before_ready:false,#[cfg(test)] retirement_probe:None},Admission{receiver,stop,stale})
    }
    #[cfg(test)]
    pub(super) fn capture(workspace:&Workspace,compiler:&CompilerSettings,main:&str)->Result<Self> {
        let (mut value,admission)=Self::prepare(workspace,compiler,main);value.bind("fixture")?;
        admission.wait(&AtomicBool::new(false),&workspace.root().join(main).canonicalize()?,Instant::now()+Duration::from_secs(2))?;Ok(value)
    }
    pub(super) fn terminal_stop_flag(&self)->Arc<AtomicBool> {Arc::clone(&self.stop)}
    fn signal_stop(&self) {
        self.stop.store(true,Ordering::Release);
        if let Some(state)=&self.state {state.stale.store(true,Ordering::Release);}
        if let Some(worker)=&self.worker {worker.thread().unpark();}
    }
    pub(super) fn bind(&mut self,operation:&str)->Result<()> {
        if operation.is_empty() || self.state.is_some() {return Err(refusal());}
        let sender=self.sender.take().ok_or_else(refusal)?;
        let state=Arc::new(ObserverState {binding:ObservationBinding{operation:operation.into(),owner:self.owner.clone()},
            stale:Arc::clone(&self.stale),stop:Arc::clone(&self.stop),ready:AtomicBool::new(false),admitted:OnceLock::new(),started:AtomicU64::new(0),
            completed:AtomicU64::new(0),finished:AtomicBool::new(false),input_count:AtomicU64::new(0),raw_captures:AtomicU64::new(0),
            #[cfg(test)] pause:AtomicBool::new(self.pause_on_bind),#[cfg(test)] paused:AtomicBool::new(false)});
        let root=self.root.clone();let output=self.output.clone();let cache=self.cache.clone();let main=self.main.clone();
        let shared=Arc::clone(&state);let binding=state.binding.clone();
        #[cfg(test)] let pause_before_ready=self.pause_before_ready;
        let worker=thread::Builder::new().name("build-input-observer".into()).spawn(move || {
            #[cfg(test)] pause_observer(&shared);
            let captured=if shared.stop.load(Ordering::Acquire) {Err(refusal())}
                else {capture_domain(&root,&output,&cache,&main,&shared.stop,&shared.raw_captures)};
            let (excluded,admitted,main_path)=match captured {
                Ok(value) if !shared.stop.load(Ordering::Acquire)=>value,
                result=>{
                    shared.stale.store(true,Ordering::Release);
                    let error=result.err().unwrap_or_else(refusal);let _=sender.send(Err(error));
                    shared.finished.store(true,Ordering::Release);return;
                }
            };
            #[cfg(test)] if pause_before_ready {shared.pause.store(true,Ordering::Release);pause_observer(&shared);}
            // The complete raw capture must still match before admission is
            // delivered. This narrows the window; it is not an atomic snapshot.
            if shared.stale.load(Ordering::Acquire) || !metadata_unchanged(&root,&excluded,&admitted,&shared.stop).unwrap_or(false) {
                shared.stale.store(true,Ordering::Release);let _=sender.send(Err(refusal()));
                shared.finished.store(true,Ordering::Release);return;
            }
            // Share the immutable admitted map; status never rescans disk and
            // does not clone the potentially large source-path collection.
            let admitted=Arc::new(admitted);
            if shared.admitted.set(Arc::clone(&admitted)).is_err() {
                shared.stale.store(true,Ordering::Release);let _=sender.send(Err(refusal()));
                shared.finished.store(true,Ordering::Release);return;
            }
            shared.input_count.store(admitted.files.len() as u64,Ordering::Release);
            shared.ready.store(true,Ordering::Release);let _=sender.send(Ok(main_path));
            while !shared.stop.load(Ordering::Acquire) && !shared.stale.load(Ordering::Acquire) {
                #[cfg(test)] pause_observer(&shared);
                if shared.stop.load(Ordering::Acquire) {break;}
                let Some(generation)=shared.started.load(Ordering::Acquire).checked_add(1) else {
                    shared.stale.store(true,Ordering::Release);break;
                };
                shared.started.store(generation,Ordering::Release);
                let unchanged=metadata_unchanged(&root,&excluded,&admitted,&shared.stop).unwrap_or(false);
                shared.publish(&binding,generation,unchanged);thread::park_timeout(Duration::from_millis(100));
            }
            shared.finished.store(true,Ordering::Release);
        })?;
        self.state=Some(state);self.worker=Some(worker);Ok(())
    }
    pub(super) fn stale(&self,workspace:&Workspace,operation:&str)->bool {
        let Some(state)=&self.state else {return true;};
        // No filesystem, hash, join or worker lock on GetOperation. Pending
        // admission is unavailable, distinct from a permanently stale binding.
        let invalid=self.stop.load(Ordering::Acquire) || state.stale.load(Ordering::Acquire) || state.binding.operation!=operation
            || state.binding.owner!=workspace.capture_owner_identity() || workspace.root()!=self.root
            || workspace.document_infos().iter().any(|d| d.dirty
                || self.revisions.get(&d.id).map_or_else(
                    // A newly opened clean generated/private file was never
                    // admitted. Its revision cannot invalidate source bytes.
                    || state.admitted.get().is_some_and(|snapshot|snapshot.files.contains_key(&self.root.join(&d.id))) && d.revision!=1,
                    |r|*r!=d.revision));
        if invalid {state.stale.store(true,Ordering::Release);if let Some(worker)=&self.worker {worker.thread().unpark();}}
        invalid || !state.ready.load(Ordering::Acquire)
    }
}
#[cfg(test)]
fn pause_observer(state:&ObserverState) {
    while state.pause.load(Ordering::Acquire) && !state.stop.load(Ordering::Acquire) {
        state.paused.store(true,Ordering::Release);thread::park_timeout(Duration::from_millis(1));
    }
    state.paused.store(false,Ordering::Release);
}
impl Drop for BuildInputs {
    fn drop(&mut self) {
        #[cfg(test)] if let Some(probe)=self.retirement_probe.take() {probe();}
        self.stop.store(true,Ordering::Release);
        if let Some(worker)=self.worker.take() {worker.thread().unpark();let _=worker.join();}
    }
}

#[cfg(test)]
#[path = "runtime_build_inputs_tests.rs"]
mod tests;
