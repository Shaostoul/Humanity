# World frames and coordinates: where things are, in which numbers, from the ship's deck to the planets

**Status (2026-12-18):** Built, with known gaps. The world frame is Earth-centred f64 metres; the home
station flies a real orbit from data (v0.881, put on the game clock with an attitude in v0.1225,
2026-08-26), and its own frame reaches past its hull, so stepping or flying out of it keeps you with
the ship (section 2.2a, 2026-12-18, rungs 1 to 6 built, 7 planned); the planet frame lock keeps a walker on a turning body (v0.819, co-rotation fixed
2026-07-12, every body its own turn 2026-10-21); build frames for the shared ship (ship homes
increment 5, 2026-10-05) and build sites on planets (2026-09-27, BUG-102). There is **no general
floating-origin rebase of the camera**: section 6. The container model of
[cosmos-architecture.md](cosmos-architecture.md) (frames per star system and beyond) is a proposal;
`src/renderer/floating_origin.rs` (removed) was removed.
**Code:** `src/engine/frame_station.rs`, `frame_planet_walk.rs`, `frame_lock.rs`, `frame_sky_body.rs`,
`planet_build.rs`, `frame_world_passes.rs`, `frame_house_power.rs`; `crates/humanity-ship/src/station/`
(`mod.rs`, `orbit.rs`), `build_frames.rs`, `ship_space.rs`; `crates/humanity-core/src/dev_travel.rs`,
`cosmos.rs`; `crates/humanity-systems/src/construction/site.rs`; `src/renderer/camera.rs`.

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Data:** `data/stations/home.ron`, `data/star_systems/sol.json`, `data/planets/<id>.ron`,
`data/ship/drums.ron` (which ship stands in the world). The ship frame is the ring's floor laid flat from plot
p1's corner, and is drawn as the ring it is ([ship-generator.md](ship-generator.md) section 11). **Related:** [docs/ai/renderer.md](../ai/renderer.md)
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
| **World** | Earth's centre. +Y is the north of the ecliptic, the plane of Earth's way round the Sun, and +X the March equinox (J2000). Earth's own axis leans 23.4 degrees from +Y, toward -Z (`cosmos::earth_equator`, 2026-12-24). In a body's own frame +Y is its north pole and longitude is `atan2(-z, x)`, east toward -z (`cosmos::body_world_rot` turns it into the world) | f64 metres | `EngineState::ship_world_pos`, `station_world_pos`, `sun_world_pos` (`DVec3`); body centres `(helio_au - earth_helio_au) * M_PER_AU` (`cosmos.rs`) |
| **Ship (home) frame** | Plot p1's corner on the deck, y up, metres; x and z as `ship_structure.ron` writes them. Every zone, plot, corridor and the assembled home are in it | f32 is enough: the ship is about 1.2 km long, where an f32 keeps a tenth of a millimetre (`build_frames.rs`) | `ShipZone::origin`, `Plot::origin`, machine and piece transforms (`Vec3`) |
| **Zone-local / home-local** | One body's box min corner | f32 | walls, slabs, pieces, machine `offset`s (zone-local since ship homes increment 1a) |
| **Hull (body) frame** | The station's body axes: +X the stern with the disc, -X the open bow, +Y the deck's up at the first homes. As the mothership flies (2026-12-25) +X is the way to the Sun and +Y as near to Earth's north as that leaves it; under an LVLH attitude +Y is the local zenith and +Z along-track (`station::orbit::attitude`) | f64 rotation | `EngineState::station_world_rot` (`DQuat`) |
| **Render space** | The ship frame's origin, `ship_world_pos`; while riding the station, turned into the hull frame | f32 near the camera | `Camera::position` (`Vec3`), every `RenderObject` |
| **Body (planet) frame** | A planet's centre, unrotated (the frame its terrain is built in) | f64 | `EngineState::frame_lock_anchor` (`DVec3`, the camera in that frame), `PlanetSite` origins |
| **Build frames** | `plot:<id>` and `zone:<id>`: a plot's or shared zone's box corner; `site:<id>` reserved for planets | f32 frame-local | the relay's shared pieces (`build_frames.rs`) |
| **Planet build site** | A flat Y-up frame at an f64 origin on a body's ground; axes from the origin alone (`tangent_basis`) | f64 origin, f32 offsets of a few hundred metres | `construction::site::PlanetSite` |

### 2.2 The station: where the ship is

The ship flies a real orbit, read from `data/stations/home.ron` by `station::load_all` and
`station::home` (a missing or broken file falls back to `default_home`, the same orbit, with a log
line). As shipped it is the "UHS Kintsugi": `period: Synchronous` (one orbit per game day, about
42,164 km from Earth's centre), equatorial, phased over longitude -122.3, with `attitude: FacesStar(end: Stern)`. Each
frame `frame_station::run`:

1. propagates the orbit on the **game clock** (`orbit::propagate`, `orbit::sim_seconds` scaling game
   seconds by 86,400 over the game day's length), re-phased by the sun's azimuth so the home hangs over
   its own longitude on every date (`over_its_longitude`, BUG-090);
2. takes the attitude (`orbit::attitude_round_earth`). Since 2026-12-25 the ship holds the disc at its stern
   at the Sun, always (operator, 2026-12-24, for the opening shot): the rings stand in the disc's shade
   (the ship's own shade, [sun-cascades.md](sun-cascades.md) section 6), their day is their own strip of light's by the ship's clock,
   Earth goes round the ship once a day, and the ship turns among the stars once a year. The F11 card
   chooses between that, the bow at the Sun, the floor at the planet (LVLH: one turn an orbit, the only one of
   the four that gives the outside of the hull a day) and a heading fixed among the stars;
3. decides the **ride** (`station::ride::step`, section 2.2a). On the frame after a world load
   (`station_spawn_snap`) the ship frame snaps onto the station. While riding, `ship_world_pos` is set
   to the station's position by absolute pose every frame (not by adding deltas, which a scrubbed
   clock would fling). Riding reaches past the hull to the ship's own frame's reach; `aboard_station`
   is the hull alone (`ship_space::aboard_at` on the camera's position in ship metres). Past the
   reach, into a body's surface band, or moved by a teleport, the frame lets go; coming within the
   reach joins it again, keeping the camera's world position and look and dropping any planet lock;
4. writes `station_off = station_world_pos - ship_world_pos` as f32: zero while riding, the
   station's distance otherwise. The whole home's draw list is moved by it before the scene pass
   (`frame_world_passes.rs`), so from a planet the station is a moving glint in the sky.

While riding, the render frame **is** the hull frame: the world is turned into it with
`station::hull_frame_rot` (the inverse of the station's rotation) rather than turning the home's
geometry, so home-local coordinates, colliders and the `station_off` path are untouched.
`render_to_world_rot` turns a render direction back out (the star field needs it). Aboard, the
compass names the bow and the stern (`station::Compass`, 2026-12-25): with the disc at the Sun, Earth's north is
straight up at the first homes and lies nowhere on the floor's map. The "east" and "south" written in the home
files are drawing labels, not compass directions.

### 2.2a The ship's own frame: stepping out, stopping and coming back (2026-12-18)

**Why.** The operator, 2026-12-18: "When I use dev flight and move barely far enough away from the
ship to see the whole old small ship, it suddenly flies away from me, then I can never get close
enough to lock back into flow with the station. Even when I use the teleport tool the station just
flies away from me immediately. Part of the problem is the dev camera, when it stops moving, stops
moving in the universe 0,0,0. But I need to stay in movement with the stuff around me." Until this
change, leaving the ship's box let go of the station on the spot: the camera stopped dead in the
Earth-centred frame while the ship flew on at its orbital speed (about 3.07 km/s for the synchronous
home on the realistic clock, faster at a higher time speed), and boarding again needed the camera
inside a box that moved tens of metres a frame. Three more faults made it worse: the let-go read the
camera's hull-axis numbers as world axes, so the camera jumped round the ship's origin (by up to
twice its distance from it) on leaving and again on boarding; an F6 bookmark near the ship stored a
fixed point in the Earth frame, so restoring it put you where the ship had been; and a teleport's
aim was turned by the hull's attitude on the next frame.

**The approach (realistic-first).** Nested reference frames, with the ship's own frame reaching past
its hull: the local physics grid a ship carries in Star Citizen, the vessel-centred frame of Kerbal
Space Program. Real rendezvous and proximity operations are flown in the Hill (LVLH) frame, which is
this one for a ship on that attitude; for ours, which holds its disc at the Sun, it is the ship's body frame:
anything near the ship and holding station keeps its place in it. So near the ship you are "locked" to it, the operator's "simple method of being
locked together", with no orbital arithmetic on the player, and leaving it is a deliberate long
departure. The frames, innermost first:

| Frame | Where | What "stopped" means there | Physics |
|---|---|---|---|
| **Hull** (aboard) | inside the ship's aboard box (`aboard_bounds`) | still on the deck | walls, floors, gravity, air, lifts (`aboard_station`) |
| **The ship's frame** (new) | a sphere round the box's middle: `reach_radii` of the ship's bounding radius (half the box's diagonal), never under `min_reach_m` | holding station on the ship: it hangs where you left it | none from the hull (`aboard_station` false); the render frame stays the hull frame, so the view is the one aboard |
| **A body's surface band** | below a body's co-rotate ceiling (`CO_ROTATE_MAX_ALT`, scaled by its radius) | still on that body's ground | the planet frame lock (section 2.4) |
| **A body's envelope, or Earth's inertial frame** | everywhere else | still against that body, or Earth's centre | the planet frame lock's upper bands, or none |

A body's surface band beats the ship's frame, so a station modded into a low orbit (the ISS of
`home.ron`'s header) still lets you fly down and land. Its upper bands do not: the ship's frame wins
there, so stepping out of a low-orbit ship does not throw you into Earth's inertial frame.

**The transitions** each keep what you see exactly: the camera's world position and its look.

1. Hull to the ship's frame and back: nothing changes but `aboard_station`. Same frame, same numbers.
2. The ship's frame to the outer frame: your own flight past `reach × release_factor` (the
   hysteresis the planet lock has, 0.9 in and 1.2 out), or into a surface band. Position and look
   are re-expressed in world axes, and the origin is rebased so the trip starts in small f32 numbers:
   the camera stands where every teleport parks it, just above the home's hull (the home's top plus
   30 m), off the home's rooms. At 0 it stood in the garden's numbers, and the HUD's room card,
   which reads the camera's raw numbers, named the Garden in deep space (a booted game, 2026-12-18). Nothing
   carries the ship's velocity out: the dev camera has no momentum, and "stopped" is always against
   the frame you are in.
3. The outer frame to the ship's frame: the camera within the reach of the ship's CURRENT pose.
   Position and look are re-expressed in hull axes and the origin becomes the station. Boarding the
   hull is then step 1.
4. A relocation: a teleport, travel, a probe rig or a bookmark moved `ship_world_pos` while riding,
   which the ride never does (it leaves it exactly on the station). The ship's frame lets go and the
   pose the writer set is kept as written, in world axes, with no re-expressing.
5. World load, Dev travel's Return home, a station park and a bookmark saved in the ship's frame all
   land you riding.

**Rules that hold it.** Leaving is measured in the ship's own frame: the camera's hull-frame
position against the reach. The hour slider and a hitchy frame move the station, never the camera's
place in the ship's frame, so neither can make anyone leave (the hazard the old `prev_pos` test
guarded). A relocation is told from a ride by the origin no longer being bit for bit where the ride
left it. The view is built from the look DIRECTION (`Camera::view_matrix`, `look_to`), never as a
point ahead minus the eye: out at the frame's edge the camera's f32 numbers are hundreds of
kilometres, and a direction recovered from them was rounded to a 6 cm step, so mouse-look moved in
steps of degrees. A rig's camera hold (`probe_hold`) is re-expressed with the camera at every
change of frame, and moved to the pose a bookmark restores.

**Dev flight in the ship's frame.** Below the speed cap (`LOCAL_FLY_MULT_MAX`) F9 moves the camera in
render space, which is hull axes in the ship's frame, so Space rises off the deck's up there. Above
the cap it used to move `ship_world_pos`, which the ride put straight back on the station, so W did
nothing until one frame's step leapt past the box and the ship let go. Riding, it now moves the
camera within the ship's frame, and past the reach the station block hands over (transition 2) and
the fast flight goes on moving the origin.

**Data.** `data/stations/home.ron` `local_frame: (reach_radii, min_reach_m, release_factor)`. As
shipped, 50 radii (the ship about 2.3 degrees across at the edge), at least 2 km, let go at 1.25
times the reach. For the generated world ship (its aboard box holds the ship and the line-up beside
it, about 14.7 km in bounding radius) the frame reaches 733 km and lets go at 917 km, measured in a
booted game on 2026-12-18. Every change of frame logs one `[Ride]` line in game.log: the change, riding and
aboard, how far the camera is from the ship's middle, and the reach and the let-go distance.

**Rungs.**

1. `humanity_ship::station::ride`: the frames, the reach and the transitions as one pure step, with
   the tests (leave, stop, rejoin, relocation, the slider and a hitch, the hand-over both ways, the
   surface band).
2. `frame_station.rs` runs that step; riding and aboard come apart; the Maps feed's "aboard" is
   aboard the hull.
3. Dev flight above the cap moves the camera within the ship's frame; the camera's world position
   is worked out in one place (`frame_station::camera_world`) for the fast flight's approach
   governor.
4. Teleports: F6 saves a bookmark in the ship's frame (`"body": "ship"`, the pose in ship metres)
   and restores it riding; Return home is offered once you step out of the hull and lands you
   riding, at the pose saved when you left when that pose is aboard, else at the arrival point.
   Every departure saves that pose through one function (`frame_station::save_home_pose`), and only
   from inside the hull, so a pose in another frame's axes is never read as ship metres. Flying back
   into the hull ends the trip, except one that stepped out of the shared world: Return home stays
   offered, as the way back in, and from inside the hull it leaves you where you are.
5. This section, the rules in section 5 and the tests named in section 8.

Later, written here so they are rungs of this design and not surprises:

6. **The home drawn at its attitude from outside its frame** (built 2026-12-18). Off the ship's
   frame the home's draw list was moved by `station_off` and not turned, so the distant ship
   turned to world axes at the hand-over (it is under 2 degrees across at the let-go distance, 62.5
   radii). Now the home has a frame in render space, a turn and an offset (`state::HomeFrame`:
   `home_rot` and `station_off`); the turn is `station::home_render_rot`, the identity riding and
   the ship's attitude off its frame. The sites that draw or project the home use both halves: the
   scene pass's lists (moved and turned once, before the shadow atlas and temporal anti-aliasing,
   so both read them in render space), the lights (a spot's aim turns, a line light's second end
   moves), temporal anti-aliasing's home motion (a whole transform, `taa_begin_frame`), the HUD's
   labels, the nameplates and the death pack's markers, and the zone view's patch selection
   (`zone_view.rs` `cam_ship` and its frustum). Every site that puts the camera into home metres
   undoes both (`ipc::camera_home_position`, the data store's `camera_position`, the mirrors' and
   neighbours' eye). The interactions within metres of the home (sight lines, the walk-up target,
   the death pack's reach, screen aiming and editing, the room light probes' boxes) use the
   translation alone: the turn differs from the identity only while the ship's frame has let go,
   past its reach, where none of them applies, and the probes' boxes must stay square to the axes.
   Tests: `the_home_turns_into_the_render_frame_by_the_ships_attitude_off_its_frame`
   (station/mod.rs), `the_home_frame_turns_and_moves_home_points_and_undoes_both` (state.rs), the
   turned cases in `the_home_frame_reading_undoes_station_off_off_the_station_too` (ipc.rs) and the
   death pack's marker test. Seen in a booted game on 2026-12-19: the world ship looked at from
   either side of the let-go distance stands the same in both, side-on from 880 km and from 960 km,
   where it was drawn end-on before; the camera read back in home metres is where it was parked
   (0.4 m off at 960 km, f32's step there), where before it read 1,322 km off (no rig vantage: a
   station park off the ship's frame is judged a miss by `scripts/lib/station-park-check.js`, which
   requires riding).
7. **Bodies with momentum.** A suit, a vehicle or a dropped object leaving the ship's frame keeps
   the ship's velocity, as in Kerbal Space Program, and in full-realism mode drifts in the ship's
   frame by the Clohessy-Wiltshire equations (an object let go at rest in the frame 1 km below a
   synchronous ship drifts ahead along the track by about 0.44 m/s on average, 6 n x with n the
   orbit's rate, on the realistic clock). This belongs with going outside on foot
   ([leaving-the-ship.md](leaving-the-ship.md)); the dev camera stays momentum-free.

### 2.3 Bodies and their turn

Planet and moon centres come from `data/star_systems/sol.json` through one Kepler propagator
(`humanity_core::cosmos`), placed on real seconds since J2000 (`FrameClock::sim_epoch_s`, read from
the system clock in `frame_clock.rs`). Earth's turn comes from the **game clock** instead:
`planet_spin_from_time(hour, sun_azimuth) = sun_azimuth + (hour - 12) * TAU / 24`, from the f64 hour
(`frame_lock::current_planet_spin`), so the hour slider moves the sun on the ground and aboard alike.
Every other body turns by its catalog rotation elements (`cosmos::body_world_rot`). In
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
  planet-frame position modulo 64 m, and `camera.waves` its place in each of the real waves' four
  squares (`SeaWaves::rows`), so a shader works in small numbers and an anchor re-snap shifts
  every pattern by whole periods.
- **Temporal anti-aliasing** re-expresses last frame's matrices in this frame's render space:
  `taa_begin_frame(&camera, station_off)` aboard, `taa_note_body(render_off, rot)` for the body a
  walker stands on.

### 2.6 Moving far: dev travel and fly mode

A teleport (`dev_travel::teleport_viewpoint`) moves `ship_world_pos`, an f64, and parks the camera a few
metres from its origin; the ride sees the origin moved and lets go, keeping that pose. Dev fly mode
moves the f32 camera while its speed multiplier is at or under `LOCAL_FLY_MULT_MAX` (1,000); above that
`frame_house_power.rs` moves the camera too while riding (within the ship's frame) and `ship_world_pos`
otherwise, the camera staying at small coordinates. The first world-scale departure stashes home in
`cheat_travel_home`; the Dev page's Return home is offered once you leave the hull and lands you riding,
aboard (`ride::home_landing`). An F6 bookmark saved riding is stored in ship metres (`"body": "ship"`) and
restored riding.

### 2.7 Other numbers that cross frames

- The **save** keeps pieces built aboard and parked vehicles beside the box of the plot their home
  stood on (`save_load.rs` `HomeFrame`, `WorldSave::home_plot_box`); loading carries them to wherever
  the home stands now (`home_plot::carry_saved_pieces`).
- **Co-presence** positions are f32 ship metres. The game joins a shared world only while aboard, never
  from a planet or dev travel, "where its camera is not in ship metres" (`home_plot.rs` module docs).
- A **guest's home put away** stands at (-1500, -200, 0) ship metres, "inside the 2 km where f32 still
  resolves a tenth of a millimetre" (`ship_structure.rs`, `HOME_AWAY_ORIGIN`).
- Proximity systems read a **home-local camera**, `camera.position - station_off`, from the data store
  key `camera_position` (`frame_look_env.rs`).

## 3. Data and modding

- `data/stations/home.ron` (`StationDef { id, name, parent, orbit, attitude }`): `orbit.period` is
  `Synchronous`, `Seconds(<physical s>)` or `SemiMajorAxisM(<m>)`; `eccentricity`, `inclination_deg`,
  `raan_deg`, `arg_periapsis_deg`, `mean_anomaly_at_epoch_deg`, `epoch_game_seconds`; `attitude` is
  `FacesStar(end: Stern or Bow, yaw_deg, pitch_deg, roll_deg)`, `Lvlh(yaw_deg, pitch_deg, roll_deg)` or
  `Inertial(...)`. Its own header suggests the ISS: `Seconds(5545.0)` with an inclination of 51.6 and an
  `Lvlh` attitude gives 16 sunrises a game day. Read at world entry; the F11 station card changes the attitude live
  (`station_attitude_dirty`), and an orbit edit in the file needs the next start. The test
  `shipped_home_station_parses_and_is_synchronous` holds the shipped file to a synchronous orbit with the
  disc at the Sun.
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
- **Functions:** `station::hull_frame_rot`, `render_to_world_rot`, `to_hull`, `Compass`;
  `station::ride::step`, `LocalFrameDef::reach`, `home_landing`; `frame_station::camera_world`, `save_home_pose`;
  `frame_lock::in_surface_band`, `surface_band_ceiling_m`;
  `station::orbit::propagate`, `attitude`, `attitude_round_earth`, `sim_seconds`, `over_its_longitude`, `hang_longitude_deg`;
  `dev_travel::frame_lock_capture`, `frame_lock_ship_pos`, `planet_spin_from_time`, `teleport_viewpoint`;
  `cosmos::body_world_rot`, `planet_build::body_render_rot`, `note_body`; `frame_lock::ground_radius_m`,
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
- The station rides by absolute pose; leaving is measured in the ship's own frame (the camera's
  position in ship metres against the reach), never against a world position the clock moved; a
  relocation is the origin no longer exactly where the ride left it. Every change of frame keeps the
  camera's world position and look (`station/ride_tests.rs`).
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
  re-centred. In the ship's own frame the camera can reach the let-go distance from the ship's origin
  (917 km for the generated world ship, where one f32 step is 6 cm, with the ship then a
  distant speck); the hand-over rebases the origin to small numbers again (section 2.2a).
- **Out of the hull on foot there is no spacewalk yet.** With dev flight off outside the hull the walk
  still stands you at the last floor's height, as it did before the ship's frame reached past the hull:
  no free fall, no drift and no tether. A spacewalk needs its own design
  ([leaving-the-ship.md](leaving-the-ship.md)).
- **The view rolls at the hand-over** (seen 2026-12-19, while checking rung 6): every change of frame
  keeps the camera's position and look direction, but the camera has no roll of its own (yaw and
  pitch against the frame's up), so its up becomes the new frame's: the hull's riding, the world's
  +y outside. Across the let-go distance the ship and the stars behind it turn together about the
  line of sight, by however far the hull's up is from the world's (about 90 degrees for the world
  ship as it flies). Keeping the up across the change needs a roll in the camera.
- **The free camera has no momentum**: "stopped" is always against the frame you are in, so past the
  ship's reach the ship goes on along its orbit (section 2.2a, rung 7).
- **Earth is the world origin.** There is no frame per star system; leaving Earth's neighbourhood is a
  proposal ([cosmos-architecture.md](cosmos-architecture.md), [leaving-the-ship.md](leaving-the-ship.md)).
- **No axial tilt**: world +Y is Earth's pole (`station/mod.rs`).
- **Two clocks place the sky**: the bodies by real time since J2000, Earth's spin and the station by the
  game clock.
- **`site:<id>` build frames are reserved, not made** (`build_frames.rs`): a planet piece lives in a
  `PlanetSite`, which the relay does not keep.
- **Comment drift found while writing this** (`state.rs`): `station_world_rot` points at a
  `station_to_hull` in lib.rs (now `station::hull_frame_rot`), and `ship_world_pos` is described as "GEO
  orbit coordinates" (it is the render origin in Earth-centred metres, wherever the camera is).
  (`station_ride`'s own comment was corrected on 2026-12-18.)

## 7. What is next

Written plans: the container model for positions across the universe
([cosmos-architecture.md](cosmos-architecture.md), a 2026-05 proposal), travel from the ship to planets
([leaving-the-ship.md](leaving-the-ship.md), a proposal), the real-scale vision
([universe-scale.md](universe-scale.md)), and building on planets in `site:` frames the server keeps
([ship-homes-and-logistics.md](ship-homes-and-logistics.md), increment 5, which reserves the prefix).
Suggestion (this writer's): a camera rebase when `camera.position` passes a few kilometres, folding the
excess into `ship_world_pos` the way the far-frame knob already splits a pose.

## 8. Where to look

- `src/engine/frame_station.rs`: the orbit, the ride's wiring, `station_off`, `camera_world`,
  `save_home_pose` (the one place a departure saves the pose Return home puts back).
- `crates/humanity-ship/src/station/mod.rs`, `orbit.rs`, `ride.rs`, `station_keeping.rs`: the hull
  frame, the orbit and attitude, the ship's own frame and its transitions, the cost of keeping station.
- `src/engine/frame_planet_walk.rs`, `frame_lock.rs`: the frame lock, its bands, the anchors.
- `src/engine/frame_sky_body.rs`, `planet_build.rs`: celestial to render space; building on planets.
- `crates/humanity-core/src/dev_travel.rs`, `cosmos.rs`: the lock maths, the spin, the ephemeris.
- `crates/humanity-ship/src/build_frames.rs`, `ship_space.rs`; `crates/humanity-systems/src/construction/site.rs`.
- `src/engine/frame_world_passes.rs`, `src/renderer/camera.rs`, `crates/humanity-terrain/src/celestial_projection.rs`.
- Tests: `station/ride_tests.rs` (leaving the hull, stopping beside the ship, flying back in, a
  teleport, the hour slider and a hitch, the hand-over both ways, the surface band, the reach, Return
  home's landing); `frame_lock.rs` `surface_band_tests`; `map_feed_tests.rs`
  `out_beside_the_ship_you_ride_and_are_not_aboard`; `camera.rs` `far_view_tests` (the view looks where
  the camera points at the frame's edge);
  `station/mod.rs` (`shipped_home_station_parses_and_is_synchronous`, the compass test);
  `crates/humanity-systems/src/crossing_tests/station_orbit.rs` and `build_frames.rs`; `body_rot_tests`
  in `src/engine/planet_build.rs`; `src/engine/crossing_tests/surface_walk_drawn_ground.rs` and
  `surface_move_stand_still.rs` (the frame lock's ground); `celestial_projection.rs`'s depth tests.
