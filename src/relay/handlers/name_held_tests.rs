//! A name that cannot be used just now is said as `name_held`, and a database error as a passing
//! fault, never as `name_taken` (2026-11-29, the fifth critic's review): on `name_taken` the desktop
//! renames itself to a placeholder and saves it, and the website forgets its name and stops, which is
//! right for a name someone else holds and wrong for a day's hold, a name lost while signing in, or a
//! fault that passes (a disk I/O error once lasted 25 minutes).
//!
//! Seen red 2026-11-29 with the hold sent as `name_taken` again: "the released identity is told
//! `name_held`" failed (left "name_taken").

use std::sync::Arc;

use futures::{SinkExt, StreamExt};
use serde_json::Value;
use tokio_tungstenite::tungstenite::Message as WsMsg;

use crate::relay::relay::RelayState;

async fn spawn_relay(tag: &str) -> (Arc<RelayState>, u16) {
    let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp(&format!("name_held_{tag}"))));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
    let app = crate::relay::build_router(state.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
    (state, port)
}

/// Identify as `name` with the key of `seed`; the first `name_held`, `name_taken` or `peer_list`.
async fn identify(port: u16, seed: [u8; 32], name: &str) -> Value {
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&seed));
    let pubkey = hex::encode(dil.public_key());
    let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws")).await.expect("connects");
    sock.send(WsMsg::Text(serde_json::json!({ "type": "identify", "public_key": pubkey, "display_name": name }).to_string().into())).await.unwrap();
    let challenge: Value = serde_json::from_str(&sock.next().await.unwrap().unwrap().into_text().unwrap()).unwrap();
    assert_eq!(challenge["type"], "identify_challenge", "{challenge}");
    let nonce = challenge["nonce"].as_str().unwrap();
    let proof = crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), nonce, &pubkey);
    sock.send(WsMsg::Text(proof.to_string().into())).await.unwrap();
    let got = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while let Some(Ok(msg)) = sock.next().await {
            if let Ok(text) = msg.into_text() {
                let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                if ["name_held", "name_taken", "peer_list"].iter().any(|t| v["type"] == *t) {
                    return Some(v);
                }
            }
        }
        None
    })
    .await
    .ok()
    .flatten();
    got.unwrap_or(Value::Null)
}

#[tokio::test]
async fn a_held_name_is_said_as_name_held_and_a_database_fault_as_passing() {
    let (state, port) = spawn_relay("held").await;
    let mia = [70u8; 32];
    assert_eq!(identify(port, mia, "Mia").await["type"], "peer_list", "test setup: Mia signs in");
    state.db.release_name("Mia").unwrap(); // an admin's /name-release
    let got = identify(port, mia, "Mia").await;
    assert_eq!(got["type"], "name_held", "the released identity is told `name_held`: {got}");
    assert!(got["message"].as_str().is_some_and(|m| m.contains("released the name 'Mia'")), "{got}");
    assert_eq!(identify(port, [71u8; 32], "Mia").await["type"], "peer_list", "anyone else takes it");
    assert_eq!(identify(port, [72u8; 32], "Mia").await["type"], "name_taken", "a name someone holds is still `name_taken`");

    // The paths no socket test reaches: a database error and a name lost while signing in.
    let relay = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/src/relay/relay.rs")).unwrap().replace("\r\n", "\n");
    assert!(!relay.contains("NameTaken { message: crate::relay::handlers::live_conns::NAME_CHECK_FAILED"), "a database error is never `name_taken`");
    assert_eq!(relay.matches("name_check_failed(&mut ws_tx).await;\n").count(), 2, "both database errors close the socket as a passing fault");
    for at in relay.match_indices("name_check_failed(&mut ws_tx).await;").map(|(i, _)| i) {
        assert!(humanity_core::text::prefix(&relay[at..], 120).contains("return;"), "and end that sign-in");
    }
    assert!(relay.contains("NameHeld { message: crate::relay::handlers::live_conns::NAME_LOST_WHILE_SIGNING_IN"), "a name lost while signing in is `name_held`");
    // The frame a database error sends, as an app reads it: `retry_later`, never a refusal.
    let (mut tx, mut rx) = futures::channel::mpsc::unbounded::<axum::extract::ws::Message>();
    crate::relay::handlers::live_conns::name_check_failed(&mut tx).await;
    let Some(axum::extract::ws::Message::Text(sent)) = rx.next().await else { panic!("no frame sent") };
    let sent: Value = serde_json::from_str(&sent).unwrap();
    assert_eq!(sent["type"], "retry_later", "a database error is said as passing: {sent}");
}
