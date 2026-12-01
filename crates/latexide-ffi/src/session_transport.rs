//! Private bounded nonblocking Session transport; v1 JSON/newline framing is unchanged.
use interprocess::local_socket::{prelude::*, Stream};
use latexide_protocol::MAX_MESSAGE_BYTES;
use std::{io::{self, Read, Write}, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
#[cfg(test)]
use std::thread;
const POLL: Duration = Duration::from_millis(5);
const DEADLINE: Duration = Duration::from_secs(3);
const IO_QUANTUM: usize = 8192;
fn check(stop: &AtomicBool, deadline: Instant, message: &'static str) -> io::Result<()> {
    if stop.load(Ordering::Acquire) { return Err(io::Error::new(io::ErrorKind::Interrupted, "IDE session stopped")); }
    if Instant::now() >= deadline { Err(io::Error::new(io::ErrorKind::TimedOut, message)) } else { Ok(()) }
}
#[cfg(test)]
fn pause(deadline: Instant) { thread::park_timeout(POLL.min(deadline.saturating_duration_since(Instant::now()))); }
/// Configure only this owned accepted stream, never process-wide SIGPIPE state.
pub(super) fn prepare(stream: &Stream) -> io::Result<()> {
    stream.set_nonblocking(true)?;
    #[cfg(target_os = "macos")] {
        use std::{ffi::{c_int, c_void}, os::fd::AsRawFd};
        unsafe extern "C" { fn setsockopt(fd: c_int, level: c_int, name: c_int, value: *const c_void, length: u32) -> c_int; }
        let Stream::UdSocket(socket) = stream;
        let enabled: c_int = 1;
        let code = unsafe { setsockopt(socket.inner().as_raw_fd(), 0xffff, 0x1022, &enabled as *const _ as *const c_void, std::mem::size_of_val(&enabled) as u32) };
        if code != 0 { return Err(io::Error::last_os_error()); }
    }
    Ok(())
}
/// One bounded read per visit. The original frame deadline starts at admission.
pub(super) struct ReadState { frame: Vec<u8>, deadline: Instant }
impl ReadState {
    pub(super) fn new() -> Self { Self { frame: Vec::with_capacity(1024), deadline: Instant::now() + DEADLINE } }
    pub(super) fn poll<R: Read>(&mut self, incoming: &mut R, stop: &AtomicBool) -> Option<io::Result<Vec<u8>>> {
        if let Err(error) = check(stop, self.deadline, "IPC request deadline exceeded") { return Some(Err(error)); }
        let mut chunk = [0u8; IO_QUANTUM];
        match incoming.read(&mut chunk) {
            Ok(0) => Some(Err(io::Error::new(io::ErrorKind::UnexpectedEof, "IPC frame ended without newline"))),
            Ok(length) => {
                let end = chunk[..length].iter().position(|byte| *byte == b'\n');
                let used = end.unwrap_or(length);
                let needed = self.frame.len() + used;
                if needed > MAX_MESSAGE_BYTES { return Some(Err(io::Error::new(io::ErrorKind::InvalidData, "IPC frame exceeds 1 MiB"))); }
                if needed > self.frame.capacity() {
                    let capacity = needed.max(self.frame.capacity().saturating_mul(2)).min(MAX_MESSAGE_BYTES);
                    self.frame.reserve_exact(capacity - self.frame.len());
                }
                self.frame.extend_from_slice(&chunk[..used]);
                #[cfg(all(test, target_os = "macos"))]
                super::stopjoin_observer::read_progress(length, self.frame.len());
                end.map(|_| Ok(std::mem::take(&mut self.frame)))
            }
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                #[cfg(all(test, target_os = "macos"))]
                super::stopjoin_observer::read_pending(error.kind(), self.frame.len());
                None
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => None,
            Err(error) => Some(Err(error)),
        }
    }
}
/// One bounded write per visit, including the unchanged trailing newline.
pub(super) struct WriteState { offset: usize, deadline: Instant }
impl WriteState {
    pub(super) fn new() -> Self { Self { offset: 0, deadline: Instant::now() + DEADLINE } }
    pub(super) fn poll<W: Write>(&mut self, outgoing: &mut W, frame: &[u8], stop: &AtomicBool) -> Option<io::Result<()>> {
        if frame.len() > MAX_MESSAGE_BYTES { return Some(Err(io::Error::new(io::ErrorKind::InvalidInput, "IPC frame exceeds 1 MiB"))); }
        if let Err(error) = check(stop, self.deadline, "IPC response deadline exceeded") { return Some(Err(error)); }
        let part = if self.offset < frame.len() { &frame[self.offset..frame.len().min(self.offset + IO_QUANTUM)] } else { b"\n" };
        match outgoing.write(part) {
            Ok(0) => Some(Err(io::Error::new(io::ErrorKind::WriteZero, "failed to write whole buffer"))),
            Ok(length) => { self.offset += length; if self.offset > frame.len() { Some(Ok(())) } else { None } }
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => None,
            Err(error) => Some(Err(error)),
        }
    }
}
/// Existing private codec controls use the same incremental product framer.
#[cfg(test)]
pub(super) fn read_frame(stream: &Stream, stop: &AtomicBool) -> io::Result<Vec<u8>> { read_with_stop(&mut &*stream, stop) }
#[cfg(test)]
pub(super) fn read_with_stop<R: Read>(incoming: &mut R, stop: &AtomicBool) -> io::Result<Vec<u8>> {
    let mut state = ReadState::new();
    loop { if let Some(result) = state.poll(incoming, stop) { return result; } pause(state.deadline); }
}
#[cfg(test)]
pub(super) fn write_frame(stream: &Stream, frame: &[u8], stop: &AtomicBool) -> io::Result<()> { write_with_stop(&mut &*stream, frame, stop) }
#[cfg(test)]
pub(super) fn write_with_stop<W: Write>(outgoing: &mut W, frame: &[u8], stop: &AtomicBool) -> io::Result<()> {
    let mut state = WriteState::new();
    loop { if let Some(result) = state.poll(outgoing, frame, stop) { return result; } pause(state.deadline); }
}
pub(super) fn poll_interval() -> Duration { POLL }
