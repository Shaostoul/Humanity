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
//!
//! ONE SET OF RULES FOR BOTH RECORDS (rung 3d, 2026-12-10). An organisation's `event` entry
//! (`org::OrgEvent`, rung 3c) carries these same fields, so the limits, the date reader, the
//! repeats and the field checks live here once: [`shape_problem`] and [`limit_problem`] read a
//! borrowed [`Fields`] from either record, and [`occurrences`] expands either. The two records
//! were frozen before they met and differ in exactly three rules, kept as [`Rules`] rather than
//! changed (each is in a fixture the other app reads, so changing one would change what a file or a
//! signed entry already accepted): an organisation's timed event needs its `until`, takes a colour
//! in either case, and may not stop repeating before its first day; my own events are freer on all
//! three. web/shared/calendar-event.js holds the same, and web/shared/org-log.js uses it there.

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

    /// The repeat a word names, or None.
    pub fn parse(s: &str) -> Option<Repeat> {
        Repeat::ALL.into_iter().find(|r| r.as_str() == s)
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

impl From<Field> for Invalid {
    fn from(f: Field) -> Invalid {
        match f {
            Field::Id => Invalid::Id,
            Field::Title => Invalid::Title,
            Field::When => Invalid::When,
            Field::Repeat => Invalid::Repeat,
            Field::Place => Invalid::Place,
            Field::Details => Invalid::Details,
            Field::Color => Invalid::Color,
        }
    }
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
pub fn has_control(text: &str, lines: bool) -> bool {
    text.chars().any(|c| c.is_control() && !(lines && (c == '\n' || c == '\t')))
}

/// Within a length in characters, with no control character but the allowed ones (the line break
/// and the tab, when `lines`). The organisation's own texts (a name, an About) use it too.
pub fn words_ok(text: &str, max: usize, lines: bool) -> bool {
    text.chars().count() <= max && !has_control(text, lines)
}

// ── The field rules, one copy for both records ────────────────────────────────────────────────

/// An event's fields as both records hold them, borrowed (an absent text is empty), so one check
/// and one expansion read either. `cancelled` is shown, never checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fields<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub day: Option<&'a str>,
    pub last_day: Option<&'a str>, // reuse: not a reuse: the event's last date, borrowed from its record
    pub at: Option<u64>,
    pub until: Option<u64>,
    pub repeat: Option<Repeat>,
    pub repeat_until: Option<&'a str>,
    pub place: &'a str,
    pub details: &'a str,
    pub color: Option<&'a str>,
    pub cancelled: bool,
}

impl Fields<'_> {
    /// The fields as a record of their own (a calendar's card, its form): no reminder, no stamp; the
    /// colour lowercased, as the forms write it.
    pub fn to_event(&self) -> Event {
        Event {
            id: self.id.to_string(),
            deleted: false,
            title: self.title.to_string(),
            day: self.day.map(str::to_string),
            last_day: self.last_day.map(str::to_string),
            at: self.at,
            until: self.until,
            repeat: self.repeat,
            repeat_until: self.repeat_until.map(str::to_string),
            place: self.place.to_string(),
            details: self.details.to_string(),
            color: self.color.map(str::to_ascii_lowercase),
            cancelled: self.cancelled,
            remind: None,
            updated_at: 0,
        }
    }
}

/// Which field breaks a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Id,
    Title,
    When,
    Repeat,
    Place,
    Details,
    Color,
}

impl Field {
    /// The field's name as the organisation's record of changes and both apps' checks say it.
    pub fn name(self) -> &'static str {
        match self {
            Field::Id => "id",
            Field::Title => "title",
            Field::When => "when",
            Field::Repeat => "repeat",
            Field::Place => "place",
            Field::Details => "details",
            Field::Color => "color",
        }
    }
}

/// The three rules where the two records differ (the module's words): everything else is one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    /// A timed event must have its `until`.
    pub until_needed: bool,
    /// The colour may be written in capitals.
    pub color_any_case: bool,
    /// `repeat_until` may not fall before an all-day event's first day.
    pub repeat_until_from_day: bool,
}

/// My own events (rung 3a): an end is optional, the colour lowercase, `repeat_until` any date.
pub const MINE: Rules = Rules { until_needed: false, color_any_case: false, repeat_until_from_day: false };
/// An organisation's `event` entry (rung 3c).
pub const ORG: Rules = Rules { until_needed: true, color_any_case: true, repeat_until_from_day: true };

/// What makes an event unreadable, its shape (a field of the wrong form, a control character, a date
/// that does not exist, both or neither of `day` and `at`), or None. Checked before the limits, in
/// this order, so both records name the same field for the same fault.
pub fn shape_problem(f: &Fields, rules: Rules) -> Option<Field> {
    if !is_id(f.id) {
        return Some(Field::Id);
    }
    if has_control(f.title, false) {
        return Some(Field::Title);
    }
    match (f.day, f.at) {
        (Some(day), None) => {
            let Some(first) = parse_date(day) else { return Some(Field::When) };
            if f.until.is_some() || f.last_day.is_some_and(|l| parse_date(l).is_none_or(|l| l < first)) {
                return Some(Field::When);
            }
        }
        (None, Some(at)) => {
            if f.last_day.is_some() || at > TIME_MAX {
                return Some(Field::When);
            }
            match f.until {
                None if rules.until_needed => return Some(Field::When),
                Some(u) if u <= at || u > TIME_MAX => return Some(Field::When),
                _ => {}
            }
        }
        _ => return Some(Field::When),
    }
    if let Some(until) = f.repeat_until {
        let Some(last) = parse_date(until) else { return Some(Field::Repeat) };
        if f.repeat.is_none() || (rules.repeat_until_from_day && f.day.and_then(parse_date).is_some_and(|d| last < d)) {
            return Some(Field::Repeat);
        }
    }
    if has_control(f.place, false) {
        return Some(Field::Place);
    }
    if has_control(f.details, true) {
        return Some(Field::Details);
    }
    let color_ok = |c: &str| if rules.color_any_case { c.len() == 7 && c.starts_with('#') && c.bytes().skip(1).all(|b| b.is_ascii_hexdigit()) } else { is_color(c) };
    if f.color.is_some_and(|c| !color_ok(c)) {
        return Some(Field::Color);
    }
    None
}

/// Which words are empty where words are needed (the title) or longer than their limit, or None.
pub fn limit_problem(f: &Fields) -> Option<Field> {
    let n = |s: &str| s.chars().count();
    if f.title.is_empty() || n(f.title) > TITLE_MAX {
        return Some(Field::Title);
    }
    if n(f.place) > PLACE_MAX {
        return Some(Field::Place);
    }
    if n(f.details) > DETAILS_MAX {
        return Some(Field::Details);
    }
    None
}

/// Everything wrong with an event's fields, its shape first, or None.
pub fn problem(f: &Fields, rules: Rules) -> Option<Field> {
    shape_problem(f, rules).or_else(|| limit_problem(f))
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
    /// nothing else; every other record is kept exactly as it is or refused (the module's words):
    /// the field rules both records share ([`problem`], under [`MINE`]), then my own fields.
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
        if let Some(field) = problem(&self.fields(), MINE) {
            return Err(field.into());
        }
        if self.remind.is_some_and(|m| m > REMIND_MAX) {
            return Err(Invalid::Remind);
        }
        Ok(self)
    }

    /// The fields both records share, borrowed (what the rules and the repeats read).
    pub fn fields(&self) -> Fields<'_> {
        Fields {
            id: &self.id,
            title: &self.title,
            day: self.day.as_deref(),
            last_day: self.last_day.as_deref(),
            at: self.at,
            until: self.until,
            repeat: self.repeat,
            repeat_until: self.repeat_until.as_deref(),
            place: &self.place,
            details: &self.details,
            color: self.color.as_deref(),
            cancelled: self.cancelled,
        }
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

/// The occurrences of an event (either record's [`Fields`]: the one expander both share) that touch
/// the local days `from_day ..= to_day` (day numbers), in order, for a reader whose zone is `offset`
/// (see [`local_day`]). A deletion has none (it holds neither a day nor a start); a cancelled event
/// keeps them (it is shown struck through). Each call starts at the first occurrence that can reach
/// the window rather than at the event's first, so a daily event begun years ago costs only the days
/// shown.
pub fn occurrences(event: &Fields, from_day: i64, to_day: i64, offset: &dyn Fn(i64) -> i64) -> Vec<Occurrence> {
    let mut out = Vec::new();
    if from_day > to_day {
        return out;
    }
    // The first occurrence: its local day, how many days past it any occurrence can reach, and a
    // timed event's start, local time of day and length.
    let (first, reach, timed) = match (event.day, event.at) {
        (Some(day), None) => {
            let Some(f) = parse_date(day) else { return out };
            let last = event.last_day.and_then(parse_date).unwrap_or(f).max(f);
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
    let until_day = event.repeat_until.and_then(parse_date);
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
