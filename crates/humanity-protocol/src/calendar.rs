//! One calendar event, the record every calendar in HumanityOS holds (docs/design/organisations.md
//! section 8c.2, rung 3a, 2026-12-10): my own events on the Calendar page now, an organisation's
//! events in rung 3c (its `event` entry carries the same fields as canonical CBOR) and rung 3d.
//! web/shared/calendar-event.js is its twin, and scripts/tests/fixtures/calendar-event-v1.json holds
//! the two to the same bytes, the same refusals, the same repeats and the same merge.
//!
//! WHY HERE. The organisation's fold lives in this crate (`org`), and the desktop's Calendar
//! (src/gui/calendar_mine.rs, src/gui/pages/calendar.rs) builds on it already, so a module here is
//! the one place both reach without either depending on the other. It holds rules only: no file,
//! no socket, no clock (the caller passes the time and the reader's time zone).
//!
//! THE RECORD. `id` (32 lowercase hex), `title` (1 to 120 characters), exactly one of `day` (an
//! all-day event's date, `YYYY-MM-DD`, with `last_day` for several days) or `at` (the start in Unix
//! milliseconds, with `until` after it), `repeat` (daily, weekly, monthly or yearly) with
//! `repeat_until` (a date), `place` (up to 200 characters), `details` (up to 2,000), `color`
//! (`#rrggbb`), `cancelled`. My own events also carry `remind` (minutes before), `updated_at` and
//! `deleted`; an organisation's entry leaves those out ([`Event::shared`]). Fields are written in
//! that order with empty ones left out, as the website writes them.
//!
//! REFUSED, NOT MENDED. A record that breaks a rule is refused whole ([`Event::normalized`]): the
//! fold refuses a signed entry that breaks one, and a note or file holding one drops that record. So
//! a record that is kept is written back to exactly the bytes it was read from. The forms clean
//! what a person types before they make a record (control characters out, words trimmed, lengths
//! held by the boxes). Only a deletion is mended: it keeps its id and time and nothing else.
//!
//! REPEATS ([`occurrences`]). They step in the READER'S own calendar from the first occurrence's
//! local date and time: weekly at 09:00 stays at 09:00 across a daylight-saving change. Monthly on
//! the 31st skips the months without one, yearly on 29 February skips the years without one, and the
//! occurrences are numbered by step (a skipped month still takes its number), so the same occurrence
//! has the same number in every time zone (an organisation's answers name it by that number, 8c.2).
//! There is no time-zone database (8c.9): the reader's own zone is all a device knows, so seen from
//! another zone a repeating event may be an hour off around a daylight-saving change, and the card
//! says so. The first occurrence always shows; later ones only up to `repeat_until`.
//!
//! THE MERGE ([`wins`], my own events between my own devices, rung 3b): per id the larger
//! `updated_at` wins, and at the same time a deletion wins. Two different versions at the same time
//! (two devices changed one event in the same millisecond) keep the one whose written JSON sorts
//! later byte by byte, so every device ends with the same one whatever order they arrived in.

use serde::{Deserialize, Serialize};

/// The longest title, in characters (a title is never empty).
pub const TITLE_MAX: usize = 120;
/// The longest place, in characters.
pub const PLACE_MAX: usize = 200;
/// The longest details, in characters.
pub const DETAILS_MAX: usize = 2_000;
/// The furthest ahead a reminder may be, in minutes before the start: four weeks.
pub const REMIND_MAX: u32 = 40_320;
/// The largest time a record may hold, in milliseconds: the largest whole number a browser's
/// numbers hold exactly (2^53 - 1), so both apps read every kept time the same.
pub const TIME_MAX: u64 = 9_007_199_254_740_991;
/// Milliseconds in a day.
pub const DAY_MS: i64 = 86_400_000;

/// How an event repeats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Repeat {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Repeat {
    /// Every choice, in the order the forms offer them.
    pub const ALL: [Repeat; 4] = [Repeat::Daily, Repeat::Weekly, Repeat::Monthly, Repeat::Yearly];

    /// The word a record writes.
    pub fn as_str(self) -> &'static str {
        match self {
            Repeat::Daily => "daily",
            Repeat::Weekly => "weekly",
            Repeat::Monthly => "monthly",
            Repeat::Yearly => "yearly",
        }
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// One event, as a note, a file and (rung 3c) a signed entry carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    /// A deletion of one of my own events: the id and when, nothing else, kept so an older copy
    /// cannot bring the event back.
    #[serde(default, skip_serializing_if = "is_false")]
    pub deleted: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// An all-day event's first day, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    /// An all-day event's last day, when it runs several days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_day: Option<String>,
    /// A timed event's start, Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    /// A timed event's end, Unix milliseconds, after `at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// The last day an occurrence may start on, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_until: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub place: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub details: String,
    /// `#rrggbb`, lowercase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Called off: shown struck through and never removed, so people see it was.
    #[serde(default, skip_serializing_if = "is_false")]
    pub cancelled: bool,
    /// My own events: remind me this many minutes before the start (0: at the start).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remind: Option<u32>,
    /// My own events: when this version was made, Unix milliseconds (the merge).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub updated_at: u64,
}

/// Which rule a refused record broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    /// The id is not 32 lowercase hex.
    Id,
    /// The title is empty, too long, or holds a control character.
    Title,
    /// Not exactly one of `day` and `at`; a date that is not one; `last_day` before `day`;
    /// `until` not after `at`; `last_day` with `at` or `until` with `day`; a time too large.
    When,
    /// `repeat_until` without `repeat`, or not a date.
    Repeat,
    /// The place is too long or holds a control character.
    Place,
    /// The details are too long or hold a control character other than a line break or a tab.
    Details,
    /// The colour is not `#rrggbb` in lowercase.
    Color,
    /// The reminder is further ahead than [`REMIND_MAX`].
    Remind,
    /// `updated_at` is larger than [`TIME_MAX`].
    Time,
}

/// An event id: exactly 32 lowercase hex.
pub fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `#rrggbb` in lowercase hex.
pub fn is_color(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c.bytes().skip(1).all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Does `text` hold a control character (Unicode's Cc), the line break and the tab allowed when
/// `lines`?
fn has_control(text: &str, lines: bool) -> bool {
    text.chars().any(|c| c.is_control() && !(lines && (c == '\n' || c == '\t')))
}

/// Within a length in characters, with no control character but the allowed ones.
fn words_ok(text: &str, max: usize, lines: bool) -> bool {
    text.chars().count() <= max && !has_control(text, lines)
}

impl Event {
    /// A deletion: the id and when, nothing else.
    pub fn gone(id: &str, at: u64) -> Event {
        Event {
            id: id.to_string(),
            deleted: true,
            title: String::new(),
            day: None,
            last_day: None,
            at: None,
            until: None,
            repeat: None,
            repeat_until: None,
            place: String::new(),
            details: String::new(),
            color: None,
            cancelled: false,
            remind: None,
            updated_at: at,
        }
    }

    /// The record as it may be kept, or which rule it broke. A deletion keeps its id and time and
    /// nothing else; every other record is kept exactly as it is or refused (the module's words).
    pub fn normalized(self) -> Result<Event, Invalid> {
        if !is_id(&self.id) {
            return Err(Invalid::Id);
        }
        if self.updated_at > TIME_MAX {
            return Err(Invalid::Time);
        }
        if self.deleted {
            return Ok(Event::gone(&self.id, self.updated_at));
        }
        let title_len = self.title.chars().count();
        if title_len == 0 || !words_ok(&self.title, TITLE_MAX, false) {
            return Err(Invalid::Title);
        }
        match (&self.day, self.at) {
            (Some(day), None) => {
                let first = parse_date(day).ok_or(Invalid::When)?;
                if self.until.is_some() {
                    return Err(Invalid::When);
                }
                if let Some(last) = &self.last_day {
                    if parse_date(last).is_none_or(|l| l < first) {
                        return Err(Invalid::When);
                    }
                }
            }
            (None, Some(at)) => {
                if at > TIME_MAX || self.last_day.is_some() {
                    return Err(Invalid::When);
                }
                if self.until.is_some_and(|u| u <= at || u > TIME_MAX) {
                    return Err(Invalid::When);
                }
            }
            _ => return Err(Invalid::When),
        }
        match (self.repeat, &self.repeat_until) {
            (None, Some(_)) => return Err(Invalid::Repeat),
            (Some(_), Some(until)) if parse_date(until).is_none() => return Err(Invalid::Repeat),
            _ => {}
        }
        if !words_ok(&self.place, PLACE_MAX, false) {
            return Err(Invalid::Place);
        }
        if !words_ok(&self.details, DETAILS_MAX, true) {
            return Err(Invalid::Details);
        }
        if self.color.as_deref().is_some_and(|c| !is_color(c)) {
            return Err(Invalid::Color);
        }
        if self.remind.is_some_and(|m| m > REMIND_MAX) {
            return Err(Invalid::Remind);
        }
        Ok(self)
    }

    /// The event as an organisation's entry carries it (rung 3c): my own fields (`remind`,
    /// `updated_at`, `deleted`) left out.
    pub fn shared(&self) -> Event {
        Event { deleted: false, remind: None, updated_at: 0, ..self.clone() }
    }

    /// Is it an all-day event (a `day`), not a timed one?
    pub fn all_day(&self) -> bool {
        self.day.is_some()
    }
}

/// The record's written JSON: its fields in order, empty ones left out (the website's bytes).
pub fn json(event: &Event) -> String {
    serde_json::to_string(event).unwrap_or_default()
}

/// Does `a` win over `b` (two versions of one event)? The module's words: the larger `updated_at`;
/// at the same time a deletion; two different versions at the same time, the written JSON that
/// sorts later byte by byte. The same version is never a win.
pub fn wins(a: &Event, b: &Event) -> bool {
    if a.updated_at != b.updated_at {
        return a.updated_at > b.updated_at;
    }
    if a.deleted != b.deleted {
        return a.deleted;
    }
    json(a).as_bytes() > json(b).as_bytes()
}

// ── Dates ─────────────────────────────────────────────────────────────────────────────────────

/// Is `y` a leap year (the Gregorian rule)?
pub fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Days in month `m` (1 to 12) of year `y`.
pub fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The day number (days since 1970-01-01) of a Gregorian date: Howard Hinnant's days_from_civil.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The Gregorian date of a day number: Howard Hinnant's civil_from_days.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// The day number of `YYYY-MM-DD`, or None when it is not exactly that or not a real date.
pub fn parse_date(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        b[r].iter().try_fold(0i64, |n, c| c.is_ascii_digit().then(|| n * 10 + (c - b'0') as i64))
    };
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    if !(1..=12).contains(&m) || d < 1 || d > days_in_month(y, m as u32) as i64 {
        return None;
    }
    Some(days_from_civil(y, m as u32, d as u32))
}

/// `YYYY-MM-DD` for a day number.
pub fn date_string(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

// ── Repeats ───────────────────────────────────────────────────────────────────────────────────

/// The local day number of Unix milliseconds `ms` for a reader whose zone is `offset` (Unix
/// milliseconds to that moment's offset from UTC in seconds east, daylight saving included).
pub fn local_day(ms: i64, offset: &dyn Fn(i64) -> i64) -> i64 {
    (ms + offset(ms) * 1000).div_euclid(DAY_MS)
}

/// The Unix milliseconds of a local wall time `local_ms` (milliseconds since 1970-01-01 00:00 on
/// the reader's clock) in the zone `offset`: the zone's offset is read at the guess, then again at
/// the moment found, so across a daylight-saving change the time is the one that clock shows.
pub fn utc_of_local(local_ms: i64, offset: &dyn Fn(i64) -> i64) -> i64 {
    let guess = local_ms - offset(local_ms) * 1000;
    local_ms - offset(guess) * 1000
}

/// One occurrence of an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    /// Which: 0 the first, then one per step (a skipped month or year still takes its number).
    pub n: u32,
    /// The local days it covers, as day numbers since 1970-01-01, first and last (the same for one
    /// day).
    pub first_day: i64,
    pub last_day: i64,
    /// A timed event's start and end, Unix milliseconds (the end is the start when it has no
    /// `until`); None for an all-day one.
    pub start: Option<i64>,
    pub end: Option<i64>,
}

/// The day number of occurrence `n` of a repeat that starts on (fy, fm, fd), day `first`; None when
/// that month or year has no such day (the 31st, 29 February).
fn step(first: i64, (fy, fm, fd): (i64, u32, u32), repeat: Repeat, n: i64) -> Option<i64> {
    match repeat {
        Repeat::Daily => Some(first + n),
        Repeat::Weekly => Some(first + 7 * n),
        Repeat::Monthly => {
            let t = fm as i64 - 1 + n;
            let (y, m) = (fy + t.div_euclid(12), (t.rem_euclid(12) + 1) as u32);
            (fd <= days_in_month(y, m)).then(|| days_from_civil(y, m, fd))
        }
        Repeat::Yearly => {
            let y = fy + n;
            (fd <= days_in_month(y, fm)).then(|| days_from_civil(y, fm, fd))
        }
    }
}

/// The most steps one call takes: far beyond any window a page shows (a guard against a record
/// built to make a reader spin, never reached by a real one).
const STEPS_MAX: u32 = 100_000;

/// The occurrences of `event` that touch the local days `from_day ..= to_day` (day numbers), in
/// order, for a reader whose zone is `offset` (see [`local_day`]). A deletion has none; a cancelled
/// event keeps them (it is shown struck through). Each call starts at the first occurrence that can
/// reach the window rather than at the event's first, so a daily event begun years ago costs only
/// the days shown.
pub fn occurrences(event: &Event, from_day: i64, to_day: i64, offset: &dyn Fn(i64) -> i64) -> Vec<Occurrence> {
    let mut out = Vec::new();
    if event.deleted || from_day > to_day {
        return out;
    }
    // The first occurrence: its local day, how many days past it any occurrence can reach, and a
    // timed event's start, local time of day and length.
    let (first, reach, timed) = match (&event.day, event.at) {
        (Some(day), None) => {
            let Some(f) = parse_date(day) else { return out };
            let last = event.last_day.as_deref().and_then(parse_date).unwrap_or(f).max(f);
            (f, last - f, None)
        }
        (None, Some(at)) => {
            let at = at as i64;
            let local = at + offset(at) * 1000;
            let length = event.until.map(|u| u as i64 - at).unwrap_or(0).max(0);
            (local.div_euclid(DAY_MS), length.div_euclid(DAY_MS) + 1, Some((at, local.rem_euclid(DAY_MS), length)))
        }
        _ => return out,
    };
    let make = |n: i64, day: i64| -> Occurrence {
        match timed {
            None => Occurrence { n: n as u32, first_day: day, last_day: day + reach, start: None, end: None },
            Some((at, time_of_day, length)) => {
                let start = if n == 0 { at } else { utc_of_local(day * DAY_MS + time_of_day, offset) };
                let end = start + length;
                let last = if length > 0 { local_day(end - 1, offset).max(day) } else { day };
                Occurrence { n: n as u32, first_day: day, last_day: last, start: Some(start), end: Some(end) }
            }
        }
    };
    let Some(repeat) = event.repeat else {
        let o = make(0, first);
        if o.first_day <= to_day && o.last_day >= from_day {
            out.push(o);
        }
        return out;
    };
    let ymd = civil_from_days(first);
    let until_day = event.repeat_until.as_deref().and_then(parse_date);
    // The first step that can still reach the window (never past it: one step early is harmless).
    let reach_from = from_day - reach;
    let mut n = match repeat {
        Repeat::Daily => reach_from - first,
        Repeat::Weekly => (reach_from - first).div_euclid(7),
        Repeat::Monthly => {
            let (y, m, _) = civil_from_days(reach_from);
            (y - ymd.0) * 12 + (m as i64 - ymd.1 as i64) - 1
        }
        Repeat::Yearly => civil_from_days(reach_from).0 - ymd.0 - 1,
    }
    .max(0);
    for _ in 0..STEPS_MAX {
        if n > u32::MAX as i64 {
            break;
        }
        let Some(day) = step(first, ymd, repeat, n) else {
            n += 1;
            continue;
        };
        if day > to_day || (n > 0 && until_day.is_some_and(|u| day > u)) {
            break;
        }
        let o = make(n, day);
        if o.last_day >= from_day {
            out.push(o);
        }
        n += 1;
    }
    out
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
