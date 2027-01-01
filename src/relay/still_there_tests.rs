//! Tests of asking a quiet connection whether somebody is still there (still_there.rs), the second over real sockets.
use super::*;
use crate::relay::relay::RelayState;
use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio_tungstenite::tungstenite::Message as WsMsg;

type Sock = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

const S: Duration = Duration::from_secs(1);

/// Whoever says something is not asked; whoever is quiet is asked once and has their time to answer; any word at all is an answer. A
/// ping somebody else sent counts. A line that takes nothing, so that it cannot even be asked, is gone after both times.
#[test]
fn a_quiet_line_is_asked_and_then_gone() {
    let t = Instant::now();
    let line = Line::new(Rules { ask: 60 * S, answer: 30 * S }, t);
    assert_eq!(line.look(t + 59 * S), Look::Fine);
    assert_eq!(line.look(t + 60 * S), Look::Ask);
    line.asked(t + 60 * S);
    line.asked(t + 80 * S); // the crowd's ping: the first still waits
    assert_eq!(line.look(t + 89 * S), Look::Fine);
    assert_eq!(line.look(t + 90 * S), Look::Gone);
    line.heard(t + 89 * S);
    assert_eq!(line.look(t + 148 * S), Look::Fine);
    assert_eq!(line.look(t + 149 * S), Look::Ask);
    line.heard(t + 200 * S);
    line.asked(t + 202 * S); // in the shared world they are asked every two seconds
    assert_eq!((line.look(t + 231 * S), line.look(t + 232 * S)), (Look::Fine, Look::Gone));
    line.heard(t + 300 * S);
    assert_eq!(line.look(t + 390 * S), Look::Gone, "nothing could be sent to them, and nothing came");
}

#[test]
fn the_owner_s_numbers_hold_and_no_number_closes_everybody() {
    let of = |v: Value| Rules::of(&v);
    assert_eq!(of(json!({})), Rules { ask: 60 * S, answer: 60 * S });
    assert_eq!(of(json!({ "quiet_ask_secs": 45, "quiet_answer_secs": 0 })), Rules { ask: 45 * S, answer: 10 * S });
    let shipped: Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/server-config.json"))).unwrap();
    assert!(shipped["quiet_ask_secs"].is_u64() && shipped["quiet_answer_secs"].is_u64(), "the file does not say them");
}

async fn sign_in(port: u16, seed: u8, name: &str) -> (Sock, String) {
    let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[seed; 32]));
    let key = hex::encode(dil.public_key());
    let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws")).await.expect("connects");
    let hello = json!({ "type": "identify", "public_key": key, "display_name": name });
    sock.send(WsMsg::Text(hello.to_string().into())).await.unwrap();
    let challenge = next_of(&mut sock, "identify_challenge").await;
    let proof = crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), challenge["nonce"].as_str().unwrap(), &key);
    sock.send(WsMsg::Text(proof.to_string().into())).await.unwrap();
    next_of(&mut sock, "my_name").await;
    (sock, key)
}

async fn next_of(sock: &mut Sock, kind: &str) -> Value {
    tokio::time::timeout(10 * S, async {
        while let Some(Ok(msg)) = sock.next().await {
            let v: Value = msg.into_text().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
            if v["type"] == kind {
                return v;
            }
        }
        panic!("closed before {kind}");
    })
    .await
    .unwrap_or_else(|_| panic!("no {kind}"))
}

/// SOMEBODY WHOSE LINE DIED IS OFF THE LIST, AND WHOEVER IS ONLY QUIET STAYS. Both sign in and say nothing. One app reads on, so it answers
/// pings as every app and browser does; the other's socket is open and nothing reads it, as when a laptop was shut.
///
/// Seen red 2026-12-31 without the asking: "somebody who is gone is still here".
#[tokio::test]
async fn whoever_is_gone_is_let_go_and_whoever_is_quiet_is_not() {
    let mut state = RelayState::new(crate::relay::storage::Storage::open_temp("still_there"));
    state.still_there = Rules { ask: S / 4, answer: S };
    let state = Arc::new(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
    let app = crate::relay::build_router(state.clone());
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await });

    let (mut quiet, quiet_key) = sign_in(port, 1, "Quiet").await;
    let reads = tokio::spawn(async move { while let Some(Ok(_)) = quiet.next().await {} });
    let (gone, gone_key) = sign_in(port, 2, "Gone").await;
    let here = |key: String| {
        let state = state.clone();
        async move { state.peers.read().await.values().any(|p| p.public_key_hex == key) }
    };
    assert!(here(quiet_key.clone()).await && here(gone_key.clone()).await);
    let until = Instant::now() + 15 * S;
    while here(gone_key.clone()).await {
        assert!(Instant::now() < until, "somebody who is gone is still here");
        tokio::time::sleep(S / 10).await;
    }
    // Several times as long as it took for the other.
    tokio::time::sleep(4 * S).await;
    assert!(here(quiet_key).await && !reads.is_finished(), "somebody who was only quiet was thrown out");
    drop(gone);
}
