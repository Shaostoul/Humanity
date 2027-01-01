# Performance Profiling and Debug Instrumentation

**Checked against the code 2026-12-16:** the overlay keys and the camera request's fields
(`src/engine/ipc.rs`). The frame-cost tables below carry their own dates.

The permanent dev rigs for measuring the running game: overlays, the debug
file protocol, the portable probe, and the log lines that matter. Per the
forever-development rule (CLAUDE.md), none of this is launch-day fat, it is
load-bearing infrastructure. Findings from specific profiling sessions live
in dated notes (e.g. `docs/dev/performance-findings-2026-07-20.md`, written
in a parallel session as of this doc's creation).

## In-app overlays (keys in `data/keybinds.toml`, handled in `src/engine/frame_keys.rs`; checked 2026-12-16)

- The keys are rebindable in `data/keybinds.toml` (`perf_overlay`, `network_overlay`,
  `system_overlay`, `save_bookmark`); the defaults:
- **F2** - performance overlay: fps + a 120-frame frame-time ring buffer
  sparkline (the same buffer `screenshot_done.json` averages, so on-screen
  and scripted measurements agree).
- **F3** - network overlay.
- **F4** - system overlay.
- Toggle on press; they stack in the top-right corner. Diagnostics sampling
  only runs while an overlay is open.
- **F6** - saves a camera location bookmark to `debug/bookmarks.json`;
  restore via the camera protocol below (`{"bookmark":"bm-N"}`).

## The debug file protocol (poll files in `debug/` under the process CWD)

The render loop polls for request files each frame, consumes them, and
answers with a `*_done.json`. This is how AI agents and scripts see and
drive the live 3D game (2D egui pages have `just snapshots` instead).

**Only in a developer's sandbox (2026-12-12, BUG-524):** a game runs these files only when
its launcher set `HUMANITY_DEV_IPC=1` and its files are a sandbox (`portable.txt`, or a data
folder named by `HUMANITY_DATA_DIR`). Every rig (`spawnGame`) and `just launch-bg` set both; a
person's own game, the operator's included, ignores the files and says so once in game.log
(`src/engine/ipc_gate.rs`, `docs/design/dev-ipc.md`, "Who may drop files").

| Drop this | What happens | Answer |
|-----------|--------------|--------|
| `debug/screenshot_request.json` (any content, or `{"width":3840,"height":2160}` for hi-res) | Captures the current viewport to `debug/screenshot_N.png` (N monotonic per session; hi-res renders one offscreen frame, no HUD) | `debug/screenshot_done.json`: `{"ok":true,"path":...}` **plus `fps` and `frame_ms_avg`** (mean of the 120-frame ring buffer), which is what makes A/B perf measurement a file drop |
| `debug/camera_request.json` | Places the camera: `{"body":"earth","lat":...,"lon":...,"altitude_km":...}`, or `{"view":"Oahu Coast"}` (named entries in `data/scenic_views.ron`), or `{"bookmark":"bm-N"}` (F6 bookmarks), plus `{"aim":"sun"}` (or `{"aim":"<body id>"}`) to face the Sun or that body from any vantage | `debug/camera_done.json` |
| `debug/showcase_request.json` | Frames a named subject (e.g. `{"tower":"nutrition"}`) so a follow-up screenshot captures it; also drives staged time-of-day | `debug/showcase_done.json` |
| `debug/autopilot_request.json` | Drives an instance into a world with zero human input (v0.793), e.g. `{"server_url":""}` for the OFFLINE world. Guard: refuses to run against a real installed identity, run it in a portable scratch install only | `debug/autopilot_done.json` |
| `debug/screen_request.json` | Drives an in-world wall screen's page (hover / click / scroll / text / find / link / snapshot / wait_ready) through the same event API the look ray uses; see `docs/design/in-world-screens.md`, "Dev IPC" | `debug/screen_done.json` |
| `debug/ui_request.json` (2026-09-18) | Drives the MAIN egui context: `{"action":"f10"}` / `"escape"` run the F10 sidebar's key rules (the same functions the keys call), `{"action":"photo"}` opens or closes photo mode, `{"action":"click","pos":[x,y]}` / `"pointer_move"` push synthetic pointer events (window pixels; a click is move, press, release on three frames), `{"action":"find","text":"Depth dither"}` locates a drawn text on the main frame, `"state"` just reports. Optional `"flag":"<GuiState cloud_dev_* field>"` is reported before and after | `debug/ui_request_done.json`: `ok`, `cursor_free` (winit), `gui_cursor_free`, `cursor_want_free` (read this one in a background rig, where the window is never touched), `background_no_cursor`, `cloud_dev_sidebar_expanded`, `active_page`, egui's `wants_pointer_input` + `is_pointer_over_area`, `flag_before` / `flag_after`, `closed` (escape), `found` / `matches` / `rect_px` / `pos_px` (find; `pos_px` is the next `click`'s `pos`) |

All requests are consumed (deleted) whether they succeed or fail; failures
report `{"ok":false,"error":...}`.

## The portable perf probe (the A/B measurement rig, v0.891+)

Proven pattern for measuring renderer changes without touching your real
install (this rig measured the 4x draw-submission win and root-caused the
terrain flicker):

1. Copy `target/release/HumanityOS.exe` into a scratch dir with an empty
   `portable.txt` beside it (portable mode: all state lives next to the exe,
   so the throwaway identity never touches your real one).
2. Junction the repo's data + assets in (PowerShell:
   `New-Item -ItemType Junction data -Target C:\Humanity\data`, same for
   `assets`), so the probe runs the repo's current content without copying.
3. Launch it with `HUMANITY_DEV_IPC=1` in its environment (without it the game ignores
   every request file below), then drop `debug/autopilot_request.json` with `"server_url": ""`
   (offline world, no relay noise, satisfies the identity guard).
4. Stage the shot: `debug/camera_request.json` (scenic view, bookmark, or
   lat/lon + `"aim":"sun"`), optionally showcase time-of-day.
5. Drop `debug/screenshot_request.json`; read `fps` + `frame_ms_avg` from
   `debug/screenshot_done.json`, and the PNG for the visual.
6. A/B = repeat with the other exe build in a second scratch dir, same
   requests.

Probe gotchas (journaled 2026-07-19): a fresh world's clock runs ~77x so
staged lighting expires fast; local solar noon = 12 - east_longitude/15;
scene brightness follows the global game hour while the sun's screen position
is longitude-aware.

## Frame costs: the per-pass and per-stage breakdown (`frame_costs`, its GPU half `renderer::gpu_costs`)

The Performance page (Dev > Performance) and the `HUMANITY_FRAME_COSTS=1`
JSON drop (`debug/frame_costs.json`, rewritten once a second while the
process runs with that variable set) read one process-global store that
the engine writes every frame:

- **`gpu.*`**: milliseconds per render or compute pass, from wgpu
  `TIMESTAMP_QUERY`, resolved one frame late (never a GPU stall). Every pass
  opens its scope through `Renderer::pass_timer("gpu.x")` (render) or
  `compute_pass_timer` (compute); passes sharing an id in one frame are
  SUMMED, and a pass that stops running decays to zero. On an adapter with
  no timestamp queries the store falls back to CPU submission time and the
  page says so (`gpu_timing: "cpu_fallback"`); a `gpu.x` row then reads
  `cpu.x`. NOT every pass has such a twin (see "Which passes have a CPU
  twin" below): for the ones that do not, the fallback has nothing to read,
  and the Performance page says "not measurable on this adapter" on the row
  and in the footer instead of showing a 0 that would look free.
- **UI-only frames freeze BOTH columns.** While a full-screen page is open
  (the Performance page is one) the engine only clears the surface and
  draws egui. Those frames are discarded, CPU and GPU alike: the CPU
  accumulation is thrown away (`frame_costs::discard_frame`) and the GPU
  timers still claim and resolve their slots but drop the samples when they
  come back (`GpuTimers::begin_frame(.., world = false)`,
  `publish_gpu_harvest`). So the pies show your LAST RENDERED WORLD FRAME
  for as long as you look at them. Until 2026-09-18 only the CPU half was
  guarded, and the GPU column EMA'd every world pass toward zero while the
  page was open (3.9 percent of the true value after 20 frames, 0.006
  percent after 60): the Clouds, In-world screens and World surface rows
  read about zero exactly where the operator was told to read them. The
  UI-only passes (`gpu.clear`, `gpu.ui`) freeze too, on purpose: one rule
  for the column.
- **Untimed passes are counted.** The timestamp ring holds
  `MAX_TIMED_PASSES` (64) slot pairs per frame; a pass that asks for one
  after they are spent runs untimed, which on the pie looks like "free".
  Each refusal is counted per world frame and surfaced: the GPU pie's
  footer reads "N passes untimed this frame: raise MAX_TIMED_PASSES", and
  the JSON drop carries `gpu_untimed_passes`. Zero means every pass was
  timed.
- **`cpu.*`**: milliseconds per frame stage, `frame_costs::stage("cpu.x")`
  as a scope guard or `record_cpu` for an explicit span; several calls per
  frame sum.
- **`vram.*` / `ram.*`**: byte inventories, exact, sampled once a second
  while somebody is looking.
- **`counts`** (2026-12-25): how many of something the last frame did, beside what it cost: the
  things the scene pass sent and how many there were (`src/renderer/in_view.rs`), and the passes
  and submits handed in (`src/renderer/hand_in.rs`). A count is not averaged and has no row in a pie.

**Is it the sharing, or the leaving out?** The game gets a picture ready on up to five processor
cores and sends the card only what can be in view. Two switches on the Performance page undo that
for this run: "Use one core only" (`HUMANITY_ONE_CORE=1` for a rig) and "Draw what is out of view
too"; a line under them says how many things were sent. `just same-picture` draws one moment with
each way in one frame at a dozen places and holds the pictures against each other byte for byte
(about 16 minutes). How it works: [concurrency-roadmap.md](../design/concurrency-roadmap.md).

The registry that turns ids into pie slices is
`data/performance/budget_systems.ron`; an id that is not a row's source
folds into the pie's "Elsewhere" wedge. Two tests keep the join honest
(`src/gui/pages/performance.rs`): every registered source must be an id the
source tree actually records, and every id the source tree records must be
a row or be listed as remainder WITH A REASON. Add a scope, add a row (or a
reason), or the test names the orphan.

### Pass ids (as of 2026-09-18)

| id | pass | since |
|----|------|-------|
| `gpu.clear` | the UI-only frame's surface clear | |
| `gpu.stars` | the star sky (live frame and hi-res screenshot) | |
| `gpu.celestial` | terrain patches, planets, sky, one megashader | |
| `gpu.celestial_t` | the transparent celestial pass: ocean shells + water depth prepass | |
| `gpu.sky_view` | the distant-sky lookup table refresh (near an atmosphere only) | 2026-09-18 |
| `gpu.cloud_light`, `gpu.cloud_shade`, `gpu.cloud_screen`, `gpu.cloud_resolve`, `gpu.cloud_composite` | the cloud deck in frame order: the light inside the clouds, their shade on the ground, the march, its smoothing, the composite | 2026-12-22 (`gpu.cloud_shade`) |
| `gpu.shadow` | the sun shadow depth pass | |
| `gpu.scene`, `gpu.transparent`, `gpu.overlay`, `gpu.instanced` | the live frame's homestead/prop passes | |
| `gpu.screen_ui` | the in-world screens' egui-to-texture pass, one per framed screen, summed | 2026-09-18 |
| `gpu.screen_sky`, `gpu.screen_scene`, `gpu.screen_transparent`, `gpu.screen_overlay`, `gpu.screen_lines` | the camera wall's 10 Hz re-render of the world, every pass under its own key (the scene pass used to sum into `gpu.scene`, so a 17 ms re-render was invisible; the overlay and line passes summed into `gpu.overlay` / `gpu.lines` until the review the same day) | 2026-09-18 |
| `gpu.particles` | effects: particles, surfaces, beams, trails | |
| `gpu.bends` | what bends the picture; nothing while nothing does | 2026-12-22 |
| `gpu.look`, `gpu.outline` | the look on the finished picture, and the line round what can be used | 2026-12-22 |
| `gpu.particles_one` | the one effect the effects row is measuring, taken out of `gpu.particles` while it is | 2026-12-22 |
| `gpu.particles_sim` | the GPU particle compute step | 2026-09-18 |
| `gpu.godrays`, `gpu.view_distance`, `gpu.near_shade`, `gpu.near_shade_over`, `gpu.bloom` | post-process (bloom is a compute pass, 2026-12-22) | |
| `gpu.exposure` | counting the picture's light for the eyes that adapt | 2026-12-22 |
| `gpu.lit_air`, `gpu.lit_air_sums`, `gpu.lit_air_over` | light in the air: the cells, adding them up, laying them over the picture | 2026-12-23 |
| `gpu.water_pool`, `gpu.water_thrown`, `gpu.water_skin`, `gpu.water_copy`, `gpu.water_look` | a fountain: its pool's waves, its drops' flight, the skin they make together, the copies of the picture it bends, drawing it | 2026-12-24 |
| `gpu.lines`, `gpu.celestial_lines` | guide and orbit lines | |
| `gpu.ui` | the main egui pass | |

The hi-res screenshot renders its one extra view under the MAIN ids
(`gpu.stars`, `gpu.scene`...) on purpose: it is a one-off render of the
player's own view, its other passes are main-keyed already, and it decays
out of the pie within a second; keying it `screen_*` would misattribute a
screenshot to the camera wall. Which key a pass uses is the
`frame_costs::SceneView` argument of `render_scene_onto` /
`render_transparent_onto` / `render_overlay_onto` / `draw_lines_onto` (and
`SceneView::sky_ids` for the star pass); `render_view_onto` picks it from
`ViewPasses`.

### Which passes have a CPU twin (and which read zero in the fallback)

The fallback rule is "`gpu.x` reads `cpu.x`". It only helps where a `cpu.x`
stage exists. The list is `frame_costs::GPU_IDS_WITHOUT_CPU_TWIN`, kept
equal to what the source tree records by
`performance::tests::no_twin_list_matches_the_source_tree`; this table is
the same list in prose (as of 2026-09-18, after the review).

| has a `cpu.*` twin (measurable in the fallback) | NO twin (reads "not measurable on this adapter") |
|---|---|
| `gpu.stars` (`cpu.stars`, live path and screenshot) | `gpu.clear`, `gpu.ui` (submitted from the frame loop, no stage) |
| `gpu.celestial` | `gpu.celestial_t`, `gpu.sky_view` (encoded inside `render_celestial_onto`, under `cpu.celestial`) |
| `gpu.scene`, `gpu.transparent`, `gpu.overlay`, `gpu.lines` | `gpu.instanced` |
| `gpu.screen_ui`, `gpu.screen_sky`, `gpu.screen_scene`, `gpu.screen_transparent`, `gpu.screen_overlay`, `gpu.screen_lines` | `gpu.shadow` |
| `gpu.particles`, `gpu.particles_sim` | `gpu.cloud_light`, `gpu.cloud_screen`, `gpu.cloud_resolve`, `gpu.cloud_composite` (all inside `cpu.celestial`) |
| `gpu.godrays`, `gpu.near_shade`, `gpu.celestial_lines` | `gpu.view_distance`, `gpu.near_shade_over`, `gpu.bloom`, `gpu.exposure` |

So in the fallback the Clouds, Sun shadows and Interface rows are wholly
unmeasurable (the page says so on the row and names them in the footer);
World surface, Homestead + props and Post-process are partial (the hover
says how many passes read 0); In-world screens, Particles, Star field and
Orbit + guide lines are fully measurable. To move an id from the right
column to the left, give its pass a `frame_costs::stage("cpu.x")` guard
and remove it from `GPU_IDS_WITHOUT_CPU_TWIN`; the test names the drift
either way.

### CPU stages that are not passes

- **`cpu.frame_total`**: `RedrawRequested` entry to the end of the last
  submit before `present()`, world frames only. The last submit is the
  live broadcast's capture copy (`pump_live_broadcast`) when a stream is
  running, otherwise the egui pass; the screenshot captures and the weather
  upload sit inside it too. (Until the 2026-09-18 review it closed at the
  egui submit, leaving the broadcast copy outside.) UI-only frames are
  discarded at their acquire, so nothing is recorded for them.
- **`cpu.present_wait`**: around `get_current_texture` (in
  `Renderer::acquire_surface`) plus around `present()` in the frame loop,
  summed. The CPU blocked on the display: vsync and the driver's frame
  queue.
- **`cpu.fps_cap_sleep`**: the Settings frame-rate cap's deliberate sleep at
  the top of the frame. Inside `frame_total` (the timer starts at entry),
  recorded separately so it is never read as work.
- **`cpu.systems`** (the ECS tick, with `cpu.system.<slug>` per system),
  **`cpu.patch_build`**, **`cpu.near_tree_harvest`**, **`cpu.grass_harvest`**,
  **`cpu.chunk_veg_and_draws`** (a bucket that contains the two harvests;
  listed as remainder, not a row, or the harvests would count twice), the
  upload stages (`cpu.patch_upload`, `cpu.grass_upload`, `cpu.water_upload`,
  `cpu.weather_upload`, `cpu.atmo_luts`, `cpu.lights`, `cpu.light_tiles`),
  the submission twins of every pass (`cpu.scene`, `cpu.celestial`,
  `cpu.screen_ui`, `cpu.screen_scene`, `cpu.particles_sim`, ...).

### Reading the numbers

`frame_ms` is wall time between frame starts. For a world frame:

```
frame_ms  ~=  cpu.frame_total  +  cpu.present_wait(present half)  +  time outside the handler
cpu.frame_total  =  cpu.fps_cap_sleep  +  instrumented CPU stages  +  UNTIMED CPU work
```

**Both identities hold in EMA steady state only, not frame by frame.** The
CPU column's frame boundary is `Renderer::acquire_surface` (where
`frame_costs::begin_frame` folds the accumulation), but the handler starts
well before it: the cap sleep, the ECS tick, terrain builds, the harvests,
the uploads and every in-world screen stage run BEFORE acquire, while the
render-submission stages, `cpu.frame_total` and the present half of
`present_wait` are recorded AFTER it. So one published bucket holds frame
N's post-acquire stages plus frame N+1's pre-acquire stages: two half
frames, not one. While every frame costs about the same the sum is one
frame's worth and the subtraction is exact; across a transient (one spike
frame, a settings change) the parts of the spike land in two consecutive
buckets and the smoothed values disagree for the EMA's settling time
(about a second). Read the subtraction as a steady-state number, and never
from the first second after something changed. (Moving the boundary to
`RedrawRequested` entry would fix this, but the world/UI-only decision that
selects `begin_frame` vs `discard_frame` is only known at acquire; it was
left as documented.)

So **`cpu.frame_total` minus the instrumented sum** (every `cpu.*` stage
except `frame_total` itself, `present_wait`'s acquire half is inside the
total too) is the CPU work that has no stage yet: egui layout of the main
UI, input, the screens' page logic outside `run_and_render`, the ECS parts
not under `cpu.systems`, draw-list assembly. When that number is large the
frame is CPU-bound in untimed code and the next step is a stage around the
suspect; when `cpu.present_wait` is large the frame is GPU- or
display-bound and the GPU pie says which pass. Before 2026-09-18 neither
number existed, and 13 to 20 ms per frame at light vantages were
unaccounted with no way to tell the two cases apart.

**Leave `cpu.span.*` and `cpu.farm.*` out of that sum: they are not
stages.** Since 2026-10-30 (`docs/design/sim-frame-cost.md`, increment 0)
the handler is also cut into SPANS, stretches that do not overlap and
contain the stages: `frame_costs::span("cpu.span.x")` at each top-level
boundary of `RedrawRequested` closes the stretch before it, so

```
cpu.frame_total  ~=  cpu.fps_cap_sleep  +  the sum of cpu.span.*
```

and the untimed work is found by span, not guessed: a span much bigger than
the stages inside it is where the next timer goes. A frame a page covers
records no span after its acquire (`span_stop_recording`, the
`frame_total` rule). Likewise `cpu.farm.*` cut `cpu.system.farming` into
its passes (setup, commands, pollination, picking, harvest, crop_setup,
pest_tally, weeds, crops, air, apply). Neither family is a Performance-page
row: they are read from the JSON drop (`HUMANITY_FRAME_COSTS=1`) or the
MCP `game_frame_costs` tool. Nor are `cpu.garden.*` (the Inventory page's
Garden data and its section's draw, measured through the Inventory wall
screen, since a page open on the main screen pauses these numbers).

**Worst frames (2026-10-30).** Beside the averages, the JSON drop carries
`frame_ms_worst` and `cpu_worst_ms`: each id's largest single-frame value in
the last 5 to 10 s. An average hides a job that costs 17 ms once a second;
the worst does not. Read it on a quiet machine: the game runs below normal
priority, and on a busy PC the OS pauses its thread mid-span, which shows as
every span's worst jumping at once. **Since the same night each span also has
its own CPU time** (`thread_ms` and `thread_worst_ms` in the drop: the thread's
cycles from Windows' `QueryThreadCycleTime`, turned into milliseconds at the
thread's own learned rate): a pause or a wait shows as clock time without
CPU time, so a span's CPU-time worst is the code's own spike, busy PC or not.

**What a picture usually costs (2026-12-25): the one to read with a rig.** `frame_ms` and every average beside it follow the last six
or seven pictures, and a rig reads them in the moment its screenshot is saved, so that one slow picture is in them: Main Street
read 53.6 ms where it took about 41. The drop's `usual` holds the same ids over the last 120 pictures, averaged without the slowest and
the fastest tenth: `frame_ms`, `cpu_ms`, `thread_ms`, `gpu_ms`, how many `pictures` it is over, `frame_ms_one_in_twenty_over`, and
`frame_ms_longest`, the single freeze somebody feels. Leave 6 s
after a change before reading it, or pictures from before the change are among them. A script reads it through
`scripts/lib/usual-costs.js`, which puts it where the averages were.

**Who held a slow picture up (2026-12-25).** Each of the `spikes` also says `own_ms`, what the main thread itself worked in it, and how much
of all cores' time was in use meanwhile, by anything (`pc_busy`) and by the game (`game_busy`), 0 to 1. A picture of 240 ms with 50 of its
own waited. With `pc_busy` near 1 and little of it the game's, other programs held the cores; with idle cores it was the graphics driver, the
card or the disk. Windows counts by its clock tick, up to 16 ms, so read this for freezes, not for a picture 5 ms over.
(`crates/humanity-core/src/frame_costs/held_up.rs`) Of the 32 slow pictures kept, up to 16 are freezes, at least twice as long as
their average, and small ones never push those out.

**The reuse switch (2026-10-30, CLAUDE.md's reuse rule).** Dev > Performance,
"Turn off all reuse" (`HUMANITY_NO_REUSE=1` for a rig): every in-memory reuse
(the time-sliced Garden rows, the draw lists' memory, the request watcher,
and since 2026-10-31 the remembered sizes that let a page skip laying out
what is off screen, `gui/widgets/offscreen.rs`, first used by the Inventory
page's Garden groups) works everything out again every frame. When a bug might be stale data, turn
it on: if the bug goes away, reuse is the cause.

The `gpu.*` sum against `frame_ms` works the same way on the GPU side: the
difference is the GPU's idle time plus passes nobody has scoped. As of
2026-09-18 every pass the frame submits has a scope except the live
broadcast copy (`stream_capture.rs`) and the one-time billboard bake.

## Log-line telemetry

Logs land in `%APPDATA%/HumanityOS/logs/game.log` (portable: `logs/` next to
the exe). The panic hook always writes the cause to game.log/game-crash.log, read
them FIRST on any boot failure. The launch before this one is `game.prev.log`
beside them (each start moves game.log there first, `src/log_files.rs`).

- **`[ChunkDiag]`** (`src/engine/frame_sky_body.rs`) - the terrain streaming heartbeat: draw
  count, max depth, budget saturation, build requests, cache size, resident
  tiles, altitude, refused-split telemetry, hot counters
  (vis-empty/budget/missing/split), max leaf error, and a depth histogram.
  This line is how the patch-cache thrash and the split/collapse oscillation
  were proven; watch it whenever touching terrain LOD.
- **`[Godray]`** - 1 Hz sun-NDC diagnostic for the god-ray pass.
- **`Planet chunks '<body>': build budget saturated (N requested, M per
  frame)`** - at most every 300 frames while more patches are requested than
  the live per-frame build budget (the `terrain_builds_per_frame` setting,
  clamped to 1..64; before 2026-09-18 the line printed the retired
  `PATCH_BUILDS_PER_FRAME` constant, 24, whatever the setting was).
- **`[NearTree] recompute (<reason>)`** - DEBUG level since 2026-09-18 (it
  was an info line firing every frame while parked). The reason is one of
  `moved`, `depth changed`, `density changed`, with the before/after values
  and the seconds since the last harvest (`src/engine/frame_near_trees.rs`); the gate is
  `humanity_terrain::near_tree_gate` (movement eager, the two change terms limited to
  one harvest per 0.25 s). If a parked camera still logs this several times
  a second, the reason says which input is oscillating.
- Boot cost: `debug/boot_timing.json` records startup phase timings (the
  parallel PSO compile work was measured from it).

## Where the frame budget goes (shape as of v0.901)

Rough guide for where to look first, from the 2026-07-18/19 marathon:

- **Draw submission** used to dominate at high patch counts until the v0.891
  4x batching win; regressions here show as frame_ms rising with draw count
  in ChunkDiag.
- **Terrain patch builds** are background-threaded but the cache must be big
  enough (the 256 MB cache at 6144-leaf budgets caused permanent
  build/evict/rebuild waves; now 1.5 GB + never-evict-recent).
- **The megashader PSO compiles** (~10 s each on the dev GPU) are BOOT cost,
  compiled in parallel; they do not affect steady-state frames but explain
  slow first launches.
- Full-screen passes (bloom, near shade, god rays, clouds High) scale with
  resolution; the cloud quality setting (`Settings > Graphics`) is the big
  fragment-cost lever.
- When in doubt: two screenshot drops (feature on/off via its Settings
  toggle) give you frame_ms_avg deltas in under a minute.

## Ground rules

- Measure on the RELEASE exe (`cargo build --features native --release`);
  debug builds lie.
- Never re-run a battery that already passed on unchanged code; never assess
  a perf change without an A/B pair from the same rig.
- Keep every new diagnostic behind this protocol pattern (request file in,
  done file out) so agents can use it; document it here when you add one.
