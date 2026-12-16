//! The Calendar's reminders on the desktop (organisations rung 3f, 2026-12-14, docs/design/
//! organisations.md section 8c.4): once a minute, every reminder due is rung through THE notification
//! rule as a notice of kind `event_reminder` (scope `device`, data/notifications/notifications.json).
//!
//! WHAT RINGS. My own events that have a reminder (picked in the Calendar's form, kept with the
//! event), and each organisation's events whose occurrence I answered Going or Maybe to (rung 3e), at
//! the reminder picked on its card on this device, else `data/calendar/event_form.json`'s
//! `org_remind_default`. Whether a calendar is ticked to show on the Calendar does not matter: the
//! ticks are what the month shows, a reminder is what I asked for. An event called off never rings.
//! When one is due, and each occurrence ringing once (also after a restart), is
//! `humanity_protocol::calendar_remind`, the website's twin's rule too.
//!
//! WHAT STOPS ONE. THE rule (`notifications::decide`) with scope `device`: only Mute everything and
//! quiet hours. A reminder held back is not remembered as rung, so it is looked at again each minute
//! and rings when the hold ends, while it is still due (until its event starts). Only a reminder the
//! rule let through is remembered (`gui/calendar_mine.rs`, sealed with my own events). Its one sound
//! is the kind's, set in Settings > Notifications > Sounds like every kind's.
//!
//! WHEN. [`pump`] runs inside `engine::notify_act::pump`, which runs every frame AND on the tray's hidden
//! tick (engine/tray_window.rs, through frame_net), so a window closed into the tray still reminds.
//! It looks once a minute ([`EVERY`]); the time a reminder falls due is checked to the millisecond,
//! so it rings within the minute. The first look reads my events' file if the Calendar has not, and
//! waits a minute for the server's switches unless they have arrived (quiet hours: a reminder never
//! waits for them, so a server out of reach cannot silence it).
//!
//! NOTHING GOES TO A SERVER. Worked out from what this device holds and rung through its own notices:
//! no frame to any server carries a reminder or its time (a test holds it to that), and there is no
//! web push (docs/design/tasks.md section 8).

use humanity_core::i18n::{t, tf};
use humanity_protocol::calendar::Occurrence;
use humanity_protocol::calendar_remind::{self as cr, Rang, MINE};
use humanity_protocol::org_answers::{Book, Say};

use crate::engine::state::EngineState;
use crate::gui::{calendar_mine, calendar_orgs, GuiState};
use crate::notifications::{self as n, Candidate};

/// How often the reminders are looked at.
pub(crate) const EVERY: std::time::Duration = std::time::Duration::from_secs(60);
/// The notice kind a reminder rings as (data/notifications/notifications.json).
pub(crate) const KIND: &str = "event_reminder";

/// One reminder due now that has not rung on this device.
#[derive(Debug, Clone)]
pub(crate) struct Due {
    /// What rings for it: kind `event_reminder`, no server.
    pub candidate: Candidate,
    /// The occurrence, remembered once it rings.
    pub rang: Rang,
}

/// A reminder's candidate: from `cal_name` (the calendar, as the notice's title names it), saying
/// the event's title and when, on this device's clock.
fn candidate(cal_name: &str, title: &str, o: &Occurrence, rang: &Rang, offset: &dyn Fn(i64) -> i64) -> Candidate {
    let date = crate::gui::pages::calendar::date_short(o.first_day);
    let text = match o.start {
        Some(start) => tf("calendar.reminder_body_at", &[("title", &title), ("date", &date), ("time", &cr::clock(start, offset))]),
        None => tf("calendar.reminder_body_day", &[("title", &title), ("date", &date)]),
    };
    Candidate { kind: KIND.into(), conversation: calendar_orgs::reminder_conversation(&rang.cal, o.first_day, &rang.event, rang.n), sender: cal_name.to_string(), text, ..Default::default() }
}

/// The reminders due at `now_ms` (for a reader in zone `offset`) that have not rung on this device:
/// my own events' first, then each organisation's events whose occurrence I answered Going or Maybe
/// to, at the reminder picked on its card, else `org_default`. None while my events are not read
/// (locked).
pub(crate) fn due_now(gs: &mut GuiState, now_ms: i64, offset: &dyn Fn(i64) -> i64, org_default: Option<u32>) -> Vec<Due> {
    if !calendar_mine::ready(gs) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mine_name = t("calendar.reminder_mine");
    for e in gs.tools.calendar.events() {
        let Some(minutes) = e.remind else { continue };
        for o in cr::due(&e.fields(), minutes, now_ms, offset) {
            let rang = Rang::of(MINE, &e.id, &o, offset);
            if !gs.tools.calendar.has_rung(&rang) {
                out.push(Due { candidate: candidate(mine_name, &e.title, &o, &rang, offset), rang });
            }
        }
    }
    let me = hex::decode(gs.profile.profile_public_key.trim()).unwrap_or_default();
    // The organisations I belong to, their folds made ready (refolded only where the store changed,
    // or every time with reuse off: the Organisations page's own reuse).
    let cals = calendar_orgs::calendars(gs);
    let empty = Book::default();
    for c in cals.iter().filter(|c| !c.is_mine()) {
        let Some(st) = gs.chat.orgs_page.folded(&c.id) else { continue };
        let Some(did) = st.member(&me).map(|m| m.did.as_str()) else { continue };
        let book = gs.chat.orgs_page.answers(&c.id).unwrap_or(&empty);
        for (id, record) in &st.events {
            let Some(minutes) = gs.tools.calendar.org_remind(&c.id, id).unwrap_or(org_default) else { continue };
            let f = record.event.fields();
            for o in cr::due(&f, minutes, now_ms, offset) {
                if !matches!(book.of(did, id, u64::from(o.n)), Some((Say::Yes | Say::Maybe, _))) {
                    continue;
                }
                let rang = Rang::of(&c.id, id, &o, offset);
                if !gs.tools.calendar.has_rung(&rang) {
                    out.push(Due { candidate: candidate(&c.name, f.title, &o, &rang, offset), rang });
                }
            }
        }
    }
    out
}

/// One look at the reminders, on the GUI state alone (so a test drives it): each due and not rung is
/// handed to THE rule at `now_ms`, the device's local `minute` of the day and the window `focused`
/// or not (`engine::notify::outcome_at`). One the rule lets through is remembered as rung and
/// returned, with the rule's answer, to be rung; one it holds back is left to be looked at again.
/// What rang over a day ago is forgotten.
pub(crate) fn step(gs: &mut GuiState, now_ms: i64, minute: u16, focused: bool, offset: &dyn Fn(i64) -> i64, org_default: Option<u32>) -> Vec<(Candidate, n::Outcome)> {
    let now_secs = now_ms.div_euclid(1000);
    let mut out = Vec::new();
    for d in due_now(gs, now_ms, offset, org_default) {
        let outcome = crate::engine::notify::outcome_at(gs, &d.candidate, now_secs, minute, focused);
        if outcome.why == n::Why::Notify {
            gs.tools.calendar.note_rang(d.rang);
            out.push((d.candidate, outcome));
        } else {
            log::debug!("calendar: a reminder held back ({}), looked at again in a minute", outcome.why.code());
        }
    }
    gs.tools.calendar.forget_old_rang(now_ms);
    out
}

/// Per frame and per hidden tick: once a minute, my events read if they were not, the reminders due
/// rung ([`step`], then `engine::notify_act::act_on`: the list, the sound, the operating system's
/// notice), and what rang saved with my events.
pub(crate) fn pump(state: &mut EngineState) {
    let now = std::time::Instant::now();
    match state.gui_state.updates.notify.reminders_next {
        // The first look of the run waits a minute for the server's switches (quiet hours) unless
        // they are here already: a reminder never waits for them (scope device), so this keeps one
        // from ringing in quiet hours in the second before they arrive.
        None if !state.gui_state.chat.notif_prefs_loaded => {
            state.gui_state.updates.notify.reminders_next = Some(now + EVERY);
            return;
        }
        Some(at) if now < at => return,
        _ => {}
    }
    state.gui_state.updates.notify.reminders_next = Some(now + EVERY);
    let gs = &mut state.gui_state;
    calendar_mine::sync(gs);
    if !calendar_mine::ready(gs) {
        return;
    }
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let now_secs = now_ms.div_euclid(1000);
    let rung = step(gs, now_ms, n::quiet::local_minute(now_secs), state.window_focused, &crate::gui::pages::calendar::zone_offset, crate::gui::pages::calendar::org_remind_default());
    for (c, outcome) in rung {
        crate::engine::notify_act::act_on(state, c, outcome, now_secs);
    }
    calendar_mine::save_if_changed(&mut state.gui_state);
}

#[cfg(test)]
#[path = "reminders_tests.rs"]
mod tests;
