//! The local pipe's server half: the base service listening for the person's other programs
//! (docs/design/base-service.md, section 8, rung 0; 2026-12-15).
//!
//! The address and the checks of the process at the other end are the client's
//! (src/net/local_pipe.rs, whose notes say who may connect and why); the messages are
//! `humanity_protocol::pipe`. This half claims the address, so it is also the ONE BASE SERVICE PER
//! PERSON lock: [`Listener::bind`] answers [`BindError::AlreadyRunning`] when another base service
//! holds it, and the caller hands its request to that one instead of starting a second.
//!
//! EVENT-DRIVEN (rule 5): the listening thread sleeps in the system's accept until a program connects,
//! and each connection's thread sleeps in its read until a request comes. Nothing polls.
//!
//! Each connection is one conversation ([`converse`]): the hello and its version check first, then
//! one answer per request, in order, until the program closes the pipe or asks the base service to
//! stop. A program of another version gets one request of the stable subset and no more
//! (`humanity_protocol::pipe`, "Across versions"). What a request does, and whether this peer may ask
//! it, is the caller's [`Handler`] (src/base/mod.rs), told who is asking ([`Peer`]).
//!
//! A STOP RUNS ONLY ONCE ITS ANSWER HAS BEEN READ ([`Stopper`], 2026-12-15): the process ending
//! closes every pipe instance, and a Windows instance closed with an answer unread throws it away.

use crate::net::local_pipe::{Address, Peer};
use humanity_protocol::pipe::{self, FromBase, ToBase};
use std::io::{self, Read, Write};
use std::sync::Arc;

/// What the base service does with one request, on that connection's thread, told which program of
/// the person's asks. A hello from another version reaches it too, as [`ToBase::Hello`], and its
/// answer should be [`FromBase::OtherVersion`] (which knows whether a game runs).
pub type Handler = Arc<dyn Fn(ToBase, &Peer) -> FromBase + Send + Sync>;

/// What the base service does once it has answered a stop with [`FromBase::Stopping`] and the program
/// has that answer: end (src/base/mod.rs sends its event loop `BaseEvent::Stop`). The handler only
/// answers; the stop waits for the answer to be read, because the process ending closes every pipe
/// instance and a Windows instance closed with an answer unread throws it away. Told to stop by the
/// handler itself, the base service ended 3 ms after it was asked, before the program read that it
/// was stopping (`--base-stop`: "failed to fill whole buffer", found by the connections rig,
/// 2026-12-15).
pub type Stopper = Arc<dyn Fn() + Send + Sync>;

/// How a conversation ended ([`converse`]).
#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    /// The program closed the pipe, a frame was broken, or the conversation was refused.
    Closed,
    /// The base service answered a stop with [`FromBase::Stopping`]: the caller runs its
    /// [`Stopper`] once the program has read that.
    Stop,
}

/// How a conversation whose last answer was `answer` ended.
fn ended_by(answer: &FromBase) -> Ended {
    if *answer == FromBase::Stopping {
        Ended::Stop
    } else {
        Ended::Closed
    }
}

/// Why the address could not be claimed.
#[derive(Debug)]
pub enum BindError {
    /// Another base service holds it (or, on Windows, something else does: the caller's client
    /// check then says whether it is ours).
    AlreadyRunning,
    /// The system refused for another reason.
    Io(io::Error),
}

/// The claimed address, ready to serve.
pub struct Listener(platform::Listener);

impl Listener {
    /// Claim `addr` for this base service.
    pub fn bind(addr: &Address) -> Result<Listener, BindError> {
        platform::Listener::bind(addr).map(Listener)
    }

    /// Serve on a thread of its own, each connection on a thread of its own, answering with
    /// `handler`, and calling `stop` once a stop it answered has been read. `version` is this
    /// program's, checked against every hello.
    pub fn serve(self, version: &'static str, handler: Handler, stop: Stopper) -> io::Result<std::thread::JoinHandle<()>> {
        std::thread::Builder::new().name("base-pipe".into()).spawn(move || self.0.accept_loop(version, handler, stop))
    }
}

/// One connection's conversation (the module notes). Returns when the program closes the pipe, a
/// frame is broken, or the program asked the base service to stop, saying which ([`Ended::Stop`]
/// when the stop was answered with `Stopping`: the caller stops once the program has read it).
pub fn converse<S: Read + Write>(stream: &mut S, version: &str, handler: &Handler, peer: Peer) -> Ended {
    match pipe::read_frame::<_, ToBase>(stream) {
        Ok(ToBase::Hello { version: theirs }) if theirs == version => {
            if pipe::write_frame(stream, &FromBase::Welcome { version: version.to_string(), pid: std::process::id() }).is_err() {
                return Ended::Closed;
            }
        }
        Ok(ToBase::Hello { version: theirs }) => {
            log::info!("[Base] a program of version {theirs} connected (this base service is {version}): one request of the stable subset");
            let answer = handler(ToBase::Hello { version: theirs }, &peer);
            if pipe::write_frame(stream, &answer).is_err() {
                return Ended::Closed;
            }
            let answer = match pipe::read_frame::<_, ToBase>(stream) {
                Ok(request @ (ToBase::Play { .. } | ToBase::Stop | ToBase::Ping)) => handler(request, &peer),
                Ok(other) => FromBase::Refused { why: format!("across versions only play, stop and ping are answered, not {other:?}") },
                Err(_) => return Ended::Closed,
            };
            let _ = pipe::write_frame(stream, &answer);
            return ended_by(&answer);
        }
        Ok(other) => {
            log::warn!("[Base] a connection began with {other:?} instead of the hello: refused");
            let _ = pipe::write_frame(stream, &FromBase::Refused { why: "the first message must be the hello".into() });
            return Ended::Closed;
        }
        Err(e) => {
            log::warn!("[Base] a connection closed before its hello: {e}");
            return Ended::Closed;
        }
    }
    loop {
        let request = match pipe::read_frame::<_, ToBase>(stream) {
            Ok(r) => r,
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ended::Closed, // the program closed the pipe
            Err(e) => {
                log::warn!("[Base] a connection sent a broken frame and was closed: {e}");
                return Ended::Closed;
            }
        };
        if let ToBase::Hello { .. } = request {
            let _ = pipe::write_frame(stream, &FromBase::Refused { why: "the hello comes once".into() });
            continue;
        }
        let stopping = matches!(request, ToBase::Stop);
        let answer = handler(request, &peer);
        if pipe::write_frame(stream, &answer).is_err() || stopping {
            return ended_by(&answer);
        }
    }
}

#[cfg(windows)]
mod platform {
    //! Windows: the named pipe, created with a security descriptor that admits only this account.
    use super::{converse, BindError, Ended, Handler, Stopper};
    use crate::net::local_pipe::{check_peer, current_user_sid, Address};
    use humanity_protocol::pipe::{self, FromBase};
    use std::io;
    use std::os::windows::io::FromRawHandle;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, ERROR_ACCESS_DENIED, ERROR_PIPE_CONNECTED, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
    use windows::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT};

    /// The pipe's security descriptor: a protected list granting this account, and only it, full
    /// access (SDDL `D:P(A;;GA;;;<SID>)`). Kept for the listener's life: every new instance of the
    /// pipe is created with it. Freed with the listener.
    struct Descriptor(PSECURITY_DESCRIPTOR);

    // SAFETY: the descriptor is a block of memory the system allocated for us, read only by
    // CreateNamedPipeW, and owned by this one value; moving it to the listening thread is fine.
    unsafe impl Send for Descriptor {}

    impl Drop for Descriptor {
        fn drop(&mut self) {
            unsafe {
                let _ = LocalFree(Some(HLOCAL(self.0 .0)));
            }
        }
    }

    pub struct Listener {
        name: Vec<u16>,
        descriptor: Descriptor,
        /// The first instance, made by `bind` (it is what claims the name).
        first: HANDLE,
    }

    // SAFETY: the handle is a pipe instance owned by this listener alone until it is handed to a
    // connection's thread; kernel handles may be used from any thread.
    unsafe impl Send for Listener {}

    impl Listener {
        pub fn bind(addr: &Address) -> Result<Listener, BindError> {
            let sid = current_user_sid().map_err(BindError::Io)?;
            let sddl: Vec<u16> = format!("D:P(A;;GA;;;{sid})").encode_utf16().chain(Some(0)).collect();
            let mut sd = PSECURITY_DESCRIPTOR::default();
            unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(PCWSTR(sddl.as_ptr()), SDDL_REVISION_1, &mut sd, None) }.map_err(|e| BindError::Io(io::Error::other(e.to_string())))?;
            let descriptor = Descriptor(sd);
            let name: Vec<u16> = addr.path.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
            match create(&name, &descriptor, true) {
                Ok(first) => Ok(Listener { name, descriptor, first }),
                // FILE_FLAG_FIRST_PIPE_INSTANCE: the name is taken.
                Err(e) if e.raw_os_error() == Some(ERROR_ACCESS_DENIED.0 as i32) => Err(BindError::AlreadyRunning),
                Err(e) => Err(BindError::Io(e)),
            }
        }

        pub fn accept_loop(self, version: &'static str, handler: Handler, stop: Stopper) {
            let mut next = self.first;
            loop {
                // Sleeps until a program connects. ERROR_PIPE_CONNECTED: it connected between the
                // instance's creation and this call, which is a connection too.
                let connected = match unsafe { ConnectNamedPipe(next, None) } {
                    Ok(()) => true,
                    Err(e) => e.code() == ERROR_PIPE_CONNECTED.to_hresult(),
                };
                let instance = next;
                // The next instance before this one is served, so a second program never waits on
                // the first's conversation.
                let made = create(&self.name, &self.descriptor, false);
                if connected {
                    let handler = handler.clone();
                    let stop = stop.clone();
                    let raw = instance.0 as usize;
                    let spawned = std::thread::Builder::new().name("base-pipe-client".into()).spawn(move || serve_one(HANDLE(raw as *mut core::ffi::c_void), version, &handler, &stop));
                    if let Err(e) = spawned {
                        log::error!("[Base] a connection's thread could not start: {e}");
                    }
                } else {
                    unsafe {
                        let _ = CloseHandle(instance);
                    }
                }
                match made {
                    Ok(h) => next = h,
                    Err(e) => {
                        // Rare (the system out of handles). The connections already open carry on;
                        // no new program can connect until the base service restarts, and the log says so.
                        log::error!("[Base] the pipe's next instance could not be made ({e}): no new program can connect");
                        return;
                    }
                }
            }
        }
    }

    /// One connected instance: check the program at the other end, then converse; the handle is
    /// closed when the conversation ends, and a stop it answered runs once the answer is read.
    fn serve_one(instance: HANDLE, version: &str, handler: &Handler, stop: &Stopper) {
        let mut pid = 0u32;
        let pid_ok = unsafe { GetNamedPipeClientProcessId(instance, &mut pid) }.is_ok();
        // SAFETY: the handle is this connection's own pipe instance; the file takes it and closes it.
        let mut file = unsafe { std::fs::File::from_raw_handle(instance.0) };
        let checked = if pid_ok { check_peer(pid) } else { Err("its process could not be read".to_string()) };
        let ended = match checked {
            Err(why) => {
                log::warn!("[Base] refused a connection from process {pid}: {why}");
                let _ = pipe::write_frame(&mut file, &FromBase::Refused { why: "only this person's programs may connect".into() });
                Ended::Closed
            }
            Ok(peer) => converse(&mut file, version, handler, peer),
        };
        // Wait until the program has read every answer before the handle closes (a closed instance
        // discards what is unread): FlushFileBuffers, which std calls sync_all.
        let _ = file.sync_all();
        // Only then a stop it answered: the process ending closes this instance too (`Stopper`).
        if ended == Ended::Stop {
            stop();
        }
    }

    fn create(name: &[u16], descriptor: &Descriptor, first: bool) -> io::Result<HANDLE> {
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0 .0,
            bInheritHandle: false.into(),
        };
        let mode = if first { PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE } else { PIPE_ACCESS_DUPLEX };
        let handle = unsafe {
            CreateNamedPipeW(
                PCWSTR(name.as_ptr()),
                mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                64 * 1024,
                64 * 1024,
                0,
                Some(&attributes),
            )
        };
        if handle.is_invalid() {
            Err(io::Error::last_os_error())
        } else {
            Ok(handle)
        }
    }
}

#[cfg(unix)]
mod platform {
    //! Linux and macOS: the socket file in the account's own folder (src/net/local_pipe.rs).
    use super::{converse, BindError, Ended, Handler, Stopper};
    use crate::net::local_pipe::{check_peer, Address};
    use humanity_protocol::pipe::{self, FromBase};
    use std::io;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;

    pub struct Listener {
        inner: UnixListener,
        path: PathBuf,
    }

    impl Listener {
        pub fn bind(addr: &Address) -> Result<Listener, BindError> {
            let path = addr.path.clone();
            let inner = match UnixListener::bind(&path) {
                Ok(l) => l,
                Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                    // A socket file is there: a running base service answers it; a stale one, left
                    // by a base service that ended without removing it, does not, and is replaced.
                    if UnixStream::connect(&path).is_ok() {
                        return Err(BindError::AlreadyRunning);
                    }
                    std::fs::remove_file(&path).map_err(BindError::Io)?;
                    UnixListener::bind(&path).map_err(BindError::Io)?
                }
                Err(e) => return Err(BindError::Io(e)),
            };
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(BindError::Io)?;
            Ok(Listener { inner, path })
        }

        pub fn accept_loop(self, version: &'static str, handler: Handler, stop: Stopper) {
            for stream in self.inner.incoming() {
                match stream {
                    Ok(mut stream) => {
                        let handler = handler.clone();
                        let stop = stop.clone();
                        let spawned = std::thread::Builder::new().name("base-pipe-client".into()).spawn(move || match check_peer(&stream) {
                            // What a socket's program has not read yet stays readable after the
                            // process ends, so a stop runs once its answer is written (`Stopper`).
                            Ok(peer) => {
                                if converse(&mut stream, version, &handler, peer) == Ended::Stop {
                                    stop();
                                }
                            }
                            Err(why) => {
                                log::warn!("[Base] refused a connection: {why}");
                                let _ = pipe::write_frame(&mut stream, &FromBase::Refused { why: "only this person's programs may connect".into() });
                            }
                        });
                        if let Err(e) = spawned {
                            log::error!("[Base] a connection's thread could not start: {e}");
                        }
                    }
                    Err(e) => log::warn!("[Base] a connection could not be accepted: {e}"),
                }
            }
        }
    }

    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
