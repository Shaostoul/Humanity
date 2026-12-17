# Adding a simulation system: a worked walkthrough

A **system** is one rule of the simulated world, run once a frame over every entity that carries the
components it cares about (an **entity** is a plain id such as a hen or a solar panel; a
**component** is plain data attached to it, such as a position or a yield timer). How the ECS, the
DataStore and the tick order work is explained in [ecs-and-systems.md](../design/ecs-and-systems.md);
this guide is the step-by-step for adding one, and its section 7 is the short version.

**Checked against the code 2026-12-11.**

## The model to open beside this guide

The livestock system, which is a complete example: its own data files, a component, a system,
DataStore slots, registration, a walk-up action, a Settings mode and tests.

- **Commit `afd27142e`** (v0.751.0, 2026-07-07), "the homestead is alive: chickens, goats, and
  sheep": the creature registry, `data/entities/livestock.ron`, `LivestockSystem`, the tests.
- **Commit `42028923b`** (2026-10-12), "Farm animals need care": its second rung, a rule module
  (`animal_care`) the same system calls, with `data/livestock/care.ron`, two modes and an Off.

Both commits predate the crate split, so `git show` names old paths. Where they are now: the
components and the data loader moved from `src/` into `crates/humanity-core/src/` (rung 1, commit
`91d131282`) and the system from the old `src/systems/` to `crates/humanity-systems/src/` (rung 2, commit
`63abd9039`), both on 2026-11-02; registration moved from `src/lib.rs` to `src/engine/sim_boot.rs`
on 2026-11-15.

| What | Where it is today |
|---|---|
| The `System` trait | `crates/humanity-core/src/ecs/systems.rs:24` |
| The system, its registry and its slots | `crates/humanity-systems/src/livestock.rs` (`LivestockSystem` at :548, `register` at :443) |
| The care rule it calls | `crates/humanity-systems/src/animal_care.rs`, tests in `animal_care_tests.rs` |
| Its shared components | `crates/humanity-core/src/ecs/components.rs` (`Harvestable` :374, `Creature` :391) |
| Its data | `data/creatures.csv`, `data/entities/livestock.ron`, `data/livestock/care.ron` |
| The data loads | `src/engine/registries.rs:131` (creatures), `:134-137` (care), `:169` (spawn list) |
| The copies built into the exe | `crates/humanity-core/src/embedded_data.rs:299-301`, `:427-428`, `:917-918` |
| Slots and registration | `src/engine/sim_boot.rs:192` (`livestock::register`), `:404` (`register(LivestockSystem::new())`) |
| The herd spawned at world entry | `src/engine/world_sim.rs` `spawn_herd` (about :396) |
| Results out to the pages | `src/engine/frame_sim.rs:163` (`gui.herd = animal_care::herd_rows(..)`) |
| The Settings mode | `data/gameplay/levels.json` row `animal_care`; `src/engine/survival_env.rs:176-181` |
| The wiring check | `tests/engine_wiring_lint.rs` (`DEFERRED_SYSTEMS` at :32) |

## Step 0. Check it does not already exist

Grep `docs/FEATURES.md` and `docs/STATUS.md` for the subject, and `docs/BUGS.md` for its symptom
(all three are large: grep, never read them whole). Then read `DEFERRED_SYSTEMS` in
`tests/engine_wiring_lint.rs`: fifteen systems are written but not yet registered (fire, waste,
ecology, hydrology, aging and others), each with the reason it waits. Finishing one of those is
usually the job, not writing a new one.

## Step 1. Decide where it belongs

The crates and what each may use are in [crate-split.md](../design/crate-split.md), "The ten
crates", and each crate's card in [docs/crates/](../crates/README.md).

- **Simulation goes in `crates/humanity-systems/`.** It may use the core, the ship and the terrain
  crates, nothing else (`node scripts/check-crate-layers.js`, inside `just lints`, fails on a
  reference the wrong way). It draws nothing, and the server build compiles it too.
- **It may not name a GPU, window, egui or `EngineState` type.** The same systems run in the
  windowed game, in the headless soak (`--sim soak`) and in the no-GPU lib tests
  (`tests/sim_gpu_free_lint.rs`).
- **A new system, or a rule inside an existing one?** `animal_care` is not a system: it is a module
  `LivestockSystem::tick` calls (`crate::animal_care::tick(world, game_dt, data)` at the top of the
  tick). When the behaviour acts on the same entities in the same step as an existing system, a rule
  module like that keeps the tick order simpler. (A suggestion, drawn from that example; the house
  rules do not require either shape.)

## Step 2. Put the numbers and the lists in a data file first

Anything that can exist more than once is a data file, never a list written in Rust
([infinite-of-x.md](../design/infinite-of-x.md)), and anything a person might tune (a rate, a
threshold, a mode's limits) lives in a file Notepad can edit (CLAUDE.md, "Moddable with a text
editor"). Adding a species to the herd is one row of `creatures.csv`; placing it is one row of
`livestock.ron`; what a hen eats is `care.ron`. None needs a rebuild.

1. **Write the file with its explanation at the top.** `data/livestock/care.ron` opens with what
   reads it, where feed and water come from, the units ("dry matter"), what each threshold does in
   each mode, and its sources. Put units in field names or comments (`slows_h`, `stops_h`).
2. **Give it a parser and a loader** in the module: `CareData::from_ron(bytes)` and
   `CareData::load(data_dir)`, which calls
   `humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Self::from_ron)`. That
   function reads the data folder's copy when this version can read all of it (so a modded file
   wins), and otherwise the copy built into the exe, with one log line saying why (BUG-163).
3. **Build a copy into the exe**, three edits in `crates/humanity-core/src/embedded_data.rs`: a
   `pub const ..: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/<file>"));`, its
   arm in the `get_embedded` match, and its path in `EMBEDDED_KEYS` (which is also the list an
   installed game extracts into its data folder, `storage::extract_data_if_needed`). The test
   `every_enumerated_key_resolves_to_embedded_content` fails on a path in `EMBEDDED_KEYS` with no
   match arm. The other way round is not caught: an arm left out of `EMBEDDED_KEYS` loads fine from
   the exe, but an installed game never puts the file in its data folder for a modder to edit.
4. **Load it into the DataStore** in `src/engine/registries.rs` `load_data_registries` with the
   file's `put(store, data_dir, FILE, DATA_KEY, CareData::from_ron)` helper. That function runs at
   startup and again at every world entry, so a modder's edit shows the next time they enter the
   world. It is not live: only the families with a gate in `src/engine/hot_reload_gates.rs` reload
   while you play.

**Trap: the compiled-only pattern.** Some registries read ONLY the copy built into the exe:
`include_str!` plus a `OnceLock`, never the data folder. The construction palette
(`crates/humanity-ship/src/structure.rs`, `structure_types()` reading
`data/blueprints/structure_types.ron`) and the lock types (`crates/humanity-ship/src/lock_types.rs`)
work this way. Editing their file in the data folder changes nothing until the exe is rebuilt, so a
modder cannot tune them. Do not copy that pattern for anything a person should be able to change;
use `load_data_or_embedded`.

**Trap: teaching data.** A system that teaches a real skill (food handling, animal care, farming)
states real facts. Cite them in the file, and expect the refutation pass the systems card requires
(BUG-216).

## Step 3. The components

- **A component other crates need goes in `crates/humanity-core/src/ecs/components.rs`**, the one
  file of shared component types. `Creature` and `Harvestable` live there because the render pass
  and the save read them.
- **A component only your module needs can live in your module.** `AnimalCare` is defined in
  `animal_care.rs:180`; `HerdSlot` in `livestock.rs`.
- Derive `Serialize, Deserialize` when the save carries it, and document each field with its unit.

## Step 4. Write the system

The trait is two methods:

```rust
pub trait System: Send + Sync {
    fn name(&self) -> &str;
    fn tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore);
}
```

`LivestockSystem` is a struct holding its own running state (`t`, the time driving the graze paths),
a `new()`, a `Default`, and `impl System` with `name()` returning `"LivestockSystem"` and a `tick`
that queries the world (`world.query_mut::<(&mut Harvestable, Option<&Dead>, ..)>()`). The rules
that hold for every system:

- **`name()` is stable.** The runner records each system's time as `cpu.system.<slug>`, the name in
  lower case without "System" (`cpu.system.livestock`); the Performance page and the dev tools read
  those ids.
- **The DataStore is read-only in `tick`.** Write anything outside the ECS world through a slot that
  holds its own lock (`std::sync::Mutex<..>`), inserted at boot (step 6).
- **Pick the right clock.** `dt` is real seconds. Things that ripen on game time take
  `crate::time::scaled_dt(dt, data)` (the livestock yields: "a night slept at 120x ripens a night's
  eggs"); movement stays on real `dt`, "so a herd never sprints while you sleep".
- **Never depend on the frame rate.** A step must give the same result at 30 and 240 frames a
  second (BUG-164, BUG-209). The headless soak steps at `safe_step_s` in
  `data/sim/step_tolerances.ron` (600 game seconds today), so a system that only works at small
  steps breaks there.
- **The same bits on every computer.** No std `exp`, `ln`, `powf`, `sin`, `cos`, `atan2` in non-test
  code: call `crate::det_math::..` (`tests/det_math_lint.rs`, BUG-426). Livestock faces its
  direction with `crate::det_math::atan2`.
- **Randomness comes from the run's seed.** Add a salt constant of your own in
  `crates/humanity-systems/src/sim_seed.rs` and draw through a `sim_seed::Stream::new(SALT)`, never
  `rand::random` or `rand::rng()` (`tests/sim_random_lint.rs`, BUG-333).
- **Speak in word keys, never English.** The crate also compiles into the server, where the desktop's
  word lookup does not exist. Notices to the person go through `notices::world` (the world's own
  lines) or `notices::reply` (the answer to a page's request).

## Step 5. Declare the module

Add `pub mod <name>;` (with a one-line doc comment) to `crates/humanity-systems/src/lib.rs`. A test
file beside it is included from the module itself: `#[cfg(test)] #[path = "<name>_tests.rs"] mod
tests;` (`animal_care.rs:1001-1002`).

## Step 6. Give it its DataStore slots

Write a `pub fn register(store: &mut DataStore)` in the module that inserts every slot it reads or
writes, and call it from `sim_boot::boot`. `livestock::register` inserts the herd's restore channel
and calls `animal_care::register` for the care slots; `sim_boot.rs:192` calls it. The older style,
inserting slots inline in `sim_boot.rs`, is what most of that file still shows; the `register`
function keeps a module's slots beside the code that uses them.

## Step 7. Register it in tick order, or defer it on purpose

In `src/engine/sim_boot.rs`, add `system_runner.register(humanity_systems::<module>::<Name>::new());`
at the place in the order its inputs and outputs need, with a comment saying why it sits there.
**Order is meaning:** a queue is drained by a system registered after the systems that fill it
(`SkillSystem` after the action systems that push `xp_grants`, `QuestSystem` after `SkillSystem`,
`PlumbingSystem` after `ElectricalSystem`). The table of all 24 in order is in
[ecs-and-systems.md](../design/ecs-and-systems.md), section 2.

`tests/engine_wiring_lint.rs` holds this. It collects every `impl System for X` under
`crates/humanity-systems/src/` and every `register(..)` in `sim_boot.rs` (the last UpperCamelCase
segment of the path inside the call, so a full path is read), and fails when:

1. a system is neither registered nor listed in `DEFERRED_SYSTEMS` with a reason (nor in
   `NET_PATH_SYSTEMS`, nor ticked through a wrapper in `WRAPPED_SYSTEMS` the way `SharedFarm` ticks
   `FarmingSystem`);
2. a registered system is still listed in `DEFERRED_SYSTEMS`;
3. a `DEFERRED_SYSTEMS` entry names a system that no longer exists.

So a system whose entities do not exist yet goes into `DEFERRED_SYSTEMS` as
`("YourSystem", "why it waits")`, and leaves that list the day it is registered. The list is meant
to shrink. Run it alone with `node scripts/run-lints.js engine_wiring_lint`.

## Step 8. Connect it to the pages and to Settings

- **Requests in:** a page sets a `GuiState::pending_*` field; `src/engine/frame_sim_requests.rs`
  `carry` moves it into the system's slot each frame, and the system takes it in its next tick.
- **Results out:** the system writes a status slot or the world; a frame stage copies it into the
  pages' state. Livestock's is `frame_sim.rs:163`, `gui.herd = humanity_systems::animal_care::herd_rows(world, data)`;
  `frame_mirrors.rs` (the player's inventory, skills and quests), `frame_mirrors_world.rs` (the
  garden, mining, the drone) and `frame_settles.rs` (the rules applied after the tick) hold the
  others.
- **Two modes, and Off where it can be off.** Every deep system ships full realism and a simplified
  mode (CLAUDE.md, "Dual modes"). Care's modes are a row in `data/gameplay/levels.json`
  (`"id": "animal_care"`, default `"forgiving"`), its `Mode::from_level` in `animal_care.rs:85`,
  published each frame by `src/engine/survival_env.rs:176-181`, and checked by
  `gameplay_levels::understood` (`src/gui/gameplay_levels.rs:172`). A new gameplay level needs no
  new config field: the checklist is in [graphics-settings.md](../design/graphics-settings.md),
  "Checklist for a new gameplay setting", and the setting walkthrough is
  [adding-a-setting.md](adding-a-setting.md).

## Step 9. The native gate and the server build

The systems crate is compiled twice: by the desktop app with its `native` feature on, and by the
server (`--features relay --no-default-features`) with it off.

- **Inside the systems crate**, desktop-only calls are gated where they are made. The pattern is
  `illness.rs` `word()`: `#[cfg(feature = "native")]` asks the desktop's word lookup,
  `#[cfg(not(feature = "native"))]` reads the English from `data/i18n/en.json`. Which save is live
  (`persistence::live_save`) is native-only for the same reason.
- **In the root package**, `src/engine/` is native-only as a whole (`#[cfg(feature = "native")] pub
  mod engine;`, `src/lib.rs:34-35`), so `sim_boot.rs` needs no gate of its own. Any NEW module under
  `src/` that touches the GUI, the renderer, persistence or save state gets
  `#[cfg(feature = "native")]` where it is declared. An ungated native module kept the deploy red
  for 25 releases.
- **Check both:** `cargo check --features native` and
  `node scripts/warnings-ratchet.js relay` (or `just verify-relay-compiles`, which runs it): the relay feature set with the
  crates' tests included and warnings counted against a budget of zero. The plain
  `cargo check --features relay --no-default-features` skips the crates' tests.

## Step 10. Test it, and see each test fail first

Model tests from `livestock.rs` and `animal_care_tests.rs`:

| Kind | Example | What it holds |
|---|---|---|
| The shipped data parses | `creature_registry_parses_the_shipped_database`, `the_shipped_care_data_holds_together` | every row of the real file loads and refers to real items and species |
| References resolve | `every_renewable_product_resolves_to_a_real_item`, `shipped_spawn_list_resolves_species_and_anchors` | no id in the data that nothing defines |
| The behaviour | `collect_yields_once_then_regrows`, `yields_ripen_on_the_game_clock` | the rule does what its doc says |
| Each mode | `a_hen_without_feed_lays_less_then_nothing_then_dies_in_realistic`, `in_forgiving_neglect_only_stops_production`, `farm_animals_off_need_nothing_and_always_lay` | Off means off; each level differs as its words say |

- Read shipped data through `env!("HUMANITY_REPO_ROOT")` or `humanity_core::storage::data_dir()`,
  never a bare `"data"`: the crate's tests start in `crates/humanity-systems/`, where no `data/`
  sits.
- Name a shipped-data test with one of the words `just validate-data` filters on (`registry`,
  `parses`, `shipped`, `from_csv`, `from_ron`, `data_is_wired`), and it runs there too.
- **See each test fail before you trust it:** break the code it guards, run it, record the failure
  message in the test's doc comment ("Seen red <date> with ...: <message>"), then restore. The
  project's standing lesson is that a check that has never been red has not been shown to work.

Commands, cheapest first:

```bash
just test-lib --crate humanity-systems livestock   # this crate's tests whose names contain the word
just validate-data                                 # every shipped-data test, after editing data/
just lints                                         # the wiring, det_math, sim_random, gpu-free lints
just verify-relay                                  # this crate's tests again, in the server's feature set
just sim-soak                                      # game days stepped headless (needs a fresh release build)
```

Never a bare `cargo test --lib` on Windows (the LNK1318 linker limit, BUG-174): `just test-lib` is
the way. A frame-rate or step-size bug shows in `just sim-soak`; if your system's state should be
judged there, add a quantity to `OBSERVABLES` in `src/engine/sim_home.rs` and its row in
`data/sim/step_tolerances.ron` (a test checks the two match both ways).

## Step 11. The docs to update in the same change

- `docs/FEATURES.md` (a line with the file paths) and `docs/STATUS.md`.
- The system's own design doc in `docs/design/`, or a new one.
- [ecs-and-systems.md](../design/ecs-and-systems.md): the registration table and its count.
- The crate card's Open work, [humanity-systems.md](../crates/humanity-systems.md), when the system
  leaves something unfinished.
- The data file's own header, which is what a modder reads.

## Traps, in one place

- **Registered but inert.** A registered system whose DataStore slot or registry is missing treats
  `None` as "do nothing" and fails silently. `REQUIRED_RUNTIME_DATA` in the wiring lint guards the
  core registries only; your own slot needs its own test.
- **Moving a registration moves behaviour.** A drainer registered before its fillers sees every
  event one frame late, or never.
- **Editing the data file did nothing.** Either the family is read at world entry (re-enter the
  world), or it is compiled-only (rebuild), or the data folder you edited is not the one the game
  reads (installed mode keeps it in `%APPDATA%\HumanityOS\data`).
- **A new `pub` item nothing uses** fails `node scripts/check-unreferenced.js` (in `just lints` and
  first in `just verify`): make items `pub` only when another crate needs them.
- **Words in the systems crate.** English written into this crate breaks the word rule and shows
  English to every language; use keys and arguments.
