// Child of live_conns.rs (#[path]). BUG-278 (2026-11-07): a presence-hidden person (every new
// member, and anyone who turned off "Show others when I am online") is never named as online
// anywhere outside the server: not by the public `GET /api/peers`, not by a "joined" announcement,
// and not by the peer list broadcast to every socket after a role or status change.
//
// Seen red on 2026-11-07, each against the code before its fix (the fix reverted in the working
// tree, the test run, the fix put back):
// - `api_peers_leaves_out_presence_hidden_people`: get_peers listed the hidden key with
//   status "online" ("the hidden member is not listed" failed).
// - `a_new_member_joining_hidden_is_not_announced`: join_as_member sent MemberJoined with the
//   newcomer's key and name to every socket.
// (The peer list broadcast to everyone after a role or status change is no longer sent, 2026-12-24.)

use super::*;
use crate::relay::relay::{Peer, RelayMessage, RelayState};
use crate::relay::storage::Storage;
use std::sync::Arc;

fn fresh_state(tag: &str) -> Arc<RelayState> {
    Arc::new(RelayState::new(Storage::open_temp(&format!("presence_hidden_{tag}"))))
}

fn block<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().expect("tokio rt").block_on(f)
}

/// `key` signed in, with a name, the way a socket that finished identify is.
fn connect(st: &Arc<RelayState>, key: &str) {
    block(async {
        st.peers.write().await.insert(
            key.to_string(),
            Peer { public_key_hex: key.to_string(), display_name: Some(key.to_string()), upload_token: None, conn_id: 1 },
        );
    });
}

/// A member keeping the default: hidden.
fn hidden_member(st: &Arc<RelayState>, key: &str) {
    st.db.join_server(key, key).unwrap();
    assert!(st.db.presence_hidden(key), "precondition: new members join hidden");
}

/// A member who chose to show that they are online.
fn visible_member(st: &Arc<RelayState>, key: &str) {
    st.db.join_server(key, key).unwrap();
    st.db.set_hide_presence(key, false).unwrap();
}

fn keys(peers: &[crate::relay::relay::PeerInfo]) -> Vec<String> {
    let mut k: Vec<String> = peers.iter().map(|p| p.public_key.clone()).collect();
    k.sort();
    k
}

#[test]
fn api_peers_leaves_out_presence_hidden_people() {
    let st = fresh_state("api");
    hidden_member(&st, "hidden_key");
    visible_member(&st, "shown_key");
    connect(&st, "hidden_key");
    connect(&st, "shown_key");
    let axum::Json(list) = block(crate::relay::api::get_peers(axum::extract::State(st.clone())));
    let listed = keys(&list);
    assert!(listed.contains(&"shown_key".to_string()), "a member who shows their presence is listed: {listed:?}");
    assert!(!listed.contains(&"hidden_key".to_string()), "the hidden member is not listed: {listed:?}");
}

#[test]
fn a_new_member_joining_hidden_is_not_announced() {
    let st = fresh_state("join");
    let mut rx = st.broadcast_tx.subscribe();
    assert!(crate::relay::handlers::sign_ups::join_as_member(&st, "newbie_key", &Some("Newbie".to_string())));
    assert!(st.db.is_member("newbie_key") && st.db.presence_hidden("newbie_key"), "joined, hidden");
    while let Ok(msg) = rx.try_recv() {
        assert!(
            !matches!(msg, RelayMessage::MemberJoined { .. }),
            "a hidden newcomer's joining is not sent to every socket: {msg:?}"
        );
    }
}

/// THE OWNER WHO HIDES IS NOT SHOWN AS HERE either (2026-12-24): their row is in everyone's list at sign-in,
/// so that their app knows whose signature to trust, with their presence as anyone else is told it.
///
/// Seen red 2026-12-24 (GitHub, claude/member-list-red) with the mask left out of `peer_list_for`.
#[test]
fn a_hidden_owner_is_listed_and_not_as_here() {
    let st = fresh_state("owner");
    hidden_member(&st, "owner_key");
    st.db.register_name("Olive", "owner_key").unwrap();
    st.db.claim_owner("owner_key", 0).unwrap();
    visible_member(&st, "shown_key");
    connect(&st, "owner_key");
    connect(&st, "shown_key");
    let sent = block(peer_list_for(&st, "shown_key", "token"));
    let rows: Vec<(&str, &str)> = sent.iter().map(|p| (p.public_key.as_str(), p.status.as_str())).collect();
    assert_eq!(rows, [("shown_key", "online"), ("owner_key", "offline")], "yourself, and the owner");
    assert_eq!((sent[1].role.as_str(), sent[1].display_name.as_deref()), ("owner", Some("Olive")));
    let own = block(peer_list_for(&st, "owner_key", "token"));
    assert_eq!((own.len(), own[0].status.as_str()), (1, "online"), "the owner's own copy says they are here");
}
