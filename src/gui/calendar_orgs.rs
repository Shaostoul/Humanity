//! Organisations' events in the one Calendar (organisations rung 3d, 2026-12-10,
//! docs/design/organisations.md section 8c.10): which calendars the Calendar shows, the events of
//! each, an organiser's change signed as an `event` entry, and an organisation's next events for its
//! own page. The operator's rule behind it: "I want to avoid as many duplicate pages as possible",
//! so an organisation's events come to the Calendar, not to a calendar of their own.
//!
//! THE CALENDARS. Mine first, then one per organisation this device holds whose fold has me as a
//! member, named by the organisation, A to Z. Each is ticked to show or not (kept, sealed, with my
//! own events: gui/calendar_mine.rs). An organisation's events are its fold's `events`
//! (`humanity_protocol::org`, rung 3c), read from the Organisations page's folds
//! (gui/pages/orgs.rs `state_of`, refolded when its store changes or every frame with reuse off).
//!
//! WHO CHANGES ONE. A member whose role holds `calendar.edit` adds, edits and calls off an
//! organisation's event; each is signed as an `event` entry through the Organisations page's
//! `sign`, which keeps it and queues it for my own other devices and every other member
//! (gui/org_mail.rs `deliveries`, sent by engine/org_mail.rs). Everyone else reads it. The fold
//! decides in the end: an entry from someone without the permission is refused on every member's
//! device, so the page's choice is only what it offers.
//!
//! ANSWERS (rung 3e, 2026-12-13, docs/design/organisations.md section 8c.2): every member answers
//! each occurrence of an organisation's event Going, Maybe or Can't go on its card ([`answer`],
//! through `OrgsPage::answer`, which keeps it and queues it to every other member and my own
//! mailbox); the card counts the members' answers and names them as the directory lets me see them
//! ([`card_answers`]; `humanity_protocol::org_answers` holds the rules).
//!
//! Web twin: web/shared/calendar-orgs.js and web/pages/calendar-app.js.

use humanity_core::i18n::{t, t_dyn, tf};
use humanity_protocol::calendar::{self as rules, Fields, Occurrence};
use humanity_protocol::org::{self, perm, Act, OrgEvent, OrgState};
use humanity_protocol::org_answers::{self, Book, Say, Tally};

use crate::gui::calendar_mine::{self, MINE};
use crate::gui::calendar_month::Source;
use crate::gui::GuiState;

/// One calendar the Calendar shows: mine or an organisation's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cal {
    /// [`MINE`], or the organisation's id.
    pub id: String,
    /// The words its tick and its events' cards say.
    pub name: String,
    /// I may add to it and change its events: always for mine; `calendar.edit` for an organisation's.
    pub edit: bool,
    /// Ticked to show.
    pub shown: bool,
}

impl Cal {
    pub fn is_mine(&self) -> bool {
        self.id == MINE
    }
}

/// My public key's bytes.
fn my_key(state: &GuiState) -> Vec<u8> {
    hex::decode(state.profile.profile_public_key.trim()).unwrap_or_default()
}

/// The calendars the Calendar offers: mine, then each organisation I belong to, A to Z. Opens the
/// organisations' store for the unlocked identity (as the Organisations page does) and refolds what
/// changed, so the folds are ready for [`sources`] this frame.
pub fn calendars(state: &mut GuiState) -> Vec<Cal> {
    let mut out = vec![Cal { id: MINE.into(), name: t("calendar.mine").to_string(), edit: true, shown: state.tools.calendar.shows(MINE) }];
    let me_hex = state.profile.profile_public_key.trim().to_string();
    let keys = state.identity.identity_keys.clone();
    if !state.chat.orgs_page.ensure_store_with(&me_hex, keys.as_ref()) {
        return out;
    }
    let me = my_key(state);
    let mut orgs = Vec::new();
    for id in state.chat.orgs_page.org_ids() {
        let Some(st) = state.chat.orgs_page.state_of(&id) else { continue };
        if st.member(&me).is_none() {
            continue;
        }
        orgs.push(Cal { name: st.name.clone(), edit: st.can(&me, perm::CALENDAR), shown: state.tools.calendar.shows(&id), id });
    }
    orgs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    out.extend(orgs);
    out
}

/// Every event of the calendars ticked to show, borrowed: mine from `state.calendar`, an
/// organisation's from its fold as [`calendars`] left it this frame.
pub fn sources<'a>(state: &'a GuiState, cals: &'a [Cal]) -> impl Iterator<Item = Source<'a>> + 'a {
    cals.iter().enumerate().filter(|(_, c)| c.shown).flat_map(move |(i, c)| -> Box<dyn Iterator<Item = Source<'a>> + 'a> {
        if c.is_mine() {
            Box::new(state.tools.calendar.events().map(move |e| Source { cal: i, fields: e.fields() }))
        } else {
            let events = state.chat.orgs_page.folded(&c.id).map(|st| &st.events);
            Box::new(events.into_iter().flat_map(|m| m.values()).map(move |r| Source { cal: i, fields: r.event.fields() }))
        }
    })
}

/// The organisation event `id` of `org_id` as its fold holds it now.
pub fn org_event(state: &mut GuiState, org_id: &str, id: &str) -> Option<OrgEvent> {
    state.chat.orgs_page.state_of(org_id).and_then(|st| st.events.get(id)).map(|r| r.event.clone())
}

/// The words for a field an organisation's event cannot have as it is (`org::event_problem`).
fn field_words(field: &str) -> String {
    t_dyn(match field {
        "title" => "calendar.bad_title",
        "when" => "calendar.org_bad_when",
        "repeat" => "calendar.bad_repeat_until",
        _ => "calendar.bad_event",
    })
    .to_string()
}

/// Sign `event` into the organisation `org_id`: a new event, a change, or calling one off. Checked
/// as the fold will check it first, then signed through the Organisations page, which keeps it and
/// queues it for my other devices and every other member. Err holds the words saying why not.
pub fn sign_event(state: &mut GuiState, org_id: &str, event: OrgEvent) -> Result<(), String> {
    if let Some(field) = org::event_problem(&event) {
        return Err(field_words(field));
    }
    let Some(keys) = state.identity.identity_keys.clone() else { return Err(t("calendar.locked").to_string()) };
    match state.chat.orgs_page.sign(&keys, org_id, Act::Event { event }) {
        Ok((_, None)) => Ok(()),
        Ok((_, Some(r))) => Err(tf("orgs.not_applied", &[("why", &t_dyn(&format!("orgs.refused.{}", r.word())))])),
        Err(e) => Err(tf("orgs.sign_failed", &[("why", &e)])),
    }
}

/// What an organisation's event card shows of the answers to one occurrence (rung 3e): mine, and
/// every member's counted and named as the directory lets me see them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardAnswers {
    pub mine: Option<Say>,
    pub tally: Tally,
}

/// The answers to occurrence `n` of `event` of `org_id` for its card, from the fold
/// [`calendars`] left this frame; None when I am no member or the event is called off.
pub fn card_answers(state: &GuiState, org_id: &str, event: &str, n: u64) -> Option<CardAnswers> {
    let me = my_key(state);
    let st = state.chat.orgs_page.folded(org_id)?;
    let did = st.member(&me)?.did.clone();
    if st.events.get(event).is_none_or(|r| r.event.cancelled) {
        return None;
    }
    let empty = Book::default();
    let book = state.chat.orgs_page.answers(org_id).unwrap_or(&empty);
    Some(CardAnswers { mine: book.of(&did, event, n).map(|(say, _)| say), tally: org_answers::tally(st, book, event, n, &me) })
}

/// The words of an answer: Going, Maybe, Can't go.
pub fn say_word(say: Say) -> &'static str {
    t(match say {
        Say::Yes => "calendar.answer_yes",
        Say::Maybe => "calendar.answer_maybe",
        Say::No => "calendar.answer_no",
    })
}

/// Each answering member's line, "Bo: Going", in the directory's order ("a member" for one who
/// keeps their name to organisers).
pub fn who_lines(tally: &Tally) -> Vec<String> {
    tally.who.iter().map(|(say, shown)| tf("calendar.answer_line", &[("name", &crate::gui::pages::orgs::shown_word(shown)), ("answer", &say_word(*say))])).collect()
}

/// Answer occurrence `n` of the organisation's event: kept, and sent to every other member and my
/// own other devices. Err holds the words saying why not.
pub fn answer(state: &mut GuiState, org_id: &str, event: &str, n: u64, say: Say) -> Result<(), String> {
    let Some(keys) = state.identity.identity_keys.clone() else { return Err(t("calendar.locked").to_string()) };
    state.chat.orgs_page.answer(&keys, org_id, event, n, say).map(|_| ()).map_err(|e| tf("calendar.answer_failed", &[("why", &e)]))
}

/// Call the organisation's event off, or put it back on (`cancelled`), every other field as it is.
pub fn set_cancelled(state: &mut GuiState, org_id: &str, id: &str, cancelled: bool) -> Result<(), String> {
    let Some(mut event) = org_event(state, org_id, id) else { return Err(t("calendar.bad_event").to_string()) };
    event.cancelled = cancelled;
    sign_event(state, org_id, event)
}

/// An organisation's next events, for its own page (Coming up): each event's next occurrence that
/// has not ended by `now_ms`, soonest first, at most `n`; a cancelled one included (shown struck
/// through, so members see it was called off). Looks a month ahead, then a year past that.
pub fn coming_up<'a>(st: &'a OrgState, now_ms: i64, n: usize, offset: &dyn Fn(i64) -> i64) -> Vec<(Occurrence, Fields<'a>)> {
    let today = rules::local_day(now_ms, offset);
    let mut out: Vec<(Occurrence, Fields<'a>)> = Vec::new();
    for r in st.events.values() {
        let f = r.event.fields();
        // A timed one has ended once its end is past (one with no length, once its start is); an
        // all-day one at the end of its last day.
        let not_ended = |o: &Occurrence| match (o.start, o.end) {
            (Some(start), Some(end)) => end.max(start + 1) > now_ms,
            _ => o.last_day >= today,
        };
        let next = [(today, today + 31), (today + 32, today + 400)]
            .into_iter()
            .find_map(|(from, to)| rules::occurrences(&f, from, to, offset).into_iter().find(not_ended));
        if let Some(o) = next {
            out.push((o, f));
        }
    }
    out.sort_by_key(|(o, _)| (o.first_day, o.start.is_some(), o.start.unwrap_or(0)));
    out.truncate(n);
    out
}

/// The conversation a Calendar reminder's notice names (organisations rung 3f, engine/reminders.rs):
/// `cal:<calendar>/<YYYY-MM-DD>/<event>/<n>`, so a click on it (gui/pages/chat/notices.rs `open_entry`)
/// opens the Calendar on that day, and every occurrence is a conversation of its own for the burst
/// guard. The website's chat-reminders.js names them the same way.
pub(crate) fn reminder_conversation(cal: &str, day: i64, event: &str, n: u64) -> String {
    format!("cal:{cal}/{}/{event}/{n}", rules::date_string(day))
}

/// The calendar and the day a reminder's conversation names, or None for another conversation.
pub(crate) fn reminder_day(conversation: &str) -> Option<(&str, i64)> {
    let mut parts = conversation.strip_prefix("cal:")?.split('/');
    let cal = parts.next().filter(|c| humanity_protocol::calendar_remind::is_cal_id(c))?;
    let day = rules::parse_date(parts.next()?)?;
    Some((cal, day))
}

/// Open the Calendar on day `day` (a day number) with the calendar `org_id` (an organisation's, or
/// [`MINE`]) ticked to show: the Coming up card's "Open in the Calendar", and a click on a
/// reminder's notice (gui/pages/chat/notices.rs, [`reminder_day`]).
pub fn open_day(state: &mut GuiState, org_id: &str, day: i64) {
    calendar_mine::sync(state);
    if calendar_mine::ready(state) {
        state.tools.calendar.set_shown(org_id, true);
    }
    let (y, m, d) = rules::civil_from_days(day);
    state.tools.cal_year = y as i32;
    state.tools.cal_month = m;
    state.tools.cal_selected_day = d;
    state.go(crate::gui::GuiPage::Calendar, crate::gui::How::From);
}

// The tests, and the people and organisations the Calendar page's tests use too.
#[cfg(test)]
#[path = "calendar_orgs_tests.rs"]
pub(crate) mod tests;
