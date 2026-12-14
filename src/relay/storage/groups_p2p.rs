//! P2P groups — sovereign data model (Phase 1 of `docs/design/p2p-groups.md`).
//!
//! A group is NOT a server row. It is a set of **signed objects** (authority lives
//! in `signed_objects`; these tables are a fast-read PROJECTION the relay caches as
//! an *optional accelerator*). The same objects replicate peer-to-peer over WebRTC
//! DataChannels, so a group survives any single relay going down.
//!
//! ## Object-format spec (the cross-language contract — web / native / relay)
//!
//! All three are `humanity_protocol::object::Object` (canonical CBOR + BLAKE3
//! `object_id` + Dilithium3 signature). Build with `ObjectBuilder`; verify with
//! `put_signed_object` (rejects bad signatures before anything is projected).
//!
//! ### `group_v1` — the group identity
//! - `object_type = "group_v1"`
//! - `author_public_key` = the creator's Dilithium3 pubkey (the bootstrap admin)
//! - `payload` (canonical CBOR map): `{ "name": text }`
//! - **`group_id` = this object's `object_id`** (self-certifying; no server mints it).
//!
//! ### `group_member_v1` — an append-only admit/remove entry
//! - `object_type = "group_member_v1"`
//! - `references = [ group_id ]`
//! - `payload`: `{ "action": "admit" | "remove", "subject": bytes(Dilithium pubkey) }`
//! - `author_public_key` = the key performing the action. **Phase 1: must be the
//!   group creator** (multi-admin delegation via the membership-log fold is a later
//!   refinement). The current roster = the fold of these entries.
//! - An `admit` of anyone but the author counts only when the subject's own latest
//!   signed word on the group is a `group_join_v1` (2026-10-09): nobody is put in a
//!   group without asking to be. A `remove` needs no such consent.
//!
//! ### `group_msg_v1` — a group message (Phase 2, projected into `p2p_group_messages`)
//! - `object_type = "group_msg_v1"`, `references = [ group_id ]`
//! - `payload_encoding` = the default `cbor_canonical_v1`; `payload` = canonical CBOR
//!   `{epoch, nonce, ct}`, where `ct` is AES-256-GCM under that epoch's group key
//!   (`src/net/group_e2ee.rs`, `web/shared/pq-object.js`; the table in
//!   docs/reference/cryptography.md, "P2P group messages"). Until 2026-11-06 this line named
//!   XChaCha20-Poly1305, which the code never used. Author must be an active roster member to be
//!   accepted.
//! - What this relay can READ of a group (2026-11-06, docs/BUGS.md BUG-261, open): its name
//!   (`group_v1` payload, `p2p_groups.name`), its member list (the roster, and the fingerprints
//!   an epoch key object names) and each message's author and time
//!   (`p2p_group_messages.author_fp`, `created_at`). Only what is said is sealed.
//!
//! ### Connection ticket (the invite — NOT a relay URL, NOT stored here)
//! A signed blob (QR / clipboard): `{ group_id, group_name, admit_pubkey,
//! bootstrap:[{member_pubkey, kyber_pub, relays}], invite_secret, expires_at,
//! uses_remaining }`. Lets a joiner verify the group, request admission, and
//! bootstrap a peer connection. Hardened (expiry + use-limit) unlike the legacy
//! 6-hex relay code. Someone the creator removed can come back only on a ticket
//! issued after the removal (`invite_postdates_removal`, 2026-10-10).
//!
//! ### `group_epoch_key_v1`: one epoch's group key, sealed to each member
//! An epoch that already has a key keeps it unless the new object is a re-seal of
//! the group's latest epoch to everyone still in it whose Kyber key is on file here
//! (`epoch_key_refusal`, 2026-10-10): an app that could not read the current key
//! used to overwrite an old epoch's key, and the history under it stopped opening.
//!
//! ## Phase 1 scope / limitations (documented on purpose)
//! - Only the creator can admit/remove (sole bootstrap admin). Delegated admins =
//!   later refinement of the fold.
//! - Out-of-order arrival: if a `group_member_v1` is seen before its `group_v1`,
//!   it is not projected yet (the signed object is still stored; a re-index pass
//!   reconciles). Eventual, not immediate — acceptable for Phase 1.

use rusqlite::{params, OptionalExtension};

use super::{Storage, now_millis};
use super::signed_objects::author_fingerprint;
use humanity_protocol::object::Object;

/// Read a CBOR text field from an object payload (matches the per-module helper
/// pattern used across storage/*.rs).
fn read_text(object: &Object, field: &str) -> Option<String> {
    payload_text(&object.payload, field)
}

/// `read_text` over raw payload bytes, for objects read back out of
/// `signed_objects` rather than handed in as an `Object`.
fn payload_text(payload: &[u8], field: &str) -> Option<String> {
    let value = humanity_protocol::encoding::from_canonical_bytes(payload).ok()?;
    if let ciborium::Value::Map(entries) = value {
        for (k, v) in entries {
            if let (ciborium::Value::Text(name), ciborium::Value::Text(s)) = (k, v) {
                if name == field {
                    return Some(s);
                }
            }
        }
    }
    None
}

/// Read a CBOR bytes field from an object payload.
fn read_bytes(object: &Object, field: &str) -> Option<Vec<u8>> {
    payload_bytes(&object.payload, field)
}

/// `read_bytes` over raw payload bytes (see `payload_text`).
fn payload_bytes(payload: &[u8], field: &str) -> Option<Vec<u8>> {
    let value = humanity_protocol::encoding::from_canonical_bytes(payload).ok()?;
    if let ciborium::Value::Map(entries) = value {
        for (k, v) in entries {
            if let (ciborium::Value::Text(name), ciborium::Value::Bytes(b)) = (k, v) {
                if name == field {
                    return Some(b);
                }
            }
        }
    }
    None
}

/// The fingerprints a `group_epoch_key_v1` payload's key is sealed to: each `fp` in its
/// `recipients` array, the shape both apps build (net/group_e2ee.rs `build_group_epoch_key_v1`,
/// web pq-object.js `buildGroupEpochKeyV1`). The sealed copies themselves stay opaque here. A
/// payload that cannot be read gives none.
fn epoch_recipient_fps(payload: &[u8]) -> std::collections::BTreeSet<String> {
    let mut fps = std::collections::BTreeSet::new();
    let Ok(ciborium::Value::Map(entries)) = humanity_protocol::encoding::from_canonical_bytes(payload) else {
        return fps;
    };
    for (k, v) in entries {
        let (ciborium::Value::Text(name), ciborium::Value::Array(recipients)) = (k, v) else { continue };
        if name != "recipients" {
            continue;
        }
        for recipient in recipients {
            let ciborium::Value::Map(fields) = recipient else { continue };
            for (fk, fv) in fields {
                if let (ciborium::Value::Text(field), ciborium::Value::Text(fp)) = (fk, fv) {
                    if field == "fp" && !fp.is_empty() {
                        fps.insert(fp);
                    }
                }
            }
        }
    }
    fps
}

/// Read a CBOR unsigned-integer field from an object payload.
fn read_uint(object: &Object, field: &str) -> Option<u64> {
    let value = humanity_protocol::encoding::from_canonical_bytes(&object.payload).ok()?;
    if let ciborium::Value::Map(entries) = value {
        for (k, v) in entries {
            if let (ciborium::Value::Text(name), ciborium::Value::Integer(i)) = (k, v) {
                if name == field {
                    let raw: i128 = i.into();
                    if (0..=u64::MAX as i128).contains(&raw) {
                        return Some(raw as u64);
                    }
                }
            }
        }
    }
    None
}

/// A member of a P2P group (active roster entry).
#[derive(Debug, Clone)]
pub struct P2pGroupMember {
    pub member_fp: String,
    pub member_pubkey: Vec<u8>,
}

impl Storage {
    /// Project a `group_v1` object into the `p2p_groups` table and seed the
    /// creator as the first active roster member. No-op for other object types.
    /// Called from `put_signed_object` after signature verification.
    pub fn index_group(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_v1" {
            return Ok(false);
        }
        let name = match read_text(object, "name") {
            Some(n) if !n.trim().is_empty() => n,
            _ => return Ok(false), // malformed group object — ignore
        };
        let group_id = match object.object_id() {
            Ok(id) => id.to_hex(),
            Err(_) => return Ok(false),
        };
        let creator_pubkey = object.author_public_key.clone();
        let creator_fp = author_fingerprint(&creator_pubkey);
        let created_at = object.created_at.map(|t| t as i64);
        let now = now_millis() as i64;

        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO p2p_groups
                   (group_id, name, creator_fp, creator_pubkey, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![group_id, name, creator_fp, creator_pubkey, created_at],
            )?;
            // Creator is always an active member.
            conn.execute(
                "INSERT OR IGNORE INTO p2p_group_roster
                   (group_id, member_fp, member_pubkey, active, updated_at)
                 VALUES (?1, ?2, ?3, 1, ?4)",
                params![group_id, creator_fp, creator_pubkey, now],
            )?;
            Ok(true)
        })
    }

    /// Project a `group_member_v1` admit/remove entry into `p2p_group_roster`.
    /// Phase 1: only the group creator is authorized to admit/remove; entries
    /// signed by anyone else are ignored. No-op for other object types.
    pub fn index_group_member(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_member_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        let action = match read_text(object, "action") {
            Some(a) => a,
            None => return Ok(false),
        };
        let subject = match read_bytes(object, "subject") {
            Some(s) if !s.is_empty() => s,
            _ => return Ok(false),
        };

        // Authorization (Phase 1):
        //   • the group CREATOR may admit or remove anyone, OR
        //   • ANY member may remove THEMSELVES (a self-leave: action="remove"
        //     with subject == author). You can always leave a group you're in.
        // If the group isn't projected yet (out-of-order arrival), skip — the
        // signed object is still persisted and a later re-index reconciles.
        let creator_pubkey: Option<Vec<u8>> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_pubkey FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
        })?;
        let creator_pubkey = match creator_pubkey {
            Some(pk) => pk,
            None => return Ok(false), // unknown group yet
        };
        let is_creator = object.author_public_key == creator_pubkey;
        let is_self_leave = action == "remove" && subject == object.author_public_key;
        if !is_creator && !is_self_leave {
            return Ok(false); // unauthorized admit/remove — ignore
        }
        // Nobody is put in a group without saying yes (2026-10-09,
        // blocking-and-safe-mode.md 3.7.4). The creator's admit used to count
        // for ANY subject, and /api/v2/groups?pubkey= then listed the group as
        // theirs: a creator could add a stranger to a group they never asked to
        // join. Now an admit of someone else counts only while that person's
        // own latest word on this group is a signed join (see
        // `subject_wants_in`). Shipped clients never send a creator admit at
        // all, they join through a ticket (`index_group_join`), which is
        // untouched, so this changes nothing they do. A remove needs no
        // consent: taking someone out never puts anything in front of them.
        if action == "admit"
            && subject != object.author_public_key
            && !self.subject_wants_in(&group_id, &subject)?
        {
            return Ok(false);
        }

        let subject_fp = author_fingerprint(&subject);
        let active: i64 = if action == "admit" { 1 } else if action == "remove" { 0 } else { return Ok(false) };
        let now = now_millis() as i64;

        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO p2p_group_roster
                   (group_id, member_fp, member_pubkey, active, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(group_id, member_fp) DO UPDATE SET
                   active = excluded.active,
                   updated_at = excluded.updated_at",
                params![group_id, subject_fp, subject, active, now],
            )?;
            Ok(true)
        })
    }

    /// Whether `subject`'s own latest signed word on `group_id` is "I want in".
    /// Gates a creator's admit of someone else (`index_group_member`).
    ///
    /// A person's own statements about a group are the objects they sign: a
    /// `group_join_v1` (whether or not its ticket still lets them in by itself:
    /// a join on an expired ticket is still them asking, and a creator's admit
    /// may then answer it) and a self-leave (`group_member_v1` remove with
    /// subject == author). Both are read back from `signed_objects`, the
    /// authority this projection caches, newest arrival first, the same order
    /// the roster fold applies them in. A join means yes. A later self-leave
    /// takes it back, so a creator cannot pull someone back into a group they
    /// walked out of. No statement at all means no.
    ///
    /// Known Phase 1 limit, the same as for every other object in this file:
    /// the fold runs in arrival order, so a creator's admit that arrives before
    /// the subject's join is ignored and is not replayed when the join lands.
    /// No shipped client sends a creator admit, so nothing depends on that yet.
    fn subject_wants_in(&self, group_id: &str, subject: &[u8]) -> Result<bool, rusqlite::Error> {
        let subject_fp = author_fingerprint(subject);
        let statements: Vec<(String, String, Vec<u8>)> = self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT object_id, object_type, payload FROM signed_objects
                 WHERE author_fp = ?1
                   AND author_pubkey = ?2
                   AND object_type IN ('group_join_v1', 'group_member_v1')
                   AND json_extract(references_json, '$[0]') = ?3
                 ORDER BY received_at DESC, rowid DESC",
            )?;
            let rows = stmt.query_map(params![subject_fp, subject, group_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Vec<u8>>(2)?))
            })?;
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })?;
        for (object_id, object_type, payload) in statements {
            // A statement stored before the door's one-form check (BUG-517) that is not in its one
            // form says nothing: skipped, and named in the log.
            if super::stored_payload(&object_id, &payload).is_none() {
                continue;
            }
            if object_type == "group_join_v1" {
                return Ok(true);
            }
            // A group_member_v1 this person signed says something about their
            // own wishes only when it is them leaving. Anything else they sign
            // (an admit or a remove of someone else) the fold ignores, and so
            // does this.
            let is_self_leave = payload_text(&payload, "action").as_deref() == Some("remove")
                && payload_bytes(&payload, "subject").as_deref() == Some(subject);
            if is_self_leave {
                return Ok(false);
            }
        }
        Ok(false)
    }

    /// Project a creator-signed `group_invite_v1` capability into
    /// `p2p_group_invites`. The author MUST be the group creator (Phase 1).
    /// No-op for other object types.
    pub fn index_group_invite(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_invite_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        let secret_hash = match read_bytes(object, "secret_hash") {
            Some(s) if s.len() == 32 => s,
            _ => return Ok(false),
        };
        let expires_at = match read_uint(object, "expires_at") {
            Some(e) => e as i64,
            None => return Ok(false),
        };
        let invite_id = match object.object_id() {
            Ok(id) => id.to_hex(),
            Err(_) => return Ok(false),
        };

        // Authorization: only the group creator may issue invites (Phase 1).
        let creator_pubkey: Option<Vec<u8>> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_pubkey FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
        })?;
        let creator_pubkey = match creator_pubkey {
            Some(pk) => pk,
            None => return Ok(false), // unknown group yet
        };
        if object.author_public_key != creator_pubkey {
            return Ok(false); // only the creator may invite
        }

        let created_at = object.created_at.map(|t| t as i64);
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO p2p_group_invites
                   (invite_id, group_id, secret_hash, expires_at, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![invite_id, group_id, secret_hash, expires_at, created_at],
            )?;
            Ok(true)
        })
    }

    /// Project a `group_join_v1`: a joiner self-admits by revealing the invite
    /// secret. Valid iff the referenced invite is creator-signed (already
    /// established when the invite was projected), targets this group, has not
    /// expired, and `BLAKE3(revealed_secret)` matches the invite's commitment.
    /// On success the JOIN AUTHOR becomes an active roster member — no creator
    /// needs to be online. No-op for other object types.
    pub fn index_group_join(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_join_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        let invite_id = match object.references.get(1) {
            Some(i) => i.clone(),
            None => return Ok(false),
        };
        let secret = match read_bytes(object, "secret") {
            Some(s) if !s.is_empty() => s,
            _ => return Ok(false),
        };

        let invite: Option<(Vec<u8>, i64)> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT secret_hash, expires_at FROM p2p_group_invites
                 WHERE invite_id = ?1 AND group_id = ?2",
                params![invite_id, group_id],
                |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()
        })?;
        let (secret_hash, expires_at) = match invite {
            Some(x) => x,
            None => return Ok(false), // unknown/foreign invite
        };
        let now = now_millis() as i64;
        if now >= expires_at {
            return Ok(false); // invite expired
        }
        // Constant-importance check: the revealed secret must match the
        // creator's commitment (stops anyone who lacks the ticket from joining).
        if blake3::hash(&secret).as_bytes()[..] != secret_hash[..] {
            return Ok(false);
        }
        // Someone the creator removed comes back only on a ticket issued after the removal
        // (2026-10-10). Before, any unexpired ticket (they last 7 days) let them straight back
        // in, and the creator's own app then sealed the group key to them again, while both apps
        // told the creator "They can come back only with a new invite ticket."
        if !self.invite_postdates_removal(&group_id, &invite_id, &object.author_public_key)? {
            return Ok(false);
        }

        let member_fp = author_fingerprint(&object.author_public_key);
        let member_pubkey = object.author_public_key.clone();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO p2p_group_roster
                   (group_id, member_fp, member_pubkey, active, updated_at)
                 VALUES (?1, ?2, ?3, 1, ?4)
                 ON CONFLICT(group_id, member_fp) DO UPDATE SET
                   active = 1, updated_at = excluded.updated_at",
                params![group_id, member_fp, member_pubkey, now],
            )?;
            Ok(true)
        })
    }

    /// Whether a join by `joiner` on invite `invite_id` survives the creator's removals: true when
    /// the group's creator has never removed `joiner` from `group_id`, or when the invite was
    /// issued after every such removal (so after the latest).
    ///
    /// How "issued after" is decided. The invite (`group_invite_v1`) and the removal (a
    /// `group_member_v1` remove) are both objects the creator signs, and both apps stamp each with
    /// the creator's own clock in `created_at` as they build it (net/api_v2.rs, web
    /// pq-object.js). Comparing the two stamps compares the creator's clock with itself, whatever
    /// order the objects reached this relay in (replication can deliver an old invite late), and
    /// the stamps are signed, so neither the joiner nor a relay can move them. (Two of the
    /// creator's devices with clocks far apart could disagree; the cost is a new ticket that reads
    /// as old, and making another one later fixes it.) Strictly later counts:
    /// an invite stamped in the same millisecond as the removal is taken to be the old one. When
    /// either object has no `created_at` (no shipped app leaves it out), arrival at this relay
    /// (`received_at`) decides instead, which still refuses every ticket that was here before
    /// the removal.
    ///
    /// Only the creator removing someone else counts. A person who left on their own (a
    /// self-leave) may come back on a ticket they still hold, and the creator leaving their own
    /// group is a self-leave too.
    fn invite_postdates_removal(&self, group_id: &str, invite_id: &str, joiner: &[u8]) -> Result<bool, rusqlite::Error> {
        let creator: Option<Vec<u8>> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_pubkey FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
        })?;
        let Some(creator) = creator else {
            return Ok(false); // an invite for a group this relay does not hold cannot be checked
        };
        if creator == joiner {
            return Ok(true);
        }
        let creator_fp = author_fingerprint(&creator);
        // The creator's signed membership entries on this group, read back from the authority
        // (`signed_objects`), with their signed stamp and arrival time.
        let entries: Vec<(String, Vec<u8>, Option<i64>, i64)> = self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT object_id, payload, created_at, received_at FROM signed_objects
                 WHERE author_fp = ?1
                   AND author_pubkey = ?2
                   AND object_type = 'group_member_v1'
                   AND json_extract(references_json, '$[0]') = ?3",
            )?;
            let rows = stmt.query_map(params![creator_fp, creator, group_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?, row.get::<_, Option<i64>>(2)?, row.get::<_, i64>(3)?))
            })?;
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })?;
        let removals: Vec<(Option<i64>, i64)> = entries
            .into_iter()
            .filter(|(object_id, payload, _, _)| {
                // A stored entry not in its one form (BUG-517) is skipped, and named in the log.
                super::stored_payload(object_id, payload).is_some()
                    && payload_text(payload, "action").as_deref() == Some("remove")
                    && payload_bytes(payload, "subject").as_deref() == Some(joiner)
            })
            .map(|(_, _, signed, arrived)| (signed, arrived))
            .collect();
        if removals.is_empty() {
            return Ok(true);
        }
        let invite: Option<(Option<i64>, i64)> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT created_at, received_at FROM signed_objects WHERE object_id = ?1",
                params![invite_id],
                |row| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()
        })?;
        let Some((invite_signed, invite_arrived)) = invite else {
            return Ok(false);
        };
        let removal_stamps: Option<Vec<i64>> = removals.iter().map(|(signed, _)| *signed).collect();
        Ok(match (invite_signed, removal_stamps) {
            (Some(issued), Some(stamps)) => stamps.iter().all(|removed| issued > *removed),
            _ => removals.iter().all(|(_, removed_arrived)| invite_arrived > *removed_arrived),
        })
    }

    /// Project a `group_disband_v1`: the creator tears the whole group down.
    /// Authority = must be signed by the group creator. Sets `disbanded = 1`
    /// so the group drops off every member's list. The signed object is the
    /// durable tombstone (replicates P2P); re-indexing `group_v1` later won't
    /// resurrect it because `index_group` uses INSERT OR IGNORE (it never
    /// clears an existing row's disbanded flag). No-op for other object types.
    pub fn index_group_disband(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_disband_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        // Only the group creator may disband.
        let creator_pubkey: Option<Vec<u8>> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_pubkey FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
        })?;
        match creator_pubkey {
            Some(pk) if pk == object.author_public_key => {}
            _ => return Ok(false), // unknown group, or not the creator
        }
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE p2p_groups SET disbanded = 1 WHERE group_id = ?1",
                params![group_id],
            )?;
            Ok(true)
        })
    }

    /// The active roster of a P2P group (the fold of its membership log).
    pub fn p2p_group_roster(&self, group_id: &str) -> Result<Vec<P2pGroupMember>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT member_fp, member_pubkey FROM p2p_group_roster
                 WHERE group_id = ?1 AND active = 1
                 ORDER BY member_fp",
            )?;
            let rows = stmt.query_map(params![group_id], |row| {
                Ok(P2pGroupMember {
                    member_fp: row.get(0)?,
                    member_pubkey: row.get(1)?,
                })
            })?;
            rows.collect()
        })
    }

    /// The P2P groups a given member (by their Dilithium pubkey) is currently
    /// in — `(group_id, name)` pairs. Drives the client's group list.
    pub fn p2p_groups_for_member(&self, member_pubkey: &[u8]) -> Result<Vec<(String, String)>, rusqlite::Error> {
        let fp = author_fingerprint(member_pubkey);
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT g.group_id, g.name
                 FROM p2p_groups g
                 JOIN p2p_group_roster r ON r.group_id = g.group_id
                 WHERE r.member_fp = ?1 AND r.active = 1 AND g.disbanded = 0
                 ORDER BY g.name COLLATE NOCASE",
            )?;
            let rows = stmt.query_map(params![fp], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect()
        })
    }

    /// The creator fingerprint of a P2P group (for "am I the creator?" checks
    /// that gate the disband action). None if the group isn't projected.
    pub fn p2p_group_creator_fp(&self, group_id: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_fp FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
        })
    }

    /// Did `creator` create a P2P group, not disbanded, that both `creator` and `member` are
    /// active members of now? This is the question the "a report about a group reaches its
    /// creator" exception asks (handlers/reach.rs, docs/design/blocking-and-safe-mode.md 10j):
    /// the same answer as `p2p_groups_for_member` on both keys plus each shared group's
    /// `creator_pubkey`, in one query. The roster is keyed by fingerprint, so members are matched
    /// that way; the group's creator is matched by the full public key too, so a fingerprint
    /// alone never stands in for the person a report is addressed to. A creator who left their
    /// own group (a self-leave) is no longer an active member, so the answer is then no.
    pub fn p2p_group_created_by_with(&self, creator: &[u8], member: &[u8]) -> Result<bool, rusqlite::Error> {
        let (creator_fp, member_fp) = (author_fingerprint(creator), author_fingerprint(member));
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT EXISTS (
                   SELECT 1 FROM p2p_groups g
                   JOIN p2p_group_roster c
                     ON c.group_id = g.group_id AND c.member_fp = ?1 AND c.active = 1
                   JOIN p2p_group_roster m
                     ON m.group_id = g.group_id AND m.member_fp = ?3 AND m.active = 1
                   WHERE g.creator_fp = ?1 AND g.creator_pubkey = ?2 AND g.disbanded = 0)",
                params![creator_fp, creator, member_fp],
                |row| row.get::<_, bool>(0),
            )
        })
    }

    /// Whether a public key is an active member of a P2P group.
    pub fn p2p_group_has_member(&self, group_id: &str, pubkey: &[u8]) -> Result<bool, rusqlite::Error> {
        let fp = author_fingerprint(pubkey);
        self.with_conn(|conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM p2p_group_roster
                 WHERE group_id = ?1 AND member_fp = ?2 AND active = 1",
                params![group_id, fp],
                |row| row.get(0),
            )?;
            Ok(n > 0)
        })
    }

    // ── Phase 2: E2EE group messages (the relay never decrypts) ──

    /// Project a `group_epoch_key_v1` (the sealed per-epoch group key set).
    /// Phase 1 authority: only the group creator may publish epoch keys. The
    /// relay records WHICH object holds epoch N — the sealed keys stay opaque
    /// inside the payload. No-op for other object types.
    pub fn index_group_epoch_key(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_epoch_key_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        let epoch = match read_uint(object, "epoch") {
            Some(e) => e as i64,
            None => return Ok(false),
        };
        let object_id = match object.object_id() {
            Ok(id) => id.to_hex(),
            Err(_) => return Ok(false),
        };
        // Only the group creator may set epoch keys (Phase 1).
        let creator_pubkey: Option<Vec<u8>> = self.with_conn(|conn| {
            conn.query_row(
                "SELECT creator_pubkey FROM p2p_groups WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
        })?;
        match creator_pubkey {
            Some(pk) if pk == object.author_public_key => {}
            _ => return Ok(false),
        }
        if self.epoch_key_refusal(object)?.is_some() {
            return Ok(false);
        }
        let created_at = object.created_at.map(|t| t as i64);
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO p2p_group_epochs (group_id, epoch, object_id, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![group_id, epoch, object_id, created_at],
            )?;
            Ok(true)
        })
    }

    /// Why a `group_epoch_key_v1` may not become its group's key for its epoch, or None when it
    /// may. Checked by `index_group_epoch_key` and, so the poster is told, by `put_signed_object`
    /// before the object is stored.
    ///
    /// Why (2026-10-10): epoch keys used to be projected with `INSERT OR REPLACE` on
    /// (group, epoch), so any later key object for an epoch replaced the one there. An app that
    /// could not read the current epoch posted "epoch 1" again with a fresh key: every message
    /// already sent under the real epoch-1 key stopped opening, while the latest key (which a
    /// removed person still holds) stayed current. The relay cannot see inside a sealed key, so
    /// it cannot tell a fresh key from the same one sealed again; it can see who a key is sealed
    /// to and which epoch it is for.
    ///
    /// The one legitimate replacement is a share-history group's creator re-sealing the SAME
    /// key to an expanded roster when someone joins, and both apps do that only for the group's
    /// current (highest) epoch. So a new key object for an epoch that already has one is refused
    /// when that epoch is not the group's latest, or when it is not sealed to every recipient of
    /// the stored one who is still an active member: a re-seal never drops anyone who is in the
    /// group. Someone who has left or been removed may be dropped, because the apps build a
    /// re-seal from the current member list, so holding them in would refuse every re-seal after
    /// anyone left; they already hold that key, so dropping them changes nothing for them. So may
    /// a member with no Kyber key on file here, whom no app can seal to (see below). A new epoch,
    /// or the same object again, is never refused here.
    pub(super) fn epoch_key_refusal(&self, object: &Object) -> Result<Option<String>, rusqlite::Error> {
        if object.object_type != "group_epoch_key_v1" {
            return Ok(None);
        }
        let (Some(group_id), Some(epoch)) = (object.references.first(), read_uint(object, "epoch")) else {
            return Ok(None); // not projectable at all; index_group_epoch_key ignores it
        };
        let Ok(object_id) = object.object_id().map(|id| id.to_hex()) else {
            return Ok(None);
        };
        let epoch = epoch as i64;
        let (stored, latest): (Option<String>, Option<i64>) = self.with_conn(|conn| {
            let stored = conn
                .query_row(
                    "SELECT object_id FROM p2p_group_epochs WHERE group_id = ?1 AND epoch = ?2",
                    params![group_id, epoch],
                    |row| row.get::<_, String>(0),
                )
                .optional()?;
            let latest = conn.query_row(
                "SELECT MAX(epoch) FROM p2p_group_epochs WHERE group_id = ?1",
                params![group_id],
                |row| row.get::<_, Option<i64>>(0),
            )?;
            Ok::<_, rusqlite::Error>((stored, latest))
        })?;
        let Some(stored) = stored else {
            return Ok(None); // a new epoch
        };
        if stored == object_id {
            return Ok(None); // the same object again
        }
        if latest.is_some_and(|latest| epoch < latest) {
            return Ok(Some(format!(
                "epoch {epoch} already has a key and is not this group's latest epoch, so it cannot be replaced"
            )));
        }
        let Some(stored_payload) = self.get_signed_object(&stored)?.map(|r| r.payload) else {
            return Ok(None); // the stored key object is gone, so there is nothing a new one could take away
        };
        if super::stored_payload(&stored, &stored_payload).is_none() {
            // Stored before the door's one-form check (BUG-517) and not in its one form: skipped
            // and named in the log, so it holds nobody's key a new one could take away.
            return Ok(None);
        }
        // Only an active member whose key card is still on file can be left out (2026-10-10, key
        // cards 2026-10-22). Both apps can seal a key only to members whose key card this server
        // hands out, and a card can go (their erase here) while their group membership stays
        // active. Counting such a member made every later re-seal "leave them out", so the
        // share-history group's re-seal was refused for good and nobody who joined after got the
        // key. Nobody can seal to them, so dropping them takes nothing they could have had; once
        // they have a card on file again, a re-seal that leaves them out is refused as before.
        let mut active = std::collections::HashSet::new();
        for member in self.p2p_group_roster(group_id)? {
            // key_cards keys are the lowercase hex of the Dilithium key, as hex::encode gives.
            if self.has_key_card(&hex::encode(&member.member_pubkey)) {
                active.insert(member.member_fp);
            }
        }
        let sealed_to = epoch_recipient_fps(&object.payload);
        let left_out = epoch_recipient_fps(&stored_payload)
            .into_iter()
            .filter(|fp| active.contains(fp) && !sealed_to.contains(fp))
            .count();
        if left_out > 0 {
            return Ok(Some(format!(
                "epoch {epoch} already has a key, and this one is not sealed to {left_out} member(s) the stored one is"
            )));
        }
        Ok(None)
    }

    /// Project a `group_msg_v1` (an encrypted group message) into the message
    /// log — only if its author is an active roster member. The relay stores
    /// the opaque ciphertext (in signed_objects); it cannot read it. No-op for
    /// other object types or non-member authors.
    pub fn index_group_msg(&self, object: &Object) -> Result<bool, rusqlite::Error> {
        if object.object_type != "group_msg_v1" {
            return Ok(false);
        }
        let group_id = match object.references.first() {
            Some(g) => g.clone(),
            None => return Ok(false),
        };
        if !self.p2p_group_has_member(&group_id, &object.author_public_key)? {
            return Ok(false); // only active members' messages are accepted
        }
        let epoch = read_uint(object, "epoch").unwrap_or(0) as i64;
        let object_id = match object.object_id() {
            Ok(id) => id.to_hex(),
            Err(_) => return Ok(false),
        };
        let author_fp = author_fingerprint(&object.author_public_key);
        let created_at = object.created_at.map(|t| t as i64).unwrap_or_else(|| now_millis() as i64);
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO p2p_group_messages
                   (object_id, group_id, author_fp, epoch, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![object_id, group_id, author_fp, epoch, created_at],
            )?;
            Ok(true)
        })
    }

    /// The object_id of the latest (highest-epoch) `group_epoch_key_v1` for a
    /// group, if any — the member fetches it to unseal the current key.
    pub fn p2p_group_latest_epoch_object(&self, group_id: &str) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT object_id FROM p2p_group_epochs
                 WHERE group_id = ?1 ORDER BY epoch DESC LIMIT 1",
                params![group_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
        })
    }

    /// ALL `group_epoch_key_v1` object_ids for a group, oldest→newest. A member
    /// fetches every epoch they were sealed into so the FULL history decrypts:
    /// each message is encrypted under the epoch key current WHEN IT WAS SENT, so
    /// after a re-key the latest key alone cannot open pre-re-key messages — the
    /// client needs the whole set and decrypts each message under its own epoch.
    pub fn p2p_group_all_epoch_objects(&self, group_id: &str) -> Result<Vec<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT object_id FROM p2p_group_epochs
                 WHERE group_id = ?1 ORDER BY epoch ASC",
            )?;
            let rows = stmt.query_map(params![group_id], |row| row.get::<_, String>(0))?;
            rows.collect()
        })
    }

    /// object_ids of a group's NEWEST `limit` messages, returned oldest→newest. The caller
    /// fetches each object and decrypts client-side.
    ///
    /// The newest, not the oldest (2026-10-10): the query used to take the first `limit` rows in
    /// time order, so once a group passed the cap its newer messages never reached either app,
    /// and a report naming one of them read "Not found" in the creator's copy (10j). The newest
    /// are picked first and then put back in time order, because both apps draw the list in the
    /// order it comes (net/api_v2.rs `fetch_group_messages_raw`, web chat-groups-p2p.js
    /// `_fetchGroupMessagesRaw`).
    pub fn p2p_group_message_ids(&self, group_id: &str, limit: usize) -> Result<Vec<String>, rusqlite::Error> {
        let lim = limit.clamp(1, 500) as i64;
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT object_id FROM (
                   SELECT object_id, created_at FROM p2p_group_messages
                   WHERE group_id = ?1 ORDER BY created_at DESC, object_id DESC LIMIT ?2
                 ) ORDER BY created_at ASC, object_id ASC",
            )?;
            let rows = stmt.query_map(params![group_id, lim], |row| row.get::<_, String>(0))?;
            rows.collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_protocol::object::ObjectBuilder;
    use humanity_protocol::pq_crypto::DilithiumKeypair;
    use ciborium::Value;

    fn make_test_storage() -> Storage {
        Storage::open_temp("p2pgroups_test")
    }

    fn group_obj(creator: &DilithiumKeypair, name: &str) -> Object {
        ObjectBuilder::new("group_v1")
            .created_at(1000)
            .payload_cbor(&Value::Map(vec![(Value::Text("name".into()), Value::Text(name.into()))]))
            .unwrap()
            .sign(creator)
            .unwrap()
    }

    fn member_obj(by: &DilithiumKeypair, group_id: &str, action: &str, subject_pk: &[u8]) -> Object {
        member_obj_at(by, group_id, action, subject_pk, 1001)
    }

    /// `member_obj` with its own timestamp, for a second admit or remove of the
    /// same person: an identical object has the same object_id, so the store
    /// would treat the repeat as already seen and never index it.
    fn member_obj_at(
        by: &DilithiumKeypair,
        group_id: &str,
        action: &str,
        subject_pk: &[u8],
        created_at: u64,
    ) -> Object {
        ObjectBuilder::new("group_member_v1")
            .reference(group_id)
            .created_at(created_at)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("action".into()), Value::Text(action.into())),
                (Value::Text("subject".into()), Value::Bytes(subject_pk.to_vec())),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    fn invite_obj(by: &DilithiumKeypair, group_id: &str, secret: &[u8], expires_at: u64) -> Object {
        let sh = blake3::hash(secret);
        ObjectBuilder::new("group_invite_v1")
            .reference(group_id)
            .created_at(1002)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("expires_at".into()), Value::Integer(expires_at.into())),
                (Value::Text("secret_hash".into()), Value::Bytes(sh.as_bytes().to_vec())),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    fn join_obj(by: &DilithiumKeypair, group_id: &str, invite_id: &str, secret: &[u8]) -> Object {
        ObjectBuilder::new("group_join_v1")
            .reference(group_id)
            .reference(invite_id)
            .created_at(1003)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("secret".into()), Value::Bytes(secret.to_vec())),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    /// A join the subject signs that does NOT let them in by itself: it names
    /// an invite this relay has never seen, so `index_group_join` refuses it.
    /// It is still the subject's own signed request to be in the group, which
    /// is what a creator's admit needs before it counts.
    fn join_request_obj(by: &DilithiumKeypair, group_id: &str, created_at: u64) -> Object {
        ObjectBuilder::new("group_join_v1")
            .reference(group_id)
            .reference("no-such-invite")
            .created_at(created_at)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("secret".into()), Value::Bytes(vec![1u8; 16])),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    /// The consenting path to a creator admit: the person asks to join (a
    /// request that does not admit them by itself), then the creator admits
    /// them. Tests that only need "this person is a member" use this.
    fn ask_and_admit(db: &Storage, creator: &DilithiumKeypair, who: &DilithiumKeypair, group_id: &str) {
        db.put_signed_object(&join_request_obj(who, group_id, 1003), None).unwrap();
        assert!(
            !db.p2p_group_has_member(group_id, &who.public_key()).unwrap(),
            "precondition: a join on an unknown invite must not admit anyone by itself"
        );
        db.put_signed_object(&member_obj(creator, group_id, "admit", &who.public_key()), None).unwrap();
    }

    fn epoch_obj(by: &DilithiumKeypair, group_id: &str, epoch: u64) -> Object {
        ObjectBuilder::new("group_epoch_key_v1")
            .reference(group_id)
            .created_at(2000)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("epoch".into()), Value::Integer(epoch.into())),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    fn msg_obj(by: &DilithiumKeypair, group_id: &str, epoch: u64) -> Object {
        ObjectBuilder::new("group_msg_v1")
            .reference(group_id)
            .created_at(2001)
            .payload_cbor(&Value::Map(vec![
                (Value::Text("epoch".into()), Value::Integer(epoch.into())),
                (Value::Text("ct".into()), Value::Bytes(vec![1, 2, 3, 4])),
            ]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    #[test]
    fn group_create_seeds_creator_into_roster() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();

        assert!(db.put_signed_object(&g, None).unwrap());
        let roster = db.p2p_group_roster(&gid).unwrap();
        assert_eq!(roster.len(), 1, "creator should be the sole member");
        assert!(db.p2p_group_has_member(&gid, &creator.public_key()).unwrap());
    }

    #[test]
    fn creator_can_admit_and_remove_members() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // Alice asks to join, and the creator admits her.
        ask_and_admit(&db, &creator, &alice, &gid);
        assert!(db.p2p_group_has_member(&gid, &alice.public_key()).unwrap());
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 2);

        // Creator removes Alice.
        db.put_signed_object(&member_obj(&creator, &gid, "remove", &alice.public_key()), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &alice.public_key()).unwrap());
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 1, "only creator remains");
    }

    // Cross-language KAT: the canonical CBOR + object_id for a fixed group_v1
    // input. The web encoder (web/shared/canonical-cbor.js, exercised by
    // scripts/group-object-kat.mjs) MUST reproduce these exact values, or a
    // web-built group object would be unverifiable by the relay. The two GOLDEN
    // constants are duplicated in that script on purpose — editing the encoding
    // must break BOTH or neither.
    const GOLDEN_PAYLOAD_HEX: &str = "a1646e616d65696b61742d67726f7570";
    const GOLDEN_OBJECT_ID: &str =
        "c909a8dfa825419c4034608b6f6482b883c15d3cbf88d1f1c76b01fe70f7db9b";

    #[test]
    fn group_v1_canonical_kat() {
        use humanity_protocol::object::Object;
        use humanity_protocol::encoding::{to_canonical_bytes, cbor_map, cbor_text};
        use humanity_protocol::pq_crypto::{DILITHIUM_PK_LEN, DILITHIUM_SIG_LEN};

        // Deterministic, language-neutral fixed input.
        let payload = to_canonical_bytes(&cbor_map(vec![("name", cbor_text("kat-group"))])).unwrap();
        let payload_hex: String = payload.iter().map(|b| format!("{b:02x}")).collect();

        let obj = Object {
            protocol_version: 1,
            object_type: "group_v1".to_string(),
            space_id: None,
            channel_id: None,
            author_public_key: (0..DILITHIUM_PK_LEN).map(|i| (i % 256) as u8).collect(),
            created_at: Some(1000),
            references: vec![],
            payload_schema_version: 1,
            payload_encoding: "cbor_canonical_v1".to_string(),
            payload,
            signature: (0..DILITHIUM_SIG_LEN).map(|i| (i % 256) as u8).collect(),
        };
        let object_id = obj.object_id().unwrap().to_hex();
        eprintln!("GROUP_KAT payload_hex={payload_hex}");
        eprintln!("GROUP_KAT object_id={object_id}");

        assert_eq!(payload_hex, GOLDEN_PAYLOAD_HEX, "payload encoding drifted");
        assert_eq!(object_id, GOLDEN_OBJECT_ID, "canonical object_id drifted (web↔native)");
    }

    // Shared-history variant: group_v1 with `share_history: 1`. Locks the 2-key
    // canonical sort + CBOR uint encoding web↔native — a mismatch would make
    // shared-history group ids diverge (objects unverifiable). Goldens computed
    // from the web encoder and duplicated in scripts/group-object-kat.mjs.
    const GOLDEN_SHARED_PAYLOAD_HEX: &str =
        "a2646e616d65696b61742d67726f75706d73686172655f686973746f727901";
    const GOLDEN_SHARED_OBJECT_ID: &str =
        "fd801a96703a5b9c9f39ca75ff87dfd6fc10e0616e666a3f839d4e6a9143d0ef";

    #[test]
    fn group_v1_shared_history_canonical_kat() {
        use humanity_protocol::object::Object;
        use humanity_protocol::encoding::{cbor_int, cbor_map, cbor_text, to_canonical_bytes};
        use humanity_protocol::pq_crypto::{DILITHIUM_PK_LEN, DILITHIUM_SIG_LEN};

        let payload = to_canonical_bytes(&cbor_map(vec![
            ("name", cbor_text("kat-group")),
            ("share_history", cbor_int(1u64)),
        ]))
        .unwrap();
        let payload_hex: String = payload.iter().map(|b| format!("{b:02x}")).collect();

        let obj = Object {
            protocol_version: 1,
            object_type: "group_v1".to_string(),
            space_id: None,
            channel_id: None,
            author_public_key: (0..DILITHIUM_PK_LEN).map(|i| (i % 256) as u8).collect(),
            created_at: Some(1000),
            references: vec![],
            payload_schema_version: 1,
            payload_encoding: "cbor_canonical_v1".to_string(),
            payload,
            signature: (0..DILITHIUM_SIG_LEN).map(|i| (i % 256) as u8).collect(),
        };
        let object_id = obj.object_id().unwrap().to_hex();

        assert_eq!(payload_hex, GOLDEN_SHARED_PAYLOAD_HEX, "shared-history payload encoding drifted");
        assert_eq!(object_id, GOLDEN_SHARED_OBJECT_ID, "shared-history object_id drifted (web↔native)");
    }

    #[test]
    fn non_creator_admit_is_ignored() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let attacker = DilithiumKeypair::generate().unwrap();
        let mallory = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // Attacker (a non-member) tries to admit Mallory — must NOT take effect,
        // even though the object's OWN signature is valid (it's the authorization
        // that fails: the author isn't the group creator).
        db.put_signed_object(&member_obj(&attacker, &gid, "admit", &mallory.public_key()), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &mallory.public_key()).unwrap());
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 1, "roster unchanged");
    }

    /// blocking-and-safe-mode.md 3.7.4: the CREATOR could add anyone, and
    /// /api/v2/groups?pubkey= (`p2p_groups_for_member`) then listed the group
    /// as that person's own. Now the creator's admit counts only alongside the
    /// subject's own signed join.
    ///
    /// Seen red 2026-10-09: with the consent check in `index_group_member`
    /// disabled, the first assertion failed ("an admit nobody asked for must
    /// not list the group") because the group was listed for Carol. Restored,
    /// it passes.
    #[test]
    fn creator_admit_without_the_subjects_join_does_not_list_the_group() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let carol = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // The creator admits Carol, who never asked.
        db.put_signed_object(&member_obj(&creator, &gid, "admit", &carol.public_key()), None).unwrap();
        assert!(
            db.p2p_groups_for_member(&carol.public_key()).unwrap().is_empty(),
            "an admit nobody asked for must not list the group"
        );
        assert!(!db.p2p_group_has_member(&gid, &carol.public_key()).unwrap());
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 1, "roster unchanged");

        // Carol signs her own request to join. On an invite this relay does
        // not know, the request alone does not let her in...
        db.put_signed_object(&join_request_obj(&carol, &gid, 1003), None).unwrap();
        assert!(db.p2p_groups_for_member(&carol.public_key()).unwrap().is_empty());

        // ...but now the creator's admit answers a request she made, and counts.
        db.put_signed_object(&member_obj_at(&creator, &gid, "admit", &carol.public_key(), 1005), None).unwrap();
        let listed = db.p2p_groups_for_member(&carol.public_key()).unwrap();
        assert_eq!(listed.len(), 1, "with Carol's own join, the creator's admit lists the group");
        assert_eq!(listed[0].0, gid);
    }

    /// Leaving takes the yes back: after a self-leave, a creator's admit does
    /// not pull the person back in, even though they joined once.
    ///
    /// Seen red 2026-10-09: with the self-leave branch of `subject_wants_in`
    /// disabled (so any earlier join counted as yes), the final assertion
    /// failed because Alice was listed again. Restored, it passes.
    #[test]
    fn creator_cannot_readmit_someone_who_left() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // Alice joins through a ticket (the way shipped clients join), then leaves.
        let secret = [5u8; 16];
        let inv = invite_obj(&creator, &gid, &secret, 9_999_999_999_999);
        let invite_id = inv.object_id().unwrap().to_hex();
        db.put_signed_object(&inv, None).unwrap();
        db.put_signed_object(&join_obj(&alice, &gid, &invite_id, &secret), None).unwrap();
        assert_eq!(db.p2p_groups_for_member(&alice.public_key()).unwrap().len(), 1);
        db.put_signed_object(&member_obj(&alice, &gid, "remove", &alice.public_key()), None).unwrap();
        assert!(db.p2p_groups_for_member(&alice.public_key()).unwrap().is_empty());

        // The creator tries to put her back.
        db.put_signed_object(&member_obj_at(&creator, &gid, "admit", &alice.public_key(), 1006), None).unwrap();
        assert!(
            db.p2p_groups_for_member(&alice.public_key()).unwrap().is_empty(),
            "a creator must not be able to re-admit someone who left"
        );
    }

    #[test]
    fn invite_join_admits_without_creator_online() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        let secret = [9u8; 16];
        let inv = invite_obj(&creator, &gid, &secret, 9_999_999_999_999);
        let invite_id = inv.object_id().unwrap().to_hex();
        db.put_signed_object(&inv, None).unwrap();

        // Alice joins by revealing the secret — the creator is NOT involved here.
        db.put_signed_object(&join_obj(&alice, &gid, &invite_id, &secret), None).unwrap();
        assert!(db.p2p_group_has_member(&gid, &alice.public_key()).unwrap());
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 2);
    }

    #[test]
    fn wrong_secret_or_expired_invite_rejects_join() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let bob = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        let secret = [9u8; 16];
        let inv = invite_obj(&creator, &gid, &secret, 9_999_999_999_999);
        let invite_id = inv.object_id().unwrap().to_hex();
        db.put_signed_object(&inv, None).unwrap();
        // Wrong secret → rejected.
        db.put_signed_object(&join_obj(&alice, &gid, &invite_id, &[0u8; 16]), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &alice.public_key()).unwrap());

        // Expired invite → rejected even with the correct secret.
        let exp = invite_obj(&creator, &gid, &secret, 1);
        let exp_id = exp.object_id().unwrap().to_hex();
        db.put_signed_object(&exp, None).unwrap();
        db.put_signed_object(&join_obj(&bob, &gid, &exp_id, &secret), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &bob.public_key()).unwrap());
    }

    #[test]
    fn invite_from_non_creator_is_ignored() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let attacker = DilithiumKeypair::generate().unwrap();
        let mallory = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // Attacker issues an invite for a group they don't own → not projected.
        let secret = [9u8; 16];
        let inv = invite_obj(&attacker, &gid, &secret, 9_999_999_999_999);
        let invite_id = inv.object_id().unwrap().to_hex();
        db.put_signed_object(&inv, None).unwrap();
        // Join referencing the bogus invite → no invite row → rejected.
        db.put_signed_object(&join_obj(&mallory, &gid, &invite_id, &secret), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &mallory.public_key()).unwrap());
    }

    fn disband_obj(by: &DilithiumKeypair, group_id: &str) -> Object {
        ObjectBuilder::new("group_disband_v1")
            .reference(group_id)
            .created_at(1004)
            .payload_cbor(&Value::Map(vec![]))
            .unwrap()
            .sign(by)
            .unwrap()
    }

    #[test]
    fn member_can_self_leave() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // Alice joins via invite, then leaves by removing HERSELF (subject ==
        // author) — allowed even though she is NOT the creator.
        let secret = [7u8; 16];
        let inv = invite_obj(&creator, &gid, &secret, 9_999_999_999_999);
        let invite_id = inv.object_id().unwrap().to_hex();
        db.put_signed_object(&inv, None).unwrap();
        db.put_signed_object(&join_obj(&alice, &gid, &invite_id, &secret), None).unwrap();
        assert!(db.p2p_group_has_member(&gid, &alice.public_key()).unwrap());

        db.put_signed_object(&member_obj(&alice, &gid, "remove", &alice.public_key()), None).unwrap();
        assert!(!db.p2p_group_has_member(&gid, &alice.public_key()).unwrap(), "self-leave should drop Alice");
        // The group still exists for the creator.
        assert!(db.p2p_group_has_member(&gid, &creator.public_key()).unwrap());
        let mine = db.p2p_groups_for_member(&alice.public_key()).unwrap();
        assert!(mine.is_empty(), "left group must not appear in Alice's list");
    }

    #[test]
    fn non_creator_cannot_remove_someone_else() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let bob = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();
        // Admit both Alice and Bob (each asked first).
        ask_and_admit(&db, &creator, &alice, &gid);
        ask_and_admit(&db, &creator, &bob, &gid);
        assert_eq!(db.p2p_group_roster(&gid).unwrap().len(), 3);

        // Alice tries to remove BOB (not herself, and she's not the creator) → ignored.
        db.put_signed_object(&member_obj(&alice, &gid, "remove", &bob.public_key()), None).unwrap();
        assert!(db.p2p_group_has_member(&gid, &bob.public_key()).unwrap(), "Bob must remain — Alice can't evict him");
    }

    #[test]
    fn creator_can_disband_group_for_everyone() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();
        ask_and_admit(&db, &creator, &alice, &gid);
        assert_eq!(db.p2p_groups_for_member(&alice.public_key()).unwrap().len(), 1);
        assert_eq!(db.p2p_groups_for_member(&creator.public_key()).unwrap().len(), 1);

        // Creator disbands → the group disappears from BOTH lists.
        db.put_signed_object(&disband_obj(&creator, &gid), None).unwrap();
        assert!(db.p2p_groups_for_member(&alice.public_key()).unwrap().is_empty(), "disband hides it for members");
        assert!(db.p2p_groups_for_member(&creator.public_key()).unwrap().is_empty(), "disband hides it for the creator");
    }

    #[test]
    fn non_creator_disband_is_ignored() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();
        ask_and_admit(&db, &creator, &alice, &gid);

        // Alice (a member, but not the creator) tries to disband → must NOT take effect.
        db.put_signed_object(&disband_obj(&alice, &gid), None).unwrap();
        assert_eq!(db.p2p_groups_for_member(&creator.public_key()).unwrap().len(), 1, "group must survive a non-creator disband");
    }

    #[test]
    fn epoch_key_indexed_only_from_creator() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let attacker = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        // A non-creator epoch key is ignored.
        db.put_signed_object(&epoch_obj(&attacker, &gid, 1), None).unwrap();
        assert_eq!(db.p2p_group_latest_epoch_object(&gid).unwrap(), None);

        // The creator's epoch key is indexed as the latest.
        let ek = epoch_obj(&creator, &gid, 1);
        let ek_id = ek.object_id().unwrap().to_hex();
        db.put_signed_object(&ek, None).unwrap();
        assert_eq!(db.p2p_group_latest_epoch_object(&gid).unwrap(), Some(ek_id));
    }

    #[test]
    fn all_epoch_objects_oldest_to_newest() {
        // The client fetches EVERY epoch object (oldest→newest) to decrypt the
        // full multi-epoch message history — verify the query orders correctly
        // regardless of insertion order.
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();

        let e1 = epoch_obj(&creator, &gid, 1);
        let e2 = epoch_obj(&creator, &gid, 2);
        let e3 = epoch_obj(&creator, &gid, 3);
        let (id1, id2, id3) = (
            e1.object_id().unwrap().to_hex(),
            e2.object_id().unwrap().to_hex(),
            e3.object_id().unwrap().to_hex(),
        );
        // Insert OUT OF ORDER (2, then 1, then 3).
        db.put_signed_object(&e2, None).unwrap();
        db.put_signed_object(&e1, None).unwrap();
        db.put_signed_object(&e3, None).unwrap();

        assert_eq!(
            db.p2p_group_all_epoch_objects(&gid).unwrap(),
            vec![id1, id2, id3],
            "epochs must come back oldest→newest regardless of insert order",
        );
    }

    #[test]
    fn only_member_messages_are_logged() {
        let db = make_test_storage();
        let creator = DilithiumKeypair::generate().unwrap();
        let alice = DilithiumKeypair::generate().unwrap();
        let outsider = DilithiumKeypair::generate().unwrap();
        let g = group_obj(&creator, "research");
        let gid = g.object_id().unwrap().to_hex();
        db.put_signed_object(&g, None).unwrap();
        ask_and_admit(&db, &creator, &alice, &gid);

        let m = msg_obj(&alice, &gid, 1);
        let mid = m.object_id().unwrap().to_hex();
        db.put_signed_object(&m, None).unwrap();
        // Outsider (non-member) message must NOT be logged.
        db.put_signed_object(&msg_obj(&outsider, &gid, 1), None).unwrap();
        let cm = msg_obj(&creator, &gid, 1);
        let cmid = cm.object_id().unwrap().to_hex();
        db.put_signed_object(&cm, None).unwrap();

        let ids = db.p2p_group_message_ids(&gid, 100).unwrap();
        assert!(ids.contains(&mid), "member message should be logged");
        assert!(ids.contains(&cmid), "creator message should be logged");
        assert_eq!(ids.len(), 2, "the outsider's message must not be logged");
    }
}

/// A removed member's old ticket, an epoch key overwritten, and the newest messages served
/// (2026-10-10).
#[cfg(test)]
#[path = "groups_p2p_safety_tests.rs"]
mod safety_tests;
