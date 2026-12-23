//! A server's books through the relay (storage/server_books.rs, relay/server_books.rs): what the two
//! routes answer, and two real relays on loopback with one owner showing the same books, written once.
//! The numbers and names are invented.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use humanity_protocol::object::{object_to_json, verified_object_from_json, Object};
use humanity_protocol::pq_crypto::DilithiumKeypair;
use humanity_protocol::server_books::{read, to_sign, Book, Books, Every, Item, Way};

use super::federation_phase3_tests::{link, relay, within};
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64
}

fn person(seed: u8) -> (DilithiumKeypair, String) {
    let k = DilithiumKeypair::from_seed(&[seed; 32]);
    let hex = hex::encode(k.public_key());
    (k, hex)
}

/// Books with one book and `n` regular items.
fn books(n: usize) -> Books {
    let item = |i: usize| Item {
        id: format!("i-{i}"),
        book: "running".into(),
        name: format!("Sample cost {i}"),
        paid_to_or_by: "Sample Hosting".into(),
        in_or_out: Way::Out,
        amount: "3.21".into(),
        currency: "USD".into(),
        usd_about: String::new(),
        every: Every::Month,
        next_due: String::new(),
        link: String::new(),
        ended: String::new(),
        replaced_by: String::new(),
    };
    Books {
        books: vec![Book { id: "running".into(), title: "Running the sample server".into(), counts_for_server: true, ..Book::default() }],
        items: (0..n).map(item).collect(),
        ..Books::default()
    }
}

fn signed(b: &Books, at: u64, key: &DilithiumKeypair) -> Object {
    to_sign(b, at).unwrap().sign(key).unwrap()
}

async fn body(r: axum::response::Response) -> (StatusCode, serde_json::Value) {
    let status = r.status();
    let bytes = axum::body::to_bytes(r.into_body(), 4 << 20).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

async fn post(st: &Arc<RelayState>, o: &Object) -> (StatusCode, serde_json::Value) {
    body(crate::relay::api_v2_objects::post_object(State(st.clone()), Json(object_to_json(o))).await.into_response()).await
}

async fn get(st: &Arc<RelayState>) -> serde_json::Value {
    let (status, v) = body(crate::relay::server_books::get_server_books(State(st.clone())).await.into_response()).await;
    assert_eq!(status, StatusCode::OK);
    v
}

/// What the owner's app and a reader's app see: null while nothing is published; 403 for an admin; the
/// owner's version served so that its signature checks; 400 for a version that drops a line.
#[tokio::test]
async fn the_routes_take_the_owners_books_and_serve_them_signed() {
    let st = Arc::new(RelayState::new(Storage::open_temp("books_routes")));
    let ((owner, owner_hex), (admin, admin_hex)) = (person(1), person(2));
    st.db.claim_owner(&owner_hex, 0).unwrap();
    st.db.set_role(&admin_hex, "admin").unwrap();
    assert_eq!(get(&st).await, serde_json::json!({ "books": null }), "a server with no books says so");

    let (status, said) = post(&st, &signed(&books(2), now(), &admin)).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    assert_eq!(get(&st).await["books"], serde_json::Value::Null);

    let at = now() - 1_000;
    let (status, said) = post(&st, &signed(&books(2), at, &owner)).await;
    assert!(status.is_success(), "{status} {said}");
    let served = verified_object_from_json(&get(&st).await["books"]).expect("the reader's app checks the signature");
    assert_eq!(served.author_public_key, owner.public_key());
    assert_eq!(read(&served).unwrap(), (books(2), at));

    let (status, said) = post(&st, &signed(&books(1), now(), &owner)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
    assert!(said["error"].as_str().unwrap().contains("missing (item i-1)"), "{said}");
}

/// TWO SERVERS WITH ONE OWNER SHOW THE SAME BOOKS, WRITTEN ONCE: what was published on one before they
/// were linked arrives when the link comes up, and what is published after arrives as it is published.
/// The first version is put straight in the store, as one published so long ago that the log of what links
/// were sent (federation_log.rs) no longer holds it: from that log it would arrive anyway.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_linked_servers_with_one_owner_show_the_same_books() {
    let (a, b) = (relay("books_a").await, relay("books_b").await);
    let (owner, hex) = person(1);
    for r in [&a, &b] {
        r.state.db.claim_owner(&hex, 0).unwrap();
    }
    let at = now() - 60_000;
    assert!(a.state.db.put_signed_object(&signed(&books(1), at, &owner), None).unwrap());
    let items = |st: &RelayState| st.db.server_books().unwrap().map(|o| read(&o).unwrap().0.items.len());
    assert_eq!(items(&b.state), None);
    link(&a, &b).await;
    within("the books published before the link", || items(&b.state) == Some(1)).await;

    let (status, said) = post(&b.state, &signed(&books(2), at + 1, &owner)).await;
    assert!(status.is_success(), "{status} {said}");
    within("the books published on the other server", || items(&a.state) == Some(2)).await;
}

/// A linked server run by somebody else: its owner's books go by, and each server keeps its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_linked_server_with_another_owner_keeps_its_own_books() {
    let (a, b) = (relay("books_mine").await, relay("books_theirs").await);
    let ((mine, my_hex), (theirs, their_hex)) = (person(1), person(2));
    a.state.db.claim_owner(&my_hex, 0).unwrap();
    b.state.db.claim_owner(&their_hex, 0).unwrap();
    link(&a, &b).await;
    let at = now() - 60_000;
    assert!(post(&a.state, &signed(&books(2), at, &mine)).await.0.is_success());
    assert!(post(&b.state, &signed(&books(3), at, &theirs)).await.0.is_success());
    // Long enough for the test above's versions to arrive many times over.
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    let items = |st: &RelayState| read(&st.db.server_books().unwrap().unwrap()).unwrap().0.items.len();
    assert_eq!((items(&a.state), items(&b.state)), (2, 3));
}
