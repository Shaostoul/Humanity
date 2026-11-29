//! The sign-in puzzle (2026-11-27, docs/design/flood-defense.md): the relay asks a newcomer for it
//! when the server is under heavy load, the desktop and phone app solve it (`solve`), and the relay
//! checks the answer (`check`) BEFORE the Dilithium3 signature, so a flood of sign-ins costs the
//! flood a moment per try and the relay about a microsecond.
//!
//! THE RULE (the website's twin is web/shared/puzzle.js; scripts/tests/puzzle-web.test.js holds the
//! two to the same answers, and `KNOWN_ANSWER` below pins this side):
//!
//! ```text
//! input  = seed (32 bytes: the sign-in challenge's nonce)
//!       || nonce (4 bytes, little-endian)
//!       || part index (1 byte)
//!       || "hum/puzzle/v1" (13 bytes)                 = 50 bytes, one BLAKE3 block
//! good   when BLAKE3(input)'s first 8 bytes, read as one big-endian number, have at least
//!        `bits` leading zero bits
//! answer = one nonce per part, part 0 first
//! ```
//!
//! WHY BLAKE3 HASHCASH. Compared with Tor's Equi-X and with Argon2 in
//! docs/reference/research/2026-11-27-proof-of-work/README.md: checking costs one hash per part
//! (Argon2's check costs as much as a try, so a flood of wrong answers would cost the relay as much
//! as the solver); it runs in the website as plain JavaScript (Equi-X needs WebAssembly, which the
//! site's Content-Security-Policy does not allow, and its Rust crate is LGPL); BLAKE3 is already
//! in every build, both apps and the relay. Its weakness, that a graphics card solves it far faster
//! than a phone, is answered by the puzzle being one layer of four: it only buys a place in line,
//! never an account, and every other limit still holds (the design's "What an attacker can still
//! do").
//!
//! WHY PARTS. One part's time varies wildly (a geometric number of tries: sometimes five times
//! the average); the total of eight parts rarely passes twice the average, so the "About N
//! seconds" a person is shown stays true.

/// What every input ends with, so no other BLAKE3 use of this project can be passed off as a puzzle
/// answer, nor an answer as anything else.
pub const DOMAIN: &[u8; 13] = b"hum/puzzle/v1";

/// The input's length: one BLAKE3 block.
pub const INPUT_LEN: usize = 50;

/// THE CAP, the one number both sides read (review of 2026-11-28, finding 4): the most leading zero
/// bits a part may need. The relay never asks more (flood.rs clamps every setting to it) and the
/// apps never try more (`Puzzle::new` refuses anything past it, so a hostile server cannot pin a
/// device's processor). 16 bits in 8 parts is about a second and a half on a low-end phone's
/// browser (docs/reference/research/2026-11-27-proof-of-work/). The website's twin is
/// web/shared/puzzle.js `CAP_BITS`, held equal to this by scripts/tests/puzzle-web.test.js.
pub const CAP_BITS: u8 = 16;

/// The parts in a puzzle, at most (the relay asks exactly this many). Same twin and test.
pub const CAP_PARTS: u8 = 8;

/// Tries per part before a solver gives up: 64 times a part's average, so an honest puzzle is
/// missed about once in e^64 (never), and a puzzle with no answer in reach ends instead of
/// spinning forever.
pub const GIVE_UP_FACTOR: u64 = 64;

/// One puzzle: the seed it is bound to, the bits each part needs and how many parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Puzzle {
    pub seed: [u8; 32],
    pub bits: u8,
    pub parts: u8,
}

impl Puzzle {
    /// A puzzle within the cap, or None: the only way an app accepts one from a server.
    pub fn new(seed: [u8; 32], bits: u8, parts: u8) -> Option<Puzzle> {
        (bits >= 1 && bits <= CAP_BITS && parts >= 1 && parts <= CAP_PARTS).then_some(Puzzle { seed, bits, parts })
    }

    /// The puzzle bound to a sign-in challenge's nonce (64 hex characters), or None.
    pub fn from_hex_seed(seed_hex: &str, bits: u8, parts: u8) -> Option<Puzzle> {
        let bytes = hex::decode(seed_hex).ok()?;
        let seed: [u8; 32] = bytes.try_into().ok()?;
        Puzzle::new(seed, bits, parts)
    }

    /// Tries the puzzle needs on average: parts x 2^bits.
    pub fn expected_tries(&self) -> f64 {
        f64::from(self.parts) * 2f64.powi(i32::from(self.bits))
    }
}

/// The 50-byte input for part `index` with `nonce`.
pub fn input(seed: &[u8; 32], index: u8, nonce: u32) -> [u8; INPUT_LEN] {
    let mut out = [0u8; INPUT_LEN];
    out[..32].copy_from_slice(seed);
    out[32..36].copy_from_slice(&nonce.to_le_bytes());
    out[36] = index;
    out[37..].copy_from_slice(DOMAIN);
    out
}

/// Leading zero bits of a hash's first 8 bytes read big-endian.
pub fn leading_zero_bits(hash: &[u8; 32]) -> u32 {
    let mut first = [0u8; 8];
    first.copy_from_slice(&hash[..8]);
    u64::from_be_bytes(first).leading_zeros()
}

/// Whether `nonce` answers part `index` of `p`.
pub fn part_good(p: &Puzzle, index: u8, nonce: u32) -> bool {
    let h = blake3::hash(&input(&p.seed, index, nonce));
    leading_zero_bits(h.as_bytes()) >= u32::from(p.bits)
}

/// Whether `nonces` answer `p`: exactly one per part, each good. Costs `p.parts` BLAKE3 calls of
/// one block each, and nothing else: no allocation, no lookup.
pub fn check(p: &Puzzle, nonces: &[u32]) -> bool {
    nonces.len() == usize::from(p.parts) && nonces.iter().enumerate().all(|(i, &n)| part_good(p, i as u8, n))
}

/// Solve `p`, giving up when `stop()` says so (checked every 65,536 tries; a person's Cancel) or
/// when a part takes [`GIVE_UP_FACTOR`] times its average. `progress(parts_done)` is called after
/// each part. None when stopped or given up: it always ends.
pub fn solve(p: &Puzzle, stop: impl FnMut() -> bool, progress: impl FnMut(u8)) -> Option<Vec<u32>> {
    let per_part = GIVE_UP_FACTOR.saturating_mul(1u64 << u32::from(p.bits.min(63)));
    solve_within(p, per_part, stop, progress)
}

/// [`solve`] with its own limit of tries per part (at most the 2^32 nonces there are).
pub fn solve_within(p: &Puzzle, tries_per_part: u64, mut stop: impl FnMut() -> bool, mut progress: impl FnMut(u8)) -> Option<Vec<u32>> {
    let limit = tries_per_part.min(1u64 << 32);
    let mut nonces = Vec::with_capacity(usize::from(p.parts));
    for index in 0..p.parts {
        let mut tried: u64 = 0;
        loop {
            if tried >= limit {
                return None;
            }
            if tried & 0xffff == 0 && stop() {
                return None;
            }
            let nonce = tried as u32;
            if part_good(p, index, nonce) {
                nonces.push(nonce);
                break;
            }
            tried += 1;
        }
        progress(index + 1);
    }
    Some(nonces)
}

/// The answer to the puzzle with seed 0x00..0x1f, 8 bits, 4 parts: pinned so a change to the rule
/// on either side (this file or web/shared/puzzle.js) fails a test (puzzle_tests.rs, and the web
/// test reads the same numbers from here).
pub const KNOWN_ANSWER: [u32; 4] = [8, 100, 1132, 306];

#[cfg(test)]
#[path = "puzzle_tests.rs"]
mod tests;
