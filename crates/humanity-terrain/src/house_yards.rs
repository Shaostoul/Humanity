//! WHAT LIES ROUND A HOUSE (2026-12-27, docs/design/whole-earth-maps.md, "Rung 8 in detail"): a drive from the garage to the
//! street, a walk to the front door, beds with shrubs under the front windows, and a fence or a hedge round the back.
//!
//! A GUESS THAT KEEPS CLEAR. The map knows no plots, so a yard goes no farther than half way to the next building and stops
//! before every street and path. Like the house itself it comes from the outline and from chance, and is meant to look like
//! nobody's real garden.
//!
//! IT LIES ON THE GROUND. A house is level, its yard is not: every face made here is `laid`, which says that its corners' heights
//! are over the ground under each of them, not over the house's floor. So long ones are cut into pieces of `PIECE_M`.

use glam::Vec2;

use crate::house_details::{BACK, FRONT, LEFT, RIGHT, TOP};
use crate::houses::{Build, Dice, Face, Part, Plan, Street, Style, Wall, Wears};
use crate::shrubs::Habit;

/// How long a piece of a drive, a walk or a fence is, metres.
const PIECE_M: f32 = 2.4;
/// How far a yard keeps from another building, metres.
const CLEAR_M: f32 = 0.4;
/// How far a drive looks for its street, metres.
const LOOK_M: f32 = 45.0;
/// A mapped way this near to the garage door is its drive already, metres.
const OWN_WAY_M: f32 = 3.0;

/// What a house's yard keeps clear of, in the plan's metres.
pub(crate) struct Yard<'a> {
    plan: &'a Plan,
    others: Vec<Vec<Vec2>>,
    streets: Vec<Street>,
}

/// How far `p` lies from the line from `a` to `b`.
fn off_line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let t = ((p - a).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (p - a - along * t).length()
}

fn holds(ring: &[Vec2], p: Vec2) -> bool {
    let n = ring.len();
    (0..n).fold(false, |inside, i| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        inside != ((a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y))
    })
}

/// Whether a spot lies in an outline.
#[cfg(feature = "native")]
pub(crate) fn holds_point(ring: &[(f32, f32)], p: Vec2) -> bool {
    holds(&ring.iter().map(|p| Vec2::from(*p)).collect::<Vec<_>>(), p)
}

impl<'a> Yard<'a> {
    pub(crate) fn of(plan: &'a Plan, others: &[&[(f32, f32)]], streets: &[Street]) -> Self {
        let here = |p: (f32, f32)| plan.here(p);
        Yard {
            plan,
            others: others.iter().map(|r| r.iter().map(|p| here(*p)).collect()).collect(),
            streets: streets.iter().map(|s| Street { a: here(s.a).into(), b: here(s.b).into(), ..*s }).collect(),
        }
    }

    /// Whether nothing stands at `p`: neither this house nor another.
    fn free(&self, p: Vec2) -> bool {
        let near = |r: &Vec<Vec2>| holds(r, p) || (0..r.len()).any(|i| off_line(p, r[i], r[(i + 1) % r.len()]) < CLEAR_M);
        !self.plan.holds(p) && !self.others.iter().any(near)
    }

    /// The way to the street nearest to `p`, of those a house may face, none farther than `within`: a lane between car parks
    /// counts as farther than it is.
    pub(crate) fn to_street(&self, p: Vec2, within: f32) -> Option<Vec2> {
        let spot = |s: &Street| {
            let (a, b) = (Vec2::from(s.a), Vec2::from(s.b));
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            let to = a + (b - a) * t - p;
            (to, to.length() + if s.class == 4 { 15.0 } else { 0.0 })
        };
        let of = self.streets.iter().filter(|s| (1..=4).contains(&s.class)).map(spot);
        of.filter(|s| s.1 < within).min_by(|a, b| a.1.total_cmp(&b.1)).map(|s| s.0.normalize_or_zero()).filter(|d| *d != Vec2::ZERO)
    }

    /// How far it is from `from` along `out` to a street's edge.
    fn to_edge(&self, from: Vec2, out: Vec2) -> Option<f32> {
        let hit = |s: &Street| {
            let (a, along) = (Vec2::from(s.a) - from, Vec2::from(s.b) - Vec2::from(s.a));
            let d = out.perp_dot(along);
            if d.abs() < 1e-6 {
                return None;
            }
            let (far, on) = (a.perp_dot(along) / d, a.perp_dot(out) / d);
            // The edge lies as much farther off as the way comes in aslant.
            let aslant = d.abs() / along.length().max(1e-6);
            (far > 0.0 && far < LOOK_M && (0.0..=1.0).contains(&on) && aslant > 0.35).then(|| far - s.half_m / aslant)
        };
        self.streets.iter().filter(|s| (1..=4).contains(&s.class)).filter_map(hit).filter(|m| *m > 0.5).min_by(f32::total_cmp)
    }

    /// How far a strip `wide` across goes out from `x` on `wall` before anything stands in it, `most` at the most.
    fn clear(&self, wall: Wall, x: f32, wide: f32, from: f32, most: f32) -> f32 {
        let out = -wall.dir.perp();
        let mut o = from;
        while o < most {
            let next = (o + 0.8).min(most);
            let free = [-0.5, 0.0, 0.5].iter().all(|k| self.free(wall.a + wall.dir * (x + wide * k) + out * next));
            if !free {
                break;
            }
            o = next;
        }
        o - from
    }
}

impl Build {
    fn lay(&mut self, close: bool, mut faces: Vec<Face>) {
        faces.iter_mut().for_each(|f| f.laid = true);
        let to = if close { &mut self.close } else { &mut self.near };
        to.extend(faces);
    }

    /// A strip on the ground from `from` to `from + long` out from `x` on `wall`.
    fn strip(&mut self, wears: Wears, wall: Wall, x: f32, wide: f32, (from, long): (f32, f32), up: f32) {
        let pieces = (long / PIECE_M).ceil().max(1.0);
        for k in 0..pieces as i32 {
            let o = |k: f32| from + long * k / pieces;
            let piece = self.block(wears, wall, (x - wide * 0.5, x + wide * 0.5), (o(k as f32), o(k as f32 + 1.0)), (0.0, up), TOP);
            self.lay(false, piece);
        }
    }

    /// The drive before a garage door `wide` across at `x` of `wall`: to the street, or a car's length where none is met.
    pub(crate) fn drive(&mut self, yard: &Yard, wall: Wall, x: f32, wide: f32, wears: Wears) {
        let out = -wall.dir.perp();
        let from = wall.a + wall.dir * x;
        let mapped = |s: &Street| s.class == 4 && off_line(from + out * 4.0, s.a.into(), s.b.into()) < OWN_WAY_M + s.half_m;
        if yard.streets.iter().any(mapped) {
            return;
        }
        let most = yard.to_edge(from, out).unwrap_or(5.6);
        let long = yard.clear(wall, x, wide, CLEAR_M, most + 0.3);
        if long > 3.0 {
            self.strip(wears, wall, x, wide, (0.0, long + CLEAR_M), 0.05);
        }
    }

    /// The walk to a front door at `x` of `wall`, from `from` metres out.
    pub(crate) fn walk(&mut self, yard: &Yard, wall: Wall, x: f32, from: f32, wears: Wears) {
        let (out, door) = (-wall.dir.perp(), wall.a + wall.dir * x);
        let most = yard.to_edge(door, out).filter(|m| *m < 16.0).unwrap_or(from + 2.5);
        let long = yard.clear(wall, x, 1.1, from.max(CLEAR_M + 0.1), most);
        if long > 0.8 {
            self.strip(wears, wall, x, 1.15, (from, long), 0.045);
        }
    }

    /// A bed along `wall` from `x.0` to `x.1`, with shrubs in it no higher than `most_m`.
    pub(crate) fn bed(&mut self, yard: &Yard, wall: Wall, x: (f32, f32), most_m: f32, style: &Style, dice: &mut Dice) {
        let deep = dice.between((0.8, 1.2));
        let mid = wall.a + wall.dir * ((x.0 + x.1) * 0.5) - wall.dir.perp() * (deep + CLEAR_M);
        if x.1 - x.0 < 1.2 || !yard.free(mid) {
            return;
        }
        let soil = style.deal(dice, Part::Soil);
        let bed = self.block(soil, wall, x, (0.0, deep), (-0.1, 0.07), FRONT | LEFT | RIGHT | TOP);
        self.lay(false, bed);
        let kinds = [style.deal(dice, Part::Shrub), style.deal(dice, Part::Shrub)];
        let mut at = x.0 + 0.4;
        while at < x.1 - 0.3 {
            let wide = dice.between(style.yard.shrub_m);
            let high = (wide * dice.between((0.75, 1.15))).min(most_m);
            let kind = kinds[usize::from(dice.roll() < 0.4)];
            let mid = wall.a + wall.dir * (at + wide * 0.3) - wall.dir.perp() * (deep * dice.between((0.45, 0.65)));
            let shrub = self.grown(Habit::Shrub, kind, mid, (wide, high), dice);
            self.lay(true, shrub);
            at += wide * dice.between((0.9, 1.5));
        }
    }

    /// The fence, or hedge, round the back of a house whose front is `front`: from its two sides, a third of the way back, round
    /// behind it. A side with no room for one stays open.
    pub(crate) fn fence(&mut self, yard: &Yard, front: Wall, style: &Style, dice: &mut Dice) {
        let hedge = dice.roll() < style.yard.hedged;
        let (wears, thick) = if hedge { (style.deal(dice, Part::Hedge), 0.6) } else { (style.deal(dice, Part::Fence), 0.05) };
        let high = if hedge { dice.between((1.1, 1.7)) } else { style.yard.fence_m };
        let (f, n) = (front.dir, -front.dir.perp());
        let at = |p: Vec2| Vec2::new(f.dot(p), n.dot(p));
        let bounds = |r: &[Vec2]| r.iter().map(|p| at(*p)).fold((Vec2::MAX, Vec2::MIN), |b, p| (b.0.min(p), b.1.max(p)));
        let (lo, hi) = bounds(&yard.plan.ring);
        let from_n = hi.y - (hi.y - lo.y) * 0.35;
        // Right, left and behind: how far out, each no farther than half way to the next building there.
        let (mut right, mut left, mut back) = (dice.between(style.yard.side_m), dice.between(style.yard.side_m), dice.between(style.yard.back_m));
        let half = |gap: f32| (gap * 0.5 - 0.1).max(0.0);
        for ring in &yard.others {
            let (a, b) = bounds(ring);
            let beside = b.y > lo.y - back && a.y < from_n;
            let behind = b.x > lo.x - left && a.x < hi.x + right;
            if beside && a.x > hi.x {
                right = right.min(half(a.x - hi.x));
            } else if beside && b.x < lo.x {
                left = left.min(half(lo.x - b.x));
            } else if behind && b.y < lo.y {
                back = back.min(half(lo.y - b.y));
            }
        }
        // And short of every street and path: the side that gives up the least gives way.
        for s in &yard.streets {
            let (a, b) = (at(s.a.into()), at(s.b.into()));
            let steps = ((b - a).length() / 1.5).ceil().max(1.0);
            for k in 0..=steps as i32 {
                let p = a + (b - a) * (k as f32 / steps);
                let keep = s.half_m + 0.9;
                let into = [hi.x + right - (p.x - keep), p.x + keep - (lo.x - left), p.y + keep - (lo.y - back)];
                if into.iter().any(|m| *m <= 0.0) || p.y - keep > from_n {
                    continue;
                }
                let least = (0..3).min_by(|i, j| into[*i].total_cmp(&into[*j])).unwrap_or(0);
                let side = [&mut right, &mut left, &mut back].into_iter().nth(least);
                if let Some(side) = side {
                    *side = (*side - into[least]).max(0.0);
                }
            }
        }
        if back < 2.5 {
            return;
        }
        let spot = |x: f32, y: f32| f * x + n * y;
        let mut lines: Vec<(Vec2, Vec2)> = Vec::new();
        // Where a side has no room the fence begins at the house's back corner.
        let (x0, x1, y) = (lo.x - if left < 0.8 { 0.0 } else { left }, hi.x + if right < 0.8 { 0.0 } else { right }, lo.y - back);
        if left >= 0.8 {
            lines.extend([(spot(x0, from_n), spot(lo.x, from_n)), (spot(x0, y), spot(x0, from_n))]);
        } else {
            lines.push((spot(x0, y), spot(x0, lo.y)));
        }
        lines.push((spot(x1, y), spot(x0, y)));
        if right >= 0.8 {
            lines.extend([(spot(hi.x, from_n), spot(x1, from_n)), (spot(x1, from_n), spot(x1, y))]);
        } else {
            lines.push((spot(x1, lo.y), spot(x1, y)));
        }
        for (a, b) in lines {
            let long = (b - a).length();
            let wall = Wall { a, dir: (b - a).normalize_or(f), long };
            let pieces = (long / PIECE_M).ceil().max(1.0);
            for k in 0..pieces as i32 {
                let (x0, x1) = (long * k as f32 / pieces, long * (k as f32 + 1.0) / pieces);
                if ![x0, x1].iter().all(|x| yard.clear_of_others(a + wall.dir * *x)) {
                    continue;
                }
                let ends = if hedge { LEFT | RIGHT } else { 0 };
                let piece = self.block(wears, wall, (x0, x1), (-thick * 0.5, thick * 0.5), (-0.15, high), FRONT | BACK | TOP | ends);
                self.lay(false, piece);
            }
        }
    }
}

impl Yard<'_> {
    fn clear_of_others(&self, p: Vec2) -> bool {
        !self.others.iter().any(|r| holds(r, p))
    }
}

#[cfg(test)]
#[path = "house_yards_tests.rs"]
mod tests;
