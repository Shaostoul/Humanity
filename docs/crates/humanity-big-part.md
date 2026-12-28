# humanity-big-part

## What it is for

All of HumanityOS as one library, `humanity_big_part.dll`, which the small program that starts first on Windows
([humanity-first](humanity-first.md)) loads. It holds one function, `hos_program`, which calls the engine's
`src/program.rs` `in_two_parts`, and nothing else.

It is a crate of its own so that nothing is compiled twice. It links the engine library that `HumanityOS.exe` is linked
from, so beside a finished `cargo build --release --features native` it is one more link. The design:
[updater.md](../design/updater.md), "Two parts on Windows".

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-big-part/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
- **Size:** 11 lines in 1 files, 0 of them in 0 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 1.
- **May use** (the plan): engine, app; through those, also core, protocol, ship, terrain, systems, relay, net, renderer, art, gui, first, music, ai-protocol, animation, dm, base. **Uses today** (references in non-test code): nothing.
- **May be used by** (the plan): nothing; it is the top of the stack. **Used today by:** nothing.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 0 tests.

**Interface:** no other crate references anything in it.
<!-- end generated -->

## Rules

Each is from [updater.md](../design/updater.md), "Two parts on Windows".

- **`hos_program` keeps its name and its shape.** Small programs stay on people's computers for years, and each of
  them loads every later version by that name.
- **Nothing else goes in here.** What HumanityOS does at a start is `src/program.rs`, the same for both programs.
- **The engine is taken with its default features**, as a plain build takes it. Any other set is another engine
  library, compiled again from the start.
- Without the `native` feature (the server's build and check) it is empty.

## How to test it

It has no tests of its own. `scripts/tests/two-parts.test.js` holds that both sides name the same function. Every release
starts the joined program once and tries every way a start can go (`.github/workflows/build-desktop.yml`), and
`just deliver` puts it in the operator's own copy.

## Open work

None. Linux and macOS as two parts: see [humanity-first](humanity-first.md).

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
