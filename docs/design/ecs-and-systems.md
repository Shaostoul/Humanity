# The ECS and the systems: how the world's things and rules are stored and ticked

**Status (2026-12-11):** built. The ECS is the `hecs` crate behind a thin wrapper in
`crates/humanity-core/src/ecs/`; **24 systems are registered** and ticked once a frame in a fixed
order (`src/engine/sim_boot.rs`), 15 more are written but deferred on purpose (`DEFERRED_SYSTEMS`
in `tests/engine_wiring_lint.rs`), and one, the shared world's `NetSyncSystem`, is ticked by the
copresence stage (frame stage 16, `src/engine/frame_copresence.rs:134-147`) instead, while the
person has joined the shared world and the connection is up, menus included. The runner moved from lib.rs into `sim_boot.rs` on 2026-11-15 (the headless
sim runner, increment 1), so it is built with no GPU. The farm runs on its own clock since
2026-10-31 ([farm-clock.md](farm-clock.md) rung 2). Planned: per-system rate classes (increment 7
of [headless-sim-runner.md](headless-sim-runner.md)).
**Code:** `crates/humanity-core/src/ecs/` (`GameWorld`, `systems.rs`, `components.rs`),
`crates/humanity-core/src/hot_reload/data_store.rs` (`DataStore`), `crates/humanity-systems/src/`
(the systems), `src/engine/sim_boot.rs`, `src/engine/frame_sim.rs`, `src/engine/world_hold.rs`,
`src/engine/registries.rs`. **Data:** every registry under `data/` (items.csv, recipes.csv,
plants.csv, skills/skills.csv, ...), `data/performance/budget_systems.ron`.
**Related:** [frame-loop.md](frame-loop.md) (where the tick sits in the frame),
[farm-clock.md](farm-clock.md), [headless-sim-runner.md](headless-sim-runner.md),
[sim-frame-cost.md](sim-frame-cost.md), the cards [humanity-core.md](../crates/humanity-core.md)
and [humanity-systems.md](../crates/humanity-systems.md).
**Checked against the code 2026-12-11 (fact-checked):** the registries' reload; two queues filled
after their drainer (bites, quest XP: one frame late); `ConstructionSystem` is live; the stage that
ticks `NetSyncSystem`; the garden interval's limits.

## 1. What it is for

An **ECS** (entity, component, system) stores the world as **entities** (plain ids: a person, a
cow, a crop, a solar panel), each carrying **components** (plain data: a `Transform`, `Vitals`, a
`CropInstance`, a `PowerGenerator`), and runs the world's rules as **systems**, functions that visit
every entity with the components they care about. A human, a cow and a mech are the same kind of
thing with different components, which is what lets the simulation grow by adding data and
systems instead of special cases.

## 2. How it works

### The parts

- **`GameWorld`** (`ecs/mod.rs`): a struct holding one `hecs::World`. The engine keeps one, in
  `EngineState::game_world`.
- **`System`** (`ecs/systems.rs`): the trait every system implements, `Send + Sync`, with
  `name(&self) -> &str` and `tick(&mut self, world: &mut hecs::World, dt: f32, data: &DataStore)`.
  `dt` is real seconds (the game clock's speed is applied by `TimeSystem` and read from the
  DataStore by the systems that need game time).
- **`SystemRunner`** (`ecs/systems.rs`): a `Vec` of boxed systems. `register` appends one and
  interns its measurement id, `cpu.system.<slug>` (the name, lower case, without "System":
  `FarmingSystem` becomes `cpu.system.farming`); `tick` runs them **in registration order, one after
  another, on the calling thread**, and records each one's time. `count()` and `cost_ids()` list
  them.
- **`DataStore`** (`hot_reload/data_store.rs`): a map from a string key to any value
  (`Box<dyn Any + Send + Sync>`), read by type (`data.get::<ItemRegistry>("item_registry")`). Each
  key carries a change stamp that moves on every insert and remove, so a reader that keeps a derived
  copy can tell when to rebuild it.

### How a system talks to the rest

A system gets the DataStore **read-only**. Anything it must write outside the ECS world, or read
from the pages, goes through a slot inserted at boot that holds its own lock, usually a
`std::sync::Mutex<...>`:

- **requests in**: the pages set `GuiState::pending_*` fields; once a frame
  `frame_sim_requests::carry` moves each into its slot (`craft_request`, `consume_request`,
  `plant_request`, `harvest_request`, `deploy_kit_request`, `rest_request`, ...), and the owning
  system takes it in its next tick;
- **results out**: a system writes a status slot (`power_status`, `water_status`, `air_status`,
  `game_time`, `weather`, `auto_craft_status`, `player_death`) that the pages and the HUD read;
- **events between systems**: queues such as `xp_grants` (the action systems push, `SkillSystem`
  drains), `quest_events` (drained by `QuestSystem`), `damage_events` (bites and hits, drained by
  `CombatSystem`), `sfx_events` (sounds for the frame's audio stage), `GAME_EVENTS_KEY` (notices).

That is why registration order matters: the intent is that a queue is drained by a system
registered after the ones that fill it, so what is pushed this frame is handled this frame. Two
queues break it today, each landing one frame late: `AISystem` (#21, `sim_boot.rs:436`) pushes its
bites onto `damage_events` in its tick (`crates/humanity-systems/src/ai/mod.rs:170-184`) after
`CombatSystem` (#20, `:432`) has drained it (`combat/mod.rs:129-131`), so a bite resolves the next
frame; and `QuestSystem` (#24, `:448`) awards a quest's reward XP into `xp_grants`
(`quests/mod.rs:1269-1270`, `skills::award_skill_xp`) after `SkillSystem` (#23, `:445`) has drained
it, so quest XP lands the next frame.

### Registration: the 24, in tick order

`engine::sim_boot::boot` (called by `EngineState::boot`, and by the headless runners with no GPU)
makes the world, inserts the DataStore's slots and registers:

| # | System | Crate path | Why here |
|---:|---|---|---|
| 1 | `TimeSystem` | `humanity_systems::time` | The game clock everything else reads |
| 2 | `WeatherSystem` | `weather` | After time: reads the season |
| 3 | `SolarSystem` | `solar` | Scales solar generators by the time of day |
| 4 | `ElectricalSystem` | `electrical` | Sums supply and demand, sheds load |
| 5 | `PlumbingSystem` | `plumbing` | After electrical: a shed pump makes no water this tick |
| 6 | `AtmosphereSystem` | `atmosphere` | The home's sealed air, `air_status` |
| 7 | `PlayerControllerSystem` | `player` | Returns at once today (section 6) |
| 8 | `InteractionSystem` | `interaction` | Walk-up prompts |
| 9 | `SharedFarm` (ticks `FarmingSystem`) | `farming` | The farm on its own clock (below) |
| 10 | `InventorySystem` | `inventory` | Backpack transfers |
| 11 | `ContainerCompatibilitySystem` | `inventory::containers` | Wrong contents damage a vessel |
| 12 | `CraftingSystem` | `crafting` | Hand crafts and the automated machines |
| 13 | `ConstructionSystem` | `construction` | Blueprint builds |
| 14 | `ManufacturingSystem` | `manufacturing` | Production facilities (none spawned yet) |
| 15 | `FoodSystem` | `food` | Nutrition, hunger and thirst, spoilage, wounds and illness on the body |
| 16 | `DroneSystem` | `mining` | Mining drones' trips |
| 17 | `VehicleSystem` | `vehicles` | Deploying a vehicle kit |
| 18 | `LivestockSystem` | `livestock` | Farm animals |
| 19 | `AbilitySystem` | `abilities` | Ability casts and cooldowns |
| 20 | `CombatSystem` | `combat` | Damage, death, loot, corpse decay |
| 21 | `AISystem` | `ai` | Creatures' behaviour; predators hunt |
| 22 | `EconomySystem` | `economy` | Passive income into wallets |
| 23 | `SkillSystem` | `skills` | Drains this frame's `xp_grants` (except quest rewards, a frame later), applies level-ups |
| 24 | `QuestSystem` | `quests` | After the action and skill systems: sees this frame's `quest_events` |

Counted 2026-12-11: 24 `system_runner.register(` calls in `sim_boot.rs`. `crates/humanity-systems`
holds 39 `impl System` types plus the `SharedFarm` wrapper: the 24 above and the 15 deferred
(`EcologySystem`, `HydrologySystem`, `DisasterSystem`, `AgingSystem`, `AstronomySystem`,
`DockingSystem`, `CreativeArtsSystem`, `FireSystem`, `GeneticsSystem`, `GovernanceSystem`,
`GeologySystem`, `WasteSystem`, `OfflineSystem`, `OceanographySystem`, `TransportationSystem`),
each with its reason in `DEFERRED_SYSTEMS`. `NetSyncSystem` (`src/net/sync.rs`) lives on
`EngineState::net_sync` and is ticked by the copresence stage (`frame_copresence.rs`) while the
person is in the shared world.

`src/wasm_entry.rs` registers its own seven for the browser build, which nothing builds today
([kiss-pass.md](kiss-pass.md), "The `wasm` feature").

### Scheduling: once a frame, held until the person enters a world

1. Step stage 10, `frame_bridges`, runs `frame_sim::bridges_slice`: the body's environment
   published and the pages' requests carried into their slots.
2. Step stage 12, `frame_ecs`, runs `frame_sim::systems_slice`: home storage mirrored in for the
   systems to count (`stock_piles::publish_home_stock`), then `world_hold::tick`, then what the
   systems used taken back out of the containers, what machines made filed into storage, stored food
   aged, a death and its pack, a backpack's overflow returned, the systems' notices shown.
3. `world_hold::tick` calls `SystemRunner::tick(world, world_dt, data)` inside the
   `cpu.systems` timer. **`world_dt` is the frame's `dt` once the person has entered a world this
   session and is not on the character picker; before that it is 0** (BUG-253): the systems still
   answer a page's request (a transfer on the Inventory page), but nothing grows, ages or is eaten.
4. Step stage 13, `frame_settles`, applies the game rules that follow the tick and bridges the ECS
   into the pages' state.

The same two slices are what `--sim soak` and the no-GPU lib tests step (`frame_sim_tests.rs`), so
a headless run ticks the same systems in the same order.

### The farm's place

The farm is the one system that does not do a full step every frame. One `FarmingSystem` sits in
the DataStore as `farming::Shared` (an `Arc<Mutex<FarmingSystem>>`, key `farming::SHARED_KEY`); the
runner ticks it through the `SharedFarm` wrapper, so code outside the tick (the Garden page, the
plant meshes, the save) reaches the same system and brings it up to now first (`farming::settle`).
Each grow area advances once an interval, set by Settings > Gameplay "Garden updates" into the slot
`garden_update_s`. The default is 1 game second; a person can choose at most 3,600, a game hour
(`LONGEST_CHOICE_S`, the four `CHOICES` in `clock.rs`), though the slot itself takes up to 86,400
(`MAX_INTERVAL_S`). The work is time-sliced so an interval's work spreads over its frames; the air takes its own turn, never waiting longer than `AIR_MAX_S`. With the reuse
switch off, every area advances every frame. The rules, the measurements and rungs 3 and 4:
[farm-clock.md](farm-clock.md) (`crates/humanity-systems/src/farming/clock.rs`).

### The components

`crates/humanity-core/src/ecs/components.rs` (about 1,860 lines, 93 public types on 2026-12-11) is
the one file of shared component types, grouped by heading: transform and physics, rendering,
identity and stats, survival vitals and status effects, player and control, AI, interaction,
farming (the largest group: crops, soil, pests, weeds, pollination, room air), vehicles, voxels,
aging, waste, manufacturing, fire, armour and death, electrical and the home's machines, plumbing
and water, appearance and outfits, mining and asteroids, marine resources, telescopes, governance,
creative works, airlocks, cargo, autonomous agents and genetics. Many back a deferred system and
are spawned by nothing yet. Read the file for fields and units; it documents each type.

`crates/humanity-core/src/ecs/cosmos.rs` defines a hierarchical position model
(`PositionInUniverse`, `ContainerRef`, `VesselRegistry`; [cosmos-architecture.md](cosmos-architecture.md)),
but nothing outside the file uses it today: `Transform` drives everything. (The solar system's
bodies are `humanity_core::cosmos`, a different file.)

## 3. Data and modding

- **The registries** (`src/engine/registries.rs` `load_data_registries`): items.csv
  (`item_registry`), recipes.csv (`recipe_registry`), plants.csv (`plant_registry`), the status
  effects, containers, skills/skills.csv (`skill_registry`), quests, equipment.csv, creatures.csv,
  abilities.csv and more, each through `embedded_data::load_data_or_embedded`: the data folder's copy
  when this version can read all of it (so a modded file wins), else the copy built into the exe,
  with one log line saying why (BUG-163). Loaded at boot, and again when the 3D world first opens
  (`world_load::load_world`, which runs once a run: `world_loaded` is never set back). **A changed
  registry file is not read live, nor on leaving and re-entering the world: it needs a restart**:
  the hot-reload gates (`src/engine/hot_reload_gates.rs`) rebuild planets, plant visuals, the hull,
  characters, game.csv's knobs and the key files, not the DataStore's registries.
- **Systems that read their own file** at construction (`ElectricalSystem::new(&data_dir)`,
  `ManufacturingSystem::new`, `FoodSystem::new` with `food_system.ron`) read it once at boot.
- **`data/sim/step_tolerances.ron`**: how coarse a step each system stands, measured by
  `--sim ladder`, used by the soak.
- **`data/performance/budget_systems.ron`**: the Performance page's slices; the whole tick is the
  `cpu_systems` row (`cpu.systems`), each system is measured as `cpu.system.<slug>` too.

A modder adds an item, recipe, plant or creature by adding a row; a new kind of behaviour needs a
system in Rust (section 7 of this doc, below, says how).

## 4. Interfaces

- **Who calls the runner:** `engine::world_hold::tick`, from `frame_sim::systems_slice`, from the
  frame's `frame_ecs` stage and from the headless soak and tests.
- **What a system may touch:** the `hecs::World` (any query, spawn or despawn) and the DataStore
  read-only, through its slots. Never `EngineState`, the GUI or the renderer: the systems' crate
  depends only on core, ship and terrain.
- **The settings the systems read each frame** are mirrored into slots by
  `frame_sim_requests::carry`: creative mode, irrigation, the garden's levels, the farm's clock and
  the game clock.
- **Measurement:** `frame_costs::record_cpu(cpu.system.<slug>)` per system; the Performance page and
  `game_frame_costs` (the dev MCP) read them.

## 5. Rules that must stay true

- **Every `impl System` in `crates/humanity-systems/src/` is registered in `sim_boot.rs` or listed
  in `DEFERRED_SYSTEMS` with a reason**; a deferred system that gets registered leaves the list; an
  entry with no matching type fails (`tests/engine_wiring_lint.rs`). The list should shrink.
- **The core registries and `game_time` stay loaded** (`REQUIRED_RUNTIME_DATA` in the same lint).
- **The simulation's files are GPU-free** (no renderer, window, egui or `EngineState`, no
  `if headless`; `tests/sim_gpu_free_lint.rs`), and the ECS stage ticks only through
  `frame_sim::systems_slice`.
- **Determinism:** a run that sets a seed (the slot `sim_seed`, `humanity_systems::sim_seed`)
  decides the same way every time. Each system draws randomness through its own
  `sim_seed::Stream`, salted per system, never from the thread's shared generator
  (`tests/sim_random_lint.rs`, BUG-333); maths that must match across platforms goes through
  `humanity_core::det_math`. The windowed game sets no seed, so there the streams start from the
  operating system's entropy.
- **Order is meaning:** the intent is that a queue's drainer is registered after its fillers (skills
  after the action systems, quests after skills, plumbing after electrical). Two exceptions stand
  today, each one frame late: AI's bites into `damage_events` after combat drained it, and quest
  reward XP into `xp_grants` after skills drained it (section 2). Moving a registration moves
  behaviour.
- **Every reuse obeys the reuse switch**, the farm's clock included (`humanity_core::reuse`).

## 6. Limits and known gaps

- **No parallel scheduling.** Systems run one after another on the main thread; `rayon` is in the
  build but the runner does not use it.
- **No rate classes.** Every system ticks every frame (the farm aside); per-system rates are
  increment 7 of [headless-sim-runner.md](headless-sim-runner.md).
- **`PlayerControllerSystem` does nothing.** It reads a `PhysicsWorld` from the slot
  `physics_world`, which nothing inserts, and returns at its second line; the player is moved by the
  camera controller instead ([physics-and-collision.md](physics-and-collision.md)).
- **`ManufacturingSystem` is a registered no-op** until something spawns a `ProductionFacility`,
  which nothing does yet (its comment in `sim_boot.rs`). `ConstructionSystem` is live: its tick
  drains the `build_request` channel (`crates/humanity-systems/src/construction/mod.rs:798-807`,
  since v0.746), created at `sim_boot.rs:318` and filled by build mode's press
  (`src/engine/build_place.rs:165-169`) and by shared builds (`src/engine/shared_build.rs:430`).
- **Registries are not hot-reloaded** (section 3); `crates/humanity-core/src/hot_reload/mod.rs`'s
  header says "systems reload on next access", which no code does.
- **`ecs/cosmos.rs` has no users** (section 2).
- **The DataStore is stringly typed:** a wrong key or type returns `None`, and most systems treat
  `None` as "do nothing", which is why `REQUIRED_RUNTIME_DATA` exists.

## 7. What is next, and how to add a system

Written plans: [headless-sim-runner.md](headless-sim-runner.md) increment 7 (a rate per system in
`SystemRunner`, both paths) and [farm-clock.md](farm-clock.md) rungs 3 and 4 (events, then computed
when looked at); [concurrency-roadmap.md](concurrency-roadmap.md) for parallel throughput.

**Adding a system**, in the order that keeps the lints green:

1. Write it in `crates/humanity-systems/src/<name>.rs` (or a folder): a struct with
   `impl System`, a stable `name()` (its measurement id is that name in lower case with a trailing
   "System" dropped, `frame_costs::intern_id`), and its data loaded from `data/` (infinite-of-X: no
   hardcoded lists; [infinite-of-x.md](infinite-of-x.md)).
2. Give it its DataStore slots: insert them in `sim_boot::boot`, or better, a
   `pub fn register(data: &mut DataStore)` in its module called from there, as `crafting::register`
   and `mining::register` do.
3. Register it with `system_runner.register(...)` in `sim_boot::boot`, at the place in the order its
   inputs and outputs need, or add it to `DEFERRED_SYSTEMS` with a reason until its entities exist.
4. Carry a page's request into its slot in `src/engine/frame_sim_requests.rs`; show its results by
   mirroring a status slot in `frame_mirrors.rs` or `frame_settles.rs`.
5. Draw randomness through `sim_seed::Stream`; keep it GPU-free.
6. Test it: unit tests in the crate (`just test-lib --crate humanity-systems <filter>`), then a soak
   (`just sim-soak`) to see it run for game days; `just lints` runs the wiring lint.

## 8. Where to look

- `crates/humanity-core/src/ecs/mod.rs`: `GameWorld`.
- `crates/humanity-core/src/ecs/systems.rs`: `System`, `SystemRunner`, their tests.
- `crates/humanity-core/src/ecs/components.rs`: the shared components.
- `crates/humanity-core/src/hot_reload/data_store.rs`: `DataStore` and its stamps.
- `src/engine/sim_boot.rs`: the slots and the 24 registrations, in order.
- `src/engine/frame_sim.rs`, `frame_ecs.rs`, `frame_bridges.rs`, `frame_sim_requests.rs`,
  `world_hold.rs`: the tick in the frame.
- `src/engine/registries.rs`: the registries' loads.
- `crates/humanity-systems/src/farming/clock.rs`: the farm's clock.
- `crates/humanity-systems/src/sim_seed.rs`: the run's seed and the streams.
- Tests: `tests/engine_wiring_lint.rs`, `tests/sim_gpu_free_lint.rs`, `tests/sim_random_lint.rs`,
  `src/engine/frame_sim_tests.rs`, `src/engine/world_hold_tests.rs`,
  `crates/humanity-systems/src/farming/clock_tests.rs`.
