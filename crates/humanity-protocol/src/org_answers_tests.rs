//! Answers to an organisation's events (rung 3e, docs/design/organisations.md section 8c.2): the
//! strict reader, who answers are taken from, which one wins, and the counts and names. Each seen red
//! first, recorded at the test. The website's twins are in scripts/tests/org-answers-web.test.js.

use super::*;
use crate::org::{build_entry, build_founding, fold, role_book_from_json, Act, Directory, Founding, Listing, ADMIN, MEMBER};
use crate::pq_crypto::DilithiumKeypair;

fn key(n: u8) -> DilithiumKeypair {
    DilithiumKeypair::from_seed(&[n; 32])
}

const T0: u64 = 1_800_000_000_000;
const EVENT: &str = "e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1";

/// An organisation founded by `owner`, its objects, and a clock a second per change.
struct World {
    org: String,
    objects: Vec<crate::object::Object>,
    clock: u64,
}

impl World {
    fn found(owner: &DilithiumKeypair) -> World {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let roles = role_book_from_json(&std::fs::read_to_string(path).unwrap()).unwrap().roles;
        let o = build_founding(owner, &Founding { name: "Choir".into(), about: String::new(), directory: Directory::Members, roles }, T0).unwrap();
        World { org: o.object_id().unwrap().to_hex(), objects: vec![o], clock: T0 }
    }
    fn sign(&mut self, kp: &DilithiumKeypair, act: Act) -> String {
        let prev = self.state().heads;
        self.clock += 1000;
        let o = build_entry(kp, &self.org, &act, &prev, self.clock).unwrap();
        let id = o.object_id().unwrap().to_hex();
        self.objects.push(o);
        id
    }
    fn state(&self) -> OrgState {
        fold(&self.org, &self.objects, self.clock).unwrap()
    }
    fn join(&mut self, by: &DilithiumKeypair, who: &DilithiumKeypair, role: &str) {
        let inv = self.sign(by, Act::Invite { who: who.public_key(), role: role.into(), until: self.clock + 86_400_000 });
        self.sign(who, Act::Accept { invite: inv });
    }
}

fn rsvp(say: Say, at: u64) -> Rsvp {
    Rsvp { event: EVENT.into(), n: 0, say, at }
}

fn read(text: &str) -> Option<Vec<Rsvp>> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap();
    read_list(Some(&v))
}

/// THE STRICT READER: a list in its one form reads; every other shape refuses the whole list, the
/// same in both apps (`answers.reads` of scripts/tests/fixtures/org-note-v1.json holds the cases both
/// read; this holds the ones the fixture does not carry). A note's answers ride after its objects and
/// passes and read back the same.
///
/// Red first, 2026-12-13: with the key count left out of `Rsvp::from_json` (any other key allowed),
/// "an extra key refuses the list" failed; with `NOTE_MAX` not checked, "513 answers refuse the
/// list" failed; with `n` read as an integer only, "a whole number however written" failed.
#[test]
fn an_answer_list_is_read_only_in_its_one_form() {
    let good = r#"[{"at":1800000000000,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2,"say":"maybe"}]"#;
    // The one answer, without the list's brackets.
    let good_item = good.strip_prefix('[').and_then(|x| x.strip_suffix(']')).unwrap();
    assert_eq!(read(good), Some(vec![Rsvp { event: EVENT.into(), n: 2, say: Say::Maybe, at: 1_800_000_000_000 }]));
    assert_eq!(read_list(None), None, "no list, no answers");
    let one = |item: &str| read(&format!("[{item}]"));
    assert!(one(r#"{"at":1.8e12,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2.0,"say":"no"}"#).is_some(), "a whole number however written");
    for (why, item) in [
        ("an extra key refuses the list", r#"{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no","why":"x"}"#),
        ("a missing key", r#"{"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}"#),
        ("an upper-case id", r#"{"at":1,"event":"E1E1E1E1E1E1E1E1E1E1E1E1E1E1E1E1","n":0,"say":"no"}"#),
        ("a short id", r#"{"at":1,"event":"e1e1","n":0,"say":"no"}"#),
        ("a word in another case", r#"{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"Yes"}"#),
        ("an occurrence that is not whole", r#"{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":1.5,"say":"no"}"#),
        ("a negative time", r#"{"at":-1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}"#),
        ("a time past 2^53 - 1", r#"{"at":9007199254740992,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}"#),
        ("a time as text", r#"{"at":"1","event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}"#),
        ("an item that is a list", r#"["e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1",0,"no",1]"#),
    ] {
        assert_eq!(one(item), None, "{why}");
        assert_eq!(read(&format!("[{good_item},{item}]")), None, "{why}, beside a good one");
    }
    assert_eq!(read(r#"{"at":1}"#), None, "a list that is not a list");
    let many = format!("[{}]", vec![good_item; NOTE_MAX + 1].join(","));
    assert_eq!(read(&many), None, "513 answers refuse the list");
    let most = format!("[{}]", vec![good_item; NOTE_MAX].join(","));
    assert_eq!(read(&most).map(|l| l.len()), Some(NOTE_MAX), "512 read");

    // Riding in a note: after the objects and the passes, read back the same.
    let note = r#"[[hum:org:v1]]{"hum_org":1,"org":"ab","objects":[],"passes":[{"pass":"p"}]}"#;
    let answers = vec![rsvp(Say::Yes, 5), Rsvp { event: "ab".repeat(16), n: 3, say: Say::No, at: 6 }];
    let text = with_answers(note, &answers);
    assert!(text.ends_with(r#""passes":[{"pass":"p"}],"rsvp":[{"at":5,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"yes"},{"at":6,"event":"abababababababababababababababab","n":3,"say":"no"}]}"#), "{text}");
    assert_eq!(of_note(&text), answers);
    assert_eq!(of_note(note), vec![], "a note with none");
    assert_eq!(with_answers(note, &[]), note, "nothing added for none");
}

/// THE LARGER `at` WINS, whatever order the answers come in; on the same `at` the larger word, so two
/// devices given the same answers in other orders keep the same; a later answer in a waiting outbox
/// item takes the earlier one's place.
///
/// Red first, 2026-12-13: with `beats` comparing only `at` (a tie keeping what came first), "the same
/// answers in any order keep the same" failed for the tie.
#[test]
fn the_larger_at_wins_whatever_the_order() {
    let answers = [rsvp(Say::Yes, 10), rsvp(Say::No, 30), rsvp(Say::Maybe, 20), rsvp(Say::Maybe, 30)];
    let mut kept = Vec::new();
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1]] {
        let mut book = Book::default();
        for i in order {
            book.keep("did:hum:a", &answers[i]);
        }
        kept.push(book.of("did:hum:a", EVENT, 0));
    }
    assert!(kept.iter().all(|k| *k == Some((Say::No, 30))), "the same answers in any order keep the same: {kept:?}");
    let mut book = Book::default();
    assert!(book.keep("did:hum:a", &rsvp(Say::Yes, 10)));
    assert!(!book.keep("did:hum:a", &rsvp(Say::No, 9)), "an older answer changes nothing");
    assert!(!book.keep("did:hum:a", &rsvp(Say::Yes, 10)), "a repeat changes nothing");
    assert_eq!(merged(&[rsvp(Say::Yes, 10)], &[rsvp(Say::Maybe, 11), Rsvp { n: 1, ..rsvp(Say::No, 1) }]), vec![rsvp(Say::Maybe, 11), Rsvp { n: 1, ..rsvp(Say::No, 1) }]);
}

/// TAKEN FROM MEMBERS AND MY OWN KEY ONLY: a current member's answers are taken; a stranger's and a
/// removed member's are dropped; my own key's are taken (my other devices) whether or not my copy
/// folds.
///
/// Red first, 2026-12-13: with `take` keeping answers from any key that signed the note, "a removed
/// member's answer is dropped" failed (left 1, right 0).
#[test]
fn answers_are_taken_from_members_and_my_own_key_only() {
    let (owner, bo, gone, stranger) = (key(1), key(2), key(3), key(4));
    let mut w = World::found(&owner);
    w.join(&owner, &bo, MEMBER);
    w.join(&owner, &gone, MEMBER);
    w.sign(&owner, Act::Remove { who: gone.public_key() });
    let st = w.state();
    let mut book = Book::default();
    let me = owner.public_key();
    assert_eq!(take(&mut book, Some(&st), &me, &bo.public_key(), &[rsvp(Say::Yes, 1)]), 1, "a member's answer is taken");
    assert_eq!(take(&mut book, Some(&st), &me, &gone.public_key(), &[rsvp(Say::Yes, 1)]), 0, "a removed member's answer is dropped");
    assert_eq!(take(&mut book, Some(&st), &me, &stranger.public_key(), &[rsvp(Say::Yes, 1)]), 0, "a stranger's answer is dropped");
    assert_eq!(take(&mut book, None, &me, &me, &[rsvp(Say::Maybe, 2)]), 1, "my own key's answer is taken");
    assert_eq!(book.of(&did_for_pubkey(&bo.public_key()), EVENT, 0), Some((Say::Yes, 1)));
    assert_eq!(book.of(&did_for_pubkey(&me), EVENT, 0), Some((Say::Maybe, 2)));
    assert_eq!(book.len(), 2, "nothing of the stranger's or the removed member's");
}

/// COUNTED AND NAMED BY THE DIRECTORY'S RULES: a member who keeps their listing to organisers is
/// counted, not named, to an ordinary member and named to an organiser; a removed member's earlier
/// answer no longer counts; with the directory for organisers only, an ordinary member sees counts
/// and no names.
///
/// Red first, 2026-12-13: with `tally` naming every member (`st.names` not asked), "the shy member is
/// counted, not named, to a member" failed.
#[test]
fn an_organisers_only_member_is_counted_not_named() {
    let (owner, admin, bo, shy, gone) = (key(1), key(2), key(3), key(4), key(5));
    let mut w = World::found(&owner);
    w.join(&owner, &admin, ADMIN);
    w.join(&owner, &bo, MEMBER);
    w.join(&owner, &shy, MEMBER);
    w.join(&owner, &gone, MEMBER);
    w.sign(&bo, Act::Listing { name: "Bo".into(), level: Listing::Members });
    w.sign(&shy, Act::Listing { name: "Shy".into(), level: Listing::Organisers });
    let mut book = Book::default();
    for (k, say) in [(&bo, Say::Yes), (&shy, Say::Yes), (&admin, Say::Maybe), (&gone, Say::No)] {
        book.keep(&did_for_pubkey(&k.public_key()), &rsvp(say, 1));
    }
    w.sign(&owner, Act::Remove { who: gone.public_key() });
    let st = w.state();
    let names = |t: &Tally| -> Vec<String> {
        let mut v: Vec<String> = t.who.iter().map(|(_, s)| match s {
            Shown::Named { name, did, .. } => name.clone().unwrap_or_else(|| did.clone()),
            Shown::Private => "a member".into(),
        }).collect();
        v.sort();
        v
    };
    let as_bo = tally(&st, &book, EVENT, 0, &bo.public_key());
    assert_eq!((as_bo.yes, as_bo.maybe, as_bo.no), (2, 1, 0), "the removed member's answer no longer counts");
    assert_eq!(names(&as_bo), vec!["Bo".to_string(), "a member".into(), did_for_pubkey(&admin.public_key())], "the shy member is counted, not named, to a member");
    let as_admin = tally(&st, &book, EVENT, 0, &admin.public_key());
    assert!(names(&as_admin).contains(&"Shy".to_string()), "an organiser sees the name");
    assert_eq!(tally(&st, &book, EVENT, 1, &bo.public_key()), Tally::default(), "another occurrence has none");

    w.sign(&owner, Act::Settings { name: None, about: None, directory: Some(Directory::Organisers) });
    let st = w.state();
    let hidden = tally(&st, &book, EVENT, 0, &bo.public_key());
    assert_eq!((hidden.yes, hidden.maybe), (2, 1), "still counted");
    assert!(hidden.who.iter().all(|(_, s)| *s == Shown::Private), "a member who may not read the directory names nobody");
}

/// RIDING ON THE PASS NOTE: the answers that go to a newcomer are mine to occurrences not ended (a
/// weekly event three weeks in: its fourth occurrence on), none to an event called off, none to one my
/// copy does not hold, none to one that is over.
///
/// Red first, 2026-12-13: with `coming` taking every answer to an event my copy holds (no
/// `first_open` asked), "answers to occurrences that are over stay behind" failed.
#[test]
fn only_answers_to_what_is_not_over_ride_to_a_newcomer() {
    use crate::calendar::Repeat;
    use crate::org::OrgEvent;
    let owner = key(1);
    let mut w = World::found(&owner);
    let ev = |id: &str, day: &str, repeat: Option<Repeat>, cancelled: bool| OrgEvent {
        id: id.repeat(16),
        title: "Choir".into(),
        day: Some(day.into()),
        last_day: None,
        at: None,
        until: None,
        repeat,
        repeat_until: None,
        place: None,
        details: None,
        color: None,
        cancelled,
    };
    w.sign(&owner, Act::Event { event: ev("a1", "2027-01-02", Some(Repeat::Weekly), false) });
    w.sign(&owner, Act::Event { event: ev("b2", "2027-01-02", Some(Repeat::Weekly), true) });
    w.sign(&owner, Act::Event { event: ev("c3", "2026-12-01", None, false) });
    let st = w.state();
    let me = did_for_pubkey(&owner.public_key());
    let mut book = Book::default();
    for (event, n) in [("a1", 0), ("a1", 2), ("a1", 3), ("a1", 9), ("b2", 5), ("c3", 0), ("d4", 0)] {
        book.keep(&me, &Rsvp { event: event.repeat(16), n, say: Say::Yes, at: 1 });
    }
    book.keep("did:hum:someone-else", &Rsvp { event: "a1".repeat(16), n: 4, say: Say::Yes, at: 1 });
    // Noon UTC on Sunday 24 January 2027: Saturdays the 2nd, 9th, 16th and 23rd (occurrences 0 to 3)
    // are over; the 30th (occurrence 4) is next.
    let utc = |_ms: i64| 0;
    let now = crate::calendar::days_from_civil(2027, 1, 24) * 86_400_000 + 12 * 3_600_000;
    assert_eq!(first_open(&st.events[&"a1".repeat(16)].event, now, &utc), Some(4));
    let got: Vec<(String, u64)> = coming(&st, &book, &me, now, &utc).into_iter().map(|r| (r.event.chars().take(2).collect(), r.n)).collect();
    assert_eq!(got, vec![("a1".to_string(), 9)], "answers to occurrences that are over stay behind, and to an event called off, over, or not held");
    // On the day of occurrence 3 (Saturday the 23rd), it is not over yet.
    let sat = crate::calendar::days_from_civil(2027, 1, 23) * 86_400_000 + 12 * 3_600_000;
    let got: Vec<u64> = coming(&st, &book, &me, sat, &utc).into_iter().map(|r| r.n).collect();
    assert_eq!(got, vec![3, 9]);
}

/// AT MOST 512 KEPT PER MEMBER, the oldest dropped first, and the kept shape reads back the same.
///
/// Red first, 2026-12-13: with the pruning left out of `keep`, "513 answers keep 512" failed.
#[test]
fn a_member_keeps_at_most_512_answers_and_the_book_reads_back() {
    let mut book = Book::default();
    for n in 0..=PER_MEMBER_MAX as u64 {
        book.keep("did:hum:a", &Rsvp { event: EVENT.into(), n, say: Say::Yes, at: 100 + n });
    }
    book.keep("did:hum:b", &rsvp(Say::No, 1));
    assert_eq!(book.answers_of("did:hum:a").len(), PER_MEMBER_MAX, "513 answers keep 512");
    assert_eq!(book.of("did:hum:a", EVENT, 0), None, "the oldest went");
    assert!(book.of("did:hum:b", EVENT, 0).is_some(), "another member's are not touched");
    assert_eq!(Book::from_json(&book.to_json()), book);
}

/// THE FIXTURE'S READS (scripts/tests/fixtures/org-note-v1.json, `answers.reads`): each list read as
/// recorded, as scripts/tests/org-answers-web.test.js reads it with the website's reader.
///
/// Red first, 2026-12-13: with `n` read as an integer only in `Rsvp::from_json` (`json_uint`'s
/// whole-float branch skipped), "n and at written with a point" read as refused; with the key count
/// unchecked, "a key too many" read as taken.
#[test]
fn the_fixtures_answer_lists_read_as_recorded() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-note-v1.json");
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let reads = fx["answers"]["reads"].as_array().expect("the fixture's reads");
    assert!(reads.len() >= 8);
    for r in reads {
        // Each case is the list's JSON text, read here as a note's text is (a repeated key: the last).
        let v: serde_json::Value = serde_json::from_str(r["text"].as_str().expect("each case is a JSON text")).expect("the case reads as JSON");
        let got = read_list(Some(&v)).map(|l| serde_json::Value::Array(l.iter().map(Rsvp::to_json).collect()));
        let want = if r["read"].is_null() { None } else { Some(r["read"].clone()) };
        assert_eq!(got, want, "{}", r["why"]);
    }
}
