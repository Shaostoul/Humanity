//! How a grown body steps, held to what feet do: one that is down stays where it is.

use super::*;
use crate::feet::GroundHit;
use crate::grown::plan::BodyPlan;
use crate::grown::tests::{ask, bare, legs_of, shipped};

/// A floor, a ramp or a stair, along +z from 2 m on.
struct Floor {
    slope: f32,
    /// How deep and how high each step of a stair is.
    stair: Option<(f32, f32)>,
}

const LEVEL: Floor = Floor { slope: 0.0, stair: None };

impl Floor {
    fn height(&self, z: f32) -> f32 {
        let on = (z - 2.0).max(0.0);
        self.stair.map_or(on * self.slope, |(deep, high)| (on / deep).ceil() * high)
    }
}

impl Ground for Floor {
    fn ground(&self, at: Vec3) -> Option<GroundHit> {
        Some(GroundHit { point: Vec3::new(at.x, self.height(at.z), at.z), normal: Vec3::Y, step: None })
    }
}

/// A walk of its own kind: what it weighs, its top speed, and what it stepped.
struct Walked {
    body: Grown,
    gait: Gait,
    walk: Walk,
    at: Vec3,
    yaw: f32,
    pose: Vec<Mat4>,
    /// The furthest a foot that was down was drawn from its place, and a bone from the next, metres; and the lowest the body
    /// sank, in hips.
    slid: f32,
    torn: f32,
    sank: f32,
    /// The fastest its legs carry it, as its species' sheet has it.
    top: f32,
    /// How often each foot was lifted.
    lifted: Vec<u32>,
}

const DT: f32 = 1.0 / 60.0;

impl Walked {
    fn new(plan: &BodyPlan, kg: f32) -> Walked {
        let body = bare(plan, &ask(plan, kg, "bite", 3));
        let (reach, _, down) = legs_of(plan);
        let legs = 0.151 * kg.powf(0.37) * reach;
        let gait = Gait { cover_m: 0.939 * legs, swing_s: 0.149 * kg.powf(0.13) };
        let n = body.legs.len();
        let top = gait.cover_m * (1.0 - down) / (down * gait.swing_s);
        Walked { top, body, gait, walk: Walk::new(kg as u64), at: Vec3::ZERO, yaw: 0.0, pose: Vec::new(), slid: 0.0, torn: 0.0, sank: 0.0, lifted: vec![0; n] }
    }

    fn go(&mut self, seconds: f32, speed: f32, turn: f32, floor: &Floor) {
        for _ in 0..(seconds / DT) as usize {
            self.yaw += turn * DT;
            self.at += Quat::from_rotation_y(self.yaw) * Vec3::Z * speed * DT;
            self.at.y = floor.height(self.at.z);
            let was: Vec<bool> = self.walk.standing().map(|s| s.is_some()).collect();
            self.walk.step(&self.body, &self.gait, self.at, self.yaw, DT, None, floor);
            let stands = self.walk.stands(&self.body, Quat::IDENTITY);
            self.walk.pose(&self.body, &stands, &mut self.pose);
            self.sank = self.sank.max(self.walk.sink / self.body.hips_m);
            for (i, (l, down)) in self.body.legs.iter().zip(self.walk.standing()).enumerate() {
                self.lifted[i] += u32::from(was.get(i) == Some(&true) && down.is_none());
                let drawn = |bone: usize, rest: Vec3| stands.transform_point3((self.pose[bone] * self.body.skeleton.inverse_bind[bone]).transform_point3(rest));
                if let Some(place) = down {
                    self.slid = self.slid.max(drawn(l.joints[3], l.foot).distance(place));
                }
                // And no bone comes away from the next.
                for k in 0..3 {
                    let joint = rest(&self.body, l.joints[k + 1]);
                    self.torn = self.torn.max(drawn(l.joints[k], joint).distance(drawn(l.joints[k + 1], joint)));
                }
            }
        }
    }
}

/// Every body that ships, as light and as heavy as a species with it can be, and between (`data/species/parts/body.ron`).
fn all() -> impl Iterator<Item = (BodyPlan, f32)> {
    let weights = |p: &BodyPlan| match p.id.as_str() {
        "four_legs" => [12.0, 60.0, 300.0],
        "six_low_legs" => [6.0, 60.0, 200.0],
        _ => [5.0, 35.0, 120.0],
    };
    shipped().into_iter().flat_map(move |p| weights(&p).map(|kg| (p.clone(), kg)))
}

/// NO FOOT SLIDES while it is down, light or heavy, from a creep to as fast as its legs carry it, setting off, turning and
/// stopping, and its legs stay whole.
///
/// RED 2026-12-23, four times, from 1.7 to 2.7 cm: with the body never lower, a foot out of its turn, one dragged along, and one kept where it cannot reach.
#[test]
fn no_foot_slides() {
    for (plan, kg) in all() {
        for share in [0.05, 0.2, 0.45, 0.7, 1.0] {
            let mut w = Walked::new(&plan, kg);
            let v = share * w.top;
            for (seconds, speed, turn) in [(0.5, 0.0, 0.0), (0.3, v * 0.5, 0.0), (3.0, v, 0.0), (2.0, v, 1.0), (1.0, v * 0.4, -2.0), (1.5, 0.0, 0.0), (1.0, 0.0, 2.0)] {
                w.go(seconds, speed, turn, &LEVEL);
            }
            assert!(w.slid < 0.01, "{} of {kg} kg at {v:.1} m/s: {:.1} cm", plan.id, w.slid * 100.0);
            assert!(w.torn < 0.003, "{} of {kg} kg at {v:.1} m/s: a leg torn by {:.1} cm", plan.id, w.torn * 100.0);
            assert!(w.sank < 0.25, "{} of {kg} kg at {v:.1} m/s sinks by {:.2} of its height", plan.id, w.sank);
        }
    }
}

/// IT STEPS AS OFTEN AS AN ANIMAL OF ITS WEIGHT: at the speed where a trot is at its best, within a tenth of what Heglund
/// and Taylor measured (3.35 x M^-0.13 a second at 1.09 x M^0.222 m/s), the same with every foot.
///
/// RED 2026-12-23 with its steps a third too quick: 66 in 20 s, where an animal takes 49.
#[test]
fn it_steps_as_often_as_an_animal_of_its_weight() {
    let four = shipped().into_iter().find(|p| p.id == "four_legs").expect("it ships");
    for kg in [12.0_f32, 60.0, 300.0] {
        let mut w = Walked::new(&four, kg);
        let v = 1.09 * kg.powf(0.222);
        w.go(2.0, v, 0.0, &LEVEL);
        w.lifted.iter_mut().for_each(|n| *n = 0);
        w.go(20.0, v, 0.0, &LEVEL);
        let want = 3.35 * kg.powf(-0.13) * 20.0;
        for n in &w.lifted {
            assert!((*n as f32 / want - 1.0).abs() < 0.1, "{kg} kg: {:?} steps in 20 s, an animal takes {want:.0}", w.lifted);
        }
    }
}

/// A FAST ONE GALLOPS: its hind feet land one soon after the other, then its forefeet, and there is a moment with none on the
/// ground. At a trot its feet land two and two, half a step apart; and one with more legs always has some down.
///
/// RED 2026-12-23, twice: when it never broke into a gallop, and when its feet never found their order again.
#[test]
fn a_fast_one_gallops() {
    let four = shipped().into_iter().find(|p| p.id == "four_legs").expect("it ships");
    for kg in [12.0_f32, 60.0, 300.0] {
        // How long after its left hind foot each foot lands, in shares of a step, and the share of the time that none is down.
        let gait = |v: f32| {
            let mut w = Walked::new(&four, kg);
            w.go(4.0, v, 0.0, &LEVEL);
            let (mut was, mut none, mut frames, mut landed) = (w.walk.standing().collect::<Vec<_>>(), 0.0, 0.0, vec![Vec::new(); 4]);
            for i in 0..600 {
                w.go(DT * 1.01, v, 0.0, &LEVEL);
                let now: Vec<_> = w.walk.standing().collect();
                (0..4).filter(|k| was[*k].is_none() && now[*k].is_some()).for_each(|k| landed[k].push(i as f32));
                none += f32::from(u8::from(now.iter().all(Option::is_none)));
                frames += 1.0;
                was = now;
            }
            let step = (landed[0].last().unwrap() - landed[0][0]) / (landed[0].len() - 1) as f32;
            let after: Vec<f32> = landed.iter().map(|l| ((l[2] - landed[0][0]) / step).rem_euclid(1.0)).collect();
            (after, none / frames)
        };
        let near = |a: f32, b: f32| ((a - b + 0.5).rem_euclid(1.0) - 0.5).abs() < 0.08;
        let (trot, _) = gait(1.09 * kg.powf(0.222));
        assert!(near(trot[1], 0.5) && near(trot[3], 0.0) && near(trot[2], 0.5), "{kg} kg trots: {trot:?}");
        let (fast, none) = gait(Walked::new(&four, kg).top);
        assert!(near(fast[1], 0.2) && near(fast[2], 0.35) && near(fast[3], 0.55), "{kg} kg gallops: {fast:?}");
        assert!((0.04..0.3).contains(&none), "{kg} kg: no foot is down {none:.2} of the time");
    }
}

/// ONE THAT STANDS STILL STANDS STILL: a moment after it stops all its feet are down, near where they belong, and stay there.
///
/// RED 2026-12-23: with no pace too slow for steps, a foot 10 cm from its place.
#[test]
fn one_that_stands_still_keeps_its_feet_still() {
    for (plan, kg) in all() {
        let mut w = Walked::new(&plan, kg);
        w.go(3.3, 0.6 * w.top, 0.4, &LEVEL);
        w.go(1.5, 0.0, 0.0, &LEVEL);
        let feet: Vec<_> = w.walk.standing().collect();
        assert!(feet.iter().all(Option::is_some), "{} of {kg} kg: {feet:?}", plan.id);
        for (l, f) in w.body.legs.iter().zip(&feet) {
            let away = flat(f.unwrap() - w.at - Quat::from_rotation_y(w.yaw) * w.walk.under(&w.body, l)).length();
            assert!(away <= SHUFFLE * w.gait.cover_m * 1.05, "{} of {kg} kg: a foot is {away:.2} m from its place", plan.id);
        }
        w.go(3.0, 0.0, 0.0, &LEVEL);
        assert_eq!(w.walk.standing().collect::<Vec<_>>(), feet, "{} of {kg} kg", plan.id);
    }
}

/// UPHILL AND UPSTAIRS each foot stands on the ground that is there, and the body goes with the slope. One whose hips are
/// hardly higher than a step may hold a foot a little above it, but no leg comes apart.
///
/// RED 2026-12-23: with the ground not asked for, a foot 1.4 m up.
#[test]
fn feet_stand_on_the_ground_that_is_there() {
    let floors = || [Floor { slope: 0.4, stair: None }, Floor { slope: 0.0, stair: Some((0.28, 0.17)) }];
    for (plan, floor) in shipped().into_iter().flat_map(|p| floors().map(|f| (p.clone(), f))) {
        let mut w = Walked::new(&plan, 60.0);
        w.go(5.0, 1.2, 0.0, &floor);
        for f in w.walk.standing().flatten() {
            assert!((f.y - floor.height(f.z)).abs() < 1e-3, "{f}");
        }
        assert!(w.walk.pitch < -0.2, "its nose is up: {}", w.walk.pitch);
        let most = if floor.stair.is_some_and(|s| s.1 > 0.6 * w.body.hips_m) { 0.04 } else { 0.01 };
        assert!(w.slid < most, "{} up {} or {:?}: {:.1} cm, sunk by {:.2}", plan.id, floor.slope, floor.stair, w.slid * 100.0, w.sank);
        assert!(w.torn < 0.003, "{} up {} or {:?}: a leg torn by {:.1} cm", plan.id, floor.slope, floor.stair, w.torn * 100.0);
    }
}

/// A LONG BODY BENDS INTO ITS TURN: its head is further round than its hips, and further than on a straight way.
///
/// RED 2026-12-23: with its back stiff.
#[test]
fn a_back_bends_into_a_turn() {
    for plan in shipped() {
        let mut w = Walked::new(&plan, 60.0);
        let round = |w: &Walked| {
            let ahead = |j: usize| w.pose[j].transform_vector3(Vec3::Z);
            let (hips, head) = (ahead(w.body.back[0]), ahead(*w.body.back.last().unwrap()));
            head.x.atan2(head.z) - hips.x.atan2(hips.z)
        };
        w.go(3.0, 1.0, 1.2, &LEVEL);
        assert!(round(&w) > 0.2, "{}: {}", plan.id, round(&w));
        w.go(3.0, 1.0, -1.2, &LEVEL);
        assert!(round(&w) < -0.2, "{}: {}", plan.id, round(&w));
    }
}

/// A DEAD ONE COMES DOWN: within the time a falling thing takes and half as long again it lies on the floor, a tall one on
/// its side and a low one on its belly, with its legs whole, slack, and none of them under the floor.
///
/// RED 2026-12-23, twice: with its legs still held, one 8 cm under the floor; and falling too slowly, its back 0.83 up.
#[test]
fn a_dead_one_comes_down_and_lies() {
    for (plan, kg) in all() {
        let mut w = Walked::new(&plan, kg);
        w.go(2.0, 0.5 * w.top, 0.0, &LEVEL);
        let stood: Vec<_> = w.walk.standing().collect();
        let falls = |w: &mut Walked, s: f32| {
            w.walk.step(&w.body, &w.gait, w.at, w.yaw, DT, Some(s), &LEVEL);
            let stands = w.walk.stands(&w.body, Quat::IDENTITY);
            w.walk.pose(&w.body, &stands, &mut w.pose);
            stands
        };
        let middle = (w.body.barrel.0 + w.body.barrel.1) * 0.5;
        let (before, first) = (w.walk.stands(&w.body, Quat::IDENTITY), falls(&mut w, 0.001));
        assert!(before.transform_point3(middle).distance(first.transform_point3(middle)) < 0.01, "{} of {kg} kg jumps as it dies", plan.id);
        let fall_s = 1.5 * (2.0 * middle.y / 9.81).sqrt();
        let mut stands = first;
        for i in 1..=((fall_s / DT) as usize).max(30) {
            stands = falls(&mut w, i as f32 * DT);
        }
        let up = stands.transform_vector3(Vec3::Y).y;
        // One whose feet stand wide apart for its height sinks onto its belly.
        let side = w.body.hips_m > 1.5 * w.body.legs.iter().map(|l| l.foot.x.abs()).fold(0.0, f32::max);
        assert!((plan.id != "four_legs" || side) && (plan.id != "six_low_legs" || !side), "{} of {kg} kg", plan.id);
        assert!(if side { up < 0.3 } else { up > 0.95 }, "{} of {kg} kg lies with its back {up:.2} up", plan.id);
        let low = stands.transform_point3(middle).y;
        let half = (w.body.barrel.1 - w.body.barrel.0) * 0.5;
        assert!((low - if side { half.x } else { half.y }).abs() < 0.2 * middle.y, "{} of {kg} kg: its middle is at {low:.2} m", plan.id);
        for (l, was) in w.body.legs.iter().zip(&stood) {
            let at = |k: usize| stands.transform_point3(w.pose[l.joints[k]].w_axis.truncate());
            let heights = [0, 1, 2, 3].map(|k| at(k).y / w.body.hips_m);
            assert!(heights.iter().all(|y| *y > -0.02), "{} of {kg} kg: {:?} on side {} is under the floor: {heights:.2?}", plan.id, w.body.skeleton.names[l.joints[0]], l.side);
            assert!(was.is_none_or(|p| p.distance(at(3)) > 0.05 * w.body.hips_m), "{} of {kg} kg: a foot still where it stood", plan.id);
            assert!(at(0).distance(at(3)) < bones(&w.body, l).iter().sum::<f32>(), "{} of {kg} kg: a leg torn off", plan.id);
        }
    }
}
