// Child of calendar_remind.rs (#[path]): when a reminder is due, and the two lists a device keeps of
// its reminders, held to the fixture the website's twin (web/shared/calendar-remind.js,
// scripts/tests/calendar-remind-web.test.js) is held to, so both apps ring the same occurrences and
// read the same lists.
//
// Red first, 2026-12-14, by deliberate breaks of calendar_remind.rs, compiled and run, then put back:
// what each printed is in its test's comment.

use super::*;
use crate::calendar::Event;

const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/calendar-remind-v1.json"));

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("the fixture reads")
}

/// The reader's zone a fixture names (calendar_tests.rs reads it the same way).
fn zone(v: &Value) -> impl Fn(i64) -> i64 {
    let before = v["before"].as_i64().expect("a zone's offset before its first change");
    let changes: Vec<(i64, i64)> =
        v["changes"].as_array().expect("a zone's changes").iter().map(|c| (c[0].as_i64().expect("from"), c[1].as_i64().expect("offset"))).collect();
    move |ms| changes.iter().rev().find(|(from, _)| ms >= *from).map(|(_, off)| *off).unwrap_or(before)
}

/// EACH REMINDER IS DUE AS THE FIXTURE SAYS: from its time until the event starts (five minutes for
/// one at the start), all-day events from their local midnight, repeats in the reader's own calendar
/// across a daylight-saving change, never for an event called off. Seen red with `is_due` ending at
/// the start for a reminder at the start too (`now < start`): "at the start: due from the start for
/// five minutes" found []; and with `start_of` taking an all-day event's midnight in UTC: "an
/// all-day event starts at local midnight" found [] at 07:00 UTC.
#[test]
fn each_reminder_is_due_as_the_fixture_says() {
    let f = fixture();
    let offset = zone(&f["zone"]);
    for case in f["due"].as_array().expect("due cases") {
        let name = case["name"].as_str().unwrap();
        let event: Event = serde_json::from_value(case["event"].clone()).expect("an event");
        let remind = case["remind"].as_u64().unwrap() as u32;
        let now = case["now"].as_i64().unwrap();
        let got: Vec<(u64, i64)> = due(&event.fields(), remind, now, &offset).iter().map(|o| (u64::from(o.n), start_of(o, &offset))).collect();
        let want: Vec<(u64, i64)> = case["due"].as_array().unwrap().iter().map(|p| (p[0].as_u64().unwrap(), p[1].as_i64().unwrap())).collect();
        assert_eq!(got, want, "{name}");
    }
}

/// THE TWO LISTS ARE READ STRICTLY, AS THE FIXTURE SAYS: exactly their keys, the calendar and the
/// event in their one spelling, whole numbers however written, one bad item refusing its list. Seen
/// red with `Rang::from_json` reading `n` with `as_u64` (the desktop's old way): "a whole number
/// written 2.0 reads as 2" found [], where the website reads 2.
#[test]
fn the_lists_are_read_strictly_as_the_fixture_says() {
    let f = fixture();
    for case in f["rang"].as_array().expect("rang cases") {
        let v: Value = serde_json::from_str(case["json"].as_str().unwrap()).expect("the text parses");
        let got: Vec<Value> = read_rang(Some(&v)).iter().map(Rang::to_json).collect();
        assert_eq!(Value::Array(got), case["read"], "{}", case["name"]);
    }
    for case in f["choices"].as_array().expect("choice cases") {
        let v: Value = serde_json::from_str(case["json"].as_str().unwrap()).expect("the text parses");
        let got: Vec<Value> = read_choices(Some(&v)).iter().map(Choice::to_json).collect();
        assert_eq!(Value::Array(got), case["read"], "{}", case["name"]);
    }
    for case in f["defaults"].as_array().expect("default cases") {
        let v: Value = serde_json::from_str(case["json"].as_str().unwrap()).expect("the text parses");
        assert_eq!(read_default(v.get("org_remind_default")).map(u64::from), case["read"].as_u64(), "{}", case["name"]);
    }
    assert!(read_rang(None).is_empty() && read_choices(None).is_empty(), "absent is none");
    let one = json!({ "cal": "mine", "event": "a".repeat(32), "n": 0, "start": 1 });
    assert_eq!(read_rang(Some(&Value::Array(vec![one.clone(); RANG_MAX]))).len(), RANG_MAX, "the most a list holds");
    assert!(read_rang(Some(&Value::Array(vec![one; RANG_MAX + 1]))).is_empty(), "one past it refuses the list");
}

/// A CHOICE IS KEPT ONCE PER EVENT, AND WHAT RANG IS FORGOTTEN A DAY ON: setting a choice replaces
/// the one kept for that event (none is a choice too, and differs from no choice kept); what rang
/// more than a day ago goes. Seen red with `set_choice` pushing without taking the old one out (the
/// test failed; that run kept only its name).
#[test]
fn a_choice_is_kept_once_per_event_and_what_rang_is_forgotten_a_day_on() {
    let org = "1".repeat(64);
    let ev = "c".repeat(32);
    let mut choices = Vec::new();
    assert_eq!(choice_of(&choices, &org, &ev), None, "none kept: the default applies");
    assert!(set_choice(&mut choices, &org, &ev, Some(60)));
    assert!(set_choice(&mut choices, &org, &ev, None), "no reminder is a choice");
    assert!(!set_choice(&mut choices, &org, &ev, None), "the same choice again changes nothing");
    assert_eq!((choices.len(), choice_of(&choices, &org, &ev)), (1, Some(None)), "one kept for the event");
    assert!(!set_choice(&mut choices, MINE, &ev, Some(10)), "my own events keep theirs in the record");
    assert!(!set_choice(&mut choices, &org, &ev, Some(REMIND_MAX + 1)), "past four weeks");

    let now = 10 * DAY_MS;
    let r = |start: i64| Rang { cal: MINE.into(), event: ev.clone(), n: 0, start: start as u64 };
    let mut rang = vec![r(now - DAY_MS - 1), r(now - DAY_MS), r(now + 60_000)];
    assert!(prune(&mut rang, now));
    assert_eq!(rang, vec![r(now - DAY_MS), r(now + 60_000)], "only what started over a day ago goes");
    assert!(!prune(&mut rang, now));
}

/// A REMINDER'S CLOCK IS THE READER'S: 10:00 in California for 18:00 UTC in December, 09:00 in
/// March after the change. Seen red with the offset left out: "18:00".
#[test]
fn a_reminders_clock_is_the_readers() {
    let f = fixture();
    let offset = zone(&f["zone"]);
    assert_eq!(clock(1_797_703_200_000, &offset), "10:00");
    assert_eq!(clock(1_773_072_000_000, &offset), "09:00");
}
