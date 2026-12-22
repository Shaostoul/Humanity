# Movement aboard: walking, standing and falling on the ship and on the ground

**Status (2026-12-11):** Built. Wall collision v0.556, stairs and pieces underfoot v0.584, ladders
v0.589, elevators v0.590, teleporters v0.584 with ids and relay checks in ship homes increment 4,
storeys found by height in increment 7 (2026-10-20/21), long frames cut into substeps (BUG-207)
and walking down stairs (BUG-208) on 2026-10-20, falls that hurt on 2026-10-20, the planet walk's
two control laws v0.1109, walking paces 2026-11-09 and 2026-11-11, furniture that stops the body
2026-11-13. Planned: the tools and gravity sources of
[gravity-and-movement.md](gravity-and-movement.md) (zero g, mag boots, jetpacks, grapples, thrust
and spin gravity); none is built.
**Code:** `src/engine/frame_walk_aboard.rs`, `src/engine/footing.rs`,
`src/renderer/camera.rs` (`CameraController`), `src/engine/frame_collide_drive.rs`,
`crates/humanity-ship/src/wall_collision.rs`, `standing.rs`, `lifts.rs`, `transit.rs`, `moves.rs`,
`src/engine/move_check.rs` and `src/relay/handlers/move_check.rs`,
`crates/humanity-core/src/physics/landing.rs`, `crates/humanity-systems/src/falls.rs`, and on a
planet `src/engine/frame_planet_walk.rs`, `crates/humanity-systems/src/surface_move.rs`,
`surface_walk.rs`.
**Data:** `data/game.csv` (gravity, paces), `data/gameplay/levels.json` (`walk_pace`),
`data/medical/falls.ron`, `data/ship/shared_world.ron`, `data/planets/<body>.ron` (`gravity`),
`data/blueprints/structure_types.ron` (piece sizes and steps), `data/keybinds.toml`.
**Related:** [gravity-and-movement.md](gravity-and-movement.md),
[home-and-ship-structure.md](home-and-ship-structure.md) (where the walls, slabs and pieces come
from), [structure-pieces.md](structure-pieces.md),
[ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md) (the upper floor as built),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) (increment 4, the relay's speed check),
[world-interactions.md](world-interactions.md), [build-editor.md](build-editor.md),
[artificial-planet.md](artificial-planet.md).

## 1. What it is for

A person aboard walks through a home of several storeys, climbs stairs, ladders and lifts, steps
off a deck and lands, and on a planet walks a curved, turning ground. The rules must agree at any
frame rate (a slow frame must not skip a stair tread or turn a step into a fall), must agree with
what the relay will accept from a game in a shared world, and must make a fall from height hurt
the way impact speed hurts a real body.

**The player is the camera.** There is no rigid body: `CameraController` in
`src/renderer/camera.rs` moves the camera's eye directly, and rapier's `PhysicsWorld` is never
stepped (`wall_collision.rs`, top comment). The body's feet are the eye less the eye height
(1.7 m, `wall_collision::EYE_HEIGHT_M`).

## 2. How it works

### 2.1 One frame aboard, in order

`src/engine/frame_step.rs` runs the frame's world stages in a fixed order. The ones that move the
body aboard:

1. **`frame_walk_aboard::run`**:
   - `interact::tick` moves a granted interaction on (seated, lying: the capsule is held).
   - `footing::elevator_tick` runs every elevator car toward its stop; a rider on a car rides it.
     Out of first and third person, or in the build editor, `pause_elevators` keeps each car where
     it is.
   - `Footing::floor_under` finds the floor under the eye, and `ceiling_over` the slab underside
     over the head; both go to the controller (`set_ground_floor`, `set_ceiling`).
   - `move_check::teleporter_tick` jumps a body standing on a paired teleporter pad.
   - `footing::ladder_at` gives the controller the climb span of the ladder at the feet.
   - `CameraController::update_camera_with_floor` walks the body, cutting a long frame into steps
     no longer than `WALK_SUBSTEP_M` (0.2 m, at most 16) and asking `Footing::along` for the floor
     and ceiling between them, where the walls and gates will have held the body.
2. `frame_planet_walk::run`: the planet walk (section 2.7); aboard it does nothing.
3. **`frame_collide_drive::run`**: `wall_collision::resolve` sweeps the body from where it started
   the frame to where the walk left it, against the static wall segments and this frame's
   blockers: shut doors, elevator landing doors and ladder hatch gates (`footing::shut_gates`),
   finished built pieces (`build_place::built_piece_segments`) and furniture
   (`crowd_walk::furniture_walls_near`, skipping the seat you sit on).
4. `frame_look_env::run`: the walk-up targets ([world-interactions.md](world-interactions.md)).
5. **`frame_bridges::run`**: a landing the walk saw is taken (`take_landing`) and handed to the body
   (`systems::falls::player_landed`).
6. `doors::tick` eases the doors; the next frame's walk collides against what it leaves.

### 2.2 Finding the floor: by height

`src/engine/footing.rs` `Footing::floor_under` (`:129`) answers "where is the floor under this
body" in two parts:
1. **The room's floor:** of the rooms over the point on a body's ground, and the decks of the zones
   whose footprint holds it, the highest floor no higher than the feet plus a step up. A zone's deck
   counts everywhere in its footprint but where a lift's shaft passes up through it (the car is the
   floor there).
2. **Raised** to the highest surface there no more than `STEP_UP_M` (0.6 m) above where the body
   last rested: a floor slab's top, a stair tread, ramp, deck or platform
   (`structure::walk_surface`), an elevator car, or the top of a finished built piece. Going down is
   always allowed.

**Checked against the code 2026-12-18:** a doorway's cells belong to no room, and since the home
pod stands 18 m under every plot the rooms over a doorway of the house were the pod's, so a body
standing in one dropped onto the pod's ceiling (the headless walk caught it). The zones' decks
were added to part 1 for that; `a_body_standing_in_a_doorway_stays_on_its_own_deck` in footing.rs
stands a body in every door of the house and of p1's pod.

An upstairs room has no floor of its own, only its slabs, so a stairwell or shaft inside its box is
a hole you fall through. A body just placed somewhere (a teleport, the build editor's close, a
respawn) is measured from its feet instead of its last floor (`placed_since_walk`, `reseat`), and a
placement asks `crates/humanity-ship/src/standing.rs` first: a spot is a place to stand only with
2.0 m of room over it (`moves::STANDING_ROOM_M`), over a solid slab inside a room above the ground
(never a glass lid), clear of walls and not inside a solid piece.

### 2.3 Walls: a sweep against segments, by height

`crates/humanity-ship/src/wall_collision.rs` turns every wall, shell edge and shut door into a thin
2D segment with a half-thickness. `resolve` moves the body (radius `PLAYER_RADIUS`, 0.3 m) along
its step, stops it at the first segment it touches and slides it along that segment with the rest
of the step, so a body never passes a gap narrower than itself and the end point does not depend
on the frame rate. Each segment has a `SegmentKind`:
- **Wall:** stops a body where the wall stands across its knee-to-eye band (`stops_body`, knee
  `KNEE_M` 0.4 m). A wall upstairs stops a body upstairs and not the one walking under it.
- **Lintel:** the wall over an opening, so a body a storey up walks into it and one in the doorway
  passes under.
- **Step:** a stair's step stops a body whose feet are lower than its top less a step up, so a
  flight is climbed from its foot and walked into from its side.
- **Guard:** a balustrade stops any body whose feet are under its rail plus `GUARD_CLEAR_M`
  (0.3 m), so a jump does not carry a body over it.

Walls are skipped in the build editor and in dev flight (noclip).

### 2.4 Up and down: steps, jumps, ceilings, gravity

In `CameraController::update_first_person` (`camera.rs:1459`):
- **Stepping down:** a floor that drops by no more than `STEP_DOWN_M` (0.3 m) is followed; a deeper
  drop is an edge and the body is in the air (Space does nothing until it lands).
- **Jumping:** Space when grounded launches at `jump_speed` (5.0 m/s, `JUMP_SPEED_MPS`) times the
  carried load's share (`jump_scale`, `src/engine/carry_load.rs`: none when overloaded in the
  Realistic carrying mode), never while riding a lift.
- **Gravity:** `interior_gravity` pulls down each step. On landing, the impact speed is computed
  from the height fallen since the top of this time off the ground
  (`physics::landing::landing_speed`, v^2 = v0^2 + 2gh), not from the integrated velocity, so it is
  the same at any frame rate.
- **Ceilings:** a jump or climb under a slab stops with the eye `HEAD_ABOVE_EYE_M` (0.12 m) under
  its underside (`keep_head_under_ceiling`), and slab edges keep a head risen beside an opening
  from going under the slab (`footing::slab_edges`).
- **Crouching** (C) lowers the view by `CROUCH_VIEW_DROP_M` (0.55 m) only; the body's height in the
  world stays the standing one.

### 2.5 Ladders, elevators, teleporters

- **Ladders** (`footing::ladder_at`, the ladder's span by height): at a ladder, Space climbs and
  Shift descends at 0.6 of the walk speed, gravity suspended, clamped to the span. Shift climbs down
  only while on the ladder, so Shift at a ladder's top on a floor is still a sprint. Let go part way
  and you hang on (a body slower than `LADDER_GRAB_M_S`, 1.0 m/s); step away and you fall from
  there. A ladder through a slab has a hatch whose gate is shut to a walk and open to a climber
  (`ladder_gates`, the gap `HATCH_SIDE_CLEAR_M` wider than the ladder each side).
- **Elevators** (`crates/humanity-ship/src/lifts.rs` lists each lift and the stops its shaft spans;
  `footing::elevator_tick` runs the cars, keyed by zone id and piece id): a car travels at its
  type's speed, else `ELEVATOR_SPEED_M_S` (1.5 m/s; the home lift's is 1.0). On the car, Space sends it up a stop and Shift down; a body within
  `LANDING_M` (0.45 m) of a landing and `CALL_REACH_M` (1.0 m) of the shaft calls it. A landing's
  door (`GATE_HEIGHT_M` 2.2 m) stays shut while the car is elsewhere, so nobody walks into the
  shaft. Car state is not saved.
- **Teleporters** (`crates/humanity-ship/src/transit.rs`): a pad paired with another by id jumps you
  there (`move_check::teleporter_tick`) and re-arms once you step off every pad. The jump is
  declared to the relay in the next position update (`MoveDecl::Link`).

### 2.6 The relay's half: how fast anyone may go

In a shared world the relay holds each player where their last accepted move left them and
answers a move faster than anyone can go with a correction (`src/relay/handlers/move_check.rs`).
The limits are `data/ship/shared_world.ron` `moving`: `on_foot_mps` 25, `vertical_mps` 20, a
`jitter_margin`, `banked_s`, `slack_m`, and declared jumps (a teleporter, shutting the build
editor) at most one a second with two in reserve. `src/engine/move_check.rs` stands the player
where the relay holds them when a correction arrives, says so on screen at most once every 10 s,
and declares real fast moves (`declare`). Both sides read one set of rules
(`crates/humanity-ship/src/moves.rs`). The relay holds no copy of anyone's home, so its storey
bands assume 3.0 m storeys (`moves::STOREY_M`) and reach is 5 m on the person's storey
(`INTERACT_REACH_M`, `on_my_storey`). A test holds the walk's fastest sprint, with every speed
buff, under the relay's on-foot limit (`src/gui/crossing_tests/ship_moves.rs`).

### 2.7 On a planet's ground

Off the ship the frame lock keeps the player standing on a turning body
(`frame_planet_walk.rs`). `crates/humanity-systems/src/surface_move.rs` picks one of two control
laws each frame: **Walk** (gravity, a ground clamp, no vertical command unless a vertical key is
down) or **DevFlight** (no gravity, a still stick holds altitude exactly). `surface_walk.rs` owns the
geometry and the radial ballistics: free fall is clamped at `TERMINAL_FALL_MPS` (55 m/s), and the
walk clamp keeps the feet on the ground the terrain draws. Gravity there is the body's own,
`PlanetDef::gravity_at` from `data/planets/<body>.ron` (constant for natural bodies, a curve on a
manufactured world: [artificial-planet.md](artificial-planet.md)), floored at 0.01. A landing is
reported as `RadialStep::impact_m_s` and goes to the same fall watch (`CameraController::surface_step`).
The two walks are exclusive (`surface_translation_owned`); the planet walk has no ladders or
elevators. The frame and coordinate side is another document's subject.

### 2.8 Falls

`crates/humanity-core/src/physics/landing.rs` `FallWatch` decides whether a landing can hurt: not
under `LANDING_M_S` (1.0 m/s), not onto water, not one that began in dev flight or after something
else moved the body (`exempt`), and a ladder starts the count again (`supported`).
`crates/humanity-systems/src/falls.rs` turns the impact speed into health lost and, past a
threshold, a wound that slows walking while it heals, by `data/medical/falls.ron`. The thresholds
are speeds, so the same rule holds under any gravity: a drop on the Moon has to be about six times
higher to land as hard. Two modes follow Settings > Gameplay > Illness and injury: Realistic reads
the speeds as cited, Forgiving (the default) reads each fall at `speed_share` (0.7) of its speed.

## 3. Data and modding: where the tuning numbers live today

The 2026-12-08 rule (CLAUDE.md, "Moddable with a text editor") wants every number a person might
change in a Notepad-editable file the running app reloads. Today it is split:

**In data:**

| Number | File | Value | Reload |
|---|---|---|---|
| Gravity aboard | `data/game.csv` `gravity_m_s2` | 9.81 m/s^2 (1 g), clamped 0.01 to 50 | Live (`hot_reload_gates.rs`) |
| Walk, run, crouch speed per pace | `data/game.csv` `walk_speed_<pace>_mps`, `run_speed_<pace>_mps`, `crouch_speed_<pace>_mps` | Realistic 1.4 / 4.0 / 0.8; Brisk 2.0 / 6.0 / 1.0; Simplified 5.0 / 9.5 / 1.6 | Live (`walk_pace::apply`); a new pace is a level in `data/gameplay/levels.json` plus three rows |
| The pace chosen | `data/gameplay/levels.json` `walk_pace` (default `simplified`) | Settings > Gameplay | Live |
| Fall harm and wounds | `data/medical/falls.ron` `harm`, `steps`, `forgiving.speed_share` | 6.26 m/s: 2 health and a sprained ankle; 7.73: 10 and a broken ankle; 10.93: 35 and a broken leg; 17.29: 100 | Read when the food system is built (`FoodSystem::new`); disk first, a built-in copy if missing |
| The relay's speed limits | `data/ship/shared_world.ron` `moving` | Above | Read from the data folder, a built-in copy if missing |
| Planet gravity | `data/planets/<body>.ron` `gravity` | Earth 9.81 | With the planet data |
| Piece sizes, step counts | `data/blueprints/structure_types.ron` | The stairs: 16 risers over 3.0 m | Compiled in: a rebuild |
| Keys | `data/keybinds.toml` `[movement]` | W A S D, Space, Shift, C | Live |

**In code** (a change needs a rebuild):

| Number | Where | Value |
|---|---|---|
| Fallback walk speed, sprint factor, jump speed | `camera.rs` `WALK_SPEED_MPS`, `SPRINT_FACTOR`, `JUMP_SPEED_MPS` | 5.0 m/s, 1.9, 5.0 m/s (the first two only when `game.csv` lacks a row) |
| Substep, step down, head over eye | `camera.rs` `WALK_SUBSTEP_M`, `STEP_DOWN_M`, `HEAD_ABOVE_EYE_M` | 0.2 m, 0.3 m, 0.12 m |
| Crouch | `camera.rs` `CROUCH_FACTOR`, `CROUCH_VIEW_DROP_M` | 0.57, 0.55 m |
| Ladder | `camera.rs` (0.6 x walk speed, inline), `LADDER_GRAB_M_S` | 1.0 m/s |
| Step up | `footing.rs` and `wall_collision.rs` `STEP_UP_M` (written twice, a test holds them equal) | 0.6 m |
| Body | `wall_collision.rs` `PLAYER_RADIUS`, `EYE_HEIGHT_M`, `KNEE_M`, `GUARD_CLEAR_M` | 0.3, 1.7, 0.4, 0.3 m |
| Elevators | `lifts.rs` `ELEVATOR_SPEED_M_S` (humanity-ship); `footing.rs` `LANDING_M`, `CALL_REACH_M`, `GATE_HEIGHT_M` | 1.5 m/s, 0.45, 1.0, 2.2 m |
| Storey and standing room | `moves.rs` `STOREY_M`, `STANDING_ROOM_M`; `storey_edits.rs` `NEW_STOREY_M` | 3.0, 2.0, 3.0 m |
| Landing threshold | `landing.rs` `LANDING_M_S` | 1.0 m/s |
| Planet fall | `surface_walk.rs` `TERMINAL_FALL_MPS` | 55 m/s |

Many of the code numbers are geometry the data is held to by tests (a substep shorter than any
tread, a step down deeper than any riser), so moving them to data would also move those checks to
load time. That is this writer's note, not a plan.

## 4. Interfaces

- **Keys:** `move_forward`, `move_back`, `move_left`, `move_right`, `jump` (Space: also ladder up and
  lift up), `sprint` (Shift: also ladder down on a ladder and lift down), `crouch` (C), in
  `data/keybinds.toml`.
- **CameraController** (`camera.rs`): `set_ground_floor`, `set_ceiling`, `step_up_from`,
  `placed_since_walk`, `set_climb_zone`, `set_on_lift`, `take_lift_press`, `set_interior_gravity`,
  `update_camera_with_floor`, `surface_step`, `take_landing`, `held` (an interaction holding the
  capsule), `jump_scale`, `speed`, `sprint_factor`.
- **EngineState:** `elevator_state` (`ElevatorCars`), `wall_colliders`, `shut_doors`, `aboard_station`,
  `room_bounds` (on `gui_state`), `surface_owns_translation`.
- **Network:** the movement message carries position and stance (`humanity_core::stance`); the
  relay's corrections and `MoveDecl` declarations (`moves.rs`).
- **Dev IPC and probes:** `src/engine/storey_probe.rs` (the walk between storeys),
  `src/engine/body_probe.rs` (health, wounds, landings), the showcase `walk_to` verb
  (`move_check::walk_tick`), and the `hold` verb (`src/engine/verbs.rs`, movement keys only).

## 5. Rules that must stay true

- **Any frame rate walks the same.** `footing.rs` tests:
  `walking_up_the_stairs_at_a_low_frame_rate_stands_on_every_tread`,
  `walking_off_the_top_of_the_stairs_falls_the_same_height_at_any_frame_rate`,
  `at_sixty_frames_a_second_the_walk_is_unchanged`.
- **The data is held to the walk:** `every_stair_tread_is_deeper_than_a_walk_substep`,
  `every_stair_riser_is_a_step_down`.
- **Walking down stairs is not a fall; Space mid-fall does not jump:**
  `walking_down_the_stairs_is_not_a_fall`, `space_pressed_in_mid_fall_does_not_jump`.
- **Storeys:** `a_body_stands_on_the_floor_of_its_own_storey`, `a_jump_under_a_slab_does_not_pass_it`,
  `a_head_risen_beside_an_opening_does_not_go_under_the_slab`.
- **Lifts and ladders:** `the_elevator_rides_a_storey_up_and_down_and_comes_when_called_from_upstairs`,
  `a_landing_with_the_car_away_does_not_let_a_body_into_the_shaft`,
  `the_ladder_hatch_is_shut_to_a_walk_and_open_to_a_climber`,
  `an_edit_that_removes_an_earlier_piece_leaves_each_elevator_its_own_car`.
- **The sweep's eye is the body's:** `the_sweeps_eye_height_is_the_bodys`.
- **Walking the homestead with the real footing:**
  `src/engine/crossing_tests/wall_collision_homestead_walk.rs` and
  `wall_collision_placed_piece_walk.rs`.
- **The walk never outruns the relay** (`src/gui/crossing_tests/ship_moves.rs`, against
  `WALK_SPEED_MPS`, the sprint and the buffs).
- **The planet walk:** `src/engine/crossing_tests/surface_move_stand_still.rs`,
  `surface_walk_drawn_ground.rs`.
- **In the real game:** `just verify-storeys` walks the homestead's stairs, lift, ladder, guards and
  slab undersides; `just verify-falls` climbs ladder-1 by holding Space, lets go at the top (the
  body must hold on), steps back off and is judged on the wound and health the falls data
  predicts, then checks that a placement 3 m up and world entry hand the body no landing.

## 6. Limits and known gaps

- **No zero g, and no gravity but one constant per place.** Aboard is `gravity_m_s2` everywhere
  (no spin gradient, no thrust); both walks clamp gravity to at least 0.01. The vector-sum model and
  its five real gaps (no lateral velocity, two movement systems, no long raycast, no item verbs) are
  [gravity-and-movement.md](gravity-and-movement.md).
- **Two walks that do not share features:** the aboard walk has ladders, lifts and teleporters; the
  planet walk has curved ground, ballistics and swimming. They never run together.
- **`terminal_velocity` in `data/game.csv` is read by nothing.** The aboard walk has no fall speed
  cap; the planet walk uses its own `TERMINAL_FALL_MPS` constant. A dead knob that looks live.
- **A stale comment:** `camera.rs`'s `WALK_SUBSTEP_M` and `STEP_DOWN_M` explanations describe "the
  'stairs' climb 3.6 m in 14 steps"; `structure_types.ron` now has 16 risers over 3.0 m (281 mm
  treads; the house stairs 254 mm). The tests read the data, so the numbers still hold.
- **The relay assumes 3.0 m storeys** for reach and bands, while a home's slabs may sit at any
  height (`moves.rs`, `STOREY_M` and `STANDING_ROOM_M` comments).
- **Most walk numbers are code constants** (section 3).
- **Elevator cars are not saved**: their state is runtime only (`elevator_state`).

## 7. What is next

Written plans:
- [gravity-and-movement.md](gravity-and-movement.md): mag boots first, then the locomotion
  primitives, g-load effects, thrust and spin gravity; no dates set.
- Lifts and rail as declared transit links (`transit.rs` header: "lifts and rail are later rungs of
  the same idea"; [ship-homes-and-logistics.md](ship-homes-and-logistics.md) section 5.10).
- [crowd-navigation.md](crowd-navigation.md) moves the crowd's walkers on the same floors.

Suggestions (this writer's): remove or wire `terminal_velocity`; move the ladder climb rate and the
elevator speed into data; fix the stale stair comment in `camera.rs`.

## 8. Where to look

- `src/engine/frame_step.rs`: the order of the frame's world stages.
- `src/engine/frame_walk_aboard.rs`: elevators, footing, teleporters, ladders, then the walk.
- `src/engine/footing.rs`: `Footing` (`floor_under` `:129`, `ceiling_over`, `along`), `elevator_tick`
  (`:369`), `shut_gates`, `ladder_at` (`:612`), `slab_edges`, and the walk tests.
- `src/renderer/camera.rs`: `CameraController`, `update_first_person` (`:1459`), the walk constants.
- `src/engine/frame_collide_drive.rs`: the wall sweep and its blockers.
- `crates/humanity-ship/src/wall_collision.rs`: segments, kinds, `resolve`.
- `crates/humanity-ship/src/standing.rs`: where a placed body may stand.
- `crates/humanity-ship/src/lifts.rs`, `transit.rs`: lifts and teleporter links.
- `crates/humanity-ship/src/moves.rs`, `src/engine/move_check.rs`, `src/relay/handlers/move_check.rs`:
  the shared world's speed rules.
- `crates/humanity-core/src/physics/landing.rs`, `crates/humanity-systems/src/falls.rs`,
  `src/engine/frame_bridges.rs`: falls.
- `src/engine/walk_pace.rs`, `src/engine/carry_load.rs`, `src/engine/hot_reload_gates.rs`: paces,
  load, live gravity.
- `src/engine/frame_planet_walk.rs`, `crates/humanity-systems/src/surface_move.rs`, `surface_walk.rs`:
  the planet walk.
