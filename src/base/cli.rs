//! The base service's commands for a second launch (docs/design/base-service.md, rung 0): what
//! `HumanityOS --open <page>`, `--close <page>`, `--base-stop`, `--base-check`, (piece 1c)
//! `--unlock` and `--lock`, and (piece 1e) `--tray <line>` do. Each is a short-lived program of
//! the person's that reaches the running base service over the local pipe (src/net/local_pipe.rs),
//! prints what happened and exits; a rig reads the one JSON line `--base-check` prints.
//!
//! `--open` starts the base service first when none runs, as the design says every launch will
//! ("Launching HumanityOS always goes through the base service"); since rung 1 piece 1a the plain
//! launch does the same ([`play`]).

use super::{address, verify_check, VERSION};
use crate::net::local_pipe::{older_version, Client, Reached};
use humanity_protocol::pipe::{FromBase, Show, ToBase};
use std::io;
use std::time::{Duration, Instant};

/// How long `--open` waits for a base service it started to claim the pipe.
const START_WAIT: Duration = Duration::from_secs(20);

/// `--open <page>`: ask the base service to open a tool window, starting it if none runs. 0 when the
/// window is open; 1 when the base service could not be reached or started; 2 when it refused.
pub fn open(page: &str, show: Show) -> i32 {
    let mut client = match connect_or_start(show) {
        Ok(c) => c,
        Err(e) => {
            println!("could not reach the base service: {e}");
            return 1;
        }
    };
    match client.ask(&ToBase::Open { page: page.to_string(), show }) {
        Ok(FromBase::Opened { page }) => {
            println!("the base service (process {}) opened the {page} window", client.base_pid);
            0
        }
        Ok(FromBase::Refused { why }) => {
            println!("the base service refused: {why}");
            2
        }
        Ok(other) => {
            println!("the base service answered {other:?}");
            2
        }
        Err(e) => {
            println!("the base service did not answer: {e}");
            1
        }
    }
}

/// How long a launch waits for an old base service it asked to stop to let go of the pipe.
const STOP_WAIT: Duration = Duration::from_secs(10);

/// A plain launch (piece 1a; the module notes of src/base/mod.rs): ask the person's base service to
/// start the game, or to bring it forward, starting the base service first when none runs. `show`:
/// how this launch was made (main.rs reads it with the game's own focus policy, since this short
/// program's parent is the one that tells a person's double-click from a script). `Ok` with the
/// game's process once the base service has it in hand; `Err` says why it could not be reached,
/// and the caller then runs the game in its own process as before, so a launch always opens it.
pub fn play(show: Show) -> Result<u32, String> {
    // The right to bring a window forward belongs to the program a person just started: hand it on
    // to whichever program will draw the game (the base service, then the game it starts).
    allow_foreground();
    let addr = address().map_err(|e| format!("the pipe's address could not be made: {e}"))?;
    let mut client = match Client::reach(&addr, VERSION) {
        Ok(Reached::Welcome(c)) => c,
        Ok(Reached::OtherVersion { client, version, game }) => match other_version(client, &version, game)? {
            Some(c) => c,
            None => start_and_reach(&addr, show)?,
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => start_and_reach(&addr, show)?,
        Err(e) => return Err(format!("the base service could not be reached: {e}")),
    };
    match client.ask(&ToBase::Play { show }) {
        Ok(FromBase::Playing { pid, .. }) => Ok(pid),
        Ok(other) => Err(format!("the base service answered Play with {other:?}")),
        Err(e) => Err(format!("the base service did not answer Play: {e}")),
    }
}

/// A base service of another version answered (an update replaced the exe under it). An older one
/// with no game running is asked to stop, and `None` says to start our own; with its game running, or
/// when it is the newer one, it is used: its Play starts or brings forward its own game (the update
/// applies when the person closes the game).
fn other_version(client: Client, theirs: &str, game: bool) -> Result<Option<Client>, String> {
    if game || !older_version(theirs, VERSION) {
        return Ok(Some(client));
    }
    let mut client = client;
    match client.ask(&ToBase::Stop) {
        Ok(FromBase::Stopping) => {}
        other => return Err(format!("the base service of version {theirs} answered Stop with {other:?}")),
    }
    drop(client);
    // It lets go of the pipe as its process ends; asked again every 50 ms, for at most STOP_WAIT.
    let addr = address().map_err(|e| e.to_string())?;
    let until = Instant::now() + STOP_WAIT;
    loop {
        match Client::reach(&addr, VERSION) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            _ if Instant::now() >= until => return Err(format!("the base service of version {theirs} did not stop within {} s", STOP_WAIT.as_secs())),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Start a base service for the game (`--background --for-game`: it ends with the game), and reach it.
/// Reached as any of the person's programs, as [`play`] reaches one: two launches at once from two
/// copies of HumanityOS each start one, and whichever claims the pipe first serves both.
fn start_and_reach(addr: &crate::net::local_pipe::Address, show: Show) -> Result<Client, String> {
    start_base(&["--background", "--for-game"], show).map_err(|e| format!("the base service could not be started: {e}"))?;
    let until = Instant::now() + START_WAIT;
    loop {
        match Client::reach(addr, VERSION) {
            Ok(Reached::Welcome(c) | Reached::OtherVersion { client: c, .. }) => return Ok(c),
            Err(e) if e.kind() == io::ErrorKind::NotFound && Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(format!("the base service did not answer: {e}")),
        }
    }
}

/// Windows: let any program bring a window forward until the person next presses a key or clicks
/// (`AllowSetForegroundWindow(ASFW_ANY)`). Only a program that may itself take the foreground (one a
/// person just started) can grant it; for any other the call does nothing, so a script's launch hands
/// on nothing it did not have.
fn allow_foreground() {
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" {
            fn AllowSetForegroundWindow(process_id: u32) -> i32;
        }
        const ASFW_ANY: u32 = u32::MAX;
        // SAFETY: a plain call with a constant; it only changes who may set the foreground window.
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
        }
    }
}

/// `--close <page>`: close a tool window of the running base service. 0 when it closed; 2 when no
/// such window was open; 1 when the base service could not be reached.
pub fn close(page: &str) -> i32 {
    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            println!("the pipe's address could not be made: {e}");
            return 1;
        }
    };
    match Client::connect(&addr, VERSION).and_then(|mut c| c.ask(&ToBase::Close { page: page.to_string() })) {
        Ok(FromBase::Closed { page }) => {
            println!("the {page} window closed");
            0
        }
        Ok(FromBase::Refused { why }) => {
            println!("the base service refused: {why}");
            2
        }
        Ok(other) => {
            println!("the base service answered {other:?}");
            2
        }
        Err(e) => {
            println!("could not reach the base service: {e}");
            1
        }
    }
}

/// `--unlock`: unlock the identity in the base service, the way the person chose (piece 1c): opened
/// from the key store when they chose "Remember on this device", else the unlock window asks for the
/// PIN or the passphrase. Starts the base service first when none runs, as `--open` does. 0 when it
/// is unlocked or the window asks; 1 when the base service could not be reached; 2 when it refused
/// (no identity on this computer).
pub fn unlock(show: Show) -> i32 {
    let mut client = match connect_or_start(show) {
        Ok(c) => c,
        Err(e) => {
            println!("could not reach the base service: {e}");
            return 1;
        }
    };
    match client.ask(&ToBase::Unlock { show }) {
        Ok(FromBase::Unlocked) => {
            println!("the identity is unlocked in the base service (process {})", client.base_pid);
            0
        }
        Ok(FromBase::Opened { .. }) => {
            println!("the unlock window asks for the PIN or the passphrase (base service process {})", client.base_pid);
            0
        }
        Ok(FromBase::Refused { why }) => {
            println!("the base service refused: {why}");
            2
        }
        Ok(other) => {
            println!("the base service answered {other:?}");
            2
        }
        Err(e) => {
            println!("the base service did not answer: {e}");
            1
        }
    }
}

/// `--lock`: lock the identity in the base service; it wipes the key from its memory (piece 1c). 0
/// when it is locked, or no base service runs (nothing holds the key); 1 when it could not be reached.
pub fn lock() -> i32 {
    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            println!("the pipe's address could not be made: {e}");
            return 1;
        }
    };
    match Client::connect(&addr, VERSION).and_then(|mut c| c.ask(&ToBase::Lock)) {
        Ok(FromBase::Locked) => {
            println!("the identity is locked: the base service wiped the key from its memory");
            0
        }
        Ok(other) => {
            println!("the base service answered {other:?}");
            1
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("no base service runs for this person and folder: nothing holds the key");
            0
        }
        Err(e) => {
            println!("could not reach the base service: {e}");
            1
        }
    }
}

/// `--tray <line>` (piece 1e): do what a click on the tray's menu line does (`play`, `open:chat`,
/// `unlock`, `lock`, `mute:<length>`, `unmute`, `quit`; `state` clicks nothing) and print the tray as it
/// is after, as one JSON line (`icon`, `seen`, `tooltip`, `menu`): a rig's way to the tray, which a
/// script cannot click.
/// 0 when the base service answered; 1 when none runs or it could not be reached; 2 when it refused.
pub fn tray(line: &str) -> i32 {
    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            println!("the pipe's address could not be made: {e}");
            return 1;
        }
    };
    match Client::connect(&addr, VERSION).and_then(|mut c| c.ask(&ToBase::Tray { id: line.to_string() })) {
        Ok(FromBase::Tray { icon, seen, tooltip, menu }) => {
            println!("{}", serde_json::json!({ "ok": true, "line": line, "icon": icon, "seen": seen, "tooltip": tooltip, "menu": menu }));
            0
        }
        Ok(FromBase::Refused { why }) => {
            println!("the base service refused: {why}");
            2
        }
        Ok(other) => {
            println!("the base service answered {other:?}");
            2
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("no base service runs for this person and folder");
            1
        }
        Err(e) => {
            println!("could not reach the base service: {e}");
            1
        }
    }
}

/// `--base-stop`: stop the base service for this person and folder. 0 when it stops or none runs.
pub fn stop() -> i32 {
    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            println!("the pipe's address could not be made: {e}");
            return 1;
        }
    };
    // Any version: stopping is harmless, and after an update the running base service is the old one.
    match Client::reach(&addr, VERSION) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("no base service runs for this person and folder");
            0
        }
        Err(e) => {
            println!("could not reach the base service: {e}");
            1
        }
        Ok(Reached::Welcome(mut c) | Reached::OtherVersion { client: mut c, .. }) => match c.ask(&ToBase::Stop) {
            Ok(FromBase::Stopping) => {
                println!("the base service (process {}) is stopping", c.base_pid);
                0
            }
            Ok(other) => {
                println!("the base service answered {other:?}");
                1
            }
            Err(e) => {
                println!("the base service did not answer: {e}");
                1
            }
        },
    }
}

/// `--base-check [N]`: N pings and N pipe checks (one signed round trip each, verified here), timed,
/// printed as ONE line of JSON for a rig (scripts/measure-footprint.js --base). Exit 0 when every
/// check was signed and verified; 3 when no base service runs; 4 when its identity is locked (the
/// pings are still measured); 1 on any other failure.
pub fn check(rounds: usize) -> i32 {
    let rounds = rounds.max(1);
    let addr = match address() {
        Ok(a) => a,
        Err(e) => return report_error(&format!("the pipe's address could not be made: {e}"), 1),
    };
    let t = Instant::now();
    let mut client = match Client::connect(&addr, VERSION) {
        Ok(c) => c,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return report_error("no base service runs for this person and folder", 3),
        Err(e) => return report_error(&format!("could not reach the base service: {e}"), 1),
    };
    let connect_ms = ms(t);

    let mut pings = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t = Instant::now();
        match client.ask(&ToBase::Ping) {
            Ok(FromBase::Pong { .. }) => pings.push(ms(t)),
            Ok(other) => return report_error(&format!("a ping was answered {other:?}"), 1),
            Err(e) => return report_error(&format!("a ping failed: {e}"), 1),
        }
    }
    let mut signs = Vec::with_capacity(rounds);
    let mut verifies = Vec::with_capacity(rounds);
    let mut public_key = String::new();
    let mut locked = false;
    for _ in 0..rounds {
        let mut nonce = [0u8; 32];
        if let Err(e) = getrandom::fill(&mut nonce) {
            return report_error(&format!("no random bytes: {e}"), 1);
        }
        let t = Instant::now();
        match client.ask(&ToBase::SignCheck { nonce: hex::encode(nonce) }) {
            Ok(FromBase::Signed { base_nonce, public_key: pk, signature }) => {
                signs.push(ms(t));
                let t = Instant::now();
                if let Err(e) = verify_check(&nonce, &base_nonce, &pk, &signature) {
                    return report_error(&format!("a pipe check failed to verify: {e}"), 1);
                }
                verifies.push(ms(t));
                public_key = pk;
            }
            Ok(FromBase::Locked) => {
                locked = true;
                break;
            }
            Ok(other) => return report_error(&format!("a pipe check was answered {other:?}"), 1),
            Err(e) => return report_error(&format!("a pipe check failed: {e}"), 1),
        }
    }
    // Whose key signed: the person's public key from their settings, when the settings hold one.
    let expected = crate::config::AppConfig::load().public_key_hex;
    let key_matches = (!expected.is_empty() && !public_key.is_empty()).then(|| expected == public_key);
    let line = serde_json::json!({
        "ok": !locked,
        "base_pid": client.base_pid,
        "rounds": rounds,
        "connect_ms": connect_ms,
        "ping_ms": stats(&pings),
        "signed_round_trip_ms": stats(&signs),
        "verify_ms": stats(&verifies),
        "locked": locked,
        "public_key_prefix": public_key.get(..16).unwrap_or(""),
        "matches_settings_key": key_matches,
    });
    println!("{line}");
    if locked {
        4
    } else {
        0
    }
}

/// Reach the base service, starting one (`--background`, detached) if none runs, then waiting for it
/// to claim the pipe. `show`: how this launch was made, which the base service it starts inherits.
fn connect_or_start(show: Show) -> io::Result<Client> {
    let addr = address()?;
    match Client::connect(&addr, VERSION) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        other => return other,
    }
    start_base(&["--background"], show)?;
    wait_for_base(&addr)
}

/// Start a base service (this same program with `args`), detached from this short program. It is
/// told how this launch was made (`show`, as the game is told, `LAUNCH_SHOW_ENV`): its parent is this
/// short program, which would read as a script's launch, and a base service a script started shows
/// nothing on the screen (no notice, no click served; piece 1d).
fn start_base(args: &[&str], show: Show) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    cmd.env(humanity_protocol::pipe::LAUNCH_SHOW_ENV, humanity_protocol::pipe::launch_show_value(show));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: no console, and it outlives this short program
        // and any Ctrl+C sent to its console.
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    let child = cmd.spawn()?;
    println!("started the base service (process {})", child.id());
    Ok(())
}

/// Wait for a base service just started to claim the pipe, and connect. There is no system event for
/// "a pipe of this name now exists", so this asks again every 50 ms, for at most START_WAIT; the base
/// service claims the pipe within its first second. (Two launches at once each start one; the second
/// finds the name taken and ends, and both launches meet the first.)
fn wait_for_base(addr: &crate::net::local_pipe::Address) -> io::Result<Client> {
    let until = Instant::now() + START_WAIT;
    loop {
        match Client::connect(addr, VERSION) {
            Err(e) if e.kind() == io::ErrorKind::NotFound && Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            other => return other,
        }
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The fewest, the middle and the most of `values` (milliseconds), rounded to microseconds.
fn stats(values: &[f64]) -> serde_json::Value {
    if values.is_empty() {
        return serde_json::Value::Null;
    }
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    let round = |x: f64| (x * 1000.0).round() / 1000.0;
    serde_json::json!({ "min": round(v[0]), "median": round(v[v.len() / 2]), "max": round(v[v.len() - 1]), "n": v.len() })
}

fn report_error(why: &str, code: i32) -> i32 {
    println!("{}", serde_json::json!({ "ok": false, "error": why }));
    code
}
