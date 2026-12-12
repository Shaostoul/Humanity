//! The Calendar's month, worked out once a frame (organisations rung 3d, 2026-12-10,
//! docs/design/organisations.md section 8c.10): every event of every calendar ticked to show (mine
//! and each organisation's), expanded over the six weeks the month's grid spans, counted per day
//! for the dots, and the picked day's occurrences kept for its cards. The page is
//! src/gui/pages/calendar.rs; the calendars and their events come from src/gui/calendar_orgs.rs.
//!
//! THE BUDGET (the operator's brief for rung 3d): the month draws in under 1 ms with 1,000 events
//! in view, the repeats expanded EVERY frame for the 42 days, nothing reused between frames (the
//! no-caches rule, CLAUDE.md). Three things keep it there, each measured in
//! `a_month_of_a_thousand_events_is_worked_out_inside_the_budget` below:
//! - Events are borrowed (`calendar::Fields`), never copied; only the picked day's few are, for
//!   their cards.
//! - Each occurrence adds to the days it covers in one pass, rather than every day counting the
//!   whole list (31 x 6,000 comparisons a frame before this rung).
//! - THE ZONE IS READ PER YEAR, ONCE A FRAME ([`FrameZone`]). On Windows the computer's offset from
//!   UTC is an operating-system call (1.4 microseconds on the operator's PC), and expanding one
//!   timed event asks it about three times per occurrence: 1,000 weekly events asked 17,000 times,
//!   about 24 ms. Instead each year met this frame is read at the start of each month and the
//!   moment of every change found by halving (about 57 calls a year), and every time inside it is
//!   looked up. Built afresh each frame, so a changed time zone shows on the next one.
//! - THE LOOKUP REMEMBERS ITS SPAN, for the frame: the stretch between two changes the last answer
//!   came from. Nearly every time a month asks about falls in the same one, so most of the 17,000
//!   lookups are two comparisons. Without it the lookups alone took the month past 1 ms in a release
//!   build (best 1.006 ms, median 1.110 ms on the operator's PC, 2026-12-11).

use std::cell::{Cell, RefCell};

use humanity_protocol::calendar::{self as rules, Event, Fields, Occurrence, DAY_MS};

/// The days the month's grid spans: six weeks, from the Sunday on or before the 1st.
pub const GRID_DAYS: i64 = 42;

/// The reader's zone for one frame: each year asked about, read once (the module's words). `raw`
/// is the computer's offset in seconds east of UTC at Unix milliseconds.
pub struct FrameZone<'a> {
    raw: &'a dyn Fn(i64) -> i64,
    /// Per year met: its year, and each offset with the Unix ms it begins at (the year's start
    /// first).
    years: RefCell<Vec<(i64, Vec<(i64, i64)>)>>,
    /// The span the last answer came from: its first Unix ms, the ms after its last, its offset.
    /// Empty until the first lookup; it lives only as long as the FrameZone, one frame.
    span: Cell<(i64, i64, i64)>,
}

impl<'a> FrameZone<'a> {
    pub fn new(raw: &'a dyn Fn(i64) -> i64) -> Self {
        FrameZone { raw, years: RefCell::new(Vec::new()), span: Cell::new((0, 0, 0)) }
    }

    /// The offset at Unix ms `ms`, in seconds east of UTC.
    pub fn offset(&self, ms: i64) -> i64 {
        let (lo, hi, off) = self.span.get();
        if lo <= ms && ms < hi {
            return off;
        }
        let year = rules::civil_from_days(ms.div_euclid(DAY_MS)).0;
        let mut years = self.years.borrow_mut();
        let i = match years.iter().position(|(y, _)| *y == year) {
            Some(i) => i,
            None => {
                years.push((year, read_year(year, self.raw)));
                years.len() - 1
            }
        };
        let changes = &years[i].1;
        let k = changes.iter().rposition(|(from, _)| ms >= *from).unwrap_or(0);
        let next = changes.get(k + 1).map_or_else(|| rules::days_from_civil(year + 1, 1, 1) * DAY_MS, |c| c.0);
        self.span.set((changes[k].0, next, changes[k].1));
        changes[k].1
    }

    /// How many years were read (the tests).
    #[cfg(test)]
    pub fn years_read(&self) -> usize {
        self.years.borrow().len()
    }
}

/// A year's offsets: the one at its start (1 January 00:00 UTC), then each change, found between
/// the starts of two months whose offsets differ by halving to the second. Two changes less than a
/// month apart would be missed; no zone has had them (Morocco's pause for Ramadan, the closest,
/// lasts five weeks).
fn read_year(year: i64, raw: &dyn Fn(i64) -> i64) -> Vec<(i64, i64)> {
    let marks: Vec<i64> = (0..=12u32).map(|i| rules::days_from_civil(year + (i / 12) as i64, i % 12 + 1, 1) * DAY_MS).collect();
    let mut at_mark = raw(marks[0]);
    let mut out = vec![(marks[0], at_mark)];
    for w in marks.windows(2) {
        let next = raw(w[1]);
        if next != at_mark {
            let (mut lo, mut hi) = (w[0].div_euclid(1000), w[1].div_euclid(1000));
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if raw(mid * 1000) == at_mark {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            out.push((hi * 1000, next));
        }
        at_mark = next;
    }
    out
}

/// One event the month reads: which calendar (an index into the page's list) and its fields.
pub struct Source<'a> {
    pub cal: usize,
    pub fields: Fields<'a>,
}

/// One occurrence on the picked day, kept for its card: its calendar, when, and the event's fields.
pub struct DayItem {
    pub cal: usize,
    pub when: Occurrence,
    pub event: Event,
}

/// The month as the page draws it.
pub struct Month {
    /// The grid's first day (a day number).
    pub first: i64,
    /// How many occurrences touch each day of the grid.
    pub counts: [u32; GRID_DAYS as usize],
    /// The picked day's occurrences: all-day ones first, then by start.
    pub picked: Vec<DayItem>,
}

impl Month {
    /// How many occurrences touch day `day` (0 outside the grid).
    pub fn count(&self, day: i64) -> u32 {
        usize::try_from(day - self.first).ok().and_then(|i| self.counts.get(i)).copied().unwrap_or(0)
    }
}

/// The grid's first day for a month whose 1st is day `month_first`: the Sunday on or before it
/// (1970-01-01, day 0, was a Thursday).
pub fn grid_first(month_first: i64) -> i64 {
    month_first - (month_first + 4).rem_euclid(7)
}

/// Work out the month from `sources` (every event shown), the grid starting on day `first`, with
/// day `picked` the one whose cards show.
pub fn build<'a>(sources: impl Iterator<Item = Source<'a>>, first: i64, picked: i64, offset: &dyn Fn(i64) -> i64) -> Month {
    let last = first + GRID_DAYS - 1;
    let mut month = Month { first, counts: [0; GRID_DAYS as usize], picked: Vec::new() };
    for s in sources {
        for o in rules::occurrences(&s.fields, first, last, offset) {
            let (a, b) = ((o.first_day.max(first) - first) as usize, (o.last_day.min(last) - first) as usize);
            for c in &mut month.counts[a..=b] {
                *c += 1;
            }
            if o.first_day <= picked && picked <= o.last_day {
                month.picked.push(DayItem { cal: s.cal, when: o, event: s.fields.to_event() });
            }
        }
    }
    month.picked.sort_by_key(|d| (d.when.start.is_some(), d.when.start.unwrap_or(0)));
    month
}

#[cfg(test)]
#[path = "calendar_month_tests.rs"]
mod tests;
