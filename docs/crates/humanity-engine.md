# humanity-engine

**Checked against the code 2026-12-11:** the systems are registered in `src/engine/sim_boot.rs`,
not `lib.rs`; the headless sim runner is built through increment 4 and most of 5, not "next"; the
stage table in frame order is now [frame-loop.md](../design/frame-loop.md) (crate-split.md lists
the stages in the order they were cut).

## What it is for

THE FRAME: the main loop, and everything that wires the other crates into one running app.
`lib.rs` is engine start-up and the frame's dispatcher; the frame itself is one module per stage,
`engine/frame_<stage>.rs`, called in frame order from `window_event` and `frame_step::run` (the
file-size split, step 1, 2026-11-14; the stage table, in frame order, is in
[frame-loop.md](../design/frame-loop.md)),
with the values one stage hands a later one in `engine/frame_vars.rs` and their shared names in
`engine/frame_prelude.rs`. `engine/` also holds the frame's other parts (world loading,
the home's meshes, the in-world screens, the dev IPC and the dev MCP endpoint,
launch focus, the build editor); `save_load` applies a save to the running world; `main.rs` is the
binary. It may use every crate and no crate uses it, so the most-edited code sits on top, where an
edit re-checks the least.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** (from `scripts/crate-layers.json`; paths under `src/`), by the gate each compiles under:
  - `feature = "native"`: `engine/`, `save_load.rs`
  - `feature = "wasm"`: `wasm_entry.rs`
  - `all(feature = "native", target_os = "android")`: `android.rs`
  - the crate root: `lib.rs`
  - test builds only: `save_load_body_tests.rs`, `save_load_slot_tests.rs`, `save_load_farm_tests.rs`
- **Size:** 137,516 lines in 291 files, 24,189 of them in 81 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `engine/frame_water.rs` 750 of 750, `lib.rs` 1,245 of 1,245, `engine/map_view.rs` 314 of 315, `engine/frame_shells.rs` 1,291 of 1,300, `engine/frame_near_trees.rs` 691 of 700, `engine/frame_sky_body.rs` 1,814 of 1,850, `engine/map_rig.rs` 243 of 250, `engine/map_feed.rs` 193 of 200, `engine/map_rig_ship.rs` 109 of 115, `engine/map_cut.rs` 68 of 75, `engine/map_tiles.rs` 379 of 450.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 38, `relay` 2, `wasm` 1.
- **May use** (the plan): core, protocol, ship, terrain, systems, relay, net, renderer, gui, music, animation; through those, also ai-protocol. **Uses today** (references in non-test code): core 1,053, systems 856, gui 714, ship 505, renderer 485, terrain 184, animation 144, net 74, music 34, protocol 10, relay 3.
- **May be used by** (the plan): app. **Used today by:** app 9.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 1,045 tests, and this runs exactly them, checked against every test's name (a libtest filter matches anywhere in a test's name, so each `--skip` drops another crate's module whose name holds a filter):

```
just test-lib --crate humanity-engine engine:: save_load:: wasm_entry:: android:: --skip engine::bg_connections:: --skip engine::block:: --skip engine::calendar_notes:: --skip engine::call_again:: --skip engine::call_relay:: --skip engine::choice:: --skip engine::dm:: --skip engine::file_transfer:: --skip engine::frame_ws_poll:: --skip engine::friend_code:: --skip engine::group_report:: --skip engine::held:: --skip engine::household:: --skip engine::key_cards:: --skip engine::low_impact:: --skip engine::mailbox:: --skip engine::member_rows:: --skip engine::mine_tasks:: --skip engine::notify:: --skip engine::org_chat:: --skip engine::org_door:: --skip engine::org_mail:: --skip engine::owner:: --skip engine::protected:: --skip engine::put_answer:: --skip engine::quiet_allow:: --skip engine::reach:: --skip engine::report:: --skip engine::synced_folders:: --skip engine::voice_roster:: --skip engine::warnings:: --skip gui::pages::chat::attach_android::
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name):

| Item | References | From |
|---|---:|---|
| `engine::engine_boot::work_beside_the_data` | 3 | app 3 |
| `engine::boot_ledger::EngineBoot` | 2 | app 2 |
| `engine::launch_focus::launch_show` | 1 | app 1 |
| `engine::sim_soak::cli_main` | 1 | app 1 |
| `run` | 1 | app 1 |
| `run_here` | 1 | app 1 |

All 6 items shown.
<!-- end generated -->

## Rules

- **`lib.rs` is the merge funnel: the fewer reasons to touch it, the fewer collisions.** Frame code
  goes into its stage's `src/engine/frame_<stage>.rs` (or a new stage, called from `window_event` in
  frame order), other loop code into a file under `src/engine/`; the size ratchet fails a monolith that grows past its budget
  (At a glance) and asks for the budget to come down when it shrinks. Source:
  [CLAUDE.md](../../CLAUDE.md), Architecture, and
  [file_size_ratchet.rs](../../tests/file_size_ratchet.rs).
- **Stage your own files by name** (`just mine`, `just ship`), and a shared file that holds another
  session's hunks (`lib.rs` most of all) is staged hunk by hunk and the staged tree compiled before
  pushing. Source: [CLAUDE.md](../../CLAUDE.md), "Sharing this checkout", and
  [orchestrator.md](../ai/orchestrator.md), section 8.
- **Never set `HUMANITY_TAKE_FOCUS`;** a game started by a script opens in the background and silent
  by itself. At most one booted game machine-wide; close the operator's with `taskkill //PID <pid>`
  (no `//F` first, so it saves). Source: [CLAUDE.md](../../CLAUDE.md), "The operator's machine",
  held by `tests/focus_optin_lint.rs`.
- **`save_load` stays behind `#[cfg(feature = "native")]`:** an ungated `save_load` broke every relay
  and CI build from v0.381 to v0.414. Source: [CLAUDE.md](../../CLAUDE.md), Known gotchas.
- **Every system the simulation defines is registered in `src/engine/sim_boot.rs`,** or listed in
  `DEFERRED_SYSTEMS` with its reason ([ecs-and-systems.md](../design/ecs-and-systems.md)). Source:
  [engine_wiring_lint.rs](../../tests/engine_wiring_lint.rs).
- **Every reuse in the frame asks `reuse::enabled()`** (the draw lists, the dev request reader, the
  Garden mirror): a new one that does not ask is a bug, and each declares itself where it lives with
  a `// reuse: site:` comment (`tests/reuse_switch_lint.rs`). Source: [reuse.rs](../../crates/humanity-core/src/reuse.rs) and
  [CLAUDE.md](../../CLAUDE.md), "No caches kept across runs during development".
- **The dev tooling is permanent:** the dev IPC, the dev MCP endpoint (on 127.0.0.1,
  [mcp.md](../ai/mcp.md)), the play journal's frame half and the overlays are load-bearing, never
  cleanup. Source: [CLAUDE.md](../../CLAUDE.md), "Forever development".
- **The rigs' determinism pins cannot be bypassed.** Source: [rig_pin_lint.rs](../../tests/rig_pin_lint.rs).
- **A change to start-up or world entry is proven by booting** (`just verify-runtime`). Source:
  [renderer.md](../ai/renderer.md), "Verify by booting and entering the world".

## How to test it

- **Its lib tests:** the `just test-lib` line in At a glance (it skips the GUI's files that sit in
  `engine/`).
- **Boot:** `just verify-runtime`; for a change a person walks into, the rig for that state:
  `just verify-falls`, `just verify-storeys`, `just verify-copresence` (with `--build`, `--starts`
  and `--household`, or their own recipes), `just verify-screens`, `just verify-live-screen`; and
  `just mcp-smoke --boot --close` for the dev MCP end to end. Which one fits: the `game-checks`
  skill; how to boot without disturbing the operator: [game-boots.md](../ai/game-boots.md).
- **`just lints`:** `engine_wiring_lint`, `focus_optin_lint`, `rig_pin_lint`, `file_size_ratchet`.
- **The rigs' own tests, in `just rig-tests`:** [rig-boot.test.js](../../scripts/tests/rig-boot.test.js),
  [game-launch.test.js](../../scripts/tests/game-launch.test.js),
  [boot-lock.test.js](../../scripts/tests/boot-lock.test.js),
  [verify-runtime-gate.test.js](../../scripts/tests/verify-runtime-gate.test.js),
  [check-fresh-exe.test.js](../../scripts/tests/check-fresh-exe.test.js) (a rig refuses a build of
  another tree, BUG-133), [rig-needs.test.js](../../scripts/tests/rig-needs.test.js),
  [mcp-server.test.js](../../scripts/tests/mcp-server.test.js),
  [play-journal-bridge.test.js](../../scripts/tests/play-journal-bridge.test.js).

## Open work

- **The headless, GPU-free sim runner: increments 0 to 4 are built (2026-11-15),** the step split
  from the view (`frame_step::run`, `EngineState::gpu` an `Option`, the systems booted in
  `sim_boot.rs`), and increment 5, the windowed step driven headless (`--sim walk`, `--sim verbs`),
  is built but for the falls rig aboard (2026-11-20). Open: increments 6 to 9 (the planet's ground
  owned by the simulation, rate classes, parity and replay, copresence headless). Source:
  [headless-sim-runner.md](../design/headless-sim-runner.md) and [PRIORITIES.md](../PRIORITIES.md),
  TIER 0.
- **Stutter:** every periodic job gets a per-frame budget; the home autosave (2.3 to 3.2 ms every
  120 s, on the main thread) is a candidate for writing off it. Source: TIER 0 NOW item 12 and
  [sim-frame-cost.md](../design/sim-frame-cost.md), Survey 1.
- **From TIER 0 NOW items 5 and 8:** teleports and a hitch's slowest pass are not yet kinds in the
  play journal; low impact does not lower the CPU per frame (the wall screens' UI 10 to 13 ms,
  terrain streaming); the Maps tile bake (`engine/map_tiles.rs`) is over its 2 ms budget in the
  frames that bake.
- **`just launch-bg` and hand-typed boots skip the rigs' boot lock.** Source: PRIORITIES, RESUME
  HERE, "Increment 7 follow-ups".
- **BUG-217, open:** `frame_ws_poll.rs` replaces the desktop's task list with the server's, so a
  task made in the app is lost (the gui card has the fix's shape). Source: [BUGS.md](../BUGS.md).
- **For the split:** the core and the protocol (rung 1) and the ship, the terrain and the
  simulation (rung 2) are crates of their own, so this crate names them
  (`humanity_core::storage::data_dir()`, `humanity_protocol::kdf`, `humanity_systems::farming`) and
  keeps no re-export of any. Tests still make 44 references into the test-only modules of modules
  cut later (`node scripts/crate-graph.js --fixtures`; it does not see test-gated items in non-test
  modules, nor a test module reached through a `use a::{self, tests}` group, so compile the moved
  tree to find those): each becomes that crate's `test-support` feature at its cut. Rung 4
  leaves the engine on top once gui is cut. Source: [crate-split.md](../design/crate-split.md).

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
