// Child of live.rs: a live stream while its publisher is muted or banned, over real sockets.

use super::*;
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message as Frame;

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

struct Studio {
    state: Arc<RelayState>,
    port: u16,
    pair: humanity_protocol::pq_crypto::DilithiumKeypair,
    key: String,
}

/// A server that carries live video, and one person on it with a name.
async fn studio(tag: &str, seed: u8) -> Studio {
    let db = crate::relay::storage::Storage::open_temp(tag);
    let pair = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&[seed; 32]);
    let key = hex::encode(pair.public_key());
    db.register_name("streamer", &key).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    let state = Arc::new(RelayState::new(db));
    let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(at));
    let app = axum::Router::new()
        .route("/ws/live/pub", get(pub_handler))
        .route("/ws/live/sub/{stream}", get(sub_handler))
        .with_state(state.clone());
    tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });
    Studio { state, port: at.port(), pair, key }
}

impl Studio {
    /// Go live as the app does; the socket and what the server answered.
    async fn go_live(&self) -> (Socket, serde_json::Value) {
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/live/pub", self.port)).await.unwrap();
        let ts = crate::relay::signed_request::next_test_timestamp();
        let words = crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{}", self.port), "live_publish", ts);
        let auth = serde_json::json!({ "key": self.key, "timestamp": ts, "sig": hex::encode(self.pair.sign(words.as_bytes())) });
        socket.send(Frame::Text(auth.to_string().into())).await.unwrap();
        let said = socket.next().await.unwrap().unwrap().into_text().unwrap();
        (socket, serde_json::from_str(&said).unwrap())
    }
}

/// A muted person does not go live, and is told why; a stream already going ends within a few seconds of
/// a mute or a ban, sending pictures or not, and its viewers are let go; unmuted, they may go live again.
///
/// Seen red 2026-12-23 with neither asked, as before: "muted: went live"; and with the asking again
/// left out: "muted while live: still on the air".
#[tokio::test]
async fn a_mute_or_a_ban_takes_a_live_stream_off_the_air() {
    use crate::relay::storage::Storage;
    let ways: [(&str, fn(&Storage, &str), fn(&Storage, &str)); 2] = [
        ("muted", |db, k| db.mute_user(k, "streamer").unwrap(), |db, k| db.unmute_user(k).unwrap()),
        ("banned", |db, k| db.ban_user(k, "streamer").unwrap(), |db, k| db.unban_user(k).unwrap()),
    ];
    for (n, (way, bar, lift)) in ways.into_iter().enumerate() {
        let s = studio(&format!("live_{way}"), 40 + n as u8).await;
        bar(&s.state.db, &s.key);
        let (_, said) = s.go_live().await;
        assert_eq!(said["ok"], false, "{way}: went live");
        assert!(said["error"].as_str().unwrap_or("").starts_with(&format!("You are {way}")), "{way}: told why: {said}");
        lift(&s.state.db, &s.key);

        let (_held, said) = s.go_live().await;
        assert_eq!(said["ok"], true, "{way}, lifted: {said}");
        let (mut viewer, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{}/ws/live/sub/streamer", s.port)).await.unwrap();
        bar(&s.state.db, &s.key);
        // Two seconds between two looks; ten is only so a busy computer does not fail it.
        let ended = tokio::time::timeout(Duration::from_secs(10), async {
            while let Some(Ok(m)) = viewer.next().await {
                if m.is_close() {
                    break;
                }
            }
        });
        assert!(ended.await.is_ok(), "{way} while live: still on the air");
        assert!(s.state.live.snapshot().await.is_empty(), "{way} while live: still listed as live");
    }
}
