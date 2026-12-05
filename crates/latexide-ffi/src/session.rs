use crate::runtime::Runtime;
use interprocess::local_socket::{prelude::*, ListenerNonblockingMode, ListenerOptions};
use latexide_core::CoreError;
use latexide_protocol::{Envelope, PROTOCOL_VERSION, Reply, SessionDescriptor, ipc};
use std::{fs::{self}, io::{self, Write}, path::PathBuf,
    sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread::{self, JoinHandle}};

#[path = "session_transport.rs"]
mod transport;
#[path = "session_startup_rollback.rs"]
mod startup_rollback;
#[cfg(all(test, target_os = "macos"))]
#[path = "session_startup_tests.rs"]
mod session_startup_tests;
#[cfg(all(test, target_os = "macos"))]
#[path = "session_lifetime_tests.rs"]
mod session_lifetime_tests;

#[cfg(all(test, target_os = "macos"))]
#[path = "session_stopjoin_observer.rs"]
pub(crate) mod stopjoin_observer;

pub struct Session { pub descriptor_path: PathBuf, stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>>, owned_descriptor: startup_rollback::OwnCreatedDescriptor }

fn random_hex(length: usize) -> io::Result<String> {
    let mut bytes = vec![0; length];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn runtime_directory() -> io::Result<PathBuf> {
    #[cfg(unix)] {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
        unsafe extern "C" { fn geteuid() -> u32; }
        let user = unsafe { geteuid() };
        let path = PathBuf::from(format!("/private/tmp/latexide-{user}"));
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error),
        }
        let metadata = fs::symlink_metadata(&path)?;
        if !metadata.is_dir() || metadata.uid() != user || metadata.permissions().mode() & 0o077 != 0 {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Unsafe IDE runtime directory"));
        }
        Ok(path)
    }
    #[cfg(windows)] {
        let root = std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA unavailable"))?;
        let path = PathBuf::from(root).join("LatexIDE/runtime");
        fs::create_dir_all(&path)?;
        Ok(path)
    }
}

impl Session {
    pub fn start(state: Arc<Mutex<Runtime>>) -> io::Result<Self> {
        let directory = runtime_directory()?;
        let session_id = format!("{}-{}", std::process::id(), random_hex(8)?);
        #[cfg(unix)]
        let endpoint = directory.join(format!("{session_id}.sock")).to_string_lossy().into_owned();
        #[cfg(windows)]
        let endpoint = format!("latexide-{session_id}");
        let options = ListenerOptions::new().name(ipc::endpoint_name(&endpoint)?);
        #[cfg(windows)]
        let options = {
            use interprocess::os::windows::{local_socket::ListenerOptionsExt, security_descriptor::SecurityDescriptor};
            let sddl = widestring::U16CString::from_str("D:P(A;;GA;;;OW)(A;;GA;;;SY)").map_err(io::Error::other)?;
            options.security_descriptor(SecurityDescriptor::deserialize(&sddl)?)
        };
        let listener = options.create_sync()?;
        listener.set_nonblocking(ListenerNonblockingMode::Accept)?;
        let descriptor_path = directory.join(format!("{session_id}.json"));
        #[cfg(all(test, target_os = "macos"))]
        let observation = stopjoin_observer::bind(&state, &descriptor_path);
        let descriptor = SessionDescriptor { version: PROTOCOL_VERSION, session_id,
            endpoint: endpoint.clone(), token: random_hex(32)?,
            project_root: state.lock().map_err(|_| io::Error::other("Runtime lock poisoned"))?.workspace.root().to_string_lossy().into_owned() };
        let mut output = startup_rollback::OwnCreatedDescriptor::create_new(&descriptor_path)?;
        #[cfg(all(test, target_os = "macos"))]
        session_startup_tests::checkpoint("created", &descriptor_path, &output)?;
        #[cfg(all(test, target_os = "macos"))]
        session_startup_tests::checkpoint("write", &descriptor_path, &output)?;
        output.write_all(&serde_json::to_vec(&descriptor)?)?;
        #[cfg(all(test, target_os = "macos"))]
        session_startup_tests::checkpoint("sync", &descriptor_path, &output)?;
        output.sync_all()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        #[cfg(all(test, target_os = "macos"))]
        session_startup_tests::checkpoint("spawn", &descriptor_path, &output)?;
        let thread = thread::Builder::new().name("latexide-ipc".into()).spawn(move || {
            #[cfg(all(test, target_os = "macos"))]
            let _worker_observation = stopjoin_observer::enter_worker(observation);
            // Single worker; at most8 admitted connections and bounded per-visit I/O.
            // Capacity saturation leaves new connections in the listener backlog;
            // it never evicts a still-valid admitted frame.
            const MAX_PENDING_CONNECTIONS: usize = 8;
            struct Pending {
                connection: interprocess::local_socket::Stream,
                reading: transport::ReadState,
                writing: Option<(Vec<u8>, transport::WriteState)>,
            }
            let mut pending: Vec<Pending> = Vec::with_capacity(MAX_PENDING_CONNECTIONS);
            'worker: while !stopping.load(Ordering::Acquire) {
                for _ in 0..MAX_PENDING_CONNECTIONS {
                    if pending.len() == MAX_PENDING_CONNECTIONS { break; }
                    if stopping.load(Ordering::Acquire) { break 'worker; }
                    let connection = match listener.accept() {
                        Ok(connection) => connection,
                        Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => break,
                        Err(_) => break 'worker,
                    };
                    if stopping.load(Ordering::Acquire) { break 'worker; }
                    #[cfg(all(test, target_os = "macos"))]
                    stopjoin_observer::accepted();
                    if transport::prepare(&connection).is_ok() {
                        pending.push(Pending { connection, reading: transport::ReadState::new(), writing: None });
                    }
                }
                let mut index = 0;
                while index < pending.len() {
                    if stopping.load(Ordering::Acquire) { break 'worker; }
                    if pending[index].writing.is_none() {
                        let frame = {
                            let slot = &mut pending[index];
                            slot.reading.poll(&mut &slot.connection, &stopping)
                        };
                        if let Some(frame) = frame {
                            if stopping.load(Ordering::Acquire) { break 'worker; }
                let reply = match frame.and_then(|frame|
                    serde_json::from_slice::<Envelope>(&frame).map_err(io::Error::other)) {
                    Ok(envelope) if envelope.version != PROTOCOL_VERSION => Reply::failure(CoreError::new("protocol_mismatch", "Eltérő session-protokoll.")),
                    Ok(envelope) if envelope.token != descriptor.token => Reply::failure(CoreError::new("unauthorized", "Érvénytelen IDE-session.")),
                    Ok(envelope) => {
                        #[cfg(all(test, target_os = "macos"))]
                        stopjoin_observer::authenticated(&state, stopping.load(Ordering::Acquire));
                        if stopping.load(Ordering::Acquire) { break 'worker; }
                        match state.try_lock() {
                            Ok(runtime) => {
                                if stopping.load(Ordering::Acquire) { break 'worker; }
                                #[cfg(all(test, target_os = "macos"))]
                                stopjoin_observer::dispatch(&state, stopping.load(Ordering::Acquire));
                                Runtime::dispatch_locked(runtime,envelope.request,"agent")
                            },
                            Err(std::sync::TryLockError::WouldBlock) => Reply::failure(CoreError::new("runtime_busy", "A dokumentummotor foglalt; próbáld újra.")),
                            Err(std::sync::TryLockError::Poisoned(_)) => Reply::failure(CoreError::new("runtime_unavailable", "A dokumentummotor nem érhető el.")),
                        }
                    },
                    Err(error) => Reply::failure(CoreError::new("invalid_request", error.to_string())),
                };

                            pending[index].writing = Some((reply.encode(), transport::WriteState::new()));
                        }
                    }
                    if stopping.load(Ordering::Acquire) { break 'worker; }
                    let finished = {
                        let slot = &mut pending[index];
                        if let Some((frame, writer)) = slot.writing.as_mut() {
                            writer.poll(&mut &slot.connection, frame, &stopping).is_some()
                        } else { false }
                    };
                    if finished { pending.swap_remove(index); } else { index += 1; }
                }
                thread::park_timeout(transport::poll_interval());
            }
        })?;
        let session = Self { descriptor_path, stop, thread: Some(thread), owned_descriptor: output };
        Ok(session)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        #[cfg(all(test, target_os = "macos"))]
        stopjoin_observer::stopped(&self.descriptor_path);
        // Wake the nonblocking accept/read/write retry without another peer.
        if let Some(thread) = self.thread.as_ref() { thread.thread().unpark(); }
        if let Some(thread) = self.thread.take() { let _ = thread.join();
            #[cfg(all(test, target_os = "macos"))]
            stopjoin_observer::joined(&self.descriptor_path);
        }
        // owned_descriptor drops after this Stop/Join body and retains the created identity.
    }
}
