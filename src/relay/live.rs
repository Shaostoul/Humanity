//! Live video fanout (v0.853.0).
//!
//! A dedicated BINARY WebSocket path for live streaming, deliberately isolated
//! from the chat relay. It does NOT touch `relay.rs`, does NOT go through
//! `broadcast_tx` (that is a JSON enum re-serialized per socket, which would mean
//! base64-in-JSON video), and does NOT go through the chat WS (which is text-only
//! with a 128 KB cap behind a Fibonacci rate limiter).
//!
//! Topology: one publisher -> relay -> N viewers. This is a simple fanout, not an
//! SFU. VPS egress is the ceiling (bitrate x viewers); HLS is the answer when that
//! bites, not more WebRTC. See `docs/design/streaming.md`.
//!
//! ## Wire format
//!
//! Every frame is one binary WebSocket message:
//!
//! ```text
//! [1 byte tag][8 bytes PTS micros, big-endian][payload...]
//! ```
//!
//! | tag | meaning                                                        |
//! |-----|----------------------------------------------------------------|
//! | 0   | codec config (H.264 avcC / SPS+PPS). Cached, replayed to joiners |
//! | 1   | keyframe. Cached, replayed to joiners                            |
//! | 2   | delta frame                                                      |
//! | 3   | audio                                                            |
//!
//! The envelope is codec-agnostic on purpose: v1 ships MJPEG (every frame is a
//! keyframe, tag 1, no config), and the H.264 upgrade is a payload swap on the
//! same transport rather than a rewrite.
//!
//! ## The detail that makes or breaks it
//!
//! We cache the last codec-config and the last keyframe per stream and replay them
//! to each joining viewer immediately. Without that, a viewer who joins mid-GOP
//! stares at a black canvas until the next keyframe.
//!
//! ## Auth
//!
//! The publisher authenticates IN-BAND: the first WS message must be a JSON auth
//! frame. It is deliberately NOT a query string, because the Dilithium key (3904
//! hex chars) plus signature (~6600) makes a ~10 KB URL, which nginx rejects with
//! HTTP 414 (this exact bug bit the admin-stats route). A WS upgrade cannot carry
//! a body, so in-band is the only correct place for it.
//!
//! The stream id is the publisher's REGISTERED NAME, resolved server-side from the
//! signing key. You cannot publish to someone else's stream id, and no admin role
//! is required: anyone with a registered name can stream on their own name, unless
//! they are muted or banned here, or the server's Stream switch or their role's is
//! off ([`kept_off`]), each of which also ends a stream already going.

use axum::{
    extract::{Path, State, ws::{Message, WebSocket, WebSocketUpgrade}},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, RwLock};
use tracing::{info, warn};

use crate::relay::handlers::{mute, voice_access::ASK_AGAIN_SECS};
use crate::relay::relay::RelayState;

/// Largest single frame we will relay. A 720p MJPEG keyframe is ~100-200 KB;
/// an H.264 keyframe is far smaller. 2 MB is generous headroom and still bounds
/// the blast radius of a hostile/buggy publisher.
const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;

/// How long a publisher has to send its auth frame before we hang up.
const AUTH_TIMEOUT: Duration = Duration::from_secs(10);

/// Per-viewer queue depth. Live video is drop-tolerant: a viewer that falls
/// behind should SKIP to the present, not accumulate latency. `broadcast` gives
/// us exactly that via `RecvError::Lagged`.
const VIEWER_QUEUE: usize = 64;

/// Longest a stream title may be. The publisher is authenticated but not trusted:
/// the title is echoed to every unauthenticated /api/live poller, so an unbounded
/// one is a memory + egress amplifier. 200 chars is plenty for a human title.
const MAX_TITLE_LEN: usize = 200;

/// Per-stream viewer ceiling. This fanout is not an SFU: every viewer is a unicast
/// copy, so VPS egress is the real limit (bitrate x viewers). This caps the blast
/// radius of a viewer flood on a live stream; beyond it, new viewers are turned away
/// with an honest "at capacity" rather than being allowed to exhaust the server.
/// HLS is the answer for a genuinely large audience (see docs/design/streaming.md).
const MAX_VIEWERS_PER_STREAM: usize = 200;

/// Truncate a caller-supplied title to a safe length on a char boundary.
fn clamp_title(s: &str) -> String {
    if s.len() <= MAX_TITLE_LEN {
        return s.to_string();
    }
    s.char_indices()
        .take_while(|(i, _)| *i < MAX_TITLE_LEN)
        .map(|(_, c)| c)
        .collect()
}

/// One live stream, keyed by the publisher's registered name.
pub struct LiveStream {
    /// Byte fanout to viewers. Arc so a frame is cloned once, not per viewer.
    tx: broadcast::Sender<Arc<[u8]>>,
    /// Last codec-config frame (tag 0), replayed to joining viewers.
    config: std::sync::Mutex<Option<Arc<[u8]>>>,
    /// Last keyframe (tag 1), replayed to joining viewers so they see a picture
    /// immediately instead of waiting out the GOP.
    /// reuse: the live stream's latest keyframe, replayed to a viewer who joins: the stream's own
    /// state, not a result kept to save work.
    last_key: std::sync::Mutex<Option<Arc<[u8]>>>,
    /// Current viewer count.
    viewers: Arc<AtomicUsize>,
    /// Operator-supplied title.
    title: std::sync::Mutex<String>,
    /// The stream's bound chat room (studio-watch design: the pairing is
    /// METADATA declared at go-live, never guesswork). Defaults to
    /// #live-<name> when the publisher does not pick one.
    chat: std::sync::Mutex<String>,
    /// When the publisher connected.
    started: Instant,
    /// Total frames relayed (diagnostics).
    frames: AtomicUsize,
}

/// Registry of live streams. Lives on `RelayState`.
#[derive(Default)]
pub struct LiveRegistry {
    streams: RwLock<HashMap<String, Arc<LiveStream>>>,
}

impl LiveRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    async fn get(&self, id: &str) -> Option<Arc<LiveStream>> {
        self.streams.read().await.get(id).cloned()
    }

    /// Public snapshot for the status API.
    pub async fn snapshot(&self) -> Vec<serde_json::Value> {
        self.streams
            .read()
            .await
            .iter()
            .map(|(id, s)| {
                serde_json::json!({
                    "id": id,
                    "title": s.title.lock().map(|t| t.clone()).unwrap_or_default(),
                    "chat": s.chat.lock().map(|c| c.clone()).unwrap_or_default(),
                    "viewers": s.viewers.load(Ordering::Relaxed),
                    "uptime_secs": s.started.elapsed().as_secs(),
                    "frames": s.frames.load(Ordering::Relaxed),
                })
            })
            .collect()
    }
}

/// The publisher's first WS message.
#[derive(Deserialize)]
pub(crate) struct AuthFrame {
    key: String,
    timestamp: u64,
    sig: String,
    #[serde(default)]
    title: String,
    /// Bound chat room, optional: empty means "give me the default". The
    /// field is additive, so pre-v0.1151 publishers keep working unchanged.
    #[serde(default)]
    chat: String,
}

/// `GET /live/pub` - publisher socket. Stream id comes from the signing key's
/// registered name, so it is not in the path (nothing to spoof).
pub async fn pub_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<RelayState>>,
    headers: axum::http::HeaderMap,
    connect: Option<axum::Extension<axum::extract::ConnectInfo<std::net::SocketAddr>>>,
    direct: Option<axum::Extension<crate::relay::client_addr::DirectPeer>>,
    door: Option<axum::Extension<crate::relay::audience::Door>>,
) -> impl IntoResponse {
    // The address the publisher connected to, which its signed auth frame must name, and where it
    // came from (audience.rs `Arrival`).
    let arrival = crate::relay::audience::Arrival::from_parts(&headers, connect.map(|c| c.0 .0), direct.map(|d| d.0), door.map(|d| d.0));
    ws.max_message_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| publisher_loop(socket, state, arrival))
}

/// `GET /live/sub/{stream}` - viewer socket. Unauthenticated by design: a live
/// stream is public.
pub async fn sub_handler(
    ws: WebSocketUpgrade,
    Path(stream): Path<String>,
    State(state): State<Arc<RelayState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| viewer_loop(socket, state, stream))
}

/// `GET /api/live` - what is live right now.
pub async fn list_handler(State(state): State<Arc<RelayState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "streams": state.live.snapshot().await }))
}

/// Verify the publisher's auth frame and resolve its stream id (= registered name).
/// Returns None if the signature, freshness, or name lookup fails.
pub(crate) async fn authenticate(state: &Arc<RelayState>, auth: &AuthFrame, arrival: &crate::relay::audience::Arrival) -> Option<String> {
    // Fresh, signed as a request (never a chat line's shape), and used once: the same signed auth
    // frame cannot be reused to hijack the stream inside the freshness window (signed_request.rs).
    if let Err(why) = crate::relay::signed_request::check_for(state, arrival, &auth.key, auth.timestamp, &auth.sig, "live_publish", "live_publish").await {
        warn!("live: publisher auth rejected ({})", why.code());
        return None;
    }

    // The stream id IS the publisher's registered name. Resolved server-side, so
    // a publisher cannot claim someone else's id.
    match state.db.current_name_for_key(&auth.key) {
        Ok(Some(name)) => Some(name.to_lowercase()),
        _ => {
            warn!("live: publisher auth rejected (key has no registered name)");
            None
        }
    }
}

/// Why `key` may not stream live video here, in the words they are told; None when they may. Two settings
/// decide, both on until an admin turns one off in Server settings, the Roles table's Stream column: the
/// server's own switch (its "Server master" row) and then their role's (docs/design/roles-system.md).
fn stream_refusal(db: &crate::relay::storage::Storage, key: &str) -> Option<String> {
    if !db.get_server_settings().is_ok_and(|s| s.video_streaming_enabled) {
        return Some("Live streaming is turned off on this server. One of its admins can turn it on in Server settings.".to_string());
    }
    let role = db.role_def(&db.get_role(key).unwrap_or_default());
    (!role.can_stream).then(|| format!("Your role on this server, {}, may not stream live video. One of its admins can change that in Server settings.", role.label))
}

/// Why `key` may not be live here, in the words they are told; None when they may.
fn kept_off(db: &crate::relay::storage::Storage, key: &str) -> Option<String> {
    mute::silenced(db, key).map(String::from).or_else(|| stream_refusal(db, key))
}

async fn publisher_loop(mut socket: WebSocket, state: Arc<RelayState>, arrival: crate::relay::audience::Arrival) {
    // --- Phase 1: in-band auth (see module docs for why not a query string).
    let first = match tokio::time::timeout(AUTH_TIMEOUT, socket.recv()).await {
        Ok(Some(Ok(Message::Text(t)))) => t,
        _ => {
            let _ = socket
                .send(Message::Text(r#"{"ok":false,"error":"expected auth frame"}"#.into()))
                .await;
            return;
        }
    };
    let Ok(auth) = serde_json::from_str::<AuthFrame>(&first) else {
        let _ = socket
            .send(Message::Text(r#"{"ok":false,"error":"malformed auth frame"}"#.into()))
            .await;
        return;
    };
    let Some(id) = authenticate(&state, &auth, &arrival).await else {
        let _ = socket
            .send(Message::Text(r#"{"ok":false,"error":"unauthorized"}"#.into()))
            .await;
        return;
    };

    if let Some(why) = kept_off(&state.db, &auth.key) {
        let _ = socket.send(Message::Text(serde_json::json!({ "ok": false, "error": why }).to_string().into())).await;
        return;
    }

    // --- Phase 2: claim the stream slot. One publisher per id; a second
    // connection for the same name replaces the first (reconnect after a crash
    // must not be locked out by its own zombie socket).
    let (tx, _) = broadcast::channel(VIEWER_QUEUE);
    let stream = Arc::new(LiveStream {
        tx,
        config: std::sync::Mutex::new(None),
        last_key: std::sync::Mutex::new(None),
        viewers: Arc::new(AtomicUsize::new(0)),
        title: std::sync::Mutex::new(if auth.title.is_empty() {
            format!("{id} is live")
        } else {
            clamp_title(&auth.title)
        }),
        chat: std::sync::Mutex::new(if auth.chat.is_empty() {
            format!("#live-{id}")
        } else {
            clamp_title(&auth.chat)
        }),
        started: Instant::now(),
        frames: AtomicUsize::new(0),
    });
    state.live.streams.write().await.insert(id.clone(), stream.clone());
    // Nobody is named in the log: a stream's id is the streamer's name (tests/relay_log_privacy_lint.rs).
    info!("live: a stream started");

    let _ = socket
        .send(Message::Text(
            serde_json::json!({ "ok": true, "stream": id }).to_string().into(),
        ))
        .await;

    // --- Phase 3: pump frames. Whether they may be live is asked again while they are, as it is of
    // everyone in a voice room (voice_access.rs), so a mute, a ban or a switch turned off ends the stream.
    let mut ask_again = tokio::time::interval(Duration::from_secs(ASK_AGAIN_SECS));
    loop {
        let msg = tokio::select! {
            got = socket.recv() => match got {
                Some(Ok(msg)) => msg,
                _ => break,
            },
            _ = ask_again.tick() => {
                if kept_off(&state.db, &auth.key).is_some() {
                    break;
                }
                continue;
            }
        };
        match msg {
            Message::Binary(bytes) => {
                if bytes.len() < 9 || bytes.len() > MAX_FRAME_BYTES {
                    continue; // malformed or oversized: drop, do not kill the stream
                }
                let frame: Arc<[u8]> = Arc::from(bytes.as_ref());
                match frame[0] {
                    0 => *stream.config.lock().unwrap() = Some(frame.clone()),
                    1 => *stream.last_key.lock().unwrap() = Some(frame.clone()),
                    _ => {}
                }
                stream.frames.fetch_add(1, Ordering::Relaxed);
                // Err just means "no viewers right now" - that is not a failure.
                let _ = stream.tx.send(frame);
            }
            // A text frame from a live publisher is a title or chat-binding
            // update.
            Message::Text(t) => {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
                    if let Some(title) = v.get("title").and_then(|t| t.as_str()) {
                        *stream.title.lock().unwrap() = clamp_title(title);
                    }
                    if let Some(chat) = v.get("chat").and_then(|c| c.as_str()) {
                        if !chat.is_empty() {
                            *stream.chat.lock().unwrap() = clamp_title(chat);
                        }
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    // --- Phase 4: teardown. Only remove the entry if it is still OURS (a
    // reconnect may have replaced us, and we must not evict the new publisher).
    {
        let mut streams = state.live.streams.write().await;
        if let Some(cur) = streams.get(&id) {
            if Arc::ptr_eq(cur, &stream) {
                streams.remove(&id);
                info!(
                    "live: a stream ended after {}s, {} frames",
                    stream.started.elapsed().as_secs(),
                    stream.frames.load(Ordering::Relaxed)
                );
            }
        }
    }

    // TELL THE VIEWERS. Dropping the last `broadcast::Sender` would normally
    // wake them with `RecvError::Closed`, but every viewer holds its own
    // `Arc<LiveStream>` for as long as it is watching, so the sender outlives
    // this function and a viewer parked on `rx.recv()` would wait forever:
    // the socket stays open with nothing on it, and a wall screen sits on the
    // publisher's last frame indefinitely (found by the live-screen rig,
    // 2026-09-18). So say so explicitly. An EMPTY frame is unambiguous as the
    // sentinel: a real frame is at least a 9-byte header, and the pump loop
    // above drops anything shorter, so nothing else can ever produce one.
    //
    // This runs whether or not the entry was still ours: if a reconnect
    // replaced us, THIS stream object is dead too, and its viewers need to
    // reconnect to reach the new one.
    let _ = stream.tx.send(END_OF_STREAM.into());
}

/// The zero-length frame a publisher's teardown broadcasts so viewers stop
/// waiting (see the end of [`publisher_loop`] and the `Ok(frame)` arm of
/// [`viewer_loop`]).
const END_OF_STREAM: &[u8] = &[];

async fn viewer_loop(mut socket: WebSocket, state: Arc<RelayState>, id: String) {
    let id = id.to_lowercase();
    let Some(stream) = state.live.get(&id).await else {
        let _ = socket
            .send(Message::Text(r#"{"ok":false,"error":"not live"}"#.into()))
            .await;
        return;
    };

    // Turn away viewers past the per-stream ceiling BEFORE subscribing, so a flood
    // cannot exhaust server egress. This fanout is unicast (not an SFU), so every
    // viewer is another full copy of the bitrate; HLS is the path to a big audience.
    if stream.viewers.load(Ordering::Relaxed) >= MAX_VIEWERS_PER_STREAM {
        let _ = socket
            .send(Message::Text(r#"{"ok":false,"error":"at capacity"}"#.into()))
            .await;
        return;
    }

    let mut rx = stream.tx.subscribe();
    stream.viewers.fetch_add(1, Ordering::Relaxed);

    // Prime the viewer: codec config, then the last keyframe. THIS is what makes
    // the picture appear instantly instead of after a full GOP of black.
    let priming: Vec<Arc<[u8]>> = {
        let cfg = stream.config.lock().unwrap().clone();
        let key = stream.last_key.lock().unwrap().clone();
        cfg.into_iter().chain(key).collect()
    };
    let mut ok = true;
    for frame in priming {
        if socket.send(Message::Binary(frame.to_vec().into())).await.is_err() {
            ok = false;
            break;
        }
    }

    while ok {
        match rx.recv().await {
            Ok(frame) => {
                // The publisher's teardown sentinel (see `END_OF_STREAM`):
                // the stream is over, so close rather than hold a socket
                // that will never carry another frame. The client reads the
                // close as "the stream ended" and, if it is a wall screen,
                // retries later and is told "not live".
                if frame.is_empty() {
                    break;
                }
                if socket.send(Message::Binary(frame.to_vec().into())).await.is_err() {
                    break;
                }
            }
            // This viewer fell behind. For live video the right answer is to skip
            // to the present, not to replay stale frames or disconnect them.
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }

    stream.viewers.fetch_sub(1, Ordering::Relaxed);
}

#[cfg(test)]
#[path = "live_access_tests.rs"]
mod live_access_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The frame header is the contract between the app, the relay, and the web
    /// viewer. If this changes, all three change together.
    #[test]
    fn frame_header_is_tag_plus_be_micros() {
        let mut f = Vec::new();
        f.push(1u8); // keyframe
        f.extend_from_slice(&1_234_567u64.to_be_bytes());
        f.extend_from_slice(b"payload");

        assert_eq!(f[0], 1);
        let pts = u64::from_be_bytes(f[1..9].try_into().unwrap());
        assert_eq!(pts, 1_234_567);
        assert_eq!(&f[9..], b"payload");
        assert!(f.len() >= 9, "a valid frame is at least a header");
    }

    #[test]
    fn clamp_title_bounds_length_on_a_char_boundary() {
        assert_eq!(clamp_title("short"), "short");
        let long = "x".repeat(500);
        assert_eq!(clamp_title(&long).len(), MAX_TITLE_LEN);
        // Multi-byte chars must not be split mid-codepoint (would panic or corrupt).
        let emoji = "a live stream ".to_string() + &"emoji test with lots of text ".repeat(20);
        let clamped = clamp_title(&emoji);
        assert!(clamped.len() <= MAX_TITLE_LEN);
        assert!(std::str::from_utf8(clamped.as_bytes()).is_ok(), "must stay valid UTF-8");
    }

    #[tokio::test]
    async fn registry_starts_empty_and_snapshots_cleanly() {
        let reg = LiveRegistry::new();
        assert!(reg.snapshot().await.is_empty());
        assert!(reg.get("nobody").await.is_none());
    }

    /// End to end, in-process, over a real TCP socket: a publisher authenticates with
    /// a Dilithium signature, publishes a frame, and a viewer receives it byte for
    /// byte. Then a SECOND viewer joins late and is immediately primed with the
    /// cached keyframe rather than waiting for the next one.
    ///
    /// This is the test that would have caught every way this feature can be subtly
    /// broken: a bad preimage, an unregistered name, the fanout dropping the payload,
    /// or the priming cache not being replayed to late joiners.
    #[tokio::test]
    async fn publish_authenticates_fans_out_and_primes_a_late_viewer() {
        use axum::routing::get;
        use futures::{SinkExt, StreamExt};

        // --- A relay with one registered name, "streamer", owned by a test key.
        let db = crate::relay::storage::Storage::open_temp("live");

        let seed = [7u8; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let pubkey = hex::encode(dil.public_key());
        db.register_name("streamer", &pubkey).expect("register name");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(RelayState::new(db));
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
        let registry_handle = state.clone();
        let app = axum::Router::new()
            .route("/ws/live/pub", get(pub_handler))
            .route("/ws/live/sub/{stream}", get(sub_handler))
            .with_state(state);

        tokio::spawn(async move {
            axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap();
        });

        // --- Publisher: connect, then authenticate IN-BAND.
        let (mut pubsock, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/pub"))
                .await
                .expect("publisher connects");

        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        // The exact preimage the relay verifies: hum/request/v2, this relay's address, live_publish, the time.
        let sig = hex::encode(dil.sign(crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), "live_publish", ts).as_bytes()));
        let auth = serde_json::json!({
            "key": pubkey, "timestamp": ts, "sig": sig, "title": "Test stream",
        });
        pubsock
            .send(tokio_tungstenite::tungstenite::Message::Text(auth.to_string().into()))
            .await
            .unwrap();

        let reply = pubsock.next().await.unwrap().unwrap().into_text().unwrap();
        let v: serde_json::Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(v["ok"], true, "relay rejected a valid publisher: {reply}");
        assert_eq!(
            v["stream"], "streamer",
            "the stream id must be the key's REGISTERED NAME, resolved server-side"
        );

        // --- The directory carries the chat binding (v0.1151): the auth frame
        // above sent none, so the relay must have bound the default room.
        let snap = registry_handle.live.snapshot().await;
        assert_eq!(snap.len(), 1);
        assert_eq!(
            snap[0]["chat"], "#live-streamer",
            "an unbound go-live must default its chat room to #live-<name>"
        );

        // --- Viewer 1 subscribes BEFORE any frame is sent.
        let (mut viewer1, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/sub/streamer"))
                .await
                .expect("viewer connects");

        // Give the viewer time to register with the broadcast channel; otherwise the
        // frame below can be sent before anyone is listening and this races.
        tokio::time::sleep(Duration::from_millis(150)).await;

        // --- Publish one keyframe.
        let mut frame = vec![1u8]; // tag 1 = keyframe
        frame.extend_from_slice(&12_345u64.to_be_bytes()); // PTS
        frame.extend_from_slice(b"fake-jpeg-bytes");
        pubsock
            .send(tokio_tungstenite::tungstenite::Message::Binary(frame.clone().into()))
            .await
            .unwrap();

        // --- Viewer 1 gets it, byte for byte.
        let got = tokio::time::timeout(Duration::from_secs(3), viewer1.next())
            .await
            .expect("viewer received a frame before the timeout")
            .unwrap()
            .unwrap();
        assert_eq!(
            got.into_data().to_vec(),
            frame,
            "the fanout must deliver the frame unmodified"
        );

        // --- Viewer 2 joins LATE. It must be primed with the cached keyframe
        // immediately rather than staring at black until the next one.
        let (mut viewer2, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/sub/streamer"))
                .await
                .expect("late viewer connects");

        let primed = tokio::time::timeout(Duration::from_secs(3), viewer2.next())
            .await
            .expect("a late viewer must be primed without waiting for the next keyframe")
            .unwrap()
            .unwrap();
        assert_eq!(
            primed.into_data().to_vec(),
            frame,
            "the late viewer must receive the CACHED keyframe"
        );
    }

    /// WHEN THE PUBLISHER STOPS, THE VIEWERS ARE TOLD. Found by the
    /// live-screen rig (2026-09-18): a wall screen sat on the last frame of a
    /// stopped stream forever, still reporting itself connected, because
    /// every viewer holds its own `Arc<LiveStream>`, so dropping the
    /// publisher's copy never closes the broadcast channel and a viewer
    /// parked on `rx.recv()` never wakes. The teardown now broadcasts an
    /// empty sentinel frame and viewers close on it.
    ///
    /// Red proof: delete the `stream.tx.send(END_OF_STREAM...)` line at the
    /// end of `publisher_loop` (or the `frame.is_empty()` arm in
    /// `viewer_loop`) and the viewer's `next()` below waits out its timeout
    /// with the socket still open.
    #[tokio::test]
    async fn a_viewer_is_closed_when_the_publisher_stops() {
        use axum::routing::get;
        use futures::{SinkExt, StreamExt};

        let db = crate::relay::storage::Storage::open_temp("live_end");

        let seed = [11u8; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let pubkey = hex::encode(dil.public_key());
        db.register_name("streamer", &pubkey).expect("register name");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(RelayState::new(db));
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
        let app = axum::Router::new()
            .route("/ws/live/pub", get(pub_handler))
            .route("/ws/live/sub/{stream}", get(sub_handler))
            .with_state(state);
        tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });

        // Publisher up, one keyframe out.
        let (mut pubsock, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/pub"))
                .await
                .expect("publisher connects");
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let sig = hex::encode(dil.sign(crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), "live_publish", ts).as_bytes()));
        pubsock
            .send(tokio_tungstenite::tungstenite::Message::Text(
                serde_json::json!({ "key": pubkey, "timestamp": ts, "sig": sig, "title": "" })
                    .to_string()
                    .into(),
            ))
            .await
            .unwrap();
        let reply = pubsock.next().await.unwrap().unwrap().into_text().unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&reply).unwrap()["ok"],
            true
        );

        let (mut viewer, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/sub/streamer"))
                .await
                .expect("viewer connects");
        tokio::time::sleep(Duration::from_millis(150)).await;
        let mut frame = vec![1u8];
        frame.extend_from_slice(&1u64.to_be_bytes());
        frame.extend_from_slice(b"jpeg");
        pubsock
            .send(tokio_tungstenite::tungstenite::Message::Binary(frame.into()))
            .await
            .unwrap();
        let got = tokio::time::timeout(Duration::from_secs(3), viewer.next())
            .await
            .expect("the viewer gets the frame")
            .unwrap()
            .unwrap();
        assert!(got.is_binary());

        // The publisher goes away.
        pubsock.close(None).await.unwrap();

        // The viewer's socket must END. Anything still arriving is drained
        // until the stream closes; waiting out this timeout IS the bug.
        let ended = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                match viewer.next().await {
                    None => return true,
                    Some(Err(_)) => return true,
                    Some(Ok(tokio_tungstenite::tungstenite::Message::Close(_))) => return true,
                    // The sentinel must never reach a client as a frame.
                    Some(Ok(m)) if m.is_binary() => {
                        assert!(!m.into_data().is_empty(), "the end sentinel must not be forwarded as a frame");
                    }
                    Some(Ok(_)) => {}
                }
            }
        })
        .await;
        assert_eq!(
            ended,
            Ok(true),
            "a viewer must be closed when its publisher stops, not left waiting on a dead stream"
        );
    }

    /// A key with no registered name cannot publish. The stream id is the name, so
    /// without one there is nothing to publish to -- and allowing it would let an
    /// anonymous key squat an id.
    #[tokio::test]
    async fn an_unregistered_key_cannot_publish() {
        use axum::routing::get;
        use futures::{SinkExt, StreamExt};

        let db = crate::relay::storage::Storage::open_temp("live_unreg");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(RelayState::new(db));
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));

        let app = axum::Router::new()
            .route("/ws/live/pub", get(pub_handler))
            .with_state(state);
        tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });

        // A valid signature from a key nobody has registered a name for.
        let seed = [9u8; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let sig = hex::encode(dil.sign(crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), "live_publish", ts).as_bytes()));

        let (mut sock, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/pub"))
                .await
                .unwrap();
        sock.send(tokio_tungstenite::tungstenite::Message::Text(
            serde_json::json!({
                "key": hex::encode(dil.public_key()), "timestamp": ts, "sig": sig, "title": "",
            })
            .to_string()
            .into(),
        ))
        .await
        .unwrap();

        let reply = sock.next().await.unwrap().unwrap().into_text().unwrap();
        let v: serde_json::Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(v["ok"], false, "an unregistered key must be refused");
    }

    /// A forged signature must be refused. This is the whole authorization gate: if
    /// it passes, anyone can broadcast as anyone.
    #[tokio::test]
    async fn a_bad_signature_cannot_publish() {
        use axum::routing::get;
        use futures::{SinkExt, StreamExt};

        let db = crate::relay::storage::Storage::open_temp("live_forge");

        let seed = [7u8; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let pubkey = hex::encode(dil.public_key());
        // The name IS registered -- only the signature is wrong.
        db.register_name("streamer", &pubkey).expect("register name");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(RelayState::new(db));
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap()));
        let app = axum::Router::new()
            .route("/ws/live/pub", get(pub_handler))
            .with_state(state);
        tokio::spawn(async move { axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap() });

        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let (mut sock, _) =
            tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws/live/pub"))
                .await
                .unwrap();
        sock.send(tokio_tungstenite::tungstenite::Message::Text(
            serde_json::json!({
                "key": pubkey, "timestamp": ts, "sig": "00".repeat(3309), "title": "",
            })
            .to_string()
            .into(),
        ))
        .await
        .unwrap();

        let reply = sock.next().await.unwrap().unwrap().into_text().unwrap();
        let v: serde_json::Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(v["ok"], false, "a forged signature must never be accepted");
    }

    #[tokio::test]
    async fn a_joining_viewer_is_primed_with_config_then_keyframe() {
        let (tx, _) = broadcast::channel(8);
        let s = Arc::new(LiveStream {
            tx,
            config: std::sync::Mutex::new(Some(Arc::from(&[0u8, 0, 0, 0, 0, 0, 0, 0, 0, 9][..]))),
            last_key: std::sync::Mutex::new(Some(Arc::from(&[1u8, 0, 0, 0, 0, 0, 0, 0, 0, 7][..]))),
            viewers: Arc::new(AtomicUsize::new(0)),
            title: std::sync::Mutex::new("t".into()),
            chat: std::sync::Mutex::new("#live-t".into()),
            started: Instant::now(),
            frames: AtomicUsize::new(0),
        });

        let priming: Vec<Arc<[u8]>> = {
            let cfg = s.config.lock().unwrap().clone();
            let key = s.last_key.lock().unwrap().clone();
            cfg.into_iter().chain(key).collect()
        };

        assert_eq!(priming.len(), 2, "config and keyframe both replayed");
        assert_eq!(priming[0][0], 0, "config goes first");
        assert_eq!(priming[1][0], 1, "then the keyframe");
    }
}
