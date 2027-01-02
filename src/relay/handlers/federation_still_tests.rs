//! BUG-NEW-2, 2027-01-02: what is taken back on one server is gone on a linked one too, however long that was away
//! (handlers/federation_still.rs).

use std::sync::Arc;

use serde_json::{json, Value};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::federation_phase3_tests::{link, relay, within};
use super::{federation_history, federation_log, federation_still};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::federation_copies::named;
use crate::relay::storage::Storage;
use humanity_protocol::chat_access::{PostLevel, ReadLevel};
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
use humanity_protocol::profile_copy::{public_copy, sign_copy};

fn key_of(seed: u8) -> String {
    hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32])).public_key())
}

/// When #`room` of `st` opened to anyone, and `minutes` later.
fn at(st: &RelayState, room: &str, minutes: u64) -> u64 {
    crate::relay::chat_access::levels(&st.db, room).2 as u64 + minutes * 60_000
}

/// `key`'s own post in #`room` of `st`, stored as the chat stores it.
fn say(st: &RelayState, key: &str, room: &str, stamp: u64, words: &str) {
    let chat = RelayMessage::Chat {
        from: key.into(),
        from_name: Some("Somebody".into()),
        content: words.into(),
        timestamp: stamp,
        signature: None,
        channel: room.into(),
        reply_to: None,
        thread_count: None,
        message_id: None,
    };
    st.db.store_message_in_channel(&chat, room).unwrap();
}

/// A person with an account on `st` who is in its member directory, so that a signed copy of their profile is held.
fn join(st: &RelayState, seed: u8, name: &str) -> String {
    let key = key_of(seed);
    st.db.register_name(name, &key).unwrap();
    st.db.join_server(&key, name).unwrap();
    let copy = public_copy(name, "hello", "", "", "{}", "", "", "", "{}");
    let now = crate::relay::storage::now_millis();
    assert!(st.db.store_signed_profile(&key, &copy, now, &sign_copy(&[seed; 32], &key, &copy, now)).unwrap(), "test setup: {name}'s copy is held");
    key
}

/// The words of the copies `st` holds of linked servers' posts, in order.
fn copies(st: &RelayState) -> Vec<String> {
    st.db
        .with_conn(|c| {
            let mut q = c.prepare("SELECT content FROM messages WHERE msg_type = 'federated_chat' ORDER BY timestamp, content")?;
            let rows = q.query_map([], |r| r.get(0))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .unwrap()
}

fn lists(st: &RelayState, key: &str) -> bool {
    st.db.get_signed_profile(key).unwrap().is_some()
}

/// A SERVER THAT WAS AWAY FORGETS WHAT WAS TAKEN BACK MEANWHILE. Two relays share #global. Ann, Bo and a bot have posted
/// on A, and B holds their posts and both profiles. Ann erases her account and Bo deletes a post, and nobody tells B: so
/// it is when the log that waits for a server that is away no longer holds it. At B's next link-up Ann's posts, Bo's
/// post and Ann's profile are gone from B, no trace of them is left, and everything else is as it was.
///
/// Seen red SEENRED.
#[tokio::test]
async fn a_server_that_was_away_forgets_what_was_taken_back_meanwhile() {
    let (a, b) = (relay("still_a").await, relay("still_b").await);
    let (ann, bo) = (join(&a.state, 81, "Ann"), join(&a.state, 82, "Bo"));
    let t = |m| at(&a.state, "global", m);
    for (who, minute, words) in [(ann.as_str(), 1, "ann 1"), (&bo, 2, "bo 2"), (&ann, 3, "ann 3"), (&bo, 4, "bo 4"), ("bot_news", 5, "bot 5")] {
        say(&a.state, who, "global", t(minute), words);
    }
    link(&a, &b).await;
    within("B holds the five posts and both profiles", || copies(&b.state).len() == 5 && lists(&b.state, &ann) && lists(&b.state, &bo)).await;

    a.state.db.delete_account(&ann, "Ann");
    assert!(a.state.db.delete_message(&bo, t(4)).unwrap(), "Bo deletes a post");
    assert_eq!(copies(&b.state).len(), 5, "test setup: B was told nothing");

    let to_a = b.state.federation_connections.read().await.get(&a.key).expect("the link is up").tx.clone();
    within("the first link-up's filling in and asking are over", || !under_way(&b.state, &a.key)).await;
    federation_history::start(&b.state, &a.key, &to_a); // as the next link-up does
    within("B forgets Ann and Bo's post", || copies(&b.state) == ["bo 2", "bot 5"] && !lists(&b.state, &ann)).await;
    assert!(lists(&b.state, &bo), "Bo's profile stays");
    let traces: i64 = b.state.db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM fed_removed", [], |r| r.get(0))).unwrap();
    assert_eq!(traces, 0, "no trace of what went");

    // While the link is up an erase takes the posts and the profile at once.
    assert!(federation_log::linked_servers_may_hold(&a.state, &bo));
    federation_log::after_erase(&a.state, &bo, true).await;
    within("B forgets Bo", || copies(&b.state) == ["bot 5"] && !lists(&b.state, &bo)).await;
}

/// AN ERASE IS TOLD FOR SOMEBODY WHO ONLY GAVE A PROFILE, and not for somebody of whom a linked server has nothing.
///
/// Seen red SEENRED.
#[test]
fn an_erase_is_told_for_somebody_who_only_gave_a_profile() {
    let st = RelayState::new(Storage::open_temp("still_profile_only"));
    let (ann, cy) = (join(&st, 89, "Ann"), key_of(90));
    st.db.register_name("Cy", &cy).unwrap();
    assert!(federation_log::linked_servers_may_hold(&st, &ann), "the linked servers were sent Ann's profile");
    assert!(!federation_log::linked_servers_may_hold(&st, &cy), "nobody was sent anything of Cy");
}

/// Whether `st` still fills in from `peer` or asks it.
fn under_way(st: &RelayState, peer: &str) -> bool {
    st.fed.filling.lock().unwrap().contains_key(peer) || federation_still::under_way(st, peer)
}

/// Two servers with no network between them: `b` has `a` linked at tier 2 under `a`'s key.
fn two(tag: &str) -> (Arc<RelayState>, Arc<RelayState>, String) {
    let st = |side: &str| Arc::new(RelayState::new(Storage::open_temp(&format!("still_{tag}_{side}"))));
    let (a, b) = (st("a"), st("b"));
    let (key, _) = a.db.get_or_create_server_keypair().unwrap();
    b.db.add_federated_server("http://127.0.0.1:1", "Server A", "http://127.0.0.1:1").unwrap();
    b.db.set_server_trust_tier("http://127.0.0.1:1", 2).unwrap();
    b.db.update_federated_server_info("http://127.0.0.1:1", "Server A", Some(&key), false).unwrap();
    (a, b, key)
}

/// A room of `st` that anyone may read, shared with linked servers.
fn shared(st: &RelayState, room: &str) {
    let _ = st.db.create_channel(room, room, None, "test", PostLevel::Members);
    let _ = st.db.set_channel_access(room, ReadLevel::Anyone, PostLevel::Members);
    assert!(st.db.set_channel_federated(room, true).unwrap(), "#{room} is shared");
}

fn next_frame(rx: &mut UnboundedReceiver<String>) -> Value {
    serde_json::from_str(&rx.try_recv().expect("a frame was sent")).unwrap()
}

/// What `a` answers to `entries`: the places in the list that are gone.
fn gone(a: &RelayState, what: &str, entries: Value) -> Vec<u64> {
    let (tx, mut rx) = unbounded_channel();
    federation_still::serve(a, &tx, &json!({ "type": "fed_still", "n": 7, "what": what, "entries": entries }));
    let answer = next_frame(&mut rx);
    assert_eq!((&answer["type"], &answer["n"]), (&json!("fed_gone"), &json!(7)));
    answer["gone"].as_array().unwrap().iter().map(|i| i.as_u64().unwrap()).collect()
}

/// WHAT COUNTS AS GONE. A post that A would give a linked server today is not; one that was deleted is, and so is every
/// one in a room that is not shared, whether it is there or not, so the answer gives nothing of that room away. One
/// older than A keeps posts for may only have expired, and how long a linked server keeps its copies is its own choice:
/// it is not gone, unless its author has left. A room that has another name on the other server changes nothing.
///
/// Seen red SEENRED.
#[tokio::test]
async fn what_counts_as_gone() {
    let (a, _, _) = two("counts");
    shared(&a, "global");
    let _ = a.db.create_channel("mods", "mods", None, "test", PostLevel::Members);
    a.db.set_channel_keep_minutes("global", 30 * 24 * 60).unwrap();
    let (ann, bo) = (key_of(83), join(&a, 84, "Bo"));
    let now = crate::relay::storage::now_millis();
    let long_ago = now - 40 * 86_400_000;
    let held = at(&a, "global", 1);
    say(&a, &bo, "global", held, "still here");
    say(&a, &bo, "mods", held + 1, "among ourselves");
    let of = |who: &str, stamp: u64, room: &str| json!([stamp, named(who), room]);
    let asked = json!([
        of(&bo, held, "global"),
        of(&bo, held, "news"),
        of(&ann, held, "global"),
        of(&bo, held + 2, "global"),
        of(&bo, held + 1, "mods"),
        of(&bo, held + 3, "mods"),
        of(&bo, long_ago, "global"),
        of(&ann, long_ago, "global"),
        of("bot_news", long_ago, "global"),
        json!([long_ago, "", "global"]),
        json!([held, "", "global"]),
    ]);
    assert_eq!(gone(&a, "posts", asked), [2, 3, 4, 5, 7]);
    assert_eq!(gone(&a, "people", json!([named(&ann), named(&bo)])), [0], "Ann has no account there");
    // Somebody who is in no member directory counts as gone just so, and the answer never says that they have an account.
    let cy = key_of(88);
    a.db.register_name("Cy", &cy).unwrap();
    assert_eq!(gone(&a, "people", json!([named(&cy), named(&bo)])), [0], "Cy gave no copy of a profile");
}

/// A PROFILE STAYS WHILE ANOTHER LINKED SERVER HAS ITS PERSON, or while they have an account here; what somebody else
/// sent is not for a server to take away.
///
/// Seen red SEENRED.
#[test]
fn a_profile_stays_while_another_server_has_its_person() {
    let st = RelayState::new(Storage::open_temp("still_people"));
    let (ann, bo) = (join(&st, 85, "Ann"), join(&st, 86, "Bo"));
    st.db.with_conn(|c| c.execute("DELETE FROM registered_names WHERE public_key = ?1", [&ann])).unwrap(); // Ann is elsewhere
    for (from, key) in [("server_a", &ann), ("server_c", &ann), ("server_a", &bo)] {
        st.db.fed_person_from(from, key).unwrap();
    }
    assert!(!st.db.fed_person_gone("server_x", &named(&ann)).unwrap() && lists(&st, &ann), "a server that never sent it");
    assert!(!st.db.fed_person_gone("server_a", &named(&ann)).unwrap() && lists(&st, &ann), "server C still has her");
    assert!(!st.db.fed_person_gone("server_a", &named(&bo)).unwrap() && lists(&st, &bo), "Bo has an account here");
    assert!(st.db.fed_person_gone("server_c", &named(&ann)).unwrap() && !lists(&st, &ann), "nobody has Ann any more");
    assert!(lists(&st, &bo), "and nobody else's goes with hers");
}

/// ONLY THE SERVER THE COPIES CAME FROM TAKES THEM AWAY, AND ONLY WHAT IT WAS ASKED ABOUT: an answer that is not signed by
/// it, or is signed over something else, drops nothing. The same answer, as that server gives it, does.
///
/// Seen red SEENRED.
#[tokio::test]
async fn an_answer_that_is_not_the_servers_own_drops_nothing() {
    let (a, b, key) = two("signed");
    shared(&a, "global");
    let ann = key_of(87);
    for stamp in [5, 6] {
        let copy = json!({ "type": "federated_chat", "server_id": key, "from_key": ann, "content": "gone there" });
        b.db.with_conn(|c| {
            c.execute("INSERT INTO messages (msg_type, from_key, content, timestamp, raw_json, channel_id) VALUES ('federated_chat', ?1, 'gone there', ?2, ?3, 'global')", rusqlite::params![key, stamp, copy.to_string()])
        })
        .unwrap();
    }
    let (to_a, mut at_a) = unbounded_channel();
    let (to_b, mut at_b) = unbounded_channel();
    for forged in ["no signature", "over another list"] {
        federation_still::start(&b, &key, &to_a);
        federation_still::serve(&a, &to_b, &next_frame(&mut at_a));
        let mut answer = next_frame(&mut at_b);
        assert_eq!(answer["gone"], json!([0, 1]), "test setup: both are gone there");
        if forged == "no signature" {
            answer["signature"] = json!("");
        } else {
            answer["gone"] = json!([0]);
        }
        federation_still::take(&b, &key, &to_a, &answer);
        assert_eq!(copies(&b).len(), 2, "{forged}");
    }
    federation_still::start(&b, &key, &to_a);
    federation_still::serve(&a, &to_b, &next_frame(&mut at_a));
    federation_still::take(&b, &key, &to_a, &next_frame(&mut at_b));
    assert_eq!(copies(&b).len(), 0, "the server's own answer");
}

/// A LINK THAT STAYED UP AND MISSED PART OF THE LOG ASKS ANEW TOO: after a `fed_gap` this server fills in and asks.
///
/// Seen red SEENRED.
#[tokio::test]
async fn after_a_gap_in_the_log_a_server_asks_anew() {
    let (_, b, key) = two("gap");
    shared(&b, "global");
    let (to_a, mut at_a) = unbounded_channel();
    federation_log::ingest(&b, &key, &to_a, &json!({ "type": "fed_gap", "log": "their-log", "upto": 40 }).to_string()).await;
    assert_eq!(next_frame(&mut at_a)["type"], "fed_history_index", "filling in, and the asking follows it");
    federation_log::ingest(&b, &key, &to_a, &json!({ "type": "fed_gap", "log": "their-log", "upto": 50 }).to_string()).await;
    assert!(at_a.try_recv().is_err(), "once, while that is under way");
}
