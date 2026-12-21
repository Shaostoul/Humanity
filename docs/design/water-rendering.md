# Water rendering: how the sea, lakes and the view underwater are drawn

**Checked against the data 2026-12-21:** Agartha's lines (2.6, the known gaps) follow
`data/planets/agartha.ron`, a desert since 2026-12-20; the rest stands as of the status below.

**Status (2026-12-11):** Built: Earth's connected oceans as two shells of their own (v0.876,
2026-07-17), waves that move the surface from six height trains (the default) or from a two-cascade
ocean spectrum (Settings > Graphics > Experimental > "Ocean wave spectrum (experimental)", off by
default; increments 1, 2, 3a and 3b' of [water-fft.md](water-fft.md) shipped 2026-07-28/29), sun
glint, a sky mirror read from the real sky, whitecaps, depth colour at the shore, diving and the
underwater view (v0.903, 2026-07-19), and analytic ocean disaster waves that only a dev pin starts
(v0.1238-v0.1241, 2026-08-28). Not built: reflections of the scene or refraction of the seabed
through the surface, sideways (choppy) motion of the waves, the spectrum on the GPU, breaking waves
at the shore, rivers that fall downstream, and a sea on any world but Earth.

**Code:** `src/engine/frame_water.rs` (the two shells), `crates/humanity-terrain/src/water_patches.rs`
(their mesh), `crates/humanity-terrain/src/ocean_waves.rs` (the six trains, CPU twin),
`crates/humanity-terrain/src/ocean_fft.rs` (the spectrum), `crates/humanity-terrain/src/ocean_events.rs`
(disaster waves), `crates/humanity-terrain/src/ocean_mask.rs` (where the sea is), `src/renderer/water.rs`
(shading constants and tests), `assets/shaders/pbr/00-bindings-vertex.wgsl` (wave height),
`20-surface-detail.wgsl` (`water_shade`), `90-fragment-main.wgsl` (`ocean_shell`, `fs_water`,
`underwater_apply`). **Data:** `data/planets/earth_ocean_mask.bin`, `data/planets/earth.ron`
(`has_water`), `data/gui/graphics_settings.ron`. **Related:** [ocean.md](ocean.md) (the 2026-07-17
plan for real oceans), [water-fft.md](water-fft.md) (the spectrum plan and its increments),
[weather-water-roadmap.md](weather-water-roadmap.md), [planet-terrain.md](planet-terrain.md) (the
seabed and the shore), [atmosphere-and-sky.md](atmosphere-and-sky.md) (the sky the sea mirrors),
[lighting.md](lighting.md).

## 1. What it is for

The operator asked for "an actual ocean" in place of "a solid textured shader" (the direction quoted
at the top of [ocean.md](ocean.md)): a sea you can see from orbit, fly down to, swim in and dive to
the bottom of, with waves that the drawn surface and the physics agree on. This document says what
the renderer draws today. The plans that led here are [ocean.md](ocean.md) and
[water-fft.md](water-fft.md); where they and the code disagree, this document follows the code.

## 2. How it works

### 2.1 Where the sea is

A flood fill from the open ocean marks every heightmap cell at or below sea level that the sea can
reach; below-sea-level basins it cannot reach (Death Valley, the Caspian depression) stay dry. The
result is `data/planets/earth_ocean_mask.bin`, built by `scripts/build-ocean-mask.js` (Stage 0,
v0.869) and loaded at boot by `src/engine/engine_boot.rs:331`. If the file is missing the game logs
"mask unavailable" and falls back to the older clamped sea described in 2.6, never a crash.

Only Earth gets the water shells: `frame_sky_body.rs:412` passes the mask only when the body id is
`earth`. The shells draw only while the chunked terrain draws (`frame_sky_body.rs:1409`); from far
enough out the planet is one textured sphere and its sea is the colour of the albedo picture, shaded
by the same wave and glint code (`fs_terrain`, 2.6).

### 2.2 The two shells

`frame_water::push_water_shells` (`src/engine/frame_water.rs:109`) pushes two meshes each frame:

- **The backstop**: a coarse, undisplaced shell a few metres under sea level, flagged flat, there so
  no gap between wave patches can ever show the seabed or the sky through the sea. Its drop below
  sea level follows the live wave crest (`backstop_shader_drop_m`, :725, since 2026-11-13).
- **The wave shell**: material type 16, built at the sea radius by `water_patches.rs` only where the
  mask says water, refined toward the camera to `WATER_MAX_PATCH_DEPTH = 20` (about 0.6 m between
  vertices at the eye; Settings "Water: wave detail (14 to 20)" lowers it). The vertex shader lifts
  each vertex by the wave height. Patches at different detail levels are welded by a geomorph
  (v0.1042.1, `water_geomorph_parents`): odd vertices morph onto their parents' mean, so seams close
  by construction.

Each vertex carries the sea depth under it (baked in `uv.x`, decimetres) and its cell size, which
the fragment shader uses for shore colour and for fading waves the mesh is too coarse to draw.
Both shells go in the celestial transparent list; `celestial_order.rs` draws the water last when
the camera is inside the air or under the sea. The water pipelines are `water_transparent_pipeline`
and `water_overlay_pipeline` (`pipeline.rs:85-91`); the overlay writes depth while the camera is
within 120 km of a planet with air (`frame_world_passes.rs:428`, v0.1060).

### 2.3 Wave height: what actually moves the surface

There are two height models, chosen per frame by `water_disp_height`
(`00-bindings-vertex.wgsl`, just before the geomorph weld) from the `water_fft` setting.

**Trains (the default).** `ocean_wave_height` (`00-bindings-vertex.wgsl:1095`) sums SIX plain
vertical cosine trains. They are not Gerstner waves: the surface moves up and down only, never
sideways.

| Train | Wavelength | Height | Domain |
|---|---|---|---|
| W1 | 2000 m | 1.1 m | planet coordinates |
| W2 | 360 m | 0.7 m | planet coordinates |
| W3 | 150 m | 0.45 m | planet coordinates |
| W4 | 32 m | 0.4 m | camera-anchored 64 m domain |
| W5 | 16 m | 0.35 m | camera-anchored 64 m domain |
| W6 | 6.4 m | 0.1 m | camera-anchored 64 m domain |

The three short trains run in the camera-anchored domain (positions taken modulo 64 m around the
camera, so f32 never sees planet-sized numbers; see [world-frames-and-coordinates.md](world-frames-and-coordinates.md)),
which is why every short wavelength divides 64. Each train fades out where the mesh cell is too
coarse to draw it (`ocean_cell_gate`, `ocean_wave_gate`). The CPU twin is
`crates/humanity-terrain/src/ocean_waves.rs` (`TRAINS: [WaveTrain; 6]`, `MAX_WAVE_HEIGHT_M` = 3.1 m,
the sum of the heights); its test `shader_constants_match_cpu_twin` holds the two in lockstep, and
swimming and floating read the twin.

**Spectrum (experimental, off by default).** `ocean_wave_height_fft` (:1220) keeps the three long
trains and replaces the three short ones with two cascades of a wind-driven JONSWAP spectrum
(a measured shape of how wave energy spreads over wavelengths) realized by an inverse FFT on the
CPU:

- Cascade A: a 64 m tile, 128 x 128 (0.5 m texels), band-limited to waves under 32 m.
- Cascade B: a 208 m tile (since v0.1055; it was 256 m in v0.1040), 128 x 128, waves 32 m and up,
  on its own anchor (`frame_lock::ocean_anchor256`, `FFT_B_ANCHOR_MOD_M`).
- Both live in one 128 x 256 Rgba32Float texture (height, two slopes, foam), 512 KB, bound at group
  3 binding 15 and uploaded every frame by `Renderer::upload_water_fft` (`src/renderer/mod.rs:2378`).

The spectrum is realized on the MAIN thread each frame (`src/engine/frame_env_publish.rs`, "~0.4 ms
release" by its own comment, not re-measured here), not on a worker. The wind it follows is the wind
at the player (`humanity_systems::weather::ocean_fft_wind_target`), smoothed over 30 s (2 s under the
manual weather panel or a rig pin), and the spectrum is rebuilt when the smoothed wind drifts more
than 1 m/s, at most once a second. The seed is Earth's `terrain_seed`, so every client computes the
same sea with no network traffic. The buoyancy twin samples the same array the texture is uploaded
from (`wave_height_shoaled_fft_m`), so drawn and sampled agree exactly.

Wave size follows the wind: the target RMS height is Hs/4 with Hs = 0.0246 U^2, U the wind speed in m/s (`wind_target_rms_m`),
capped at `FFT_MAX_TOTAL_RMS_M` = 3.5 m (v0.1051), so a storm can draw crests near 10 m; the culling
envelope for both models is `MAX_SEA_HEIGHT_M` = 12 m. At 8 m/s the spectrum reproduces the trains'
energy.

**Disaster waves.** A tsunami, rogue wave, maelstrom or hurricane field from `ocean_events.rs`
(adopted from the MIT-licensed ABYSSAL simulator) is added on top of either model, with a WGSL twin
in the vertex shader. Today only the showcase request `{"ocean_event": ...}` starts one
(`frame_env_publish.rs`, `state.ocean_event_pin`); the lifecycle that would drive them from the
weather (rung 3) is not built.

### 2.4 Shading the surface

`ocean_shell` (`90-fragment-main.wgsl:419`), reached through the water class entry `fs_water`
(:2453), shades the type-16 shell:

- **Slopes.** The far field uses `water_wave_gradient` (`20-surface-detail.wgsl:1086`), which sums
  three analytic slope octaves of 2000, 850 and 360 m. Up close it adds either the procedural wave
  tile (ground texture array layer 8, `ocean_tex_gradient`, :1103, octaves of 16 and 64 m, v0.922)
  or, with
  the spectrum on, the cascades' own slopes and Jacobian foam (`fft_ocean_shading`,
  `00-bindings-vertex.wgsl:1209`). The shading slopes are a separate table from the height trains:
  `WAVE1..6` in `20-surface-detail.wgsl:170-193` (2000/850/360/150/80/50 m), mirrored in
  `src/renderer/water.rs` as `WAVE_OCTAVES`, of which only the first three are summed today.
- **Colour.** Deep water is a dark blue; water shallower than about 9 m turns turquoise, read from
  the baked depth; the shore is de-terraced where cells are coarse; a regional hue varies the open
  sea.
- **Sea state.** Storm cells from the live weather map (or the wind pad and pins) raise the slopes
  and whitecaps locally; the spectrum's foam follows Monahan's whitecap coverage law (v0.1051).
- **Light.** `water_shade` (`20-surface-detail.wgsl:1296`): per-facet diffuse (v0.1054), the sun
  shadow (v0.1057), a Cox-Munk glint lobe (the statistical model of sun sparkle on a rough sea), and
  a sky mirror read from the sky-view table the sky itself uses (`water_sky_lut`, exposure
  `WATER_SKY_LUT_EXPOSURE` = 15, kept in step with the atmosphere's; v0.1055). It then goes through
  the shared ending (`frag_tail`) for aerial haze and tonemapping (see [lighting.md](lighting.md)).

### 2.5 Underwater

Diving shipped in v0.903: the ocean is enterable down to the Marianas trench, swimming is the move
mode below the surface (`frame_planet_walk.rs`), and swimming distance trains the "swim" skill. Each
ray is tested against the sea sphere (`sea_sphere`, cleared each frame in `frame_sky.rs` and set
by `frame_water.rs:149` while the shells draw; v0.1061), and
`underwater_apply` (`90-fragment-main.wgsl:252`) applies the water's absorption: at "Underwater
clarity" 0 red is gone within a few metres, then green, so the world turns blue and then black with
depth; 1 keeps the old unlimited view. The refraction cap in `water.rs` (test
`refraction_caps_the_wet_leg_of_a_grazing_entry`) stops a grazing view from piling up absorption.

### 2.6 The sea without shells, and lakes

- **From far away, and on planets with no mask** (none ships: Agartha has been a desert with
  `has_water: false` since 2026-12-20, so this path draws Earth's sea far away and any modded world
  with `has_water: true` and no mask), terrain faces below sea level are clamped to the sea surface and flagged as water
  (`planet_chunks.rs:1931`), and `fs_terrain` shades them with the three analytic slope octaves and a
  Fresnel sky mirror. Mars, the Moon and Pluto have no water.
- **Lakes, ponds and river banks** come only from the two shipped map packs
  (see [planet-terrain.md](planet-terrain.md)): `osm_region.rs` builds each inland water polygon as a
  flat sheet at its lowest shore point (`RegionMeshKind::WaterInland`), drawn with an ordinary
  dark blue-green material (`map_meshes.rs:169`), not the ocean shading, so a lake has no waves. The
  ocean mask has no lake class yet (`ocean_mask.rs:205`).

## 3. Data and modding

- `data/planets/<world>.ron`: `has_water` turns on the clamped sea of 2.6. The water shells need an
  ocean mask, and the code loads only Earth's.
- `data/planets/earth_ocean_mask.bin`: rebuild with `node scripts/build-ocean-mask.js` after changing
  the heightmap.
- The wave trains, cascade sizes, colours and foam constants are code, each pinned to its CPU twin
  by a test. Changing them means editing both the WGSL and the Rust twin; there is no data file for
  them yet (a gap against the "moddable with a text editor" rule; see section 6).
- Settings (all in `data/gui/graphics_settings.ron`): "Ocean wave spectrum (experimental)"
  (Experimental, shares the cost row `gpu.celestial_t`), "Water: wave detail (14 to 20)" (Detail
  distances), "Underwater clarity" (Light and sky), "Surface detail" (turns off near waves and
  sparkle along with the land's fine texture), "Fine ground detail distance" (how far wave detail
  reaches).

## 4. Interfaces

- Physics reads the waves through the CPU twins only: `ocean_waves::wave_height_m`,
  `shoal_factor_at` and, in spectrum mode, `ocean_fft::wave_height_shoaled_fft_m`. The camera and
  the swimmer ride the same function the vertex shader draws.
- `Renderer::sea_crest_m` carries the live crest (the trains' 3.1 m, or 3 x the spectrum's RMS) to
  the shader's shoal fade and the backstop's drop.
- The camera uniform carries the water mode and the 64 m anchor in `light0_cone_inner`, cascade B's
  anchor and the weld scale in `light4_cone_inner` (poked in `celestial.rs`), and the event rows in
  `camera.ocean_event`.

## 5. Rules that must stay true

- **What the water draws is what physics samples** ([ocean.md](ocean.md), "The golden rule"). Every
  height change lands in the WGSL and its CPU twin in the same commit; the lockstep tests are
  `shader_constants_match_cpu_twin`, `shader_fft_constants_match_cpu_twin`,
  `wgsl_water_constants_stay_in_sync` and the event file's `wgsl_twin_pins_the_adopted_constants`.
- **Short wavelengths and tiles divide their anchor modulus** (64 m, or 208 m for cascade B), or the
  sea jumps when the anchor snaps.
- **The spectrum's seed is the planet's terrain seed**, so clients agree without sync.
- **No network traffic for the look of the sea.** Wind comes from the weather everyone already has.

## 6. Limits and known gaps

- **No reflections of the scene, no refraction.** The sea mirrors the sky table only: ships, land
  and clouds do not reflect, and the seabed is not seen bent through the surface (water-fft.md
  increment 5).
- **Vertical waves only.** Neither model moves water sideways, so crests are rounded, never peaked
  (water-fft.md increment 3b).
- **The spectrum costs main-thread time** and its cost row in the graphics settings names only the
  GPU stage `gpu.celestial_t`, not the CPU work.
- **One sea.** Only Earth has the shells, and since 2026-12-20 it is the only shipped world with a
  sea (Agartha became a desert); a modded world's sea is the clamped one.
- **Lakes are flat and still**; rivers do not fall downstream.
- **Stale comments in code** (not editable from this document): `frame_planet_walk.rs:791` says
  Agartha's seas are as wet as the Pacific (it has had none since 2026-12-20; the `has_water` gate
  it explains still holds); `ocean_waves.rs:4` and the comment
  at `00-bindings-vertex.wgsl:956` say "four" trains (six run); `frame_water.rs:13` says the vertex
  shader adds "the Gerstner height" (plain cosines); `atmosphere.rs`, `water.rs` and
  `ocean_waves.rs` cite `pbr_simple.wgsl`, deleted when the megashader was split into
  `assets/shaders/pbr/`; the call-site comment near `90-fragment-main.wgsl:633` names the analytic
  octaves "2000/360/150 m" (they are 2000/850/360); the `[OceanFft]` log line in
  `frame_env_publish.rs` says "B 256 m" (208 m); the comment above `FFT_MAX_TOTAL_RMS_M` explains a
  1.0 m ceiling while the constant is 3.5 m.

## 7. What is next

From [water-fft.md](water-fft.md)'s own increment list (still unbuilt): 3b sideways displacement,
4 the spectrum on the GPU (512 x 512), 5 a depth buffer for water with screen-space reflections and
refraction, 6 shore waves that break with depth. From [ocean.md](ocean.md): Stage 2 (floating
vehicles), Stage 3 (pressure ratings for vessels) and Stage 4's lifecycle (rung 3: events driven
from the weather rather than the dev pin). The spectrum is still off by default; whether to turn it
on is the operator's call (water-fft.md's fork points).

Suggestion (this writer's, not a recorded plan): move the train table and the spectrum's wind
constants into a data file the shader and the twin both read, which would meet the text-editor
modding rule.

## 8. Where to look

- Waves wrong height or out of step with swimming: `ocean_waves.rs` and the train constants at
  `00-bindings-vertex.wgsl:968-1009`.
- Seams or holes in the sea: `water_patches.rs`, the geomorph weld in `00-bindings-vertex.wgsl`
  (search "GEOMORPH WELD"), and the backstop in `frame_water.rs`.
- Wrong colour, glint or foam: `ocean_shell` and `water_shade`.
- The spectrum: `ocean_fft.rs` (its tests cover periodicity, calm wind, normalization and foam) and
  `frame_env_publish.rs`.
- The sea looks wrong from orbit: `fs_terrain`'s water branch (`90-fragment-main.wgsl`, search
  `water_wave_gradient`).
- Open history: BUG-101 (glint stripes from 55 km) and BUG-103 (blocks in the sea colour), both
  fixed 2026-09-27, in `docs/BUGS.md`.
