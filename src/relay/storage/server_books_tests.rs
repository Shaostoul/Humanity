//! Who may publish a server's books and what a new version is held to (server_books.rs), through the one
//! door every signed object comes in by. Two real relays: handlers/server_books_tests.rs. The numbers
//! and names are invented (scripts/tests/fixtures/server-books-v1.json).

use super::*;
use humanity_protocol::pq_crypto::DilithiumKeypair;
use humanity_protocol::server_books::{to_sign, Entry};

const DAY: u64 = 86_400_000;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

fn person(seed: u8) -> (DilithiumKeypair, String) {
    let k = DilithiumKeypair::from_seed(&[seed; 32]);
    let hex = hex::encode(k.public_key());
    (k, hex)
}

/// The fixture's books, with every day that has happened moved a year back: these tests publish at the
/// real clock's now, so the sample is right whenever they run.
fn sample() -> Books {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/server-books-v1.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut b: Books = serde_json::from_value(v["books"].clone()).unwrap();
    let back = |d: &mut String| {
        if let Some((_, rest)) = d.split_once('-') {
            *d = format!("2025-{rest}");
        }
    };
    for e in &mut b.entries {
        back(&mut e.date);
        back(&mut e.corrected);
    }
    for i in &mut b.items {
        back(&mut i.ended);
    }
    for h in &mut b.holdings {
        back(&mut h.as_of);
    }
    b
}

fn signed(b: &Books, at: u64, key: &DilithiumKeypair) -> Object {
    to_sign(b, at).unwrap().sign(key).unwrap()
}

fn why(r: Result<bool, rusqlite::Error>) -> String {
    r.expect_err("refused").to_string()
}

fn entries_of(db: &Storage) -> Option<usize> {
    db.server_books().unwrap().map(|o| read(&o).unwrap().0.entries.len())
}

/// ONLY THE OWNER PUBLISHES. An admin, a moderator, a member and a stranger are refused though each
/// signed the books correctly, and nothing is kept. The owner's are kept and served, byte for byte as
/// signed, and never enter the public store every object is listed from.
#[test]
fn only_the_owner_publishes_the_books() {
    let db = Storage::open_temp("books_owner_only");
    let (owner, owner_hex) = person(1);
    db.claim_owner(&owner_hex, 0).unwrap();
    for (seed, role) in [(2, "admin"), (3, "mod"), (4, "verified"), (5, "")] {
        let (key, hex) = person(seed);
        if !role.is_empty() {
            db.set_role(&hex, role).unwrap();
        }
        let said = why(db.put_signed_object(&signed(&sample(), now(), &key), None));
        assert!(said.contains(NOT_THE_OWNER), "{role}: {said}");
        assert!(db.server_books().unwrap().is_none(), "{role} published nothing");
    }
    let o = signed(&sample(), now(), &owner);
    assert!(db.put_signed_object(&o, None).unwrap());
    let served = db.server_books().unwrap().expect("served");
    assert_eq!((&served.payload, &served.signature), (&o.payload, &o.signature));
    assert!(served.verify_signature().is_ok(), "a reader's app can check it");
    let listed: i64 = db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM signed_objects", [], |r| r.get(0))).unwrap();
    assert_eq!(listed, 0, "not in the store that keeps everything for good");
}

/// A PUBLISHED LINE IS NEVER QUIETLY CHANGED. A version without a line, or with another amount in it, is
/// refused and the kept one stands; the same line marked with a date is kept, its old amount still
/// there. A version older than the kept one and one dated ahead are refused too, and the same version
/// twice is no news.
#[test]
fn a_published_line_stays_whatever_the_owners_app_sends() {
    let db = Storage::open_temp("books_lines_stay");
    let (owner, hex) = person(1);
    db.claim_owner(&hex, 0).unwrap();
    let first = sample();
    let t = now() - DAY;
    let v1 = signed(&first, t, &owner);
    assert!(db.put_signed_object(&v1, None).unwrap());
    assert!(!db.put_signed_object(&v1, None).unwrap(), "the same version again is no news, so it is not passed on twice");

    let mut gone = first.clone();
    gone.entries.retain(|e| e.id != "e-6");
    assert!(why(db.put_signed_object(&signed(&gone, t + 1, &owner), None)).contains("missing (entry e-6)"));
    let mut other = first.clone();
    other.entries[5].amount = "1".into();
    assert!(why(db.put_signed_object(&signed(&other, t + 1, &owner), None)).contains("changed (entry e-6)"));
    assert_eq!(db.server_books().unwrap().unwrap().signature, v1.signature, "the kept version stands");

    let mut marked = first.clone();
    marked.entries[5].corrected = humanity_protocol::calendar::date_string(day_of_ms(t));
    marked.entries[5].replaced_by = "e-10".into();
    marked.entries.push(Entry { id: "e-10".into(), amount: "1".into(), ..first.entries[5].clone() });
    assert!(db.put_signed_object(&signed(&marked, t + 2, &owner), None).unwrap());
    let kept = read(&db.server_books().unwrap().unwrap()).unwrap().0;
    assert_eq!((&kept.entries[5].amount, kept.entries[5].corrected.is_empty()), (&first.entries[5].amount, false));

    assert!(why(db.put_signed_object(&signed(&marked, t + 1, &owner), None)).contains("newer version"));
    assert!(why(db.put_signed_object(&signed(&marked, now() + 2 * CLOCK_AHEAD_MS, &owner), None)).contains("ahead of this server's clock"));
    let mut wrong = marked.clone();
    wrong.books[0].title = " ".into();
    assert!(why(db.put_signed_object(&signed(&wrong, t + 3, &owner), None)).contains("words (book running)"));
}

/// From a linked server: this owner's newer books are taken, and passed on (true); somebody else's, and
/// a version older than the kept one, go by with nothing kept and no fault logged.
#[test]
fn a_linked_servers_books_are_taken_only_when_they_are_this_owners() {
    let db = Storage::open_temp("books_linked");
    let (owner, hex) = person(1);
    db.claim_owner(&hex, 0).unwrap();
    let theirs = signed(&sample(), now(), &person(2).0);
    assert!(!db.put_signed_object(&theirs, Some("peer")).unwrap());
    assert!(db.server_books().unwrap().is_none());
    let t = now() - DAY;
    assert!(db.put_signed_object(&signed(&sample(), t, &owner), Some("peer")).unwrap());
    assert!(!db.put_signed_object(&signed(&Books::default(), t - 1, &owner), Some("peer")).unwrap(), "a server that is behind");
    assert_eq!(entries_of(&db), Some(sample().entries.len()));
    // A linked server cannot take a line out either, even with the owner's own signature.
    assert!(why(db.put_signed_object(&signed(&Books::default(), t + 1, &owner), Some("peer"))).contains("missing"));
}

/// When a server changes hands, the old owner's books are no longer its books, and the new owner starts
/// with none of the old lines to carry.
#[test]
fn a_server_that_changes_hands_starts_with_no_books() {
    let db = Storage::open_temp("books_handover");
    let ((old, old_hex), (new, new_hex)) = (person(1), person(2));
    db.claim_owner(&old_hex, 0).unwrap();
    assert!(db.put_signed_object(&signed(&sample(), now() - DAY, &old), None).unwrap());
    db.with_conn(|c| c.execute("DELETE FROM user_roles", [])).unwrap();
    db.claim_owner(&new_hex, 0).unwrap();
    assert!(db.server_books().unwrap().is_none(), "not the new owner's words");
    assert!(why(db.put_signed_object(&signed(&sample(), now(), &old), None)).contains(NOT_THE_OWNER));
    assert!(db.put_signed_object(&signed(&Books::default(), now(), &new), None).unwrap());
    assert_eq!(entries_of(&db), Some(0));
}

/// A DATABASE FROM BEFORE THE BOOKS OPENS (the BUG-046 class: the live file is older than every fresh
/// test database). It has the old `funding_figures` column and no `server_books` table: opening it adds
/// the table, the settings beside the old column still read and save, and the books are kept.
#[test]
fn a_database_from_before_the_books_opens_and_takes_them() {
    let path = humanity_core::test_temp::db("server_books_before");
    {
        let db = Storage::open(&path).expect("open");
        db.with_conn(|c| {
            c.execute_batch(
                "DROP TABLE server_books;
                 ALTER TABLE server_settings ADD COLUMN funding_figures TEXT NOT NULL DEFAULT '';
                 UPDATE server_settings SET funding_figures = '{\"channels\":[],\"costs\":[]}';",
            )
        })
        .expect("the shape of a file made before 2026-12-22");
    }
    let db = Storage::open(&path).expect("an old file opens");
    let mut s = db.get_server_settings().expect("the settings read");
    s.org_mail_ttl_days = 9;
    s.door_day_mib = 77;
    assert!(db.set_server_settings(&s, "an_admin").unwrap());
    let s = db.get_server_settings().unwrap();
    assert_eq!((s.org_mail_ttl_days, s.door_day_mib), (9, 77), "the two columns after the old one keep their own values");
    let (owner, hex) = person(1);
    db.claim_owner(&hex, 0).unwrap();
    assert!(db.server_books().unwrap().is_none());
    assert!(db.put_signed_object(&signed(&sample(), now(), &owner), None).unwrap());
    assert_eq!(entries_of(&db), Some(sample().entries.len()));
}
