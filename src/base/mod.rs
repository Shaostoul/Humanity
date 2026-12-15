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
//! WHAT RUNG 0 DOES NOT DO YET, so nobody relies on it: no tray, no duties, no connection, no signing
//! for other programs beyond the pipe check, and it WRITES NO SETTINGS ([`run_background`] holds the
//! settings store): until rung 1 makes the base service the one writer of config.json, the app writes
//! it, and two writers would undo each other (the design's "Before rung 1", item 1). Nothing starts it
//! but a person or a script typing `--background`; no setting or shortcut offers it yet.

pub mod cli;
pub mod pipe_server;
pub mod tool_window;

use crate::net::keys::{IdentityKeys, Signing};
use crate::net::local_pipe::{self, Address};
use humanity_protocol::pipe::{self, FromBase, Show, ToBase};
use pipe_server::{BindError, Handler, Listener};
use std::sync::mpsc;
use std::sync::Arc;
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

/// What the pipe's threads ask of the event loop, which owns every window.
pub enum BaseEvent {
    /// Open (or bring forward) a tool window; the answer goes back on `reply`.
    Open { page: String, show: Show, reply: mpsc::Sender<FromBase> },
    /// Close a tool window (as its own close button would); the answer goes back on `reply`.
    Close { page: String, reply: mpsc::Sender<FromBase> },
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

/// `HumanityOS --background`: run the base service until it is asked to stop. The exit code: 0 after a
/// stop, or when another base service already runs for this person (it keeps running); 1 when it
/// could not start.
pub fn run_background() -> i32 {
    crate::log_files::init(crate::log_files::BASE_LOGS);
    let started = Instant::now();
    log::info!("[Base] starting: the base service, rung 0 (docs/design/base-service.md)");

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

    // Until rung 1 the app owns config.json (the module notes).
    crate::config::hold_settings_saves("the base service, until rung 1 makes it the one writer of the settings");

    let keys = unlock();

    let event_loop = match EventLoop::<BaseEvent>::with_user_event().build() {
        Ok(el) => el,
        Err(e) => {
            log::error!("[Base] the event loop could not start: {e}");
            return 1;
        }
    };
    let proxy = event_loop.create_proxy();
    if let Err(e) = listener.serve(VERSION, handler(keys, proxy, started)) {
        log::error!("[Base] the pipe's thread could not start: {e}");
        return 1;
    }
    log::info!("[Base] ready: listening at {} after {:.0} ms; sleeping until a program asks", addr.path.display(), started.elapsed().as_secs_f64() * 1000.0);

    let mut app = BaseApp { windows: Vec::new() };
    if let Err(e) = event_loop.run_app(&mut app) {
        log::error!("[Base] the event loop ended with an error: {e}");
        return 1;
    }
    log::info!("[Base] stopped after {:.1} s", started.elapsed().as_secs_f64());
    0
}

/// The identity, unlocked the way the person chose: the app's own launch rules
/// (`AppConfig::apply_to_gui_state`), so the base service never opens it in a way the app would not.
/// "Remember on this device" opens it from the system's key store; Quick PIN and Always ask leave it
/// locked (the PIN and passphrase windows are rung 1's).
fn unlock() -> Option<IdentityKeys> {
    let config = crate::config::AppConfig::load();
    let mut state = crate::gui::GuiState::default();
    config.apply_to_gui_state(&mut state);
    let keys = state.identity.identity_keys.take();
    match &keys {
        Some(k) => log::info!("[Base] the identity is unlocked ({}...)", humanity_core::text::prefix(&k.public_key_hex(), 16)),
        None => log::info!("[Base] the identity is locked (or there is none): the pipe check answers Locked"),
    }
    keys
}

/// The pipe's requests (the module notes), answered on each connection's thread. Windows are the
/// event loop's, so opening one is asked of it and waited for.
pub fn handler(keys: Option<IdentityKeys>, proxy: EventLoopProxy<BaseEvent>, started: Instant) -> Handler {
    Arc::new(move |request| handle(request, keys.as_ref(), &proxy, started))
}

fn handle(request: ToBase, keys: Option<&IdentityKeys>, proxy: &EventLoopProxy<BaseEvent>, started: Instant) -> FromBase {
    match request {
        ToBase::Ping => FromBase::Pong { pid: std::process::id(), up_ms: started.elapsed().as_millis() as u64 },
        ToBase::SignCheck { nonce } => sign_check(&nonce, keys),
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
        ToBase::Stop => {
            log::info!("[Base] asked to stop over the pipe");
            let _ = proxy.send_event(BaseEvent::Stop);
            FromBase::Stopping
        }
        // The hello is the conversation's, never the handler's (pipe_server::converse).
        ToBase::Hello { .. } => FromBase::Refused { why: "the hello comes once".into() },
    }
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

/// The event loop's side: the tool windows. With none open it does nothing at all between events.
struct BaseApp {
    windows: Vec<tool_window::ToolWindow>,
}

impl ApplicationHandler<BaseEvent> for BaseApp {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        // No window until a program asks for one (the module notes).
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: BaseEvent) {
        match event {
            BaseEvent::Open { page, show, reply } => {
                let answer = if let Some(w) = self.windows.iter().find(|w| w.page == page) {
                    w.bring_forward(show);
                    FromBase::Opened { page }
                } else {
                    match tool_window::ToolWindow::open(event_loop, &page, show) {
                        Ok(w) => {
                            self.windows.push(w);
                            FromBase::Opened { page }
                        }
                        Err(why) => {
                            log::error!("[Base] the {page} window could not open: {why}");
                            FromBase::Refused { why }
                        }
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
            }
            BaseEvent::Stop => event_loop.exit(),
        }
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(i) = self.windows.iter().position(|w| w.id() == id) else {
            return;
        };
        if matches!(event, WindowEvent::CloseRequested) {
            // Closing a tool window ends it: its GPU device and its memory go with it, back to the
            // no-window state (measured: the design's rung 0 table).
            let w = self.windows.remove(i);
            log::info!("[Base] the {} window closed", w.page);
            return;
        }
        self.windows[i].on_window_event(event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // Sleep until the next event, or until the soonest repaint a window's page asked for (a
        // blinking cursor, an animation); never a fixed tick.
        let soonest = self.windows.iter().filter_map(|w| w.repaint_at()).min();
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
    // answered here the way the real handler answers them, minus the window.
    let keys = IdentityKeys::generate();
    let public = keys.public_key_hex();
    let started = Instant::now();
    let handler: Handler = Arc::new(move |request| match request {
        ToBase::Open { page, .. } if !TOOL_PAGES.contains(&page.as_str()) => FromBase::Refused { why: format!("no tool window draws \"{page}\"") },
        ToBase::Open { page, .. } => FromBase::Opened { page },
        ToBase::Close { page } => FromBase::Closed { page },
        ToBase::Stop => FromBase::Stopping,
        ToBase::Ping => FromBase::Pong { pid: std::process::id(), up_ms: started.elapsed().as_millis() as u64 },
        ToBase::SignCheck { nonce } => sign_check(&nonce, Some(&keys)),
        ToBase::Hello { .. } => FromBase::Refused { why: "hello twice".into() },
    });
    listener.serve(VERSION, handler).map_err(|e| format!("serve: {e}"))?;

    match local_pipe::Client::connect(&addr, "0.0.0-not-this-version") {
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => done.push("a program of another version is refused at the hello".into()),
        Err(e) => return Err(format!("another version failed oddly: {e}")),
        Ok(_) => return Err("a program of another version was welcomed".into()),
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
    match client.ask(&ToBase::Open { page: "the_world".into(), show: Show::Hidden }).map_err(|e| format!("open: {e}"))? {
        FromBase::Refused { .. } => done.push("a page with no tool window is refused".into()),
        other => return Err(format!("an unknown page answered {other:?}")),
    }
    match client.ask(&ToBase::Stop).map_err(|e| format!("stop: {e}"))? {
        FromBase::Stopping => done.push("stop answered".into()),
        other => return Err(format!("stop answered {other:?}")),
    }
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
