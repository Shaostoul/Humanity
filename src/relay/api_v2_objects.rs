//! HTTP API v2: signed objects substrate (Phase 0).
//!
//! Routes:
//! - `POST /api/v2/objects` — submit a signed object (validates signature + stores)
//! - `GET  /api/v2/objects/{object_id}` — fetch one object by hex id; a P2P group's own object
//!   (`group_*`) only through the member's signed read below
//! - `POST /api/v2/objects/{object_id}` — the same, signed by the reader ([`GROUP_READ_PURPOSE`]):
//!   a group's object only for a member of that group
//! - `GET  /api/v2/objects` — list objects with filters, never a P2P group's objects
//! - `GET  /api/v2/objects/count` — count objects (optionally filtered by type; not a group's)
//!   (whoever is banned or muted here: their shops and offers are in none of these reads, and a new
//!   one is refused with 403 and the reason, handlers/market_access.rs)
//! - `POST /api/v2/groups`, `POST /api/v2/groups/{id}/members|messages|epoch|epochs` — a P2P
//!   group's projection, for its members alone, each read signed (BUG-284, 2026-11-07: every one
//!   of these, and the object list, served a group's name, its members and who posted when to
//!   anyone; what is said stays sealed either way, and what the carrying server itself can read
//!   is BUG-261)
//!
//! Object format on the wire: JSON. The fields mirror `humanity_protocol::object::Object`,
//! but binary fields (author_public_key, payload, signature) are base64-encoded for JSON
//! transport.
//!
//! A client MUST canonicalize. This note used to say clients "NEVER need to
//! canonicalize CBOR themselves" and then, in the same sentence, that they
//! "sign their canonical bytes locally", which is a contradiction that reads as
//! permission to skip the hard part. Anyone who believed the first half would
//! have every submission rejected and no idea why. What actually happens:
//!
//! - The server REBUILDS the envelope from the submitted JSON fields and runs it
//!   through `Object::to_canonical_bytes`, which sorts the map keys
//!   (`core::encoding::canonicalize`). It verifies the signature against THAT.
//! - So the bytes a client signs must be the bytes the server rebuilds, which
//!   means the client has to apply the identical canonical encoding. That is
//!   exactly what `web/shared/canonical-cbor.js` and `pq-object.js` exist for,
//!   and why they are locked to the Rust side by KAT tests. A client that signs
//!   a differently-ordered envelope gets a 401 that looks like a key problem.
//! - The `payload` is carried through as the bytes the client sent inside that
//!   envelope; the server never re-encodes it, and the signature covers it as sent.
//!   Since BUG-517 (2026-12-13) a `cbor_canonical_v1` payload must ALSO be exactly
//!   the canonical encoding of what it holds (no repeated key, sorted keys, shortest
//!   integers, no float, nothing left over), or the server refuses it with 400:
//!   each app used to read such bytes its own way (the first of two repeated keys
//!   on the desktop, the last on the website), so the same signed object meant
//!   different things to different readers. `Object::check_canonical`, run by
//!   `put_signed_object` for a submission and a linked server's gossip alike. A
//!   price or a coordinate is decimal text, never a float (market_payloads.rs).
//! - The JSON is read field by field by `humanity_protocol::object::object_from_json`,
//!   the one reader every app shares (the website's twin is pq-object.js
//!   `submissionFields`): nothing is filled in, a number is a whole number up to
//!   2^53 - 1 however it is written, base64 is in its one form. A JSON that does
//!   not read is a 400 "malformed submission". docs/network/object_format.md.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::relay::handlers::market_access;
use crate::relay::relay::RelayState;
use crate::relay::storage::{MAX_SIGNED_OBJECT_PAYLOAD, SignedObjectRecord};

// ── A P2P group's rows, for its members alone (BUG-284, 2026-11-07) ──

/// What a member signs to read a P2P group's rows: `p2p_group_read\n<time>`, fresh for five
/// minutes, in the JSON body of a POST (a Dilithium3 key and signature in an address would pass
/// nginx's 8 KB limit on a request line).
pub const GROUP_READ_PURPOSE: &str = "p2p_group_read";

/// Whether `object_type` is one of a P2P group's own objects (`group_v1`, `group_member_v1`,
/// `group_invite_v1`, `group_join_v1`, `group_disband_v1`, `group_epoch_key_v1`,
/// `group_msg_v1`): never listed to anyone, read by the group's members alone.
pub fn is_group_object(object_type: &str) -> bool {
    object_type.starts_with("group_")
}

/// The body of every signed group read.
#[derive(Debug, Deserialize)]
pub struct GroupReadRequest {
    /// The reader's Dilithium3 public key, hex.
    pub key: String,
    pub timestamp: u64,
    /// Hex Dilithium3 request signature over [`GROUP_READ_PURPOSE`] (`signed_request::request_preimage`).
    pub sig: String,
}

/// An answer that refuses, in words.
fn refused(code: StatusCode, words: &str) -> axum::response::Response {
    (code, Json(serde_json::json!({ "error": words }))).into_response()
}

/// What a read of `target` is signed over (2026-11-21, D5 of the signed-requests round 2):
/// [`GROUP_READ_PURPOSE`] then the group or object it reads, or [`MY_GROUPS`] for the list of
/// one's own groups, so a signature to read one group reads no other (it named no group).
pub fn group_read_purpose(target: &str) -> String {
    format!("{GROUP_READ_PURPOSE}\n{target}")
}

/// The target a read of one's own groups names.
pub const MY_GROUPS: &str = "mine";

/// The reader's public key, when `req` is fresh, signed by it as a request over
/// [`group_read_purpose`] of `target` (never a chat line's shape), and not used before
/// (`signed_request::check`).
async fn signed_reader(state: &RelayState, req: &GroupReadRequest, target: &str) -> Result<Vec<u8>, axum::response::Response> {
    let Ok(pubkey) = hex::decode(&req.key) else {
        return Err(refused(StatusCode::BAD_REQUEST, "The key is not hex."));
    };
    if let Err(why) = crate::relay::signed_request::check(state, &req.key, req.timestamp, &req.sig, &group_read_purpose(target), GROUP_READ_PURPOSE).await {
        return Err(refused(why.status(), &why.words()));
    }
    Ok(pubkey)
}

/// Whether `pubkey` is an active member of `group_id` here (the group's starter is its first).
fn is_member(state: &RelayState, group_id: &str, pubkey: &[u8]) -> bool {
    let fp = crate::relay::storage::author_fingerprint(pubkey);
    state.db.p2p_group_roster(group_id).unwrap_or_default().iter().any(|m| m.member_fp == fp)
}

/// The signed reader of `group_id`'s rows, or the answer that refuses them: 403 for anyone who is
/// not a member, the same whether or not the group exists here (so nobody learns which do).
async fn member_of(state: &RelayState, group_id: &str, req: &GroupReadRequest) -> Result<Vec<u8>, axum::response::Response> {
    let pubkey = signed_reader(state, req, group_id).await?;
    if !is_member(state, group_id, &pubkey) {
        return Err(refused(StatusCode::FORBIDDEN, "Only the group's members read it."));
    }
    Ok(pubkey)
}

/// The group a group object belongs to: a `group_v1`'s own id (the group's id), any other group
/// object's first reference (`references = [ group_id ]`, storage/groups_p2p.rs).
fn group_of(rec: &SignedObjectRecord) -> Option<String> {
    if rec.object_type == "group_v1" {
        return Some(rec.object_id.clone());
    }
    serde_json::from_str::<Vec<String>>(&rec.references_json).ok()?.into_iter().next()
}

// What clients submit to `POST /api/v2/objects` is read by
// `humanity_protocol::object::object_from_json`, the one reader of a signed object's JSON every
// app shares (BUG-517: a serde struct of its own here filled nothing in but read `1.0` as no
// number at all, where the website reads it as 1).

/// JSON wire form of a `SignedObjectRecord` returned by GET endpoints.
#[derive(Debug, Serialize)]
pub struct SignedObjectResponse {
    pub object_id: String,
    pub protocol_version: u64,
    pub object_type: String,
    pub space_id: Option<String>,
    pub channel_id: Option<String>,
    pub author_fp: String,
    pub author_public_key_b64: String,
    pub created_at: Option<u64>,
    pub references: Vec<String>,
    pub payload_schema_version: u64,
    pub payload_encoding: String,
    pub payload_b64: String,
    pub signature_b64: String,
    pub source_server: Option<String>,
    pub received_at: i64,
}

impl From<SignedObjectRecord> for SignedObjectResponse {
    fn from(r: SignedObjectRecord) -> Self {
        let references: Vec<String> =
            serde_json::from_str(&r.references_json).unwrap_or_default();
        Self {
            object_id: r.object_id,
            protocol_version: r.protocol_version,
            object_type: r.object_type,
            space_id: r.space_id,
            channel_id: r.channel_id,
            author_fp: r.author_fp,
            author_public_key_b64: B64.encode(&r.author_pubkey),
            created_at: r.created_at,
            references,
            payload_schema_version: r.payload_schema_version,
            payload_encoding: r.payload_encoding,
            payload_b64: B64.encode(&r.payload),
            signature_b64: B64.encode(&r.signature),
            source_server: r.source_server,
            received_at: r.received_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ObjectAcceptResponse {
    pub object_id: String,
    pub stored: bool,
    pub message: String,
}

/// Outcome of the off-executor ingest closure (see [`post_object`]).
///
/// `put_signed_object` runs the (CPU-bound) ML-DSA-65 verify AND the SQLite
/// write, both inside `spawn_blocking`, then returns a `rusqlite::Error` on
/// any failure. We classify that error here so the async handler can map it
/// back to the SAME HTTP status a client saw before this offload existed:
/// a bad signature was a 401, a malformed key a 400, anything else a 500.
enum IngestError {
    /// Signature verification failed inside `put_signed_object` → HTTP 401
    /// (unchanged from the old inline pre-verify behavior).
    BadSignature(String),
    /// `author_pubkey` was the wrong length → HTTP 400 (client input fault).
    BadPublicKey(String),
    /// A kind-validated payload (provider_v1 / offering_v1) failed its
    /// schema rules, or its authorization chain → HTTP 400 with the
    /// validator's plain-language reason (v0.1140).
    InvalidPayload(String),
    /// A shop or an offer from someone banned or muted here → HTTP 403 with the reason
    /// (handlers/market_access.rs).
    KeptOut(&'static str),
    /// object_id computation or a genuine storage fault → HTTP 500.
    Storage(String),
    /// Payload exceeded `MAX_SIGNED_OBJECT_PAYLOAD` → HTTP 413.
    TooLarge(String),
    /// Its writer may not publish it here (this server's books, by anyone but its owner) → HTTP 403.
    NotAllowed(String),
}

/// `POST /api/v2/objects`
///
/// Validates signature, computes object_id, stores. Returns the canonical object_id.
/// Idempotent: re-submitting the same object returns `stored: false`.
///
/// Concurrency: the ML-DSA-65 signature verify is CPU-bound and used to run
/// inline on the tokio worker pool (it ran TWICE — once here as a pre-check
/// and again inside `put_signed_object`). We now drop the redundant pre-check
/// and run the single authoritative verify + the DB write together inside
/// `tokio::task::spawn_blocking`, so a burst of object submissions can't starve
/// the async executor. `put_signed_object` itself rejects a bad signature
/// (returns `Err`) before ANY row is written — see
/// `storage/signed_objects.rs` `put_signed_object` and its
/// `put_rejects_tampered_object` test — so removing the pre-check does not
/// weaken the guarantee that an unverifiable object is never stored.
pub async fn post_object(
    State(state): State<Arc<RelayState>>,
    Json(submission): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Read the one way every app reads a signed object (BUG-517): nothing filled in, whole
    // numbers however written, base64 in its one form. Its one form beyond that (the payload, the
    // encoding, the numbers' range) is checked by put_signed_object below, for gossip too.
    let object = match humanity_protocol::object::object_from_json(&submission) {
        Ok(o) => o,
        Err(e) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                "error": format!("malformed submission: {e}")
            })))
                .into_response();
        }
    };

    // Per-author submission quota (audit 2026-06-12). The signature is verified
    // below (so the author key can't be spoofed), but a holder of one valid key
    // could otherwise flood the DB with unlimited DISTINCT objects. Cap the rate
    // per author in a sliding window; over the cap → 429. Mirrors the
    // identify_rate pattern (compute under the lock, drop the guard before any
    // await). Keyed by a short hash of the author key so the map keys stay small.
    {
        use std::time::Instant;
        const OBJECT_SUBMIT_WINDOW_SECS: u64 = 60;
        const OBJECT_SUBMIT_MAX: usize = 30; // generous for legit votes/vouches/recovery; kills floods
        const OBJECT_RATE_MAP_CAP: usize = 50_000; // bound distinct-author growth
        let fp = {
            use sha2::{Digest, Sha256};
            let mut h = Sha256::new();
            h.update(&object.author_public_key);
            hex::encode(&h.finalize()[..8])
        };
        let over_limit = {
            let mut rate = state.object_submit_rate.lock().unwrap();
            let now = Instant::now();
            // Occasional global prune so a churn of distinct authors can't grow
            // the map without bound (drop keys whose timestamps are all stale).
            if rate.len() > OBJECT_RATE_MAP_CAP {
                rate.retain(|_, times| {
                    times.retain(|t| now.duration_since(*t).as_secs() < OBJECT_SUBMIT_WINDOW_SECS);
                    !times.is_empty()
                });
            }
            let times = rate.entry(fp).or_default();
            times.retain(|t| now.duration_since(*t).as_secs() < OBJECT_SUBMIT_WINDOW_SECS);
            if times.len() >= OBJECT_SUBMIT_MAX {
                true
            } else {
                times.push(now);
                false
            }
        };
        if over_limit {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({
                    "error": format!(
                        "submission rate limit: max {OBJECT_SUBMIT_MAX} objects per {OBJECT_SUBMIT_WINDOW_SECS}s per author"
                    )
                })),
            )
                .into_response();
        }
    }

    // Reject an oversized payload BEFORE the expensive signature verify (audit hunt
    // 2026-06-12: the per-author count quota does not bound bytes). The storage
    // chokepoint (`put_signed_object`) enforces the same cap for the gossip path.
    if object.payload.len() > MAX_SIGNED_OBJECT_PAYLOAD {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(serde_json::json!({
                "error": format!(
                    "payload too large: {} bytes (max {MAX_SIGNED_OBJECT_PAYLOAD})",
                    object.payload.len()
                )
            })),
        )
            .into_response();
    }

    // Run the CPU-bound verify + the DB write off the async executor. The
    // closure must be `'static + Send`, so we clone the `Arc<RelayState>` and
    // move the owned `object` in; the object is handed back out so the
    // (rare) gossip path below can reuse it without an extra clone.
    let state_blocking = state.clone();
    let join = tokio::task::spawn_blocking(move || {
        // Compute the canonical id first (cheap relative to the verify, but
        // also CPU-bound CBOR encoding — keep it off the executor too).
        let object_id = object
            .object_id()
            .map_err(|e| IngestError::Storage(format!("object_id computation failed: {e}")))?
            .to_hex();
        // Told only to whoever signed it: anyone knows a person's key, and nobody else is to learn
        // from this door that they are banned or muted.
        if let Some(words) = market_access::object_refusal(&state_blocking.db, &object) {
            return Err(match object.verify_signature() {
                Ok(()) => IngestError::KeptOut(words),
                Err(e) => IngestError::BadSignature(e.to_string()),
            });
        }
        // A vote that would not be counted is refused, in words, instead of being stored and called
        // recorded (2027-01-01): too early, too late, no such answer, or nobody who joined here.
        if let Some(words) = state_blocking.db.vote_refusal(&object, crate::relay::storage::now_millis() as i64) {
            return Err(match object.verify_signature() {
                Ok(()) => IngestError::KeptOut(words),
                Err(e) => IngestError::BadSignature(e.to_string()),
            });
        }
        // Single authoritative verify happens INSIDE put_signed_object; a bad
        // signature returns Err here and nothing is written.
        match state_blocking.db.put_signed_object(&object, None) {
            Ok(stored) => Ok((object, object_id, stored)),
            Err(e) => {
                // `put_signed_object` wraps a verify failure as a
                // `ToSqlConversionFailure` whose message begins with
                // "signature verification failed:" (see signed_objects.rs),
                // and a wrong-length key as "author_pubkey must be ... bytes".
                // Classify on those stable, same-crate markers so the client
                // keeps seeing 401 / 400 (not a blanket 500) — the exact
                // status codes the old inline pre-verify produced.
                let msg = e.to_string();
                if msg.contains("signature verification failed") {
                    Err(IngestError::BadSignature(msg))
                } else if msg.contains("author_pubkey must be") {
                    Err(IngestError::BadPublicKey(msg))
                } else if msg.contains("payload too large") {
                    Err(IngestError::TooLarge(msg))
                } else if msg.contains(crate::relay::storage::server_books::NOT_THE_OWNER) {
                    Err(IngestError::NotAllowed(msg))
                } else if msg.contains(crate::relay::storage::NOT_IN_ITS_ONE_FORM)
                    || msg.contains("invalid provider_v1 payload")
                    || msg.contains("invalid offering_v1 payload")
                    || msg.contains("offering author does not match")
                    || msg.contains("provider root is not stored")
                    || msg.contains("not a provider_v1")
                    || msg.contains("group key refused")
                    || msg.contains("invalid recovery_share_v1")
                    || msg.contains(crate::relay::storage::server_books::REFUSED)
                {
                    Err(IngestError::InvalidPayload(msg))
                } else {
                    Err(IngestError::Storage(format!("storage error: {e}")))
                }
            }
        }
    });

    let (object, object_id, stored) = match join.await {
        Ok(Ok(triple)) => triple,
        Ok(Err(IngestError::BadSignature(msg))) => {
            return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({
                "error": format!("signature verification failed: {msg}")
            })))
                .into_response();
        }
        Ok(Err(IngestError::KeptOut(words))) => return refused(StatusCode::FORBIDDEN, words),
        Ok(Err(IngestError::BadPublicKey(msg))) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                "error": msg
            })))
                .into_response();
        }
        Ok(Err(IngestError::InvalidPayload(msg))) => {
            return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
                "error": msg
            })))
                .into_response();
        }
        Ok(Err(IngestError::Storage(msg))) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": msg
            })))
                .into_response();
        }
        Ok(Err(IngestError::NotAllowed(msg))) => {
            return (StatusCode::FORBIDDEN, Json(serde_json::json!({
                "error": msg
            })))
                .into_response();
        }
        Ok(Err(IngestError::TooLarge(msg))) => {
            return (StatusCode::PAYLOAD_TOO_LARGE, Json(serde_json::json!({
                "error": msg
            })))
                .into_response();
        }
        // The blocking task panicked or was cancelled — surface as 500.
        Err(join_err) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
                "error": format!("ingest task failed: {join_err}")
            })))
                .into_response();
        }
    };

    // Phase 3 PR 1: gossip newly-stored locally-submitted objects to peers.
    // Already-known objects (stored == false) are not re-gossiped. A piece of a recovery
    // setup never is: it stays on the server it was given to (storage/recovery.rs).
    if stored && object.object_type != humanity_protocol::recovery::SHARE_OBJECT_TYPE {
        let state_clone = state.clone();
        tokio::spawn(async move {
            crate::relay::handlers::federation::gossip_signed_object(
                &state_clone,
                &object,
                None, // locally submitted — no peer to exclude
            )
            .await;
        });
    }
    (
        StatusCode::OK,
        Json(serde_json::to_value(ObjectAcceptResponse {
            object_id,
            stored,
            message: if stored {
                "object stored".into()
            } else {
                "object already known (no-op)".into()
            },
        }).unwrap_or_default()),
    )
        .into_response()
}

/// A P2P group's rows for its members alone (BUG-284).
#[cfg(test)]
#[path = "group_reads_tests.rs"]
mod group_reads_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// A vote_v1 submission built by the WEB stack exactly as the browser
    /// sends it: web/shared/pq-object.js `buildVoteV1` over the KAT-locked
    /// canonical-cbor.js, signed with the vendored noble Dilithium3 bundle
    /// using the canonical KAT identity (master seed [7u8; 32], same as
    /// pq_crypto::dilithium_cross_language_kat). Frozen 2026-07-01; ML-DSA
    /// signing is hedged so the signature differs from the Rust fixture, but
    /// VERIFY is deterministic, so a frozen valid submission stays valid.
    ///
    /// This test drives the frozen JSON through the SAME read and checks
    /// `POST /api/v2/objects` uses (`object_from_json`, `check_canonical`,
    /// `verify_signature`), proving the full wire layer end-to-end: field
    /// names, base64 encoding, canonical signable bytes, and RustCrypto
    /// accepting a noble-produced signature. If this fails, every web-cast
    /// governance vote 401s — DO NOT SHIP.
    #[test]
    fn js_built_vote_submission_verifies_through_the_wire_path() {
        let json = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/crates/humanity-protocol/src/pq_kat_vote_submission.json"));
        let obj = humanity_protocol::object::object_from_json(&serde_json::from_str(json).unwrap())
            .expect("the fixture reads as a signed object");
        assert_eq!(obj.object_type, "vote_v1");
        assert_eq!(
            obj.references,
            vec!["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string()]
        );
        obj.check_canonical().expect("the website's vote is in its one form");
        obj.verify_signature()
            .expect("JS-built vote submission must verify under the relay's Dilithium check");

        // The payload decodes to {choice: "yes"}.
        let payload = humanity_protocol::encoding::from_canonical_bytes(&obj.payload)
            .expect("payload is canonical CBOR");
        let choice = match &payload {
            ciborium::Value::Map(entries) => entries.iter().find_map(|(k, v)| match (k, v) {
                (ciborium::Value::Text(k), ciborium::Value::Text(v)) if k.as_str() == "choice" => {
                    Some(v.clone())
                }
                _ => None,
            }),
            _ => None,
        };
        assert_eq!(choice.as_deref(), Some("yes"));

        // Tamper guard: flipping one payload byte must break verification
        // (proves the verify above is not a no-op for this fixture).
        let mut bad = obj.clone();
        bad.payload[0] ^= 0x01;
        assert!(bad.verify_signature().is_err(), "tampered payload must not verify");
    }

    /// THE SHARED FIXTURE AT THE RELAY'S DOOR (BUG-517): every signed object in
    /// scripts/tests/fixtures/signed-object-canonical-v1.json, posted to `POST /api/v2/objects`
    /// through the relay's own routes, is kept (200, the same id, stored with the same payload) or
    /// refused (a 4xx, nothing stored) exactly as the website's verifyObjectSubmission and the
    /// desktop's verify_submission_json keep or refuse it.
    ///
    /// Red first, 2026-12-13, with post_object and put_signed_object as they were at feb0a73f5: 9 of
    /// the 21 answered otherwise. The payloads with a repeated key, unsorted keys, a float amount and
    /// bytes left over, no payload at all, the encoding the protocol does not define and the time past
    /// 2^53 - 1 were stored (200); the versions written 1.0 and 1e0 and the field written twice, which
    /// the website and the desktop keep, were refused 422 by the serde struct it read with.
    #[tokio::test]
    async fn the_relay_door_reads_the_shared_fixture_alike() {
        use humanity_protocol::encoding::{fixture, from_canonical_bytes};
        use tower::ServiceExt;
        let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("door_fixture")));
        let app = crate::relay::build_router(state.clone());
        let mut wrong = Vec::new();
        for c in fixture::signed_object_canonical()["objects"].as_array().unwrap() {
            let name = c["name"].as_str().unwrap();
            let req = axum::http::Request::post("/api/v2/objects")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(c["text"].as_str().unwrap().to_string()))
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let code = res.status();
            let body: serde_json::Value = serde_json::from_slice(&axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap()).unwrap_or_default();
            let kept = code == StatusCode::OK;
            if kept != c["keep"].as_bool().unwrap() {
                wrong.push(format!("{name}: {code} {body}"));
                continue;
            }
            if !kept {
                if !code.is_client_error() {
                    wrong.push(format!("{name}: refused with {code}, not as the sender's mistake"));
                }
                continue;
            }
            if body["object_id"] != c["object_id"] {
                wrong.push(format!("{name}: object id {}", body["object_id"]));
                continue;
            }
            let stored = state.db.get_signed_object(c["object_id"].as_str().unwrap()).unwrap().expect("a kept object is stored");
            let payload = if c["payload"].is_null() { serde_json::Value::Null } else { from_canonical_bytes(&stored.payload).map(|p| fixture::tagged(&p)).unwrap_or_default() };
            if payload != c["payload"] {
                wrong.push(format!("{name}: stored payload {payload}"));
            }
        }
        assert!(wrong.is_empty(), "kept or refused otherwise than the record says: {wrong:#?}");
        let kept = fixture::signed_object_canonical()["objects"].as_array().unwrap().iter().filter(|c| c["keep"].as_bool().unwrap()).count();
        assert_eq!(state.db.count_signed_objects(None).unwrap() as usize, kept, "nothing refused was stored");
    }
}

/// One stored object as these reads find it: a shop or an offer the market leaves out is not found.
fn shown_object(state: &RelayState, object_id: &str) -> Result<Option<SignedObjectRecord>, rusqlite::Error> {
    Ok(state.db.get_signed_object(object_id)?.filter(|rec| !market_access::hides(&state.db, rec)))
}

/// `GET /api/v2/objects/{object_id}`
pub async fn get_object_by_id(
    State(state): State<Arc<RelayState>>,
    Path(object_id): Path<String>,
) -> impl IntoResponse {
    match shown_object(&state, &object_id) {
        // A group's object only to its members, through the signed POST (BUG-284).
        Ok(Some(rec)) if is_group_object(&rec.object_type) => refused(
            StatusCode::UNAUTHORIZED,
            "A group's objects are read by its members: POST this address with your signature.",
        ),
        Ok(Some(rec)) => (
            StatusCode::OK,
            Json(serde_json::to_value(SignedObjectResponse::from(rec)).unwrap_or_default()),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "not found"})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage error: {e}")})),
        )
            .into_response(),
    }
}

/// `POST /api/v2/objects/{object_id}` — one object, read signed ([`GROUP_READ_PURPOSE`]): a group's
/// object only for a member of that group (403 otherwise, and for a group object whose group is
/// not known here), any other object as `GET` gives it.
pub async fn read_object_signed(
    State(state): State<Arc<RelayState>>,
    Path(object_id): Path<String>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    let pubkey = match signed_reader(&state, &req, &object_id).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match shown_object(&state, &object_id) {
        Ok(Some(rec)) => {
            if is_group_object(&rec.object_type) && !group_of(&rec).is_some_and(|g| is_member(&state, &g, &pubkey)) {
                return refused(StatusCode::FORBIDDEN, "Only the group's members read it.");
            }
            (StatusCode::OK, Json(serde_json::to_value(SignedObjectResponse::from(rec)).unwrap_or_default())).into_response()
        }
        Ok(None) => refused(StatusCode::NOT_FOUND, "not found"),
        Err(e) => refused(StatusCode::INTERNAL_SERVER_ERROR, &format!("storage error: {e}")),
    }
}

/// Query params for `GET /api/v2/objects`.
#[derive(Debug, Deserialize)]
pub struct ListObjectsQuery {
    pub object_type: Option<String>,
    pub space_id: Option<String>,
    pub author_fp: Option<String>,
    pub since_received: Option<i64>,
    pub limit: Option<usize>,
}

/// `GET /api/v2/objects` — list with filters.
pub async fn list_objects(
    State(state): State<Arc<RelayState>>,
    Query(q): Query<ListObjectsQuery>,
) -> impl IntoResponse {
    match state.db.list_signed_objects(
        q.object_type.as_deref(),
        q.space_id.as_deref(),
        q.author_fp.as_deref(),
        q.since_received,
        q.limit,
    ) {
        Ok(rows) => {
            // Never a P2P group's objects: they are read by its members, signed (BUG-284).
            let body: Vec<SignedObjectResponse> =
                rows.into_iter().filter(|r| !is_group_object(&r.object_type)).map(SignedObjectResponse::from).collect();
            (StatusCode::OK, Json(serde_json::to_value(body).unwrap_or_default())).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage error: {e}")})),
        )
            .into_response(),
    }
}

/// Query params for `GET /api/v2/objects/count`.
#[derive(Debug, Deserialize)]
pub struct CountObjectsQuery {
    pub object_type: Option<String>,
}

/// `GET /api/v2/objects/count`.
pub async fn count_objects(
    State(state): State<Arc<RelayState>>,
    Query(q): Query<CountObjectsQuery>,
) -> impl IntoResponse {
    // How many groups or group messages this server carries is the groups' own business (BUG-284).
    if q.object_type.as_deref().is_some_and(is_group_object) {
        return refused(StatusCode::FORBIDDEN, "A group's objects are not counted for anyone but its members.");
    }
    match state.db.count_signed_objects(q.object_type.as_deref()) {
        Ok(n) => (StatusCode::OK, Json(serde_json::json!({"count": n}))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage error: {e}")})),
        )
            .into_response(),
    }
}

/// A P2P group + its current roster, as seen by the relay's projection.
#[derive(Debug, Serialize)]
pub struct P2pGroupView {
    pub group_id: String,
    pub name: String,
    /// Active member public keys, hex-encoded.
    pub members: Vec<String>,
    /// Whether the requesting `pubkey` is this group's creator — gates the
    /// client's "Disband group" action (everyone can Leave; only the creator
    /// can Disband). Computed server-side so the client needs no extra fetch.
    pub is_creator: bool,
}

/// `POST /api/v2/groups` — the P2P groups the signed reader is in, each with its current roster,
/// read from the projection (docs/design/p2p-groups.md Phase 1). Read-only convenience view; the
/// authority is the signed objects. Signed ([`GROUP_READ_PURPOSE`]) since BUG-284: until then
/// `GET ?pubkey=` named anyone's groups, with their names and members, to whoever asked with the
/// key, and keys are public.
pub async fn my_p2p_groups(
    State(state): State<Arc<RelayState>>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    let pubkey = match signed_reader(&state, &req, MY_GROUPS).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let my_fp = crate::relay::storage::author_fingerprint(&pubkey);
    let groups = state.db.p2p_groups_for_member(&pubkey).unwrap_or_default();
    let out: Vec<P2pGroupView> = groups
        .into_iter()
        .map(|(group_id, name)| {
            let members = state
                .db
                .p2p_group_roster(&group_id)
                .unwrap_or_default()
                .into_iter()
                .map(|m| m.member_pubkey.iter().map(|b| format!("{b:02x}")).collect::<String>())
                .collect();
            let is_creator = state
                .db
                .p2p_group_creator_fp(&group_id)
                .ok()
                .flatten()
                .map(|c| c == my_fp)
                .unwrap_or(false);
            P2pGroupView { group_id, name, members, is_creator }
        })
        .collect();
    (StatusCode::OK, Json(serde_json::json!({"groups": out}))).into_response()
}

/// `GET /api/v2/groups/{group_id}/members` — the roster with each member's
/// key card (2026-10-22, core/key_card.rs; null for a member with none here),
/// so a sender can check each member's Kyber key is really theirs and seal the
/// epoch group key to every member. Public keys only — no secrets. The cards
/// are inline because a group is small; the member lists carry only times.
pub async fn group_member_keys(
    State(state): State<Arc<RelayState>>,
    Path(group_id): Path<String>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    if let Err(r) = member_of(&state, &group_id, &req).await {
        return r;
    }
    let roster = state.db.p2p_group_roster(&group_id).unwrap_or_default();
    let members: Vec<serde_json::Value> = roster
        .into_iter()
        .map(|m| {
            let pubkey_hex: String = m.member_pubkey.iter().map(|b| format!("{b:02x}")).collect();
            // Cards are keyed by the Dilithium identity hex.
            let card = state.db.get_key_card(&pubkey_hex).ok().flatten().map(|c| humanity_protocol::key_card::card_json(&c));
            serde_json::json!({ "pubkey": pubkey_hex, "key_card": card })
        })
        .collect();
    (StatusCode::OK, Json(serde_json::json!({ "members": members }))).into_response()
}

/// `GET /api/v2/groups/{group_id}/messages` — the group's encrypted messages
/// (full signed objects; the relay cannot decrypt them): the newest 200, in
/// time order, oldest first (storage `p2p_group_message_ids`).
pub async fn group_messages(
    State(state): State<Arc<RelayState>>,
    Path(group_id): Path<String>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    if let Err(r) = member_of(&state, &group_id, &req).await {
        return r;
    }
    let ids = state.db.p2p_group_message_ids(&group_id, 200).unwrap_or_default();
    let mut out: Vec<SignedObjectResponse> = Vec::with_capacity(ids.len());
    for id in ids {
        if let Ok(Some(rec)) = state.db.get_signed_object(&id) {
            out.push(SignedObjectResponse::from(rec));
        }
    }
    (StatusCode::OK, Json(serde_json::json!({ "messages": out }))).into_response()
}

/// `GET /api/v2/groups/{group_id}/epoch` — the latest `group_epoch_key_v1`
/// object, so a member can unseal the current group key.
pub async fn group_epoch_key(
    State(state): State<Arc<RelayState>>,
    Path(group_id): Path<String>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    if let Err(r) = member_of(&state, &group_id, &req).await {
        return r;
    }
    match state.db.p2p_group_latest_epoch_object(&group_id) {
        Ok(Some(oid)) => match state.db.get_signed_object(&oid) {
            Ok(Some(rec)) => (
                StatusCode::OK,
                Json(serde_json::to_value(SignedObjectResponse::from(rec)).unwrap_or_default()),
            )
                .into_response(),
            _ => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "epoch object missing"})))
                .into_response(),
        },
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "no epoch key yet"})))
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage error: {e}")})),
        )
            .into_response(),
    }
}

/// `GET /api/v2/groups/{group_id}/epochs` — ALL `group_epoch_key_v1` objects
/// (oldest→newest), so a member can unseal every epoch key they were sealed
/// into and decrypt the FULL message history. After a re-key, messages from an
/// earlier epoch can only be opened with that epoch's key — the latest key alone
/// (the `/epoch` endpoint) is insufficient, so this returns the whole set. The
/// relay still cannot decrypt anything (these are sealed, signed objects).
pub async fn group_epoch_keys(
    State(state): State<Arc<RelayState>>,
    Path(group_id): Path<String>,
    Json(req): Json<GroupReadRequest>,
) -> impl IntoResponse {
    if let Err(r) = member_of(&state, &group_id, &req).await {
        return r;
    }
    let ids = state.db.p2p_group_all_epoch_objects(&group_id).unwrap_or_default();
    let mut out: Vec<SignedObjectResponse> = Vec::with_capacity(ids.len());
    for id in ids {
        if let Ok(Some(rec)) = state.db.get_signed_object(&id) {
            out.push(SignedObjectResponse::from(rec));
        }
    }
    (StatusCode::OK, Json(serde_json::json!({ "epochs": out }))).into_response()
}
