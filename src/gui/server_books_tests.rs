// Child of gui/server_books.rs (#[path]): what an answer is taken for, the owner's copy and its file, and
// a whole round with a relay on loopback. Every file is in a folder of the test's own.

use super::*;
use crate::gui::pages::money::tests::sample;
use humanity_protocol::pq_crypto::DilithiumKeypair;
use humanity_protocol::server_books::Entry;

const AT: u64 = 1_797_940_800_000; // 22 December 2026

fn signed(books: &Books, at: u64) -> serde_json::Value {
    let o = to_sign(books, at).unwrap().sign(&DilithiumKeypair::from_seed(&[1; 32])).unwrap();
    serde_json::json!({ "books": object_to_json(&o) })
}

/// Only books whose signature and every line check are shown. One changed byte, one line too many, a
/// field nobody knows or an answer that is no answer is Refused, never figures; null is no books.
#[test]
fn only_books_that_check_are_shown() {
    let good = signed(&sample(), AT);
    let Shown::Here(p) = parse_answer(&good) else { panic!("the sample is shown") };
    assert_eq!((p.books, p.at, p.author.len()), (sample(), AT, 1952 * 2));
    assert_eq!(parse_answer(&serde_json::json!({ "books": null })), Shown::Nothing);
    assert_eq!(parse_answer(&serde_json::json!({ "error": "no" })), Shown::Refused);

    let mut later = good.clone();
    later["books"]["created_at"] = (AT + 1).into();
    assert_eq!(parse_answer(&later), Shown::Refused, "the signature covers the day");

    let mut long = sample();
    long.entries[0].note = "x".repeat(201);
    assert_eq!(parse_answer(&signed(&long, AT)), Shown::Refused, "signed, and still past a limit");
}

fn owner(seed: u8) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[seed; 32]);
    s.profile.profile_public_key = format!("{seed:02x}").repeat(8);
    s
}

fn with_line(mut b: Books, id: &str) -> Books {
    let e = Entry { id: id.into(), ..b.entries[5].clone() };
    b.entries.push(e);
    b
}

/// The owner's edits stay on this device over a restart, sealed, and belong to that identity only.
#[test]
fn unpublished_edits_are_kept_sealed_over_a_restart() {
    let dir = std::env::temp_dir().join(format!("hum-books-{}", crate::gui::mine_tasks::new_id()));
    let mut s = owner(7);
    sync_at(&mut s, &dir);
    assert!(!save_if_changed_at(&mut s, &dir), "nothing to keep yet");
    s.governance.books.edit(sample());
    assert!(save_if_changed_at(&mut s, &dir));
    assert!(!save_if_changed_at(&mut s, &dir), "an unchanged copy writes nothing");
    let file = path_in(&dir, &s.profile.profile_public_key);
    assert!(!String::from_utf8_lossy(&std::fs::read(&file).unwrap()).contains("Sample"), "sealed");

    let mut again = owner(7);
    sync_at(&mut again, &dir);
    assert_eq!(again.governance.books.working(), sample());
    assert!(again.governance.books.unpublished());
    let mut other = owner(8);
    sync_at(&mut other, &dir);
    assert_eq!(other.governance.books.own, None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the owner works on: the published books with this device's edits on top; a copy with no edits
/// never brings an older version back; and one published on another server (newer than here) is waiting
/// to be published here, so it is written once.
#[test]
fn the_owners_copy_never_brings_an_older_version_back() {
    let mut b = ServerBooks::default();
    let (old, new) = (sample(), with_line(sample(), "e-new"));
    b.show_for_test("https://a.example", new.clone(), AT);
    b.own = Some(OwnCopy { books: old.clone(), at: AT - 1, edited: false });
    assert_eq!(b.working(), new);
    assert!(!b.unpublished(), "the kept copy is only older");

    b.show_for_test("https://b.example", old.clone(), AT - 1);
    b.own = Some(OwnCopy { books: new.clone(), at: AT, edited: false });
    assert!(b.unpublished(), "published on the other server, waiting here");
    assert_eq!(b.working(), new);

    // An edit made from an old version does not take away what was published since.
    b.show_for_test("https://a.example", new.clone(), AT);
    b.own = Some(OwnCopy { books: with_line(old, "e-mine"), at: AT - 1, edited: true });
    let ids: Vec<String> = b.working().entries.iter().map(|e| e.id.clone()).collect();
    assert!(ids.contains(&"e-new".to_string()) && ids.contains(&"e-mine".to_string()), "{ids:?}");
    b.discard();
    assert_eq!(b.working(), new);
}

/// THE WHOLE ROUND with a relay on this computer: the owner publishes, a reader's app asks and shows the
/// same books with their signature checked; somebody who is not the owner is refused in plain words, and
/// what is shown stays.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_owner_publishes_and_a_reader_reads() {
    let r = crate::relay::handlers::federation_phase3_tests::relay("books_app").await;
    let base = format!("http://127.0.0.1:{}", r.port);
    let keys = crate::net::keys::IdentityKeys::from_seed(&[1; 32]).unwrap();
    let other = crate::net::keys::IdentityKeys::from_seed(&[2; 32]).unwrap();
    // The sample's days are in 2026; this publishes at the real clock's now, so it carries one plain line.
    let mut books = sample();
    books.entries.clear();
    books.holdings.clear();
    books.items.retain(|i| i.ended.is_empty());
    let (b, k) = (base.clone(), books.clone());
    let at = now_ms();
    let author = tokio::task::spawn_blocking(move || {
        assert_eq!(ask(&b), Ok(Shown::Nothing), "nothing published yet");
        let o = keys.sign_object(crate::net::keys::Signing::ServerAdmin, to_sign(&k, at).unwrap()).unwrap();
        (keys, hex::encode(o.author_public_key))
    })
    .await
    .unwrap();
    let (keys, hex) = author;
    r.state.db.claim_owner(&hex, 0).unwrap();
    tokio::task::spawn_blocking(move || {
        assert_eq!(send(&base, &other, books.clone(), at), Err(humanity_core::i18n::t("books.not_the_owner").to_string()));
        assert_eq!(ask(&base), Ok(Shown::Nothing), "and nothing of it is shown");
        assert_eq!(send(&base, &keys, books.clone(), at).map(|p| p.at), Ok(at));
        assert_eq!(ask(&base), Ok(Shown::Here(Published { books: books.clone(), at, author: hex })));
        // A version without a published line is refused, and the server's reason is passed on.
        let mut short = books.clone();
        short.items.pop();
        assert!(send(&base, &keys, short, at + 1).unwrap_err().contains("missing"));
    })
    .await
    .unwrap();
}
