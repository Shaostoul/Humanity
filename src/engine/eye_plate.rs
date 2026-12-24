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
//! HALF WAY ROUND the numbers go on from the other side (`Floor::nearest_z`), so whoever walks right round comes home to
//! the numbers their door has. Nothing moves in the picture: a whole turn is no turn.
//!
//! THE PICTURE NEVER JUMPS. Whatever turned under the eye is given to the camera as a lean (`Camera::tilt`) that lasts half a
//! second: a degree when you walk over a joint, as much as it takes when you come down across the ring.

use glam::{DQuat, DVec3, Quat, Vec3};
use humanity_ship::floor::HOME;

use crate::engine::state::EngineState;

/// How fast the lean goes: what is left of it after a second, as a power of e.
const SETTLES_PER_S: f32 = 8.0;
/// A lean smaller than this is none, radians: a pixel is about 0.0004 of one.
const LEVEL: f32 = 5.0e-5;

/// Before the station moves: let the last lean go on settling, and see whether the eye is over another plate.
pub(crate) fn step(state: &mut EngineState) {
    let tilt = state.camera.tilt;
    if tilt != Quat::IDENTITY {
        let left = tilt.slerp(Quat::IDENTITY, 1.0 - (-SETTLES_PER_S * state.clock.dt.max(0.0)).exp());
        state.camera.set_tilt(if left.angle_between(Quat::IDENTITY) < LEVEL { Quat::IDENTITY } else { left });
    }
    if !state.station_ride {
        // Off the ship the numbers are another frame's; back beside it they are the held plate's, laid flat.
        state.eye_plate.aloft = true;
        return;
    }
    let Some(floor) = state.ring_floor() else { return };
    let at = state.camera.position.as_dvec3();
    let before = state.eye_plate.plate;
    let Some(moved) = state.eye_plate.step(&floor, at) else { return };
    // The ship's frame is the new plate's from here on, the station and whoever rides it with it.
    let back = moved.by.back();
    let was = state.station_world_pos;
    state.station_world_pos += state.station_world_rot * back.off;
    state.station_world_rot = (state.station_world_rot * back.turn).normalize();
    if state.ship_world_pos == was {
        state.ship_world_pos = state.station_world_pos;
    } else {
        state.ship_world_pos += state.station_world_pos - was;
    }
    let turn = moved.by.turn.as_quat();
    let cam = &mut state.camera;
    if moved.landed {
        // The same place and the same look, in the new plate's numbers; what is left over is a lean.
        let drawn = turn * cam.tilt * looking(cam.yaw, cam.pitch);
        cam.position = moved.by.point(at).as_vec3();
        (cam.yaw, cam.pitch) = humanity_core::dev_travel::look_angles((drawn * Vec3::NEG_Z).as_dvec3());
        cam.set_tilt((drawn * looking(cam.yaw, cam.pitch).inverse()).normalize());
        if let Some((held, _)) = state.probe_hold.as_mut() {
            *held = state.camera.position;
        }
    } else {
        // Over a joint, or put somewhere else altogether, when there is nothing to lean from.
        let next = (state.eye_plate.plate - before).abs() == 1;
        cam.set_tilt(if next { (turn * cam.tilt).normalize() } else { Quat::IDENTITY });
    }
    let near = floor.nearest(state.eye_plate.plate);
    if near != state.eye_plate.plate {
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

/// Where the eye's plate is, and how turned, with the station (r0-32-0's plate) at `pos` and `rot`.
pub(crate) fn of_station(state: &EngineState, pos: DVec3, rot: DQuat) -> (DVec3, DQuat) {
    let Some(floor) = state.ring_floor().filter(|_| state.eye_plate.plate != HOME) else { return (pos, rot) };
    let on = floor.seen_from(HOME, state.eye_plate.plate);
    (pos + rot * on.off, (rot * on.turn).normalize())
}

impl EngineState {
    /// Put the eye at `at`, ship metres, aboard: whichever plate it was on, the next frame finds the one that is there.
    pub(crate) fn put_eye(&mut self, at: Vec3) {
        self.camera.position = at;
        self.eye_plate.put_down();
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
}
