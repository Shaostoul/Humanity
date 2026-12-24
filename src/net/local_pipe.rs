//! The local pipe's address and its client half (docs/design/base-service.md, section 8, rung 0;
//! 2026-12-15).
//!
//! WHAT. The base service (`HumanityOS --background`, src/base/) listens on a local pipe; every other
//! program of the person's (a second launch, a start-menu shortcut, from rung 1 the game) reaches it
//! through [`Client`]. What they say is `humanity_protocol::pipe`. The server half, and the only code
//! that answers, is src/base/pipe_server.rs; it shares this file's address and peer checks.
//!
//! WHERE IT LIVES. Here, in the network layer, not in src/base/: the game will reach the base service
//! through this client (the design's seam 3, `WsClient` carrying server frames over the pipe), and
//! the crate plan lets the game use the network layer but never the base service.
//!
//! ONE BASE SERVICE PER PERSON AND DATA FOLDER. The address is made from the person's account and
//! the folder that holds their config.json ([`address_for`]), so two people on one computer, or a
//! rig's sandbox beside the operator's own HumanityOS, each get their own base service and never
//! reach another's.
//!
//! WHO MAY CONNECT (rule 4 of the design: local only, openable only by this person's account).
//! - Windows: a named pipe, `\\.\pipe\HumanityOS-base-<hash>`. The server creates it with a
//!   security descriptor that lets only this account in, refuses clients from other computers
//!   (`PIPE_REJECT_REMOTE_CLIENTS`), and claims the name with `FILE_FLAG_FIRST_PIPE_INSTANCE`. Each
//!   side then checks the process at the other end ([`check_peer`]): it must run as this same
//!   account, or the connection is refused; and whether it is this very HumanityOS.exe is noted
//!   ([`Peer::same_program`]), because what it may ask depends on it (below). The client also opens
//!   the pipe at the IDENTIFICATION level, so a server that is not ours can learn who connected but
//!   never act as them (Microsoft's guidance against pipe squatting).
//! - Linux and macOS: a socket file in a folder only this account can open (`0700`, owned by it):
//!   `$XDG_RUNTIME_DIR/humanityos/` when the system gives one (it is the person's own, made by the
//!   system at sign-in), else `humanityos-<uid>/` in the temporary folder, refused if another account
//!   owns it or anyone else may enter it. The socket itself is `0600`. Since rung 1 each side also
//!   reads the peer's account from the socket (Linux `SO_PEERCRED`, macOS `getpeereid`) and refuses
//!   another; on Linux whether it is this very program is read from `/proc/<pid>/exe`. macOS has no
//!   such check here yet: there a peer of this account counts as this program (a known gap; macOS is
//!   not built today).
//!
//! THIS PROGRAM OR ANOTHER OF THIS PERSON'S (rung 1, piece 1a, 2026-12-15). Rung 0 refused any
//! program but this very file. That broke the everyday case of an update: the new exe (another file,
//! or the same path rewritten) could not even ask the old base service to stop. So the account is the
//! wall, and the program file decides only what may be asked: Play, Stop and Ping (harmless: any
//! program of this person's could end the base service or start the game anyway) from any of their
//! programs; signing and the game's line only from this very file. [`Client::connect`] still insists
//! the base service is this very program, since what it is told (from rung 1 the person's messages and
//! settings) must come from ours; [`Client::reach`] accepts any of the person's, for a launch's Play
//! or Stop.
//!
//! What this does not protect against, said plainly (the design's "What the split protects against"):
//! a program already running as the same person can read every program's memory and can run
//! HumanityOS.exe itself, so neither design protects the key from malware already on the computer.
//! The checks here keep other accounts and other computers out, and keep a different program from
//! posing as the base service.

use humanity_protocol::pipe::{self, FromBase, ToBase};
use sha2::{Digest, Sha256};
use std::io;
use std::path::{Path, PathBuf};

/// Where the base service for one person and one data folder listens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    /// Windows: the pipe's name (`\\.\pipe\...`). Elsewhere: the socket file's path.
    pub path: PathBuf,
}

/// The address for the person running this program and the data folder `config_dir` (the folder
/// holding config.json: `AppConfig::config_path()`'s parent, which follows a rig's or a portable
/// copy's own folder). The folder is canonicalised when it exists, so two spellings of one folder
/// meet at one base service; on Windows and macOS, whose file systems ignore case by default, it is
/// also lowercased (on Linux `Data` and `data` are two folders, so two base services).
pub fn address_for(config_dir: &Path) -> io::Result<Address> {
    let folder = std::fs::canonicalize(config_dir).unwrap_or_else(|_| config_dir.to_path_buf());
    let folder = folder.to_string_lossy();
    #[cfg(any(windows, target_os = "macos"))]
    let folder = folder.to_lowercase();
    platform::address(&folder)
}

/// The first 16 hex characters of the SHA-256 of `text`: names the pipe without spelling out the
/// account or the folder (Windows lists every pipe's name to every program).
fn short_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    hex::encode(&digest[..8])
}

/// The program at the other end of a pipe, checked: it runs as this person's account (a peer of
/// another account is refused before this exists).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Peer {
    /// Its process (0 when the system cannot say, macOS).
    pub pid: u32,
    /// It is this very program file (the module notes: what it may ask depends on it).
    pub same_program: bool,
}

/// A connection to the base service, past its hello: each [`Client::ask`] is one request and its
/// one answer.
pub struct Client {
    stream: platform::Stream,
    /// The base service's process (from its welcome).
    pub base_pid: u32,
}

/// What [`Client::reach`] found.
pub enum Reached {
    /// A base service of this version welcomed us.
    Welcome(Client),
    /// A base service of another version (an update replaced the exe under it): it takes one request
    /// of the stable subset, Play, Stop or Ping (`humanity_protocol::pipe`, "Across versions").
    OtherVersion { client: Client, version: String, game: bool },
}

impl Client {
    /// Connect to the base service at `addr`, check it is this person's and this program's, and say
    /// hello with `version` (the caller's `CARGO_PKG_VERSION`). `NotFound` when no base service runs
    /// there; `PermissionDenied` when something answers that is not ours; `InvalidData` with the
    /// base service's reason when it refuses (another version).
    pub fn connect(addr: &Address, version: &str) -> io::Result<Client> {
        let (stream, peer) = platform::connect(addr)?;
        if !peer.same_program {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("the pipe's server (process {}) is another program of this person's, not this one", peer.pid)));
        }
        match Self::hello(stream, version)? {
            Reached::Welcome(c) => Ok(c),
            Reached::OtherVersion { version: theirs, .. } => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service is version {theirs}, this program {version}"))),
        }
    }

    /// Reach the base service at `addr` for a launch's Play or Stop: any program of this person's
    /// account, of this version or another (the module notes). `NotFound` when none runs there.
    pub fn reach(addr: &Address, version: &str) -> io::Result<Reached> {
        let (stream, _peer) = platform::connect(addr)?;
        Self::hello(stream, version)
    }

    fn hello(mut stream: platform::Stream, version: &str) -> io::Result<Reached> {
        pipe::write_frame(&mut stream, &ToBase::Hello { version: version.to_string() })?;
        match pipe::read_frame::<_, FromBase>(&mut stream)? {
            FromBase::Welcome { version: theirs, pid } if theirs == version => Ok(Reached::Welcome(Client { stream, base_pid: pid })),
            FromBase::Welcome { version: theirs, .. } => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service welcomed version {version} as {theirs}"))),
            FromBase::OtherVersion { version: theirs, pid, game } => Ok(Reached::OtherVersion { client: Client { stream, base_pid: pid }, version: theirs, game }),
            FromBase::Refused { why } => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service refused: {why}"))),
            other => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service answered the hello with {other:?}"))),
        }
    }

    /// Send one request and read its answer.
    pub fn ask(&mut self, msg: &ToBase) -> io::Result<FromBase> {
        self.send(msg)?;
        self.answer()
    }

    /// Send one request without reading its answer yet (the selftest's stop reads it later, to prove
    /// the base service waits for that before it ends).
    pub fn send(&mut self, msg: &ToBase) -> io::Result<()> {
        pipe::write_frame(&mut self.stream, msg)
    }

    /// Read the answer to the request [`Client::send`] sent.
    pub fn answer(&mut self) -> io::Result<FromBase> {
        pipe::read_frame(&mut self.stream)
    }

    /// [`Client::connect`] to a base service just started, once it has claimed the pipe. There is no
    /// system event for "a pipe of this name now exists", so this asks again every 50 ms, for at most
    /// `within`; a base service claims the pipe within its first second. (Two programs that each start
    /// one at once meet the first: the second finds the name taken and ends.)
    pub fn wait_for(addr: &Address, version: &str, within: std::time::Duration) -> io::Result<Client> {
        let until = std::time::Instant::now() + within;
        loop {
            match Self::connect(addr, version) {
                Err(e) if e.kind() == io::ErrorKind::NotFound && std::time::Instant::now() < until => std::thread::sleep(std::time::Duration::from_millis(50)),
                other => return other,
            }
        }
    }
}

/// Start a base service: this same program with `args` (`--background` and its flags), detached from
/// the program starting it, which may be a short command or the game (piece 1f step 1: a game that
/// finds none starts one for itself). Its process id. It is told how the launch was made (`show`, as
/// the game is told, `LAUNCH_SHOW_ENV`): its parent would otherwise decide that, and a base service a
/// script started shows nothing on the screen (no notice, no click served; piece 1d). It inherits
/// the starter's environment, so a rig's sandbox folder (`HUMANITY_DATA_DIR`) and switches go with it.
pub fn start_base(args: &[&str], show: pipe::Show) -> io::Result<u32> {
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    cmd.env(pipe::LAUNCH_SHOW_ENV, pipe::launch_show_value(show));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: no console, and it outlives the program that
        // started it and any Ctrl+C sent to that one's console.
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    Ok(cmd.spawn()?.id())
}

pub use platform::{check_peer, Stream};
#[cfg(windows)]
pub use platform::current_user_sid;

/// Whether version `a` is older than `b`, read as dotted numbers (`0.1589.11` < `0.1589.12`); a part
/// that is not a number counts as 0. A launch uses it to decide whether a base service of another
/// version is the old one, to be replaced, or a newer one, to be used.
pub fn older_version(a: &str, b: &str) -> bool {
    let parts = |v: &str| v.split('.').map(|p| p.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    parts(a) < parts(b)
}

#[cfg(windows)]
mod platform {
    //! Windows: a named pipe, opened through std's file API at the IDENTIFICATION level.
    use super::{short_hash, Address, Peer};
    use std::io;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{EqualSid, GetTokenInformation, TokenUser, PSID, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION;
    use windows::Win32::System::Pipes::{GetNamedPipeServerProcessId, WaitNamedPipeW};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetExitCodeProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};

    /// The connected pipe: a std file over the pipe's handle.
    pub type Stream = std::fs::File;

    /// `ERROR_FILE_NOT_FOUND`: no pipe of that name, so no base service runs there.
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    /// `ERROR_PIPE_BUSY`: every instance is taken for a moment (the server makes the next instance
    /// right after each connection, so this passes quickly).
    const ERROR_PIPE_BUSY: i32 = 231;
    /// How long the pipe of a base service that has ended may take to go (seen: a quarter of a second).
    const LETTING_GO: std::time::Duration = std::time::Duration::from_secs(5);

    pub fn address(folder: &str) -> io::Result<Address> {
        let sid = current_user_sid()?;
        Ok(Address { path: PathBuf::from(format!(r"\\.\pipe\HumanityOS-base-{}", short_hash(&format!("{sid}\n{folder}")))) })
    }

    pub fn connect(addr: &Address) -> io::Result<(Stream, Peer)> {
        // A few tries while the pipe is busy, each waiting on the system for a free instance (never a
        // sleep loop of our own): a busy pipe means the server is between two connections.
        let until = std::time::Instant::now() + LETTING_GO;
        let mut busy = 0;
        while busy < 5 {
            match std::fs::OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION.0).open(&addr.path) {
                Ok(file) => {
                    let mut pid = 0u32;
                    unsafe { GetNamedPipeServerProcessId(HANDLE(file.as_raw_handle()), &mut pid) }.map_err(win_io)?;
                    // A base service that has ended still answers to its pipe's name until Windows has taken all of
                    // it down. Nothing runs there, and its name is free in a moment (BUG-NEW-2).
                    if has_ended(pid) && std::time::Instant::now() < until {
                        drop(file);
                        std::thread::sleep(std::time::Duration::from_millis(50));
                        continue;
                    }
                    let peer = check_peer(pid).map_err(|why| io::Error::new(io::ErrorKind::PermissionDenied, format!("the pipe's server is not this person's: {why}")))?;
                    return Ok((file, peer));
                }
                Err(e) if e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND) => return Err(io::Error::new(io::ErrorKind::NotFound, "no base service runs for this person and folder")),
                Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                    let wide: Vec<u16> = addr.path.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
                    // Up to a second for an instance; a failure just means the next try.
                    let _ = unsafe { WaitNamedPipeW(windows::core::PCWSTR(wide.as_ptr()), 1000) };
                    busy += 1;
                }
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(io::ErrorKind::TimedOut, "the base service's pipe stayed busy"))
    }

    /// The person running this program, as a SID string (`S-1-5-21-...`): the account half of the
    /// pipe's name, and the one account its security descriptor lets in.
    pub fn current_user_sid() -> io::Result<String> {
        let user = token_user(unsafe { GetCurrentProcess() })?;
        let mut text = PWSTR::null();
        unsafe { ConvertSidToStringSidW(user.sid(), &mut text) }.map_err(win_io)?;
        let out = unsafe { text.to_string() }.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        unsafe {
            let _ = LocalFree(Some(HLOCAL(text.0 as *mut core::ffi::c_void)));
        }
        out
    }

    /// Whether process `pid` has ended. One that may not be asked counts as running: `check_peer` says whose it is.
    pub fn has_ended(pid: u32) -> bool {
        const NO_SUCH_PROCESS: windows::core::HRESULT = windows::core::HRESULT::from_win32(87);
        const STILL_RUNS: u32 = 259;
        let process = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
            Ok(process) => process,
            Err(e) => return e.code() == NO_SUCH_PROCESS,
        };
        let mut code = STILL_RUNS;
        unsafe {
            let _ = GetExitCodeProcess(process, &mut code);
            let _ = CloseHandle(process);
        }
        code != STILL_RUNS
    }

    /// Check the process at the other end of a pipe (the module notes): it must run as this same
    /// account (`Err`, which says why, for the log); and whether it is this very program file.
    pub fn check_peer(pid: u32) -> Result<Peer, String> {
        if pid == std::process::id() {
            return Ok(Peer { pid, same_program: true }); // both halves in one process: the self-test and the tests
        }
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.map_err(|e| format!("process {pid} could not be opened ({e})"))?;
        let result = (|| {
            let their_user = token_user(process).map_err(|e| format!("process {pid}'s account could not be read ({e})"))?;
            let our_user = token_user(unsafe { GetCurrentProcess() }).map_err(|e| format!("this program's account could not be read ({e})"))?;
            unsafe { EqualSid(their_user.sid(), our_user.sid()) }.map_err(|_| format!("process {pid} runs as another account"))?;
            // A program whose path cannot be read is not this one (erring towards fewer rights).
            let same_program = match (image_path(process), std::env::current_exe()) {
                (Ok(theirs), Ok(ours)) => same_file(&theirs, &ours),
                _ => false,
            };
            Ok(Peer { pid, same_program })
        })();
        unsafe {
            let _ = CloseHandle(process);
        }
        result
    }

    /// Two paths name the same file: compared after canonicalising, without regard to case (Windows
    /// paths are case-insensitive, and one program may report `C:\` where another says `c:\`).
    fn same_file(a: &Path, b: &Path) -> bool {
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().to_lowercase();
        canon(a) == canon(b)
    }

    /// The full path of the program a process runs.
    fn image_path(process: HANDLE) -> io::Result<PathBuf> {
        let mut buf = vec![0u16; 32_768];
        let mut len = buf.len() as u32;
        unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len) }.map_err(win_io)?;
        Ok(PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
    }

    /// A process's TOKEN_USER, in a buffer of u64 so the structure is aligned; the SID points inside it.
    struct TokenUserBuf(Vec<u64>);

    impl TokenUserBuf {
        fn sid(&self) -> PSID {
            // SAFETY: the buffer holds a TOKEN_USER written by GetTokenInformation and is aligned for it.
            unsafe { (*(self.0.as_ptr() as *const TOKEN_USER)).User.Sid }
        }
    }

    fn token_user(process: HANDLE) -> io::Result<TokenUserBuf> {
        let mut token = HANDLE::default();
        unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }.map_err(win_io)?;
        let mut len = 0u32;
        // The first call only asks for the size (it fails with ERROR_INSUFFICIENT_BUFFER).
        let _ = unsafe { GetTokenInformation(token, TokenUser, None, 0, &mut len) };
        let mut buf = vec![0u64; (len as usize).div_ceil(8).max(1)];
        let got = unsafe { GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as *mut core::ffi::c_void), (buf.len() * 8) as u32, &mut len) };
        unsafe {
            let _ = CloseHandle(token);
        }
        got.map_err(win_io)?;
        Ok(TokenUserBuf(buf))
    }

    fn win_io(e: windows::core::Error) -> io::Error {
        io::Error::other(e.to_string())
    }
}

#[cfg(unix)]
mod platform {
    //! Linux and macOS: a socket file in a folder only this account can open (the module notes).
    use super::{short_hash, Address, Peer};
    use std::io;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    use std::path::PathBuf;

    /// The connected socket.
    pub type Stream = std::os::unix::net::UnixStream;

    pub fn address(folder: &str) -> io::Result<Address> {
        let dir = private_dir()?;
        Ok(Address { path: dir.join(format!("base-{}.sock", short_hash(folder))) })
    }

    /// The folder the socket lives in, made `0700` if it is missing, and refused unless this account
    /// owns it and nobody else may enter it.
    pub fn private_dir() -> io::Result<PathBuf> {
        // SAFETY: getuid has no preconditions and cannot fail.
        let uid = unsafe { libc::getuid() };
        let dir = match std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()) {
            Some(run) => PathBuf::from(run).join("humanityos"),
            None => std::env::temp_dir().join(format!("humanityos-{uid}")),
        };
        if !dir.exists() {
            std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
        }
        let meta = std::fs::symlink_metadata(&dir)?;
        if !meta.is_dir() || meta.uid() != uid || meta.permissions().mode() & 0o077 != 0 {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("{} is not a folder only this account can open", dir.display())));
        }
        Ok(dir)
    }

    pub fn connect(addr: &Address) -> io::Result<(Stream, Peer)> {
        let stream = match Stream::connect(&addr.path) {
            Ok(s) => s,
            Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused) => return Err(io::Error::new(io::ErrorKind::NotFound, "no base service runs for this person and folder")),
            Err(e) => return Err(e),
        };
        let peer = check_peer(&stream).map_err(|why| io::Error::new(io::ErrorKind::PermissionDenied, format!("the socket's server is not this person's: {why}")))?;
        Ok((stream, peer))
    }

    /// Check the process at the other end of a connected socket (the module notes): it must run as
    /// this same account, read from the socket itself (Linux `SO_PEERCRED`, macOS `getpeereid`); and
    /// on Linux whether it is this very program (`/proc/<pid>/exe`). macOS counts a peer of this
    /// account as this program (a known gap, the module notes).
    pub fn check_peer(stream: &Stream) -> Result<Peer, String> {
        use std::os::unix::io::AsRawFd;
        // SAFETY: getuid has no preconditions and cannot fail.
        let ours = unsafe { libc::getuid() };
        #[cfg(target_os = "linux")]
        {
            let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
            let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
            // SAFETY: the fd is the stream's open socket; cred and len are valid for the call.
            let rc = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, &mut cred as *mut libc::ucred as *mut libc::c_void, &mut len) };
            if rc != 0 {
                return Err(format!("the peer's account could not be read ({})", io::Error::last_os_error()));
            }
            if cred.uid != ours {
                return Err(format!("process {} runs as another account", cred.pid));
            }
            let pid = cred.pid as u32;
            if pid == std::process::id() {
                return Ok(Peer { pid, same_program: true });
            }
            let canon = |p: &std::path::Path| std::fs::canonicalize(p).ok();
            let theirs = canon(&PathBuf::from(format!("/proc/{pid}/exe")));
            let mine = std::env::current_exe().ok().and_then(|p| canon(&p));
            return Ok(Peer { pid, same_program: theirs.is_some() && theirs == mine });
        }
        #[cfg(not(target_os = "linux"))]
        {
            let mut uid: libc::uid_t = 0;
            let mut gid: libc::gid_t = 0;
            // SAFETY: the fd is the stream's open socket; uid and gid are valid for the call.
            if unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) } != 0 {
                return Err(format!("the peer's account could not be read ({})", io::Error::last_os_error()));
            }
            if uid != ours {
                return Err("the peer runs as another account".into());
            }
            return Ok(Peer { pid: 0, same_program: true });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One person and one folder give one address, whatever the spelling of the folder; another
    /// folder gives another, so a rig's sandbox never reaches the person's own base service.
    #[test]
    fn the_address_follows_the_person_and_the_folder() {
        let dir = humanity_core::test_temp::dir("local_pipe_address");
        let other = humanity_core::test_temp::dir("local_pipe_address_other");
        let a = address_for(&dir).unwrap();
        assert_eq!(a, address_for(&dir).unwrap(), "the same folder, the same address");
        assert_eq!(a, address_for(&dir.join(".")).unwrap(), "another spelling of the same folder");
        assert_ne!(a, address_for(&other).unwrap(), "another folder, another base service");
        let name = a.path.to_string_lossy().into_owned();
        assert!(!name.contains("local_pipe_address"), "the folder is hashed, never spelled out: {name}");
        #[cfg(windows)]
        assert!(name.starts_with(r"\\.\pipe\HumanityOS-base-"), "{name}");
    }

    /// Versions compare as numbers, part by part, so `0.1589.9` is older than `0.1589.12`.
    #[test]
    fn versions_compare_as_numbers() {
        assert!(older_version("0.1589.9", "0.1589.12"));
        assert!(older_version("0.1589.12", "0.1590.0"));
        assert!(!older_version("0.1589.12", "0.1589.12"));
        assert!(!older_version("0.1590.0", "0.1589.99"));
        assert!(older_version("0.1589", "0.1589.1"), "a shorter version of the same parts is older");
    }

    /// THE BASE SERVICE HAS JUST ENDED, and its pipe outlives it for a moment: a program that connects then is told that
    /// none runs, so that it starts one, and never that another program holds the name. Here a program that has ended,
    /// whose pipe this test keeps open and lets go of 300 ms later.
    #[cfg(windows)]
    #[test]
    fn the_pipe_of_a_base_service_that_just_ended_reads_as_none() {
        use std::io::BufRead;
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{CloseHandle, DuplicateHandle, DUPLICATE_SAME_ACCESS, HANDLE};
        let dir = humanity_core::test_temp::dir("local_pipe_ended");
        let addr = address_for(&dir).unwrap();
        let name = addr.path.file_name().unwrap().to_string_lossy().into_owned();
        let serve = format!("$p = New-Object IO.Pipes.NamedPipeServerStream('{name}'); $p.SafePipeHandle.DangerousGetHandle().ToInt64(); Start-Sleep 60");
        let mut server = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &serve]).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let mut line = String::new();
        std::io::BufReader::new(server.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
        let theirs = HANDLE(line.trim().parse::<isize>().expect("the pipe's handle") as _);
        let mut kept = HANDLE::default();
        let me = unsafe { windows::Win32::System::Threading::GetCurrentProcess() };
        unsafe { DuplicateHandle(HANDLE(server.as_raw_handle()), theirs, me, &mut kept, 0, false, DUPLICATE_SAME_ACCESS) }.unwrap();
        assert!(!platform::has_ended(server.id()), "it still runs");
        server.kill().unwrap();
        server.wait().unwrap();
        assert!(platform::has_ended(server.id()));
        let kept = kept.0 as isize;
        let lets_go = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            let _ = unsafe { CloseHandle(HANDLE(kept as _)) };
        });
        let e = Client::connect(&addr, "0.0.0").err().expect("no base service runs");
        assert_eq!(e.kind(), io::ErrorKind::NotFound, "{e}");
        lets_go.join().unwrap();
    }

    /// With nothing listening, a client is told plainly that no base service runs.
    #[test]
    fn no_base_service_reads_as_not_found() {
        let dir = humanity_core::test_temp::dir("local_pipe_nobody");
        let e = Client::connect(&address_for(&dir).unwrap(), "0.0.0").err().expect("nothing listens there");
        assert_eq!(e.kind(), io::ErrorKind::NotFound, "{e}");
    }
}
