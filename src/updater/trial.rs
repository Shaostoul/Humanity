//! THE TRIAL RUN (2026-12-23, docs/design/updater.md): a downloaded and checked version is started once,
//! before it takes the place of the one running, only to say its name and end. One that cannot run on this
//! computer (a library it needs is missing, the security program blocks it, the wrong kind of processor)
//! says so here, with the old version still in its place; until then it went in, and nothing brought the
//! old one back.
//!
//! WHAT THE NEW PROGRAM DOES IN IT: nothing but [`answer`]. src/program.rs looks for [`FLAG`] before its first
//! other step, so there is no window, no log, no data, settings or identity read, no network and no
//! graphics card.
//!
//! WHO GETS ONE: a version newer than the one running. An older one, picked by hand in Settings, may not know
//! the flag, and would open as itself; every version newer than one with this file knows it.
//!
//! WHAT IT DOES NOT SHOW: whether the game's graphics start on this computer. For a version that starts and
//! then stops, see crates/humanity-first, way_back.rs.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// What the new program is started with. Where HumanityOS is in two parts (crates/humanity-first), the program is the
/// small one that starts first, and the new big part's file name follows.
pub use humanity_first::RUNS_HERE as FLAG;

/// How long it may take. Its own part is a few thousandths of a second; the rest is for a security program
/// that reads all 180 MB first, on a slow disk. Past it the version counts as not running here.
const LIMIT: Duration = Duration::from_secs(60);

/// What a program started with [`FLAG`] says, and all it does (src/program.rs).
pub fn answer() -> String {
    format!("HumanityOS {} runs here", env!("CARGO_PKG_VERSION"))
}

/// Run `program`, which should be `version`, once, with its new big part's file name when it is in two. `Err` says in
/// plain words why it does not run here.
pub fn trial(program: &Path, part: Option<&str>, version: &str) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o755));
    }
    let mut command = Command::new(program);
    command.arg(FLAG).args(part);
    run(command, version, LIMIT)
}

/// [`trial`] of any command, with its time limit.
fn run(mut command: Command, version: &str, limit: Duration) -> Result<(), String> {
    use humanity_core::i18n::tf;
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let until = Instant::now() + limit;
    let mut child = start(&mut command).map_err(|e| tf("app_update.why.trial_not_started", &[("error", &e)]))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(tf("app_update.why.trial_too_long", &[("seconds", &limit.as_secs())]));
            }
            Err(e) => return Err(tf("app_update.why.trial_not_started", &[("error", &e)])),
        }
    };
    if !status.success() {
        return Err(tf("app_update.why.trial_ended", &[("how", &how(status))]));
    }
    let mut said = String::new();
    if let Some(out) = child.stdout.take() {
        let _ = out.take(1024).read_to_string(&mut said);
    }
    let wanted = format!("HumanityOS {} runs here", version.trim_start_matches('v'));
    if said.trim() != wanted {
        return Err(tf("app_update.why.trial_other", &[("said", &format!("{:?}", said.trim()))]));
    }
    Ok(())
}

/// Start it. On Windows a program whose library is missing would open the system's own error window and wait
/// for a press; the child takes this program's error mode, so that window is off while it starts, and the
/// code it ends with says the same. On Linux a file just written can be refused as "busy" for a moment,
/// while another thread's child still holds it: it is tried again for a second.
fn start(command: &mut Command) -> std::io::Result<Child> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn SetErrorMode(mode: u32) -> u32;
        }
        const NO_WINDOWS: u32 = 0x0001 | 0x0002; // SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX
        // SAFETY: plain calls that set and put back this process's own error mode.
        let before = unsafe { SetErrorMode(NO_WINDOWS) };
        let child = command.spawn();
        unsafe { SetErrorMode(before) };
        child
    }
    #[cfg(not(windows))]
    {
        let until = Instant::now() + Duration::from_secs(1);
        loop {
            match command.spawn() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && Instant::now() < until => std::thread::sleep(Duration::from_millis(20)),
                other => return other,
            }
        }
    }
}

/// How a program ended, for the line's detail: Windows' own codes as Microsoft writes them (0xC0000135: a
/// library was not found).
fn how(status: std::process::ExitStatus) -> String {
    match status.code() {
        Some(code) if code < 0 => format!("{:#010X}", code as u32),
        Some(code) => code.to_string(),
        None => status.to_string(),
    }
}

#[cfg(test)]
#[path = "trial_tests.rs"]
mod tests;
