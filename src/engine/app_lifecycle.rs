//! The app going to the background and coming back: Android's drawing surface taken away and
//! given back (Android rung A1, 2026-11-14, docs/design/platforms.md).
//!
//! WHY. On a phone the system takes the window's drawing surface away whenever the app leaves the
//! screen (the home button, another app, the screen turning off), and gives a NEW one when it comes
//! back. winit says so with `suspended` and a second `resumed`. A wgpu surface made on the old
//! window must not be drawn to (the driver's window is gone), so it is dropped on `suspended` and
//! made again from the same winit window on the next `resumed`. Until 2026-11-14 the app handled
//! only the first `resumed` (it builds everything there) and ignored the rest, which on a phone is
//! a black screen, or a crash, the first time the person switches apps.
//!
//! WHILE AWAY the app runs as a window hidden in the tray does (engine/tray_window.rs): nothing is
//! drawn and the sockets are read a few times a second, so chat stays connected for as long as
//! Android lets a background app run (keeping it running after that is rung A4). The game is
//! saved on the way out, as closing into the tray saves it: Android may end a background app at
//! any moment without asking it first.
//!
//! A DESKTOP never sees any of this: winit on Windows, macOS and Linux calls `resumed` once at the
//! start and never `suspended`, so these are no-ops there and the desktop's behaviour is unchanged.
//!
//! WHEN THE ACTIVITY GOES FOR GOOD (2026-12-04, BUG-463: reopening the app shortly after closing it
//! hung on the H logo, then closed). Swiping HumanityOS away in the recent-apps list (or the no-GPU
//! dialog's Close) finishes Android's activity, and its `onDestroy` reaches android-activity, which
//! waits on Android's main thread until `android_main` returns (android-activity 0.6.1,
//! native_activity/glue.rs `notify_destroyed`). winit 0.30.13 drops that Destroy with a "TODO"
//! (platform_impl/android/mod.rs, `MainEvent::Destroy`) and the app never left its loop, so
//! `android_main` never returned: Android's main thread was frozen for good while the Rust threads
//! ran on (which is why notices still came after the swipe, though the stay-connected service says
//! `stopWithTask`: stopping it needs that main thread). A process with a foreground service is not
//! ended when its task is removed, so with Stay connected on the frozen process lived on; opening
//! the app sent the launch to that frozen thread, Android's starting window (the H logo) stood
//! until Android ended the process as not responding, and the next open, in a new process, worked.
//! Even had `android_main` returned, a second start in the same process cannot work: winit builds
//! one event loop per process (event_loop.rs, `EVENT_LOOP_CREATED`, `RecreationAttempt`).
//!
//! So [`activity_ended`] asks Android, whenever the app has no surface (the activity's surface is
//! always gone before its onDestroy), whether the activity is finishing or destroyed; the frame
//! loop then saves the way every way out does and leaves, and src/android.rs ENDS THE PROCESS once
//! the loop is over, however it ended ([`run_then_code`]). The next open is a new process with a
//! fresh start. The stay-connected service ends with the process, as its `stopWithTask` always
//! meant: a swipe is the person closing the app. The activity is never re-created for a
//! configuration change (android/AndroidManifest.xml handles every one), so only a real end ends it.

use winit::event::WindowEvent;

use crate::engine::state::EngineState;

/// The app left the screen: drop the surface, save, and wait the way a window hidden in the tray
/// waits (the module docs).
pub(crate) fn suspended(state: &mut EngineState) {
    if !gpu!(state).renderer.has_surface() {
        return;
    }
    log::info!("lifecycle: suspended: the drawing surface is dropped until the app comes back");
    gpu!(state).renderer.drop_surface();
    crate::engine::quit::save_game(state);
    // An open scanner's camera stops while the app is away (gui/scan/, 2026-12-08).
    crate::gui::scan::left_app(&mut state.gui_state);
    state.tray.hidden = true;
    state.tray.next_tick = None;
    // The person left the app: an update downloaded and waiting installs by itself after a minute
    // away (at once with the screen off), unless they left words behind: a text box with the
    // keyboard, or text typed and not yet sent or saved, which Android ending the app to replace it
    // would lose. src/updater.rs `left_app`, 2026-11-28. Whether Stay connected is on goes too: an
    // install by itself first posts a notice that staying connected stops until the app is opened.
    let busy = state.egui_ctx.egui_wants_keyboard_input() || crate::gui::drafts::unsent_words(&state.gui_state);
    state.gui_state.updates.updater.stay_connected = state.gui_state.prefs.settings.notifications.stay_connected;
    state.gui_state.updates.updater.left_app(busy);
}

/// The app came back (a second `resumed`): a new surface on the same window, at the window's size
/// now (the phone may have turned while away), and the next frame at once.
pub(crate) fn resumed(state: &mut EngineState) {
    if gpu!(state).renderer.has_surface() {
        return;
    }
    let size = gpu!(state).window.inner_size();
    log::info!("lifecycle: resumed: a new drawing surface at {}x{}", size.width, size.height);
    let gpu = gpu!(state);
    gpu.renderer.recreate_surface(gpu.window.clone());
    state.tray.hidden = false;
    state.tray.next_tick = None;
    // In use again: nothing installs by itself until the person leaves (src/updater.rs `came_back`).
    state.gui_state.updates.updater.came_back();
    // The first frame back steps from now, not from when the app went away.
    state.last_frame = std::time::Instant::now();
    gpu!(state).window.request_redraw();
}

/// Whether a phone's activity has gone for good, so the frame loop must save and leave (the module
/// docs, "When the activity goes for good"). `state` is None before the app has booted (the no-GPU
/// dialog, `engine/no_gpu.rs`). Always false on a desktop.
pub(crate) fn activity_ended(state: Option<&EngineState>) -> bool {
    #[cfg(target_os = "android")]
    {
        let has_surface = state.is_some_and(|s| s.gpu.as_ref().is_some_and(|g| g.renderer.has_surface()));
        ended(has_surface, humanity_core::platform::android_jni::activity_ending)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = state;
        false
    }
}

/// The decision behind [`activity_ended`]: Android is asked only while there is no surface (the
/// activity's surface always goes before its onDestroy, and a frame on the screen must not pay a
/// call into Java), and only a clear yes ends the app. A failed ask keeps the app running and is
/// logged once, not at every hidden tick.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn ended(has_surface: bool, ask: impl FnOnce() -> Result<bool, String>) -> bool {
    if has_surface {
        return false;
    }
    match ask() {
        Ok(ending) => {
            if ending {
                log::info!("lifecycle: the activity is going for good (finishing or destroyed): saving, then the process ends");
            }
            ending
        }
        Err(e) => {
            static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
                log::warn!("lifecycle: could not ask Android whether the activity is ending: {e}");
            }
            false
        }
    }
}

/// Run the phone's start (src/android.rs `android_main`) and give the code the process ends with:
/// 0 when the event loop ended (the activity went, or a Quit), 1 when it panicked (the panic hook
/// has already written it to game.log and game-crash.log). The process always ends after it, because
/// winit cannot build a second event loop in the same process (the module docs). Before
/// 2026-12-04 a panic reached android-activity, which finished the activity and left the process,
/// and its stay-connected service, running: every later open in it closed again at once.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn run_then_code(start: impl FnOnce()) -> i32 {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(start)) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// True for an event the frame loop must not handle while there is no surface to draw on: a
/// redraw then would acquire a frame from a surface that is gone.
pub(crate) fn skip_event(state: &EngineState, event: &WindowEvent) -> bool {
    matches!(event, WindowEvent::RedrawRequested) && !gpu_ref!(state).renderer.has_surface()
}

/// Before the event loop waits: with no surface, stay hidden, whatever asked to show the window
/// meanwhile (`tray_window::show`, from a notice's click), so `tray_window::about_to_wait` runs
/// its hidden tick and never asks for a redraw that [`skip_event`] would drop over and over, a
/// busy loop on a phone's battery.
pub(crate) fn hold_hidden_while_away(state: &mut EngineState) {
    if !gpu!(state).renderer.has_surface() {
        state.tray.hidden = true;
    }
}

#[cfg(test)]
mod tests {
    use super::{ended, run_then_code};

    /// A phone whose activity has gone for good leaves its loop (BUG-463): asked while there is no
    /// surface, a yes ends the app; a frame on the screen never asks Java at all; a no, or an ask
    /// that failed, keeps the app running (a stopped app, the home button, is not an ended one).
    ///
    /// Seen red 2026-12-04 with `ended` answering false whatever Android said, the old behaviour (the
    /// loop never left on onDestroy): "the activity is finishing and the app has no surface: the
    /// loop must leave".
    #[test]
    fn the_loop_leaves_when_the_activity_goes_for_good() {
        assert!(ended(false, || Ok(true)), "the activity is finishing and the app has no surface: the loop must leave");
        assert!(!ended(false, || Ok(false)), "stopped (the home button), not ended: the app keeps running hidden");
        assert!(!ended(false, || Err("no Java VM".into())), "an ask that failed never ends the app");
        let mut asked = false;
        assert!(
            !ended(true, || {
                asked = true;
                Ok(true)
            }),
            "with a surface the activity has not gone"
        );
        assert!(!asked, "a frame on the screen must not call into Java");
    }

    /// Every way the phone's start ends gives the process an end (BUG-463): 0 when the loop ended,
    /// 1 when it panicked, instead of the panic reaching android-activity, which finished the
    /// activity and left the process (and its stay-connected service) running for a later open
    /// that could not start.
    #[test]
    fn the_phone_start_always_ends_with_a_code() {
        assert_eq!(run_then_code(|| {}), 0);
        assert_eq!(run_then_code(|| panic!("a test panic, caught on purpose (app_lifecycle tests)")), 1);
    }
}
