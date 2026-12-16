//! What the game does with a notice THE rule let through (docs/design/notifications.md), split from
//! engine/notify.rs (base service rung 1 piece 1d, 2026-12-15): the candidates and the rule's inputs
//! there work on the page state alone, so the base service asks the same rule; what only the game has
//! is here: whether its window has focus, the in-world banner, the app's own mixer for the sound, the
//! taskbar's flash, the ringing call's repeats, the game events the simulation raises, and Settings'
//! test notice. The base service's own way is src/base/notices.rs.

use crate::engine::notify::{game, note_notice, outcome_at, ring_step, RingStep, RING_EVERY, RING_FOR};
use crate::engine::state::EngineState;
use crate::notifications::{self as n, Candidate};

/// Hand `c` to the rule, and do what it says ([`act_on`]).
pub(crate) fn deliver(state: &mut EngineState, c: Candidate) {
    let now = n::now_secs();
    let out = outcome(state, &c, now);
    act_on(state, c, out, now);
}

/// What THE rule says for `c` at `now`, with what only the engine knows (the window's focus, what
/// is on screen, the burst guard's time).
pub(crate) fn outcome(state: &EngineState, c: &Candidate, now: i64) -> n::Outcome {
    outcome_at(&state.gui_state, c, now, n::quiet::local_minute(now), state.window_focused)
}

/// Do what the rule said for `c`: the list, the burst guard, the sound, the operating system's
/// notice (with the token a click on it hands back), and the cues that need no sound: the
/// in-world banner and the taskbar's flash (rung 2, part 2, `notifications::clicks::cues`). The
/// words of the notice and of the banner are `decide::words`, as the person's "What a notice
/// shows" allows.
pub(crate) fn act_on(state: &mut EngineState, c: Candidate, out: n::Outcome, now: i64) {
    if out.why != n::Why::Notify {
        return;
    }
    let file = n::data::get();
    let local = &state.gui_state.prefs.settings.notifications;
    let show = local.show;
    // This kind's own sound (rung 3); the rule already said whether a sound plays at all.
    let sound_id = local.sound_of(file, &c.kind).map(str::to_string);
    // Broadcasting (Studio's Go Live): the frame goes to viewers, so no banner (clicks::cues).
    let broadcasting = state.live_publisher.is_some() || state.gui_state.world_dev.studio.is_live;
    let window = n::clicks::Window { focused: state.window_focused, hidden: state.tray.hidden, in_world: hud_showing(state), broadcasting };
    let cues = n::clicks::cues(window);
    let is_call = c.kind == "call";
    let (title, body) = n::decide::words(file, &c, show);
    let rt = &mut state.gui_state.updates.notify;
    if out.list {
        rt.list.add(&c, show, now);
    }
    // A kind without the burst guard (a ring) keeps no time for it, so a DM right after is its own.
    if file.kind(&c.kind).is_none_or(|k| k.burst) {
        note_notice(rt, &c, now);
    }
    // No banner for a call: the ringing screen is already over the world (rung 3).
    if cues.banner && !is_call {
        // The banner's second line only when the notice shows the message: its "open HumanityOS
        // to read it" would be odd on HumanityOS's own screen.
        let line = if show == n::Show::NameAndText { body.clone() } else { String::new() };
        rt.banner = Some(n::clicks::Banner { title: title.clone(), body: line, at: std::time::Instant::now() });
    }
    let launch = if out.toast { rt.targets.token(n::list::Entry::of(&c, None, now)) } else { String::new() };
    // A phone's tap opens the conversation by name, even after Android ended this run (clicks::Place).
    let place = Some(n::clicks::Place { server: c.server.clone(), conversation: c.conversation.clone(), room: c.room.clone() });
    let sound = if out.sound { sound_id } else { None };
    if let Some(id) = sound.as_deref() {
        play(state, id);
    }
    let tag = n::toast::tag_for(&n::decide::burst_key(&c));
    if is_call {
        // The ring repeats while it rings, and its notice is withdrawn when it ends (pump_ringing).
        let caller = c.conversation.strip_prefix("dm:").unwrap_or_default().to_string();
        let at = std::time::Instant::now();
        state.gui_state.updates.notify.ringing = Some(n::Ringing {
            key: caller,
            tag: tag.clone(),
            group: c.kind.clone(),
            sound,
            next_ring: at + RING_EVERY,
            until: at + RING_FOR,
        });
    }
    if out.toast {
        let expire_ms = if is_call { RING_FOR.as_millis() as u32 } else { n::toast::EXPIRE_MS };
        let lock_screen_line = state.gui_state.prefs.settings.notifications.lock_screen_line;
        n::toast::show(n::toast::Toast { title, body, tag, group: c.kind.clone(), launch, expire_ms, lock_screen_line, place });
    }
    // The taskbar button's flash, until the window is in front: a person's launch only (a rig's
    // window never flashes in the operator's taskbar), never while hidden (cues).
    if cues.flash && crate::engine::tray::allowed() {
        gpu!(state).window.request_user_attention(Some(winit::window::UserAttentionType::Informational));
    }
}

/// Is the person playing, with the HUD showing (where the banner is drawn, `pages/hud.rs`)?
fn hud_showing(state: &EngineState) -> bool {
    let g = &state.gui_state;
    state.world_loaded && g.shell.active_page == crate::gui::GuiPage::None && g.world.show_hud && !g.build.showroom_active && !g.build.construction_active
}

/// Queue the sound `id` from the data file (its catalog entry, or the file's path for it), as a
/// notice's: on the notifications volume whatever file it is (engine/sfx.rs, BUG-265).
fn play(state: &mut EngineState, id: &str) {
    if let Some(s) = n::data::get().sound(id) {
        state.pending_notice_sfx.push((s.id.as_str(), s.path.as_str()));
    }
}

/// Per frame: what Settings > Notifications asked for. A test notice goes straight to the
/// operating system with made-up words (whatever the rule would say, so a person can see one),
/// with a direct message's sound if sound is on; Play plays the chosen sound once. And (rung 3)
/// a ringing call's sound and its withdrawal, and the game events the simulation raised; and the
/// Calendar's reminders due (organisations rung 3f, engine/reminders.rs).
pub(crate) fn pump(state: &mut EngineState) {
    // The panel shuts on a page without the header (rung 2 part 1's leftover).
    crate::gui::notice_panel::keep_to_header(&mut state.gui_state);
    if std::mem::take(&mut state.gui_state.updates.notify.test_requested) {
        let t = humanity_core::i18n::t;
        // A click on it shows the window (it leads to no conversation).
        let launch = state.gui_state.updates.notify.targets.window_token();
        n::toast::show(n::toast::Toast {
            title: t("notifications.test_title").to_string(),
            body: t("notifications.test_body").to_string(),
            tag: n::toast::tag_for("test"),
            group: "test".into(),
            launch,
            expire_ms: n::toast::EXPIRE_MS,
            // The test notice follows the choice, so a person sees what a locked phone will show.
            lock_screen_line: state.gui_state.prefs.settings.notifications.lock_screen_line,
            place: None,
        });
        let s = &state.gui_state.prefs.settings.notifications;
        if s.sound {
            if let Some(id) = s.sound_of(n::data::get(), "dm").map(str::to_string) {
                play(state, &id);
            }
        }
    }
    if let Some(id) = state.gui_state.updates.notify.preview_sound.take() {
        play(state, &id);
    }
    pump_ringing(state);
    pump_game_events(state);
    // The Calendar's reminders (organisations rung 3f): looked at once a minute, also on the
    // tray's hidden tick, which runs this pump too.
    crate::engine::reminders::pump(state);
}

/// A ringing call (rung 3): its sound again every [`RING_EVERY`] while the same caller still
/// rings, and once the ring has ended however it ended (answered, declined, the caller's hang-up
/// or give-up, a block, the window closing into the tray) or [`RING_FOR`] passed, the sound stops
/// and the operating system's notice is withdrawn (a call has no banner). One comparison a frame.
pub(crate) fn pump_ringing(state: &mut EngineState) {
    let now = std::time::Instant::now();
    match ring_step(&mut state.gui_state, now) {
        RingStep::Ended(r) => {
            n::toast::withdraw(&r.tag, &r.group);
            log::info!("notifications: the ring ended, its notice withdrawn");
        }
        RingStep::Again(Some(id)) => play(state, &id),
        RingStep::Again(None) | RingStep::Wait => {}
    }
}

/// The game events the simulation raised since the last frame (`systems::push_game_event`), into
/// the folder, and the folded notices now due through THE rule (rung 3). One lock of the list a
/// frame, as the sound list already has; the folder is looked at only when it holds something.
fn pump_game_events(state: &mut EngineState) {
    let now = now_f64();
    let raised: Vec<(String, String)> = state
        .data_store
        .get::<std::sync::Mutex<Vec<(String, String)>>>(humanity_systems::GAME_EVENTS_KEY)
        .and_then(|m| m.lock().ok().map(|mut v| std::mem::take(&mut *v)))
        .unwrap_or_default();
    let rt = &mut state.gui_state.updates.notify;
    for (event, place) in &raised {
        rt.game.offer(event, place, now);
    }
    if rt.game.is_idle() {
        return;
    }
    let file = n::data::get();
    let due = rt.game.due(now, |e| file.game_event(e).map_or(600.0, |g| g.every_secs as f64));
    for f in due {
        deliver(state, game(&f));
    }
}

/// Seconds since the epoch, with the fraction (the game folder's gather is two seconds).
fn now_f64() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}
