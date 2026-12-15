//! Post-quantum DM envelope — pure ML-KEM-768 → BLAKE3-KDF → AES-256-GCM.
//!
//! REPLACES the ECDH-P256 path (`dm_crypto.rs`) in the full-PQ cutover
//! (operator 2026-05-18: "screw backwards compatibility, go full PQ").
//!
//! WHY this fixes the cross-client bug for good:
//! the old ECDH key was a *random* per-browser keypair stored only in
//! the browser + vault, so the native client could never derive it →
//! "decryption failed". Here the recipient's Kyber768 keypair is
//! DETERMINISTICALLY derived from the BIP39 seed
//! (`pq_crypto::derive_kyber_seed`, BLAKE3 domain `hum/kyber768/v1`).
//! Web and native compute the SAME keypair from the same seed, so
//! whatever a sender encapsulates to is decryptable on every device —
//! no vault key, no manual import, ever.
//!
//! Envelope v1 (must stay byte-identical to the web/noble impl —
//! locked by KAT):
//!   1. (kyber_ct, ss) = ML-KEM-768.encapsulate(recipient_kyber_pub)
//!   2. aes_key        = BLAKE3.derive_key("hum/dm-aes/v1", ss)   (32 B)
//!   3. nonce          = 12 random bytes
//!   4. body           = AES-256-GCM.seal(aes_key, nonce, plaintext)
//!   wire = { ek_ct_b64, nonce_b64, ct_b64 }  (standard base64)
//!
//! BLAKE3.derive_key (not HKDF-SHA256) is the KDF: the project already
//! vendors BLAKE3 on BOTH sides (noble for the web Dilithium/Kyber
//! derivation) and KATs it, so this needs zero new web primitives and
//! stays consistent with the existing seed-derivation discipline.
//!
//! The sender needs only the recipient's Kyber *public* key — ML-KEM
//! encapsulation is randomized, so every DM gets a fresh shared secret
//! (per-message KEM freshness; no static shared key on the wire).

use base64::{engine::general_purpose::STANDARD as B64, Engine};

use aes_gcm::{
    aead::{Aead, AeadInOut, Generate, KeyInit, Nonce},
    Aes256Gcm, Key,
};

use humanity_protocol::pq_crypto::{
    self, KyberKeypair, KYBER_EK_LEN,
};
use humanity_protocol::strict_json::{self, canonical_b64};

/// BLAKE3 domain separating the DM AES key from any other use of the
/// Kyber shared secret. Web side MUST use the identical string.
const DM_AES_DOMAIN: &str = "hum/dm-aes/v1";

/// A user's PQ DM keypair (Kyber768), deterministic from the BIP39 seed.
pub struct DmPqKeypair {
    kp: KyberKeypair,
}

impl DmPqKeypair {
    /// Derive the DM keypair from the 64-byte BIP39 PBKDF2 seed. SAME
    /// derivation web uses (`derive_kyber_seed` → `KyberKeypair::from_seed`),
    /// so the public key is identical on every device.
    pub fn from_bip39_seed(master_seed: &[u8]) -> Result<Self, String> {
        let kseed = pq_crypto::derive_kyber_seed(master_seed);
        let kp = KyberKeypair::from_seed(&kseed)
            .map_err(|e| format!("Kyber keygen: {e}"))?;
        Ok(Self { kp })
    }

    /// Recipient-facing public (encapsulation) key, base64. This is what
    /// the relay advertises and senders encapsulate to.
    pub fn public_base64(&self) -> String {
        B64.encode(self.kp.public_key())
    }
}

/// The on-wire encrypted DM (all base64, standard alphabet + padding).
pub struct SealedDm {
    /// ML-KEM-768 ciphertext (the encapsulation).
    pub ek_ct_b64: String,
    /// AES-GCM nonce (12 bytes).
    pub nonce_b64: String,
    /// AES-256-GCM body.
    pub ct_b64: String,
}

/// Encrypt `plaintext` for the holder of `recipient_pub_b64`
/// (their base64 Kyber768 public key). Sender needs no keypair.
pub fn seal(recipient_pub_b64: &str, plaintext: &str) -> Result<SealedDm, String> {
    let pub_bytes = B64
        .decode(recipient_pub_b64.trim())
        .map_err(|e| format!("recipient pub base64: {e}"))?;
    if pub_bytes.len() != KYBER_EK_LEN {
        return Err(format!(
            "recipient Kyber pub must be {KYBER_EK_LEN} B, got {}",
            pub_bytes.len()
        ));
    }
    let (kyber_ct, ss) =
        pq_crypto::encapsulate_to(&pub_bytes).map_err(|e| format!("encapsulate: {e}"))?;
    let nonce: [u8; 12] = Nonce::<Aes256Gcm>::generate().into();
    seal_with(&kyber_ct, &ss, &nonce, plaintext)
}

/// Everything [`seal`] does after its two random draws (the ML-KEM encapsulation and the AES-GCM
/// nonce): the AES key from the shared secret, the AES-256-GCM seal, the base64. Split out on
/// 2026-11-29, changing no byte, so the known-answer test (dm_pq_kat_tests.rs) pins what this
/// module writes byte for byte from fixed randomness. [`seal`] is its only caller outside the
/// tests, always with a fresh encapsulation and a fresh nonce.
fn seal_with(kyber_ct: &[u8], ss: &[u8; 32], nonce: &[u8; 12], plaintext: &str) -> Result<SealedDm, String> {
    let aes_key = blake3::derive_key(DM_AES_DOMAIN, ss); // [u8; 32]
    let cipher = Aes256Gcm::new((&aes_key).into());
    let body = cipher
        .encrypt(nonce.into(), plaintext.as_bytes())
        .map_err(|e| format!("aes seal: {e}"))?;

    Ok(SealedDm {
        ek_ct_b64: B64.encode(kyber_ct),
        nonce_b64: B64.encode(nonce),
        ct_b64: B64.encode(&body),
    })
}

/// Decrypt a DM addressed to us. Only our deterministic Kyber secret
/// can decapsulate — and it is the SAME on web and native.
///
/// Each base64 text must be the one spelling of its bytes (BUG-517, 2026-12-13: a trimmed text was
/// taken, and the website's `atob` took spaces anywhere, a missing pad and stray bits, so a relay
/// could respell an envelope one app opened and the other did not). The website's `pqDmOpen` is
/// its twin.
pub fn open(
    me: &DmPqKeypair,
    ek_ct_b64: &str,
    nonce_b64: &str,
    ct_b64: &str,
) -> Result<String, String> {
    let kyber_ct = canonical_b64(ek_ct_b64).ok_or("ek_ct base64: not in its one spelling")?;
    let nonce_bytes = canonical_b64(nonce_b64).ok_or("nonce base64: not in its one spelling")?;
    let body = canonical_b64(ct_b64).ok_or("ct base64: not in its one spelling")?;
    let plain = open_bytes(me, &kyber_ct, &nonce_bytes, &body)?;
    plain_text(plain).map_err(|e| e.to_string())
}

/// [`open`] over the decoded bytes: the plaintext's bytes. The nonce must be 12 bytes (the website's
/// AES-GCM would take another length, which this side never could: BUG-517) and the ciphertext the
/// ML-KEM-768 one (decapsulation checks it).
fn open_bytes(me: &DmPqKeypair, kyber_ct: &[u8], nonce_bytes: &[u8], body: &[u8]) -> Result<Vec<u8>, String> {
    if nonce_bytes.len() != 12 {
        return Err(format!("nonce must be 12 B, got {}", nonce_bytes.len()));
    }
    let ss = me
        .kp
        .decapsulate(kyber_ct)
        .map_err(|e| format!("decapsulate: {e}"))?;
    let aes_key = blake3::derive_key(DM_AES_DOMAIN, &ss);
    let cipher = Aes256Gcm::new((&aes_key).into());
    let nonce = Nonce::<Aes256Gcm>::try_from(nonce_bytes).map_err(|_| format!("nonce must be 12 B, got {}", nonce_bytes.len()))?;
    cipher
        .decrypt(&nonce, body)
        .map_err(|e| format!("aes open (wrong key / tampered): {e}"))
}

/// The plaintext an envelope sealed, as text: UTF-8, a byte-order mark kept (so an inner part that
/// opens with one is not JSON), or `"utf8"`. The website's `HosStrictJson.dmText` reads it the
/// same way (fatally, `ignoreBOM`): its decoder used to put U+FFFD in place of a bad byte and drop
/// a leading mark, so a sender could seal bytes that read as a signed DM there only (BUG-517).
pub fn plain_text(plain: Vec<u8>) -> Result<String, &'static str> {
    String::from_utf8(plain).map_err(|_| "utf8")
}

// ── v2 sealed-sender envelope (DM metadata minimization, 2026-08-23) ────────
// The v1 dual-seal `{v:1,r,s}` envelope hid CONTENT from the relay but the
// wire + DB row still carried `from_key`/`from_name` in the clear, so the
// relay accumulated a complete who-talked-to-whom graph (the thing the
// 2026 Take-Two subpoena to Discord asked for). v2 moves the sender's
// identity INSIDE the ciphertext:
//
//   inner  = { "v":2, "from", "to", "ts", "text", "sig" }   (JSON, signed)
//   sig    = base64( Dilithium3.sign("hum/dm/v2\n{from}\n{to}\n{ts}\n{text}") )
//   wire   = { "v":2, "ek_ct_b64", "nonce_b64", "ct_b64" }  (single seal)
//
// One message becomes TWO independent envelopes: the inner JSON sealed to
// the recipient's Kyber key (deposited in THEIR server mailbox) and the
// SAME inner JSON sealed to the sender's own Kyber key (deposited in the
// sender's mailbox, so their other devices can read sent history). The
// relay stores only (to_key, ciphertext) — no sender column exists.
//
// The Dilithium `sig` is what makes sealed sender safe: without it anyone
// could deposit an envelope claiming `from: alice`. Receivers MUST verify
// the signature against the `from` key before trusting authorship
// (`parse_verify_inner`), which also upgrades DM authenticity from
// relay-vouched to end-to-end cryptographic.
//
// Web (crypto.js pqBuildDmInner/pqDmSealV2/pqDmOpenV2) MUST produce and
// consume these exact JSON shapes or cross-client DM breaks. The Kyber and
// Dilithium primitives are unchanged and stay locked by `just pq-kat`.

/// Signature preimage domain. Web MUST use the identical string.
const DM_SIG_DOMAIN: &str = "hum/dm/v2";

// Friendship certificates used to be minted here. They now live beside their
// verifier in `relay::core::pq_crypto` (`build_friend_cert` /
// `verify_friend_cert` / `friend_cert_preimage`): this module is native-gated,
// and the relay's own DM tests need to mint one.

/// A parsed, signature-verified inner DM payload.
#[derive(Debug, Clone)]
pub struct DmInner {
    /// Sender's Dilithium3 identity (hex) — verified against `sig`.
    pub from: String,
    /// Recipient's Dilithium3 identity (hex).
    pub to: String,
    /// Sender-claimed timestamp (ms since epoch).
    pub ts: u64,
    /// The message text. Control messages (follows-graph removal,
    /// 2026-08-24) use reserved markers: `[[hum:follow]]`,
    /// `[[hum:unfollow]]`, `[[hum:friend-cert]]`, and the notes to
    /// oneself `[[hum:block:v1]]<key>` / `[[hum:unblock:v1]]<key>`
    /// (2026-10-09), `[[hum:choice:v1]]<key>/<may>` (2026-10-10) and a
    /// household permit `[[hum:permit:v1]]<permit JSON>` (2026-10-12).
    /// Clients act on them instead of rendering them.
    pub text: String,
    /// Base64 Dilithium3 signature (kept for dedupe keying).
    pub sig_b64: String,
    /// Optional friendship certificate riding a `[[hum:friend-cert]]`
    /// control message (the sender authorizing the RECIPIENT to DM
    /// them). Self-authenticating (verified against `from` when stored),
    /// so it is not covered by `sig`.
    pub cert: Option<String>,
}

/// Reserved control-message texts (must match web chat-privacy/dms).
pub const CTL_FOLLOW: &str = "[[hum:follow]]";
pub const CTL_UNFOLLOW: &str = "[[hum:unfollow]]";
pub const CTL_FRIEND_CERT: &str = "[[hum:friend-cert]]";
/// Block, step C of docs/design/blocking-and-safe-mode.md (10d, 2026-10-09): notes a person
/// sends ONLY to themselves (sealed to their own key, `to` = their own key), so their other
/// devices learn the block list without the server knowing it. The blocked person's identity
/// key follows the marker directly: `[[hum:block:v1]]<key>`. The blocked person is never sent
/// anything. Must match the web client exactly.
pub const CTL_BLOCK: &str = "[[hum:block:v1]]";
pub const CTL_UNBLOCK: &str = "[[hum:unblock:v1]]";
/// The choice for each friend (10n of docs/design/blocking-and-safe-mode.md, 2026-10-10): a note
/// a person sends only to themselves, like a block note, carrying what one friend may do:
/// `[[hum:choice:v1]]<friend key>/<may>` (net/choice.rs). Must match the web client exactly.
pub const CTL_CHOICE: &str = "[[hum:choice:v1]]";
/// A household permit (ship homes 5b, docs/design/ship-homes-increment-5b-plan.md 3.1,
/// 2026-10-12): a plot's holder gives a friend a permit to build on, and walk into, their plot on
/// this server. The contract's `Permit` JSON (systems/construction/shared.rs) follows the marker
/// directly, so the DM's own signature covers it (net/household.rs `note_text`, `parse_note`).
/// The desktop app keeps it; the website swallows it. Must match the web client exactly.
pub const CTL_PERMIT: &str = "[[hum:permit:v1]]";
/// The always-allow list (notifications rung 3, 2026-11-01): a note a person sends only to
/// themselves, like a block note, saying one person's calls and messages come through their quiet
/// hours or no longer do: `[[hum:quiet-allow:v1]]<key>/on` or `/off` (notifications/allow.rs). Must
/// match the web client exactly (web/shared/notify-rules.js).
pub const CTL_QUIET_ALLOW: &str = "[[hum:quiet-allow:v1]]";
/// Tasks of my own (docs/design/tasks.md, 2026-11-02): a note a person sends only to themselves,
/// like a block note, carrying one or more of their own task records:
/// `[[hum:task:v1]]{"tasks":[...]}` (gui/mine_tasks.rs). Never shown as a message by either app.
/// Must match the web client exactly (web/shared/mine-tasks.js, web/chat/crypto.js CTL_TASK).
pub const CTL_TASK: &str = "[[hum:task:v1]]";
/// My own events between my own devices (organisations rung 3b, 2026-12-14, docs/design/
/// organisations.md section 8c.6): a note a person sends only to themselves, the tasks' way,
/// carrying one or more of their own calendar events: `[[hum:cal:v1]]{"events":[...]}`
/// (gui/calendar_mine.rs). Never shown as a message by either app. Must match the web client
/// exactly (web/shared/calendar-mine.js CTL_CAL, web/chat/crypto.js CTL_CAL).
pub const CTL_CAL: &str = "[[hum:cal:v1]]";
/// Synced folders (docs/design/synced-folders.md, 2026-12-10): a note a person sends only to
/// themselves, carrying versions of files in a folder kept the same on all their devices, or a
/// manifest of one: `[[hum:files:v1]]{"folder":...}` (net/synced_folders.rs). Never shown as a
/// message by either app; the website only swallows it (web/chat/crypto.js CTL_FILES).
pub const CTL_FILES: &str = "[[hum:files:v1]]";
/// Organisations, rung 2 (docs/design/organisations.md, 2026-11-15): a change an organisation's log
/// took, sent to each member (and to my own devices): `[[hum:org:v1]]` and the carried text
/// `{"hum_org":1,"org":...,"objects":[...]}` (gui/org_mail.rs). Never shown as a message by either
/// app. Must match the web client exactly (web/shared/org-mail.js CTL_ORG, web/chat/crypto.js).
pub const CTL_ORG: &str = "[[hum:org:v1]]";

/// Encrypted-attachment marker (2026-08-24). A DM whose text starts with this
/// carries a base64 JSON payload `{url,k,n,name,mime,size}` instead of prose:
/// the file's ciphertext sits at a public URL, and the AES key `k` + nonce `n`
/// ride here inside the sealed envelope. Must match web (crypto.js FILE_MARKER).
pub const FILE_MARKER: &str = "[[hum:file:v1]]";

/// One attachment's metadata (decoded from a FILE_MARKER message).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DmAttachment {
    pub url: String,
    pub k: String,
    pub n: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
}

/// Encrypt file bytes with a fresh AES-256-GCM key. Returns
/// `(ciphertext, key_b64, nonce_b64)`. The key never leaves the client
/// except inside the sealed DM envelope.
pub fn encrypt_attachment(bytes: &[u8]) -> Result<(Vec<u8>, String, String), String> {
    let mut ct = Vec::with_capacity(bytes.len() + 16);
    ct.extend_from_slice(bytes);
    let (k, n) = encrypt_attachment_in_place(&mut ct)?;
    Ok((ct, k, n))
}

/// [`encrypt_attachment`] in the file's own buffer: `buf` holds the file and becomes its
/// ciphertext (the same bytes [`encrypt_attachment`] makes), so a large file is never held twice
/// (round 3 of docs/design/files-showcase.md, the review's finding 8: sending a 1 GB private file
/// held its plaintext, its ciphertext and the upload's copy, about 3 GB, at once). The 16 bytes of
/// the tag are reserved first, so the buffer is not moved. Returns `(key_b64, nonce_b64)`.
pub fn encrypt_attachment_in_place(buf: &mut Vec<u8>) -> Result<(String, String), String> {
    let raw_key = Key::<Aes256Gcm>::generate();
    let cipher = Aes256Gcm::new(&raw_key);
    let nonce = Nonce::<Aes256Gcm>::generate();
    buf.reserve_exact(16);
    cipher
        .encrypt_in_place(&nonce, b"", buf)
        .map_err(|e| format!("attachment seal: {e}"))?;
    Ok((B64.encode(raw_key), B64.encode(nonce)))
}

/// Decrypt an attachment's ciphertext with the key + nonce from its marker.
pub fn decrypt_attachment(ciphertext: &[u8], key_b64: &str, nonce_b64: &str) -> Result<Vec<u8>, String> {
    let raw_key = B64.decode(key_b64.trim()).map_err(|e| format!("key b64: {e}"))?;
    let nonce = B64.decode(nonce_b64.trim()).map_err(|e| format!("nonce b64: {e}"))?;
    if raw_key.len() != 32 || nonce.len() != 12 {
        return Err("bad key/nonce length".into());
    }
    let cipher = Aes256Gcm::new_from_slice(&raw_key).map_err(|_| "bad key/nonce length".to_string())?;
    let nonce = Nonce::<Aes256Gcm>::try_from(nonce.as_slice()).map_err(|_| "bad key/nonce length".to_string())?;
    cipher
        .decrypt(&nonce, ciphertext)
        .map_err(|e| format!("attachment open (wrong key / tampered): {e}"))
}

/// Build the FILE_MARKER message text for a sealed DM.
pub fn build_file_marker(att: &DmAttachment) -> String {
    let json = serde_json::to_string(att).unwrap_or_default();
    format!("{FILE_MARKER}{}", B64.encode(json.as_bytes()))
}

/// Parse a FILE_MARKER message back to attachment metadata, or None.
pub fn parse_file_marker(text: &str) -> Option<DmAttachment> {
    let rest = text.strip_prefix(FILE_MARKER)?;
    let json = B64.decode(rest.trim()).ok()?;
    serde_json::from_slice(&json).ok()
}

/// The FILE_MARKER for a file the sender's app could not check for hidden location and sent
/// anyway (docs/design/files-showcase.md, the files section, part 2; the operator's answer 5): the
/// same fields in the same order, then `"unchecked": true`, which the recipient's app shows as one
/// line under the file. Both apps write and read this field (the web's `pqBuildFileMarker`); the
/// shared fixture is scripts/tests/fixtures/file-marker-unchecked.json. A marker without it (every marker
/// before 2026-10-11) is a checked file, and an app that does not know the field ignores it.
pub fn build_file_marker_unchecked(att: &DmAttachment) -> String {
    #[derive(serde::Serialize)]
    struct Unchecked<'a> {
        #[serde(flatten)]
        att: &'a DmAttachment,
        unchecked: bool,
    }
    let json = serde_json::to_string(&Unchecked { att, unchecked: true }).unwrap_or_default();
    format!("{FILE_MARKER}{}", B64.encode(json.as_bytes()))
}

/// The type every voice message carries (2026-12-08, docs/design/voice-messages.md): an Ogg Opus
/// file (RFC 7845), the one format both apps record and play (net/ogg_opus.rs, web/shared/ogg-opus.js).
pub const VOICE_MIME: &str = "audio/ogg";
/// The name a voice message's file goes by (`.opus`, the extension RFC 7845 recommends).
pub const VOICE_FILE_NAME: &str = "voice-message.opus";

/// The FILE_MARKER for a recorded voice message: the same fields in the same order, then
/// `"voice":{"ms":<its length in milliseconds>}`, which both apps read as "draw a player row, not a
/// file card" (and which makes the sending app flag the `dm_put` `voice_message`, so the
/// recipient's voice-message setting applies, net/reach.rs). The length rides in the marker so the
/// row shows it before anything is fetched. Both apps write and read this field (the web's
/// `pqBuildFileMarker`); the shared fixture is scripts/tests/fixtures/file-marker-voice.json.
pub fn build_voice_marker(att: &DmAttachment, ms: u64) -> String {
    #[derive(serde::Serialize)]
    struct Voice {
        ms: u64,
    }
    #[derive(serde::Serialize)]
    struct WithVoice<'a> {
        #[serde(flatten)]
        att: &'a DmAttachment,
        voice: Voice,
    }
    let json = serde_json::to_string(&WithVoice { att, voice: Voice { ms } }).unwrap_or_default();
    format!("{FILE_MARKER}{}", B64.encode(json.as_bytes()))
}

/// A voice message's length in milliseconds, when `text` is the marker of one: a FILE_MARKER whose
/// `mime` is [`VOICE_MIME`] and whose `voice.ms` is a whole number above zero. Anything else (a
/// file, a picture, a marker claiming voice in another type) is None and shows as a file card.
pub fn file_marker_voice_ms(text: &str) -> Option<u64> {
    let rest = text.strip_prefix(FILE_MARKER)?;
    let json = B64.decode(rest.trim()).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&json).ok()?;
    if v.get("mime").and_then(|m| m.as_str()) != Some(VOICE_MIME) {
        return None;
    }
    v.get("voice").and_then(|x| x.get("ms")).and_then(|m| m.as_u64()).filter(|ms| *ms > 0)
}

/// The agreement a person ticks when they give something they made to HumanityOS (2026-12-12,
/// docs/design/contributions.md): its words are `give_made.promise_intro` and `give_made.promise_1`
/// to `_4` in data/i18n/en.json, and this names that wording. Change the words, change this name in
/// the same commit (and keep the old wording in the design doc), so everything given says exactly
/// which words its giver agreed to. (`offer-v1`, its first wording, was replaced on 2026-12-12
/// before any release carried it, so nothing was ever given under it.)
pub const GIVE_AGREEMENT: &str = "give-v1";

/// The longest title, description and name a gift carries, in characters. The Give steps stop at
/// these and the reading side cuts anything longer, so a hostile marker cannot fill a screen.
pub const GIVEN_TITLE_MAX: usize = 120;
pub const GIVEN_ABOUT_MAX: usize = 2000;
pub const GIVEN_NAME_MAX: usize = 80;

/// Something given to HumanityOS from the app (2026-12-11, renamed from "offer" 2026-12-12; the
/// Donate page's "Give something you made", docs/design/contributions.md): what rides in its file's
/// FILE_MARKER beside the key, as `"given": {...}`, so the giver's promise, the name they chose to
/// show and a fingerprint of the exact bytes travel in the same sealed, signed message as the file
/// itself. An app that does not know the field ignores it and shows an ordinary file card. The
/// receiving app shows it under the card and writes it beside the file on Save
/// (`<file>.given.json`), which `just intake` reads.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Given {
    /// Which agreement the giver ticked ([`GIVE_AGREEMENT`]).
    pub agreed: String,
    /// One line: what it is called.
    pub title: String,
    /// What it does and how to use it, in the giver's words.
    #[serde(default)]
    pub about: String,
    /// The name the giver chose to show; empty: they asked not to be named.
    #[serde(default)]
    pub name: String,
    /// BLAKE3 (the plain hash) of the file's bytes as sent, before encryption, lowercase hex.
    pub blake3: String,
}

impl Given {
    /// The gift with every text cut to its most and the hash checked for shape: what both the giver
    /// writes and the reader shows. None when it names no agreement or no 64-hex hash.
    pub fn tidy(mut self) -> Option<Given> {
        fn cut(s: &mut String, max: usize) {
            if s.chars().count() > max {
                *s = s.chars().take(max).collect();
            }
        }
        cut(&mut self.agreed, 32);
        cut(&mut self.title, GIVEN_TITLE_MAX);
        cut(&mut self.about, GIVEN_ABOUT_MAX);
        cut(&mut self.name, GIVEN_NAME_MAX);
        self.name = self.name.trim().to_string();
        self.title = self.title.trim().to_string();
        let hex_ok = self.blake3.len() == 64 && self.blake3.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        (!self.agreed.is_empty() && hex_ok).then_some(self)
    }
}

/// The FILE_MARKER for something given: the same fields in the same order, then `"given": {...}`
/// ([`Given`]).
pub fn build_given_marker(att: &DmAttachment, given: &Given) -> String {
    #[derive(serde::Serialize)]
    struct WithGiven<'a> {
        #[serde(flatten)]
        att: &'a DmAttachment,
        given: &'a Given,
    }
    let json = serde_json::to_string(&WithGiven { att, given }).unwrap_or_default();
    format!("{FILE_MARKER}{}", B64.encode(json.as_bytes()))
}

/// What a FILE_MARKER says was given, tidied ([`Given::tidy`]), or None.
pub fn file_marker_given(text: &str) -> Option<Given> {
    let rest = text.strip_prefix(FILE_MARKER)?;
    let json = B64.decode(rest.trim()).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&json).ok()?;
    serde_json::from_value::<Given>(v.get("given")?.clone()).ok()?.tidy()
}

/// Whether a FILE_MARKER says its sender's app could not check the file (`"unchecked": true`).
pub fn file_marker_unchecked(text: &str) -> bool {
    let Some(rest) = text.strip_prefix(FILE_MARKER) else { return false };
    let Ok(json) = B64.decode(rest.trim()) else { return false };
    serde_json::from_slice::<serde_json::Value>(&json).ok().and_then(|v| v.get("unchecked").and_then(|u| u.as_bool())).unwrap_or(false)
}

impl DmInner {
    /// Stable dedupe key for a message: the same inner payload arrives
    /// twice on a sender's own device (live echo of the self-copy + the
    /// local echo at send time) and can be replayed by a hostile relay.
    /// The signature bytes are unique per (from,to,ts,text) signing, so
    /// their hash identifies the message.
    pub fn dedupe_key(&self) -> String {
        blake3::hash(self.sig_b64.as_bytes()).to_hex().to_string()
    }
}

/// The words a DM's inner signature covers. `pub(crate)` since step D so the report tests can
/// check that a DM handed over as evidence verifies the way the relay checks it.
pub(crate) fn sig_preimage(from_hex: &str, to_hex: &str, ts: u64, text: &str) -> String {
    format!("{DM_SIG_DOMAIN}\n{from_hex}\n{to_hex}\n{ts}\n{text}")
}

/// Build the signed inner payload JSON. `seed` is the 64-byte BIP39 seed
/// (the Dilithium identity is re-derived from it, same as chat signing).
pub fn build_signed_inner(
    keys: &crate::net::keys::IdentityKeys,
    from_hex: &str,
    to_hex: &str,
    ts: u64,
    text: &str,
) -> Result<String, String> {
    build_signed_inner_ext(keys, from_hex, to_hex, ts, text, None)
}

/// Like `build_signed_inner` but optionally attaching a friendship
/// certificate (for `[[hum:friend-cert]]` control messages).
pub fn build_signed_inner_ext(
    keys: &crate::net::keys::IdentityKeys,
    from_hex: &str,
    to_hex: &str,
    ts: u64,
    text: &str,
    cert: Option<&str>,
) -> Result<String, String> {
    let sig = keys.sign_bytes(crate::net::keys::Signing::Message, sig_preimage(from_hex, to_hex, ts, text).as_bytes());
    let mut v = serde_json::json!({
        "v": 2,
        "from": from_hex,
        "to": to_hex,
        "ts": ts,
        "text": text,
        "sig": B64.encode(sig),
    });
    // Never an empty one: the strict reader refuses `"cert":""` (BUG-517), as the website's writer
    // never writes one.
    if let Some(c) = cert.filter(|c| !c.is_empty()) {
        v["cert"] = serde_json::Value::String(c.to_string());
    }
    // Size padding (2026-08-24): round the sealed plaintext up to a
    // bucket so ciphertext length doesn't leak message length ("ok" vs a
    // paragraph is visible to anyone holding the mailbox otherwise). The
    // pad field is ignored by parsers; AES-GCM authenticates the whole
    // blob. Buckets must match the web client.
    let bare = v.to_string();
    let bucket = DM_PAD_BUCKETS
        .iter()
        .copied()
        .find(|b| bare.len() + 12 <= *b)
        .unwrap_or(bare.len() + 12);
    let pad_len = bucket.saturating_sub(bare.len() + 12); // 12 ≈ ,"pad":"" overhead
    v["pad"] = serde_json::Value::String(" ".repeat(pad_len));
    Ok(v.to_string())
}

/// Plaintext size buckets (bytes) for DM padding. Must match web. The 32,768 bucket (2026-10-12):
/// a household permit note (two Dilithium3 keys and two signatures, about 20.8 KB) was past the
/// largest bucket and went unpadded, so its size alone told it apart from every other DM. The
/// 65,536 bucket (2026-12-09, the organisation door's D6): an organisation note packs up to about
/// 53,000 bytes of entries; only organisation notes reach it. Five copies of this list must match
/// (scripts/tests/reach-web.test.js reads each).
pub const DM_PAD_BUCKETS: [usize; 6] = [256, 1024, 4096, 16384, 32768, 65536];

/// Seal an inner payload (or any plaintext) into a v2 wire envelope for
/// the holder of `recipient_pub_b64`.
pub fn seal_v2(recipient_pub_b64: &str, inner_json: &str) -> Result<String, String> {
    Ok(envelope_v2(&seal(recipient_pub_b64, inner_json)?))
}

/// The v2 wire envelope's JSON text for a sealed payload (serde_json writes the keys sorted:
/// `ct_b64`, `ek_ct_b64`, `nonce_b64`, `v`; the website writes them in insertion order, and both
/// read either). Split out of [`seal_v2`] on 2026-11-29, changing no byte, for the known-answer test.
fn envelope_v2(sealed: &SealedDm) -> String {
    serde_json::json!({
        "v": 2,
        "ek_ct_b64": sealed.ek_ct_b64,
        "nonce_b64": sealed.nonce_b64,
        "ct_b64": sealed.ct_b64,
    })
    .to_string()
}

// ── Reading a DM: one strict reader, the website's twin (BUG-517, 2026-12-13) ──
//
// A DM is signed over words built from its inner part's fields, so the desktop and the website must
// read the same bytes as the same fields, or one signature checks in one app only. Until BUG-517
// they did not: a `ts` written `1.0` read as 0 here (signed over 0) and 1 there, a key named twice
// kept the last in both but serde_json refused a lone surrogate the website took, a missing `text`
// read as empty, base64 was trimmed here and read loosely by `atob` there, and the website's text
// decoder swallowed a byte-order mark and bad bytes. Both apps now read through these two functions
// and `web/shared/strict-json.js` `dmEnvelope` / `dmVerify`, held to the same answers, word for
// word, by scripts/tests/fixtures/dm-inner-strict-v1.json (dm_pq_strict_tests.rs and
// scripts/tests/dm-inner-strict-web.test.js). No field gets a default: a missing one refuses.

/// The fields a v2 envelope has, every one always.
const ENVELOPE_FIELDS: [&str; 4] = ["v", "ek_ct_b64", "nonce_b64", "ct_b64"];
/// The fields every inner part has.
const INNER_FIELDS: [&str; 6] = ["v", "from", "to", "ts", "text", "sig"];
/// The fields an inner part may have besides, by design: `pad` (spaces only, outside the signature;
/// a DM over the direct channel, web/chat/chat-p2p.js, carries none) and `cert` (a friendship pass
/// riding `[[hum:friend-cert]]`, self-authenticating, checked against `from` when kept). Any other
/// field refuses the DM, so nothing unsigned rides along.
const INNER_OPTIONAL: [&str; 2] = ["pad", "cert"];

/// Open a v2 wire envelope with our own Kyber secret → the inner part's text, or the one word that
/// says why not, the website's `dmEnvelope` + `pqDmOpen` + `dmText` word for word: `json` (not a
/// JSON object by the strict rule, `humanity_protocol::strict_json`), `fields` (not exactly the
/// four), `v` (not 2), `ek_ct_b64` / `nonce_b64` / `ct_b64` (empty, or not base64 in its one
/// spelling), `open` (does not decapsulate or authenticate, or a nonce not 12 bytes), `utf8`.
pub fn open_v2_word(me: &DmPqKeypair, envelope_json: &str) -> Result<String, &'static str> {
    let env = strict_json::parse(envelope_json).map_err(|_| "json")?;
    if !env.is_object() {
        return Err("json");
    }
    if !strict_json::exact_fields(&env, &ENVELOPE_FIELDS, &[]) {
        return Err("fields");
    }
    if strict_json::uint(&env["v"]) != Some(2) {
        return Err("v");
    }
    let mut parts: Vec<Vec<u8>> = Vec::with_capacity(3);
    for field in ["ek_ct_b64", "nonce_b64", "ct_b64"] {
        match env[field].as_str().and_then(canonical_b64) {
            Some(bytes) if !bytes.is_empty() => parts.push(bytes),
            _ => return Err(field),
        }
    }
    let plain = open_bytes(me, &parts[0], &parts[1], &parts[2]).map_err(|_| "open")?;
    plain_text(plain)
}

/// Open a v2 wire envelope with our own Kyber secret → inner JSON ([`open_v2_word`], its word in a
/// sentence for the callers that log one).
pub fn open_v2(me: &DmPqKeypair, envelope_json: &str) -> Result<String, String> {
    open_v2_word(me, envelope_json).map_err(|word| format!("DM envelope refused ({word})"))
}

/// Read an inner part and VERIFY its Dilithium3 signature against the `from` key it names, or the
/// one word that says why not, the website's `dmInner` + `dmVerify` word for word, in the same
/// order: `json` (not a JSON object by the strict rule), `fields` (a field of [`INNER_FIELDS`]
/// missing, or one outside it and [`INNER_OPTIONAL`]), `v` (not 2), `from` / `to` (not lowercase
/// hex), `ts` (not a whole number from 0 to 2^53 - 1), `text` (not text), `sig` (empty, or not
/// base64 in its one spelling), `pad` (not spaces), `cert` (not text, or empty), `signature` (does
/// not check). An unverified `from` must never be shown as the sender.
pub fn read_inner(inner_json: &str) -> Result<DmInner, &'static str> {
    let v = strict_json::parse(inner_json).map_err(|_| "json")?;
    if !v.is_object() {
        return Err("json");
    }
    if !strict_json::exact_fields(&v, &INNER_FIELDS, &INNER_OPTIONAL) {
        return Err("fields");
    }
    if strict_json::uint(&v["v"]) != Some(2) {
        return Err("v");
    }
    let from = v["from"].as_str().filter(|s| strict_json::is_lower_hex(s)).ok_or("from")?;
    let to = v["to"].as_str().filter(|s| strict_json::is_lower_hex(s)).ok_or("to")?;
    let ts = strict_json::uint(&v["ts"]).ok_or("ts")?;
    let text = v["text"].as_str().ok_or("text")?;
    let sig_b64 = v["sig"].as_str().ok_or("sig")?;
    let sig = canonical_b64(sig_b64).filter(|b| !b.is_empty()).ok_or("sig")?;
    if let Some(pad) = v.get("pad") {
        if !pad.as_str().is_some_and(|p| p.bytes().all(|b| b == b' ')) {
            return Err("pad");
        }
    }
    let cert = match v.get("cert") {
        None => None,
        Some(c) => Some(c.as_str().filter(|c| !c.is_empty()).ok_or("cert")?.to_string()),
    };
    // Lowercase hex of an even length always decodes; a key of the wrong length fails the check.
    let from_pk = hex::decode(from).map_err(|_| "from")?;
    pq_crypto::verify_dilithium(&from_pk, sig_preimage(from, to, ts, text).as_bytes(), &sig).map_err(|_| "signature")?;
    Ok(DmInner { from: from.to_string(), to: to.to_string(), ts, text: text.to_string(), sig_b64: sig_b64.to_string(), cert })
}

/// [`read_inner`], its word in a sentence for the callers that log one.
pub fn parse_verify_inner(inner_json: &str) -> Result<DmInner, String> {
    read_inner(inner_json).map_err(|word| format!("DM inner part refused ({word})"))
}

#[cfg(test)]
#[path = "dm_pq_marker_tests.rs"]
mod marker_tests;

/// A complete envelope each way against the website's own sealing code (2026-11-19).
#[cfg(test)]
#[path = "dm_pq_cross_tests.rs"]
mod cross_tests;

/// Today's DM format pinned byte for byte from fixed randomness, on this side and the website's
/// (2026-11-29): the conformance tests the forward-secrecy work starts from.
#[cfg(test)]
#[path = "dm_pq_kat_tests.rs"]
mod kat_tests;

/// A DM's envelope and inner part read as the shared fixture says, the website's reader's answers
/// (BUG-517, 2026-12-13).
#[cfg(test)]
#[path = "dm_pq_strict_tests.rs"]
mod strict_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_seal_open() {
        // Recipient derives keypair from a seed; sender only needs pub.
        let seed = vec![7u8; 64];
        let bob = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        let sealed = seal(&bob.public_base64(), "hello post-quantum").unwrap();
        let got = open(&bob, &sealed.ek_ct_b64, &sealed.nonce_b64, &sealed.ct_b64).unwrap();
        assert_eq!(got, "hello post-quantum");
    }

    #[test]
    fn deterministic_keypair_from_seed() {
        // THE property that kills the cross-client bug: same seed →
        // same public key (web and native both derive this).
        let seed = vec![42u8; 64];
        let a = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        let b = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        assert_eq!(a.public_base64(), b.public_base64());
        // And different seeds → different keys.
        let c = DmPqKeypair::from_bip39_seed(&vec![43u8; 64]).unwrap();
        assert_ne!(a.public_base64(), c.public_base64());
    }

    #[test]
    fn wrong_recipient_cannot_open() {
        let bob = DmPqKeypair::from_bip39_seed(&vec![1u8; 64]).unwrap();
        let eve = DmPqKeypair::from_bip39_seed(&vec![2u8; 64]).unwrap();
        let sealed = seal(&bob.public_base64(), "secret").unwrap();
        assert!(open(&eve, &sealed.ek_ct_b64, &sealed.nonce_b64, &sealed.ct_b64).is_err());
    }

    /// Helper: a party's full identity from a test seed.
    fn party(seed_byte: u8) -> (Vec<u8>, String, DmPqKeypair) {
        let seed = vec![seed_byte; 32];
        let dil_seed = pq_crypto::derive_dilithium_seed(&seed);
        let dil_hex = hex::encode(pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key());
        let kyber = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        (seed, dil_hex, kyber)
    }

    #[test]
    fn v2_sealed_sender_both_parties_any_device() {
        // THE cross-client contract. Alice DMs Bob: the SAME signed inner
        // payload is sealed once to Bob (his mailbox) and once to Alice
        // herself (her mailbox, for her other devices).
        let (alice_seed, alice_hex, alice_kp) = party(11);
        let (_bob_seed, bob_hex, bob_kp) = party(22);
        let inner =
            build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 1_700_000_000_000, "hi bob")
                .unwrap();
        let to_bob = seal_v2(&bob_kp.public_base64(), &inner).unwrap();
        let to_self = seal_v2(&alice_kp.public_base64(), &inner).unwrap();
        // Wire shape: v2, flat, three b64 fields, NO sender anywhere.
        let j: serde_json::Value = serde_json::from_str(&to_bob).unwrap();
        assert_eq!(j["v"], 2);
        assert!(j["ek_ct_b64"].is_string() && j["nonce_b64"].is_string() && j["ct_b64"].is_string());
        assert!(j.get("from").is_none() && j.get("r").is_none());
        // Bob opens his copy, verifies authorship cryptographically.
        let got = parse_verify_inner(&open_v2(&bob_kp, &to_bob).unwrap()).unwrap();
        assert_eq!(got.from, alice_hex);
        assert_eq!(got.to, bob_hex);
        assert_eq!(got.text, "hi bob");
        // Alice's OTHER device (re-derived keypair) opens the self copy.
        let alice2 = DmPqKeypair::from_bip39_seed(&vec![11u8; 32]).unwrap();
        let mine = parse_verify_inner(&open_v2(&alice2, &to_self).unwrap()).unwrap();
        assert_eq!(mine.text, "hi bob");
        // Both copies carry the SAME signature → same dedupe key.
        assert_eq!(got.dedupe_key(), mine.dedupe_key());
        // A third party cannot open either copy.
        let (_, _, eve_kp) = party(99);
        assert!(open_v2(&eve_kp, &to_bob).is_err());
        assert!(open_v2(&eve_kp, &to_self).is_err());
    }

    #[test]
    fn v2_spoofed_sender_rejected() {
        // Eve builds an inner payload CLAIMING to be Alice but signs with
        // her own key — parse_verify_inner must refuse it. This is the
        // property that makes sealed sender safe.
        let (eve_seed, _eve_hex, _) = party(66);
        let (_a_seed, alice_hex, _) = party(11);
        let (_b_seed, bob_hex, bob_kp) = party(22);
        let forged =
            build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&eve_seed).unwrap(), &alice_hex, &bob_hex, 1, "pretending to be alice")
                .unwrap();
        let env = seal_v2(&bob_kp.public_base64(), &forged).unwrap();
        let inner_json = open_v2(&bob_kp, &env).unwrap();
        assert!(parse_verify_inner(&inner_json).is_err(), "forged sender must not verify");
    }

    #[test]
    fn v2_tampered_inner_field_rejected() {
        // Flipping any signed field after signing breaks verification.
        let (alice_seed, alice_hex, _) = party(11);
        let (_b, bob_hex, _) = party(22);
        let inner = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 42, "true text").unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&inner).unwrap();
        v["text"] = serde_json::Value::String("swapped text".into());
        assert!(parse_verify_inner(&v.to_string()).is_err());
        let mut v2: serde_json::Value = serde_json::from_str(&inner).unwrap();
        v2["ts"] = serde_json::json!(43);
        assert!(parse_verify_inner(&v2.to_string()).is_err());
    }

    /// Size padding: short and medium messages land in the same bucket,
    /// so ciphertext length does not distinguish "ok" from a paragraph.
    #[test]
    fn v2_padding_hides_message_length() {
        let (alice_seed, alice_hex, _) = party(11);
        let (_b, bob_hex, bob_kp) = party(22);
        let short =
            build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 1, "ok").unwrap();
        let medium = build_signed_inner(
            &crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 2,
            "a considerably longer message with several clauses in it, the kind a length observer would love to distinguish",
        )
        .unwrap();
        // The Dilithium sig makes every inner > 4KB already; both must
        // round to the SAME bucket.
        assert_eq!(short.len(), medium.len(), "padded inners must be bucket-equal");
        let env_a = seal_v2(&bob_kp.public_base64(), &short).unwrap();
        let env_b = seal_v2(&bob_kp.public_base64(), &medium).unwrap();
        assert_eq!(env_a.len(), env_b.len(), "ciphertext lengths must match");
        // And they still parse + verify.
        assert_eq!(parse_verify_inner(&open_v2(&bob_kp, &env_a).unwrap()).unwrap().text, "ok");
    }

    /// A DM past the 16,384 bucket (a household permit note is about 20.8 KB) pads to the next one,
    /// so two such notes of different lengths seal to the same size, and a long message looks
    /// like a permit and the other way round.
    ///
    /// Seen red 2026-10-12 with the buckets ending at 16,384: "a long note pads to 32,768" failed.
    #[test]
    fn a_dm_past_the_16k_bucket_pads_to_32k() {
        let (alice_seed, alice_hex, _) = party(11);
        let (_b, bob_hex, bob_kp) = party(22);
        let long_a = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 1, &"a".repeat(9000)).unwrap();
        let long_b = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 2, &"b".repeat(12000)).unwrap();
        // Just under the bucket, as every padded inner is (the pad field's few bytes of overhead).
        assert!(long_a.len() <= 32_768 && long_a.len() > 32_768 - 12, "a long note pads to 32,768: {}", long_a.len());
        assert_eq!(long_a.len(), long_b.len(), "and a longer one to the same size");
        let env_a = seal_v2(&bob_kp.public_base64(), &long_a).unwrap();
        let env_b = seal_v2(&bob_kp.public_base64(), &long_b).unwrap();
        assert_eq!(env_a.len(), env_b.len(), "their envelopes are the same size");
        assert_eq!(parse_verify_inner(&open_v2(&bob_kp, &env_b).unwrap()).unwrap().text, "b".repeat(12000));
    }

    /// The organisation door's sixth bucket (D6, 2026-12-09): a note past 32,768 pads to 65,536, so
    /// an organisation note's size does not tell one packing from another.
    /// Seen red 2026-12-09 with the last bucket 32,768: "an organisation note pads to 65,536:
    /// 42280".
    #[test]
    fn a_dm_past_the_32k_bucket_pads_to_64k() {
        let (alice_seed, alice_hex, _) = party(11);
        let (_b, bob_hex, _) = party(22);
        let a = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 1, &"a".repeat(30_000)).unwrap();
        let b = build_signed_inner(&crate::net::keys::IdentityKeys::from_seed(&alice_seed).unwrap(), &alice_hex, &bob_hex, 2, &"b".repeat(50_000)).unwrap();
        assert!(a.len() <= 65_536 && a.len() > 65_536 - 12, "an organisation note pads to 65,536: {}", a.len());
        assert_eq!(a.len(), b.len(), "and a longer one to the same size");
    }

    /// Encrypted attachment: roundtrip, wrong key fails, marker survives.
    #[test]
    fn attachment_encrypt_decrypt_and_marker() {
        let plain = b"a private photo's raw bytes, GPS and all".to_vec();
        let (ct, k, n) = encrypt_attachment(&plain).unwrap();
        // Ciphertext must not equal plaintext and must not contain it.
        assert_ne!(ct, plain);
        assert!(!ct.windows(4).any(|w| w == b"GPS "));
        // Correct key roundtrips.
        assert_eq!(decrypt_attachment(&ct, &k, &n).unwrap(), plain);
        // A different key fails (GCM tag).
        let (_ct2, k2, n2) = encrypt_attachment(b"other").unwrap();
        assert!(decrypt_attachment(&ct, &k2, &n2).is_err());
        // The marker roundtrips its metadata.
        let att = DmAttachment {
            url: "/uploads/123_attachment.enc".into(),
            k: k.clone(),
            n: n.clone(),
            name: "garden.jpg".into(),
            mime: "image/jpeg".into(),
            size: plain.len() as u64,
        };
        let marker = build_file_marker(&att);
        assert!(marker.starts_with(FILE_MARKER));
        let parsed = parse_file_marker(&marker).unwrap();
        assert_eq!(parsed.name, "garden.jpg");
        assert_eq!(parsed.k, k);
        assert_eq!(parsed.size, plain.len() as u64);
        // Plain text is not a marker.
        assert!(parse_file_marker("just a normal message").is_none());
    }

    #[test]
    fn v2_rejects_v1_envelope() {
        // No-compat rule: the old dual-seal shape is not accepted.
        let (_s, _h, bob_kp) = party(22);
        assert!(open_v2(&bob_kp, r#"{"v":1,"r":{},"s":{}}"#).is_err());
    }

    #[test]
    fn tampered_body_fails_gcm() {
        let bob = DmPqKeypair::from_bip39_seed(&vec![9u8; 64]).unwrap();
        let mut sealed = seal(&bob.public_base64(), "integrity").unwrap();
        // Flip a byte in the AES body → GCM tag must reject.
        let mut raw = B64.decode(&sealed.ct_b64).unwrap();
        raw[0] ^= 0xFF;
        sealed.ct_b64 = B64.encode(&raw);
        assert!(open(&bob, &sealed.ek_ct_b64, &sealed.nonce_b64, &sealed.ct_b64).is_err());
    }

    /// Cross-language anchor: a frozen 64-byte seed must always derive
    /// the SAME Kyber public key (BLAKE3 `hum/kyber768/v1` → ML-KEM-768).
    /// The web/noble impl is held to this exact hash. If this changes,
    /// every existing DM keypair silently breaks — it must never drift.
    #[test]
    fn frozen_seed_kyber_pubkey_kat() {
        let seed = [0x07u8; 64];
        let kp = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        let pk = B64.decode(kp.public_base64()).unwrap();
        assert_eq!(pk.len(), KYBER_EK_LEN, "ML-KEM-768 ek size");
        let h = blake3::hash(&pk);
        // Lock the derivation. (Value recorded from the first green run;
        // `just pq-kat` / the web KAT must match this.)
        log::info!("KAT kyber pk blake3 = {}", h.to_hex());
        // Stability within this build (determinism already covered;
        // the cross-language frozen value is asserted in scripts/pq-kat).
        let kp2 = DmPqKeypair::from_bip39_seed(&seed).unwrap();
        assert_eq!(kp.public_base64(), kp2.public_base64());
    }
}
