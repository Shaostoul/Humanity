# Lighting: where the light in a frame comes from and how a surface adds it up

**Status (2026-12-11):** Built: the Sun as a directional light coloured by the air it crosses
(v0.915), the Moon as the only fill light (daylight fill deleted v0.1104, 2026-08-03), sky light
as real hemispheric irradiance from the sky table (v0.1104), room lights as data with points, spot
cones (v0.639) and line lights (v0.786), no cap on the light count (v0.782) with optional screen-tile
lists for up to 2048 lights (v0.951), per-room bounced light probes (room GI, 2026-09-27), shadows
from the Sun (a far map plus a near tile, 2026-11-10) and from room lights, ambient occlusion
(v0.901, rebuilt v0.1100), a linear Rgba16Float scene target (2026-09-28). Not built: light in real
units (lumens, lux), a physical camera, exposure control and eye adaptation, bloom, HDR display
output, and emissive surfaces that light their surroundings.

**Code:** `assets/shaders/pbr/80-fragment-shared.wgsl` (`frag_tail`, the shared lighting ending),
`50-brdf.wgsl` (`evaluate_light`), `90-fragment-main.wgsl` (`sky_ambient`), `85-room-gi.wgsl`;
`src/renderer/key_lights.rs`, `sky_ambient.rs`, `light.rs`, `light_tiles.rs`, `lamp_slabs.rs`,
`local_shadows.rs`, `room_gi.rs`, `ssao.rs`; `src/engine/frame_sky_light.rs`, `home_meshes.rs` (`home_lights`),
`frame_world_passes.rs` (the light list). **Data:** `data/lighting/light_types.ron`,
`data/gui/shadow_levels.json`, `data/gui/bounced_light_detail.json`, `data/gui/graphics_settings.ron`.
**Related:** [atmosphere-and-sky.md](atmosphere-and-sky.md), [room-gi.md](room-gi.md),
[local-light-shadows.md](local-light-shadows.md), [sun-cascades.md](sun-cascades.md),
[hdr-scene-target.md](hdr-scene-target.md), [renderer-roadmap.md](renderer-roadmap.md) section 6,
[graphics-settings.md](graphics-settings.md), [docs/ai/renderer.md](../ai/renderer.md).

## 1. What it is for

Every pixel of the world is lit by the same few sources: the Sun, the Moon at night, the sky, the
lamps in a home, and the light that bounces between walls. This document names each source, where
its numbers come from, and the order the shader adds them in, so a "too dark" or "too blue" report
can be traced to one term.

## 2. How it works

### 2.1 The sources in one frame

| Source | Kind | Set by | Shader term |
|---|---|---|---|
| The Sun | directional, intensity 2.5 | `frame_sky_light.rs` via `set_sun_light` | `evaluate_light(sun, body_sun())` in `frag_tail` |
| The Moon | directional fill, night only | `key_lights::moon_fill` via `set_fill_light` | the fill term in `frag_tail` |
| The sky | hemispheric irradiance | the sky-view table (sky stage) | `sky_ambient` (`90-fragment-main.wgsl:70`) |
| Room lights | point, spot, line | `home_meshes.rs`, `frame_world_passes.rs` | the light loop in `frag_tail` |
| Bounced light indoors | per-room probes and room colours | `room_gi.rs` | `room_gi_irradiance` (`85-room-gi.wgsl:297`), `room_gi_ambient` |
| Occlusion | material cavity and ground AO; screen-space | the material; `ssao.rs` | the `ao` factor multiplies only the indirect term; SSAO multiplies the colour target after the celestial pass |

All light values are render units, not physical ones: a white surface facing the full Sun reflects
`2.5 / PI` (`sky_ambient::sunlit_white_reference`), and every other magnitude is calibrated against
that yardstick.

### 2.2 The Sun and the Moon as lights (`key_lights.rs`)

`src/renderer/key_lights.rs` decides, on the CPU, which light each thing gets. It is the CPU twin of
the shader's `body_sun()` and `layer_sun()` (`80-fragment-shared.wgsl:243` and `:272`) and holds the
tests for every lighting decision about the sky:

- **The Sun** (`SUN_RGB`, `CELESTIAL_SUN_I` = 2.5): each body is lit by the Sun from its own
  position (`celestial_sun_for`, :208), so the planet under you and the Moon overhead each get the
  right side lit. The camera's own sun is the Sun after the air's transmittance, and is released to
  full strength above the air (`released_camera_sun`, :245). `camera_day_factor` (:116) turns the
  Sun's height into a 0 to 1 day factor, `(mu + 0.02) / 0.27`.
- **The Moon** (`moon_fill`, :62): the one fill slot is moonlight since v0.1104. Its strength is
  night x moon risen x phase, between `NIGHT_FLOOR_I` (0.12, a moonless night) and `MOON_FULL_I`
  (0.26, a full moon), coloured `MOON_RGB`. The fill is gated on type-12 terrain by the Sun's angle so
  it cannot light the day side (`smoothstep(-0.08, 0.12, sun_ndl)` in `frag_tail`).
  Checked against the code 2026-12-22: that gate falls with the Sun's height, so on flat planet ground it
  shuts the moonlight out at NIGHT, a fault to fix (renderer-roadmap.md, O2).
- **What shows by day**: `sky_disc` (:292) picks the daytime Moon to show through the blue sky;
  `fog_share` (:334) and `dome_cover` say how much fog and air hide it.

`frame_sky_light.rs:232` sets the Sun's intensity to 2.5, or 0 when the construction page's
"Sun / global light (off = local lights only)" checkbox is off (`gi_enabled`, not saved). While
building, the construction editor can swap the light's direction for a chosen hour
(`construction_sun_override`) without moving the drawn Sun.

### 2.3 Sky light and the floor

Since v0.1104 the sky lights everything under it: `sky_ambient` reads the sky-view table at the
zenith and the horizon (`SKY_ZENITH_W` = 0.65) and adds a ground bounce of 22% albedo
(`SKY_GROUND_BOUNCE`). Its exposure (`SKY_AMBIENT_LUT_SCALE` = 0.24 of the drawn sky's) is derived,
not guessed: `sky_ambient.rs` calibrates it so a clear sky gives 15% of the direct Sun as diffuse
light (`CLEAR_SKY_DIFFUSE_FRACTION`), the middle of the measured clear-sky band. Under no sky (ship
interiors, deep space) the indirect term is exactly `AMBIENT_FLOOR` = (0.005, 0.005, 0.006), and the
test `zero_sky_is_bit_exactly_the_old_ambient_floor` holds that. A full shadow therefore shows only
sky light, which reads cool and blue (`a_noon_shadow_lands_in_the_physical_band_and_is_blue`);
"Shadow strength" below 1 lets sunlight leak into shadows.

### 2.4 Room lights

**Types are data.** `data/lighting/light_types.ron` lists each kind (`ceiling_panel`, `hall_panel`,
`warm_lamp`, `post_lamp`, `cool_panel`, `spotlight`, `strip`) with its colour, intensity, range, cone angles, strip length
and electrical watts; the watts of the home's own lights and its pod's feed the house power meter
(`ShipStructure::lighting_watts`; the rest of the ship's lamps are on no home's meter), not the brightness. `LightKind` is a
closed set because each kind is shader work: `Point`, `Spot` (a real cone, v0.639), `Bar` (a line
light since v0.786: the shader takes the closest point on the segment) and `Emissive` (still drawn
as a point).

**Which lights exist.** `home_lights` (`home_meshes.rs:3334`) takes every placed light of every zone
of the home (`placed_room_lights`, :3386, with per-instance colour, intensity and range overrides; a
strip becomes several line segments sharing its intensity). With none placed, and the global-light
checkbox on, each room gets an automatic light sized to the room. A lit neighbour's plot adds its
design lights. `frame_world_passes.rs` adds a green or red light at each energy door, sorts all
lights by how far the camera is outside each light's reach (distance minus range), and keeps 256, or
2048 with "Many lights at once" on.

**How they are evaluated.** `set_point_lights` (`src/renderer/mod.rs`) writes every light into a
storage buffer that doubles when it fills; nothing in the renderer caps the count. Each light
attenuates as `intensity / (1 + d^2) * max(1 - d / range, 0)`, spots fade between their inner and
outer cones, and far lights are rejected early.

**A pixel asks only the lamps that can reach it** (checked against the code 2026-12-23). One box round
every lamp's reach (`light::reach_rows`, BUG-631) lets a pixel outside it skip them all. Inside it,
the box is cut into 64 slices along each of its three sides, and each slice lists the lamps whose
reach touches it (`src/renderer/lamp_slabs.rs`, BUG-685); a pixel weighs only the lamps in all three
of its slices. This is the ordinary way, with "Many lights at once" off and up to 256 lamps. It leaves
no lamp out, so it changes no pixel, and it serves mirrors and camera screens as well as the main view.

With "Many lights at once" on, `light_tiles.rs`
bins every light's sphere into a 16 x 9 grid of screen tiles on the CPU (at most 64 per tile,
v0.951), and each pixel loops only its tile's list. That setting is for a scene of more than 256
lamps; with fewer it saves no time. The tiled loop skips indices at or past the
pass's declared light count (v0.1155), which fixed interior lights glowing on the night terrain.

### 2.5 Bounced light indoors (room GI)

Ship and home interiors get per-room irradiance probes in the rooms nearest you; rooms farther away
show one colour each, worked out from their own lamps and windows (the setting's own words). The design,
budgets and limits are [room-gi.md](room-gi.md). Setting: "Bounced light detail", whose levels and
video memory (`max_probes x 3,392 B + 712,800 B`) are `data/gui/bounced_light_detail.json`.

### 2.6 Shadows

- **The far sun map**: 4096 x 4096 over 3 km (`SUN_SHADOW_MAP_SIZE`, `SUN_SHADOW_EXTENT_M` = 1500,
  `src/renderer/mod.rs:165-167`), about 0.73 m a texel, for terrain, plants and buildings. Setting:
  "Sun shadows".
- **The near sun tile and room light shadows** share one atlas (`local_shadows.rs`, 2026-11-10): one
  near sun tile (2048 texels over 32 m on Full, about 1.6 cm a texel) multiplied into the sun term
  (`sun_shadow_offset`, `00-bindings-vertex.wgsl:601`), and tiles for the room lights that matter
  most where you look. Levels are `data/gui/shadow_levels.json` ("takes effect at the next start").
  Setting: "Room light shadows" (Off, Simplified, Full). Plans: [local-light-shadows.md](local-light-shadows.md)
  and [sun-cascades.md](sun-cascades.md).
- **Clouds** shade the ground through the cloud coverage field (v0.898) and
  [cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md). Checked against the code 2026-12-22: only
  textured terrain, by up to 35%. The Sun's own strength is the same in a storm, so everything else stays
  in full sun (renderer-roadmap.md, O1).

### 2.7 The order in `frag_tail`

`frag_tail` (`80-fragment-shared.wgsl:349`) is the one lighting ending every material class
calls: the Sun term (Cook-Torrance GGX, `evaluate_light`, `50-brdf.wgsl:11`) times its shadows and a
terminator gate (v0.1052, so the night side of a planet takes no sun); the shadow tint; light
through frosted film; the Moon fill; the room lights; the indirect term (sky or floor, plus room GI
indoors, times the material's `ao`, which occludes the hemisphere and nothing else, v0.1104);
emission; screens (type 24) replace the result; aerial haze (`aerial_apply`) and the underwater fog;
then the tonemap. Screen-space ambient occlusion (`ssao.rs`, v0.901, rebuilt v0.1100 for BUG-062) is
a separate full-screen pass after the light shafts that darkens creases and tree bases in the
celestial pass's colour (terrain and vegetation). Setting: "Ambient occlusion".

### 2.8 Exposure and tonemapping

There is no exposure control. Each material ends with a fixed ACES curve fit (a = 2.51, b = 0.03,
c = 2.43, d = 0.59, e = 0.14) inside `frag_tail`, written into a linear Rgba16Float scene target
([hdr-scene-target.md](hdr-scene-target.md), increments 1 to 4, built 2026-09-28). The present pass
(`assets/shaders/present.wgsl`) dithers once and adds the Sun's glare by undoing the curve,
adding, and reapplying it; its `aces_inv` is kept in lockstep with `aces_inverse`
(`80-fragment-shared.wgsl:686`). Increment 5,
"the one tonemap" (linear radiance behind a runtime flag), is next. Several fixed exposures live in
the sky and water code (`ATMO_EXPOSURE` 4.0, `SKY_LUT_EXPOSURE` 15, `WATER_SKY_LUT_EXPOSURE` 15).

## 3. Data and modding

- `data/lighting/light_types.ron`: add an entry (id, name, kind, colour, intensity, range, cone or
  length, watts) and it is placeable. It is compiled in (`include_str!` in `light.rs:65`): a change
  takes a rebuild, which falls short of the "moddable with a text editor" rule.
- `data/gui/shadow_levels.json` and `data/gui/bounced_light_detail.json`: the shadow and probe
  levels, their sizes and their words; read at start.
- Graphics settings in "Light and sky" (`data/gui/graphics_settings.ron:124` onward): Sun shadows,
  Room light shadows, Many lights at once, Bounced light detail, Shadow strength, Aerial haze
  strength, Light shafts, Sun glare, Ambient occlusion. Each row names what it costs.

## 4. Interfaces

- `Renderer::set_sun_light`, `set_fill_light`, `set_point_lights`, `update_light_tiles`: called once
  a frame from the engine's sky and world-pass stages.
- `light::gpu_packed` / `gpu_packed_with_slabs`: the 64-byte GPU light layout, shared with the
  room GI probe update (which rewrites the buffer with each light's floor-slab run).
- `light::light_type(id)`: lookup by id for placed lights.

## 5. Rules that must stay true

- **The CPU twins move with the shader**: `key_lights.rs` with `body_sun`/`layer_sun`,
  `sky_ambient.rs` with `sky_ambient`; the lockstep tests fail otherwise.
- **No light cap in software**: the count is bounded by the storage buffer and the 256/2048 list,
  and the F2 overlay shows the live count against the frame rate.
- **Each pass honours its own light count**, tiled or not (v0.1155).
- **No sky means exactly the floor**: interiors must stay bit-identical to `AMBIENT_FLOOR` with no
  sky.

## 6. Limits and known gaps

- **Render units, fixed exposure**: no lumens or lux, no eye adaptation, so night and twilight are
  darker than life (BUG-141 in [atmosphere-and-sky.md](atmosphere-and-sky.md)).
- **Emissive surfaces do not light their surroundings** (a TV, a screen, lava); `Emissive` lights
  resolve to points, and only the energy door adds a light, hard-coded in `frame_world_passes.rs`.
- **The global-light checkbox** is construction-page only, unsaved, and its label is an English
  string in code (`construction.rs:815`), outside `data/i18n/en.json`.
- **Bloom** (`bloom.rs`) is dormant.
- **Stale comments** (code this document cannot edit): the header of `light.rs`
  says the shader "evaluates up to 8 lights" and that bars render as points (both
  untrue since v0.782 and v0.786); `frame_world_passes.rs:107` says "up to 8 nearest";
  `frame_sky_light.rs:25` says the default restores "the cool fill (0.6)", deleted in v0.1104.
- **Unresolved here**: `celestial.rs:128` writes the live light count into the celestial pass's
  uniform (v0.976, so room lights reach the planet terrain), while the v0.1155 comment in
  `frag_tail` says that pass's count is 0. Which is current was not settled by reading.

## 7. What is next

Written plans: [renderer-roadmap.md](renderer-roadmap.md) section 6 and rung 5 (5a photometric
units, a physical camera and eye adaptation, with every fixed exposure retired into the one camera;
5b bloom; 5c HDR displays), after the one tonemap of [hdr-scene-target.md](hdr-scene-target.md).
The operator agreed to the one-time re-tune of every lamp and the sky that real units will need
(roadmap, "His answers": "Yes."). More near-sun tiles, soft shadows and glass are increments 2 to 4
of [sun-cascades.md](sun-cascades.md); the later rungs of room light shadows are in
[local-light-shadows.md](local-light-shadows.md).

## 8. Where to look

- A surface too dark or too bright: `frag_tail`, then the source's own file in the table of 2.1.
- Night too black or too lit: `key_lights::moon_fill` and its tests
  (`night_is_lit_by_the_moon_and_floored_when_there_is_none`, `daylight_has_no_fill_at_all`).
- Shadows too blue or too weak: `sky_ambient.rs` tests and the "Shadow strength" setting.
- A lamp not lighting: the 256/2048 truncation and the tile cap in `frame_world_passes.rs` and
  `light_tiles.rs` (tests `enclosing_light_reaches_every_tile`, `side_light_stays_on_its_side`).
- History: BUG-057 (the night side glowed from four unlit-light leaks, fixed v0.1083.0), BUG-061
  (strip-light endpoints tracked the player, fixed v0.1095.0), BUG-062 (the ambient occlusion aura
  round every tree, fixed v0.1100.0), in `docs/BUGS.md`.
