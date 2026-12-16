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
//!   program file, and the line only from the game this base service started.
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
//! WHAT IT DOES NOT DO YET, so nobody relies on it: no tray, no calls, and no signing for other
//! programs beyond the pipe check; the game holds its own key until piece 1f. Stopping the base service (`--base-stop`) leaves a running game running: the
//! tray's Quit, which ends both, is piece 1e's.

pub mod cli;
pub mod links;
pub mod notices;
pub mod pipe_server;
pub mod settings;
pub mod tool_window;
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
    /// The game's process ended, with its exit code when it had one.
    GameEnded { pid: u32, code: Option<i32> },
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
/// `person`: a person started it, or a launch a person made (main.rs reads it with the game's own focus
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
    let stay_connected = crate::config::AppConfig::load().notifications.stay_connected;

    let stopper = proxy.clone();
    let stop: pipe_server::Stopper = Arc::new(move || {
        let _ = stopper.send_event(BaseEvent::Stop);
    });
    if let Err(e) = listener.serve(VERSION, handler(held.clone(), proxy.clone(), started, shared.clone(), writer), stop) {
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
        stay_connected,
        other_game: None,
        clicks_on: false,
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
        ToBase::GameEvents { pid } => game_events(pid, peer, shared, &|other| {
            let _ = proxy.send_event(BaseEvent::OtherGame { pid: other });
        }),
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
/// the game. Only for this very program (checked by [`not_allowed`]), and only for the game this base
/// service started. Another game asking (started with `--play` beside this base service) is refused
/// the line, and named to `other_game` (the event loop then closes its connections until that game
/// ends, piece 1d).
fn game_events(pid: u32, peer: &Peer, shared: &Shared, other_game: &dyn Fn(u32)) -> FromBase {
    let events = match shared.lock() {
        Ok(slot) if slot.pid == Some(pid) && (peer.pid == pid || peer.pid == 0) => slot.events.clone(),
        _ => None,
    };
    let Some(events) = events else {
        // Only a game that is the process asking (the system named it) counts: anything else could
        // not be watched for its end.
        if peer.pid == pid && pid != 0 {
            other_game(pid);
        }
        return FromBase::Refused { why: format!("process {pid} is not the game this base service started") };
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
    /// The person's Stay connected (`notifications.stay_connected` in config.json).
    stay_connected: bool,
    /// A game this base service did not start, while it runs.
    other_game: Option<u32>,
    /// Clicks on notices are served (set once, when the links first open in a person's base service).
    clicks_on: bool,
}

/// A wake is on its way to the loop, so the next is not sent until the loop has run (piece 1d).
static WAKE_SENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl BaseApp {
    /// Start the game, or bring it forward (`ToBase::Play`).
    fn play(&mut self, show: Show) -> FromBase {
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
        let mut child = match spawn_game(show, self.game_priority) {
            Ok(c) => c,
            Err(e) => {
                log::error!("[Base] the game could not start: {e}");
                return FromBase::Refused { why: format!("the game could not start: {e}") };
            }
        };
        let pid = child.id();
        let (tx, rx) = mpsc::channel();
        if let Ok(mut slot) = self.shared.lock() {
            slot.pid = Some(pid);
            slot.events = Some(Arc::new(Mutex::new(rx)));
            slot.line = Some(tx.clone());
        }
        self.game = Some(Game { pid, tx });
        // A thread that sleeps until the game's process ends (no polling), then tells the loop.
        let proxy = self.proxy.clone();
        let waited = std::thread::Builder::new().name("base-game-wait".into()).spawn(move || {
            let code = child.wait().ok().and_then(|s| s.code());
            let _ = proxy.send_event(BaseEvent::GameEnded { pid, code });
        });
        if let Err(e) = waited {
            log::error!("[Base] the thread watching the game could not start ({e}): its end will not be noticed");
        }
        log::info!("[Base] Play: started the game (process {pid}, {show:?})");
        FromBase::Playing { pid, started: true }
    }

    /// The game's process ended.
    fn game_ended(&mut self, event_loop: &ActiveEventLoop, pid: u32, code: Option<i32>) {
        if self.game.as_ref().map(|g| g.pid) != Some(pid) {
            return;
        }
        self.game = None; // drops the line's sender: its waiting GameEvents ends
        if let Ok(mut slot) = self.shared.lock() {
            *slot = GameSlot::default();
        }
        match code {
            Some(0) => log::info!("[Base] the game (process {pid}) ended"),
            Some(c) => log::warn!("[Base] the game (process {pid}) ended with exit code {c}: if it crashed, game-crash.log beside this log says why"),
            None => log::warn!("[Base] the game (process {pid}) ended with no exit code (ended by the system or a signal)"),
        }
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
        if self.windows[i].finished() {
            let w = self.windows.remove(i);
            log::info!("[Base] the {} window closed: its form ended", w.page);
            drop(w);
            self.end_if_done(event_loop);
        }
    }

    /// Whether the connections should run (piece 1d): the identity unlocked, no game running (this base
    /// service's or another), and Stay connected on or a Chat window open.
    fn links_wanted(&self) -> bool {
        links_wanted(self.held.get().is_some(), self.game.is_some() || self.other_game.is_some(), self.stay_connected, self.windows.iter().any(|w| w.page == "chat"))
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
            (true, false) => self.close_links(if self.stay_connected || self.windows.iter().any(|w| w.page == "chat") { "a game is running, or the identity is locked" } else { "Stay connected is off and no Chat window is open" }),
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
                crate::gui::notice_panel::open_entry(&mut links.gs, &entry);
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
        let shared = if page == "chat" { self.links.as_mut().map(|l| &mut l.gs) } else { None };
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

    /// A base service started for the game ends once the game has ended and no tool window is open.
    fn end_if_done(&self, event_loop: &ActiveEventLoop) {
        if self.for_game && self.game.is_none() && self.windows.is_empty() && self.play_by.is_none() && !self.stay_connected {
            log::info!("[Base] the game ended and no tool window is open: this base service, started for the game, ends");
            event_loop.exit();
        }
    }
}

/// THE RULE for the connections (piece 1d), pure: they run while the identity is `unlocked`, no game
/// is running (`game`: one keeps its own connections, and two programs would write the same message
/// stores), and the person keeps them on (`stay_connected`) or a Chat window is open (`chat_open`).
pub fn links_wanted(unlocked: bool, game: bool, stay_connected: bool, chat_open: bool) -> bool {
    unlocked && !game && (stay_connected || chat_open)
}

/// Stay connected as a settings change names it (piece 1b's merge patch, `notifications.stay_connected`):
/// None when the change does not touch it; a value that is not true reads as off, as config.json's
/// default is.
pub fn stay_connected_in(patch: &serde_json::Value) -> Option<bool> {
    let n = patch.get("notifications")?;
    if n.is_null() {
        return Some(false);
    }
    n.get("stay_connected").map(|v| v.as_bool() == Some(true))
}

/// Wait for process `pid` (not a child of this one) to end. Windows: the process's own handle, waited
/// on with no polling. Elsewhere: whether it still exists, every few seconds (a non-child process has
/// no handle to wait on); a process already gone returns at once.
fn wait_for_exit(pid: u32) {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, WAIT_FAILED};
        use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE};
        // SAFETY: plain calls; the handle is closed once, below, and only when it was opened.
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return };
            if WaitForSingleObject(h, INFINITE) == WAIT_FAILED {
                log::warn!("[Base] waiting for process {pid} failed: taken as ended");
            }
            let _ = CloseHandle(h);
        }
    }
    #[cfg(unix)]
    {
        // SAFETY: signal 0 sends nothing; it only asks whether the process exists.
        while unsafe { libc::kill(pid as libc::pid_t, 0) } == 0 {
            std::thread::sleep(Duration::from_secs(3));
        }
    }
}

/// Start the game: this same program with `--play` (piece 1a). It inherits this process's
/// environment, less `HUMANITY_TAKE_FOCUS`, since how this launch was made goes with it instead
/// (`LAUNCH_SHOW_ENV`: the game would read the base service as a script's launch and open behind).
/// On Windows it starts with `priority`, the class the launch had before this base service lowered
/// its own (a child inherits a below-normal class otherwise).
pub fn spawn_game(show: Show, priority: Option<u32>) -> std::io::Result<std::process::Child> {
    let exe = std::env::current_exe()?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--play").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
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
            BaseEvent::GameEnded { pid, code } => self.game_ended(event_loop, pid, code),
            BaseEvent::SettingsChanged { patch, from } => {
                for w in &mut self.windows {
                    if from != settings::MadeBy::Window(w.origin()) {
                        w.take_settings(&patch);
                    }
                }
                if let Some(links) = self.links.as_mut().filter(|_| from != settings::MadeBy::Window(links::ORIGIN)) {
                    links.take_settings(&patch);
                }
                // Stay connected turned on or off (about_to_wait opens or closes the connections).
                if let Some(on) = stay_connected_in(&patch) {
                    self.stay_connected = on;
                    log::info!("[Base] Stay connected is now {}", if on { "on" } else { "off" });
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
        let shared = if self.windows[i].page == "chat" { self.links.as_mut().map(|l| &mut l.gs) } else { None };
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
        let now = Instant::now();
        self.notices.tick(now);
        let links_due = self.links.as_mut().map(|l| l.next_wake(now));
        let soonest = self.windows.iter().filter_map(|w| w.repaint_at()).chain(self.play_by).chain(lock_check).chain(links_due).chain(self.notices.next_wake()).min();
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
