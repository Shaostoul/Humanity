# humanity-ship

**Checked against the code 2026-12-11:** the Rules line on walls (`assembly.rs` is dormant: only its own tests call it).

## What it is for

The home and the ship as places a person stands in. It holds the home's walls, doors, storeys and
rooms (`home_structure`, `rooms`, `room_types`), the ship's zones, corridors and hull
(`ship_structure`, `hull`), where a person can stand, see and walk aboard (`standing`, `sight`,
`wall_collision`, `ship_space`, `moves`), the starts a new player can choose (`starts`), the
garden plans and which plot is dealt which (`gardens`, `home_variety`), the machines a home holds
and what they drew over a day (`machines`), the rules, fittings, anchors and benders that runs (pipes, hoses, cables) are checked and built by (`run_rules`, `run_fittings`,
`run_anchors`, `run_benders`, data/piping/; spline routing rung 0), the homestead station's orbit
(`station`), and the ship generator, which turns an order in data/ship/orders/ into a plan of named
parts with zone kinds and the master plan's figures (`ship_gen`; docs/design/ship-generator.md, rung
0 built 2026-12-17), and the light inside its rings on the ship's shared day (`sunline`, data/ship/sunline.ron; rung
3a, 2026-12-19). It is plain data and geometry with no GPU in it, and the server compiles it too, so the
shared ship's rules are the same on both sides.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-ship/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-ship/src/arrivals.rs`, `crates/humanity-ship/src/assembly.rs`, `crates/humanity-ship/src/at_home.rs`, `crates/humanity-ship/src/build_frames.rs`, `crates/humanity-ship/src/clear_vessels.rs`, `crates/humanity-ship/src/conduits.rs`, `crates/humanity-ship/src/pipe_flow.rs`, `crates/humanity-ship/src/pipe_materials.rs`, `crates/humanity-ship/src/run_rules.rs`, `crates/humanity-ship/src/run_fittings.rs`, `crates/humanity-ship/src/run_anchors.rs`, `crates/humanity-ship/src/run_benders.rs`, `crates/humanity-ship/src/pipe_marking.rs`, `crates/humanity-ship/src/door_panels.rs`, `crates/humanity-ship/src/door_points.rs`, `crates/humanity-ship/src/fibonacci.rs`, `crates/humanity-ship/src/floor_map.rs`, `crates/humanity-ship/src/garden_edge.rs`, `crates/humanity-ship/src/gardens.rs`, `crates/humanity-ship/src/greenhouse.rs`, `crates/humanity-ship/src/half_turn.rs`, `crates/humanity-ship/src/home_cells.rs`, `crates/humanity-ship/src/home_exterior.rs`, `crates/humanity-ship/src/home_frame.rs`, `crates/humanity-ship/src/home_fence.rs`, `crates/humanity-ship/src/hedge_leaves.rs`, `crates/humanity-ship/src/window_flowers.rs`, `crates/humanity-ship/src/wall_paintings.rs`, `crates/humanity-ship/src/stones.rs`, `crates/humanity-ship/src/stone_wall.rs`, `crates/humanity-ship/src/lawns.rs`, `crates/humanity-ship/src/home_structure.rs`, `crates/humanity-ship/src/home_variety.rs`, `crates/humanity-ship/src/home_water.rs`, `crates/humanity-ship/src/house_move.rs`, `crates/humanity-ship/src/joined.rs`, `crates/humanity-ship/src/shown_home.rs`, `crates/humanity-ship/src/indoors.rs`, `crates/humanity-ship/src/levels.rs`, `crates/humanity-ship/src/leaves_and_armor/`, `crates/humanity-ship/src/lifts.rs`, `crates/humanity-ship/src/layout.rs`, `crates/humanity-ship/src/lock_types.rs`, `crates/humanity-ship/src/moves.rs`, `crates/humanity-ship/src/neighbours.rs`, `crates/humanity-ship/src/door_signs.rs`, `crates/humanity-ship/src/near_ground.rs`, `crates/humanity-ship/src/woodwork.rs`, `crates/humanity-ship/src/ship_space.rs`, `crates/humanity-ship/src/transit.rs`, `crates/humanity-ship/src/route.rs`, `crates/humanity-ship/src/rooms.rs`, `crates/humanity-ship/src/room_finishes.rs`, `crates/humanity-ship/src/room_trim.rs`, `crates/humanity-ship/src/room_casings.rs`, `crates/humanity-ship/src/ship_structure.rs`, `crates/humanity-ship/src/same_ship.rs`, `crates/humanity-ship/src/ship_gen/`, `crates/humanity-ship/src/drums.rs`, `crates/humanity-ship/src/ship_looks.rs`, `crates/humanity-ship/src/ways/`, `crates/humanity-ship/src/streets.rs`, `crates/humanity-ship/src/street_trees.rs`, `crates/humanity-ship/src/ship_model.rs`, `crates/humanity-ship/src/house_sign.rs`, `crates/humanity-ship/src/street_lamps.rs`, `crates/humanity-ship/src/street_things.rs`, `crates/humanity-ship/src/barracks.rs`, `crates/humanity-ship/src/pasture_fence.rs`, `crates/humanity-ship/src/sunline.rs`, `crates/humanity-ship/src/ship_lamps.rs`, `crates/humanity-ship/src/ring_shade.rs`, `crates/humanity-ship/src/roof_lines.rs`, `crates/humanity-ship/src/open_halls.rs`, `crates/humanity-ship/src/ring_ground.rs`, `crates/humanity-ship/src/ring_turns.rs`, `crates/humanity-ship/src/flights.rs`, `crates/humanity-ship/src/flights_ground.rs`, `crates/humanity-ship/src/floor.rs`, `crates/humanity-ship/src/ring_plots.rs`, `crates/humanity-ship/src/plot_bake.rs`, `crates/humanity-ship/src/paved_ways.rs`, `crates/humanity-ship/src/plot_floor.rs`, `crates/humanity-ship/src/plot_copies.rs`, `crates/humanity-ship/src/standing.rs`, `crates/humanity-ship/src/storey_edits.rs`, `crates/humanity-ship/src/starts.rs`, `crates/humanity-ship/src/structure.rs`, `crates/humanity-ship/src/sight.rs`, `crates/humanity-ship/src/wall_collision.rs`, `crates/humanity-ship/src/crowd_nav/`, `crates/humanity-ship/src/town_life/`, `crates/humanity-ship/src/room_types.rs`, `crates/humanity-ship/src/respawners.rs`, `crates/humanity-ship/src/machines.rs` + `crates/humanity-ship/src/machines/`, `crates/humanity-ship/src/station/`, `crates/humanity-ship/src/tram.rs`, `crates/humanity-ship/src/zone_finder.rs`
  - test builds only: `crates/humanity-ship/src/homestead_layout_tests.rs`, `crates/humanity-ship/src/home_program_tests.rs`, `crates/humanity-ship/src/furniture_fit_tests.rs`, `crates/humanity-ship/src/lamps_tests.rs`, `crates/humanity-ship/src/shared_places_tests.rs`, `crates/humanity-ship/src/doorway_tests.rs`, `crates/humanity-ship/src/home_walk_tests.rs`, `crates/humanity-ship/src/home_vantage_tests.rs`, `crates/humanity-ship/src/refuge_tests.rs`, `crates/humanity-ship/src/open_shell_tests.rs`, `crates/humanity-ship/src/respawners_tests.rs`, `crates/humanity-ship/src/crossing_tests.rs`, `crates/humanity-ship/src/unread_file_tests.rs`
  - `feature = "native"`: `crates/humanity-ship/src/finds.rs`
  - `any(test, feature = "test-support")`: `crates/humanity-ship/src/test_homes.rs`
  - `all(test, feature = "native")`: `crates/humanity-ship/src/web_plan_tests.rs`
- **Size:** 94,644 lines in 204 files, 15,932 of them in 59 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `crates/humanity-ship/src/levels.rs` 196 of 200.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 19, `test-support` 7.
- **May use** (the plan): core. **Uses today** (references in non-test code): core 178.
- **May be used by** (the plan): systems, relay, gui, engine, base, app, big-part. **Used today by:** engine 839, gui 285, systems 105, relay 98.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 951 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-ship
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name, inside `humanity_ship::`):

| Item | References | From |
|---|---:|---|
| `ship_structure::ShipStructure` | 43 | engine 30, systems 6, gui 4, relay 3 |
| `room_types::RoomBounds` | 42 | engine 20, gui 19, systems 3 |
| `machines::MachineHome` | 31 | engine 23, gui 4, systems 3, relay 1 |
| `ship_structure` | 25 | engine 20, gui 2, relay 2, systems 1 |
| `door_panels::PanelPlacement` | 18 | engine 17, systems 1 |
| `machines::PlacedMachine` | 18 | engine 18 |
| `ship_structure::Plot` | 18 | engine 14, gui 4 |
| `lock_types::LockState` | 16 | engine 9, gui 7 |
| `wall_collision::WallSegment` | 16 | engine 16 |
| `zone_finder::Zones` | 16 | engine 7, gui 5, systems 4 |
| `floor::Floor` | 14 | engine 8, systems 4, gui 1, relay 1 |
| `starts` | 14 | relay 7, engine 4, gui 3 |
| `machines::ConduitEnd` | 13 | gui 9, engine 4 |
| `home_structure::HomeStructure` | 12 | engine 10, gui 2 |
| `ship_gen` | 12 | engine 8, systems 3, gui 1 |

And 464 more items, 1,019 references (`node scripts/crate-cards.js --interface humanity-ship` lists them all).
<!-- end generated -->

## Rules

- **The same bits on every computer.** No std `exp`, `ln`, `powf`, `powi`, `sin`, `cos`, `atan2` or other
  transcendental method in non-test code: call `crate::det_math` (the core's, re-exported), the pure-Rust libm, because
  the platform maths libraries differ in the last bit and a server and a desktop must agree (the
  farming golden diverged on Linux through MSVC's `ln`). Source: [BUGS.md](../BUGS.md), BUG-426, and
  [det_math_lint.rs](../../tests/det_math_lint.rs) (in `just lints`).
- **It may use only core.** The simulation (systems) sits above it and reaches down, never the
  other way: the machines' day record and `GrownFood` moved down here in rung 0 for that reason.
  Source: [crate-split.md](../design/crate-split.md), rung 0, and the ratchet in `just lints`.
- **Data, not code.** Room types, locks, structural pieces, pipe materials, the starts and the
  machines are data files (`data/blueprints/lock_types.ron`, `data/homes/starts.ron`,
  `data/machines/ship.ron`, `data/stations/home.ron`, ...); a new kind of thing is a new row, not a
  new arm in a `match`. Source: [infinite-of-x.md](../design/infinite-of-x.md). Every machine and
  furniture type is one row of `data/machines/catalog.ron` (`machines::catalog`, minimum-home rung
  1, 2026-12-12); a machine file places types and may override one for its home, never define one.
- **The server compiles it,** so nothing here may need a native-only dependency outside a
  `#[cfg(feature = "native")]` gate, and a change here wants `just verify-relay`, whose battery runs
  this crate's tests in the server's feature set. Source: [CLAUDE.md](../../CLAUDE.md), Quick
  orientation (`verify-relay`) and Known gotchas.
- **A saved shape changes outright.** Home designs and saves are persisted formats: no migration
  code before v1.0, except version-tagged blueprint schemas that must keep loading old player saves.
  Source: [CLAUDE.md](../../CLAUDE.md), "No backwards-compatibility debt before launch".
- **Build the real thing.** Pipes carry real marking bands (`pipe_marking.rs`), the station keeps a
  real orbit, and walls are to be real assemblies: `assembly.rs` expands a drawn line and a
  `data/assemblies/*.ron` recipe into ordered placement steps and a bill of materials, but it is
  DORMANT (checked 2026-12-11: only its own tests call it; no home or editor code builds a wall
  through it yet). Source: [CLAUDE.md](../../CLAUDE.md),
  "Realistic-first".
- **Every row of a run catalog names its source** (data/piping/run_rules.ron, fittings.ron,
  anchors.ron, benders.ron, and the core's pipe_materials.ron): a finding R1..R44 or D1..D19 of the
  2026-11-01 findings, or `Ours("why")`; each rule also says how binding it is where its profile
  applies (`Standing`), and the editor calls only `Law` "code". The tests read the findings
  documents' numbered paragraphs, so a row naming a finding that does not exist fails. Source:
  [spline-routing.md](../design/spline-routing.md), sections 5.3 and 7.1.
- **The station's orbit is planet-scale math:** positions and directions stay in f64 to the sampler.
  Source: [renderer.md](../ai/renderer.md), "f32 at planet scale".
- **Riding the ship is decided by `station::ride::step`, and only there:** the ship's own frame
  reaches past its hull, every change of frame keeps the camera's world position and look, and
  leaving is measured in the ship's frame, so the hour slider never makes anyone leave. The engine
  applies what it returns (`src/engine/frame_station.rs`). Source:
  [world-frames-and-coordinates.md](../design/world-frames-and-coordinates.md), section 2.2a.
- **Moving aboard is checked on the state a player reaches,** in a booted game, one game at a time
  and never taking focus. Source: [CLAUDE.md](../../CLAUDE.md), "The operator's machine", and
  [game-boots.md](../ai/game-boots.md).

## How to test it

- **Its lib tests:** the `just test-lib` line in At a glance; the structure's own test files are
  `home_structure_mesh_tests.rs`, `homestead_layout_tests.rs` and `levels_tests.rs`.
- **The server's battery:** `just verify-relay`.
- **After editing its data files:** `just validate-data`.
- **In the running game** (each boots one game in its own sandbox; `--dry-verdict <manifest.json>`
  re-judges a run without booting): `just verify-storeys` (the upper floor, the stairs, elevator-1,
  ladder-1), `just verify-falls` (the stairs' top and the ladder, with the simulation's falls),
  `just verify-starts` (the Cabin start, `starts.rs`), and `just verify-household` and
  `just verify-shared-build` (plots, permits and building only on your own plot). Their judges'
  tests run in `just rig-tests`:
  [storeys-judge.test.js](../../scripts/tests/storeys-judge.test.js),
  [falls-judge.test.js](../../scripts/tests/falls-judge.test.js),
  [starts-judge.test.js](../../scripts/tests/starts-judge.test.js),
  [household-judge.test.js](../../scripts/tests/household-judge.test.js),
  [shared-build-judge.test.js](../../scripts/tests/shared-build-judge.test.js). Which rig fits a
  change: the `game-checks` skill.

## Open work

- **Increment 7's follow-ups still open** ([PRIORITIES.md](../PRIORITIES.md), RESUME HERE,
  "Increment 7 follow-ups"): `moves::on_my_storey` and `moves::stands_in_storey_of` (used by the
  relay's reach and the quests) assume 3 m storeys, since the relay holds no slabs; pieces built with
  the construction system (the engine's `build_place::built_piece_boxes`) are unknown to
  `ship::standing`; in the ground storey's cut-away the greenhouse risers to g1 and g2 are cut at
  3.0 m, 0.24 m short of the ports drawn over them; a jump from the stair's seventh step can slip
  past a slab edge.
- **Spline routing rung 1 next** ([spline-routing.md](../design/spline-routing.md), section 18):
  the `Run` model replaces `connections` and `conduit_edges`; `ConduitKind`, the catalog's `kinds`
  rows and `pipe_materials.rs`'s view go with it. Rungs 3, 7 and 8 read `run_benders`,
  `run_fittings`, `run_anchors` and `run_rules`, which nothing evaluates yet.
- **Room finishes rung 3 next** ([room-finishes.md](../design/room-finishes.md), section 9): wall
  finishes (paint, wallpaper, tile with grout, panelling) as shader patterns over the wall mesh.
  Rungs 1 and 2 are built: `room_trim.rs` finds the faces, lays out and mitres the horizontal runs
  (skirting, crown, chair and picture rails) and bakes them; `room_casings.rs` fits the casing,
  stool and apron round each opening on each face (mitred heads, ripped near a corner);
  `room_finishes.rs` holds the catalog and the resolution (wall side or outer wall
  (`HomeStructure::shell_finish`), then room, then purpose, then fallback).
- **A crate of its own since rung 2 (2026-11-02):** `crates/humanity-ship/`, the old `ship` module
  as the crate root, with `machines` and `station` under it. The crates above it (relay, net,
  renderer, gui) are cut in rungs 3 and 4. Source: [crate-split.md](../design/crate-split.md),
  "Order of work".

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
