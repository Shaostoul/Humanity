// Child of gui/calendar_month.rs (#[path]): the Calendar's month, worked out once a frame.
//
// Red first, 2026-12-10, by deliberate breaks of calendar_month.rs (compiled and run, then put
// back): written at each test.

use super::*;
use std::cell::Cell;

use humanity_protocol::calendar::{days_from_civil, Repeat};

/// A zone with a summer hour starting at an odd second (as a real change could) and ending on the
/// hour, counting how often it is asked.
struct Summer {
    starts: i64,
    ends: i64,
    asked: Cell<u32>,
}

impl Summer {
    fn new() -> Self {
        let at = |y, m, d, secs: i64| days_from_civil(y, m, d) * DAY_MS + secs * 1000;
        Summer { starts: at(2026, 3, 29, 3_607), ends: at(2026, 10, 25, 3_600), asked: Cell::new(0) }
    }
    fn raw(&self, ms: i64) -> i64 {
        self.asked.set(self.asked.get() + 1);
        if ms >= self.starts && ms < self.ends {
            7_200
        } else {
            3_600
        }
    }
}

/// THE ZONE READ ONCE A FRAME answers what the computer answers, to the second, asking it about 57
/// times a year. Seen red with the halving stopped at the minute (`hi - lo > 60`): the change's own
/// second (01:00:07 UTC) was read at the old offset, 3600 where 7200 was due. The same message with
/// the remembered span run to the year's end instead of the next change (2026-12-11).
#[test]
fn the_frame_zone_answers_as_the_computer_does_to_the_second() {
    let s = Summer::new();
    let raw = |ms| s.raw(ms);
    let zone = FrameZone::new(&raw);
    let mut probes = vec![s.starts - 1_000, s.starts - 1, s.starts, s.starts + 1, s.ends - 1, s.ends];
    probes.extend((0..2_000i64).map(|i| days_from_civil(2026, 1, 1) * DAY_MS + i * 15_778_463));
    probes.push(days_from_civil(2027, 6, 1) * DAY_MS);
    for ms in probes {
        let want = if ms >= s.starts && ms < s.ends { 7_200 } else { 3_600 };
        assert_eq!(zone.offset(ms), want, "at {ms}");
    }
    assert_eq!(zone.years_read(), 2, "2026, then 2027");
    assert!(s.asked.get() <= 2 * 60, "each year asked at most 60 times: {}", s.asked.get());
}

fn event(id: usize, title: &str) -> Event {
    let mut e = Event::gone(&format!("{id:032x}"), 0);
    e.deleted = false;
    e.title = title.into();
    e
}

fn day_of(y: i64, m: u32, d: u32) -> i64 {
    days_from_civil(y, m, d)
}

/// THE MONTH counts each day an occurrence touches (a several-day one in each of its days, a
/// repeat in each week) and keeps the picked day's cards, all-day ones first, then by start. Seen
/// red with only an occurrence's first day counted (`counts[a] += 1`): the 21st counted 2, the
/// three-day Dig day missing from its middle day.
#[test]
fn the_month_counts_each_day_and_keeps_the_picked_days_cards() {
    let utc = |_| 0;
    let mut dig = event(1, "Dig day");
    dig.day = Some("2026-06-20".into());
    dig.last_day = Some("2026-06-22".into());
    let mut choir = event(2, "Choir");
    choir.at = Some((day_of(2026, 6, 7) * DAY_MS + 18 * 3_600_000) as u64);
    choir.until = Some((day_of(2026, 6, 7) * DAY_MS + 19 * 3_600_000) as u64);
    choir.repeat = Some(Repeat::Weekly);
    let mut early = event(3, "Early");
    early.at = Some((day_of(2026, 6, 21) * DAY_MS + 7 * 3_600_000) as u64);
    early.until = Some((day_of(2026, 6, 21) * DAY_MS + 8 * 3_600_000) as u64);
    let events = [dig, choir, early];
    let first = grid_first(day_of(2026, 6, 1));
    assert_eq!(first, day_of(2026, 5, 31), "June 2026's grid starts on Sunday 31 May");
    let picked = day_of(2026, 6, 21);
    let month = build(events.iter().enumerate().map(|(i, e)| Source { cal: i % 2, fields: e.fields() }), first, picked, &utc);
    assert_eq!(month.count(day_of(2026, 6, 20)), 1);
    assert_eq!(month.count(day_of(2026, 6, 21)), 3, "Dig day, Choir and Early");
    assert_eq!(month.count(day_of(2026, 6, 22)), 1, "a several-day event in each of its days");
    assert_eq!(month.count(day_of(2026, 6, 14)), 1, "the weekly one a week before");
    assert_eq!(month.count(day_of(2026, 7, 5)), 1, "and in July's days the grid shows");
    assert_eq!(month.count(day_of(2026, 7, 12)), 0, "outside the grid, nothing");
    let titles: Vec<&str> = month.picked.iter().map(|d| d.event.title.as_str()).collect();
    assert_eq!(titles, vec!["Dig day", "Early", "Choir"], "all-day first, then by start");
    assert_eq!(month.picked.iter().map(|d| d.cal).collect::<Vec<_>>(), vec![0, 0, 1], "each says which calendar it is in");
}

/// THE BUDGET (the operator's brief for rung 3d): the month draws in under 1 ms with 1,000 events in
/// view, the repeats expanded every frame for the 42 days, nothing reused between frames. Here
/// 1,000 timed WEEKLY events (6,000 occurrences in the grid), worked out from nothing each time with
/// the computer's own zone read through a fresh FrameZone, as the page does each frame. Seen red
/// with `FrameZone::offset` asking the computer each time: "the computer's zone asked once a year,
/// not per occurrence: 17000". Tests run as a debug build, held to 10 ms here; the same frame built
/// for release (a scratch program including this module, 2026-12-11) took a median 0.40 ms of 200,
/// and 1.11 ms before `FrameZone` remembered its span.
#[test]
fn a_month_of_a_thousand_events_is_worked_out_inside_the_budget() {
    let first = grid_first(day_of(2026, 6, 1));
    let events: Vec<Event> = (0..1_000usize)
        .map(|i| {
            let mut e = event(i, &format!("Event {i}"));
            let at = (first + (i % 7) as i64) * DAY_MS + (9 + (i % 8) as i64) * 3_600_000;
            e.at = Some(at as u64);
            e.until = Some((at + 3_600_000) as u64);
            e.repeat = Some(Repeat::Weekly);
            e.color = Some("#3498db".into());
            e
        })
        .collect();
    let asked = Cell::new(0u32);
    let os = |ms: i64| {
        asked.set(asked.get() + 1);
        crate::gui::pages::chat::local_offset_secs(ms.div_euclid(1000))
    };
    let frame = || {
        let zone = FrameZone::new(&os);
        build(events.iter().map(|e| Source { cal: 0, fields: e.fields() }), first, first + 21, &|ms| zone.offset(ms))
    };
    let month = frame();
    assert_eq!(month.counts.iter().map(|c| *c as usize).sum::<usize>(), 6_000, "six weeks of 1,000 weekly events");
    assert!(asked.get() <= 60, "the computer's zone asked once a year, not per occurrence: {}", asked.get());
    let mut best = f64::MAX;
    for _ in 0..25 {
        let t0 = std::time::Instant::now();
        let m = frame();
        best = best.min(t0.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(m.picked.len(), m.count(first + 21) as usize, "the picked day's cards each time");
    }
    let allowed = if cfg!(debug_assertions) { 10.0 } else { 1.0 };
    println!("1,000 weekly events over 42 days: best of 25 frames {best:.3} ms (allowed {allowed} ms)");
    assert!(best < allowed, "the month inside {allowed} ms: {best:.3} ms");
}
