# Camera system: the player's view in first person, third person and the orbit camera

**Status (2026-12-11):** built. Three modes (first person, third person, orbit) with eased
switches; third person walks the same body as first person since character animation rung 1
(2026-11-08); the crouch's lowered view (2026-11-09) and the eye riding the drawn head (2026-11-10);
a planet-surface basis whose horizon stays level anywhere on a globe; the off-axis mirror camera
(2026-11-21); the anti-aliasing jitter (2026-11-13). Not built: camera collision in third person,
head bob as a separate effect, saved camera state per place, the zoom ladder from a person to the
galaxy (the Maps page does that with its own camera, below).
**Code:** `src/renderer/camera.rs` (`Camera`, `CameraController`, `CameraMode`).
**Data:** `data/keybinds.toml` (the keys), the Settings values in the person's settings file.
**Related:** [character-animation.md](character-animation.md) (the body the camera rides),
[mirrors.md](mirrors.md) (the off-axis camera), [maps-zoom-to-anything.md](maps-zoom-to-anything.md)
(the Maps page's own camera), [in-world-screens.md](in-world-screens.md) (camera posts),
[../ai/renderer.md](../ai/renderer.md) (renderer rules).

This page replaces the 2026-03 description, which called the camera an ECS component and described
head bob, an F key, Tab cycling and a scale ladder that were never built that way. The early
five-mode concept is named at the end of this doc, under "Earlier documents this replaces".

## 1. What it is for

The camera is where the player sees the world from: their own eyes when walking and working, a view
from behind and beside their body to see themselves and what is around them, and a free view that
circles a point for building and looking over a home. The same `Camera` also serves every
off-screen view (the hi-res screenshot, the in-world camera screens, a mirror's reflection), so one
set of matrices drives every pass that draws the 3D world.

## 2. How it works

**One camera, held by the engine.** `Camera` (`camera.rs` ~:235) is a plain struct and a field of
`EngineState` (`src/engine/state.rs` ~:193, `camera`), beside `controller: CameraController`. It is
not an ECS component. It is `Clone`, so an off-screen render takes a copy with its own aspect and
leaves the live camera alone.

**What it holds.** `position` (the standing body's eye, f32 in the render frame), `yaw` and
`pitch` (radians), `fov_degrees`, `near` 0.1 m and `far` 1e12 m, `projection` (perspective or
orthographic), `mode`, and per-mode state: `tp_distance`, `tp_shoulder_offset` and `tp_target` for
third person, `orbit_target`, `orbit_distance` and `ortho_size` for the orbit camera. Beside them:
`world_position` (f64, the absolute position), `surface_mode` and `surface_up` (the planet basis),
`roll` (dev flight's bank), `view_drop` and `view_offset` (where the first-person eye is DRAWN
from, a view offset only), `lens_shift_x` (the character showroom's sideways shift) and `off_axis`
(a mirror's own matrices).

**The modes** (`CameraMode`, ~:171):

| Mode | Where the eye is (`effective_position`) | What it looks at | What moves the body |
|---|---|---|---|
| First person | `position`, lowered by `view_drop` and moved by `view_offset` | straight ahead (yaw, pitch) | the walk (WASD, jump, sprint, crouch) |
| Third person | `tp_target` + back x `tp_distance` + right x `tp_shoulder_offset` + 0.5 m up | the same direction as first person, from behind the shoulder | the same walk: `walks_body()` is true for both |
| Orbit | `orbit_target` + back x `orbit_distance` | `orbit_target` | nothing: the body stays where it stood |

**Switching** (`Camera::switch_mode`, ~:640). A switch snapshots the eye, yaw, pitch and field of
view, then eases from the snapshot to the new mode over 0.4 s with a cubic ease-in-out (position
and look target lerped, field of view lerped). First to third person starts the follow at the
body; entering the orbit camera aims it at a point 5 m ahead on the level (from first person) or at the body
(from third). Returning to first person leaves the body where it is: it used to jump to the other
camera's eye, which let a player move through walls in the shared world (the code's comment, ship
homes increment 4 review).

**Each frame** `CameraController::update_camera_with_floor` (~:1186) applies the switch requests,
advances the transition, consumes the mouse and wheel, then:
- first and third person run `update_first_person`: mouse look (pitch held short of straight up
  or down), then, unless held by an interaction or walked by the planet's frame lock, the aboard
  walk with gravity, stairs, ladders, the ceiling and falls (split into steps of at most
  `WALK_SUBSTEP_M` 0.2 m on slow frames, BUG-207);
- third person then follows the body (`follow_body`): the wheel changes the distance by 0.5 m a
  notch, between 1.5 and 8 m (3 m to start);
- the orbit camera runs `update_orbit`: middle-drag turns, right-drag pans along the floor plane,
  the wheel zooms by 10% a notch (1 to 1000 m; the orthographic size 0.5 to 500), WASD pans the
  point. Left click is left free for picking things in the view.

**First-person eye details.** Crouching lowers the drawn eye by `CROUCH_VIEW_DROP_M` (0.55 m),
eased over 0.12 s, while the body's height for floors, walls and reach stays the standing one.
With the player's body drawn in first person and Reduce motion off, the eye rides the drawn head
(`src/engine/animation.rs`, `view_offset`, low-passed so a step does not shake the picture): that
is the only head movement there is; no separate head bob exists.

**On a planet.** The frame lock (`src/engine/frame_lock.rs`: surface walking below 10 km,
co-rotation to 100 km, inertial flight by 1,000 km) turns `surface_mode` on with the local radial
as up (`Camera::set_surface_up`), so the horizon is level anywhere on the globe; the look direction
is preserved across the change of basis (v0.909, after the operator lost his aim across the blend)
and rides the planet's spin (`co_rotate_look`, v0.994). In the co-rotation band the frame lock moves
the body, not the controller (`surface_translation_owned`); the planet walk is
`crates/humanity-systems/src/surface_move.rs`. The basis math is
`crates/humanity-core/src/camera_angles.rs`.

**Collision.** The BODY collides, not the camera. Aboard, in first and third person, the walk is
swept against the home's walls and shut doors with a 0.3 m radius
(`humanity_ship::wall_collision::resolve`, called from `src/engine/frame_collide_drive.rs`), and
floors come from `src/engine/footing.rs`. Off in dev flight (noclip) and in the build editor.

**Matrices.** `view_matrix` is a right-handed look-at (rolled by `roll` in flight);
`projection_matrix` is a reverse-Z perspective (near and far swapped for depth precision) or an
orthographic box, shifted by `lens_shift_x` when set. `uniforms()` packs the `CameraUniforms`
block every world shader reads; `celestial_uniforms()` swaps in the celestial pass's huge-range
projection (`humanity_terrain::celestial_projection`). An `off_axis` camera returns its own view,
projection and eye unchanged. The anti-aliasing jitter and last frame's matrix are stamped into the
uniforms by the renderer (`Renderer::taa_camera`, `src/renderer/taa.rs` ~:487), not by the camera.

**A view away from the body** (`Camera::photo`): photo mode's and, since 2026-12-26, a ghost's (F9, docs/design/astral-projection.md).
`position` stays the body's eye; `seen_from` is where the picture is seen from, for whatever is drawn finer near you.

**Dev flight** (fly mode, the Cheats page's switch, which F9 ends, cheats-gated since 2026-12-11): W/S along the full look direction, A/D
strafe, Space up and Shift down along the local up, Q/E roll; speed times `fly_speed_mult` up to
`LOCAL_FLY_MULT_MAX` (1000), above which the engine moves the ship's f64 position instead so the
f32 camera does not jitter.

## 3. Data and modding

- **`data/keybinds.toml`** (TOML, read live: saving the file changes the keys at once). The
  `[camera]` group: `toggle_view = ["V"]` (first and third person; from orbit, back to first),
  `orbit_camera = ["M"]` (in and out of the orbit camera), `toggle_ortho = ["O"]` (orthographic, in
  the orbit camera only), `shoulder_swap = ["Q"]` (third person; Q rolls left in dev flight),
  `free_cursor = ["AltLeft", "AltRight"]`,
  `photo_mode = ["P"]` (a camera of its own beside you, [camera-blur.md](camera-blur.md) section 4). Movement keys are in `[movement]`. Tab is
  `reveal_peek` in `[interaction]`, not a camera key. A person's own changes live in
  `%APPDATA%\HumanityOS\keybinds.toml` (Settings > Controls opens it) and win over the shipped file.
- **Settings** (the person's settings file, `src/config.rs`): `fov` (Settings > Graphics, 60 to
  120 degrees, default 90, clamped again in `engine::ipc::effective_fov`), `mouse_sensitivity`
  (Settings > Controls, 0.02 to 1.0, default 0.25), `invert_y`, `crouch_toggle` (Hold or Toggle),
  and under Gameplay `fp_body` (show my body in first person, default on) and `reduce_motion`
  (keeps the eye off the head's motion). Applied when a setting changes (and on the boot frame) in
  `src/engine/frame_tail.rs` ~:490.
- The walking pace (walk, run and crouch speeds) is data in `data/game.csv`, applied by
  `engine::walk_pace`; interior gravity is the `gravity_m_s2` row there.
- Still in code: the third-person and orbit distances, the 0.4 s transition and the crouch drop.
  Suggestion: move them to a data file for modders, as the moddable-with-a-text-editor rule asks.

## 4. Interfaces

- **Input.** Native: key events become `GameAction`s through the bindings
  (`humanity_core::input::bindings`) and reach `CameraController::apply_action` through
  `engine::input::apply_game_action` (`src/engine/input.rs` ~:112). The WASM entry
  (`src/wasm_entry.rs`) calls `process_key` with fixed key names instead, where Tab cycles the
  modes and F or V toggles the view (a separate, older path the native app does not use).
- **Set by the engine each frame:** the floor and ceiling (`set_ground_floor`, `set_ceiling`), the
  ladder zone, `held` (seated or lying, from `engine::interact`), `fly_mode`, `showroom_lock`,
  `view_from_head`, the speed and carry multipliers.
- **Read by:** every pass that draws the world (through `uniforms` and `celestial_uniforms`),
  picking (`Camera::pick_ray`), the network's position send (yaw), the shadow and light code
  (`effective_position`), the in-world camera screens (`src/engine/screens/camera.rs`) and the
  mirror (`src/renderer/mirror.rs`).
- **The dev IPC** pins the field of view (`fov_pin`) and can hold the camera for rigs.
- **Other cameras that are not this one:** the Maps page's `MapCamera`
  (`src/gui/pages/maps/camera.rs`, drawn through `src/engine/map_view.rs`), the model viewer's
  (`src/gui/model_view/camera.rs`) and the scanner's (`src/gui/scan/camera.rs`).

## 5. Rules that must stay true

- **`CameraUniforms` is declared in several shaders and Rust mirrors**
  (`pbr/00-bindings-vertex.wgsl`, `stars.wgsl`, `star_halo.wgsl`, `galaxy_glow.wgsl`,
  `particle_sprites.wgsl`, `effect_surface.wgsl`, `effect_strip.wgsl`, `effect_bend.wgsl`; `renderer/line.rs`, `renderer/stars.rs`; `particle.wgsl` and `orbit_ring.wgsl`
  declare it too but no Rust file loads them). Grow it at the TAIL and change every site, then boot
  into the world: a mismatch fails only at runtime. `ocean_event_block_sits_at_the_struct_tail`
  pins one offset.
- **`position` is the standing body's eye.** The crouch and the head ride are view offsets only;
  the walk, footing, walls and reach read `position`.
- **Returning to first person never moves the body**
  (`returning_to_first_person_leaves_the_body_where_it_stood`).
- **Positions at planet scale stay f64 until the last step** (`world_position`, the ship's f64
  position in dev flight): CLAUDE.md's f32 rule.
- Other pinning tests in `camera.rs`: `crouch_is_held_or_toggled`,
  `a_lens_shift_moves_the_picture_sideways_and_nothing_else`, `ascend_thrusts_along_supplied_up`,
  `blend_band_local_fly_moves_when_unowned`, the carried-load tests.

## 6. Limits and known gaps

- **No camera collision in third person:** the eye can sit behind or inside a wall; only the body
  is held by walls.
- **No head bob** as such (the head ride above is the motion there is), and no context defaults
  (entering a vehicle does not change the mode) and no saved camera state per place.
- **The orbit camera is a home-scale tool** (1 to 1000 m). The zoom from a person out to the solar
  system is the Maps page's camera, not this one.
- **Two input paths:** the WASM `process_key` still hard-codes keys (Tab, F) the native bindings
  no longer use; it is not read from `data/keybinds.toml`.

## 7. What is next

No written plan owns the camera today. Neighbouring plans touch it:
[character-animation.md](character-animation.md) (rung 3 and on: the body the view rides) and
[maps-zoom-to-anything.md](maps-zoom-to-anything.md) (the Maps camera). Suggestions, not plans:
third-person camera collision (a sweep from the body to the eye against the same wall segments);
moving the tuning numbers in section 3 into data; reading the WASM keys from the same bindings.

## 8. Where to look

- `src/renderer/camera.rs`: `Camera`, `CameraMode`, `CameraController`, the uniforms; tests at the end.
- `src/engine/state.rs` ~:193: the camera and controller on `EngineState`.
- `src/engine/input.rs`: key actions into the controller.
- `src/engine/frame_tail.rs` ~:490: Settings applied to the camera.
- `src/engine/frame_lock.rs`, `crates/humanity-core/src/camera_angles.rs`: the planet basis.
- `src/engine/frame_collide_drive.rs`, `crates/humanity-ship/src/wall_collision.rs`,
  `src/engine/footing.rs`: what holds the body.
- `src/engine/animation.rs`: the first-person eye riding the head.
- `src/renderer/taa.rs` (`taa_camera`), `src/renderer/mirror.rs`: jitter and the off-axis view.
- `data/keybinds.toml`: the keys.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/camera_modes_architecture.md`.

- `game/camera_modes_architecture.md` (at 1e9c3e1c5): camera modes for play and planning, including an Astral planning view that was never built (the nearest thing is the dev fly mode).
- `game/first_third_person_traversal.md` (at 1e9c3e1c5): the first and third person traversal plan for the home and the ship.
