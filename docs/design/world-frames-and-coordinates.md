# World frames and coordinates: where things are, in which numbers, from the ship's deck to the planets

**Status (2026-12-11):** Built, with known gaps. The world frame is Earth-centred f64 metres; the home
station flies a real orbit from data (v0.881, put on the game clock with an attitude in v0.1225,
2026-08-26); the planet frame lock keeps a walker on a turning body (v0.819, co-rotation fixed
2026-07-12, every body its own turn 2026-10-21); build frames for the shared ship (ship homes
increment 5, 2026-10-05) and build sites on planets (2026-09-27, BUG-102). There is **no general
floating-origin rebase of the camera**: section 6. The container model of
[cosmos-architecture.md](cosmos-architecture.md) (frames per star system and beyond) is a proposal;
`src/renderer/floating_origin.rs` (removed) was removed.
**Code:** `src/engine/frame_station.rs`, `frame_planet_walk.rs`, `frame_lock.rs`, `frame_sky_body.rs`,
`planet_build.rs`, `frame_world_passes.rs`, `frame_house_power.rs`; `crates/humanity-ship/src/station/`
(`mod.rs`, `orbit.rs`), `build_frames.rs`, `ship_space.rs`; `crates/humanity-core/src/dev_travel.rs`,
`cosmos.rs`; `crates/humanity-systems/src/construction/site.rs`; `src/renderer/camera.rs`.
**Data:** `data/stations/home.ron`, `data/star_systems/sol.json`, `data/planets/<id>.ron`,
`data/blueprints/ship_structure.ron` (removed; the ship frame). **Related:** [docs/ai/renderer.md](../ai/renderer.md)
("f32 at planet scale", the worked example), [home-and-ship-structure.md](home-and-ship-structure.md),
[world-load-sequence.md](world-load-sequence.md), [leaving-the-ship.md](leaving-the-ship.md),
[universe-scale.md](universe-scale.md), [gravity-and-movement.md](gravity-and-movement.md).

## 1. What it is for

The game spans a deck you walk across in centimetres and a solar system measured in hundreds of
millions of kilometres. A 32-bit float (f32, what the GPU uses) holds about seven significant digits:
a tenth of a millimetre a kilometre from its origin, half a metre at Earth's radius, 16 km at the
Sun's distance. So every position has to live in a frame where its numbers stay small enough for the
job, and the big numbers stay in 64-bit floats (f64) on the CPU. CLAUDE.md states the rule as "f32 at
planet scale is a defect class"; [renderer.md](../ai/renderer.md) has the full rule and the ocean
example. This document names the frames, the real types that hold each, and the places one becomes
another.

## 2. How it works

### 2.1 The frames

| Frame | Origin and axes | Precision | Held in |
|---|---|---|---|
| **World** | Earth's centre. +Y is Earth's spin axis (north; the engine has no axial tilt). Longitude is `atan2(-z, x)`, east toward -z (`dev_travel::planet_spin_from_time`) | f64 metres | `EngineState::ship_world_pos`, `station_world_pos`, `sun_world_pos` (`DVec3`); body centres `(helio_au - earth_helio_au) * M_PER_AU` (`cosmos.rs`) |
| **Ship (home) frame** | Plot p1's corner on the deck, y up, metres; x and z as `ship_structure.ron` writes them. Every zone, plot, corridor and the assembled home are in it | f32 is enough: the ship is about 1.2 km long, where an f32 keeps a tenth of a millimetre (`build_frames.rs`) | `ShipZone::origin`, `Plot::origin`, machine and piece transforms (`Vec3`) |
| **Zone-local / home-local** | One body's box min corner | f32 | walls, slabs, pieces, machine `offset`s (zone-local since ship homes increment 1a) |
| **Hull (body) frame** | The station's body axes: +Y the local zenith (floor toward the planet), +Z along-track, under the LVLH attitude (`station::orbit::attitude`) | f64 rotation | `EngineState::station_world_rot` (`DQuat`) |
| **Render space** | The ship frame's origin, `ship_world_pos`; while riding the station, turned into the hull frame | f32 near the camera | `Camera::position` (`Vec3`), every `RenderObject` |
| **Body (planet) frame** | A planet's centre, unrotated (the frame its terrain is built in) | f64 | `EngineState::frame_lock_anchor` (`DVec3`, the camera in that frame), `PlanetSite` origins |
| **Build frames** | `plot:<id>` and `zone:<id>`: a plot's or shared zone's box corner; `site:<id>` reserved for planets | f32 frame-local | the relay's shared pieces (`build_frames.rs`) |
| **Planet build site** | A flat Y-up frame at an f64 origin on a body's ground; axes from the origin alone (`tangent_basis`) | f64 origin, f32 offsets of a few hundred metres | `construction::site::PlanetSite` |

### 2.2 The station: where the ship is

The ship flies a real orbit, read from `data/stations/home.ron` by `station::load_all` and
`station::home` (a missing or broken file falls back to `default_home`, the same orbit, with a log
line). As shipped it is the "UHS Mothership": `period: Synchronous` (one orbit per game day, about
42,164 km from Earth's centre), equatorial, phased over longitude -122.3, with `attitude: Lvlh`. Each
frame `frame_station::run`:

1. propagates the orbit on the **game clock** (`orbit::propagate`, `orbit::sim_seconds` scaling game
   seconds by 86,400 over the game day's length), re-phased by the sun's azimuth so the home hangs over
   its own longitude on every date (`over_its_longitude`, BUG-090);
2. takes the attitude (`orbit::attitude`): under LVLH the hull turns once per orbit against the
   effectively fixed sun, which is what sweeps sunlight across the deck. The module's own arithmetic:
   a whole synchronous circle moves the sun's direction by 0.03 degrees, so orbital position alone can
   never give the deck a day;
3. decides the **ride**. On the frame after a world load (`station_spawn_snap`) the ship frame snaps
   onto the station. While riding, `ship_world_pos` is set to the station's position by absolute pose
   every frame (not by adding deltas, which a scrubbed clock would fling). Leaving the ship's own box
   (`ship_space::aboard_at` against where the station was last frame) lets go; walking back in boards
   again, keeping the camera's world position and dropping any planet lock;
4. writes `station_off = station_world_pos - ship_world_pos` as f32: about zero while riding, the
   station's distance otherwise. The whole home's draw list is moved by it before the scene pass
   (`frame_world_passes.rs`), so from a planet the station is a moving glint in the sky.

While riding, the render frame **is** the hull frame: the world is turned into it with
`station::hull_frame_rot` (the inverse of the station's rotation) rather than turning the home's
geometry, so home-local coordinates, colliders and the `station_off` path are untouched.
`render_to_world_rot` turns a render direction back out (the star field needs it). Real north aboard is
worked out by `station::compass_north_yaw`; for the equatorial home it is hull +X, so the "east" and
"south" written in the home files are drawing labels, not compass directions.

### 2.3 Bodies and their turn

Planet and moon centres come from `data/star_systems/sol.json` through one Kepler propagator
(`humanity_core::cosmos`), placed on real seconds since J2000 (`FrameClock::sim_epoch_s`, read from
the system clock in `frame_clock.rs`). Earth's turn comes from the **game clock** instead:
`planet_spin_from_time(hour, sun_azimuth) = sun_azimuth + (hour - 12) * TAU / 24`, from the f64 hour
(`frame_lock::current_planet_spin`), so the hour slider moves the sun on the ground and aboard alike.
Every other body turns by its catalog rotation elements (`planet_build::body_world_rot`). In
`frame_sky_body.rs`, the single place a celestial position becomes a render position:

```
render_off = to_hull(riding, station_rot, rel_earth_m - ship_world_pos)   // f64
rot_d      = hull_frame_rot(riding, station_rot) * body_world_rot(...)     // f64
point at planet-local p draws at render_off + rot_d * p, narrowed to f32 last
```

The terrain patches, near trees, map buildings and pieces built on the planet all use that one binding
(`planet_build::note_body` keeps it for the frame).

### 2.4 The planet frame lock: standing on a turning body

Near a body `frame_planet_walk::run` locks the camera to it (`EngineState::frame_lock_body`). The lock
switches body by proximity, with hysteresis (enter below 0.9 of the body's band ceiling, leave above
1.2), and never while riding the station. Its altitude bands (`frame_lock.rs`, scaled per body by its
radius against Earth's): below `SURFACE_ENGAGE_ALT` (10 km) surface mode, up is the local radial and
gravity rests you on the ground; up to `CO_ROTATE_MAX_ALT` (100 km) the frame co-rotates with the
planet; to `INERTIAL_BLEND_MAX_ALT` (1,000 km) the up vector eases to world +Y and position goes
inertial.

The anchor is the camera's position in the body's unrotated frame (`frame_lock_anchor`, `DVec3`),
captured once when the lock engages (`dev_travel::frame_lock_capture`); walking and gravity move the
anchor, not the camera. Each frame the ship frame is put where the anchor is now:
`ship_world_pos = dev_travel::frame_lock_ship_pos(body_center, rot, anchor, cam_local)`, so the ground
holds still under the viewer while the camera's local position stays small. The ground height under the
anchor is read in f64 all the way to the sampler (`frame_lock::ground_radius_m` takes an f64 unit
direction since v0.1012, because an f32 unit vector quantizes ground position at about 0.4 to 0.8 m).

### 2.5 Into the GPU: two passes and the anchors

- **The celestial pass** draws the bodies, terrain, water, trees and planet build pieces, with its own
  reverse-Z projection: near 0.05 m, far 1e13 m (`humanity_terrain::celestial_projection`,
  `CELESTIAL_NEAR_M`, `CELESTIAL_FAR_M`). Its depth precision is the same ratio at every range.
- **The scene pass** draws the home frame's contents (floors, machines, crops, people, vehicles,
  gizmos) shifted by `station_off`, with the camera's projection (reverse-Z, `renderer/camera.rs`). It
  loads the colour the celestial pass left and clears depth.
- **Shader anchors** keep sub-metre detail on a planet: `frame_lock::ground_anchor` sends the camera's
  planet-frame position modulo 64 m, and `ocean_anchor256` modulo the ocean's tile
  (`ocean_fft::FFT_B_ANCHOR_MOD_M`), so a shader works in small numbers and an anchor re-snap shifts
  every pattern by whole periods.
- **Temporal anti-aliasing** re-expresses last frame's matrices in this frame's render space:
  `taa_begin_frame(&camera, station_off)` aboard, `taa_note_body(render_off, rot)` for the body a
  walker stands on.

### 2.6 Moving far: dev travel and fly mode

A teleport (`dev_travel::teleport_viewpoint`) moves `ship_world_pos`, an f64, and parks the camera a few
metres from its origin. Dev fly mode moves the f32 camera while its speed multiplier is at or under
`LOCAL_FLY_MULT_MAX` (1,000); above that `frame_house_power.rs` moves `ship_world_pos` instead and the
camera stays at metre-scale coordinates. The first departure stashes home in `cheat_travel_home` for the
Dev page's Return home.

### 2.7 Other numbers that cross frames

- The **save** keeps pieces built aboard and parked vehicles beside the box of the plot their home
  stood on (`save_load.rs` `HomeFrame`, `WorldSave::home_plot_box`); loading carries them to wherever
  the home stands now (`home_plot::carry_saved_pieces`).
- **Co-presence** positions are f32 ship metres. The game joins a shared world only while aboard, never
  from a planet or dev travel, "where its camera is not in ship metres" (`home_plot.rs` module docs).
- A **guest's home put away** stands at (-1000, -200, 0) ship metres, "inside the 2 km where f32 still
  resolves a tenth of a millimetre" (`ship_structure.rs`, `HOME_AWAY_ORIGIN`).
- Proximity systems read a **home-local camera**, `camera.position - station_off`, from the data store
  key `camera_position` (`frame_look_env.rs`).

## 3. Data and modding

- `data/stations/home.ron` (`StationDef { id, name, parent, orbit, attitude }`): `orbit.period` is
  `Synchronous`, `Seconds(<physical s>)` or `SemiMajorAxisM(<m>)`; `eccentricity`, `inclination_deg`,
  `raan_deg`, `arg_periapsis_deg`, `mean_anomaly_at_epoch_deg`, `epoch_game_seconds`; `attitude` is
  `Lvlh(yaw_deg, pitch_deg, roll_deg)` or `Inertial(...)`. Its own header suggests the ISS:
  `Seconds(5545.0)` with an inclination of 51.6 gives 16 sunrises a game day; `Inertial` freezes the
  deck's light on purpose. Read at world entry; the F11 station card changes the attitude live
  (`station_attitude_dirty`), and an orbit edit in the file needs the next start. The test
  `shipped_home_station_parses_and_is_synchronous` holds the shipped file to a synchronous LVLH orbit.
- `data/star_systems/sol.json`: the bodies, their orbits and rotation elements, disk first.
- `data/planets/<id>.ron`: each body's surface definition. Saving one while the game runs re-reads it
  (`hot_reload_gates.rs`); the live-reload picture is in [hot-reload.md](hot-reload.md).
- `data/world/spawn.ron` describes a geosynchronous spawn above Silverdale but **nothing reads it**: it
  is embedded (`embedded_data.rs`) and no code parses it; the orbit is `home.ron`'s and the arrival
  point the home's `spawn`. `data/world/solar_system.ron` is only checked for existence as the mark of a
  full data folder (`src/lib.rs`).

## 4. Interfaces

- **State** (`src/engine/state.rs`): `ship_world_pos`, `station_world_pos`, `sun_world_pos`,
  `frame_lock_anchor` (`DVec3`); `station_world_rot`, `frame_lock_last_rot` (`DQuat`); `station_off`
  (`Vec3`); `station_ride`, `aboard_station`, `station_spawn_snap`, `frame_lock_body`,
  `surface_owns_translation`, `planet_body_frame`, `cheat_travel_home`.
- **Functions:** `station::hull_frame_rot`, `render_to_world_rot`, `to_hull`, `compass_north_yaw`;
  `station::orbit::propagate`, `attitude`, `sim_seconds`, `over_its_longitude`, `hang_longitude_deg`;
  `dev_travel::frame_lock_capture`, `frame_lock_ship_pos`, `planet_spin_from_time`, `teleport_viewpoint`;
  `planet_build::body_world_rot`, `body_render_rot`, `note_body`; `frame_lock::ground_radius_m`,
  `current_planet_spin`, `sun_azimuth`, `ground_anchor`; `ship_space::aboard_at`;
  `build_frames::box_holds`, `BuildFrames::of_ship`.
- **Data store keys:** `camera_position` (home-local), `HOME_LONGITUDE_KEY` (the longitude the home hangs
  over, so its crops and panels see the deck's sun).
- **Dev IPC:** the far-frame knob (`ipc.rs` `apply_far_frame`) re-splits one pose between the camera and
  `ship_world_pos` to reproduce a flown camera's f32 artefacts without the flight; station camera parks.

## 5. Rules that must stay true

- Planet positions and unit directions stay f64 to the sampler; narrow only at a coarse-data boundary or
  for a small offset near the camera ([renderer.md](../ai/renderer.md)). A caller that narrows undoes an
  f64 function.
- Every celestial position becomes a render position in one place (`frame_sky_body.rs`), and every draw
  of a body uses the same `rot_d`; a site that forgets the hull frame leaves the sun sweeping the deck
  while Earth stands still (`station/mod.rs`, tests `body_rot_tests` in `planet_build.rs`).
- The station rides by absolute pose; departure is measured against last frame's station position.
- One clock conversion (`sim_seconds`), with its own test; the spin and the station phase share one sun
  azimuth (`station_orbit.rs` crossing test, BUG-090).
- The compass aboard points to Earth's north
  (`aboard_the_compass_points_to_earths_north_not_along_the_orbit`).
- The celestial projection's constants are used at every site that builds it (`celestial_projection.rs`).

## 6. Limits and known gaps

- **No floating-origin rebase of the camera.** Fly mode under the speed cap accumulates the whole flight
  into the f32 `camera.position`; `ipc.rs` (`apply_far_frame`, v0.1238) records that after a 36,000 km
  flight one f32 step is 4 m, which showed as an axis-aligned cloud starburst. Several consumers were
  moved to f64 deltas instead (`EngineState::cloud_prev_cam_local`), but the camera itself is never
  re-centred.
- **Earth is the world origin.** There is no frame per star system; leaving Earth's neighbourhood is a
  proposal ([cosmos-architecture.md](cosmos-architecture.md), [leaving-the-ship.md](leaving-the-ship.md)).
- **No axial tilt**: world +Y is Earth's pole (`station/mod.rs`).
- **Two clocks place the sky**: the bodies by real time since J2000, Earth's spin and the station by the
  game clock.
- **`site:<id>` build frames are reserved, not made** (`build_frames.rs`): a planet piece lives in a
  `PlanetSite`, which the relay does not keep.
- **Comment drift found while writing this** (`state.rs`): `station_ride` says the frame "advances by the
  station's orbital delta each frame" (it rides by absolute pose), `station_world_rot` points at a
  `station_to_hull` in lib.rs (now `station::hull_frame_rot`), and `ship_world_pos` is described as "GEO
  orbit coordinates" (it is the render origin in Earth-centred metres, wherever the camera is).

## 7. What is next

Written plans: the container model for positions across the universe
([cosmos-architecture.md](cosmos-architecture.md), a 2026-05 proposal), travel from the ship to planets
([leaving-the-ship.md](leaving-the-ship.md), a proposal), the real-scale vision
([universe-scale.md](universe-scale.md)), and building on planets in `site:` frames the server keeps
([ship-homes-and-logistics.md](ship-homes-and-logistics.md), increment 5, which reserves the prefix).
Suggestion (this writer's): a camera rebase when `camera.position` passes a few kilometres, folding the
excess into `ship_world_pos` the way the far-frame knob already splits a pose.

## 8. Where to look

- `src/engine/frame_station.rs`: the orbit, the ride, `station_off`.
- `crates/humanity-ship/src/station/mod.rs`, `orbit.rs`, `station_keeping.rs`: the hull frame, the
  orbit and attitude, the cost of keeping station.
- `src/engine/frame_planet_walk.rs`, `frame_lock.rs`: the frame lock, its bands, the anchors.
- `src/engine/frame_sky_body.rs`, `planet_build.rs`: celestial to render space; building on planets.
- `crates/humanity-core/src/dev_travel.rs`, `cosmos.rs`: the lock maths, the spin, the ephemeris.
- `crates/humanity-ship/src/build_frames.rs`, `ship_space.rs`; `crates/humanity-systems/src/construction/site.rs`.
- `src/engine/frame_world_passes.rs`, `src/renderer/camera.rs`, `crates/humanity-terrain/src/celestial_projection.rs`.
- Tests: `station/mod.rs` (`shipped_home_station_parses_and_is_synchronous`, the compass test);
  `crates/humanity-systems/src/crossing_tests/station_orbit.rs` and `build_frames.rs`; `body_rot_tests`
  in `src/engine/planet_build.rs`; `src/engine/crossing_tests/surface_walk_drawn_ground.rs` and
  `surface_move_stand_still.rs` (the frame lock's ground); `celestial_projection.rs`'s depth tests.
