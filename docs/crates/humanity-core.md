# humanity-core

**Checked against the code 2026-12-11:** Open work's "stale header" item is gone (the header of
`hot_reload/data_store.rs` now says the DataStore "does not reach the asset manager"), and the
generated block was rewritten by `node scripts/crate-cards.js`, so its Owns list now names
`sealed_file.rs` and `text_find.rs`.

## What it is for

The bottom of the stack: the small pieces every other crate leans on. It holds the ECS world
(`ecs`), the data files' parsers and their built-in copies (`data_parse`, `embedded_data`), hot
reload, where a person's files live (`storage`), the Sol system's bodies and orbits (`cosmos`), the
word source (`i18n`), the cost store every system records into (`frame_costs`), the one switch
that turns off all reuse (`reuse`), the one way to cut text by characters, never panicking
(`text`, BUG-340), the one way to find words in text in every writing system, shared with the
website's `web/shared/text-find.js` (`text_find`, 2026-12-08), the search for a guide in a person's own
words, the twin of `web/shared/plain-words.js` (`plain_words`, 2026-12-22), and the one material catalog of what a run (a pipe, hose or
cable) is made of (`run_materials`, with `row_source`, where each row's numbers come from), here
because `utilities`' cable checks read it. It may use no other crate and every crate may use it, so an
edit here re-checks all of the code: keep it small, stable and free of anything that belongs higher.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-core/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-core/src/ecs/`, `crates/humanity-core/src/det_math.rs`, `crates/humanity-core/src/round_the_ring.rs`, `crates/humanity-core/src/physics/`, `crates/humanity-core/src/audio/`, `crates/humanity-core/src/input/`, `crates/humanity-core/src/data_parse.rs`, `crates/humanity-core/src/amount.rs`, `crates/humanity-core/src/memory.rs`, `crates/humanity-core/src/vertex.rs`, `crates/humanity-core/src/skin_data.rs`, `crates/humanity-core/src/look_data.rs`, `crates/humanity-core/src/frame_costs.rs` + `crates/humanity-core/src/frame_costs/`, `crates/humanity-core/src/cores.rs`, `crates/humanity-core/src/data_words.rs`, `crates/humanity-core/src/words.rs`, `crates/humanity-core/src/build_permission.rs`, `crates/humanity-core/src/chat_commands.rs`, `crates/humanity-core/src/atomic_write.rs`, `crates/humanity-core/src/merge_patch.rs`, `crates/humanity-core/src/weather_map.rs`, `crates/humanity-core/src/civil_date.rs`, `crates/humanity-core/src/embedded_data.rs`, `crates/humanity-core/src/platform.rs` + `crates/humanity-core/src/platform/`, `crates/humanity-core/src/showroom.rs`, `crates/humanity-core/src/utilities.rs`, `crates/humanity-core/src/run_materials.rs`, `crates/humanity-core/src/row_source.rs`, `crates/humanity-core/src/cosmetics.rs`, `crates/humanity-core/src/cosmos.rs`, `crates/humanity-core/src/person.rs`, `crates/humanity-core/src/player_look.rs`, `crates/humanity-core/src/body_recipe.rs`, `crates/humanity-core/src/worn_layers.rs`, `crates/humanity-core/src/hair_recipe.rs`, `crates/humanity-core/src/faces.rs`, `crates/humanity-core/src/stance.rs`, `crates/humanity-core/src/move_row.rs`, `crates/humanity-core/src/dev_travel.rs`, `crates/humanity-core/src/credits.rs`, `crates/humanity-core/src/camera_angles.rs`, `crates/humanity-core/src/turning.rs`, `crates/humanity-core/src/scenic_views.rs`, `crates/humanity-core/src/reactions.rs`, `crates/humanity-core/src/lod_registry.rs`, `crates/humanity-core/src/spec_sheet.rs`, `crates/humanity-core/src/surface_patches.rs`, `crates/humanity-core/src/surface_fineness.rs`, `crates/humanity-core/src/uses.rs`, `crates/humanity-core/src/boot_timing.rs`, `crates/humanity-core/src/reuse.rs`, `crates/humanity-core/src/text.rs`, `crates/humanity-core/src/text_find.rs`, `crates/humanity-core/src/plain_words.rs`, `crates/humanity-core/src/hot_reload/`, `crates/humanity-core/src/storage.rs` + `crates/humanity-core/src/storage/`, `crates/humanity-core/src/debug.rs`
  - `feature = "native"`: `crates/humanity-core/src/play_journal.rs`, `crates/humanity-core/src/raw_frame.rs`, `crates/humanity-core/src/i18n.rs`, `crates/humanity-core/src/i18n_texts.rs`, `crates/humanity-core/src/sealed_file.rs`, `crates/humanity-core/src/mods/`, `crates/humanity-core/src/auto_unlock.rs`
  - `any(test, feature = "test-support")`: `crates/humanity-core/src/test_clock.rs`, `crates/humanity-core/src/test_temp.rs`, `crates/humanity-core/src/test_log.rs`
  - `all(any(test, feature = "test-support"), feature = "native")`: `crates/humanity-core/src/test_gpu.rs`
- **Size:** 35,199 lines in 104 files, 1,981 of them in 9 test files.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 89, `test-support` 19, `wasm` 5.
- **May use** (the plan): nothing; it is the bottom of the stack. **Uses today** (references in non-test code): nothing.
- **May be used by** (the plan): protocol, ship, terrain, systems, music, animation, art, first, relay, net, renderer, gui, engine, base, app, big-part. **Used today by:** gui 2,120, engine 1,291, systems 657, renderer 214, ship 175, net 128, relay 109, animation 49, base 22, terrain 21, first 7, art 1.
- **May be used by** (the plan): protocol, ship, terrain, systems, music, animation, art, first, relay, net, renderer, gui, engine, base, app, big-part. **Used today by:** gui 2,117, engine 1,291, systems 657, renderer 214, ship 175, net 128, relay 107, animation 49, base 22, terrain 21, first 7, art 1.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 419 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-core
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name, inside `humanity_core::`):

| Item | References | From |
|---|---:|---|
| `i18n::t` | 437 | gui 367, engine 48, net 10, base 6, ship 6 |
| `i18n` | 408 | gui 351, engine 41, net 15, renderer 1 |
| `i18n::tf` | 270 | gui 205, engine 39, ship 18, net 7, renderer 1 |
| `storage::data_dir` | 230 | gui 115, engine 37, systems 28, renderer 21, relay 12, ship 11, net 3, base 2, terrain 1 |
| `hot_reload::data_store::DataStore` | 197 | systems 110, engine 80, gui 4, net 1, relay 1, ship 1 |
| `reuse::enabled` | 167 | engine 81, gui 58, renderer 21, systems 4, relay 2, ship 1 |
| `ecs::components` | 108 | systems 71, engine 33, gui 1, net 1, relay 1, ship 1 |
| `embedded_data::load_data_or_embedded` | 96 | systems 29, engine 20, renderer 17, gui 15, net 6, relay 4, ship 4, terrain 1 |
| `i18n::t_dyn` | 95 | gui 70, engine 17, ship 5, net 1, relay 1, systems 1 |
| `text::prefix` | 91 | gui 61, relay 15, net 11, base 2, engine 1, systems 1 |
| `vertex::Vertex` | 88 | engine 40, ship 24, renderer 22, terrain 2 |
| `frame_costs::stage` | 84 | engine 45, renderer 19, systems 16, gui 4 |
| `debug::push_debug` | 79 | gui 44, net 25, engine 10 |
| `embedded_data::load_text_or_embedded` | 67 | gui 21, systems 21, ship 12, engine 10, renderer 2, relay 1 |
| `ecs::components::Transform` | 66 | engine 49, systems 14, gui 1, relay 1, ship 1 |

And 489 more items, 2,311 references (`node scripts/crate-cards.js --interface humanity-core` lists them all).
And 489 more items, 2,309 references (`node scripts/crate-cards.js --interface humanity-core` lists them all).
<!-- end generated -->

## Rules

- **The same bits on every computer.** No std `exp`, `ln`, `powf`, `powi`, `sin`, `cos`, `atan2` or other
  transcendental method in non-test code: call its `det_math` module, the pure-Rust libm, because
  the platform maths libraries differ in the last bit and a server and a desktop must agree (the
  farming golden diverged on Linux through MSVC's `ln`). Source: [BUGS.md](../BUGS.md), BUG-426, and
  [det_math_lint.rs](../../tests/det_math_lint.rs) (in `just lints`).
- **Nothing here reaches up.** Code in core may name no other crate; `node scripts/check-crate-layers.js`
  (in `just lints`) fails on any reference that points upward. When core needs something from
  above, the caller passes it in, or that thing moves down here. Source:
  [crate-split.md](../design/crate-split.md), rung 0, and [crate-layers.json](../../scripts/crate-layers.json).
- **Only what several crates need goes here,** and nothing that holds GPU, GUI or server state:
  every edit in core re-checks every crate above it
  ([crate-split.md](../design/crate-split.md), "How a split pays, and when it does not").
- **Most of it compiles into the server build too.** A module that touches the GUI, the renderer,
  persistence or save state gets `#[cfg(feature = "native")]`, and `just verify-relay-compiles`
  passes before a push. Source: [CLAUDE.md](../../CLAUDE.md), Known gotchas (the ungated
  `save_load` that kept the deploy red for 25 releases).
- **No caches kept across runs; in-memory reuse only when it cannot go stale, and it asks
  `reuse::enabled()`.** The switch itself lives here ([reuse.rs](../../crates/humanity-core/src/reuse.rs): "Turn off all
  reuse" in the Dev tab's Performance section, `HUMANITY_NO_REUSE=1` for a rig). A new reuse that
  does not ask is a bug, and `tests/reuse_switch_lint.rs` (in `just lints`, 2026-11-13) fails on
  one: a field or static named like a cache, a memo, a dirty flag or a `last_*` holding built data
  must declare itself where it lives, `// reuse: site: <what the switch does here>`, or carry a
  `// reuse: <reason>` comment saying why it is not a reuse (since 2026-11-13 there is no central
  list: `grep -rn "reuse: site:" src crates` is the list, and the lint fails one written back into
  reuse.rs). Where every frame is far over a frame, the switch puts the reuse on a short schedule
  instead, and its declaration says so. Source: [CLAUDE.md](../../CLAUDE.md), "No caches kept across runs during development".
- **Data, not code.** Anything that can exist more than once is a data file under `data/`, read
  through `data_parse` and `embedded_data`. Source: [infinite-of-x.md](../design/infinite-of-x.md).
- **Words come from the word source by key.** `i18n` reads `data/i18n/en.json`; new words are added
  with `node scripts/i18n-add.js`, never typed into a UI call. `i18n` is native-only (see the gates
  above); code that also compiles into the server asks `words` (the same calls: the app's language
  in the app, the English of `en.json` in the server) or hands back a word key. The reader of the
  `[[term]]` marks (`plain`, `segments`) is `words`' too, so both builds read them the same way. Source:
  [CLAUDE.md](../../CLAUDE.md), "One word source", and [ui-system.md](../design/ui-system.md), "Words".
- **The material catalog is the core's, its rules and parts are the ship's.**
  `run_materials` (data/piping/pipe_materials.ron) holds plain data and its loader only, because
  `utilities` reads its cable specs and the core may not reach up; what the rules, fittings,
  anchors and benders say about a material lives in `ship::run_*`. Every row carries a `source`
  (`row_source`). Source: [spline-routing.md](../design/spline-routing.md), sections 5.3 and 17.
- **Planet-scale numbers stay in f64** in `cosmos`, `camera_angles` and `dev_travel`, all the way
  to the sampler that reads them. Source: [renderer.md](../ai/renderer.md), "f32 at planet scale".
- **`auto_unlock` keeps the identity's secret in the OS keychain, optionally behind a PIN.** Read
  [cryptography.md](../reference/cryptography.md) (its "Auto-unlock" row) before changing it or
  naming an algorithm, and update the table in the same commit. Source: [CLAUDE.md](../../CLAUDE.md),
  Cryptography.
- **`sealed_file` is how a private store keeps its file on the device** (2026-12-10, moved down from
  the GUI so the network code reaches it): one file per identity named by a hash, AES-256-GCM under
  BLAKE3 `derive_key(<the store's domain>, seed)`, a crash-safe write, and a file that does not open
  renamed aside, never written over. My tasks, Organisations, the Profile's private sections, Stuff
  and the synced folders use it; a new private store does too, never a copy of its own, and its
  domain gets a row in [cryptography.md](../reference/cryptography.md). Source: the module's own
  notes, and [stuff.md](../design/stuff.md), "Planned work beside the rungs".

## How to test it

- **Its lib tests:** `just test-lib --crate humanity-core`, the core's own test program (it is a
  crate of its own since rung 1). Since every crate uses core, a change to a widely used item (the
  interface table) also wants `just verify`, the static gate over the whole workspace, and
  `just test-lib`, every member's tests.
- **Its test helpers cross to other crates through `test-support`:** `test_temp`, `test_clock`,
  `test_log`, `test_gpu`, the frame-cost store's `reset_for_test` and `test_lock`, and the
  `fixtures` modules (`storage::fixtures`, `dev_travel::fixtures`) compile in this crate's own
  tests and in a dependent's test build, which turns the feature on in its `[dev-dependencies]`;
  never in a product build. A new helper another crate's tests need goes behind the same gate
  (`#[cfg(any(test, feature = "test-support"))]`), in a `fixtures` module, never inside a test
  module (whose private helpers would warn as unused in a non-test build).
- **After editing anything under `data/`:** `just validate-data`, every data loader and data-wiring
  test (the parsers are here; the registries that use them are mostly in systems).
- **The server build:** `just verify-relay-compiles` (core is mostly ungated, so the relay build
  compiles almost all of it), and `just verify-relay`, whose battery runs the core's tests too.
- **`just lints`:** the layer ratchet, the word-source lint (`tests/i18n_lint.rs`) and the rest.
- Nothing in core needs a booted game.

## Open work

- **Cut in rung 1 (2026-11-01):** a crate of its own, `crates/humanity-core/`, with the build times
  measured before and after in [crate-split.md](../design/crate-split.md) (rung 1). Callers name it
  `humanity_core::...`. Its version is the workspace's (`[workspace.package]`): its own code reports
  the app's version (boot timings, frame costs, the play journal, the refresh check), so a version
  bump rebuilds it like every other member. Decoupling that is open work if a bump's rebuild ever
  matters.

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
