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
//!   side then checks the process at the other end ([`verify_peer_process`]): it must run as this
//!   same account AND be this same HumanityOS.exe. The client also opens the pipe at the
//!   IDENTIFICATION level, so a server that is not ours can learn who connected but never act as
//!   them (Microsoft's guidance against pipe squatting).
//! - Linux and macOS: a socket file in a folder only this account can open (`0700`, owned by it):
//!   `$XDG_RUNTIME_DIR/humanityos/` when the system gives one (it is the person's own, made by the
//!   system at sign-in), else `humanityos-<uid>/` in the temporary folder, refused if another account
//!   owns it or anyone else may enter it. The socket itself is `0600`.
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

/// A connection to the base service, past its hello: each [`Client::ask`] is one request and its
/// one answer.
pub struct Client {
    stream: platform::Stream,
    /// The base service's process (from its welcome).
    pub base_pid: u32,
}

impl Client {
    /// Connect to the base service at `addr`, check it is this person's and this program's, and say
    /// hello with `version` (the caller's `CARGO_PKG_VERSION`). `NotFound` when no base service runs
    /// there; `PermissionDenied` when something answers that is not ours; `InvalidData` with the
    /// base service's reason when it refuses (another version).
    pub fn connect(addr: &Address, version: &str) -> io::Result<Client> {
        let mut stream = platform::connect(addr)?;
        pipe::write_frame(&mut stream, &ToBase::Hello { version: version.to_string() })?;
        match pipe::read_frame::<_, FromBase>(&mut stream)? {
            FromBase::Welcome { version: theirs, pid } if theirs == version => Ok(Client { stream, base_pid: pid }),
            FromBase::Welcome { version: theirs, .. } => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service is version {theirs}, this program {version}"))),
            FromBase::Refused { why } => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service refused: {why}"))),
            other => Err(io::Error::new(io::ErrorKind::InvalidData, format!("the base service answered the hello with {other:?}"))),
        }
    }

    /// Send one request and read its answer.
    pub fn ask(&mut self, msg: &ToBase) -> io::Result<FromBase> {
        pipe::write_frame(&mut self.stream, msg)?;
        pipe::read_frame(&mut self.stream)
    }
}

pub use platform::verify_peer_process;
#[cfg(windows)]
pub use platform::current_user_sid;

#[cfg(windows)]
mod platform {
    //! Windows: a named pipe, opened through std's file API at the IDENTIFICATION level.
    use super::{short_hash, Address};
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
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};

    /// The connected pipe: a std file over the pipe's handle.
    pub type Stream = std::fs::File;

    /// `ERROR_FILE_NOT_FOUND`: no pipe of that name, so no base service runs there.
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    /// `ERROR_PIPE_BUSY`: every instance is taken for a moment (the server makes the next instance
    /// right after each connection, so this passes quickly).
    const ERROR_PIPE_BUSY: i32 = 231;

    pub fn address(folder: &str) -> io::Result<Address> {
        let sid = current_user_sid()?;
        Ok(Address { path: PathBuf::from(format!(r"\\.\pipe\HumanityOS-base-{}", short_hash(&format!("{sid}\n{folder}")))) })
    }

    pub fn connect(addr: &Address) -> io::Result<Stream> {
        // A few tries while the pipe is busy, each waiting on the system for a free instance (never a
        // sleep loop of our own): a busy pipe means the server is between two connections.
        for _ in 0..5 {
            match std::fs::OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION.0).open(&addr.path) {
                Ok(file) => {
                    let mut pid = 0u32;
                    unsafe { GetNamedPipeServerProcessId(HANDLE(file.as_raw_handle()), &mut pid) }.map_err(win_io)?;
                    verify_peer_process(pid).map_err(|why| io::Error::new(io::ErrorKind::PermissionDenied, format!("the pipe's server is not this person's HumanityOS: {why}")))?;
                    return Ok(file);
                }
                Err(e) if e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND) => return Err(io::Error::new(io::ErrorKind::NotFound, "no base service runs for this person and folder")),
                Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                    let wide: Vec<u16> = addr.path.as_os_str().to_string_lossy().encode_utf16().chain(Some(0)).collect();
                    // Up to a second for an instance; a failure just means the next try.
                    let _ = unsafe { WaitNamedPipeW(windows::core::PCWSTR(wide.as_ptr()), 1000) };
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

    /// Check the process at the other end of a pipe: it runs as this same account AND is this same
    /// program (the module notes). `Err` says which check failed, for the log.
    pub fn verify_peer_process(pid: u32) -> Result<(), String> {
        if pid == std::process::id() {
            return Ok(()); // both halves in one process: the self-test and the tests
        }
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.map_err(|e| format!("process {pid} could not be opened ({e})"))?;
        let result = (|| {
            let theirs = image_path(process).map_err(|e| format!("process {pid}'s program could not be read ({e})"))?;
            let ours = std::env::current_exe().map_err(|e| format!("this program's path could not be read ({e})"))?;
            if !same_file(&theirs, &ours) {
                return Err(format!("process {pid} is {}, not this program ({})", theirs.display(), ours.display()));
            }
            let their_user = token_user(process).map_err(|e| format!("process {pid}'s account could not be read ({e})"))?;
            let our_user = token_user(unsafe { GetCurrentProcess() }).map_err(|e| format!("this program's account could not be read ({e})"))?;
            unsafe { EqualSid(their_user.sid(), our_user.sid()) }.map_err(|_| format!("process {pid} runs as another account"))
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
    use super::{short_hash, Address};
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

    pub fn connect(addr: &Address) -> io::Result<Stream> {
        match Stream::connect(&addr.path) {
            Ok(s) => Ok(s),
            Err(e) if matches!(e.kind(), io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused) => Err(io::Error::new(io::ErrorKind::NotFound, "no base service runs for this person and folder")),
            Err(e) => Err(e),
        }
    }

    /// On Linux and macOS the folder's permissions are the check (only this account can reach the
    /// socket); the process at the other end is not examined yet. Rung 1 adds the peer's account
    /// (SO_PEERCRED, getpeereid) beside it.
    pub fn verify_peer_process(_pid: u32) -> Result<(), String> {
        Ok(())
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

    /// With nothing listening, a client is told plainly that no base service runs.
    #[test]
    fn no_base_service_reads_as_not_found() {
        let dir = humanity_core::test_temp::dir("local_pipe_nobody");
        let e = Client::connect(&address_for(&dir).unwrap(), "0.0.0").err().expect("nothing listens there");
        assert_eq!(e.kind(), io::ErrorKind::NotFound, "{e}");
    }
}
