# World load sequence: from the app's start and the Play press to the first drawn frame of the world

**Status (2026-12-11):** Built. Pages-first start with the world prepared off the frame (2026-11-20,
[platforms.md](platforms.md) rung A1); the home's simulation built without the GPU at world entry
(headless sim runner increment 1, 2026-11-15, [headless-sim-runner.md](headless-sim-runner.md)); the
home on the save's own plot (ship homes increments 1b, 2 and 6,
[ship-homes-and-logistics.md](ship-homes-and-logistics.md)); the world held still until the person
enters it (BUG-253, 2026-11-06). The world is loaded once per run: there is no unload.
**Code:** `src/engine/engine_boot.rs`, `sim_boot.rs`, `world_prep.rs`, `frame_load_screens.rs`,
`world_load.rs`, `world_sim.rs`, `home_plot.rs`, `save_slot.rs`, `own_home.rs`, `home_spawn.rs`,
`home_meshes.rs`, `frame_station.rs`; `src/engine/renderer_slot.rs`, `src/renderer/world_build.rs`;
`src/gui/pages/avatar.rs`, `src/gui/history.rs`, `src/gui/world_entry.rs`.
**Data:** `data/homes/starts.ron`, `data/ship/` (the generated ship), `data/homes/<kind>.ron`,
`data/machines/<household>.ron`, `data/stations/home.ron`, `data/planets/<id>.ron`, the star catalog.
**Related:** [home-and-ship-structure.md](home-and-ship-structure.md),
[world-frames-and-coordinates.md](world-frames-and-coordinates.md), [platforms.md](platforms.md),
[characters-and-servers.md](characters-and-servers.md), [docs/ai/game-boots.md](../ai/game-boots.md).

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Checked against the code 2026-12-11 (fact-checked):** the load stage is 31; which stages wait for
`world_prep::drawn`; the headless runners' own `load_world` calls; what `game_join` carries (no ship
id); the 2 ms share is measured, not enforced; the registries are not read again on re-entry; room
lights and door panels; the podium's first choice; the planet prebuild is CPU work; the home design
rule.

## 1. What it is for

Entering the world turns a running app (pages, chat, the character's save already loaded) into a 3D
world with the player standing in their home. It has two halves that run at different times: the
**preparation** (the world's renderer and the star sky, which are GPU work, and the planet surfaces,
which are CPU work on files), done on worker threads while the pages keep drawing; and the **load** (the ship assembled with this
player's home on its plot, its machines, rooms, colliders, the station's orbit), which runs once, on
the main thread, the frame the world is entered. Knowing which half a step is in tells you where a
slow entry or a failed one comes from.

## 2. How it works

### 2.1 At the app's start (before any Play)

`lib.rs` `resumed` builds the window and the pages' GPU, then `EngineState::boot`
(`engine_boot.rs`):

1. `sim_boot::boot` builds the ECS world, the data store, every system in tick order, picks the live
   save (`save_slot::boot`: your own home, `saves/offline_home.json`, or this server's save, made fresh
   when there is none), spawns the fresh player with the start's kit, the asteroids, and the home's
   power entities without meshes so the Home page shows live power before any world exists.
2. `sim_boot::seed_home_storage`, `load_data_registries` (items, recipes, plants and the rest, eagerly,
   so the pages work without the world), `sim_boot::starter_vehicles` (a brand-new home's vehicles,
   waiting to be parked: there is no ship yet).
3. `sim_boot::apply_home_save`: the save's world is put on the ECS (or only the character, under
   "Start every session from the default home"), the character's own home adopted
   (`own_home::adopt_saved_home`), and the time-away catch-up run. The world is **held**
   (`save_load::hold_world`): its systems take what a page asks but no time passes and nothing it says
   is shown until the person enters (`src/gui/world_entry.rs`).
4. `world_prep::at_boot`: only when the person chose "at start, before the pages".

### 2.2 Preparing the world (workers)

Settings > Graphics > "Prepare the 3D world" (`world_prep::Choice`, read at start) decides when:
**only when I press Play** (the default), **in the background after start** (one second after the
first page frame, below normal priority, paced) or **at start, before the pages** (the old order).
Dev switches: `HUMANITY_WORLD_PREP=background|on_play|at_start`, `HUMANITY_PAGES_FIRST=1|0`.
`world_prep::start` begins three jobs:

- the world's renderer, built on a worker thread from the device and a copy of the surface's
  configuration (`Renderer::build_world_detached`, `world_build::Worker`), through its steps
  (`world_build::Step`: targets, effects, shaders, pipelines, buffers, clouds, ground, sky);
- the star sky, on a thread named `star-sky` (`StarCatalog::load`, `StarRenderer::new`);
- the planet surfaces, on a thread named `planet-defs` (`net_route::bake_planet_defs`: every
  `data/planets/<id>.ron`, its elevation and colour grids, its baked texture).

Each frame `world_prep::frame` spends its share of the frame (meant to stay under 2 ms,
`ON_FRAME_BUDGET`; nothing enforces it: `frame` measures the share and logs the worst against the
budget, and `just verify-phone-start` judges it) looking whether they are done (`peek` re-wraps a finished result for `load_world`) and, once, installing the renderer
(`renderer_slot::poll_world`, which hands it the window's surface). Ready means the renderer installed
and both prebuilds reported. The rules are in [platforms.md](platforms.md) ("The desktop starts
pages-first too"), the measurements and the causes of slow page frames in
[its build record](../history/2026-11-platforms.md).

### 2.3 Pressing Play

1. **Play** opens the Avatar page; it never enters by itself (2026-11-11, `src/gui/pages/avatar.rs`).
2. **Enter the world** (or the Characters card) calls `play::enter_world`: it restores the last
   character and world (`apply_last_pairing`, which asks for that character's save to be loaded) or,
   with none recorded, asks for the character picker (`launcher_open_select`), then
   `GuiState::enter_world` sets the page to none (on a phone it opens the Avatar page instead, which says
   why there is no 3D world).
3. Next frame, `frame_load_screens::run` (stage 31 of the frame, `lib.rs:1183`; the table in
   [frame-loop.md](frame-loop.md)) sees no page and no world, and asks
   `world_prep::ready_to_enter`. **Not ready:** `hold_entry` starts the preparation flat out (or ends its
   politeness), puts the page back, and shows the card "Preparing the 3D world", "Step n of 10:
   <step in words>" (`world_prep::view`, `draw`; the words are `world_prep.*` in `data/i18n/en.json`)
   with a bar and "Stay on the pages". When the last job reports, `world_prep::frame` logs "opening the
   world N ms after Play was pressed" and calls `enter_world` again. **Ready:** `load_world` runs now.
   (`ready_to_enter` also says yes when there is no GPU, `world_prep.rs:182`, but that branch is not
   reached in practice: a headless run never takes this drawing stage, which would panic at its
   `gpu!(state)`, and the headless runners call `load_world` themselves, section 4.)

### 2.4 `load_world` (main thread, one frame)

`world_load::load_world` logs "Loading 3D world..." and:

1. `renderer.ensure_world`: a no-op once prepared; otherwise builds (or waits for) the renderer now.
2. Clears any join refusal and `home_arrived_on`, so the next relay welcome is an arrival.
3. **The simulation**, `world_sim::build` (no GPU, shared with tests and the headless runner):
   - `home_plot::assemble_for_boot` reads the ship file and builds the live save's home on its plot
     (`save_slot::home_for`: the save's remembered plot when it is on this same ship, else the default
     plot of the start's kind). The design is one rule, not a chain of fallbacks: the character's own
     design when it is of the start's kind and goes on the plot, outside the Dev mode; otherwise
     `data/homes/<kind>.ron` in the Dev mode or for your own home, and the design built into the app
     for a server's save (`save_slot::assemble_start`, `design_of`, `save_slot.rs:653-657`,
     `:691-708`). Logged as "load_world: a <start> home on plot Some(..)". The rules are in
     [home-and-ship-structure.md](home-and-ship-structure.md).
   - the meshes and rooms as data (`ShipStructure::generate_meshes`), the build editor pointed at the
     home zone, the save's frame published and the save's built pieces carried to this plot
     (`publish_home_frame_on`, `carry_loaded_save_home`, the vehicles on its berth with them), then a
     brand-new home's starter vehicles parked at its berth on its street (`sim_boot::park_arrivals`,
     BUG-578);
   - the walk and sight colliders (`ship_wall_segments`, `ship_sight_segments`), the room box, the air
     spaces and the ship's "aboard" box (`survival_env::ship_spaces`);
   - **where the player arrives**: the home's authored `spawn` (facing yaw -90 degrees, chosen for the
     homestead's east door); else the spawn room (the largest); else beside the hologram room;
   - **the machines**: the household's layout (`own_home::machines_for_world`: the save's own
     machines outside the Dev mode, else `data/machines/<household>.ron`), the old machine entities
     despawned and their levels kept, each machine placed at zone-local metres and spawned as a live
     ECS entity with its power and water islands (`home_spawn::spawn_home_machine_entity`), the feed
     taps to the ship's bus, the levels and the person's machine settings put back; the herd, the
     wilds and the home's sealed air space, each only when the start carries it
     (`data/homes/starts.ron` `home_content`, `own_air`).
4. **The drawing**, each step skipped and named in `gpu_dirty` when there is no GPU
   (`world_load::drawing`): the home's meshes uploaded (`apply_homestead_meshes`), room light probes,
   the hull; the machines' bodies, screens and mirrors, decorations, grow plots and pipes; the
   hologram. Two steps between them run with or without a GPU: the room lights
   (`world_load.rs:185-193`, `home_lights`) and the door panels (`rebuild_door_panels`, `:263`), which
   are simulation state that the doors stage eases open and shut.
5. **The sky**: the star sky received from its prebuild (`recv` blocks at most for whatever is left of
   it) or built now on a later entry; the planets' material; the planet surfaces installed from their
   prebuild, or baked here if the prebuild thread died or a hot reload made it stale.
6. **The station**: `data/stations/home.ron` (`station::load_all`, `home`), the orbit propagated at
   time zero, its attitude, `ship_world_pos` set to it, and the longitude the home hangs over stored
   for the farm and the clock. Logged as "station: UHS Mothership on a N km orbit of earth, ...".
7. The Sun's placeholder position, the bodies' materials, the orbit paths ("Map-sync: cached N FPS
   orbit paths"), the data registries read a second time (`load_data_registries`, after the read at
   start), which picks up an edit saved before the first entry. `load_world` runs at the first world
   entry only (`world_loaded` is never set back), so leaving and re-entering reads nothing again: a
   later edit needs a restart (section 7).
8. The avatar's podium in the room with the id `respawner`, else the room whose actions open the
   wardrobe, else appearance, else the spawn room (`world_load.rs:496-515`); the showroom's
   backdrops; the camera put in first person at the arrival point.
9. `world_loaded = true`, `station_spawn_snap = true`, "3D world loaded in N ms", and the boot
   timer's summary (`debug/boot_timing.json`).

### 2.5 The frames after

- The stages that fill the world's draw lists run before the load stage (`frame_load_screens`) in the
  frame, and draw nothing until the world is loaded (`world_prep::drawn`): `frame_particles`,
  `frame_lists_home`, `frame_build_ghosts`, `frame_build_gizmos`, `frame_build_helpers`,
  `frame_people`, `frame_sky`, `frame_lists_world` and `frame_env_publish` (their order is the stage
  table in [frame-loop.md](frame-loop.md)). So **the first frame with the world in its draw lists is
  the one after `load_world`**.
- That frame's step snaps the ship frame onto the station (`frame_station`, `station_spawn_snap`), so the
  player rides it from the first drawn frame.
- In the same stage, right after `load_world`: with `launcher_open_select` set, the character picker
  opens over the loaded world as its stage (`open_showroom(0)`), and the world stays held while it is
  open; a save the picker, the last pairing or a snapshot restore asked for is put on the running world
  (`save_slot::apply_pending_load`).
- The garden's plants are built on a worker and uploaded under a frame budget, and the planet's
  surface patches refine per frame under a build budget (`humanity-terrain/src/planet_chunks.rs`), so
  plants and fine terrain fill in over the first frames.
- On the first entry ever, the controls hint is queued and saved.

### 2.6 Joining a shared world

The game joins a relay only once the world is loaded with its own ship, the player is aboard, the live
save is that server's, and the server has not refused it (`home_plot::join_step`). Besides the
player's name and look (`player_name`, `appearance`, `character_mode`, built in
`frame_copresence.rs`), the `game_join` carries the ship's hash (`ship_hash`), the home's door (`home_spawn`) and the start (`start`), added
by `home_plot::add_join_fields` (`home_plot.rs:633-643`), and, for a respawning player, where they ask
to wake (`wake`, `wake::add_to_join`); no ship id is sent. The relay reads them as
`JoinHome { ship_hash, door, start, wake }` (`src/relay/handlers/game_state.rs:606-619`) and gives a plot
(`src/relay/handlers/game_state.rs` `assign_home`). Its `game_welcome` is planned by
`home_plot::plan_welcome`: **Stay** (the home is already on that plot), **Move** (reassemble on the plot
named, rebuild through the editor's path, carry what the home holds, restart undo), **Guest** (no plot:
the home is put away and the Commons is the Respawn point) or **Refuse** (another ship's hash, or a home
that cannot stand there). The plot is written into the save at once (`save_slot::set_ship_place`), so
the next load builds the home there and a returning player's welcome only confirms it.

## 3. Data and modding

| File | Used at | Notes |
|---|---|---|
| `data/homes/starts.ron` | world entry and the relay | a start's `design`, `plot_kind`, `households`, `kit`, `opening`, `own_air`, `home_content` |
| `data/ship/`, `data/homes/<kind>.ron` | world entry | read each world entry (the ship generated from `data/ship/` each time); no file watch (see [home-and-ship-structure.md](home-and-ship-structure.md)) |
| `data/machines/<household>.ron` | world entry | the household's machines, zone-local offsets |
| `data/stations/home.ron` | world entry | the orbit; see [world-frames-and-coordinates.md](world-frames-and-coordinates.md) |
| `data/planets/<id>.ron` | the preparation; hot reload | a save while the game runs re-reads them and drops a stale prebuild |
| `data/entities/decorations.ron`, `livestock.ron` | world entry | only for a start that carries them |
| the star catalog | the preparation | tier from Settings, `HUMANITY_STAR_TIER` overrides it |

Because the world loads once a run, an edit to the ship or a home design in a text editor shows at the
next start; the in-app build editor's edits are live. What reloads live across the game:
[hot-reload.md](hot-reload.md).

## 4. Interfaces

- **Calls in:** `frame_load_screens::run` (the windowed app's caller of `load_world`; the headless
  runners call `world_load::load_world` directly after `EngineState::boot(.., None)`, at
  `src/engine/sim_walk.rs:294` and `src/engine/sim_verbs.rs:94`), `world_prep::frame`,
  `ready_to_enter`, `after_first_frame`, `at_boot`; `play::enter_world`; the dev autopilot's entry,
  which answers once the world has loaded (`world_prep::WorldPrep::autopilot_done`, `engine/ipc.rs`).
- **State:** `EngineState::world_loaded`, `world_prep`, `star_preload_rx`, `planet_defs_preload_rx`,
  `gpu_dirty`, `station_spawn_snap`, `boot_plot`, `fps_spawn`; `GuiState.shell.active_page`,
  `launcher_open_select`, `ship_structure`, `home_machines`, `construction_save_note`.
- **Settings:** Settings > Graphics > "Prepare the 3D world"; environment `HUMANITY_WORLD_PREP`,
  `HUMANITY_PAGES_FIRST`, `HUMANITY_STAR_TIER`.
- **Messages:** `game_join` (the player's name and look, then `ship_hash`, `home_spawn`, `start` and,
  when respawning, `wake`; no ship id), `game_welcome`.

## 5. Rules that must stay true

- `world_sim.rs` and `sim_boot.rs` name no GPU, window or egui type and not `EngineState`, so the
  windowed game, the tests and the headless runner build one simulation (`tests/sim_gpu_free_lint.rs`).
- The preparation's on-frame share stays under 2 ms; `just verify-phone-start` judges it and the page
  frames' gaps ([platforms.md](platforms.md)).
- Nothing of a world runs or speaks before the person enters it (`src/gui/world_entry.rs`).
- The join waits for the loaded world and its ship (`join_step`), and a world with no ship of its own
  says so instead of joining (`JoinStep::RefuseOwnShip`).
- Re-entering never duplicates machines: the old `HomeMachine` entities are despawned first, and their
  levels carried (`world_sim::build`).
- A renderer, pipeline or bind-group change is verified by booting the release exe and entering the
  world (`just verify-runtime`), because world entry is where lazily built GPU state first runs
  (CLAUDE.md, Known gotchas).

## 6. Where it can fail, and what the log says

The log is `%APPDATA%/HumanityOS/logs/game.log` (the previous run's is `game.prev.log`; a panic also
writes `game-crash.log`).

| Failure | What happens | Log line |
|---|---|---|
| The ship file does not parse or is invalid | moved aside as `ship_structure.invalid-<time>.ron`; the world loads the old Fibonacci layout and says why in an error toast and on the build editor's page: the file, its line, the parser's words, and for a field this version does not know that an update will fix it (`home_reload::tell_ship_not_assembled`, 2026-12-19); the join is refused with a line under the HUD | "QUARANTINED to ...", "load_world: the ship did not assemble (...); the legacy default home is showing instead" |
| The save's home cannot be built on its plot | the default plot's home of the ship file instead | "load_world: the save's <start> home was not built (...); the default plot's home instead" |
| A home design does not parse | moved aside; the built-in copy loads | "QUARANTINED to ..." |
| No station file | the built-in orbit (`default_home`) | "stations: no ... directory, using the default" |
| The star sky cannot be built | no star sky | "[Boot] star sky prebuilt in background: N ms (unavailable)" |
| The planet prebuild thread dies | baked on the main thread in `load_world` | the panic, then the bake |
| The world-build thread dies | see section 7 | "[WorldPrep] the world-build thread died (see the panic above); ..." |
| A relay's ship differs | the game refuses to join with one sentence under the HUD | the co-presence lines in `home_plot.rs` |

Useful timing lines: `[WorldPrep] the 3D world is ready: N ms after the window opened`, `[WorldPrep]
opening the world N ms after Play was pressed`, "3D world loaded in N ms", and `debug/boot_timing.json`.
Measured 2026-11-20 on the operator's PC (default start): Play to the world ready 8,765 ms, to the world
loaded 10,403 ms; with the background choice Play loaded the prepared world in 1,147 ms
([the platforms record](../history/2026-11-platforms.md)).

## 7. Limits and known gaps

- **A dead world-build worker may leave Play waiting.** Read from the code, not reproduced: when the
  worker dies, `renderer_slot::poll_world` drops it and says the world "is built when it is next
  needed", but `world_prep` counts the world ready only once the renderer is built, and
  `world_prep::start` does nothing once a preparation has started, so `ready_to_enter` keeps returning
  false and `load_world` (whose `ensure_world` would build it) is never reached. The card would show
  "getting started" with no end.
- **`load_world` is one long main-thread frame.** There is no card for it: the window shows the last page
  frame until it finishes. Its cost is "what loading your home costs" (`world_prep.rs`), logged per run.
- **No unload.** Switching character or server rebuilds the home in the running world
  (`save_slot::build_home`); `world_loaded` is never set back, so the station's orbit, the planets' look
  and the star tier chosen at entry stay until the next start (the star tier "applies next world entry",
  which in practice is the next run).
- **`data/world/spawn.ron` is unused** (see [world-frames-and-coordinates.md](world-frames-and-coordinates.md)).

## 8. What is next

Written plans: relay-held saves and per-server characters beyond the first slice
([characters-and-servers.md](characters-and-servers.md)); the phone's world, which rung A1 leaves out
([platforms.md](platforms.md)); the headless runner's later increments
([headless-sim-runner.md](headless-sim-runner.md)). Suggestions (this writer's): restart the world-build
worker when it dies, and show the progress card during `load_world` on a slow machine.

## 9. Where to look

- `src/engine/world_prep.rs`: when the world is prepared, the progress card, the frame's share.
- `src/engine/renderer_slot.rs`, `src/renderer/world_build.rs`: the renderer built off the frame.
- `src/engine/frame_load_screens.rs`: the load stage; `src/engine/world_load.rs`: `load_world`.
- `src/engine/world_sim.rs`: the home's simulation at entry; `src/engine/sim_boot.rs`,
  `engine_boot.rs`: the app's start.
- `src/engine/home_plot.rs` (`assemble_for_boot`, the join gate, the welcome), `save_slot.rs`
  (`home_for`, `build_home`, `apply_pending_load`), `own_home.rs`, `home_spawn.rs`.
- `src/gui/pages/avatar.rs`, `src/gui/history.rs` (`enter_world`), `src/gui/world_entry.rs` (the hold).
- Tests: `src/engine/world_load_tests.rs`, `world_sim_tests.rs`, `world_hold_tests.rs`,
  `save_slot_tests.rs`, `save_slot_home_tests.rs`, the tests in `world_prep.rs`, and
  `src/engine/crossing_tests/title_first_session.rs`; in a booted game `just verify-runtime` and
  `just verify-phone-start`.
