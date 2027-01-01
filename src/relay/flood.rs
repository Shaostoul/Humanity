//! Flood defense (2026-11-27, revised after the reviews of 2026-11-28; docs/design/flood-defense.md):
//! doors by role, room kept for known members, and a puzzle for newcomers under attack. The design
//! is the whole plan; this file is its relay half, and every number below is a default an admin
//! changes in Server Settings (the registry actions `flood.*`, admin/flood.rs).
//!
//! SHARED ADDRESSES (the third review, 2026-11-28). Many people can share one address: every
//! visitor to the server's own onion service, a Tor exit, a carrier's NAT, a school. So no limit
//! here that counts by address ever REFUSES a socket: an address at its limit of sockets opening
//! closes its own oldest one instead, a mark on an address only adds a puzzle, and a puzzle is the
//! way past a spent allowance. What a busy shared address costs its people is time, never a lockout.
//!
//! THE FOUR LAYERS, and where each lives here:
//! 1. Before sign-in, per address: sockets opening at once (past the limit the address's oldest
//!    socket still signing in is closed to make room, and the new one has [`BUSY_WINDOW`]), and the
//!    sign-in bucket (`addr_sign_ins`, the 30 a minute `RelayState::identify_rate` used to hold).
//!    EVERY claim is charged to it, the claim of a known member's key included: a claim proves
//!    nothing, and member keys are public.
//! 2. After the proof, per key by tier: `key_sign_ins` and `key_messages`. A known member's verified
//!    sign-in gives its address's token back, so it never spends its neighbours' allowance; a failed
//!    proof never touches the key's own allowance.
//! 3. Room for known members: `Slots`. Signed-in sockets (newcomers and known members) and sockets
//!    still signing in in the open share hold at most the server's places ([`Flood::most`]:
//!    what it found room for, or the owner's own number); newcomers and sockets signing in hold at
//!    most the open share. Past the open share, a socket may still open into a small PROVING pool
//!    (an overdraft beyond them) and has 10 seconds to prove a known key (a puzzle's 60 once one is asked); and a known member's verified sign-in at capacity
//!    CLOSES the oldest socket that has not signed in rather than ever being refused for one. An
//!    unsigned socket can therefore never take a known member's place. A socket closed to make room
//!    is closed without a word, and can no longer sign in even if its proof was already on its way.
//!    The relay's sockets in all: at most the places + the pool + [`DOOR_MAX`] + peer relays.
//! 4. The attack state and the puzzle: every sign-in claim a minute (`attempts`) and the open
//!    share's fill turn it on; then a newcomer's challenge carries a puzzle (humanity_protocol::
//!    puzzle), checked before the Dilithium3 signature.
//!
//! LOCKS. One std Mutex over the live tables, never held across an await (the socket loop drops
//! it before every send), and an RwLock over the settings. Both are taken through helpers that
//! recover a poisoned lock ([`Flood::live`]): the tables are counters, still sound after a panic
//! elsewhere, and refusing every socket then would shut out the owner's own door too.
//!
//! BOUNDED MEMORY. A claimed key's shape and length are checked before anything is kept for it
//! ([`key_shape_ok`]), and tables keyed by a key use a 16-byte BLAKE3 digest of it, never the
//! claimed text. Each table holds at most [`CAP`] entries and sweeps its own quiet entries (at most
//! once a second); an address that still does not fit shares one OVERFLOW entry with every other
//! that did not (stricter, never unlimited), as ip_limit.rs. Failures are recorded only for keys
//! that are known members here, so that table is bounded by the membership too.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use crate::relay::connections::Found;
use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

/// Where the settings live in the database (`server_state`).
pub const SETTINGS_KEY: &str = "flood_defense";

/// Parts in every puzzle (puzzle.rs WHY PARTS): the shared cap, not a setting.
pub const PARTS: u8 = humanity_protocol::puzzle::CAP_PARTS;

/// The largest puzzle part the relay ever asks for, whatever the settings say: the one cap the apps
/// read too (humanity_protocol::puzzle::CAP_BITS). Admins may lower it, not raise it.
pub const MAX_BITS_CAP: u8 = humanity_protocol::puzzle::CAP_BITS;

/// How long an answer may take after its challenge.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(60);

/// How long a send or a close may take on a socket that has not signed in (the final look of
/// 2026-11-28). A socket closed to make room leaves every count at once (`Slots::forget`), so its
/// task must really end: one stuck sending to a reader that never reads kept its socket, its
/// buffers and its file handle for ever, uncounted. A person's app reads what it is sent, so a
/// small frame never waits this long for one.
pub const SEND_WITHIN: Duration = Duration::from_secs(3);

/// The longest a socket may take to sign in, puzzles included, from its opening: a fresh puzzle
/// asked just before each deadline once kept a socket some 300 seconds. A first puzzle asked within
/// the usual 30 seconds always gets its whole [`ANSWER_WITHIN`].
pub const SIGN_IN_AT_MOST: Duration = Duration::from_secs(90);

/// Send `msg` on a socket that has not signed in, within [`SEND_WITHIN`]. False when it failed
/// or did not finish in time: the caller then lets the socket go without closing it politely (a
/// close would wait on the same full buffer).
pub async fn send_within<S: futures::Sink<M> + Unpin, M>(sink: &mut S, msg: M) -> bool {
    use futures::SinkExt;
    matches!(tokio::time::timeout(SEND_WITHIN, sink.send(msg)).await, Ok(Ok(())))
}

/// Close a socket that has not signed in, within [`SEND_WITHIN`] (dropping it afterwards ends the
/// connection whether or not the close got out).
pub async fn close_within<S: futures::Sink<M> + Unpin, M>(sink: &mut S) {
    use futures::SinkExt;
    let _ = tokio::time::timeout(SEND_WITHIN, sink.close()).await;
}

/// A socket's sign-in deadline once a challenge carrying a puzzle is sent at `now`: at least the
/// puzzle's [`ANSWER_WITHIN`] from then (a slow phone's solve outlasted the proving pool's 10
/// seconds), never past [`SIGN_IN_AT_MOST`] from `opened`. Generic so relay.rs can pass tokio's
/// instants and the tests std's.
pub fn deadline_with_puzzle<T: Copy + Ord + std::ops::Add<Duration, Output = T>>(opened: T, deadline: T, now: T) -> T {
    deadline.max(now + ANSWER_WITHIN).min(opened + SIGN_IN_AT_MOST)
}

/// How long a socket in the proving pool has to prove it is a known member (until a puzzle is
/// asked: then the puzzle's [`ANSWER_WITHIN`], relay.rs).
pub const PROVE_WINDOW: Duration = Duration::from_secs(10);

/// How long a socket opened while its address already had `opening_per_address` sockets opening
/// has to sign in (until a puzzle is asked: then [`ANSWER_WITHIN`]). Short, because each such
/// socket closed its address's oldest; long enough for a member's one round trip.
pub const BUSY_WINDOW: Duration = Duration::from_secs(5);

/// Sockets one address may hold in the proving pool at once: past it, the address's own oldest
/// there is closed to make room (never a refusal, never another address's place).
pub const PROVING_PER_ADDRESS: u32 = 2;

/// Sockets the owner's door may hold at once (its own loopback listener; never evicted, never
/// counted in the shares).
pub const DOOR_MAX: usize = 32;

/// Sign-in attempts on one socket before it is closed.
pub const TRIES_PER_SOCKET: u32 = 5;

/// How long a failed signature for a known key marks its address, and the window a key's failures
/// are counted in.
pub const MARK_FOR: Duration = Duration::from_secs(600);

/// Failed signatures for one key, in [`MARK_FOR`], that mark the key.
pub const KEY_MARK_AFTER: u32 = 3;

/// The attack state stays on this long after the last moment it was earned.
pub const ATTACK_COOLDOWN: Duration = Duration::from_secs(300);

/// The open share counts as nearly full at this fraction (the attack signal, and a puzzle level).
pub const NEARLY_FULL: f64 = 0.9;

/// The most entries any table holds.
pub const CAP: usize = 50_000;

/// The entry every address that did not fit a full table shares.
pub const OVERFLOW: &str = "overflow";

/// The digest every key that did not fit a full table shares.
const OVERFLOW_KEY: KeyId = [0xff; 16];

/// Somebody past their message allowance is read more slowly, each message when its turn comes, so that a burst (an app that catches up
/// as it signs in) loses nothing. Only a message whose turn is farther off than this is dropped.
const TURN_AT_MOST: Duration = Duration::from_secs(1);
/// And whoever has sent too fast for this long without a break has the rest dropped, which the sender is told: read slowly for ever,
/// what they send would be read later and later.
const SLOWED_AT_MOST: Duration = Duration::from_secs(10);

/// A bucket untouched this long is full again (every bucket here refills within a minute).
const BUCKET_QUIET: Duration = Duration::from_secs(120);

/// The longest a bot's name may be (`bot_` and letters, digits, `_` or `-`).
pub const BOT_KEY_MAX: usize = 64;

/// The tier a bot signs in as once its secret checks out (never before: a claimed prefix proves
/// nothing).
pub const BOT_TIER: Tier = Tier::Admin;

// ── Words the relay sends (the apps show them as they come, like every relay notice). ──

/// The open share is full and a NEWCOMER claimed a key (or signed in) in the proving pool. Only a
/// newcomer ever hears it, so its second sentence is true: a known member there signs in.
pub const NO_ROOM: &str = "This server has no room for newcomers right now. Known members can still sign in. Try again in a few minutes.";
/// Nobody can be let in: every place is a signed-in person's (a known member's sign-in found no
/// socket still signing in to close), or the server keeps no room for members and the open share
/// is full (no proving pool to open into).
pub const FULL: &str = "This server is full right now. Try again in a few minutes.";
/// The owner's door already has [`DOOR_MAX`] sockets open (the only socket refused for its count).
pub const TOO_MANY_OPENING: &str = "Too many connections are opening from your address. Try again in a moment.";
/// Too many sign-in attempts on one socket.
pub const TOO_MANY_TRIES: &str = "Too many sign-in attempts on one connection. Connect again to try once more.";
/// A claimed key that is neither a full key nor a bot's name: nothing is kept for it.
pub const NOT_A_KEY: &str = "Your key must be a full key written in lowercase hex. Update your app and connect again.";
/// A bot past its address's sign-in allowance (a bot answers no puzzle).
pub const BOT_TOO_MANY: &str = "Too many sign-in attempts from this address. Try again in a minute.";
/// The puzzle's answer was wrong.
pub const WRONG_ANSWER: &str = "The answer to the server's puzzle was not right. Sign in again to get a new one.";
/// The puzzle's answer came too late.
pub const LATE_ANSWER: &str = "The answer to the server's puzzle came too late. Sign in again to get a new one.";
/// The puzzle was asked for and no answer came with the sign-in.
pub const NO_ANSWER: &str = "This server asked for a short calculation before signing in, and none came. Update the app, or sign in again.";

/// A key as the tables keep it: 16 bytes of its BLAKE3, a fixed size whatever was sent.
pub type KeyId = humanity_protocol::did::Fingerprint;

/// The digest a table keeps for `key`: the fingerprint in the person's DID.
pub fn key_id(key: &str) -> KeyId {
    humanity_protocol::did::fingerprint_of_text(key)
}

/// Whether `key` has a shape this relay keeps anything for: a full Dilithium3 key in lowercase hex,
/// or a bot's name (`bot_` then letters, digits, `_` or `-`, at most [`BOT_KEY_MAX`] in all).
/// Checked before ANY state is touched (review of 2026-11-28, finding 2).
pub fn key_shape_ok(key: &str) -> bool {
    if humanity_protocol::signed_request::is_canonical_key(key) {
        return true;
    }
    key.len() <= BOT_KEY_MAX
        && key
            .strip_prefix("bot_")
            .is_some_and(|name| !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'))
}

/// A person's tier: their role here, and for people with no role the age of their account here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    New,
    Member,
    Verified,
    Mod,
    Admin,
    Owner,
}

impl Tier {
    pub const ALL: [Tier; 6] = [Tier::New, Tier::Member, Tier::Verified, Tier::Mod, Tier::Admin, Tier::Owner];

    /// The tiers whose allowance an admin sets: the owner's is no limit, always (review of
    /// 2026-11-28: an admin could otherwise throttle the owner).
    pub const SETTABLE: [Tier; 5] = [Tier::New, Tier::Member, Tier::Verified, Tier::Mod, Tier::Admin];

    /// Its name in the settings, the registry and the status.
    pub fn key(self) -> &'static str {
        match self {
            Tier::New => "new",
            Tier::Member => "member",
            Tier::Verified => "verified",
            Tier::Mod => "mod",
            Tier::Admin => "admin",
            Tier::Owner => "owner",
        }
    }

    pub fn from_key(key: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Whether a person of this tier is a known member (after their proof: room kept for them, no
    /// puzzle under attack while their address is in good standing).
    pub fn known(self) -> bool {
        self != Tier::New
    }

    /// The tier of someone whose role is `role`, whose account here is `age_secs()` seconds old.
    /// `trust`: a custom role's trust level (roles.rs). Each is read only when the role leaves the
    /// answer to it; a custom role never counts above a moderator (admin powers come from the admin
    /// role alone).
    pub fn of(role: &str, trust: impl FnOnce() -> i64, age_secs: impl FnOnce() -> u64, known_after_days: u32) -> Tier {
        let by_age = move || {
            if known_after_days > 0 && age_secs() >= u64::from(known_after_days) * 86_400 {
                Tier::Member
            } else {
                Tier::New
            }
        };
        match role {
            crate::relay::storage::owner::OWNER_ROLE => Tier::Owner,
            "admin" => Tier::Admin,
            "mod" | "moderator" => Tier::Mod,
            "verified" | "donor" => Tier::Verified,
            "" | "unverified" | "member" => by_age(),
            _ => match trust() {
                t if t >= 3 => Tier::Mod,
                t if t >= 1 => Tier::Verified,
                _ => by_age(),
            },
        }
    }

    /// The tier `key` would have on this server once proven (at most two indexed reads: the role,
    /// then, only when the role leaves it to the account's age, the first registration). A bot's
    /// name is New here: a bot becomes [`BOT_TIER`] only once its secret checks out.
    pub fn of_key(db: &Storage, key: &str, known_after_days: u32) -> Tier {
        if key.starts_with("bot_") {
            return Tier::New;
        }
        let role = db.get_role(key).unwrap_or_default();
        let age = || {
            let now_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
            match db.first_registered_at_for_key(key) {
                Ok(Some(at)) => (now_ms.saturating_sub(at).max(0) / 1000) as u64,
                _ => 0,
            }
        };
        Tier::of(&role, || db.role_def(&role).trust_level, age, known_after_days)
    }
}

/// One tier's allowance after sign-in. 0 means no limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allowance {
    pub sign_ins_per_minute: u32,
    pub messages_per_minute: u32,
}

/// No limit: the owner's allowance, always.
pub const NO_LIMIT: Allowance = Allowance { sign_ins_per_minute: 0, messages_per_minute: 0 };

/// Every settable tier's allowance (the owner's is [`NO_LIMIT`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Allowances {
    pub new: Allowance,
    pub member: Allowance,
    pub verified: Allowance,
    #[serde(rename = "mod")]
    pub moderator: Allowance,
    pub admin: Allowance,
}

impl Default for Allowances {
    fn default() -> Self {
        let a = |s, m| Allowance { sign_ins_per_minute: s, messages_per_minute: m };
        Allowances { new: a(10, 1_800), member: a(20, 3_600), verified: a(20, 3_600), moderator: a(30, 6_000), admin: a(60, 12_000) }
    }
}

impl Allowances {
    pub fn of(&self, tier: Tier) -> Allowance {
        match tier {
            Tier::New => self.new,
            Tier::Member => self.member,
            Tier::Verified => self.verified,
            Tier::Mod => self.moderator,
            Tier::Admin => self.admin,
            Tier::Owner => NO_LIMIT,
        }
    }

    /// Set a tier's allowance. False for the owner's, which is not settable.
    pub fn set(&mut self, tier: Tier, a: Allowance) -> bool {
        let slot = match tier {
            Tier::New => &mut self.new,
            Tier::Member => &mut self.member,
            Tier::Verified => &mut self.verified,
            Tier::Mod => &mut self.moderator,
            Tier::Admin => &mut self.admin,
            Tier::Owner => return false,
        };
        *slot = a;
        true
    }
}

/// The attack switch: on and off by themselves (Auto), or held on or off by an admin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackSwitch {
    Auto,
    On,
    Off,
}

impl AttackSwitch {
    pub fn key(self) -> &'static str {
        match self {
            AttackSwitch::Auto => "auto",
            AttackSwitch::On => "on",
            AttackSwitch::Off => "off",
        }
    }

    pub fn from_key(key: &str) -> Option<AttackSwitch> {
        [AttackSwitch::Auto, AttackSwitch::On, AttackSwitch::Off].into_iter().find(|s| s.key() == key)
    }
}

/// Everything an admin sets (docs/design/flood-defense.md, section 3, has the defaults' reasons).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FloodSettings {
    /// The most connections, fixed by the owner: exactly that many, more than the server found room for if they say so.
    /// 0: it goes by what it finds (connections.rs).
    pub connections: u32,
    /// The share of the places kept for known members, in percent (0 to 90).
    pub reserved_percent: u32,
    /// Sockets one address may have opening (not signed in yet) at once. Past it nothing is
    /// refused: the address's own oldest is closed to make room (a shared address is many people).
    pub opening_per_address: u32,
    /// Room for many people behind one address, a school or a phone company (2027-01-01): its sockets go by `ip_limit::CROWD_SOCKETS`, and
    /// [`CROWD_OPENING`] of them may be opening at once. Off: an attacker then needs fewer addresses to fill the newcomers' places.
    pub crowd_at_one_address: bool,
    /// Sign-in attempts a minute one address shares before each further one needs the puzzle.
    pub sign_ins_per_minute_per_address: u32,
    /// An account with no role counts as known once it is this many days old here; 0 turns it off.
    pub known_after_days: u32,
    pub attack: AttackSwitch,
    /// Sign-in attempts in the last minute that turn the attack state on (Auto).
    pub attack_sign_ins_per_minute: u32,
    /// Leading zero bits each puzzle part needs at the first level.
    pub puzzle_bits: u8,
    /// The most it ever needs (at most [`MAX_BITS_CAP`]).
    pub puzzle_max_bits: u8,
    /// New accounts an hour one address makes before each further one needs the puzzle (handlers/sign_ups.rs,
    /// 2026-12-24): a household or a small room. A school, or a phone company, has hundreds of people behind one address.
    pub new_accounts_per_hour: u32,
    /// The most new accounts one address makes in an hour, puzzle or not.
    pub new_accounts_most_per_hour: u32,
    pub allowances: Allowances,
}

impl Default for FloodSettings {
    fn default() -> Self {
        FloodSettings {
            connections: 0,
            reserved_percent: 20,
            opening_per_address: 8,
            crowd_at_one_address: false,
            sign_ins_per_minute_per_address: 30,
            known_after_days: 30,
            attack: AttackSwitch::Auto,
            attack_sign_ins_per_minute: 300,
            puzzle_bits: 12,
            puzzle_max_bits: MAX_BITS_CAP,
            new_accounts_per_hour: 5,
            new_accounts_most_per_hour: 100,
            allowances: Allowances::default(),
        }
    }
}

/// The sockets that may be opening at once from an address that may hold a crowd. At five new ones a second a member there has the same four
/// seconds to sign in that eight leave them at two a second.
pub const CROWD_OPENING: u32 = 20;

/// The fewest connections an owner may fix: with one or two they could not get in to change it back.
pub const FEWEST: u32 = 10;

/// The highest number an allowance or a threshold may be set to.
pub const LIMIT_MAX: u32 = 1_000_000;

impl FloodSettings {
    /// The same settings with every number in its range (what a save goes through, so neither app
    /// can store a number the relay would not use).
    pub fn in_range(&self) -> FloodSettings {
        let mut s = self.clone();
        if s.connections > 0 {
            s.connections = s.connections.clamp(FEWEST, LIMIT_MAX);
        }
        s.reserved_percent = s.reserved_percent.min(90);
        s.opening_per_address = s.opening_per_address.clamp(1, 1_000);
        s.sign_ins_per_minute_per_address = s.sign_ins_per_minute_per_address.clamp(1, LIMIT_MAX);
        s.known_after_days = s.known_after_days.min(3_650);
        s.attack_sign_ins_per_minute = s.attack_sign_ins_per_minute.clamp(1, LIMIT_MAX);
        s.puzzle_max_bits = s.puzzle_max_bits.clamp(1, MAX_BITS_CAP);
        s.puzzle_bits = s.puzzle_bits.clamp(1, s.puzzle_max_bits);
        // At most 1,000: what an address made in the hour is kept one by one.
        s.new_accounts_most_per_hour = s.new_accounts_most_per_hour.clamp(1, 1_000);
        s.new_accounts_per_hour = s.new_accounts_per_hour.min(s.new_accounts_most_per_hour);
        for t in Tier::SETTABLE {
            let a = s.allowances.of(t);
            s.allowances.set(t, Allowance { sign_ins_per_minute: a.sign_ins_per_minute.min(LIMIT_MAX), messages_per_minute: a.messages_per_minute.min(LIMIT_MAX) });
        }
        s
    }

    /// How many sockets one address may have opening at once.
    pub fn opening_at_most(&self) -> u32 {
        if self.crowd_at_one_address { self.opening_per_address.max(CROWD_OPENING) } else { self.opening_per_address }
    }

    /// The stored settings, or the defaults (nothing stored, or unreadable).
    pub fn load(db: &Storage) -> FloodSettings {
        db.get_state(SETTINGS_KEY)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str::<FloodSettings>(&text).ok())
            .map(|s| s.in_range())
            .unwrap_or_default()
    }
}

/// A refilling allowance. `tokens` may go below zero for an address's sign-ins: how far below says
/// how far past its allowance the address is, which sizes its puzzle.
#[derive(Debug, Clone)]
struct Bucket {
    tokens: f64,
    at: Instant,
    /// The person was told of a wait until then (messages: told once per wait).
    told_until: Option<Instant>,
    /// Messages: since when they have been too fast, until a second's worth is there again.
    slowed_since: Option<Instant>,
}

impl Bucket {
    fn full(burst: f64, now: Instant) -> Bucket {
        Bucket { tokens: burst, at: now, told_until: None, slowed_since: None }
    }

    fn refill(&mut self, now: Instant, burst: f64, per_sec: f64) {
        let elapsed = now.saturating_duration_since(self.at).as_secs_f64();
        self.tokens = (self.tokens + elapsed * per_sec).min(burst);
        self.at = now;
    }

    /// Whole seconds until one token is there (0 when it is).
    fn wait(&self, per_sec: f64) -> u64 {
        if self.tokens >= 1.0 || per_sec <= 0.0 {
            0
        } else {
            ((1.0 - self.tokens) / per_sec).ceil().max(1.0) as u64
        }
    }

    fn quiet(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.at) >= BUCKET_QUIET
    }
}

/// One table with its own size limit and its own sweep (review of 2026-11-28: one sweep clock
/// shared by every table let one table's sweep hold the others back).
#[derive(Debug)]
struct Table<K, V> {
    map: HashMap<K, V>,
    last_sweep: Option<Instant>,
}

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Table { map: HashMap::new(), last_sweep: None }
    }
}

impl<K: Hash + Eq + Clone, V> Table<K, V> {
    /// The key an entry for `key` may live under: `key` itself while it has an entry or there is
    /// room, after sweeping quiet entries at most once a second when full; `overflow` otherwise.
    fn place(&mut self, key: &K, overflow: &K, now: Instant, quiet: impl Fn(&V) -> bool) -> K {
        if self.map.contains_key(key) || self.map.len() < CAP {
            return key.clone();
        }
        if self.last_sweep.map_or(true, |at| now.saturating_duration_since(at) >= Duration::from_secs(1)) {
            self.last_sweep = Some(now);
            self.map.retain(|_, v| !quiet(v));
        }
        if self.map.len() < CAP { key.clone() } else { overflow.clone() }
    }
}

/// Where a socket stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    /// Not signed in yet, in the open share.
    Open,
    /// Not signed in yet, opened past the open share: proves a known key within [`PROVE_WINDOW`].
    Proving,
    /// The owner's door (its own listener): never evicted, never counted in the shares.
    Door,
    /// Signed in as a newcomer (in the open share).
    Newcomer,
    /// Signed in as a known member (or a peer relay).
    Known,
}

/// A socket that has not signed in: what eviction chooses from.
#[derive(Debug)]
struct Unsigned {
    address: String,
    lane: Lane,
    opened: Instant,
    kick: Arc<Notify>,
}

/// The connections the shared world needs (2026-12-23, world_line.rs `WorldLine::connections`, every second). When
/// people wait in line, everybody's app sits in the chat meanwhile, so the chat fills first; without this, whoever's
/// turn it is could not get a connection to go in with.
#[derive(Debug, Default)]
struct ForWorld {
    /// Places in the open share kept for whoever is next.
    kept: usize,
    /// Whoever holds a place in the world, by the digest of their key.
    holders: HashSet<KeyId>,
}

#[derive(Debug, Default)]
struct Slots {
    next_id: u64,
    unsigned: HashMap<u64, Unsigned>,
    open_unsigned: usize,
    proving: usize,
    newcomers: usize,
    known: usize,
    doors: usize,
    /// Per address: sockets opening, and of them in the proving pool.
    by_address: HashMap<String, (u32, u32)>,
}

impl Slots {
    fn forget(&mut self, id: u64) -> Option<Unsigned> {
        let u = self.unsigned.remove(&id)?;
        match u.lane {
            Lane::Proving => self.proving = self.proving.saturating_sub(1),
            _ => self.open_unsigned = self.open_unsigned.saturating_sub(1),
        }
        if let Some(e) = self.by_address.get_mut(&u.address) {
            e.0 = e.0.saturating_sub(1);
            if u.lane == Lane::Proving {
                e.1 = e.1.saturating_sub(1);
            }
            if e.0 == 0 {
                self.by_address.remove(&u.address);
            }
        }
        Some(u)
    }

    /// Close the OLDEST socket still signing in that `pick` chooses (the first opened; of two opened
    /// at the same instant, the first let in). False when `pick` chooses none. By age, never by the
    /// address holding the most (the third review, finding 3: that rule hit shared addresses and
    /// households first). The socket is woken by its kick and closes without a word (relay.rs), and
    /// its slot is forgotten here at once, so it can no longer sign in ([`Flood::signed_in`]).
    fn evict_oldest(&mut self, pick: impl Fn(&Unsigned) -> bool) -> bool {
        let victim = self.unsigned.iter().filter(|(_, u)| pick(u)).min_by_key(|(id, u)| (u.opened, **id)).map(|(id, _)| *id);
        let Some(id) = victim else { return false };
        if let Some(u) = self.forget(id) {
            u.kick.notify_one();
        }
        true
    }
}

/// What the status shows: counts since the relay started.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Counts {
    pub puzzles_asked: u64,
    pub puzzles_answered: u64,
    pub puzzles_refused: u64,
    /// Turned away for lack of room: a newcomer in the proving pool, or a server full of
    /// signed-in people (or keeping no room and its open share full).
    pub refused_no_room: u64,
    /// The owner's door at its [`DOOR_MAX`] sockets.
    pub refused_door: u64,
    pub refused_account: u64,
    pub refused_not_a_key: u64,
    /// Sockets still signing in closed to make room: for a newer socket from their own busy
    /// address, for a newer one in the full proving pool, or for a member signing in at capacity.
    pub closed_for_room: u64,
    /// Past somebody's message allowance: read in their turn, or dropped.
    pub messages_held: u64,
    pub failed_proofs: u64,
}

#[derive(Debug)]
struct Live {
    slots: Slots,
    world: ForWorld,
    addr_sign_ins: Table<String, Bucket>,
    key_sign_ins: Table<KeyId, Bucket>,
    key_messages: Table<KeyId, Bucket>,
    /// Address -> marked until.
    addr_marks: Table<String, Instant>,
    /// Key -> (failed signatures, the first of them).
    key_fails: Table<KeyId, (u32, Instant)>,
    /// Sign-in claims per second, the last 60 seconds: (second, count).
    attempts: [(u64, u32); 60],
    epoch: Instant,
    /// When the attack state was last earned (Auto).
    last_hot: Option<Instant>,
    counts: Counts,
}

impl Default for Live {
    fn default() -> Self {
        Live {
            slots: Slots::default(),
            world: ForWorld::default(),
            addr_sign_ins: Table::default(),
            key_sign_ins: Table::default(),
            key_messages: Table::default(),
            addr_marks: Table::default(),
            key_fails: Table::default(),
            attempts: [(u64::MAX, 0); 60],
            epoch: Instant::now(),
            last_hot: None,
            counts: Counts::default(),
        }
    }
}

impl Live {
    fn second(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.epoch).as_secs()
    }

    fn count_attempt(&mut self, now: Instant) {
        let s = self.second(now);
        let slot = &mut self.attempts[(s % 60) as usize];
        if slot.0 != s {
            *slot = (s, 0);
        }
        slot.1 += 1;
    }

    fn attempts_last_minute(&self, now: Instant) -> u32 {
        let s = self.second(now);
        self.attempts.iter().filter(|(at, _)| *at != u64::MAX && *at + 60 > s && *at <= s).map(|(_, n)| *n).sum()
    }

    fn marked(&self, address: &str, now: Instant) -> bool {
        self.addr_marks.map.get(address).is_some_and(|until| *until > now)
    }
}

/// The answer at a sign-in's `identify`.
#[derive(Debug, Clone, PartialEq)]
pub enum Gate {
    /// Send the challenge, with a puzzle of these bits when Some. `tier` is the tier the key WOULD
    /// have once proven; nothing is granted for it before the proof.
    Go { tier: Tier, puzzle: Option<u8> },
    /// Refused in these words; the socket closes when `close`.
    Refuse { words: String, close: bool },
}

/// The puzzle a challenge carries (`identify_challenge.puzzle`); its seed is the challenge's nonce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PuzzleAsk {
    pub bits: u8,
    pub parts: u8,
    /// Seconds the answer may take.
    pub seconds: u64,
}

impl PuzzleAsk {
    pub fn of_bits(bits: u8) -> PuzzleAsk {
        PuzzleAsk { bits: bits.min(MAX_BITS_CAP), parts: PARTS, seconds: ANSWER_WITHIN.as_secs() }
    }
}

/// A socket let in: its id, its lane, and what wakes it when it is evicted.
pub struct Opened {
    pub id: u64,
    pub lane: Lane,
    /// It opened while its address already had `opening_per_address` sockets opening (and closed
    /// the oldest of them): it has [`BUSY_WINDOW`] to sign in.
    pub busy: bool,
    pub kick: Arc<Notify>,
}

/// How long a socket has to sign in before a puzzle is asked (relay.rs then gives it the puzzle's
/// [`ANSWER_WITHIN`]): [`BUSY_WINDOW`] when it opened while its address was busy, [`PROVE_WINDOW`]
/// in the proving pool, else `normal`.
pub fn sign_in_window(lane: Lane, busy: bool, normal: Duration) -> Duration {
    if busy {
        BUSY_WINDOW
    } else if lane == Lane::Proving {
        PROVE_WINDOW
    } else {
        normal
    }
}

/// The relay's flood defense (`RelayState::flood`).
#[derive(Debug)]
pub struct Flood {
    settings: RwLock<FloodSettings>,
    /// What the last look found room for (connections.rs).
    found: RwLock<Found>,
    live: Mutex<Live>,
}

impl Default for Flood {
    fn default() -> Self {
        Flood { settings: RwLock::new(FloodSettings::default()), found: Default::default(), live: Mutex::new(Live::default()) }
    }
}

impl Flood {
    /// The defense with the settings stored in `db`.
    pub fn load(db: &Storage) -> Flood {
        Flood { settings: RwLock::new(FloodSettings::load(db)), ..Flood::default() }
    }

    pub fn settings(&self) -> FloodSettings {
        self.settings.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    /// Whether the owner makes room for many people behind one address.
    pub fn crowd_at_one_address(&self) -> bool {
        self.settings.read().unwrap_or_else(|poisoned| poisoned.into_inner()).crowd_at_one_address
    }

    /// The places this server has: the owner's own number where they fixed one, else what it found room for.
    pub fn most(&self) -> usize {
        let fixed = self.settings.read().unwrap_or_else(|poisoned| poisoned.into_inner()).connections as usize;
        if fixed > 0 { fixed } else { self.room().places }
    }

    /// What the last look found room for, whatever the owner fixed.
    pub fn room(&self) -> Found {
        *self.found.read().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// There is room for that many (connections.rs, every second). Nobody is put out when it is fewer than there are.
    pub fn found(&self, room: Found) {
        *self.found.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = room;
    }

    /// Every socket that holds a place now, the owner's door and those still signing in included.
    pub fn connected(&self) -> usize {
        let live = self.live();
        let s = &live.slots;
        s.unsigned.len() + s.newcomers + s.known + s.doors
    }

    /// The live tables. A poisoned lock (a panic elsewhere while it was held) is recovered, not
    /// refused: the tables are counters, still sound, and refusing every socket then shut out the
    /// owner's own door too (the third review, finding 7).
    fn live(&self) -> std::sync::MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Put `s` in force (in range) and store it; the settings in force come back.
    pub fn save(&self, db: &Storage, s: &FloodSettings) -> Result<FloodSettings, String> {
        let s = s.in_range();
        let text = serde_json::to_string(&s).map_err(|e| e.to_string())?;
        db.set_state(SETTINGS_KEY, &text).map_err(|e| format!("The settings could not be saved: {e}"))?;
        *self.settings.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = s.clone();
        Ok(s)
    }

    /// Put `s` in force without storing it (tests).
    pub fn set_for_test(&self, s: FloodSettings) {
        *self.settings.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = s.in_range();
    }

    /// Spend `attempts` of `address`'s sign-in allowance at once, as that many attempts would
    /// (tests that need a spent allowance without making the attempts).
    #[cfg(test)]
    pub fn spend_address_for_test(&self, address: &str, attempts: u32) {
        let per_minute = f64::from(self.settings().sign_ins_per_minute_per_address);
        {
            let mut live = self.live();
            live.addr_sign_ins.map.insert(address.to_string(), Bucket { tokens: per_minute - f64::from(attempts), at: Instant::now(), told_until: None, slowed_since: None });
        }
    }

    /// `address`'s sign-in tokens left now, or None before its first attempt (tests).
    #[cfg(test)]
    pub fn address_tokens_for_test(&self, address: &str) -> Option<f64> {
        let per_minute = f64::from(self.settings().sign_ins_per_minute_per_address);
        let live = self.live();
        let mut b = live.addr_sign_ins.map.get(address)?.clone();
        b.refill(Instant::now(), per_minute, per_minute / 60.0);
        Some(b.tokens)
    }

    /// Poison the live tables' lock, as a panic elsewhere while holding it would (tests).
    #[cfg(test)]
    pub fn poison_for_test(&self) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _held = self.live.lock();
            panic!("a panic while the flood defense's lock is held (on purpose, a test)");
        }));
        assert!(self.live.is_poisoned());
    }

    /// Entries in each table, for the memory tests.
    #[cfg(test)]
    pub fn table_sizes_for_test(&self) -> [usize; 5] {
        let live = self.live();
        [live.addr_sign_ins.map.len(), live.key_sign_ins.map.len(), live.key_messages.map.len(), live.addr_marks.map.len(), live.key_fails.map.len()]
    }

    /// The room kept for known members, the open share and the proving pool of `max` slots. The pool
    /// is an overdraft past `max` (a twentieth of it, at least 4, never more than the room kept).
    fn shares(s: &FloodSettings, max: usize) -> (usize, usize, usize) {
        let reserve = max * s.reserved_percent as usize / 100;
        let proving = if reserve == 0 { 0 } else { reserve.min((max / 20).max(4)) };
        (reserve, max.saturating_sub(reserve), proving)
    }

    /// The backstop (the final look of 2026-11-28): the most sockets the relay holds in all, its
    /// live socket count (`RelayState::connection_count`, every socket task, those still closing
    /// included). The counted ceiling (`max`, the proving pool, the owner's door) plus half `max`
    /// again, room for sockets in their last seconds of closing and for peer relays. Past it a new
    /// socket is refused ([`Flood::over_live_ceiling`]); it holds even if a socket closed to make
    /// room ever failed to close.
    pub fn live_ceiling(&self, max: usize) -> usize {
        let (_, _, proving) = Self::shares(&self.settings(), max);
        max + proving + DOOR_MAX + max / 2
    }

    /// Whether a new socket from `address`, making `live` sockets in all, is past the live
    /// ceiling. Never the owner's door: it has its own cap of [`DOOR_MAX`].
    pub fn over_live_ceiling(&self, address: &str, live: usize, max: usize) -> bool {
        !crate::relay::audience::is_owner_door_key(address) && live > self.live_ceiling(max)
    }

    /// Whether the open share is nearly full (the attack signal).
    fn nearly_full(slots: &Slots, open_cap: usize) -> bool {
        open_cap > 0 && (slots.open_unsigned + slots.newcomers) as f64 >= open_cap as f64 * NEARLY_FULL
    }

    /// Keep `kept` places in the open share for the people `holders`, who may be in the shared world or are next in
    /// its line, and let them in where a newcomer is refused.
    pub fn world_has(&self, kept: usize, holders: HashSet<KeyId>) {
        self.live().world = ForWorld { kept, holders };
    }

    /// Let a new socket in, at `address`, on a server of `max` slots: its lane, or the words it is
    /// refused in. Nothing before this refuses a socket for capacity: a known member must always be
    /// able to open one and prove itself. And nothing here refuses a socket for its ADDRESS (the
    /// third review, 2026-11-28): an address can be thousands of people (the server's own onion
    /// service, a Tor exit, a carrier's NAT, a school), so an address at a limit closes its own
    /// oldest socket still signing in instead. Refused only: the owner's door past [`DOOR_MAX`], and
    /// a full open share on a server that keeps no room for members (no pool to open into).
    pub fn open(&self, address: &str, max: usize, now: Instant) -> Result<Opened, &'static str> {
        let s = self.settings();
        let (_, open_cap, proving_cap) = Self::shares(&s, max);
        let kick = Arc::new(Notify::new());
        let mut live = self.live();
        let live = &mut *live;
        live.slots.next_id += 1;
        let id = live.slots.next_id;
        if crate::relay::audience::is_owner_door_key(address) {
            if live.slots.doors >= DOOR_MAX {
                live.counts.refused_door += 1;
                return Err(TOO_MANY_OPENING);
            }
            live.slots.doors += 1;
            return Ok(Opened { id, lane: Lane::Door, busy: false, kick });
        }
        // A busy address: its own oldest socket still signing in makes room, and this one has a
        // short window. A member there gets in unless that many newer sockets from the same address
        // arrive during its one round trip.
        let opening = live.slots.by_address.get(address).map_or(0, |e| e.0);
        let busy = opening >= s.opening_at_most();
        if busy && live.slots.evict_oldest(|u| u.address == address) {
            live.counts.closed_for_room += 1;
        }
        if Self::nearly_full(&live.slots, open_cap) {
            live.last_hot = Some(now);
        }
        // The open share: its own cap, and with the signed-in members inside `max` (the third
        // review, finding 6: without the second, members past the room kept let the sockets reach
        // nearly twice `max`).
        let slots = &live.slots;
        // Never more than half of it kept for the world: the chat is for everybody.
        let open_here = open_cap - live.world.kept.min(open_cap / 2);
        // Whoever is next proves it in the pool, on a server that keeps no room for members too.
        let proving_cap = if live.world.holders.is_empty() { proving_cap } else { proving_cap.max((max / 20).max(4)) };
        let lane = if slots.open_unsigned + slots.newcomers < open_here && slots.open_unsigned + slots.newcomers + slots.known < max {
            Lane::Open
        } else {
            // Past it, only the proving pool is left, for a socket that will prove a known key. A
            // mark on the address is no bar (it adds a puzzle at the claim, `at_identify`): anyone
            // can mark a shared address.
            if proving_cap == 0 {
                live.counts.refused_no_room += 1;
                return Err(FULL);
            }
            // Two per address at once: past it, the address's own oldest there makes room.
            let in_pool_here = live.slots.by_address.get(address).map_or(0, |e| e.1);
            if in_pool_here >= PROVING_PER_ADDRESS && live.slots.evict_oldest(|u| u.lane == Lane::Proving && u.address == address) {
                live.counts.closed_for_room += 1;
            }
            // The pool full: its oldest makes room, whoever holds it.
            if live.slots.proving >= proving_cap && live.slots.evict_oldest(|u| u.lane == Lane::Proving) {
                live.counts.closed_for_room += 1;
            }
            Lane::Proving
        };
        let entry = live.slots.by_address.entry(address.to_string()).or_insert((0, 0));
        entry.0 += 1;
        if lane == Lane::Proving {
            entry.1 += 1;
            live.slots.proving += 1;
        } else {
            live.slots.open_unsigned += 1;
        }
        live.slots.unsigned.insert(id, Unsigned { address: address.to_string(), lane, opened: now, kick: kick.clone() });
        Ok(Opened { id, lane, busy, kick })
    }

    /// A socket `id` in `lane` closed.
    fn release(&self, id: u64, lane: Lane) {
        let mut live = self.live();
        let slots = &mut live.slots;
        match lane {
            // Absent when it was evicted: its place was given back then.
            Lane::Open | Lane::Proving => {
                slots.forget(id);
            }
            Lane::Door => slots.doors = slots.doors.saturating_sub(1),
            Lane::Newcomer => slots.newcomers = slots.newcomers.saturating_sub(1),
            Lane::Known => slots.known = slots.known.saturating_sub(1),
        }
    }

    /// The bits a puzzle needs now (the attack level), or None when the attack state is off.
    fn attack_bits(&self, s: &FloodSettings, live: &mut Live, max: usize, now: Instant) -> Option<u8> {
        let (_, open_cap, _) = Self::shares(s, max);
        let rate = live.attempts_last_minute(now);
        let threshold = s.attack_sign_ins_per_minute.max(1);
        let full = Self::nearly_full(&live.slots, open_cap);
        if rate >= threshold || full {
            live.last_hot = Some(now);
        }
        let on = match s.attack {
            AttackSwitch::On => true,
            AttackSwitch::Off => false,
            AttackSwitch::Auto => live.last_hot.is_some_and(|at| now.saturating_duration_since(at) < ATTACK_COOLDOWN),
        };
        if !on {
            return None;
        }
        let mut level: u8 = 0;
        let mut r = rate;
        while r >= threshold.saturating_mul(2) && level < 16 {
            r /= 2;
            level += 1;
        }
        if full {
            level += 1;
        }
        Some(s.puzzle_bits.saturating_add(level).min(s.puzzle_max_bits))
    }

    /// Whether the attack state is on now (the status, the tests).
    pub fn attack_on(&self, max: usize, now: Instant) -> bool {
        let s = self.settings();
        let mut live = self.live();
        self.attack_bits(&s, &mut live, max, now).is_some()
    }

    /// The gate at a sign-in's `identify`: `key` claimed from `address`, on a socket in `lane` that
    /// has made `tries` attempts (this one included), on a server of `max` slots.
    ///
    /// A claim proves nothing, so EVERY claim is charged to its address's allowance and counted in
    /// the attack signal, a known member's key included (review of 2026-11-28, finding 3); the
    /// known member gets the token back once its signature verifies ([`Flood::signed_in`]). What a
    /// known key's claim is spared, while its address is in good standing, is only the attack
    /// state's puzzle.
    pub fn at_identify(&self, db: &Storage, address: &str, key: &str, lane: Lane, tries: u32, max: usize, now: Instant) -> Gate {
        if tries > TRIES_PER_SOCKET {
            return Gate::Refuse { words: TOO_MANY_TRIES.to_string(), close: true };
        }
        // The shape first: nothing is kept for a claim that is not a key (finding 2).
        if !key_shape_ok(key) {
            self.live().counts.refused_not_a_key += 1;
            return Gate::Refuse { words: NOT_A_KEY.to_string(), close: true };
        }
        let s = self.settings();
        let bot = key.starts_with("bot_");
        // The database read happens before the lock is taken.
        let tier = Tier::of_key(db, key, s.known_after_days);
        let kid = key_id(key);
        let mut live = self.live();
        let live = &mut *live;
        let addr_marked = live.marked(address, now);
        let key_marked = live
            .key_fails
            .map
            .get(&kid)
            .is_some_and(|(n, first)| *n >= KEY_MARK_AFTER && now.saturating_duration_since(*first) < MARK_FOR);
        let allowance = s.allowances.of(if bot { BOT_TIER } else { tier });
        if let Some(wait) = Self::key_wait(live, &kid, allowance.sign_ins_per_minute, now) {
            live.counts.refused_account += 1;
            return Gate::Refuse { words: format!("Too many sign-ins for this account. Try again in {wait} second{}.", if wait == 1 { "" } else { "s" }), close: true };
        }
        // The proving pool is for proving a known key: a newcomer there has no place to sign in to.
        if lane == Lane::Proving && !tier.known() && !bot && !live.world.holders.contains(&kid) {
            live.counts.refused_no_room += 1;
            return Gate::Refuse { words: NO_ROOM.to_string(), close: true };
        }
        live.count_attempt(now);
        let per_minute = f64::from(s.sign_ins_per_minute_per_address);
        let bucket_key = live.addr_sign_ins.place(&address.to_string(), &OVERFLOW.to_string(), now, |b: &Bucket| b.quiet(now));
        let bucket = live.addr_sign_ins.map.entry(bucket_key).or_insert_with(|| Bucket::full(per_minute, now));
        bucket.refill(now, per_minute, per_minute / 60.0);
        // Debt is kept to 64 allowances, enough for every doubling the cap allows.
        bucket.tokens = (bucket.tokens - 1.0).max(-per_minute * 64.0);
        let over = (-bucket.tokens).max(0.0);
        let attack = self.attack_bits(&s, live, max, now);
        let mut bits: Option<u8> = None;
        if over > 0.0 {
            // One more bit for each doubling of the address's attempts past its allowance.
            let doublings = (1.0 + over / per_minute.max(1.0)).log2().floor() as u8;
            bits = Some(s.puzzle_bits.saturating_add(doublings).min(s.puzzle_max_bits));
        }
        if let Some(a) = attack {
            if !tier.known() || addr_marked || key_marked {
                bits = Some(bits.map_or(a, |b| b.max(a)));
            }
        }
        if tier.known() && (addr_marked || key_marked) {
            // Someone failed a known key's signature from here, or failed this key's: a puzzle for
            // every known claim, never a refusal.
            bits = Some(bits.unwrap_or(s.puzzle_bits).max(s.puzzle_bits));
        }
        if bot {
            // A bot answers no puzzle: past its address's allowance it waits like anyone (the 30 a
            // minute that capped guessing the bot secret before this file).
            if bits.is_some() {
                return Gate::Refuse { words: BOT_TOO_MANY.to_string(), close: true };
            }
            return Gate::Go { tier: Tier::New, puzzle: None };
        }
        if bits.is_some() {
            live.counts.puzzles_asked += 1;
        }
        Gate::Go { tier, puzzle: bits }
    }

    /// The harder of the puzzle the gate asked (`gate`) and the one a new account from a busy address needs
    /// (handlers/sign_ups.rs), counted when only the second asks.
    pub fn harder(&self, gate: Option<u8>, new_account: Option<u8>) -> Option<u8> {
        if gate.is_none() && new_account.is_some() {
            self.live().counts.puzzles_asked += 1;
        }
        gate.max(new_account)
    }

    /// Seconds a key must wait for a sign-in, or None when it may sign in (0 = no limit).
    fn key_wait(live: &mut Live, kid: &KeyId, per_minute: u32, now: Instant) -> Option<u64> {
        if per_minute == 0 {
            return None;
        }
        let burst = f64::from(per_minute);
        let b = live.key_sign_ins.map.get_mut(kid)?;
        b.refill(now, burst, burst / 60.0);
        match b.wait(burst / 60.0) {
            0 => None,
            w => Some(w),
        }
    }

    /// Check a puzzle's `answer` for the challenge `nonce_hex` at `bits`, issued at `issued`.
    pub fn check_answer(&self, nonce_hex: &str, bits: u8, issued: Instant, answer: Option<&[u32]>, now: Instant) -> Result<(), &'static str> {
        let verdict = match answer {
            None => Err(NO_ANSWER),
            Some(_) if now.saturating_duration_since(issued) > ANSWER_WITHIN => Err(LATE_ANSWER),
            Some(nonces) => match humanity_protocol::puzzle::Puzzle::from_hex_seed(nonce_hex, bits, PARTS) {
                Some(p) if humanity_protocol::puzzle::check(&p, nonces) => Ok(()),
                _ => Err(WRONG_ANSWER),
            },
        };
        let mut live = self.live();
        if verdict.is_ok() {
            live.counts.puzzles_answered += 1;
        } else {
            live.counts.puzzles_refused += 1;
        }
        verdict
    }

    /// A SIGNATURE for `key` failed from `address`. When the key is a known member's here, the
    /// address is marked and the key counts one failure (only real members' keys are ever recorded,
    /// so the table is bounded by the membership); any other failure costs only what its attempt
    /// already cost its address. A right signature sent by the wrong door never comes here
    /// (audience.rs `IdentifyRefused::bad_signature`).
    pub fn proof_failed(&self, address: &str, key: &str, known: bool, now: Instant) {
        let mut live = self.live();
        let live = &mut *live;
        live.counts.failed_proofs += 1;
        if !known || !key_shape_ok(key) {
            return;
        }
        Self::mark(live, address, now);
        let kid = key_id(key);
        let k = live.key_fails.place(&kid, &OVERFLOW_KEY, now, |(_, first): &(u32, Instant)| now.saturating_duration_since(*first) >= MARK_FOR);
        let e = live.key_fails.map.entry(k).or_insert((0, now));
        if now.saturating_duration_since(e.1) >= MARK_FOR {
            *e = (0, now);
        }
        e.0 += 1;
    }

    fn mark(live: &mut Live, address: &str, now: Instant) {
        if crate::relay::audience::is_owner_door_key(address) {
            return;
        }
        let k = live.addr_marks.place(&address.to_string(), &OVERFLOW.to_string(), now, |until: &Instant| *until <= now);
        live.addr_marks.map.insert(k, now + MARK_FOR);
    }

    /// `key`, of `tier`, proved itself from `address` on socket `id` in `lane` (bots: their secret).
    /// Gives a known member's address its token back, takes a sign-in from the key's allowance, and
    /// moves the socket to its share; a known member at capacity closes the oldest socket that has
    /// not signed in to make room. The new lane, or the refusal: `Some(words)`, or `None` for a
    /// socket that was itself closed to make room while its proof was being checked, which closes
    /// without a word like every socket closed to make room.
    pub fn signed_in(&self, address: &str, key: &str, tier: Tier, id: u64, lane: Lane, max: usize, now: Instant) -> Result<Lane, Option<String>> {
        let s = self.settings();
        let mut live = self.live();
        let live = &mut *live;
        if tier.known() {
            // Its claim was charged to its address before the proof; proven, the address gets the
            // token back, so a member never spends the allowance its neighbours share.
            let per = f64::from(s.sign_ins_per_minute_per_address);
            if let Some(b) = live.addr_sign_ins.map.get_mut(address) {
                b.tokens = (b.tokens + 1.0).min(per);
            }
        }
        let signing_in = matches!(lane, Lane::Open | Lane::Proving);
        // Closed to make room (its slot forgotten, `Slots::evict_oldest`) while its proof was on its
        // way: it never signs in, or the shares' sums no longer hold (the third review, finding 4).
        if signing_in && !live.slots.unsigned.contains_key(&id) {
            return Err(None);
        }
        // The proving pool is for proving a known key (`at_identify` already refused a newcomer's
        // claim there; a bot's name is a newcomer's until its secret checks out).
        // But for whoever holds a place in the shared world: they have the open share, and up to half the room kept.
        let holder = lane == Lane::Proving && !tier.known() && live.world.holders.contains(&key_id(key)) && {
            let (reserve, open_cap, _) = Self::shares(&s, max);
            let newcomers = live.slots.open_unsigned + live.slots.newcomers;
            newcomers < open_cap + reserve / 2 && newcomers + live.slots.known < max
        };
        if lane == Lane::Proving && !tier.known() && !holder {
            live.counts.refused_no_room += 1;
            return Err(Some(NO_ROOM.to_string()));
        }
        let per_minute = s.allowances.of(tier).sign_ins_per_minute;
        if per_minute > 0 {
            let burst = f64::from(per_minute);
            let kid = key_id(key);
            let k = live.key_sign_ins.place(&kid, &OVERFLOW_KEY, now, |b: &Bucket| b.quiet(now));
            let b = live.key_sign_ins.map.entry(k).or_insert_with(|| Bucket::full(burst, now));
            b.refill(now, burst, burst / 60.0);
            if b.tokens < 1.0 {
                let wait = b.wait(burst / 60.0);
                live.counts.refused_account += 1;
                return Err(Some(format!("Too many sign-ins for this account. Try again in {wait} second{}.", if wait == 1 { "" } else { "s" })));
            }
            b.tokens -= 1.0;
        }
        if !signing_in {
            return Ok(lane); // the door, or signed in already (a second identify)
        }
        live.slots.forget(id);
        if !tier.known() {
            live.slots.newcomers += 1;
            return Ok(Lane::Newcomer);
        }
        live.slots.known += 1;
        // Signed-in sockets and those signing in in the open share hold at most `max`: room for a
        // known member is made by closing the oldest socket that has not signed in, never a signed
        // one.
        while live.slots.open_unsigned + live.slots.newcomers + live.slots.known > max {
            if !live.slots.evict_oldest(|u| u.lane == Lane::Open) {
                break;
            }
            live.counts.closed_for_room += 1;
        }
        if live.slots.open_unsigned + live.slots.newcomers + live.slots.known > max {
            live.slots.known -= 1;
            live.counts.refused_no_room += 1;
            return Err(Some(FULL.to_string()));
        }
        Ok(Lane::Known)
    }

    /// One more message from `id` ([`key_id`], worked out once for the connection: this is asked for every message), of `tier`. Ok: it is
    /// read after this long (at once: zero), and the caller reads nothing more from that socket before. Err: it is dropped
    /// ([`TURN_AT_MOST`], [`SLOWED_AT_MOST`]), with the seconds to wait the first time a wait starts (the caller tells the person) and
    /// None for the rest of that wait.
    pub fn take_message(&self, id: &KeyId, tier: Tier, now: Instant) -> Result<Duration, Option<u64>> {
        let per_minute = self.settings().allowances.of(tier).messages_per_minute;
        if per_minute == 0 {
            return Ok(Duration::ZERO);
        }
        let mut live = self.live();
        let live = &mut *live;
        let per_sec = f64::from(per_minute) / 60.0;
        let burst = (f64::from(per_minute) / 10.0).max(60.0);
        let k = live.key_messages.place(id, &OVERFLOW_KEY, now, |b: &Bucket| b.quiet(now));
        let b = live.key_messages.map.entry(k).or_insert_with(|| Bucket::full(burst, now));
        b.refill(now, burst, per_sec);
        if b.tokens >= per_sec.clamp(1.0, burst) {
            b.slowed_since = None;
        }
        if b.tokens >= 1.0 {
            b.tokens -= 1.0;
            return Ok(Duration::ZERO);
        }
        live.counts.messages_held += 1;
        let turn = Duration::from_secs_f64((1.0 - b.tokens) / per_sec);
        let since = *b.slowed_since.get_or_insert(now);
        if turn <= TURN_AT_MOST && now.saturating_duration_since(since) < SLOWED_AT_MOST {
            b.tokens -= 1.0;
            return Ok(turn);
        }
        let wait = b.wait(per_sec);
        if b.told_until.is_some_and(|until| until > now) {
            return Err(None);
        }
        b.told_until = Some(now + Duration::from_secs(wait));
        Err(Some(wait))
    }

    /// What `flood.status` shows: the settings, the attack state, the shares in use, the counts.
    pub fn status(&self, max: usize, now: Instant) -> serde_json::Value {
        let s = self.settings();
        let (reserve, open_cap, proving_cap) = Self::shares(&s, max);
        let room = self.room();
        let connected = self.connected();
        let mut live = self.live();
        let bits = self.attack_bits(&s, &mut live, max, now);
        let rate = live.attempts_last_minute(now);
        let why = match s.attack {
            AttackSwitch::On => "held on by an admin".to_string(),
            AttackSwitch::Off => "held off by an admin".to_string(),
            AttackSwitch::Auto if bits.is_some() => format!("on by itself: {rate} sign-in attempts in the last minute (it turns on at {}), or the open share nearly full; it turns off five minutes after neither is true", s.attack_sign_ins_per_minute),
            AttackSwitch::Auto => format!("off: {rate} sign-in attempts in the last minute (it turns on at {})", s.attack_sign_ins_per_minute),
        };
        let marked = live.addr_marks.map.values().filter(|until| **until > now).count();
        serde_json::json!({
            "settings": s,
            "attack": { "on": bits.is_some(), "why": why, "puzzle_bits": bits, "puzzle_parts": PARTS, "sign_ins_last_minute": rate },
            "slots": {
                "max": max, "reserved": reserve, "open_share": open_cap, "proving_pool": proving_cap,
                "opening": live.slots.open_unsigned + live.slots.proving,
                "proving": live.slots.proving,
                "newcomers": live.slots.newcomers, "known": live.slots.known, "door": live.slots.doors,
            },
            "room": { "connected": connected, "found": super::connections::about(room.places), "by": room.by },
            "marked_addresses": marked,
            "counts": live.counts.clone(),
        })
    }
}

/// A socket's place in the flood defense for its whole life: dropped when the socket closes, it
/// gives the place back (relay.rs `handle_connection`).
pub struct Slot {
    state: Arc<RelayState>,
    address: String,
    id: u64,
    lane: Lane,
    busy: bool,
    tier: Tier,
    kick: Arc<Notify>,
}

impl Slot {
    /// Open a slot for a new socket from `address`, or the words it is refused in.
    pub fn open(state: &Arc<RelayState>, address: &str) -> Result<Slot, &'static str> {
        let opened = state.flood.open(address, state.flood.most(), Instant::now())?;
        Ok(Slot { state: state.clone(), address: address.to_string(), id: opened.id, lane: opened.lane, busy: opened.busy, tier: Tier::New, kick: opened.kick })
    }

    pub fn lane(&self) -> Lane {
        self.lane
    }

    /// The tier it signed in as (New until then).
    pub fn tier(&self) -> Tier {
        self.tier
    }

    /// What wakes the socket when it is closed to make room (its sign-in loop waits on it).
    pub fn kick(&self) -> Arc<Notify> {
        self.kick.clone()
    }

    /// How long it has to sign in before a puzzle is asked ([`sign_in_window`]).
    pub fn sign_in_window(&self, normal: Duration) -> Duration {
        sign_in_window(self.lane, self.busy, normal)
    }

    /// `key` of `tier` proved itself on this socket. The refusal: `Some(words)`, or `None` when
    /// the socket was closed to make room meanwhile (close it without a word).
    pub fn signed_in(&mut self, key: &str, tier: Tier) -> Result<(), Option<String>> {
        let after = self.state.flood.signed_in(&self.address, key, tier, self.id, self.lane, self.state.flood.most(), Instant::now())?;
        self.lane = after;
        self.tier = tier;
        Ok(())
    }

    /// The socket turned out to be a peer relay introducing itself (federation, which checks its
    /// server key and trust itself): it leaves the sockets signing in and counts with the known,
    /// using no person's allowance. False when it was closed to make room meanwhile: like a person's
    /// socket then, it is not counted and closes (the third review, finding 4).
    pub fn peer_relay(&mut self) -> bool {
        if !matches!(self.lane, Lane::Open | Lane::Proving) {
            return true;
        }
        {
            let mut live = self.state.flood.live();
            if live.slots.forget(self.id).is_none() {
                return false;
            }
            live.slots.known += 1;
        }
        self.lane = Lane::Known;
        self.tier = BOT_TIER;
        true
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.state.flood.release(self.id, self.lane);
    }
}

#[cfg(test)]
#[path = "flood_tests.rs"]
mod tests;
