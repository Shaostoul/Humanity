// Child of live.rs: who may go live, over real sockets: not someone muted or banned, nobody while the
// server's switch is off, and nobody whose role may not stream.

use super::*;
use crate::relay::storage::Storage;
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
    let db = Storage::open_temp(tag);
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

/// Set the "Server master" row's Stream, as Server settings saves it.
fn server_streams(db: &Storage, on: bool) {
    let mut s = db.get_server_settings().unwrap();
    s.video_streaming_enabled = on;
    assert!(db.set_server_settings(&s, "admin").unwrap());
}

/// Set a role's Stream, as Server settings saves it.
fn role_streams(db: &Storage, role: &str, on: bool) {
    let mut r = db.role_def(role);
    r.can_stream = on;
    db.upsert_role(&r).unwrap();
}

/// On a new server anyone with a name may go live. Whoever is muted or banned may not, nor anyone while
/// the server's own switch is off, nor whoever holds a role that may not stream; each is told which it
/// was. A stream already going ends within a few seconds of any of the four, sending pictures or not,
/// and its viewers are let go; once it is lifted they may go live again.
///
/// Seen red 2026-12-23 with nobody asked, as it was before the mute: "muted: went live"; with the asking
/// again left out: "muted while live: still on the air"; and with the two settings asked by nobody, as
/// until later that day: "the server's switch is off: went live".
#[tokio::test]
async fn who_may_not_go_live_is_told_why_and_is_taken_off_the_air() {
    type Set = fn(&Storage, &str);
    let ways: [(&str, Set, Set, &str); 4] = [
        ("muted", |db, k| db.mute_user(k, "streamer").unwrap(), |db, k| db.unmute_user(k).unwrap(), "You are muted"),
        ("banned", |db, k| db.ban_user(k, "streamer").unwrap(), |db, k| db.unban_user(k).unwrap(), "You are banned"),
        ("the server's switch is off", |db, _| server_streams(db, false), |db, _| server_streams(db, true), "Live streaming is turned off on this server"),
        ("their role may not", |db, _| role_streams(db, "", false), |db, _| role_streams(db, "", true), "Your role on this server, Unverified, may not"),
    ];
    for (n, (way, bar, lift, why)) in ways.into_iter().enumerate() {
        let s = studio(&format!("live_access_{n}"), 40 + n as u8).await;
        let (first, said) = s.go_live().await;
        assert_eq!(said["ok"], true, "on a new server: {said}");
        drop(first);
        bar(&s.state.db, &s.key);
        let (_, said) = s.go_live().await;
        assert_eq!(said["ok"], false, "{way}: went live");
        assert!(said["error"].as_str().unwrap_or("").starts_with(why), "{way}: told why: {said}");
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

/// A database from before holds Stream switched off, for the server and for most roles, from when Go Live
/// asked neither. Opened by this code both start on, for a role someone made too, so the day Go
/// Live begins to ask changes nothing; and an off saved from then on stays off when the server restarts.
///
/// Seen red 2026-12-23 without the step that makes the two columns again: "the server's switch".
#[test]
fn both_streaming_settings_start_on_and_an_off_saved_since_stays() {
    let path = humanity_core::test_temp::db("live_access_upgrade");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/relay_v0_1456.sql"))).expect("the older database loads");
        conn.execute_batch("INSERT INTO roles (id, label, color, trust_level, built_in, can_stream, can_upload, can_voice, base_tier) VALUES ('family', 'Family', '#7E57C2', 1, 0, 0, 1, 1, 'verified');").unwrap();
        let off = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(off("SELECT COUNT(*) FROM server_settings WHERE video_streaming_enabled = 0"), 1, "it was off");
        assert_eq!(off("SELECT COUNT(*) FROM roles WHERE can_stream = 0"), 4, "and off for four roles");
    }
    let streaming = |db: &Storage| -> Vec<String> { db.list_roles().unwrap().into_iter().filter(|r| r.can_stream).map(|r| r.id).collect() };
    let db = Storage::open(&path).expect("the older database opens");
    assert!(db.get_server_settings().unwrap().video_streaming_enabled, "the server's switch");
    let mut all = streaming(&db);
    all.sort();
    assert_eq!(all, ["admin", "donor", "family", "mod", "unverified", "verified"], "every role");
    server_streams(&db, false);
    role_streams(&db, "family", false);
    drop(db);
    let db = Storage::open(&path).expect("and opens again");
    assert!(!db.get_server_settings().unwrap().video_streaming_enabled, "an owner's off stays off");
    assert_eq!(streaming(&db).len(), 5, "a role's too");
}
