//! Clicks on the game's own notices, and the dev door to its notices (notifications rung 2, part 2,
//! 2026-10-31; docs/design/notifications.md, "The tray"). The tray icon that lived here is the base
//! service's since base service piece 1e (2026-12-15, src/base/tray.rs); the game makes none.
//!
//! - **A click on a notice** (`notifications::toast::take_clicks`) opens its conversation through the
//!   in-app list's own path (`gui/pages/chat/notices.rs` `open_entry`) and shows the window. [`pump`] takes
//!   them once per frame, and once per tick while hidden (engine/event_loop.rs). Until piece 1f moves
//!   the notices into the base service, the game serves clicks on its own notices.
//! - **The dev door** (`debug/notice_request.json`): what a rig cannot click, done through the same
//!   code (`poll_dev_request`).
//!
//! **Who serves clicks:** a person's launch (a double-click, `just play`). An instance a script
//! started (a rig, a boot check: `launch_focus::launch_in_background`) serves none unless it sets
//! [`CLICKS_ENV`], so it never registers the notice activator the operator's own notices' clicks
//! go to.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::engine::state::EngineState;
use crate::notifications::{self as n, tray::Look};

/// The environment variable a script sets to have its instance serve clicks on notices (the Windows
/// notice activator). A rig beside the operator's own game would register the same activator class,
/// and Windows could hand HIS clicks to the rig, so a script's instance serves none without it.
pub(crate) const CLICKS_ENV: &str = "HUMANITY_NOTICE_CLICKS";

/// Does an instance serve clicks on notices? A person's launch does; a script's only when it names
/// [`CLICKS_ENV`] (the critic's review of part 2, 2026-10-31). Pure.
pub(crate) fn serves_clicks(person: bool, clicks_asked: bool) -> bool {
    person || clicks_asked
}

/// Clicks on notices turned on, once for the run, for an instance that serves them.
fn start() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let person = !crate::engine::launch_focus::launch_in_background();
    let clicks_asked = std::env::var(CLICKS_ENV).is_ok_and(|v| v == "1");
    if serves_clicks(person, clicks_asked) {
        n::toast::enable_clicks(Box::new(crate::engine::event_loop::wake));
    } else {
        log::info!("notifications: a script's instance serves no clicks on notices ({CLICKS_ENV}=1 asks for it)");
    }
}

/// Once per frame (and per hidden tick): the clicks on notices, and the dev door.
pub(crate) fn pump(state: &mut EngineState) {
    start();
    for launch in n::toast::take_clicks() {
        open_click(state, &launch);
    }
    poll_dev_request(state);
}

/// The dev IPC's door to the game's notices (`debug/notice_request.json`, answered in
/// `debug/notice_done.json`), for a rig: a real notice cannot be clicked by a script, so this does
/// what each click does, through the same code, and reports what the window and the notices now are.
/// `action`: `state`; `close` (the window's close button: the game quits, saved); `click` with
/// `launch` (a click on a notice, the token as Windows hands it back); `notice` (a made-up notice for
/// `kind`, `sender`, `room`, `text`, through THE rule, or past it with `force`, to see its
/// surfaces); `setting` with any of `tray`, `background`, `desktop` (booleans), `show` and
/// `lock_after_minutes` (the rig's own sandbox settings, saved through the base service).
const DEV_REQUEST: &str = "debug/notice_request.json";
const DEV_DONE: &str = "debug/notice_done.json";

fn poll_dev_request(state: &mut EngineState) {
    let Some(text) = crate::engine::ipc::take_request_text(std::path::Path::new(DEV_REQUEST)) else { return };
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let mut extra = serde_json::json!({});
    match s("action").as_str() {
        "state" | "" => {}
        "close" => state.gui_state.shell.quit_requested = true,
        "click" => open_click(state, &s("launch")),
        "setting" => {
            // A rig's own sandbox settings: the tray (the base service's), running in the background,
            // desktop notices, what one shows.
            let l = &mut state.gui_state.prefs.settings.notifications;
            let b = |k: &str| v.get(k).and_then(|x| x.as_bool());
            if let Some(x) = b("tray") {
                l.tray = x;
            }
            if let Some(x) = b("background") {
                l.background = x;
            }
            if let Some(x) = b("desktop") {
                l.desktop = x;
            }
            if let Some(x) = v.get("show").and_then(|x| x.as_str()) {
                l.show = n::Show::from_id(x);
            }
            // The base service's lock-after time (rung 1 piece 1c), which it takes from this save.
            if let Some(m) = v.get("lock_after_minutes").and_then(|x| x.as_u64()) {
                state.gui_state.identity.lock_after_minutes = u32::try_from(m).unwrap_or(u32::MAX);
            }
            state.gui_state.save_settings();
        }
        "notice" => {
            let server = crate::gui::pages::chat::norm_server_url(&state.gui_state.servers.server_url);
            let room = s("room");
            let kind = if s("kind").is_empty() { "mention".to_string() } else { s("kind") };
            let c = n::Candidate {
                conversation: if kind == "dm" || kind == "contact_request" { format!("dm:{}", s("sender")) } else { room.clone() },
                room: (!room.is_empty()).then(|| room.clone()),
                room_name: room,
                sender: s("sender"),
                text: s("text"),
                kind,
                server,
                ..Default::default()
            };
            let now = n::now_secs();
            let out = if v.get("force").and_then(|f| f.as_bool()).unwrap_or(false) {
                let l = &state.gui_state.prefs.settings.notifications;
                n::Outcome { why: n::Why::Notify, toast: l.desktop && !state.window_focused, sound: l.sound, list: true }
            } else {
                crate::engine::notify_act::outcome(state, &c, now)
            };
            let before = state.gui_state.updates.notify.targets.last_token();
            crate::engine::notify_act::act_on(state, c, out, now);
            let token = state.gui_state.updates.notify.targets.last_token().filter(|t| Some(t) != before.as_ref());
            extra = serde_json::json!({ "why": out.why.code(), "toast": out.toast, "launch": token, "banner": state.gui_state.updates.notify.banner.is_some() });
        }
        other => extra = serde_json::json!({ "error": format!("unknown action {other:?}: state, close, click, notice, setting") }),
    }
    let look = Look::of(&state.gui_state.prefs.settings.notifications.mutes, state.gui_state.updates.notify.list.unseen(), n::now_secs());
    let mut done = serde_json::json!({
        "ok": true,
        "hidden": state.hidden.on,
        "visible": gpu!(state).window.is_visible(),
        "ms_since_last_frame": state.last_frame.elapsed().as_millis() as u64,
        "world_loaded": state.world_loaded,
        "page": format!("{:?}", state.gui_state.shell.active_page),
        "quit_requested": state.gui_state.shell.quit_requested,
        "background": state.gui_state.prefs.settings.notifications.background,
        "muted_until": look.muted,
        "unread": look.unread,
        "chat_channel": state.gui_state.chat.chat_active_channel,
        "voice": {
            "room": state.gui_state.calls.voice_active_room,
            "call": state.gui_state.calls.call_active.as_ref().map(|c| c.0.clone()),
            "wanted": crate::gui::pages::chat::voice_wanted(&state.gui_state),
            "session_running": crate::net::voice::voice_session_running(),
            "mic_test": state.gui_state.calls.mic_test_active,
        },
        "pending_notices": state.gui_state.shell.pending_notices.len(),
    });
    if let (Some(d), Some(e)) = (done.as_object_mut(), extra.as_object()) {
        for (k, val) in e {
            d.insert(k.clone(), val.clone());
        }
    }
    let _ = std::fs::create_dir_all("debug");
    let tmp = format!("{DEV_DONE}.tmp");
    if std::fs::write(&tmp, done.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, DEV_DONE);
    }
}

/// A click on one of our notices: open its conversation, or only the window.
fn open_click(state: &mut EngineState, launch: &str) {
    match state.gui_state.updates.notify.targets.resolve(launch) {
        n::clicks::Click::Open(entry) => {
            log::info!("notifications: a click opens a {} notice's conversation", entry.kind);
            crate::engine::event_loop::show(state, true);
            crate::gui::pages::chat::notices::open_entry(&mut state.gui_state, &entry);
        }
        n::clicks::Click::Window => crate::engine::event_loop::show(state, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A person's launch serves clicks on notices; a script's only when it names HUMANITY_NOTICE_CLICKS,
    /// so a rig beside the operator's own game never registers the activator his notices' clicks would
    /// go to. Seen red 2026-10-31 with the rule as part 2 merged it (every instance with a tray served
    /// clicks): "a rig's tray alone serves no clicks", the words this test said while the game had a
    /// tray.
    #[test]
    fn a_scripts_instance_serves_no_clicks_unless_asked() {
        assert!(serves_clicks(true, false), "a person's launch");
        assert!(!serves_clicks(false, false), "a script's instance serves no clicks");
        assert!(serves_clicks(false, true), "a rig that names it");
    }
}
