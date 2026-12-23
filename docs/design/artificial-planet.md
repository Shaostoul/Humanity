# Agartha: the artificial planet (and per-planet physics in general)

> Created 2026-08-12 from operator direction. This is the doc that
> `terrain-detail.md` promised ("Agartha designs move to the artificial-planet
> doc when the story arc starts"). It covers two things that turned out to be
> the same engineering problem: making every planet's physical profile real,
> data-driven, and tunable in-game, and specifying the manufactured world the
> main story arc lands on.

**Checked against the code 2026-12-20:** `data/planets/agartha.ron` and Agartha's entry in
`data/star_systems/sol.json` match the decided spec below (they carried the 2026-08-13 values
until this date), and the rig vantage that frames the full disc moved out to 48,000 km
(`agartha-marble-48000km` in `tests/visual/vantages.json`) to keep the framing Earth gets at
12,000 km. Booted on the release build: the planet builds, a player stands on sand and walks at
14.70 m/s2 five kilometres above the nominal surface (the recorder's own reading; the old file
read 9.80 there). Three renderer faults seen on the way are older than this change, the same on
the old file booted fresh: BUG-583, BUG-584 and BUG-585.

**Checked against the code 2026-12-11:** the Planet Tuner and its live readout exist (v0.1120.0,
2026-08-13, `src/gui/pages/planet_tuner.rs`, Dev > Planet Tuner), and F2 shows the gravity applied
where you walk (v0.1121.0, 2026-08-13); ladder items 2 and 3 and the tuning section below said both
were still to build. The walk integrator's old `lib.rs` line pointer now names its file.

## Operator direction (2026-08-12, condensed)

The space-to-surface-to-underground experience should feel natural: gravity
transition, atmosphere, temperature, magnetic field, all of it, and all of it
readable in-game. At the same time the data model must allow UNREALISTIC
worlds on purpose (an Earth-sized world with crushing gravity, or the story
planet: a manufactured structure roughly twice Earth's physical size with
Earth-like surface gravity, possibly varying dynamically as you wander).
Values should be adjustable quickly, ideally live in-game; hot reload is the
preferred path over restarts.

**Revised 2026-12-20:** "I meant like 1.5x gravity with 3-5x size. Since it's manufactured we
could have it be kind of hollow. I'm not sure, I want it to be unique, not just a standard
planet." The world is now four times Earth's width at 1.5 g (the spec below).

## Agartha: the physical spec

**Decided 2026-12-20.** The operator asked for "1.5x gravity with 3-5x size", hollow and "unique,
not just a standard planet", then took the recommended middle of that range: "Let's go with your
recs for the open questions." What follows from it is in
[game-setting-and-intro.md](game-setting-and-intro.md) 10.5.6 and 10.5.9, and the three widths side by
side are in [its record](../history/2026-11-game-setting-and-intro.md), 10.5.6. The first spec, of
2026-08-12, was 2.0 times Earth's radius at 1.00 g and 4 Earth masses. This replaces it.

| Property | Value | Why |
|---|---|---|
| Radius | 25,484 km (4.0x Earth) | his "3-5x size", the middle |
| Surface gravity | 14.71 m/s2 (1.50 g) | his "1.5x gravity" |
| Implied mass | 1.43e26 kg (24x Earth) | g = GM/R^2: 1.5 times 4 squared |
| Mean density | about 2,070 kg/m3 (0.37x Earth) | 24x mass in 64x volume: his "lighter" |
| Speed for a low orbit | 19.4 km/s (2.45x Earth) | sqrt(gR) |
| Escape velocity | 27.4 km/s (2.45x Earth) | sqrt(2GM/R) |
| Surface area | 16x Earth (about 8.2 billion km2) | area scales with R^2 |

**The tell, and it is story gold.** Neptune is 3.9 times Earth's width and 17 times its mass, and
it is gas and ice with no ground to stand on
([NASA's Neptune fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html)).
A world as wide as Neptune with a solid desert under foot, 1.5 g at the surface and a third of
Earth's density is one nature does not make. Any spacefaring observer with a telescope and a moon
to watch can compute its mass and size and know something is wrong with it before ever landing.
The planet advertises its own artificiality to anyone doing physics homework, which fits "the
artificial planet IS the fleet's destination mystery" (terrain-detail.md).

- **The hollow is real physics.** It is weightless inside by the shell theorem (next section). If
  the shell were as dense as steel it would be about 2,470 km thick, and 74% of the world hollow.
- **What holds it up is made up, said plainly.** A self-gravitating shell this size is squeezed
  at about a quarter of density times gravity times radius: hundreds of gigapascals, against
  under about 1 GPa for the strongest steels. The makers' materials do it, what the crew call
  magic ([respawn-and-revival.md](respawn-and-revival.md) M2).
- **Leaving is the ordeal.** A low orbit needs 19.4 km/s, beyond any chemical rocket, and no jump
  ends nearer than 97,800 km from its centre (game-setting-and-intro.md 10.5.8.1). The landers
  are the fleet's own high-thrust craft.
- **The data follows it (2026-12-20).** `data/planets/agartha.ron` carries the radius, 14.71 m/s2
  and a `gravity_curve` whose falloff above the surface goes 14.71 m/s2 at the surface, 14.60 at
  100 km, 14.48 at 200 km and 13.62 at 1,000 km (computed, 1/r^2). The surface's 1.5 g is held
  through the first 150 km of structure; the inner surface keeps Earth's 1 g, the makers' choice.
  The air's scale height follows the gravity (RT/(Mg): Earth's 8,500 m over 1.5, about 5,700 m),
  and so does the weather layer: the lapse rate is g/cp, so Earth's 1 km cloud base and 12 km tops
  come down to about 0.7 and 8 km (set in the file, since the default scales with the radius).
  The catalog entry in `data/star_systems/sol.json` gives the same mass, radius and gravity.
  Increment 6 below says what in the file meets his storm desert, and what cannot yet.

### Gravity inside a hollow world is manufactured, by physics

The shell theorem says a uniform hollow shell exerts ZERO net gravity
anywhere inside it. So the moment Agartha is hollow (and at a third of Earth's
density it must be), the inner surface CANNOT have natural gravity pointing
outward at your feet. Rotation cannot fake it either: spin gravity on a
sphere varies with latitude and would leave the poles weightless. Therefore:

- Outer surface: natural gravity, a true 1.5 g from the 24-Earth-mass shell.
- Interior: whatever the builders' machinery supplies. Canonically this is
  manufactured gravity, which justifies the operator's "dynamically variable
  as the user wanders" as a FEATURE of the machine: gradients in transit
  shafts, weightless mid-shell bands, sections where the machinery is
  damaged or tuned differently, story events that change it.

### How the engine expresses this: `gravity_curve`

Shipped 2026-08-12 in `PlanetDef` (`crates/humanity-terrain/src/planet.rs`):

```ron
// data/planets/agartha.ron (illustrative)
gravity: 14.71,                      // outer-surface baseline: 1.5 g
gravity_curve: Some([
    (-400000.0, 9.81),   // inner surface: machine-supplied 1 g
    (-250000.0, 0.0),    // mid-shell transit band: weightless
    (0.0,       14.71),  // outer surface: natural 1.5 g
    (100000.0,  14.60),  // falls off with altitude above the surface
]),
```

Control points are (altitude_m, g_m_s2), piecewise-linear, clamped flat past
the ends, negative altitude = below the nominal surface. `None` keeps the
constant `gravity` field, which is correct for every natural body at
walkable scales (real 1/r^2 falloff across a 10 km walk band is under 0.4%,
imperceptible). Curves are sanitized at load (`normalize_gravity_curve`), so
live hand-edits cannot crash the sampler. Lateral variation (different g in
different REGIONS at the same altitude) is deliberately out of scope until
the story needs it; when it does, add optional region overrides keyed off
the same data file rather than inventing a second mechanism.

## What is already data-driven today (verified by code audit, 2026-08-12)

- `data/planets/<id>.ron` (earth, moon, mars, pluto): radius, gravity,
  terrain seeds, atmosphere color + density + scale height, cloud coverage,
  water, palette, real heightmap/albedo grids. Surface walking genuinely
  uses per-body gravity from this file (Moon 1.62 works today).
- HOT RELOAD IS LIVE for these files: the watcher rebuilds the whole planet
  within a frame of saving the RON, and the in-app Files page can edit them,
  so planet tuning without restart already works end to end.
- `data/star_systems/sol.json`: orbital elements, mass, radius, temperature,
  atmosphere summaries for 69 bodies. Display + orbit propagation only.

## The gap list (audit findings the arc must close)

1. FOUR DISCONNECTED GRAVITIES. Planet walk reads the def; ship-interior
   walking hardcodes 12.0 m/s2 (`renderer/camera.rs`); ocean wave dispersion
   hardcodes 9.81; the dormant rapier world hardcodes -9.81 world-Y. Unify:
   one `gravity_at` source, ship interior follows the frame-locked body when
   landed (its own field when in space), waves take g at spectrum build.
2. NO ALTITUDE TRANSITION. g is constant in the walk band and simply absent
   above it. Wire `gravity_at(alt)` into the walk-band integrator
   (`lib.rs` ~4512 -> `surface_walk::vertical_step`) so approach, surface,
   and underground all sample one continuous profile. (Closed by ladder
   item 2; the integrator now lives in `src/engine/frame_planet_walk.rs`,
   which samples `gravity_at` beside `humanity_systems::surface_move::radial_step`.)
3. TEMPERATURE IS ONE GLOBAL EARTH TABLE. WeatherSystem's hardcoded season
   -> Celsius table feeds vitals, farming, and evaporation on every body.
   Needs a per-body model: baseline from sol.json `mean_temperature_k`,
   modulated by latitude, altitude (lapse rate), season, and day/night.
   `data/biomes.ron` temperature ranges exist but nothing loads them.
4. MAGNETIC FIELD: ZERO CODE. Values exist only in the orphaned lore files
   (`data/solar_system/*.ron`, no deserializer). Add `magnetic_field_t` to
   the parsed profile; first consumers are the info readout and a compass;
   radiation shielding and aurorae later.
5. WEATHER IS BODY-BLIND. It can rain on the Moon (the precipitation gate
   checks altitude only). Gate weather on the frame-locked body's
   atmosphere; per-body weather profiles (Mars dust, airless none) follow.
6. BREATHABILITY HOOK UNUSED. `AtmosphereSystem::set_outside_atmosphere`
   was built for exactly this and has no production caller; Mars breathes
   like Earth today. Feed it from the body's atmosphere fields. (Done in
   increment 4; the hook itself was removed 2026-12-22: a person outside
   breathes by `BodyEnvironment::open_air` and the oxygen's own pressure.)
7. `sol.json` IS COMPILE-TIME EMBEDDED (include_str! + OnceLock), so
   adding a body or editing mass needs a rebuild. Load from disk with the
   embedded copy as fallback, like other data, so new worlds (and the
   destination system) are pure data drops.
8. DEAD/DUPLICATED SHAPES. PlanetDef's four orbital fields are consumed by
   nothing (Kepler truth lives in sol.json); `terrain/planet_registry.rs` is
   never instantiated; the native Maps page reads a `bodies.json` that no
   longer ships (its planet list renders empty). Delete or repoint.

## In-game tuning (the planet tuner)

**Built v0.1120.0 (2026-08-13):** `src/gui/pages/planet_tuner.rs`, reached
from Dev > Planet Tuner (`src/gui/pages/dev_tab.rs`). It shows the
frame-locked body's def as sliders and fields (gravity, the gravity curve as
validated text, breathability, atmosphere colour and scale height, cloud
coverage, sea level, relief, noise frequency and octaves, the polar cap line,
the palette), keeps a working copy, and Save writes
only the changed fields through `src/assets/ron_edit.rs`
(`set_top_level_field`); the file watcher then reloads the planet
(`engine::hot_reload_gates` -> `net_route::reload_planet_defs`). The plumbing
it rides was already there: the watcher regenerates on save, and repeated
reloads reuse material slots. The caveat that shaped it still holds: a
whole-struct serialize would destroy the extensive hand-written comments in
earth.ron, so the tuner does targeted single-field value rewrites (find the
`field:` line, replace the value), never a reserialize.

Readout side (the "look at that info in-game" half), **built with it**: the
top of the tuner shows live values at the player's position, mirrored each
frame by `engine::frame_lock::publish_planet_tuner_readout`: gravity here
(from `gravity_at`), altitude, latitude, temperature where you stand against
the body's global reference, surface pressure and magnetic field (from the
cosmos catalog), breathability and day length. Every value comes from data,
none is hardcoded in the UI. F2 also shows the gravity applied this frame
while walking a surface (v0.1121.0, `src/gui/pages/diagnostics.rs`).

## Increment ladder

1. DONE (2026-08-12): `gravity_curve` + `gravity_at` + load-time
   normalization + tests. Data model accepts manufactured worlds.
2. MOSTLY DONE (2026-08-12): walk integrator samples `gravity_at` at the
   player's altitude; ship-interior gravity is data (data/game.csv
   `gravity_m_s2`, 9.81 true 1 g, live-tunable via the game.csv hot-reload
   gate; the old hardcoded 12.0 was a jump-feel artifact). Current g in the
   F2 readout: done v0.1121.0 (2026-08-13). Remaining: body-following
   interior g when a homestead sits ON a planet (no such homestead exists
   yet). (Ocean-wave g
   stays Earth-constant until a water world other than Earth exists; the
   FFT lockstep tests make that a deliberate, separate change.)
3. DONE: the enabler 2026-08-12, `src/assets/ron_edit.rs`, the
   comment-preserving targeted-field RON rewriter (dual-layer validation:
   replacement must parse as RON, whole result re-parsed before return; a
   corrupt file can never be written); the Planet Tuner dev page and its
   live info readout v0.1120.0 (2026-08-13, `src/gui/pages/planet_tuner.rs`;
   see "In-game tuning" above).
4. DONE (2026-08-12): per-body environment. BodyEnvironment snapshot
   published per frame; weather fully gated by body (airless = no weather,
   dry = no rain, def-less bodies treated as airless rather than
   Earth-like); breathability from PlanetDef.breathable (Earth-only today)
   through `BodyEnvironment::open_air` and the pressure of the height
   (2026-12-22; set_outside_atmosphere until then); temperature v1 with the global/at-player
   split: `Weather.temperature` stays the body-surface global reference
   (farming, hydrology), `temperature_at_player` carries latitude +
   altitude-lapse deltas (vitals exposure, HUD thermometer). Known v1
   simplifications: hemispheres share seasons, non-Earth bodies ignore
   axial tilt, per-body gas composition is a string summary not data.
5. DONE except gui half (2026-08-12): sol.json loads from disk with
   embedded fallback (malformed disk falls back loudly; catalog_version
   gate un-shadows stale installed copies), magnetic_field_t +
   surface_pressure_pa parsed (pressure falls back to the older
   atmosphere.surface_pressure_atm entries, so Titan reads 1.47 atm),
   planet_registry deleted, Maps page builds from the cosmos catalog
   (bodies.json path deleted; list was silently empty for months).
6. STARTED (2026-08-13): Agartha exists as data. Cosmos catalog entry
   (type "artificial", DEV placement in Sol at 57 AU, mildly eccentric and
   inclined; the story arc moves it to its own system later) with the
   derived physics: 4 Earth masses, half Earth density, engineered
   3.05e-5 T field, 1 atm N2/O2 air, a suspiciously exact 24.0 h day and
   0.0 tilt. data/planets/agartha.ron carries the full hollow-shell
   gravity_curve (1 g outer surface, computed 1/r^2 falloff above,
   machine-held 1 g through the first 150 km of structure, a weightless
   mid-shell transit band, 1 g again at the inner surface) plus breathable
   engineered air and a deliberately gentle procedural surface. All of it
   is live-tunable in the Planet Tuner. REMAINING: the destination star
   system file, the arrival story content, and the interior spaces (ride
   the voxel-terrain arc, docs/design/voxel-terrain.md).
   *Since 2026-12-20* the spec above is four Earth widths at 1.5 g, and the
   operator's world is a war-torn desert under a perpetual heavy storm,
   "highly hostile" (game-setting-and-intro.md 10.5). The file follows
   the spec, and its surface is now a desert: no seas, sand and dust over
   dark volcanic uplands, low basins a shade darker where seas were, the
   same 19 km of relief. No tree grows on it since 2026-12-21: the first
   sand was yellow enough for the vegetation gate to plant it (BUG-604). Kept as they were, because nothing he said contradicts
   them: the breathable 1 atm air (his "highly hostile" names the storm
   and the attacks, not the air), the blue-green sky, the polar caps and
   the water-cloud deck. The perpetual storm and the war's wreckage cannot
   be drawn from a planet file yet: the cloud deck is water cloud, and dust
   haze belongs to the atmosphere shader. They wait for that work.
