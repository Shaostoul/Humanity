//! WHERE THE HOME IS DRAWN (`HomeFrame`): ship metres, the plane the ring's floor is laid flat on
//! (`crate::floor`), put into the space a frame is drawn in.
//!
//! TWO STEPS. The plate under the eye is flat and stays flat: what stands on it keeps its numbers. What
//! stands on any other plate is turned and moved to where that plate is (`Floor::seen_from`), so the
//! street climbs away in front of you as the ring does. Then the whole goes where the ship is: nowhere at all
//! while you ride it, and off the ship's frame to where the ship flies, turned as it flies
//! (docs/design/world-frames-and-coordinates.md section 2.2a, rung 6).
//!
//! THE RINGS TURN (`crate::ring_turns`, 2026-12-26). The eye turns with the part of the ship it is in, so on your own ring all of
//! this is as if nothing turned. What is in another part, or your ring once you are outside it, is turned by how far apart
//! the two are. Ship metres are each part's own: which part a place is in, the place itself says.
//!
//! WHO USES WHICH. Whatever DRAWS or PROJECTS the home's contents goes through `to_render`, `turn_at` or
//! `apart`; whatever puts the camera into ship metres through `to_home`; and what is worked out on the ring
//! itself (the generated ship, its lamps, its far homes) from r0-32-0's plate, `first`, on which that plan is laid.
//! The draw lists are turned plate by plate at one place (the engine's frame_floor.rs), so a thing that
//! goes into them in ship metres needs none of this.

use glam::{DMat4, DVec3, Mat4, Quat, Vec3};

use crate::floor::{Floor, Pose, HOME};
use crate::ring_turns::{turned, RingTurns};

/// Where ship metres are in render space this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeFrame {
    /// The eye's plate, going on flat past its edges, to render space: its turn and its place.
    pub rot: Quat,
    pub off: Vec3,
    /// The ring's floor and the number of the plate under the eye; None for a ship with no ring, whose metres are
    /// flat everywhere.
    pub on: Option<(Floor, i64)>,
    /// How far round the ship's rings are, and which one the eye is in.
    pub turns: RingTurns,
}

/// The ring that the homes drawn whole stand on, and all else that is told of by its `z` alone.
const HOME_RING: Option<usize> = Some(0);

impl HomeFrame {
    /// A flat frame, moved and not turned.
    pub fn at(off: Vec3) -> Self {
        Self { rot: Quat::IDENTITY, off, on: None, turns: RingTurns::default() }
    }

    /// How what stands on the home's ring at `z` is turned and moved to where it is for the eye's plate going on flat; None for
    /// what stands on that plate.
    pub fn apart(&self, z: f32) -> Option<Pose> {
        self.apart_on(self.on?.0.plate_at(f64::from(z)), HOME_RING)
    }

    /// The same for what stands on `plate` of `part` (`RingTurns::part_at`).
    pub fn apart_on(&self, plate: i64, part: Option<usize>) -> Option<Pose> {
        let (floor, eye) = self.on?;
        let by = self.turns.seen(part);
        (plate != eye || by != 0.0).then(|| floor.seen_turned(eye, plate, by))
    }

    /// The plate a place in ship metres is on, and the part of the ship it is in.
    pub fn standing_on(&self, p: Vec3) -> Option<(i64, Option<usize>)> {
        let (floor, _) = self.on?;
        // How far from the axis is all that counts, and over the floor that is its height.
        let part = self.turns.part_at(DVec3::new(floor.origin_x + f64::from(p.x), f64::from(p.y) - floor.radius_m, 0.0));
        Some((floor.plate_at(f64::from(p.z)), part))
    }

    /// A place in ship metres, on the eye's plate going on flat.
    pub fn laid(&self, p: Vec3) -> Vec3 {
        let to = self.standing_on(p).and_then(|(plate, part)| self.apart_on(plate, part));
        to.map_or(p, |to| to.point(p.as_dvec3()).as_vec3())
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
        self.turn_and_step(self.apart(z))
    }

    /// The same for what stands at `p`, on whichever ring that is, or between them.
    pub fn standing_where(&self, p: Vec3) -> (Quat, Vec3) {
        self.turn_and_step(self.standing_on(p).and_then(|(plate, part)| self.apart_on(plate, part)))
    }

    fn turn_and_step(&self, apart: Option<Pose>) -> (Quat, Vec3) {
        apart.map_or((self.rot, self.off), |to| (self.rot * to.turn.as_quat(), self.rot * to.off.as_vec3() + self.off))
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

    /// A place in render space, in ship metres (those of the part it is in), counted the way round that is nearest to the eye.
    pub fn to_home(&self, p: Vec3) -> Vec3 {
        let flat = self.flat(p);
        let Some((floor, eye)) = self.on else { return flat };
        let own = floor.plate(eye);
        let part = self.turns.part_at(DVec3::new(floor.origin_x, -own.level_m, -own.middle()) + flat.as_dvec3());
        let by = self.turns.seen(part);
        if by == 0.0 && floor.plate_at(f64::from(flat.z)) == eye {
            return flat;
        }
        let plan = turned(-by).after(&floor.pose(eye)).point(flat.as_dvec3());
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

    /// r0-32-0's own plate, on the eye's going on flat, in the numbers of the part the eye is in: its place never changes in them,
    /// so what is laid out from it once (the generated ship) stays right wherever the eye is.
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

    /// The eye goes over from the part of the ship it turned with to `part`: it is where it was, and its numbers are turned by
    /// what this gives. Its plate is held, as over a ring's floor, and is the one of the new part's that leans as the old one does
    /// at this moment, so the picture does not roll.
    pub fn go_over(&mut self, floor: &Floor, turns: &mut RingTurns, part: Option<usize>) -> Pose {
        let by = turns.turn(turns.eye) - turns.turn(part);
        turns.eye = part;
        if by == 0.0 {
            return Pose::NONE;
        }
        let held = self.plate;
        self.plate = floor.nearest(floor.plate_at_turn(floor.plate(held).turn + by));
        self.aloft = true;
        floor.seen_turned(self.plate, held, by)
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
        let f = HomeFrame { rot: Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.4), ..HomeFrame::at(Vec3::new(1200.0, -35.0, 80.0)) };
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
                let f = HomeFrame { rot, on: Some((floor, eye)), ..HomeFrame::at(off) };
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

    /// WHAT STANDS ON THE SECOND RING IS PUT THERE (2027-01-01): the rings turn against each other, and steam, sparks and lights aboard were
    /// put where the home's ring has such a place. Whichever ring the eye is in, the turn and the step of a place on either are where
    /// `to_render` has it; those by its `z` alone are the home's ring's.
    #[test]
    fn home_frame_a_place_on_either_ring_is_put_on_that_ring() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (plan, _, floor) = crate::ring_plots::world_plan(&dir).expect("the world ship");
        let turns = RingTurns::of(&plan).at(20.0);
        for eye in [0, 1] {
            let f = HomeFrame { on: Some((floor, HOME)), turns: turns.seen_by(Some(eye)), ..HomeFrame::at(Vec3::new(12.0, -3.0, 8.0)) };
            for ring in [0, 1] {
                let along = plan.rings[ring].x0 + 40.0;
                let p = Vec3::new((along + 40.0 - floor.origin_x) as f32, 1.0, 30.0);
                assert_eq!(f.standing_on(p).map(|s| s.1), Some(Some(ring)));
                let put = |(turn, step): (Quat, Vec3)| (turn * p + step).distance(f.to_render(p));
                assert!(put(f.standing_where(p)) < 0.02, "eye in {eye}, ring {ring}: {} m off", put(f.standing_where(p)));
                assert_eq!(put(f.standing_at(p.z)) > 10.0, ring == 1, "eye in {eye}, ring {ring}: by its z alone {} m off", put(f.standing_at(p.z)));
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

    /// THE RINGS TURN: aboard the first, home is where its numbers say and the rest of the ship goes round; from outside, home goes
    /// round with its ring. A place comes back from where it is drawn wherever the eye is, in its own part's numbers; and
    /// leaving a ring moves nothing and hardly rolls the picture.
    #[test]
    fn home_frame_the_rings_turn_for_whoever_looks() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (plan, _, floor) = crate::ring_plots::world_plan(&dir).expect("the world ship");
        let gap = ((plan.rings[0].x1 + plan.rings[1].x0) / 2.0 - floor.origin_x) as f32;
        let (home, second) = (Vec3::new(9.0, 1.7, 20.0), Vec3::new(gap + 500.0, 1.7, floor.plate(9).middle() as f32));
        let under = (floor.radius_m - plan.rings[0].hull_radius_m - 20.0) as f32;
        let (between, outside) = (Vec3::new(gap, 60.0, 27.5), Vec3::new(400.0, under, 27.5));
        for seconds in [0.0, 7.0, 40.0, 90.0] {
            let turns = RingTurns::of(&plan).at(seconds);
            let aboard = HomeFrame { on: Some((floor, HOME)), turns, ..HomeFrame::at(Vec3::ZERO) };
            assert_eq!(aboard.to_render(home), home, "your own ring stands still");
            for (n, part) in [Some(0), Some(1), None].into_iter().enumerate() {
                let f = HomeFrame { turns: turns.seen_by(part), ..aboard };
                for (p, of) in [(home, Some(0)), (second, Some(1)), (between, None), (outside, None)] {
                    assert_eq!(f.standing_on(p).map(|(_, part)| part), Some(of), "{p}");
                    let back = f.to_home(f.to_render(p));
                    // Counted on past a whole turn or not, it is the same place.
                    let same = (floor.nearest_z(f64::from(back.z)) - floor.nearest_z(f64::from(p.z))).abs() < 0.01;
                    assert!(same && (back - p).truncate().length() < 0.01, "{seconds} s, from {n}: {p} came back as {back}");
                }
            }
            // Out through the hull: every place goes on being where it was.
            let mut eye = EyePlate::default();
            let mut over = turns;
            let by = eye.go_over(&floor, &mut over, None);
            assert!(by.turn.w.abs() > 0.999, "the picture rolls {by:?}");
            assert_eq!(over.eye, None);
            let after = HomeFrame { on: Some((floor, eye.plate)), turns: over, ..aboard };
            for p in [home, second, between, outside] {
                let (was, is) = (aboard.to_render(p).as_dvec3(), after.to_render(p));
                assert!((by.point(was).as_vec3() - is).length() < 0.02, "{seconds} s: {p} went from {was} to {is}");
            }
            // And in again.
            let back = eye.go_over(&floor, &mut over, Some(0));
            assert!(over.eye == Some(0) && back.turn.w.abs() > 0.999);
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
