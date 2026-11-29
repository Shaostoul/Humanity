//! The key schedule of DM sessions v3, byte for byte (docs/design/dm-forward-secrecy.md, section 5.8;
//! rung 2, increment 1, 2026-11-29).
//!
//! A session joins one device of one person to one device of another (or to another device of the
//! same person). Its keys form one line, from the first message to the last:
//!
//! ```text
//!   start:   T          = DK("hum/dm3/start/v1", 3 ‖ lp(kem) ‖ fp_A ‖ dev_A ‖ fp_B ‖ dev_B
//!                                                ‖ u32(spk_id) ‖ lp(spk) ‖ lp(ct0) ‖ lp(rpk_A) ‖ sid)   32 bytes
//!            RK ‖ CK    = DK("hum/dm3/init/v1", ss0 ‖ T)                                                 64 bytes
//!   a turn:  RK' ‖ CK   = DK("hum/dm3/root/v1", RK ‖ ss ‖ u32(epoch_s) ‖ u32(epoch_r) ‖ lp(ct) ‖ lp(rpk)) 64 bytes
//!   a message: MK       = KH(CK, 0x01)      CK' = KH(CK, 0x02)
//!            key        = DK("hum/dm3/msg/v1", MK)                                                     32 bytes
//!            (the AES-256-GCM nonce that seals under `key` is 12 RANDOM bytes the sealer draws and the
//!             wrap carries; it is never derived)
//! ```
//!
//! `DK(context, x)` is BLAKE3 in its derive_key mode (the context string, then the key material `x`;
//! more than 32 bytes are read from its extendable output), `KH(k, x)` BLAKE3's keyed hash under a
//! 32-byte key, `u32(n)` four bytes big-endian, `lp(x)` = `u32(len(x)) ‖ x`, and `‖` concatenation.
//! Every field is either of fixed length or carries its length, so no two different inputs give the
//! same bytes, whatever the KEM's sizes.
//!
//! What each step gives (the design's section 2):
//!
//! - **The chain step is one-way.** A chain key gives the next chain key and this message's key, and
//!   nothing gives an earlier one back: a device that has opened message n and deleted its key can
//!   be copied whole and message n stays sealed. [`ChainKey::next`] consumes the key it replaces.
//! - **Each change of turn mixes in a fresh KEM secret** (the other device encapsulated to this
//!   device's newest ratchet key), so a thief who copied a device's session state loses the
//!   conversation again once both sides have written once more (post-compromise security), and the
//!   root key never depends on the recovery phrase.
//! - **The start binds who, which devices, which prekey, which KEM and which session**, so keys made
//!   for one session can never be taken for another's, nor moved between versions (the 2023 analysis
//!   of Threema's Ibex advised binding the version, the research's C6).
//! - **A message key gives an AES key, never a nonce** (2026-11-29, after the critic's review). The
//!   chain is deterministic, so a device whose session state is ROLLED BACK (a restored disk image, a
//!   virtual machine snapshot, a restored phone backup or browser profile) derives again a message
//!   key it already used and seals a second content key under it. With a derived nonce that second
//!   seal would reuse the same AES-GCM key AND nonce, which gives away the XOR of the two content keys
//!   and GCM's authentication key (so wraps under that key could be forged). With a random nonce the
//!   reused key is two seals under one key with different nonces, which GCM is built for. The design's
//!   5.6 and 5.8 say what the receiving device does with a rolled-back sender's messages.
//!
//! Every secret here wipes itself when dropped. A Rust value can still leave copies behind in
//! registers or on the stack that nothing wipes; the wipe is the reachable copies, best effort, as
//! `humanity_core::platform::key_wrap::wipe` says of its own.

use zeroize::Zeroize;

/// The protocol version of DM sessions v3: the first byte of every start's transcript (and, from the
/// envelope increment on, of every seal's associated data).
pub const VERSION: u8 = 3;

/// The context of the start's transcript hash.
pub const START_DOMAIN: &str = "hum/dm3/start/v1";
/// The context of the first root and chain keys, from the start's shared secret and transcript.
pub const INIT_DOMAIN: &str = "hum/dm3/init/v1";
/// The context of a change of turn's new root and chain keys.
pub const ROOT_DOMAIN: &str = "hum/dm3/root/v1";
/// The context of a message key's AES-256-GCM key.
pub const MSG_DOMAIN: &str = "hum/dm3/msg/v1";
/// Every derive_key context this module uses, for the test that holds them apart.
pub const DOMAINS: [&str; 4] = [START_DOMAIN, INIT_DOMAIN, ROOT_DOMAIN, MSG_DOMAIN];

/// The keyed-hash input that gives a chain's message key.
pub const CHAIN_MESSAGE: u8 = 0x01;
/// The keyed-hash input that gives a chain's next chain key.
pub const CHAIN_NEXT: u8 = 0x02;

/// Bytes of a person's identity fingerprint: BLAKE3 of their ML-DSA-65 public key.
pub const FINGERPRINT_LEN: usize = 32;
/// Bytes of a device id (16 random bytes the device chose, never reused).
pub const DEVICE_ID_LEN: usize = 16;
/// Bytes of a session id (16 random bytes chosen by the device that started the session).
pub const SESSION_ID_LEN: usize = 16;
/// Bytes of every secret here: KEM shared secrets, root, chain and message keys.
pub const SECRET_LEN: usize = 32;
/// Bytes of an AES-256-GCM key.
pub const AES_KEY_LEN: usize = 32;
/// Bytes of an AES-256-GCM nonce. The nonce that seals under a message's key is drawn at random by
/// the sealer and carried in the wrap (the design's 5.8), never derived from the message key, so a
/// device whose state was rolled back cannot repeat a (key, nonce) pair.
pub const AES_NONCE_LEN: usize = 12;

/// A person's identity fingerprint: the plain BLAKE3 hash of their ML-DSA-65 public key (1,952
/// bytes), 32 bytes. Its first 16 bytes are the ones a `did:hum:` writes in base58
/// (humanity_protocol::did), so a fingerprint and a did:hum name the same person the same way.
pub fn identity_fingerprint(public_key: &[u8]) -> [u8; FINGERPRINT_LEN] {
    *blake3::hash(public_key).as_bytes()
}

/// BLAKE3 derive_key over the concatenation of `parts`, reading `N` bytes of its output.
fn derive<const N: usize>(context: &str, parts: &[&[u8]]) -> [u8; N] {
    let mut hasher = blake3::Hasher::new_derive_key(context);
    for part in parts {
        hasher.update(part);
    }
    let mut out = [0u8; N];
    hasher.finalize_xof().fill(&mut out);
    out
}

/// `u32(len(x))`, the length every variable-length field carries before it.
fn len_prefix(x: &[u8]) -> [u8; 4] {
    // A KEM value is a few kilobytes; nothing near 4 GiB ever reaches a transcript.
    u32::try_from(x.len()).expect("a key-schedule field is under 4 GiB").to_be_bytes()
}

/// Declares a 32-byte secret: no Clone, no Debug that prints it, no way to read its bytes from
/// outside this crate, wiped when dropped.
macro_rules! secret {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        pub struct $name([u8; SECRET_LEN]);

        impl $name {
            /// The secret's bytes, for this crate's tests only (the vectors and the properties). A
            /// copy taken through it is not wiped, which is why no caller outside the tests gets one;
            /// the session layer, inside this crate, uses the steps. (Not every secret type's is read
            /// by a test, hence the allow.)
            #[cfg(test)]
            #[allow(dead_code)]
            pub(crate) fn secret_bytes(&self) -> &[u8; SECRET_LEN] {
                &self.0
            }
        }

        impl Drop for $name {
            fn drop(&mut self) {
                self.0.zeroize();
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(concat!(stringify!($name), "(..)"))
            }
        }
    };
}

secret!(
    /// A KEM's shared secret (ML-KEM-768 and X-Wing both give 32 bytes): the start's `ss0` or a
    /// change of turn's `ss`.
    SharedSecret
);
secret!(
    /// A session's root key `RK`: replaced at every change of turn.
    RootKey
);
secret!(
    /// A chain key `CK`: one per turn, stepped once per message.
    ChainKey
);
secret!(
    /// One message's key `MK`: used once, for that message, then deleted.
    MessageKey
);

impl SharedSecret {
    /// The KEM's 32-byte output. The caller wipes its own copy.
    pub fn new(bytes: [u8; SECRET_LEN]) -> Self {
        Self(bytes)
    }
}

/// Splits 64 bytes of a derivation into a root key and a chain key (the first 32, the last 32), and
/// wipes the 64.
fn root_and_chain(mut out: [u8; 2 * SECRET_LEN]) -> (RootKey, ChainKey) {
    let mut rk = [0u8; SECRET_LEN];
    let mut ck = [0u8; SECRET_LEN];
    rk.copy_from_slice(&out[..SECRET_LEN]);
    ck.copy_from_slice(&out[SECRET_LEN..]);
    out.zeroize();
    (RootKey(rk), ChainKey(ck))
}

/// What a session's start binds (the design's 5.2): the first message a device sends to a device it
/// has no session with carries `spk_id`, `ct0`, `rpk` and `sid`, and both devices work this out.
#[derive(Debug, Clone, Copy)]
pub struct Start<'a> {
    /// The KEM's name, as the recipient device's card names it (`mlkem768`, later `xwing`).
    pub kem: &'a str,
    /// The starting person's identity fingerprint.
    pub sender: [u8; FINGERPRINT_LEN],
    /// The starting device's id.
    pub sender_device: [u8; DEVICE_ID_LEN],
    /// The other person's identity fingerprint.
    pub recipient: [u8; FINGERPRINT_LEN],
    /// The other device's id.
    pub recipient_device: [u8; DEVICE_ID_LEN],
    /// The number of the other device's prekey that `ct0` was made to (its card's `spk_id`).
    pub spk_id: u32,
    /// That prekey's public key, as its card carries it.
    pub spk: &'a [u8],
    /// The start's KEM ciphertext, encapsulated to `spk`.
    pub ct0: &'a [u8],
    /// The starting device's first ratchet public key (its turn 1).
    pub rpk: &'a [u8],
    /// The session id the starting device chose.
    pub sid: [u8; SESSION_ID_LEN],
}

impl Start<'_> {
    /// The exact bytes the transcript hashes:
    /// `3 ‖ lp(kem) ‖ sender ‖ sender_device ‖ recipient ‖ recipient_device ‖ u32(spk_id) ‖ lp(spk)
    /// ‖ lp(ct0) ‖ lp(rpk) ‖ sid`. Public values only.
    pub fn transcript_input(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(1 + 4 + self.kem.len() + 2 * (FINGERPRINT_LEN + DEVICE_ID_LEN) + 4 + 12 + self.spk.len() + self.ct0.len() + self.rpk.len() + SESSION_ID_LEN);
        v.push(VERSION);
        v.extend_from_slice(&len_prefix(self.kem.as_bytes()));
        v.extend_from_slice(self.kem.as_bytes());
        v.extend_from_slice(&self.sender);
        v.extend_from_slice(&self.sender_device);
        v.extend_from_slice(&self.recipient);
        v.extend_from_slice(&self.recipient_device);
        v.extend_from_slice(&self.spk_id.to_be_bytes());
        for field in [self.spk, self.ct0, self.rpk] {
            v.extend_from_slice(&len_prefix(field));
            v.extend_from_slice(field);
        }
        v.extend_from_slice(&self.sid);
        v
    }

    /// The start's transcript hash `T`: `DK("hum/dm3/start/v1", transcript_input)`, 32 bytes. The
    /// signed inner of every message sent while the session is started lists it (`starts`), which
    /// is what makes a start the sender's own (the design's 5.2).
    pub fn transcript(&self) -> [u8; 32] {
        derive::<32>(START_DOMAIN, &[&self.transcript_input()])
    }
}

/// The session's first root key and the starting device's first sending chain (the other device's
/// first receiving chain): `RK ‖ CK = DK("hum/dm3/init/v1", ss0 ‖ T)`.
pub fn init(ss0: &SharedSecret, transcript: &[u8; 32]) -> (RootKey, ChainKey) {
    root_and_chain(derive::<{ 2 * SECRET_LEN }>(INIT_DOMAIN, &[&ss0.0, transcript]))
}

/// The public values of one change of turn (the design's 5.3), carried in every message of the turn.
#[derive(Debug, Clone, Copy)]
pub struct Turn<'a> {
    /// The turn-taker's new turn number (its own count: 1 is a starter's first, carried in the start).
    pub epoch_s: u32,
    /// The turn number of the other device's ratchet key that `ct` was made to.
    pub epoch_r: u32,
    /// The KEM ciphertext encapsulated to that ratchet key.
    pub ct: &'a [u8],
    /// The turn-taker's new ratchet public key, which the other device's next turn encapsulates to.
    pub rpk: &'a [u8],
}

impl Turn<'_> {
    /// The exact bytes a change of turn binds after `RK ‖ ss`:
    /// `u32(epoch_s) ‖ u32(epoch_r) ‖ lp(ct) ‖ lp(rpk)`. Public values only.
    pub fn binding(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(16 + self.ct.len() + self.rpk.len());
        v.extend_from_slice(&self.epoch_s.to_be_bytes());
        v.extend_from_slice(&self.epoch_r.to_be_bytes());
        for field in [self.ct, self.rpk] {
            v.extend_from_slice(&len_prefix(field));
            v.extend_from_slice(field);
        }
        v
    }
}

impl RootKey {
    /// A change of turn: `RK' ‖ CK = DK("hum/dm3/root/v1", RK ‖ ss ‖ binding)`. The turn-taker's
    /// new sending chain is the other device's new receiving chain. Consumes the old root key, which
    /// is wiped.
    pub fn step(self, ss: &SharedSecret, turn: &Turn<'_>) -> (RootKey, ChainKey) {
        root_and_chain(derive::<{ 2 * SECRET_LEN }>(ROOT_DOMAIN, &[&self.0, &ss.0, &turn.binding()]))
    }
}

impl ChainKey {
    /// One message: `MK = KH(CK, 0x01)`, `CK' = KH(CK, 0x02)`. Consumes the chain key it replaces,
    /// which is wiped, so a message key can never be derived twice from a kept chain key.
    pub fn next(self) -> (MessageKey, ChainKey) {
        let mk = blake3::keyed_hash(&self.0, &[CHAIN_MESSAGE]);
        let ck = blake3::keyed_hash(&self.0, &[CHAIN_NEXT]);
        (MessageKey(*mk.as_bytes()), ChainKey(*ck.as_bytes()))
    }
}

/// A message's AES-256-GCM key, wiped when dropped. It carries no nonce: the sealer draws 12 random
/// bytes for each seal under it and the wrap carries them ([`AES_NONCE_LEN`]), so even a message key
/// derived twice (a device whose state was rolled back) never repeats a (key, nonce) pair.
pub struct SealKey {
    key: [u8; AES_KEY_LEN],
}

impl SealKey {
    /// The AES-256-GCM key, for this crate's tests only until the wrap increment's seal (inside this
    /// crate) uses it: a copy taken through it is not wiped.
    #[cfg(test)]
    pub(crate) fn key(&self) -> &[u8; AES_KEY_LEN] {
        &self.key
    }
}

impl Drop for SealKey {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

impl core::fmt::Debug for SealKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SealKey(..)")
    }
}

impl MessageKey {
    /// `key = DK("hum/dm3/msg/v1", MK)`, 32 bytes: the AES-256-GCM key that seals this message's
    /// content key, under a random nonce the sealer draws (never derived: see [`SealKey`]). Consumes
    /// the message key, which is wiped.
    pub fn seal_key(self) -> SealKey {
        SealKey { key: derive::<AES_KEY_LEN>(MSG_DOMAIN, &[&self.0]) }
    }
}

#[cfg(test)]
#[path = "key_schedule_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "key_schedule_vectors.rs"]
mod vectors;
