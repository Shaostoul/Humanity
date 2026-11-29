//! Direct messages with forward secrecy: DM sessions v3 (docs/design/dm-forward-secrecy.md).
//!
//! Today every direct message is sealed to one Kyber768 (ML-KEM-768) key that the recipient's
//! recovery phrase can always make again: anyone who copies the sealed mail from a server and later
//! learns the phrase can open all of it. DM sessions v3 seal each message through a session between
//! two devices whose keys move forward with every message and every reply, and each device deletes
//! the keys once it has opened a message, so a copy taken from a server stays sealed for good. The
//! operator decided it on 2026-11-16 ("Agree with your recommendations. Best point to do this now is
//! before anyone is using the app."), and on 2026-11-20 that the website runs this same crate
//! compiled to WebAssembly, so there is one implementation to review.
//!
//! # What is built (rung 2, increment 1, 2026-11-29)
//!
//! [`key_schedule`]: every key a session derives, byte for byte (the design's section 5.8): the
//! start's transcript, the first root and chain keys, the root step a change of turn takes, the
//! chain step each message takes, and the AES-256-GCM key and nonce each message key gives. Pinned
//! by vectors both apps check (scripts/tests/fixtures/dm-v3/key-schedule-v1.json: this crate's
//! tests, and the website's independent recomputation in scripts/tests/dm3-key-schedule.test.js).
//!
//! Nothing calls it yet. Sessions, the KEM layer, the envelope and the cutover are the next
//! increments and rungs (the design's section 16), and every DM is sealed-sender v2 until the
//! cutover, which deletes v2 on both apps in one release.
//!
//! # Rules for this crate
//!
//! - It compiles to `wasm32-unknown-unknown`: no network, no files, no threads, no clock, no global
//!   state. Randomness and time come in as arguments.
//! - Every secret is a type that wipes itself when dropped, a step that replaces a key consumes the
//!   old one (`ChainKey::next(self)`), and no secret's bytes can be read from outside this crate (the
//!   accessors are test-only until the session layer, inside the crate, needs them, and then
//!   `pub(crate)`). So for every caller of the crate the design's "deleted the moment the next one is
//!   derived" is held by the compiler; inside the crate it is held by review: a secret's bytes are
//!   never copied out of their type, except by the tests.
//! - A message key gives an AES key, never a nonce: the nonce of each seal is the sealer's random
//!   draw, so a device whose state was rolled back cannot repeat a key and nonce (the design's 5.8).
//! - Every algorithm and domain string is in docs/reference/cryptography.md; change it there in the
//!   same commit.

pub mod key_schedule;
