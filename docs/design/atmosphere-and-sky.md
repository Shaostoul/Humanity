# Atmosphere and sky: the air, the Sun, the Moon and the stars as drawn

**Status (2026-12-11):** Built: every body of the solar system at its true position on the real
date (the map sync); planets' air as a scattering shell seen from anywhere (v0.807, 2026-07-11),
with the Hillaire sky tables taking over from inside the air (v0.948, 2026-07-24); the Sun as a body
of true size with limb darkening and camera glare (v0.1543, 2026-10-22); the Moon lit by the Sun
and visible by day; three star catalogues and a Milky Way glow baked from real starlight; twilight
fades for the star layers; auroral ovals; aerial haze and weather fog; light shafts (v0.895). Not
built: eye adaptation (the frame has one fixed exposure, so the sky stays black through nautical
twilight, BUG-141, open), axial tilt, Saturn's rings, other planets' moons, and everything in
[sky-spectrum-and-senses.md](sky-spectrum-and-senses.md) (a design of 2026-12-08; nothing built).

**Code:** `src/engine/frame_sky.rs` (the sky stage), `frame_sky_body.rs` (one body),
`frame_shells.rs` (air and cloud shells), `frame_sky_light.rs` (the Sun and Moon as lights, haze,
fog), `src/renderer/atmosphere.rs`, `atmo_luts.rs`, `sky_view.rs`, `sky_frame.rs`, `sun_disc.rs`,
`sun_glare.rs`, `stars.rs`, `key_lights.rs`, `godrays.rs`; shaders `assets/shaders/pbr/30-atmosphere.wgsl`,
`assets/shaders/sky_view_lut.wgsl`, `assets/shaders/present.wgsl`. **Data:** `data/planets/*.ron`
(the air), `data/star_systems/sol.json` (the bodies), `data/stars.bin`, `data/galaxy_glow.png`,
`data/constellations.json`, `data/environment/region_kinds.ron` (aurora). **Related:**
[world-frames-and-coordinates.md](world-frames-and-coordinates.md) (where the bodies are and which
clock turns them), [game-clock.md](game-clock.md), [lighting.md](lighting.md),
[water-rendering.md](water-rendering.md), [hdr-scene-target.md](hdr-scene-target.md),
[renderer-roadmap.md](renderer-roadmap.md), [environment-fields.md](environment-fields.md).

## 1. What it is for

The sky is the same solar system the Maps page shows, drawn around the player: the real Sun, Moon,
planets and stars where they are tonight, and each planet's air scattering light the way real air
does, seen from the ground, from orbit or from a station. It also decides where the light comes
from: the Sun's direction and colour after the air, and the Moon's light at night, both handed to
[lighting.md](lighting.md).

## 2. How it works

### 2.1 Where the bodies are, and the time of day

`frame_sky::run` (`src/engine/frame_sky.rs:9`) reads the real clock as seconds since J2000 and
places every body from `humanity_core::cosmos` (Keplerian elements from `sol.json`), Earth-centred.
Earth's own turn comes from the game clock instead, so the hour slider moves the Sun on the ground;
every other body turns by its own rotation elements. The full account, with the two clocks and the
hull frame aboard the station, is [world-frames-and-coordinates.md](world-frames-and-coordinates.md)
sections 2.3 and 2.7. The engine has no axial tilt: the Sun stays on the celestial equator
(`sky_frame.rs` says so), so seasons and the Sun's height through the year are not modelled, and the
planets sit up to 23.4 degrees off their real declination.

`frame_sky_body::run` (`frame_sky_body.rs:11`) draws the Sun, the bodies whose parent is the Sun,
and our Moon; other planets' moons return early (:19). A body small on screen is a sphere floored at
a minimum apparent size (`radius.max(dist * 0.0028)`, the Sun excepted); a heightmap planet near
enough is the chunked terrain of [planet-terrain.md](planet-terrain.md). Earth, the one world with
both a heightmap and an albedo grid, is drawn with per-pixel imagery (material type 12); Mars, the
Moon and Pluto have a planet RON and are drawn with per-face colours from their albedo grids;
Jupiter, Saturn, Uranus and Neptune use procedural band materials (type 18, v0.905,
`world_load.rs`); every other body takes one of four flat colours by body type
(`frame_sky_body.rs`, near line 1659).

### 2.2 The air: two models, blended

**The scattering shell (every view).** A planet whose RON gives `atmosphere_color` and
`atmosphere_scale` gets an atmosphere dome (`frame_shells.rs`, near line 1115), a fixed level-5
icosphere at `1 + 2 x atmosphere_scale` of the radius (Earth's 0.015 puts the top near 191 km). With
"Scattering atmosphere" on it is material type 14: `atmosphere_scattering`
(`30-atmosphere.wgsl:756`) integrates Rayleigh and Mie single scattering along each view ray in 12
steps with Chapman optical depth (an O'Neil-class model), plus a small flat multiple-scattering
stand-in (`ATMO_MS_ISO` = 0.07). The colour in the RON sets the optical depths: each channel's
Rayleigh depth is `rgb x alpha x 0.6`, so Earth's (0.17, 0.41, 1.0, 0.5) gives (0.051, 0.123, 0.30).
The CPU twin is `src/renderer/atmosphere.rs`; `wgsl_atmo_constants_stay_in_sync` holds the two in
lockstep. With the setting off the dome is type 13, a Fresnel tint. The dome and the cloud deck are
drawn only when the body is at least 8 pixels across, and their order flips with the camera: inside
the air the dome draws before the deck, outside after it (v0.997).

**The sky tables (inside the air).** Following Hillaire 2020, `atmo_luts.rs` builds a transmittance
table (256 x 64) and a multiple-scattering table (32 x 32) on the CPU for the planet the camera is
locked to, and `sky_view.rs` renders a 200 x 100 sky-view table on the GPU each frame from them
(`sky_view_lut.wgsl`, v0.947). From low in the air the shell blends this table in (stage 3c, v0.948)
with weight `(1 - max(w_alt, w_far))` times the table's gate, at `SKY_LUT_EXPOSURE` = 15, so the
ground view gets real multiple scattering while the view from orbit stays on the analytic shell.
`Renderer::update_atmo_luts` (`src/renderer/mod.rs:2415`) rebuilds the two CPU tables only when the
planet's parameters change; with the reuse switch off it rebuilds them every frame, which read 66 ms
a frame on 2026-11-13 by its own comment. Checked against the code 2026-12-22: the sky-view table treats the
air as flat, has no ozone, and stops with the Sun 8.6 degrees down, so twilight comes out too dark and never
blue overhead (renderer-roadmap.md, O4).

**What reaches the ground.** `frame_sky_light::run` (`frame_sky_light.rs:10`) tints the Sun by the
air's transmittance along its path (`atmosphere::sun_transmittance`), so the light reddens at sunset
and goes out below the horizon, and hands the result to the renderer as the sun light (intensity
2.5, `CELESTIAL_SUN_I`). Above the air the camera's sun is released to the full colour
(`released_camera_sun`).

### 2.3 Haze, fog and light shafts

- **Aerial perspective** (distant land fading into the sky): `frame_sky_light.rs` computes an
  extinction of `strength x 2.2e-5 /m x exp(-altitude / H)` (about 45 km visibility at sea level at
  strength 1), capped at three scale heights, with a sky colour from the Sun's height; the shader's
  `aerial_apply` (`90-fragment-main.wgsl:142`) applies it to everything but sky bodies. Setting:
  "Aerial haze strength" (0 clear, 1 earthlike, 2 misty).
- **Weather fog**: the current weather condition sets a minimum visibility and a tint (Fog 60 m,
  Sandstorm 90 m, Snow 400 m, Storm 900 m, Rain 1500 m; the table is code, `frame_sky_light.rs:363`),
  turned into extinction by Koschmieder's law (`ln 50 / visibility`) in a ground layer with a 700 m
  scale height. Fog reaches the sky too (v0.1060) and hides the Moon and stars by its depth
  (`key_lights::fog_share`).
- **Light shafts**: `godrays.rs` (v0.895) marches the depth buffer toward the Sun after the
  celestial pass. Setting: "Light shafts" (0 turns the pass off).
- **Clouds** are their own system: [clouds-depth.md](clouds-depth.md),
  [cloud-far-rung.md](cloud-far-rung.md), [cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md).

### 2.4 The Sun

Since v0.1543 (2026-10-22) the Sun is a body, not a glow (`src/renderer/sun_disc.rs`): its true
angular size, `asin(R / d)` (0.533 degrees at 1 AU); limb darkening by Hestroffer and Magnan 1998
(`LIMB_ALPHA`); its colour from the solar spectrum (`SUN_FLUX_RGB`); its surface brightness set so
the disc's total equals the sun light's intensity; a faint Baumbach corona. It is drawn as material
type 17 in the celestial transparent list, and where air lies in front the atmosphere shell draws it
(`sky_disc_cover`, `30-atmosphere.wgsl:1173`). The glare round it is the Airy diffraction of the
camera's opening: `sun_glare.rs` measures how much of the disc is visible (64 depth taps into a 1 x 1
target) and `present.wgsl` adds the glare (`sun_glare_at`). Setting: "Sun glare: camera opening (mm)"
(default 30 mm). Granulation and prominences are not drawn.

### 2.5 The Moon

The Moon is drawn at its true position with its IAU rotation, so it keeps its real near side to
Earth with libration (BUG-212's follow-up, 2026-10-21). It is lit by the Sun in the same shader as
every body (`body_sun()`, `80-fragment-shared.wgsl:243`; CPU twin `key_lights::celestial_sun_for`),
so its phase is real. By day it shows through the blue sky while the stars stay hidden
(`key_lights::sky_disc`, `key_lights.rs:292`). At night it is the scene's fill light
(`key_lights::moon_fill`, :62, described in [lighting.md](lighting.md)).

### 2.6 Stars, the Milky Way and constellations

`src/renderer/stars.rs` draws the stars as points in a rotation-only view before anything else,
into a target cleared to black (`frame_world_passes.rs`, the star pass near line 38). Three
catalogue tiers, chosen by Settings "Catalogue to load" (Auto takes the largest installed;
`HUMANITY_STAR_TIER` overrides):

| Tier | File | Stars | How you get it |
|---|---|---|---|
| Standard | `data/stars.bin` | about 120,000 (HYG) | shipped; `just build-stars` (`scripts/build-stars-bin.js`) |
| Extended | `stars-athyg.bin` | about 2.5 million (ATHYG) | in-app download, 37,412,217 bytes |
| Ultra | `stars-gaia25m.bin` | Gaia extraction | in-app download, 252,662,356 bytes |

Downloads come from the `assets-stars-1` GitHub release. Each star is a packed 12-byte vertex; a
catalogue larger than the GPU's buffer limit keeps its brightest stars and logs it. Behind the
points, the **Milky Way glow** is `data/galaxy_glow.png` (8192 x 4096, shipped), the integrated
light of the catalogue baked by `scripts/build-galaxy-glow.js`; "Glow picture:" Ultra downloads a
16384 x 8192 bake (512 MB of video memory against Standard's 128 MB, by the setting's own hint).
**Star halos** soften the brightest stars; **constellation lines** come from
`data/constellations.json`. With the Sun more than about 6 degrees up inside air the whole star pass
is skipped (`ipc::sky_daylight`, `src/engine/ipc.rs:2912`, v0.1059).

**Twilight fades** (`sky_frame.rs`): the glow, points and halos fade by the Sun's depth below the
horizon. Today they use `DRAWN_SKY` (glow fades between 11 and 5 degrees down, points between 8 and
1, halos between 5 down and 1.5 up), matched to the drawn sky so the stars carry the frame through
BUG-141's black stretch; the real limits are kept beside them as `NAKED_EYE` for when that bug is
fixed. Above 60 to 120 km the fades ease to full. The star directions use the equatorial frame fixed
by BUG-139 (v0.1452, 2026-10-04): test `polaris_stands_due_north_at_the_latitude_all_night`.

### 2.7 Aurora

Auroral ovals are regions of the environment buffer (`data/environment/region_kinds.ron`, pushed
by `env_regions::push_auroral_ovals` from `frame_shells.rs:420`) and are drawn by the emission pass
(`assets/shaders/pbr/95-emission-pass.wgsl`, 2026-09-27), a fullscreen additive pass for light
emitted between 99 and 190 km. It runs at one of two points chosen by the camera's height: from
above the emitting layer, after the cloud composite (nothing below can cover it); from below,
before the celestial transparent pass, so the air and an overcast deck cover it as they should
(`renderer::emission_pass`). Detail: [environment-fields.md](environment-fields.md).

## 3. Data and modding

- `data/planets/<world>.ron`: `atmosphere_color` (RGB sets the scattering colour, alpha the
  thickness), `atmosphere_scale` (shell height as a fraction of radius), `scale_height_m` (density
  falloff; default from `PlanetDef::scale_height_or_default`). Planet RON reloads while the game runs
  ([hot-reload.md](hot-reload.md)). A planet with no `atmosphere_color` has no air.
- `data/star_systems/sol.json`: the bodies' orbits and rotation.
- Star catalogues: `just build-stars` rebuilds `data/stars.bin` from `data/stars.csv`;
  `scripts/build-athyg-bin.js` and `scripts/build-gaia-bin.js` build the larger tiers from their
  sources; rebuild the glow with `node scripts/build-galaxy-glow.js` after a catalogue changes.
- `data/constellations.json`: the lines and their stories. `data/environment/region_kinds.ron`: the
  aurora's ring angles and altitudes.
- Not yet data: the weather fog table, the scattering constants and the twilight fade bands are
  code (each pinned by a test or a CPU twin).

## 4. Interfaces

- To lighting: `Renderer::set_sun_light(dir, colour, 2.5)` and `set_fill_light` (the Moon), called
  from `frame_sky_light.rs`; the sky-view uniform and `sky_body_params` (`update_material_params2`)
  for the bodies.
- To water: the sky-view table is the sea's sky mirror ([water-rendering.md](water-rendering.md)).
- To the present pass: the Sun's visibility texture for the glare.
- `key_lights.rs` holds the CPU twins the tests use for every sky decision (who lights a body, when
  the Moon shows by day, how fog covers it).

## 5. Rules that must stay true

- **Positions in f64 to the last step.** Body positions stay `DVec3` until `frame_sky_body` turns
  them into render offsets ([world-frames-and-coordinates.md](world-frames-and-coordinates.md)).
- **One sky for the game and the Maps page**: both read `humanity_core::cosmos`.
- **Every shader constant with a CPU twin moves with its twin** (`atmosphere.rs`, `key_lights.rs`,
  `sun_disc.rs`, `sky_ambient.rs`).
- **The Sun's brightness is the light's**: the disc's surface brightness is derived from
  `CELESTIAL_SUN_I`, never set on its own.

## 6. Limits and known gaps

- **No eye adaptation or auto exposure.** One fixed tonemap (see [lighting.md](lighting.md)), so a
  sky ten thousand times dimmer than day draws black: BUG-141 (open since 2026-10-04) has the sky
  black at 10 degrees below the horizon. Its text names the multiple-scattering table as the
  missing physics; that table now exists and the sky-view table samples it, so the remaining cause
  needs re-diagnosis (not done here). The corona is also too faint to see until adaptation exists.
- **No axial tilt**, no seasons in the Sun's path; the Moon's face turns by the real clock while
  Earth turns by the game clock, so on a faster game day the Moon's phase drifts from the hour.
- **No rings and no other moons**: Saturn draws without rings (`frame_sky_body.rs`'s header
  mentions rings, but no ring code was found), and only our Moon is drawn.
- **Orbit rings cross the sky** as faint lines from the ground too; whether the sky draws them is
  an open question in `docs/PRIORITIES.md`.
- **Stale comment**: `atmosphere.rs` says the rendering lives in `pbr_simple.wgsl`, a file replaced
  by the numbered parts in `assets/shaders/pbr/`.

## 7. What is next

Written plans, not this writer's: [renderer-roadmap.md](renderer-roadmap.md) section 6 (real light
units, a physical camera and eye adaptation, then bloom and HDR displays), after
[hdr-scene-target.md](hdr-scene-target.md)'s increment 5 ("one tonemap"); BUG-141's fix then moves
the star fades to `NAKED_EYE`. [sky-spectrum-and-senses.md](sky-spectrum-and-senses.md) plans the
sky in every band (HiPS tiles from radio to gamma), famous objects, the held-key constellation
highlight, star portraits and augmented senses, in rungs 0 to 18 (its section 15).

## 8. Where to look

- Wrong sky colour from the ground: `sky_view.rs`, `sky_view_lut.wgsl`, the blend near
  `30-atmosphere.wgsl:910`; from orbit: `atmosphere_scattering` and `atmosphere.rs`.
- Wrong Sun colour on the ground or a black terminator: `frame_sky_light.rs` and
  `key_lights.rs` (tests `from_low_orbit_over_the_night_side_the_frame_body_is_lit_by_the_sun`,
  `a_daytime_moon_shows_through_the_blue_sky`).
- Stars in the wrong place: `sky_frame.rs` (tests over Silverdale's dawn sky) and `stars.rs`.
- The Sun's disc or glare: `sun_disc.rs`, `sun_glare.rs`, `present.wgsl`.
- History: BUG-139 and BUG-140 (fixed 2026-10), BUG-212 (fixed 2026-10-21), BUG-141 (open), in
  `docs/BUGS.md`.
