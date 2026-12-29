//! WATER PUT INTO A HOME with the Pool and Spout tools (2026-12-24, docs/design/water-effects.md, section 5): a garden
//! fountain, a sink and its tap, a bath. A part of the home's own file, so a text editor puts one in just as well:
//!
//!     water: (
//!         pools: [(at: (12.0, 0.1, 8.0), level: 0.4)],
//!         spouts: [(at: (12.0, 0.45, 8.0), tip: (12.0, 1.65, 8.0), wide_m: 0.012)],
//!     ),
//!
//! That is a pool whose water stands 40 cm high and a jet in it that goes up 1.2 m. Where the pool ends is not in the
//! file: it is whatever stops the water there now (renderer/moving_water/basin.rs), so a rim that is moved takes the pool with it.

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::wall_collision::{SegmentKind, WallSegment};

/// A place in the home's own metres: across, up, along.
type At = (f32, f32, f32);

/// The strongest and the weakest a spout can be, by how high its water would go straight up, metres.
pub const REACHES_M: (f32, f32) = (0.02, 30.0);
/// The narrowest and the widest one, metres.
pub const WIDE_M: (f32, f32) = (0.002, 0.2);

/// A round pool's own rim: how high it stands over the floor and how wide its stone is, metres. As the town square's.
pub const RIM_M: (f32, f32) = (0.45, 0.35);
/// How wide a round pool can be, metres from side to side of its water.
pub const ROUND_M: (f32, f32) = (0.4, 12.0);
/// How many straight pieces go round it.
const PIECES: usize = 48;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeWater {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pools: Vec<PlacedPool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spouts: Vec<PlacedSpout>,
}

/// Water that stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedPool {
    /// A point on the ground it stands on: from there it spreads until something stops it.
    pub at: At,
    /// How high its water stands. It is kept there: what is too much drains, what is missing comes back.
    pub level: f32,
    /// On an open floor nothing stops it: then it is a round one this wide, metres, with a rim of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round_m: Option<f32>,
}

/// Water that comes out: a line of two points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedSpout {
    /// Where on a surface it comes out.
    pub at: At,
    /// The line's other end. It says which way, and how strongly: water sent straight up rises as high as the line is long.
    pub tip: At,
    pub wide_m: f32,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub on: bool,
    /// Spouts with the same number here are set together, like the jets of one pump: a change to one changes all. 0: on
    /// its own.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub set: u32,
}

fn yes() -> bool {
    true
}
fn is_yes(on: &bool) -> bool {
    *on
}
fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl PlacedSpout {
    /// The line itself.
    pub fn line(&self) -> [f32; 3] {
        [self.tip.0 - self.at.0, self.tip.1 - self.at.1, self.tip.2 - self.at.2]
    }

    /// How high it would throw straight up: the line's own length, within what a spout can do.
    pub fn reaches_m(&self) -> f32 {
        let [x, y, z] = self.line();
        (x * x + y * y + z * z).sqrt().clamp(REACHES_M.0, REACHES_M.1)
    }

    /// How fast it leaves where things fall at `pull`, m/s.
    pub fn speed_m_s(&self, pull: f32) -> f32 {
        (2.0 * pull * self.reaches_m()).sqrt()
    }

    /// Water a minute, litres.
    pub fn litres_a_minute(&self, pull: f32) -> f32 {
        std::f32::consts::FRAC_PI_4 * self.wide_m * self.wide_m * self.speed_m_s(pull) * 60_000.0
    }
}

impl PlacedPool {
    /// A round pool's rim from its water's side to its outside: how far from the middle each is.
    fn rim(&self) -> Option<(f32, f32)> {
        self.round_m.map(|w| 0.5 * w.clamp(ROUND_M.0, ROUND_M.1)).map(|r| (r, r + RIM_M.1))
    }
}

/// The corner `k` of a ring `r` wide, seen from its middle.
fn round_corner(k: usize, r: f32, pieces: usize) -> Vec3 {
    let (s, c) = humanity_core::det_math::sin_cos(k as f32 / pieces as f32 * std::f32::consts::TAU);
    Vec3::new(r * c, 0.0, r * s)
}

impl HomeWater {
    /// The stone of the round pools: the floor in them, the rim's two sides and its top.
    pub fn rims(&self) -> (Vec<Vertex>, Vec<u32>) {
        let (mut v, mut i) = (Vec::new(), Vec::new());
        let mut face = |corners: [Vec3; 4], out: Vec3, uv: [[f32; 2]; 4]| {
            let from = v.len() as u32;
            v.extend(corners.iter().zip(uv).map(|(p, uv)| Vertex { position: p.to_array(), normal: out.to_array(), uv }));
            // Its front is where it faces, whichever way its corners go round.
            let turns = (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(out) > 0.0;
            i.extend(if turns { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }.map(|k| from + k));
        };
        for (p, (inner, outer)) in self.pools.iter().filter_map(|p| Some((p, p.rim()?))) {
            let at = Vec3::from(p.at);
            let (low, high) = (Vec3::Y * 0.012, Vec3::Y * RIM_M.0);
            for k in 0..PIECES {
                let on = |r: f32, k: usize| at + round_corner(k, r, PIECES);
                let (a, b, c, d) = (on(inner, k), on(inner, k + 1), on(outer, k + 1), on(outer, k));
                let mid = (round_corner(k, 1.0, PIECES) + round_corner(k + 1, 1.0, PIECES)).normalize();
                let plan = |p: Vec3| [p.x, p.z];
                let (w, h) = (a.distance(b) * k as f32, RIM_M.0);
                let along = |l: f32| [[w, 0.0], [w + l, 0.0], [w + l, h], [w, h]];
                face([a + high, b + high, c + high, d + high], Vec3::Y, [a, b, c, d].map(plan));
                face([a, b, b + high, a + high], -mid, along(a.distance(b)));
                face([d, c, c + high, d + high], mid, along(c.distance(d)));
                face([at + low, a + low, b + low, at + low], Vec3::Y, [at, a, b, at].map(plan));
            }
        }
        (v, i)
    }

    /// The round pools' rims as steps: they stop a walk, a jump goes over them, and they hold the water.
    pub fn rim_walls(&self) -> Vec<WallSegment> {
        let around = |(p, (inner, outer)): (&PlacedPool, (f32, f32))| {
            let at = Vec3::from(p.at);
            let half_thickness = 0.5 * (outer - inner);
            // Straight pieces, none of them over the water.
            let r = (inner + half_thickness) / humanity_core::det_math::cos(std::f32::consts::PI / 16.0);
            (0..16).map(move |k| {
                let [a, b] = [k, k + 1].map(|k| at + round_corner(k, r, 16));
                WallSegment { a: (a.x, a.z), b: (b.x, b.z), half_thickness, y0: at.y, y1: at.y + RIM_M.0, kind: SegmentKind::Step }
            })
        };
        self.pools.iter().filter_map(|p| Some((p, p.rim()?))).flat_map(around).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.pools.is_empty() && self.spouts.is_empty()
    }

    /// Give spout `i` and all that are set with it its width, its strength and whether it runs. Each keeps its own way.
    pub fn set_together(&mut self, i: usize) {
        let Some(one) = self.spouts.get(i).filter(|s| s.set != 0).cloned() else { return };
        let long = one.reaches_m();
        for s in self.spouts.iter_mut().filter(|s| s.set == one.set) {
            let (line, own) = (s.line(), s.reaches_m());
            s.tip = (s.at.0 + line[0] * long / own, s.at.1 + line[1] * long / own, s.at.2 + line[2] * long / own);
            (s.wide_m, s.on) = (one.wide_m, one.on);
        }
    }

    /// Put spout `i` in one set with `other`: a new set, or the one it is in already.
    pub fn join(&mut self, i: usize, other: usize) {
        if i == other || i.max(other) >= self.spouts.len() {
            return;
        }
        if self.spouts[other].set == 0 {
            self.spouts[other].set = self.spouts.iter().map(|s| s.set).max().unwrap_or(0) + 1;
        }
        self.spouts[i].set = self.spouts[other].set;
        self.set_together(other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: f32 = 9.80665;

    fn up(x: f32, high: f32, set: u32) -> PlacedSpout {
        PlacedSpout { at: (x, 0.4, 0.0), tip: (x, 0.4 + high, 0.0), wide_m: 0.02, on: true, set }
    }

    #[test]
    fn a_line_is_as_long_as_its_water_goes_high() {
        let s = up(1.0, 5.0, 0);
        // The town square's jet: 9.9 m/s for 5 metres.
        assert!((s.speed_m_s(G) - 9.903).abs() < 0.001, "{}", s.speed_m_s(G));
        assert!((s.speed_m_s(G).powi(2) / (2.0 * G) - 5.0).abs() < 1.0e-4);
        // 2 cm wide at 9.9 m/s: 187 litres a minute.
        assert!((s.litres_a_minute(G) - 186.7).abs() < 0.5, "{}", s.litres_a_minute(G));
        let nothing = PlacedSpout { tip: s.at, ..s };
        assert!(nothing.speed_m_s(G) > 0.5, "a line of no length still drips");
    }

    #[test]
    fn spouts_of_one_set_are_set_together_and_keep_their_own_way() {
        let slant = PlacedSpout { tip: (3.0 + 0.3, 0.4 + 0.4, 0.0), ..up(3.0, 1.0, 0) };
        let mut w = HomeWater { pools: vec![], spouts: vec![up(1.0, 2.0, 0), up(2.0, 1.0, 0), slant] };
        w.join(2, 0);
        assert_eq!((w.spouts[0].set, w.spouts[1].set, w.spouts[2].set), (1, 0, 1));
        assert!((w.spouts[2].reaches_m() - 2.0).abs() < 1.0e-5);
        let [x, y, _] = w.spouts[2].line();
        assert!((x / y - 0.75).abs() < 1.0e-5, "it points where it did");
        w.spouts[2].wide_m = 0.03;
        w.spouts[2].on = false;
        w.set_together(2);
        assert_eq!((w.spouts[0].wide_m, w.spouts[0].on), (0.03, false));
        assert_eq!((w.spouts[1].wide_m, w.spouts[1].on), (0.02, true), "the one on its own is left alone");
        w.join(1, 2);
        assert_eq!(w.spouts[1].set, 1);
    }

    /// A round pool's rim is shut all round and faces outwards, its floor lies in it, and only a pool that asks for one has it.
    #[test]
    fn a_round_pool_has_a_rim() {
        let pool = |round_m| PlacedPool { at: (5.0, 0.1, 6.0), level: 0.4, round_m };
        let w = HomeWater { pools: vec![pool(None), pool(Some(2.0))], spouts: vec![] };
        let (v, i) = w.rims();
        let at = |k: u32| Vec3::from(v[k as usize].position) - Vec3::new(5.0, 0.1, 6.0);
        let (mut top, mut floor) = (0.0, 0.0);
        for t in i.chunks_exact(3) {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let n = (b - a).cross(c - a);
            let faces = Vec3::from(v[t[0] as usize].normal);
            assert!(n.length() < 1.0e-9 || n.normalize().dot(faces) > 0.99, "a face is seen from its back");
            if faces.y > 0.5 {
                *if a.y > 0.2 { &mut top } else { &mut floor } += 0.5 * n.length();
            }
        }
        let ring = |r: f32| std::f32::consts::PI * r * r;
        assert!((top / (ring(1.35) - ring(1.0)) - 1.0).abs() < 0.01, "the rim's top is {top} m2");
        assert!((floor / ring(1.0) - 1.0).abs() < 0.01, "its floor is {floor} m2");
        let walls = w.rim_walls();
        assert_eq!(walls.len(), 16);
        assert!(walls.iter().all(|s| (s.y0 - 0.1).abs() < 1.0e-5 && (s.y1 - 0.55).abs() < 1.0e-5 && (s.half_thickness - 0.175).abs() < 1.0e-5), "{:?}", walls[0]);
    }

    /// What a person writes by hand reads, and a home without water has no line about it.
    #[test]
    fn it_reads_as_a_person_writes_it() {
        let w: HomeWater = ron::from_str("(pools: [(at: (12.0, 0.1, 8.0), level: 0.4)], spouts: [(at: (12.0, 0.45, 8.0), tip: (12.0, 1.65, 8.0), wide_m: 0.012)])").expect("it reads");
        assert!(w.spouts[0].on && w.spouts[0].set == 0 && w.pools[0].round_m.is_none());
        let again: HomeWater = ron::from_str(&ron::to_string(&w).unwrap()).unwrap();
        assert_eq!(again, w);
        assert_eq!(ron::to_string(&HomeWater::default()).unwrap(), "()");
    }
}
