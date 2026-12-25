# humanity-dm

<!-- planned files: data/crypto/kems.json data/crypto/dm_sessions.json -->

## What it is for

Direct messages with forward secrecy: DM sessions v3 (docs/design/dm-forward-secrecy.md). Today every
DM is sealed to one Kyber768 key the recipient's recovery phrase can always make again, so anyone who
copies sealed mail from a server and later learns the phrase can open all of it. A v3 session between
two devices moves its keys forward with every message and every reply, and each device deletes the
keys once a message is opened, so a copy taken from a server stays sealed for good. The operator
decided it on 2026-11-16, and on 2026-11-20 that the website runs this same crate compiled to
WebAssembly (the design's section 14, question 3): one implementation for the outside review to read,
none to drift from it. Built so far (rung 2, increment 1, 2026-11-29): the key schedule
(`key_schedule.rs`, the design's section 5.8). Nothing calls it yet; every DM is sealed-sender v2
(`src/net/dm_pq.rs`, `web/chat/crypto.js`) until the cutover, rung 3.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-dm/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-dm/src/key_schedule.rs`
- **Size:** 868 lines in 4 files, 496 of them in 2 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): none.
- **May use** (the plan): nothing; it is the bottom of the stack. **Uses today** (references in non-test code): nothing.
- **May be used by** (the plan): base, app, big-part. **Used today by:** nothing.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 10 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-dm
```

**Interface:** no other crate references anything in it.
<!-- end generated -->

## Rules

- **It compiles to `wasm32-unknown-unknown` on its own.** No network, no files, no threads, no clock,
  no global state, and no crate of ours, not even in its tests (the plan gives it `uses: []`, and
  `node scripts/check-crate-layers.js` holds dev-dependencies to the plan too). Randomness and time
  come in as arguments. Source: the operator's decision of 2026-11-20 (the design, section 14).
- **Every secret wipes itself, a step consumes the key it replaces, and no secret's bytes leave the
  crate.** `ChainKey::next(self)`, `RootKey::step(self, ..)`, `MessageKey::seal_key(self)`; no secret
  type is `Clone`, none prints its bytes (`a_secret_is_never_printed`), and the byte accessors
  (`secret_bytes`, `SealKey::key`) are `#[cfg(test)]` until the session layer needs them, then
  `pub(crate)`, never `pub`. So for callers the design's "deleted the moment the next one is derived"
  (4.5) is held by the compiler; inside the crate, by review: never copy a secret's bytes out of its
  type outside the tests (a copy of a `[u8; 32]` is not wiped). Source: the design, 4.5 and 5.3; the
  critic's review of 2026-11-29.
- **A message key gives an AES key, never a nonce.** The nonce of each seal under it is 12 random
  bytes the sealer draws and the wrap carries, so a device whose state was rolled back (a disk image,
  a virtual machine snapshot, a phone backup) cannot repeat a key and nonce
  (`a_rolled_back_device_cannot_repeat_a_key_and_nonce`). Source: the design, 5.6 and 5.8.
- **The vectors are the specification's.** A change to any derivation, encoding or domain string
  changes `scripts/tests/fixtures/dm-v3/key-schedule-v1.json` (rewritten only on purpose, by the
  ignored `write_the_vectors`), the design's section 5.8 and docs/reference/cryptography.md in the
  same commit, and the website's independent recomputation (`scripts/tests/dm3-key-schedule.test.js`)
  must agree. Source: CLAUDE.md, Cryptography; the design, section 15.
- **One version, no negotiation, no compatibility code before v1.0.** Version 3 is bound into every
  start; a change of the format is a new version on both apps in one release. Source: the design, 6.6
  and 12; CLAUDE.md, "No backwards-compatibility debt before launch".

## How to test it

- **Its lib tests:** the `just test-lib --crate humanity-dm` line above. `key_schedule_tests.rs` holds
  what each binding is for (every field of a start and of a turn reaches the keys, a byte moved
  between two fields changes the transcript, a chain never repeats a key, the domains are distinct,
  no secret prints, a seal key carries no nonce for a rolled-back device to repeat); `key_schedule_vectors.rs` holds every value of one whole conversation (a start,
  three changes of turn, eight messages, real ML-KEM-768 values) to the vectors.
- **The website's side:** `node --test scripts/tests/dm3-key-schedule.test.js` rebuilds every vector
  from the design's words with the vendored noble bundle's BLAKE3 and ML-KEM-768, never from this
  crate's code, and first checks the vectors hold the whole conversation (four chains of 3, 2, 2 and
  1 messages), so a file cut short cannot pass with fewer values to check.
- **Seeing a test red:** `HOS_DM3_VECTORS=<path of a changed copy>` points both sides at another copy
  of the vectors.

## Open work

The design's section 16, in order, each increment with its own vectors and both apps in step:

- **Rung 2, the rest of the session core:** the KEM layer (ML-KEM-768 now, X-Wing once the reset's item
  3 has chosen a draft, as a row of `data/crypto/kems.json`), the session state and its states (5.1,
  5.5), skipped keys and their limits (5.4, `data/crypto/dm_sessions.json`), the wrap and header (6.2)
  with their associated data, the bulk (6.1), the signed CBOR inner (6.3), the vectors of a whole
  conversation with loss, reordering, duplicates and a start race, the simulator, the benchmark.
- **The WebAssembly build** (before rung 3): the `wasm32-unknown-unknown` target is not installed on
  the dev machine (a download, asked first); the website's Content-Security-Policy needs
  `'wasm-unsafe-eval'` in `script-src`, a change to the live nginx header (the operator's decision of
  2026-11-20 said it is weighed with the reset's item 6b, which shipped `script-src 'self'` alone).
- **Rung 1, device cards**, and **rung 3, the cutover**, which wires this crate into `src/net` and the
  website and deletes sealed-sender v2.

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
