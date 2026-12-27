//! The onion door's tests (2026-11-29, onion.rs; docs/design/flood-defense.md section 12), run
//! with the relay battery (`just verify-relay`): the PROXY line's reader on its own, and the whole
//! path through a real relay served the way `run_relay` serves it (relay/mod.rs `serve_on`, its
//! main port and its onion door both on 127.0.0.1 only), with raw sockets writing the line Tor
//! would write.
//!
//! Red evidence for each, 2026-11-29, is in its comment.

use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message as WsMsg;

use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

use super::*;
use crate::relay::connections::{By, Found};
use crate::relay::flood::FloodSettings;
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

type Sock = tokio_tungstenite::WebSocketStream<TcpStream>;

const BOUND: Duration = Duration::from_secs(10);

/// The name the test relay answers to.
const HOST: &str = "relay.example.org";

struct Relay {
    state: Arc<RelayState>,
    port: u16,
    onion: u16,
}

/// A relay with `max` connection slots, served as `run_relay` serves (`serve_on`), its own port and
/// its onion door each on 127.0.0.1.
async fn relay(tag: &str, max: usize) -> Relay {
    let state = RelayState::new(Storage::open_temp(&format!("onion_{tag}")));
    state.flood.found(Found { places: max, by: By::Memory });
    state.flood.set_for_test(FloodSettings::default());
    let state = Arc::new(state);
    let main = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bound = main.local_addr().unwrap();
    let onion = listen(0).await;
    let onion_port = onion.local_addr().unwrap().port();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::from_settings(|k| (k == crate::relay::audience::PUBLIC_HOSTS_ENV).then(|| HOST.to_string()), bound));
    tokio::spawn(crate::relay::serve_on(state.clone(), main, None, Some(onion), std::future::pending()));
    Relay { state, port: bound.port(), onion: onion_port }
}

/// The PROXY line Tor writes for circuit `n` (its example's shape: tor(1)).
fn tor_line(n: u32) -> String {
    format!("PROXY TCP6 fc00:dead:beef:4dad::{:x}:{:x} ::1 65535 42\r\n", n >> 16, n & 0xffff)
}

/// Write `bytes` to a new connection to `port`, then read what comes back until the far end closes
/// or `BOUND` runs out: what was heard (empty for a close without a word).
async fn exchange(port: u16, bytes: &[u8]) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let _ = s.write_all(bytes).await;
    let mut got = Vec::new();
    let _ = tokio::time::timeout(BOUND, s.read_to_end(&mut got)).await;
    String::from_utf8_lossy(&got).into_owned()
}

/// One `GET path` (closing after it) by the onion door as circuit `n`: the status line heard.
async fn onion_get(r: &Relay, n: u32, path: &str) -> String {
    let req = format!("{}GET {path} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\n\r\n", tor_line(n));
    exchange(r.onion, req.as_bytes()).await.lines().next().unwrap_or_default().to_string()
}

/// A socket to `/ws` by the onion door as circuit `n`.
async fn open_onion(r: &Relay, n: u32) -> Sock {
    let mut tcp = TcpStream::connect(("127.0.0.1", r.onion)).await.unwrap();
    tcp.write_all(tor_line(n).as_bytes()).await.unwrap();
    let req = format!("ws://{HOST}/ws").into_client_request().unwrap();
    tokio_tungstenite::client_async(req, tcp).await.unwrap().0
}

/// A socket to `/ws` at the relay's own port from `address` (the test-only raw-peer header, which
/// stands in for the connection's own address: client_addr.rs).
async fn open_port(r: &Relay, address: &str) -> Sock {
    let tcp = TcpStream::connect(("127.0.0.1", r.port)).await.unwrap();
    let mut req = format!("ws://{HOST}/ws").into_client_request().unwrap();
    req.headers_mut().insert(crate::relay::client_addr::TEST_RAW_PEER, address.parse().unwrap());
    tokio_tungstenite::client_async(req, tcp).await.unwrap().0
}

/// What a socket let in and silent so far hears within `ms`: None for silence, "closed" when it was
/// closed, or the words it was given.
async fn heard(sock: &mut Sock, ms: u64) -> Option<String> {
    match tokio::time::timeout(Duration::from_millis(ms), sock.next()).await {
        Ok(Some(Ok(WsMsg::Close(_)))) | Ok(None) | Ok(Some(Err(_))) => Some("closed".into()),
        Ok(Some(Ok(m))) => Some(m.to_text().unwrap_or_default().to_string()),
        Err(_) => None,
    }
}

/// How many of `socks` were closed within `ms` each.
async fn closed_of(socks: &mut [Sock], ms: u64) -> usize {
    let mut closed = 0;
    for s in socks.iter_mut() {
        if heard(s, ms).await.as_deref() == Some("closed") {
            closed += 1;
        }
    }
    closed
}

/// Wait until the relay counts `n` sockets opening (not signed in yet).
async fn wait_for_opening(r: &Relay, n: u64) {
    let until = Instant::now() + BOUND;
    while Instant::now() < until {
        if r.state.flood.status(r.state.flood.most(), Instant::now())["slots"]["opening"].as_u64() == Some(n) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the relay never counted {n} sockets opening");
}

/// Wait until the relay has taken in `n` sockets that have not signed in: those still opening and
/// those it closed to make room. (Whether a socket closed another to come in is what a test asks,
/// so waiting for an opening count alone would decide it.)
async fn wait_for_taken(r: &Relay, n: u64) {
    let until = Instant::now() + BOUND;
    while Instant::now() < until {
        let st = r.state.flood.status(r.state.flood.most(), Instant::now());
        let taken = st["slots"]["opening"].as_u64().unwrap_or(0) + st["counts"]["closed_for_room"].as_u64().unwrap_or(0);
        if taken == n {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("the relay never took in {n} sockets");
}

/// The next frame `want` picks, or None when the socket closed or nothing came in time.
async fn next_where(sock: &mut Sock, want: impl Fn(&Value) -> bool) -> Option<Value> {
    tokio::time::timeout(BOUND, async {
        while let Some(Ok(msg)) = sock.next().await {
            if let Ok(Ok(f)) = msg.into_text().map(|t| serde_json::from_str::<Value>(&t)) {
                if want(&f) {
                    return Some(f);
                }
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
}

/// Sign in on `sock` as the key from `seed`: what came back (a peer or channel list when signed in).
async fn sign_in(sock: &mut Sock, seed: u8) -> Value {
    let kp = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32]));
    let key = hex::encode(kp.public_key());
    if sock.send(WsMsg::Text(json!({ "type": "identify", "public_key": key }).to_string().into())).await.is_err() {
        return json!({ "type": "closed" });
    }
    let Some(ch) = next_where(sock, |f| f["type"] == "identify_challenge" || f["type"] == "system").await else {
        return json!({ "type": "closed" });
    };
    let Some(nonce) = ch["nonce"].as_str().map(str::to_string) else { return ch };
    let proof = crate::relay::audience::test_identify_response(&kp, HOST, &nonce, &key);
    if sock.send(WsMsg::Text(proof.to_string().into())).await.is_err() {
        return json!({ "type": "closed" });
    }
    next_where(sock, |f| f["type"] == "peer_list" || f["type"] == "channel_list" || f["type"] == "system").await.unwrap_or(json!({ "type": "closed" }))
}

fn signed_in(f: &Value) -> bool {
    f["type"] == "peer_list" || f["type"] == "channel_list"
}

// ── The line on its own ──

/// THE LINE IS READ EXACTLY OR REFUSED. Tor's own example is a circuit (number 4294967295, as
/// tor(1) works it out); everything that is not `PROXY TCP6 <source> <destination> <port> <port>`
/// exactly, from Tor's circuit range, is refused: TCP4 and UNKNOWN, a source outside the range,
/// a doubled or trailing space, a lone LF or CR, a byte that is not printable US-ASCII, a port with
/// a leading zero or past 65535, an address with a dotted tail or a zone, a field too many, an HTTP
/// request line, and a line of 108 bytes.
///
/// Seen red 2026-11-29 with a lenient reader (the fields split on any run of whitespace and the
/// ports parsed by `str::parse`, as a quick reader would): "a doubled space is refused / left:
/// Ok(OnionCircuit(fc00:dead:beef:4dad::1)) / right: Err(NotTheFormat)".
#[test]
fn a_line_is_read_exactly_or_refused() {
    let tor = parse_line(b"PROXY TCP6 fc00:dead:beef:4dad::ffff:ffff ::1 65535 42\r\n").expect("Tor's own example");
    assert_eq!(tor.number(), 4_294_967_295);
    assert_eq!(tor.address(), "fc00:dead:beef:4dad::ffff:ffff".parse::<std::net::Ipv6Addr>().unwrap());
    assert_eq!(parse_line(tor_line(7).as_bytes()).map(|c| c.number()), Ok(7));
    let refused: &[(&[u8], Refused, &str)] = &[
        (b"PROXY TCP4 192.0.2.1 192.0.2.2 56324 443\r\n", Refused::NotTcp6, "TCP4"),
        (b"PROXY UNKNOWN\r\n", Refused::NotTcp6, "UNKNOWN, short"),
        (b"PROXY UNKNOWN fc00:dead:beef:4dad::1 ::1 1 2\r\n", Refused::NotTcp6, "UNKNOWN, long"),
        (b"PROXY TCP6 2001:db8::1 ::1 65535 42\r\n", Refused::NotACircuit, "a source outside Tor's range"),
        (b"PROXY TCP6 fc00:dead:beef:4dad:1::5 ::1 65535 42\r\n", Refused::NotACircuit, "outside the /96"),
        (b"PROXY  TCP6 fc00:dead:beef:4dad::1 ::1 65535 42\r\n", Refused::NotTheFormat, "a doubled space"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 42 \r\n", Refused::NotTheFormat, "a trailing space"),
        (b"proxy TCP6 fc00:dead:beef:4dad::1 ::1 65535 42\r\n", Refused::NotTheFormat, "lowercase"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 42\n", Refused::NotTheFormat, "a lone LF"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1\r ::1 65535 42\r\n", Refused::BadByte, "a lone CR"),
        (b"PROXY TCP6\tfc00:dead:beef:4dad::1 ::1 65535 42\r\n", Refused::BadByte, "a tab"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 4\xc3\xa92\r\n", Refused::BadByte, "not US-ASCII"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 042\r\n", Refused::NotTheFormat, "a leading zero"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65536 42\r\n", Refused::NotTheFormat, "a port past 65535"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 +5 42\r\n", Refused::NotTheFormat, "a signed port"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1.2.3.4 ::1 65535 42\r\n", Refused::NotTheFormat, "a dotted tail"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 fe80::1%lo 65535 42\r\n", Refused::NotTheFormat, "a zone"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 42 7\r\n", Refused::NotTheFormat, "a field too many"),
        (b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535\r\n", Refused::NotTheFormat, "a field too few"),
        (b"GET / HTTP/1.1\r\n", Refused::NotTheFormat, "an HTTP request line"),
    ];
    for (line, want, what) in refused {
        assert_eq!(parse_line(line), Err(*want), "{what} is refused");
    }
    let mut long = b"PROXY TCP6 fc00:dead:beef:4dad::1 ::1 65535 42".to_vec();
    long.resize(106, b'2');
    long.extend_from_slice(b"\r\n");
    assert_eq!(long.len(), 108);
    assert_eq!(parse_line(&long), Err(Refused::TooLong), "a line of 108 bytes is refused");
}

/// THE READER TAKES THE LINE AND NOTHING PAST IT, and gives up at 107 bytes with no line end.
///
/// Seen red 2026-11-29 with the length check off by one (`>` for `>=`, a budget of 108 bytes):
/// "and no more than 107 were read / left: 192 / right: 193".
#[tokio::test]
async fn the_reader_takes_the_line_and_nothing_past_it() {
    let mut wire: &[u8] = b"PROXY TCP6 fc00:dead:beef:4dad::2a ::1 65535 42\r\nGET / HTTP/1.1\r\n";
    let circuit = read_line(&mut wire).await.expect("a line");
    assert_eq!(circuit.number(), 0x2a);
    assert_eq!(wire, b"GET / HTTP/1.1\r\n", "nothing past the line was taken");
    let endless = vec![b'P'; 300];
    let mut wire: &[u8] = &endless;
    assert_eq!(read_line(&mut wire).await, Err(Refused::TooLong), "107 bytes and no line end are refused");
    assert_eq!(wire.len(), 300 - HEADER_MAX, "and no more than 107 were read");
    let mut short: &[u8] = b"PROXY TCP6 fc00";
    assert_eq!(read_line(&mut short).await, Err(Refused::NoLine), "a connection that ends first");
}

/// The setting: unset or blank is no onion door; a port is a port; anything else, 0, or a port the
/// relay already listens on is an error naming the setting (the start stops, as for BIND_ADDRESS).
///
/// Seen red 2026-11-29 with the clash check taken out: "the main port is refused: Ok(Some(3210))".
#[test]
fn the_setting_is_a_port_of_its_own() {
    assert_eq!(port_setting(None, 3210, Some(3211)), Ok(None));
    assert_eq!(port_setting(Some("  "), 3210, Some(3211)), Ok(None));
    assert_eq!(port_setting(Some(" 3212 "), 3210, Some(3211)), Ok(Some(3212)));
    for bad in ["0", "x", "70000", "-1", "3212.0"] {
        let e = port_setting(Some(bad), 3210, None).unwrap_err();
        assert!(e.contains(ONION_PORT_ENV), "{bad}: {e}");
    }
    assert!(port_setting(Some("3210"), 3210, None).is_err(), "the main port is refused: {:?}", port_setting(Some("3210"), 3210, None));
    assert!(port_setting(Some("3211"), 3210, Some(3211)).is_err(), "the owner's door's port is refused");
}

/// run_relay opens the onion door from its setting, and serves it through `serve_on` (the tests
/// below stand on `serve_on`; this reads run_relay's own source so taking the door out of it is
/// caught, the lesson of the owner's door tests, round 7). Reads text, nothing is bound.
///
/// Seen red 2026-11-29 with run_relay passing None for the onion door: "run_relay passes the onion
/// door to serve_on".
#[test]
fn run_relay_opens_the_onion_door_from_its_setting() {
    let src = include_str!("mod.rs").replace("\r\n", "\n");
    let start = src.find("\npub async fn run_relay() {\n").expect("run_relay is in mod.rs");
    let body = &src[start..];
    let body = &body[..body.find("\n}\n").expect("the end of run_relay")];
    assert!(body.contains("onion::port_setting(std::env::var(onion::ONION_PORT_ENV)"), "run_relay reads ONION_PORT");
    assert!(body.contains("Some(p) => Some(onion::listen(p).await)"), "run_relay listens for the onion door");
    assert!(body.contains("serve_on(state.clone(), listener, None, onion, "), "run_relay passes the onion door to serve_on");
}

/// The onion door listens on 127.0.0.1 and nowhere else (CLAUDE.md: no firewall prompts, and
/// nothing from the network reaches it).
#[tokio::test]
async fn the_onion_door_listens_on_loopback_only() {
    let l = listen(0).await;
    assert_eq!(l.local_addr().unwrap().ip(), std::net::IpAddr::from([127, 0, 0, 1]));
}

// ── The whole path, through a real relay ──

/// A FORGED PROXY LINE AT THE RELAY'S OWN PORT IS NOT TRUSTED. The port reads no PROXY line: one
/// sent there is a broken HTTP request, answered 400 before the edge counts anything. And an
/// address in Tor's circuit range at the port (a client on a network that routes it, standing in
/// for a proxy's header too) is no address of its own: nine sockets from nine "circuits" there are
/// one address, so the ninth closes the oldest of the eight before it.
///
/// Seen red 2026-11-29 with the range filter taken out of `decide`'s port branch: "at the relay's
/// own port nine circuit addresses are one address / left: 0 / right: 1" (each counted on its own,
/// a stranger on such a network could open sockets from 2^32 addresses).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_forged_proxy_line_at_the_relays_own_port_is_not_trusted() {
    let r = relay("forged", 500).await;
    let heard = exchange(r.port, format!("{}GET /health HTTP/1.1\r\nHost: {HOST}\r\n\r\n", tor_line(7)).as_bytes()).await;
    assert!(heard.starts_with("HTTP/1.1 400"), "a PROXY line at the relay's own port is a broken request: {heard:?}");
    assert_eq!(r.state.ip_limits.tracked(), 0, "nothing was counted for it");
    let mut first = Vec::new();
    for n in 1..=8u32 {
        first.push(open_port(&r, &format!("fc00:dead:beef:4dad::{n}")).await);
    }
    wait_for_opening(&r, 8).await;
    let _ninth = open_port(&r, "fc00:dead:beef:4dad::9").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(closed_of(&mut first, 100).await, 1, "at the relay's own port nine circuit addresses are one address");
}

/// THE ONION DOOR TAKES ONLY A VALID LINE. A plain request (no line), an oversized line, a TCP4
/// line, a source outside Tor's range and a connection that sends nothing are each closed without a
/// word; a valid line is served. A visitor's own PROXY line after Tor's is the HTTP layer's broken
/// request, never a second circuit.
///
/// Seen red 2026-11-29 with the door handing every connection to the HTTP layer, line or not (the
/// "guess" the spec forbids): "a request with no line is closed without a word: \"HTTP/1.1 200 OK...".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_onion_door_takes_only_a_valid_line() {
    let r = relay("door_strict", 500).await;
    let plain = exchange(r.onion, format!("GET /health HTTP/1.1\r\nHost: {HOST}\r\n\r\n").as_bytes()).await;
    assert_eq!(plain, "", "a request with no line is closed without a word: {plain:?}");
    let oversized = format!("PROXY TCP6 {} ::1 65535 42\r\nGET /health HTTP/1.1\r\n\r\n", "f".repeat(200));
    assert_eq!(exchange(r.onion, oversized.as_bytes()).await, "", "an oversized line is closed without a word");
    let tcp4 = format!("PROXY TCP4 192.0.2.1 192.0.2.2 56324 443\r\nGET /health HTTP/1.1\r\nHost: {HOST}\r\n\r\n");
    assert_eq!(exchange(r.onion, tcp4.as_bytes()).await, "", "a TCP4 line is closed without a word");
    let stranger = format!("PROXY TCP6 2001:db8::1 ::1 65535 42\r\nGET /health HTTP/1.1\r\nHost: {HOST}\r\n\r\n");
    assert_eq!(exchange(r.onion, stranger.as_bytes()).await, "", "a source outside Tor's range is closed without a word");
    let twice = format!("{}{}GET /health HTTP/1.1\r\nHost: {HOST}\r\n\r\n", tor_line(3), tor_line(4));
    assert!(exchange(r.onion, twice.as_bytes()).await.starts_with("HTTP/1.1 400"), "a visitor's own line after Tor's is a broken request");
    assert!(onion_get(&r, 5, "/health").await.starts_with("HTTP/1.1 200"), "a valid line is served");
    // A connection that sends nothing is closed once its time runs out.
    let mut silent = TcpStream::connect(("127.0.0.1", r.onion)).await.unwrap();
    let started = Instant::now();
    let mut buf = [0u8; 16];
    let read = tokio::time::timeout(HEADER_WITHIN + Duration::from_secs(3), silent.read(&mut buf)).await;
    assert!(matches!(read, Ok(Ok(0)) | Ok(Err(_))), "a silent connection is closed: {read:?}");
    assert!(started.elapsed() >= HEADER_WITHIN - Duration::from_millis(200), "and not before its time");
}

/// AT MOST 256 CONNECTIONS WAIT FOR THEIR LINE AT ONCE (the review of 2026-11-29 asked for a test of
/// it). With 256 silent connections each holding a place (the door takes connections in the order
/// they came, giving each its place as it does), the next one is closed at once, not after the 5
/// seconds a line may take; once the 256 are gone their places come back and a valid line is served.
///
/// Seen red 2026-11-29 with the door given far more places than the test opens: "the one past 256
/// is closed at once: Err(Elapsed(()))".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn at_most_256_connections_wait_for_their_line() {
    let r = relay("pending", 500).await;
    let mut waiting = Vec::new();
    for _ in 0..PENDING_MAX {
        waiting.push(TcpStream::connect(("127.0.0.1", r.onion)).await.unwrap());
    }
    let mut past = TcpStream::connect(("127.0.0.1", r.onion)).await.unwrap();
    let started = Instant::now();
    let mut buf = [0u8; 8];
    let read = tokio::time::timeout(HEADER_WITHIN, past.read(&mut buf)).await;
    assert!(matches!(read, Ok(Ok(0)) | Ok(Err(_))), "the one past {PENDING_MAX} is closed at once: {read:?}");
    assert!(started.elapsed() < Duration::from_secs(2), "closed at once, not after the line's time: {:?}", started.elapsed());
    drop(waiting);
    let until = Instant::now() + BOUND;
    let mut served = String::new();
    while Instant::now() < until && !served.starts_with("HTTP/1.1 200") {
        served = onion_get(&r, 9, "/health").await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(served.starts_with("HTTP/1.1 200"), "the places came back: {served:?}");
}

/// TWO CIRCUITS HAVE SEPARATE BUDGETS: a churner on one circuit can no longer close another
/// circuit's socket. Circuit A holds eight sockets that never sign in, the most an address may
/// have opening; a verified member opens a socket on circuit B; A opens eight more, each closing
/// A's own oldest. The member's socket is untouched and signs in. Before this door every onion
/// visitor was one address, and A's eight new sockets closed the member's before it signed in
/// (docs/design/flood-defense.md section 5).
///
/// Seen red 2026-11-29 with `bucket` merging Tor's range into its /64 again (every circuit one
/// address): "a churner on another circuit cannot close the member's socket: {\"type\":\"closed\"}".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_churner_on_one_circuit_cannot_close_another_circuits_socket() {
    let r = relay("churn", 500).await;
    let mut churn = Vec::new();
    for _ in 0..8 {
        churn.push(open_onion(&r, 0xa).await);
    }
    wait_for_opening(&r, 8).await;
    let kp_seed = 171u8;
    let key = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[kp_seed; 32])).public_key());
    r.state.db.set_role(&key, "verified").unwrap();
    let mut member = open_onion(&r, 0xb).await;
    wait_for_taken(&r, 9).await;
    for _ in 0..8 {
        churn.push(open_onion(&r, 0xa).await);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let got = sign_in(&mut member, kp_seed).await;
    assert!(signed_in(&got), "a churner on another circuit cannot close the member's socket: {got}");
    assert_eq!(closed_of(&mut churn[..8], 100).await, 8, "the churner closed only its own circuit's oldest sockets");
}

/// AN ONION CIRCUIT HAS AN ADDRESS'S ALLOWANCE AT THE EDGE, NEVER THE PROXY'S TENFOLD, AND ITS OWN.
/// The bot route's allowance is 20 at once and one a second after (ip_limit.rs): circuit 1 is
/// refused with 429 a little past its twentieth request (the bucket refills while the test runs),
/// and circuit 2's first is not (each circuit its own bucket). Pointed at the relay's own port,
/// every onion visitor was 127.0.0.1, a trusted proxy's own address: one bucket of 200.
///
/// Seen red 2026-11-29 with `decide` giving the onion door the trusted proxy's tenfold allowance
/// (via_proxy true): "one circuit is refused a little past twenty requests, never at 200: None".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_onion_circuit_has_an_addresss_allowance_and_its_own() {
    let r = relay("edge", 500).await;
    let mut first_refused = None;
    for n in 0..40 {
        if onion_get(&r, 1, "/api/send").await.contains("429") {
            first_refused = Some(n);
            break;
        }
    }
    assert!(first_refused.is_some_and(|n| (20..=25).contains(&n)), "one circuit is refused a little past twenty requests, never at 200: {first_refused:?}");
    let other = onion_get(&r, 2, "/api/send").await;
    assert!(!other.contains("429"), "another circuit has its own allowance: {other}");
}
