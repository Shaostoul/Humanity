//! THE PLATE UNDER THE EYE (docs/design/ship-generator.md section 11, 2026-12-23; the operator: "Let's make every
//! plot assignable."): the ring's floor is flat plates, each turned a little from the next
//! (`humanity_ship::floor`), and a frame is drawn as somebody standing on one of them sees it
//! (`humanity_ship::home_frame`). This stage says which one, every frame, before the station moves.
//!
//! WALKING changes no number. Ship metres are the floor laid flat, so past a joint the camera's place and
//! look are what they were; the plate under it is another, and the world outside is seen from there: the
//! station's own place and turn (`EngineState::station_world_pos`, `station_world_rot`) are the plate's.
//!
//! FLYING through the ring holds the plate you left (`EyePlate::aloft`), or the whole ring would turn under
//! you as you crossed it. Down near a floor again, whichever one it is, your numbers become that floor's.
//!
//! BUILDING, it is the plate under what the build editor's camera goes round: your body stays where it stood
//! (`EngineState::eye_home`), and your home may be streets away.
//!
//! HALF WAY ROUND the numbers go on from the other side (`Floor::nearest_z`), so whoever walks right round comes home to
//! the numbers their door has. Nothing moves in the picture: a whole turn is no turn.
//!
//! THE RINGS TURN (`turn`; humanity_ship::ring_turns): the numbers are those of the part of the ship you are in, which turns under
//! the sky with you in it. Out through the hull they become the still ship's, and its rings go round.
//!
//! THE PICTURE NEVER JUMPS. Whatever turned under the eye is given to the camera as a lean (`Camera::tilt`) that lasts half a
//! second: a degree when you walk over a joint, as much as it takes when you come down across the ring.

use glam::{DQuat, DVec3, Quat, Vec3};
use humanity_ship::floor::{Pose, HOME};

use crate::engine::state::EngineState;

/// How fast the lean goes: what is left of it after a second, as a power of e.
const SETTLES_PER_S: f32 = 8.0;
/// A lean smaller than this is none, radians: a pixel is about 0.0004 of one.
const LEVEL: f32 = 5.0e-5;

/// Before the station moves: let the last lean go on settling, and see whether the eye is over another plate.
pub(crate) fn step(state: &mut EngineState) {
    let tilt = state.camera.tilt;
    // A camera flight's lean is its whole turn, not something to settle (engine/flights.rs).
    if tilt != Quat::IDENTITY && state.flying.is_none() {
        let left = tilt.slerp(Quat::IDENTITY, 1.0 - (-SETTLES_PER_S * state.clock.dt.max(0.0)).exp());
        state.camera.set_tilt(if left.angle_between(Quat::IDENTITY) < LEVEL { Quat::IDENTITY } else { left });
    }
    turn(state);
    if !state.station_ride {
        // Off the ship the numbers are another frame's; back beside it they are the held plate's, laid flat.
        state.eye_plate.aloft = true;
        state.camera.joint_shift = 0.0;
        return;
    }
    over(state);
}

/// The clock the rings turn by, seconds: the one every computer shares, so that two people see the same sky go by; a flight's own
/// (engine/flights.rs), so that a film is the same each time; a rig's pin; the pictures' while a film is made. With Reduce motion
/// the rings, and with them the sky you see from one, stand still.
pub(crate) fn ring_seconds(state: &EngineState) -> f64 {
    if let Some(f) = &state.flying {
        return f.ring_s;
    }
    if state.gui_state.prefs.settings.reduce_motion {
        return 0.0;
    }
    match state.anim_clock_pin {
        Some(pin) => f64::from(pin),
        None if state.movie.is_some() => state.start_time.elapsed().as_secs_f64(),
        None => state.clock.sim_epoch_s,
    }
}

/// THE RINGS TURN ON (`humanity_ship::ring_turns`). First the eye goes over to the part of the ship it has come into, or out of all
/// that turns, where everything stood last frame; then every ring is as far round as it is now, and the ship under whoever
/// rides it with it (`of_station`).
fn turn(state: &mut EngineState) {
    let Some(floor) = state.ring_floor() else { return };
    let rings = state.zone_view.turns().unwrap_or_default();
    if state.ring_turns.round_s().is_none() || rings.round_s().is_none() {
        // The ship is only now there, or gone: the eye is where its numbers say.
        state.ring_turns = rings;
    }
    let now = ring_seconds(state);
    if state.station_spawn_snap {
        // World load: the camera is in ship metres already, those of the part they are in.
        state.ring_turns.eye = state.home_frame().standing_on(state.camera.position).and_then(|(_, part)| part);
    } else if !state.station_ride {
        state.ring_turns.eye = None;
    } else {
        let at = if state.construction_cam_active { state.camera.orbit_target } else { state.camera.position }.as_dvec3();
        let part = state.ring_turns.part_at(floor.pose(state.eye_plate.plate).point(at));
        if part != state.ring_turns.eye {
            let by = state.eye_plate.go_over(&floor, &mut state.ring_turns, part);
            if by != Pose::NONE {
                station_by(state, &by);
                eye_by(state, &by);
                // Last frame's picture was drawn in other numbers.
                if let Some(gpu) = state.gpu.as_mut() {
                    gpu.renderer.taa_reset();
                }
            }
        }
    }
    state.ring_turns = rings.seen_by(state.ring_turns.eye).at(now);
}

/// The ship's frame is another from here on, in which the old one's numbers are turned and moved `by`: the station and
/// whoever rides it with it.
fn station_by(state: &mut EngineState, by: &Pose) {
    let back = by.back();
    let was = state.station_world_pos;
    state.station_world_pos += state.station_world_rot * back.off;
    state.station_world_rot = (state.station_world_rot * back.turn).normalize();
    if state.ship_world_pos == was {
        state.ship_world_pos = state.station_world_pos;
    } else {
        state.ship_world_pos += state.station_world_pos - was;
    }
}

/// The camera at the same place with the same look, in the new numbers; what is left over of its turn is a lean.
fn eye_by(state: &mut EngineState, by: &Pose) {
    let cam = &mut state.camera;
    let drawn = by.turn.as_quat() * cam.tilt * looking(cam.yaw, cam.pitch);
    cam.position = by.point(cam.position.as_dvec3()).as_vec3();
    (cam.yaw, cam.pitch) = humanity_core::dev_travel::look_angles((drawn * Vec3::NEG_Z).as_dvec3());
    cam.set_tilt((drawn * looking(cam.yaw, cam.pitch).inverse()).normalize());
    if let Some((held, _)) = state.probe_hold.as_mut() {
        *held = state.camera.position;
    }
}

/// See which plate the eye is over now, aboard: every frame, and at once when it was put somewhere, so that no frame is drawn
/// from the plate it left.
pub(crate) fn over(state: &mut EngineState) {
    let Some(floor) = state.ring_floor() else { return };
    let building = state.construction_cam_active;
    if building {
        state.eye_plate.put_down();
    }
    let at = if building { state.camera.orbit_target } else { state.camera.position }.as_dvec3();
    let before = state.eye_plate.plate;
    let moved = state.eye_plate.step(&floor, at);
    state.camera.joint_shift = if building || state.eye_plate.aloft { 0.0 } else { floor.over_a_joint(at) as f32 };
    let Some(moved) = moved else { return };
    // A view away from the body (a photograph's, a ghost's) is seen from where it was, looking as it did.
    let turn = moved.by.turn.as_quat();
    let seen = state.camera.photo.map(|_| turn * state.camera.view_dir());
    if let Some(view) = &mut state.camera.photo {
        view.offset = turn * view.offset;
    }
    station_by(state, &moved.by);
    if moved.landed {
        eye_by(state, &moved.by);
    } else {
        let (turn, cam) = (moved.by.turn.as_quat(), &mut state.camera);
        // Over a joint, or put somewhere else altogether, when there is nothing to lean from.
        let next = (state.eye_plate.plate - before).abs() == 1;
        cam.set_tilt(if next { (turn * cam.tilt).normalize() } else { Quat::IDENTITY });
    }
    state.camera.photo_looks(seen);
    let near = floor.nearest(state.eye_plate.plate);
    // What is being built keeps its numbers, also past the line.
    if near != state.eye_plate.plate && !building {
        let z = f64::from(state.camera.position.z);
        let over = (floor.nearest_z(z) - z) as f32;
        state.camera.position.z += over;
        if let Some((held, _)) = state.probe_hold.as_mut() {
            held.z += over;
        }
        state.eye_plate.plate = near;
    }
}

/// How a camera at this yaw and pitch is turned: its own -Z ahead, its own +Y up.
fn looking(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(-yaw) * Quat::from_rotation_x(pitch)
}

/// Where the eye's plate is, and how turned, with the station (r0-32-0's plate before its ring turned) at `pos` and `rot`.
pub(crate) fn of_station(state: &EngineState, pos: DVec3, rot: DQuat) -> (DVec3, DQuat) {
    let Some(floor) = state.ring_floor() else { return (pos, rot) };
    let on = floor.seen_turned(HOME, state.eye_plate.plate, state.ring_turns.turn(state.ring_turns.eye));
    (pos + rot * on.off, (rot * on.turn).normalize())
}

/// The eye was just put somewhere in ship metres, which are its part's own: it turns with that part from here on.
pub(crate) fn turn_with(state: &mut EngineState) {
    let Some((floor, plate)) = state.home_frame().on else { return };
    let part = state.home_frame().standing_on(state.camera.position).and_then(|(_, part)| part);
    let by = floor.seen_turned(plate, plate, state.ring_turns.turn(state.ring_turns.eye) - state.ring_turns.turn(part));
    state.ring_turns.eye = part;
    if by != Pose::NONE {
        station_by(state, &by);
    }
}

impl EngineState {
    /// Put the eye at `at`, ship metres, aboard, whichever plate it was on.
    pub(crate) fn put_eye(&mut self, at: Vec3) {
        self.camera.position = at;
        self.eye_was_put();
    }

    /// The eye was just put somewhere in ship metres: it is drawn from the plate that is there.
    pub(crate) fn eye_was_put(&mut self) {
        self.eye_plate.put_down();
        if self.station_ride {
            turn_with(self);
            over(self);
        }
    }

    /// Where your eye is, ship metres. While the build editor's camera is about, or a camera flight is under way, it is where you
    /// stood when it began.
    pub(crate) fn eye_home(&self) -> Vec3 {
        if let Some(f) = &self.flying {
            f.body
        } else if self.construction_cam_active && self.station_ride {
            self.construction_return_pos
        } else {
            self.home_frame().to_home(self.camera.position)
        }
    }
}

impl EngineState {
    /// Where the world is seen from, ship metres: your eye, or a photograph's or a ghost's (`Camera::seen_from`).
    pub(crate) fn seen_from_home(&self) -> Vec3 {
        if self.camera.photo.is_none() { self.eye_home() } else { self.home_frame().to_home(self.camera.seen_from()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The turn `looking` gives is the one the camera draws by: its forward at every yaw and pitch.
    #[test]
    fn eye_plate_the_look_is_the_cameras() {
        let mut cam = crate::renderer::camera::Camera::new();
        for (yaw, pitch) in [(0.0, 0.0), (1.2, 0.4), (-2.5, -1.1), (3.0, 1.3)] {
            (cam.yaw, cam.pitch) = (yaw, pitch);
            cam.set_tilt(Quat::IDENTITY);
            assert!((looking(yaw, pitch) * Vec3::NEG_Z - cam.forward()).length() < 1e-6);
            // Leaned, the look and the up go together.
            let tilt = Quat::from_rotation_x(0.7);
            cam.set_tilt(tilt);
            assert!((tilt * looking(yaw, pitch) * Vec3::NEG_Z - cam.forward()).length() < 1e-6);
            assert!((cam.up - tilt * Vec3::Y).length() < 1e-6);
        }
    }

    fn session() -> crate::engine::sim_verbs::Session {
        crate::engine::sim_verbs::Session::boot(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the homestead entered with no GPU")
    }

    /// A CAR GOES ON OVER THE LINE HALF WAY ROUND (2026-12-24, found by a review): driven up the street past it, whoever is at
    /// the wheel stays on the plate the ship is drawn from, at every step, and the car is where they are.
    #[test]
    fn eye_plate_a_car_drives_over_the_line_half_way_round() {
        use humanity_core::ecs::components::{Transform, Vehicle};
        let mut s = session();
        let floor = s.state.ring_floor().expect("the ship is a ring");
        let line = floor.plate((floor.plates() - 1) / 2).z[1] as f32;
        let start = Vec3::new(-3.0, 0.0, line - 12.0);
        s.state.put_eye(start + Vec3::Y * 1.7);
        let car = s.state.game_world.world.spawn((Transform { position: start, ..Default::default() }, Vehicle { item_id: String::new() }));
        s.state.driving_vehicle = Some(car);
        s.state.camera.yaw = std::f32::consts::PI;
        s.state.data_store.insert("input_state", humanity_core::input::InputState { forward: true, ..Default::default() });
        for _ in 0..40 {
            s.step_for(0.1);
            let (eye, plate) = (s.state.camera.position, s.state.eye_plate.plate);
            let [lo, hi] = floor.plate(plate).z;
            assert!((lo - 1.0..hi + 1.0).contains(&f64::from(eye.z)), "at {eye}, drawn from plate {plate}, {lo} to {hi}");
        }
        let (eye, at) = (s.state.camera.position, s.state.game_world.world.get::<&Transform>(car).expect("the car").position);
        assert!(eye.z < 0.0 && at.distance(eye) < 4.0, "the car at {at}, you at {eye}");
    }

    /// PUT SOMEWHERE FAR ROUND, the same frame is drawn from there. BUILDING from there, the home is drawn where it is picked,
    /// and you still stand where you stood.
    #[test]
    fn eye_plate_the_build_camera_is_over_what_it_looks_at() {
        let mut s = session();
        let state = &mut s.state;
        let plot = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.home_plot()).expect("your plot").aabb();
        let (home, far) = ((plot.0 + plot.1) * 0.5, Vec3::new(-3.0, 1.7, 500.0));
        state.put_eye(far);
        assert!(state.home_frame().to_render(far).distance(far) < 1e-3, "drawn at {}", state.home_frame().to_render(far));
        assert!(state.home_frame().to_render(home).distance(home) > 10.0, "your home is up the ring from here");
        state.construction_return_pos = state.eye_home();
        state.construction_cam_active = true;
        state.camera.switch_mode(crate::renderer::camera::CameraMode::Orbit);
        state.camera.orbit_target = home;
        step(state);
        assert!(state.home_frame().to_render(home).distance(home) < 1e-3, "drawn at {}", state.home_frame().to_render(home));
        assert_eq!(state.eye_home(), far);
    }
}
