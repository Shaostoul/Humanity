# The frame loop: how the app starts, and what one frame does, stage by stage

**Status (2026-12-11):** built. The frame was one long function in `src/lib.rs` until the
file-size split (step 1, 2026-11-14) cut it into one file per stage, `src/engine/frame_<stage>.rs`;
the headless sim runner's increments 1 to 4 (2026-11-15) then split the start-up into a part that
needs no GPU (`EngineState::boot`, `engine/sim_boot.rs`) and moved every stage that moves the world
into one function, `engine/frame_step.rs`, that a run with no window takes too. Increment 5
(2026-11-20) gave the rigs' verbs one table for both. Planned: increments 6 to 9 of
[headless-sim-runner.md](headless-sim-runner.md) (the planet's ground owned by the simulation,
rate classes, replay parity, copresence headless).
**Code:** `src/main.rs`, `src/program.rs`, `src/lib.rs` (`mod native_app`: `App`, its `ApplicationHandler`),
`src/engine/engine_boot.rs`, `src/engine/sim_boot.rs`, `src/engine/frame_step.rs`,
`src/engine/frame_*.rs`, `src/engine/state.rs` (`EngineState`). **Data:** none of its own.
**Related:** [ecs-and-systems.md](ecs-and-systems.md) (what the systems' stage runs),
[headless-sim-runner.md](headless-sim-runner.md) (why the step is split from the drawing),
[crate-split.md](crate-split.md) ("The file-size split"), [sim-frame-cost.md](sim-frame-cost.md)
(what each stage costs), [dev-ipc.md](dev-ipc.md), the engine's card
[humanity-engine.md](../crates/humanity-engine.md).

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Checked against the code 2026-12-11 (fact-checked):** what stages 10 and 11 do (the dev tools are
`frame_bridges`'); the step's three counted GPU uses; how the timing spans are named; the dev IPC in
stage 31; the hot-reload gates' files.

## 1. What it is for

A game engine is a loop: read input, move the world one step, draw it, repeat. This document is the
map of that loop in HumanityOS: where the app starts, which file runs at which point of a frame,
and the rules that keep the part that moves the world (the **step**) separate from the part that
draws it (the **view**), so the same step can run with no window and no GPU, faster than real time.

The words used below: **winit** is the library that opens the window and delivers its events;
**wgpu** is the GPU library the renderer draws with; **egui** is the library the app's pages are
drawn with; **ECS** (entity, component, system) is how the world's things and rules are stored and
run ([ecs-and-systems.md](ecs-and-systems.md)).

## 2. How it works

### Start-up, in order

1. **`src/program.rs` `main`** (called by `src/main.rs`, or in the Windows release by the small program that
   starts first, [updater.md](updater.md)) reads the command line. `--sim soak|ladder|walk|verbs` runs a headless
   simulation and exits (`engine::sim_soak::cli_main`); `--gen-release-key`, `--sign-release`,
   `--hold-release` and `--sign-file` are the operator's signing tools; `--restore-backup`,
   `--backup-drill` and `--check-db` are the relay's backup tools; `--headless` runs only the relay
   server (`relay::run_relay` on a tokio runtime, no window). Otherwise the desktop app starts:
   `find_newer_exe` may hand off to a newer local `v<version>_HumanityOS.exe` whose signature
   checks out (never in a rig or a portable copy), then `engine::boot_ledger::EngineBoot::start`
   and `humanity_engine::run()`.
2. **`src/lib.rs` `native_app::run`** calls `init_logging` (game.log, the run before it as
   game.prev.log, game-crash.log, the panic hook, the play journal: `src/log_files.rs` `init` since 2026-12-15) and starts winit's event loop
   (`engine::event_loop::event_loop`, which adds its wake-up and, on Windows, the other-program close
   hook). A phone enters through
   `run_android` instead (`src/android.rs`).
3. **`App::resumed`** (lib.rs, the first call; later calls are a phone returning to the screen,
   `engine::app_lifecycle::resumed`): an update's staged files are put in place
   (`updater::desktop::commit_at_start`), `storage::extract_data_if_needed` writes the data folder
   on a first run, and the window is created **hidden** (`engine::launch_focus` decides whether it
   may take focus; `engine::low_impact::window` makes a rig's window small). Then config.json is
   read (`AppConfig::load_if_exists`), `engine::world_prep::init` decides when the 3D world will be
   built, and `engine::renderer_slot::RendererSlot::new_native` opens the GPU device and surface (if
   no adapter can draw at all, `engine::no_gpu::stop` says so in words). egui's context, window
   state and painter are made, and `engine::splash::show_window` draws the splash and only then
   shows the window (BUG-029: Windows fills an undrawn window with white).
4. **`EngineState::boot`** (`src/engine/engine_boot.rs`) builds everything the app keeps between
   frames, with `Some(gpu)` from the window or `None` from a headless run: the camera, the hot-reload
   watcher (`HotReloadCoordinator`), **the simulation** (`engine::sim_boot::boot`: the ECS world, the
   DataStore's slots, the systems in tick order, the live save, the fresh player), the fonts, the
   keys, the catalogs, the data registries (`engine::registries::load_data_registries`), the config
   applied to the pages' state, the save's progress (`sim_boot::apply_home_save`) and, when
   `BootOptions::services` is set (the windowed app only), the outside services: audio, the weather
   feed, the updater's check, a configured host node.
5. **The 3D world is not built yet.** The desktop starts pages-first: the world's renderer is built
   when Play is pressed (the default) or gradually beside the pages, as Settings > Graphics says
   (`engine/world_prep.rs`, `engine/renderer_slot.rs`). Entering a world runs
   `engine::world_load::load_world`, which builds the home's simulation with no GPU
   (`engine::world_sim::build`) and its meshes with one.

### The events

`App` implements winit's `ApplicationHandler` (lib.rs):

- **`window_event`**: `app_lifecycle::skip_event` first, then every event goes to egui first (but
  Tab while in the world, which is the game's key). `KeyboardInput` goes to `frame_keys::run`,
  `MouseInput` and `MouseWheel` to `frame_mouse::button` and `::wheel`, `CloseRequested` to
  `quit::save_before_exit` and exit (the close button always quits the game since base service piece
  1e, 2026-12-15), and
  **`RedrawRequested` runs one frame** (below).
- **`device_event`**: raw mouse motion turns the camera when `input::mouse_look_allowed` says so.
- **`about_to_wait`**: a phone's ended activity saves and exits; otherwise
  `event_loop::about_to_wait` asks for the next frame at once on a desktop (on a phone only when
  something changed, `engine/redraw.rs`), or, while a phone's window is hidden, pumps the network a
  few times a second and draws nothing.

### One frame

The `RedrawRequested` arm (lib.rs, from line 1146 on 2026-12-11) does nothing while the window is
hidden (a phone in the background). Otherwise it makes the frame's hand-off values (`frame_vars::FrameVars`), then
calls the stages below in this order. The first stage, `frame_clock`, turns the wall clock into the
frame's clock (`state.clock`, a `frame_sim::FrameClock`: `dt` capped at 0.1 s so a hitch cannot
spiral, `clock_dt` uncapped, `raw_dt` for the counters only, and `sim_epoch_s`, the real date the Sun,
the Moon and the planets are placed by: read here once a frame and nowhere else in the engine since
2026-12-22, so a rig can hold it at a day with showcase `sky_date`). Then `frame_step::run` runs the
simulation's step, whole. Everything after it draws the result or brings input for the next step.

**The stage table.** One row per entry of `STAGES` in
[`tests/frame_split_lint.rs`](../../tests/frame_split_lint.rs), in the same order, which is the
order the frame calls them. Kind: **Step** moves the world (run once, before anything else, the
same in a headless run); **Input** brings input to the next step (it may write simulation state, as
a click does); **View** draws and may only read simulation state.

| # | Stage (`src/engine/<name>.rs`) | Kind | Called from | What it does |
|---:|---|---|---|---|
| 1 | `frame_clock` | Step | lib.rs | The frame-rate cap's sleep, then the frame's clock advanced once |
| 2 | `frame_station` | Step | frame_step.rs | The orbital station's orbit and attitude on the game clock, and the ride that carries the player and the home |
| 3 | `frame_move_setup` | Step | frame_step.rs | Hot reload's rebuild gates (`hot_reload_gates::poll_and_apply`), speed multipliers, carried load, dev fly |
| 4 | `frame_walk_aboard` | Step | frame_step.rs | The elevators' tick, then first-person movement aboard (footing, ladders, the body moved) |
| 5 | `frame_probe_hold` | Step | frame_step.rs | A rig's camera park held over the movement integrator |
| 6 | `frame_house_power` | Step | frame_step.rs | Switched-on lights drawing their wattage through one power consumer; the dev FTL flight |
| 7 | `frame_planet_walk` | Step | frame_step.rs | The planet frame lock and the walk on a turning planet (`engine/frame_lock.rs`) |
| 8 | `frame_collide_drive` | Step | frame_step.rs | Wall and door collision ([physics-and-collision.md](physics-and-collision.md)), driving a vehicle |
| 9 | `frame_look_env` | Step | frame_step.rs | The camera kept in the ship's own coordinates, and the walk-up targets (animals, crew, doors and their panels) the prompts show |
| 10 | `frame_bridges` | Step | frame_step.rs | Built beds and chests, the own front door's quest glue, the death pack's prompt, a hard landing handed to the body (`falls::player_landed`), then `frame_sim::bridges_slice` (the body's environment, the survival context, the drone's panel, the pages' requests carried into the systems' channels by `frame_sim_requests::carry`, the quests' reports), the Planet Tuner's readout, then the dev teleport and surface landing, dev spawns and despawns and the Dev page's creature count |
| 11 | `frame_bridges_npc` | Step | frame_step.rs | Only the walk-up creature editor (with its despawn) and the NPC dialogue card's upkeep |
| 12 | `frame_ecs` | Step | frame_step.rs | `frame_sim::systems_slice`: every registered system ticked once ([ecs-and-systems.md](ecs-and-systems.md)) |
| 13 | `frame_settles` | Step | frame_step.rs | The game rules after the tick: collect, melee, loot, build, trade, equip, respawn; then what you are guided to (`engine/guide.rs`) |
| 14 | `doors` (`doors::tick`) | Step | frame_step.rs | Each door eased toward open or shut by who is near it |
| 15 | `frame_particles` | View | lib.rs | Ambient particles: leaves, dust, dive bubbles |
| 16 | `frame_copresence` | Input | lib.rs | The shared world: other players' updates applied (`net_sync`), our position sent |
| 17 | `frame_save_editor` | Input | lib.rs | The showroom and the construction editor's edits, undo, the cursor's grab |
| 18 | `frame_lists_home` | View | lib.rs | The home's draw lists (opaque, glass, placeholders) |
| 19 | `frame_build_ghosts` | View | lib.rs | Build mode's placement ghost and wall-drawing preview |
| 20 | `frame_build_gizmos` | View | lib.rs | Light markers and range rings, door-mouth handles |
| 21 | `frame_build_helpers` | View | lib.rs | Bounds boxes, the build avatar, opening gizmos |
| 22 | `frame_people` | View | lib.rs | Other players' bodies, the showroom ground, the solar-system hologram, planet pins |
| 23 | `frame_sky` | View | lib.rs | The solar system: each body (`frame_sky_body`, which pushes `frame_shells`, `frame_water` and `frame_near_trees`), orbit lines (`frame_sky_orbits`), the sun's light and shadows (`frame_sky_light`) |
| 24 | `frame_hud_voice` | View | lib.rs | The FPS counter and F2 frame-time ring, push-to-talk keys, the updater's results |
| 25 | `frame_mirrors` | View | lib.rs | The inventory, skills and quests mirrored to the pages |
| 26 | `frame_mirrors_world` | View | lib.rs | The Garden data, asteroids and drones mirrored to the pages |
| 27 | `frame_lists_world` | View | lib.rs | Vehicles, the barn's visible storage, game time and weather for the view |
| 28 | `frame_env_publish` | View | lib.rs | The ocean's upkeep and the environment published to the renderer and pages |
| 29 | `frame_cards` | Input | lib.rs | The machine cards' buttons, the home power readout |
| 30 | `frame_dev_ipc` | Input | lib.rs | The dev autopilot, the dev MCP's frame tick, the dev IPC's requests ([dev-ipc.md](dev-ipc.md)), shader hot reload, bookmarks |
| 31 | `frame_load_screens` | View | lib.rs | The network pump (`frame_net::pump`), world loading, the in-world screens, whether the 3D scene draws this frame |
| 32 | `frame_world_passes` | View | lib.rs | The swap-chain image acquired and the 3D passes recorded (stars, sky, scene, water, shadows), or only a clear under a page |
| 33 | `frame_ui_run` | Input | lib.rs | One egui pass over every page and overlay; the pages set the requests the next step carries |
| 34 | `redraw` (`redraw::after_ui`) | View | lib.rs | When the next frame is wanted (a phone draws on change), the frame count |
| 35 | `frame_audio` | View | lib.rs | The music, footsteps, queued sounds, the UI click ([audio-engine.md](audio-engine.md)) |
| 36 | `frame_ui_paint` | View | lib.rs | egui's shapes tessellated and painted over the frame |
| 37 | `frame_tail` | Input | lib.rs | Screenshots, the movie and broadcast copies, present, the draw lists handed back, settings applied when they changed |
| 38 | `quit` (`quit::save_before_exit`) | Input | lib.rs | Only when the GPU was lost: the world saved, then exit |
| 39 | `ipc` (`ipc::poll_showcase_request`) | Input | lib.rs | The rigs' verbs, every frame, presented or not |
| 40 | `world_prep` (`world_prep::note_frame_end`) | Input | lib.rs | The frame's end for the page frames' timing; the module also opens the world when Play waited for it |

Stages 33 to 37 run only when stage 32 got a surface image; on a surface error they are skipped for
that frame (a lost surface is resized first), and stages 38 to 40 still run. `frame_keys.rs` and `frame_mouse.rs` are not frame stages: they handle their window
events as they arrive, between frames, and the movement keys they set are read by the next step.

**Files that look like stages but are not:** `frame_step.rs` (the step's list), `frame_vars.rs`
(`FrameVars`, the values one stage hands a later one in the same frame), `frame_prelude.rs` (the
names every stage imports), `frame_sim.rs` (`FrameClock`, `bridges_slice`, `systems_slice`),
`frame_sim_requests.rs`, `frame_lock.rs`, `frame_net.rs`, `frame_ws_poll.rs` (the relay's message
pump), `frame_ws_poll_offers.rs`, and the helpers of stage 23 named in its row.

### The two drivers of one step

The step is one function, `frame_step::run(state, f)`. Two drivers call it:

- **the windowed frame** above, after `frame_clock` reads the wall clock;
- **a headless run**: `--sim walk` (`engine/sim_walk.rs`) and `--sim verbs` (`engine/sim_verbs.rs`)
  boot the engine with `EngineState::boot(opts, None)` and advance `state.clock` by their script.

`--sim soak` and `--sim ladder` (`engine/sim_soak.rs`, through `engine/sim_home.rs`) go one level
lower: they hold no `EngineState` at all and call `frame_sim::bridges_slice` and `systems_slice`
directly, as the lib tests in `frame_sim_tests.rs` do. `just sim-soak` runs a 7-day soak.

## 3. Data and modding

The loop has no data file of its own. What it reads each frame comes from other systems' files:
the frame-rate caps from Settings (config.json), the hot-reload gates in stage 3 from the files
they watch (`data/planets/*.ron`, `data/plants_visual.ron`,
`data/gui/navigation.json`, `data/social/sites.json`, `data/game.csv`, `data/characters/`, the key
files; `src/engine/hot_reload_gates.rs` is the list, [hot-reload.md](hot-reload.md) the table). A modder changes what the loop does by
changing those files; changing the order of stages is a code change under the rules in section 5.

## 4. Interfaces

- **`EngineState`** (`src/engine/state.rs`): everything kept between frames. `gpu: Option<Gpu>`
  holds the window, the renderer and egui's painter; a view stage reaches them through the
  `gpu!(state)` macro (lib.rs), which panics with no GPU. The step never uses `gpu!`; its only GPU
  uses are the three counted `STEP_READS` exceptions in `frame_planet_walk.rs` (`state.gpu.as_mut()`
  at `:279` and `:942`, both writing the renderer's sky fill scale, and a read of the sea's crest
  height at `:623`), each taken only when a GPU is there.
  `game_world`, `system_runner` and `data_store` are the simulation; `clock` is the step's time.
- **`FrameVars`** (`src/engine/frame_vars.rs`): one frame's hand-offs (the frame's timestamps, the
  camera before movement, the draw lists, whether a page covers the world). Never kept past the
  frame: the draw lists go back to `EngineState::draw_bufs` in `frame_tail` for reuse.
- **Timing:** most stages open a named span (`humanity_core::frame_costs::span("cpu.span.<short
  name>")`), some open several, and a stage with none is timed under the span still open before it
  (`span` closes the open span as it opens the next). The names do not always follow the stage's:
  `frame_build_gizmos` opens `lists_fixtures`, `frame_build_helpers` `lists_people`, `frame_sky`
  `lists_sky`; `frame_load_screens` opens three (`network`, `load`, `screens`) and `frame_move_setup`
  two (`hot_reload`, `move_setup`); `frame_clock` opens `cpu.span.station` (`frame_clock.rs:42`), which
  covers the station stage after it. `frame_station`, `frame_bridges_npc`, `frame_build_ghosts`,
  `frame_people`, `doors`, `redraw`, `quit`, `ipc` and `world_prep` open none. `cpu.frame_total` runs
  from the arm's entry. The Performance page and the F2 overlay read them
  ([performance-profiling.md](../dev/performance-profiling.md)).
- **Outside callers:** the dev IPC and the dev MCP are polled inside stages 30, 31 (a screen
  request advanced and completed, `ipc::advance_screen_request` and `complete_screen_request`,
  `frame_load_screens.rs:97` and `:117`), 37 and 39 ([dev-ipc.md](dev-ipc.md)); a phone's hidden tick (`engine/event_loop.rs`) calls
  `frame_net::pump` and the queued sounds without a frame.

## 5. Rules that must stay true

- **The stage table above must stay in step with `STAGES` in `tests/frame_split_lint.rs`, in the
  same order.** `STAGES` is written in the order the frame calls the stages: lib.rs's
  `RedrawRequested` arm, with `frame_step::run`'s call replaced by the stages it calls, in
  frame_step.rs's order. The lint checks that every stage the frame calls is in `STAGES` with a kind,
  that every entry is still called, that each step stage runs exactly once, and that all of them run
  before the first stage that is not the step's. **It does not check the order of `STAGES` itself**,
  so whoever adds, moves or removes a stage updates `STAGES` in call order and this table with it.
- **The step reads no view state** (the renderer, the window, egui, particles, the drawn ground,
  the wall clock): the same lint, with today's exceptions counted exactly in `STEP_READS` (six, all
  in stages 7, 10 and 12, all removed by increment 6). A count may only go down.
- **The view writes no simulation state** (the ECS world, the DataStore, the systems, the camera's
  position): the same lint. A game rule belongs in the step (`frame_settles.rs`), a page's request in
  `frame_sim_requests.rs`.
- **One step, two drivers:** `sim_walk.rs` and `sim_verbs.rs` step only through `frame_step::run`
  and boot only through `EngineState::boot` (`the_headless_walk_takes_the_windowed_frames_step`);
  the verbs run through one table (`engine/verbs.rs`) on both transports
  (`the_verbs_two_transports_run_one_table_one_release_and_one_recorder`).
- **The simulation's files name no GPU, window, egui or `EngineState`**, and no `if headless`
  (`tests/sim_gpu_free_lint.rs`).
- **New frame work goes in its stage's file**, never back into lib.rs; lib.rs's line budget is
  held by `tests/file_size_ratchet.rs` (CLAUDE.md, Architecture).
- **Every reuse kept across frames obeys the "turn off all reuse" switch** (`humanity_core::reuse`,
  `tests/reuse_switch_lint.rs`), the draw lists included.
- **Renderer, pipeline or bind-group changes are proven by booting and entering the world**
  (`just verify-runtime`; [renderer.md](../ai/renderer.md)).

## 6. Limits and known gaps

- **The step still reads the drawn ground** where it walks on a planet and for the body's
  environment (`STEP_READS`); a headless run aboard does not need it, a headless run on a planet is
  increment 6's.
- **The lint sees the stage files only**, not their helpers in other files (`frame_sky_body.rs`, the
  step's `frame_lock.rs`); the `gpu: Option<Gpu>` split makes the compiler catch a GPU touch in
  simulation code wherever it hides.
- **One thread.** The whole frame runs on the main thread; the frame-rate cap is a
  `std::thread::sleep`, about 1.5 ms coarse on Windows. Background work (the world's renderer build,
  the music build, shader compiles) runs on worker threads and is installed by a stage.
- **Every system ticks every frame** (except the farm, on its own clock): rate classes per system
  are increment 7 of the runner.
- **A hitch slows the simulation:** `dt` is capped at 0.1 s, so a 300 ms frame advances the world
  100 ms.
- **The stage list in [crate-split.md](crate-split.md) is the order the stages were cut in**, not
  the order they run in; this table and `STAGES` are the run order.

## 7. What is next

Written plans: [headless-sim-runner.md](headless-sim-runner.md) section 5: finish increment 5
(verify-falls aboard headless), then 6 (the planet's ground owned by the simulation, which empties
`STEP_READS`), 7 (rate classes in `SystemRunner`), 8 (replay parity and a fuzzer), 9 (copresence
headless). [crate-split.md](crate-split.md), "Order of work": rung 3 cuts the relay, the net and the
renderer into crates, rung 4 the GUI, leaving the engine (this loop) on top.

*Suggestion (not a written plan):* generate this table from `STAGES` and `frame_step.rs` with a
script, so it cannot drift, and add an order check to the lint.

## 8. Where to look

- `src/program.rs`: the command line and the modes.
- `src/lib.rs`: `native_app` (`App`, `resumed`, `window_event`, `device_event`, `about_to_wait`).
- `src/engine/engine_boot.rs`: `EngineState::boot`, `BootOptions`.
- `src/engine/sim_boot.rs`: the simulation built with no GPU.
- `src/engine/frame_step.rs`: the step's stage list.
- `src/engine/frame_*.rs`: the stages (table above).
- `src/engine/frame_sim.rs`: `FrameClock`, the two slices.
- `src/engine/state.rs`: `EngineState`, `Gpu`.
- `src/engine/world_prep.rs`, `renderer_slot.rs`: when the 3D world is built.
- `src/engine/event_loop.rs`, `app_lifecycle.rs`, `redraw.rs`, `no_gpu.rs`, `splash.rs`,
  `launch_focus.rs`, `low_impact.rs`, `quit.rs`: the app's life around the frame.
- Tests: `tests/frame_split_lint.rs`, `tests/sim_gpu_free_lint.rs`, `tests/engine_wiring_lint.rs`,
  `tests/file_size_ratchet.rs`, `src/engine/frame_sim_tests.rs`, `src/engine/world_sim_tests.rs`.
