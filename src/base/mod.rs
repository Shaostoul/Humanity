//! The base service: `HumanityOS --background` (docs/design/base-service.md; rung 0, the skeleton,
//! 2026-12-15).
//!
//! WHAT IT IS. HumanityOS becomes two programs from one file: this base service, which holds the
//! person's key and (from rung 1) their connections, duties and the tray, and the game, Project
//! Universe. Tool windows (Chat first) are drawn by the base service, so a person can chat without
//! the game holding gigabytes of world. This folder is the base service's alone: the crate plan
//! (scripts/crate-layers.json, `humanity-base`) lets it use the core, the protocol, the network layer
//! and the GUI, and lets nothing below reach back into it (the game never names it).
//!
//! RUNG 0 (this): the skeleton, measured.
//! - `--background` with no window: claims the local pipe (one base service per person and data
//!   folder), unlocks the identity the way the person chose (only "Remember on this device" opens it
//!   without them; otherwise it stays locked), and then sleeps in the event loop until the pipe wakes
//!   it (rule 5: no polling, no timer).
//! - The pipe's requests ([`handle`]): a ping, the pipe check (one signed round trip: the base service
//!   signs a hash of two nonces with the person's key, `humanity_protocol::pipe`), opening a tool
//!   window, and stopping.
//! - One tool window, Chat (tool_window.rs): the same `pages::chat::draw` the app draws, on the pages'
//!   GPU only, drawn when something changes. Not connected yet: the connection moves into the base
//!   service in rung 1, so the window shows Chat as the app does before it connects.
//! - Measured by `just measure-footprint --base` (scripts/measure-footprint.js), the numbers in the
//!   design's rung 0 section.
//!
//! RUNG 1, PIECE 1a (2026-12-15): one launch, two programs.
//! - A plain launch (a double-click, the Start menu, `just play`) is a short program
//!   ([`cli::play`]) that asks this base service to start the game, starting it first when none runs
//!   (`--background --for-game`), and ends.
//! - The base service starts the game as its own process (`HumanityOS --play`, [`spawn_game`]),
//!   passing on how the launch was made (the game's own test, its parent being Explorer, would read
//!   the base service as a script: `humanity_protocol::pipe::LAUNCH_SHOW_ENV`), and with the priority
//!   the launch had, while the base service itself drops to below normal (rule 8).
//! - The game connects back as it starts (src/engine/base_line.rs) and waits on its line
//!   (`ToBase::GameEvents`); a second launch's Play brings the running game forward through it
//!   instead of starting another.
//! - A base service started for the game ends when the game ends and no tool window is open, unless
//!   Stay connected is on (piece 1d); one started by `--background` alone keeps running.
//! - Who may ask what (`humanity_protocol::pipe`, the module notes): Play, Stop and Ping any of the
//!   person's programs, another version included; the pipe check and the game's line only this very
//!   program file, and the line only from this base service's game (since piece 1f step 1, below,
//!   the one it started or the one it took).
//!
//! RUNG 1, PIECE 1b (2026-12-15): the one writer of config.json (settings.rs). The game started by
//! this base service sends what it changed as a merge patch (`ToBase::Settings`, this very program
//! only); the tool windows hand theirs over in this process; one thread writes each change to the
//! file as it is on disk, in order, and passes it on to the game (on its line) and to every other
//! window, which take it (`config::take_settings`).
//!
//! RUNG 1, PIECE 1c (2026-12-15): the unlock rules (unlock.rs). The base service holds the identity
//! unlocked the way the person chose (only "Remember on this device" opens it without them), its tool
//! windows get copies of the one key it holds, and `ToBase::Unlock` opens the unlock window for Quick
//! PIN and Always ask: a tool window drawing the app's own PIN and passphrase forms. `ToBase::Lock`,
//! and the person's lock-after time (`lock_after_minutes`, until sign-out or restart by default),
//! drop every copy, which wipes the key from memory.
//!
//! RUNG 1, PIECE 1d (2026-12-15): the connections (links.rs) and their notices (notices.rs). With the
//! identity unlocked, no game running, and Stay connected on (`notifications.stay_connected`, the
//! setting the phone already has) or a Chat window open, the base service keeps the person's servers
//! connected with the game's own connection code, woken by what arrives rather than a tick, and
//! notifies through THE rule; the Chat window draws those same connections. It drops them the moment
//! it starts a game, or a game it did not start says it is running, and opens them again once that
//! game's process has ended: one program keeps the connections at a time.
//!
//! RUNG 1, PIECE 1e (2026-12-15): the tray icon (tray.rs) is the base service's, the game shows none:
//! Play Project Universe, Open Chat, Lock or Unlock, Mute everything and Quit HumanityOS, each through
//! the handler its pipe request runs (`ToBase::Tray` is a rig's door to the same lines). Closing the
//! game quits it; with "Keep HumanityOS running in the background" on (`notifications.background`)
//! and the icon showing, a base service started for the game stays after it, Stay connected's duty
//! with it. Quit asks the game on its line to save and close (`FromBase::Quit`), then ends.
//!
//! A CRASHED GAME (piece 1e, step 4). A game that ends with any exit code but 0 stopped unexpectedly
//! (a panic, a driver that took it down, the computer ending it). The base service stays while its
//! icon shows, whatever the background setting, and the tray says so and offers Start Project Universe
//! again and Open the crash log (game-crash.log when this run added to it, else the run's game.log);
//! after two crashes in a row with no good end between, also Start with the simplest settings (the
//! game started with `--simplest`: engine/low_impact.rs lays the lowest graphics over this run only,
//! never saved) and Report this crash (the Bugs page in a window of its own, its Send my log panel
//! open). Where no icon shows, the base service says so in its log and ends with the game. When the
//! version came with an update and has never once ended well, two crashes in a row also bring Go back to the
//! version before (crates/humanity-first, way_back.rs), which asks first, in a program run of its own.
//! And a window says why it stopped (2026-12-31, docs/design/crash-window.md; gui/pages/crash.rs), unless another
//! program ended it or the computer was shutting down.
//!
//! EVERY GAME HAS ONE (piece 1f step 1, 2026-12-16). A game started by `--play` (a rig, `just
//! launch-bg`, the dev tools, a shell) that finds no base service at its folder's address starts one
//! for itself (`--background --for-game`, src/engine/base_line.rs) and asks for the line; a base
//! service with no game takes the first game that asks as its own (`BaseApp::adopt_game`),
//! watching its process (`wait_for_exit`, which reads its exit code on Windows; elsewhere the system
//! gives none for a process this one did not start, so there its end never counts as a crash), and
//! ends with it as with a game it started. A second game asking while one runs is refused, as before.
//!
//! WHAT IT DOES NOT DO YET, so nobody relies on it: no calls, no notices of its own while the game
//! runs, and no signing for other programs beyond the pipe check; the game holds its own key until
//! piece 1f. Stopping the base service (`--base-stop`) leaves a running game running; the tray's
//! Quit ends both.

pub mod cli;
pub mod links;
pub mod notices;
pub mod pipe_server;
pub mod settings;
pub mod tool_window;
pub mod tray;
pub mod unlock;

use crate::net::keys::{IdentityKeys, Signing};
use crate::net::local_pipe::{self, Address, Peer};
use humanity_protocol::pipe::{self, FromBase, Show, ToBase};
use pipe_server::{BindError, Handler, Listener};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

/// This program's version: both ends of the pipe must be the same file (`humanity_protocol::pipe`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The pages a tool window can draw at rung 0.
pub const TOOL_PAGES: &[&str] = &["chat"];

/// How long a pipe request waits for the event loop to open a window before it answers.
const OPEN_WAIT: Duration = Duration::from_secs(30);

/// How long a base service started for the game waits for the launch's Play before it ends: the
/// launch that started it asks within a second, so this only ends one whose launch died meanwhile.
const PLAY_WAIT: Duration = Duration::from_secs(120);

/// The game this base service started, as the pipe's threads see it (the event loop owns the rest).
#[derive(Default)]
struct GameSlot {
    /// Its process, while it runs or starts.
    pid: Option<u32>,
    /// Its line: what the base service asks of it next, waited for by its `GameEvents`.
    events: Option<Arc<Mutex<mpsc::Receiver<FromBase>>>>,
    /// The line's sending half, for the settings writer's thread (a change another program made goes
    /// to the game, piece 1b). Dropped with the slot when the game ends, as the event loop's is.
    line: Option<mpsc::Sender<FromBase>>,
}

/// The game slot, shared by the event loop and the pipe's threads.
type Shared = Arc<Mutex<GameSlot>>;

/// What the pipe's threads ask of the event loop, which owns every window.
pub enum BaseEvent {
    /// Open (or bring forward) a tool window; the answer goes back on `reply`.
    Open { page: String, show: Show, reply: mpsc::Sender<FromBase> },
    /// Close a tool window (as its own close button would); the answer goes back on `reply`.
    Close { page: String, reply: mpsc::Sender<FromBase> },
    /// Start the game, or bring it forward (`ToBase::Play`); the answer goes back on `reply`.
    Play { show: Show, reply: mpsc::Sender<FromBase> },
    /// The game's process ended, with its exit code when it had one. `known`: false when this system
    /// cannot read the exit code of a process this base service did not start (an adopted game off
    /// Windows), so its end says nothing about a crash.
    GameEnded { pid: u32, code: Option<i32>, known: bool },
    /// A game this base service did not start asks for the line while it has none (piece 1f step 1: a
    /// game started by `--play`, which started this base service for itself): take it as the game
    /// (`true` on `reply`), or not, when a game came first.
    Adopt { pid: u32, reply: mpsc::Sender<bool> },
    /// The settings changed (written by the one writer, piece 1b): every tool window but the one that
    /// made the change takes it.
    SettingsChanged { patch: serde_json::Value, from: settings::MadeBy },
    /// Unlock the identity the way the person chose (`ToBase::Unlock`, piece 1c); the answer goes back
    /// on `reply`.
    Unlock { show: Show, reply: mpsc::Sender<FromBase> },
    /// Lock the identity: every copy of the key goes (`ToBase::Lock`); the answer goes back on `reply`.
    Lock { reply: mpsc::Sender<FromBase> },
    /// A connection has something (net/ws_client.rs `wake`): the loop runs the links (piece 1d).
    Wake,
    /// A notice of ours was clicked (notifications::toast `take_clicks`).
    Clicked,
    /// A game this base service did not start says it is running (its line was asked for): the links
    /// close until its process ends, since one program keeps the connections at a time.
    OtherGame { pid: u32 },
    /// That game's process ended.
    OtherGameEnded { pid: u32 },
    /// A click on the tray: a menu line or the icon (src/base/tray.rs, piece 1e).
    Tray(tray::Click),
    /// Do what the tray's menu line `id` does (`ToBase::Tray`: a rig's door, since a script's tray
    /// cannot be clicked); the answer, the tray as it is after, goes back on `reply`.
    TrayLine { id: String, reply: mpsc::Sender<FromBase> },
    /// Stop the base service.
    Stop,
}

/// The folder that holds the person's config.json (a rig's or a portable copy's own).
pub fn config_dir() -> std::path::PathBuf {
    let path = crate::config::AppConfig::config_path();
    path.parent().map(|p| p.to_path_buf()).unwrap_or(path)
}

/// The pipe's address for this person and folder.
pub fn address() -> std::io::Result<Address> {
    local_pipe::address_for(&config_dir())
}

/// `HumanityOS --background`: run the base service until it is asked to stop. `for_game`: a plain
/// launch started it (`--for-game`), so it ends with the game (the module notes). The exit code: 0
/// after a stop, or when another base service already runs for this person (it keeps running); 1
/// when it could not start.
/// `person`: a person started it, or a launch a person made (program.rs reads it with the game's own focus
/// policy); a base service a script started shows nothing on the screen (piece 1d, notices.rs).
pub fn run_background(for_game: bool, person: bool) -> i32 {
    crate::log_files::init(crate::log_files::BASE_LOGS);
    let started = Instant::now();
    log::info!("[Base] starting: the base service, rung 1 piece 1a{} (docs/design/base-service.md)", if for_game { ", for the game" } else { "" });

    let addr = match address() {
        Ok(a) => a,
        Err(e) => {
            log::error!("[Base] the pipe's address could not be made: {e}");
            return 1;
        }
    };
    let listener = match Listener::bind(&addr) {
        Ok(l) => l,
        Err(BindError::AlreadyRunning) => {
            // Say whose it is: ours answers the hello; anything else is refused by the client's checks.
            match local_pipe::Client::connect(&addr, VERSION) {
                Ok(c) => log::info!("[Base] a base service already runs for this person and folder (process {}): this start ends", c.base_pid),
                Err(e) => log::error!("[Base] the pipe's name is taken, and not by a base service of ours: {e}"),
            }
            return 0;
        }
        Err(BindError::Io(e)) => {
            log::error!("[Base] the pipe could not be claimed: {e}");
            return 1;
        }
    };

    // Rule 8: the base service runs below normal priority; the game it starts gets the launch's own.
    let game_priority = priority::lower_own();

    let event_loop = match EventLoop::<BaseEvent>::with_user_event().build() {
        Ok(el) => el,
        Err(e) => {
            log::error!("[Base] the event loop could not start: {e}");
            return 1;
        }
    };
    let proxy = event_loop.create_proxy();
    let shared: Shared = Arc::new(Mutex::new(GameSlot::default()));

    // The one writer of config.json (piece 1b; src/base/settings.rs): the game's changes come over
    // the pipe, the tool windows' in this process, and each written change goes to the others.
    let writer = match settings::Writer::start(crate::config::write_settings_patch, pass_on(proxy.clone(), shared.clone())) {
        Ok(w) => w,
        Err(e) => {
            log::error!("[Base] the settings writer's thread could not start: {e}");
            return 1;
        }
    };
    crate::config::route_settings_saves(Some(Arc::new(settings::InProcess(writer.clone()))), "the base service is the one writer of config.json");

    // After the writer is routed, so anything the unlock saves goes through it as well. The one
    // holder of the unlocked identity (piece 1c; unlock.rs), opened the way the person chose.
    let held = unlock::Held::default();
    let mut lock_after = unlock::LockAfter::new(crate::config::AppConfig::load().lock_after_minutes);
    match unlock::open_by_choice() {
        unlock::Way::Opened(keys) => {
            log::info!("[Base] the identity is unlocked ({}...)", humanity_core::text::prefix(&keys.public_key_hex(), 16));
            held.set(keys);
            lock_after.unlocked(std::time::SystemTime::now());
        }
        unlock::Way::Ask(form) => log::info!("[Base] the identity is locked until the person unlocks it ({form:?}): the pipe check answers Locked"),
        unlock::Way::Nothing => log::info!("[Base] there is no identity on this computer yet: the pipe check answers Locked"),
    }

    // A connection's frame, a history read and a solved sign-in puzzle wake the loop (piece 1d): one
    // event at a time, however many arrive before the loop runs (`WAKE_SENT`).
    let waker = proxy.clone();
    crate::net::ws_client::set_waker(Box::new(move || {
        if !WAKE_SENT.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let _ = waker.send_event(BaseEvent::Wake);
        }
    }));
    // The person's notification settings: Stay connected, the tray's switch and its Mute everything
    // (kept up to date from every change the writer passes on, `notifications_after`).
    let notif = crate::config::AppConfig::load().notifications;
    // The tray (piece 1e): its clicks wake the loop; the icon itself is made from the loop, once it runs.
    let to_loop = proxy.clone();
    let tray = tray::Tray::new(person, move |c| {
        let _ = to_loop.send_event(BaseEvent::Tray(c));
    });

    let stopper = proxy.clone();
    let stop: pipe_server::Stopper = Arc::new(move || {
        let _ = stopper.send_event(BaseEvent::Stop);
    });
    if let Err(e) = listener.serve(VERSION, handler(held.clone(), proxy.clone(), started, shared.clone(), writer.clone()), stop) {
        log::error!("[Base] the pipe's thread could not start: {e}");
        return 1;
    }
    log::info!("[Base] ready: listening at {} after {:.0} ms; sleeping until a program asks", addr.path.display(), started.elapsed().as_secs_f64() * 1000.0);

    let mut app = BaseApp {
        windows: Vec::new(),
        game: None,
        held,
        lock_after,
        shared,
        proxy,
        game_priority,
        play_by: for_game.then(|| Instant::now() + PLAY_WAIT),
        for_game,
        links: None,
        notices: notices::Notices::new(person),
        person,
        notif,
        other_game: None,
        clicks_on: false,
        tray,
        writer,
        quitting: false,
        crashes: 0,
        crash_log: None,
        stopped: None,
        can_go_back: false,
    };
    if let Err(e) = event_loop.run_app(&mut app) {
        log::error!("[Base] the event loop ended with an error: {e}");
        return 1;
    }
    log::info!("[Base] stopped after {:.1} s", started.elapsed().as_secs_f64());
    0
}

/// Where a written settings change goes (piece 1b): to the game on its line unless the game made it,
/// and to the event loop for the tool windows, which skip the window that made it.
fn pass_on(proxy: EventLoopProxy<BaseEvent>, shared: Shared) -> impl Fn(settings::MadeBy, &serde_json::Value) + Send + 'static {
    move |from, patch| {
        let line = match shared.lock() {
            // A program over the pipe with no process id (the system did not say) is taken to be the
            // game: it is the only program that sends settings.
            Ok(slot) => match from {
                settings::MadeBy::Program(pid) if pid == 0 || slot.pid == Some(pid) => None,
                _ => slot.line.clone(),
            },
            Err(_) => None,
        };
        if let Some(line) = line {
            let _ = line.send(FromBase::SettingsChanged { patch: patch.clone() });
        }
        let _ = proxy.send_event(BaseEvent::SettingsChanged { patch: patch.clone(), from });
    }
}

/// The pipe's requests (the module notes), answered on each connection's thread. Windows and the game
/// are the event loop's, so opening one is asked of it and waited for.
fn handler(held: unlock::Held, proxy: EventLoopProxy<BaseEvent>, started: Instant, shared: Shared, writer: Arc<settings::Writer>) -> Handler {
    Arc::new(move |request, peer| {
        if let ToBase::Settings { patch } = request {
            if let Some(refused) = not_allowed(&ToBase::Settings { patch: serde_json::Value::Null }, peer) {
                log::warn!("[Base] refused a settings change from process {}: another program of this person's", peer.pid);
                return refused;
            }
            // Written in order with every other change before it is answered (src/base/settings.rs).
            return match writer.submit(patch, settings::MadeBy::Program(peer.pid), true) {
                Ok(()) => FromBase::Saved,
                Err(why) => FromBase::Refused { why },
            };
        }
        handle(request, peer, &held, &proxy, started, &shared)
    })
}

fn handle(request: ToBase, peer: &Peer, held: &unlock::Held, proxy: &EventLoopProxy<BaseEvent>, started: Instant, shared: &Shared) -> FromBase {
    if let Some(refused) = not_allowed(&request, peer) {
        log::warn!("[Base] refused {request:?} from process {}: another program of this person's", peer.pid);
        return refused;
    }
    match request {
        ToBase::Ping => FromBase::Pong { pid: std::process::id(), up_ms: started.elapsed().as_millis() as u64 },
        // A hello from another version (pipe_server::converse): say ours, and whether the game runs.
        ToBase::Hello { .. } => FromBase::OtherVersion { version: VERSION.to_string(), pid: std::process::id(), game: shared.lock().map(|s| s.pid.is_some()).unwrap_or(false) },
        // A copy of the held key for this one signature, dropped after it (a lock meanwhile wipes the
        // key once this copy goes).
        ToBase::SignCheck { nonce } => sign_check(&nonce, held.get().as_ref()),
        ToBase::Play { show } => {
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::Play { show, reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the game did not start in time".into() })
        }
        ToBase::GameEvents { pid } => game_events(
            pid,
            peer,
            shared,
            &|other| {
                let _ = proxy.send_event(BaseEvent::OtherGame { pid: other });
            },
            &|game| {
                let (reply, answer) = mpsc::channel();
                proxy.send_event(BaseEvent::Adopt { pid: game, reply }).is_ok() && answer.recv_timeout(OPEN_WAIT).unwrap_or(false)
            },
        ),
        ToBase::Open { page, show } => {
            if !TOOL_PAGES.contains(&page.as_str()) {
                return FromBase::Refused { why: format!("no tool window draws \"{page}\" yet (rung 0 has {TOOL_PAGES:?})") };
            }
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::Open { page, show, reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the window did not open in time".into() })
        }
        ToBase::Close { page } => {
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::Close { page, reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the window did not close in time".into() })
        }
        // Only answered here: the event loop is told once the program has read the answer (the
        // `Stopper` given to serve), or the base service could end before it was read.
        ToBase::Stop => {
            log::info!("[Base] asked to stop over the pipe");
            FromBase::Stopping
        }
        // The windows hold copies of the key, so unlocking and locking are the event loop's.
        ToBase::Unlock { show } => {
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::Unlock { show, reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the unlock did not finish in time".into() })
        }
        ToBase::Lock => {
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::Lock { reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the lock did not finish in time".into() })
        }
        // What a click on the tray's menu line does (piece 1e): the same handlers its lines run.
        ToBase::Tray { id } => {
            let (reply, answer) = mpsc::channel();
            if proxy.send_event(BaseEvent::TrayLine { id, reply }).is_err() {
                return FromBase::Refused { why: "the base service is stopping".into() };
            }
            answer.recv_timeout(OPEN_WAIT).unwrap_or_else(|_| FromBase::Refused { why: "the tray did not answer in time".into() })
        }
        // Answered by the handler, which holds the settings writer (`handler`).
        ToBase::Settings { .. } => FromBase::Refused { why: "the settings are written by the handler".into() },
    }
}

/// Whether `peer` may ask `request` (`humanity_protocol::pipe`, "Who may ask what"): `None` when it
/// may. Every peer is this person's (the server half refused any other account); signing, the game's
/// line and writing the settings are this very program's alone, and the rest is harmless (Unlock only
/// shows the unlock window or does what the person's own choice lets the device do; Lock only takes
/// away).
fn not_allowed(request: &ToBase, peer: &Peer) -> Option<FromBase> {
    match request {
        ToBase::SignCheck { .. } | ToBase::GameEvents { .. } | ToBase::Settings { .. } if !peer.same_program => Some(FromBase::Refused { why: "only this very program may ask that".into() }),
        _ => None,
    }
}

/// The game's line (`humanity_protocol::pipe`, the module notes): wait for the next thing asked of
/// the game. Only for this very program (checked by [`not_allowed`]), and only for this base service's
/// game: the one it started, or, while it has none, the first game that asks (`adopt`, piece 1f step
/// 1: a game started by `--play`, by a rig or a shell, starts a base service for itself and asks).
/// Another game asking while one runs is refused the line, and named to `other_game` (the event loop
/// then closes its connections until that game ends, piece 1d).
fn game_events(pid: u32, peer: &Peer, shared: &Shared, other_game: &dyn Fn(u32), adopt: &dyn Fn(u32) -> bool) -> FromBase {
    // Only a game that is the process asking (the system named it) is taken or named: anything else
    // could not be watched for its end.
    let asker = peer.pid == pid && pid != 0;
    let mine = |slot: &GameSlot| if slot.pid == Some(pid) && (peer.pid == pid || peer.pid == 0) { slot.events.clone() } else { None };
    let (mut events, free) = match shared.lock() {
        Ok(slot) => (mine(&slot), slot.pid.is_none()),
        Err(_) => (None, false),
    };
    if events.is_none() && free && asker && adopt(pid) {
        events = shared.lock().ok().and_then(|slot| mine(&slot));
    }
    let Some(events) = events else {
        if asker {
            other_game(pid);
        }
        return FromBase::Refused { why: format!("process {pid} is not this base service's game (another game holds the line)") };
    };
    // Waits here until the event loop sends something, or drops the line when the game ends.
    let next = events.lock().ok().and_then(|rx| rx.recv().ok());
    next.unwrap_or_else(|| FromBase::Refused { why: "the game's line ended".into() })
}

/// Sign the pipe check: the base service's own nonce, then the domain-separated hash of both
/// (`humanity_protocol::pipe::pipe_check_preimage`).
pub fn sign_check(nonce: &str, keys: Option<&IdentityKeys>) -> FromBase {
    let Some(client) = pipe::parse_nonce(nonce) else {
        return FromBase::Refused { why: "a pipe check nonce is 64 lowercase hex characters".into() };
    };
    let Some(keys) = keys else {
        return FromBase::Locked;
    };
    let mut ours = [0u8; 32];
    if let Err(e) = getrandom::fill(&mut ours) {
        return FromBase::Refused { why: format!("no random bytes: {e}") };
    }
    let preimage = pipe::pipe_check_preimage(&client, &ours);
    let signature = keys.sign_bytes(Signing::PipeCheck, preimage.as_bytes());
    FromBase::Signed { base_nonce: hex::encode(ours), public_key: keys.public_key_hex(), signature: hex::encode(signature) }
}

/// The game this base service started, as the event loop holds it.
struct Game {
    pid: u32,
    /// When it started: a crash log written since is this run's.
    started: std::time::SystemTime,
    /// Its line's sending half: dropped when the game ends, which ends its waiting `GameEvents`.
    tx: mpsc::Sender<FromBase>,
}

/// The event loop's side: the tool windows and the game. With no window open and nothing asked it
/// does nothing at all between events.
struct BaseApp {
    windows: Vec<tool_window::ToolWindow>,
    game: Option<Game>,
    /// The unlocked identity's one holder (piece 1c), shared with the pipe's threads.
    held: unlock::Held,
    /// When it locks by itself (the person's lock-after time).
    lock_after: unlock::LockAfter,
    shared: Shared,
    proxy: EventLoopProxy<BaseEvent>,
    /// The priority class the game is started with (the launch's own; Windows only).
    game_priority: Option<u32>,
    /// A base service started for the game ends when the game ends and no tool window is open.
    for_game: bool,
    /// Until the first Play: when a base service started for the game gives up waiting for it.
    play_by: Option<Instant>,
    /// The connections to the person's servers, while they run (piece 1d; [`BaseApp::links_wanted`]).
    links: Option<links::Links>,
    /// What the base service does with their notices.
    notices: notices::Notices,
    /// A person started this base service (or a launch a person made).
    person: bool,
    /// The person's notification settings (config.json's `notifications`): Stay connected, the tray's
    /// switch, Mute everything.
    notif: crate::notifications::LocalSettings,
    /// A game this base service did not start, while it runs.
    other_game: Option<u32>,
    /// Clicks on notices are served (set once, when the links first open in a person's base service).
    clicks_on: bool,
    /// The icon beside the clock (piece 1e).
    tray: tray::Tray,
    /// The one writer of config.json, for the tray's own changes (its Mute everything).
    writer: Arc<settings::Writer>,
    /// The person chose Quit HumanityOS: the game was asked to save and close, and the base service ends
    /// once it has.
    quitting: bool,
    /// The game's crashes in a row since it last ended well (the module notes, A CRASHED GAME).
    crashes: u8,
    /// The log that says why the last crash happened.
    crash_log: Option<std::path::PathBuf>,
    /// Why it stopped, where its end was nobody's doing.
    stopped: Option<crate::crash::Crash>,
    /// Going back to the version before this one can be offered (crates/humanity-first, way_back.rs), as it was when
    /// the game last stopped unexpectedly.
    can_go_back: bool,
}

/// A wake is on its way to the loop, so the next is not sent until the loop has run (piece 1d).
static WAKE_SENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl BaseApp {
    /// Start the game, or bring it forward (`ToBase::Play`).
    fn play(&mut self, show: Show) -> FromBase {
        self.start_game(show, false)
    }

    /// Start the game (with the simplest settings, for this run only, when `simplest`), or bring it
    /// forward when it runs.
    fn start_game(&mut self, show: Show, simplest: bool) -> FromBase {
        self.play_by = None;
        if let Some(g) = &self.game {
            if show == Show::Focus {
                let _ = g.tx.send(FromBase::Focus);
            }
            log::info!("[Base] Play: the game (process {}) runs already{}", g.pid, if show == Show::Focus { "; brought forward" } else { "" });
            return FromBase::Playing { pid: g.pid, started: false };
        }
        // One program keeps the connections at a time: the game dials its own (until piece 1f).
        self.close_links("the game is starting, and keeps the connections while it runs");
        let started = std::time::SystemTime::now();
        let mut child = match spawn_game(show, self.game_priority, simplest) {
            Ok(c) => c,
            Err(e) => {
                log::error!("[Base] the game could not start: {e}");
                return FromBase::Refused { why: format!("the game could not start: {e}") };
            }
        };
        self.windows.retain(|w| w.page != tool_window::CRASH_PAGE); // started again, from it or from the tray
        let pid = child.id();
        let (tx, rx) = mpsc::channel();
        if let Ok(mut slot) = self.shared.lock() {
            slot.pid = Some(pid);
            slot.events = Some(Arc::new(Mutex::new(rx)));
            slot.line = Some(tx.clone());
        }
        self.game = Some(Game { pid, started, tx });
        // A thread that sleeps until the game's process ends (no polling), then tells the loop.
        let proxy = self.proxy.clone();
        let waited = std::thread::Builder::new().name("base-game-wait".into()).spawn(move || {
            let code = child.wait().ok().and_then(|s| s.code());
            let _ = proxy.send_event(BaseEvent::GameEnded { pid, code, known: true });
        });
        if let Err(e) = waited {
            log::error!("[Base] the thread watching the game could not start ({e}): its end will not be noticed");
        }
        log::info!("[Base] Play: started the game (process {pid}, {show:?}{})", if simplest { ", with the simplest settings for this run" } else { "" });
        FromBase::Playing { pid, started: true }
    }

    /// A game this base service did not start asks for the line (piece 1f step 1): with no game of its
    /// own, it takes this one as its game, as if it had started it (the connections close, the line
    /// opens, and a thread waits for its process to end), and a base service started for the game
    /// stops waiting for a Play. False when a game came first.
    fn adopt_game(&mut self, pid: u32) -> bool {
        if self.game.is_some() {
            return false;
        }
        self.play_by = None;
        self.close_links("a game started by itself runs, and keeps the connections while it runs");
        let (tx, rx) = mpsc::channel();
        if let Ok(mut slot) = self.shared.lock() {
            slot.pid = Some(pid);
            slot.events = Some(Arc::new(Mutex::new(rx)));
            slot.line = Some(tx.clone());
        }
        self.game = Some(Game { pid, started: std::time::SystemTime::now(), tx });
        let proxy = self.proxy.clone();
        let waited = std::thread::Builder::new().name("base-game-wait".into()).spawn(move || {
            let code = wait_for_exit(pid);
            let _ = proxy.send_event(BaseEvent::GameEnded { pid, code, known: cfg!(windows) });
        });
        if let Err(e) = waited {
            log::error!("[Base] the thread watching the game could not start ({e}): its end will not be noticed");
        }
        log::info!("[Base] took the game started by itself (process {pid}) as this base service's game");
        true
    }

    /// The game's process ended.
    fn game_ended(&mut self, event_loop: &ActiveEventLoop, pid: u32, code: Option<i32>, known: bool) {
        let Some(game) = self.game.take().filter(|g| g.pid == pid) else {
            return;
        };
        let started = game.started;
        drop(game); // drops the line's sender: its waiting GameEvents ends
        if let Ok(mut slot) = self.shared.lock() {
            *slot = GameSlot::default();
        }
        let how = match code {
            _ if !known => None,
            Some(0) => None,
            Some(c) => Some(format!("with exit code {c}")),
            None => Some("with no exit code (ended by the system or a signal)".to_string()),
        };
        match how {
            None => {
                self.crashes = 0;
                log::info!("[Base] the game (process {pid}) ended{}", if known { "" } else { " (this system cannot read the exit code of a game this base service did not start)" });
            }
            Some(how) => {
                self.crashes = self.crashes.saturating_add(1);
                let log = crash_log(&crate::log_files::log_dir(), started);
                log::warn!("[Base] the game (process {pid}) stopped unexpectedly, {how} ({} in a row): {} says why", self.crashes, log.display());
                self.crash_log = Some(log);
                self.can_go_back = humanity_first::way_back::can_go_back(&humanity_first::Place::here(), VERSION);
                self.stopped = read_why(code);
                // In front if the game was; else it waits in the taskbar.
                let show = match self.tray_show() {
                    Show::Focus if self.stopped.as_ref().is_some_and(|c| !c.in_front) => Show::Behind,
                    show => show,
                };
                self.say_why(event_loop, show);
            }
        }
        self.end_if_done(event_loop);
    }

    /// The window that says why the game stopped; where none can be drawn, the system's own plain one.
    fn say_why(&mut self, event_loop: &ActiveEventLoop, show: Show) {
        let Some(crash) = self.stopped.clone() else { return };
        log::info!("[Base] why the game stopped: {}", crash.why());
        crate::gui::pages::crash::open(crash.clone(), self.crashes, self.can_go_back);
        match self.open_window(event_loop, tool_window::CRASH_PAGE, show) {
            Ok(()) => crate::gui::pages::crash::told(&crate::log_files::log_dir(), &crash),
            Err(why) => {
                log::error!("[Base] the crash window could not open: {why}");
                if self.person {
                    let title = humanity_core::i18n::t("crash.title");
                    // On a thread of its own: the box waits for the person, and this base service must not.
                    std::thread::spawn(move || humanity_first::ask::ask(title, &format!("{}\n\n{}", crash.why(), crash.todo()), None));
                }
            }
        }
    }

    /// What was pressed in the crash window that only this base service can do.
    fn after_crash_window(&mut self, event_loop: &ActiveEventLoop) {
        use crate::gui::pages::crash::Asked;
        let Some(asked) = crate::gui::pages::crash::asked() else { return };
        log::info!("[Base] the crash window: {asked:?}");
        match asked {
            Asked::GoBack => return go_back(),
            Asked::StartAgain => {
                let _ = self.play(self.tray_show());
            }
            Asked::StartSimplest => {
                let _ = self.start_game(self.tray_show(), true);
            }
            Asked::Close => {}
        }
        self.windows.retain(|w| w.page != tool_window::CRASH_PAGE);
        self.end_if_done(event_loop);
    }

    /// Unlock the identity the way the person chose (`ToBase::Unlock`; unlock.rs): from the key store
    /// without asking when they chose that, else the unlock window asks.
    fn unlock(&mut self, event_loop: &ActiveEventLoop, show: Show) -> FromBase {
        if self.held.get().is_some() {
            return FromBase::Unlocked;
        }
        match unlock::open_by_choice() {
            unlock::Way::Opened(keys) => {
                self.hold(keys, None, "opened without asking (remembered on this device, or a key with no passphrase yet)");
                FromBase::Unlocked
            }
            unlock::Way::Nothing => FromBase::Refused { why: "there is no identity on this computer to unlock".into() },
            unlock::Way::Ask(form) => {
                let page = unlock::UNLOCK_PAGE.to_string();
                if let Some(w) = self.windows.iter().find(|w| w.page == page) {
                    w.bring_forward(show);
                    return FromBase::Opened { page };
                }
                match tool_window::ToolWindow::open(event_loop, &page, show, None, None) {
                    Ok(w) => {
                        log::info!("[Base] the unlock window asks for the {}", if form == crate::gui::PassphraseMode::PinUnlock { "PIN" } else { "passphrase" });
                        self.windows.push(w);
                        FromBase::Opened { page }
                    }
                    Err(why) => {
                        log::error!("[Base] the unlock window could not open: {why}");
                        FromBase::Refused { why }
                    }
                }
            }
        }
    }

    /// Hold an unlocked identity: the pipe check signs with it, every tool window but `from` (the one
    /// that unlocked it, which has it already) gets a copy, and the lock-after time starts.
    fn hold(&mut self, keys: IdentityKeys, from: Option<WindowId>, how: &str) {
        log::info!("[Base] the identity is unlocked ({}...): {how}", humanity_core::text::prefix(&keys.public_key_hex(), 16));
        for w in self.windows.iter_mut().filter(|w| Some(w.id()) != from) {
            w.take_keys(keys.clone());
        }
        self.held.set(keys);
        self.lock_after.unlocked(std::time::SystemTime::now());
    }

    /// Lock the identity: the held copy and every window's go, so the key's memory is wiped (its
    /// holder wipes on its last drop; a pipe check signing this moment drops its copy when done).
    fn lock(&mut self, why: &str) {
        self.close_links("the identity locked");
        let held = self.held.take();
        for w in &mut self.windows {
            w.lock();
        }
        self.lock_after.locked();
        if held {
            log::info!("[Base] the identity is locked ({why}): the key is wiped from memory");
        }
    }

    /// After a window's event: a key it unlocked itself (its unlock form, or the Chat page's own
    /// Unlock) is held for everyone, and an unlock window whose form has ended (unlocked or skipped)
    /// closes.
    fn after_window(&mut self, event_loop: &ActiveEventLoop, i: usize) {
        let found = self.windows[i].keys().filter(|k| self.held.get().as_ref() != Some(*k)).cloned();
        if let Some(keys) = found {
            let id = self.windows[i].id();
            self.hold(keys, Some(id), "unlocked in a window");
        }
        if self.windows[i].page == tool_window::CRASH_PAGE {
            return self.after_crash_window(event_loop);
        }
        if self.windows[i].finished() {
            let w = self.windows.remove(i);
            log::info!("[Base] the {} window closed: its form ended", w.page);
            drop(w);
            self.end_if_done(event_loop);
        }
    }

    /// Whether the connections should run (piece 1d): the identity unlocked, no game running (this base
    /// service's or another), and Stay connected on or a window open that uses them (Chat, Bugs).
    fn links_wanted(&self) -> bool {
        links_wanted(self.held.get().is_some(), self.game.is_some() || self.other_game.is_some(), self.notif.stay_connected, self.windows.iter().any(|w| tool_window::shares_links(&w.page)))
    }

    /// Open or close the connections as [`Self::links_wanted`] says. Opening serves clicks on notices
    /// from then on (a person's base service only: a rig's would take the person's clicks).
    fn follow_links(&mut self) {
        match (self.links.is_some(), self.links_wanted()) {
            (false, true) => {
                let Some(keys) = self.held.get() else { return };
                self.links = Some(links::Links::open(keys));
                if self.person && !self.clicks_on {
                    self.clicks_on = true;
                    let proxy = self.proxy.clone();
                    crate::notifications::toast::enable_clicks(Box::new(move || {
                        let _ = proxy.send_event(BaseEvent::Clicked);
                    }));
                }
                self.redraw_chat();
            }
            (true, false) => self.close_links(if self.notif.stay_connected || self.windows.iter().any(|w| tool_window::shares_links(&w.page)) { "a game is running, or the identity is locked" } else { "Stay connected is off and no Chat or Bugs window is open" }),
            _ => {}
        }
    }

    /// Close the connections (each socket at once; links.rs `Drop`), saying why.
    fn close_links(&mut self, why: &str) {
        if self.links.take().is_some() {
            log::info!("[Base] the connections closed: {why}");
            self.redraw_chat();
        }
    }

    /// Run the connections once and act on their notices; a Chat window draws again when a server sent
    /// something.
    fn run_links(&mut self) {
        let Some(links) = self.links.as_mut() else { return };
        let (found, read) = links.pump(Instant::now());
        let focused = self.windows.iter().any(|w| w.page == "chat" && w.focused());
        for c in found {
            self.notices.deliver(&mut links.gs, c, focused);
        }
        if read {
            self.redraw_chat();
        }
    }

    /// Ask every Chat window for a frame (what it draws changed under it).
    fn redraw_chat(&self) {
        for w in self.windows.iter().filter(|w| w.page == "chat") {
            w.request_redraw();
        }
    }

    /// Clicks on our notices: the Chat window comes forward, open on the clicked notice's
    /// conversation when the connections still know its token (notifications::clicks).
    fn clicked(&mut self, event_loop: &ActiveEventLoop) {
        for launch in crate::notifications::toast::take_clicks() {
            let target = self.links.as_ref().map(|l| l.gs.updates.notify.targets.resolve(&launch));
            if let Err(why) = self.open_window(event_loop, "chat", Show::Focus) {
                log::error!("[Base] a click on a notice: the Chat window could not open: {why}");
                return;
            }
            if let (Some(crate::notifications::clicks::Click::Open(entry)), Some(links)) = (target, self.links.as_mut()) {
                log::info!("[Base] a click opens a {} notice's conversation", entry.kind);
                crate::gui::pages::chat::notices::open_entry(&mut links.gs, &entry);
                self.redraw_chat();
            }
        }
    }

    /// Open the window for `page`, or bring it forward, as a program asked (`ToBase::Open`) or a click.
    fn open_window(&mut self, event_loop: &ActiveEventLoop, page: &str, show: Show) -> Result<(), String> {
        if let Some(w) = self.windows.iter().find(|w| w.page == page) {
            w.bring_forward(show);
            return Ok(());
        }
        let shared = if tool_window::shares_links(page) { self.links.as_mut().map(|l| &mut l.gs) } else { None };
        let w = tool_window::ToolWindow::open(event_loop, page, show, self.held.get(), shared)?;
        self.windows.push(w);
        // A Chat window wants the connections (`links_wanted`): open them now, not at the next wake.
        self.follow_links();
        Ok(())
    }

    /// A game this base service did not start runs (its line was asked for): the connections close,
    /// and a thread waits for its process to end (no polling on Windows; elsewhere a check every few
    /// seconds), then tells the loop.
    fn other_game(&mut self, pid: u32) {
        if self.other_game == Some(pid) || self.game.as_ref().is_some_and(|g| g.pid == pid) {
            return;
        }
        self.other_game = Some(pid);
        self.close_links(&format!("a game this base service did not start runs (process {pid}), and keeps the connections"));
        let proxy = self.proxy.clone();
        let waited = std::thread::Builder::new().name("base-other-game-wait".into()).spawn(move || {
            wait_for_exit(pid);
            let _ = proxy.send_event(BaseEvent::OtherGameEnded { pid });
        });
        if let Err(e) = waited {
            log::error!("[Base] the thread watching process {pid} could not start ({e}): the connections stay closed until this base service restarts");
        }
    }

    /// The tray's look now: the mutes, the notices not opened yet (the connections' list; none while
    /// they are closed, as while a game runs, which shows its own), the lock, the game.
    fn tray_look(&self) -> crate::notifications::tray::Look {
        crate::notifications::tray::Look {
            muted: self.notif.mutes.everything_muted(crate::notifications::now_secs()),
            unread: self.links.as_ref().map_or(0, |l| l.gs.updates.notify.list.unseen()),
            locked: self.held.get().is_none(),
            playing: self.game.is_some(),
            crashes: self.crashes,
            can_go_back: self.can_go_back,
        }
    }

    /// How what the tray opens is shown: in front, for a person's base service; a script's (a rig
    /// driving `--tray`) never takes the focus, so hidden, as its launches are.
    fn tray_show(&self) -> Show {
        if self.person {
            Show::Focus
        } else {
            Show::Hidden
        }
    }

    /// Do what the tray's menu line `id` asks, through the handler its pipe request runs (piece 1e).
    fn tray_line(&mut self, event_loop: &ActiveEventLoop, id: &str) {
        use crate::notifications::tray::Action;
        let Some(action) = crate::notifications::tray::action(id, crate::notifications::data::get()) else {
            log::debug!("[Base] tray: the menu line {id:?} does nothing");
            return;
        };
        log::info!("[Base] tray: {action:?}");
        match action {
            Action::Play => {
                let _ = self.play(self.tray_show());
            }
            Action::PlaySimplest => {
                let _ = self.start_game(self.tray_show(), true);
            }
            Action::GoBack => go_back(),
            Action::CrashLog => {
                let log = self.crash_log.clone().unwrap_or_else(|| crate::log_files::log_dir().join(crate::log_files::CRASH));
                if let Err(why) = crate::config::keybinds_file::open_in_text_editor(&log) {
                    log::error!("[Base] tray: the crash log could not open: {why}");
                }
            }
            Action::CrashReport if self.stopped.is_some() => self.say_why(event_loop, self.tray_show()),
            Action::CrashReport => match self.open_window(event_loop, tool_window::BUGS_PAGE, self.tray_show()) {
                Ok(()) => {
                    if let Some(w) = self.windows.iter().find(|w| w.page == tool_window::BUGS_PAGE) {
                        let shared = self.links.as_ref().map(|l| &l.gs);
                        crate::gui::pages::bugs::ready_for_crash(shared.unwrap_or_else(|| w.state()));
                        w.request_redraw();
                    }
                }
                Err(why) => log::error!("[Base] tray: the Bugs window could not open: {why}"),
            },
            Action::OpenChat => {
                if let Err(why) = self.open_window(event_loop, "chat", self.tray_show()) {
                    log::error!("[Base] tray: the Chat window could not open: {why}");
                }
            }
            Action::Unlock => {
                let _ = self.unlock(event_loop, self.tray_show());
            }
            Action::Lock => self.lock("the tray's Lock"),
            Action::MuteFor(seconds) => self.mute_everything(Some(crate::notifications::mutes::ends(crate::notifications::now_secs(), seconds))),
            Action::Unmute => self.mute_everything(None),
            Action::Quit => self.quit(event_loop),
        }
    }

    /// Settings' Mute everything, from the tray: until that second (0: until unmuted), or unmuted. Held
    /// here at once and written by the one writer, which passes it to the game and every window.
    fn mute_everything(&mut self, until: Option<i64>) {
        self.notif.mutes.everything = until;
        let patch = serde_json::json!({ "notifications": { "mutes": { "everything": until } } });
        if let Err(why) = self.writer.submit(patch, settings::MadeBy::Window(tray::ORIGIN), false) {
            log::error!("[Base] tray: Mute everything was not written: {why}");
        }
    }

    /// Quit HumanityOS (the tray's Quit): the tool windows close, the game is asked to save and close
    /// on its line, and the base service ends once it has (`game_ended`); with no game, at once.
    fn quit(&mut self, event_loop: &ActiveEventLoop) {
        self.quitting = true;
        self.windows.clear();
        self.close_links("HumanityOS is quitting");
        match &self.game {
            Some(g) => {
                log::info!("[Base] quitting: the game (process {}) is asked to save and close", g.pid);
                let _ = g.tx.send(FromBase::Quit);
            }
            None => {
                log::info!("[Base] quitting");
                event_loop.exit();
            }
        }
    }

    /// A base service started for the game ends once the game has ended and no tool window is open;
    /// any base service ends once the person quit and the game has closed.
    fn end_if_done(&self, event_loop: &ActiveEventLoop) {
        if self.quitting && self.game.is_none() {
            log::info!("[Base] the game closed: HumanityOS quits");
            event_loop.exit();
            return;
        }
        if !(self.for_game && self.game.is_none() && self.windows.is_empty() && self.play_by.is_none()) {
            return;
        }
        // The game stopped unexpectedly (piece 1e, step 4): the icon stays to offer starting it again
        // and its crash log, whatever the background setting; with no icon, nothing could offer it.
        if self.crashes > 0 && self.tray.seen() {
            log::info!("[Base] the game stopped unexpectedly: HumanityOS stays beside the clock to offer starting it again");
            return;
        }
        if self.crashes > 0 && !self.notif.background {
            log::warn!("[Base] the game stopped unexpectedly and no tray icon shows here to offer starting it again: this base service ends too");
        }
        // Keep HumanityOS running in the background (piece 1e): only with its tray icon showing,
        // which is how the person sees it still runs.
        if self.notif.background && self.tray.seen() {
            log::info!("[Base] no game and no window open: HumanityOS keeps running in the background, beside the clock");
            return;
        }
        if self.notif.background {
            log::info!("[Base] the game ended: running in the background is chosen, but no tray icon shows here, so this base service ends too");
        } else {
            log::info!("[Base] the game ended and no tool window is open: this base service, started for the game, ends");
        }
        event_loop.exit();
    }
}

/// THE RULE for the connections (piece 1d), pure: they run while the identity is `unlocked`, no game
/// is running (`game`: one keeps its own connections, and two programs would write the same message
/// stores), and the person keeps them on (`stay_connected`) or a Chat window is open (`chat_open`).
pub fn links_wanted(unlocked: bool, game: bool, stay_connected: bool, chat_open: bool) -> bool {
    unlocked && !game && (stay_connected || chat_open)
}

/// The notification settings `now` with a settings change over them (piece 1b's merge patch, RFC 7396):
/// None when the change does not touch `notifications`; one that removes it leaves the defaults, as
/// config.json's own reading does. Pure.
pub fn notifications_after(now: &crate::notifications::LocalSettings, patch: &serde_json::Value) -> Option<crate::notifications::LocalSettings> {
    let change = patch.get("notifications")?;
    let mut whole = serde_json::json!({ "notifications": serde_json::to_value(now).ok()? });
    humanity_core::merge_patch::apply(&mut whole, &serde_json::json!({ "notifications": change }));
    Some(serde_json::from_value(whole["notifications"].take()).unwrap_or_default())
}

/// Wait for process `pid` (not a child of this one) to end, and give its exit code where the system
/// lets this process read it. Windows: the process's own handle, waited on with no polling, then its
/// exit code. Elsewhere: whether it still exists, every few seconds (a non-child process has no handle
/// to wait on), and no exit code; a process already gone returns at once.
fn wait_for_exit(pid: u32) -> Option<i32> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, WAIT_FAILED};
        use windows::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, WaitForSingleObject, INFINITE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE};
        // SAFETY: plain calls; the handle is closed once, below, and only when it was opened.
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return None };
            if WaitForSingleObject(h, INFINITE) == WAIT_FAILED {
                log::warn!("[Base] waiting for process {pid} failed: taken as ended");
            }
            let mut code = 0u32;
            let read = GetExitCodeProcess(h, &mut code).is_ok();
            let _ = CloseHandle(h);
            // The exit code as the process's own: a panic's 101, a forced end's 1, a clean 0.
            read.then_some(code as i32)
        }
    }
    #[cfg(unix)]
    {
        // SAFETY: signal 0 sends nothing; it only asks whether the process exists.
        while unsafe { libc::kill(pid as libc::pid_t, 0) } == 0 {
            std::thread::sleep(Duration::from_secs(3));
        }
        // A process this one did not start leaves it no exit code to read.
        None
    }
}

/// Start the game: this same program with `--play` (piece 1a). It inherits this process's
/// environment, less `HUMANITY_TAKE_FOCUS`, since how this launch was made goes with it instead
/// (`LAUNCH_SHOW_ENV`: the game would read the base service as a script's launch and open behind).
/// On Windows it starts with `priority`, the class the launch had before this base service lowered
/// its own (a child inherits a below-normal class otherwise). `simplest`: with `--simplest`, the
/// lowest graphics for this run only (the tray's Start with the simplest settings, piece 1e).
pub fn spawn_game(show: Show, priority: Option<u32>, simplest: bool) -> std::io::Result<std::process::Child> {
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--play").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    if simplest {
        cmd.arg(pipe::SIMPLEST_ARG);
    }
    cmd.env_remove("HUMANITY_TAKE_FOCUS");
    cmd.env(pipe::LAUNCH_SHOW_ENV, pipe::launch_show_value(show));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Some(class) = priority {
            cmd.creation_flags(class);
        }
    }
    #[cfg(not(windows))]
    let _ = priority;
    cmd.spawn()
}

/// Ask about going back to the version before: it asks first, and stops this base service on a yes (crates/humanity-first, way_back.rs).
fn go_back() {
    let asking = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).arg(humanity_first::way_back::FLAG).spawn());
    if let Err(why) = asking {
        log::error!("[Base] going back to the version before could not be asked: {why}");
    }
}

/// Why the game that just ended with `code` stopped (src/crash.rs), from its log; None when its end was somebody's doing.
fn read_why(code: Option<i32>) -> Option<crate::crash::Crash> {
    let log = std::fs::read(crate::log_files::log_dir().join(crate::log_files::RUN)).unwrap_or_default();
    let reasons = crate::crash::Reasons::read(&humanity_core::storage::data_dir()).map_err(|e| log::error!("[Base] data/crash_reasons.ron: {e}")).ok()?;
    let mine = [crate::config::AppConfig::load().user_name];
    crate::crash::Crash::of(&String::from_utf8_lossy(&log), crate::crash::End::Code(code), &reasons, &mine)
}

/// The log that says why a game that started at `started` stopped: game-crash.log when this run added
/// to it (a panic writes there), else the run's own game.log (a crash no panic caught, such as a
/// driver's, leaves only that). Each start moves game.log to game.prev.log, so until the next start
/// game.log is the run that stopped.
pub fn crash_log(dir: &std::path::Path, started: std::time::SystemTime) -> std::path::PathBuf {
    let crash = dir.join(crate::log_files::CRASH);
    let written_since = std::fs::metadata(&crash).and_then(|m| m.modified()).is_ok_and(|t| t >= started);
    if written_since {
        crash
    } else {
        dir.join(crate::log_files::RUN)
    }
}

/// The base service's own priority (rule 8).
mod priority {
    /// Lower this process to below normal and return the class it had, for the game it starts. Off
    /// Windows nothing is lowered: a child cannot be given back a higher priority there without
    /// privileges, and the game must not run niced (a known gap; the share guard covers the rigs).
    #[cfg(windows)]
    pub fn lower_own() -> Option<u32> {
        use windows::Win32::System::Threading::{GetCurrentProcess, GetPriorityClass, SetPriorityClass, BELOW_NORMAL_PRIORITY_CLASS};
        // SAFETY: the pseudo-handle of this process; both calls only read or set its priority class.
        unsafe {
            let had = GetPriorityClass(GetCurrentProcess());
            if had == 0 {
                return None;
            }
            if SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS).is_err() {
                log::warn!("[Base] could not lower this process to below normal priority");
            }
            Some(had)
        }
    }

    #[cfg(not(windows))]
    pub fn lower_own() -> Option<u32> {
        None
    }
}

impl ApplicationHandler<BaseEvent> for BaseApp {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        // No window until a program asks for one (the module notes).
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: BaseEvent) {
        match event {
            BaseEvent::Open { page, show, reply } => {
                let answer = match self.open_window(event_loop, &page, show) {
                    Ok(()) => FromBase::Opened { page },
                    Err(why) => {
                        log::error!("[Base] the {page} window could not open: {why}");
                        FromBase::Refused { why }
                    }
                };
                let _ = reply.send(answer);
            }
            BaseEvent::Close { page, reply } => {
                let answer = match self.windows.iter().position(|w| w.page == page) {
                    Some(i) => {
                        self.windows.remove(i);
                        log::info!("[Base] the {page} window closed (asked over the pipe)");
                        FromBase::Closed { page }
                    }
                    None => FromBase::Refused { why: format!("no {page} window is open") },
                };
                let _ = reply.send(answer);
                self.end_if_done(event_loop);
            }
            BaseEvent::Play { show, reply } => {
                let answer = self.play(show);
                let _ = reply.send(answer);
                // A game that could not start leaves a base service started for it with nothing to do.
                self.end_if_done(event_loop);
            }
            BaseEvent::GameEnded { pid, code, known } => self.game_ended(event_loop, pid, code, known),
            BaseEvent::Adopt { pid, reply } => {
                let _ = reply.send(self.adopt_game(pid));
            }
            BaseEvent::SettingsChanged { patch, from } => {
                for w in &mut self.windows {
                    if from != settings::MadeBy::Window(w.origin()) {
                        w.take_settings(&patch);
                    }
                }
                if let Some(links) = self.links.as_mut().filter(|_| from != settings::MadeBy::Window(links::ORIGIN)) {
                    links.take_settings(&patch);
                }
                // Stay connected, the tray's switch or Mute everything changed (about_to_wait opens or
                // closes the connections and brings the tray up to date).
                if let Some(notif) = notifications_after(&self.notif, &patch) {
                    if notif.stay_connected != self.notif.stay_connected {
                        log::info!("[Base] Stay connected is now {}", if notif.stay_connected { "on" } else { "off" });
                    }
                    self.notif = notif;
                }
                // Another lock-after time counts from the same unlock (about_to_wait locks if it passed).
                if let Some(minutes) = unlock::minutes_in(&patch) {
                    self.lock_after.set_minutes(minutes);
                    log::info!("[Base] the lock-after time is now {}", match minutes {
                        0 => "none: until sign-out or restart".to_string(),
                        1 => "1 minute".to_string(),
                        m => format!("{m} minutes"),
                    });
                }
            }
            BaseEvent::Unlock { show, reply } => {
                let answer = self.unlock(event_loop, show);
                let _ = reply.send(answer);
            }
            BaseEvent::Lock { reply } => {
                self.lock("asked over the pipe");
                let _ = reply.send(FromBase::Locked);
            }
            // The loop runs the connections after every event (about_to_wait).
            BaseEvent::Wake => {}
            BaseEvent::Clicked => self.clicked(event_loop),
            BaseEvent::OtherGame { pid } => self.other_game(pid),
            BaseEvent::OtherGameEnded { pid } => {
                if self.other_game == Some(pid) {
                    self.other_game = None;
                    log::info!("[Base] the game this base service did not start (process {pid}) ended");
                }
            }
            BaseEvent::Tray(tray::Click::Icon) => {
                let _ = self.play(self.tray_show());
            }
            BaseEvent::Tray(tray::Click::Menu(id)) => self.tray_line(event_loop, &id),
            BaseEvent::TrayLine { id, reply } => {
                // `state` asks for the tray alone; a line the tray does not have does nothing, as a
                // stale click would. The answer says what the tray shows after, Quit's included (sent
                // before the base service ends).
                if id != "state" {
                    self.tray_line(event_loop, &id);
                }
                let look = self.tray_look();
                let _ = reply.send(FromBase::Tray {
                    icon: self.tray.shown(),
                    seen: self.tray.seen(),
                    tooltip: look.tooltip(),
                    menu: crate::notifications::tray::line_ids(&look.menu(crate::notifications::data::get())),
                });
            }
            BaseEvent::Stop => event_loop.exit(),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(i) = self.windows.iter().position(|w| w.id() == id) else {
            return;
        };
        if matches!(event, WindowEvent::CloseRequested) {
            // Closing a tool window ends it: its GPU device and its memory go with it, back to the
            // no-window state (measured: the design's rung 0 table).
            let w = self.windows.remove(i);
            log::info!("[Base] the {} window closed", w.page);
            drop(w);
            self.end_if_done(event_loop);
            return;
        }
        let shared = if tool_window::shares_links(&self.windows[i].page) { self.links.as_mut().map(|l| &mut l.gs) } else { None };
        self.windows[i].on_window_event(event, shared);
        self.after_window(event_loop, i);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Sleep until the next event, or until the soonest repaint a window's page asked for (a
        // blinking cursor, an animation); never a fixed tick.
        // A base service started for the game whose launch never asked Play ends at its deadline.
        if let Some(by) = self.play_by {
            if Instant::now() >= by {
                log::warn!("[Base] started for the game, but no launch asked Play within {} s: ending", PLAY_WAIT.as_secs());
                self.play_by = None;
                self.end_if_done(event_loop);
                return;
            }
        }
        // The lock-after time, on the wall clock (unlock.rs): due now, it locks; else the loop looks
        // again when it is due, and at least once a minute meanwhile.
        let lock_check = match self.lock_after.left(std::time::SystemTime::now()) {
            Some(left) if left.is_zero() => {
                self.lock("the lock-after time the person chose has passed");
                None
            }
            Some(left) => Some(Instant::now() + left.min(unlock::CHECK_AT_LEAST_EVERY)),
            None => None,
        };
        // The connections (piece 1d): opened or closed as the rule says, then run once, which reads
        // whatever woke the loop; the next wake is the soonest thing they wait for.
        WAKE_SENT.store(false, std::sync::atomic::Ordering::SeqCst);
        self.follow_links();
        self.run_links();
        // The tray (piece 1e): made or taken down as Settings says, its look brought up to date
        // (constant time when nothing changed); the loop looks again when a mute runs out.
        let look = self.tray_look();
        self.tray.follow(self.notif.tray, look);
        let mute_ends = look.muted.filter(|&u| u > 0).map(|u| Instant::now() + Duration::from_secs(u.saturating_sub(crate::notifications::now_secs()).max(0) as u64 + 1));
        let now = Instant::now();
        self.notices.tick(now);
        let links_due = self.links.as_mut().map(|l| l.next_wake(now));
        let soonest = self.windows.iter().filter_map(|w| w.repaint_at()).chain(self.play_by).chain(lock_check).chain(links_due).chain(self.notices.next_wake()).chain(mute_ends).min();
        event_loop.set_control_flow(match soonest {
            Some(at) => ControlFlow::WaitUntil(at),
            None => ControlFlow::Wait,
        });
        for w in &self.windows {
            w.request_redraw_if_due();
        }
    }
}

/// `HumanityOS --base-selftest`: both halves of the pipe in this one process, on an address of a
/// scratch folder, and every request answered once: the hello and a refused version, a ping, the
/// pipe check signed with a throwaway identity and verified, a refused page, and a stop. No window,
/// no GPU, no settings read or written, so CI runs it on Linux (the native build job) and it proves
/// the pipe of the system it runs on. Exit 0 when every step passed; 1 with the failing step.
pub fn selftest() -> i32 {
    match selftest_steps() {
        Ok(lines) => {
            for l in lines {
                println!("ok   {l}");
            }
            println!("base selftest: every step passed");
            0
        }
        Err(e) => {
            println!("FAIL {e}");
            1
        }
    }
}

fn selftest_steps() -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    let folder = std::env::temp_dir().join(format!("humanityos-base-selftest-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|e| format!("scratch folder: {e}"))?;
    let addr = local_pipe::address_for(&folder).map_err(|e| format!("address: {e}"))?;
    let listener = Listener::bind(&addr).map_err(|e| format!("bind: {e:?}"))?;
    done.push(format!("claimed {}", addr.path.display()));
    match Listener::bind(&addr) {
        Err(BindError::AlreadyRunning) => done.push("a second claim of the same address is refused as already running".into()),
        Ok(_) => return Err("a second claim of the same address succeeded: two base services could run".into()),
        Err(BindError::Io(e)) => return Err(format!("a second claim failed oddly: {e}")),
    }

    // A throwaway identity (never the person's), and a handler with no event loop: Open and Stop are
    // answered here the way the real handler answers them, minus the window; Lock drops the held copy
    // as the real one does, and Unlock holds the throwaway identity again, as "Remember on this
    // device" would.
    let keys = IdentityKeys::generate();
    let public = keys.public_key_hex();
    let held = unlock::Held::default();
    held.set(keys.clone());
    let started = Instant::now();
    let handler: Handler = Arc::new(move |request, _peer| match request {
        ToBase::Open { page, .. } if !TOOL_PAGES.contains(&page.as_str()) => FromBase::Refused { why: format!("no tool window draws \"{page}\"") },
        ToBase::Open { page, .. } => FromBase::Opened { page },
        ToBase::Close { page } => FromBase::Closed { page },
        ToBase::Stop => FromBase::Stopping,
        ToBase::Ping => FromBase::Pong { pid: std::process::id(), up_ms: started.elapsed().as_millis() as u64 },
        ToBase::SignCheck { nonce } => sign_check(&nonce, held.get().as_ref()),
        ToBase::Lock => {
            held.take();
            FromBase::Locked
        }
        ToBase::Unlock { .. } => {
            held.set(keys.clone());
            FromBase::Unlocked
        }
        ToBase::Play { .. } => FromBase::Playing { pid: std::process::id(), started: false },
        ToBase::GameEvents { .. } => FromBase::Refused { why: "no game in the selftest".into() },
        ToBase::Settings { .. } => FromBase::Refused { why: "no settings are written in the selftest".into() },
        ToBase::Tray { .. } => FromBase::Refused { why: "no tray in the selftest".into() },
        ToBase::Hello { .. } => FromBase::OtherVersion { version: VERSION.to_string(), pid: std::process::id(), game: false },
    });
    // The stop: a message, so the last step can see when it ran.
    let (stopped, stop_ran) = mpsc::channel();
    listener.serve(VERSION, handler, Arc::new(move || {
        let _ = stopped.send(());
    }))
    .map_err(|e| format!("serve: {e}"))?;

    match local_pipe::Client::connect(&addr, "0.0.0-not-this-version") {
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => done.push("a program of another version is not welcomed".into()),
        Err(e) => return Err(format!("another version failed oddly: {e}")),
        Ok(_) => return Err("a program of another version was welcomed".into()),
    }
    match local_pipe::Client::reach(&addr, "0.0.0-not-this-version").map_err(|e| format!("reach: {e}"))? {
        local_pipe::Reached::OtherVersion { mut client, version, .. } if version == VERSION => {
            match client.ask(&ToBase::Ping).map_err(|e| format!("ping across versions: {e}"))? {
                FromBase::Pong { .. } => {}
                other => return Err(format!("a ping across versions answered {other:?}")),
            }
            if client.ask(&ToBase::Ping).is_ok() {
                return Err("a second request across versions was answered".into());
            }
            done.push("another version gets the base service's version and one request of the stable subset".into());
        }
        _ => return Err("reaching across versions did not say the base service's version".into()),
    }
    let mut client = local_pipe::Client::connect(&addr, VERSION).map_err(|e| format!("connect: {e}"))?;
    done.push(format!("welcomed by process {}", client.base_pid));
    let t = Instant::now();
    match client.ask(&ToBase::Ping).map_err(|e| format!("ping: {e}"))? {
        FromBase::Pong { .. } => done.push(format!("ping answered in {:.2} ms", t.elapsed().as_secs_f64() * 1000.0)),
        other => return Err(format!("ping answered {other:?}")),
    }
    let mut nonce = [0u8; 32];
    getrandom::fill(&mut nonce).map_err(|e| format!("random: {e}"))?;
    let t = Instant::now();
    match client.ask(&ToBase::SignCheck { nonce: hex::encode(nonce) }).map_err(|e| format!("sign check: {e}"))? {
        FromBase::Signed { base_nonce, public_key, signature } => {
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            if public_key != public {
                return Err("the pipe check came back signed by another key".into());
            }
            verify_check(&nonce, &base_nonce, &public_key, &signature)?;
            done.push(format!("the pipe check signed and verified in {ms:.2} ms"));
        }
        other => return Err(format!("the pipe check answered {other:?}")),
    }
    match client.ask(&ToBase::SignCheck { nonce: "not hex".into() }).map_err(|e| format!("bad nonce: {e}"))? {
        FromBase::Refused { .. } => done.push("a malformed nonce is refused, nothing signed".into()),
        other => return Err(format!("a malformed nonce answered {other:?}")),
    }
    match client.ask(&ToBase::Lock).map_err(|e| format!("lock: {e}"))? {
        FromBase::Locked => {}
        other => return Err(format!("a lock answered {other:?}")),
    }
    match client.ask(&ToBase::SignCheck { nonce: hex::encode(nonce) }).map_err(|e| format!("sign check while locked: {e}"))? {
        FromBase::Locked => done.push("locked, the pipe check signs nothing".into()),
        other => return Err(format!("the pipe check while locked answered {other:?}")),
    }
    match client.ask(&ToBase::Unlock { show: Show::Hidden }).map_err(|e| format!("unlock: {e}"))? {
        FromBase::Unlocked => {}
        other => return Err(format!("an unlock answered {other:?}")),
    }
    match client.ask(&ToBase::SignCheck { nonce: hex::encode(nonce) }).map_err(|e| format!("sign check after unlock: {e}"))? {
        FromBase::Signed { public_key, .. } if public_key == public => done.push("unlocked again, it signs with the same identity".into()),
        other => return Err(format!("the pipe check after the unlock answered {other:?}")),
    }
    match client.ask(&ToBase::Open { page: "the_world".into(), show: Show::Hidden }).map_err(|e| format!("open: {e}"))? {
        FromBase::Refused { .. } => done.push("a page with no tool window is refused".into()),
        other => return Err(format!("an unknown page answered {other:?}")),
    }
    // The stop runs only once its answer has been read (pipe_server.rs `Stopper`): the answer is left
    // unread for 300 ms, and on Windows, where a pipe closed with an answer unread throws it away,
    // the stop must not have run by then. A socket keeps its answer, so there the stop may run at
    // once; the answer must still arrive. Seen red 2026-12-15 with the stop called before the flush
    // in pipe_server.rs `serve_one`: "the stop ran before the program read its answer".
    client.send(&ToBase::Stop).map_err(|e| format!("stop: {e}"))?;
    let early = stop_ran.recv_timeout(Duration::from_millis(300)).is_ok();
    if early && cfg!(windows) {
        return Err("the stop ran before the program read its answer".into());
    }
    match client.answer().map_err(|e| format!("stop: {e}"))? {
        FromBase::Stopping => {}
        other => return Err(format!("stop answered {other:?}")),
    }
    if !early && stop_ran.recv_timeout(Duration::from_secs(5)).is_err() {
        return Err("the stop never ran after its answer was read".into());
    }
    done.push(if cfg!(windows) { "stop answered, and the stop ran only once the answer was read" } else { "stop answered, and the stop ran" }.into());
    let _ = std::fs::remove_dir_all(&folder);
    // The serving thread never ends in this process, so its listener never drops: on Linux and macOS
    // the socket file is removed here, or every run would leave one in the private folder. (A Windows
    // pipe goes with the process.)
    #[cfg(unix)]
    let _ = std::fs::remove_file(&addr.path);
    Ok(done)
}

/// Check a signed pipe check (a client's side): the signature verifies against `public_key` over the
/// preimage of our nonce and the base service's.
pub fn verify_check(nonce: &[u8; 32], base_nonce: &str, public_key: &str, signature: &str) -> Result<(), String> {
    let base = pipe::parse_nonce(base_nonce).ok_or("the base service's nonce is malformed")?;
    let pk = hex::decode(public_key).map_err(|_| "the public key is not hex")?;
    let sig = hex::decode(signature).map_err(|_| "the signature is not hex")?;
    let preimage = pipe::pipe_check_preimage(nonce, &base);
    humanity_protocol::pq_crypto::verify_dilithium(&pk, preimage.as_bytes(), &sig).map_err(|e| format!("the signature does not verify: {e}"))
}

#[cfg(test)]
mod tests;
