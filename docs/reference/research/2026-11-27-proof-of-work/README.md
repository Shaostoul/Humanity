# Which puzzle should a newcomer solve when the server is flooded?

**Research date: 2026-11-27.** Every page below was read on that date. Each site's robots.txt was
read first, in a step of its own; none barred the pages read (spec.torproject.org has no
robots.txt; github.com, docs.rs, crates.io and rfc-editor.org allow these paths). Numbers marked
**measured** were measured in this repository on the maintainer's development machine (an Intel
i7-8700K, one thread) on the same date; everything else is quoted from its source.

This scan chooses the algorithm for the sign-in puzzle in
[`docs/design/flood-defense.md`](../../../design/flood-defense.md): under heavy load, a newcomer's
device does a short calculation before the server spends its own work on the newcomer's sign-in.
A known member's claim is spared it while its address is in good standing (the design, section 3).

## The short answer

**A plain hash puzzle on BLAKE3 ("hashcash" style), split into eight small parts.** It is the only
candidate that (1) costs the relay almost nothing to check, measured at **0.60 microseconds for a
good eight-part answer and 0.08 microseconds for a wrong one**, (2) runs in the website as plain
JavaScript under the site's existing Content-Security-Policy, (3) adds no new dependency or licence
(BLAKE3 is already in every build, and the website already carries a fast BLAKE3 in
`web/shared/blake3.js`), and (4) is a dozen lines on each side. Its known weakness, that a graphics
card solves it far faster than a phone, matters less here than it would elsewhere because the puzzle
is one layer of four and only ever buys a place in line, never an account (the design's "What an
attacker can still do").

Tor's Equi-X is the strongest puzzle against graphics cards and has the fastest asymmetric check of
its kind, but it would need WebAssembly in the website (which the site's policy does not allow
today), its Rust crate is LGPL-3.0-only, and its own author now marks it deprecated. Argon2 is
disqualified for this job: checking an answer costs as much as one try, so a flood of wrong answers
would cost the relay as much as it costs the flood.

## 1. The candidates

| | BLAKE3 hash puzzle (chosen) | Equi-X (Tor's onion-service defence) | Argon2 (memory-hard) |
|---|---|---|---|
| Publisher | BLAKE3 team (O'Connor, Aumasson, Neves, Wilcox-O'Hearn) | tevador (C reference); the Tor Project's Arti team (Rust crate `equix`) | Biryukov, Dinu, Khovratovich; IETF RFC 9106 |
| Licence (quoted) | "released into the public domain with CC0 1.0", or "Apache 2.0", or "Apache 2.0 with LLVM exceptions" (BLAKE3 README) | C reference: "LGPL-3.0 license" (tevador/equix README); Rust crate `equix` 0.8.1: "LGPL-3.0-only" (crates.io API) | RFC (IETF Trust); the Rust `argon2` crate is already a dependency here |
| Check cost on the relay | **measured 0.60 us** (eight parts, good answer), **0.08 us** wrong (stops at the first bad part) | "~50 μs" on an "AMD Ryzen 1700 with 1 thread" (tevador README) | one full Argon2 evaluation per check: the same as one try (symmetric) |
| Solve cost | **measured 12.5 million tries a second** in Rust and **3.4 to 6.3 million** in JavaScript (Node's V8; runs at different moments of machine load), one thread | 2400 solutions a second on an "AMD Ryzen 1700 with 16 threads"; 1.8 MiB of memory (tevador README) | as configured: RFC 9106's second recommended option is "t=3 passes, p=4 lanes, and m=2^16 KiB (64 MiB)" |
| Graphics cards | much faster than a phone (the weakness) | "aims to minimize the asymmetry between CPU and GPU" (Tor's v1 spec) | memory-hardness narrows the gap |
| In the website | plain JavaScript, no new file beyond the solver; `web/shared/blake3.js` exists | needs WebAssembly: HashX runs "in under 100 ns (in compiled mode) or in about 1-2 μs (in interpreted mode)" (tevador/hashx README), and a browser could only run an interpreter compiled to WebAssembly | needs WebAssembly for any useful speed |
| The site's Content-Security-Policy | allowed as it stands (`script-src 'self'`; a worker from the same origin falls under it) | WebAssembly needs `'wasm-unsafe-eval'` added to `script-src`, which the 2026-11-20 hardening (no inline, no eval) deliberately kept out | same as Equi-X |
| Simplicity | one rule, a dozen lines each side, already-present hash | an Equihash solver over a generated HashX program, two crates | a configured KDF; simple, but the wrong shape |
| Status | current | the tevador README says it is "deprecated": "New projects should use HashWX." | current |

### What Tor does, for comparison

Tor's onion services defend against the same kind of flood with a client puzzle. Its specification
("Version 1, Equi-X and Blake2b", spec.torproject.org, no date shown) builds the challenge from a
fixed string, the service's blinded identity key, a 32-byte seed, the client's 16-byte nonce and a
32-bit effort; it describes Equi-X as follows: "It features lightning fast verification speed, and
also aims to minimize the asymmetry between CPU and GPU." The service rotates its seed every 105
minutes to two hours and keeps a replay memory of nonces used under the current seed. Effort is
linear, and a client chooses how much effort to spend; the service serves the highest effort first.

We take three ideas from it and leave one:

- **Taken:** the puzzle is bound to something the server chose (our seed is the sign-in challenge's
  own fresh nonce, one per connection, so nothing can be solved in advance or used twice), it is
  checked before any expensive work, and it is asked only under load.
- **Left:** Tor's "the client picks its effort and the highest effort goes first" queue. A relay
  sign-in is one round trip on an open socket, not a queued introduction; the relay picks one
  difficulty from its load and everyone asked solves the same size of puzzle. Simpler, and fairer
  to a phone than a bidding queue a desktop always wins.

## 2. Why each was or was not chosen

**BLAKE3 hash puzzle: chosen.** The relay's whole reason to ask for a puzzle is to avoid doing its
expensive work (a Dilithium3 signature check, a database read, a socket slot) for a flood. A check
that costs well under a microsecond can be done for every attempt without the check itself becoming
the thing flooded. BLAKE3 is already the hash of object IDs, the KDF of sealed DMs and the hash of
big-file transfers, in every build of both apps and the relay, and `web/shared/blake3.js` was
written for speed (2026-10-11). The website solves in a Web Worker so the page never freezes; the
desktop and phone app solve on a thread of their own.

**Equi-X: not chosen, and the best second choice.** Its asymmetry and its GPU narrowing are real
advantages. It loses here on the website (WebAssembly would mean loosening the Content-Security-Policy
the project hardened a week ago, and an interpreted HashX would make phones much slower relative to
desktops, the opposite of fair), on licence (LGPL-3.0-only is compatible with the project's AGPL-3.0
code, but it is a new copyleft dependency with its own obligations for every build), on a ~50 us
check (sixty times ours, still cheap), and on its own author's deprecation note. If graphics-card
floods are ever seen against a HumanityOS server, revisit with HashWX, the successor the author
names, and with the CSP question asked of the maintainer first.

**Argon2: not chosen.** RFC 9106 itself says: "This document describes the Argon2 memory-hard
function for password hashing and proof-of-work applications." It suits proof of work where the
checker can afford one full evaluation per answer (a blockchain block), not a relay checking a flood:
with Argon2, every wrong answer a flood sends costs the relay one full evaluation (tens of
megabytes and milliseconds at the RFC's suggested settings), the very cost the puzzle exists to
push onto the flood.

## 3. The numbers the design rests on

| Measured 2026-11-27 (i7-8700K, one thread) | |
|---|---|
| Check, eight parts, good answer (Rust, release) | 0.49 to 0.77 us (three runs) |
| What it stands in front of: one Dilithium3 sign-in check (release, same test) | 214 us |
| Check, eight parts, wrong answer | 0.08 us |
| Solver, Rust (desktop and phone app) | 12.5 to 16 million tries a second (separate runs) |
| Solver, JavaScript in Node's V8 (the website's engine family) | 3.4 to 6.3 million tries a second (separate runs) |
| Eight parts at 12 bits (the first level): 32,768 tries on average | about 10 ms in the website on this desktop |
| Eight parts at 16 bits (the cap): 524,288 tries on average | 0.12 to 0.16 s in the website on this desktop (worst of six runs 0.18 s); 42 ms in the app |

**A phone.** This scan could not run on a phone, so the phone figure is an ASSUMPTION, stated as
one: a low-end phone's JavaScript taken as ten times slower than this desktop's (a cautious guess,
not a measurement; measuring on a real low-end phone is an open item in the design). At that speed
the cap of 16 bits in eight parts takes about **1.6 s on average** on such a phone, and eight parts keep the slow tail short (the 99th percentile of
eight parts' total is about twice the average, so about 3 s), against a single part's tail of
about five times the average. A mid-range or newer phone, and the phone app (Rust, not JavaScript),
are faster. The design caps the puzzle at 16 bits for that reason, and the website measures its
own speed for 40 ms before showing "About N seconds", so the number a person reads is their own
device's.

## 4. Sources (all read 2026-11-27)

- Tor Specifications, "Version 1, Equi-X and Blake2b": https://spec.torproject.org/hspow-spec/v1-equix.html (no date shown on the page).
- tevador/equix README: https://github.com/tevador/equix
- tevador/hashx README: https://github.com/tevador/hashx
- The `equix` crate's record (version 0.8.1, released 2026-11-04 per docs.rs; licence "LGPL-3.0-only"): https://crates.io/api/v1/crates/equix and https://docs.rs/crate/equix/latest
- RFC 9106, Argon2 (September 2021): https://www.rfc-editor.org/rfc/rfc9106.html
- BLAKE3 README: https://github.com/BLAKE3-team/BLAKE3
- The site's Content-Security-Policy as deployed: `scripts/nginx/humanity.conf` and `src/relay/mod.rs` (`csp_value`), in this repository.
- The measurements: `crates/humanity-protocol/src/puzzle_tests.rs` (`a_check_costs_microseconds`, run with `--release --nocapture`) and `scripts/tests/puzzle-web.test.js`.
