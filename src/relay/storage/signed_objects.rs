//! Signed object substrate (Phase 0).
//!
//! Generic SQLite-backed store for any post-quantum-signed canonical-CBOR object.
//! The object format is defined in `docs/network/object_format.md` and implemented
//! in `humanity_protocol::object`.
//!
//! Higher-level domains (signed_profiles, vouches, VCs, votes, governance proposals,
//! recovery shares, etc.) are projections of this table — they keep their own
//! fast-read tables while the underlying authority is the `signed_objects` row.
//!
//! Each row is fully self-validating: the canonical bytes can be recomputed from
//! the fields, the BLAKE3 of those bytes equals `object_id`, and the Dilithium3
//! signature verifies against `author_pubkey`. Since 2026-12-13 (BUG-517) a row's
//! payload is also in its one form (`Object::check_canonical` at the door); a row
//! stored before then that is not is skipped by every read-back ([`stored_payload`]).

use rusqlite::{OptionalExtension, params};

use super::Storage;
use humanity_protocol::error::Result as CoreResult;
use humanity_protocol::object::Object;
use humanity_protocol::pq_crypto::DILITHIUM_PK_LEN;

/// Maximum stored payload size for a signed object. The per-author submission
/// quota (api_v2_objects.rs) caps object COUNT (30/60s); this caps object SIZE so
/// a holder of one valid key cannot exhaust disk with a handful of huge objects
/// (audit hunt 2026-06-12: the count-quota alone left ~60MB/min/author via axum's
/// 2MB default body limit). 256 KiB is generous for the small signed objects this
/// table holds (votes, vouches, recovery shares, group + member objects, profiles).
/// Enforced at this storage chokepoint so BOTH the REST submit path AND inbound
/// federation gossip are bounded.
pub const MAX_SIGNED_OBJECT_PAYLOAD: usize = 256 * 1024;

/// A row from the `signed_objects` table. Mirrors the in-memory `Object`
/// 1:1 plus storage-only fields (`source_server`, `received_at`).
#[derive(Debug, Clone)]
pub struct SignedObjectRecord {
    pub object_id: String,
    pub protocol_version: u64,
    pub object_type: String,
    pub space_id: Option<String>,
    pub channel_id: Option<String>,
    /// 16-byte BLAKE3 fingerprint of `author_pubkey`, hex-encoded — fast index lookup.
    pub author_fp: String,
    pub author_pubkey: Vec<u8>,
    pub created_at: Option<u64>,
    pub payload_schema_version: u64,
    pub payload_encoding: String,
    pub payload: Vec<u8>,
    pub signature: Vec<u8>,
    /// JSON array of object_id strings referenced by this object.
    pub references_json: String,
    /// Which peer server gossiped this to us (None = locally submitted).
    pub source_server: Option<String>,
    /// When this server received the object (NOT trusted for ordering).
    pub received_at: i64,
}

/// Compute the 32-character hex fingerprint of a Dilithium3 public key.
///
/// = first 16 bytes of BLAKE3(pubkey), hex-encoded = 32 chars.
/// Used for indexed lookups; collision-resistant for this purpose.
pub fn author_fingerprint(pubkey: &[u8]) -> String {
    let h = blake3::hash(pubkey);
    let bytes = h.as_bytes();
    bytes[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether `object_type` is one of an organisation's objects (`org_v1`, `org_entry_v1`, and any
/// later `org_` type), which no server keeps (docs/design/organisations.md, section 3).
pub fn is_organisation_object(object_type: &str) -> bool {
    object_type.starts_with("org_")
}

/// The market's kinds of object: a seller's shop and an offer in one. The public lists leave out those of
/// anyone banned or muted here, and the public door takes none from them (handlers/market_access.rs).
pub const MARKET_OBJECTS: [&str; 2] = ["provider_v1", "offering_v1"];

/// The rows of `signed_objects` the public lists show, as a condition: all but the shops and offers of
/// whoever the market leaves out (marketplace.rs `KEPT_OUT`, keys in hex; the author is stored as bytes).
fn shown() -> String {
    let kinds = MARKET_OBJECTS.map(|k| format!("'{k}'")).join(", ");
    format!("NOT (object_type IN ({kinds}) AND lower(hex(author_pubkey)) IN ({}))", super::KEPT_OUT)
}

/// What a refusal of an object not in its one form says, the marker `post_object` answers 400 on
/// (BUG-517).
pub const NOT_IN_ITS_ONE_FORM: &str = "not in its one form";

/// The payload of a row read back out of `signed_objects`, by the one decoder, or `None` with a log
/// line naming the row (BUG-517, 2026-12-13). The door has refused a payload not in its one form
/// since that date ([`Storage::put_signed_object`]), but a row stored before it may hold one: every
/// read-back of a stored payload skips such a row (never read the old way, and never fatal: an old
/// row must not take the relay down), and the log names it by its object id so the server's admin
/// can see what was passed over. An object id names an object, not a person (the relay log privacy
/// lint).
pub fn stored_payload(object_id: &str, payload: &[u8]) -> Option<ciborium::Value> {
    match humanity_protocol::encoding::from_canonical_bytes(payload) {
        Ok(v) => Some(v),
        Err(e) => {
            tracing::warn!("signed_objects: stored row {object_id} skipped, its payload is {NOT_IN_ITS_ONE_FORM} ({e})");
            None
        }
    }
}

/// Compute the hex-encoded `object_id` (64-char BLAKE3 hex) for an `Object`.
pub fn compute_object_id(object: &Object) -> CoreResult<String> {
    Ok(object.object_id()?.to_hex())
}

impl Storage {
    /// Insert a signed object after verifying signature, schema basics, and well-formedness.
    /// Returns `Ok(true)` if the row was newly inserted, `Ok(false)` if it already existed
    /// (duplicate by `object_id`).
    pub fn put_signed_object(
        &self,
        object: &Object,
        source_server: Option<&str>,
    ) -> Result<bool, rusqlite::Error> {
        // An organisation's log lives only on its members' devices (docs/design/organisations.md,
        // section 3): a server never keeps one in the clear, from a submission or from gossip.
        if is_organisation_object(&object.object_type) {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(
                "an organisation's log is kept on its members' devices, never on a server".into(),
            ))));
        }
        // Bound the stored payload size (audit hunt 2026-06-12). The per-author
        // count quota does not bound bytes, so cap size here, the single chokepoint
        // for both REST submission and inbound gossip. First of all, before anything below decodes
        // the payload (the 2026-12-14 review of BUG-517's CBOR half): a linked server's message may
        // be up to 64 MiB, and decoding many one-byte items builds a tree about 40 times its size.
        if object.payload.len() > MAX_SIGNED_OBJECT_PAYLOAD {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                SignedObjectError(format!(
                    "payload too large: {} bytes (max {MAX_SIGNED_OBJECT_PAYLOAD})",
                    object.payload.len()
                )),
            )));
        }

        // In its one form (BUG-517, 2026-12-13), from a submission and from a linked server alike:
        // every number at most 2^53 - 1, a payload encoding the format defines, a cbor_canonical_v1
        // payload exactly the canonical encoding of what it holds. Each app read other bytes its own
        // way (a repeated key, unsorted keys, a float, bytes left over), so one signed object meant
        // different things to different readers; now no server keeps one. Checked before the
        // signature, which costs far more, and before any reader below decodes the payload.
        if let Err(why) = object.check_canonical() {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(format!(
                "the object is {NOT_IN_ITS_ONE_FORM}: {why}"
            )))));
        }
        // Hide and keep's signed actions name reports and held items and carry the actor's reason,
        // and the owner's handover moves the role every held copy is sealed to: each is checked and
        // recorded only by its own path (storage/moderation_held.rs, storage/owner_handover.rs),
        // never kept in this public store, from a submission or from a linked server.
        if super::moderation::held::is_private_mod_action(object) {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(
                "a held item's action or the owner's handover is carried only by its own path, never kept in the public store".into(),
            ))));
        }
        // Validate signature first — never store an unverifiable object.
        object.verify_signature().map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(format!(
                "signature verification failed: {e}"
            ))))
        })?;

        // Validate pubkey length.
        if object.author_public_key.len() != DILITHIUM_PK_LEN {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                SignedObjectError(format!(
                    "author_pubkey must be {DILITHIUM_PK_LEN} bytes"
                )),
            )));
        }

        // Market payload validation (v0.1140): provider_v1 and offering_v1
        // are the first KIND-validated objects -- the schemas in schemas/
        // are the source of truth and this chokepoint enforces them for
        // both ingest paths (REST + gossip). An offering additionally
        // requires its provider root to be ALREADY STORED here, with the
        // same author key (or a member key of the provider's backing
        // group): one identity cannot publish offerings into somebody
        // else's shop. Fail-closed on a missing provider is deliberate --
        // an offering gossiped before its provider is rejected and will
        // land on a later gossip round once the provider arrived.
        match object.object_type.as_str() {
            "provider_v1" => {
                humanity_protocol::market_payloads::validate_provider_v1(&object.payload)
                    .map_err(|e| {
                        rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(
                            format!("invalid provider_v1 payload: {e}"),
                        )))
                    })?;
            }
            "offering_v1" => {
                humanity_protocol::market_payloads::validate_offering_v1(
                    &object.payload,
                    &object.references,
                    humanity_protocol::market_payloads::shared_categories(),
                )
                .map_err(|e| {
                    rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(
                        format!("invalid offering_v1 payload: {e}"),
                    )))
                })?;
                // Authorization: the offering's author must be the provider
                // root's author. (Group-backed providers: members publish
                // via the same key today; per-member keys arrive with the
                // group-epoch work and extend this check, not replace it.)
                let provider_ref = object
                    .references
                    .first()
                    .cloned()
                    .unwrap_or_default();
                match self.get_signed_object(&provider_ref)? {
                    Some(provider) if provider.object_type == "provider_v1" => {
                        if provider.author_pubkey != object.author_public_key {
                            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                                SignedObjectError(
                                    "offering author does not match the provider root author"
                                        .to_string(),
                                ),
                            )));
                        }
                    }
                    Some(_) => {
                        return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                            SignedObjectError(
                                "offering references an object that is not a provider_v1"
                                    .to_string(),
                            ),
                        )));
                    }
                    None => {
                        return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(
                            SignedObjectError(
                                "offering's provider root is not stored on this server yet"
                                    .to_string(),
                            ),
                        )));
                    }
                }
            }
            // A group key that would replace its epoch's key in a way only a broken app sends
            // (groups_p2p.rs `epoch_key_refusal`): refused before it is stored, so the poster
            // hears it, not only skipped by the projection.
            "group_epoch_key_v1" => {
                if let Some(why) = self.epoch_key_refusal(object)? {
                    return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(
                        format!("group key refused: {why}"),
                    ))));
                }
            }
            _ => {}
        }

        // Recovery through trusted people (2026-10-21, storage/recovery.rs): a piece of a
        // setup is kept in `recovery_pieces`, never here. This table is listed to anyone by
        // /api/v2/objects and passed to other servers, and a setup must stay on the one server
        // it was given to, so that taking it back takes it away. A piece from another server is
        // refused for the same reason.
        if object.object_type == humanity_protocol::recovery::SHARE_OBJECT_TYPE {
            let refused = |why: String| {
                rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(format!("invalid recovery_share_v1: {why}"))))
            };
            if source_server.is_some() {
                return Err(refused("a setup is kept only on the server it was given to".into()));
            }
            return match self.put_recovery_piece(object, current_unix_millis() as u64) {
                Ok(new) => Ok(new),
                Err(super::recovery::RecoveryRefusal::Db(e)) => Err(e),
                Err(other) => Err(refused(other.to_string())),
            };
        }

        // This server's books (2026-12-22, storage/server_books.rs): the newest version is kept in a
        // table of its own, only when this server's owner signed it, from a submission and from a
        // linked server alike.
        if object.object_type == humanity_protocol::server_books::OBJECT_TYPE {
            return match self.put_server_books(object, current_unix_millis() as u64) {
                Ok(new) => Ok(new),
                Err(super::server_books::BooksRefusal::Db(e)) => Err(e),
                // From a linked server neither is a fault: it has an owner of its own, or it is behind.
                Err(super::server_books::BooksRefusal::NotOwner | super::server_books::BooksRefusal::Older) if source_server.is_some() => Ok(false),
                Err(other) => Err(rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(other.to_string())))),
            };
        }

        let object_id = object.object_id().map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(SignedObjectError(format!(
                "object_id computation failed: {e}"
            ))))
        })?;
        let object_id_hex = object_id.to_hex();

        let author_fp = author_fingerprint(&object.author_public_key);
        let references_json = serde_json::to_string(&object.references)
            .unwrap_or_else(|_| "[]".to_string());
        let received_at = current_unix_millis();

        let inserted = self.with_conn(|conn| {
            // Idempotent insert; if already present, this is a no-op.
            let rows = conn.execute(
                "INSERT OR IGNORE INTO signed_objects (
                    object_id, protocol_version, object_type, space_id, channel_id,
                    author_fp, author_pubkey, created_at,
                    payload_schema_version, payload_encoding, payload, signature,
                    references_json, source_server, received_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    object_id_hex,
                    object.protocol_version as i64,
                    object.object_type,
                    object.space_id,
                    object.channel_id,
                    author_fp,
                    object.author_public_key,
                    object.created_at.map(|t| t as i64),
                    object.payload_schema_version as i64,
                    object.payload_encoding,
                    object.payload,
                    object.signature,
                    references_json,
                    source_server,
                    received_at,
                ],
            )?;
            Ok::<bool, rusqlite::Error>(rows > 0)
        })?;

        // Side-effects only on a fresh insert (not duplicate).
        if inserted {
            // Auto-index VCs.
            let _ = self.index_credential(object);
            // Auto-index governance proposals + votes.
            let _ = self.index_proposal(object, source_server.is_some());
            let _ = self.index_vote(object, source_server.is_some());
            // Signed moderation (rung 2): verify the signer against the space's
            // declared authority and APPLY the effect. The signature is already
            // verified above, so what happens here is the authority check and the
            // ban/mute/role change itself. An action from a signer the space has
            // not authorized is stored (it is a signed statement someone made) but
            // has no effect, and the outcome is logged either way so a refusal is
            // visible rather than silent.
            match self.apply_mod_action(object) {
                Ok(super::moderation::ModOutcome::NotApplicable) => {}
                Ok(outcome) => {
                    // What was done and on whose authority, never who did it or to whom (the
                    // object itself is kept, signed; the admin log's rule, storage/admin_log.rs).
                    let what = match &outcome {
                        super::moderation::ModOutcome::Applied { action, authority, .. } => format!("{action} applied ({authority:?})"),
                        other => format!("{other:?}"),
                    };
                    tracing::info!("mod_action_v1: {what}");
                }
                Err(e) => tracing::error!("mod_action_v1 apply failed: {e}"),
            }
            // Auto-index AI status declarations.
            let _ = self.index_subject_class(object);
            let _ = self.index_controlled_by(object);
            // Auto-index P2P groups (docs/design/p2p-groups.md): group identity +
            // membership-log fold into the roster projection, plus creator-signed
            // invite capabilities and secret-revealing self-admission joins.
            let _ = self.index_group(object);
            let _ = self.index_group_member(object);
            let _ = self.index_group_invite(object);
            let _ = self.index_group_join(object);
            // Teardown: self-leave rides group_member_v1 (handled above); a
            // creator-signed group_disband_v1 hides the group for everyone.
            let _ = self.index_group_disband(object);
            // Phase 2: per-epoch group keys + encrypted message log (relay never
            // decrypts; group_msg is gated to active members).
            let _ = self.index_group_epoch_key(object);
            let _ = self.index_group_msg(object);
            // Auto-process disputes: lower the disputed issuer's trust score from
            // this observer's perspective. We use source_server as the observer key
            // (or "self" for locally-submitted disputes).
            if object.object_type == "dispute_v1" {
                let observer = source_server.unwrap_or("self");
                let _ = self.index_dispute(object, observer);
            }
            // Reward issuers when their VCs are accepted (good signal).
            // Only count "real" credential schemas, not infrastructure types.
            if matches!(
                object.object_type.as_str(),
                "vouch_v1" | "verified_human_v1" | "skill_endorsement_v1"
                | "graduation_v1" | "employment_v1" | "role_v1"
                | "member_v1" | "account_age_v1"
            ) {
                let issuer_did =
                    humanity_protocol::did::did_for_pubkey(&object.author_public_key);
                let observer = source_server.unwrap_or("self");
                let _ = self.issuer_trust_good(observer, &issuer_did, 0.005);
            }
            // Revocations: only the issuer of the target VC may revoke it.
            if object.object_type == "revocation_v1" {
                if let Some(target_id) = first_reference(object) {
                    let author_did =
                        humanity_protocol::did::did_for_pubkey(&object.author_public_key);
                    if let Ok(Some(vc)) = self.get_credential(&target_id) {
                        if vc.issuer_did == author_did {
                            let _ = self.revoke_credential(&target_id, &object_id_hex);
                        }
                    }
                }
            }
            // Withdrawals: only the subject of the target VC may withdraw it.
            if object.object_type == "withdrawal_v1" {
                if let Some(target_id) = first_reference(object) {
                    let author_did =
                        humanity_protocol::did::did_for_pubkey(&object.author_public_key);
                    if let Ok(Some(vc)) = self.get_credential(&target_id) {
                        if vc.subject_did == author_did {
                            let _ = self.withdraw_credential(&target_id);
                        }
                    }
                }
            }
        }

        Ok(inserted)
    }

    /// Fetch a signed object by its hex `object_id`.
    pub fn get_signed_object(&self, object_id: &str) -> Result<Option<SignedObjectRecord>, rusqlite::Error> {
        // Read-only single-row lookup. Read pool.
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT object_id, protocol_version, object_type, space_id, channel_id,
                        author_fp, author_pubkey, created_at, payload_schema_version,
                        payload_encoding, payload, signature, references_json,
                        source_server, received_at
                 FROM signed_objects WHERE object_id = ?1",
                params![object_id],
                row_to_record,
            )
            .optional()
        })
    }

    /// List signed objects matching the given filters, without the shops and offers of anyone the market
    /// leaves out ([`shown`]).
    ///
    /// Each filter is optional:
    /// - `object_type`: exact match
    /// - `space_id`: exact match (use empty string for global / no space)
    /// - `author_fp`: short fingerprint (use [`author_fingerprint`] to compute)
    /// - `since_received`: only return rows with `received_at > since_received`
    /// - `limit`: max rows (default 100, cap 1000)
    pub fn list_signed_objects(
        &self,
        object_type: Option<&str>,
        space_id: Option<&str>,
        author_fp: Option<&str>,
        since_received: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<SignedObjectRecord>, rusqlite::Error> {
        let limit = limit.unwrap_or(100).min(1000);

        // Build dynamic WHERE clause without string concat of user input — bind every value.
        let mut sql = format!(
            "SELECT object_id, protocol_version, object_type, space_id, channel_id,
                    author_fp, author_pubkey, created_at, payload_schema_version,
                    payload_encoding, payload, signature, references_json,
                    source_server, received_at
             FROM signed_objects WHERE {}",
            shown()
        );
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(t) = object_type {
            sql.push_str(" AND object_type = ?");
            params.push(Box::new(t.to_string()));
        }
        if let Some(s) = space_id {
            sql.push_str(" AND space_id = ?");
            params.push(Box::new(s.to_string()));
        }
        if let Some(fp) = author_fp {
            sql.push_str(" AND author_fp = ?");
            params.push(Box::new(fp.to_string()));
        }
        if let Some(since) = since_received {
            sql.push_str(" AND received_at > ?");
            params.push(Box::new(since));
        }
        sql.push_str(" ORDER BY received_at DESC LIMIT ?");
        params.push(Box::new(limit as i64));

        // Read-only: dynamic SELECT with bound filters, query_map + collect.
        // Read pool.
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare(&sql)?;
            let param_refs: Vec<&dyn rusqlite::ToSql> =
                params.iter().map(|b| b.as_ref()).collect();
            let rows = stmt
                .query_map(rusqlite::params_from_iter(param_refs), row_to_record)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
    }

    /// Count signed objects of a given type (or all if `object_type` is None): those the lists show.
    pub fn count_signed_objects(&self, object_type: Option<&str>) -> Result<u64, rusqlite::Error> {
        // Read-only COUNT. Read pool.
        self.with_read_conn(|conn| {
            let of_type = if object_type.is_some() { "object_type = ?1" } else { "?1 IS NULL" };
            let count: i64 = conn.query_row(
                &format!("SELECT COUNT(*) FROM signed_objects WHERE {of_type} AND {}", shown()),
                params![object_type],
                |row| row.get(0),
            )?;
            Ok(count as u64)
        })
    }
}

fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<SignedObjectRecord> {
    let created_at_i: Option<i64> = row.get(7)?;
    let proto_v: i64 = row.get(1)?;
    let schema_v: i64 = row.get(8)?;
    Ok(SignedObjectRecord {
        object_id: row.get(0)?,
        protocol_version: proto_v as u64,
        object_type: row.get(2)?,
        space_id: row.get(3)?,
        channel_id: row.get(4)?,
        author_fp: row.get(5)?,
        author_pubkey: row.get(6)?,
        created_at: created_at_i.map(|t| t as u64),
        payload_schema_version: schema_v as u64,
        payload_encoding: row.get(9)?,
        payload: row.get(10)?,
        signature: row.get(11)?,
        references_json: row.get(12)?,
        source_server: row.get(13)?,
        received_at: row.get(14)?,
    })
}

fn current_unix_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Return the first object_id in this object's `references` array, if any.
/// Used by revocation/withdrawal flows to find the VC being targeted.
fn first_reference(object: &Object) -> Option<String> {
    object.references.first().cloned()
}

/// Wrapper error to thread our crypto/encoding errors through rusqlite's Error::ToSqlConversionFailure.
#[derive(Debug)]
struct SignedObjectError(String);

impl std::fmt::Display for SignedObjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "signed_object: {}", self.0)
    }
}

impl std::error::Error for SignedObjectError {}

// Convert a SignedObjectRecord back to an in-memory Object for re-verification or replay.
impl SignedObjectRecord {
    /// Reconstruct an `Object` from this record so the caller can re-verify the signature
    /// or re-compute the canonical bytes.
    pub fn to_object(&self) -> Object {
        let references: Vec<String> =
            serde_json::from_str(&self.references_json).unwrap_or_default();
        Object {
            protocol_version: self.protocol_version,
            object_type: self.object_type.clone(),
            space_id: self.space_id.clone(),
            channel_id: self.channel_id.clone(),
            author_public_key: self.author_pubkey.clone(),
            created_at: self.created_at,
            references,
            payload_schema_version: self.payload_schema_version,
            payload_encoding: self.payload_encoding.clone(),
            payload: self.payload.clone(),
            signature: self.signature.clone(),
        }
    }
}

#[cfg(test)]
impl Storage {
    /// A row written straight into the table, past every check the door makes: how a row kept before
    /// a check existed looks to the code that reads it back (BUG-517's stored-row tests).
    pub(crate) fn put_signed_object_as_stored(&self, object: &Object) {
        let id = object.object_id().unwrap().to_hex();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO signed_objects (
                    object_id, protocol_version, object_type, space_id, channel_id,
                    author_fp, author_pubkey, created_at,
                    payload_schema_version, payload_encoding, payload, signature,
                    references_json, source_server, received_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, NULL, 0)",
                params![
                    id,
                    object.protocol_version as i64,
                    object.object_type,
                    object.space_id,
                    object.channel_id,
                    author_fingerprint(&object.author_public_key),
                    object.author_public_key,
                    object.created_at.map(|t| t as i64),
                    object.payload_schema_version as i64,
                    object.payload_encoding,
                    object.payload,
                    object.signature,
                    serde_json::to_string(&object.references).unwrap(),
                ],
            )
        })
        .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_protocol::object::ObjectBuilder;
    use humanity_protocol::pq_crypto::DilithiumKeypair;
    use humanity_protocol::encoding::{cbor_map, cbor_text};

    /// Create a temp-file backed Storage for tests. We can't use Connection::open_in_memory
    /// directly because `Storage::open` requires `&Path` and runs the migration batch.
    fn make_test_storage() -> Storage {
        // Use a unique temp file per test to avoid cross-test interference.
        Storage::open_temp("test")
    }

    fn make_signed_object(kp: &DilithiumKeypair, object_type: &str, content: &str) -> Object {
        let payload = cbor_map(vec![("content", cbor_text(content))]);
        ObjectBuilder::new(object_type)
            .space_id("test_space")
            .created_at(1000)
            .payload_cbor(&payload)
            .unwrap()
            .sign(kp)
            .unwrap()
    }

    /// THE DOOR KEEPS ONLY AN OBJECT IN ITS ONE FORM (BUG-517), from a submission and from a linked
    /// server alike (federation's gossip calls this same function): a correctly signed object whose
    /// `cbor_canonical_v1` payload is not exactly the canonical encoding of what it holds, whose
    /// encoding the protocol does not define, or whose numbers pass 2^53 - 1 is refused and nothing
    /// is stored. The relay used to keep them all, so the
    /// desktop, the website and this relay could read one signed object three ways.
    ///
    /// Red first, 2026-12-13, with put_signed_object as it was at feb0a73f5: all 8 were kept, from a
    /// submission and from a peer alike (16 lines).
    #[test]
    fn the_door_keeps_only_an_object_in_its_one_form() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[0x51; 32]));
        let signed = |payload: Vec<u8>, encoding: &str, created_at: u64| {
            ObjectBuilder::new("note_v1").created_at(created_at).payload_encoding(encoding).payload_raw(payload).sign(&kp).unwrap()
        };
        const PLAIN: &str = "cbor_canonical_v1";
        let past = 9_007_199_254_740_992u64; // 2^53
        let refused: Vec<(&str, Object)> = vec![
            ("a repeated key", signed(vec![0xa2, 0x61, b'a', 0x01, 0x61, b'a', 0x02], PLAIN, 1)),
            ("unsorted keys", signed(vec![0xa2, 0x62, b'b', b'b', 0x01, 0x61, b'a', 0x02], PLAIN, 2)),
            ("a float", signed(vec![0xa1, 0x61, b'a', 0xfb, 0x40, 0x38, 0xfd, 0x70, 0xa3, 0xd7, 0x0a, 0x3d], PLAIN, 3)),
            ("bytes left over", signed(vec![0xa1, 0x61, b'a', 0x01, 0x00], PLAIN, 4)),
            ("no payload at all", signed(Vec::new(), PLAIN, 5)),
            ("an encoding the protocol does not define", signed(vec![0xa0], "cbor_v2", 6)),
            ("the retired encrypted label (GitHub issue 8)", signed((0u8..40).collect(), "xchacha20poly1305_v1", 8)),
            ("a time past 2^53 - 1", signed(vec![0xa0], PLAIN, past)),
            ("a version past 2^53 - 1", ObjectBuilder::new("note_v1").created_at(7).payload_raw(vec![0xa0]).payload_schema_version(past).sign(&kp).unwrap()),
        ];
        let mut wrong = Vec::new();
        for (what, object) in &refused {
            object.verify_signature().expect("each is correctly signed");
            for source in [None, Some("peer.example")] {
                if db.put_signed_object(object, source).is_ok() {
                    wrong.push(format!("{what} (from {source:?}) was kept"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        assert_eq!(db.count_signed_objects(None).unwrap(), 0, "nothing refused was stored");
        assert!(db.put_signed_object(&signed(vec![0xa1, 0x61, b'a', 0x01], PLAIN, 9), Some("peer.example")).unwrap(), "a canonical payload is kept");
    }

    /// The size cap comes before anything decodes the payload (the 2026-12-14 migration review of
    /// BUG-517's CBOR half): connections this relay opens to a linked server take messages of up to
    /// 64 MiB, and decoding a payload of many one-byte items builds a tree about 40 times its size,
    /// so a linked server could make the door decode megabytes it was always going to refuse. An
    /// array of zeros one past the cap, with a byte left over, from a linked server.
    ///
    /// Red first, 2026-12-14, with check_canonical above the cap: "the object is not in its one form:
    /// the payload is not canonical CBOR" (the whole payload decoded before the refusal).
    #[test]
    fn an_oversized_payload_is_refused_for_size_before_it_is_decoded() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[0x52; 32]));
        let n = (MAX_SIGNED_OBJECT_PAYLOAD + 16) as u32;
        let mut payload = vec![0x9a];
        payload.extend_from_slice(&n.to_be_bytes());
        payload.resize(5 + n as usize + 1, 0);
        let object = ObjectBuilder::new("note_v1").created_at(1).payload_raw(payload).sign(&kp).unwrap();
        let e = db.put_signed_object(&object, Some("peer.example")).unwrap_err().to_string();
        assert!(e.contains("payload too large"), "refused for its size, before it is decoded: {e}");
        assert_eq!(db.count_signed_objects(None).unwrap(), 0, "nothing stored");
    }

    #[test]
    fn put_and_get_round_trip() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();
        let obj = make_signed_object(&kp, "post", "hello");

        let id = obj.object_id().unwrap().to_hex();

        let stored = db.put_signed_object(&obj, None).unwrap();
        assert!(stored, "first put should insert");

        let fetched = db.get_signed_object(&id).unwrap().expect("found");
        assert_eq!(fetched.object_id, id);
        assert_eq!(fetched.object_type, "post");
        assert_eq!(fetched.author_pubkey, kp.public_key());

        // Re-verify signature from stored bytes
        fetched.to_object().verify_signature().expect("re-verify after roundtrip");
    }

    #[test]
    fn put_is_idempotent() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();
        let obj = make_signed_object(&kp, "post", "duplicate me");

        let first = db.put_signed_object(&obj, None).unwrap();
        let second = db.put_signed_object(&obj, None).unwrap();

        assert!(first);
        assert!(!second, "second put with same content should be no-op");
    }

    #[test]
    fn put_rejects_tampered_object() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();
        let mut obj = make_signed_object(&kp, "post", "real");
        // Flip a payload byte; signature now invalid.
        obj.payload[0] ^= 0xFF;

        let result = db.put_signed_object(&obj, None);
        assert!(result.is_err(), "tampered object must be rejected");
    }

    #[test]
    fn put_rejects_oversized_payload() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();
        // A validly-signed object whose payload exceeds the storage cap.
        let big = "x".repeat(MAX_SIGNED_OBJECT_PAYLOAD + 16);
        let obj = make_signed_object(&kp, "post", &big);
        assert!(
            obj.payload.len() > MAX_SIGNED_OBJECT_PAYLOAD,
            "test fixture payload should exceed the cap"
        );

        let result = db.put_signed_object(&obj, None);
        assert!(result.is_err(), "oversized payload must be rejected");
        let msg = format!("{}", result.unwrap_err());
        assert!(
            msg.contains("payload too large"),
            "error should name the cap, got: {msg}"
        );

        // A normal-sized object still stores fine (the cap doesn't break the happy path).
        let small = make_signed_object(&kp, "post", "ok");
        assert!(db.put_signed_object(&small, None).unwrap());
    }

    #[test]
    fn list_filters_by_type() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();

        // Distinct content per object — same content + same key = same object_id
        // (deterministic Dilithium signing), which would dedupe via INSERT OR IGNORE.
        for (kind, body) in &[("post", "first"), ("post", "second"), ("comment", "alpha")] {
            let obj = make_signed_object(&kp, kind, body);
            db.put_signed_object(&obj, None).unwrap();
        }

        let posts = db.list_signed_objects(Some("post"), None, None, None, None).unwrap();
        assert_eq!(posts.len(), 2);

        let comments = db.list_signed_objects(Some("comment"), None, None, None, None).unwrap();
        assert_eq!(comments.len(), 1);
    }

    #[test]
    fn list_filters_by_author_fp() {
        let db = make_test_storage();
        let alice = DilithiumKeypair::generate().unwrap();
        let bob = DilithiumKeypair::generate().unwrap();

        db.put_signed_object(&make_signed_object(&alice, "post", "A"), None).unwrap();
        db.put_signed_object(&make_signed_object(&alice, "post", "AA"), None).unwrap();
        db.put_signed_object(&make_signed_object(&bob, "post", "B"), None).unwrap();

        let alice_fp = author_fingerprint(&alice.public_key());
        let alice_posts = db.list_signed_objects(None, None, Some(&alice_fp), None, None).unwrap();
        assert_eq!(alice_posts.len(), 2);
    }

    #[test]
    fn count_signed_objects_matches_inserts() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();

        assert_eq!(db.count_signed_objects(None).unwrap(), 0);

        for i in 0..5 {
            let obj = make_signed_object(&kp, "vote_v1", &format!("vote-{i}"));
            db.put_signed_object(&obj, None).unwrap();
        }

        assert_eq!(db.count_signed_objects(None).unwrap(), 5);
        assert_eq!(db.count_signed_objects(Some("vote_v1")).unwrap(), 5);
        assert_eq!(db.count_signed_objects(Some("nonexistent")).unwrap(), 0);
    }

    #[test]
    fn record_to_object_round_trips_canonical_bytes() {
        let db = make_test_storage();
        let kp = DilithiumKeypair::generate().unwrap();
        let original = make_signed_object(&kp, "thread_create", "X");

        let original_canonical = original.to_canonical_bytes().unwrap();
        let original_id = original.object_id().unwrap().to_hex();

        db.put_signed_object(&original, None).unwrap();
        let fetched = db.get_signed_object(&original_id).unwrap().unwrap();
        let recovered = fetched.to_object();

        let recovered_canonical = recovered.to_canonical_bytes().unwrap();
        assert_eq!(original_canonical, recovered_canonical);
        assert_eq!(recovered.object_id().unwrap().to_hex(), original_id);
    }
}

#[cfg(test)]
#[path = "orgs_guard_tests.rs"]
mod orgs_guard_tests;
