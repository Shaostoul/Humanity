// Calls through the server on a network that blocks UDP (2026-12-08, the village pilot's "calls
// over TCP/TLS 443", docs/design/mobile-pilot.md C3; why this shape:
// docs/reference/research/2026-12-08-calls-over-443/README.md). It lives with the GUI's crossing
// tests (mod.rs there says why) because it reaches the network side (the app's WebrtcManager and
// its reader of the relay's credentials) and the server (its forwarder, its TURN-over-TCP listener
// and its credentials) together.
//
// WHAT RUNS. The relay's own call forwarder as `call_forwarder::start` runs it when the operator
// set TURN_TLS_HOST: `serve_with_streams` over `Forwarder`, with `call_stream::accept_loop` taking
// TURN over TCP on 127.0.0.1, credentials minted by the relay's own `CallKeys` and offered in the
// relay's own wire shape (`RelayMessage::CallCredentials`, `CallService::urls`). Two of the app's
// WebrtcManagers, each reading its credentials with `call_relay::parse_reply` the app's way, call
// each other with relay-only ICE as the product runs. A side "on a network that blocks UDP" is
// given a UDP forwarder address where a socket listens and never answers (exactly what a client
// meets when its network drops UDP: silence), so the only way it reaches the forwarder is the
// stream route the credentials offer.
//
// WHAT IS STOOD IN. nginx: in production people reach the stream route as TURN over TLS on port
// 443 (turns:turn.<domain>:443), nginx ends the TLS and passes the plain TURN stream to the relay's
// loopback listener with a PROXY header. Here the app is offered `turn:127.0.0.1:<port>?
// transport=tcp`, the same stream without the TLS layer. The app's TLS layer (rustls, ALPN
// stun.turn, the certificate check) has its own tests against a real TLS server in
// net/turn_stream_tests.rs; nginx's part is configuration (scripts/nginx/humanity-stream.conf),
// checked by scripts/tests/calls-over-443.test.js and on the server by `nginx -t`.

use std::net::{Ipv4Addr, UdpSocket};
use std::thread;
use std::time::{Duration, Instant};

use crate::net::call_relay::{self, Reply};
use crate::net::webrtc::{WebrtcEvent, WebrtcHandle, WebrtcManager, CALL_ROOM_ID};
use crate::relay::call_credentials::{CallCredentials as RelayCredentials, CallService, CREDENTIAL_TTL_SECS};
use crate::relay::call_forwarder::{serve_with_streams, Forwarder};
use crate::relay::call_stream;
use crate::relay::relay::RelayMessage;

/// How long a call may take to connect and carry sound both ways: the stream route opens after
/// three seconds of silence over UDP (`turn::STREAM_AFTER`), then the allocation, ICE and DTLS.
const CALL_WAIT: Duration = Duration::from_secs(30);

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The relay's forwarder with its TURN-over-TCP listener, on loopback.
struct Server {
    service: CallService,
    _runtime: tokio::runtime::Runtime,
}

impl Server {
    fn start() -> Server {
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().expect("a runtime for the forwarder");
        let service = CallService::default();
        let socket = runtime.block_on(tokio::net::UdpSocket::bind("127.0.0.1:0")).expect("the forwarder on loopback");
        let port = socket.local_addr().unwrap().port();
        service.set_listening("127.0.0.1", port);
        // As `call_forwarder::start_from` does with TURN_TLS_HOST set, but offering the plain stream
        // (no nginx here to end the TLS).
        let listener = runtime.block_on(call_stream::listen(0)).expect("the TURN-over-TCP listener on loopback");
        let tcp_port = listener.local_addr().unwrap().port();
        service.set_stream_url(&format!("turn:127.0.0.1:{tcp_port}?transport=tcp"));
        let (tx, rx) = tokio::sync::mpsc::channel(call_stream::EVENTS_QUEUE);
        runtime.spawn(call_stream::accept_loop(listener, tx));
        let forwarder = Forwarder::new(service.keys().clone(), Some(Ipv4Addr::LOCALHOST), port, Instant::now());
        runtime.spawn(serve_with_streams(socket, forwarder, Some(rx)));
        Server { service, _runtime: runtime }
    }

    /// The credentials `me` gets for its call with `other`, read the app's way.
    fn credentials(&self, me: &str, other: &str) -> crate::net::call_relay::CallCredentials {
        let keys = self.service.keys();
        let (username, credential) = keys.issue(&keys.call_scope(me, other), unix_now());
        let creds = RelayCredentials {
            call: Some(other.to_string()),
            urls: self.service.urls().expect("the forwarder listens"),
            username,
            credential,
            ttl: CREDENTIAL_TTL_SECS,
            ..Default::default()
        };
        let frame = serde_json::to_value(RelayMessage::CallCredentials { to: me.to_string(), creds }).unwrap();
        match call_relay::parse_reply(&frame) {
            Some(Reply::Granted(creds)) => creds,
            other => panic!("the app could not read the relay's call credentials: {other:?}"),
        }
    }
}

/// One side of the call: its app, and the silent socket standing in for its UDP route when its
/// network blocks UDP.
struct Side {
    key: &'static str,
    app: WebrtcHandle,
    blackhole: Option<UdpSocket>,
    events: Vec<WebrtcEvent>,
}

impl Side {
    fn start(key: &'static str, udp_blocked: bool) -> Side {
        let blackhole = udp_blocked.then(|| {
            let s = UdpSocket::bind("127.0.0.1:0").expect("a silent socket on loopback");
            s.set_nonblocking(true).unwrap();
            s
        });
        Side { key, app: WebrtcManager::start_on(key.into(), String::new(), "127.0.0.1:0"), blackhole, events: Vec::new() }
    }

    fn use_credentials(&self, server: &Server, other: &str) {
        let mut creds = server.credentials(self.key, other);
        assert!(creds.stream.is_some(), "the relay offers the stream route beside UDP: {:?}", server.service.urls());
        if let Some(hole) = &self.blackhole {
            // The network drops UDP: the forwarder's address answers nothing.
            creds.turn_server = hole.local_addr().unwrap().to_string();
        }
        self.app.use_relay(creds);
    }

    fn heard(&self, from: &str, payload: &[u8]) -> bool {
        self.events.iter().any(|e| matches!(e, WebrtcEvent::VoiceFrame { peer, opus, .. } if peer == from && opus.as_slice() == payload))
    }

    fn connected(&self) -> bool {
        self.events.iter().any(|e| matches!(e, WebrtcEvent::VoiceConnected { .. }))
    }

    /// How the forwarder was reached, as the app reported it: Some(over the stream route).
    fn reached_over_stream(&self) -> Option<bool> {
        self.events.iter().find_map(|e| match e {
            WebrtcEvent::RelayReady { over_stream, .. } => Some(*over_stream),
            _ => None,
        })
    }

    /// How many datagrams the app sent toward the UDP route its network dropped.
    fn dropped_datagrams(&self) -> usize {
        let Some(hole) = &self.blackhole else { return 0 };
        let mut buf = [0u8; 2048];
        let mut n = 0;
        while hole.recv_from(&mut buf).is_ok() {
            n += 1;
        }
        n
    }

    fn story(&self) -> Vec<String> {
        self.events.iter().filter(|e| !matches!(e, WebrtcEvent::VoiceFrame { .. })).map(|e| format!("{e:?}")).collect()
    }
}

/// Pass each app's queued call signals to the other (the relay's chat socket's part).
fn pump(a: &mut Side, b: &mut Side) {
    for (from, to) in [(&*a, &*b), (&*b, &*a)] {
        for json in from.app.poll_outbound() {
            let v: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(v["type"], "webrtc_signal", "a call's signals wear the call envelope: {json}");
            to.app.submit_voice_signal(from.key.into(), CALL_ROOM_ID.into(), v["signal_type"].as_str().unwrap().into(), v["data"].clone());
        }
    }
    a.events.extend(a.app.poll_events());
    b.events.extend(b.app.poll_events());
}

/// A rings B; both reach the forwarder (each by its own route) and a frame crosses each way.
fn call(a_blocked: bool, b_blocked: bool) -> (Side, Side) {
    let server = Server::start();
    let mut a = Side::start("aa", a_blocked);
    let mut b = Side::start("bb", b_blocked);
    a.app.offer_to_voice("bb".into(), CALL_ROOM_ID.into());
    a.use_credentials(&server, "bb");
    b.use_credentials(&server, "aa");
    let (to_b, to_a) = (vec![0xC0, 0x01, 0xFF, 0xEE], vec![0xC0, 0x02, 0xFF, 0xEE]);
    let deadline = Instant::now() + CALL_WAIT;
    while Instant::now() < deadline && !(a.heard("bb", &to_a) && b.heard("aa", &to_b)) {
        pump(&mut a, &mut b);
        if a.connected() {
            a.app.send_voice("bb".into(), to_b.clone());
        }
        if b.connected() {
            b.app.send_voice("aa".into(), to_a.clone());
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        a.heard("bb", &to_a) && b.heard("aa", &to_b),
        "the call connected through the server and carried sound both ways (a: {:?}; b: {:?})",
        a.story(),
        b.story()
    );
    (a, b)
}

/// A person on a network that blocks UDP calls a person on an ordinary one. The blocked side's app
/// tries the forwarder over UDP, hears nothing, opens the stream route the relay offered and
/// allocates over it; the other side stays on UDP; the relay passes the call between a TCP
/// allocation and a UDP one, and sound crosses both ways. Each app says how it reached the server.
///
/// Seen red 2026-12-08, twice, each reverted: (1) with the call loop marking the stream's messages
/// as datagrams (`via_stream` false in step D), so the client drops every answer from the
/// forwarder: `the call connected through the server and carried sound both ways (a:
/// ["RelayUnavailable { scope: Call(\"bb\"), lost: false }"]; b: ["RelayReady { scope:
/// Call(\"aa\"), over_stream: false }"])`; (2) with `parse_reply` leaving the stream route empty:
/// the test's own check of the credentials, `the relay offers the stream route beside UDP:
/// Some(["turn:127.0.0.1:51070?transport=udp", "stun:127.0.0.1:51070",
/// "turn:127.0.0.1:53553?transport=tcp"])`.
#[test]
fn a_call_from_a_network_that_blocks_udp_goes_through_the_server_over_tcp() {
    let (a, b) = call(true, false);
    assert_eq!(a.reached_over_stream(), Some(true), "the blocked side says its call goes over the stream route: {:?}", a.story());
    assert_eq!(b.reached_over_stream(), Some(false), "the other side stays on UDP: {:?}", b.story());
    assert!(a.dropped_datagrams() > 0, "the blocked side tried UDP first (its datagrams went to the dropped route)");
}

/// Both people on networks that block UDP: both reach the forwarder over the stream route, and the
/// relay passes the call between two TCP allocations. Seen red 2026-12-08 with the first test's
/// red run (1): both sides "RelayUnavailable { .. lost: false }"; and with its run (2): the same
/// credentials check.
#[test]
fn a_call_between_two_networks_that_block_udp_goes_through_the_server_over_tcp() {
    let (a, b) = call(true, true);
    assert_eq!(a.reached_over_stream(), Some(true), "{:?}", a.story());
    assert_eq!(b.reached_over_stream(), Some(true), "{:?}", b.story());
}
