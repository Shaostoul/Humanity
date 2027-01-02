# Atmosphere and sky: the air, the Sun, the Moon and the stars as drawn

**Status (2026-12-11):** Built: every body of the solar system at its true position on the real
date (the map sync); planets' air as a scattering shell seen from anywhere (v0.807, 2026-07-11),
with the Hillaire sky tables taking over from inside the air (v0.948, 2026-07-24); the Sun as a body
of true size with limb darkening and camera glare (v0.1543, 2026-10-22); the Moon lit by the Sun
and visible by day; three star catalogues and a Milky Way glow baked from real starlight; a real
twilight, blue overhead and orange toward the Sun, and the star layers' fades with it (BUG-141,
2026-12-22); auroral ovals; aerial haze and weather fog; light shafts (v0.895). Not built: axial tilt, Saturn's rings, other planets' moons, and everything in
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
sections 2.3 and 2.7. Earth's axis leans by its real 23.4 degrees (`cosmos::earth_equator`,
2026-12-24), so the noon Sun over Silverdale stands 19 degrees up at Christmas and 66 in June, the days
are short and long with it, and the Moon and the planets have their real heights. The stars stand still
in the world's frame. The date is the world's own ([game-clock.md](game-clock.md), "The calendar").
Tests: `the_noon_sun_is_low_in_december_and_high_in_june`, `the_sun_has_the_right_height_on_every_date`.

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

**The sky tables (inside the air, 2026-12-22).** Following Hillaire 2020, `sky_view.rs` draws three small
pictures on the graphics card every frame the camera is near a planet with air
(`assets/shaders/sky_view_lut.wgsl`, a transcription of the tested CPU twin `atmo_luts.rs`):

1. **Second light** (96 x 32): what the air gives other air after the first bounce, for each height and Sun
   angle, every later bounce summed as a geometric series.
2. **The sky** (200 x 100): how bright it is in each direction from the camera, in 32 steps along each line.
   Every step asks where the Sun stands at ITS place and whether the planet is in the way there. With the
   Sun 8 degrees down the ground is in the planet's shadow and the air 60 km up is not, and that air is
   what lights a dusk. Until this day the march used the Sun's angle at the camera for the whole line, and
   the sky went black together 8.6 degrees down.
3. **The sky's light added up** (7 texels, kept as the sky picture's last row): the light on level ground, and
   the six numbers that give the light on a surface facing any way, with the ground's own light from
   below (Ramamoorthi and Hanrahan 2001). A wall that faces a sunset is lit orange, its other side blue.

**Ozone** is what makes a dusk blue overhead: the low Sun's light crosses the ozone layer sideways, and
ozone takes out the orange (Hulburt 1953). `ozone` in a planet's file is how much, 1 for Earth's.

**Haze** (dust, salt, droplets) is what whitens a sky low down and round the Sun. `haze` in a planet's file
is its optical depth straight down: 0.065 for Earth, a clear day. With it a high Sun gives 95,000 to 103,000
lux square on and the sky 11,000 to 16,000 lux on open ground (worked out by `atmo_luts.rs` itself, the Sun 25
to 80 degrees up), inside what is published for a clear day: 32,000 to 100,000 for direct sunlight and 10,000
to 25,000 for daylight out of the Sun (Wikipedia's "Lux", read 2026-12-23), about 120,000 and 20,000 at noon in
its "Daylight". Until 2026-12-23 it was one number in the shaders for every world, 0.01 on Earth, and the
sky over a noon desert drew navy. The march for views from space has one height for air and haze alike, so it
takes the share of the haze that stands where the planet's edge is seen (`ATMO_MIE_H_RATIO`).

The tables hold light for a Sun of strength 1 as fourth roots, because a dusk is a billion times dimmer than
noon. Everything that needs the sky reads them through one file, `assets/shaders/pbr/08-sky-light.wgsl`: the
drawn sky (`sky_table`), the light in the shade (`sky_on`, `sky_level`), the sea's mirror, the clouds' shaded
sides, the haze and fog (`haze_light`), and the rooms' probes (`room_probes_update.wgsl`, its own copy).
None has an exposure of its own, so a sky that dims dims what it lights by the same step. While the Moon
leads ([lighting.md](lighting.md), 2.2) pictures 2 and 3 are drawn a second time for it, in the rows under
the first (`MOON_ROW`), and `sky_at`, `sky_on` and `sky_level` add the two: a moonlit sky is the day's own
sky, blue and 500,000 times dimmer. From low in
the air the drawn sky is this table; toward orbit it hands over to the march of the shell
(`(1 - max(w_alt, w_far))`), which has one bounce, a flat term for the rest, and no ozone.

What the model gives against what has been measured (`atmo_luts_tests.rs`; light on level ground, clear
sky, no Moon):

| The Sun | This sky | Published |
|---|---|---|
| 0.8 degrees down (sunset) | 680 lux | 400 lux |
| 6 down (end of civil twilight) | 8.1 lux | 3.4 lux |
| 12 down (end of nautical) | 0.008 lux | under 0.03 lux |
| night, no Moon | 0.0006 lux | 0.002 lux with airglow |

**What reaches the ground.** `frame_sky_light::run` colours the Sun by the air on its way to the camera
(`AirParams::sun_colour`), and dims it by how much of its disc is above the ground's edge
(`atmo_luts::sun_share`), so the light reddens at sunset and goes out as the disc sinks. The result goes to
the renderer as the sun light (`CELESTIAL_SUN_I`, 128,000 lux above the air). Above the air the camera's
sun is released to the full colour (`released_camera_sun`).

### 2.3 Haze, fog and light shafts

- **Aerial perspective** (distant land fading into the sky): `frame_sky_light.rs` computes an
  extinction of `strength x 2.2e-5 /m x exp(-altitude / H)` (about 45 km visibility at sea level at
  strength 1), capped at three scale heights; what it fades to is the sky's own light just over the horizon
  that way (`haze_light`), so a far ridge fades into the sky behind it; the shader's
  `aerial_apply` (`90-fragment-main.wgsl:142`) applies it to everything but sky bodies. Setting:
  "Aerial haze strength" (0 clear, 1 earthlike, 2 misty).
- **Weather fog**: the current weather condition sets a minimum visibility and a tint (Fog 60 m,
  Sandstorm 90 m, Snow 400 m, Storm 900 m, Rain 1500 m; the table is code, `frame_sky_light.rs:363`),
  turned into extinction by Koschmieder's law (`ln 50 / visibility`) in a ground layer with a 700 m
  scale height. The fog is lit by the Sun and the whole sky and shows its own colour, so it is dark at
  night. Fog reaches the sky too (v0.1060) and hides the Moon and stars by its depth
  (`key_lights::fog_share`).
- **Light shafts**: `godrays.rs` (v0.895) marches the depth buffer toward the Sun after the
  celestial pass. Setting: "Light shafts" (0 turns the pass off). They are as strong as the air above the
  eye is hazy (`haze_above`, 2026-12-27; haze stays near the ground, a third every 1.2 km on Earth): full on the ground, under half at 1 km, next to nothing from 5 km on.
- **Clouds** are their own system: [clouds.md](clouds.md), [clouds-depth.md](clouds-depth.md),
  [cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md).

### 2.4 The Sun

Since v0.1543 (2026-10-22) the Sun is a body, not a glow (`src/renderer/sun_disc.rs`): its true
angular size, `asin(R / d)` (0.533 degrees at 1 AU); limb darkening by Hestroffer and Magnan 1998
(`LIMB_ALPHA`); its colour from the solar spectrum (`SUN_FLUX_RGB`); its surface brightness set so
the disc's total equals the sun light's intensity; a faint Baumbach corona. It is drawn as material
type 17 in the celestial transparent list, and where air lies in front the atmosphere shell draws it
(`sky_disc_cover`, `30-atmosphere.wgsl:1173`). The glare round it is the Airy diffraction of the
camera's opening: `sun_glare.rs` measures how much of the disc is visible (64 depth taps into a 1 x 1
target) and `present.wgsl` adds the glare (`sun_glare_at`, `sun_glare.wgsl`). The eye counts it too
(lighting.md 2.8), or at night's exposure it would be a white veil over everything. A Sun out of the picture
throws less in the further round it stands and nothing from behind the lens; aboard the ship the hull is in
its way. Setting: "Sun glare: camera opening (mm)"
(default 30 mm). Granulation and prominences are not drawn.

### 2.5 The Moon

The Moon is drawn at its true position with its IAU rotation, so it keeps its real near side to
Earth with libration (BUG-212's follow-up, 2026-10-21). It is lit by the Sun in the same shader as
every body (`body_sun()`, `80-fragment-shared.wgsl:243`; CPU twin `key_lights::celestial_sun_for`),
so its phase is real. By day it shows through the blue sky while the stars stay hidden
(`key_lights::sky_disc`, `key_lights.rs:292`). At night it is the scene's leading light, in
the Sun's place (`key_lights::leading_moon`, described in [lighting.md](lighting.md)), and lights the air as
the Sun does by day: a full Moon's sky is a dim blue that hides the Milky Way and the fainter stars
(`sky_frame::moonlit_as_twilight_deg`).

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

**Which stars show.** Under a planet's air a star has the light it really sends (`stars::star_light`: 2.54 millionths
of a lux for magnitude 0, a hundredth of that for every five magnitudes more), all of it in one pixel, seen by eyes used
to the place. So the sky hides the ones it outshines: down to the sixth magnitude on a moonless night, about the fourth
under a full Moon, the brightest alone at dusk, few beside a street's lamps. In space, where nothing is near their light,
every star down to magnitude 6.5 is drawn white, as a choice: eyes used to a sunlit hull would see none.

**Twilight fades** (`sky_frame.rs`): the glow, the constellations' lines and the halos fade by the Sun's depth below the
horizon at the naked-eye limits (`NAKED_EYE`): the Milky Way between 18 and 12 degrees down, the lines
between 18 and 7, the halos between 10 down and sunrise. Until 2026-12-22 they were held later, to carry
the frame through the black stretch of BUG-141. Above 60 to 120 km the fades ease to full. The star directions use the equatorial frame fixed
by BUG-139 (v0.1452, 2026-10-04): test `polaris_stands_due_north_at_the_latitude_all_night`.

### 2.7 Aurora

Auroral ovals are regions of the environment buffer (`data/environment/region_kinds.ron`, pushed
by `env_regions::push_auroral_ovals` from `frame_shells.rs:420`) and are drawn by the emission pass
(`assets/shaders/pbr/95-emission-pass.wgsl`, 2026-09-27), a fullscreen additive pass for light
emitted between 95 and 325 km. The curtains themselves are `31-aurora.wgsl` (2026-12-26): thin,
folded, with rays, found where a line of sight crosses them; `src/renderer/aurora.rs` says how
strong they are now, from calm to a storm. The pass runs at one of two points chosen by the camera's height: from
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
  aurora's ring angles and altitudes, and how strong, folded and rayed it is (`aurora`, two sets of numbers:
  `show` and `real`).
- `ozone` in a planet's file: how much ozone, 1 for Earth's 300 Dobson units, 0 for none (the default).
- `haze` in a planet's file: the haze's optical depth straight down, 0.065 for a clear day on Earth (the
  default), 0.02 for very clean air, 0.3 for a thick summer haze. The planet tuner has sliders for both.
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
  `sun_disc.rs`, `atmo_luts.rs`).
- **The Sun's brightness is the light's**: the disc's surface brightness is derived from
  `CELESTIAL_SUN_I`, never set on its own.

## 6. Limits and known gaps

- **The dusk is twice as bright as measured** 6 degrees down (the table in 2.2): the model has no haze
  high up and one kind of ground. From orbit the thin limb is still the one-bounce march, without ozone.
- **A moonlit night has a black sky**: only the Sun lights the air. The stars and airglow are a flat 0.0002
  nits (`NIGHT_SKY`).
- **No axial tilt**, no seasons in the Sun's path; the Moon's face turns by the real clock while
  Earth turns by the game clock, so on a faster game day the Moon's phase drifts from the hour.
- **No rings and no other moons**: Saturn draws without rings (`frame_sky_body.rs`'s header
  mentions rings, but no ring code was found), and only our Moon is drawn.
- **Orbit rings cross the sky** as faint lines from the ground too; whether the sky draws them is
  an open question in `docs/PRIORITIES.md`.
- **Stale comment**: `atmosphere.rs` says the rendering lives in `pbr_simple.wgsl`, a file replaced
  by the numbered parts in `assets/shaders/pbr/`.

## 7. What is next

Written plans, not this writer's: [renderer-roadmap.md](renderer-roadmap.md) section 0 (its rows O1 to O12
are the outdoor list). [sky-spectrum-and-senses.md](sky-spectrum-and-senses.md) plans the
sky in every band (HiPS tiles from radio to gamma), famous objects, the held-key constellation
highlight, star portraits and augmented senses, in rungs 0 to 18 (its section 15).

## 8. Where to look

- Wrong sky colour from the ground: `atmo_luts.rs` and its tests, `sky_view_lut.wgsl`, `08-sky-light.wgsl`, the blend near
  `30-atmosphere.wgsl:910`; from orbit: `atmosphere_scattering` and `atmosphere.rs`.
- Wrong Sun colour on the ground or a black terminator: `frame_sky_light.rs` and
  `key_lights.rs` (tests `from_low_orbit_over_the_night_side_the_frame_body_is_lit_by_the_sun`,
  `a_daytime_moon_shows_through_the_blue_sky`).
- Stars in the wrong place: `sky_frame.rs` (tests over Silverdale's dawn sky) and `stars.rs`.
- The Sun's disc or glare: `sun_disc.rs`, `sun_glare.rs`, `present.wgsl`.
- History: BUG-139 and BUG-140 (fixed 2026-10), BUG-212 (fixed 2026-10-21), BUG-141 (fixed 2026-12-22), in
  `docs/BUGS.md`.
