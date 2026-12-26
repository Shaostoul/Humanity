# Clouds: the volumetric cloud deck as it runs today

**Status (2026-12-11):** built and shipping at "High" by default. A per-pixel volumetric march through
a physical cloud slab (Earth 1 to 12 km), carved from noise volumes baked at startup, drawn at
reduced resolution and accumulated over frames, then composited over the scene with its own depth
test. Milestones: the first painted shell deck (clouds increment 1, field-tested 2026-07-11), the
raymarch (v0.815), the volumetric High tier, the physical slab (v0.1156), temporal accumulation
(after the v0.1158 physical-medium rewrite), the march/resolve split (environment program 12e), ONE
renderer at every altitude (v0.1250; the direction-indexed "octa" map retired, its texture deleted by
v0.1260), the sun-shadow cache (v0.1286, on by default), footprint-widened edges (v0.1326, BUG-079
partly fixed) and weather as a positioned region (v0.1329, BUG-080 fixed in v0.1330). Built but OFF:
the far rung (a prefiltered cloud profile for orbit; dev knob 0). Since 2026-12-26 the heaped clouds of High and
Ultra are made bodies with a march of their own (section 2.1), and from 170 km on nothing is marched. Planned: environment
program increments 13, 17 and 18.
**Code:** `src/renderer/clouds.rs`, `cloud_temporal.rs`, `cloud_resolve.rs`, `cloud_composite.rs`,
`cloud_noise.rs`, `cloud_bodies.rs`, `cloud_reference.rs`, `env_regions.rs`; the shaders
`assets/shaders/pbr/40-clouds.wgsl`, `41-cloud-bodies.wgsl`, `45-cloud-temporal.wgsl`,
`assets/shaders/cloud_resolve.wgsl`, `cloud_composite.wgsl`; the frame stage
`src/engine/frame_shells.rs`, with `frame_lock.rs` and `frame_lists_world.rs`; the live map
`src/net/live_weather.rs`; the F10 panel `src/gui/pages/cloud_dev.rs`.
**Data:** `data/planets/*.ron` (`cloud_coverage`, `cloud_base_km`, `cloud_top_km`),
`data/environment/region_kinds.ron`, `data/weather/events.ron`, `data/clouds/archetypes.ron` (see
section 3: the renderer does not read it).
**Related:** [environment-program.md](environment-program.md), [clouds-depth.md](clouds-depth.md),
[cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md), [cloud-far-rung.md](cloud-far-rung.md),
[environment-fields.md](environment-fields.md), [weather-spatial-extent.md](weather-spatial-extent.md),
[renderer.md](../ai/renderer.md), [the renderer crate card](../crates/humanity-renderer.md).

This document is the map. Four older documents hold the depth on their parts:

- [environment-program.md](environment-program.md): the plan of record (2026-08-20) for clouds,
  water and atmosphere, 18 increments plus 12d/12e/12w. Read it for WHY the architecture is what it
  is; it has no status roll-up for increments 13 to 18.
- [clouds-depth.md](clouds-depth.md): the 2026-08-17 diagnosis that the deck read flat because of
  its geometry, not its texture resolution, and the phase log (v0.1156 to v0.1165) that moved the
  slab to real altitudes and real extinction.
- [cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md): the contract of record for the sun-shadow
  cache (v0.1286): two nested 3D windows of baked sun optical depth around the camera's ground point.
- [cloud-far-rung.md](cloud-far-rung.md): contract v2 (2026-09-05) for the far rung, a planet-fixed
  cloud profile that prefilters the constructed bodies for orbit views. Built, still off pending its
  gates.

## 1. What it is for

A real sky from the ground, from an aircraft and from orbit, with no seam between them and no hand
painting: cloud families that look different (cirrus streaks, cumulus towers, stratus sheets), lit by
the real sun position, placed either procedurally or from today's real satellite cloud map, with the
in-game weather putting a storm where the storm is. The hard part is cost: a physically dense cloud
needs many samples per pixel, and from orbit one pixel covers hundreds of metres of cloud edge. Most of
the machinery below exists to get a converged, stable picture without paying for it every frame.

## 2. How it works

### 2.1 The model: a slab, a field, seven families

- **The slab.** Clouds live between `cloud_base_km` and `cloud_top_km` above a planet's sea-level
  sphere (Earth 1.0 and 12.0; defaults scale Earth's 0.4 and 12 km by the planet's radius,
  `PlanetDef::cloud_slab_scales`). A translucent icosphere shell (subdivision level 5) is drawn just
  above the slab top (`slab_rt + 0.0006` radii); it only supplies rays. The march itself is bounded by
  the slab, not by the shell.
- **The coverage field.** Where clouds are is a weather field: either the procedural five-octave field
  or the live satellite map (section 2.5), warped by synoptic storms and jet shear
  (`cloud_synoptic_warp`). All of it drifts as one, 8 m/s at the equator (`cloud_place_ang`): the clouds,
  their families, their inner grain and their shadows on far ground (2026-12-26; before, each had a
  wind of its own, and hours of play tore them apart). After the storms and the jet, a flow of four
  curls, coarse to fine, draws the pattern out into bands and winds their ends in (`cloud_flow`); a step
  along a curl neither bunches nor thins, so the amount of cloud stays.
- **From far away.** From 170 km on most clouds are smaller than a pixel or two, and nothing is marched: the
  cover is worked out for one place a ray, how thick it is and how high its top stands, and lit as the
  thin sheet it is (`42-cloud-far.wgsl`). Grain down to a pixel follows the same flow, streaked in high
  thin cloud, broken in low cloud. Between 170 and 50 km the march takes over by degrees. Every
  quality uses it, and so do Low and planets smaller than 160 px at any distance. The clouds' shadows
  on far ground read the same cover, moved aside by the slant of the Sun.
- **Seven families, blended.** A low-frequency type field picks the family at each place. Seven
  overlapping weights (cirrus, altocumulus, cumulus, cumulonimbus, stratus, nimbostratus,
  stratocumulus; `clouds::cloud_regime_weights`, `clouds.rs:570`) blend per-family tables
  (`CloudRegime`, `:520`): height band, opacity, coverage bias, edge fray, stretch, filaments, tint,
  physical extinction per km (cumulus 45, cirrus 1.2), base undulation
  and top. The tables are code, mirrored byte for byte between `clouds.rs` and `40-clouds.wgsl`.
- **The body.** At Medium, and for the thin high families at every quality, a cloud's shape is carved out of two noise volumes baked at startup by
  `cloud_noise.rs`: SHAPE 384 cubed (Perlin-Worley plus Worley octaves) and DETAIL 256 cubed
  (Worley erosion plus a ridged filament channel), tiling on every axis, with variance-renormalized
  mips, about 320 MiB of video memory. They are generated each run from integer hashes, identical on
  every machine, never stored on disk.
- **Heaped clouds are bodies made ahead** (High and Ultra, `41-cloud-bodies.wgsl`; until 2026-12-26 Ultra alone): cumulus, towering
  cumulus, stratocumulus and storm clouds, each from our own simulation of rising damp air (`tools/cloud-bodies`, `data/clouds/`), with a
  skin of billows that get finer as you come near. They stand in cells of two sizes, the big ones 2.7 times as wide, in rows with whole
  numbers of cells round the planet, so nothing leans or splits at the date line. Which cells hold one follows the same shape volume
  Medium's clouds are carved from (`cv2_cover`): they stand in clumps with open sea between, the biggest in the middle, small ones at the rim.
  Under a closing sky they turn into stratocumulus that lies over one another (`cv2_closing`).
- **Their march** (`cloud_made_march`): a stretch of the ray gathers the at most five clouds it can meet, once, from the cells round its
  middle; more than five end the stretch where the sixth begins. It steps to each one's box in one go, by its depth beside it, and never
  finer than half a picture point or a sixtieth of its width; 44 steps at most. Ultra: twice as many steps, half as long, four toward the
  Sun for two. Where a ray meets another family the noise march takes over.
- **Light.** A per-sample sun optical depth (a geometric ladder of taps toward the sun, or one tap
  into the sun-shadow cache), a dual-lobe Henyey-Greenstein phase (forward g 0.80), a multiple
  scattering floor and Beer-powder edges; aerial perspective is applied at the cloud's first-hit
  distance inside the march.

### 2.2 The quality ladder

`settings.cloud_quality` (`"low"`, `"medium"`, `"high"` default, `"ultra"`) becomes `params.y` of the
cloud material through `clouds::quality_param` (`clouds.rs:247`); an unknown string reads as High.

| Tier | What draws |
|---|---|
| Low (0) | `cloud_layer_flat`: one field sample per shell fragment, a painted deck. Never temporal. |
| Medium (1) | its own 10-sample march on the shell (`cloud_layer_march`) when the screen march is not armed; when it is armed, the same screen march as High (section 6) |
| High (2) | made bodies for the heaped families, with a march of their own (`cloud_are_made`, `cloud_made_march`); the noise march for the thin ones |
| Ultra (3) | the same, twice as fine (`cloud_made_finer`) |

### 2.3 One frame of clouds

**The frame stage** (`src/engine/frame_shells.rs`, `push_planet_shells` at `:150`), called from
`frame_sky_body.rs:1754` for every cloud-bearing body at least 8 px across:

1. Find or make the body's cloud material (type 15) for this quality, and write this frame's values
   into it every frame: event tint, effective coverage (the planet's `cloud_coverage` plus the
   weather-event boost, or a dev pin), the noise seed (`terrain_seed % 1024`), and `params2` = slab
   base, slab top, radius in km, and the placement pin plus the temporal flag.
2. Upload this body's environment regions: one weather system anchored where it appeared, and the
   auroral ovals (`env_regions::push_weather_region`, `push_auroral_ovals`).
3. Decide whether the screen march is armed: `temporal = quality > Low && px >= 160`
   (`frame_shells.rs:502`). Below 160 px the shell fragment marches directly.
4. Keep the slab regime and the map anchor (section 2.4), and compute the reprojection inputs in f64:
   the camera's planet-local delta and the spin-aware motion split (`CloudResolveMotion`), cast to
   f32 only as small deltas (the v0.1238 lesson: never subtract planet-scale positions in f32).
5. Feed the far rung's planner (`cloud_profile_plan`; with the knob off its atlas is never allocated)
   and, when armed, the sun-shadow cache's planner (`cloud_light_plan`).
6. Stash the composite's frame and push the shell objects into the transparent celestial list (dome
   then deck from inside the atmosphere, deck then dome from outside).

**The renderer** (`src/renderer/celestial.rs`, inside `render_celestial_onto`), when armed and once
the screen-march pipeline has finished compiling in the background:

1. Far-rung profile bake passes (only with the knob on; `gpu.cloud_profile`).
2. **Cloud Light Bake Pass** (`gpu.cloud_light`): refreshes one eighth of the sun-shadow atlas slices,
   or all of them after a re-anchor.
3. **Cloud Shade** (`gpu.cloud_shade`, `cloud_shade.rs`, `fs_cloud_shade` in `45-cloud-temporal.wgsl`):
   the map of what the clouds do to the light on the land to 48 km round the camera, 256 x 256: the shadow
   along four of the Sun's rays a texel (`shade_ray`, 2026-12-26; near Earth 1.0 ms at Ultra, 1.6 at High on an
   RTX 4070), the light from overhead from the atlas of step 2; copied beside the sky's picture for every surface to read (2026-12-22).
4. **Cloud March Pass** (`gpu.cloud_screen`): `fs_cloud_screen` (`45-cloud-temporal.wgsl:147`) marches
   every pixel of a reduced-resolution grid (the divisor `cloud_res_div`: 4 = quarter, the default,
   2 = half, 1 = full), writing premultiplied colour and the first-hit distance.
5. **Resolve** (`gpu.cloud_resolve`, `cloud_resolve.wgsl`): reprojects the history by the first-hit
   distance and the motion split, clips it to the current neighbourhood's range (variance clipping),
   and blends deep into an accumulation pair at twice the march resolution. Content the current frame
   cannot corroborate dies in one frame; corroborated content converges over many.
6. **Composite** (`gpu.cloud_composite`, `cloud_composite.wgsl`): a fullscreen pass that draws the
   accumulated clouds over the finished celestial image with its own per-pixel test against the scene
   depth, so terrain hides exactly the cloud behind it. Its rays take off the frame's sub-pixel shift, since
   the depth was drawn with it (BUG-703). It always draws after the atmosphere dome
   (`atmo_over` is pinned false, `frame_shells.rs:1267`, with the measured reason in the comment
   above it). The shell fragment discards while the composite is active.

Elsewhere the same clouds are read on the CPU: `frame_lock::sun_cloud_alpha` samples the field where
the camera-to-sun ray crosses the shell to dim the sun disc, its glare and the god rays (Earth only).
The shade on the ground, the sea and everything on them is the map of step 3 (2026-12-22). Land past its
reach, seen from high up, still reads the coverage field straight down, as all textured ground did before
(v0.898, fed by `cloud_ground_params`).

### 2.4 Three things the code calls a "regime"

1. **Cloud families** (`CloudRegime`): the seven blended families of section 2.1.
2. **Near and far rendering.** Environment program 12d split the sky into a FAR regime (the octa map,
   a cache indexed by direction) and a NEAR regime (the per-pixel screen march), crossfaded over
   1000 to 1600 px (12g). A direction cache could not survive camera translation, and after fifteen
   releases of artifacts v0.1250 made the screen march the only renderer at every altitude:
   `near_mix` is 1.0 whenever the march is armed (`frame_shells.rs:580`). The `[CloudRegime]` log line
   (1 Hz) still prints `px`, `mix`, altitude, coverage and the slab.
3. **Above, inside or below the slab** (`cloud_map_regime`, `frame_shells.rs:684-701`): chosen from the
   camera's radius with hysteresis bands (2.5 km at the top, half the base altitude at the bottom), it
   sets the map anchor and extent: the nadir and the visible disc from above, the whole sphere inside,
   the sky down to 25 degrees below the horizon from underneath. Re-anchoring is counted
   (`cloud_map_reanchors`). This came from the octa map's era; see section 6.

### 2.5 The weather that drives them

- **The planet** gives the base coverage and the slab (`data/planets/earth.ron`: coverage 0.42, base
  1.0 km, top 12.0 km). A planet without `cloud_coverage` has no deck (Mars).
- **Live Earth weather** (Settings "Live weather", OFF by default since 2026-08-24): a background
  thread fetches NASA GIBS's MODIS Terra Cloud Fraction map (1440 x 720) every 30 minutes, decodes it
  to an RG8 grid of fraction and validity, and the shader uses it for placement where it is valid,
  procedural elsewhere (`src/net/live_weather.rs`). With it off, placement is fully procedural at
  every altitude (pin 1.0), so the sky is one coherent pattern from orbit to the ground.
- **The in-game weather** (`humanity_systems::weather::Weather`): its condition maps to a region kind
  (`storm`, `rain`, `snow`, `cloudy`, `fog`, `sandstorm`), placed as an environment REGION anchored
  where the condition began and moved only when the condition changes. The shader weights each region
  by distance from the ground point a ray is heading for, raising coverage (`g_env_cover`) and pulling
  placement toward the procedural field (`g_env_place`). Nothing reads camera altitude: descending
  changes nothing (BUG-080). Detail: [environment-fields.md](environment-fields.md).
- **Weather events** (`data/weather/events.ron`): an active event's `cloud` block adds coverage and a
  tint, eased over about 10 s (`frame_lists_world.rs`).
- **Wind advection** (`clouds::advance_cloud_advect`): the surface wind times 2.5 rotates the map
  lookup so masses drift at weather-dependent speed; when a fresh live map lands the accumulated angle
  eases back over 45 s instead of snapping.

### 2.6 Reuse across frames, and the reuse switch

Every piece of cloud data kept across frames obeys `humanity_core::reuse::enabled()` (the Dev page's
"turn off all reuse" switch, `HUMANITY_NO_REUSE=1` for rigs):

| Kept across frames | With the switch off | Where |
|---|---|---|
| The resolve's accumulated history | dropped every frame: the raw jittered march | `cloud_resolve::drops_history` |
| The sun-shadow atlas (rolling eighths, anchor hysteresis) | re-anchored and baked whole every frame (3.0 ms became 24.0 ms of `gpu.cloud_light`, 2026-11-13) | `CloudLightState::plan` |
| The far rung's profile (takes 8 frames to 60 s to build) | steps aside: the knob runs as off | `cloud_fr_knob_with_reuse` |

Not reuse that can go stale: the noise volumes (a pure function of the code, built once per run), the
shell mesh (a pure function of its subdivision level), the per-body material (rewritten every frame).
The live weather map's last good copy on disk is a different case (section 6).

### 2.7 The per-frame budget

The Settings rows for "Cloud layer" and "Cloud quality" print the live cost from the four pass timers
(`gpu.cloud_light`, `gpu.cloud_screen`, `gpu.cloud_resolve`, `gpu.cloud_composite`;
`data/gui/graphics_settings.ron`). Dated readings on the operator's RTX 4070: at 873 km, `gpu.cloud_screen`
High 7.11 ms at half resolution and 1.84 ms at quarter, Ultra 10.95 and 3.13 ms (2026-09-05,
cloud-far-rung.md baseline); a rolling sun-cache refresh 3.0 ms (2026-11-13). The environment
program's per-vantage frame budgets on that card are 55 ms flight, 66 ms Ultra, 40 ms blue marble.
The march resolution is the largest single lever: half resolution costs about four times quarter.

Since 2026-12-26 (RTX 4070, 2560 x 1387, `gpu.cloud_screen` in ms; the version of that morning in brackets): among a clump from 6 km up High 15
(18), Ultra 26; from the sea under it 15 (10) and 28; closed stratocumulus from below 15 to 24 (11) and 51; 40 km up 4; 150 km up 9;
from 200 km on 1.5 to 2 (10 at 300 km). Before that day Ultra took 74 to 132 in and round large clouds.

## 3. Data and modding

- **`data/planets/<id>.ron`**: `cloud_coverage` (0 to 1, `None` = no deck), `cloud_base_km`,
  `cloud_top_km` (km above the sea-level sphere; the top is held at least 0.5 km above the base).
  Reloads live: the planet files are watched, and the cloud material and slab are rewritten every
  frame. The Planet Tuner page has a "Cloud deck" toggle.
- **`data/environment/region_kinds.ron`**: per kind, `id`, `kind`, `default_radius_km`, `softness`,
  `band` and four `params`; for band-0 (cloud slab) kinds, `params[0]` is the coverage floor at full
  intensity and `params[1]` the placement pull. Loaded at startup through the shared registry loader
  (disk first, the built-in copy otherwise): restart to apply.
- **`data/weather/lightning.ron`**: which storms flash and how ([lightning.md](lightning.md)).
- **`data/weather/events.ron`**: each event's `cloud: (coverage_boost, tint)`. Loaded at startup.
- **`data/clouds/archetypes.ron`**: the four constructed genera (humilis, congestus, stratocumulus,
  cumulonimbus): width, aspect, lobe count, size exponent, base flatness, crown bias, blend. **Only the
  CPU unit tests read it.** The shader's copy is the hardcoded arrays in `cv2_arch`
  (`41-cloud-bodies.wgsl:329`), whose comment says it "Mirrors data/clouds/archetypes.ron"; no test
  holds the two together, and the lobe counts already differ. Editing the file does not change the sky.
- **Not data:** the seven family tables, the step law, the phase constants. They are code in
  `40-clouds.wgsl` with Rust mirrors, and the shader files hot-reload from disk, so a developer can
  tune them live.

## 4. Interfaces

- **Settings** (`src/config.rs`): `planet_clouds` (on), `cloud_quality` ("high"), `live_weather`
  (off), `cloud_res_div` (4; set on the F10 panel and persisted).
- **The F10 cloud dev panel** (`src/gui/pages/cloud_dev.rs`): every bisect toggle the showcase IPC can
  pin (sun cache on/off, far-rung knob and level, march resolution, component bisects), as buttons.
- **Dev IPC:** the showcase pins `cloud_cover` and `cloud_type` (coverage and family overrides) and
  `cloud_profile` (the far-rung knob), and the profile dump (`debug/cloud_profile_dump_request.json`);
  see `src/engine/ipc.rs`. The octa-map dump (`debug/cloudmap_request.json`) still exists but can only
  answer "cloud temporal map not active" (section 6).
- **Renderer fields the frame stage writes:** `cloud_mode_near`, `cloud_near_mix`,
  `cloud_temporal_mat`, `cloud_reproj_delta`, `cloud_resolve_motion`, `cloud_composite_frame`,
  `cloud_advect`, `cloud_light_frame`, `cloud_profile_frame`, `cloud_shell_mat`.
- **Log lines:** `[CloudRegime]` and `[CloudArm]` (1 Hz), `Cloud deck material built`, `[Weather]`.
- **The CPU reference march** (`cloud_reference.rs`): a brute-force, metre-step, no-jitter march of the
  same field, the "lighting arbiter" every integrator change is judged against. Its heavy runs are
  `#[ignore]` tests run by hand.

## 5. Rules that must stay true

- **Rust and WGSL agree.** Every constant both sides share is pinned by a test that parses the shader:
  `wgsl_cloud_constants_stay_in_sync` (`clouds.rs`), `wgsl_cloud_light_constants_stay_in_sync` and
  `wgsl_cloud_profile_constants_stay_in_sync` (`cloud_temporal.rs`),
  `wgsl_reference_constants_stay_in_sync` (`cloud_reference.rs`).
- **The shell sits between the peaks and the atmosphere:** `cloud_shell_sits_between_peaks_and_atmosphere`.
- **Nothing reads camera altitude to decide weather.** A region's weight is a function of the point it
  is evaluated at (BUG-080; the rule is written at the top of `region_kinds.ron`).
- **Nothing view-dependent enters a bake.** The sun cache and the far rung evaluate each lattice point
  at its OWN direction (BUG-074).
- **f64 for every planet-scale subtraction** in the reprojection and the cache anchors (v0.1238).
- **Every cross-frame store obeys the reuse switch** (section 2.6); tests:
  `with_reuse_off_the_sun_cache_is_baked_whole_every_frame` (`cloud_temporal.rs`) and
  `with_reuse_off_the_clouds_keep_no_history` (`cloud_resolve.rs`).
- **No new bind-group layouts for cloud textures:** the sun atlas and the accumulation pair ride the
  existing group-3 albedo slot (the v0.1029 every-create-site hazard).
- Any change here is verified by booting into the world on the probe rig, not by `cargo check`
  ([renderer.md](../ai/renderer.md)).

- **Six steps we leave alone, because somebody holds or asks for a patent on them** (findings of
  [2026-12-23](../reference/findings/2026-12-23-cloud-rendering-patents.md) and
  [2026-12-24](../reference/findings/2026-12-24-stored-cloud-light-patents.md); not legal advice). A patent is the reason, so none of
  them may come in later as a harmless speed-up:
  1. made-up samples between two real ones along a ray, filled in from the two;
  2. the colour taken a fraction of a voxel off a found surface, along its normal;
  3. a volume drawn as a stack of flat pictures side by side on tiled textures;
  4. distances squeezed into the spare bits of another volume (ours have a channel of their own);
  5. sets of sky light kept for each clock hour and blended by the clock (ask by the Sun's direction instead); this one holds for all our light;
  6. clouds drawn to a picture and shafts of light worked out over it in Unity's HDRP.

## 6. Limits and known gaps

- **BUG-079 (reopened 2026-09-20):** from orbit the deck could read as black-and-white static. Since
  2026-12-26 nothing is marched from 170 km on, so there is no static there; below that the edges
  widened in v0.1326 are what there is, and the far rung is off. Seen in the game from 200 to 42,000 km: clean.
- **Medium may cost what High costs on a planet you are near.** With the screen march armed, the
  shell fragment discards for both, and the screen march calls `cloud_march_core`, whose only quality
  test is whether heaped clouds are made bodies (High and Ultra). So the "lighter march" the Settings hint
  promises for Medium applies only below 160 px. Not measured for this document.
- **Made clouds from 60 to 150 km up are round:** their billows are smaller than a picture point there, and only the bodies are left.
  Cumulonimbus width is capped at 8 km by the cell grid's reach (the
  `cv2_arch` comment logs the permanent fix as a coarse storm-scale grid).
- **The archetype file is not read by the renderer** (section 3).
- **Octa-era machinery is still running.** The slab regime, the map anchor and its re-anchor counter
  are computed every frame and written into camera pads for an octa pass that no longer exists
  (`celestial.rs:223-236`); `CloudTemporal` (`cloud_temporal.rs:52`) is defined and never constructed
  (`cloud_temporal: None`), so the octa-map dump (`ipc::poll_cloudmap_request`, through
  `capture.rs` `dump_cloud_map_png`) always reports "cloud temporal map not active". I did not trace
  every shader reader of the pads, so the anchor is a candidate for removal, not a proven dead path.
- **The live weather map's disk copy** (`earth_weather.rg` in the OS cache folder) is read at boot so an
  offline start shows yesterday's weather. It is kept across runs and does not consult the reuse
  switch; whether that offline fallback counts as a cache under the no-caches rule is the operator's
  call.
- **One cloud body per frame** gets the sun cache and the far rung (the first body wins) and the
  environment regions (the last one uploaded wins, `frame_shells.rs:401-403`).
- **Live weather is Earth only**, and the sun dim (`sun_cloud_alpha`) is Earth only.

## 7. What is next

Written plans:

- **Clouds that hold together up close** (approved 2026-12-23, "Clouds need a lot of work"): built 2026-12-24 to 26, at Ultra and since the 26th
  at High (section 2.1). It took the place of increments 14 to 16 below. Left: billows that hold their shape from 60 to 150 km up; more shape on
  their tops under a high Sun; Medium on the same bodies with fewer steps, and then the noise body goes for the heaped families.
- **Environment program increments 13 to 18** ([environment-program.md](environment-program.md)):
  cloud streets (13), one composite order and one light space (17), a strided refresh
  (18; written for the octa map, which no longer exists). 14 to 16 are done or replaced by the above.
- **The far rung's gates** ([cloud-far-rung.md](cloud-far-rung.md)): default 1 "once gates G1 to G6
  pass, else 0".
- **Sky in every band** ([sky-spectrum-and-senses.md](sky-spectrum-and-senses.md)), unbuilt.

Suggestions (mine, not plans): load `archetypes.ron` into the shader's table or delete the file
(Infinite-of-X says load it); remove the octa-era anchor, pads and `CloudTemporal` once their readers
are confirmed gone; measure Medium against High at a ground vantage and fix either the march or the
Settings words.

## 8. Where to look

- `src/engine/frame_shells.rs`: the per-frame cloud stage (material, regions, arming, regime, motion, feeds, push order).
- `src/renderer/clouds.rs`: the Rust mirrors of the shader math, the family tables, quality, advection; 37 tests.
- `src/renderer/cloud_temporal.rs`: the screen buffers, the sun-shadow cache, the far rung; 26 tests.
- `src/renderer/cloud_resolve.rs`, `cloud_composite.rs`: the resolve and composite passes.
- `src/renderer/cloud_noise.rs`: the baked noise volumes; 13 tests.
- `src/renderer/cloud_bodies.rs`: the made bodies' picture, and the tests of the shader's tables against `archetypes.ron`.
- `src/renderer/cloud_reference.rs`: the converged CPU reference march.
- `src/renderer/env_regions.rs`: environment regions; `data/environment/region_kinds.ron`.
- `src/renderer/celestial.rs`: the cloud passes inside the celestial render.
- `assets/shaders/pbr/40-clouds.wgsl` (the march), `41-cloud-bodies.wgsl` (constructed bodies), `45-cloud-temporal.wgsl` (screen march, cache and profile bakes), `assets/shaders/cloud_resolve.wgsl`, `cloud_composite.wgsl`.
- `src/engine/frame_lock.rs`: `cloud_ground_params`, `sun_cloud_alpha`.
- `src/net/live_weather.rs`: the MODIS fetcher.
- `src/gui/pages/cloud_dev.rs`: the F10 panel.
