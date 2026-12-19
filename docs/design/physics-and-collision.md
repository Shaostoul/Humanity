# Physics and collision: what keeps a body on the floor and out of the walls, as built

**Status (2026-12-11):** what runs is **geometric**: walls, doors, steps and guards are 2D
segments with heights that a moving body is swept against (`crates/humanity-ship/src/wall_collision.rs`,
v0.556, storeys since ship homes increment 7, 2026-10-21), floors are found by height
(`src/engine/footing.rs`), and gravity, jumps and falls are integrated by the camera controller
(aboard) and the surface walk (on a planet). **The rapier3d rigid-body world is set up but dormant:**
`humanity_core::physics::PhysicsWorld` is never constructed or stepped (Cargo.toml says so beside
the dependency). Planned in writing: rapier rigid bodies for falling debris in
[construction-architecture.md](construction-architecture.md); grapples, jet packs and mag boots in
[gravity-and-movement.md](gravity-and-movement.md).
**Code:** `crates/humanity-ship/src/wall_collision.rs`, `src/engine/footing.rs`,
`src/engine/frame_collide_drive.rs`, `src/renderer/camera.rs` (`CameraController`),
`crates/humanity-systems/src/surface_walk.rs`, `surface_move.rs`, `falls.rs`,
`crates/humanity-core/src/physics/` (`landing.rs`, and the dormant `mod.rs`).

**Checked against the code 2026-12-18:** the ship's files. The hand-made seed ship (`data/blueprints/ship_structure.ron` (removed)) and its hull wrap are gone; the ship is generated from `data/ship/` at every load ([ship-generator.md](ship-generator.md)).

**Data:** `data/game.csv` (gravity and walking speeds), `data/planets/*.ron` (each planet's
gravity), `data/medical/falls.ron` (what a landing does), `data/gameplay/levels.json` (the walking
pace levels). **Related:** [gravity-and-movement.md](gravity-and-movement.md) (the forces and the
locomotion plan), [frame-loop.md](frame-loop.md) (where these run), [character-animation.md](character-animation.md)
(feet on the same ground), [ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md) (storeys).

## 1. What it is for

The player is the camera: in first person the body is wherever the camera's eye is, 1.7 m over the
feet. Physics here means the few things a walking body needs: a floor to stand on, gravity that
brings a jump back down, walls and shut doors it cannot pass, stairs it can climb, and a fall that
hurts in proportion to how fast it lands. A general rigid-body simulation (boxes tumbling, debris)
is not needed for any of that, and is not running.

## 2. How it works

### Aboard the ship and the homestead

Each frame, in the step ([frame-loop.md](frame-loop.md), stages 4 and 8):

1. **Walk** (`frame_walk_aboard`): `CameraController::update_camera_with_floor` moves the eye by the
   held keys at the walking pace, cuts a long frame into steps of at most `WALK_SUBSTEP_M` (0.2 m),
   and at each step asks the footing where the floor is (`Footing::along`). Gravity
   (`interior_gravity`, from game.csv `gravity_m_s2`, 9.81 m/s^2) pulls the body down to it; Space
   jumps at `JUMP_SPEED_MPS` (5 m/s); a step up of at most `STEP_UP_M` (0.6 m) is climbed, a drop
   of up to `STEP_DOWN_M` (0.3 m) is walked down without leaving the floor. At a ladder, up and down
   move the body and gravity is suspended.
2. **Floors by height** (`src/engine/footing.rs`, `Footing`): the floor under a point is the
   highest of the room's floor, a floor slab, a stair tread, a ramp, a deck, a platform, a finished
   built piece or an elevator car that is at or below the feet plus a step up. So an upper storey is
   walked on and a stairwell inside it is a hole. The same file has the ceiling a jump stops under
   (`ceiling_over`), the slab edges, the ladders, the elevators' ride and calls, and the gates that
   keep a walk-in drop shut (`shut_gates`: a landing door while its car is elsewhere, a ladder
   hatch).
3. **Walls** (`frame_collide_drive`): `wall_collision::resolve(prev, pos, PLAYER_RADIUS, walls,
   doors)` sweeps the body from where the frame began to where the walk put it, stops at the first
   segment it touches and slides along it with what is left of the move. `walls` is
   `EngineState::wall_colliders`, built when the home or ship structure changes
   (`home_meshes.rs`, `world_load.rs`); `doors` is rebuilt every frame from the doors shut this
   frame (`built_uses::refresh_shut_doors`), the elevator and hatch gates, the built pieces
   (`build_place::built_piece_segments`) and the furniture near the body
   (`crowd_walk::furniture_walls_near`). Skipped in the build editor, in dev fly (noclip), and off
   the station. A move longer than `PLACEMENT_M` (7.2 m) is a placement (a respawn, a rig's park)
   and is settled where it lands instead of swept.

**What a segment is.** A `WallSegment` is a line on the floor plan (`a`, `b`) with a half
thickness, standing between the heights `y0` and `y1`, of one `SegmentKind`:

| Kind | Stops a body when | Used for |
|---|---|---|
| `Wall` | it stands across the knee-to-eye band (`KNEE_M` 0.4 m over the feet to the eye) | walls, shut doors, gates, corridor sides, built pieces, furniture |
| `Lintel` | it stands at the knee | the wall over a door or a cut: a body a storey up meets it, a body in the doorway ducks under |
| `Step` | its top is more than `STEP_UP_M` over the feet | a stair step's faces, a ramp's slices, a solid box's faces |
| `Guard` | the feet are under its rail plus `GUARD_CLEAR_M` (0.3 m) | balustrades: a jump does not clear one |

`WallSegment::stops_body(eye_y)` is that table in code. A blocker whose heights are unknown stands
at every height (`WallSegment::at_every_height`).

### On a planet

The planet walk (`frame_planet_walk`, with `engine/frame_lock.rs`) keeps the body standing on a
turning sphere. `humanity_systems::surface_walk` owns the geometry (the tangent basis, where the
ground is, the fall once it has started, clamped at `TERMINAL_FALL_MPS`, 55 m/s) and
`surface_move` the control law (walk with gravity and the ground clamp, or dev flight with neither).
Gravity is the planet's own (`PlanetDef::gravity`, with an optional `gravity_curve` by altitude, in
`data/planets/<id>.ron`). The ground is the patch the renderer drew there this frame, or the
elevation field where none is drawn yet (`frame_lock::ground_radius_m`), with positions and
directions in f64 all the way (CLAUDE.md's planet-scale rule). Built pieces on a planet's build site
collide through the same sweep (`planet_build::collide_on_site`). There are no walls on a planet
otherwise.

### Falls

Both walks report the speed at which the floor stopped the body into the controller's one
`FallWatch` (`humanity_core::physics::landing`): aboard, the camera controller's landing on its
floor, from the height fallen (`landing_speed`, v^2 = v0^2 + 2 g h, so a long frame neither invents
nor overstates a fall); on a planet, `CameraController::surface_step` with the radial step's
landing (`RadialStep::impact_m_s`). Water, flight, placements and the rig's camera hold hurt
nobody. Once a frame, the bridges stage (stage 10, `frame_bridges`) takes the landing
(`CameraController::take_landing`) and hands it to `humanity_systems::falls::player_landed`; what it
does to the body is the simulation's (thresholds as speeds in `data/medical/falls.ron`), a
`wounds::Injury::Fall` that the food system's body pass then turns.

### Other users of the same sweep

`engine/interact.rs` uses `resolve` to keep a reach (E and F) from going through a wall; the dev
crowd's walkers (`engine/crowd_walk.rs`) navigate against the same walls; `sight_segments_*`
decide what a walk-up prompt can see. `humanity-ship` is in the relay's build too, so a server can
use the same segments (`everyones_walls`).

### Rapier, as it stands

`crates/humanity-core/src/physics/mod.rs` wraps rapier3d's pipeline (`PhysicsWorld`: bodies,
colliders, joints, `step`, `cast_ray`). Nothing constructs one. `PlayerControllerSystem`
(`crates/humanity-systems/src/player.rs`, registered seventh in the systems' order) looks for one
under the DataStore key `physics_world`, which nothing inserts, so it returns at once every tick.
The `PhysicsBody` component (`ecs/components.rs`) is attached to nothing. rapier is built with
`enhanced-determinism` (BUG-426) and held at 0.22 (Cargo.toml says why).

## 3. Data and modding

- **`data/game.csv`** (reloads live on save, `hot_reload_gates.rs`): `gravity_m_s2` (aboard,
  default 9.81, 0 to 50; the controller clamps to 0.01 to 50); the walking paces
  `walk_speed_<level>_mps`, `run_speed_<level>_mps`, `crouch_speed_<level>_mps` for the levels of
  `walk_pace` in `data/gameplay/levels.json` (Realistic 1.4/4.0, Brisk 2.0/6.0, Simplified 5.0/9.5;
  `engine/walk_pace.rs`). A new pace is a level plus its three rows, no code.
- **`data/planets/<id>.ron`** (reloads live): `gravity` and `gravity_curve`.
- **`data/medical/falls.ron`**: the landing speeds that hurt, and how much.
- **Walls, doors, stairs and guards** come from the home and ship structure data
  (`data/homes/<kind>.ron`, the generated ship's `data/ship/`, the build editor's saves), not
  from a collision file: collision is derived from the same pieces that are drawn.
- **Not data yet:** the player radius (0.3 m), eye height (1.7 m), knee, step up, guard clearance,
  jump speed and the substep length are Rust constants in `wall_collision.rs`, `footing.rs` and
  `camera.rs`. The two written twice are held equal by tests: the step up by
  `crossing_tests/wall_collision_homestead_walk.rs`, the eye height by a test in `footing.rs`.

## 4. Interfaces

- **Called by:** the step's stages `frame_walk_aboard`, `frame_planet_walk`, `frame_collide_drive`
  and `frame_bridges` (the landing) ([frame-loop.md](frame-loop.md)); the headless walk runs the
  same stages.
- **Reads:** `EngineState::wall_colliders`, `shut_doors`, the ship structure in `GuiState`, the
  elevator state, the blueprint registry for built pieces.
- **Writes:** the camera's position and the controller's vertical state; a landing into the
  `FallWatch`; nothing in the ECS world, apart from what the systems then do with an injury.
- **Rigs and IPC:** the showcase verbs `walk`, `face`, `hold` and `cam` drive the body as a player
  would ([dev-ipc.md](dev-ipc.md)); `just verify-storeys` and `just verify-falls` judge the result.

## 5. Rules that must stay true

- **A sweep, not a push-out:** a body never passes a gap narrower than itself, and where a walk
  ends does not depend on the frame rate. The tests in `wall_collision.rs` and the crossing tests
  (`src/engine/crossing_tests/wall_collision_*.rs`) hold it.
- **The constants written twice agree** (step up in `wall_collision.rs` and `footing.rs`, eye height
  in `wall_collision.rs` and `camera.rs`): `crossing_tests/wall_collision_homestead_walk.rs` and a
  test in `footing.rs` hold them.
- **Collision belongs to the step** (frame stage 8), before anything draws
  (`tests/frame_split_lint.rs`).
- **Planet positions stay in f64** to the ground sampler ([renderer.md](../ai/renderer.md), planet
  scale).
- **Anything touching rapier, the renderer or the GUI is gated `native`;** `wall_collision.rs` is
  plain geometry and compiles into the relay.

## 6. Limits and known gaps

- **No rigid bodies.** Nothing tumbles, stacks or is knocked over; a dropped item is placed, not
  simulated. rapier is linked and dormant.
- **`PlayerControllerSystem` is a registered no-op** (section 2); `data/game.csv`'s
  `terminal_velocity` row is read by nothing (the surface walk's limit is the constant
  `TERMINAL_FALL_MPS`).
- **Walls are vertical segments.** Collision is horizontal (XZ) and by height band; sloped
  surfaces are ramps cut into step slices (`RAMP_SLICE_M`, 0.25 m).
- **Collision on a planet** covers built pieces only, not terrain features or trees.
- **The drive's felt gravity** (`humanity_systems::flight::felt_gravity`) reaches the body's
  environment (the g-load effects), not the walk: aboard, the walk always uses `gravity_m_s2`.
- **Climbing over a guard on purpose** does not exist yet (`GUARD_CLEAR_M`'s comment).

## 7. What is next

Written plans: [gravity-and-movement.md](gravity-and-movement.md) ("The five real gaps", "The
locomotion toolkit": gravity as a vector sum, mag boots first, then grapples and jet packs, and the
note that a grapple means waking rapier); [construction-architecture.md](construction-architecture.md)
(destruction: disconnected islands become rapier rigid bodies that fall);
[headless-sim-runner.md](headless-sim-runner.md) increment 6 (the planet's ground owned by the
simulation, so the planet walk runs headless).

*Suggestions (not written plans):* move the body constants to a data file the way the walking
speeds are; either wire `terminal_velocity` from game.csv or drop the row; and decide whether the
dormant `PhysicsWorld` and `PlayerControllerSystem` stay until debris needs them or go under the
KISS rule.

## 8. Where to look

- `crates/humanity-ship/src/wall_collision.rs`: `WallSegment`, `SegmentKind`, `resolve`, the
  segment builders.
- `src/engine/footing.rs`: floors by height, ceilings, ladders, elevators, gates.
- `src/engine/frame_collide_drive.rs`: the wall sweep in the frame, driving.
- `src/renderer/camera.rs`: `CameraController` (walk, jump, gravity, ladders, substeps).
- `crates/humanity-systems/src/surface_walk.rs`, `surface_move.rs`: the planet walk.
- `crates/humanity-core/src/physics/landing.rs`, `crates/humanity-systems/src/falls.rs`: falls.
- `crates/humanity-core/src/physics/mod.rs`: the dormant rapier wrapper.
- `src/engine/walk_pace.rs`: the walking paces from data.
- Tests: the unit tests in `wall_collision.rs` and `footing.rs`,
  `src/engine/crossing_tests/wall_collision_homestead_walk.rs`,
  `wall_collision_placed_piece_walk.rs`, `surface_walk_drawn_ground.rs`,
  `surface_move_stand_still.rs`; the rigs `just verify-storeys`, `just verify-falls`.
