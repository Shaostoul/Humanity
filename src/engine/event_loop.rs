//! The app's event loop and what wakes it (base service piece 1e, 2026-12-15: split from the tray's
//! window code, notifications rung 2 part 2, when the game stopped hiding in the tray: its close
//! button quits, and the tray icon is the base service's, src/base/tray.rs).
//!
//! - **The loop** is built here with a proxy, so a click on a notice, the base service's line
//!   (engine/base_line.rs) and a socket's frame can wake it while it waits ([`wake`]).
//! - **Closed by another program** (Windows: a WM_CLOSE posted from outside, as `taskkill` without
//!   `/F` and an installer send) quits, saved: a person's close button and Alt+F4 SEND the close and
//!   never post it, so only another program's request is told apart (`note_message`, `posted`),
//!   one posted to winit's own message window included, whose window procedure would destroy it and
//!   leave the game running until forced. Agents close the operator's game that way so it saves
//!   (CLAUDE.md, "The operator's machine").
//! - **Hidden** (a phone: its time in the background and its connection-only start,
//!   engine/app_lifecycle.rs and engine/connection_only.rs): no frame is drawn (`about_to_wait` stops
//!   asking for redraws and the RedrawRequested arm returns at once, src/lib.rs), and four times a
//!   second a tick reads and keeps the sockets (`frame_net::pump`, the frame's own network pump),
//!   takes the clicks on notices and plays a notice's sound, so notices still arrive. [`show`]
//!   brings the window back.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};

use crate::engine::state::EngineState;
use crate::notifications as n;

/// How often a hidden window reads its sockets.
pub(crate) const TICK: Duration = Duration::from_millis(250);

/// The window hidden with its sockets still read, on `EngineState` (the module notes).
#[derive(Default)]
pub(crate) struct Hidden {
    /// The window is hidden: no frame is drawn, and a tick reads the sockets.
    pub(crate) on: bool,
    /// When the tick next runs.
    pub(crate) next_tick: Option<Instant>,
    /// When it last ran (its step).
    pub(crate) last_tick: Option<Instant>,
}

static PROXY: OnceLock<Mutex<EventLoopProxy<()>>> = OnceLock::new();

/// Another program asked the app to close: a WM_CLOSE was posted to one of its windows (Windows).
static OUTSIDE_CLOSE: AtomicBool = AtomicBool::new(false);
/// The app's window (its HWND), once known (0 until then): a close posted to it is passed on, so
/// winit says CloseRequested; one posted to another of the app's windows is kept from it.
#[cfg(windows)]
static MAIN_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Remember the app's window for `note_message` (once; a load each call after).
#[cfg(windows)]
fn remember_main_window(window: &winit::window::Window) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if MAIN_HWND.load(Ordering::Relaxed) != 0 {
        return;
    }
    if let Ok(handle) = window.window_handle() {
        if let RawWindowHandle::Win32(h) = handle.as_raw() {
            MAIN_HWND.store(h.hwnd.get(), Ordering::Relaxed);
        }
    }
}

/// The app's event loop, with the proxy [`wake`] uses and, on Windows, the hook that tells another
/// program's close request from a person's (`note_message`). The first thing an app with a window does, so the helper threads
/// are made here, before anything else asks for a pool (humanity_core::cores).
pub(crate) fn event_loop() -> EventLoop<()> {
    start_helpers();
    #[allow(unused_mut)]
    let mut builder = EventLoop::builder();
    #[cfg(windows)]
    {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        // True keeps the message from its window procedure (`note_message`).
        builder.with_msg_hook(note_message);
    }
    let event_loop = builder.build().expect("Failed to create event loop");
    let _ = PROXY.set(Mutex::new(event_loop.create_proxy()));
    event_loop
}

/// Make the helper threads a frame's work is shared with, as many as this computer's cores allow.
fn start_helpers() {
    humanity_core::cores::start(crate::ai::hardware::physical_cores().map(|n| n as usize));
}

/// The phone's [`event_loop`] (Android rung A1): winit builds it on the activity android_main was
/// handed (src/android.rs), with the same wake-up proxy. No close hook on a phone.
#[cfg(target_os = "android")]
pub(crate) fn event_loop_android(app: winit::platform::android::activity::AndroidApp) -> EventLoop<()> {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    start_helpers();
    let mut builder = EventLoop::builder();
    builder.with_android_app(app);
    let event_loop = builder.build().expect("Failed to create event loop");
    let _ = PROXY.set(Mutex::new(event_loop.create_proxy()));
    event_loop
}

/// Wake the event loop (from any thread): a click on a notice and the base service's line call this,
/// so a loop waiting (the window hidden, or a frame not yet asked for) takes it at once.
pub(crate) fn wake() {
    if let Some(p) = PROXY.get() {
        if let Ok(p) = p.lock() {
            let _ = p.send_event(());
        }
    }
}

/// Every message winit takes from the queue passes here first; true keeps it from its window
/// procedure. A POSTED WM_CLOSE comes from another program (taskkill, an installer): the window's
/// own close button and Alt+F4 send theirs straight to the window procedure, which never passes
/// through the queue. `taskkill` without `/F` posts it to every top-level window it finds showing:
/// with the app's window hidden (a hidden rig boot) that is only winit's own message window, whose window
/// procedure would destroy it (seen on the second rig run, 2026-10-31: the hidden game stayed up
/// until it was forced, 15 s later). So a close posted to any of the app's windows asks the app to
/// close (`about_to_wait` quits, saved), and one posted to a window other than the app's own is
/// kept from it.
#[cfg(windows)]
fn note_message(msg: *const core::ffi::c_void) -> bool {
    /// The head of Win32's MSG: the window, then the message.
    #[repr(C)]
    struct Head {
        hwnd: isize,
        message: u32,
    }
    if msg.is_null() {
        return false;
    }
    // SAFETY: winit hands the MSG it just took from the queue; its first two fields are these.
    let head = unsafe { &*(msg as *const Head) };
    match posted(head.message, head.hwnd, MAIN_HWND.load(Ordering::Relaxed)) {
        Posted::Other => false,
        Posted::CloseMain => {
            OUTSIDE_CLOSE.store(true, Ordering::SeqCst);
            false
        }
        Posted::CloseOther => {
            OUTSIDE_CLOSE.store(true, Ordering::SeqCst);
            true
        }
    }
}

/// What a message taken from the queue is, to the event loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Posted {
    /// Nothing of ours.
    Other,
    /// Another program's close of the app's own window (`main`, or any window while `main` is not
    /// yet known): passed on, so winit says CloseRequested.
    CloseMain,
    /// Another program's close sent to another of the app's windows (winit's message window): the
    /// app is asked to close, and the window is kept from it.
    CloseOther,
}

/// Classify a message taken from the queue (`main` is the app's window, 0 while not yet known).
/// Pure.
pub(crate) fn posted(message: u32, hwnd: isize, main: isize) -> Posted {
    const WM_CLOSE: u32 = 0x0010;
    match message {
        WM_CLOSE if main == 0 || hwnd == main => Posted::CloseMain,
        WM_CLOSE => Posted::CloseOther,
        _ => Posted::Other,
    }
}

/// The window came to the front, or went behind another one.
pub(crate) fn focused(state: &mut EngineState, focused: bool) {
    // Drives the foreground/background FPS cap (v0.1016).
    state.window_focused = focused;
    crate::crash::in_front(focused);
    if !focused {
        state.giving.lose_key();
    }
    // NOTE (v0.1072): background_no_cursor is not cleared here. Windows delivers Focused(true) during creation with no user action, which
    // disarmed the background guard before the boot frame and let apply_window_mode's maximize steal focus anyway. The deliberate click-in
    // path lives in MouseInput: the launch flag only means "don't steal focus", never "stay half-dead".
}

/// Did another program ask the app to close (a posted WM_CLOSE, `note_message`)? Taken: the window's
/// CloseRequested asks once, for its log line, so `about_to_wait` does not quit a second time.
pub(crate) fn closed_by_another_program() -> bool {
    OUTSIDE_CLOSE.swap(false, Ordering::SeqCst)
}

/// Show the window again, or bring it forward (a click on a notice, the base service's Show Project
/// Universe). `focus`: bring it in front, for a person's click; a script's instance never takes the
/// focus.
pub(crate) fn show(state: &mut EngineState, focus: bool) {
    let background = crate::engine::launch_focus::launch_in_background();
    if state.hidden.on {
        state.hidden.on = false;
        state.hidden.next_tick = None;
        if background {
            crate::engine::launch_focus::show_window_behind(&gpu!(state).window);
        } else {
            gpu!(state).window.set_visible(true);
        }
        // The first frame back steps from now, not from when the window went.
        state.last_frame = Instant::now();
        log::info!("window: shown again");
    }
    if focus && !background {
        gpu!(state).window.set_minimized(false);
        gpu!(state).window.focus_window();
    }
    gpu!(state).window.request_redraw();
}

/// The event loop is about to wait. Shown: ask for the next frame at once. Hidden: run the tick when
/// it is due (or when a click on a notice woke the loop) and wait until the next one. True when the
/// app must leave (another program's close, or a quit asked while hidden): the caller saves and
/// exits.
pub(crate) fn about_to_wait(state: &mut EngineState, event_loop: &ActiveEventLoop) -> bool {
    #[cfg(windows)]
    remember_main_window(&gpu!(state).window);
    // The hidden-boot window's dev request (show it behind / hide it again mid-run, for a one-boot
    // A/B/A measurement): engine/rig_window.rs. Answers only a hidden script boot.
    crate::engine::rig_window::poll_request(&gpu!(state).window);
    // Another program's close that reached no CloseRequested (posted to winit's own window, as
    // taskkill does while the app's window is hidden): quit, saved.
    if closed_by_another_program() {
        log::info!("window: another program asked HumanityOS to close: quitting");
        return true;
    }
    if !state.hidden.on {
        // The next frame at once on a desktop; on a phone only when something changed (engine/redraw.rs).
        crate::engine::redraw::shown(state, event_loop);
        return false;
    }
    let now = Instant::now();
    let due = state.hidden.next_tick.is_none_or(|t| now >= t);
    if due || n::toast::clicks_waiting() {
        tick(state, now);
    }
    if std::mem::take(&mut state.gui_state.shell.quit_requested) {
        return true;
    }
    if !state.hidden.on {
        // The tick showed the window.
        crate::engine::redraw::shown(state, event_loop);
        return false;
    }
    event_loop.set_control_flow(ControlFlow::WaitUntil(state.hidden.next_tick.unwrap_or(now + TICK)));
    false
}

/// One tick of a hidden window: the network as the frame pumps it (which takes the clicks on notices
/// too: `frame_net::pump` calls `notice_clicks::pump`), the dev request, and the sounds a notice
/// queued.
fn tick(state: &mut EngineState, now: Instant) {
    // The real time since the last tick (the reconnect countdown and the links' timers run on it),
    // never more than a few seconds after the computer slept.
    let dt = state.hidden.last_tick.map_or(TICK, |t| now.saturating_duration_since(t)).min(Duration::from_secs(5)).as_secs_f32();
    state.hidden.last_tick = Some(now);
    state.hidden.next_tick = Some(now + TICK);
    crate::engine::frame_net::pump(state, dt);
    // The sounds queued since the last tick, as the frame's audio stage plays them (each on its
    // bus: a notice's on the notifications volume, BUG-265).
    crate::engine::sfx::play_queued(state);
    // The updater's news, as the frame takes it (frame_hud_voice.rs), and on a phone left by the
    // person an update that finished downloading meanwhile installs by itself when they chose that
    // (src/updater.rs `install_if_away`, 2026-11-28).
    let needed = crate::gui::bottom_strip::world_files::line_is_needed(&state.gui_state, state.world_loaded);
    state.gui_state.updates.updater.world.give_way(needed);
    if state.gui_state.updates.updater.poll() {
        state.gui_state.updates.update_toast_visible = true;
    }
    // A signed release record seen for the first time is kept on the device (config.json
    // `update_signed_seen`), saved now, before an install by itself can end the app.
    if state.gui_state.updates.updater.take_unsaved() {
        state.gui_state.save_settings();
    }
    state.gui_state.updates.updater.install_if_away();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing the hidden window's tick runs starts a voice session or the microphone test, and the
    /// network pump it shares with the frame hands a peer's voice frame on only while voice is
    /// wanted, so while hidden nothing feeds a session (read from the source: the tick cannot run
    /// in a unit test; the pattern of engine/quit.rs). Seen red 2026-10-31 on part 2 as merged
    /// (22983c236), whose pump pushed every VoiceFrame: "the network pump feeds a peer's voice
    /// without asking voice_wanted".
    #[test]
    fn the_hidden_tick_never_starts_or_feeds_voice() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}")).replace("\r\n", "\n");
        for rel in ["src/engine/event_loop.rs", "src/engine/frame_net.rs", "src/engine/notice_clicks.rs"] {
            let src = read(rel);
            let code = src.split("#[cfg(test)]").next().unwrap_or("");
            for starts in ["start_voice_session", "start_mic_test"] {
                assert!(!code.contains(starts), "{rel} starts voice ({starts}); the hidden tick runs it");
            }
        }
        let net = read("src/engine/frame_net.rs");
        let at = net.find("crate::net::voice::push_remote_opus(").expect("the pump hands peers' voice on");
        let before = &net[at.saturating_sub(600)..at];
        assert!(
            before.contains("if !crate::gui::pages::chat::voice_wanted(&state.gui_state) {"),
            "the network pump feeds a peer's voice without asking voice_wanted"
        );
        assert_eq!(net.matches("push_remote_opus(").count(), 1, "one place hands peers' voice on");
    }

    /// A WM_CLOSE posted to ANY of the app's windows is another program's close (taskkill posts it
    /// to winit's own message window while the app's window is hidden, as a hidden rig boot's is): the app's own window has it
    /// passed on, any other window has it kept from it. Every other message is nothing of ours.
    /// Seen red twice on 2026-10-31: on the second rig run, when the first version counted a close
    /// only on the app's own window and the hidden game outlived `taskkill` until forced ("Game
    /// pid 14272 forced after 15 s"); and here with `CloseOther` folded back into `Other` ("winit's
    /// own window, while hidden").
    #[test]
    fn a_close_posted_to_any_of_our_windows_is_from_outside() {
        const WM_CLOSE: u32 = 0x0010;
        assert_eq!(posted(WM_CLOSE, 7, 7), Posted::CloseMain);
        assert_eq!(posted(WM_CLOSE, 9, 7), Posted::CloseOther, "winit's own window, while hidden");
        assert_eq!(posted(WM_CLOSE, 9, 0), Posted::CloseMain, "our window not known yet: passed on");
        assert_eq!(posted(0x0112, 7, 7), Posted::Other, "WM_SYSCOMMAND is the person's close, sent on to WM_CLOSE");
    }
}
