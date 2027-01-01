# Water rendering: how the sea, lakes and the view underwater are drawn

**Checked against the data 2026-12-21:** Agartha's lines (2.6, the known gaps) follow
`data/planets/agartha.ron`, a desert since 2026-12-20; the rest stands as of the status below.

**Checked against the code 2026-12-23:** 2.4 to 2.8 and the known gaps, with clear water near the eye and lakes.

**Status (2026-12-23):** Built: Earth's connected oceans as two shells of their own (v0.876,
2026-07-17), waves that move the surface from six height trains (the default) or the
real waves a wind raises (Settings > Graphics > Real waves, off by default; [sea-waves.md](sea-waves.md),
2026-12-23), sun
glint, a sky mirror read from the real sky, whitecaps, depth colour at the shore, diving and the
underwater view (v0.903, 2026-07-19), and analytic ocean disaster waves that only a dev pin starts
(v0.1238-v0.1241, 2026-08-28), and near the eye water you can look into, that bends and mirrors what
is there (2.7, 2026-12-23), lakes included (2.8). Not built: breaking waves at the shore, rivers that fall downstream, and a sea on any world but Earth.

**Code:** `src/engine/frame_water.rs` (the two shells), `crates/humanity-terrain/src/water_patches.rs`
(their mesh), `crates/humanity-terrain/src/ocean_waves.rs` (the six trains, CPU twin),
`crates/humanity-terrain/src/sea_waves.rs` (the real waves), `crates/humanity-terrain/src/ocean_events.rs`
(disaster waves), `crates/humanity-terrain/src/ocean_mask.rs` (where the sea is), `src/renderer/water.rs`
(shading constants and tests), `assets/shaders/pbr/00-bindings-vertex.wgsl` (wave height),
`20-surface-detail.wgsl` (`water_parts`, `water_shade`), `90-fragment-main.wgsl` (`ocean_shell`,
`fs_water`, `underwater_apply`); near the eye `src/renderer/clear_water.rs`, `src/renderer/scene_copy.rs`
and `92-clear-water.wgsl`; lakes and rivers `src/engine/map_lakes.rs`, `src/engine/map_meshes.rs` and
`93-lakes.wgsl`. **Data:** `data/water/clear_water.ron`, `data/water/lakes.ron`, `data/planets/earth_ocean_mask.bin`, `data/planets/earth.ron`
(`has_water`), `data/gui/graphics_settings.ron`. **Related:** [ocean.md](ocean.md) (the 2026-07-17
plan for real oceans), [sea-waves.md](sea-waves.md) (the real waves),
[weather-water-roadmap.md](weather-water-roadmap.md), [planet-terrain.md](planet-terrain.md) (the
seabed and the shore), [atmosphere-and-sky.md](atmosphere-and-sky.md) (the sky the sea mirrors),
[lighting.md](lighting.md).

## 1. What it is for

The operator asked for "an actual ocean" in place of "a solid textured shader" (the direction quoted
at the top of [ocean.md](ocean.md)): a sea you can see from orbit, fly down to, swim in and dive to
the bottom of, with waves that the drawn surface and the physics agree on. This document says what
the renderer draws today. The plan that led here is [ocean.md](ocean.md); where it and the code disagree, this document follows the code.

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
  each vertex by the wave height.
- **Where patches meet** (2026-12-23, BUG-727; `crates/humanity-terrain/src/sea_borders.rs`,
  `renderer/sea_borders.rs`): each frame every drawn patch, of both shells, is told how many levels coarser
  the patch past each of its edges is, and the coarsest at each corner. It is drawn with the list of
  triangles for that (125 lists, made once and shared), which uses only the points of an edge that the
  coarser neighbour has too. A point on a border carries the waves the coarsest patch there carries
  (`sea_cell_m` in `00-bindings-vertex.wgsl`). So neighbours share every point at one height, and there is
  no gap to hide. Until then odd points moved onto the coarser patch's edge at the distance where the
  levels were expected to change (a geomorph, v0.1042), which was wrong as soon as the view held more
  sea than the limit of 1,024 patches.

Each vertex carries the sea depth under it (baked in `uv.x`, decimetres) and its cell size, which
the fragment shader uses for shore colour and for fading waves the mesh is too coarse to draw.
Where the sea is painted at all (`sea_painted` in `90-fragment-main.wgsl`) goes by the depth while cells are
under 100 m wide, and from 400 m on by how much of the cell round each point is sea (`sea_share` in
`water_patches.rs`, 2026-12-25): the depth alone left every wide shelf bare from afar.
Both shells go in the celestial transparent list; `celestial_order.rs` draws the water last when
the camera is inside the air or under the sea. The water pipelines are `water_transparent_pipeline`
and `water_overlay_pipeline` (`pipeline.rs:85-91`); the overlay writes depth while the camera is
within 120 km of a planet with air (`frame_world_passes.rs:428`, v0.1060).

### 2.3 Wave height: what actually moves the surface

There are two seas, chosen by the Real waves setting: the real waves of [sea-waves.md](sea-waves.md), and

**The simple sea (the default).** `ocean_wave_height` (`00-bindings-vertex.wgsl:1095`) sums SIX plain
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

The culling envelope of both is `MAX_SEA_HEIGHT_M` = 12 m.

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
  the real waves on, their own slopes and foam (`sea_slope`, `94-sea-waves.wgsl`) and none of the other two. The shading slopes are a separate table from the height trains:
  `WAVE1..6` in `20-surface-detail.wgsl:170-193` (2000/850/360/150/80/50 m), mirrored in
  `src/renderer/water.rs` as `WAVE_OCTAVES`, of which only the first three are summed today.
- **Colour.** Deep water is a dark blue; seen from afar, water shallower than about 9 m turns
  turquoise, read from the baked depth (near the eye the bottom itself shows, 2.7); the shore is de-terraced where cells are coarse. Green
  patches 3 to 24 km wide stand for what lives in the water: strong over the shelves and in the cold seas, faint over the deep warm ocean (2026-12-26).
- **The sea's face in the glitter** (`sea_face`, 2026-12-26). Gusts and lulls (`g_sea_gust`) widen and narrow the glint: patches 7, 2.1 and
  0.6 km apart (`SEA_STREAKS`), five times as long from west to east, as the great winds blow, and wound up because the green's two widest patches push
  them about by kilometres. Between them lie slicks (`g_sea_slick`, `SEA_SLICKS`): lines of film, 13, 4.6 and 1.3 km apart and 100 to 900 m
  wide, under which the smallest waves are gone (Munk, Armi, Fischer and Zachariasen 2000, "Spirals on the sea"), so the glint is brighter in its
  middle and darker at its edge there; how much smoother is Cox and Munk's law for slicks (1954). A wind of 7 to 11 m/s tears them up. All of
  it is worked out only where the sea has slopes that mirror the Sun. Seen in the game 2026-12-26 from 20, 40, 110, 150, 200 and 400 km.
- **Sea state.** Storm cells from the live weather map (or the wind pad and pins) raise the slopes
  and whitecaps locally; the real waves' foam follows Monahan's whitecap coverage law.
- **Light.** `water_parts` (`20-surface-detail.wgsl`), whose parts `water_shade` adds up: per-facet diffuse (v0.1054), the sun
  shadow (v0.1057), a Cox-Munk glint lobe (the statistical model of sun sparkle on a rough sea), and
  a sky mirror read from the sky-view table the sky itself uses (`sky_at`, `08-sky-light.wgsl`; v0.1055,
  in real units since 2026-12-22). It then goes through the shared ending (`frag_tail`) for aerial haze (see [lighting.md](lighting.md)).

### 2.5 Underwater

Diving shipped in v0.903: the ocean is enterable down to the Marianas trench, swimming is the move
mode below the surface (`frame_planet_walk.rs`), and swimming distance trains the "swim" skill. Each
ray is tested against the sea sphere (`sea_sphere`, cleared each frame in `frame_sky.rs` and set
by `frame_water.rs` while the shells draw; v0.1061). Two things happen to light there, at every pixel
and whatever the settings (both since 2026-12-23; until then a blue wash over the whole screen stood in
for the second, and a lamp in your hand turned as blue as the sea):

- **On its way to the eye** (`underwater_apply`, `90-fragment-main.wgsl`) the water takes red within a few
  metres, then green, and adds the light it scatters back. That light is the day's, so it fails with the
  depth of each stretch of the way: the sum along the ray is exact, not stepped.
- **On its way down** (`day_under`, `92-clear-water.wgsl`) the Sun's light and the sky's lose the same
  colours over the depth they came through, less what turned back at the surface. A lamp's do not: at
  twenty metres a torch is the only thing that still shows red.

"Underwater clarity" scales what the water takes; 1 keeps the old unlimited view. The refraction cap in
`water.rs` (test `refraction_caps_the_wet_leg_of_a_grazing_entry`) stops a grazing view from piling up
absorption. The number at the top of the screen says how deep you are.

### 2.6 The sea without shells

- **From far away, and on planets with no mask** (none ships: Agartha has been a desert with
  `has_water: false` since 2026-12-20, so this path draws Earth's sea far away and any modded world
  with `has_water: true` and no mask), terrain faces below sea level are clamped to the sea surface and flagged as water
  (`planet_chunks.rs:1931`), and `fs_terrain` shades them with the three analytic slope octaves and a
  Fresnel sky mirror. Mars, the Moon and Pluto have no water.

### 2.7 Clear water near the eye (2026-12-23)

Up to two kilometres above a sea, its patches are not drawn with the planet. They are drawn after everything
that is not see-through (the ground, the home, people, furniture), with a picture of all that at hand:
`scene_copy.rs` copies the light, and in alpha how many metres ahead of the eye each pixel is. That is what
lets the water show what is in it, and what stands in it be cut by it.

- **Bending.** The line of sight turns at the wave it meets, by Snell's law for water (1.333). Where it goes
  on depends on how far down the bottom is, which is only known once it is found: the first guess takes the
  bottom straight behind as level, and two looks at the picture correct it. What stands in front of the water
  is never drawn in it.
- **Mirroring.** How much of the light turns back is the angle's (Schlick 1994): 2 of 100 straight down, all
  of it along the surface. The mirrored line is followed across the picture in 22 growing steps, then halved
  five times to the place it meets. Where it leaves the picture or meets nothing, the sky's own table answers.
- **From below** the world above stands in one bright circle, 48.6 degrees round straight up. Outside it no
  light gets out, and the surface mirrors the bottom and the deep.
- **The net of light.** Each wave is a lens. How bright a place on the bottom is follows from how much the
  bend has squeezed the patch of surface its light came through, taken from the same wave pattern the surface
  shows, so the net moves with the waves. It moves light and makes none: its mean is 1. It fades out below
  about 14 metres.
- **The bottom.** The Earth's picture from space shows water there, so near the eye the shelf is sand, with
  dark beds of weed where there is light for them, and mud further down. Nothing settles on it: no snow, no
  puddles. These colours are judged by eye.
- **Goes over.** From one kilometre to 1.9 the near sea turns into the one seen from afar, so nothing pops. A
  mirror's picture, a camera screen and a map tile always draw the sea from afar.

The water has a depth picture of its own, in which waves hide each other. Heights over the sea are worked out
in 64 bits on the processor and handed over as one number (`camera.sea`): two lengths of 6,400 km taken from
each other in 32 bits are half a metre out.

**How clear each sea is (2026-12-27).** Until then every sea was the open ocean, where a white disc can be seen 40 m
down, so the bay at Silverdale showed its sand and weed like a lagoon. `data/water/seas.ron` names the murkier seas with
the depth measured there (the Puget Sound's Main Basin 6 m, its Whidbey Basin 3 m, the Baltic 4.5 m, the North Sea 12 m)
and how far they reach. `src/renderer/sea_clearness.rs` finds the one under the eye and hands over one number,
`camera.sea_more.w`; `sea_loss` (what the water takes of each colour, by the lakes' law) and `sea_hue` (blue ocean,
green bay) in `92-clear-water.wgsl` do the rest, seen from above, from below and from the shore. One picture has one
clearness, so between 5 and 30 km up it goes to the ocean's. **Next:** the real thing is a map of the whole world.
Satellites have measured how fast light fades in every sea since 1997 (Kd at 490 nm, NASA's ocean color archive); shrunk to
a quarter of a degree it is about 1 MB, and the list then only holds bays too small for it.

**Settings.** Settings > Graphics > Water surface: Full, Simplified (bends, and mirrors only the sky; no net)
and Off (the veil it was). The levels are `data/water/clear_water.ron`. The dev request
`{"clear_water":"off"}` is the red twin.

**Checks.** `clear_water_tests.rs` runs the shader's own functions on a graphics card in a small world whose
picture is made in the test, each place coloured with where it is: what the water shows is held against
Snell's law, a mirror and a step-by-step sum worked out by hand. Each test was seen failing with a fault put in.

**Cost** on the RTX 4070 at 2560 x 1440. The sea is drawn in a pass of its own (`gpu.clear_water`, 2.5 to 3.0 ms where water
fills half the view) and no longer with the see-through things (1.2 to 1.5 ms less there), and the scene is copied once
(0.06 to 0.09 ms): 1.3 ms more over a stormy sea, 1.6 ms from 150 m up, 1.9 ms on Silverdale's shore, 0.1 ms in a forest
without water.

### 2.8 Lakes, ponds and rivers (2026-12-23)

They come only from the shipped map packs ([whole-earth-maps.md](whole-earth-maps.md) 5.3): `osm_region.rs`
builds each inland water as a flat sheet at its own height, drawn within 25 km. Until 2026-12-23 a sheet was dark
blue-green paint. Now it is water like the sea near the eye (2.7), drawn in the same pass, with three things of
its own (`93-lakes.wgsl`):

- **As fine as the wind can make its waves.** Waves grow with the water the wind has to work on. The length of the
  strongest is worked out from the lake's size by the fetch law measured in the North Sea (JONSWAP, Hasselmann and
  others 1973, equation 2.4.3): at 5 m/s, 100 m of water makes waves about 0.4 m long, a kilometre 1.7 m, and from 5 km on they are
  the sea's. A lake is cut at the map tiles' borders, so the size is the whole lake's in its pack. How high they
  lean follows the wind that blows now, and still air leaves a mirror.
- **As clear as that lake is.** Lake watchers lower a white disc and note how deep it can still be seen, the Secchi
  depth. Daylight fails by 1.7 over that depth a metre (Poole and Atkins 1929; Idso and Gilbert 1974 for lakes and
  ponds). `data/water/lakes.ron` gives 3 m for a lake and 1.5 m for a river, and names measured ones. How the loss
  is shared between red, green and blue, and the light deep water sends back, are judged, not measured.
- **What its water takes is worked out on its own sheet**, down to the bottom and back up to the eye: the sea's laws
  work from the height over the sea, and a lake may lie anywhere.

The Water surface setting is the sea's: Off, and from afar, a lake is drawn with its own colour, the sky's mirror
and the Sun's glitter. `clear_water_tests.rs` holds what a clear, a murky and a deep lake show of a bottom of known
brightness against sums by hand.

**Cost:** not measured yet. [renderer-roadmap.md](renderer-roadmap.md) (O12) gives 0.1 ms and does not say how it was found.

## 3. Data and modding

- `data/planets/<world>.ron`: `has_water` turns on the clamped sea of 2.6. The water shells need an
  ocean mask, and the code loads only Earth's.
- `data/water/seas.ron`: how clear the open ocean is, and the seas and bays that are murkier. Reloads live.
- `data/water/lakes.ron`: how clear lakes and rivers are, measured lakes by name, and their colour. Saved while the
  game runs, the lakes near you are built again.
- `data/planets/earth_ocean_mask.bin`: rebuild with `node scripts/build-ocean-mask.js` after changing
  the heightmap.
- `data/water/sea_waves.ron`: the real waves: how far the wind has blown, the swell, the four sizes of water, how long
  foam stays.
- The simple sea's trains, the colours and its foam are code, each pinned to its CPU twin
  by a test. Changing them means editing both the WGSL and the Rust twin; there is no data file for
  them yet (a gap against the "moddable with a text editor" rule; see section 6).
- Settings (all in `data/gui/graphics_settings.ron`): "Real waves" (Light and sky), "Water: wave detail (14 to 20)" (Detail
  distances), "Underwater clarity" (Light and sky), "Surface detail" (turns off near waves and
  sparkle along with the land's fine texture), "Fine ground detail distance" (how far wave detail
  reaches).

## 4. Interfaces

- Physics reads the waves through the CPU twins only: `ocean_waves::wave_height_m`,
  `shoal_factor_at` and, with the real waves on, `SeaWaves::height_at` (through `engine/sea.rs`). The camera and
  the swimmer ride the same function the vertex shader draws.
- `Renderer::sea_crest_m` carries the live crest (the simple sea's 3.1 m, or three times the real waves' root mean square) to
  the shader's shoal fade and the backstop's drop.
- The camera uniform carries the 64 m anchor in `light0_cone_inner` (poked in `celestial.rs`), the real waves in `camera.waves`, and the event rows in
  `camera.ocean_event`.

## 5. Rules that must stay true

- **What the water draws is what physics samples** ([ocean.md](ocean.md), "The golden rule"). Every
  height change lands in the WGSL and its CPU twin in the same commit; the lockstep tests are
  `shader_constants_match_cpu_twin`, `the_water_drawn_is_the_water_that_holds_a_swimmer`,
  `wgsl_water_constants_stay_in_sync` and the event file's `wgsl_twin_pins_the_adopted_constants`.
- **The simple sea's short wavelengths divide their anchor modulus** (64 m), or the
  sea jumps when the anchor snaps.
- **No network traffic for the look of the sea.** Wind comes from the weather everyone already has.

## 6. Limits and known gaps

- **The mirror knows only what is in view.** A ship behind you, or the underside of a pier, is not in the
  picture the water reads; the sky stands there instead.
- **Glass bends nothing**, and what is see-through (glass, particles, light in the air) is not in the picture,
  so it is neither bent nor mirrored.
- **No bright shafts under water** and no light thrown by the net onto a hull or a pier above it.
- **The simple sea moves up and down only**, so its crests are rounded, never peaked.
- **One sea.** Only Earth has the shells, and since 2026-12-20 it is the only shipped world with a
  sea (Agartha became a desert); a modded world's sea is the clamped one.
- **Rivers do not run**: each stands level at its lowest shore, with waves and no current.
- **Under a lake's surface the water between is clear as air**: only the sea's takes light from what a diver sees.
  Lakes have no whitecaps and no ice, and swimming in one is not a thing yet.
- **Stale comments in code** (not editable from this document): `ocean_waves.rs:4` and the comment
  at `00-bindings-vertex.wgsl:956` say "four" trains (six run); `frame_water.rs:13` says the vertex
  shader adds "the Gerstner height" (plain cosines); `atmosphere.rs`, `water.rs` and
  `ocean_waves.rs` cite `pbr_simple.wgsl`, deleted when the megashader was split into
  `assets/shaders/pbr/`; the call-site comment near `90-fragment-main.wgsl:633` names the analytic
  octaves "2000/360/150 m" (they are 2000/850/360).

## 7. What is next

Shore waves that break with depth. From [ocean.md](ocean.md): Stage 2 (floating
vehicles), Stage 3 (pressure ratings for vessels) and Stage 4's lifecycle (rung 3: events driven
from the weather rather than the dev pin). Whether the real waves become the default is
the operator's call.

Suggestion (this writer's, not a recorded plan): move the simple sea's train table
into a data file the shader and the twin both read, which would meet the text-editor
modding rule.

## 8. Where to look

- Waves wrong height or out of step with swimming: `ocean_waves.rs` and the train constants at
  `00-bindings-vertex.wgsl:968-1009`.
- Gaps in the sea: `sea_borders.rs` (the terrain crate's and the renderer's), and the backstop in
  `frame_water.rs`. The rig's `{"sea_gaps":"1"}` paints the calm layer under the waves magenta, so a gap shows;
  the log's `[WaterDiag] neighbours at most N levels apart` says whether N passed 4, the most the triangles can bridge.
- Wrong colour, glint or foam: `ocean_shell` and `water_parts`; near the eye also `sea_surface`.
- The real waves: [sea-waves.md](sea-waves.md).
- The sea looks wrong from orbit: `fs_terrain`'s water branch (`90-fragment-main.wgsl`, search
  `water_wave_gradient`).
- Open history: BUG-101 (glint stripes from 55 km) and BUG-103 (blocks in the sea colour), both
  fixed 2026-09-27, in `docs/BUGS.md`.
