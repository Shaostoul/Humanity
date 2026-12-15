//! The game's line to its base service (docs/design/base-service.md, rung 1 piece 1a, 2026-12-15).
//!
//! WHAT. Since piece 1a a plain launch hands the game to the person's base service, which starts it as
//! a program of its own (`HumanityOS --play`, src/base/mod.rs). As the game starts it connects back
//! over the local pipe and keeps one line open: a long poll (`ToBase::GameEvents`) whose answer waits
//! until the base service has something for the game. At this piece that is `FromBase::Focus`: a
//! second launch asked for the game, so it comes forward instead of a second game starting. Later
//! pieces carry the settings (1b) and the servers' messages (1f) over the same pipe.
//!
//! WHO GETS ONE. Any game that finds a base service at its own data folder's address: the one the
//! base service started. A game started with `--play` by a rig, in its sandbox, finds none there and
//! runs on its own, as the whole app did before the split. The client insists the base service is
//! this very program (`local_pipe::Client::connect`), and the base service gives the line only to the
//! game it started.
//!
//! EVENT-DRIVEN. The line's thread sleeps in the pipe's read; an answer queues for the frame and wakes
//! the event loop (`tray_window::wake`), so a game hidden or idle hears it at once. When the base
//! service ends, the line ends too and the game carries on alone (at this piece it still holds its key
//! and its connections itself; from piece 1f it needs the base service).
//!
//! The base service's own code (src/base/) is never named here: the crate plan keeps the game from
//! reaching it, so this talks only the pipe's messages (`humanity_protocol::pipe`) through the network
//! layer's client (`crate::net::local_pipe`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use humanity_protocol::pipe::{FromBase, ToBase};

use crate::engine::state::EngineState;
use crate::net::local_pipe::{self, Client};

/// This program's version: the base service welcomes only its own.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the base service asked, waiting for the frame.
static ASKED: Mutex<Vec<FromBase>> = Mutex::new(Vec::new());
/// Something is waiting in [`ASKED`] (one atomic load per frame when nothing is).
static WAITING: AtomicBool = AtomicBool::new(false);

/// Open the line, on a thread of its own, if a base service runs for this person and folder. Once,
/// at the game's start; returns at once.
pub(crate) fn start() {
    let spawned = std::thread::Builder::new().name("base-line".into()).spawn(run);
    if let Err(e) = spawned {
        log::warn!("[BaseLine] the line's thread could not start ({e}): a second launch cannot bring this game forward");
    }
}

fn run() {
    let config = crate::config::AppConfig::config_path();
    let folder = config.parent().map(|p| p.to_path_buf()).unwrap_or(config);
    let addr = match local_pipe::address_for(&folder) {
        Ok(a) => a,
        Err(e) => {
            log::warn!("[BaseLine] the base service's address could not be made: {e}");
            return;
        }
    };
    let mut client = match Client::connect(&addr, VERSION) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            log::info!("[BaseLine] no base service for this folder: this game runs on its own (a rig, or --play by itself)");
            return;
        }
        Err(e) => {
            log::warn!("[BaseLine] the base service could not be reached ({e}): this game runs on its own");
            return;
        }
    };
    log::info!("[BaseLine] connected to the base service (process {})", client.base_pid);
    let pid = std::process::id();
    loop {
        match client.ask(&ToBase::GameEvents { pid }) {
            Ok(FromBase::Refused { why }) => {
                log::info!("[BaseLine] the line ended: {why}");
                return;
            }
            Ok(asked) => {
                if let Ok(mut q) = ASKED.lock() {
                    q.push(asked);
                }
                WAITING.store(true, Ordering::SeqCst);
                crate::engine::tray_window::wake();
            }
            Err(e) => {
                log::info!("[BaseLine] the base service went away ({e}): this game carries on alone");
                return;
            }
        }
    }
}

/// Act on what the base service asked, once per frame (and per tick while hidden in the tray): one
/// atomic load when nothing came.
pub(crate) fn pump(state: &mut EngineState) {
    if !WAITING.swap(false, Ordering::SeqCst) {
        return;
    }
    let asked = ASKED.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
    for a in asked {
        match a {
            FromBase::Focus => {
                log::info!("[BaseLine] another launch asked for the game: bringing it forward");
                crate::engine::tray_window::show(state, true);
            }
            other => log::warn!("[BaseLine] the base service asked something this game does not know: {other:?}"),
        }
    }
}
