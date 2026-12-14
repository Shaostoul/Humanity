//! The Humanity Network object model (post-quantum).
//!
//! All shareable content is represented as immutable signed objects.
//! See `docs/network/object_format.md` for the canonical format spec.
//!
//! As of Phase 0, all object signing uses **ML-DSA-65 (Dilithium3)**, FIPS 204.
//! Ed25519 is only retained for the one-time legacy migration bridge and the
//! optional Solana wallet module — neither of which use this Object type.
//!
//! An object is a CBOR map with these fields:
//! - protocol_version: integer
//! - object_type: text
//! - space_id: optional text
//! - channel_id: optional text
//! - author_public_key: bytes (1952 bytes, Dilithium3)
//! - created_at: optional integer (informational only)
//! - references: array of text (object_id hex strings)
//! - payload_schema_version: integer
//! - payload_encoding: text
//! - payload: bytes
//! - signature: bytes (3309 bytes, Dilithium3)

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use ciborium::Value;

use crate::encoding::{cbor_bytes, cbor_int, cbor_text, from_canonical_bytes, to_canonical_bytes};
use crate::error::Result;
use crate::hash::Hash;
use crate::strict_json::{canonical_b64, whole_number, MAX_SAFE_INTEGER};
use crate::pq_crypto::{
    self, DILITHIUM_PK_LEN, DILITHIUM_SIG_LEN, DilithiumKeypair,
};

/// Current protocol version.
pub const PROTOCOL_VERSION: u64 = 1;

/// Payload encoding: plaintext canonical CBOR.
pub const PAYLOAD_ENCODING_PLAINTEXT: &str = "cbor_canonical_v1";

/// Payload encoding: encrypted (XChaCha20-Poly1305).
pub const PAYLOAD_ENCODING_ENCRYPTED: &str = "xchacha20poly1305_v1";

/// A signed, immutable Humanity Network object.
///
/// Signature uses ML-DSA-65 (Dilithium3). The 1952-byte public key and 3309-byte
/// signature are stored as `Vec<u8>` because they are too large to be ergonomic
/// as fixed-size arrays.
#[derive(Debug, Clone)]
pub struct Object {
    /// Protocol version (currently 1).
    pub protocol_version: u64,
    /// The type of this object (e.g., "thread_create", "post", "vc", "vouch_v1").
    pub object_type: String,
    /// Space this object belongs to (optional).
    pub space_id: Option<String>,
    /// Channel within the space (optional).
    pub channel_id: Option<String>,
    /// Author's Dilithium3 public key (1952 bytes).
    pub author_public_key: Vec<u8>,
    /// Informational timestamp (not trusted for ordering).
    pub created_at: Option<u64>,
    /// References to other objects by object_id hex.
    pub references: Vec<String>,
    /// Schema version for the payload.
    pub payload_schema_version: u64,
    /// Payload encoding type.
    pub payload_encoding: String,
    /// Payload bytes (plaintext CBOR or ciphertext).
    pub payload: Vec<u8>,
    /// Dilithium3 signature (3309 bytes).
    pub signature: Vec<u8>,
}

impl Object {
    /// Convert this object to a canonical CBOR Value (map).
    fn to_cbor_value(&self) -> Value {
        let mut entries: Vec<(Value, Value)> = Vec::new();

        entries.push((cbor_text("author_public_key"), cbor_bytes(&self.author_public_key)));

        if let Some(ref ch) = self.channel_id {
            entries.push((cbor_text("channel_id"), cbor_text(ch)));
        }

        if let Some(ts) = self.created_at {
            entries.push((cbor_text("created_at"), cbor_int(ts)));
        }

        entries.push((cbor_text("object_type"), cbor_text(&self.object_type)));
        entries.push((cbor_text("payload"), cbor_bytes(&self.payload)));
        entries.push((cbor_text("payload_encoding"), cbor_text(&self.payload_encoding)));
        entries.push((cbor_text("payload_schema_version"), cbor_int(self.payload_schema_version)));
        entries.push((cbor_text("protocol_version"), cbor_int(self.protocol_version)));

        let refs = Value::Array(
            self.references.iter().map(|r| cbor_text(r)).collect(),
        );
        entries.push((cbor_text("references"), refs));

        entries.push((cbor_text("signature"), cbor_bytes(&self.signature)));

        if let Some(ref sid) = self.space_id {
            entries.push((cbor_text("space_id"), cbor_text(sid)));
        }

        Value::Map(entries)
    }

    /// Encode this object to canonical CBOR bytes.
    /// These bytes define the object_id and are what gets signed.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>> {
        let value = self.to_cbor_value();
        to_canonical_bytes(&value)
    }

    /// Compute this object's identifier: BLAKE3(canonical_bytes).
    pub fn object_id(&self) -> Result<Hash> {
        let bytes = self.to_canonical_bytes()?;
        Ok(Hash::digest(&bytes))
    }

    /// Get the bytes that need to be signed.
    /// This is the canonical encoding with an empty signature field.
    fn signable_bytes(&self) -> Result<Vec<u8>> {
        let mut unsigned = self.clone();
        // Empty signature for canonical encoding pre-sig; same length placeholder
        // ensures the field is present in the map.
        unsigned.signature = vec![0u8; DILITHIUM_SIG_LEN];
        unsigned.to_canonical_bytes()
    }

    /// Verify this object's signature against its author_public_key.
    pub fn verify_signature(&self) -> Result<()> {
        let message = self.signable_bytes()?;
        pq_crypto::verify_dilithium(&self.author_public_key, &message, &self.signature)
    }

    /// Why no app keeps this object, or `Ok` (BUG-517, 2026-12-13): the rule the relay applies at
    /// its door (`put_signed_object`, a submission and a linked server's gossip alike) and the
    /// desktop and the website apply to what they are handed (the website's twin is pq-object.js
    /// `objectProblem`), so the three keep the same objects:
    /// - every number at most 2^53 - 1 ([`MAX_SAFE_INTEGER`]), the largest the website reads exactly (the
    ///   relay used to keep any u64, and store one past i64 as a negative number);
    /// - a payload encoding the protocol defines: [`PAYLOAD_ENCODING_PLAINTEXT`], or
    ///   [`PAYLOAD_ENCODING_ENCRYPTED`], whose bytes are opaque;
    /// - a `cbor_canonical_v1` payload exactly the canonical encoding of what it holds
    ///   ([`from_canonical_bytes`]): a repeated key, unsorted keys, a float or bytes left over,
    ///   which each app used to read its own way, are refused at the door.
    ///
    /// The signature is not checked here ([`Object::verify_signature`]): the envelope it covers is
    /// rebuilt from the fields read the one way, the payload inside it the bytes as sent, never
    /// re-encoded.
    pub fn check_canonical(&self) -> std::result::Result<(), String> {
        if self.protocol_version > MAX_SAFE_INTEGER || self.payload_schema_version > MAX_SAFE_INTEGER || self.created_at.is_some_and(|t| t > MAX_SAFE_INTEGER) {
            return Err("a number past 2^53 - 1".into());
        }
        match self.payload_encoding.as_str() {
            PAYLOAD_ENCODING_PLAINTEXT => from_canonical_bytes(&self.payload).map(|_| ()).map_err(|e| format!("the payload is not canonical CBOR ({e})")),
            PAYLOAD_ENCODING_ENCRYPTED => Ok(()),
            other => Err(format!("the payload encoding {other:?} is not one the protocol defines")),
        }
    }
}

// ── The JSON form (POST /api/v2/objects, a peer's push, a served object, a carried text) ──

/// One signed object as the JSON every app sends (`POST /api/v2/objects`, a peer's push, an
/// organisation's carried text): binary fields in standard base64, the optional ones only when
/// present. Moved here from org.rs in BUG-517.
pub fn object_to_json(o: &Object) -> serde_json::Value {
    let mut v = serde_json::json!({
        "protocol_version": o.protocol_version,
        "object_type": o.object_type,
        "author_public_key_b64": B64.encode(&o.author_public_key),
        "references": o.references,
        "payload_schema_version": o.payload_schema_version,
        "payload_encoding": o.payload_encoding,
        "payload_b64": B64.encode(&o.payload),
        "signature_b64": B64.encode(&o.signature),
    });
    if let Some(t) = o.created_at {
        v["created_at"] = serde_json::json!(t);
    }
    if let Some(s) = &o.space_id {
        v["space_id"] = serde_json::json!(s);
    }
    if let Some(c) = &o.channel_id {
        v["channel_id"] = serde_json::json!(c);
    }
    v
}

/// The object a submission-shaped JSON value holds, read field by field the one way every app reads
/// it, or why not: the relay's door (`post_object`), the desktop's reader of what it is handed
/// ([`verified_object_from_json`]) and an organisation's carried text (org.rs `parse_bundle`); the
/// website's twin is pq-object.js `submissionFields` (BUG-516 for organisations, BUG-517 for every
/// signed object). Its id and signature are worked out over the canonical encoding of these fields,
/// so a field two apps read differently would give one object two ids, or a signature that checks
/// in one app only. Each field is exactly its kind or the object is refused, none filled in: the
/// three numbers whole numbers from 0 to 2^53 - 1 however the carrier wrote them ([`whole_number`]:
/// the website reads the carrier with JSON.parse, where `1.0` IS `1`); `space_id`, `channel_id`
/// absent, null or text, `created_at` absent, null or a number; the bytes in standard base64 in its
/// one spelling ([`canonical_b64`]: padded, no spaces or line breaks, nothing in the unused bits). The
/// two helpers are strict_json.rs's, the website's strict-json.js twins. A field written twice counts as its last, as
/// serde_json and the website's JSON.parse both read it; other fields (a served object's
/// `object_id`, `received_at`) are not read.
pub fn object_from_json(v: &serde_json::Value) -> std::result::Result<Object, String> {
    let s = |k: &str| v[k].as_str().map(str::to_string).ok_or_else(|| format!("object: no {k}"));
    let n = |k: &str| whole_number(&v[k]).ok_or_else(|| format!("object: {k} is not a whole number up to 2^53 - 1"));
    let b = |k: &str| -> std::result::Result<Vec<u8>, String> { canonical_b64(&s(k)?).ok_or_else(|| format!("object: {k} is not base64 in its one spelling")) };
    let optional_text = |k: &str| match &v[k] {
        serde_json::Value::Null => Ok(None),
        serde_json::Value::String(t) => Ok(Some(t.clone())),
        _ => Err(format!("object: {k} is not text")),
    };
    Ok(Object {
        protocol_version: n("protocol_version")?,
        object_type: s("object_type")?,
        space_id: optional_text("space_id")?,
        channel_id: optional_text("channel_id")?,
        author_public_key: b("author_public_key_b64")?,
        created_at: match &v["created_at"] {
            serde_json::Value::Null => None,
            t => Some(whole_number(t).ok_or("object: created_at is not a whole number up to 2^53 - 1")?),
        },
        references: v["references"]
            .as_array()
            .ok_or("object: no references")?
            .iter()
            .map(|r| r.as_str().map(str::to_string).ok_or_else(|| "object: a reference is not text".to_string()))
            .collect::<std::result::Result<_, _>>()?,
        payload_schema_version: n("payload_schema_version")?,
        payload_encoding: s("payload_encoding")?,
        payload: b("payload_b64")?,
        signature: b("signature_b64")?,
    })
}

/// A signed object handed over as JSON, read and checked the way every app checks one: read by
/// [`object_from_json`], in its one form ([`Object::check_canonical`]) and correctly signed. The
/// desktop's one reader of a signed object it is handed (a peer's push, `api_v2::verify_submission_json`;
/// the owner's signed check, `owner::check_action`); the relay reads with [`object_from_json`] and
/// checks the rest in `put_signed_object`; the website's twin is pq-object.js `verifyObjectSubmission`.
/// All three are held to one answer by scripts/tests/fixtures/signed-object-canonical-v1.json.
pub fn verified_object_from_json(v: &serde_json::Value) -> std::result::Result<Object, String> {
    let o = object_from_json(v)?;
    o.check_canonical()?;
    o.verify_signature().map_err(|e| format!("object: the signature does not check ({e})"))?;
    Ok(o)
}

/// Builder for creating and signing new objects.
pub struct ObjectBuilder {
    object_type: String,
    space_id: Option<String>,
    channel_id: Option<String>,
    created_at: Option<u64>,
    references: Vec<String>,
    payload_schema_version: u64,
    payload_encoding: String,
    payload: Vec<u8>,
}

impl ObjectBuilder {
    /// Create a new builder for the given object type.
    pub fn new(object_type: &str) -> Self {
        Self {
            object_type: object_type.to_string(),
            space_id: None,
            channel_id: None,
            created_at: None,
            references: Vec::new(),
            payload_schema_version: 1,
            payload_encoding: PAYLOAD_ENCODING_PLAINTEXT.to_string(),
            payload: Vec::new(),
        }
    }

    /// Set the space ID.
    pub fn space_id(mut self, id: &str) -> Self {
        self.space_id = Some(id.to_string());
        self
    }

    /// Set the channel ID.
    pub fn channel_id(mut self, id: &str) -> Self {
        self.channel_id = Some(id.to_string());
        self
    }

    /// Set the informational timestamp.
    pub fn created_at(mut self, ts: u64) -> Self {
        self.created_at = Some(ts);
        self
    }

    /// Add a reference to another object.
    pub fn reference(mut self, object_id: &str) -> Self {
        self.references.push(object_id.to_string());
        self
    }

    /// Set the payload schema version.
    pub fn payload_schema_version(mut self, v: u64) -> Self {
        self.payload_schema_version = v;
        self
    }

    /// Set the payload encoding.
    pub fn payload_encoding(mut self, encoding: &str) -> Self {
        self.payload_encoding = encoding.to_string();
        self
    }

    /// Set the raw payload bytes.
    pub fn payload_raw(mut self, bytes: Vec<u8>) -> Self {
        self.payload = bytes;
        self
    }

    /// Set the payload from a CBOR Value (encodes to canonical bytes).
    pub fn payload_cbor(mut self, value: &Value) -> Result<Self> {
        self.payload = to_canonical_bytes(value)?;
        Ok(self)
    }

    /// Sign and build the final Object using a Dilithium3 keypair.
    pub fn sign(self, keypair: &DilithiumKeypair) -> Result<Object> {
        let author_public_key = keypair.public_key();
        debug_assert_eq!(author_public_key.len(), DILITHIUM_PK_LEN);

        // Build object with placeholder signature first
        let mut obj = Object {
            protocol_version: PROTOCOL_VERSION,
            object_type: self.object_type,
            space_id: self.space_id,
            channel_id: self.channel_id,
            author_public_key,
            created_at: self.created_at,
            references: self.references,
            payload_schema_version: self.payload_schema_version,
            payload_encoding: self.payload_encoding,
            payload: self.payload,
            signature: vec![0u8; DILITHIUM_SIG_LEN],
        };

        // Sign the canonical bytes (with placeholder signature)
        let signable = obj.signable_bytes()?;
        obj.signature = keypair.sign(&signable);
        debug_assert_eq!(obj.signature.len(), DILITHIUM_SIG_LEN);

        Ok(obj)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding::{cbor_map, cbor_text};

    #[test]
    fn create_sign_verify() {
        let kp = DilithiumKeypair::generate().unwrap();

        let payload = cbor_map(vec![
            ("title", cbor_text("Hello")),
            ("body", cbor_text("First post")),
        ]);

        let obj = ObjectBuilder::new("thread_create")
            .space_id("space_example")
            .created_at(0)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp)
            .unwrap();

        assert_eq!(obj.protocol_version, PROTOCOL_VERSION);
        assert_eq!(obj.object_type, "thread_create");
        assert_eq!(obj.author_public_key, kp.public_key());
        assert_eq!(obj.signature.len(), DILITHIUM_SIG_LEN);

        // Signature should verify
        obj.verify_signature().expect("signature must verify");
    }

    #[test]
    fn tampered_object_fails_verification() {
        let kp = DilithiumKeypair::generate().unwrap();

        let payload = cbor_map(vec![("title", cbor_text("Hello"))]);

        let mut obj = ObjectBuilder::new("post")
            .space_id("space_example")
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp)
            .unwrap();

        // Tamper with the object
        obj.object_type = "thread_create".to_string();

        // Signature should no longer verify
        assert!(obj.verify_signature().is_err());
    }

    #[test]
    fn object_id_is_deterministic() {
        let kp = DilithiumKeypair::generate().unwrap();

        let payload = cbor_map(vec![("title", cbor_text("Test"))]);

        let obj = ObjectBuilder::new("post")
            .space_id("test_space")
            .created_at(1000)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp)
            .unwrap();

        let id1 = obj.object_id().unwrap();
        let id2 = obj.object_id().unwrap();
        assert_eq!(id1, id2, "object_id must be deterministic");
    }

    #[test]
    fn canonical_bytes_are_stable() {
        let kp = DilithiumKeypair::generate().unwrap();

        let payload = cbor_map(vec![("msg", cbor_text("hi"))]);

        let obj = ObjectBuilder::new("message")
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp)
            .unwrap();

        let bytes1 = obj.to_canonical_bytes().unwrap();
        let bytes2 = obj.to_canonical_bytes().unwrap();
        assert_eq!(bytes1, bytes2, "canonical bytes must be identical across calls");
    }

    // ── vote_v1 cross-language KAT (web governance voting) ──────────────
    // Fixed, language-neutral vote object shared with scripts/vote-object-kat.mjs.
    // The web page (web/pages/governance.html) builds vote_v1 objects with
    // web/shared/{canonical-cbor,pq-object}.js and the relay verifies them by
    // recomputing these exact signable bytes — any drift makes every web vote
    // unverifiable (401) — DO NOT SHIP a change that breaks this.

    const VOTE_KAT_PROPOSAL_ID: &str =
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const VOTE_KAT_CREATED_AT: u64 = 1_751_328_000_000;
    // GOLDEN — duplicated in scripts/vote-object-kat.mjs on purpose (editing the
    // encoding must break BOTH or neither). Regenerate with the ignored
    // vote_v1_kat_print_fixture test below.
    const VOTE_KAT_PAYLOAD_HEX: &str = "a16663686f69636563796573";
    const VOTE_KAT_SIGNABLE_LEN: usize = 5512;
    const VOTE_KAT_SIGNABLE_BLAKE3: &str =
        "053292d63bce79f4c936256509a95470d59cb416470c2d7416b136052a29cdb1";
    const VOTE_KAT_OBJECT_ID: &str =
        "375d12d51758c7b5a83e82f79dee29e1543e381192eacf138979841bc0b97e76";

    /// The fixed vote_v1 object both languages must encode identically:
    /// keypair from the canonical KAT master seed [7u8; 32] (same as
    /// pq_crypto::dilithium_cross_language_kat), payload {choice:"yes"},
    /// one reference (the proposal id), fixed created_at.
    fn vote_kat_object() -> Object {
        let master = [7u8; 32];
        let dil_seed = pq_crypto::derive_dilithium_seed(&master);
        let kp = DilithiumKeypair::from_seed(&dil_seed);
        let payload = cbor_map(vec![("choice", cbor_text("yes"))]);
        ObjectBuilder::new("vote_v1")
            .reference(VOTE_KAT_PROPOSAL_ID)
            .created_at(VOTE_KAT_CREATED_AT)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp)
            .unwrap()
    }

    /// CROSS-LANGUAGE VOTE_v1 KAT (web governance voting, 2026-07-01).
    ///
    /// Locks the web vote path (canonical-cbor.js encodeObjectCanonical +
    /// pq-object.js buildVoteV1) byte-for-byte to this Rust encoder:
    /// - signable bytes (canonical CBOR, zero-filled 3309-byte signature)
    /// - the full canonical object + object_id
    /// - the frozen deterministic Rust signature fixture
    ///   (crates/humanity-protocol/src/pq_kat_vote_sig.hex), which the JS KAT verifies with
    ///   noble over ITS OWN signable bytes — a Dilithium verify binds the exact
    ///   message, so a pass is cryptographic proof of byte equality.
    /// Constants asserted in BOTH this test AND scripts/vote-object-kat.mjs
    /// (`just vote-kat`); change the encoding and both MUST be regenerated.
    #[test]
    fn vote_v1_cross_language_kat() {
        let obj = vote_kat_object();
        assert_eq!(hex::encode(&obj.payload), VOTE_KAT_PAYLOAD_HEX, "vote payload encoding drifted");

        let mut unsigned = obj.clone();
        unsigned.signature = vec![0u8; DILITHIUM_SIG_LEN];
        let signable = unsigned.to_canonical_bytes().unwrap();
        assert_eq!(signable.len(), VOTE_KAT_SIGNABLE_LEN, "signable byte length drifted");
        assert_eq!(
            crate::hash::Hash::digest(&signable).to_hex(),
            VOTE_KAT_SIGNABLE_BLAKE3,
            "signable bytes drifted (web-signed votes would be unverifiable)"
        );

        // Rust ML-DSA signing is deterministic — the frozen fixture must match,
        // which keeps the fixture the JS KAT verifies in sync with this code.
        let sig_hex = include_str!("pq_kat_vote_sig.hex").trim();
        assert_eq!(
            hex::encode(&obj.signature),
            sig_hex,
            "deterministic Rust signature drifted from the frozen fixture"
        );

        assert_eq!(obj.object_id().unwrap().to_hex(), VOTE_KAT_OBJECT_ID, "object_id drifted");
        obj.verify_signature().expect("KAT vote must verify");
    }

    /// Fixture (re)generator for vote_v1_cross_language_kat — prints every
    /// golden constant plus the signature hex for pq_kat_vote_sig.hex.
    /// Run: cargo test --features relay --no-default-features --lib \
    ///        vote_v1_kat_print_fixture -- --ignored --nocapture
    #[test]
    #[ignore]
    fn vote_v1_kat_print_fixture() {
        let obj = vote_kat_object();
        let mut unsigned = obj.clone();
        unsigned.signature = vec![0u8; DILITHIUM_SIG_LEN];
        let signable = unsigned.to_canonical_bytes().unwrap();
        eprintln!("VOTE_KAT payload_hex={}", hex::encode(&obj.payload));
        eprintln!("VOTE_KAT signable_len={}", signable.len());
        eprintln!(
            "VOTE_KAT signable_blake3={}",
            crate::hash::Hash::digest(&signable).to_hex()
        );
        eprintln!("VOTE_KAT object_id={}", obj.object_id().unwrap().to_hex());
        eprintln!("VOTE_KAT signature_hex={}", hex::encode(&obj.signature));
    }

    #[test]
    fn deterministic_object_with_same_seed_and_inputs() {
        // ML-DSA in deterministic mode produces identical signatures for identical inputs.
        let seed = [9u8; 32];
        let kp1 = DilithiumKeypair::from_seed(&seed);
        let kp2 = DilithiumKeypair::from_seed(&seed);

        let payload = cbor_map(vec![("msg", cbor_text("deterministic"))]);

        let obj1 = ObjectBuilder::new("message")
            .created_at(100)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp1)
            .unwrap();
        let obj2 = ObjectBuilder::new("message")
            .created_at(100)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&kp2)
            .unwrap();

        assert_eq!(obj1.signature, obj2.signature);
        assert_eq!(obj1.object_id().unwrap(), obj2.object_id().unwrap());
    }
}
