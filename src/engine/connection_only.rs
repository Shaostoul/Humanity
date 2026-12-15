//! The connection without a window (2026-12-04, BUG-462: after the phone restarted, nothing
//! arrived until HumanityOS was opened once, even with Stay connected on).
//!
//! WHY. On a phone the chat connection and the notices are the Rust side's: the network pump that
//! a frame runs (`frame_net::pump`), which a window hidden in the tray, or a phone app off the
//! screen, runs a few times a second (`tray_window::tick`). Until today that ran only inside the
//! windowed app, which Android starts only when the person opens it. After a restart (or an update,
//! which ends the app to replace it) the stay-connected service had nothing to keep alive.
//!
//! WHAT. The same engine the windowed app boots (`EngineState::boot`), booted with no GPU, the way
//! the headless sim runner boots it, and with none of the app's outside services (no audio, no
//! updater, no weather), on a thread of its own; then the hidden window's tick, the network pump
//! and the sounds' queue (dropped, with no audio), until the window takes over. Android's notices
//! come from the same rules as ever (`notifications::decide`), through the same calls into Java.
//! Started on a phone by android/java/.../Boot.java through src/android.rs, only when the person
//! has Stay connected on and their identity opens without them ("Remember on this device"):
//! without an unlocked identity the app never connects (frame_net.rs, the limited-mode guard), so
//! the run ends at once ([`Ended::Locked`]) and the caller takes the service down.
//!
//! THE WINDOW TAKES OVER. When the person opens the app, android_main runs in the same process,
//! and before it boots the windowed app it calls [`Runner::hand_over`]: the run stops at its next
//! tick, saves the settings it changed, closes its connection and drops its state, and only then
//! does the windowed app boot its own, so one connection, one state and one writer of every file at
//! a time. No run starts after that in the process: the windowed app's end ends the process
//! (engine/app_lifecycle.rs), and winit could not start a window in it twice.
//!
//! The thread catches its own panic: the panic hook has written it to game.log and game-crash.log, and
//! the caller is told ([`Ended::Panicked`]) so a notification never claims a connection that died.
//!
//! Only a phone starts it (src/android.rs); a desktop build compiles it for its tests.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::engine::state::EngineState;

/// How often the run pumps the network: the hidden window's tick (engine/tray_window.rs).
const TICK: Duration = crate::engine::tray_window::TICK;

/// Why a run without a window ended by itself. Never said when the window took over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ended {
    /// The identity did not open without the person, so there is nothing to connect with.
    Locked,
    /// The run panicked (written to game.log and game-crash.log by the panic hook).
    Panicked,
}

/// What a run needs: where the data and the saves are, the settings as read (None is a fresh
/// install), and what to do when it ends by itself (on a phone: take the service down).
pub(crate) struct Start {
    pub data_dir: PathBuf,
    pub saves_dir: PathBuf,
    pub config: Option<crate::config::AppConfig>,
    pub on_end: Box<dyn FnOnce(Ended) + Send>,
}

struct Run {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

/// At most one run without a window per process, until the window takes over.
pub(crate) struct Runner {
    run: Mutex<Option<Run>>,
    /// Set by [`Runner::hand_over`], under the same lock as `run`, so a start racing the window's
    /// arrival either is stopped by it or never starts.
    window: AtomicBool,
}

/// The process's runner (src/android.rs starts and hands over through it).
// reuse: not a reuse: the one running connection's handle, never data served from memory.
pub(crate) static RUNNER: Runner = Runner::new();

impl Runner {
    pub(crate) const fn new() -> Self {
        Runner { run: Mutex::new(None), window: AtomicBool::new(false) }
    }

    /// Start the connection without a window, on a thread of its own: false when the window has
    /// already taken over, a run is already going, or the thread could not be made.
    pub(crate) fn start(&self, start: Start) -> bool {
        let Ok(mut run) = self.run.lock() else { return false };
        if self.window.load(Ordering::SeqCst) || run.is_some() {
            return false;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        match std::thread::Builder::new().name("connection-only".into()).spawn(move || body(start, &flag)) {
            Ok(thread) => {
                log::info!("connection only: started without a window");
                *run = Some(Run { stop, thread });
                true
            }
            Err(e) => {
                log::warn!("connection only: its thread could not be made: {e}");
                false
            }
        }
    }

    /// The window takes over (the module docs): a run going stops, saves its settings, closes its
    /// connection and drops its state before this returns, and none starts after it.
    pub(crate) fn hand_over(&self) {
        let taken = match self.run.lock() {
            Ok(mut run) => {
                self.window.store(true, Ordering::SeqCst);
                run.take()
            }
            Err(_) => None,
        };
        if let Some(run) = taken {
            let started = Instant::now();
            run.stop.store(true, Ordering::SeqCst);
            run.thread.thread().unpark();
            let _ = run.thread.join();
            log::info!("connection only: the window took over after {:.1} s", started.elapsed().as_secs_f32());
        }
    }

    /// Whether the window has taken over.
    pub(crate) fn window_here(&self) -> bool {
        self.window.load(Ordering::SeqCst)
    }

    /// Whether a start without a window may go: no window has taken over and no run has started in
    /// this process (one ended by itself counts: one start per process, as for the window).
    pub(crate) fn idle(&self) -> bool {
        !self.window_here() && self.run.lock().is_ok_and(|run| run.is_none())
    }

    /// Whether a run is going (it may have ended by itself since; the thread is joined at the hand-over).
    #[cfg(test)]
    fn running(&self) -> bool {
        self.run.lock().map(|r| r.as_ref().is_some_and(|r| !r.thread.is_finished())).unwrap_or(false)
    }
}

/// Whether a phone reconnects by itself after a restart or an update (src/android.rs, BUG-462):
/// only with Stay connected on, and only with an identity that opens without the person, which is
/// "Remember on this device" (Android's key store holds it) or a key kept in the clear (a key from
/// before the passphrase, which the boot still opens and Settings offers to encrypt). Always ask
/// and Quick PIN need the person, so the app reconnects when they open it, as Settings says
/// (`notifications.battery_restart`). The same rule the boot applies (config.rs, the auto-unlock
/// at start), asked before anything starts so the service's notification never flashes up over a
/// connection that cannot open; a key store that fails anyway ends the run as [`Ended::Locked`].
pub(crate) fn reconnects_alone(config: &crate::config::AppConfig) -> bool {
    use humanity_core::auto_unlock::AutoUnlockMode;
    if !config.notifications.stay_connected {
        return false;
    }
    if config.needs_key_migration() {
        return true;
    }
    config.needs_passphrase() && config.auto_unlock_mode == AutoUnlockMode::Keychain && !config.public_key_hex.is_empty()
}

/// The run's thread: the run, its panic caught, and its end told unless the window took over.
fn body(start: Start, stop: &AtomicBool) {
    let Start { data_dir, saves_dir, config, on_end } = start;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(data_dir, saves_dir, config, stop)));
    let ended = match outcome {
        Ok(ended) => ended,
        Err(_) => Some(Ended::Panicked),
    };
    if stop.load(Ordering::SeqCst) {
        return; // the window took over: it owns the connection and the service now
    }
    if let Some(why) = ended {
        log::warn!("connection only: ended by itself ({why:?})");
        on_end(why);
    }
}

/// Boot with no GPU and pump the network until stopped: None when stopped, else why it ended.
fn run(data_dir: PathBuf, saves_dir: PathBuf, config: Option<crate::config::AppConfig>, stop: &AtomicBool) -> Option<Ended> {
    let started = Instant::now();
    let mut state = EngineState::boot(
        crate::engine::engine_boot::BootOptions {
            data_dir,
            saves_dir,
            config,
            services: false,
            boot_timer: humanity_core::boot_timing::BootTimer::new(started),
            egui_ctx: egui::Context::default(),
        },
        None,
    );
    log::info!("connection only: booted in {:.1} s", started.elapsed().as_secs_f32());
    if !may_run(&state) {
        return Some(Ended::Locked);
    }
    // Hidden and unfocused, as a phone app off the screen is: every notice goes to Android's bar.
    state.tray.hidden = true;
    state.window_focused = false;
    let mut last = Instant::now();
    while !stop.load(Ordering::SeqCst) {
        let now = Instant::now();
        let dt = now.saturating_duration_since(last).min(Duration::from_secs(5)).as_secs_f32();
        last = now;
        tick(&mut state, dt);
        std::thread::park_timeout(TICK);
    }
    // A setting the pump changed reaches the disk before the windowed app reads it.
    crate::config::flush_saves();
    None
}

/// Whether a booted state can connect at all: only with the identity open (frame_net.rs refuses
/// to connect with a locked one).
fn may_run(state: &EngineState) -> bool {
    state.gui_state.identity.identity_keys.is_some()
}

/// One tick: the network as the frame pumps it, and the sounds it queued (dropped: no audio).
fn tick(state: &mut EngineState, dt: f32) {
    crate::engine::frame_net::pump(state, dt);
    crate::engine::sfx::play_queued(state);
}

#[cfg(test)]
#[path = "connection_only_tests.rs"]
mod tests;
