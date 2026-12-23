//! "Who can reach me" at the relay (step B, 2026-10-09, docs/design/blocking-and-safe-mode.md
//! 10c, which is the specification: the message names and shapes below are what both clients
//! build against).
//!
//! Each person chooses, for each kind of contact, who may use it, from a short ladder
//! (narrowest first): `nobody`, `chosen` (people whose friendship pass from them allows that
//! kind), `friends` (anyone holding a valid pass from them), `groups` (friends, plus people who
//! share a P2P group with them) and `anyone`. A kind with no saved choice is at its safe
//! default: messages from friends, calls from people they choose, trades from friends. The
//! relay keeps no friends list to decide this: the pass the sender presents (checked by
//! handlers/friend_passes.rs `friend_pass` against the relay's own facts and the withdrawal
//! list) says whether they are a friend and what the friend may do.
//!
//! Where it is enforced, each door a person can be reached through:
//! - `message`: `dm_put` (msg_handlers.rs `handle_dm_put`, through [`dm_gate`] and [`pay`]).
//! - `voice_message` (2026-12-08, the village pilot's gap C4, docs/design/voice-messages.md): a
//!   `dm_put` sent with `"voice_message": true`, the flag both apps set on a direct message that
//!   carries a recorded voice message. The relay cannot see inside the seal, so the flag is how it
//!   knows; a put without it is checked as a text message here, and the recipient's own app drops
//!   a voice message its `voice_message` setting would refuse (engine/reach.rs
//!   `file_if_refused_in`, web/chat/chat-dms.js), so leaving the flag off gains nothing.
//! - `call`: a `voice_call` ring and the call's own `webrtc_signal`s ([`call_may_pass`],
//!   [`signal_may_pass`]). A ring that is let through opens the call between the two people, so
//!   the callee's accept and both sides' offers, answers and candidates pass whatever the
//!   CALLER'S own call setting is (the callee is answering, not reaching out).
//! - `trade`: `trade_request` (msg_handlers.rs `handle_trade_request`, through [`admit`]).
//! - `dc_offer` (a direct connection, which hands over a network address): only from someone
//!   holding a valid pass from the target, sharing a P2P group with them or in the same voice
//!   room, or from the target's own key (their other devices) ([`dc_offer_may_pass`]). This
//!   backs up the clients' own gate (BUG-171, BUG-173). For one big file sent device to device,
//!   also from someone holding the target's FILE PASS for it (pq_crypto `verify_file_pass`,
//!   [`file_pass_of`]; docs/design/files-showcase.md, device-to-device big files).
//!
//! What a refused sender learns: a refused message or trade request gets
//! `{"type":"reach_refused","kind":"message"|"trade","to":"<target key>"}`, the same for
//! everyone refused, so it singles nobody out (4.7). Nothing is stored or delivered. A refused
//! call and a refused `dc_offer` get nothing at all: they ring out, which also says nothing
//! about the target's presence (BUG-172).
//!
//! Admins and moderators are bound like everyone (10a, question 5): no role is exempt at these
//! gates. (They still skip the stranger's daily knock budget once let in, as they always have:
//! the audience binds them, the budget never did.)
//!
//! Contact requests (as amended in review, 2026-10-09): a sender refused for `message` may send
//! `dm_put` with `"contact_request": true`. It is an ordinary signed, sealed v2 DM, with the
//! ordinary size limits, carrying the requester's own pass for the recipient (inside the sealed
//! part, where the relay cannot see it). It is let through whatever the recipient's `message`
//! audience, unless that is `nobody`, when the sender has one of today's
//! [`CONTACT_REQUESTS_PER_DAY`] left (a budget of its own, separate from the knocks). The relay
//! stores nothing about who asked whom: the accepter's reply gets through the requester's own
//! gate because it presents the requester's pass as its `friend_cert`, which [`dm_gate`] checks
//! like any other pass. The recipient's client shows only the sender's registered name.
//!
//! Group reports (2026-10-10, 10j): a report about a P2P group's message goes to the group's
//! creator as an ordinary signed, sealed v2 DM sent with `"group_report": true`, because only the
//! creator can read the group's messages and remove someone from it. It is let through the
//! creator's `message` audience, unless that is `nobody`, when the sender and the recipient are
//! both active members of some group the recipient created, and the sender has one of today's
//! [`GROUP_REPORTS_PER_DAY`] left (a budget of its own, separate from the knocks and the contact
//! requests). A friend's report is free, as a friend's DM is: the exception only matters where
//! the ordinary gate would refuse, or charge a knock. Anything else carrying the flag is treated
//! exactly as the same DM without it. The relay keeps nothing about who reported whom: the
//! budget counts per sender, in memory.
//!
//! Gifts (2026-12-12, docs/design/contributions.md): something given from the app's "Give
//! something you made" goes to the people the project names (data/contributions.json `send_to`) as
//! an ordinary signed, sealed v2 DM sent with `"gift": true`. A newcomer is not their friend, and
//! messages default to friends only, so without this the people the feature is for could never
//! give. It is let through to someone THIS SERVER takes gifts for ([`gift_receivers`], read from
//! the same file), unless they take messages from nobody, as a stranger's knock (the same daily
//! budget). To anyone else the flag is worth nothing: the same DM without it. The receiver's app
//! keeps such a DM only when it holds a gift file and its owner is a receiver too (engine/reach.rs
//! `file_if_refused_in`); anything else from a stranger still goes to Requests.
//!
//! The settings: `{"type":"reach_set","settings":{"message":"...","voice_message":"...",
//! "call":"...","trade":"..."}}` from the person's own signed-in socket saves any subset of kinds
//! ([`handle_reach_set`]); the relay answers `{"type":"reach_settings","settings":{...}}` with all
//! four kinds filled in, to
//! every socket of theirs, after every `reach_set` and after a successful identify. Both are
//! always on, whatever features the owner switches off (features.rs `WS_ALWAYS_ON`).
//!
//! The kinds and audiences are protocol words, signed into passes and read by both clients, so
//! they live here as code (as `FRIEND_PASS_KINDS` does in pq_crypto.rs), not in a data file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use humanity_protocol::pq_crypto::{parse_file_pass, verify_file_pass, FilePass, FriendPass};
use crate::relay::handlers::friend_passes::friend_pass;
use crate::relay::relay::{RelayMessage, RelayState};

/// A kind of contact the relay enforces now (10c). `invite` is a valid word in a pass but not
/// enforced: invitations travel as tickets inside messages, so the message rule covers them.
/// `voice_message` is enforced since 2026-12-08 (docs/design/voice-messages.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Message,
    VoiceMessage,
    Call,
    Trade,
}

impl Kind {
    /// Every kind, in the order the settings list them.
    pub const ALL: [Kind; 4] = [Kind::Message, Kind::VoiceMessage, Kind::Call, Kind::Trade];

    /// The word on the wire, in a saved row and in a pass's `may` (pq_crypto `FRIEND_PASS_KINDS`).
    pub fn word(self) -> &'static str {
        match self {
            Kind::Message => "message",
            Kind::VoiceMessage => "voice_message",
            Kind::Call => "call",
            Kind::Trade => "trade",
        }
    }

    pub fn from_word(word: &str) -> Option<Kind> {
        Self::ALL.into_iter().find(|k| k.word() == word)
    }

    /// The audience of a person who saved nothing for this kind: the safe defaults (10c; voice
    /// messages from friends, as the operator answered in 10a).
    pub fn default_audience(self) -> Audience {
        match self {
            Kind::Message => Audience::Friends,
            Kind::VoiceMessage => Audience::Friends,
            Kind::Call => Audience::Chosen,
            Kind::Trade => Audience::Friends,
        }
    }
}

/// Who may use a kind of contact, narrowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audience {
    /// No one.
    Nobody,
    /// Holders of a valid pass from the person whose `may` includes this kind.
    Chosen,
    /// Holders of any valid pass from the person.
    Friends,
    /// Friends, plus people who share a P2P group with the person.
    Groups,
    /// Everyone (strangers still spend the daily knock budget where the path has one).
    Anyone,
}

impl Audience {
    pub const ALL: [Audience; 5] = [Audience::Nobody, Audience::Chosen, Audience::Friends, Audience::Groups, Audience::Anyone];

    pub fn word(self) -> &'static str {
        match self {
            Audience::Nobody => "nobody",
            Audience::Chosen => "chosen",
            Audience::Friends => "friends",
            Audience::Groups => "groups",
            Audience::Anyone => "anyone",
        }
    }

    pub fn from_word(word: &str) -> Option<Audience> {
        Self::ALL.into_iter().find(|a| a.word() == word)
    }
}

/// The `settings` object of `reach_settings`: every kind's audience word, defaults filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachSettings {
    pub message: String,
    pub voice_message: String,
    pub call: String,
    pub trade: String,
}

/// Cert-less "knocks" allowed per sender per day (follows-graph removal, 2026-08-24). A stranger
/// let in without a friendship pass (an `anyone` or `groups` audience) can still reach out, but
/// only this many times a day across ALL recipients, so nobody can flood. Deliberately
/// sender-scoped, never per pair: a per-pair counter would be a social graph again. One budget
/// for DMs and trade requests together (2026-10-09, 3.7.5).
pub const DM_KNOCKS_PER_DAY: u32 = 20;

/// Contact requests one sender may send a day, across all recipients (10c), separate from the
/// knocks.
pub const CONTACT_REQUESTS_PER_DAY: u32 = 5;

/// Reports about a group one sender may send its creators a day, across all groups (10j),
/// separate from the knocks and the contact requests. Low on purpose: a report is rare, and the
/// exception reaches someone who may have chosen to hear from no strangers.
pub const GROUP_REPORTS_PER_DAY: u32 = 3;

/// How long a call that was let through stays open with no ring or signal between its two
/// people; an abandoned one closes by itself. As long as the forwarder carries a call: a call that is
/// going says nothing here, and at two hours (until 2026-12-22) its hang-up, and the offer that makes
/// a lost connection again, were asked about as if from a stranger.
const CALL_IDLE: Duration = crate::relay::call_forwarder::MAX_ALLOCATION_AGE;

/// The most open calls the relay remembers at once (past it, the oldest is forgotten first,
/// which only means its next signal is checked against the callee's setting again).
const OPEN_CALLS_MAX: usize = 10_000;

/// How long one side's word that a call is still going waits for the other's ([`resume_call`]): longer
/// than either app goes on trying to connect again.
const RESUME_WAIT: Duration = Duration::from_secs(60);

/// What "who can reach me" keeps in memory (never on disk): the calls it let through, and the
/// contact requests and group reports each sender sent today. Lost on a restart, which refills the
/// day's budgets and closes open calls: one still going is opened again when both its people say so
/// ([`resume_call`]).
#[derive(Default)]
pub struct ReachState {
    /// Calls let through: a one-way hash of the two keys (sorted, so either may be first) to the
    /// time of the last ring or signal between them. A hash, not the keys: 32 bytes a call, and
    /// nothing readable about who is calling whom.
    calls: Mutex<HashMap<[u8; 32], Instant>>,
    /// Who said their call is still going, and which call, until the other person says it too. One
    /// each: a person is in one call at a time.
    resumes: Mutex<HashMap<String, ([u8; 32], Instant)>>,
    /// Contact requests sent today: sender key -> (Unix day, count). Sender-scoped like the knocks.
    contact_requests: Mutex<HashMap<String, (i64, u32)>>,
    /// Group reports sent today: sender key -> (Unix day, count). Sender-scoped, never per pair,
    /// so it says nothing about whom anyone reported (10j: the relay stores nothing of that).
    group_reports: Mutex<HashMap<String, (i64, u32)>>,
    /// The organisation door's bytes each sender put today (handlers/door.rs, `door_day_mib`).
    pub door: super::door::DoorBudget,
}

/// The id of the call between `a` and `b`, the same whichever of them is first.
fn call_id(a: &str, b: &str) -> [u8; 32] {
    let (x, y) = if a <= b { (a, b) } else { (b, a) };
    let mut h = blake3::Hasher::new();
    h.update(b"hum/reach-call/v1\n");
    h.update(x.as_bytes());
    h.update(b"\n");
    h.update(y.as_bytes());
    *h.finalize().as_bytes()
}

impl ReachState {
    /// A ring was let through: the call between `a` and `b` is open from now.
    fn open_call(&self, a: &str, b: &str) {
        let now = Instant::now();
        let mut calls = self.calls.lock().unwrap_or_else(|p| p.into_inner());
        if calls.len() >= OPEN_CALLS_MAX {
            calls.retain(|_, last| now.duration_since(*last) < CALL_IDLE);
        }
        if calls.len() >= OPEN_CALLS_MAX {
            if let Some(oldest) = calls.iter().min_by_key(|(_, last)| **last).map(|(id, _)| *id) {
                calls.remove(&oldest);
            }
        }
        calls.insert(call_id(a, b), now);
    }

    /// Is a call between `a` and `b` open? Refreshes it when it is, forgets it when it went idle.
    fn in_call(&self, a: &str, b: &str) -> bool {
        let id = call_id(a, b);
        let now = Instant::now();
        let mut calls = self.calls.lock().unwrap_or_else(|p| p.into_inner());
        match calls.get_mut(&id) {
            Some(last) if now.duration_since(*last) < CALL_IDLE => {
                *last = now;
                true
            }
            Some(_) => {
                calls.remove(&id);
                false
            }
            None => false,
        }
    }

    /// `who` says their call with `other` is still going. True when it is open: it was, or `other`
    /// says so too and it is opened again now.
    fn resume(&self, who: &str, other: &str) -> bool {
        if who == other || self.in_call(who, other) {
            return who != other;
        }
        let (call, now) = (call_id(who, other), Instant::now());
        let mut said = self.resumes.lock().unwrap_or_else(|p| p.into_inner());
        said.retain(|_, (_, at)| now.duration_since(*at) < RESUME_WAIT);
        if said.get(other).is_some_and(|(theirs, _)| *theirs == call) {
            said.remove(other);
            said.remove(who);
            drop(said);
            self.open_call(who, other);
            return true;
        }
        said.insert(who.to_string(), (call, now));
        false
    }

    /// `who` hangs up on `other`: their word that this call is still going no longer stands.
    fn take_back(&self, who: &str, other: &str) {
        let call = call_id(who, other);
        self.resumes.lock().unwrap_or_else(|p| p.into_inner()).retain(|k, (theirs, _)| k != who || *theirs != call);
    }

    /// The call between `a` and `b` ended (rejected or hung up).
    fn end_call(&self, a: &str, b: &str) {
        self.calls.lock().unwrap_or_else(|p| p.into_inner()).remove(&call_id(a, b));
    }
}

/// Today, in Unix days.
fn unix_day() -> i64 {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() / 86_400) as i64
}

/// A notice to `who` alone, as a system line.
fn tell(state: &RelayState, who: &str, message: String) {
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: who.to_string(), message });
}

/// The audience `key` chose for `kind`, or its default (also for a saved word this relay does
/// not know, which only a hand-edited database could hold).
pub fn audience(state: &RelayState, key: &str, kind: Kind) -> Audience {
    state
        .db
        .reach_audience_of(key, kind.word())
        .as_deref()
        .and_then(Audience::from_word)
        .unwrap_or(kind.default_audience())
}

/// `key`'s settings for every kind, defaults filled in.
pub fn settings_of(state: &RelayState, key: &str) -> ReachSettings {
    let saved = state.db.reach_settings_of(key);
    let pick = |kind: Kind| {
        saved
            .iter()
            .find(|(k, _)| k == kind.word())
            .and_then(|(_, a)| Audience::from_word(a))
            .unwrap_or(kind.default_audience())
            .word()
            .to_string()
    };
    ReachSettings {
        message: pick(Kind::Message),
        voice_message: pick(Kind::VoiceMessage),
        call: pick(Kind::Call),
        trade: pick(Kind::Trade),
    }
}

/// The `reach_settings` message for `key`'s own sockets.
pub fn settings_message(state: &RelayState, key: &str) -> RelayMessage {
    RelayMessage::ReachSettings { to: key.to_string(), settings: settings_of(state, key) }
}

/// Do `a` and `b` share a P2P group: are both active members of one group that is not
/// disbanded (`p2p_groups_for_member` on both keys)? A key that is not hex (a bot) is in none.
fn share_a_group(state: &RelayState, a: &str, b: &str) -> bool {
    let groups_of = |key: &str| -> Vec<String> {
        hex::decode(key)
            .ok()
            .and_then(|pk| state.db.p2p_groups_for_member(&pk).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    };
    let first = groups_of(a);
    !first.is_empty() && groups_of(b).iter().any(|g| first.contains(g))
}

/// Did `creator` create a P2P group (not disbanded) that both they and `member` are active
/// members of now? The group-report exception's condition (10j). Sharing a group is not enough:
/// only the creator holds the group's messages to check a report against and can remove anyone.
/// A key that is not hex (a bot) created nothing.
fn created_a_group_with(state: &RelayState, creator: &str, member: &str) -> bool {
    match (hex::decode(creator), hex::decode(member)) {
        (Ok(c), Ok(m)) => state.db.p2p_group_created_by_with(&c, &m).unwrap_or(false),
        _ => false,
    }
}

/// Are `a` and `b` both in one voice room right now?
async fn in_same_voice_room(state: &RelayState, a: &str, b: &str) -> bool {
    state.voice_rooms.read().await.values().any(|room| {
        room.participants.iter().any(|(k, _)| k == a) && room.participants.iter().any(|(k, _)| k == b)
    })
}

/// May `sender` reach `target` by `kind`? `pass` is the pass `target` gave `sender`, already
/// checked (`friend_pass`: None for no pass, a forged one, one given on another server or to
/// someone else, or one withdrawn). No role is exempt. Everyone may reach themselves (their own
/// other devices).
pub fn allowed(state: &RelayState, target: &str, sender: &str, kind: Kind, pass: Option<&FriendPass>) -> bool {
    if target == sender {
        return true;
    }
    match audience(state, target, kind) {
        Audience::Nobody => false,
        Audience::Chosen => pass.is_some_and(|p| p.may.allows(kind.word())),
        Audience::Friends => pass.is_some(),
        Audience::Groups => pass.is_some() || share_a_group(state, target, sender),
        Audience::Anyone => true,
    }
}

/// A message or trade request that was let in, with the pass its sender presented (None: let in
/// without one, a stranger, who spends a knock where the path has a budget).
pub struct Admitted {
    pub pass: Option<FriendPass>,
}

/// The gate for a trade request from `sender` to `target`, carrying the pass `cert`: let in, or
/// refused with `reach_refused {kind, to}` sent to the sender alone. A message makes the same
/// check in [`dm_gate`], which has a contact request's and a group report's exceptions beside it.
pub fn admit(state: &Arc<RelayState>, target: &str, sender: &str, kind: Kind, cert: Option<&str>) -> Option<Admitted> {
    let pass = friend_pass(state, target, sender, cert);
    if allowed(state, target, sender, kind, pass.as_ref()) {
        return Some(Admitted { pass });
    }
    let _ = state.broadcast_tx.send(RelayMessage::ReachRefused {
        sender: sender.to_string(),
        kind: kind.word().to_string(),
        to: target.to_string(),
        request: false,
    });
    None
}

/// What a `dm_put` that was let in costs its sender, paid by [`pay`] once the rate limiter has
/// let the send through (so a send the limiter slows down spends nothing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    /// A friend, an admin or moderator let in, or the sender's own self-copy.
    Free,
    /// A stranger let in: one of today's [`DM_KNOCKS_PER_DAY`].
    Knock,
    /// A contact request: one of today's [`CONTACT_REQUESTS_PER_DAY`].
    ContactRequest,
    /// A report about a group, let in by its own exception: one of today's
    /// [`GROUP_REPORTS_PER_DAY`].
    GroupReport,
}

/// What a `dm_put` asks of the gate, read from its flags: an ordinary message, a contact request
/// (`contact_request: true`, 10c), a report about a group to its creator (`group_report: true`,
/// 10j), a recorded voice message (`voice_message: true`, 2026-12-08) or a gift (`gift: true`,
/// 2026-12-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmAsk {
    Ordinary,
    ContactRequest,
    GroupReport,
    /// A voice message: checked against the recipient's `voice_message` audience, with none of the
    /// other asks' exceptions (no file pass, no group report, no contact request).
    VoiceMessage,
    /// Something given from the app, to someone this server takes gifts for (the module doc).
    Gift,
}

impl DmAsk {
    /// The ask a `dm_put`'s flags make. No client sets two of them; if one does, a contact request
    /// wins, then a group report: each is let through by its own narrow rule and spends its own
    /// budget, and the recipient's app reads such a DM only as that request or report (a contact
    /// request's text is the marker alone, anything else is dropped), never as a voice message.
    /// A gift only when none of the others is set.
    pub fn from_flags(contact_request: bool, group_report: bool, voice_message: bool, gift: bool) -> DmAsk {
        if contact_request {
            DmAsk::ContactRequest
        } else if group_report {
            DmAsk::GroupReport
        } else if voice_message {
            DmAsk::VoiceMessage
        } else if gift {
            DmAsk::Gift
        } else {
            DmAsk::Ordinary
        }
    }

    /// The kind of contact the ask is checked as: a voice message as `voice_message`, every other
    /// as `message`.
    pub fn kind(self) -> Kind {
        match self {
            DmAsk::VoiceMessage => Kind::VoiceMessage,
            DmAsk::Ordinary | DmAsk::ContactRequest | DmAsk::GroupReport | DmAsk::Gift => Kind::Message,
        }
    }
}

/// The "who can reach me" gate for a `dm_put` from `sender` to `to`, someone other than
/// themselves: the recipient's `message` audience, or for a contact request or a group report its
/// own rule (the envelope's shape and size were already checked like any DM's). `role` is the
/// sender's. Returns what the send costs, or None when it is refused (the sender has been told,
/// with the refusal everyone gets).
///
/// A group report is first checked as the same DM without the flag would be: a friend (or an
/// admin or moderator) the audience lets in sends it free, as they would any DM, so a friend's
/// fourth report in a day still arrives. Only where the ordinary gate would refuse, or would
/// charge a stranger's knock, does the exception apply, and then it costs a group report. Where
/// the exception does not apply either, the ordinary answer stands: a knock, or the refusal.
pub fn dm_gate(
    state: &Arc<RelayState>,
    sender: &str,
    to: &str,
    cert: Option<&str>,
    ask: DmAsk,
    role: &str,
    file_pass: Option<&serde_json::Value>,
) -> Option<Cost> {
    let kind = ask.kind();
    let refuse = || {
        let _ = state.broadcast_tx.send(RelayMessage::ReachRefused {
            sender: sender.to_string(),
            kind: kind.word().to_string(),
            to: to.to_string(),
            request: ask == DmAsk::ContactRequest,
        });
        None
    };
    if ask == DmAsk::ContactRequest {
        if audience(state, to, Kind::Message) == Audience::Nobody {
            return refuse();
        }
        return Some(Cost::ContactRequest);
    }
    let pass = friend_pass(state, to, sender, cert);
    // A file pass the recipient gave the sender lets their answer and cancel notes in (the
    // review's rule 4, files-showcase.md), unless the recipient takes messages from nobody; it
    // still costs a stranger's knock (an admin or moderator pays nothing, as for any DM). The
    // relay cannot see what such a DM holds, and keeps no block list, so for the pass's life
    // (at most 7 days) a person the issuer later blocked can still send up to the stranger's
    // daily budget; the issuer's app drops what it holds from someone blocked.
    // Never for a voice message: a file pass carries a transfer's answer and cancel notes.
    let by_file_pass = ask != DmAsk::VoiceMessage
        && file_pass.is_some()
        && audience(state, to, Kind::Message) != Audience::Nobody
        && file_pass_of(state, to, sender, file_pass).is_some();
    let let_in = allowed(state, to, sender, kind, pass.as_ref()) || by_file_pass;
    let free = pass.is_some() || super::msg_handlers::is_staff_role(role);
    if let_in && free {
        return Some(Cost::Free);
    }
    // A gift to someone this server takes gifts for, whom an ordinary DM would not reach (the
    // module doc): let in as a stranger's knock, unless they take messages from nobody.
    if ask == DmAsk::Gift && audience(state, to, Kind::Message) != Audience::Nobody && gift_receivers().iter().any(|k| k == to) {
        return Some(if free { Cost::Free } else { Cost::Knock });
    }
    if ask == DmAsk::GroupReport
        && audience(state, to, Kind::Message) != Audience::Nobody
        && created_a_group_with(state, to, sender)
    {
        return Some(Cost::GroupReport);
    }
    if let_in {
        return Some(Cost::Knock);
    }
    refuse()
}

/// The identity keys this server takes gifts for: data/contributions.json `send_to`, the people the
/// app's "Give something you made" sends to. Read once, at the first gift (a change takes a
/// restart, as for the relay's other data files), from disk first, else the copy built into the
/// program, for a server run from the program alone.
pub fn gift_receivers() -> &'static [String] {
    static RECEIVERS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    RECEIVERS.get_or_init(|| {
        let path = humanity_core::storage::data_dir().join("contributions.json");
        let setup = match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| humanity_core::credits::parse_give_setup(&t)) {
            Ok(setup) => setup,
            Err(why) => {
                humanity_core::embedded_data::note_builtin_copy("contributions.json", format!("{} ({why})", path.display()));
                // Declared after the disk read, so the compiled-in check sees this file read disk first.
                const BUILT_IN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/contributions.json"));
                humanity_core::credits::parse_give_setup(BUILT_IN).unwrap_or_default()
            }
        };
        setup.send_to.into_iter().map(|s| s.key).collect()
    })
}

/// Pay what [`dm_gate`] said a send costs. False (and the sender told why) when today's budget
/// for it is spent.
pub async fn pay(state: &Arc<RelayState>, sender: &str, cost: Cost) -> bool {
    match cost {
        Cost::Free => true,
        Cost::Knock => {
            if spend_knock(state, sender).await {
                return true;
            }
            tell(
                state,
                sender,
                format!(
                    "🔒 Daily limit for messaging people who haven't befriended you yet ({DM_KNOCKS_PER_DAY}/day, shared with trade requests). Once they add you as a friend, messages are unlimited."
                ),
            );
            false
        }
        Cost::ContactRequest => {
            if spend_daily(&state.reach.contact_requests, sender, CONTACT_REQUESTS_PER_DAY) {
                return true;
            }
            tell(
                state,
                sender,
                format!("You have sent today's {CONTACT_REQUESTS_PER_DAY} contact requests. You can send more tomorrow."),
            );
            false
        }
        Cost::GroupReport => {
            if spend_daily(&state.reach.group_reports, sender, GROUP_REPORTS_PER_DAY) {
                return true;
            }
            tell(
                state,
                sender,
                format!("You have sent today's {GROUP_REPORTS_PER_DAY} reports to group creators. You can send more tomorrow."),
            );
            false
        }
    }
}

/// Spend one of `sender`'s knocks for today. False when today's budget is already used up
/// (nothing is spent then). One budget, two doors: a DM and a trade request to someone who has
/// not given you a pass (2026-10-09, 3.7.5); before, a trade request was a way around the DM
/// budget.
pub(crate) async fn spend_knock(state: &RelayState, sender: &str) -> bool {
    let today = unix_day();
    let mut knocks = state.dm_knocks.write().await;
    let entry = knocks.entry(sender.to_string()).or_insert((today, 0));
    if entry.0 != today {
        *entry = (today, 0);
    }
    if entry.1 >= DM_KNOCKS_PER_DAY {
        return false;
    }
    entry.1 += 1;
    true
}

/// Spend one of `sender`'s sends for today from a per-sender daily budget of `limit` (the contact
/// requests, the group reports). False when they are used up (nothing is spent then).
fn spend_daily(budget: &Mutex<HashMap<String, (i64, u32)>>, sender: &str, limit: u32) -> bool {
    let today = unix_day();
    let mut sent = budget.lock().unwrap_or_else(|p| p.into_inner());
    let entry = sent.entry(sender.to_string()).or_insert((today, 0));
    if entry.0 != today {
        *entry = (today, 0);
    }
    if entry.1 >= limit {
        return false;
    }
    entry.1 += 1;
    true
}

/// Does `callee`'s call setting let `caller` in, with the pass they carry, and is `caller` not kept from
/// them by a mute (handlers/mute.rs, which tells them so when they ring)?
fn may_call(state: &Arc<RelayState>, callee: &str, caller: &str, cert: Option<&str>) -> bool {
    !crate::relay::handlers::mute::keeps_from(&state.db, caller, callee) && allowed(state, callee, caller, Kind::Call, friend_pass(state, callee, caller, cert).as_ref())
}

/// May this `voice_call` from `caller` to `callee` go on? A `ring` is checked against the
/// callee's `call` audience with the pass it carries, and when let through opens the call
/// between the two. Any other action (`accept`, `reject`, `hangup`) goes through within an open
/// call, or else is checked as a ring would be, without opening one; a reject or hangup closes
/// the call. A refusal sends nothing back, whatever the callee's presence.
pub fn call_may_pass(state: &Arc<RelayState>, caller: &str, callee: &str, action: &str, cert: Option<&str>) -> bool {
    let by_setting = || may_call(state, callee, caller, cert);
    if action == "ring" {
        if !by_setting() {
            return false;
        }
        state.reach.open_call(caller, callee);
        return true;
    }
    let ok = state.reach.in_call(caller, callee) || by_setting();
    if action == "reject" || action == "hangup" {
        state.reach.take_back(caller, callee);
        if ok {
            state.reach.end_call(caller, callee);
        }
    }
    ok
}

/// `who`, on a new chat connection, says their call with `other` is still going (`voice_call` with the
/// action `resume`; 2026-12-22). Once it is open here, both are told in the same word, and one of them
/// dials if the call's own connection was lost.
///
/// A restart of this server closes every call, and neither person's settings are asked again: both said
/// they are in this call. One alone opens nothing, hears nothing, and reaches nobody.
pub fn resume_call(state: &RelayState, who: &str, other: &str) {
    if !state.reach.resume(who, other) {
        return;
    }
    for (from, to) in [(other, who), (who, other)] {
        let _ = state.broadcast_tx.send(RelayMessage::VoiceCall {
            from: from.to_string(),
            from_name: None,
            to: to.to_string(),
            action: "resume".to_string(),
            friend_cert: None,
        });
    }
}

/// Is a call between `a` and `b` open (a ring let through, not ended, not idle)? The call
/// forwarder's credentials are given for an open call (call_credentials.rs). Refreshes it when it
/// is, as a signal between the two would.
pub fn call_is_open(state: &RelayState, a: &str, b: &str) -> bool {
    a != b && state.reach.in_call(a, b)
}

/// Close the call between `a` and `b` (a ring to someone not connected: nobody is there to answer
/// it, BUG-456).
pub fn end_call(state: &RelayState, a: &str, b: &str) {
    state.reach.end_call(a, b);
}

/// May this `webrtc_signal` from `sender` to `to` go on? A `dc_offer` meets
/// [`dc_offer_may_pass`], with the friendship pass `cert` and the file pass `file_pass` it
/// carries. Its answer and candidates (`dc_answer`, `dc_ice`) go through as they always have:
/// they answer an offer, and one to an offer that was never let through finds no connection to
/// join. Every other kind is a call's (`offer`, `answer`, `ice`) and goes through within an open
/// call, or else when the recipient's `call` audience lets the sender in (a file pass opens no
/// call). Refusals are silent.
pub async fn signal_may_pass(
    state: &Arc<RelayState>,
    sender: &str,
    to: &str,
    signal_type: &str,
    cert: Option<&str>,
    file_pass: Option<&serde_json::Value>,
) -> bool {
    match signal_type {
        "dc_offer" => dc_offer_may_pass(state, sender, to, cert, file_pass).await,
        "dc_answer" | "dc_ice" => true,
        _ => state.reach.in_call(sender, to) || may_call(state, to, sender, cert),
    }
}

/// May `sender` offer `to` a direct connection (which hands over a network address)? Only from
/// `to`'s own key (their other devices), a holder of a valid pass from `to`, someone sharing a
/// P2P group with them, or someone in the same voice room (10c); or, for one file, someone `to`
/// gave a file pass (device-to-device big files, docs/design/files-showcase.md, the shapes part
/// 2): the pass must check with `to` as its issuer and `sender` as its grantee, so the receiver
/// of a file dials its sender, the way round in which the relay can check it. The file pass is
/// not forwarded (handle_webrtc_signal sends the offer on without it).
pub async fn dc_offer_may_pass(
    state: &Arc<RelayState>,
    sender: &str,
    to: &str,
    cert: Option<&str>,
    file_pass: Option<&serde_json::Value>,
) -> bool {
    sender == to
        || friend_pass(state, to, sender, cert).is_some()
        || file_pass_of(state, to, sender, file_pass).is_some()
        || share_a_group(state, sender, to)
        || in_same_voice_room(state, sender, to).await
}

/// The file pass `pass` that `issuer` gave `grantee` on THIS relay, if it checks out now
/// (pq_crypto `verify_file_pass`): its audience one of the relay's own names that the presenter
/// may use (audience.rs `pass_is_for_here`, asked first, 2026-11-21), and the two keys the caller
/// passes, its own facts, never the pass's claims. None for no pass, a forged one, one given to
/// or by someone else or at another server address, one run out, and one longer than a week
/// (plus a day of clock slack). Which transfer it is for is the caller's question
/// (`call_credentials` checks the id against the file asked about; a `dc_offer` carries no id the
/// relay can see). Stateless: nothing is stored or withdrawn.
pub fn file_pass_of(state: &RelayState, issuer: &str, grantee: &str, pass: Option<&serde_json::Value>) -> Option<FilePass> {
    let pass = pass.filter(|p| !p.is_null())?;
    let (claimed, _) = parse_file_pass(pass).ok()?;
    crate::relay::audience::pass_is_for_here(state, &claimed.aud)?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    verify_file_pass(issuer, grantee, pass, now).ok()
}

/// The longest piece of a refused word repeated back in a notice.
const ECHO_MAX_CHARS: usize = 40;

/// The kinds and audiences a `reach_set` names, checked: each key a kind the relay enforces,
/// each value one of the five audiences. Err says why, for the notice.
fn parse_settings(settings: Option<&serde_json::Value>) -> Result<Vec<(&'static str, &'static str)>, String> {
    let echo = |s: &str| s.chars().take(ECHO_MAX_CHARS).collect::<String>();
    let Some(object) = settings.and_then(|v| v.as_object()) else {
        return Err("the settings were missing, or not kinds of contact with their audiences.".to_string());
    };
    object
        .iter()
        .map(|(k, v)| {
            let kind = Kind::from_word(k).ok_or_else(|| {
                format!("\"{}\" is not a kind of contact this server sets (message, voice_message, call, trade).", echo(k))
            })?;
            let audience = v.as_str().and_then(Audience::from_word).ok_or_else(|| {
                format!("\"{}\" is not one of nobody, chosen, friends, groups, anyone.", echo(&v.to_string()))
            })?;
            Ok((kind.word(), audience.word()))
        })
        .collect()
}

/// `reach_set {settings}` from the signed-in `my_key`: save the kinds it names. An unknown kind
/// or audience refuses the whole set with a notice and changes nothing. Every `reach_set` is
/// answered with `reach_settings` to all of the person's sockets, whether it changed anything or
/// not, so every device shows what the relay will enforce.
pub async fn handle_reach_set(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    match parse_settings(raw.get("settings")) {
        Ok(rows) => {
            if let Err(e) = state.db.set_reach_settings(my_key, &rows) {
                tracing::error!("reach settings: could not save: {e}");
                tell(state, my_key, "Who can reach you was not saved: the server could not write it. Try again.".to_string());
            }
        }
        Err(why) => tell(state, my_key, format!("Who can reach you was not changed: {why}")),
    }
    let _ = state.broadcast_tx.send(settings_message(state, my_key));
}

#[cfg(test)]
#[path = "reach_tests.rs"]
mod tests;
