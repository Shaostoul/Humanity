// Child of gui/calendar_mine.rs (#[path]): my own events kept on this device. Every test works in a
// folder of its own under the temp directory, never the person's data folder.
//
// Red first, 2026-12-10, by deliberate breaks of calendar_mine.rs (compiled and run, then put back):
// written at each test.

use super::*;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = std::env::temp_dir().join(format!("hum-calendar-{tag}-{nanos}"));
    std::fs::create_dir_all(&d).expect("a test folder");
    d
}

fn unlocked(seed: u8, key: &str) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![seed; 32]);
    s.profile.profile_public_key = key.to_string();
    s
}

fn event(id: char, title: &str, day: &str) -> Event {
    let mut e = Event::gone(&id.to_string().repeat(32), 0);
    e.deleted = false;
    e.title = title.into();
    e.day = Some(day.into());
    e
}

const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/calendar-event-v1.json"));

/// AN EVENT SURVIVES A RESTART, and the file holds none of it in plain sight. Seen red with
/// `save_if_changed_at` answering Written without writing: "the file was written" found no file.
#[test]
fn an_event_survives_a_restart() {
    let dir = temp_dir("restart");
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    assert!(ready(&a), "ready once the file is read");
    let mut harvest = event('a', "Harvest lettuce", "2026-06-21");
    harvest.place = "Tower B".into();
    harvest.details = "Outer leaves first.\nThe hearts keep growing.".into();
    harvest.color = Some("#50b450".into());
    harvest.remind = Some(60);
    a.tools.calendar.save_event(harvest.clone(), 1_000).expect("kept");
    a.tools.calendar.save_event(event('b', "Volunteer", "2026-06-23"), 1_001).expect("kept");
    a.tools.calendar.delete(&"b".repeat(32), 1_002);
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written);
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Nothing, "an unchanged list writes nothing");

    let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
    let shown = String::from_utf8_lossy(&raw);
    assert!(!shown.contains("Harvest") && !shown.contains("Tower") && !shown.contains("Volunteer"), "the file is encrypted");

    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!(b.tools.calendar.problem, None);
    let back: Vec<&Event> = b.tools.calendar.events().collect();
    harvest.updated_at = 1_000;
    assert_eq!(back, vec![&harvest], "the event comes back whole after a restart");
    assert_eq!(b.tools.calendar.records().len(), 2, "and the deletion's marker with it");
    assert!(b.tools.calendar.records()[1].deleted && b.tools.calendar.records()[1].title.is_empty(), "a marker keeps no words");
    let _ = std::fs::remove_dir_all(&dir);
}

/// AN UNREADABLE FILE IS SET ASIDE, NEVER WRITTEN OVER: one another seed sealed, or damaged, is
/// renamed aside whole and the list starts empty; one that cannot be read at all stops every save.
/// Seen red with `sealed_file::read_json`'s error taken as an empty start (`Err(_) => (Vec::new(),
/// None)`): "set aside: None", and the next save wrote over the damaged file.
#[test]
fn an_unreadable_file_is_set_aside_and_never_written_over() {
    let dir = temp_dir("aside");
    // Locked: nothing read or written.
    let mut locked = GuiState::default();
    locked.profile.profile_public_key = "abc123".into();
    sync_at(&mut locked, &dir);
    assert!(!ready(&locked), "locked is never ready");
    assert_eq!(save_if_changed_at(&mut locked, &dir), Save::Nothing);

    let path = path_in(&dir, "abc123");
    std::fs::write(&path, b"twelve bytes and then some that are not a sealed file").expect("a damaged file");
    let mut a = unlocked(1, "abc123");
    sync_at(&mut a, &dir);
    let Some(Problem::KeptAside(aside)) = a.tools.calendar.problem.clone() else { panic!("set aside: {:?}", a.tools.calendar.problem) };
    assert_eq!(std::fs::read(&aside).expect("the copy is there"), b"twelve bytes and then some that are not a sealed file", "kept whole");
    assert!(!path.exists(), "renamed, not copied");
    assert_eq!(a.tools.calendar.events().count(), 0, "the list starts empty");
    a.tools.calendar.save_event(event('c', "New start", "2026-07-01"), 5).expect("kept");
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written, "a new file beside the copy");
    assert_eq!(std::fs::read(&aside).expect("still there"), b"twelve bytes and then some that are not a sealed file", "the copy is untouched");

    // A file sealed under another seed is set aside the same way.
    let mut other = unlocked(2, "abc123");
    sync_at(&mut other, &dir);
    assert!(matches!(other.tools.calendar.problem, Some(Problem::KeptAside(_))), "another seed's file is set aside");

    // A folder where the file should be cannot be read: nothing is saved over it this session.
    let blocked = path_in(&dir, "def456");
    std::fs::create_dir_all(&blocked).expect("a folder in the file's place");
    let mut c = unlocked(3, "def456");
    sync_at(&mut c, &dir);
    assert!(matches!(c.tools.calendar.problem, Some(Problem::Unreadable(_))), "unreadable: {:?}", c.tools.calendar.problem);
    c.tools.calendar.save_event(event('d', "Typed anyway", "2026-07-02"), 6).expect("kept in memory");
    assert_eq!(save_if_changed_at(&mut c, &dir), Save::Nothing, "never saved over");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A restored recovery phrase is someone else: their own file, not the last person's.
#[test]
fn another_identity_reads_its_own_file() {
    let dir = temp_dir("switch");
    let mut s = unlocked(3, "aaa");
    sync_at(&mut s, &dir);
    s.tools.calendar.save_event(event('e', "Ann's dentist", "2026-08-01"), 9).expect("kept");
    save_if_changed_at(&mut s, &dir);
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[4u8; 32]);
    s.profile.profile_public_key = "bbb".into();
    assert!(!ready(&s), "not ready for the new identity until its file is read");
    sync_at(&mut s, &dir);
    assert_eq!(s.tools.calendar.events().count(), 0, "Bob does not see Ann's events");
    let _ = std::fs::remove_dir_all(&dir);
}

/// THE SAME BYTES AS THE WEBSITE: the file's text for the fixture's records is the fixture's body,
/// which web/shared/calendar-mine.js seals too; and a record that breaks a rule inside a file that
/// opens is dropped, the rest kept.
#[test]
fn the_file_holds_the_websites_bytes() {
    let f: serde_json::Value = serde_json::from_str(FIXTURE).expect("the fixture reads");
    let records: Vec<Event> = serde_json::from_value(f["records"].clone()).expect("records");
    assert_eq!(body_text(&records, Lists::default()), f["body"].as_str().expect("the body"));

    let dir = temp_dir("mixed");
    let s = unlocked(8, "fff");
    let key = sealed_file::key(FILE_KEY_DOMAIN, &[8u8; 32]);
    let text = r#"{"v":1,"events":[{"id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","title":"Kept","day":"2026-01-01","updated_at":3},{"id":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","title":"","day":"2026-01-01"},{"id":"cccccccccccccccccccccccccccccccc","title":"x","at":"soon"}]}"#;
    sealed_file::write(&path_in(&dir, "fff"), &key, text.as_bytes()).expect("written");
    let mut s = s;
    sync_at(&mut s, &dir);
    assert_eq!(s.tools.calendar.problem, None, "the file opened");
    assert_eq!(s.tools.calendar.events().map(|e| e.title.as_str()).collect::<Vec<_>>(), vec!["Kept"], "only the record that keeps the rules");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Changes made here are stamped after what they change, a deleted event stays deleted, and the
/// merge takes a later version from elsewhere and never an older one.
#[test]
fn changes_are_stamped_and_merged() {
    let mut k = Keep::in_memory_for("me", Vec::new());
    let id = "a".repeat(32);
    k.save_event(event('a', "Seeds", "2026-03-01"), 100).expect("kept");
    k.save_event(event('a', "Seeds and soil", "2026-03-01"), 50).expect("a slow clock");
    assert_eq!(k.get(&id).map(|e| (e.title.as_str(), e.updated_at)), Some(("Seeds and soil", 101)), "stamped just after what it changed");
    let mut too_long = event('a', &"x".repeat(121), "2026-03-01");
    too_long.place = String::new();
    assert_eq!(k.save_event(too_long, 200), Err(Invalid::Title), "refused, nothing changes");
    assert_eq!(k.get(&id).map(|e| e.updated_at), Some(101));

    let mut older = event('a', "Old words", "2026-03-01");
    older.updated_at = 90;
    assert!(!k.apply(vec![older]), "an older version changes nothing");
    let mut newer = event('a', "From my phone", "2026-03-02");
    newer.updated_at = 300;
    assert!(k.apply(vec![newer]), "a later one replaces it");
    assert!(k.delete(&id, 10), "deleted");
    assert_eq!(k.records()[0].updated_at, 301, "the deletion is stamped after the version it deletes");
    assert!(k.get(&id).is_none());
    assert_eq!(k.save_event(event('a', "Back?", "2026-03-01"), 400), Err(Invalid::Id), "a deleted event is not brought back by an edit");
    let mut same_time = event('a', "Zebra", "2026-03-01");
    same_time.updated_at = 301;
    assert!(!k.apply(vec![same_time]), "at the same time the deletion wins");
}

/// THE TICKS ARE KEPT WITH MY EVENTS (rung 3d): a calendar ticked off stays off after a restart,
/// sealed in the same file (`hidden`), written only when it changes, and anything that is not a
/// calendar's id is never kept. Seen red with `body_text` writing `hidden: &[]` (the tick was not
/// saved): "a tick is a change" found Nothing written.
#[test]
fn the_ticks_are_kept_with_my_events() {
    let dir = temp_dir("ticks");
    let org = "c".repeat(64);
    let mut a = unlocked(7, "abc123");
    sync_at(&mut a, &dir);
    assert!(a.tools.calendar.shows(&org) && a.tools.calendar.shows(MINE), "every calendar shows at first");
    a.tools.calendar.set_shown(&org, false);
    a.tools.calendar.set_shown("not a calendar", false);
    a.tools.calendar.set_shown(MINE, false);
    a.tools.calendar.set_shown(MINE, true);
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written, "a tick is a change");
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Nothing);
    let raw = std::fs::read(path_in(&dir, "abc123")).expect("the file was written");
    assert!(!String::from_utf8_lossy(&raw).contains(&org), "sealed like the events");

    let mut b = unlocked(7, "abc123");
    sync_at(&mut b, &dir);
    assert!(!b.tools.calendar.shows(&org), "still ticked off after a restart");
    assert!(b.tools.calendar.shows(MINE) && b.tools.calendar.shows("not a calendar"), "only a calendar's id is kept");
    b.tools.calendar.set_shown(&org, true);
    assert_eq!(save_if_changed_at(&mut b, &dir), Save::Written);
    let mut c = unlocked(7, "abc123");
    sync_at(&mut c, &dir);
    assert!(c.tools.calendar.shows(&org), "ticked on again");
    assert_eq!(body_text(c.tools.calendar.records(), Lists::default()), c.tools.calendar.last.clone().unwrap_or_default(), "with nothing ticked off, the body is the fixture's shape");
    let _ = std::fs::remove_dir_all(&dir);
}

const REMIND_FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/calendar-remind-v1.json"));

/// THE REMINDER LISTS RIDE IN THE SEALED TEXT AS THE WEBSITE WRITES THEM (rung 3f): with events,
/// ticks, a choice and what rang, the body is the calendar-remind fixture's, byte for byte; a
/// choice survives a restart; and a list that does not read strictly is refused whole while the
/// events and the ticks are kept. Seen red 2026-12-14 with `BodyOut` writing `rang` before
/// `org_remind`: "the website's bytes", left ...\"rang\":[...],\"org_remind\":[...] against right
/// ...\"org_remind\":[...],\"rang\":[...].
#[test]
fn the_reminder_lists_ride_in_the_sealed_text_as_the_website_writes_them() {
    let f: serde_json::Value = serde_json::from_str(REMIND_FIXTURE).expect("the fixture reads");
    let parts = &f["body_parts"];
    let records: Vec<Event> = serde_json::from_value(parts["events"].clone()).expect("records");
    let hidden: Vec<String> = serde_json::from_value(parts["hidden"].clone()).expect("hidden");
    let choices = remind::read_choices(parts.get("org_remind"));
    let rang = remind::read_rang(parts.get("rang"));
    assert_eq!((choices.len(), rang.len()), (1, 1), "the fixture's lists read");
    assert_eq!(body_text(&records, Lists { hidden: &hidden, org_remind: &choices, rang: &rang, unsent: &[] }), f["body"].as_str().expect("the body"), "the website's bytes");

    let dir = temp_dir("remind");
    let org = "1".repeat(64);
    let mut a = unlocked(9, "abc123");
    sync_at(&mut a, &dir);
    assert_eq!(a.tools.calendar.org_remind(&org, &"c".repeat(32)), None, "no choice kept: the default applies");
    assert!(a.tools.calendar.set_org_remind(&org, &"c".repeat(32), Some(10)));
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written, "a choice is a change");
    let mut b = unlocked(9, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!(b.tools.calendar.org_remind(&org, &"c".repeat(32)), Some(Some(10)), "kept after a restart");

    // A file whose `rang` holds one item read otherwise: that list refused, the rest kept.
    let key = sealed_file::key(FILE_KEY_DOMAIN, &[9u8; 32]);
    let text = format!(
        r#"{{"v":1,"events":[{{"id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","title":"Kept","day":"2026-01-01","updated_at":3}}],"hidden":["{org}"],"org_remind":[{{"cal":"{org}","event":"cccccccccccccccccccccccccccccccc","remind":30}}],"rang":[{{"cal":"mine","event":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","n":0,"start":5}},{{"cal":"mine","event":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","n":0.5,"start":5}}]}}"#
    );
    sealed_file::write(&path_in(&dir, "abc123"), &key, text.as_bytes()).expect("written");
    let mut c = unlocked(9, "abc123");
    sync_at(&mut c, &dir);
    assert_eq!(c.tools.calendar.events().count(), 1, "the events kept");
    assert!(!c.tools.calendar.shows(&org), "the ticks kept");
    assert_eq!(c.tools.calendar.org_remind(&org, &"c".repeat(32)), Some(Some(30)), "the choices kept");
    assert!(!c.tools.calendar.has_rung(&Rang { cal: MINE.into(), event: "a".repeat(32), n: 0, start: 5 }), "the rang list refused whole");
    let _ = std::fs::remove_dir_all(&dir);
}

// ── Rung 3b: the note to myself that carries my events (2026-12-14) ───────────────────────────

const NOTE_FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/calendar-note-v1.json"));

fn note_fixture() -> serde_json::Value {
    serde_json::from_str(NOTE_FIXTURE).expect("the note fixture reads")
}

/// THE NOTE IS THE WEBSITE'S, BYTE FOR BYTE (scripts/tests/fixtures/calendar-note-v1.json, which
/// scripts/tests/calendar-notes-web.test.js holds the website to): the fixture's records make its
/// text and the text reads back to them; ten long events pack into the fixture's three notes, each
/// within 19,000 bytes of UTF-8; and the marker is the website's. Red lines: written at the end of
/// this block.
#[test]
fn the_calendar_note_is_the_shared_fixture() {
    let f = note_fixture();
    assert_eq!(f["marker"].as_str(), Some(CTL_CAL), "the marker is fixed (the website matches it)");
    assert_eq!(CTL_CAL, "[[hum:cal:v1]]");
    assert_eq!(f["note_text_max"].as_u64(), Some(crate::gui::mine_tasks::NOTE_TEXT_MAX as u64));
    let records: Vec<Event> = serde_json::from_value(f["records"].clone()).expect("records");
    assert_eq!(note_texts(&records), vec![f["text"].as_str().expect("the text").to_string()], "one note, the website's bytes");
    assert_eq!(parse_note(f["text"].as_str().unwrap()), records, "and it reads back whole");

    let big: Vec<Event> = serde_json::from_value(f["pack"]["records"].clone()).expect("the long records");
    let want: Vec<String> = serde_json::from_value(f["pack"]["texts"].clone()).expect("the packed texts");
    let texts = note_texts(&big);
    assert_eq!(texts, want, "packed as the website packs them, counted in bytes");
    assert!(texts.iter().all(|t| t.len() <= crate::gui::mine_tasks::NOTE_TEXT_MAX), "every note within the limit");
    assert_eq!(texts.iter().flat_map(|t| parse_note(t)).collect::<Vec<_>>(), big, "every record carried once, in order");

    assert!(is_note("[[hum:cal:v1]]anything"), "a text starting with the marker is never a message");
    assert!(!is_note("I wrote [[hum:cal:v1]] in a message"));
}

/// NOTES READ AS THE SHARED FIXTURE SAYS, the same in both apps: each of its notes reads to exactly
/// its records (strict JSON, exactly `events`, each record exactly the event's fields with `id` and
/// `updated_at`, none null, then the record's rules).
#[test]
fn calendar_notes_read_as_the_shared_fixture_says() {
    let f = note_fixture();
    let notes = f["notes"].as_array().expect("notes");
    assert!(notes.len() >= 15, "the fixture's cases are all here");
    for n in notes {
        let got = serde_json::to_value(parse_note(n["text"].as_str().expect("a text"))).unwrap();
        assert_eq!(got, n["records"], "{}", n["name"].as_str().unwrap_or("?"));
    }
}

/// A CHANGE WAITS IN THE FILE UNTIL IT WENT: making or deleting an event marks its id unsent, the
/// sealed text carries the ids as the website writes them (the fixture's `body`), they survive a
/// restart and ask to be sent again, a merge from another device marks nothing, and `sent` clears
/// them.
#[test]
fn what_waits_to_go_is_kept_in_the_file() {
    let f = note_fixture();
    let parts = &f["body_parts"];
    let records: Vec<Event> = serde_json::from_value(parts["events"].clone()).expect("records");
    let unsent: Vec<String> = serde_json::from_value(parts["unsent"].clone()).expect("unsent");
    assert_eq!(body_text(&records, Lists { unsent: &unsent, ..Lists::default() }), f["body"].as_str().expect("the body"), "the website's bytes");

    let dir = temp_dir("unsent");
    let mut a = unlocked(6, "abc123");
    sync_at(&mut a, &dir);
    assert!(!a.tools.calendar.take_send_due(), "nothing waits at first");
    a.tools.calendar.save_event(event('a', "Seeds", "2026-03-01"), 100).expect("kept");
    a.tools.calendar.save_event(event('b', "Water", "2026-03-02"), 101).expect("kept");
    assert!(a.tools.calendar.delete(&"b".repeat(32), 102));
    assert_eq!(a.tools.calendar.unsent(), ["a".repeat(32), "b".repeat(32)], "each changed id waits once, oldest first");
    assert!(a.tools.calendar.take_send_due() && !a.tools.calendar.take_send_due(), "the next look tries once");
    let mut phone = event('c', "From my phone", "2026-03-03");
    phone.updated_at = 500;
    assert!(a.tools.calendar.apply(vec![phone]));
    assert_eq!(a.tools.calendar.unsent().len(), 2, "what came from another device is not sent back");
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written);

    let mut b = unlocked(6, "abc123");
    sync_at(&mut b, &dir);
    assert_eq!(b.tools.calendar.unsent(), ["a".repeat(32), "b".repeat(32)], "kept across a restart");
    assert!(b.tools.calendar.take_send_due(), "and tried again on the next look");
    b.tools.calendar.sent(&["a".repeat(32), "b".repeat(32)]);
    assert!(b.tools.calendar.unsent().is_empty());
    assert_eq!(save_if_changed_at(&mut b, &dir), Save::Written, "clearing them is a change");
    let mut c = unlocked(6, "abc123");
    sync_at(&mut c, &dir);
    assert!(c.tools.calendar.unsent().is_empty() && !c.tools.calendar.take_send_due(), "nothing waits after they went");
    let _ = std::fs::remove_dir_all(&dir);
}

// Red first for rung 3b, 2026-12-14: one compile with seven deliberate breaks, each tripping only
// its own test (the other 22 calendar tests passed), then put back and the files touched:
//  - note_texts writing each record pretty-printed: the_calendar_note_is_the_shared_fixture, "one
//    note, the website's bytes" (left: the record over several lines).
//  - parse_note without its "none written null" check: calendar_notes_read_as_the_shared_fixture_says,
//    "a field written null leaves its record out" (left: two records, right: one).
//  - BodyOut's "unsent" never written (#[serde(skip)]): what_waits_to_go_is_kept_in_the_file, "the
//    website's bytes" (left: no "unsent").
//  - the Calendar page's travel line drawn never: pages/calendar_tests.rs
//    the_page_says_my_events_travel_and_a_change_waits_to_go, "says so".
//  The three in engine/calendar_notes_tests.rs are written there.
