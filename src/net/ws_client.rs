//! WebSocket client for the HumanityOS chat relay server.
//!
//! Connects to the relay at `/ws`, sends an `identify` message, and then
//! runs read/write pumps on a background thread. The game thread communicates
//! via `std::sync::mpsc` channels (non-blocking).
//!
//! WAKING THE PROGRAM (base service rung 1 piece 1d, 2026-12-15). The game reads every connection
//! each frame; the base service sleeps until something happens, so whatever a connection hands over
//! (a frame, its opening or dropping) calls the waker its process set once ([`set_waker`]). Between
//! reads the network thread waits on its outgoing queue ([`IDLE_FIRST`] to [`IDLE_MOST`]): a message
//! to send leaves the moment it is queued, and a quiet link wakes ten times a second instead of the
//! 200 a fixed 5 ms sleep cost every link, all day.
//!
//! IS THE SERVER STILL THERE (2026-12-31): a line can die and neither end hear of it, after the computer slept or when something between
//! cuts it. Once nothing went out or nothing came in for a while the app asks with a ping ([`Quiet`]), and a server that says nothing at
//! all after that is a dropped connection like any other, so the app dials again. The server does the same from its side
//! (src/relay/still_there.rs).

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// First reconnect delay, in seconds, and the value the ladder resets to once
/// a connection genuinely succeeds. The ladder doubles from here to a 60 s cap:
/// 0.75 -> 1.5 -> 3 -> 6 -> 12 -> 24 -> 48 -> 60.
///
/// This used to be 5 seconds, which meant a one-second network blip still cost
/// five seconds off the air. Sub-second is safe here BECAUSE of the
/// `LinkState` fix below: the 2026-08-13 outage was bad not because the first
/// delay was short but because the ladder RESET on every spawn, so it never
/// climbed. Now only a proven connection resets it, so a real outage still
/// reaches the 60 s cap in eight attempts, inside about two minutes.
///
/// Pair this with the relay's `reconnect_grace_secs` (default 90): the first
/// several rungs all land well inside the window where the server is still
/// holding your place in the world.
pub const RECONNECT_DELAY_INITIAL_SECS: f32 = 0.75;

/// How long the network thread waits for something to send when the server sent nothing: this long
/// after any traffic, doubling while the link stays quiet, up to [`IDLE_MOST`]. It waits on the
/// outgoing queue, so a message to send never waits; only a message FROM the server may wait, at most
/// `IDLE_MOST` and only after a quiet spell. (A fixed 5 ms sleep before piece 1d.)
pub const IDLE_FIRST: Duration = Duration::from_millis(5);
/// The longest wait between reads of a quiet link: a server's first message after a quiet spell
/// reaches the app at most this late, and a quiet link wakes ten times a second.
pub const IDLE_MOST: Duration = Duration::from_millis(100);

/// The program's waker ([`set_waker`]): none in the game, which reads every connection each frame.
static WAKER: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

/// Wake the program whenever a connection has something for it: a frame, its opening or dropping,
/// and (their own threads call [`wake`]) a room's history read or a sign-in puzzle solved. Set once
/// per process by a program that sleeps until something happens (the base service's event loop,
/// piece 1d); a second call is ignored.
pub fn set_waker(wake: Box<dyn Fn() + Send + Sync>) {
    let _ = WAKER.set(wake);
}

/// Call the program's waker, if it set one ([`set_waker`]): one atomic load when none is set.
pub fn wake() {
    if let Some(w) = WAKER.get() {
        w();
    }
}

/// The next wait between reads of a quiet link: doubled, at most [`IDLE_MOST`].
fn longer_wait(idle: Duration) -> Duration {
    (idle * 2).min(IDLE_MOST)
}

/// What waiting between reads gave ([`wait_for_send`]).
#[derive(Debug, PartialEq)]
enum Waited {
    /// A message the program queued: sent first on the next turn.
    Send(String),
    /// `idle` passed with nothing to send: read the socket again.
    Quiet,
    /// The program let the client go: the send loop closes the socket.
    LetGo,
}

/// Wait for a message to send, at most `idle`: the network thread's pause between reads of a
/// socket that had nothing, ended at once by a message queued (so a send never waits for the pause).
fn wait_for_send(rx: &mpsc::Receiver<String>, idle: Duration) -> Waited {
    match rx.recv_timeout(idle) {
        Ok(msg) => Waited::Send(msg),
        Err(mpsc::RecvTimeoutError::Timeout) => Waited::Quiet,
        Err(mpsc::RecvTimeoutError::Disconnected) => Waited::LetGo,
    }
}

/// The program's end of a connection's inbound channel: whatever the network thread hands over also
/// wakes the program ([`wake`]).
struct ToApp(mpsc::Sender<String>, mpsc::SyncSender<Vec<u8>>);

/// How many messages in bytes wait to be taken (`take_bytes`), and how long one may be. They are the movement of the
/// people around, about 30 a second (humanity_core::move_row), and pictures of an attack (humanity_systems::attack_seen):
/// enough for a loading screen of some 15 seconds. One that nobody takes, or that is too long to be one, is of no use.
const BYTES_WAITING: usize = 512;
const BYTES_MOST: usize = 64 * 1024;

impl ToApp {
    /// A message in bytes, if there is room for it.
    fn send_bytes(&self, bytes: &[u8]) {
        if bytes.len() <= BYTES_MOST && self.1.try_send(bytes.to_vec()).is_ok() {
            wake();
        }
    }

    fn send(&self, msg: String) -> Result<(), mpsc::SendError<String>> {
        let sent = self.0.send(msg);
        wake();
        sent
    }
}

/// The link's honest lifecycle. The old model was a single `connected: bool`
/// initialized to TRUE "optimistically", which had two real consequences
/// during the 2026-08-13 outage: the reconnect backoff reset itself on every
/// spawn (so it retried forever at the minimum delay), and the history fetch
/// fired on a socket that never opened, stalling the render thread ~21 s per
/// cycle on the OS connect timeout: the operator's "app froze in chat"
/// report. Three states make the truth expressible: a fresh spawn is
/// CONNECTING (neither alive nor dead), only the network thread's
/// __CONNECTED__ sentinel proves Connected, and only a failure/close proves
/// Dropped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LinkState {
    Connecting,
    Connected,
    Dropped,
}

/// How many frames sent before the relay signs this socket in are kept, in order, to go once it
/// does (2026-12-01, BUG-446). Before it binds a socket the relay drops every frame but the sign-in
/// itself, silently (relay.rs `_ => continue`, its flood defence), and the gap from the socket
/// opening to the first `peer_list` is usually under a second, up to about a minute when a busy
/// server sets a puzzle. Buttons pressed and requests made in that gap used to be counted as done
/// and lost. 256 is far more than a person presses in a minute; past it the OLDEST waiting frame
/// is dropped (a sender that floods repeats state, whose latest frame matters most) and the log
/// says how many were dropped when the socket signs in.
pub const BEFORE_SIGN_IN_MAX: usize = 256;

/// Frames waiting for sign-in, oldest first, and how many fell off the front past the bound.
#[derive(Default)]
struct BeforeSignIn {
    frames: std::collections::VecDeque<String>,
    dropped: usize,
}

impl BeforeSignIn {
    fn push(&mut self, msg: &str) {
        if self.frames.len() >= BEFORE_SIGN_IN_MAX {
            self.frames.pop_front();
            self.dropped += 1;
        }
        self.frames.push_back(msg.to_string());
    }
}

/// Whether `msg` is a `peer_list`: the relay's first one on a socket is it accepting the sign-in.
fn is_peer_list(msg: &str) -> bool {
    msg.contains("\"peer_list\"")
        && serde_json::from_str::<serde_json::Value>(msg)
            .ok()
            .is_some_and(|v| v.get("type").and_then(|t| t.as_str()) == Some("peer_list"))
}

/// A WebSocket client that talks to the relay server's chat protocol.
///
/// Communication with the game thread is entirely through channels:
/// - `send()` enqueues an outbound JSON string (a `dm_put` to my own mailbox waits a random while
///   first, `net/self_mail.rs`; `send_now()` never waits)
/// - `poll_messages()` drains inbound JSON strings, and sends what has waited long enough
pub struct WsClient {
    /// Send raw JSON strings to the network thread for transmission.
    sender: Option<mpsc::Sender<String>>,
    /// Receive raw JSON strings from the network thread, and the messages that are bytes.
    receiver: mpsc::Receiver<String>,
    bytes: mpsc::Receiver<Vec<u8>>,
    /// Honest link lifecycle; see LinkState.
    state: LinkState,
    /// True once the relay signed this socket in (the first `peer_list` `poll_messages` sees),
    /// false again when it drops. Until then everything sent waits in `before_sign_in` but the
    /// sign-in frames themselves (`send_raw`). Parked links (engine/bg_connections.rs) are
    /// clients of this type too, so they wait the same way.
    signed_in: bool,
    /// Frames sent before sign-in, to go in order once it comes (`BEFORE_SIGN_IN_MAX`).
    before_sign_in: std::sync::Mutex<BeforeSignIn>,
    /// The relay server URL (e.g., "wss://united-humanity.us/ws").
    server_url: String,
    /// The user's display name (sent in the identify message).
    user_name: String,
    /// The identity this connection signs in as: a `dm_put` addressed to it is mail to myself.
    me: String,
    /// Whether mail to myself waits before it goes (BUG-259): every real connection; a recording
    /// test client only when it asks (`recording_holding`).
    holds_self_mail: bool,
    /// Mail to myself waiting to go (`send` takes `&self`, hence the lock).
    self_mail: std::sync::Mutex<crate::net::self_mail::SelfMail>,
    /// A busy server's sign-in puzzle being solved, with the signed response it goes out with
    /// (net/puzzle_solve.rs, docs/design/flood-defense.md); polled with the messages each frame.
    puzzle: std::sync::Mutex<Option<crate::net::puzzle_solve::PuzzleJob>>,
}

impl WsClient {
    /// Create a new client and immediately connect on a background thread.
    ///
    /// `url` should be a WebSocket URL like `"wss://united-humanity.us/ws"`.
    /// `name` is the display name sent in the identify message.
    /// `pubkey_hex` is the Dilithium3 public key hex (the full-PQ identity).
    pub fn connect(url: &str, name: &str, pubkey_hex: &str) -> Self {
        Self::connect_with_key_card(url, name, pubkey_hex, "")
    }

    /// Connect, sending this identity's key card with the sign-in (`key_card_json`: the JSON of
    /// the card its own app signed, engine/key_cards.rs; empty sends none). The card is how anyone
    /// learns, and checks, the Kyber768 key to seal private messages to us with (2026-10-22).
    pub fn connect_with_key_card(url: &str, name: &str, pubkey_hex: &str, key_card_json: &str) -> Self {
        Self::connect_identifying(url, name, pubkey_hex, key_card_json, false, QUIET)
    }

    /// The Chat page's Connect pressed on a server whose account this identity erased
    /// (BUG-135): the identify says `sign_up_again`, so the relay forgets the erase it remembers
    /// and signs the person up again (relay handlers/sign_ups.rs). Every other connect, and
    /// every automatic reconnect, uses `connect_with_key_card`, which never says it.
    pub fn connect_signing_up_again(url: &str, name: &str, pubkey_hex: &str, key_card_json: &str) -> Self {
        Self::connect_identifying(url, name, pubkey_hex, key_card_json, true, QUIET)
    }

    fn connect_identifying(url: &str, name: &str, pubkey_hex: &str, key_card_json: &str, sign_up_again: bool, quiet: Quiet) -> Self {
        let (tx_to_net, rx_from_game) = mpsc::channel::<String>();
        let (tx_to_game, rx_from_net) = mpsc::channel::<String>();
        let (tx_bytes, rx_bytes) = mpsc::sync_channel::<Vec<u8>>(BYTES_WAITING);

        let url_owned = url.to_string();
        let name_owned = name.to_string();
        let pubkey_owned = pubkey_hex.to_string();
        let card_owned = key_card_json.to_string();

        thread::spawn(move || {
            run_connection(url_owned, name_owned, pubkey_owned, card_owned, sign_up_again, quiet, rx_from_game, ToApp(tx_to_game, tx_bytes));
        });

        // Mail to myself an earlier client of this server left waiting (a reconnect) goes out on
        // this one when it is due.
        let mut held = crate::net::self_mail::SelfMail::default();
        held.adopt(crate::net::self_mail::take_left(url, pubkey_hex));
        Self {
            sender: Some(tx_to_net),
            receiver: rx_from_net,
            bytes: rx_bytes,
            state: LinkState::Connecting,
            signed_in: false,
            before_sign_in: std::sync::Mutex::new(BeforeSignIn::default()),
            server_url: url.to_string(),
            user_name: name.to_string(),
            me: pubkey_hex.to_string(),
            holds_self_mail: true,
            self_mail: std::sync::Mutex::new(held),
            puzzle: std::sync::Mutex::new(None),
        }
    }

    /// Test-only: a client that counts as connected and signed in and hands every frame sent
    /// through it to the returned receiver instead of a network thread, so a test can record
    /// exactly what a feature sends (the protected setup's proof, 10h: turning it on sends one
    /// `reach_set` and nothing else). Nothing ever arrives on it.
    #[cfg(test)]
    pub fn recording() -> (Self, mpsc::Receiver<String>) {
        let (client, sent, _inbound) = Self::recording_signing_in();
        let mut client = client;
        client.signed_in = true;
        (client, sent)
    }

    /// Test-only: `recording`, its socket open but not signed in yet, with the sender of what
    /// arrives on it (a test pushes the relay's `peer_list` there to sign it in).
    #[cfg(test)]
    pub fn recording_signing_in() -> (Self, mpsc::Receiver<String>, mpsc::Sender<String>) {
        let (tx, sent) = mpsc::channel::<String>();
        let (inbound, receiver) = mpsc::channel::<String>();
        let client = Self {
            sender: Some(tx),
            receiver,
            bytes: mpsc::sync_channel(1).1,
            state: LinkState::Connected,
            signed_in: false,
            before_sign_in: std::sync::Mutex::new(BeforeSignIn::default()),
            server_url: "wss://recording.invalid/ws".to_string(),
            user_name: String::new(),
            me: String::new(),
            // Frames go out as they are sent, so a feature's test sees its own copies at once;
            // `recording_holding` is the client that waits as a real one does.
            holds_self_mail: false,
            self_mail: std::sync::Mutex::new(Default::default()),
            puzzle: std::sync::Mutex::new(None),
        };
        (client, sent, inbound)
    }

    /// Test-only: `recording`, signed in as `name` (what `user_name` answers).
    #[cfg(test)]
    pub fn recording_as(name: &str) -> (Self, mpsc::Receiver<String>) {
        let (mut client, sent) = Self::recording();
        client.user_name = name.to_string();
        (client, sent)
    }

    /// Test-only: `recording` signed in as `me`, holding mail to `me` as every real connection
    /// does (BUG-259). `release_due_at` moves its clock.
    #[cfg(test)]
    pub fn recording_holding(me: &str) -> (Self, mpsc::Receiver<String>) {
        let (mut client, sent) = Self::recording();
        client.me = me.to_string();
        client.holds_self_mail = true;
        (client, sent)
    }

    /// Whether this client holds mail to myself before it goes (every real connection does).
    pub fn holds_self_mail(&self) -> bool {
        self.holds_self_mail
    }

    /// Send a raw JSON message string to the server. A `dm_put` to my own mailbox waits a random
    /// 20 s to 2 min first, after any already waiting (net/self_mail.rs, BUG-259): my copy of a
    /// message never goes beside the recipient's. A note that pairs with nothing and keeps its own
    /// "not sent yet" mark uses [`Self::send_now`]. Either way nothing goes before the relay signs
    /// this socket in (BUG-446): it waits for that, in order.
    pub fn send(&self, msg: &str) {
        if self.holds_self_mail && crate::net::self_mail::is_self_put(msg, &self.me) {
            if let Ok(mut q) = self.self_mail.lock() {
                q.hold(msg.to_string(), std::time::Instant::now(), crate::net::self_mail::random_delay());
                return;
            }
        }
        self.send_now(msg);
    }

    /// Send a raw JSON message string to the server at once, mail to myself included; before the
    /// relay has signed this socket in, it waits for that in order (`BEFORE_SIGN_IN_MAX`, BUG-446).
    pub fn send_now(&self, msg: &str) {
        if !self.signed_in {
            if let Ok(mut q) = self.before_sign_in.lock() {
                q.push(msg);
                return;
            }
        }
        self.send_raw(msg);
    }

    /// Put `msg` on the socket now, signed in or not: only the sign-in itself (`answer_challenge`,
    /// `pump_puzzle`) and what waited for it go this way.
    fn send_raw(&self, msg: &str) {
        if let Some(ref tx) = self.sender {
            let _ = tx.send(msg.to_string());
        }
    }

    /// The relay signed this socket in: what waited for it goes, in the order it was sent.
    fn flush_before_sign_in(&self) {
        let (frames, dropped) = match self.before_sign_in.lock() {
            Ok(mut q) => (std::mem::take(&mut q.frames), std::mem::take(&mut q.dropped)),
            Err(_) => return,
        };
        if dropped > 0 {
            log::warn!("WsClient: {dropped} frames sent before sign-in were dropped (more than {BEFORE_SIGN_IN_MAX} waited)");
        }
        for f in frames {
            self.send_raw(&f);
        }
    }

    /// Send the mail to myself due at `now`, on a signed-in socket. Called from `poll_messages`
    /// each frame with the time now.
    fn release_due(&self, now: std::time::Instant) {
        if !self.is_connected() || !self.signed_in {
            return; // kept until the socket is up and signed in (BUG-446)
        }
        let due = match self.self_mail.lock() {
            Ok(mut q) => q.due(now),
            Err(_) => return,
        };
        for f in due {
            self.send_raw(&f);
        }
    }

    /// Test-only: release what is due at `now` (a test's clock).
    #[cfg(test)]
    pub fn release_due_at(&self, now: std::time::Instant) {
        self.release_due(now);
    }

    /// When mail to myself is next due to go (BUG-259's delay), for a program that sleeps between
    /// events (the base service, piece 1d) to wake for it. None while there is none, or while the
    /// socket is not up and signed in: the sign-in is a frame, which wakes the program anyway.
    pub fn next_due(&self) -> Option<std::time::Instant> {
        if !self.is_connected() || !self.signed_in {
            return None;
        }
        self.self_mail.lock().ok().and_then(|q| q.next_due())
    }

    /// Mail to myself still waiting.
    pub fn self_mail_waiting(&self) -> usize {
        self.self_mail.lock().map(|q| q.len()).unwrap_or(0)
    }

    /// Send everything still waiting at once (the connection is closing while still up and signed
    /// in), or, with the socket down or not signed in yet (the relay would drop it, BUG-446), leave
    /// it for the next client of this server and identity.
    fn hand_off_self_mail(&mut self) {
        let left = match self.self_mail.lock() {
            Ok(mut q) => q.take_all(),
            Err(_) => return,
        };
        if left.is_empty() {
            return;
        }
        if self.sender.is_some() && self.state == LinkState::Connected && self.signed_in {
            for (_, f) in left {
                self.send_raw(&f);
            }
        } else {
            crate::net::self_mail::leave_for_next(&self.server_url, &self.me, left);
        }
    }

    /// The messages in bytes since they were last taken.
    pub fn take_bytes(&mut self) -> Vec<Vec<u8>> {
        self.bytes.try_iter().collect()
    }

    /// Non-blocking drain of all received JSON messages.
    pub fn poll_messages(&mut self) -> Vec<String> {
        let mut msgs = Vec::new();
        let mut just_signed_in = false;
        loop {
            match self.receiver.try_recv() {
                Ok(msg) => {
                    // A special disconnect sentinel
                    if msg == "__DISCONNECTED__" {
                        self.state = LinkState::Dropped;
                        self.signed_in = false;
                        continue;
                    }
                    // A special connected sentinel
                    if msg == "__CONNECTED__" {
                        self.state = LinkState::Connected;
                        continue;
                    }
                    // The relay's first peer_list on this socket: it accepted the sign-in.
                    if !self.signed_in && self.state == LinkState::Connected && is_peer_list(&msg) {
                        self.signed_in = true;
                        just_signed_in = true;
                    }
                    msgs.push(msg);
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    // Network thread gone entirely: dead either way.
                    self.state = LinkState::Dropped;
                    self.signed_in = false;
                    break;
                }
            }
        }
        // Signed in: what was sent while signing in goes now, in order, before anything the app
        // sends on reading this frame's messages (BUG-446).
        if just_signed_in && self.signed_in {
            self.flush_before_sign_in();
        }
        // Mail to myself that has waited long enough (BUG-259). Every live client is polled every
        // frame (the active one in frame_ws_poll.rs, parked ones in bg_connections.rs).
        self.release_due(std::time::Instant::now());
        // A sign-in puzzle's answer found since the last frame goes with its response.
        self.pump_puzzle();
        msgs
    }

    /// Send a signed sign-in response (`identify_response`), or, when `challenge` asks for the
    /// puzzle a busy server gives newcomers, solve it first on a thread of its own and send both
    /// once the answer is found (net/puzzle_solve.rs, docs/design/flood-defense.md).
    pub fn answer_challenge(&self, response: &str, challenge: &serde_json::Value) {
        // The sign-in itself goes past the wait for sign-in (`send_raw`).
        let Some(p) = crate::net::puzzle_solve::puzzle_of(challenge) else {
            self.send_raw(response);
            return;
        };
        let Ok(signed) = serde_json::from_str::<serde_json::Value>(response) else {
            self.send_raw(response);
            return;
        };
        if let Ok(mut job) = self.puzzle.lock() {
            *job = Some(crate::net::puzzle_solve::PuzzleJob::start(p, signed));
        }
    }

    /// The puzzle being solved now, as (how far, 0 to 1; about how many seconds in all), for the
    /// card that says so (gui/puzzle_card.rs).
    pub fn puzzle_working(&self) -> Option<(f32, f64)> {
        self.puzzle.lock().ok()?.as_ref().map(|j| (j.progress(), j.seconds))
    }

    /// Stop the puzzle and leave this server (the card's Cancel).
    pub fn cancel_puzzle(&mut self) {
        if let Ok(mut job) = self.puzzle.lock() {
            if let Some(j) = job.take() {
                j.cancel();
            }
        }
        self.disconnect();
    }

    fn pump_puzzle(&self) {
        let Ok(mut job) = self.puzzle.lock() else { return };
        let polled = match job.as_mut() {
            Some(j) => j.poll(),
            None => return,
        };
        match polled {
            crate::net::puzzle_solve::Polled::Working => {}
            crate::net::puzzle_solve::Polled::Ready(response) => {
                *job = None;
                drop(job);
                self.send_raw(&response);
            }
            crate::net::puzzle_solve::Polled::Stopped => *job = None,
        }
    }

    /// TRUE only after the socket really opened (the __CONNECTED__ sentinel).
    /// A fresh spawn returns false here: gate work that needs a live relay
    /// (history fetch, backoff reset) on this, never on "the client exists".
    pub fn is_connected(&self) -> bool {
        self.state == LinkState::Connected
    }

    /// TRUE only when the link failed or closed. The teardown path gates on
    /// THIS, not on !is_connected(), so a still-handshaking client is not
    /// ripped down before it ever had a chance to open.
    pub fn is_dropped(&self) -> bool {
        self.state == LinkState::Dropped
    }

    /// Disconnect from the server. Mail to myself still waiting goes first, while the socket is up.
    pub fn disconnect(&mut self) {
        self.hand_off_self_mail();
        self.sender = None;
        self.state = LinkState::Dropped;
    }

    /// The server URL this client is connected/connecting to.
    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    /// The user name used for identification.
    pub fn user_name(&self) -> &str {
        &self.user_name
    }
}

/// A client let go (the app closing, a server left, a reconnect replacing it): mail to myself still
/// waiting goes now if its socket is up, or waits for the next client of the same server and
/// identity (BUG-259). Only a crash loses it, and then only for my other devices.
impl Drop for WsClient {
    fn drop(&mut self) {
        self.hand_off_self_mail();
    }
}

/// Background thread: connect, identify, and run read/write pumps.
fn run_connection(
    url: String,
    name: String,
    pubkey: String,
    key_card_json: String,
    sign_up_again: bool,
    quiet: Quiet,
    rx_from_game: mpsc::Receiver<String>,
    tx_to_game: ToApp,
) {
    log::info!("WsClient: connecting to {}", url);
    humanity_core::debug::push_debug(format!("WS connecting to {}", url));

    let connect_result = tungstenite::connect(&url);
    let (mut socket, _response) = match connect_result {
        Ok(pair) => pair,
        Err(e) => {
            log::error!("WsClient: connection failed: {}", e);
            humanity_core::debug::push_debug(format!("WS connection FAILED: {}", e));
            let _ = tx_to_game.send("__DISCONNECTED__".to_string());
            return;
        }
    };

    log::info!("WsClient: connected to {}", url);
    humanity_core::debug::push_debug(format!("WS connected to {}", url));
    // Which TLS the connection agreed, in game.log (2026-12-06, docs/reference/cryptography.md, the
    // Transport row): `Some(X25519MLKEM768)` is the hybrid post-quantum key exchange, which both
    // project servers accept; `Some(X25519)` is a server without ML-KEM.
    if let tungstenite::stream::MaybeTlsStream::Rustls(s) = socket.get_ref() {
        log::info!(
            "WsClient: {:?}, key exchange {:?}",
            s.conn.protocol_version(),
            s.conn.negotiated_key_exchange_group().map(|g| g.name())
        );
    }
    let _ = tx_to_game.send("__CONNECTED__".to_string());

    // Send identify (matches the relay's RelayMessage::Identify).
    let identify_json = identify_frame(&pubkey, &name, &key_card_json, sign_up_again).to_string();
    humanity_core::debug::push_debug(format!("WS >>> {}", identify_json));
    if let Err(e) = socket.send(tungstenite::Message::Text(identify_json.into())) {
        log::error!("WsClient: failed to send identify: {}", e);
        humanity_core::debug::push_debug(format!("WS identify FAILED: {}", e));
        let _ = tx_to_game.send("__DISCONNECTED__".to_string());
        return;
    }

    // The server's settings are asked for once the identify handshake has completed
    // (gui/connections.rs `ask_server_settings_once`). Asking here, before the challenge was
    // answered, never worked: the relay drops everything but the identify until it binds.

    // Set the underlying TCP stream to non-blocking for the read/write loop
    set_nonblocking(&mut socket);

    // How long to wait for something to send when the server sent nothing (IDLE_FIRST to
    // IDLE_MOST), and a message that came while waiting, sent first on the next turn.
    let mut idle = IDLE_FIRST;
    let mut queued: Option<String> = None;
    // The keys this connection has brought: each comes whole once (humanity_protocol::keys_once).
    let mut keys = humanity_protocol::keys_once::Brought::default();
    // When something last went out and came in, and since when the server owes an answer.
    let (mut said, mut heard) = (std::time::Instant::now(), std::time::Instant::now());
    let mut asked: Option<std::time::Instant> = None;
    loop {
        // ── Send outbound messages ──
        loop {
            let next = match queued.take() {
                Some(msg) => Ok(msg),
                None => rx_from_game.try_recv(),
            };
            let msg = match next {
                Ok(msg) => msg,
                Err(mpsc::TryRecvError::Empty) => break,
                // The client was let go (Disconnect, a reconnect replacing it, the app closing, or
                // on a phone the window taking over the connection that ran with no window,
                // 2026-12-04, BUG-462): what it queued has gone out above (a channel gives every
                // queued message before it says Disconnected), so the socket closes now. Until
                // then it stayed open until the server next sent something, and the relay held
                // the old connection beside the new one.
                Err(mpsc::TryRecvError::Disconnected) => {
                    log::info!("WsClient: the client was let go; closing the connection to {url}");
                    let _ = socket.close(None);
                    let _ = socket.flush();
                    return;
                }
            };
            // Traffic: the server is likely to answer, so the next waits start short again.
            idle = IDLE_FIRST;
            said = std::time::Instant::now();
            match socket.send(tungstenite::Message::Text(msg.into())) {
                Ok(_) => {
                    // Flush to ensure TLS actually sends the data
                    match socket.flush() {
                        Ok(_) => {}
                        Err(tungstenite::Error::Io(ref e))
                            if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => {
                            log::warn!("WsClient: flush error: {}", e);
                            let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                            return;
                        }
                    }
                }
                Err(tungstenite::Error::Io(ref e))
                    if e.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    // Socket busy, try again next iteration
                    log::debug!("WsClient: send WouldBlock, will retry");
                }
                Err(e) => {
                    log::warn!("WsClient: send error: {}", e);
                    let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                    return;
                }
            }
        }

        // ── Is the server still there? ──
        if asked.is_none() && said.min(heard).elapsed() >= quiet.ask {
            // (A line that is down already says so at the read below.)
            let _ = socket.send(tungstenite::Message::Ping(Vec::new().into()));
            said = std::time::Instant::now();
            asked = Some(said);
        }

        // ── Receive inbound messages ──
        let came = socket.read();
        if came.is_ok() {
            heard = std::time::Instant::now();
            asked = None;
        }
        match came {
            Ok(tungstenite::Message::Text(text)) => {
                idle = IDLE_FIRST;
                let Some(text) = keys.whole(text.to_string()) else {
                    log::warn!("WsClient: a message that names somebody by a number this connection never brought; not read");
                    continue;
                };
                if tx_to_game.send(text).is_err() {
                    return; // game thread dropped the receiver
                }
            }
            Ok(tungstenite::Message::Binary(bytes)) => {
                idle = IDLE_FIRST;
                tx_to_game.send_bytes(&bytes);
            }
            Ok(tungstenite::Message::Close(_)) => {
                log::info!("WsClient: server closed connection");
                let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                return;
            }
            Ok(tungstenite::Message::Ping(data)) => {
                let _ = socket.send(tungstenite::Message::Pong(data));
            }
            Err(tungstenite::Error::Io(ref e))
                if e.kind() == std::io::ErrorKind::WouldBlock =>
            {
                // Nothing came, and it owes an answer for too long. (Only here, where all that did come is read: a computer that slept
                // finds the answer first.)
                if asked.is_some_and(|since| since.elapsed() >= quiet.answer) {
                    log::warn!("WsClient: {url} says nothing any more, asked {} s ago; the connection is gone", quiet.answer.as_secs());
                    let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                    return;
                }
                // Nothing from the server: wait for something to send, at most `idle`, which grows
                // while the link stays quiet. A message queued meanwhile ends the wait at once and
                // goes first on the next turn; the program letting the client go ends it too (the
                // send loop then closes the socket).
                match wait_for_send(&rx_from_game, idle) {
                    Waited::Send(msg) => queued = Some(msg),
                    Waited::Quiet => idle = longer_wait(idle),
                    Waited::LetGo => {}
                }
            }
            Err(tungstenite::Error::Protocol(
                tungstenite::error::ProtocolError::ResetWithoutClosingHandshake,
            )) => {
                log::warn!("WsClient: connection reset without close handshake");
                let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                return;
            }
            Err(e) => {
                log::warn!("WsClient: read error (type: {:?}): {}", std::mem::discriminant(&e), e);
                let _ = tx_to_game.send("__DISCONNECTED__".to_string());
                return;
            }
            _ => {}
        }
    }
}

/// The identify this client opens every connection with (matches the relay's
/// `RelayMessage::Identify`). Full-PQ: `public_key` IS the Dilithium3 hex; `key_card` is this
/// identity's key card (`key_card_json`, the JSON its own app signed, core/key_card.rs), which
/// the relay keeps and serves once the sign-in is proven; left out when empty or not JSON.
/// `sign_up_again` is present only when true: the person's Connect after an erase (BUG-135). With no
/// `name` none is offered, and the server signs the person in without one.
pub fn identify_frame(pubkey: &str, name: &str, key_card_json: &str, sign_up_again: bool) -> serde_json::Value {
    let mut identify = serde_json::json!({
        "type": "identify",
        "public_key": pubkey,
        "keys_once": true, // read with keys_once::Brought, below
    });
    if !name.is_empty() {
        identify["display_name"] = serde_json::json!(name);
    }
    if let Ok(card) = serde_json::from_str::<serde_json::Value>(key_card_json) {
        identify["key_card"] = card;
    }
    if sign_up_again {
        identify["sign_up_again"] = serde_json::json!(true);
    }
    identify
}

/// Set the underlying TCP stream to non-blocking mode.
fn set_nonblocking(
    socket: &mut tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>,
) {
    match socket.get_mut() {
        tungstenite::stream::MaybeTlsStream::Plain(s) => {
            let _ = s.set_nonblocking(true);
        }
        // Every platform's TLS is rustls on aws-lc-rs (2026-12-06, docs/reference/cryptography.md,
        // the Transport row; the desktop used the system's native-tls until then), whose stream
        // keeps the socket in its `sock` field. Without this arm the socket stays blocking and a
        // read waits on the next frame.
        tungstenite::stream::MaybeTlsStream::Rustls(tls_stream) => {
            let _ = tls_stream.sock.set_nonblocking(true);
        }
        other => {
            // Fallback: try to get the inner stream for any other TLS variant
            log::warn!("WsClient: unhandled TLS stream variant {:?}, non-blocking not set", std::mem::discriminant(other));
        }
    }
}

/// When the app asks whether the server is still there, and how long that may take.
#[derive(Clone, Copy)]
struct Quiet {
    ask: Duration,
    answer: Duration,
}

/// Sooner than the server asks (60 seconds), so that it hears from an app in use without asking, even down a line so slow that its question
/// waits behind everything else.
const QUIET: Quiet = Quiet { ask: Duration::from_secs(45), answer: Duration::from_secs(15) };

#[cfg(test)]
mod tests {
    use super::*;

    /// The regression that froze the app (2026-08-13): a fresh spawn used to
    /// report connected=true "optimistically", which reset the reconnect
    /// backoff every cycle AND green-lit a no-timeout history fetch on the
    /// render thread while the relay was dark. A listener that never accepts
    /// the WebSocket handshake holds the client in CONNECTING: it must be
    /// neither connected nor dropped.
    #[test]
    fn fresh_spawn_is_connecting_not_connected() {
        // Bind but never accept: TCP opens, the WS upgrade never answers.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let mut c = WsClient::connect(&format!("ws://127.0.0.1:{port}/ws"), "t", "00");
        // Give the network thread a moment to spin up and start the dial.
        std::thread::sleep(Duration::from_millis(200));
        c.poll_messages();
        assert!(
            !c.is_connected(),
            "a client whose handshake never completed must not claim Connected"
        );
        assert!(
            !c.is_dropped(),
            "still handshaking is not Dropped either; teardown would strand it"
        );
        drop(listener);
    }

    /// BUG-135: only the Connect pressed after an erase says `sign_up_again`; every other
    /// identify (every automatic reconnect included) leaves the field out, so the relay never
    /// signs an erased account up again by itself. The rest of the frame is unchanged.
    ///
    /// Seen red 2026-10-04 with the field written whatever its value: "assertion `left ==
    /// right` failed / left: Object {..., \"sign_up_again\": Bool(false), ...}".
    #[test]
    fn only_the_connect_after_an_erase_says_sign_up_again() {
        let plain = identify_frame("ab12", "Ada", "", false);
        assert_eq!(plain, serde_json::json!({ "type": "identify", "public_key": "ab12", "keys_once": true, "display_name": "Ada" }));
        let card = r#"{"v":1,"key":"ab12","kyber":"S3k=","at":5,"sig":"c2ln"}"#;
        let with_card = identify_frame("ab12", "Ada", card, false);
        assert_eq!(with_card["key_card"]["kyber"], "S3k=", "the key card rides the identify as JSON");
        assert!(with_card.get("sign_up_again").is_none(), "an ordinary identify carried sign_up_again: {:?}", with_card.get("sign_up_again"));
        let chosen = identify_frame("ab12", "Ada", card, true);
        assert_eq!(chosen["sign_up_again"], true, "the Connect after an erase did not say sign_up_again");
        assert_eq!(chosen["public_key"], "ab12");
    }

    fn on_wire(sent: &mpsc::Receiver<String>) -> Vec<String> {
        sent.try_iter().collect()
    }

    const PEER_LIST: &str = r#"{"type":"peer_list","peers":[]}"#;

    /// BUG-446: the relay drops every frame but the sign-in until it binds the socket, so a frame
    /// sent on an open socket before its first `peer_list` waits, and then goes in the order it was
    /// sent; the signed `identify_response` itself goes at once.
    ///
    /// Seen red 2026-12-01 before the gate: "a frame went before sign-in: [\"{\\\"type\\\":\\\"first\\\"}\",
    /// \"{\\\"type\\\":\\\"second\\\"}\", \"{\\\"type\\\":\\\"identify_response\\\",...}\"]".
    #[test]
    fn frames_wait_for_sign_in_and_then_go_in_order() {
        let (mut c, sent, inbound) = WsClient::recording_signing_in();
        c.send_now(r#"{"type":"first"}"#);
        c.send(r#"{"type":"second"}"#);
        let response = r#"{"type":"identify_response","sig_b64":"x"}"#;
        c.answer_challenge(response, &serde_json::json!({ "type": "identify_challenge", "nonce": "ab" }));
        let before = on_wire(&sent);
        assert_eq!(before, vec![response.to_string()], "a frame went before sign-in: {before:?}");
        // Something else the relay says first (a system line) is not a sign-in.
        inbound.send(r#"{"type":"system","message":"peer_list soon"}"#.to_string()).unwrap();
        c.poll_messages();
        assert!(on_wire(&sent).is_empty(), "a frame went before the first peer_list");
        inbound.send(PEER_LIST.to_string()).unwrap();
        let got = c.poll_messages();
        assert_eq!(got.len(), 1, "the peer_list still reaches the app");
        assert_eq!(on_wire(&sent), vec![r#"{"type":"first"}"#.to_string(), r#"{"type":"second"}"#.to_string()]);
        c.send_now(r#"{"type":"third"}"#);
        assert_eq!(on_wire(&sent), vec![r#"{"type":"third"}"#.to_string()], "a signed-in socket sends at once");
    }

    /// Past `BEFORE_SIGN_IN_MAX` the oldest waiting frame is the one dropped; the rest go in order.
    ///
    /// Seen red 2026-12-01 before the gate: every frame went at once ("left: 257, right: 0").
    #[test]
    fn past_the_bound_the_oldest_waiting_frame_is_dropped() {
        let (mut c, sent, inbound) = WsClient::recording_signing_in();
        for i in 0..=BEFORE_SIGN_IN_MAX {
            c.send_now(&format!(r#"{{"type":"n","i":{i}}}"#));
        }
        assert_eq!(on_wire(&sent).len(), 0);
        inbound.send(PEER_LIST.to_string()).unwrap();
        c.poll_messages();
        let after = on_wire(&sent);
        assert_eq!(after.len(), BEFORE_SIGN_IN_MAX);
        assert_eq!(after[0], r#"{"type":"n","i":1}"#, "the oldest frame is the one dropped");
        assert_eq!(after[BEFORE_SIGN_IN_MAX - 1], format!(r#"{{"type":"n","i":{BEFORE_SIGN_IN_MAX}}}"#));
    }

    /// BUG-446: my own copies (BUG-259) are not released before sign-in, where the relay would drop
    /// them; they go once the socket is signed in. And a client let go before sign-in leaves them for
    /// the next client of the server instead of sending them into the drop.
    ///
    /// Seen red 2026-12-01 before the gate: "my copy went before sign-in: [\"{\\\"type\\\":\\\"dm_put\\\",...}\"]".
    #[test]
    fn my_own_copies_wait_for_sign_in() {
        let me = "me_signin_key";
        let copy = format!(r#"{{"type":"dm_put","to":"{me}","blob":"x"}}"#);
        let later = std::time::Instant::now() + Duration::from_secs(600);

        let (mut c, sent, inbound) = WsClient::recording_signing_in();
        c.me = me.to_string();
        c.holds_self_mail = true;
        c.send(&copy);
        c.release_due_at(later);
        let before = on_wire(&sent);
        assert!(before.is_empty(), "my copy went before sign-in: {before:?}");
        inbound.send(PEER_LIST.to_string()).unwrap();
        c.poll_messages();
        c.release_due_at(later);
        assert_eq!(on_wire(&sent), vec![copy.clone()], "my copy goes once signed in");

        let url = "wss://signin-handoff.invalid/ws";
        let (mut d, sent_d, _inbound_d) = WsClient::recording_signing_in();
        d.me = me.to_string();
        d.holds_self_mail = true;
        d.server_url = url.to_string();
        d.send(&copy);
        drop(d);
        assert!(on_wire(&sent_d).is_empty(), "a client let go before sign-in sent my copy into the drop");
        let left = crate::net::self_mail::take_left(url, me);
        assert_eq!(left.len(), 1, "the copy waits for the next client of this server");
    }

    /// A dead port must resolve to DROPPED (never Connected): connection
    /// refused is instant, so this also proves failures produce the sentinel
    /// the teardown path now gates on.
    #[test]
    fn refused_connect_becomes_dropped_never_connected() {
        // Grab a free port, then close the listener so the port is dead.
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            l.local_addr().unwrap().port()
        };
        let mut c = WsClient::connect(&format!("ws://127.0.0.1:{port}/ws"), "t", "00");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            c.poll_messages();
            assert!(!c.is_connected(), "refused connect must never read Connected");
            if c.is_dropped() {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "refused connect did not resolve to Dropped within 5s"
            );
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// A QUIET LINK NEVER HOLDS A SEND (base service piece 1d, 2026-12-15): the network thread's pause
    /// between reads of a socket that had nothing is a wait on its outgoing queue, so a message queued
    /// ends it at once, however long the pause has grown; with nothing queued it lasts its length, and
    /// grows by doubling to IDLE_MOST; the program letting the client go ends it too.
    ///
    /// Seen red 2026-12-15 with the pause a plain sleep of `idle` before reading the queue: "a queued
    /// message waited out the pause".
    #[test]
    fn a_quiet_link_never_holds_a_send() {
        let (tx, rx) = mpsc::channel::<String>();
        tx.send("hello".into()).unwrap();
        let t = std::time::Instant::now();
        assert_eq!(super::wait_for_send(&rx, Duration::from_secs(10)), super::Waited::Send("hello".into()));
        assert!(t.elapsed() < Duration::from_secs(1), "a queued message waited out the pause: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        assert_eq!(super::wait_for_send(&rx, Duration::from_millis(30)), super::Waited::Quiet);
        assert!(t.elapsed() >= Duration::from_millis(30), "the pause ended early");
        assert_eq!(super::longer_wait(super::IDLE_FIRST), super::IDLE_FIRST * 2);
        assert_eq!(super::longer_wait(Duration::from_millis(80)), super::IDLE_MOST, "doubled, at most IDLE_MOST");
        assert_eq!(super::longer_wait(super::IDLE_MOST), super::IDLE_MOST);
        drop(tx);
        assert_eq!(super::wait_for_send(&rx, Duration::from_secs(10)), super::Waited::LetGo);
    }

    /// WHATEVER A CONNECTION HANDS OVER WAKES THE PROGRAM (base service piece 1d): a frame, and the
    /// opening and dropping sentinels, all go through `ToApp`, which calls the waker the process set,
    /// so a program that sleeps between events (the base service) reads them at once.
    ///
    /// Seen red 2026-12-15 with `ToApp::send` not calling `wake`: "a frame did not wake the program".
    #[test]
    fn whatever_a_connection_hands_over_wakes_the_program() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static WOKEN: AtomicUsize = AtomicUsize::new(0);
        super::set_waker(Box::new(|| {
            WOKEN.fetch_add(1, Ordering::SeqCst);
        }));
        let (tx, rx) = mpsc::channel::<String>();
        let (tx_bytes, rx_bytes) = mpsc::sync_channel(1);
        let to_app = super::ToApp(tx, tx_bytes);
        let before = WOKEN.load(Ordering::SeqCst);
        to_app.send("{\"type\":\"chat\"}".into()).unwrap();
        to_app.send("__DISCONNECTED__".into()).unwrap();
        assert!(WOKEN.load(Ordering::SeqCst) >= before + 2, "a frame did not wake the program");
        // In bytes: with nobody taking them, only as many as there is room for, and none that is too long.
        to_app.send_bytes(&vec![1; super::BYTES_MOST + 1]);
        to_app.send_bytes(&[1, 2]);
        to_app.send_bytes(&[3]);
        assert_eq!(rx_bytes.try_iter().collect::<Vec<_>>(), [vec![1, 2]]);
        assert_eq!(rx.try_iter().count(), 2, "both reached the program");
    }

    /// A client let go closes its socket at once, without waiting for the server to say anything
    /// (2026-12-04, BUG-462: on a phone the window takes over the connection that ran with no
    /// window, and the relay must be left with one connection, not two). A loopback server that
    /// reads the identify and then sends nothing must see the socket close soon after Disconnect.
    ///
    /// Seen red 2026-12-04 against the loop that ignored a channel whose client was gone: "the
    /// socket stayed open after Disconnect".
    #[test]
    fn a_client_let_go_closes_its_socket_without_waiting_for_the_server() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let (seen, closed) = mpsc::channel();
        std::thread::spawn(move || {
            let Ok((stream, _)) = listener.accept() else { return };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
            let Ok(mut ws) = tungstenite::accept(stream) else { return };
            let _identify = ws.read();
            // Nothing is sent: whatever comes next is the client's close or the stream's end.
            let next = ws.read();
            let _ = seen.send(format!("{next:?}"));
        });
        let mut c = WsClient::connect(&format!("ws://127.0.0.1:{port}/ws"), "t", "00");
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !c.is_connected() {
            c.poll_messages();
            assert!(std::time::Instant::now() < deadline, "the loopback connection did not open");
            std::thread::sleep(Duration::from_millis(10));
        }
        c.disconnect();
        let next = closed.recv_timeout(Duration::from_secs(5)).expect("the socket stayed open after Disconnect");
        assert!(!next.contains("Text"), "after Disconnect the client sent more: {next}");
    }

    /// A SERVER THAT IS NO LONGER THERE IS A DROPPED CONNECTION, though the line never said so: it is open, and nothing answers, as after the
    /// computer slept. One that only has nothing to say answers the ping and stays.
    ///
    /// Seen red 2026-12-31 without the asking: "the app still says it is connected".
    #[test]
    fn a_server_that_is_gone_is_noticed_and_a_quiet_one_is_kept() {
        let quiet = Quiet { ask: Duration::from_millis(200), answer: Duration::from_millis(800) };
        let connect = |answers: bool| {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            let port = listener.local_addr().unwrap().port();
            std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                let mut ws = tungstenite::accept(stream).unwrap();
                let _identify = ws.read();
                while answers && ws.read().is_ok() {} // (reading on answers every ping)
                std::thread::sleep(Duration::from_secs(20));
            });
            WsClient::connect_identifying(&format!("ws://127.0.0.1:{port}/ws"), "t", "00", "", false, quiet)
        };
        let (mut gone, mut kept) = (connect(false), connect(true));
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while !gone.is_dropped() {
            assert!(std::time::Instant::now() < until, "the app still says it is connected");
            gone.poll_messages();
            kept.poll_messages();
            std::thread::sleep(Duration::from_millis(10));
        }
        let until = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < until {
            kept.poll_messages();
            assert!(kept.is_connected(), "a server that answered was given up");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The chat socket offers the hybrid post-quantum key exchange (2026-12-06,
    /// docs/reference/research/2026-12-06-pq-tls/). `tungstenite::connect`, the call
    /// `run_connection` makes, builds its own rustls set-up with `ClientConfig::builder()`, which
    /// takes the one provider compiled in. A loopback server that accepts ONLY X25519MLKEM768 agrees
    /// that group. The connection then fails, as it must, on the server's self-signed certificate,
    /// which the Mozilla roots do not hold: the group is chosen from the client's first message,
    /// before the certificate is checked. This fails on the system's TLS (native-tls: Windows 10's
    /// SChannel has no TLS 1.3), on ring, and with two rustls providers compiled in (`builder()`
    /// panics).
    #[test]
    fn the_chat_socket_offers_the_hybrid_post_quantum_key_exchange() {
        use humanity_protocol::http_client::test_server::{NamedGroup, OneGroupServer};
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).expect("a test certificate");
        let server = OneGroupServer::hybrid_only(cert.cert.der().to_vec(), cert.signing_key.serialize_der());
        let result = tungstenite::connect(format!("wss://127.0.0.1:{}/ws", server.addr.port()));
        assert!(result.is_err(), "the test server's self-signed certificate must be refused");
        assert_eq!(server.agreed(), Some(NamedGroup::X25519MLKEM768), "the group the server agreed with the chat socket");
    }
}
