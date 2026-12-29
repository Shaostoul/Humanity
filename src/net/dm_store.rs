//! Local DM history store — the client-side half of sealed-sender DMs
//! (2026-08-23).
//!
//! The relay's dm_mailbox is a delivery window, not an archive: envelopes
//! expire after `dm_mailbox_ttl_days` and carry no sender. Long-term DM
//! history therefore lives HERE, on the user's own device, encrypted at
//! rest with a key derived from their seed (so history is only readable
//! while the identity is unlocked, and a copied file is useless without
//! the seed).
//!
//! One store file per (identity, server): mailbox row ids are per-relay,
//! so the fetch high-water mark must not leak across servers.
//!
//! File format: 12-byte AES-GCM nonce ‖ AES-256-GCM(ciphertext of the
//! JSON body). Key = BLAKE3.derive_key("hum/dm-store/v1", seed).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use aes_gcm::{
    aead::{Aead, Generate, KeyInit, Nonce},
    Aes256Gcm,
};
use serde::{Deserialize, Serialize};

use super::dm_pq::DmInner;
use super::reach::{ContactRequest, FriendTicks, ReachSettings};

/// BLAKE3 domain for the at-rest encryption key. Distinct from every
/// other seed-derived key (identity, kyber, dm-aes).
const STORE_KEY_DOMAIN: &str = "hum/dm-store/v1";

/// Passes kept per friend on the list of passes the server never answered for (10l); older ones
/// are withdrawn (`DmStore::pass_on_its_way`).
const UNANSWERED_KEPT: usize = 4;

/// One stored message. `dedupe` is the envelope's inner-signature hash —
/// the same message arriving twice (live echo + fetch, or a replay) is
/// dropped by it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredDm {
    pub from: String,
    pub to: String,
    pub ts: u64,
    pub text: String,
    pub dedupe: String,
    /// The sender's base64 Dilithium3 signature over the DM v2 preimage, kept since step D
    /// (2026-10-09, blocking-and-safe-mode.md 10e) so a message can be handed to a server's
    /// admins as evidence they can check (net/report.rs). A message kept before then has none
    /// and is not offered as evidence.
    #[serde(default)]
    pub sig: String,
}

/// The serialized body (what gets encrypted into the file).
#[derive(Debug, Default, Serialize, Deserialize)]
struct StoreBody {
    /// Highest mailbox row id fetched from this server.
    high_water: i64,
    /// peer identity hex → messages, kept sorted by ts.
    conversations: HashMap<String, Vec<StoredDm>>,
    /// peer identity hex → last-read message ts (drives unread dots).
    /// reuse: the person's read markers (they drive the unread dots): their state, not a kept
    /// result.
    last_read: HashMap<String, u64>,
    // ── Client-side social graph (follows removal, 2026-08-24). The
    // server stores no edges; these sets ARE the user's social state,
    // built from sealed control messages. serde defaults keep stores
    // from before this change loading cleanly.
    /// Keys I follow.
    #[serde(default)]
    following: std::collections::HashSet<String>,
    /// Keys that follow me (learned from [[hum:follow]] notices).
    #[serde(default)]
    followers: std::collections::HashSet<String>,
    // ── Friendship passes v3 (v2 2026-10-09, blocking-and-safe-mode.md 10b; v3 2026-11-21). The
    // JSON keys are new on purpose, each time: a store written in the v1 days had `certs_from` /
    // `certs_sent`, the v2 days `passes_from` / `passes_sent` / `passes_unanswered` and
    // `permits_held` / `permits_given`, holding passes and permits that named the server's
    // did:hum, which no relay accepts any more (a pass now names the address the app opened,
    // pq_crypto.rs). Under new names those simply are not read, so the old records are gone on
    // the next save and the pass sweep (engine/dm.rs `sweep_friend_passes`) mints v3 passes for
    // every current mutual follow; a withdrawal still waiting (`withdrawals_pending`, serials
    // only) keeps its name and still goes out.
    /// The did:hum of the server the passes below were given on (its `identify_challenge`
    /// says). No pass names it since v3, but a changed identity is a different server (or the
    /// same one reset, its withdrawal list gone), so every pass below is void and is dropped
    /// (`set_pass_server`).
    #[serde(default)]
    pass_server: String,
    /// peer → the pass THEY gave ME (the v3 JSON as it arrived, checked then), presented
    /// whenever I reach them: every dm_put, gift, call ring and direct offer.
    #[serde(default, rename = "passes_from_v3")]
    certs_from: HashMap<String, String>,
    /// When I last followed each person I follow, or asked to be in touch, here or on another device of
    /// mine (ms). A block since lifted takes back what is from before it and nothing given since
    /// (engine/block.rs `enforce_on_store`). Nothing for a follow from before 2026-12-24.
    #[serde(default)]
    befriended_at: HashMap<String, u64>,
    /// peer → the passes I gave THEM that still stand: the serial (what a withdrawal names)
    /// and what each allows. Usually one; two devices minting at once can make two.
    #[serde(default, rename = "passes_sent_v3")]
    certs_sent: HashMap<String, Vec<SentPass>>,
    /// Serials of passes I withdrew that the relay has not confirmed yet (`cert_revoked`).
    /// Resent on every connection until it does, so going offline cannot lose a withdrawal.
    #[serde(default)]
    withdrawals_pending: Vec<String>,
    /// peer → passes I sent THEM that the server has not said it took (10l, 2026-10-10): on
    /// their way, or whose answer never came (no answer in 30 seconds, the app closed first).
    /// They never count as given, so the friend stays owed a pass and the sweep sends another.
    /// But one may have reached them all the same, and a pass we hold no record of could never
    /// be taken back, so these are withdrawn whenever the passes to that friend are. Kept on
    /// disk for that reason: an answer lost to a closed app must not leave a pass nobody knows of.
    #[serde(default, rename = "passes_unanswered_v3")]
    passes_unanswered: HashMap<String, Vec<SentPass>>,
    // ── Who can reach me (step B, 2026-10-09, blocking-and-safe-mode.md 10c) ──
    /// What this server last said our audiences are (`reach_settings`). Kept so that a DM
    /// fetched on the next connection, before the server has answered again, is judged by the
    /// person's real choice rather than by the defaults.
    #[serde(default)]
    reach_settings: Option<ReachSettings>,
    /// The Requests list: contact requests, and DMs our own settings would have refused (name
    /// only, never their text). Kept until Accept or Ignore.
    #[serde(default)]
    requests: Vec<ContactRequest>,
    // ── The choice for each friend (10n, 2026-10-10) ──
    /// The person's choice for each friend: the canonical `may` the pass they hold from us should
    /// carry (what "People I choose" ticks for them: Message, Call, Give, 10c-ii) and when it was
    /// chosen (ms). The passes follow it (engine/dm.rs `follow_choice`); the person's other devices
    /// learn it from a note to ourselves (net/choice.rs), the newer choice winning (`apply_choice`).
    /// A friend with no entry has the defaults. Unfollow and Block clear it with their own time
    /// (the empty `may`, `CLEARED`, 10o O6; it gives the defaults) rather than removing the entry,
    /// so an older note read later cannot bring a choice back. 10c-ii's `friend_ticks` map, which this replaced, is simply not read any more, nor
    /// step B's `may_call` set (no installed base to carry over, CLAUDE.md).
    #[serde(default)]
    choices: HashMap<String, Choice>,
    /// Choice notes made while the server we are on was not connected (N1), oldest first, one per
    /// friend (a newer one replaces an older). Sent on the next connection before that friend's
    /// withdrawals and passes (engine/choice.rs `flush`).
    #[serde(default)]
    choices_pending: Vec<PendingChoice>,
    /// Follows and Unfollows whose notice could not go out (N3): both its copies (to them, and to my
    /// own mailbox for my other devices) wait here and go on the next connection, signed with the
    /// time it was made. Until 10n such an Unfollow was simply lost, so my other devices kept
    /// following them, and until BUG-757 such a follow was: they were never told.
    #[serde(default)]
    follows_pending: Vec<PendingFollow>,
    /// Signature hashes of the choice notes applied or sent here, newest last, at most
    /// NOTES_REMEMBERED: each note is applied once (N2), so a relay that delivers an old one again
    /// cannot undo a later choice, and the echo of a note this device sent is not applied again.
    #[serde(default)]
    choice_notes_seen: Vec<String>,
    // ── Reports about my groups (10j, 2026-10-10, blocking-and-safe-mode.md) ──
    /// Reports members of a group I created sent me, each item already checked against my own
    /// copy of the group, newest last. Kept here, encrypted, until I dismiss them; never sent to
    /// any server. Per server, like the groups themselves.
    #[serde(default)]
    group_reports: Vec<super::group_report::KeptReport>,
    /// Reports that arrived and still wait for their check (it needs this server's group list
    /// and the group's messages). Kept so closing the app before the check cannot lose one: the
    /// mailbox has already moved past it.
    #[serde(default)]
    group_reports_pending: Vec<super::group_report::PendingReport>,
    // ── Passes across my own devices (10m, 2026-10-10) ──
    /// Friends whose pass another of my devices withdrew, leaving them with none standing here
    /// (R3: the server confirmed, `cert_revoked`, a serial this device held as given but did not
    /// withdraw itself). That device saw a choice this one did not, so this one sends them no
    /// pass on its own (the sweep would otherwise mint the defaults and give back what was
    /// unticked) until an echo of a pass to them arrives, or the person changes their ticks,
    /// follows or accepts them on this device. Kept across restarts; a new server identity clears
    /// it with the passes.
    #[serde(default)]
    changed_elsewhere: HashSet<String>,
    // 10m's `passes_refused_echoed` went with 10m R2 (10n N5): every pass's self-copy waits for
    // `dm_put_ok` again, so no echo of a refused pass can come back.
    /// The scratch pad's notes, oldest first, at most SCRATCHPAD_KEPT (R10). The scratch pad
    /// sends nothing, so this is the only copy, and for a file put there it holds the only copy
    /// of the file's key (its `[[hum:file:v1]]` marker).
    #[serde(default)]
    scratchpad: Vec<ScratchNote>,
    /// Device-to-device big files (docs/design/files-showcase.md, answer 10, 2026-10-11): every
    /// transfer offered to or by this person on this server, oldest first, as this device knows it
    /// (net/file_offer.rs `OfferRecord`). The notes that bring them are read once from the mailbox,
    /// so this is the only copy: a transfer survives the app being closed as this record.
    #[serde(default)]
    file_offers: Vec<super::file_offer::OfferRecord>,
    // ── Household permits (ship homes 5b, 2026-10-12, net/household.rs) ──
    /// Permits friends gave me on this server, each checked when it arrived: one per (giver,
    /// plot), the one given later winning. The relay keeps none, so this is the only copy. (v4
    /// keys, 2026-12-25: a permit says what it lets its holder do; v3 keys, 2026-11-21: v2 permits
    /// named the server's did:hum; see the passes above.)
    #[serde(default, rename = "permits_held_v4")]
    permits_held: Vec<super::household::HeldPermit>,
    /// Permits I gave on this server, one row per serial: what the Household card lists, and the
    /// serial taking one back names.
    #[serde(default, rename = "permits_given_v4")]
    permits_given: Vec<super::household::GivenPermit>,
    /// Whom I opened my home on this server to, as I chose it on this computer (docs/design/who-may-come-in.md, section 5). The
    /// server keeps the choice; without my own word of it a server could say "everybody" and be sent my rooms unsealed.
    #[serde(default)]
    home_open_to: humanity_core::build_permission::HomeGuests,
    /// Direct messages written that the server has not taken yet (the outbox, 2026-11-30,
    /// gui/pages/chat/outbox.rs), oldest first: only their two SEALED puts, never their words
    /// (which are in `conversations` like every message's). They go on the next connection.
    #[serde(default)]
    outbox: Vec<OutboxDm>,
    /// Direct messages of mine the server refused, by `outbox_key`: the relay's reason word
    /// (`rate`, `reach`, `size`, `other`), so the row still says "Not sent" and why after a restart.
    #[serde(default)]
    not_sent: HashMap<String, String>,
}

/// A direct message waiting for the server (the outbox): the recipient's sealed `dm_put` carrying
/// `reference` (the relay answers `dm_put_ok` / `dm_put_refused` naming it), and my own sealed
/// copy for my other devices. `peer` and `ts` find its row. `at`: when it was kept, dated after the
/// last block of them (engine/block.rs `date_for`), so a later block is told from one before it even
/// where that was dated by a clock running ahead; the message itself keeps the real time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxDm {
    pub reference: String,
    pub peer: String,
    pub ts: u64,
    pub to_them: String,
    pub to_me: String,
    #[serde(default)]
    pub at: u64,
}

/// The key a message of mine to `peer` at `ts` has in `not_sent`.
fn outbox_key(peer: &str, ts: u64) -> String {
    format!("{peer}\n{ts}")
}

/// Scratch pad notes kept, newest first to stay (10m R10, the web's number).
pub const SCRATCHPAD_KEPT: usize = 500;

/// Choice notes remembered (by signature hash) so each is applied once (10n N2). Notes come from
/// the person's own clicks, so this is years of them.
pub const NOTES_REMEMBERED: usize = 4_096;

/// The `may` of a choice that Unfollow or Block cleared (10o O6, the web's `''`): the smallest
/// text, so at an exactly equal time every note beats a clear, the same way on both clients. A
/// cleared choice still gives, and draws, the defaults (`intended_may_wire`).
pub const CLEARED: &str = "";

/// The person's choice for one friend (10n): what their pass should allow, and when it was chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    /// The canonical `may` (net/reach.rs `intended_may_wire` of the ticks), or `CLEARED`.
    pub may: String,
    /// When it was chosen (ms since the epoch): the signed time of the note that brought it, or
    /// the moment of the click on this device.
    pub at: u64,
}

/// A choice note made while not connected (10n N1), waiting to be sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingChoice {
    pub peer: String,
    pub may: String,
    pub at: u64,
}

/// A follow (`on`) or an Unfollow whose notice could not go out (10n N3), waiting to be sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingFollow {
    pub peer: String,
    pub on: bool,
    /// When the person followed or unfollowed them (ms): the notice is signed with it.
    pub at: u64,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// One scratch pad note: when, what, and the quote of what it replied to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScratchNote {
    pub ts: u64,
    pub text: String,
    #[serde(default)]
    pub reply: Option<NoteReply>,
}

/// The message a scratch pad note replied to, as the note shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteReply {
    pub sender_key: String,
    pub sender_name: String,
    pub preview: String,
    pub timestamp_ms: u64,
}

/// A friendship pass I gave someone: what a withdrawal names, what it allows, and when it was signed (ms;
/// 0 for one from before 2026-12-24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentPass {
    pub serial: String,
    pub may: String,
    #[serde(default)]
    pub at: u64,
}

/// A conversation summary for the sidebar.
#[derive(Debug, Clone)]
pub struct DmConversationSummary {
    pub peer: String,
    pub last_text: String,
    pub last_ts: u64,
    pub last_from_me: bool,
    pub unread: bool,
}

pub struct DmStore {
    path: PathBuf,
    key: [u8; 32],
    /// Our own identity hex — decides which side of a message is "the peer".
    me: String,
    body: StoreBody,
    seen: HashSet<String>,
    /// Bumped whenever the messages a search reads change (a message kept, a conversation deleted,
    /// a scratch pad note kept) and new for every store loaded, from one counter for the whole app,
    /// so no two states of any store share a number. The search over the device's own messages
    /// (gui/pages/chat/local_search.rs) tags what it found with it and searches again when it moves.
    /// reuse: a version its source bumps on every change, not a kept result.
    version: u64,
}

/// Where every store's `version` comes from.
static NEXT_VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_version() -> u64 {
    NEXT_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl DmStore {
    /// Directory for DM stores: `%APPDATA%/HumanityOS/dms/` on Windows, `~/.humanityos/dms/`
    /// elsewhere (the phone's HOME is its private folder, src/android.rs), as it has always been:
    /// moving it would hide every saved conversation and waiting outbox message on an existing
    /// phone (caught at merge, 2026-12-01). A test build gets its stand-in folder instead
    /// (`storage::test_stand_in_root`, BUG-443), so no test reaches a person's messages.
    /// The block list (net/block_list.rs) keeps its own file here too.
    pub(crate) fn store_dir() -> PathBuf {
        humanity_core::storage::messages_dir()
    }

    /// Load (or create empty) the store for this identity on this server.
    pub fn load(keys: &crate::net::keys::IdentityKeys, identity_hex: &str, server_url: &str) -> Self {
        let key = keys.file_key(STORE_KEY_DOMAIN);
        // Filename: hash of identity+server so neither appears on disk in
        // the clear (the directory listing itself shouldn't map users to
        // servers).
        let tag = blake3::hash(format!("{identity_hex}\n{server_url}").as_bytes());
        let path = Self::store_dir().join(format!("{}.dmstore", humanity_core::text::prefix(&tag.to_hex(), 24)));
        let mut store = Self {
            path,
            key,
            me: identity_hex.to_string(),
            body: StoreBody::default(),
            seen: HashSet::new(),
            version: next_version(),
        };
        if let Ok(raw) = std::fs::read(&store.path) {
            if let Some((nonce_bytes, ct)) = raw.split_first_chunk::<12>() {
                let cipher = Aes256Gcm::new((&store.key).into());
                if let Ok(plain) = cipher.decrypt(nonce_bytes.into(), ct) {
                    if let Ok(body) = serde_json::from_slice::<StoreBody>(&plain) {
                        store.body = body;
                    }
                }
                // A decrypt/parse failure (corrupt file or foreign seed)
                // starts an empty store rather than crashing chat; the
                // server window will refill recent history.
            }
        }
        for msgs in store.body.conversations.values() {
            for m in msgs {
                store.seen.insert(m.dedupe.clone());
            }
        }
        store
    }

    /// Persist to disk (encrypt-then-write, atomic via temp rename).
    pub fn save(&self) {
        let Ok(json) = serde_json::to_vec(&self.body) else { return };
        let cipher = Aes256Gcm::new((&self.key).into());
        let nonce = Nonce::<Aes256Gcm>::generate();
        let Ok(ct) = cipher.encrypt(&nonce, json.as_slice()) else { return };
        let mut out = Vec::with_capacity(12 + ct.len());
        out.extend_from_slice(nonce.as_slice());
        out.extend_from_slice(&ct);
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = self.path.with_extension("tmp");
        if std::fs::write(&tmp, &out).is_ok() {
            let _ = std::fs::rename(&tmp, &self.path);
        }
    }

    pub fn high_water(&self) -> i64 {
        self.body.high_water
    }

    /// The version of the messages a search reads (the field's doc says when it moves).
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The device-to-device transfers this device knows of (engine/file_transfer.rs).
    pub fn file_offers(&self) -> &[super::file_offer::OfferRecord] {
        &self.body.file_offers
    }

    /// The same, to change (the caller saves).
    pub fn file_offers_mut(&mut self) -> &mut Vec<super::file_offer::OfferRecord> {
        &mut self.body.file_offers
    }

    /// Drop the notes that could not go yet (`OfferRecord::unsaid`) about files offered to or by `peer`
    /// up to `until`. True when there was one.
    pub fn drop_file_notes(&mut self, peer: &str, until: u64) -> bool {
        let mut any = false;
        for r in self.body.file_offers.iter_mut().filter(|r| r.peer == peer && r.at <= until && !r.unsaid.is_empty()) {
            r.unsaid.clear();
            any = true;
        }
        any
    }

    /// Start reading this server's mailbox from its beginning again: the account was erased there
    /// (BUG-259's review, 2026-11-06). The erase deletes every row of the mailbox, the marker that
    /// holds its last number included, so a sign-up there again the same day numbers its first
    /// envelopes from the day's base, below where this device had read to; a device that kept its
    /// place would never fetch them. A fetch from 0 is harmless: a message already kept is dropped
    /// by its signature (`insert`).
    pub fn reset_read_position(&mut self) {
        self.body.high_water = 0;
    }

    /// Whether this is the store of `identity_hex` on `server_url` (the same file `load` opens).
    pub fn is_for(&self, identity_hex: &str, server_url: &str) -> bool {
        let tag = blake3::hash(format!("{identity_hex}\n{server_url}").as_bytes());
        self.path.file_name().and_then(|n| n.to_str()) == Some(format!("{}.dmstore", humanity_core::text::prefix(&tag.to_hex(), 24)).as_str())
    }

    /// Raise the fetch high-water mark (never lowers it).
    pub fn set_high_water(&mut self, id: i64) {
        if id > self.body.high_water {
            self.body.high_water = id;
        }
    }

    /// Which conversation a verified message belongs to, from OUR side.
    pub fn peer_of(&self, inner: &DmInner) -> String {
        if inner.from == self.me { inner.to.clone() } else { inner.from.clone() }
    }

    /// Insert a verified message. Returns false if it was a duplicate.
    pub fn insert(&mut self, inner: &DmInner) -> bool {
        let dedupe = inner.dedupe_key();
        if !self.seen.insert(dedupe.clone()) {
            return false;
        }
        let peer = self.peer_of(inner);
        let list = self.body.conversations.entry(peer).or_default();
        list.push(StoredDm {
            from: inner.from.clone(),
            to: inner.to.clone(),
            ts: inner.ts,
            text: inner.text.clone(),
            dedupe,
            sig: inner.sig_b64.clone(),
        });
        // Keep sorted by the signed timestamp (arrival order can differ).
        list.sort_by_key(|m| m.ts);
        self.version = next_version();
        true
    }

    /// All messages of one conversation, oldest first.
    pub fn conversation(&self, peer: &str) -> &[StoredDm] {
        self.body
            .conversations
            .get(peer)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Mark a conversation read up to `ts`.
    pub fn mark_read(&mut self, peer: &str, ts: u64) {
        let cur = self.body.last_read.entry(peer.to_string()).or_insert(0);
        if ts > *cur {
            *cur = ts;
        }
    }

    /// Does `peer` have messages from them newer than our last read?
    pub fn has_unread(&self, peer: &str) -> bool {
        let read_ts = self.body.last_read.get(peer).copied().unwrap_or(0);
        self.conversation(peer)
            .iter()
            .any(|m| m.from != self.me && m.ts > read_ts)
    }

    /// Sidebar summaries, newest conversation first.
    pub fn conversations(&self) -> Vec<DmConversationSummary> {
        let mut out: Vec<DmConversationSummary> = self
            .body
            .conversations
            .iter()
            .filter_map(|(peer, msgs)| {
                let last = msgs.last()?;
                Some(DmConversationSummary {
                    peer: peer.clone(),
                    last_text: last.text.clone(),
                    last_ts: last.ts,
                    last_from_me: last.from == self.me,
                    unread: self.has_unread(peer),
                })
            })
            .collect();
        out.sort_by(|a, b| b.last_ts.cmp(&a.last_ts));
        out
    }

    // ── Client-side social graph (follows removal, 2026-08-24) ──

    /// Follow `peer` from now, or no longer. A follow with a date of its own, as every one of the
    /// app's has: [`DmStore::follow`].
    pub fn set_following(&mut self, peer: &str, on: bool) {
        if on {
            self.follow(peer, now_ms());
        } else {
            self.body.following.remove(peer);
            self.body.befriended_at.remove(peer);
        }
    }
    /// I follow `peer`, since `at` (the signed time of the follow or contact request): the latest time
    /// counts, whatever order they are read in.
    pub fn follow(&mut self, peer: &str, at: u64) {
        self.body.following.insert(peer.to_string());
        let kept = self.body.befriended_at.entry(peer.to_string()).or_default();
        *kept = at.max(*kept);
    }
    /// When I last followed `peer`, 0 when nothing says.
    pub fn befriended_at(&self, peer: &str) -> u64 {
        self.body.befriended_at.get(peer).copied().unwrap_or(0)
    }
    pub fn is_following(&self, peer: &str) -> bool {
        self.body.following.contains(peer)
    }
    pub fn following(&self) -> &std::collections::HashSet<String> {
        &self.body.following
    }
    pub fn set_follower(&mut self, peer: &str, on: bool) {
        if on {
            self.body.followers.insert(peer.to_string());
        } else {
            self.body.followers.remove(peer);
        }
    }
    pub fn is_follower(&self, peer: &str) -> bool {
        self.body.followers.contains(peer)
    }
    pub fn followers(&self) -> &std::collections::HashSet<String> {
        &self.body.followers
    }
    /// Friends = mutual follow (the UI notion; the transport credential
    /// is the certificate, tracked separately).
    pub fn is_friend(&self, peer: &str) -> bool {
        self.is_following(peer) && self.is_follower(peer)
    }
    // ── Friendship passes v2 (2026-10-09) ──

    /// The did:hum of the server these passes belong to, once a challenge has named it.
    pub fn pass_server(&self) -> Option<&str> {
        Some(self.body.pass_server.as_str()).filter(|s| !s.is_empty())
    }
    /// Record the server's did:hum from its `identify_challenge`. A different one than before
    /// voids every pass held or given here (they name the old identity) and every withdrawal
    /// still waiting (it would name passes this server never saw); the sweep then mints anew.
    /// Returns true when it changed.
    pub fn set_pass_server(&mut self, did: &str) -> bool {
        if did.is_empty() || self.body.pass_server == did {
            return false;
        }
        if !self.body.pass_server.is_empty() {
            self.body.certs_from.clear();
            self.body.certs_sent.clear();
            self.body.passes_unanswered.clear();
            self.body.withdrawals_pending.clear();
            self.body.changed_elsewhere.clear();
            // Household permits name the server too (ship homes 5b): void with the passes.
            self.body.permits_held.clear();
            self.body.permits_given.clear();
        }
        self.body.pass_server = did.to_string();
        true
    }
    /// The pass `peer` gave ME, presented whenever I reach them.
    pub fn cert_for(&self, peer: &str) -> Option<&str> {
        self.body.certs_from.get(peer).map(|s| s.as_str())
    }
    /// Every pass I hold: whose it is, and the pass.
    pub fn passes_to_me(&self) -> impl Iterator<Item = (&String, &String)> {
        self.body.certs_from.iter()
    }
    pub fn store_cert_from(&mut self, peer: &str, cert: &str) {
        self.body.certs_from.insert(peer.to_string(), cert.to_string());
    }
    /// Forget the pass `peer` gave me (they unfollowed, and so withdrew it).
    pub fn forget_cert_from(&mut self, peer: &str) {
        self.body.certs_from.remove(peer);
    }
    /// Have I a pass standing with `peer`?
    pub fn cert_sent_to(&self, peer: &str) -> bool {
        self.body.certs_sent.get(peer).is_some_and(|v| !v.is_empty())
    }
    /// Everybody I gave a pass that still stands.
    pub fn holders_of_my_passes(&self) -> impl Iterator<Item = &String> {
        self.body.certs_sent.iter().filter(|(_, passes)| !passes.is_empty()).map(|(peer, _)| peer)
    }
    /// The passes I gave `peer` that still stand.
    pub fn passes_sent_to(&self, peer: &str) -> &[SentPass] {
        self.body.certs_sent.get(peer).map(|v| v.as_slice()).unwrap_or(&[])
    }
    /// Record a pass I gave `peer` (minted here, or echoed from my other device). Once per serial.
    pub fn record_pass_sent(&mut self, peer: &str, pass: SentPass) {
        let list = self.body.certs_sent.entry(peer.to_string()).or_default();
        if !list.iter().any(|p| p.serial == pass.serial) {
            list.push(pass);
        }
    }
    /// Take back every pass I gave `peer`, and every one sent to them that the server never said
    /// it took (10l: it may have reached them): they leave the record and their serials join the
    /// withdrawals waiting for the relay. Returns the serials withdrawn now.
    /// A friend all of whose passes are taken back (Unfollow, Block) needs no "changed on my other
    /// device" mark any more (10m R3), so it goes too.
    pub fn withdraw_passes_to(&mut self, peer: &str) -> Vec<String> {
        self.body.changed_elsewhere.remove(peer);
        self.withdraw_passes_to_except(peer, |_| false)
    }
    /// A pass to `peer` went out and waits for the server's answer (10l). It counts as given only
    /// once `pass_taken`. At most UNANSWERED_KEPT per friend: beyond that the oldest is withdrawn
    /// at once (a server that never answers would otherwise grow this list without end), which is
    /// safe because the friend keeps the newest pass we sent.
    pub fn pass_on_its_way(&mut self, peer: &str, pass: SentPass) {
        let list = self.body.passes_unanswered.entry(peer.to_string()).or_default();
        if !list.iter().any(|p| p.serial == pass.serial) {
            list.push(pass);
        }
        let over = list.len().saturating_sub(UNANSWERED_KEPT);
        let gone: Vec<String> = list.drain(..over).map(|p| p.serial).collect();
        self.queue_withdrawals(gone);
    }
    /// The server took it (`dm_put_ok`): the pass moves from the unanswered list to the record.
    /// False, recording nothing, when it is no longer waiting: withdrawn meanwhile (a tick taken
    /// away, an unfollow, our other device's re-issue), so it must not come back as given.
    pub fn pass_taken(&mut self, peer: &str, serial: &str) -> bool {
        let Some(list) = self.body.passes_unanswered.get_mut(peer) else { return false };
        let Some(at) = list.iter().position(|p| p.serial == serial) else { return false };
        let pass = list.remove(at);
        if list.is_empty() {
            self.body.passes_unanswered.remove(peer);
        }
        self.record_pass_sent(peer, pass);
        true
    }
    /// The server refused it (`dm_put_refused`): it was never stored, so it is simply forgotten.
    /// Nothing is recorded and nothing withdrawn.
    pub fn pass_refused(&mut self, peer: &str, serial: &str) {
        if let Some(list) = self.body.passes_unanswered.get_mut(peer) {
            list.retain(|p| p.serial != serial);
            if list.is_empty() {
                self.body.passes_unanswered.remove(peer);
            }
        }
    }
    /// Withdraw the passes to `peer` the server never answered for, except those `keep` keeps
    /// (passes still on their way). Called once the server took a newer pass: the friend now holds
    /// that one, and an older one whose answer was lost may have reached them too.
    pub fn withdraw_unanswered_to_except(&mut self, peer: &str, keep: impl Fn(&SentPass) -> bool) -> Vec<String> {
        let Some(list) = self.body.passes_unanswered.get_mut(peer) else { return Vec::new() };
        let gone: Vec<String> = list.iter().filter(|p| !keep(p)).map(|p| p.serial.clone()).collect();
        list.retain(|p| keep(p));
        if list.is_empty() {
            self.body.passes_unanswered.remove(peer);
        }
        self.queue_withdrawals(gone.clone());
        gone
    }
    /// The passes sent to `peer` that the server has not said it took.
    pub fn passes_unanswered_to(&self, peer: &str) -> &[SentPass] {
        self.body.passes_unanswered.get(peer).map(|v| v.as_slice()).unwrap_or(&[])
    }
    fn queue_withdrawals(&mut self, serials: Vec<String>) {
        for s in serials {
            if !self.body.withdrawals_pending.contains(&s) {
                self.body.withdrawals_pending.push(s);
            }
        }
    }
    /// Withdrawals the relay has not confirmed yet.
    pub fn pending_withdrawals(&self) -> &[String] {
        &self.body.withdrawals_pending
    }
    /// The relay confirmed a withdrawal (`cert_revoked {serial}`, which it sends to every device
    /// of mine): stop resending it.
    ///
    /// 10m R3: a serial this device did NOT withdraw but holds as given (or still on its way) was
    /// withdrawn by another of my devices. It leaves the record here too (the server will not
    /// honour it), and when that leaves the friend with no standing pass they are marked
    /// "changed on my other device": that device saw a choice this one did not, and this one
    /// must not replace the pass with the defaults and give back what was unticked. The passes
    /// this device still has on their way to that friend go too (withdrawn, so an answer for one
    /// records nothing): each was minted without seeing that choice. Fail safe: the friend falls
    /// to what the person's settings allow strangers until a pass from the device that knows
    /// arrives. Returns the friend marked.
    pub fn withdrawal_confirmed(&mut self, serial: &str) -> Option<String> {
        // A household permit's serial (ship homes 5b, amendment A1) is on the same list: taken
        // back here or on another of my devices, its given row says so on this one too. It names
        // no pass, so the pass rules below find nothing for it.
        super::household::set_given_state(&mut self.body.permits_given, serial, super::household::GivenState::TakenBack);
        if self.body.withdrawals_pending.iter().any(|s| s == serial) {
            self.body.withdrawals_pending.retain(|s| s != serial);
            return None;
        }
        let holds = |map: &HashMap<String, Vec<SentPass>>| map.iter().find(|(_, v)| v.iter().any(|p| p.serial == serial)).map(|(k, _)| k.clone());
        let peer = holds(&self.body.certs_sent).or_else(|| holds(&self.body.passes_unanswered))?;
        for map in [&mut self.body.certs_sent, &mut self.body.passes_unanswered] {
            if let Some(list) = map.get_mut(&peer) {
                list.retain(|p| p.serial != serial);
                if list.is_empty() {
                    map.remove(&peer);
                }
            }
        }
        if self.cert_sent_to(&peer) {
            return None; // another pass of ours still stands with them: nothing to mark
        }
        self.withdraw_passes_to(&peer);
        self.body.changed_elsewhere.insert(peer.clone());
        Some(peer)
    }
    /// Withdraw one pass of ours by its serial: the echo of a pass that allows more than the
    /// choice for its friend (10n N4), which is never recorded. Its serial joins the withdrawals
    /// waiting for the relay.
    pub fn withdraw_serial(&mut self, serial: &str) {
        self.queue_withdrawals(vec![serial.to_string()]);
    }
    /// Is `peer` marked "changed on my other device" (10m R3)?
    pub fn changed_elsewhere(&self, peer: &str) -> bool {
        self.body.changed_elsewhere.contains(peer)
    }
    /// Clear that mark: an echo of a pass to them arrived, or the person acted for them on this
    /// device. True when there was one.
    pub fn clear_changed_elsewhere(&mut self, peer: &str) -> bool {
        self.body.changed_elsewhere.remove(peer)
    }
    /// Mutual follows I have no standing pass with at all (after the v2 change, after a server
    /// identity change, or when a send could not go out earlier). The sweep goes by the wider
    /// [`DmStore::owed_passes`] (10n: no pass carrying the choice), which takes these in.
    pub fn friends_without_pass(&self) -> Vec<String> {
        let mut out: Vec<String> = self.body.following.iter().filter(|p| self.is_follower(p) && !self.cert_sent_to(p)).cloned().collect();
        out.sort();
        out
    }

    /// Take back every pass to `peer` that `keep` does not keep, given or never answered (10l):
    /// they leave the record and their serials join the waiting withdrawals. Used once a re-issued
    /// pass has been taken by the server (keep the new serial), when a tick is taken away (keep
    /// what allows no more than the new ticks), and when our other device's re-issue is echoed
    /// (keep its `may`). A pass still on its way that is withdrawn here is never recorded when its
    /// answer comes (`pass_taken`).
    pub fn withdraw_passes_to_except(&mut self, peer: &str, keep: impl Fn(&SentPass) -> bool) -> Vec<String> {
        let mut gone = Vec::new();
        for map in [&mut self.body.certs_sent, &mut self.body.passes_unanswered] {
            let Some(list) = map.get_mut(peer) else { continue };
            gone.extend(list.iter().filter(|p| !keep(p)).map(|p| p.serial.clone()));
            list.retain(|p| keep(p));
            if list.is_empty() {
                map.remove(peer);
            }
        }
        self.queue_withdrawals(gone.clone());
        gone
    }

    // ── Who can reach me (step B, 2026-10-09) ──

    /// What this server last said our audiences are, if it has said.
    pub fn reach_settings(&self) -> Option<ReachSettings> {
        self.body.reach_settings
    }
    /// Keep what the server says (`reach_settings`): the only source of what the Safety page shows.
    pub fn set_reach_settings(&mut self, settings: ReachSettings) {
        self.body.reach_settings = Some(settings);
    }
    /// The Requests list, oldest first.
    pub fn requests(&self) -> &[ContactRequest] {
        &self.body.requests
    }
    /// File a request: one entry per person (by key), so a repeat moves its time on and keeps the
    /// pass a contact request brought (a later refused DM brings none), and never makes a second
    /// row. Returns true when it is a new entry.
    pub fn add_request(&mut self, req: ContactRequest) -> bool {
        if let Some(have) = self.body.requests.iter_mut().find(|r| r.key == req.key) {
            have.ts = have.ts.max(req.ts);
            if !req.pass.is_empty() {
                have.pass = req.pass;
            }
            return false;
        }
        self.body.requests.push(req);
        true
    }
    /// Take `key`'s request off the list (Accept or Ignore), returning it.
    pub fn remove_request(&mut self, key: &str) -> Option<ContactRequest> {
        let at = self.body.requests.iter().position(|r| r.key == key)?;
        Some(self.body.requests.remove(at))
    }
    // ── The choice for each friend (10n) ──

    /// The choice stored for `peer`, if any (none: the defaults).
    pub fn choice(&self, peer: &str) -> Option<&Choice> {
        self.body.choices.get(peer)
    }
    /// The `may` a pass to `peer` should carry, canonical form: the choice, or the defaults when
    /// there is none or it was cleared (`CLEARED`, 10o O6).
    pub fn intended_may_wire(&self, peer: &str) -> String {
        match self.body.choices.get(peer) {
            // A word this version does not know (a kind that is gone) allows nothing, and is left out: a
            // pass naming one could not be made.
            Some(c) if c.may != CLEARED => {
                let known: Vec<&str> = c.may.split(',').filter(|w| humanity_protocol::pq_crypto::FRIEND_PASS_KINDS.contains(w)).collect();
                if known.is_empty() { super::reach::NO_TICKS_WORD.to_string() } else { known.join(",") }
            }
            _ => super::reach::intended_may_wire(FriendTicks::default()),
        }
    }
    /// `peer`'s ticks in "People I choose" (10c-ii): the choice, or the defaults.
    pub fn ticks(&self, peer: &str) -> FriendTicks {
        FriendTicks::from_may(&self.intended_may_wire(peer))
    }
    /// A choice the person made on THIS device: it always applies, dated `now`, or one millisecond
    /// after the stored choice when this device's clock is behind the device that made that one
    /// (so a click here is never lost to a choice dated in the future). Returns its time, which
    /// its note is signed with.
    pub fn choose(&mut self, peer: &str, may: &str, now: u64) -> u64 {
        let at = self.body.choices.get(peer).map_or(0, |c| c.at.saturating_add(1)).max(now);
        self.body.choices.insert(peer.to_string(), Choice { may: may.to_string(), at });
        at
    }
    /// [`DmStore::choose`] from ticks (the Safety page's three boxes).
    pub fn set_ticks(&mut self, peer: &str, ticks: FriendTicks) -> u64 {
        self.choose(peer, &super::reach::intended_may_wire(ticks), now_ms())
    }
    /// A choice that came from elsewhere, dated `at` (a choice note's signed time, 10n N2, or our
    /// own Unfollow echoed from another device): it replaces the stored one only when it is
    /// newer; at an equal time the larger `may` text (plain string order) wins, so every device
    /// lands on the same choice whatever order the notes came in. An older one changes nothing.
    /// True when it changed the choice.
    pub fn apply_choice(&mut self, peer: &str, may: &str, at: u64) -> bool {
        if let Some(have) = self.body.choices.get(peer) {
            if at < have.at || (at == have.at && may <= have.may.as_str()) {
                return false;
            }
        }
        self.body.choices.insert(peer.to_string(), Choice { may: may.to_string(), at });
        true
    }
    /// Our own Unfollow of `peer`, echoed from another device at `at`: the choice is cleared as of
    /// then (10c-ii, a friendship begun again starts from the defaults), unless a newer choice was
    /// made since. A clear is kept as the empty `may` (`CLEARED`, 10o O6), which any note at the
    /// same time beats, the same on both clients.
    pub fn clear_choice_at(&mut self, peer: &str, at: u64) -> bool {
        self.apply_choice(peer, CLEARED, at)
    }
    /// Our own Unfollow made on THIS device (engine/dm.rs `set_follow`): the choice for `peer` is
    /// cleared, dated as [`DmStore::choose`] dates a click here. Returns its time, which the
    /// Unfollow is signed with.
    pub fn clear_choice_now(&mut self, peer: &str) -> u64 {
        self.choose(peer, CLEARED, now_ms())
    }
    /// Block (10c-ii, 10n N3): the choice for `peer` made up to `until` is cleared as of the block
    /// (`at`), as on the web, so a note older than that read later cannot bring it back, and one made
    /// after the Unblock counts, whenever it is read. `until`: the block's own date once it has been
    /// lifted, no end while it stands. A choice note for them still waiting to go out is dropped with
    /// it (10o O4, the web's rule): sent after the Block, it gave my other devices a choice this one
    /// had cleared, and the devices then fought over their passes. True when anything changed.
    /// (Unfollow clears it as of its own signed time instead: engine/dm.rs `set_follow`,
    /// `clear_choice_at`.)
    pub fn clear_ticks(&mut self, peer: &str, at: u64, until: u64) -> bool {
        let before = self.body.choices_pending.len();
        self.body.choices_pending.retain(|p| p.peer != peer || p.at > until);
        let dropped = self.body.choices_pending.len() != before;
        let kept = self.body.choices.get(peer);
        if kept.is_some_and(|c| c.at > until) {
            return dropped;
        }
        let at = kept.map_or(at, |c| c.at.max(at));
        if kept.is_some_and(|c| c.may == CLEARED && c.at == at) {
            return dropped;
        }
        self.body.choices.insert(peer.to_string(), Choice { may: CLEARED.to_string(), at });
        true
    }
    /// The first time a choice note (by its signature hash, `DmInner::dedupe_key`) is seen here:
    /// true, and it is remembered; every later time: false (10n N2). A note this device sends is
    /// remembered as it goes out, so its echo is not applied again. Only the first 128 bits of the
    /// hash are kept (the web chat keeps the same), newest NOTES_REMEMBERED of them.
    pub fn first_sight_note(&mut self, note_id: &str) -> bool {
        let id = humanity_core::text::prefix(&note_id, 32);
        if self.body.choice_notes_seen.iter().any(|n| n == id) {
            return false;
        }
        self.body.choice_notes_seen.push(id.to_string());
        let over = self.body.choice_notes_seen.len().saturating_sub(NOTES_REMEMBERED);
        self.body.choice_notes_seen.drain(..over);
        true
    }
    /// Keep a choice note made while not connected (N1): one per friend, the newer replacing the
    /// older.
    pub fn queue_choice(&mut self, peer: &str, may: &str, at: u64) {
        self.body.choices_pending.retain(|p| p.peer != peer);
        self.body.choices_pending.push(PendingChoice { peer: peer.to_string(), may: may.to_string(), at });
    }
    /// The choice notes waiting to be sent, oldest first.
    pub fn pending_choices(&self) -> &[PendingChoice] {
        &self.body.choices_pending
    }
    /// Take them to send (the caller queues again any that could not go).
    pub fn take_pending_choices(&mut self) -> Vec<PendingChoice> {
        std::mem::take(&mut self.body.choices_pending)
    }
    /// Keep a follow or an Unfollow whose notice could not go out (N3): one per friend, the last.
    pub fn queue_follow(&mut self, peer: &str, on: bool, at: u64) {
        self.body.follows_pending.retain(|p| p.peer != peer);
        self.body.follows_pending.push(PendingFollow { peer: peer.to_string(), on, at });
    }
    /// A later word about `peer` stands: what still waits for them is void. True when there was one.
    pub fn drop_pending_follow(&mut self, peer: &str) -> bool {
        let before = self.body.follows_pending.len();
        self.body.follows_pending.retain(|p| p.peer != peer);
        self.body.follows_pending.len() != before
    }
    /// Does what I said of `peer` later than `ts` still wait to go? Then an echo from that time is no news.
    pub fn said_later(&self, peer: &str, ts: u64) -> bool {
        self.body.follows_pending.iter().any(|p| p.peer == peer && p.at > ts)
    }
    /// The follows and Unfollows waiting to be sent, oldest first.
    pub fn pending_follows(&self) -> &[PendingFollow] {
        &self.body.follows_pending
    }
    /// Take them to send (the caller queues again any that could not go).
    pub fn take_pending_follows(&mut self) -> Vec<PendingFollow> {
        std::mem::take(&mut self.body.follows_pending)
    }
    /// Who the "People I choose" list shows (10c-ii, sorted by key; the page sorts by name):
    /// everyone holding a pass from us, the spec's "someone I have given a pass", which also takes
    /// in someone we sent a contact request to. Plus every mutual follow, who is owed one: the
    /// pass sweep gives each a pass, and while it cannot yet (no DM key for them, or a pass taken
    /// back at once by an untick made offline) they stay on the list rather than vanishing the
    /// moment their ticks are changed. A mutual follow marked "changed on my other device" (10m
    /// R3) is listed this way too, shown as updating their pass; one marked who is no longer a
    /// mutual follow is not listed (10n N6, the web's rule).
    pub fn people_to_choose(&self) -> Vec<String> {
        let mut out: Vec<String> = self.body.certs_sent.iter().filter(|(_, v)| !v.is_empty()).map(|(k, _)| k.clone()).collect();
        for peer in self.body.following.iter().filter(|p| self.is_follower(p)) {
            if !out.contains(peer) {
                out.push(peer.clone());
            }
        }
        out.sort();
        out
    }

    /// The latest date of anything I gave `peer` that this store knows of: the follow, a pass, a choice, a
    /// building permit (0 for nothing). A block is dated after it (engine/block.rs `block`), or one made
    /// here would leave standing what a device whose clock runs ahead gave them.
    pub fn given_at(&self, peer: &str) -> u64 {
        let passes = self.passes_sent_to(peer).iter().chain(self.passes_unanswered_to(peer)).map(|p| p.at);
        let permits = self.permits_given().iter().filter(|p| p.to == peer).map(|p| p.at);
        let choice = self.choice(peer).map(|c| c.at);
        passes.chain(permits).chain(choice).max().unwrap_or(0).max(self.befriended_at(peer))
    }
    /// Everyone this store keeps something for that Block takes back (engine/block.rs
    /// `enforce_on_store`): people followed, given a pass, a building permit or a choice, waiting in
    /// Requests, or with a note about a file still waiting to go to them.
    pub fn people(&self) -> HashSet<String> {
        let b = &self.body;
        let chosen = b.choices.iter().filter(|(_, c)| c.may != CLEARED).map(|(key, _)| key);
        b.following
            .iter()
            .chain(b.certs_sent.keys())
            .chain(b.passes_unanswered.keys())
            .chain(b.permits_given.iter().filter(|g| g.state.may_stand()).map(|g| &g.to))
            .chain(chosen)
            .chain(b.choices_pending.iter().map(|p| &p.peer))
            .chain(b.follows_pending.iter().map(|p| &p.peer))
            .chain(b.requests.iter().map(|r| &r.key))
            .chain(b.file_offers.iter().filter(|r| !r.unsaid.is_empty()).map(|r| &r.peer))
            .cloned()
            .collect()
    }
    /// The friends owed a pass (10n N4): every mutual follow, and everyone holding a pass from us,
    /// who holds no pass carrying the choice for them. The pass sweep sends each one (unless one
    /// is on its way, or this device leaves them alone, engine/dm.rs `left_alone`). Covers a first
    /// pass, one the server refused, and a choice changed whose pass could not go out yet.
    pub fn owed_passes(&self) -> Vec<String> {
        let friends = self.body.following.iter().filter(|p| self.is_follower(p));
        let holders = self.body.certs_sent.iter().filter(|(_, v)| !v.is_empty()).map(|(k, _)| k);
        let mut out: Vec<String> = friends
            .chain(holders)
            .filter(|p| {
                let want = self.intended_may_wire(p);
                !self.passes_sent_to(p).iter().any(|x| x.may == want)
            })
            .cloned()
            .collect();
        out.sort();
        out.dedup();
        out
    }
    /// The "show as a request" rule (10c) for a DM from `from`: does our message setting (as
    /// this server last said it, or the safe defaults) let them through? `shares_group` is
    /// whether they are in a P2P group with us.
    pub fn admits_dm_from(&self, from: &str, shares_group: bool) -> bool {
        self.admits_from(super::reach::ReachKind::Message, from, shares_group)
    }
    /// Would our own "who can reach me" setting for `kind` (as this server last said it, or the
    /// safe defaults) let `from` reach us? The relay's rule, applied by this app to what arrives
    /// (a DM's text, a call's ring), so a server that let something through by mistake gains
    /// nothing. `shares_group`: they are in a P2P group with us.
    pub fn admits_from(&self, kind: super::reach::ReachKind, from: &str, shares_group: bool) -> bool {
        let passes = self.passes_held_by(from);
        let rel = super::reach::Relation { is_me: from == self.me, passes: &passes, shares_group };
        super::reach::admits(self.body.reach_settings.unwrap_or_default().get(kind), kind, &rel)
    }
    /// The passes `peer` may hold from us: the ones on record and the ones sent whose answer never
    /// came (10l), either of which the relay honours if it stored it. So a friend whose pass went
    /// unanswered is not treated as a stranger here while the relay lets them through (the web
    /// chat's `passMayHeld`).
    pub fn passes_held_by(&self, peer: &str) -> Vec<SentPass> {
        self.passes_sent_to(peer).iter().chain(self.passes_unanswered_to(peer)).cloned().collect()
    }

    // ── Reports about my groups (10j) ──

    /// Keep a report until its check: false when this report (by its id) is already waiting or
    /// kept, so a mailbox that hands it over again changes nothing.
    pub fn add_pending_group_report(&mut self, p: super::group_report::PendingReport) -> bool {
        if self.body.group_reports_pending.iter().any(|x| x.id == p.id) || self.body.group_reports.iter().any(|x| x.id == p.id) {
            return false;
        }
        self.body.group_reports_pending.push(p);
        true
    }
    /// The reports waiting for their check.
    pub fn pending_group_reports(&self) -> &[super::group_report::PendingReport] {
        &self.body.group_reports_pending
    }
    /// A check finished: the report leaves the waiting list and, when it was kept, joins the
    /// kept ones. True when a report was kept now (the caller says so once).
    pub fn settle_group_report(&mut self, id: &str, kept: Option<super::group_report::KeptReport>) -> bool {
        self.body.group_reports_pending.retain(|p| p.id != id);
        match kept {
            Some(k) if !self.body.group_reports.iter().any(|x| x.id == k.id) => {
                self.body.group_reports.push(k);
                true
            }
            _ => false,
        }
    }
    /// Every kept report, newest first.
    pub fn group_reports(&self) -> Vec<&super::group_report::KeptReport> {
        let mut out: Vec<&super::group_report::KeptReport> = self.body.group_reports.iter().collect();
        out.sort_by(|a, b| b.ts.cmp(&a.ts));
        out
    }
    /// One kept report.
    pub fn group_report(&self, id: &str) -> Option<&super::group_report::KeptReport> {
        self.body.group_reports.iter().find(|r| r.id == id)
    }
    /// Dismiss: the report is gone from this device. True when there was one.
    pub fn remove_group_report(&mut self, id: &str) -> bool {
        let before = self.body.group_reports.len();
        self.body.group_reports.retain(|r| r.id != id);
        self.body.group_reports.len() != before
    }
    /// Mark that the person reported was removed from the group.
    pub fn set_group_report_removed(&mut self, id: &str) -> bool {
        match self.body.group_reports.iter_mut().find(|r| r.id == id) {
            Some(r) => {
                r.removed = true;
                true
            }
            None => false,
        }
    }
    /// How many kept reports are about this group (the count on it in the group list).
    pub fn group_report_count(&self, group_id: &str) -> usize {
        super::group_report::count(&self.body.group_reports, group_id)
    }

    // ── The scratch pad (10m R10) ──

    /// Keep a scratch pad note. Past SCRATCHPAD_KEPT the oldest go.
    pub fn add_scratch_note(&mut self, note: ScratchNote) {
        self.body.scratchpad.push(note);
        let over = self.body.scratchpad.len().saturating_sub(SCRATCHPAD_KEPT);
        self.body.scratchpad.drain(..over);
        self.version = next_version();
    }
    /// The scratch pad's notes, oldest first.
    pub fn scratch_notes(&self) -> &[ScratchNote] {
        &self.body.scratchpad
    }

    // ── Household permits (ship homes 5b, 2026-10-12) ──

    /// The permits friends gave me on this server.
    pub fn permits_held(&self) -> &[super::household::HeldPermit] {
        &self.body.permits_held
    }
    /// Keep a permit that arrived and checked out (`household::judge_arrival`): one per (giver,
    /// plot), the one given later winning (`household::keep_held`). The caller saves.
    pub fn keep_permit(&mut self, h: super::household::HeldPermit) -> super::household::Kept {
        super::household::keep_held(&mut self.body.permits_held, h)
    }
    /// Forget the permits `from` gave me (they unfollowed or took them back); returns how many.
    pub fn forget_permits_from(&mut self, from: &str) -> usize {
        let before = self.body.permits_held.len();
        self.body.permits_held.retain(|h| !h.from.eq_ignore_ascii_case(from));
        before - self.body.permits_held.len()
    }
    /// The permits I gave on this server.
    pub fn permits_given(&self) -> &[super::household::GivenPermit] {
        &self.body.permits_given
    }
    /// Whom I opened my home on this server to, by my own choice on this computer.
    pub fn home_open_to(&self) -> humanity_core::build_permission::HomeGuests {
        self.body.home_open_to
    }
    /// I chose it. Written at once.
    pub fn open_home_to(&mut self, who: humanity_core::build_permission::HomeGuests) {
        self.body.home_open_to = who;
        self.save();
    }
    /// Record a permit I gave (or its echo from my other device), one row per serial
    /// (`household::record_given`); one dropped past the cap that may still stand joins the
    /// withdrawals waiting for the relay. True when the row is new. The caller saves.
    pub fn record_given(&mut self, g: super::household::GivenPermit, now_s: u64) -> bool {
        let (new, gone) = super::household::record_given(&mut self.body.permits_given, g, now_s);
        self.queue_withdrawals(gone);
        new
    }
    /// Set the given row with `serial` to `state` (`household::set_given_state`: a permit taken
    /// back stays taken back). The caller saves.
    pub fn set_given_state(&mut self, serial: &str, state: super::household::GivenState) -> bool {
        super::household::set_given_state(&mut self.body.permits_given, serial, state)
    }
    /// Take back every permit given to `to` that might stand and that `keep` does not keep
    /// (`household::take_back`): each row says taken back, and each serial joins the withdrawals
    /// waiting for the relay (`cert_revoke`, resent until `cert_revoked`, as for passes). Returns
    /// the serials. The caller saves and sends.
    pub fn take_back_permits(&mut self, to: &str, keep: impl Fn(&super::household::GivenPermit) -> bool) -> Vec<String> {
        let serials = super::household::take_back(&mut self.body.permits_given, to, keep);
        self.queue_withdrawals(serials.clone());
        serials
    }
    /// Drop permits, held and given, that ended more than `ended_kept_days` days before `now_s`
    /// (`household::prune`). True when any went. The caller saves.
    pub fn prune_permits(&mut self, now_s: u64, ended_kept_days: u64) -> bool {
        let before = self.body.permits_held.len() + self.body.permits_given.len();
        super::household::prune(&mut self.body.permits_held, &mut self.body.permits_given, now_s, ended_kept_days);
        self.body.permits_held.len() + self.body.permits_given.len() != before
    }

    /// For tests elsewhere in the crate: remove this store's file from disk.
    #[cfg(test)]
    pub(crate) fn remove_file_for_test(&self) {
        let _ = std::fs::remove_file(&self.path);
    }

    /// Delete one whole conversation locally (the server holds nothing to
    /// delete beyond the TTL window; dm_purge covers that separately).
    pub fn delete_conversation(&mut self, peer: &str) {
        if let Some(msgs) = self.body.conversations.remove(peer) {
            for m in msgs {
                self.seen.remove(&m.dedupe);
            }
        }
        self.body.last_read.remove(peer);
        // What waited to go to them goes nowhere now.
        self.body.outbox.retain(|e| e.peer != peer);
        let gone = format!("{peer}\n");
        self.body.not_sent.retain(|k, _| !k.starts_with(&gone));
        self.version = next_version();
    }

    /// The direct messages waiting for the server, oldest first (the outbox).
    pub fn outbox(&self) -> &[OutboxDm] {
        &self.body.outbox
    }

    /// Keep a direct message for the server, after those already waiting (the caller saves).
    pub fn keep_outgoing(&mut self, e: OutboxDm) {
        self.body.outbox.push(e);
    }

    /// The waiting message `reference` names, taken off the outbox (the server answered for it).
    pub fn take_outgoing(&mut self, reference: &str) -> Option<OutboxDm> {
        let at = self.body.outbox.iter().position(|e| e.reference == reference)?;
        Some(self.body.outbox.remove(at))
    }

    /// Is my message to `peer` at `ts` still waiting for the server?
    pub fn waiting_to_send(&self, peer: &str, ts: u64) -> bool {
        self.body.outbox.iter().any(|e| e.peer == peer && e.ts == ts)
    }

    /// The server refused my message to `peer` at `ts`, for `reason` (the caller saves).
    pub fn mark_not_sent(&mut self, peer: &str, ts: u64, reason: &str) {
        self.body.not_sent.insert(outbox_key(peer, ts), reason.to_string());
    }

    /// Why the server refused my message to `peer` at `ts`, if it did.
    pub fn not_sent_reason(&self, peer: &str, ts: u64) -> Option<&str> {
        self.body.not_sent.get(&outbox_key(peer, ts)).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::dm_pq;
    use humanity_protocol::pq_crypto;

    /// The test identity as the app holds it: the key holder (src/net/keys.rs) and its public key.
    fn identity(seed_byte: u8) -> (crate::net::keys::IdentityKeys, String) {
        let (seed, key) = identity_bytes(seed_byte);
        (crate::net::keys::IdentityKeys::from_seed(&seed).expect("32 bytes"), key)
    }
    fn identity_bytes(seed_byte: u8) -> (Vec<u8>, String) {
        let seed = vec![seed_byte; 32];
        let dil_seed = pq_crypto::derive_dilithium_seed(&seed);
        let hex = hex::encode(pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key());
        (seed, hex)
    }

    fn temp_server() -> String {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("wss://test-{nanos}.example")
    }

    #[test]
    fn roundtrip_persist_and_reload_encrypted() {
        let (alice_seed, alice_hex) = identity(31);
        let (_bob_seed, bob_hex) = identity(32);
        let server = temp_server();
        let inner_json =
            dm_pq::build_signed_inner(&alice_seed, &alice_hex, &bob_hex, 100, "persist me").unwrap();
        let inner = dm_pq::parse_verify_inner(&inner_json).unwrap();

        let mut store = DmStore::load(&alice_seed, &alice_hex, &server);
        assert!(store.insert(&inner));
        assert!(!store.insert(&inner), "duplicate must be rejected");
        store.set_high_water(7);
        store.save();

        // Reload with the right seed: everything is back.
        let store2 = DmStore::load(&alice_seed, &alice_hex, &server);
        assert_eq!(store2.high_water(), 7);
        assert_eq!(store2.conversation(&bob_hex).len(), 1);
        assert_eq!(store2.conversation(&bob_hex)[0].text, "persist me");

        // The file on disk is ciphertext — the plaintext never appears.
        let raw = std::fs::read(&store2.path).unwrap();
        let needle = b"persist me";
        assert!(
            !raw.windows(needle.len()).any(|w| w == needle),
            "store file must not contain plaintext"
        );

        // A different seed cannot read it (fresh empty store, no crash).
        let (eve_seed, _) = identity(33);
        let store3 = DmStore::load(&eve_seed, &alice_hex, &server);
        assert_eq!(store3.conversation(&bob_hex).len(), 0);

        let _ = std::fs::remove_file(&store2.path);
    }

    /// Write `json` as the store's body, encrypted as `save` does (to stand in for a store an
    /// older version of the app wrote).
    fn write_body(store: &DmStore, json: &serde_json::Value) {
        let cipher = Aes256Gcm::new((&store.key).into());
        let nonce = Nonce::<Aes256Gcm>::generate();
        let ct = cipher.encrypt(&nonce, json.to_string().as_bytes()).unwrap();
        let mut out = nonce.as_slice().to_vec();
        out.extend_from_slice(&ct);
        std::fs::create_dir_all(store.path.parent().unwrap()).unwrap();
        std::fs::write(&store.path, out).unwrap();
    }

    /// A HISTORY WRITTEN BEFORE A LIBRARY UPGRADE STILL OPENS AFTER IT (2026-12-06, before aes-gcm
    /// 0.10 moved to 0.11): a frozen store file for the frozen identity ([7;32]), nonce 10..1b ||
    /// AES-256-GCM under BLAKE3 `derive_key("hum/dm-store/v1", seed)`, made independently with
    /// Node's crypto (OpenSSL's AES-256-GCM, the key from the vendored noble BLAKE3), loads with its
    /// message. A person's message history lives only here.
    ///
    /// Seen green on aes-gcm 0.10.3 before the upgrade.
    #[test]
    fn a_frozen_store_file_opens_with_its_history() {
        let seed = [7u8; 32];
        let server = temp_server();
        let empty = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "me", &server);
        std::fs::create_dir_all(empty.path.parent().unwrap()).unwrap();
        std::fs::write(&empty.path, hex::decode("101112131415161718191a1b4df9a84e3ebc2d75bb38357bbb64e9563332eab480c00f149a305b6c8bd7a7fa56134718104973a4214e18ef934eb79d846c45b7e560da042984d982db6f4df2f534d2bff01a8ff0a31f47f47e56b655c618b8afe70662cb8efde64bd386a9bf9cb8dd6d4727a7240122c635c8f972f58f3951eefcba90996591dc53f88a8c351a28ef19f0d771e154f471057a03dadf7d04b02e95cc53e9f290cdfe").unwrap()).unwrap();
        let store = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "me", &server);
        assert_eq!(store.high_water(), 9);
        let msgs = store.conversation("bob");
        assert_eq!(msgs.len(), 1, "the frozen history opens");
        assert_eq!((msgs[0].from.as_str(), msgs[0].ts, msgs[0].text.as_str()), ("bob", 100, "sealed before the upgrade"));
        let _ = std::fs::remove_file(&store.path);
    }

    /// FRIENDSHIP PASSES v2 (2026-10-09). A store written in the v1 days loads with its history
    /// and follows intact, and with its v1 certificates gone (no relay accepts them now), so
    /// every mutual follow is listed for a new pass. Passes given are recorded by serial;
    /// withdrawing moves the serials to the waiting list until the relay confirms each; a new
    /// server identity voids every pass and waiting withdrawal.
    /// Seen red 2026-10-09 with the `rename = "passes_from"` taken off `certs_from`: "the v1
    /// certificate is not read", left `Some("djEtY2VydA==")`.
    /// v3 (2026-11-21): a store written in the v2 days (its passes named the server's did:hum)
    /// loads with those passes and records gone too, so both friends are owed v3 passes, while a
    /// withdrawal still waiting goes out. Seen red with `certs_sent` still renamed
    /// "passes_sent": "both friends get a new pass", left `["ben"]`, right `["ann", "ben"]`.
    #[test]
    fn passes_v2_replace_v1_records_and_track_withdrawals() {
        let (seed, me) = identity(51);
        let server = temp_server();
        let store = DmStore::load(&seed, &me, &server);
        write_body(&store, &serde_json::json!({
            "high_water": 9, "conversations": {}, "last_read": {},
            "following": ["ann", "ben", "cy"], "followers": ["ann", "ben"],
            "certs_from": { "ann": "djEtY2VydA==" }, "certs_sent": ["ann", "ben"],
            "passes_from": { "ben": "{\"v\":2}" },
            "passes_sent": { "ann": [{ "serial": "a2", "may": "give,invite,message,voice_message" }] },
            "passes_unanswered": { "ben": [{ "serial": "b2", "may": "message" }] },
            "withdrawals_pending": ["c2"],
        }));
        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.high_water(), 9, "the rest of the store loads");
        assert!(store.is_friend("ann") && store.is_friend("ben") && !store.is_friend("cy"));
        assert_eq!(store.cert_for("ann"), None, "the v1 certificate is not read");
        assert_eq!(store.cert_for("ben"), None, "the v2 pass is not read");
        assert!(store.passes_unanswered_to("ben").is_empty(), "nor a v2 pass on its way");
        assert_eq!(store.friends_without_pass(), vec!["ann".to_string(), "ben".to_string()], "both friends get a new pass");
        assert_eq!(store.pending_withdrawals(), &["c2".to_string()], "a waiting withdrawal still goes out");
        assert_eq!(store.pass_server(), None);
        store.withdrawal_confirmed("c2");

        assert!(store.set_pass_server("did:hum:one"));
        assert!(!store.set_pass_server("did:hum:one"), "the same server again changes nothing");
        let p = |s: &str| SentPass { serial: s.into(), may: "give,invite,message,voice_message".into(), at: 0 };
        store.record_pass_sent("ann", p("aa"));
        store.record_pass_sent("ann", p("aa"));
        store.record_pass_sent("ann", p("ab"));
        store.store_cert_from("ann", "{\"v\":2}");
        assert_eq!(store.passes_sent_to("ann").len(), 2, "recorded once per serial");
        assert_eq!(store.friends_without_pass(), vec!["ben".to_string()]);
        store.save();
        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.passes_sent_to("ann").len(), 2, "kept across a restart");
        assert_eq!(store.pass_server(), Some("did:hum:one"));

        assert_eq!(store.withdraw_passes_to("ann"), vec!["aa".to_string(), "ab".to_string()]);
        assert!(!store.cert_sent_to("ann"));
        assert_eq!(store.pending_withdrawals(), ["aa".to_string(), "ab".to_string()]);
        store.withdrawal_confirmed("aa");
        assert_eq!(store.pending_withdrawals(), ["ab".to_string()], "confirmed ones stop");

        store.record_pass_sent("ben", p("bb"));
        assert!(store.set_pass_server("did:hum:two"), "a new server identity");
        assert!(store.passes_sent_to("ben").is_empty() && store.cert_for("ann").is_none() && store.pending_withdrawals().is_empty(), "voids every pass");
        assert_eq!(store.friends_without_pass(), vec!["ann".to_string(), "ben".to_string()]);
        let _ = std::fs::remove_file(&store.path);
    }

    /// A given permit row, for the household tests below.
    fn given_row(to: &str, serial: &str, state: crate::net::household::GivenState) -> crate::net::household::GivenPermit {
        crate::net::household::GivenPermit { to: to.into(), plot: "r0-30-0".into(), may: humanity_core::build_permission::PermitMay::Build, serial: serial.into(), expiry: 1_900_000_000, at: 7, state }
    }

    /// HOUSEHOLD PERMITS ARE KEPT PER SERVER (ship homes 5b, plan section 3.2). A permit Ada gave
    /// me and one I gave Bo are kept in this server's store across a restart, the given row's
    /// state included; another server's store holds neither; the same server identity again
    /// changes nothing; and a new server identity drops both, as it drops the passes, because
    /// each names the old identity.
    /// Seen red 2026-10-12 with `set_pass_server` not clearing them: "a new server identity
    /// drops the permits held" failed, left 1, right 0.
    #[test]
    fn permits_are_kept_per_server_and_a_new_server_identity_drops_them() {
        use crate::net::household::{GivenState, HeldPermit, Kept};
        let (seed, me) = identity(71);
        let server = temp_server();
        let mut store = DmStore::load(&seed, &me, &server);
        assert!(store.set_pass_server("did:hum:one"));
        let permit = humanity_core::build_permission::Permit {
            issuer: "ada".into(),
            aud: "relay.example".into(),
            plot: "r0-32-0".into(),
            grantee: "did:hum:me".into(),
            may: humanity_core::build_permission::PermitMay::ComeIn,
            serial: "00112233445566778899aabbccddeeff".into(),
            expiry: 1_900_000_000,
            sig: "c2ln".into(),
        };
        let held = HeldPermit { from: "ada".into(), permit, at: 5 };
        assert_eq!(store.keep_permit(held.clone()), Kept::New);
        assert!(store.record_given(given_row("bo", "ffeeddccbbaa99887766554433221100", GivenState::Taken), 1_800_000_000));
        store.save();

        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.permits_held(), [held.clone()], "kept across a restart");
        assert_eq!(store.permits_given(), [given_row("bo", "ffeeddccbbaa99887766554433221100", GivenState::Taken)], "with its state");
        let elsewhere = DmStore::load(&seed, &me, &temp_server());
        assert!(elsewhere.permits_held().is_empty() && elsewhere.permits_given().is_empty(), "another server's store holds none");
        assert!(!store.set_pass_server("did:hum:one"));
        assert_eq!(store.permits_held().len(), 1, "the same server identity again changes nothing");
        assert!(store.set_pass_server("did:hum:two"));
        assert_eq!(store.permits_held().len(), 0, "a new server identity drops the permits held");
        assert_eq!(store.permits_given().len(), 0, "and the permits given");
        let _ = std::fs::remove_file(&store.path);
    }

    /// TAKING A PERMIT BACK WAITS FOR THE RELAY, AS A PASS'S WITHDRAWAL DOES (amendment A1). Taking
    /// back the permits I gave Bo marks both rows taken back (the one still on its way too: it
    /// may reach him) and puts both serials among the withdrawals resent until the relay confirms
    /// each (`cert_revoked`). A confirmation stops one. The relay's confirmation of a permit
    /// another of my devices took back (its serial not waiting here) marks that row taken back
    /// here too, and marks nobody "changed on my other device" (that is for passes).
    /// Seen red 2026-10-12 with `take_back_permits` not queueing the serials: "both wait for the
    /// relay", left `[]`, right `["aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    /// "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"]`.
    #[test]
    fn taking_a_permit_back_waits_for_the_relay_like_a_pass() {
        use crate::net::household::GivenState;
        let (seed, me) = identity(72);
        let mut store = DmStore::load(&seed, &me, &temp_server());
        let (a, b, c) = ("aa".repeat(16), "bb".repeat(16), "cc".repeat(16));
        store.record_given(given_row("bo", &a, GivenState::Taken), 1_800_000_000);
        store.record_given(given_row("bo", &b, GivenState::OnItsWay { reference: "r".into() }), 1_800_000_000);
        store.record_given(given_row("cy", &c, GivenState::Taken), 1_800_000_000);
        assert_eq!(store.take_back_permits("bo", |_| false), vec![a.clone(), b.clone()]);
        assert_eq!(store.pending_withdrawals(), [a.clone(), b.clone()], "both wait for the relay");
        let state = |s: &DmStore, serial: &str| s.permits_given().iter().find(|g| g.serial == serial).map(|g| g.state.clone());
        assert_eq!((state(&store, &a), state(&store, &b)), (Some(GivenState::TakenBack), Some(GivenState::TakenBack)));
        assert_eq!(store.withdrawal_confirmed(&a), None);
        assert_eq!(store.pending_withdrawals(), [b.clone()], "a confirmed one stops");
        assert_eq!(store.withdrawal_confirmed(&c), None, "taken back on my other device: no pass is involved");
        assert_eq!(state(&store, &c), Some(GivenState::TakenBack), "and it says so here");
        assert!(!store.changed_elsewhere("cy"));
        store.remove_file_for_test();
    }

    /// "People I choose" (10c-ii) with the choice of 10n: a friend's choice is kept with its time
    /// across a restart; a friend with no choice has the defaults; a friend holding no pass that
    /// carries the choice is owed one (Ben's default pass does not carry his choice); the list
    /// shows everyone holding a pass from us and every mutual follow, once each; clearing (Unfollow,
    /// Block) clears it with its own time (to the defaults; stored as the empty may since 10o O6), so
    /// an older choice read later cannot come back.
    /// A store written with 10c-ii's `friend_ticks` map, or step B's `may_call` set, loads, and
    /// neither is read (no migration).
    /// Seen red 2026-10-10 with `choices` marked `#[serde(skip)]` (kept in memory, never saved):
    /// "kept across a restart" failed (Ben read back as the defaults); and with `clear_ticks`
    /// removing the entry instead of dating the defaults: "an older choice cannot come back
    /// after clearing" failed.
    #[test]
    fn the_choice_is_kept_and_the_old_ticks_are_not_read() {
        let (seed, me) = identity(61);
        let server = temp_server();
        let store = DmStore::load(&seed, &me, &server);
        write_body(&store, &serde_json::json!({
            "high_water": 3, "conversations": {}, "last_read": {},
            "following": ["ann", "ben"], "followers": ["ann", "ben"], "may_call": ["ann"],
            "friend_ticks": { "ann": { "message": false, "call": true, "give": false } },
        }));
        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.high_water(), 3, "a store with the old fields loads");
        assert_eq!(store.ticks("ann"), FriendTicks::default(), "the old may_call set and friend_ticks map are not read");
        assert_eq!(store.choice("ann"), None);

        let chosen = FriendTicks { message: false, call: true, give: true };
        let at = store.set_ticks("ben", chosen);
        let default_may = super::super::reach::intended_may_wire(FriendTicks::default());
        store.record_pass_sent("ann", SentPass { serial: "aa".repeat(16), may: default_may.clone(), at: 0 });
        store.record_pass_sent("ben", SentPass { serial: "bb".repeat(16), may: default_may, at: 0 });
        assert_eq!(store.owed_passes(), vec!["ben".to_string()], "Ben's pass does not carry his choice yet");

        // The list: everyone holding a pass from us (Cy, sent one with a contact request) and
        // every mutual follow (Eve, whose pass has not gone out yet); not someone we only follow.
        store.record_pass_sent("cy", SentPass { serial: "cc".repeat(16), may: "give,invite,message,voice_message".into(), at: 0 });
        for (peer, follows_us) in [("dee", false), ("eve", true)] {
            store.set_following(peer, true);
            store.set_follower(peer, follows_us);
        }
        assert_eq!(store.people_to_choose(), ["ann", "ben", "cy", "eve"], "pass holders and mutual follows, once each");
        assert_eq!(store.owed_passes(), ["ben", "eve"], "and those holding none carrying their choice are owed one");
        store.save();

        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.ticks("ben"), chosen, "kept across a restart");
        assert_eq!(store.choice("ben").map(|c| c.at), Some(at), "with its time");
        assert_eq!(store.intended_may_wire("ben"), "call,give");
        let now = at + 1; // later than the choice, however fast this runs
        assert!(store.clear_ticks("ben", now, u64::MAX), "clearing gives the defaults");
        assert!(!store.clear_ticks("ben", now, u64::MAX), "once");
        assert_eq!(store.ticks("ben"), FriendTicks::default(), "back to the defaults");
        assert!(!store.owed_passes().contains(&"ben".to_string()), "and Ben's default pass carries the choice again");
        assert!(!store.apply_choice("ben", "call,give", at), "an older choice cannot come back after clearing");
        let _ = std::fs::remove_file(&store.path);
    }

    /// 10n N2 on the store: a choice from elsewhere replaces the stored one only when it is newer;
    /// at an equal time the larger `may` text wins, whichever order the two came in; an older one
    /// changes nothing. A choice made here always applies, dated after the stored one even when
    /// that one is dated in the future. Each note is applied once by its signature hash. Notes made
    /// offline wait, one per friend (the newer replacing the older), as do Unfollows, across a
    /// restart.
    /// Seen red 2026-10-10 two ways: with `apply_choice` comparing `at` with `<=` both ways (no
    /// tie-break), "at an equal time the larger may wins, in either order" failed; and with
    /// `queue_choice` not replacing: "one per friend, the newer replacing the older" failed.
    #[test]
    fn a_newer_choice_wins_and_notes_apply_once() {
        let (seed, me) = identity(62);
        let server = temp_server();
        let mut store = DmStore::load(&seed, &me, &server);
        assert!(store.apply_choice("ab", "give", 100), "a first choice applies");
        assert!(!store.apply_choice("ab", "call,give", 99), "an older one changes nothing");
        assert!(store.apply_choice("ab", "call,give", 101), "a newer one replaces it");
        assert_eq!(store.intended_may_wire("ab"), "call,give");
        for (first, second) in [("invite", "message"), ("message", "invite")] {
            let mut s = DmStore::load(&seed, &me, &temp_server());
            s.apply_choice("cd", first, 200);
            s.apply_choice("cd", second, 200);
            assert_eq!(s.intended_may_wire("cd"), "message", "at an equal time the larger may wins, in either order ({first} first)");
        }

        store.apply_choice("ef", "give", u64::MAX - 5);
        let at = store.choose("ef", "invite", now_ms());
        assert_eq!((store.intended_may_wire("ef"), at), ("invite".to_string(), u64::MAX - 4), "a choice made here always applies");

        assert!(store.first_sight_note("note-1"), "a note is applied the first time");
        assert!(!store.first_sight_note("note-1"), "and never again");

        store.queue_choice("ab", "give", 300);
        store.queue_choice("cd", "invite", 310);
        store.queue_choice("ab", "invite", 320);
        assert_eq!(
            store.pending_choices(),
            [PendingChoice { peer: "cd".into(), may: "invite".into(), at: 310 }, PendingChoice { peer: "ab".into(), may: "invite".into(), at: 320 }],
            "one per friend, the newer replacing the older"
        );
        store.queue_follow("ab", true, 390);
        store.queue_follow("ab", false, 400);
        store.queue_follow("cd", false, 410);
        assert!(store.said_later("ab", 399) && !store.said_later("ab", 400) && !store.said_later("ef", 0), "what I said later still waits");
        assert!(store.drop_pending_follow("cd") && !store.drop_pending_follow("cd"), "a later word voids what waits");
        store.save();
        let mut store = DmStore::load(&seed, &me, &server);
        assert_eq!(store.pending_choices().len(), 2, "kept across a restart");
        assert_eq!(store.pending_follows(), [PendingFollow { peer: "ab".into(), on: false, at: 400 }], "the last word alone");
        assert!(!store.first_sight_note("note-1"), "and the notes already applied");
        assert_eq!(store.take_pending_choices().len(), 2);
        assert!(store.pending_choices().is_empty());
        let _ = std::fs::remove_file(&store.path);
    }

    /// 10o O6: A CLEARED CHOICE IS THE EMPTY `may` (the web's `''`, the smallest text), stored and
    /// compared as such, so at an exactly equal time every note beats a clear, and a clear never
    /// beats a note, the same way on both clients. It still gives, and draws, the defaults. Block's
    /// clear (`clear_ticks`) is the same, once, and drops a choice note for them still waiting to go
    /// out (10o O4). "call,give" is the test's note because it sorts below the defaults' text,
    /// which is what the desktop stored for a clear before.
    /// Seen red 2026-10-10 two ways: with `clear_choice_at` storing the defaults' text again (the
    /// old desktop rule), "kept as the empty may, with its time" failed (left
    /// "give,invite,message,voice_message"); and with `clear_ticks` leaving the waiting note in
    /// place, "and drops the note waiting for them, only theirs" failed (left ["dee", "eve"]).
    #[test]
    fn a_cleared_choice_is_the_empty_may() {
        let (seed, me) = identity(63);
        let mut store = DmStore::load(&seed, &me, &temp_server());
        let t = 1_760_000_000_000;
        let defaults = super::super::reach::intended_may_wire(FriendTicks::default());
        assert!("call,give" < defaults.as_str(), "the note this test needs");

        store.apply_choice("ben", "give", t);
        assert!(store.clear_choice_at("ben", t + 5), "an Unfollow at t+5 clears it");
        assert_eq!(store.choice("ben").map(|c| (c.may.as_str(), c.at)), Some((CLEARED, t + 5)), "kept as the empty may, with its time");
        assert_eq!((store.ticks("ben"), store.intended_may_wire("ben")), (FriendTicks::default(), defaults.clone()), "drawn and given as the defaults");
        assert!(store.apply_choice("ben", "call,give", t + 5), "a note at exactly the clear's time beats it");
        assert!(store.apply_choice("cy", "call,give", t) && !store.clear_choice_at("cy", t), "and a clear at a note's own time does not beat the note");

        store.queue_choice("dee", "call,give", t);
        store.queue_choice("eve", "give", t);
        assert!(store.clear_ticks("dee", t + 1, u64::MAX), "Block clears the choice");
        assert_eq!(store.choice("dee").map(|c| (c.may.as_str(), c.at)), Some((CLEARED, t + 1)), "as of the block");
        assert_eq!(store.pending_choices().iter().map(|p| p.peer.as_str()).collect::<Vec<_>>(), ["eve"], "and drops the note waiting for them, only theirs");
        assert!(!store.clear_ticks("dee", t + 1, u64::MAX), "once");
        store.apply_choice("dee", "give", t + 9);
        assert!(store.clear_ticks("dee", t + 1, u64::MAX), "whatever its time");
        assert_eq!(store.choice("dee").map(|c| (c.may.as_str(), c.at)), Some((CLEARED, t + 9)));
        let _ = std::fs::remove_file(&store.path);
    }

    /// THE SCRATCH PAD'S NOTES (10m R10): kept in order with their reply quotes across a restart,
    /// the newest SCRATCHPAD_KEPT of them; a store from before them loads with none.
    /// Seen red 2026-10-10 with `add_scratch_note` keeping every note (the drain line taken out):
    /// "the newest 500 are kept" failed (left 502).
    #[test]
    fn scratch_notes_are_kept_newest_500() {
        let (seed, me) = identity(71);
        let server = temp_server();
        let mut store = DmStore::load(&seed, &me, &server);
        assert!(store.scratch_notes().is_empty(), "a store from before notes has none");
        let quote = NoteReply { sender_key: me.clone(), sender_name: "Me".into(), preview: "the list".into(), timestamp_ms: 1 };
        for i in 0..(SCRATCHPAD_KEPT as u64 + 2) {
            store.add_scratch_note(ScratchNote { ts: i, text: format!("note {i}"), reply: (i == 9).then(|| quote.clone()) });
        }
        store.save();
        let store = DmStore::load(&seed, &me, &server);
        let notes = store.scratch_notes();
        assert_eq!(notes.len(), SCRATCHPAD_KEPT, "the newest 500 are kept");
        assert_eq!((notes[0].text.as_str(), notes.last().map(|n| n.ts)), ("note 2", Some(SCRATCHPAD_KEPT as u64 + 1)), "the oldest go, in order");
        assert_eq!(notes[7].reply.as_ref(), Some(&quote), "with its reply quote, across a restart");
        let _ = std::fs::remove_file(&store.path);
    }

    #[test]
    fn unread_tracks_peer_messages_only() {
        let (alice_seed, alice_hex) = identity(41);
        let (bob_seed, bob_hex) = identity(42);
        let server = temp_server();
        let mut store = DmStore::load(&alice_seed, &alice_hex, &server);

        // Alice's own outgoing message never counts as unread.
        let mine = dm_pq::parse_verify_inner(
            &dm_pq::build_signed_inner(&alice_seed, &alice_hex, &bob_hex, 10, "sent").unwrap(),
        )
        .unwrap();
        store.insert(&mine);
        assert!(!store.has_unread(&bob_hex));

        // Bob's incoming message does, until marked read.
        let theirs = dm_pq::parse_verify_inner(
            &dm_pq::build_signed_inner(&bob_seed, &bob_hex, &alice_hex, 20, "reply").unwrap(),
        )
        .unwrap();
        store.insert(&theirs);
        assert!(store.has_unread(&bob_hex));
        store.mark_read(&bob_hex, 20);
        assert!(!store.has_unread(&bob_hex));

        let convs = store.conversations();
        assert_eq!(convs.len(), 1);
        assert_eq!(convs[0].last_text, "reply");
        assert!(!convs[0].last_from_me);
        let _ = std::fs::remove_file(&store.path);
    }
}
