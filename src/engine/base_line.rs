//! The game's line to its base service (docs/design/base-service.md, rung 1 piece 1a, 2026-12-15).
//!
//! WHAT. Since piece 1a a plain launch hands the game to the person's base service, which starts it as
//! a program of its own (`HumanityOS --play`, src/base/mod.rs). As the game starts it connects back
//! over the local pipe and keeps one line open: a long poll (`ToBase::GameEvents`) whose answer waits
//! until the base service has something for the game. At this piece that is `FromBase::Focus`: a
//! second launch asked for the game, so it comes forward instead of a second game starting. Piece 1f
//! carries the servers' messages over the same pipe.
//!
//! THE SETTINGS (piece 1b). While a base service runs it is the one writer of config.json, so the game
//! routes its settings saves to it ([`Sender`], `config::route_settings_saves`): each save is a merge
//! patch of what changed, sent on a second connection by a thread of its own (the frame never waits
//! on the pipe, unless a save asks to wait for the disk, as it always waited). A change another
//! program made comes on the line (`FromBase::SettingsChanged`) and the game takes it
//! (`config::take_settings`). If the base service goes away, the game writes config.json itself again,
//! starting with one whole save of its settings, so a change sent and never written is not lost.
//!
//! WHO GETS ONE. Any game that finds a base service at its own data folder's address: the one the
//! base service started. A game started with `--play` by a rig, in its sandbox, finds none there and
//! runs on its own, as the whole app did before the split. The client insists the base service is
//! this very program (`local_pipe::Client::connect`), and the base service gives the line only to the
//! game it started.
//!
//! EVENT-DRIVEN. The line's thread sleeps in the pipe's read; an answer queues for the frame and wakes
//! the event loop (`event_loop::wake`), so a game idle or hidden hears it at once. When the base
//! service ends, the line ends too and the game carries on alone (at this piece it still holds its key
//! and its connections itself; from piece 1f it needs the base service).
//!
//! The base service's own code (src/base/) is never named here: the crate plan keeps the game from
//! reaching it, so this talks only the pipe's messages (`humanity_protocol::pipe`) through the network
//! layer's client (`crate::net::local_pipe`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use humanity_protocol::pipe::{FromBase, ToBase};

use crate::engine::state::EngineState;
use crate::net::local_pipe::{self, Client};

/// This program's version: the base service welcomes only its own.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the base service asked, waiting for the frame.
static ASKED: Mutex<Vec<FromBase>> = Mutex::new(Vec::new());
/// Something is waiting in [`ASKED`] (one atomic load per frame when nothing is).
static WAITING: AtomicBool = AtomicBool::new(false);
/// The base service went away with settings changes it may not have written: the frame saves the
/// whole of the settings itself, once.
static SAVE_HERE: AtomicBool = AtomicBool::new(false);

/// How long a save that waits for the disk waits for the base service before writing it here.
const SAVE_WAIT: Duration = Duration::from_secs(10);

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
    // The settings go to the base service from now on, whether or not this game gets the line (one
    // started by `--play` beside a base service it did not start still must not write the file too).
    match Client::connect(&addr, VERSION).and_then(Sender::start) {
        Ok(sender) => crate::config::route_settings_saves(Some(sender), "the base service is the one writer of config.json"),
        Err(e) => log::warn!("[BaseLine] the settings' connection could not open ({e}): this game writes config.json itself"),
    }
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
                crate::engine::event_loop::wake();
            }
            Err(e) => {
                log::info!("[BaseLine] the base service went away ({e}): this game carries on alone");
                gone("the base service went away");
                return;
            }
        }
    }
}

/// The base service is gone: this game writes config.json itself again, starting with one whole save
/// of its settings (a change sent and never written is in it).
fn gone(why: &str) {
    crate::config::route_settings_saves(None, why);
    SAVE_HERE.store(true, Ordering::SeqCst);
    crate::engine::event_loop::wake();
}

/// The game's settings saves, sent to the base service on a connection of their own (piece 1b).
struct Sender {
    tx: Mutex<mpsc::Sender<Msg>>,
}

enum Msg {
    /// A change, and where to say it was written (None: nobody waits).
    Change { patch: serde_json::Value, done: Option<mpsc::Sender<Result<(), String>>> },
    /// Answer once every change before this one is written.
    Flush(mpsc::Sender<()>),
}

impl Sender {
    /// Start the thread that sends the changes in order on `client`, its own connection.
    fn start(mut client: Client) -> std::io::Result<Arc<dyn crate::config::SettingsWriter>> {
        let (tx, rx) = mpsc::channel::<Msg>();
        std::thread::Builder::new().name("base-settings".into()).spawn(move || {
            let mut alive = true;
            // Sleeps in recv until a save comes; ends when the store lets go of the sender.
            for msg in rx {
                match msg {
                    Msg::Change { patch, done } => {
                        let result = if alive {
                            match client.ask(&humanity_protocol::pipe::ToBase::Settings { patch }) {
                                Ok(FromBase::Saved) => Ok(()),
                                Ok(FromBase::Refused { why }) => Err(why),
                                Ok(other) => Err(format!("the base service answered {other:?}")),
                                Err(e) => Err(e.to_string()),
                            }
                        } else {
                            Err("the base service went away".to_string())
                        };
                        if let Err(e) = &result {
                            if alive {
                                alive = false;
                                log::warn!("[BaseLine] the base service did not save a settings change ({e}): this game writes config.json itself");
                                gone("the base service did not save a change");
                            }
                        }
                        if let Some(done) = done {
                            let _ = done.send(result);
                        }
                    }
                    Msg::Flush(done) => {
                        let _ = done.send(());
                    }
                }
            }
        })?;
        Ok(Arc::new(Sender { tx: Mutex::new(tx) }))
    }
}

impl crate::config::SettingsWriter for Sender {
    fn write(&self, change: crate::config::SettingsPatch, wait: bool) -> Result<(), String> {
        let (done, answer) = if wait {
            let (tx, rx) = mpsc::channel();
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
        self.tx.lock().unwrap_or_else(|e| e.into_inner()).send(Msg::Change { patch: change.patch, done }).map_err(|_| "the settings' thread has ended".to_string())?;
        match answer {
            None => Ok(()),
            Some(rx) => rx.recv_timeout(SAVE_WAIT).map_err(|_| format!("the base service did not answer within {} s", SAVE_WAIT.as_secs()))?,
        }
    }

    fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        if self.tx.lock().unwrap_or_else(|e| e.into_inner()).send(Msg::Flush(tx)).is_ok() {
            let _ = rx.recv_timeout(SAVE_WAIT);
        }
    }
}

/// Act on what the base service asked, once per frame (and per tick while hidden): one
/// atomic load when nothing came.
pub(crate) fn pump(state: &mut EngineState) {
    if SAVE_HERE.swap(false, Ordering::SeqCst) {
        log::info!("[BaseLine] saving the whole of the settings here, as the base service is gone");
        state.gui_state.save_settings_soon();
    }
    if !WAITING.swap(false, Ordering::SeqCst) {
        return;
    }
    let asked = ASKED.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
    for a in asked {
        match a {
            FromBase::Focus => {
                log::info!("[BaseLine] another launch asked for the game: bringing it forward");
                crate::engine::event_loop::show(state, true);
            }
            // Another program changed the settings (a tool window, the tray): take the change.
            FromBase::SettingsChanged { patch } => crate::config::take_settings(&mut state.gui_state, &patch),
            // The person quit HumanityOS from the tray (piece 1e): save and close, as the close button does
            // (the frame's quit path, `save_before_exit`).
            FromBase::Quit => {
                log::info!("[BaseLine] the person quit HumanityOS: saving and closing");
                state.gui_state.shell.quit_requested = true;
            }
            other => log::warn!("[BaseLine] the base service asked something this game does not know: {other:?}"),
        }
    }
}
