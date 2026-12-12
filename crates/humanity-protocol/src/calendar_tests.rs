// Child of calendar.rs (#[path]): the event record's rules, held to the fixture the website's twin
// (web/shared/calendar-event.js, scripts/tests/calendar-event-web.test.js) is held to, so the two
// apps keep, refuse, write, repeat and merge every record the same.
//
// Red first, 2026-12-10, each by a deliberate break of calendar.rs, compiled and run, then put back:
// - Repeats stepped in absolute time (the first start plus whole days): "weekly at 09:00 stays at
//   09:00 across the change to summer time" put occurrence 1's end at 1773081000000, an hour late.
// - `utc_of_local` reading the zone only once (`guess`): "daily at 05:00: on the morning of the
//   change ..." put it at 1772974800000 (06:00 summer time) where 1772971200000 was written.
// - Monthly and yearly never skipping (the day clamped to the month's last): n 1 on 2026-02-28,
//   and n 1 on 2025-02-28.
// - The daily jump one step late: n 2257 missing, and the jump test failed from 2024-01-01.
// - The tie compared by UTF-16 units, as JavaScript compares strings: the UTF-8 merge case
//   failed (U+1F600's D83D sorts before U+FF21 there, after it byte by byte).
// - `cancelled` written when false: the body test failed byte for byte.
// - An end not after the start kept: "an end that is not after the start is refused" kept it.

use super::*;
use serde::Serialize;

const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/calendar-event-v1.json"));

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("the fixture reads")
}

fn event(v: &serde_json::Value) -> Event {
    serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{v} reads as an event: {e}"))
}

/// The reader's zone a fixture names: `before` until the first change, each change [from ms, offset].
fn zone(v: &serde_json::Value) -> impl Fn(i64) -> i64 {
    let before = v["before"].as_i64().expect("a zone's offset before its first change");
    let changes: Vec<(i64, i64)> = v["changes"]
        .as_array()
        .expect("a zone's changes")
        .iter()
        .map(|c| (c[0].as_i64().expect("from"), c[1].as_i64().expect("offset")))
        .collect();
    move |ms| changes.iter().rev().find(|(from, _)| ms >= *from).map(|(_, off)| *off).unwrap_or(before)
}

#[derive(Serialize)]
struct Body<'a> {
    v: u32,
    events: &'a [Event],
}

#[test]
fn the_fixtures_records_are_kept_whole_and_written_as_its_body() {
    let f = fixture();
    let records: Vec<Event> = f["records"].as_array().expect("records").iter().map(event).collect();
    for r in &records {
        assert_eq!(r.clone().normalized().as_ref(), Ok(r), "{} is kept exactly as it is", r.id);
    }
    let body = serde_json::to_string(&Body { v: 1, events: &records }).expect("writes");
    assert_eq!(body, f["body"].as_str().expect("the body"), "the body, byte for byte");
    // And each record's own text is the one inside the body.
    for r in &records {
        assert!(body.contains(&json(r)), "{} is written inside the body as {}", r.id, json(r));
    }
}

#[test]
fn each_text_is_read_as_the_fixture_says() {
    let f = fixture();
    for case in f["read"].as_array().expect("read cases") {
        let name = case["name"].as_str().expect("a name");
        let text = case["json"].as_str().expect("a text");
        let got = serde_json::from_str::<Event>(text).ok().and_then(|e| e.normalized().ok());
        let want = (!case["record"].is_null()).then(|| event(&case["record"]));
        assert_eq!(got, want, "{name}");
        if let Some(kept) = got {
            assert_eq!(serde_json::from_str::<Event>(&json(&kept)).ok(), Some(kept.clone()), "{name}: what is kept reads back");
        }
    }
}

#[test]
fn each_repeat_is_expanded_as_the_fixture_says() {
    let f = fixture();
    for case in f["expand"].as_array().expect("expand cases") {
        let name = case["name"].as_str().expect("a name");
        let offset = zone(if case["zone"].is_null() { &f["zone"] } else { &case["zone"] });
        let e = event(&case["event"]).normalized().unwrap_or_else(|why| panic!("{name}: the event is kept ({why:?})"));
        let from = parse_date(case["from"].as_str().unwrap()).expect("from");
        let to = parse_date(case["to"].as_str().unwrap()).expect("to");
        let got: Vec<serde_json::Value> = occurrences(&e.fields(), from, to, &offset)
            .into_iter()
            .map(|o| {
                let mut v = serde_json::json!({ "n": o.n, "first_day": date_string(o.first_day), "last_day": date_string(o.last_day) });
                if let (Some(s), Some(e)) = (o.start, o.end) {
                    v["start"] = s.into();
                    v["end"] = e.into();
                }
                v
            })
            .collect();
        assert_eq!(&serde_json::Value::Array(got), &case["occurrences"], "{name}");
    }
}

#[test]
fn each_merge_goes_as_the_fixture_says() {
    let f = fixture();
    for case in f["merge"].as_array().expect("merge cases") {
        let name = case["name"].as_str().expect("a name");
        let held = event(&case["held"]).normalized().expect("held is kept");
        let incoming = event(&case["incoming"]).normalized().expect("incoming is kept");
        assert_eq!(wins(&incoming, &held), case["wins"].as_bool().expect("wins"), "{name}");
    }
}

/// Whatever order the versions of one event arrive in, every device ends holding the same one.
#[test]
fn the_merge_ends_the_same_in_any_order() {
    let f = fixture();
    let versions: Vec<Event> = f["merge"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| [event(&c["held"]), event(&c["incoming"])])
        .map(|e| e.normalized().unwrap())
        .collect();
    let merged = |order: &mut dyn Iterator<Item = &Event>| -> Event {
        let mut held: Option<Event> = None;
        for v in order {
            if held.as_ref().is_none_or(|h| wins(v, h)) {
                held = Some(v.clone());
            }
        }
        held.unwrap()
    };
    let forward = merged(&mut versions.iter());
    let backward = merged(&mut versions.iter().rev());
    let mut shuffled: Vec<&Event> = versions.iter().collect();
    shuffled.rotate_left(5);
    let rotated = merged(&mut shuffled.into_iter());
    assert_eq!(forward, backward, "forwards and backwards");
    assert_eq!(forward, rotated, "and rotated");
}

/// Starting at the first occurrence that can reach the window finds exactly what walking every
/// occurrence from the first one finds, for every event in the fixture and windows all over.
#[test]
fn the_jump_finds_what_walking_from_the_first_finds() {
    let f = fixture();
    let offset = zone(&f["zone"]);
    let start = parse_date("2019-06-01").unwrap();
    for case in f["expand"].as_array().unwrap() {
        let e = event(&case["event"]).normalized().unwrap();
        for from in (parse_date("2024-01-01").unwrap()..parse_date("2028-01-01").unwrap()).step_by(23) {
            for len in [0, 6, 41] {
                let walked: Vec<Occurrence> = occurrences(&e.fields(), start, from + len, &offset).into_iter().filter(|o| o.last_day >= from).collect();
                assert_eq!(occurrences(&e.fields(), from, from + len, &offset), walked, "{} from {}", case["name"], date_string(from));
            }
        }
    }
}

#[test]
fn dates_go_to_day_numbers_and_back() {
    assert_eq!(parse_date("1970-01-01"), Some(0));
    assert_eq!(parse_date("2026-12-10"), Some(20_797));
    assert_eq!(parse_date("2000-02-29").map(date_string).as_deref(), Some("2000-02-29"));
    assert_eq!(parse_date("1900-02-29"), None, "1900 was not a leap year");
    assert_eq!(parse_date("2026-13-01"), None);
    assert_eq!(parse_date("2026-00-10"), None);
    assert_eq!(parse_date(" 2026-01-01"), None);
    for day in (-800_000..2_000_000).step_by(997) {
        let (y, m, d) = civil_from_days(day);
        assert_eq!(days_from_civil(y, m, d), day);
        if (0..=9999).contains(&y) {
            assert_eq!(parse_date(&date_string(day)), Some(day));
        }
    }
}

/// A wall time that the clock shows once comes back to the same moment, in summer and winter.
#[test]
fn a_local_time_is_the_moment_that_clock_shows() {
    let f = fixture();
    let offset = zone(&f["zone"]);
    for ms in [1_772_470_800_000i64, 1_773_072_000_000, 1_793_638_800_000, 1_780_380_000_000] {
        assert_eq!(utc_of_local(ms + offset(ms) * 1000, &offset), ms);
    }
}

/// An organisation's entry carries the shared fields only.
#[test]
fn an_organisations_copy_leaves_my_own_fields_out() {
    let f = fixture();
    let mine = event(&f["records"][0]);
    let shared = mine.shared();
    assert_eq!((shared.remind, shared.updated_at, shared.deleted), (None, 0, false));
    assert_eq!((shared.title.as_str(), shared.at, shared.repeat), (mine.title.as_str(), mine.at, mine.repeat));
    assert!(!json(&shared).contains("remind") && !json(&shared).contains("updated_at"));
}

/// ONE SET OF RULES FOR BOTH RECORDS (rung 3d): my own events and an organisation's `event` entry are
/// checked by the same `shape_problem` and `limit_problem`, differing in exactly the three rules
/// `MINE` and `ORG` name (each a format the fixtures already hold, kept rather than changed): a
/// timed event needs an end, the colour may be in capitals, and the repeat may not stop before the
/// first day. Seen red with `ORG` set to `MINE`'s rules: "an organisation's timed event needs an
/// end" found None.
#[test]
fn both_records_share_one_set_of_rules_but_three() {
    let base = || {
        let mut e = Event::gone(&"ab".repeat(16), 0);
        e.deleted = false;
        e.title = "Seed swap".into();
        e
    };
    let mut no_end = base();
    no_end.at = Some(1_781_683_200_000);
    assert_eq!(problem(&no_end.fields(), MINE), None, "my own timed event may have no end");
    assert_eq!(problem(&no_end.fields(), ORG), Some(Field::When), "an organisation's timed event needs an end");
    let mut caps = base();
    caps.day = Some("2026-06-21".into());
    caps.color = Some("#3498DB".into());
    assert_eq!(problem(&caps.fields(), MINE), Some(Field::Color), "mine are written lowercase");
    assert_eq!(problem(&caps.fields(), ORG), None, "an organisation's may be in capitals");
    let mut early = base();
    early.day = Some("2026-06-21".into());
    early.repeat = Some(Repeat::Weekly);
    early.repeat_until = Some("2026-06-01".into());
    assert_eq!(problem(&early.fields(), MINE), None);
    assert_eq!(problem(&early.fields(), ORG), Some(Field::Repeat), "an organisation's repeat may not stop before it starts");
    // Everything else the same: a title of control characters, an empty one, a place too long.
    for (mutate, field) in [
        (Box::new(|e: &mut Event| e.title = "Seed\u{7}swap".into()) as Box<dyn Fn(&mut Event)>, Field::Title),
        (Box::new(|e: &mut Event| e.title.clear()), Field::Title),
        (Box::new(|e: &mut Event| e.place = "x".repeat(PLACE_MAX + 1)), Field::Place),
        (Box::new(|e: &mut Event| e.last_day = Some("2026-06-20".into())), Field::When),
    ] {
        let mut e = base();
        e.day = Some("2026-06-21".into());
        mutate(&mut e);
        assert_eq!((problem(&e.fields(), MINE), problem(&e.fields(), ORG)), (Some(field), Some(field)));
    }
}
