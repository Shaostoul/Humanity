//! WHERE THE HOME IS DRAWN (`HomeFrame`): ship metres, the plane the ring's floor is laid flat on
//! (`crate::floor`), put into the space a frame is drawn in.
//!
//! TWO STEPS. The plate under the eye is flat and stays flat: what stands on it keeps its numbers. What
//! stands on any other plate is turned and moved to where that plate is (`Floor::seen_from`), so the
//! street climbs away in front of you as the ring does. Then the whole goes where the ship is: nowhere at all
//! while you ride it, and off the ship's frame to where the ship flies, turned as it flies
//! (docs/design/world-frames-and-coordinates.md section 2.2a, rung 6).
//!
//! WHO USES WHICH. Whatever DRAWS or PROJECTS the home's contents goes through `to_render`, `turn_at` or
//! `apart`; whatever puts the camera into ship metres through `to_home`; and what is worked out on the ring
//! itself (the generated ship, its lamps, its far homes) from r0-32-0's plate, `first`, on which that plan is laid.
//! The draw lists are turned plate by plate at one place (the engine's frame_floor.rs), so a thing that
//! goes into them in ship metres needs none of this.

use glam::{DMat4, DVec3, Mat4, Quat, Vec3};

use crate::floor::{Floor, Pose, HOME};

/// Where ship metres are in render space this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeFrame {
    /// The eye's plate, going on flat past its edges, to render space: its turn and its place.
    pub rot: Quat,
    pub off: Vec3,
    /// The ring's floor and the number of the plate under the eye; None for a ship with no ring, whose metres are
    /// flat everywhere.
    pub on: Option<(Floor, i64)>,
}

impl HomeFrame {
    /// A flat frame, moved and not turned.
    pub fn at(off: Vec3) -> Self {
        Self { rot: Quat::IDENTITY, off, on: None }
    }

    /// How what stands at `z` is turned and moved to where it is for the eye's plate going on flat; None for what
    /// stands on that plate.
    pub fn apart(&self, z: f32) -> Option<Pose> {
        let (floor, eye) = self.on?;
        let plate = floor.plate_at(f64::from(z));
        (plate != eye).then(|| floor.seen_from(eye, plate))
    }

    /// A place in ship metres, on the eye's plate going on flat.
    pub fn laid(&self, p: Vec3) -> Vec3 {
        self.apart(p.z).map_or(p, |to| to.point(p.as_dvec3()).as_vec3())
    }

    /// A place in ship metres, in render space.
    pub fn to_render(&self, p: Vec3) -> Vec3 {
        self.rot * self.laid(p) + self.off
    }

    /// How a thing standing at `z` is turned in render space: its directions there are this times its own.
    pub fn turn_at(&self, z: f32) -> Quat {
        self.apart(z).map_or(self.rot, |to| self.rot * to.turn.as_quat())
    }

    /// The turn and the step that put things standing at `z` into render space: a place is the turn times it plus the step.
    pub fn standing_at(&self, z: f32) -> (Quat, Vec3) {
        self.apart(z).map_or((self.rot, self.off), |to| (self.rot * to.turn.as_quat(), self.rot * to.off.as_vec3() + self.off))
    }

    /// What puts a thing told from `at` (ship metres, its own axes the ship's there) into render space, as one matrix.
    pub fn standing(&self, at: Vec3) -> Mat4 {
        let (turn, step) = self.standing_at(at.z);
        Mat4::from_rotation_translation(turn, turn * at + step)
    }

    /// A place in render space, on the eye's plate going on flat.
    pub fn flat(&self, p: Vec3) -> Vec3 {
        self.rot.inverse() * (p - self.off)
    }

    /// A place in render space, in ship metres, counted the way round that is nearest to the eye.
    pub fn to_home(&self, p: Vec3) -> Vec3 {
        let flat = self.flat(p);
        let Some((floor, eye)) = self.on.filter(|(f, eye)| f.plate_at(f64::from(flat.z)) != *eye) else { return flat };
        let plan = floor.pose(eye).point(flat.as_dvec3());
        let (plate, _) = floor.to_plane(plan);
        floor.pose(eye + floor.nearest(plate - eye)).back().point(plan).as_vec3()
    }

    /// The eye's plate going on flat, to render space, as one matrix.
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.rot, self.off)
    }

    /// True when what stands on the eye's plate is drawn by its own numbers (riding the ship).
    pub fn is_identity(&self) -> bool {
        self.rot == Quat::IDENTITY && self.off.length_squared() <= 1.0e-6
    }

    /// r0-32-0's own plate, on the eye's going on flat: its place never changes in the ring, so what is laid out from it
    /// once (the generated ship) stays right wherever the eye is.
    pub fn first(&self) -> Pose {
        self.on.map_or(Pose::NONE, |(floor, eye)| floor.seen_from(eye, HOME))
    }

    /// The same in render space: what tells one frame how far the ship has moved and turned under the picture since
    /// the last, whichever plate the eye is on (temporal anti-aliasing).
    pub fn ship(&self) -> DMat4 {
        let to = Pose { turn: self.rot.as_dquat(), off: self.off.as_dvec3() }.after(&self.first());
        DMat4::from_rotation_translation(to.turn, to.off)
    }
}

/// Where the camera is among the plates: which one its numbers are on, and whether it has left the floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyePlate {
    pub plate: i64,
    /// Off the floor, higher or lower than anybody stands: its plate is held, going on flat, so the ring does not turn
    /// under somebody flying through it.
    pub aloft: bool,
}

impl Default for EyePlate {
    fn default() -> Self {
        EyePlate { plate: HOME, aloft: false }
    }
}

/// Over and under these the eye has left the floor, and nearer than these it is back, metres over the ways: the
/// roof's lowest is 30 over them, the underside's floor 18 under.
const LEFT_M: [f64; 2] = [-24.0, 22.0];
const BACK_M: [f64; 2] = [-22.0, 18.0];

/// What `EyePlate::step` found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    /// How the old plate's flat numbers are turned and moved into the new one's.
    pub by: Pose,
    /// The eye came back to the floor off another plate, so its own numbers go through `by` as well. A walker's do not:
    /// on the plane they never stopped being right.
    pub landed: bool,
}

impl EyePlate {
    /// The eye is at `p`, in the numbers it keeps: ship metres while it is near the floor, its held plate going on flat
    /// while it is not; past the ring's ends there is no floor to come back to. Says when that is another plate than
    /// before.
    pub fn step(&mut self, floor: &Floor, p: DVec3) -> Option<Moved> {
        let (held, landed) = (self.plate, self.aloft);
        let inside = (floor.ends_x[0]..=floor.ends_x[1]).contains(&p.x);
        if !self.aloft {
            self.plate = floor.plate_at(p.z);
            self.aloft = !inside || !(LEFT_M[0]..=LEFT_M[1]).contains(&p.y);
        } else {
            let (plate, q) = floor.to_plane(floor.pose(held).point(p));
            if !inside || !(BACK_M[0]..=BACK_M[1]).contains(&q.y) {
                return None;
            }
            (self.plate, self.aloft) = (held + floor.nearest(plate - held), false);
        }
        (self.plate != held).then(|| Moved { by: floor.seen_from(self.plate, held), landed })
    }

    /// The eye was put somewhere in ship metres (a rig's pose, home again): the next `step` reads them as that.
    pub fn put_down(&mut self) {
        self.aloft = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The world ship's floor.
    fn floor() -> Floor {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        crate::ring_plots::world_plan(&dir).expect("the world ship").2
    }

    /// THE HOME'S FRAME (world frames 2.2a, rung 6): a home point goes out to render space and
    /// back to where it was; the matrix puts it where `to_render` does; a frame with a turn or an
    /// offset is not the identity, and the one riding at the origin is.
    #[test]
    fn the_home_frame_turns_and_moves_home_points_and_undoes_both() {
        let f = HomeFrame { rot: Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.4), off: Vec3::new(1200.0, -35.0, 80.0), on: None };
        let p = Vec3::new(3.0, 1.5, -7.0);
        let r = f.to_render(p);
        assert!((r - (f.rot * p + f.off)).length() < 1e-4);
        assert!((f.to_home(r) - p).length() < 1e-3, "{} against {p}", f.to_home(r));
        assert!((f.matrix().transform_point3(p) - r).length() < 1e-3);
        assert!(!f.is_identity() && !HomeFrame { off: Vec3::ZERO, ..f }.is_identity() && !HomeFrame::at(f.off).is_identity());
        assert!(HomeFrame::at(Vec3::ZERO).is_identity());
    }

    /// THE STREET CLIMBS AWAY: from r0-32-0 your own plate keeps its numbers; Main Street and the park across it stand
    /// higher the further they are, as a circle of the floor's radius does; somebody over there is upright on
    /// their own floor; and every place comes back from where it is drawn, off the ship's frame too.
    #[test]
    fn home_frame_draws_the_other_plates_round_the_ring() {
        let floor = floor();
        for (eye, z_eye) in [(HOME, 30.0f32), (0, -4.0), (-1, -40.0), (4, 200.0)] {
            assert_eq!(floor.plate_at(f64::from(z_eye)), eye);
            for (rot, off) in [(Quat::IDENTITY, Vec3::ZERO), (Quat::from_rotation_y(0.8), Vec3::new(120.0, -35.0, 80.0))] {
                let f = HomeFrame { rot, off, on: Some((floor, eye)) };
                assert_eq!(f.laid(Vec3::new(7.0, 1.7, z_eye)), Vec3::new(7.0, 1.7, z_eye), "your own plate is flat");
                for z in [-300.0f32, -60.0, -30.0, -4.0, 20.0, 90.0, 400.0] {
                    let p = Vec3::new(5.0, 0.0, z);
                    let away = z - z_eye;
                    let up = f.laid(p).y;
                    if floor.plate_at(f64::from(z)) != eye {
                        let circle = away * away / (2.0 * floor.radius_m as f32);
                        assert!((up - circle).abs() < 0.02 * away.abs() + 0.2, "{away} m away the floor is {up} m up, the circle {circle}");
                    }
                    assert!((f.to_home(f.to_render(p)) - p).length() < 2e-3, "{p} came back as {}", f.to_home(f.to_render(p)));
                    let head = f.to_render(p + Vec3::Y * 1.7) - f.to_render(p);
                    assert!((head - f.turn_at(z) * Vec3::Y * 1.7).length() < 1e-3, "upright at {z}");
                    let (turn, step) = f.standing_at(z);
                    assert!((turn * p + step - f.to_render(p)).length() < 1e-3, "{p} by its turn and step");
                    let from_p1 = floor.pose(HOME).back().point(floor.to_plan(p.as_dvec3()));
                    let plan = f.ship().transform_point3(from_p1).as_vec3();
                    assert!((plan - f.to_render(p)).length() < 2e-3, "by the plan {plan}, by the plane {}", f.to_render(p));
                }
            }
        }
    }

    /// NOTHING JUMPS when the eye goes from one plate to the next: what is drawn round it from the new plate is what
    /// was drawn from the old one, turned and moved by what `step` says, and `ship` says the same to
    /// anti-aliasing.
    #[test]
    fn home_frame_the_picture_goes_on_over_a_joint() {
        let floor = floor();
        let mut eye = EyePlate::default();
        assert_eq!(eye.step(&floor, DVec3::new(3.0, 1.7, 0.01)), None);
        let before = HomeFrame { on: Some((floor, eye.plate)), ..HomeFrame::at(Vec3::ZERO) };
        let moved = eye.step(&floor, DVec3::new(3.0, 1.7, -0.01)).expect("over the joint");
        assert_eq!((eye.plate, moved.landed), (0, false), "a walker keeps their numbers");
        let after = HomeFrame { on: Some((floor, eye.plate)), ..HomeFrame::at(Vec3::ZERO) };
        for z in [-60.0f32, -4.0, 0.0, 20.0, 120.0] {
            let p = Vec3::new(9.0, 1.0, z);
            let (was, is) = (before.to_render(p), after.to_render(p));
            assert!((moved.by.point(was.as_dvec3()).as_vec3() - is).length() < 1e-3, "{p}: {was} went to {is}");
            let by_ship = (after.ship() * before.ship().inverse()).transform_point3(was.as_dvec3()).as_vec3();
            assert!((by_ship - is).length() < 1e-3, "{p}: anti-aliasing takes it to {by_ship}");
        }
    }

    /// FLYING THROUGH THE RING HOLDS THE PLATE YOU LEFT, and coming down anywhere puts you on the floor that is there,
    /// where you are, with your numbers turned into that place's.
    #[test]
    fn home_frame_a_flight_lands_on_the_plate_under_it() {
        let floor = floor();
        let mut eye = EyePlate::default();
        assert_eq!(eye.step(&floor, DVec3::new(0.0, 60.0, 20.0)), None);
        assert!(eye.aloft);
        assert_eq!(eye.step(&floor, DVec3::new(0.0, 60.0, 400.0)), None, "over other plates, held");
        assert_eq!((eye.plate, eye.aloft), (HOME, true));
        // Down to 3 m over the floor a quarter of the way round.
        let over = DVec3::new(50.0, 3.0, 3_600.0);
        let flat = floor.pose(HOME).back().point(floor.to_plan(over));
        assert_eq!(eye.step(&floor, flat.with_x(floor.ends_x[0] - 1.0)), None, "past the ring's end there is no floor");
        let moved = eye.step(&floor, flat).expect("landed");
        assert!(moved.landed && !eye.aloft);
        assert_eq!(eye.plate, floor.plate_at(over.z));
        assert!((moved.by.point(flat) - over).length() < 1e-6, "{} is where you are", moved.by.point(flat));
        assert_eq!(eye.step(&floor, over), None, "and there you stand");
    }
}
