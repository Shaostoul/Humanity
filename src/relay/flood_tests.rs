//! The flood defense's tests (2026-11-27, docs/design/flood-defense.md), run with the relay battery
//! (`just verify-relay`): the decisions on their own (a Flood and a database, a clock the test
//! moves), and the whole path through a real relay on loopback (127.0.0.1 only), sockets standing in
//! for clients at other addresses with the test-only raw-peer header (client_addr.rs).
//!
//! Red evidence for each, 2026-11-27, is in its comment.

use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message as WsMsg;

use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

use super::*;
use crate::relay::connections::By;
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

type Sock = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

const BOUND: Duration = Duration::from_secs(10);

/// The name the test relay answers to.
const HOST: &str = "relay.example.org";

struct Relay {
    state: Arc<RelayState>,
    port: u16,
}

/// A relay on loopback with `max` connection slots and `settings` in force.
async fn relay(tag: &str, max: usize, settings: FloodSettings) -> Relay {
    let state = RelayState::new(Storage::open_temp(&format!("flood_{tag}")));
    state.flood.found(Found { places: max, by: By::Memory });
    state.flood.set_for_test(settings);
    let state = Arc::new(state);
    let app = crate::relay::build_router(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    // A public name, so sockets standing in for clients at public addresses may sign in to it (a
    // loopback name is taken only from this computer, audience.rs).
    let bound = listener.local_addr().unwrap();
    let _ = state.own_names.set(crate::relay::audience::OwnNames::from_settings(|k| (k == crate::relay::audience::PUBLIC_HOSTS_ENV).then(|| HOST.to_string()), bound));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
    });
    Relay { state, port }
}

fn keypair(seed: u8) -> (DilithiumKeypair, String) {
    let kp = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32]));
    let key = hex::encode(kp.public_key());
    (kp, key)
}

/// A socket to `r` from `address` (the test-only raw-peer header).
async fn open_from(r: &Relay, address: &str) -> Sock {
    let mut req = format!("ws://127.0.0.1:{}/ws", r.port).into_client_request().unwrap();
    req.headers_mut().insert("host", HOST.parse().unwrap());
    req.headers_mut().insert(crate::relay::client_addr::TEST_RAW_PEER, address.parse().unwrap());
    tokio_tungstenite::connect_async(req).await.unwrap().0
}

/// The next frame that `want` picks, or None when the socket closed or nothing came in time.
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

fn is_challenge_or_word(f: &Value) -> bool {
    f["type"] == "identify_challenge" || f["type"] == "system"
}

fn is_signed_in_or_word(f: &Value) -> bool {
    f["type"] == "peer_list" || f["type"] == "channel_list" || f["type"] == "system"
}

/// Send `identify` for `key`; the challenge (or the words it was refused in).
async fn identify(sock: &mut Sock, key: &str) -> Value {
    sock.send(WsMsg::Text(json!({ "type": "identify", "public_key": key }).to_string().into())).await.unwrap();
    next_where(sock, is_challenge_or_word).await.unwrap_or(json!({ "type": "closed" }))
}

/// Answer `challenge` as `kp`, with `answer` for its puzzle; what came back: signed in, or words.
async fn respond(_r: &Relay, sock: &mut Sock, kp: &DilithiumKeypair, key: &str, challenge: &Value, answer: Option<Vec<u32>>) -> Value {
    // Refused at identify already (no challenge to answer): that refusal is the answer.
    let Some(nonce) = challenge["nonce"].as_str().map(str::to_string) else {
        return challenge.clone();
    };
    let mut proof = crate::relay::audience::test_identify_response(kp, HOST, &nonce, key);
    if let Some(a) = answer {
        proof["puzzle"] = json!(a);
    }
    sock.send(WsMsg::Text(proof.to_string().into())).await.unwrap();
    let first = next_where(sock, is_signed_in_or_word).await.unwrap_or(json!({ "type": "closed" }));
    if first["type"] != "system" {
        return first;
    }
    // Words may come before a sign-in's peer list too: a refusal is words and then silence.
    let later = tokio::time::timeout(Duration::from_millis(700), next_where(sock, signed_in)).await;
    later.ok().flatten().unwrap_or(first)
}

/// Solve the puzzle a challenge carries, as the apps do.
fn solve(challenge: &Value) -> Vec<u32> {
    let p = humanity_protocol::puzzle::Puzzle::from_hex_seed(
        challenge["nonce"].as_str().unwrap(),
        challenge["puzzle"]["bits"].as_u64().unwrap() as u8,
        challenge["puzzle"]["parts"].as_u64().unwrap() as u8,
    )
    .expect("a puzzle in range");
    humanity_protocol::puzzle::solve(&p, || false, |_| {}).unwrap()
}

/// Sign in fully as `seed` from `address`, solving a puzzle if one is asked. What came back.
async fn sign_in_from(r: &Relay, address: &str, seed: u8) -> (Sock, Value) {
    let (kp, key) = keypair(seed);
    let mut sock = open_from(r, address).await;
    let ch = identify(&mut sock, &key).await;
    if ch["type"] != "identify_challenge" {
        return (sock, ch);
    }
    let answer = ch.get("puzzle").filter(|p| !p.is_null()).map(|_| solve(&ch));
    let got = respond(r, &mut sock, &kp, &key, &ch, answer).await;
    (sock, got)
}

fn signed_in(f: &Value) -> bool {
    f["type"] == "peer_list" || f["type"] == "channel_list"
}

/// Make `key` an account here `days` old (a registered name), for the member tier.
fn registered_days_ago(st: &RelayState, key: &str, name: &str, days: i64) {
    let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    st.db
        .with_conn(|c| c.execute("INSERT INTO registered_names (name, public_key, registered_at) VALUES (?1, ?2, ?3)", rusqlite::params![name, key, now_ms - days * 86_400_000]))
        .unwrap();
}

// ── The whole path, through a real relay ──

/// What a socket that was let in and has heard nothing yet hears within `ms`: None for silence,
/// "closed" when it was closed (a close frame, or the connection ending), or the words it was given.
async fn heard(sock: &mut Sock, ms: u64) -> Option<String> {
    match tokio::time::timeout(Duration::from_millis(ms), sock.next()).await {
        Ok(Some(Ok(WsMsg::Close(_)))) | Ok(None) | Ok(Some(Err(_))) => Some("closed".into()),
        Ok(Some(Ok(m))) => Some(m.to_text().unwrap_or_default().to_string()),
        Err(_) => None,
    }
}

/// Of `socks` (let in, silent so far): how many were closed within `ms` each, and the words any of
/// them heard instead.
async fn tally(socks: &mut [Sock], ms: u64) -> (usize, Vec<String>) {
    let mut closed = 0;
    let mut words = Vec::new();
    for s in socks.iter_mut() {
        match heard(s, ms).await {
            Some(t) if t == "closed" => closed += 1,
            Some(t) => words.push(t),
            None => {}
        }
    }
    (closed, words)
}

/// Wait until the relay counts `n` sockets opening (not signed in yet), so a test's next step never
/// races the relay's tasks still taking the earlier sockets in.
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

/// Hold `sockets` places of the open share with sockets that never sign in, two from each of
/// `sockets / 2` addresses (203.0.113.x), and wait until the relay counts them all.
async fn hold_open_share(r: &Relay, sockets: usize) -> Vec<Sock> {
    let mut held = Vec::new();
    for a in 0..sockets.div_ceil(2) {
        for _ in 0..2.min(sockets - held.len()) {
            held.push(open_from(r, &format!("203.0.113.{}", a + 1)).await);
        }
    }
    wait_for_opening(r, sockets as u64).await;
    held
}

/// Whether the socket `o` was closed to make room (its kick was sent). Asks once: it takes the kick.
fn kicked(o: &Opened) -> bool {
    futures::FutureExt::now_or_never(o.kick.notified()).is_some()
}

/// Layer 3, against a flood from MANY addresses (the review of 2026-11-28, finding 1: the room was
/// filled by sockets that never sign in, from fifty addresses at two each, and every member was
/// refused). Twenty slots, four kept, a proving pool of four. Eight addresses hold the open share
/// with sockets that never sign in, six more pour sockets into the proving pool; five verified
/// members, each from an address of their own, all sign in: each socket opening into the full pool
/// closes the pool's oldest, and the fifth member, past the room kept, closes the open share's
/// oldest silent socket. A socket closed to make room is told nothing (the third round, finding 3:
/// "gave way" told an attacker the moment someone got in). A newcomer meanwhile is told there is no
/// room. Every count is of WHICH sockets heard what, never of their order, since the order the
/// relay's tasks run in is not the order the test opened them.
/// Red evidence (2026-11-28, the proving pool refusing when full and a member's sign-in at capacity
/// evicting nothing, i.e. the room reserved by first come): "the pool's oldest sockets gave way to
/// newer ones: left: 0, right: 2" (the pool's newcomers were refused instead, and the room is then
/// whoever came first). Third round, 2026-11-28, against the code before it: "a socket closed to
/// make room is told nothing: [...gave way to a member...]".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flood_from_many_addresses_cannot_take_a_known_members_place() {
    let r = relay("reserve_many", 20, FloodSettings::default()).await;
    // The open share (16) held by eight addresses, two silent sockets each.
    let mut silent = hold_open_share(&r, 16).await;
    // Six addresses pour into the proving pool (4): the two oldest are closed to make room.
    let mut pool = Vec::new();
    for b in 1..=6 {
        pool.push(open_from(&r, &format!("198.51.100.{b}")).await);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (closed, words) = tally(&mut pool, 100).await;
    assert!(words.is_empty(), "a socket closed to make room is told nothing: {words:?}");
    assert_eq!(closed, 2, "the pool's oldest sockets made room for newer ones");
    let (_, newcomer) = sign_in_from(&r, "192.0.2.99", 60).await;
    assert!(newcomer["message"].as_str().unwrap_or_default().contains("no room for newcomers"), "the open share is full, so a newcomer waits: {newcomer}");
    let mut members = Vec::new();
    for n in 1..=5u8 {
        let (_, key) = keypair(60 + n);
        r.state.db.set_role(&key, "verified").unwrap();
        let (sock, got) = sign_in_from(&r, &format!("192.0.2.{n}"), 60 + n).await;
        assert!(signed_in(&got), "verified member {n} signs in past a flood from fourteen addresses: {got}");
        members.push(sock);
    }
    // The fifth was past the room kept: one of the open share's silent sockets made room for it.
    let (closed, words) = tally(&mut silent, 50).await;
    assert!(words.is_empty(), "told nothing: {words:?}");
    assert_eq!(closed, 1, "a silent socket made room for the member past the room kept");
}

/// A SHARED address (the third round of the review, 2026-11-28, finding 1, HIGH): 127.0.0.9 stands
/// in for the server's own onion service, which every onion visitor arrives from (equally a Tor
/// exit, a carrier's NAT, a school). Someone there holds eight sockets that never sign in, the most
/// an address may have opening at once. A verified member at that same address still signs in: its
/// socket closes that address's OLDEST socket still signing in, without a word, instead of being
/// refused (before, one Tor client holding eight silent sockets locked out every onion visitor,
/// members included).
/// Red evidence (2026-11-28, the code before this round): "a member at a busy shared address signs
/// in: {"message":"Too many connections are opening from your address. ...","type":"system"}".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_member_signs_in_from_an_address_holding_eight_silent_sockets() {
    let r = relay("busy_shared", 500, FloodSettings::default()).await;
    let onion = "127.0.0.9";
    let mut silent = Vec::new();
    for _ in 0..8 {
        silent.push(open_from(&r, onion).await);
    }
    wait_for_opening(&r, 8).await;
    let (_, key) = keypair(151);
    r.state.db.set_role(&key, "verified").unwrap();
    let (_member, got) = sign_in_from(&r, onion, 151).await;
    assert!(signed_in(&got), "a member at a busy shared address signs in: {got}");
    let (closed, words) = tally(&mut silent, 100).await;
    assert!(words.is_empty(), "the socket closed to make room is told nothing: {words:?}");
    assert_eq!(closed, 1, "the address's oldest silent socket made room, and only it");
}

/// A mark only ever adds a puzzle (third round, finding 2): anyone can mark a shared address (one
/// failed signature for any member's public key), so with the open share held full a member behind
/// a marked onion address must still get in. It opens into the proving pool, is asked a puzzle,
/// solves it, and its verified signature signs it in.
/// Red evidence (2026-11-28, the code before this round): "a marked address's member is not
/// refused: {"message":"This server has no room for newcomers right now. Known members can still
/// sign in. ...","type":"system"}" (words that were false for the member who heard them).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_marked_addresss_member_gets_in_while_the_open_share_is_full() {
    let r = relay("marked_full", 20, FloodSettings::default()).await;
    let _held = hold_open_share(&r, 16).await;
    let onion = "127.0.0.9";
    // Someone at the onion address failed another member's signature: the address is marked.
    let (_, other) = keypair(161);
    r.state.db.set_role(&other, "verified").unwrap();
    r.state.flood.proof_failed(onion, &other, true, Instant::now());
    let (kp, key) = keypair(162);
    r.state.db.set_role(&key, "verified").unwrap();
    let mut sock = open_from(&r, onion).await;
    let ch = identify(&mut sock, &key).await;
    assert_eq!(ch["type"], "identify_challenge", "a marked address's member is not refused: {ch}");
    assert!(ch["puzzle"]["bits"].as_u64().is_some(), "it is asked a puzzle instead: {ch}");
    let got = respond(&r, &mut sock, &kp, &key, &ch, Some(solve(&ch))).await;
    assert!(signed_in(&got), "and its verified signature signs it in: {got}");
}

/// A puzzle gets its budget (third round, finding 5): a member asked a puzzle in the proving pool
/// (here because its address used up its sign-in allowance) has the puzzle's 60 seconds, not the
/// pool's 10, so a slow phone's solve does not lose its place. The member answers past ten seconds
/// and signs in.
/// Red evidence (2026-11-28, the code before this round): "the socket is still open after the
/// pool's ten seconds, while its puzzle is solved: left: Some("closed"), right: None".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_puzzle_in_the_proving_pool_gets_its_time() {
    let r = relay("puzzle_budget", 20, FloodSettings::default()).await;
    let _held = hold_open_share(&r, 16).await;
    let shared = "198.51.100.90";
    r.state.flood.spend_address_for_test(shared, 31);
    let (kp, key) = keypair(171);
    r.state.db.set_role(&key, "verified").unwrap();
    let mut sock = open_from(&r, shared).await;
    let ch = identify(&mut sock, &key).await;
    assert!(ch["puzzle"]["bits"].as_u64().is_some(), "a spent address's claim is asked a puzzle: {ch}");
    let answer = solve(&ch);
    // A slow phone: the answer comes after the pool's own window.
    let early = heard(&mut sock, PROVE_WINDOW.as_millis() as u64 + 500).await;
    assert_eq!(early, None, "the socket is still open after the pool's ten seconds, while its puzzle is solved");
    let got = respond(&r, &mut sock, &kp, &key, &ch, Some(answer)).await;
    assert!(signed_in(&got), "the slow answer signs the member in: {got}");
}

/// Marks come only from failed signatures (third round, finding 3): a proving-pool socket that runs
/// out its window marks nothing (the mark bought nothing once a mark only adds a puzzle, and closing
/// at 9.9 seconds dodged it anyway).
/// Red evidence (2026-11-28, the code before this round): "a socket that ran out the pool's window
/// marks nothing: left: Number(1), right: 0".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pool_socket_that_runs_out_its_window_marks_nothing() {
    let r = relay("pool_timeout", 20, FloodSettings::default()).await;
    let _held = hold_open_share(&r, 16).await;
    let mut idle = open_from(&r, "198.51.100.91").await;
    let end = heard(&mut idle, PROVE_WINDOW.as_millis() as u64 + 2_000).await;
    assert_eq!(end.as_deref(), Some("closed"), "the pool's window closed it");
    let status = r.state.flood.status(r.state.flood.most(), Instant::now());
    assert_eq!(status["marked_addresses"], 0, "a socket that ran out the pool's window marks nothing");
}

/// Layer 2: a stranger's sign-in flood from the moderator's own address does not use up the
/// moderator's allowance. The stranger spends the address's allowance with sign-ins of their own and
/// fails to prove the moderator's key five times; the moderator is then asked for a puzzle (the
/// address and key are marked), never refused, and still has all three of their sign-ins a minute.
/// Red evidence (2026-11-27, `proof_failed` changed to take a token from the key's sign-in bucket
/// as a sign-in would): the stranger's own third claim of the moderator's key was already refused
/// "Too many sign-ins for this account" at identify, so the moderator's allowance was spent
/// before the moderator came (seen as a panic in `respond`, which then found no challenge to
/// answer; it now returns the refusal).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_strangers_sign_in_flood_does_not_spend_a_moderators_allowance() {
    let mut s = FloodSettings::default();
    s.allowances.moderator.sign_ins_per_minute = 3;
    // Sockets a test has dropped may not have closed at the relay yet: the opening limit is not
    // what this test is about.
    s.opening_per_address = 100;
    let r = relay("per_key", 500, s).await;
    let (_, moder) = keypair(71);
    r.state.db.set_role(&moder, "mod").unwrap();
    let shared = "198.51.100.20";
    // The stranger's own sign-ins: 35 attempts, past the address's 30 a minute.
    for round in 0..7u8 {
        let mut sock = open_from(&r, shared).await;
        for i in 0..5u8 {
            let (_, k) = keypair(100 + round * 5 + i);
            let ch = identify(&mut sock, &k).await;
            assert_eq!(ch["type"], "identify_challenge", "a newcomer past the allowance is asked a puzzle, not refused: {ch}");
        }
    }
    // The stranger claims the moderator's key and cannot prove it, five times.
    let (wrong_kp, _) = keypair(72);
    for _ in 0..5 {
        let mut sock = open_from(&r, shared).await;
        let ch = identify(&mut sock, &moder).await;
        let got = respond(&r, &mut sock, &wrong_kp, &moder, &ch, ch.get("puzzle").filter(|p| !p.is_null()).map(|_| solve(&ch))).await;
        assert!(!signed_in(&got), "a wrong key never signs in as the moderator");
    }
    // The moderator, from the same address: asked for the puzzle (marked), and in, three times.
    for n in 1..=3 {
        let (kp, key) = keypair(71);
        let mut sock = open_from(&r, shared).await;
        let ch = identify(&mut sock, &key).await;
        assert_eq!(ch["type"], "identify_challenge", "the moderator's sign-in {n} of 3 after the flood: {ch}");
        assert!(ch["puzzle"]["bits"].as_u64().is_some(), "a marked address asks even a known member for the puzzle: {ch}");
        let got = respond(&r, &mut sock, &kp, &key, &ch, Some(solve(&ch))).await;
        assert!(signed_in(&got), "the moderator's sign-in {n} of 3 after the flood: {got}");
    }
    // The fourth in the minute is the moderator's own allowance, by key.
    let (_, got) = sign_in_from(&r, "192.0.2.30", 71).await;
    assert!(got["message"].as_str().unwrap_or_default().contains("Too many sign-ins for this account"), "the allowance is the key's own: {got}");
}

/// Layer 4: under attack a newcomer is asked for the puzzle; without an answer, or with a wrong
/// one, it is refused; with the right one it is in. Known members are not asked.
/// Red evidence (2026-11-27, `check_answer` changed to accept any answer): "a wrong answer is
/// refused: {"peers":[...]}" (signed in on a wrong answer).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn under_attack_a_newcomer_needs_the_answer_and_known_members_are_not_asked() {
    let mut s = FloodSettings::default();
    s.attack = AttackSwitch::On;
    let r = relay("attack", 500, s).await;
    let (kp, key) = keypair(81);
    let mut sock = open_from(&r, "192.0.2.40").await;
    let ch = identify(&mut sock, &key).await;
    assert_eq!(ch["puzzle"]["bits"], 12, "the first level: {ch}");
    assert_eq!(ch["puzzle"]["parts"], 8);
    let got = respond(&r, &mut sock, &kp, &key, &ch, None).await;
    assert_eq!(got["message"], NO_ANSWER, "no answer is refused: {got}");
    let ch = identify(&mut sock, &key).await;
    let mut wrong = solve(&ch);
    wrong[0] = wrong[0].wrapping_add(1);
    let p = humanity_protocol::puzzle::Puzzle::from_hex_seed(ch["nonce"].as_str().unwrap(), 12, 8).unwrap();
    while humanity_protocol::puzzle::part_good(&p, 0, wrong[0]) {
        wrong[0] = wrong[0].wrapping_add(1);
    }
    let got = respond(&r, &mut sock, &kp, &key, &ch, Some(wrong)).await;
    assert_eq!(got["message"], WRONG_ANSWER, "a wrong answer is refused: {got}");
    let ch = identify(&mut sock, &key).await;
    let got = respond(&r, &mut sock, &kp, &key, &ch, Some(solve(&ch))).await;
    assert!(signed_in(&got), "the right answer signs the newcomer in: {got}");

    // Known members, under the same attack: verified, a moderator, an account here 40 days.
    let (_, verified) = keypair(82);
    r.state.db.set_role(&verified, "verified").unwrap();
    let (_, moder) = keypair(83);
    r.state.db.set_role(&moder, "mod").unwrap();
    let (_, old) = keypair(84);
    registered_days_ago(&r.state, &old, "Oldtimer", 40);
    for (seed, who) in [(82u8, "verified"), (83, "a moderator"), (84, "a 40-day account")] {
        let (kp, key) = keypair(seed);
        let mut sock = open_from(&r, "192.0.2.41").await;
        let ch = identify(&mut sock, &key).await;
        assert!(ch.get("puzzle").map_or(true, Value::is_null), "{who} is not asked: {ch}");
        let got = respond(&r, &mut sock, &kp, &key, &ch, None).await;
        assert!(signed_in(&got), "{who} signs in under attack with no puzzle: {got}");
    }
}

/// THE SIXTH NEW ACCOUNT IN AN HOUR FROM ONE ADDRESS COMES IN WITH A PUZZLE (2026-12-24, handlers/sign_ups.rs), with no
/// attack under way: until then it was refused, and with it the rest of a class or of a phone company's customers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sixth_new_account_from_an_address_answers_a_puzzle_and_is_in() {
    let r = relay("new_accounts", 500, FloodSettings::default()).await;
    let ip = "192.0.2.61";
    let mut in_already = Vec::new();
    for seed in 101..=105u8 {
        let (kp, key) = keypair(seed);
        let mut sock = open_from(&r, ip).await;
        let ch = identify(&mut sock, &key).await;
        assert!(ch["puzzle"].is_null(), "new account {} is asked for nothing: {ch}", seed - 100);
        let got = respond(&r, &mut sock, &kp, &key, &ch, None).await;
        assert!(signed_in(&got), "{got}");
        in_already.push(sock);
    }
    let (kp, key) = keypair(106);
    let mut sock = open_from(&r, ip).await;
    let ch = identify(&mut sock, &key).await;
    assert_eq!(ch["puzzle"]["bits"], 12, "the sixth is asked: {ch}");
    let got = respond(&r, &mut sock, &kp, &key, &ch, None).await;
    assert_eq!(got["message"], NO_ANSWER, "and not in without the answer: {got}");
    let ch = identify(&mut sock, &key).await;
    let got = respond(&r, &mut sock, &kp, &key, &ch, Some(solve(&ch))).await;
    assert!(signed_in(&got), "with it, in: {got}");
    // Somebody else's address is not asked, nor is one of the five when they come back.
    let (_, elsewhere) = sign_in_from(&r, "192.0.2.62", 107).await;
    assert!(signed_in(&elsewhere));
    let (_, key) = keypair(101);
    let mut again = open_from(&r, ip).await;
    assert!(identify(&mut again, &key).await["puzzle"].is_null());
}

/// TWO AT THE SAME MOMENT: both are asked for their proof before either has made an account, so neither with a puzzle.
/// The second is asked for one after its proof, on the same socket, and is in with the answer. Past the most an
/// address makes in an hour, nobody new is.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whoever_loses_the_race_is_asked_again_and_not_refused() {
    let r = relay("new_accounts_race", 500, FloodSettings { new_accounts_per_hour: 1, new_accounts_most_per_hour: 2, ..Default::default() }).await;
    let ip = "192.0.2.71";
    let ((kp1, key1), (kp2, key2), (kp3, key3)) = (keypair(111), keypair(112), keypair(113));
    let (mut first, mut second) = (open_from(&r, ip).await, open_from(&r, ip).await);
    let (ch1, ch2) = (identify(&mut first, &key1).await, identify(&mut second, &key2).await);
    assert!(ch1["puzzle"].is_null() && ch2["puzzle"].is_null(), "neither is asked: {ch1} {ch2}");
    assert!(signed_in(&respond(&r, &mut first, &kp1, &key1, &ch1, None).await));

    let proof = crate::relay::audience::test_identify_response(&kp2, HOST, ch2["nonce"].as_str().unwrap(), &key2);
    second.send(WsMsg::Text(proof.to_string().into())).await.unwrap();
    let now = next_where(&mut second, |f| f["type"] == "identify_challenge" || signed_in(f) || f["type"] == "system").await.expect("an answer");
    assert_eq!((&now["type"], &now["puzzle"]["bits"]), (&json!("identify_challenge"), &json!(13)), "asked again, with the puzzle: {now}");
    assert_ne!(now["nonce"], ch2["nonce"], "for a new proof");
    let got = respond(&r, &mut second, &kp2, &key2, &now, Some(solve(&now))).await;
    assert!(signed_in(&got), "{got}");

    let mut third = open_from(&r, ip).await;
    let ch3 = identify(&mut third, &key3).await;
    assert!(ch3["puzzle"].is_null(), "nobody's device works for a refusal: {ch3}");
    let got = respond(&r, &mut third, &kp3, &key3, &ch3, None).await;
    assert_eq!(got["message"], crate::relay::handlers::sign_ups::TOO_MANY_NEW_ACCOUNTS, "{got}");
}

/// An answer is good once, for its own challenge, in time: another socket's answer is refused (a
/// replay), and so is an answer for this socket's earlier challenge.
/// Red evidence (2026-11-27, relay.rs issuing one fixed nonce for every challenge, so an answer
/// could be stockpiled): "a replayed answer is refused: {"peers":[...]}" (the second socket
/// signed in on the first one's answer).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_replayed_answer_is_refused() {
    let mut s = FloodSettings::default();
    s.attack = AttackSwitch::On;
    let r = relay("replay", 500, s).await;
    let (kp1, key1) = keypair(91);
    let mut first = open_from(&r, "192.0.2.50").await;
    let ch1 = identify(&mut first, &key1).await;
    let answer1 = solve(&ch1);
    let got = respond(&r, &mut first, &kp1, &key1, &ch1, Some(answer1.clone())).await;
    assert!(signed_in(&got), "{got}");
    // Another socket, another newcomer, the first one's answer.
    let (kp2, key2) = keypair(92);
    let mut second = open_from(&r, "192.0.2.51").await;
    let ch2 = identify(&mut second, &key2).await;
    let got = respond(&r, &mut second, &kp2, &key2, &ch2, Some(answer1)).await;
    assert_eq!(got["message"], WRONG_ANSWER, "a replayed answer is refused: {got}");
    // The same socket asks again: a new challenge, and the old answer is no good for it.
    let ch3 = identify(&mut second, &key2).await;
    assert_ne!(ch3["nonce"], ch2["nonce"]);
    let got = respond(&r, &mut second, &kp2, &key2, &ch3, Some(solve(&ch2))).await;
    assert_eq!(got["message"], WRONG_ANSWER, "an answer to an earlier challenge is refused: {got}");
}

// ── The decisions on their own ──

/// A key of the right shape (a full Dilithium3 key's length in lowercase hex) that nobody holds.
fn fake_key(n: u32) -> String {
    format!("{:0>width$}", format!("{n:x}"), width = humanity_protocol::pq_crypto::DILITHIUM_PK_LEN * 2)
}

/// A late answer is refused, even a right one.
/// Red evidence (2026-11-27, the time check removed from `check_answer`): "left: Ok(()), right:
/// Err("The answer to the server's puzzle came too late. ...")".
#[test]
fn a_late_answer_is_refused() {
    let flood = Flood::default();
    let nonce = "cd".repeat(32);
    let p = humanity_protocol::puzzle::Puzzle::from_hex_seed(&nonce, 12, PARTS).unwrap();
    let answer = humanity_protocol::puzzle::solve(&p, || false, |_| {}).unwrap();
    let asked = Instant::now();
    assert_eq!(flood.check_answer(&nonce, 12, asked, Some(&answer), asked + Duration::from_secs(59)), Ok(()));
    assert_eq!(flood.check_answer(&nonce, 12, asked, Some(&answer), asked + ANSWER_WITHIN + Duration::from_secs(1)), Err(LATE_ANSWER));
    assert_eq!(flood.check_answer(&nonce, 13, asked, Some(&answer), asked), Err(WRONG_ANSWER), "an answer is checked at the bits asked");
    assert_eq!(flood.check_answer(&nonce, 12, asked, None, asked), Err(NO_ANSWER));
}

/// The attack state turns on by itself at the threshold, its puzzle grows a bit per doubling,
/// never past the cap, and it turns off five minutes after the flood stops.
/// Red evidence (2026-11-27, the cooldown check inverted): "the 300th newcomer sign-in in a minute
/// turns it on: left: Go { tier: New, puzzle: None }, right: Go { tier: New, puzzle: Some(12) }".
#[test]
fn the_attack_state_follows_the_load() {
    let db = Storage::open_temp("flood_auto");
    let flood = Flood::default();
    let t0 = Instant::now();
    assert!(!flood.attack_on(500, t0), "quiet at first");
    let mut last = Gate::Go { tier: Tier::New, puzzle: None };
    for i in 0..300u32 {
        let addr = format!("10.0.{}.{}", i / 250, i % 250);
        last = flood.at_identify(&db, &addr, &fake_key(i), Lane::Open, 1, 500, t0 + Duration::from_millis(u64::from(i)));
    }
    assert_eq!(last, Gate::Go { tier: Tier::New, puzzle: Some(12) }, "the 300th newcomer sign-in in a minute turns it on");
    for i in 0..900u32 {
        let addr = format!("10.1.{}.{}", i / 250, i % 250);
        last = flood.at_identify(&db, &addr, &fake_key(10_000 + i), Lane::Open, 1, 500, t0 + Duration::from_millis(400 + u64::from(i)));
    }
    assert_eq!(last, Gate::Go { tier: Tier::New, puzzle: Some(14) }, "1,200 a minute is two doublings: 14 bits");
    let mut s = FloodSettings::default();
    s.attack_sign_ins_per_minute = 1;
    flood.set_for_test(s);
    let capped = flood.at_identify(&db, "10.9.9.9", &fake_key(99_999), Lane::Open, 1, 500, t0 + Duration::from_secs(2));
    assert_eq!(capped, Gate::Go { tier: Tier::New, puzzle: Some(MAX_BITS_CAP) }, "never past the phone cap");
    flood.set_for_test(FloodSettings::default());
    assert!(flood.attack_on(500, t0 + Duration::from_secs(200)), "still on while the cooldown runs");
    assert!(!flood.attack_on(500, t0 + Duration::from_secs(2) + ATTACK_COOLDOWN + Duration::from_secs(61)), "off five minutes after");
    let mut off = FloodSettings::default();
    off.attack = AttackSwitch::Off;
    flood.set_for_test(off);
    assert!(!flood.attack_on(500, t0 + Duration::from_secs(1)), "held off by the switch");
}

/// The per-address allowance: 30 attempts free, then the puzzle, one bit harder per doubling,
/// instead of the refusal it used to be.
/// Red evidence (2026-11-27, the doubling term removed): "left: Some(12), right: Some(13)".
#[test]
fn a_spent_address_allowance_asks_for_the_puzzle() {
    let db = Storage::open_temp("flood_spent");
    let flood = Flood::default();
    let t = Instant::now();
    let gate = |n: u32| flood.at_identify(&db, "192.0.2.9", &fake_key(20_000 + n), Lane::Open, 1, 500, t);
    for n in 0..30 {
        assert_eq!(gate(n), Gate::Go { tier: Tier::New, puzzle: None }, "attempt {n} is within the allowance");
    }
    assert_eq!(gate(30), Gate::Go { tier: Tier::New, puzzle: Some(12) }, "past the allowance: the puzzle, not a refusal");
    for n in 31..60 {
        gate(n);
    }
    assert_eq!(gate(60), Gate::Go { tier: Tier::New, puzzle: Some(13) }, "attempts doubled past the allowance: one bit more");
    assert_eq!(
        flood.at_identify(&db, "192.0.2.10", &fake_key(30_000), Lane::Open, 1, 500, t),
        Gate::Go { tier: Tier::New, puzzle: None },
        "another address has its own allowance"
    );
    assert_eq!(
        flood.at_identify(&db, "192.0.2.9", &fake_key(30_001), Lane::Open, TRIES_PER_SOCKET + 1, 500, t),
        Gate::Refuse { words: TOO_MANY_TRIES.to_string(), close: true },
        "a socket's sixth attempt closes it"
    );
}

/// The message allowance is the key's, by tier: past it each message waits for its turn, and one whose turn is more than a second off
/// is dropped, which the person is told once per wait.
/// Red evidence (2026-11-27, `take_message` returning Ok before the bucket): "the 181st message is
/// held, and the person told: Ok(())".
#[test]
fn the_message_allowance_is_by_key_and_told_once() {
    let flood = Flood::default();
    let t = Instant::now();
    let at_once = Ok(Duration::ZERO);
    // New: 1,800 a minute, a burst of 180.
    for i in 0..180 {
        assert_eq!(flood.take_message(&key_id("alice"), Tier::New, t), at_once, "message {i}");
    }
    // From here 30 a second: 30 more at the same moment (from many sockets, as each waits for its own) have a turn within the second.
    for n in 1..=30u32 {
        let turn = flood.take_message(&key_id("alice"), Tier::New, t).unwrap_or_else(|e| panic!("message {} waits for its turn: {e:?}", 180 + n));
        let due = Duration::from_secs(1) * n / 30;
        assert!(turn.abs_diff(due) < Duration::from_millis(1), "message {} is read after {turn:?}, not {due:?}", 180 + n);
    }
    let held = flood.take_message(&key_id("alice"), Tier::New, t);
    assert!(matches!(held, Err(Some(_))), "the 211th is dropped, and the person told: {held:?}");
    assert_eq!(flood.take_message(&key_id("alice"), Tier::New, t), Err(None), "told once per wait");
    assert_eq!(flood.take_message(&key_id("bob"), Tier::New, t), at_once, "another key has its own");
    assert_eq!(flood.take_message(&key_id("alice"), Tier::New, t + Duration::from_secs(3)), at_once, "it refills");
    for _ in 0..100_000 {
        assert_eq!(flood.take_message(&key_id("owner"), Tier::Owner, t), at_once, "the owner is not limited");
    }
}

/// Whoever goes on too fast is not read later and later: after ten seconds without a break what is past the allowance is dropped. After a
/// break they have a burst and their turns again.
#[test]
fn a_flood_is_dropped_after_ten_seconds() {
    let flood = Flood::default();
    let (key, t) = (key_id("alice"), Instant::now());
    let take = |at: Duration| flood.take_message(&key, Tier::New, t + at);
    for _ in 0..180 {
        assert_eq!(take(Duration::ZERO), Ok(Duration::ZERO));
    }
    // One socket that always has another message: each is asked for once the one before it was read.
    let (mut at, mut slowed, mut dropped) = (Duration::ZERO, 0, None);
    while dropped.is_none() && at < Duration::from_secs(20) {
        match take(at) {
            Ok(turn) => (slowed, at) = (slowed + usize::from(!turn.is_zero()), at + turn.max(Duration::from_millis(1))),
            Err(told) => dropped = Some((at, told)),
        }
    }
    let (at, told) = dropped.expect("somebody who never stops has messages dropped in the end");
    assert!(told.is_some(), "and is told");
    assert!((10.0..11.0).contains(&at.as_secs_f64()), "after ten seconds: {at:?}");
    assert!(slowed > 250, "until then each was read in its turn: {slowed}");
    let later = at + Duration::from_secs(10);
    assert_eq!(take(later), Ok(Duration::ZERO), "a break, and they may again");
}

/// A BURST LOSES NOTHING: what somebody sends beyond the burst their allowance holds is read as fast as the allowance fills again, so
/// what they send last is answered too. Here a newcomer's 221 messages, 41 more than the burst holds.
#[tokio::test]
async fn a_burst_is_read_slower_and_loses_nothing() {
    let r = relay("burst", 500, FloodSettings::default()).await;
    let (mut sock, first) = sign_in_from(&r, "203.0.113.70", 70).await;
    assert!(signed_in(&first), "{first}");
    while let Some(t) = heard(&mut sock, 400).await {
        assert_ne!(t, "closed");
    }
    // (A question nobody can answer, so that all that comes back is for the last one.)
    for _ in 0..220 {
        sock.send(WsMsg::Text(json!({ "type": "member_key", "id": "nobody" }).to_string().into())).await.unwrap();
    }
    sock.send(WsMsg::Text(json!({ "type": "reach_set", "settings": {} }).to_string().into())).await.unwrap();
    let mut told = Vec::new();
    while !told.last().is_some_and(|t: &String| t.contains("\"reach_settings\"")) {
        match heard(&mut sock, 5_000).await {
            Some(t) if t != "closed" => told.push(t),
            end => panic!("the last message was never answered ({end:?}); they heard {told:?}"),
        }
    }
    assert!(!told.iter().any(|t| t.contains("dropped")), "nothing was thrown away: {told:?}");
}

/// Tiers from roles and account age.
#[test]
fn a_tier_comes_from_the_role_and_the_accounts_age() {
    let day = 86_400u64;
    let none = || 0i64;
    assert_eq!(Tier::of("owner", none, || 0, 30), Tier::Owner);
    assert_eq!(Tier::of("admin", none, || 0, 30), Tier::Admin);
    assert_eq!(Tier::of("moderator", none, || 0, 30), Tier::Mod);
    assert_eq!(Tier::of("donor", none, || 0, 30), Tier::Verified);
    assert_eq!(Tier::of("", none, || 29 * day, 30), Tier::New);
    assert_eq!(Tier::of("", none, || 30 * day, 30), Tier::Member);
    assert_eq!(Tier::of("member", none, || 400 * day, 0), Tier::New, "0 days turns the member tier off");
    assert_eq!(Tier::of("custom", || 9, || 0, 30), Tier::Mod, "a custom role never counts above a moderator");
    assert_eq!(Tier::of("custom", || 1, || 0, 30), Tier::Verified);
    assert_eq!(Tier::of("custom", || 0, || 31 * day, 30), Tier::Member);
    assert!(!Tier::New.known() && Tier::Member.known());
}

/// The settings are kept in range when saved, and read back as saved.
#[test]
fn the_settings_round_trip_in_range() {
    let db = Storage::open_temp("flood_settings");
    let flood = Flood::load(&db);
    assert_eq!(flood.settings(), FloodSettings::default(), "nothing stored: the defaults");
    let mut s = FloodSettings::default();
    s.reserved_percent = 150;
    s.puzzle_max_bits = 40;
    s.puzzle_bits = 30;
    s.opening_per_address = 0;
    s.attack = AttackSwitch::On;
    s.allowances.verified.messages_per_minute = u32::MAX;
    let saved = flood.save(&db, &s).unwrap();
    assert_eq!(saved.reserved_percent, 90);
    assert_eq!(saved.puzzle_max_bits, MAX_BITS_CAP);
    assert_eq!(saved.puzzle_bits, MAX_BITS_CAP);
    assert_eq!(saved.opening_per_address, 1);
    assert_eq!(saved.allowances.verified.messages_per_minute, LIMIT_MAX);
    assert_eq!(Flood::load(&db).settings(), saved, "read back as saved");
    assert_eq!(flood.settings(), saved, "in force at once");
}

// ── The review of 2026-11-28: its findings, each held by a test ──

/// A known member's verified sign-in gives its address's token back, so a member never spends
/// the allowance its neighbours share (and the claim, unproven, was charged like any other).
/// Red evidence (2026-11-28, the refund in `signed_in` removed): "a member's four sign-ins left
/// the address its allowance: Some(-0.9940149450000002)".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_known_member_gives_its_addresss_token_back() {
    let mut s = FloodSettings::default();
    s.sign_ins_per_minute_per_address = 3;
    let r = relay("refund", 500, s).await;
    let (_, key) = keypair(121);
    r.state.db.set_role(&key, "verified").unwrap();
    for n in 1..=4 {
        let (_sock, got) = sign_in_from(&r, "192.0.2.121", 121).await;
        assert!(signed_in(&got), "the member's sign-in {n}: {got}");
    }
    let left = r.state.flood.address_tokens_for_test("192.0.2.121");
    assert!(left.is_some_and(|t| t > 2.5), "a member's four sign-ins left the address its allowance: {left:?}");
    // And the newcomers there still have all three.
    for n in 0..3u8 {
        let (_, k) = keypair(130 + n);
        let mut sock = open_from(&r, "192.0.2.121").await;
        let ch = identify(&mut sock, &k).await;
        assert!(ch.get("puzzle").map_or(true, Value::is_null), "newcomer {n} at the member's address is not asked: {ch}");
    }
}

/// Only a signature that does not match marks an address: a right signature sent for a name the
/// relay does not answer to (the key's own holder, misdirected) does not, so that address's next
/// claim of a known key is asked no puzzle; a made-up signature does, so that address's next one is.
/// Red evidence (2026-11-28, relay.rs calling `proof_failed` on every refused proof again): "a right
/// signature at the wrong door marks nothing: {\"nonce\":...,\"puzzle\":{\"bits\":12,\"parts\":8,
/// \"seconds\":60},...}".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_failed_signature_marks_an_address() {
    let r = relay("bad_signature", 500, FloodSettings::default()).await;
    let (kp, key) = keypair(141);
    r.state.db.set_role(&key, "verified").unwrap();
    // A right signature, for another server's name.
    let mut sock = open_from(&r, "192.0.2.141").await;
    let ch = identify(&mut sock, &key).await;
    let mut proof = crate::relay::audience::test_identify_response(&kp, "other.example.org", ch["nonce"].as_str().unwrap(), &key);
    proof["type"] = json!("identify_response");
    sock.send(WsMsg::Text(proof.to_string().into())).await.unwrap();
    let got = next_where(&mut sock, is_signed_in_or_word).await.unwrap();
    assert_eq!(got["message"], crate::relay::audience::REFUSED_AS_REACHED, "refused, in the one sentence");
    let mut again = open_from(&r, "192.0.2.141").await;
    let ch = identify(&mut again, &key).await;
    assert!(ch.get("puzzle").map_or(true, Value::is_null), "a right signature at the wrong door marks nothing: {ch}");
    // A made-up signature (another key's), from another address.
    let (other, _) = keypair(142);
    let mut sock = open_from(&r, "192.0.2.142").await;
    let ch = identify(&mut sock, &key).await;
    let got = respond(&r, &mut sock, &other, &key, &ch, None).await;
    assert_eq!(got["message"], crate::relay::audience::REFUSED_AS_REACHED, "the same sentence");
    let mut again = open_from(&r, "192.0.2.142").await;
    let ch = identify(&mut again, &key).await;
    assert!(ch["puzzle"]["bits"].as_u64().is_some(), "a failed signature marks its address: {ch}");
}

/// A claim of a known member's key proves nothing (member keys are on every member list), so it
/// pays its address's allowance and counts toward the attack state like any other (finding 3).
/// Red evidence (2026-11-28, `at_identify` returning before the address's bucket for a known
/// tier, as it did): "a known key's 31st unproven claim is asked for the puzzle: left: Go { tier:
/// Verified, puzzle: None }".
#[test]
fn a_claim_of_a_known_key_pays_its_address_like_any_other() {
    let db = Storage::open_temp("flood_known_claim");
    let key = fake_key(7);
    db.set_role(&key, "verified").unwrap();
    let flood = Flood::default();
    let t = Instant::now();
    for _ in 0..30 {
        assert_eq!(flood.at_identify(&db, "192.0.2.77", &key, Lane::Open, 1, 500, t), Gate::Go { tier: Tier::Verified, puzzle: None });
    }
    assert_eq!(
        flood.at_identify(&db, "192.0.2.77", &key, Lane::Open, 1, 500, t),
        Gate::Go { tier: Tier::Verified, puzzle: Some(12) },
        "a known key's 31st unproven claim is asked for the puzzle"
    );
    // And claims of known keys count toward the attack state.
    let flood = Flood::default();
    for i in 0..300u32 {
        flood.at_identify(&db, &format!("10.2.{}.{}", i / 250, i % 250), &key, Lane::Open, 1, 500, t + Duration::from_millis(u64::from(i)));
    }
    assert!(flood.attack_on(500, t + Duration::from_secs(1)), "300 claims of a member's key a minute turn the attack state on");
}

/// Nothing is kept for a claim that is not a key: a message-sized string, a bot's name too long,
/// a key in capitals; and a bot's name is a newcomer's until its secret checks out (finding 2).
/// Red evidence (2026-11-28, the shape check removed from `at_identify` and `of_key` naming a
/// `bot_` claim Admin again): "left: Go { tier: New, puzzle: None }, right: Refuse { words: \"Your
/// key must be a full key written in lowercase hex. ...\", close: true }" (a 128 KB claim went on to
/// the tables).
#[test]
fn nothing_is_kept_for_a_claim_that_is_not_a_key() {
    let db = Storage::open_temp("flood_shape");
    let flood = Flood::default();
    let t = Instant::now();
    let huge = "a".repeat(131_072);
    let long_bot = format!("bot_{}", "x".repeat(100));
    let capitals = fake_key(0xabcdef).to_uppercase(); // letters in it, so capitals differ
    for bad in [huge.as_str(), long_bot.as_str(), capitals.as_str(), "bot_", "bot_Name"] {
        let gate = flood.at_identify(&db, "192.0.2.50", bad, Lane::Open, 1, 500, t);
        assert_eq!(gate, Gate::Refuse { words: NOT_A_KEY.to_string(), close: true });
        flood.proof_failed("192.0.2.50", bad, true, t);
    }
    assert_eq!(flood.table_sizes_for_test(), [0; 5], "nothing is kept for a claim that is not a key");
    // A bot's name: New at the gate, charged to its address, and refused (no puzzle for a bot) past it.
    for _ in 0..30 {
        assert_eq!(flood.at_identify(&db, "192.0.2.51", "bot_helper", Lane::Open, 1, 500, t), Gate::Go { tier: Tier::New, puzzle: None });
    }
    assert_eq!(flood.at_identify(&db, "192.0.2.51", "bot_helper", Lane::Open, 1, 500, t), Gate::Refuse { words: BOT_TOO_MANY.to_string(), close: true });
    flood.proof_failed("192.0.2.51", "bot_helper", false, t);
    assert_eq!(flood.table_sizes_for_test()[4], 0, "a wrong bot secret records no key failure");
    // The keys the tables keep are 16-byte digests, whatever was sent.
    assert_eq!(key_id(&fake_key(2)).len(), 16);
}

/// A mark adds a puzzle, never a refusal (third round, finding 2): a marked address opens into the
/// proving pool like any other and a member's claim from it is asked a puzzle there; only a
/// newcomer's claim in the pool is told there is no room for newcomers, so those words ("Known
/// members can still sign in") are true for everyone who hears them. The owner's door is never
/// refused for capacity.
/// Red evidence (2026-11-28, the code before this round): "a marked address opens into the pool:
/// left: None, right: Some(Proving)".
#[test]
fn a_mark_adds_a_puzzle_never_a_refusal() {
    let db = Storage::open_temp("flood_mark_pool");
    let member = fake_key(0xabc);
    db.set_role(&member, "verified").unwrap();
    let flood = Flood::default();
    let t = Instant::now();
    // Ten slots: open share 8, room kept 2, pool 2. Fill the open share.
    for a in 0..4 {
        for _ in 0..2 {
            flood.open(&format!("10.0.0.{a}"), 10, t).unwrap();
        }
    }
    // Someone failed another member's signature from 10.9.0.1.
    flood.proof_failed("10.9.0.1", &fake_key(0xdef), true, t);
    let watched = flood.open("10.9.0.1", 10, t).map(|o| o.lane);
    assert_eq!(watched.ok(), Some(Lane::Proving), "a marked address opens into the pool");
    let gate = flood.at_identify(&db, "10.9.0.1", &member, Lane::Proving, 1, 10, t);
    assert!(matches!(gate, Gate::Go { tier: Tier::Verified, puzzle: Some(_) }), "a member's claim from there is asked a puzzle: {gate:?}");
    assert_eq!(
        flood.at_identify(&db, "10.9.0.2", &fake_key(0x1234), Lane::Proving, 1, 10, t),
        Gate::Refuse { words: NO_ROOM.to_string(), close: true },
        "a newcomer's claim in the pool is told there is no room for newcomers"
    );
    let door = crate::relay::audience::door_key("127.0.0.1".into(), crate::relay::audience::Door::Owner);
    for _ in 0..5 {
        assert_eq!(flood.open(&door, 10, t).map(|o| o.lane).ok(), Some(Lane::Door), "the owner's door, with the server full");
    }
}

/// WHOEVER IS NEXT IN THE WORLD'S LINE GETS A CONNECTION WHILE THE CHAT IS FULL (2026-12-23, world_line.rs): places in
/// the open share are kept for them, and past it they prove themselves in the pool as a member does. Another
/// newcomer still has no room, and half the room kept for members stays theirs.
#[test]
fn whoever_is_next_in_the_worlds_line_gets_a_connection() {
    let db = Storage::open_temp("flood_world_line");
    let t = Instant::now();
    // 20 slots: open share 16, room kept 4, pool 4. Six places in the world are free for people in line.
    let flood = Flood::default();
    let next: Vec<String> = (1..=4).map(fake_key).collect();
    flood.world_has(6, next.iter().map(|k| key_id(k)).collect());
    let mut chatting = 0;
    while let Opened { id, lane: Lane::Open, .. } = flood.open(&format!("10.1.{chatting}.1"), 20, t).unwrap() {
        flood.signed_in("10.1.0.1", &fake_key(100 + chatting), Tier::New, id, Lane::Open, 20, t).unwrap();
        chatting += 1;
    }
    assert_eq!(chatting, 10, "of the open share's 16, six are kept for them");
    let come = |key: &str, address: &str| {
        let o = flood.open(address, 20, t).unwrap();
        match flood.at_identify(&db, address, key, o.lane, 1, 20, t) {
            Gate::Go { tier, .. } => flood.signed_in(address, key, tier, o.id, o.lane, 20, t).map_err(|e| e.unwrap_or_default()),
            Gate::Refuse { words, .. } => Err(words),
        }
    };
    assert_eq!(come(&fake_key(50), "10.2.0.1"), Err(NO_ROOM.to_string()), "nobody else gets one of those");
    assert_eq!(come(&next[0], "10.2.0.2"), Ok(Lane::Newcomer), "she is next");
    // The chat had filled the whole open share before anybody waited: half the room kept for members is lent.
    flood.world_has(0, HashSet::new());
    for n in 0..5 {
        assert_eq!(come(&fake_key(200 + n), &format!("10.3.{n}.1")), Ok(Lane::Newcomer));
    }
    flood.world_has(1, next.iter().map(|k| key_id(k)).collect());
    assert_eq!(come(&next[1], "10.2.0.3"), Ok(Lane::Newcomer));
    assert_eq!(come(&next[2], "10.2.0.4"), Ok(Lane::Newcomer));
    assert_eq!(come(&next[3], "10.2.0.5"), Err(NO_ROOM.to_string()), "the other half is the members'");
}

/// With no room kept there is no proving pool, and a socket past the open share is told the server
/// is full, not that members can still sign in (third round, finding 2: the words must be true).
/// Red evidence (2026-11-28, the code before this round): "left: Some("This server has no room for
/// newcomers right now. Known members can still sign in. ..."), right: Some("This server is full
/// right now. ...")".
#[test]
fn with_no_room_kept_a_full_server_says_it_is_full() {
    let flood = Flood::default();
    let mut s = FloodSettings::default();
    s.reserved_percent = 0;
    flood.set_for_test(s);
    let t = Instant::now();
    for a in 0..5 {
        for _ in 0..2 {
            flood.open(&format!("10.1.0.{a}"), 10, t).unwrap();
        }
    }
    assert_eq!(flood.open("10.1.1.1", 10, t).err(), Some(FULL));
}

/// A busy address is never refused (third round, finding 1): at its limit of sockets opening at
/// once, a new socket closes THAT address's oldest one still signing in, and has five seconds to
/// sign in itself.
/// Red evidence (2026-11-28, the code before this round): "a busy address is never refused: \"Too
/// many connections are opening from your address. Try again in a moment.\"".
#[test]
fn a_busy_address_closes_its_own_oldest_and_is_never_refused() {
    let flood = Flood::default();
    let t = Instant::now();
    let ms = |n: u64| t + Duration::from_millis(n);
    let mine: Vec<Opened> = (0..8).map(|i| flood.open("10.5.0.1", 500, ms(i)).unwrap()).collect();
    assert!(mine.iter().all(|o| !o.busy), "an address within its limit is not busy");
    let other = flood.open("10.5.0.2", 500, ms(9)).unwrap();
    let ninth = flood.open("10.5.0.1", 500, ms(10)).expect("a busy address is never refused");
    assert!(ninth.busy, "the ninth socket opened while its address was busy");
    assert_eq!(sign_in_window(ninth.lane, ninth.busy, Duration::from_secs(30)), BUSY_WINDOW, "and has five seconds to sign in");
    assert!(kicked(&mine[0]), "the address's oldest socket still signing in made room");
    assert!(mine[1..].iter().all(|o| !kicked(o)) && !kicked(&other), "and no other");
}

/// ROOM FOR MANY PEOPLE BEHIND ONE ADDRESS (2027-01-01): off as shipped. Turned on, 20 of an address's sockets may be opening before its
/// oldest makes room, so at the edge's five a second a member there keeps the four seconds to sign in that eight leave at two a second. An
/// owner who set a higher number keeps theirs.
///
/// Seen red 2027-01-01 with the switch left out of `opening_at_most`: "with room for a crowd / left: Some(8) / right: Some(20)".
#[test]
fn a_crowd_at_one_address_may_have_twenty_signing_in() {
    let t = Instant::now();
    let first_busy = |settings: &FloodSettings| {
        let flood = Flood::default();
        flood.set_for_test(settings.clone());
        (0..60).position(|i| flood.open("10.5.1.1", 500, t + Duration::from_millis(i)).unwrap().busy)
    };
    let mut s = FloodSettings::default();
    assert!(!s.crowd_at_one_address, "off until the owner turns it on");
    assert_eq!(first_busy(&s), Some(8), "as shipped");
    s.crowd_at_one_address = true;
    assert_eq!(first_busy(&s), Some(20), "with room for a crowd");
    s.opening_per_address = 40;
    assert_eq!(first_busy(&s), Some(40), "the owner's own higher number");
    let (fast, usual) = (f64::from(CROWD_OPENING) / (crate::relay::ip_limit::CROWD_SOCKETS.per_minute / 60.0), 8.0 / (crate::relay::ip_limit::Class::Socket.allowance().per_minute / 60.0));
    assert!(fast >= usual, "a member at the address has {fast} s to sign in against a neighbour who opens sockets without a stop, and {usual} s without the switch");
}

/// The proving pool's two per address at once work the same way as the opening limit (third round,
/// finding 1): past them the address's own oldest in the pool makes room, never another address's
/// place and never a refusal; and there is no limit a minute on starting in the pool (it refused a
/// shared address after two a minute; the edge already holds an address to about two sockets a
/// second).
/// Red evidence (2026-11-28, the code before this round, seen in the combined sabotage run with the
/// busy rule kept): "an address at the pool's two closes its own oldest there, never refused: \"This
/// server has no room for newcomers right now. ...\"".
#[test]
fn the_pools_two_per_address_close_the_addresss_own_oldest() {
    let t = Instant::now();
    let ms = |n: u64| t + Duration::from_millis(n);
    // 20 slots: open share 16, pool 4.
    let flood = Flood::default();
    for a in 0..2 {
        for i in 0..8 {
            flood.open(&format!("10.6.0.{a}"), 20, ms(i)).unwrap();
        }
    }
    let q = flood.open("10.6.1.1", 20, ms(20)).unwrap();
    assert_eq!(q.lane, Lane::Proving);
    let p: Vec<Opened> = (0..5).map(|i| flood.open("10.6.1.2", 20, ms(30 + i)).expect("an address at the pool's two closes its own oldest there, never refused")).collect();
    assert!(p.iter().all(|o| o.lane == Lane::Proving), "five started in the pool within a second, none refused");
    let gone: Vec<bool> = p.iter().map(kicked).collect();
    assert_eq!(gone, [true, true, true, false, false], "each past two closed the address's own oldest in the pool");
    assert!(!kicked(&q), "another address's place in the pool is untouched");
}

/// Eviction closes the OLDEST socket still signing in (third round, finding 3): the old rule picked
/// the address holding the most, which hit shared addresses and households first. Here the full
/// proving pool.
/// Red evidence (2026-11-28, the code before this round): "the pool's oldest socket made room, not
/// the address holding the most".
#[test]
fn eviction_closes_the_oldest_whoever_holds_it() {
    let t = Instant::now();
    let ms = |n: u64| t + Duration::from_millis(n);
    // 20 slots: open share 16, pool 4.
    let flood = Flood::default();
    for a in 0..2 {
        for i in 0..8 {
            flood.open(&format!("10.7.0.{a}"), 20, ms(i)).unwrap();
        }
    }
    let a = flood.open("10.7.1.1", 20, ms(10)).unwrap();
    let b1 = flood.open("10.7.1.2", 20, ms(11)).unwrap();
    let b2 = flood.open("10.7.1.2", 20, ms(12)).unwrap();
    let c = flood.open("10.7.1.3", 20, ms(13)).unwrap();
    let d = flood.open("10.7.1.4", 20, ms(14)).unwrap();
    assert!([&a, &b1, &b2, &c, &d].iter().all(|o| o.lane == Lane::Proving));
    assert!(kicked(&a), "the pool's oldest socket made room, not the address holding the most");
    assert!(!kicked(&b1) && !kicked(&b2) && !kicked(&c) && !kicked(&d));
}

/// A member signing in past the room kept closes the open share's OLDEST socket still signing in,
/// not one from the address holding the most (third round, finding 3).
/// Red evidence (2026-11-28, seen in the combined sabotage run with the old rule put back for this
/// eviction alone): "the open share's oldest socket made room for the member past the room kept".
#[test]
fn a_member_at_capacity_closes_the_open_shares_oldest() {
    let t = Instant::now();
    let ms = |n: u64| t + Duration::from_millis(n);
    // 10 slots: open share 8, room kept 2, pool 2.
    let flood = Flood::default();
    let x = flood.open("10.8.0.1", 10, ms(0)).unwrap();
    let ys: Vec<Opened> = (1..8).map(|i| flood.open("10.8.0.2", 10, ms(i)).unwrap()).collect();
    for n in 0..3u64 {
        let addr = format!("10.8.1.{n}");
        let m = flood.open(&addr, 10, ms(20 + n)).unwrap();
        assert_eq!(m.lane, Lane::Proving);
        flood.signed_in(&addr, &fake_key(500 + n as u32), Tier::Verified, m.id, m.lane, 10, ms(30 + n)).unwrap();
    }
    assert!(kicked(&x), "the open share's oldest socket made room for the member past the room kept");
    assert!(ys.iter().all(|o| !kicked(o)), "not the address holding the most");
}

/// A socket closed to make room never signs in (third round, finding 4): its proof may already be
/// on its way to being checked when it is closed, and counting it then broke the shares' sums.
/// Red evidence (2026-11-28, the code before this round): "a socket closed to make room never signs
/// in: Ok(Known)".
#[test]
fn a_socket_closed_to_make_room_cannot_sign_in() {
    let t = Instant::now();
    let ms = |n: u64| t + Duration::from_millis(n);
    // 20 slots: open share 16, pool 4.
    let flood = Flood::default();
    for a in 0..2 {
        for i in 0..8 {
            flood.open(&format!("10.9.0.{a}"), 20, ms(i)).unwrap();
        }
    }
    let m = flood.open("10.9.1.1", 20, ms(10)).unwrap();
    for i in 0..4 {
        flood.open(&format!("10.9.2.{i}"), 20, ms(11 + i)).unwrap();
    }
    assert!(kicked(&m), "the member's socket, the pool's oldest, was closed to make room");
    let got = flood.signed_in("10.9.1.1", &fake_key(600), Tier::Verified, m.id, Lane::Proving, 20, ms(20));
    assert!(got.is_err(), "a socket closed to make room never signs in: {got:?}");
    assert_eq!(flood.status(20, ms(20))["slots"]["known"], 0, "and is not counted");
}

/// The same for a socket that turns out to be a peer relay: closed to make room before its hello,
/// it is not counted with the known, and closes (third round, finding 4).
/// Red evidence (2026-11-28, seen in the combined sabotage run with `peer_relay` counting a
/// forgotten socket as it did): "a peer relay's socket closed to make room is not counted".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_peer_relays_socket_closed_to_make_room_is_not_counted() {
    let state = RelayState::new(Storage::open_temp("flood_peer_closed"));
    state.flood.found(Found { places: 20, by: By::Memory });
    let state = Arc::new(state);
    // 20 slots: open share 16, pool 4.
    for a in 0..2 {
        for _ in 0..8 {
            state.flood.open(&format!("10.11.0.{a}"), 20, Instant::now()).unwrap();
        }
    }
    let mut slot = Slot::open(&state, "10.11.1.1").unwrap();
    assert_eq!(slot.lane(), Lane::Proving);
    for i in 0..4 {
        state.flood.open(&format!("10.11.2.{i}"), 20, Instant::now()).unwrap();
    }
    assert!(!slot.peer_relay(), "a peer relay's socket closed to make room is not counted");
    assert_eq!(state.flood.status(20, Instant::now())["slots"]["known"], 0, "and the known are as they were");
}

/// The server's places cap the sockets again (third round, finding 6): the open share's are
/// also bounded by the signed-in members, so newcomers, members and sockets signing in in the open
/// share hold at most that many; past it a socket goes only to the proving pool.
/// Red evidence (2026-11-28, the code before this round): "past the places a socket goes only
/// to the proving pool: left: Open, right: Proving".
#[test]
fn the_places_cap_the_sockets_again() {
    let flood = Flood::default();
    let t = Instant::now();
    // 10 slots: open share 8, room kept 2, pool 2. Nine known members signed in.
    for n in 0..9u32 {
        let addr = format!("10.10.0.{n}");
        let o = flood.open(&addr, 10, t).unwrap();
        flood.signed_in(&addr, &fake_key(700 + n), Tier::Verified, o.id, o.lane, 10, t).unwrap();
    }
    assert_eq!(flood.open("10.10.1.1", 10, t).unwrap().lane, Lane::Open, "the tenth place");
    assert_eq!(flood.open("10.10.1.2", 10, t).unwrap().lane, Lane::Proving, "past the places a socket goes only to the proving pool");
}

/// A poisoned lock (a panic elsewhere while holding it) never shuts anyone out, the owner's door
/// least of all (third round, finding 7): the tables are counters, still usable after a panic.
/// Red evidence (2026-11-28, the code before this round): "the owner's door, after a panic
/// elsewhere: left: None, right: Some(Door)".
#[test]
fn a_poisoned_lock_never_shuts_anyone_out() {
    let flood = Flood::default();
    flood.poison_for_test();
    let t = Instant::now();
    let door = crate::relay::audience::door_key("127.0.0.1".into(), crate::relay::audience::Door::Owner);
    assert_eq!(flood.open(&door, 10, t).map(|o| o.lane).ok(), Some(Lane::Door), "the owner's door, after a panic elsewhere");
    assert_eq!(flood.open("192.0.2.70", 10, t).map(|o| o.lane).ok(), Some(Lane::Open), "and everyone else");
}

/// The owner's allowance is no limit, always: no admin can set it (finding 5).
/// Red evidence (2026-11-28, `Allowances::set` taking the owner's again): "the owner's allowance
/// cannot be set: left: true".
#[test]
fn the_owners_allowance_is_no_limit_always() {
    let mut a = Allowances::default();
    assert_eq!(a.of(Tier::Owner), NO_LIMIT);
    assert!(!a.set(Tier::Owner, Allowance { sign_ins_per_minute: 1, messages_per_minute: 1 }), "the owner's allowance cannot be set");
    assert_eq!(a.of(Tier::Owner), NO_LIMIT);
    assert!(!Tier::SETTABLE.contains(&Tier::Owner));
}

// ── The critic's final look (2026-11-28): nothing that is closed to make room may outlive it ──

/// A sink that never takes anything: a socket whose reader never reads, once every buffer between
/// is full.
struct NeverReads;

impl futures::Sink<u8> for NeverReads {
    type Error = ();
    fn poll_ready(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), ()>> {
        std::task::Poll::Pending
    }
    fn start_send(self: std::pin::Pin<&mut Self>, _: u8) -> Result<(), ()> {
        Ok(())
    }
    fn poll_flush(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), ()>> {
        std::task::Poll::Pending
    }
    fn poll_close(self: std::pin::Pin<&mut Self>, _: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), ()>> {
        std::task::Poll::Pending
    }
}

/// Every send and close before sign-in has a time limit (the final look's blocker: a socket closed
/// to make room leaves every count at once, so a task stuck in a send to a reader that never reads
/// kept its socket, its buffers and its file handle for ever, uncounted).
/// Red evidence (2026-11-28, `send_within` without its limit): "a send to a socket that never
/// reads gives up within the limit: left: Err(Elapsed(())), right: Ok(false)".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_send_before_sign_in_has_a_time_limit() {
    let mut stuck = NeverReads;
    let sent = tokio::time::timeout(SEND_WITHIN * 2, send_within(&mut stuck, 0u8)).await;
    assert_eq!(sent, Ok(false), "a send to a socket that never reads gives up within the limit");
    let closed = tokio::time::timeout(SEND_WITHIN * 2, close_within::<_, u8>(&mut stuck)).await;
    assert!(closed.is_ok(), "and so does its close");
}

/// The whole path: a client that never reads floods sign-in answers with no challenge pending (each
/// one used to get a reply, uncounted, until the relay's send buffer filled and its task blocked in
/// the send), then three members signing in past the room kept close it, the open share's oldest,
/// to make room. The relay then holds exactly what it counts (seven silent sockets with 30 seconds
/// left and three members, none of which closes by itself meanwhile): nothing stuck outlives its
/// place.
/// Red evidence (2026-11-28, the code before the final look): "a socket that never reads leaves no
/// live socket behind: 11 live, 10 counted" (and the relay's own stall seen: "... the flood ended
/// by the relay not reading for 3 s").
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_socket_that_never_reads_leaves_no_live_socket_behind() {
    use std::sync::atomic::Ordering;
    // Ten slots: open share 8, room kept 2, pool 2.
    let r = relay("never_reads", 10, FloodSettings::default()).await;
    let addr = "198.51.100.120";
    let base = r.state.connection_count.load(Ordering::SeqCst);
    let mut stuck = open_from(&r, addr).await;
    wait_for_opening(&r, 1).await;
    let frame = json!({ "type": "identify_response", "sig_b64": "AA==", "audience": HOST }).to_string();
    // Until the relay has not read a frame for 3 seconds running: a stall that lasts, every buffer
    // between full (a shorter one passes, as the receiving side's window grows).
    let mut sent = 0u32;
    let mut stalls = 0;
    let mut ended = "the count";
    for _ in 0..4_000_000 {
        match tokio::time::timeout(Duration::from_millis(500), stuck.send(WsMsg::Text(frame.clone().into()))).await {
            Ok(Ok(())) => {
                sent += 1;
                stalls = 0;
            }
            Ok(Err(_)) => {
                ended = "the relay closing it";
                break;
            }
            Err(_) => {
                stalls += 1;
                if stalls >= 6 {
                    ended = "the relay not reading for 3 s (stuck in a send)";
                    break;
                }
            }
        }
    }
    eprintln!("a socket that never reads: {sent} answers sent, the flood ended by {ended}");
    // Seven silent sockets fill the open share behind it (the stuck one, if still there, is its oldest).
    let mut silent = Vec::new();
    for a in 0..7 {
        silent.push(open_from(&r, &format!("203.0.113.{}", 60 + a)).await);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    // Three members through the proving pool: the third is past the room kept and closes the open
    // share's oldest socket still signing in.
    let mut members = Vec::new();
    for n in 0..3u8 {
        let (_, key) = keypair(181 + n);
        r.state.db.set_role(&key, "verified").unwrap();
        let (sock, got) = sign_in_from(&r, &format!("192.0.2.{}", 181 + n), 181 + n).await;
        assert!(signed_in(&got), "member {n} signs in: {got}");
        members.push(sock);
    }
    let until = Instant::now() + SEND_WITHIN + Duration::from_secs(4);
    loop {
        let live = r.state.connection_count.load(Ordering::SeqCst) - base;
        if live == 10 {
            break;
        }
        assert!(Instant::now() < until, "a socket that never reads leaves no live socket behind: {live} live, 10 counted");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    drop(stuck);
}

/// The backstop: past the live ceiling (every socket the relay holds, its tasks still closing
/// included) a new socket is refused in the full server's words.
/// Red evidence (2026-11-28, the code before the final look): "past the live ceiling a socket is
/// refused: None".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn past_the_live_ceiling_a_socket_is_refused() {
    use std::sync::atomic::Ordering;
    let r = relay("backstop", 20, FloodSettings::default()).await;
    let ceiling = r.state.flood.live_ceiling(20);
    // Stand-ins for that many sockets the relay still holds.
    r.state.connection_count.fetch_add(ceiling, Ordering::SeqCst);
    let mut sock = open_from(&r, "192.0.2.130").await;
    let got = heard(&mut sock, 2_000).await;
    assert!(got.as_deref().is_some_and(|t| t.contains("This server is full right now")), "past the live ceiling a socket is refused: {got:?}");
    r.state.connection_count.fetch_sub(ceiling, Ordering::SeqCst);
}

/// The live ceiling never refuses the owner's door (it has its own cap of 32), and is the counted
/// ceiling (the places, the pool, the door) plus half the places again for sockets
/// in their last seconds of closing and peer relays.
/// Red evidence (2026-11-28, `over_live_ceiling` refusing nothing): "a socket past the live ceiling".
#[test]
fn the_live_ceiling_spares_the_owners_door() {
    let flood = Flood::default();
    assert_eq!(flood.live_ceiling(500), 500 + 25 + DOOR_MAX + 250);
    let door = crate::relay::audience::door_key("127.0.0.1".into(), crate::relay::audience::Door::Owner);
    assert!(flood.over_live_ceiling("192.0.2.131", 808, 500), "a socket past the live ceiling");
    assert!(!flood.over_live_ceiling("192.0.2.131", 807, 500), "and not at it");
    assert!(!flood.over_live_ceiling(&door, 10_000, 500), "never the owner's door");
}

/// A puzzle extends a socket's time to sign in, but never past 90 seconds from its opening (the
/// final look: five claims each just before the deadline held a socket some 300 seconds, which
/// made holding eight sockets nearly free). A first puzzle within the usual 30 seconds still gets
/// its whole 60.
/// Red evidence (2026-11-28, `deadline_with_puzzle` without its cap): "never past 90 seconds from
/// opening: left: 140s, right: 90s".
#[test]
fn a_puzzle_never_keeps_a_socket_past_ninety_seconds() {
    let t0 = Instant::now();
    let s = |n: u64| t0 + Duration::from_secs(n);
    assert_eq!(deadline_with_puzzle(t0, s(30), s(29)), s(89), "a first puzzle within the usual window gets its 60 seconds");
    assert_eq!(deadline_with_puzzle(t0, s(10), s(9)), s(69), "in the proving pool too");
    let late = deadline_with_puzzle(t0, s(89), s(80));
    assert_eq!(late - t0, SIGN_IN_AT_MOST, "never past 90 seconds from opening");
}

/// What the server found room for holds until the owner fixes a number: then exactly theirs, fewer or more, at once and
/// after a restart, until they give it back (operator, 2026-12-26). Too few to get in themselves is never one of them.
#[test]
fn the_owners_number_wins_over_the_one_found() {
    let db = Storage::open_temp("flood_owners_number");
    let flood = Flood::load(&db);
    flood.found(Found { places: 4_030, by: By::Memory });
    assert_eq!(flood.most(), 4_030, "nothing fixed: what it found");
    let fix = |connections: u32| flood.save(&db, &FloodSettings { connections, ..flood.settings() }).unwrap();
    for number in [300, 9_000] {
        fix(number);
        assert_eq!(flood.most(), number as usize);
        flood.found(Found { places: 4_100, by: By::Memory });
        assert_eq!(flood.most(), number as usize, "and the next look changes nothing");
        assert_eq!(Flood::load(&db).most(), number as usize, "nor does a restart");
    }
    assert_eq!(fix(3).connections, FEWEST);
    fix(0);
    assert_eq!(flood.most(), 4_100, "given back");
}

/// The room shrinks under the people who are here (something else took the memory): nobody is put out, nobody new gets in,
/// and it opens again by itself.
#[test]
fn less_room_puts_nobody_out() {
    let state = Arc::new(RelayState::new(Storage::open_temp("flood_less_room")));
    let room = |places: usize| state.flood.found(Found { places, by: By::Memory });
    room(100);
    let mut here: Vec<Slot> = Vec::new();
    for n in 0..60 {
        let mut slot = Slot::open(&state, &format!("10.20.{n}.1")).unwrap();
        slot.signed_in(&format!("person-{n}"), Tier::New).unwrap();
        here.push(slot);
    }
    assert_eq!(state.flood.connected(), 60);
    room(50);
    let mut late = Slot::open(&state, "10.21.0.1").unwrap();
    assert_eq!(late.signed_in("late", Tier::New), Err(Some(NO_ROOM.to_string())));
    drop(late);
    assert_eq!(state.flood.connected(), 60, "everybody is still here");
    room(100);
    let mut again = Slot::open(&state, "10.21.0.1").unwrap();
    assert_eq!(again.signed_in("late", Tier::New), Ok(()));
}
