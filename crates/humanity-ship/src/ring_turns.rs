//! THE RINGS TURN (2026-12-26, master plan 1.33 rung 2). What is under your feet on a ring is held there by the ring's
//! turning, once in 97 seconds, each ring the other way than its neighbor. What stands between and behind them (the spine, the
//! disc, the still rings the craft come to) does not turn, so the ship as it is drawn is several PARTS turned against each other.
//!
//! WHOEVER LOOKS TURNS WITH THE PART THEY ARE IN. On a ring's street the ring stands still, and the rest of the ship and the sky go
//! round; outside, the ship hangs still and its rings turn. Nothing has to know but what puts one part into another's numbers
//! (`HomeFrame`, the generated ship's patches) and what says how the whole ship is turned under the sky (`eye_plate.rs`).
//!
//! EVERY PART KEEPS ITS OWN NUMBERS. The plan's metres (`ShipPlan`) and the plane the floor is laid flat on are each part's own,
//! as if nothing turned; which part a place is in follows from the place alone, since a ring turned is still in the same
//! place. So a wall, a plant or a neighbor on a ring keeps its numbers for ever, and nobody has to agree on the second to
//! agree on where they stand.

use glam::DVec3;

use crate::floor::{round_the_axis, Pose};
use crate::ship_gen::ShipPlan;

/// The most rings one ship turns; more than that stand still. The steel ship has two.
pub const MOST: usize = 4;

/// One ring: its ends along the axis and its hull's distance from it, the plan's metres, how fast it turns
/// (`RingPlan::spin_rad_s`), and how far round it is now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Ring {
    x: [f64; 2],
    hull_m: f64,
    spin_rad_s: f64,
    turn: f64,
}

/// How far each part of a ship is turned, radians, the way its floor's numbers grow; and the part the eye is in.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RingTurns {
    rings: [Ring; MOST],
    /// The ring the eye is in and turns with; None for all that stands still.
    pub eye: Option<usize>,
}

/// A place turned `by` radians round the axis, the way the floor's numbers grow.
pub fn turned(by: f64) -> Pose {
    Pose { turn: round_the_axis(-by), off: DVec3::ZERO }
}

impl RingTurns {
    /// A ship's rings, none turned yet, with the eye in the first.
    pub fn of(plan: &ShipPlan) -> Self {
        let mut rings = [Ring::default(); MOST];
        for (to, r) in rings.iter_mut().zip(&plan.rings) {
            *to = Ring { x: [r.x0, r.x1], hull_m: r.hull_radius_m, spin_rad_s: r.spin_rad_s, turn: 0.0 };
        }
        RingTurns { rings, eye: Some(0) }
    }

    /// The same at `seconds`, whichever clock counts them.
    pub fn at(mut self, seconds: f64) -> Self {
        for r in self.rings.iter_mut().filter(|r| r.spin_rad_s != 0.0) {
            // The whole turns are taken off first: a clock that counts from 1970 is a hundred million radians on.
            let round_s = std::f64::consts::TAU / r.spin_rad_s.abs();
            r.turn = seconds.rem_euclid(round_s) * r.spin_rad_s;
        }
        self
    }

    /// The same with the eye in `part`.
    pub fn seen_by(self, part: Option<usize>) -> Self {
        RingTurns { eye: part, ..self }
    }

    /// The ring a place of the plan's metres is in; None for what stands still, and for all that is outside.
    pub fn part_at(&self, p: DVec3) -> Option<usize> {
        let out = crate::det_math::hypot(p.y, p.z);
        self.rings.iter().position(|r| p.x >= r.x[0] && p.x <= r.x[1] && out < r.hull_m)
    }

    /// How far round `part` is.
    pub fn turn(&self, part: Option<usize>) -> f64 {
        part.and_then(|n| self.rings.get(n)).map_or(0.0, |r| r.turn)
    }

    /// How far round `part` is for the eye, which turns with its own.
    pub fn seen(&self, part: Option<usize>) -> f64 {
        if part == self.eye { 0.0 } else { self.turn(part) - self.turn(self.eye) }
    }

    /// Where the numbers of `part` are among the eye's part's.
    pub fn pose(&self, part: Option<usize>) -> Pose {
        let by = self.seen(part);
        if by == 0.0 { Pose::NONE } else { turned(by) }
    }

    /// How long the first ring takes to go round, seconds; None when nothing turns.
    pub fn round_s(&self) -> Option<f64> {
        (self.rings[0].spin_rad_s != 0.0).then(|| std::f64::consts::TAU / self.rings[0].spin_rad_s.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor::HOME;
    use crate::ring_plots::world_plan;

    fn data() -> &'static std::path::Path {
        std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
    }

    /// THE TWO RINGS OF THE STEEL SHIP go opposite ways, once in 97 s or so, each the way its spin says: a stone on the first
    /// one's floor goes toward the plots with the higher numbers.
    #[test]
    fn ring_turns_go_opposite_ways_round_the_axis() {
        let (plan, _, floor) = world_plan(data()).expect("the world ship");
        let still = RingTurns::of(&plan);
        let round_s = still.round_s().expect("it turns");
        assert!((90.0..100.0).contains(&round_s), "{round_s} s");
        let now = still.at(1.0e6 * round_s + 3.0);
        let by = 3.0 * plan.rings[0].spin_rad_s;
        assert!((now.turn(Some(0)) - by).abs() < 1e-6 && (now.turn(Some(1)) + by).abs() < 1e-6, "{} and {}", now.turn(Some(0)), now.turn(Some(1)));
        assert_eq!(now.turn(None), 0.0, "the disc stands still");
        assert!(plan.rings[0].spin_rad_s > 0.0);
        let stone = floor.standing(1000.0, 0.0).0;
        let went = turned(by).point(stone);
        assert!((went.length() - stone.length()).abs() < 1e-6 && went.z > 100.0, "{went}");
        assert!((crate::det_math::atan2(went.z, -went.y) - by).abs() < 1e-9);
        // Seen from the first ring the still parts go the other way, and the second twice as fast.
        assert!((now.seen(None) + by).abs() < 1e-6 && (now.seen(Some(1)) + 2.0 * by).abs() < 1e-6 && now.seen(Some(0)) == 0.0);
    }

    /// WHICH PART A PLACE IS IN: a home, the second ring, the gap between them, over the hull, and far off; the same however far
    /// round the rings are.
    #[test]
    fn ring_turns_know_which_part_a_place_is_in() {
        let (plan, _, floor) = world_plan(data()).expect("the world ship");
        let t = RingTurns::of(&plan).at(40.0);
        let (a, b) = (&plan.rings[0], &plan.rings[1]);
        let home = floor.pose(HOME).point(DVec3::new(10.0, 1.7, 20.0));
        let deck = |x: f64| DVec3::new(x, -a.radius_m, 0.0);
        assert_eq!(t.part_at(home), Some(0));
        assert_eq!(t.part_at(turned(2.0).point(home)), Some(0), "turned, it is still in it");
        assert_eq!(t.part_at(deck((b.x0 + b.x1) / 2.0)), Some(1));
        assert_eq!(t.part_at(deck((a.x1 + b.x0) / 2.0)), None, "between them");
        assert_eq!(t.part_at(DVec3::new(a.x0 + 100.0, -a.hull_radius_m - 5.0, 0.0)), None, "outside the hull");
        assert_eq!(t.part_at(DVec3::X * -60_000.0), None);
        assert_eq!(RingTurns::default().part_at(home), None, "no ship, no rings");
    }
}
