//! An organisation's chat (rung 3g, docs/design/organisations.md section 8c.2): the strict reader,
//! who lines are taken from, and how a device keeps them. Each seen red first, recorded at the test.
//! The website's twins are in scripts/tests/org-chat-web.test.js.

use super::*;
use crate::org::{build_entry, build_founding, fold, role_book_from_json, Act, Directory, Founding, MEMBER};
use crate::pq_crypto::DilithiumKeypair;

fn key(n: u8) -> DilithiumKeypair {
    DilithiumKeypair::from_seed(&[n; 32])
}

const T0: u64 = 1_800_000_000_000;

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
        let o = build_founding(owner, &Founding { name: "Cart crew".into(), about: String::new(), directory: Directory::Members, roles }, T0).unwrap();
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
    fn join(&mut self, by: &DilithiumKeypair, who: &DilithiumKeypair) {
        let inv = self.sign(by, Act::Invite { who: who.public_key(), role: MEMBER.into(), until: self.clock + 86_400_000 });
        self.sign(who, Act::Accept { invite: inv });
    }
}

fn line(id: u8, ts: u64, text: &str) -> Line {
    Line { id: hex::encode([id; 16]), ts, text: text.into(), re: None }
}

fn read(text: &str) -> Option<Vec<Line>> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap();
    read_list(Some(&v))
}

/// THE STRICT READER: a list in its one form reads; every other shape refuses the whole list, the
/// same in both apps (`say.reads` of scripts/tests/fixtures/org-note-v1.json holds the cases both
/// read; this holds the ones the fixture does not carry). A note's lines ride after its objects,
/// passes and answers and read back the same; a line made here meets the same rule.
///
/// Red first, 2026-12-14: with `Line::from_json` checking only that the value was an object (no
/// `exact_fields`), "a key too many refuses the list" failed (left Some([...]), right None).
#[test]
fn a_line_list_is_read_only_in_its_one_form() {
    let id = "ab".repeat(16);
    let good = format!(r#"[{{"id":"{id}","text":"Cans at nine","ts":1800000000000}}]"#);
    assert_eq!(read(&good), Some(vec![Line { id: id.clone(), ts: T0, text: "Cans at nine".into(), re: None }]));
    let with_re = format!(r#"[{{"id":"{id}","re":"{id}","text":"Yes","ts":1}}]"#);
    assert_eq!(read(&with_re).unwrap()[0].re.as_deref(), Some(id.as_str()), "an answer to a line names it");
    assert_eq!(read(&format!(r#"[{{"id":"{id}","text":"x","ts":1,"by":"me"}}]"#)), None, "a key too many refuses the list");
    assert_eq!(read(&format!(r#"[{{"id":"{id}","text":"","ts":1}}]"#)), None, "an empty line");
    assert_eq!(read(&format!(r#"[{{"id":"{id}","text":"a\u0007b","ts":1}}]"#)), None, "a control character");
    assert!(read(&format!(r#"[{{"id":"{id}","text":"two\nlines\tand a tab","ts":1}}]"#)).is_some(), "line breaks and tabs are words");
    let long = "é".repeat(TEXT_MAX);
    assert!(read(&format!(r#"[{{"id":"{id}","text":"{long}","ts":1}}]"#)).is_some(), "2,000 characters (4,000 bytes) read");
    assert_eq!(read(&format!(r#"[{{"id":"{id}","text":"{long}x","ts":1}}]"#)), None, "2,001 do not");
    assert_eq!(read(&format!(r#"[{{"id":"{id}","re":"nope","text":"x","ts":1}}]"#)), None, "an answer to no line id");
    let many: Vec<String> = (0..=NOTE_MAX).map(|n| format!(r#"{{"id":"{:032x}","text":"x","ts":1}}"#, n)).collect();
    assert_eq!(read(&format!("[{}]", many.join(","))), None, "more than 512 refuse the list");
    // Riding on a note, after what is there.
    let note = r#"[[hum:org:v1]]{"hum_org":1,"org":"o","objects":[],"rsvp":[]}"#;
    let lines = vec![line(1, 5, "hello \"you\""), Line { re: Some("cd".repeat(16)), ..line(2, 6, "and you") }];
    let with = with_lines(note, &lines);
    assert!(with.ends_with(r#""rsvp":[],"say":[{"id":"01010101010101010101010101010101","text":"hello \"you\"","ts":5},{"id":"02020202020202020202020202020202","re":"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd","text":"and you","ts":6}]}"#), "{with}");
    assert_eq!(of_note(&with), lines);
    assert_eq!(with_lines(note, &[]), note, "no lines, no list");
    // A line made here.
    assert_eq!(Line::new([7; 16], 9, "", None), Err("empty"));
    assert_eq!(Line::new([7; 16], 9, "ok", Some("x")), Err("re"));
    assert_eq!(Line::new([7; 16], 9, "ok", None).unwrap().id, "07".repeat(16));
}

/// TAKEN FROM MEMBERS AND MY OWN KEY ONLY: a member's line is kept; a stranger's, an invitee's who
/// has not joined, and a removed member's are dropped; my own other device's is kept whether or not
/// my copy folds.
///
/// Red first, 2026-12-14: with `take` keeping lines from any sender, "a stranger's line is dropped"
/// failed (left 1, right 0).
#[test]
fn lines_are_taken_from_members_and_my_own_key_only() {
    let (owner, member, invitee, stranger) = (key(1), key(2), key(3), key(4));
    let mut w = World::found(&owner);
    w.join(&owner, &member);
    w.sign(&owner, Act::Invite { who: invitee.public_key(), role: MEMBER.into(), until: w.clock + 86_400_000 });
    let st = w.state();
    let me = owner.public_key();
    let mut chat = Chat::default();
    assert_eq!(take(&mut chat, Some(&st), &me, &member.public_key(), &[line(1, 10, "hi")], 50).len(), 1, "a member's line is kept");
    assert_eq!(take(&mut chat, Some(&st), &me, &stranger.public_key(), &[line(2, 11, "buy now")], 50).len(), 0, "a stranger's line is dropped");
    assert_eq!(take(&mut chat, Some(&st), &me, &invitee.public_key(), &[line(3, 12, "early")], 50).len(), 0, "someone invited who has not joined");
    assert_eq!(take(&mut chat, None, &me, &me, &[line(4, 13, "from my phone")], 50).len(), 1, "my own other device's, my copy folding or not");
    w.sign(&owner, Act::Remove { who: member.public_key() });
    assert_eq!(take(&mut chat, Some(&w.state()), &me, &member.public_key(), &[line(5, 14, "still here?")], 50).len(), 0, "a removed member's");
    assert_eq!(chat.lines().iter().map(|k| k.line.text.as_str()).collect::<Vec<_>>(), vec!["hi", "from my phone"]);
    assert_eq!(chat.lines()[0].from, crate::did::did_for_pubkey(&member.public_key()), "kept under its sender's id");
    assert_eq!(chat.lines()[1].from, crate::did::did_for_pubkey(&me), "mine under mine");
}

/// KEPT ONCE, BY SENDER AND ID, IN ONE ORDER: a repeat changes nothing; another member using the same
/// id keeps their own line and hides nobody's; whatever order lines come in, every device lists them
/// by date, then sender and id; the kept shape reads back the same.
///
/// Red first, 2026-12-14: with `Chat::keep` keyed by the id alone, "another member's line with the
/// same id is kept too" failed.
#[test]
fn a_line_is_kept_once_by_sender_and_id_in_one_order() {
    let k = |from: &str, l: Line| Kept { from: from.into(), line: l, got: 1 };
    let (a, b) = ("did:hum:aaaa".to_string(), "did:hum:bbbb".to_string());
    let mut one = Chat::default();
    assert!(one.keep(k(&a, line(1, 30, "third"))));
    assert!(!one.keep(k(&a, line(1, 30, "third"))), "a repeat changes nothing");
    assert!(one.keep(k(&b, line(1, 10, "first"))), "another member's line with the same id is kept too");
    assert!(one.keep(k(&a, line(2, 20, "second"))));
    let mut other = Chat::default();
    for x in [k(&a, line(2, 20, "second")), k(&a, line(1, 30, "third")), k(&b, line(1, 10, "first"))] {
        other.keep(x);
    }
    let texts = |c: &Chat| c.lines().iter().map(|x| x.line.text.clone()).collect::<Vec<_>>();
    assert_eq!(texts(&one), vec!["first", "second", "third"]);
    assert_eq!(texts(&one), texts(&other), "the same order on every device");
    let rec = one.lines()[0].to_json("org1");
    assert_eq!(Kept::from_json(&rec), Some(("org1".to_string(), one.lines()[0].clone())));
    // A waiting delivery takes later lines once each, in the order written.
    let m = merged(&[line(1, 1, "a"), line(2, 2, "b")], &[line(2, 2, "b"), line(3, 3, "c")]);
    assert_eq!(m.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c"]);
}

/// THE FIXTURE'S READS (scripts/tests/fixtures/org-note-v1.json, `say.reads`): each list read as
/// recorded, as scripts/tests/org-chat-web.test.js reads it with the website's reader.
/// Red first, 2026-12-14, with the reader of the first test's red line (no `exact_fields`): "a key
/// too many" read otherwise than recorded.
#[test]
fn the_fixtures_line_lists_read_as_recorded() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-note-v1.json");
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let reads = fx["say"]["reads"].as_array().expect("the fixture's reads");
    assert!(reads.len() >= 10);
    for r in reads {
        let why = r["why"].as_str().unwrap();
        // A text this app's JSON reader refuses (an unpaired surrogate) is a refused list here.
        let v = serde_json::from_str::<serde_json::Value>(r["text"].as_str().expect("each case is a JSON text")).ok();
        let got = v.and_then(|v| read_list(Some(&v))).map(|l| l.iter().map(Line::to_json).collect::<Vec<_>>());
        let want = r["read"].as_array().cloned();
        assert_eq!(got, want, "\"{why}\" reads as recorded");
    }
}
