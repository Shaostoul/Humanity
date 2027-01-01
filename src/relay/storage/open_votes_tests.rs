//! Open questions as the server keeps them (open_votes.rs): one person, one vote; the newest counts; what is decided
//! and what then opens; and the votes the door turns away.

use super::*;
use humanity_protocol::encoding::{cbor_int, cbor_map, cbor_text};
use humanity_protocol::object::ObjectBuilder;
use humanity_protocol::open_votes::Choice;
use humanity_protocol::pq_crypto::DilithiumKeypair;

const DAY: i64 = 86_400_000;

fn now() -> i64 {
    crate::relay::storage::now_millis() as i64
}

fn question(opens_after: &str, opens_on: &str) -> Question {
    let choice = |id: &str| Choice { id: id.into(), label: format!("The {id}"), ..Default::default() };
    Question { title: "Which look?".into(), body: "Because.".into(), choices: vec![choice("keep"), choice("paint")], opens_after: opens_after.into(), opens_on: opens_on.into(), ..Default::default() }
}

fn signed(who: &DilithiumKeypair, q: &Question) -> Object {
    let at = now() as u64;
    ObjectBuilder::new("proposal_v1").created_at(at).payload_cbor(&q.payload(at)).unwrap().sign(who).unwrap()
}

/// Signed by `who`, one of those who run the server, and stored; its id.
fn ask(db: &Storage, who: &DilithiumKeypair, q: &Question) -> String {
    db.set_role(&hex::encode(who.public_key()), "admin").unwrap();
    let o = signed(who, q);
    db.put_signed_object(&o, None).unwrap();
    o.object_id().unwrap().to_hex()
}

fn vote(who: &DilithiumKeypair, id: &str, choice: &str, at: i64) -> Object {
    let payload = cbor_map(vec![("choice", cbor_text(choice))]);
    ObjectBuilder::new("vote_v1").reference(id).created_at(at as u64).payload_cbor(&payload).unwrap().sign(who).unwrap()
}

fn member(db: &Storage, name: &str) -> DilithiumKeypair {
    let k = DilithiumKeypair::generate().unwrap();
    db.join_server(&hex::encode(k.public_key()), name).unwrap();
    k
}

fn counts(db: &Storage, id: &str) -> Vec<(String, u64)> {
    db.open_tally(id, "").unwrap().unwrap().choices.into_iter().map(|c| (c.id, c.people)).collect()
}

/// ONE PERSON, ONE VOTE: a newer vote takes the older one's place and both signed votes are kept; an older one, sent
/// again or for the first time, changes nothing; and everybody counts the same.
#[test]
fn one_person_has_one_vote_and_the_newest_counts() {
    let db = Storage::open_temp("open_one_vote");
    let (ann, bea) = (member(&db, "Ann"), member(&db, "Bea"));
    let id = ask(&db, &ann, &question("", ""));
    let t = now();
    let first = vote(&ann, &id, "paint", t - 2_000);
    db.put_signed_object(&first, None).unwrap();
    db.put_signed_object(&vote(&bea, &id, "paint", t - 2_000), None).unwrap();
    assert_eq!(counts(&db, &id), [("keep".into(), 0), ("paint".into(), 2)], "two newcomers nobody has vouched for count as two");

    db.put_signed_object(&vote(&ann, &id, "keep", t - 1_000), None).unwrap();
    assert_eq!(counts(&db, &id), [("keep".into(), 1), ("paint".into(), 1)], "Ann changed it");
    assert_eq!(db.count_signed_objects(Some("vote_v1")).unwrap(), 3, "her older vote is kept");

    db.put_signed_object(&first, None).unwrap();
    db.put_signed_object(&vote(&ann, &id, "paint", t - 5_000), None).unwrap();
    db.put_signed_object(&vote(&ann, &id, "paint", t - 1_000), None).unwrap();
    assert_eq!(counts(&db, &id), [("keep".into(), 1), ("paint".into(), 1)], "an older one never takes a newer one's place");
    assert_eq!(db.open_tally(&id, "").unwrap().unwrap().vote_count, 2, "two people, whatever they sent");
    let as_ann = db.open_tally(&id, &hex::encode(ann.public_key())).unwrap().unwrap();
    assert_eq!((as_ann.yours.as_str(), db.open_tally(&id, "").unwrap().unwrap().yours.as_str()), ("keep", ""), "whoever asks is told their own");
}

/// What may not count does not, and the door says why: no such answer, nobody who joined, a clock that is ahead.
#[test]
fn a_vote_that_would_not_count_is_turned_away_in_words() {
    let db = Storage::open_temp("open_refused");
    let ann = member(&db, "Ann");
    let stranger = DilithiumKeypair::generate().unwrap();
    let id = ask(&db, &ann, &question("", ""));
    let t = now();
    for (o, words) in [
        (vote(&ann, &id, "yes", t), "not one of the answers"),
        (vote(&stranger, &id, "keep", t), "Join this server"),
        (vote(&ann, &id, "keep", t + DAY), "clock is ahead"),
    ] {
        assert!(db.vote_refusal(&o, t).unwrap().contains(words), "{words}");
        db.put_signed_object(&o, None).unwrap();
    }
    assert_eq!(counts(&db, &id), [("keep".into(), 0), ("paint".into(), 0)], "nor by another way in");
    assert_eq!(db.vote_refusal(&vote(&ann, &id, "keep", t), t), None);
}

/// Ten people, thirty days: then it is decided, and the question that waited for it opens. Until then it can be read
/// and not voted on.
#[test]
fn the_second_question_opens_when_the_first_is_decided() {
    let db = Storage::open_temp("open_chain");
    let people: Vec<_> = (0..10).map(|i| member(&db, &format!("Person{i}"))).collect();
    let first = ask(&db, &people[0], &question("", ""));
    let second = ask(&db, &people[0], &question(&first, "paint"));
    let other = ask(&db, &people[0], &question(&first, "keep"));
    assert_eq!(ask_of_a_stranger(&db, &people[1], &first), None, "nobody hangs a question on somebody else's");

    let t = now();
    for (i, p) in people.iter().enumerate() {
        db.put_signed_object(&vote(p, &first, if i < 7 { "paint" } else { "keep" }, t), None).unwrap();
    }
    let waiting = db.get_proposal(&second).unwrap().unwrap();
    assert_eq!(waiting.opens_at, NO_END, "it waits");
    assert!(db.vote_refusal(&vote(&people[1], &second, "keep", t), t).unwrap().contains("not opened yet"));
    db.put_signed_object(&vote(&people[1], &second, "keep", t), None).unwrap();
    assert_eq!(counts(&db, &second)[0].1, 0);

    let since = db.open_tally(&first, "").unwrap().unwrap().led_since;
    db.settle_open_questions(since + 30 * DAY - 1).unwrap();
    assert_eq!(db.open_tally(&first, "").unwrap().unwrap().decided, None, "one millisecond short");
    db.settle_open_questions(since + 30 * DAY).unwrap();
    let s = db.open_tally(&first, "").unwrap().unwrap();
    assert_eq!((s.decided.as_deref(), s.decided_at), (Some("paint"), since + 30 * DAY));
    assert_eq!(db.get_proposal(&second).unwrap().unwrap().opens_at, since + 30 * DAY, "it has opened");
    assert_eq!(db.get_proposal(&other).unwrap().unwrap().opens_at, NO_END, "the one for the other answer has not");

    // One that is asked later, for what is decided already, is open at once.
    let late = ask(&db, &people[0], &question(&first, "paint"));
    assert!(db.get_proposal(&late).unwrap().unwrap().opens_at < NO_END);
}

/// It belongs to the server it was asked on: one that a linked server passes on is no vote here.
#[test]
fn a_question_asked_on_another_server_is_not_asked_here() {
    let db = Storage::open_temp("open_linked");
    let ann = member(&db, "Ann");
    db.set_role(&hex::encode(ann.public_key()), "admin").unwrap();
    let o = signed(&ann, &question("", ""));
    db.put_signed_object(&o, Some("https://linked.example")).unwrap();
    let id = o.object_id().unwrap().to_hex();
    assert!(db.open_tally(&id, "").unwrap().is_none() && db.get_proposal(&id).unwrap().is_none());
}

/// Only those who run the server open one, and the door says so.
#[test]
fn a_member_cannot_open_a_question_that_never_ends() {
    let db = Storage::open_temp("open_who");
    let ann = member(&db, "Ann");
    let o = signed(&ann, &question("", ""));
    assert!(db.vote_refusal(&o, now()).unwrap().contains("Only those who run this server"));
    db.put_signed_object(&o, None).unwrap();
    assert!(db.get_proposal(&o.object_id().unwrap().to_hex()).unwrap().is_none(), "nor by another way in");
    db.set_role(&hex::encode(ann.public_key()), "admin").unwrap();
    assert_eq!(db.vote_refusal(&signed(&ann, &question("", "")), now()), None);
}

fn ask_of_a_stranger(db: &Storage, who: &DilithiumKeypair, first: &str) -> Option<i64> {
    let id = ask(db, who, &question(first, "paint"));
    db.get_proposal(&id).unwrap().map(|p| p.opens_at)
}

/// Whoever erases their account takes every vote on an open question with them, the replaced ones too.
#[test]
fn erasing_an_account_takes_its_older_votes_too() {
    let db = Storage::open_temp("open_erase");
    let (ann, bea) = (member(&db, "Ann"), member(&db, "Bea"));
    let id = ask(&db, &bea, &question("", ""));
    let t = now();
    for (who, choice, at) in [(&ann, "paint", t - 3_000), (&ann, "keep", t - 2_000), (&bea, "paint", t - 1_000)] {
        db.put_signed_object(&vote(who, &id, choice, at), None).unwrap();
    }
    db.delete_account(&hex::encode(ann.public_key()), "Ann").unwrap();
    assert_eq!(db.count_signed_objects(Some("vote_v1")).unwrap(), 1, "only Bea's is left");
    db.settle_open_questions(now()).unwrap();
    let s = db.open_tally(&id, "").unwrap().unwrap();
    assert_eq!((s.vote_count, s.leader.as_deref()), (1, Some("paint")), "and the lead is worked out anew");
}

/// A vote on an ordinary proposal counts only while it is open (found 2027-01-01: one sent after the last day was
/// counted, and its sender told it was recorded). One that a linked server brings late counts by when it was signed.
#[test]
fn a_late_vote_does_not_count() {
    let db = Storage::open_temp("late_vote");
    let (ann, bea, cat) = (member(&db, "Ann"), member(&db, "Bea"), member(&db, "Cat"));
    let t = now();
    let payload = cbor_map(vec![
        ("proposal_type", cbor_text("local_rule")),
        ("scope", cbor_text("local")),
        ("title", cbor_text("A rule")),
        ("body", cbor_text("Its words")),
        ("opens_at", cbor_int((t - 2 * DAY) as u64)),
        ("closes_at", cbor_int((t - DAY) as u64)),
    ]);
    let p = ObjectBuilder::new("proposal_v1").created_at((t - 2 * DAY) as u64).payload_cbor(&payload).unwrap().sign(&ann).unwrap();
    db.put_signed_object(&p, None).unwrap();
    let id = p.object_id().unwrap().to_hex();
    let late = vote(&ann, &id, "yes", t);
    assert!(db.vote_refusal(&late, t).unwrap().contains("has closed"));
    db.put_signed_object(&late, None).unwrap();
    // Its date says it was in time, and it came straight here: the date is the voter's own claim.
    db.put_signed_object(&vote(&bea, &id, "yes", t - DAY - 1_000), None).unwrap();
    assert_eq!(db.tally_proposal(&id).unwrap().vote_count, 0);
    db.put_signed_object(&vote(&cat, &id, "yes", t - DAY - 1_000), Some("https://linked.example")).unwrap();
    assert_eq!(db.tally_proposal(&id).unwrap().vote_count, 1);
}
