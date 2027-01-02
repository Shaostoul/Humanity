//! An erased account and the log the linked servers catch up from (storage/federation_log.rs). Found 2027-01-02 by
//! the newcomer who joins a server of our own, speaks and erases (scripts/tests/newcomer-real-server.test.js).
use crate::relay::handlers::account_erase::{carry_out, ErasedBy};
use crate::relay::handlers::federation_log::{link_down, link_up, publish};
use crate::relay::handlers::{federation, key_cards};
use crate::relay::relay::{FederatedConnection, RelayState};
use crate::relay::storage::Storage;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use humanity_protocol::key_card::KeyCard;
use humanity_protocol::object::{Object, ObjectBuilder};
use humanity_protocol::pq_crypto::DilithiumKeypair;
use humanity_protocol::profile_copy::{public_copy, withdrawal};
use serde_json::{json, Value};
use std::sync::Arc;

fn fresh_state() -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp("erase_log")))
}

/// A link that is up; its channel is kept so that it counts as open.
async fn link_a_server(st: &RelayState) -> tokio::sync::mpsc::UnboundedReceiver<String> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let link = FederatedConnection { tx, server_id: "peer_b".into(), server_name: "peer_b".into(), trust_tier: 2, connected_at: std::time::Instant::now() };
    st.federation_connections.write().await.insert("peer_b".into(), link);
    rx
}

/// The kinds of the log's rows that name `key` in any way, in their order.
fn rows_naming(st: &RelayState, key: &str) -> Vec<String> {
    let in_base64 = B64.encode(hex::decode(key).unwrap());
    st.db
        .with_conn(|c| {
            let mut q = c.prepare("SELECT kind, author, frame FROM federation_outbox ORDER BY seq")?;
            let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .unwrap()
        .into_iter()
        .filter(|(_, author, frame)| author == key || frame.contains(key) || frame.contains(&in_base64))
        .map(|(kind, ..)| kind)
        .collect()
}

fn object(kp: &DilithiumKeypair, kind: &str) -> Object {
    let payload = ciborium::Value::Map(vec![("title".into(), kind.into())]);
    ObjectBuilder::new(kind).created_at(5).payload_cbor(&payload).unwrap().sign(kp).unwrap()
}

/// Everything a person's stay leaves in the log: what they said, edited and deleted, their profile's copy, their key
/// card, a proposal and a credential taken back (which stay after an erase) and another object (which does not).
async fn a_stay(st: &Arc<RelayState>, seed: u8, name: &str) -> String {
    let kp = DilithiumKeypair::from_seed(&[seed; 32]);
    let key = hex::encode(kp.public_key());
    st.db.register_name(name, &key).unwrap();
    st.db.join_server(&key, name).unwrap();
    for (kind, stamp, event) in [
        ("chat", 1, json!({ "type": "federated_chat", "from_key": key, "content": "hello" })),
        ("edit", 1, json!({ "type": "fed_edit", "author": key, "new_content": "hello again" })),
        ("delete", 2, json!({ "type": "fed_delete", "author": key })),
    ] {
        publish(st, kind, &key, stamp, "", &event).await;
    }
    let copy = public_copy(name, "hi", "", "", "{}", "", "Lisbon", "", "{}");
    federation::gossip_profile(st, &key, &copy, 3, "aa", None).await;
    let card = KeyCard { v: 1, key: key.clone(), kyber: "kyber".into(), at: 4, sig: "sig".into() };
    key_cards::gossip_card(st, &card, None).await;
    for kind in ["proposal_v1", "revocation_v1", "note_v1"] {
        let o = object(&kp, kind);
        assert!(st.db.put_signed_object(&o, None).unwrap(), "test setup: the {kind} is kept");
        federation::gossip_signed_object(st, &o, None).await;
    }
    key
}

/// AN ERASE TAKES THE PERSON OUT OF THE LOG THE LINKED SERVERS CATCH UP FROM. What stays names them for a reason: the
/// proposal, which stays here and there; the credential they took back, which a server that was away would go on
/// showing as good; their own withdrawal of the profile's copy; and the request to take their messages off, sent
/// although no message of theirs is left here. Somebody else's rows are untouched.
///
/// Seen red SEENRED.
#[tokio::test]
async fn an_erase_takes_the_person_out_of_the_linked_servers_log() {
    let st = fresh_state();
    let _up = link_a_server(&st).await;
    let (ann, bo) = (a_stay(&st, 7, "Ann").await, a_stay(&st, 8, "Bo").await);
    let all = ["chat", "edit", "delete", "profile", "key_card", "object", "object", "object"];
    assert_eq!(rows_naming(&st, &ann), all, "test setup: what a stay leaves");
    federation::gossip_profile(&st, &ann, &withdrawal(), 6, "bb", None).await;

    let receipt = carry_out(&st, &ann, "Ann", ErasedBy::Themselves).await;
    assert!(receipt.iter().any(|(part, n)| part == "linked_servers_log" && *n == 6), "the receipt counts them: {receipt:?}");
    assert_eq!(rows_naming(&st, &ann), ["object", "object", "withdrawal", "erase"], "what is left of Ann in the log");
    let to_send: Vec<String> = st.db.fed_outbox_after(0, 100).unwrap().iter().filter(|r| r.kind == "object")
        .map(|r| serde_json::from_str::<Value>(&r.frame).unwrap()["object_type"].as_str().unwrap().to_string()).collect();
    assert_eq!(to_send, ["proposal_v1", "revocation_v1", "proposal_v1", "revocation_v1", "note_v1"], "Ann's two, then Bo's three");
    assert_eq!(rows_naming(&st, &bo), all, "Bo's rows are as they were");
}

/// WHERE NO SERVER WAS EVER LINKED, NO REQUEST IS LEFT BEHIND EITHER: it names the person, and there is nobody to
/// tell. A server that was linked once may hold copies, so for it the request waits.
///
/// Seen red SEENRED.
#[tokio::test]
async fn an_erase_leaves_no_request_where_no_server_was_ever_linked() {
    let st = fresh_state();
    let ann = a_stay(&st, 7, "Ann").await;
    federation::gossip_profile(&st, &ann, &withdrawal(), 6, "bb", None).await;
    carry_out(&st, &ann, "Ann", ErasedBy::Themselves).await;
    assert_eq!(rows_naming(&st, &ann), ["object", "object"], "only the proposal and the credential taken back still name Ann");

    let st = fresh_state();
    let (tx, _up) = tokio::sync::mpsc::unbounded_channel();
    link_up(&st, "peer_b", &tx).await; // it only listened: nothing numbered ever came from it
    link_down(&st, "peer_b");
    let ann = a_stay(&st, 7, "Ann").await;
    carry_out(&st, &ann, "Ann", ErasedBy::Themselves).await;
    assert_eq!(rows_naming(&st, &ann), ["object", "object", "erase"], "a server linked before is still asked");
}

/// THE COPIES OF A ROOM THAT IS SHARED NO MORE ARE ASKED BACK TOO: no message here is in a shared room, but the log
/// still says that one went out.
///
/// Seen red SEENRED.
#[tokio::test]
async fn an_erase_reaches_the_copies_of_a_room_that_is_shared_no_more() {
    let st = fresh_state();
    let _up = link_a_server(&st).await;
    let cy = "c1".repeat(40);
    st.db.register_name("Cy", &cy).unwrap();
    publish(&st, "chat", &cy, 1, "", &json!({ "type": "federated_chat", "from_key": cy, "content": "hello" })).await;
    carry_out(&st, &cy, "Cy", ErasedBy::Themselves).await;
    assert_eq!(rows_naming(&st, &cy), ["erase"], "the linked server is asked to take Cy's line off");
}
