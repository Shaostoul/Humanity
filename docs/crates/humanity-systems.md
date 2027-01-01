# humanity-systems

**Checked against the code 2026-12-11:** systems are registered in `src/engine/sim_boot.rs`, not
`src/lib.rs`; Open work no longer lists FarmingSystem's F1 and F2, the farm clock's rung 2 or the
headless sim runner's first increments as to do (all built; their next steps are named).

## What it is for

The simulation: what happens in the world, and why. Farming, building, crafting, food, the body
(needs, illness, wounds, falls, heat), weather and the environment, creatures, the economy and the
quests each live in a folder or file under `systems/`, as the `System`s the engine runs every tick.
`persistence` is the save's shape, the same for the desktop app and for a server that holds a
shared world, and `surface_walk` and `surface_move` are walking and moving on a planet. It stands on
core, ship and terrain, draws nothing, and the server compiles it too.

## At a glance (generated)

<!-- generated: crate-cards.js; `just code-map` and `just brief` rewrite this block from scripts/crate-layers.json and the code, so never edit it by hand -->
- **Owns** all of `crates/humanity-systems/`, a crate of its own since the crate split cut it (`scripts/crate-layers.json` gives its `dir`; the rung is in `docs/design/crate-split.md`); the modules its `lib.rs` declares, by the gate each compiles under:
  - no gate (every build): `crates/humanity-systems/src/surface_walk.rs`, `crates/humanity-systems/src/surface_move.rs`, `crates/humanity-systems/src/persistence.rs` + `crates/humanity-systems/src/persistence/`, `crates/humanity-systems/src/time.rs`, `crates/humanity-systems/src/sim_seed.rs`, `crates/humanity-systems/src/notices.rs`, `crates/humanity-systems/src/attack_guns.rs`, `crates/humanity-systems/src/attack_jobs.rs`, `crates/humanity-systems/src/attack_news.rs`, `crates/humanity-systems/src/attack_seen.rs`, `crates/humanity-systems/src/attack_strikes.rs`, `crates/humanity-systems/src/attack_told.rs`, `crates/humanity-systems/src/hit_feel.rs`, `crates/humanity-systems/src/harm.rs`, `crates/humanity-systems/src/people_blows.rs`, `crates/humanity-systems/src/attacks.rs`, `crates/humanity-systems/src/farming/`, `crates/humanity-systems/src/construction/`, `crates/humanity-systems/src/door_anim.rs`, `crates/humanity-systems/src/door_leaf.rs`, `crates/humanity-systems/src/inventory/`, `crates/humanity-systems/src/encumbrance.rs`, `crates/humanity-systems/src/machine_levels.rs`, `crates/humanity-systems/src/combat/`, `crates/humanity-systems/src/quests/`, `crates/humanity-systems/src/crafting/`, `crates/humanity-systems/src/pulley/`, `crates/humanity-systems/src/vehicles/`, `crates/humanity-systems/src/livestock.rs`, `crates/humanity-systems/src/animal_care.rs`, `crates/humanity-systems/src/home_view/`, `crates/humanity-systems/src/home_actions/`, `crates/humanity-systems/src/home_copy.rs` + `crates/humanity-systems/src/home_copy/`, `crates/humanity-systems/src/abilities.rs`, `crates/humanity-systems/src/ai/`, `crates/humanity-systems/src/skills/`, `crates/humanity-systems/src/ecology.rs`, `crates/humanity-systems/src/player.rs`, `crates/humanity-systems/src/interaction.rs`, `crates/humanity-systems/src/weather.rs`, `crates/humanity-systems/src/weather_seasons.rs`, `crates/humanity-systems/src/weather_events.rs`, `crates/humanity-systems/src/hydrology.rs`, `crates/humanity-systems/src/atmosphere.rs`, `crates/humanity-systems/src/body_environment.rs`, `crates/humanity-systems/src/env_layer1.rs`, `crates/humanity-systems/src/equipment.rs`, `crates/humanity-systems/src/ground_cover.rs`, `crates/humanity-systems/src/lasting_snow.rs`, `crates/humanity-systems/src/precipitation.rs`, `crates/humanity-systems/src/disasters.rs`, `crates/humanity-systems/src/electrical.rs`, `crates/humanity-systems/src/plumbing.rs`, `crates/humanity-systems/src/solar.rs`, `crates/humanity-systems/src/fire.rs`, `crates/humanity-systems/src/status_effects.rs`, `crates/humanity-systems/src/stores.rs`, `crates/humanity-systems/src/flight.rs`, `crates/humanity-systems/src/food.rs`, `crates/humanity-systems/src/cooking.rs`, `crates/humanity-systems/src/preserving.rs`, `crates/humanity-systems/src/intake.rs`, `crates/humanity-systems/src/body_heat.rs`, `crates/humanity-systems/src/illness.rs`, `crates/humanity-systems/src/treatment.rs`, `crates/humanity-systems/src/medbay.rs`, `crates/humanity-systems/src/wounds.rs`, `crates/humanity-systems/src/falls.rs`, `crates/humanity-systems/src/sleep.rs`, `crates/humanity-systems/src/death_pack.rs`, `crates/humanity-systems/src/giving.rs`, `crates/humanity-systems/src/saved_sets.rs`, `crates/humanity-systems/src/fluids.rs`, `crates/humanity-systems/src/words.rs`, `crates/humanity-systems/src/mining.rs`, `crates/humanity-systems/src/hauler.rs`, `crates/humanity-systems/src/parcels.rs`, `crates/humanity-systems/src/yard.rs`, `crates/humanity-systems/src/printing.rs`, `crates/humanity-systems/src/kits.rs`, `crates/humanity-systems/src/feedstock.rs`, `crates/humanity-systems/src/recycling.rs`, `crates/humanity-systems/src/refining.rs`, `crates/humanity-systems/src/governance.rs`, `crates/humanity-systems/src/docking.rs`, `crates/humanity-systems/src/aging.rs`, `crates/humanity-systems/src/creative_arts.rs`, `crates/humanity-systems/src/geology.rs`, `crates/humanity-systems/src/oceanography.rs`, `crates/humanity-systems/src/astronomy.rs`, `crates/humanity-systems/src/manufacturing.rs`, `crates/humanity-systems/src/waste.rs`, `crates/humanity-systems/src/genetics.rs`, `crates/humanity-systems/src/offline.rs`, `crates/humanity-systems/src/self_sufficiency.rs`, `crates/humanity-systems/src/grow_machines.rs`, `crates/humanity-systems/src/life_support.rs`, `crates/humanity-systems/src/ship_air.rs`, `crates/humanity-systems/src/bad_air.rs`, `crates/humanity-systems/src/sealing.rs` + `crates/humanity-systems/src/sealing/`, `crates/humanity-systems/src/animal_sharing.rs`, `crates/humanity-systems/src/ship_herds.rs`, `crates/humanity-systems/src/gene_vault.rs`, `crates/humanity-systems/src/ship_power.rs`, `crates/humanity-systems/src/ship_sheet.rs`, `crates/humanity-systems/src/ship_meals.rs`
  - test builds only: `crates/humanity-systems/src/day_energy_tests.rs`, `crates/humanity-systems/src/crossing_tests/`, `crates/humanity-systems/src/unread_file_tests.rs`
- **Size:** 114,692 lines in 241 files, 24,358 of them in 73 test files.
- **Size:** 114,699 lines in 241 files, 24,358 of them in 73 test files.
- **Line budgets** (`tests/file_size_ratchet.rs`, in `just lints`; lines now of the budget, closest first): `crates/humanity-systems/src/surface_walk.rs` 462 of 474.
- **Gates inside its files** (`#[cfg]` attributes in non-test code, by the feature they name): `native` 9, `test-support` 8.
- **May use** (the plan): core, ship, terrain. **Uses today** (references in non-test code): core 657, ship 93, terrain 7.
- **May be used by** (the plan): relay, gui, engine, base, app, big-part. **Used today by:** engine 950, gui 287, relay 56.
- **Wrong-way references:** 0 in code; 0 in test code. `node scripts/check-crate-layers.js` fails on any that appears.
- **Its lib tests:** 1,276 tests, and this runs exactly them, checked against every test's name:

```
just test-lib --crate humanity-systems
```

**Interface: the items other crates reference, most first** (non-test code; a `use a::{x, y}` group counts once, as `a`; an item is a path up to its first capitalised name, inside `humanity_systems::`):

| Item | References | From |
|---|---:|---|
| `inventory::ItemRegistry` | 38 | engine 27, gui 10, relay 1 |
| `inventory::placed::PlacedItem` | 27 | engine 19, gui 8 |
| `persistence::live_save::active_home` | 20 | engine 15, gui 5 |
| `grow_machines::GrowMedium` | 14 | engine 11, gui 3 |
| `construction` | 13 | engine 13 |
| `inventory::Inventory` | 12 | engine 12 |
| `construction::BlueprintRegistry` | 11 | engine 10, relay 1 |
| `persistence::saves_dir` | 11 | engine 7, gui 3, relay 1 |
| `time::GameTime` | 11 | engine 11 |
| `equipment::EquipmentRegistry` | 10 | engine 8, gui 1, relay 1 |
| `inventory::TransferOp` | 10 | engine 5, gui 5 |
| `inventory::containers::Container` | 10 | engine 10 |
| `persistence::live_save::active_home_machines_path` | 10 | engine 10 |
| `farming::PlantRegistry` | 9 | engine 8, gui 1 |
| `livestock::CreatureRegistry` | 9 | engine 7, gui 1, relay 1 |

And 619 more items, 1,078 references (`node scripts/crate-cards.js --interface humanity-systems` lists them all).
<!-- end generated -->

## Rules

- **The same bits on every computer.** No std `exp`, `ln`, `powf`, `powi`, `sin`, `cos`, `atan2` or other
  transcendental method in non-test code: call `crate::det_math` (the core's, re-exported), the pure-Rust libm, because
  the platform maths libraries differ in the last bit and a server and a desktop must agree (the
  farming golden diverged on Linux through MSVC's `ln`). Source: [BUGS.md](../BUGS.md), BUG-426, and
  [det_math_lint.rs](../../tests/det_math_lint.rs) (in `just lints`).
- **It may use core, ship and terrain only** (the ratchet in `just lints`). It speaks in word keys
  and arguments, never English, because the word source is native-only and this crate also compiles
  into the server. Source: [PRIORITIES.md](../PRIORITIES.md), TIER 0 NOW item 3 ("systems speak in
  keys and arguments"), and [CLAUDE.md](../../CLAUDE.md), "One word source".
- **Every system runs, or says why not.** Each `impl System` in this crate is registered in the
  engine's `src/engine/sim_boot.rs` (in `src/lib.rs` until 2026-11-15) or listed in
  `DEFERRED_SYSTEMS` with a reason. Source:
  [engine_wiring_lint.rs](../../tests/engine_wiring_lint.rs) (in `just lints`).
- **Teaching data is checked like code.** Recipes, food handling and plant facts teach real skills:
  "Every fact here still needs the teaching-data refutation pass before the chains that use it
  ship." Source: [BUGS.md](../BUGS.md), BUG-216.
- **A recipe is real only if a player can gather every input,** and a byproduct nothing uses is a
  defect. Source: [recipe_sources_lint.rs](../../tests/recipe_sources_lint.rs) and
  [byproduct_use_lint.rs](../../tests/byproduct_use_lint.rs) (both in `just lints`).
- **Every deep system ships two modes,** full realism and a simplified one (general play defaults to
  softened), and a gear-gated feature also gets a plain toggle. Falls are the worked example:
  Forgiving and Realistic in `data/medical/falls.ron`. Source: [CLAUDE.md](../../CLAUDE.md), "Dual
  modes, open source, and a compute budget".
- **Compute is a budget.** Cosmetic simulation runs on each client and is never networked; only
  gameplay state syncs, at a low rate; each step states its per-frame cost. Source: the same section.
- **Every random draw comes from the run's seed.** A system draws through a
  `sim_seed::Stream` of its own (its own salt in `sim_seed.rs`), never the thread's shared
  generator (`rand::random`, `rand::rng()`), so a run that sets its seed (the soak, the step
  ladder, the repeat tests) decides the same thing every time, and the windowed game, which sets
  none, keeps the operating system's entropy. Source: [BUGS.md](../BUGS.md), BUG-333 (the routine
  soak's person fell ill from raw rice in some runs and not others), and
  [sim_random_lint.rs](../../tests/sim_random_lint.rs) (in `just lints`).
- **A system says whether a line is the world's or a reply,** by the channel it writes to, never
  by its words: `notices::world` for what the world says on its own (a bed flowering, a craft
  finishing; held until the person enters a world), `notices::reply` for the answer to a request a
  page sent (a craft refused, a Plant press with no seed; shown at once). Source:
  [BUGS.md](../BUGS.md), BUG-258 and BUG-253; `crates/humanity-systems/src/notices.rs`.
- **What a person sets on a home's machines goes through the one judge,** `home_actions::act`
  (a recipe and keep target, a switch, a thermostat, the drone's trip and standing order), from
  every surface: never written onto a machine's components by a page, a card or another save
  record, or the page becomes a second, cheaper path and the setting is lost when the machine
  respawns. `home_actions`' settings are the one record (`machine_levels` holds levels, never a
  recipe), and a machine's own station comes from its type's data (`AutoDefault`), never from the
  recipe it runs. The ship's machines merged into a household are not the home's
  (`home_actions::home_machine`). A machine its owner switched off carries `SwitchedOff`, never a
  cleared `PowerConsumer::enabled` (the electrical system's own record, set every tick). Source:
  [companion-play.md](../design/companion-play.md), section 3 and "Rung 2, as built"; BUG-433.
- **A step never depends on the frame rate.** Doses, needs and falls are exact per tick, the same at
  30 and 240 frames a second. Source: [BUGS.md](../BUGS.md), BUG-164 and BUG-209.
- **The farming golden state stays bit for bit** through every speed change and every rung of the
  split (`farming/golden_tests.rs`). Source: [crate-split.md](../design/crate-split.md),
  "Costs and risks", and [sim-frame-cost.md](../design/sim-frame-cost.md), "Proof first".
- **The save shape changes outright** (no migration code before v1.0, except version-tagged
  blueprint schemas that must keep loading old player saves), and every save is written crash-safe
  (`atomic_write`). Source: [CLAUDE.md](../../CLAUDE.md), "No backwards-compatibility debt before
  launch", and [BUGS.md](../BUGS.md), BUG-129.
- **Walking on a planet is planet-scale math:** f64 to the sampler. Source:
  [renderer.md](../ai/renderer.md), "f32 at planet scale".

## How to test it

- **Its lib tests:** the `just test-lib` line in At a glance. The golden state alone:
  `just test-lib --crate humanity-systems farming::golden_tests::`.
- **The server's battery:** `just verify-relay`, which runs this crate's tests in the server's
  feature set (no `native`).
- **Where its tests start:** in `crates/humanity-systems/`, under `cargo test` and `just test-lib`
  alike, where no data/ sits. Name the data folder `humanity_core::storage::data_dir()` (a test
  build resolves it to the repo's) or `env!("HUMANITY_REPO_ROOT")`, never a bare `"data"`.
- **After editing `data/`:** `just validate-data`; then `just lints` for the wiring, recipe-source
  and byproduct lints.
- **In the running game:** `just verify-falls` (falls hurt as `falls.rs` and
  `data/medical/falls.ron` say;
  [falls-judge.test.js](../../scripts/tests/falls-judge.test.js)), `just verify-shared-build`
  (building in the shared world). One game at a time: [game-boots.md](../ai/game-boots.md).
- **Doors a hand opens (2026-11-10):** `door_anim`'s tests (the hand target, the swing away from
  the opener, the push ahead of a body walking through, each seen red); in the running game
  `anim-door-hand` and its red twin `anim-door-hand-hand-ik-off` (character-animation.md section 17,
  "Built after the answers").

## Open work

- **Pulleys** (`pulley/`): rung 1 (the model, the configurator, the block geometry and collision)
  is done; next the web mirror and synthetic rope rows, then the gear in the world (equipment rows,
  anchors, the meshes drawn), lifting through the carry rules, and failure. Source:
  [pulleys.md](../design/pulleys.md), section 8.
- **FarmingSystem's cost and the farm on its own clock:** F1 (per-tick lookup tables), F2 (no
  allocations per crop) and the Garden mirror's gate (S1, `src/engine/garden_mirror.rs`) are done
  (2026-10-30), and so are the farm clock's rung 1 (every step exact, `farming/step_path.rs`,
  2026-10-30) and rung 2 (each grow area on its own turn of a configurable interval,
  `farming/clock.rs`, 2026-10-31; 3.51 ms to 0.24 ms a frame). Next: the turns' remaining fixed
  cost, then rung 3 (events and closed-form crops), then rung 4 (lazy homes on the server). Source:
  [PRIORITIES.md](../PRIORITIES.md), TIER 0 NOW item 11, [farm-clock.md](../design/farm-clock.md)
  and [sim-frame-cost.md](../design/sim-frame-cost.md).
- **The closed-loop test, phase 2:** the loader, the report, the home-day cases on the life-support
  harness, then the aggregate tier. Source: [PRIORITIES.md](../PRIORITIES.md), TIER 0 NOW item 7,
  and [closed-loop-test.md](../design/closed-loop-test.md), section 13.
- **English left in shared code:** the crafting system's other notices. Source: TIER 0 NOW item 3.
- **BUG-216, partly fixed:** canning low-acid food should need a pressure canner, which the game
  does not have yet (the Food chain's Can branch); `purify_water` and `water_tester_0` wait for the
  Water chain's water-contents model; whether the cold zone should end at 4 C goes with the Keep It
  branch; and every fact still needs the refutation pass. Source: [BUGS.md](../BUGS.md), BUG-216,
  and [quest-chains.md](../design/quest-chains.md).
- **The headless sim runner** runs this crate faster than real time without a GPU: increments 0 to
  4 are built (2026-10-30 to 2026-11-15; `just sim-soak`, `just sim-ladder`), and increment 5 on
  2026-11-20 but for verify-falls aboard. Next: verify-falls aboard headless, then increments 6
  to 9 (the planet's ground in the sim, rate classes, replay parity, copresence headless). Source:
  [headless-sim-runner.md](../design/headless-sim-runner.md), "Increments" and "Built so far".
- **Companion play:** rung 1 (`home_view`, the whole home read only, and `crafting::auto_lines`,
  each automated machine's state as facts) and rung 2 (`home_actions`: the target-state actions, the
  one judge every sender goes through, the refusal words by key, the person's machine settings and
  the `SwitchedOff` marker the electrical, crafting and time-away code obey) are built; next
  `home_host` (rung 3a: the home's setup and slow systems moved down from the engine, holding
  `home_actions::Host` with the home). The view carries no English of its own and stays under 16 KB
  of JSON for the family homestead. Source: [companion-play.md](../design/companion-play.md),
  section 11.
- **A crate of its own since rung 2 (2026-11-02):** `crates/humanity-systems/`, the old
  `systems` module as the crate root, with `persistence`, `surface_walk` and `surface_move` under it.
  The domains inside it (farming, construction, crafting, food) as crates side by side: not now,
  revisited with rung 2's measurements. Source: [crate-split.md](../design/crate-split.md), "The
  questions the operator asked" and "Order of work".

## Requests from other crates

This crate's mailbox. A session working in another crate that needs something here (an item made
`pub`, a function moved down, a behaviour changed) adds one line; the session that does the work
deletes it in the same commit, so the commit keeps the record. One line per request, in this form
(`node scripts/crate-cards.js --check` holds it):

`- 2026-11-02, from humanity-gui (the Garden page session): what is needed. Why: the reason.`

None yet.
