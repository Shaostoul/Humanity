# humanity-app

## What it is for

The program file, `src/main.rs`: it reads the command line and starts one of the programs the one exe
holds, the base service (`--background` and its short commands), the game, or the server
(`--headless`), plus the headless runs (`--sim`). It is the thin top of the plan (2026-12-15,
[base-service.md](../design/base-service.md), section 8): every crate may be used from it and none
uses it, so the base service and the game stay siblings, neither under the other.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - the binary: `main.rs`
  - no gate (every build): `program.rs`
- **Size:** 420 lines in 2 files, 0 of them in 0 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 15, `relay` 3.
- **May use** (the plan): core, first, protocol, ship, terrain, systems, music, animation, ai-protocol, dm, relay, net, renderer, gui, engine, base. **Uses today** (references in non-test code): first 4, engine 3, protocol 3.
- **May be used by** (the plan): nothing; it is the top of the stack. **Used today by:** nothing.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 0 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-engine program::
```

**Interface:** no other crate references anything in it.
<!-- end generated -->

## Rules

- Keep it thin: it decides which program runs and passes what the command line says; the work lives
  in the crates (`base::cli`, `engine`, the relay). A new mode is one dispatch block.
- It decides how a requested tool window shows (`Show::Focus`, `Behind`, `Hidden`) from the focus
  rules (`engine::launch_focus`, `engine::rig_window`), so the base service never reaches the engine
  (CLAUDE.md, the operator's machine).
- Desktop modes are gated `all(feature = "native", not(target_os = "android"))`; the relay build
  compiles it with none of them (`cargo check --features relay --no-default-features`).

## How to test it

- `just verify` (native and relay builds, 0 warnings); Verify's Linux job runs `--sim soak`,
  `--sim walk` and `--base-selftest` from the binary.
- The modes it starts are tested in their own crates (`docs/crates/humanity-base.md`,
  `humanity-engine.md`, `humanity-relay.md`).

## Open work

- `--play` (base-service.md, rung 1): the game as a program started by the base service.
- Cutting the crates beneath it ([crate-split.md](../design/crate-split.md)); this file stays the
  binary of the root package.

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
