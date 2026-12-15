//! The base service's commands for a second launch (docs/design/base-service.md, rung 0): what
//! `HumanityOS --open <page>`, `--close <page>`, `--base-stop` and `--base-check` do. Each is a short-lived program of
//! the person's that reaches the running base service over the local pipe (src/net/local_pipe.rs),
//! prints what happened and exits; a rig reads the one JSON line `--base-check` prints.
//!
//! `--open` starts the base service first when none runs, as the design says every launch will
//! ("Launching HumanityOS always goes through the base service"); rung 1 makes the plain launch do
//! the same.

use super::{address, verify_check, VERSION};
use crate::net::local_pipe::Client;
use humanity_protocol::pipe::{FromBase, Show, ToBase};
use std::io;
use std::time::{Duration, Instant};

/// How long `--open` waits for a base service it started to claim the pipe.
const START_WAIT: Duration = Duration::from_secs(20);

/// `--open <page>`: ask the base service to open a tool window, starting it if none runs. 0 when the
/// window is open; 1 when the base service could not be reached or started; 2 when it refused.
pub fn open(page: &str, show: Show) -> i32 {
    let mut client = match connect_or_start() {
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

/// `--base-stop`: stop the base service for this person and folder. 0 when it stops or none runs.
pub fn stop() -> i32 {
    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            println!("the pipe's address could not be made: {e}");
            return 1;
        }
    };
    match Client::connect(&addr, VERSION) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("no base service runs for this person and folder");
            0
        }
        Err(e) => {
            println!("could not reach the base service: {e}");
            1
        }
        Ok(mut c) => match c.ask(&ToBase::Stop) {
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
/// to claim the pipe.
fn connect_or_start() -> io::Result<Client> {
    let addr = address()?;
    match Client::connect(&addr, VERSION) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        other => return other,
    }
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--background").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: no console, and it outlives this short program
        // and any Ctrl+C sent to its console.
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    let child = cmd.spawn()?;
    println!("started the base service (process {})", child.id());
    // There is no system event for "a pipe of this name now exists", so this asks again every 50 ms,
    // for at most START_WAIT; the base service claims the pipe within its first second.
    let until = Instant::now() + START_WAIT;
    loop {
        match Client::connect(&addr, VERSION) {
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
