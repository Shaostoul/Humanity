//! Reminders for the Calendar's events (organisations rung 3f, 2026-12-14, docs/design/
//! organisations.md section 8c.4): when an occurrence's reminder is due, and what a device remembers
//! of its reminders. web/shared/calendar-remind.js is its twin, held to the same answers and the same
//! bytes by scripts/tests/fixtures/calendar-remind-v1.json.
//!
//! WORKED OUT ON THE DEVICE ONLY. A reminder is worked out from what the device holds (my own events
//! and the organisations' folds) and rung through the device's own notices: never a web push, never a
//! time sent to a server (docs/design/tasks.md section 8: a push goes through Google, Mozilla or
//! Apple, and would need a server to know when, and so roughly what, I planned). This module holds
//! rules only: no file, no socket, no clock (the caller passes the time and the reader's zone).
//!
//! WHEN ONE IS DUE ([`due`], [`is_due`]). An occurrence's reminder falls due `remind` minutes before
//! the occurrence starts (a timed event at its start, an all-day one at the first local midnight of
//! its first day, [`start_of`]) and stays due until it starts, or for [`GRACE_MS`] after it fell due
//! when that is later (a reminder "at the start" has no time before the start, and a device checks
//! once a minute). So a computer that was asleep or closed at the time rings when it comes back, if
//! the event has not begun; one that comes back after the start does not ring for it. An event
//! called off never rings.
//!
//! EACH OCCURRENCE RINGS ONCE ([`Rang`]). The device remembers each occurrence that rang by its
//! calendar, its event, its number and its start, so it rings once, also across a restart; an
//! occurrence moved to another start is not the one that rang, and rings again at its new time. A
//! reminder the notification rule held back (quiet hours, Mute everything, the server's switches not
//! arrived yet) is not remembered, so it rings once the hold ends, while it is still due. What rang is
//! forgotten a day after the occurrence's start ([`prune`]), when it can no longer be due.
//!
//! AN ORGANISATION'S EVENT ([`Choice`]). The organisation's signed `event` entry carries no reminder
//! (it is the same for every member), so the time I choose on its card is kept on my device, per
//! organisation and event: a number of minutes, or none. An event with no choice kept takes the
//! default from `data/calendar/event_form.json` (`org_remind_default`, 60). It rings only for an
//! occurrence I answered Going or Maybe to (the app checks the answer: humanity_protocol::org_answers).
//!
//! WHERE THEY ARE KEPT. Both lists ride in the sealed text of my own events on each device (the
//! desktop's `calendar/<hash>.mine`, the website's record in the Tasks store), beside the calendars
//! ticked off: `"org_remind": [{"cal", "event", "remind"}]` and `"rang": [{"cal", "event", "n",
//! "start"}]`, each left out while empty, so a body with neither is the bytes it was before. They stay
//! on the device that keeps them (a note between my devices carries records, never these). Not a
//! cache under CLAUDE.md's no-caches rule: nothing here is worked out to save work; it is what this
//! device did (which reminders rang) and what the person chose, and forgetting it would change what
//! rings, not how fast.
//!
//! READ STRICTLY, THE SAME IN BOTH APPS ([`read_rang`], [`read_choices`]; the class of BUG-516 and
//! BUG-517). Each list is read only as an array of at most [`RANG_MAX`] or [`CHOICES_MAX`] objects,
//! each holding exactly its keys: `cal` my own calendar (`"mine"`, in `rang` only) or an
//! organisation's id (64 lowercase hex); `event` 32 lowercase hex; `n` and `start` whole numbers from
//! 0 to 2^53 - 1 however written (`strict_json::whole_number`: the sealed text was parsed whole before
//! this reader, by `JSON.parse` on the website); `remind` null (no reminder) or a whole number up to
//! [`REMIND_MAX`]. One item read otherwise refuses its whole list (read as empty); the events and the
//! ticks are taken as before. The default for an organisation's event is read the same way
//! ([`read_default`]).

use serde::Serialize;
use serde_json::{json, Value};

use crate::calendar::{local_day, occurrences, utc_of_local, Fields, Occurrence, DAY_MS, REMIND_MAX};
use crate::strict_json::whole_number;

/// A minute, in milliseconds.
pub const MINUTE_MS: i64 = 60_000;
/// How long a reminder stays due after it fell due, at least (see the module's WHEN ONE IS DUE).
pub const GRACE_MS: i64 = 5 * MINUTE_MS;
/// The most remembered reminders a body holds: a longer list is refused whole. A day's reminders
/// are remembered (the rest are forgotten, [`prune`]); 2,000 is far past any real day.
pub const RANG_MAX: usize = 2_000;
/// The most organisation events' reminder choices a body holds (the oldest set goes first).
pub const CHOICES_MAX: usize = 2_000;
/// My own calendar's id among the calendars (an organisation's is its id).
pub const MINE: &str = "mine";

/// An organisation's id: 64 lowercase hex.
pub fn is_org_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A calendar's id: [`MINE`] or an organisation's.
pub fn is_cal_id(id: &str) -> bool {
    id == MINE || is_org_id(id)
}

/// When occurrence `o` starts, Unix ms: a timed one's start; an all-day one's first local midnight
/// for a reader in zone `offset` (calendar::local_day's words).
pub fn start_of(o: &Occurrence, offset: &dyn Fn(i64) -> i64) -> i64 {
    o.start.unwrap_or_else(|| utc_of_local(o.first_day * DAY_MS, offset))
}

/// Is the reminder `remind` minutes before an occurrence starting at `start` due at `now_ms`?
pub fn is_due(start: i64, remind: u32, now_ms: i64) -> bool {
    let at = start - i64::from(remind) * MINUTE_MS;
    at <= now_ms && now_ms < start.max(at + GRACE_MS)
}

/// The occurrences of `f` whose reminder `remind` minutes before is due at `now_ms` for a reader in
/// zone `offset`, in order: none for an event called off or a reminder further ahead than
/// [`REMIND_MAX`]. Only the days an occurrence due now can start on are expanded (from `GRACE_MS`
/// before now to `remind` after it), so a daily event begun years ago costs a few days.
pub fn due(f: &Fields, remind: u32, now_ms: i64, offset: &dyn Fn(i64) -> i64) -> Vec<Occurrence> {
    if f.cancelled || remind > REMIND_MAX {
        return Vec::new();
    }
    let from = local_day(now_ms - GRACE_MS, offset) - 1;
    let to = local_day(now_ms + i64::from(remind) * MINUTE_MS, offset) + 1;
    occurrences(f, from, to, offset).into_iter().filter(|o| is_due(start_of(o, offset), remind, now_ms)).collect()
}

/// One occurrence whose reminder rang on this device: its calendar ([`MINE`] or an organisation's
/// id), its event, its number and its start (Unix ms). Serialized as the body writes it: its
/// fields in this order are its keys in byte order, as both apps write them.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Rang {
    pub cal: String,
    pub event: String,
    pub n: u64,
    pub start: u64,
}

impl Rang {
    /// The one that rings for occurrence `o` of `event` in `cal` (a start before 1970 reads as 0:
    /// nothing that old is ever due).
    pub fn of(cal: &str, event: &str, o: &Occurrence, offset: &dyn Fn(i64) -> i64) -> Rang {
        Rang { cal: cal.to_string(), event: event.to_string(), n: u64::from(o.n), start: start_of(o, offset).max(0) as u64 }
    }

    /// As the body writes it (keys in byte order, as both apps write them).
    pub fn to_json(&self) -> Value {
        json!({ "cal": self.cal, "event": self.event, "n": self.n, "start": self.start })
    }

    /// One read strictly (the module's READ STRICTLY), or None.
    pub fn from_json(v: &Value) -> Option<Rang> {
        let o = v.as_object()?;
        if o.len() != 4 {
            return None;
        }
        let cal = o.get("cal")?.as_str().filter(|c| is_cal_id(c))?.to_string();
        let event = o.get("event")?.as_str().filter(|e| crate::calendar::is_id(e))?.to_string();
        Some(Rang { cal, event, n: whole_number(o.get("n")?)?, start: whole_number(o.get("start")?)? })
    }
}

/// The reminder chosen for one organisation's event on this device: minutes before its start, or
/// None for no reminder (written null). Serialized as the body writes it, like [`Rang`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub cal: String,
    pub event: String,
    pub remind: Option<u32>,
}

impl Choice {
    /// As the body writes it (keys in byte order).
    pub fn to_json(&self) -> Value {
        json!({ "cal": self.cal, "event": self.event, "remind": self.remind })
    }

    /// One read strictly (the module's READ STRICTLY), or None.
    pub fn from_json(v: &Value) -> Option<Choice> {
        let o = v.as_object()?;
        if o.len() != 3 {
            return None;
        }
        let cal = o.get("cal")?.as_str().filter(|c| is_org_id(c))?.to_string();
        let event = o.get("event")?.as_str().filter(|e| crate::calendar::is_id(e))?.to_string();
        let remind = match o.get("remind")? {
            Value::Null => None,
            n => Some(whole_number(n).filter(|m| *m <= u64::from(REMIND_MAX))? as u32),
        };
        Some(Choice { cal, event, remind })
    }
}

/// A body's `rang` read strictly: absent is none; a list read otherwise than the module's rule is
/// refused whole (none).
pub fn read_rang(v: Option<&Value>) -> Vec<Rang> {
    let Some(list) = v.and_then(Value::as_array).filter(|l| l.len() <= RANG_MAX) else { return Vec::new() };
    list.iter().map(Rang::from_json).collect::<Option<Vec<_>>>().unwrap_or_default()
}

/// A body's `org_remind` read strictly: absent is none; a list read otherwise is refused whole.
pub fn read_choices(v: Option<&Value>) -> Vec<Choice> {
    let Some(list) = v.and_then(Value::as_array).filter(|l| l.len() <= CHOICES_MAX) else { return Vec::new() };
    list.iter().map(Choice::from_json).collect::<Option<Vec<_>>>().unwrap_or_default()
}

/// The choice kept for `event` of the organisation `cal`: Some(minutes or None), or None when none
/// is kept (the default applies). The last one kept for it counts.
pub fn choice_of(choices: &[Choice], cal: &str, event: &str) -> Option<Option<u32>> {
    choices.iter().rev().find(|c| c.cal == cal && c.event == event).map(|c| c.remind)
}

/// Keep `remind` as the choice for `event` of `cal`: in place of one kept for it, else added last,
/// the oldest dropped past [`CHOICES_MAX`]. True when it changed anything.
pub fn set_choice(choices: &mut Vec<Choice>, cal: &str, event: &str, remind: Option<u32>) -> bool {
    if !is_org_id(cal) || !crate::calendar::is_id(event) || remind.is_some_and(|m| m > REMIND_MAX) {
        return false;
    }
    if choice_of(choices, cal, event) == Some(remind) {
        return false;
    }
    choices.retain(|c| !(c.cal == cal && c.event == event));
    choices.push(Choice { cal: cal.to_string(), event: event.to_string(), remind });
    let over = choices.len().saturating_sub(CHOICES_MAX);
    choices.drain(..over);
    true
}

/// Forget what rang more than a day before `now_ms` (it can no longer be due), and past
/// [`RANG_MAX`] the earliest starts. True when it changed anything.
pub fn prune(rang: &mut Vec<Rang>, now_ms: i64) -> bool {
    let before = rang.len();
    rang.retain(|r| r.start as i64 >= now_ms - DAY_MS);
    if rang.len() > RANG_MAX {
        rang.sort_by(|a, b| b.start.cmp(&a.start).then_with(|| a.cmp(b)));
        rang.truncate(RANG_MAX);
    }
    rang.len() != before
}

/// `data/calendar/event_form.json`'s `org_remind_default` read strictly, alike in both apps: a whole
/// number of minutes up to [`REMIND_MAX`], however written; anything else (null, absent, words, past
/// four weeks) is no default, so an organisation's event rings only once a time is picked on it.
pub fn read_default(v: Option<&Value>) -> Option<u32> {
    v.and_then(whole_number).filter(|m| *m <= u64::from(REMIND_MAX)).map(|m| m as u32)
}

/// `HH:MM` of Unix ms `ms` on the reader's clock (a reminder's words, the same in both apps).
pub fn clock(ms: i64, offset: &dyn Fn(i64) -> i64) -> String {
    let minutes = (ms + offset(ms) * 1000).rem_euclid(DAY_MS) / MINUTE_MS;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
#[path = "calendar_remind_tests.rs"]
mod tests;
