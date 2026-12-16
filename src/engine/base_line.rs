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
//! EVERY GAME HAS ONE (piece 1f step 1, 2026-12-16). A game the base service started connects back to
//! it. A game that finds none at its own data folder's address (a rig's `--play` in its sandbox, `just
//! launch-bg`, the dev tools' `game_boot`, `--play` from a shell) starts one for itself
//! (`--background --for-game`, `local_pipe::start_base`: the same exe, folder and environment, told how
//! this game was launched) and connects to it; a base service with no game takes the first game that
//! asks for the line as its own, and ends when it ends. If the base service goes away while the game
//! runs, the game starts another (at most [`RESTARTS`] times in a run) and sends it the whole of its
//! settings, which the one that went away may not have written. Only when none can be started or
//! reached does the game run on its own, writing config.json itself. From step 3 the game needs the
//! base service for every signature, which is why this comes first. The client insists the base
//! service is this very program (`local_pipe::Client::connect`), and the base service gives the line
//! to one game at a time.
//!
//! EVENT-DRIVEN. The line's thread sleeps in the pipe's read; an answer queues for the frame and wakes
//! the event loop (`event_loop::wake`), so a game idle or hidden hears it at once.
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

/// How long a base service this game started may take to claim the pipe (it does within its first
/// second; a machine busy with a build is slower, as the short commands allow for).
const START_WAIT: Duration = Duration::from_secs(20);

/// How many times a run starts a base service again after one went away: one that keeps dying at once
/// must not be started forever, so after these the game runs on its own.
const RESTARTS: u32 = 3;

/// A base service was reached that has not had this game's settings: the frame sends it all of them.
static SEND_ALL: AtomicBool = AtomicBool::new(false);

/// Open the line, on a thread of its own, if a base service runs for this person and folder. Once,
/// at the game's start; returns at once. From here on the identity's own pages are the base
/// service's, in its Identity window (piece 1f step 2, gui/base_identity.rs).
pub(crate) fn start() {
    crate::gui::base_identity::keep_in_base();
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
    let mut restarts = 0;
    loop {
        let Some(mut client) = reach_or_start(&addr) else {
            if restarts > 0 {
                gone("no base service could be started again");
            }
            return;
        };
        log::info!("[BaseLine] connected to the base service (process {})", client.base_pid);
        // The settings go to the base service from now on, whether or not this game gets the line (a
        // game refused it, beside another, still must not write the file too).
        match Client::connect(&addr, VERSION).and_then(Sender::start) {
            Ok(sender) => {
                crate::config::route_settings_saves(Some(sender), "the base service is the one writer of config.json");
                if restarts > 0 {
                    SEND_ALL.store(true, Ordering::SeqCst);
                    crate::engine::event_loop::wake();
                }
            }
            Err(e) => log::warn!("[BaseLine] the settings' connection could not open ({e}): this game writes config.json itself"),
        }
        match line(&mut client) {
            Ok(why) => {
                log::info!("[BaseLine] the line ended: {why}");
                return;
            }
            Err(e) if restarts < RESTARTS => {
                restarts += 1;
                log::warn!("[BaseLine] the base service went away ({e}): starting it again for this game ({restarts} of {RESTARTS} in this run)");
            }
            Err(e) => {
                log::warn!("[BaseLine] the base service went away ({e}), for the {}th time in this run: this game carries on alone", RESTARTS + 1);
                gone("the base service went away");
                return;
            }
        }
    }
}

/// Connect to this folder's base service, starting one for this game when none runs. None when none
/// can be started or reached: the game runs on its own.
fn reach_or_start(addr: &local_pipe::Address) -> Option<Client> {
    match Client::connect(addr, VERSION) {
        Ok(c) => return Some(c),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            log::warn!("[BaseLine] the base service could not be reached ({e}): this game runs on its own");
            return None;
        }
    }
    let show = crate::engine::launch_focus::launch_show();
    match local_pipe::start_base(&["--background", "--for-game"], show) {
        Ok(pid) => log::info!("[BaseLine] no base service for this folder: started one for this game (process {pid}, {show:?})"),
        Err(e) => {
            log::warn!("[BaseLine] no base service for this folder, and none could be started ({e}): this game runs on its own");
            return None;
        }
    }
    match Client::wait_for(addr, VERSION, START_WAIT) {
        Ok(c) => Some(c),
        Err(e) => {
            log::warn!("[BaseLine] the base service this game started did not answer ({e}): this game runs on its own");
            None
        }
    }
}

/// Wait on the line for what the base service asks, queueing each for the frame. `Ok` with the base
/// service's reason when it ends the line on purpose (another game holds it); `Err` when the base
/// service went away.
fn line(client: &mut Client) -> std::io::Result<String> {
    let pid = std::process::id();
    loop {
        match client.ask(&ToBase::GameEvents { pid })? {
            FromBase::Refused { why } => return Ok(why),
            asked => {
                if let Ok(mut q) = ASKED.lock() {
                    q.push(asked);
                }
                WAITING.store(true, Ordering::SeqCst);
                crate::engine::event_loop::wake();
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
    if SEND_ALL.swap(false, Ordering::SeqCst) {
        log::info!("[BaseLine] sending the whole of the settings to the base service started again");
        state.gui_state.prefs.settings_known.forget();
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
            // An identity action in the base service's Identity window wrote identity.json (piece 1f
            // step 2): take the identity from the file as the start does.
            FromBase::IdentityChanged => crate::config::take_identity(&mut state.gui_state),
            other => log::warn!("[BaseLine] the base service asked something this game does not know: {other:?}"),
        }
    }
}
