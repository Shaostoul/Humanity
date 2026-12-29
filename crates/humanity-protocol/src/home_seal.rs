//! THE SEAL ON A HOME THAT ONLY SOME PEOPLE MAY COME INTO (docs/design/who-may-come-in.md, section 5): its person's app seals the
//! copy visitors are shown to those people's key cards, the server keeps a parcel it cannot read, and each of them opens it with
//! their own key. A home that is open to everybody is not sealed: everybody may see it.
//!
//! NO NEW ALGORITHM (the row "A home shown to some people" of docs/reference/cryptography.md names every value here). Each parcel
//! has a fresh random 32-byte key, so whoever may no longer come in cannot open the next one. That key is WRAPPED once for each
//! person: ML-KEM-768 to the key on their card, a wrapping key from BLAKE3 `derive_key(`[`WRAP`]`, shared secret)`, and AES-256-GCM.
//! The copy is sealed by AES-256-GCM under BLAKE3 `derive_key(`[`BODY`]`, key)`. Both nonces are zero: each of those keys seals one
//! thing once. The associated data names the home's person, server and plot, and for the copy every byte before it.
//!
//! SIGNED INSIDE by the home's person (Dilithium3 / ML-DSA-65), over who they are, which server, which plot, and the copy's BLAKE3
//! hash. Anybody can seal something to a key card, so without it a server could show rooms of its own making as a friend's. It can still
//! show an older parcel of theirs, which it had. The server is named by the address the app opened, as in a household permit: many
//! servers have a plot of the same name, and rooms shown to somebody on one are not to be shown as that person's on another.
//!
//! WHAT THE SERVER CAN TELL: how large the parcel is, and that it is for up to so many people. The places are filled up to 4, 8, 16
//! and so on with keys nobody holds, and stand in no order that says anything: the reader tries each.
//!
//! BYTES: [`MAGIC`], how many places (2, big-endian), the places ([`PLACE`] each: the ML-KEM-768 ciphertext and the wrapped key), then
//! the sealed body: the signature and the copy.

use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm,
};

use super::pq_crypto::{encapsulate_to, verify_dilithium, KyberKeypair, DILITHIUM_SIG_LEN, KYBER_CIPHERTEXT_LEN};

pub const MAGIC: &[u8; 8] = b"HUMHOME1";
/// The labels its keys are derived under, and the first line of what is signed.
pub const BODY: &str = "hum/home-copy/v1";
pub const WRAP: &str = "hum/home-copy-wrap/v1";
pub const SIGNED: &str = "hum/home-copy-sig/v1";
/// One person's place: the ciphertext, the wrapped key and its tag.
pub const PLACE: usize = KYBER_CIPHERTEXT_LEN + 32 + 16;
/// The most people one parcel is for: their places are over a quarter of a megabyte, which each of them fetches.
pub const MOST_PEOPLE: usize = 256;
const FEWEST_PLACES: usize = 4;

/// Where a server takes the copy of a home, sealed or not, and where one is asked for, by its plot after a stroke.
pub const PATH: &str = "/api/ship/home-copy";
/// The largest copy, packed. A furnished homestead is about a tenth of it.
pub const MOST_PACKED: usize = 256 * 1024;
/// The largest that is sent or fetched: one of those, sealed to as many people as one may be.
pub const MOST_SENT: usize = most(MOST_PACKED);

/// The largest parcel around a copy of `copy` bytes.
pub const fn most(copy: usize) -> usize {
    MAGIC.len() + 2 + MOST_PEOPLE * PLACE + DILITHIUM_SIG_LEN + copy + 16
}

/// Whose home a parcel shows (their identity key, hex) and where it stands: on which server (`signed_request::audience_of` its
/// address) and which plot there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Home<'a> {
    pub person: &'a str,
    pub server: &'a str,
    pub plot: &'a str,
}

impl Home<'_> {
    fn named(&self, label: &str) -> String {
        format!("{label}\n{}\n{}\n{}", self.person, self.server, self.plot)
    }

    /// The associated data of the body: the home, and every byte that stands before it.
    fn after(&self, before: &[u8]) -> String {
        format!("{}\n{}", self.named(BODY), blake3::hash(before).to_hex())
    }

    /// What the home's person signs of `copy`.
    pub fn signed(&self, copy: &[u8]) -> String {
        format!("{}\n{}", self.named(SIGNED), blake3::hash(copy).to_hex())
    }
}

fn cipher(label: &str, key: &[u8; 32]) -> Aes256Gcm {
    Aes256Gcm::new(&blake3::derive_key(label, key).into())
}

/// Is `bytes` such a parcel, whoever it is for? A copy anybody can read starts otherwise.
pub fn is_sealed(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// Has `bytes` the shape of such a parcel around a copy of at most `copy` bytes? What a server that cannot open it can ask of it.
pub fn well_made(bytes: &[u8], copy: usize) -> bool {
    let Some((count, _)) = bytes.strip_prefix(MAGIC.as_slice()).and_then(|rest| rest.split_first_chunk::<2>()) else { return false };
    let places = u16::from_be_bytes(*count) as usize;
    let body = bytes.len().checked_sub(MAGIC.len() + 2 + places * PLACE);
    (FEWEST_PLACES..=MOST_PEOPLE).contains(&places) && places.is_power_of_two() && body.is_some_and(|b| (DILITHIUM_SIG_LEN + 16..=DILITHIUM_SIG_LEN + 16 + copy).contains(&b))
}

/// `copy` of `home`, sealed to the ML-KEM-768 keys of `people` (1 to [`MOST_PEOPLE`]) and signed by `sign`, which is the home's person's.
/// Somebody whose card has bytes on it that are no such key is left out, and keeps nobody else from theirs. Err when none is left.
pub fn seal(people: &[&[u8]], home: &Home, copy: &[u8], sign: impl FnOnce(&[u8]) -> Vec<u8>) -> Result<Vec<u8>, String> {
    if people.is_empty() || people.len() > MOST_PEOPLE {
        return Err(format!("a home is sealed to 1 to {MOST_PEOPLE} people, not {}", people.len()));
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|e| format!("random: {e}"))?;
    let wrap = |to: &[u8]| -> Result<Vec<u8>, String> {
        let (mut place, shared) = encapsulate_to(to).map_err(|e| format!("encapsulate: {e}"))?;
        let aad = home.named(WRAP);
        let wrapped = cipher(WRAP, &shared).encrypt(&[0u8; 12].into(), Payload { msg: &key, aad: aad.as_bytes() });
        place.extend(wrapped.map_err(|e| format!("wrap: {e}"))?);
        Ok(place)
    };
    let mut places: Vec<_> = people.iter().filter_map(|to| wrap(to).ok()).collect();
    if places.is_empty() {
        return Err("nobody it is for has a key it can be sealed to".into());
    }
    let full = places.len().next_power_of_two().max(FEWEST_PLACES);
    while places.len() < full {
        // Its secret half is let go here.
        places.push(wrap(&KyberKeypair::generate().map_err(|e| format!("a key: {e}"))?.public_key())?);
    }
    // Every place starts with fresh random-looking bytes, so their order says nothing of whose is which.
    places.sort_unstable();

    let mut out = [MAGIC.as_slice(), &(places.len() as u16).to_be_bytes()].concat();
    out.extend(places.concat());
    let mut plain = sign(home.signed(copy).as_bytes());
    plain.extend_from_slice(copy);
    let aad = home.after(&out);
    let body = cipher(BODY, &key).encrypt(&[0u8; 12].into(), Payload { msg: &plain, aad: aad.as_bytes() });
    out.extend(body.map_err(|e| format!("seal: {e}"))?);
    Ok(out)
}

/// The copy in `parcel`, if it is of `home`, sealed to `me` and signed by the home's person.
pub fn open(me: &KyberKeypair, home: &Home, parcel: &[u8]) -> Result<Vec<u8>, String> {
    let cut = || "it is cut short".to_string();
    let rest = parcel.strip_prefix(MAGIC.as_slice()).ok_or("it is no sealed home")?;
    let (count, rest) = rest.split_first_chunk::<2>().ok_or_else(cut)?;
    let count = u16::from_be_bytes(*count) as usize;
    if count == 0 || count > MOST_PEOPLE {
        return Err(format!("it names {count} places"));
    }
    let (places, body) = rest.split_at_checked(count * PLACE).ok_or_else(cut)?;
    let mine = places.chunks_exact(PLACE).find_map(|place| {
        let (sealed, wrapped) = place.split_at(KYBER_CIPHERTEXT_LEN);
        let shared = me.decapsulate(sealed).ok()?;
        let key = cipher(WRAP, &shared).decrypt(&[0u8; 12].into(), Payload { msg: wrapped, aad: home.named(WRAP).as_bytes() }).ok()?;
        <[u8; 32]>::try_from(key).ok()
    });
    let key = mine.ok_or("it is not sealed to you")?;
    let before = &parcel[..parcel.len() - body.len()];
    let mut plain = cipher(BODY, &key)
        .decrypt(&[0u8; 12].into(), Payload { msg: body, aad: home.after(before).as_bytes() })
        .map_err(|_| "it was changed on its way")?;
    if plain.len() < DILITHIUM_SIG_LEN {
        return Err(cut());
    }
    let copy = plain.split_off(DILITHIUM_SIG_LEN);
    let person = hex::decode(home.person).map_err(|_| "its person's key is none")?;
    verify_dilithium(&person, home.signed(&copy).as_bytes(), &plain).map_err(|_| "its person did not sign it")?;
    Ok(copy)
}

#[cfg(test)]
#[path = "home_seal_tests.rs"]
mod tests;
