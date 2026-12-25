//! The key holder: the one place the identity's secret lives (2026-12-14; docs/design/base-service.md,
//! section 8, "Preparing the code", prep A, seam 1).
//!
//! WHERE: here in the network layer (humanity-net in the crate plan), beside src/net/identity.rs,
//! because the signer is the seam BOTH programs share and the network code and the pages take it.
//! The base service (src/base/ from rung 0, humanity-base) sits above them, so a holder kept there
//! could not be named by them. What is the base service's alone moves there: the code that loads
//! the key from disk, the signing policy, the pipe's server half.
//!
//! WHY: the identity is 32 secret bytes (the BIP39 seed, the 24-word recovery phrase's entropy), and
//! every key the app uses is derived from them under its own label (src/net/identity.rs): Dilithium3
//! to sign, Kyber768 to open direct messages, the wallet's Ed25519 key, the keys of the files kept
//! sealed on this computer. Until 2026-12-14 those bytes sat in `GuiState` as a plain `Vec<u8>` that
//! about 60 files read and copied. The base-service split (the game as a second program that never
//! holds the key) needs one door instead: whoever wants a signature asks the holder, saying what it
//! is for, and nothing outside the holder ever sees the bytes. In the base service the holder keeps
//! the secret; in the game (rung 1) the same calls will travel over the pipe, and the base service's
//! signing policy will decide by the [`Signing`] kind (a chat line at once, a vote only after the
//! person's click in the base service's own window).
//!
//! HOW TO USE IT: `state.identity.identity_keys` is `Some` while the identity is unlocked. Ask it for what you
//! need by name: [`IdentityKeys::sign_chat`], [`IdentityKeys::sign_request`],
//! [`IdentityKeys::sign_object`], [`IdentityKeys::dm_keypair`], [`IdentityKeys::file_key`] and the
//! rest. Never add a method that hands out the secret: [`IdentityKeys::secret`] exists only for the
//! code that stores the key itself (encrypting it under the passphrase or a PIN, recovery shares),
//! and tests/key_holder_lint.rs holds the list of files allowed to call it, with the primitives in
//! src/net/identity.rs that take raw bytes.
//!
//! Cloning is cheap (one shared copy behind an `Arc`), and the bytes are wiped when the last clone
//! is dropped (`key_wrap::wipe`, volatile writes the compiler cannot skip).

use std::sync::Arc;

use humanity_protocol::object::{Object, ObjectBuilder};
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

use crate::net::dm_pq::DmPqKeypair;
use crate::net::identity::{self, PqIdentity};

/// What a signature is for: the kinds the signing policy will tell apart once the game asks for
/// signatures over the pipe (base-service.md, "Before rung 1", item 2). Each signing call names one,
/// so the policy has a single place to read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signing {
    /// A chat message the person typed.
    Chat,
    /// A request to a server: a read, an upload, an account export, an admin call
    /// (`hum/request/v2`).
    Request,
    /// The answer to a server's sign-in challenge (`hum/identify/v2`).
    SignIn,
    /// A direct message's or a group's own signature, and the group's objects.
    Message,
    /// The person's profile, its withdrawal, and their key card.
    Profile,
    /// A vote on a proposal.
    Vote,
    /// An organisation's act: founding it, an invitation, an answer, an event, a door.
    Organisation,
    /// A market listing.
    Listing,
    /// A server owner's or admin's action: held messages, owner changes.
    ServerAdmin,
    /// A pass that lets someone fetch a file.
    Pass,
    /// The copy of their home that friends are shown (humanity_protocol::home_seal).
    Home,
    /// A report of a message, a person or a group.
    Report,
    /// The base service's answer to a program checking it over the local pipe (base-service.md,
    /// rung 0): `hum/base-pipe-check/v1` over a hash of two nonces, bytes no side chooses alone and no
    /// other signature shares (humanity_protocol::pipe).
    PipeCheck,
}

/// The identity's secret, wiped when dropped.
struct Secret([u8; 32]);

impl Drop for Secret {
    fn drop(&mut self) {
        humanity_core::platform::key_wrap::wipe(&mut self.0);
    }
}

/// The unlocked identity: signs, opens and derives, and never hands out its secret (see the module
/// notes for the one exception).
#[derive(Clone)]
pub struct IdentityKeys(Arc<Secret>);

impl std::fmt::Debug for IdentityKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the bytes, in a log or a panic message.
        f.write_str("IdentityKeys(..)")
    }
}

impl PartialEq for IdentityKeys {
    fn eq(&self, other: &Self) -> bool {
        self.0 .0 == other.0 .0
    }
}

impl Eq for IdentityKeys {}

impl IdentityKeys {
    /// The holder for an identity's 32 bytes (unlocked from the passphrase, a PIN, the key store,
    /// the recovery phrase or a device link). `None` unless exactly 32 bytes: every identity this
    /// app makes or restores is 32.
    pub fn from_seed(seed: &[u8]) -> Option<IdentityKeys> {
        let bytes: [u8; 32] = seed.try_into().ok()?;
        Some(IdentityKeys(Arc::new(Secret(bytes))))
    }

    /// How many holders share this key's memory, which is wiped when the last one drops (tests only:
    /// the base service's lock proves it leaves none behind, src/base/unlock.rs).
    #[cfg(test)]
    pub(crate) fn holders(&self) -> usize {
        Arc::strong_count(&self.0)
    }

    /// A new identity from the operating system's random source.
    pub fn generate() -> IdentityKeys {
        let mut fresh = identity::generate_new_seed();
        let keys = IdentityKeys::from_seed(&fresh).expect("generate_new_seed makes 32 bytes");
        humanity_core::platform::key_wrap::wipe(&mut fresh);
        keys
    }

    fn seed(&self) -> &[u8; 32] {
        &self.0 .0
    }

    /// The Dilithium3 signing key, made for one use and dropped after it.
    fn signing_key(&self) -> DilithiumKeypair {
        DilithiumKeypair::from_seed(&derive_dilithium_seed(self.seed()))
    }

    /// Notes what was signed (debug level only; never what the bytes were).
    fn note(what: Signing) {
        log::debug!("signed: {what:?}");
    }

    // ── Signing, each call naming what it is for ────────────────────────────────────────────────

    /// A chat message's signature (`content\ntimestamp`; identity::pq_sign_chat).
    pub fn sign_chat(&self, content: &str, timestamp: u64) -> String {
        Self::note(Signing::Chat);
        identity::pq_sign_chat(self.seed(), content, timestamp)
    }

    /// A request to the server at `server_url` (identity::pq_sign_request).
    pub fn sign_request(&self, server_url: &str, purpose: &str, timestamp: u64) -> String {
        Self::note(Signing::Request);
        identity::pq_sign_request(self.seed(), server_url, purpose, timestamp)
    }

    /// The answer to a server's sign-in challenge on the socket opened at `opened_url`
    /// (identity::identify_response).
    pub fn identify_response(&self, opened_url: &str, nonce: &str, public_key: &str) -> Result<String, &'static str> {
        Self::note(Signing::SignIn);
        identity::identify_response(self.seed(), opened_url, nonce, public_key)
    }

    /// A signed network object (a vote, a listing, a group's object).
    pub fn sign_object(&self, what: Signing, builder: ObjectBuilder) -> humanity_protocol::error::Result<Object> {
        Self::note(what);
        builder.sign(&self.signing_key())
    }

    /// A Dilithium3 signature over domain-separated bytes (a report, a pass, an owner's change).
    pub fn sign_bytes(&self, what: Signing, preimage: &[u8]) -> Vec<u8> {
        Self::note(what);
        self.signing_key().sign(preimage)
    }

    /// Lends the signing key to a protocol function that signs inside itself (an organisation's
    /// act, a profile frame, a friend pass). Keep the work inside `f` to the signing.
    pub fn with_signing_key<R>(&self, what: Signing, f: impl FnOnce(&DilithiumKeypair) -> R) -> R {
        Self::note(what);
        f(&self.signing_key())
    }

    // ── What others may see ─────────────────────────────────────────────────────────────────────

    /// The public half: the Dilithium3 key (the chat identity) and the Kyber768 key for direct
    /// messages.
    pub fn pq_identity(&self) -> Result<PqIdentity, String> {
        identity::derive_pq_identity(self.seed())
    }

    /// The Dilithium3 public key: the identity's own key.
    pub fn public_key(&self) -> Vec<u8> {
        self.signing_key().public_key()
    }

    /// The Dilithium3 public key in hex.
    pub fn public_key_hex(&self) -> String {
        hex::encode(self.public_key())
    }

    /// The wallet's Solana address (identity::wallet_address).
    pub fn wallet_address(&self) -> String {
        identity::wallet_address(self.seed()).unwrap_or_default()
    }

    /// The wallet's Ed25519 public key in hex.
    pub fn wallet_pubkey_hex(&self) -> String {
        identity::wallet_pubkey_hex(self.seed()).unwrap_or_default()
    }

    // ── The base service's own uses ─────────────────────────────────────────────────────────────

    /// The Kyber768 keypair that opens direct messages and group keys sealed to this identity.
    pub fn dm_keypair(&self) -> Result<DmPqKeypair, String> {
        DmPqKeypair::from_bip39_seed(self.seed())
    }

    /// The bare Kyber768 keypair (the one inside [`IdentityKeys::dm_keypair`]), for opening what a
    /// server's owner tools seal to this identity (held messages, owner changes).
    pub fn kyber_keypair(&self) -> Result<humanity_protocol::pq_crypto::KyberKeypair, String> {
        humanity_protocol::pq_crypto::KyberKeypair::from_seed(&humanity_protocol::pq_crypto::derive_kyber_seed(self.seed())).map_err(|e| e.to_string())
    }

    /// Lends the secret to a builder in the protocol crate that still takes the identity's 32 bytes
    /// (an organisation's pass, a key card, a profile copy, an owner's action). The protocol crate
    /// sits below this one and cannot name the holder, so these builders take the bytes; the rung
    /// that turns them to a signer the holder passes in retires this method. tests/key_holder_lint.rs
    /// counts its callers, and the count only goes down.
    pub fn lend_secret<R>(&self, what: Signing, f: impl FnOnce(&[u8]) -> R) -> R {
        Self::note(what);
        f(self.seed())
    }

    /// The key a file kept sealed on this computer is sealed under, one per `domain`
    /// (humanity_core::sealed_file::key).
    pub fn file_key(&self, domain: &str) -> [u8; 32] {
        humanity_core::sealed_file::key(domain, self.seed())
    }

    /// The wallet's Ed25519 signing key.
    pub fn wallet_signing_key(&self) -> ed25519_dalek::SigningKey {
        identity::wallet_signing_key(self.seed()).expect("the key holder always holds 32 bytes")
    }

    /// The 24-word recovery phrase, to show the person.
    pub fn recovery_phrase(&self) -> String {
        identity::mnemonic_from_seed(self.seed()).unwrap_or_default()
    }

    /// The device-link code a phone scans to become this same account (identity::device_link_url).
    pub fn device_link_url(&self, name: &str) -> String {
        identity::device_link_url(self.seed(), name).unwrap_or_default()
    }

    /// The secret itself, ONLY for the code that stores the key: sealing it under the passphrase or a
    /// PIN, the key store, recovery shares. tests/key_holder_lint.rs lists the files allowed to call
    /// this; anything else asks for what it needs by name above.
    pub fn secret(&self) -> &[u8; 32] {
        self.seed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_thirty_two_bytes_make_a_holder() {
        assert!(IdentityKeys::from_seed(&[7u8; 32]).is_some());
        assert!(IdentityKeys::from_seed(&[7u8; 31]).is_none(), "short");
        assert!(IdentityKeys::from_seed(&[7u8; 64]).is_none(), "long");
    }

    #[test]
    fn the_holder_signs_as_the_primitives_do() {
        let seed = [7u8; 32];
        let keys = IdentityKeys::from_seed(&seed).unwrap();
        assert_eq!(keys.sign_chat("hello", 5), identity::pq_sign_chat(&seed, "hello", 5));
        assert_eq!(keys.sign_request("https://a.example/", "p", 9), identity::pq_sign_request(&seed, "https://a.example/", "p", 9));
        assert_eq!(keys.pq_identity().unwrap().dilithium_hex, keys.public_key_hex());
        assert_eq!(keys.file_key("d"), humanity_core::sealed_file::key("d", &seed));
        assert_eq!(Some(keys.wallet_address()), identity::wallet_address(&seed));
        assert_eq!(Some(keys.recovery_phrase()), identity::mnemonic_from_seed(&seed));
        assert_eq!(keys.dm_keypair().unwrap().public_base64(), DmPqKeypair::from_bip39_seed(&seed).unwrap().public_base64());
    }

    #[test]
    fn the_secret_never_shows_in_debug_text() {
        let keys = IdentityKeys::from_seed(&[171u8; 32]).unwrap();
        let text = format!("{keys:?} {:?}", Some(keys.clone()));
        assert!(!text.contains("171") && !text.contains("ab"), "{text}");
    }
}
