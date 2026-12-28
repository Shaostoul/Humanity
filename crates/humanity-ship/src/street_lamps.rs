//! THE STREETS' LAMPS (ship generator rung 3g, 2026-12-23, docs/design/ship-generator.md section 9): a
//! post every so many metres along every street and every avenue of a ring, so a person can walk
//! home at night. How bright, how tall and where is data/ship/street_lamps.ron.
//!
//! NO LIST OF THEM. A ring has about 55,000. They stand on a regular lattice, as the homes do, so nobody
//! keeps them: the renderer is given the lattice round the eye once a frame (`StreetLamps::rows`), and
//! the shader works out from it which lamps are near the spot it draws (87-street-lamps.wgsl). So every
//! street of the ring is lit, the one you walk and the one overhead, at the same cost, with no most, and
//! no place where lamps start or stop.
//!
//! THE TOWN CENTRES' AVENUES ARE WIDER than the others, so the lattice is laid out EVENED (`WaysRound::evened`): counted
//! with what they are wider taken out of their middles, every block is as long as the next.
//!
//! THE POSTS near you are drawn with the homes that stand on the far plots (engine/plot_copies.rs).

use crate::det_math;
use crate::floor::Floor;
use crate::ship_gen::{RingGrid, WaysRound};
use glam::{DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const STREET_LAMPS_FILE: &str = "ship/street_lamps.ron";

/// The most rows of lamps to one kind of street: what the shader's rows hold.
const MOST_ROWS: usize = 2;

/// How many rows the lattice is told to the shader in (`StreetLamps::rows`).
pub const ROWS: usize = 2 * MOST_ROWS + 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetLamps {
    pub light: LampLight,
    pub post: Post,
    pub streets: Vec<Row>,
    pub avenues: Vec<AvenueRow>,
}

/// What one lamp gives, as data/lighting/light_types.ron says a lamp's.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampLight {
    pub colour: (f32, f32, f32),
    pub lumens: f32,
    pub reach_m: f32,
}

impl LampLight {
    /// How much it sends each way, candela: its lumens all round, as every bare lamp's (renderer/light.rs `LightType::intensity`).
    pub fn candela(&self) -> f32 {
        self.lumens / (4.0 * std::f32::consts::PI)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Post {
    pub height_m: f32,
    pub pole_m: f32,
    /// How wide the shade is, and how deep.
    pub shade_m: (f32, f32),
    pub look: String,
    pub glow: f32,
    pub drawn_m: f32,
}

/// One row of lamps along every street round the ring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub across_m: f64,
    pub first_m: f64,
    /// Lamps to one repeat of the street.
    pub count: u32,
}

/// One row of lamps along every avenue, the ways along the ring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AvenueRow {
    pub across_m: f64,
    /// The same in a town centre's avenue, which is wider.
    pub in_town_m: f64,
    pub first_m: f64,
    pub count: u32,
}

/// Where the lamps of one row stand on a ring: every `along.1` metres along the ring from `along.0` of its
/// fore end, and every `round.1` round the floor from `round.0` of its lowest point, evened out (`WaysRound::evened`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lattice {
    pub along: (f64, f64),
    pub round: (f64, f64),
    /// Which of the two its lamps follow one another along: round the ring for a street, along it for an
    /// avenue.
    pub runs_round: bool,
    /// How much farther round, evened out, an avenue's row stands in a town centre's.
    pub town_shift: f64,
    pub ways: WaysRound,
}

impl Lattice {
    /// How far round the floor from its lowest point the lamps that are `k`th that way stand.
    fn round_at(&self, k: i64) -> f64 {
        let in_town = !self.runs_round && self.ways.is_town(k);
        self.ways.from_evened(self.round.0 + k as f64 * self.round.1 + if in_town { self.town_shift } else { 0.0 })
    }
}

/// One post that stands near the eye, in the ring's frame (the axis along x, straight down -y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    pub foot: DVec3,
    /// How far it is turned from straight down, as the ground under it is, and how far from the eye it stands.
    pub angle: f64,
    pub from_eye_m: f64,
}

impl StreetLamps {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(STREET_LAMPS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_ron(&text)
    }

    pub fn from_ron(text: &str) -> Result<Self, String> {
        let s: StreetLamps = ron::from_str(text).map_err(|e| format!("{STREET_LAMPS_FILE}: {e}"))?;
        s.check()?;
        Ok(s)
    }

    fn check(&self) -> Result<(), String> {
        let (l, p) = (&self.light, &self.post);
        let c = [l.colour.0, l.colour.1, l.colour.2];
        if !(l.lumens >= 0.0) || c.iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err(format!("{STREET_LAMPS_FILE}: the light's lumens must be 0 or more and its colour 0 to 1"));
        }
        if !(l.reach_m > p.height_m) || !(p.height_m > 0.5) {
            return Err(format!("{STREET_LAMPS_FILE}: a post is over half a metre tall, and its light (reach_m {}) must reach the ground from {} m up", l.reach_m, p.height_m));
        }
        if !(p.pole_m > 0.0 && p.shade_m.0 > p.pole_m && p.shade_m.1 > 0.0 && p.shade_m.1 < p.height_m && p.drawn_m >= 0.0 && p.glow >= 0.0) {
            return Err(format!("{STREET_LAMPS_FILE}: the pole, the shade (wider than the pole, less deep than the post is tall), drawn_m and glow"));
        }
        let counts = |of: &mut dyn Iterator<Item = u32>| of.collect::<Vec<u32>>();
        for (name, rows) in [("streets", counts(&mut self.streets.iter().map(|r| r.count))), ("avenues", counts(&mut self.avenues.iter().map(|r| r.count)))] {
            if rows.len() > MOST_ROWS || rows.contains(&0) {
                return Err(format!("{STREET_LAMPS_FILE}: {name} takes up to {MOST_ROWS} rows, of one lamp or more each"));
            }
        }
        Ok(())
    }

    /// Where each row's lamps stand on a ring: the streets' first, then the avenues'.
    pub fn lattices(&self, grid: &RingGrid) -> Vec<Lattice> {
        let ways = grid.ways_round();
        let half = ways.path / 2.0;
        let streets = self.streets.iter().map(|r| Lattice {
            along: (grid.round_path_x(0) + r.across_m, grid.pair_pitch_m),
            round: (half + r.first_m, ways.block() / f64::from(r.count)),
            runs_round: true,
            town_shift: 0.0,
            ways,
        });
        let avenues = self.avenues.iter().map(|r| Lattice {
            along: (grid.round_path_x(0) + r.first_m, grid.pair_pitch_m / f64::from(r.count)),
            round: (r.across_m - half, ways.block()),
            runs_round: false,
            // From the middle of a town's avenue, with its extra width left out as `evened` leaves it.
            town_shift: ways.evened(r.in_town_m - ways.town / 2.0) - (r.across_m - half),
            ways,
        });
        streets.chain(avenues).collect()
    }

    /// Whether every row's reach stays within what the shader looks at: the two lamps of a row nearest a
    /// spot, and the nearest street.
    pub fn fits(&self, grid: &RingGrid) -> Result<(), String> {
        let reach = f64::from(self.light.reach_m);
        for l in self.lattices(grid) {
            let (step, street) = if l.runs_round { (l.round.1, l.along.1) } else { (l.along.1, l.round.1) };
            if reach > step || 2.0 * reach > street {
                return Err(format!("{STREET_LAMPS_FILE}: a lamp's light reaches {reach} m, past the next lamp of its row ({step:.1} m) or halfway to the next street ({street:.1} m)"));
            }
        }
        Ok(())
    }

    /// The lattices as the shader takes them, for an eye `round` metres round the floor from its lowest
    /// point and `along` from the ring's fore end. Two rows for the streets and two for the avenues: from the eye to one
    /// of its lamps along the ring; where they stand round it, evened out; and how far apart they stand, along then round.
    /// Rows that are not there reach nothing (their step is 0). Then how far round the eye is from the middle of the
    /// town centre's avenue nearest it, from one of those to the next, and half of what they are wider than the others; and
    /// last how much farther round each of the avenues' two rows stands in a town centre's.
    pub fn rows(&self, grid: &RingGrid, along: f64, round: f64) -> [[f32; 4]; ROWS] {
        let mut out = [[0.0; 4]; ROWS];
        let nearest = |to: f64, step: f64| to - (to / step).round() * step;
        let lattices = self.lattices(grid);
        let (streets, avenues) = lattices.split_at(self.streets.len());
        for (rows, first) in [(streets, 0), (avenues, MOST_ROWS)] {
            for (l, row) in rows.iter().zip(&mut out[first..]) {
                *row = [nearest(l.along.0 - along, l.along.1), nearest(l.round.0, l.round.1), l.along.1, l.round.1].map(|v| v as f32);
            }
        }
        let ways = grid.ways_round();
        out[2 * MOST_ROWS] = [nearest(round, ways.group()), ways.group(), (ways.town - ways.path) / 2.0, 0.0].map(|v| v as f32);
        for (l, shift) in avenues.iter().zip(&mut out[2 * MOST_ROWS + 1]) {
            *shift = l.town_shift as f32;
        }
        out
    }

    /// Every post within `drawn_m` of `eye` (the plan's metres), on the `floor` of the ring laid out as `grid`.
    pub fn near(&self, grid: &RingGrid, floor: &Floor, eye: DVec3, mut take: impl FnMut(Standing)) {
        let reach = f64::from(self.post.drawn_m);
        let radius = grid.radius_m;
        let x0 = floor.origin_x + floor.ends_x[0];
        let s = det_math::atan2(eye.z, -eye.y) * radius;
        let a = eye.x - x0;
        for l in self.lattices(grid) {
            let steps = |at: (f64, f64), from: f64, to: f64| ((from - at.0) / at.1).floor() as i64..=((to - at.0) / at.1).ceil() as i64;
            for along in steps(l.along, a - reach, a + reach).map(|k| l.along.0 + k as f64 * l.along.1).filter(|x| (0.0..=grid.length_m).contains(x)) {
                for round in steps(l.round, l.ways.evened(s - reach), l.ways.evened(s + reach)).map(|k| l.round_at(k)) {
                    let (foot, angle) = floor.standing(x0 + along, round / radius);
                    let from_eye_m = foot.distance(eye);
                    if from_eye_m <= reach {
                        take(Standing { foot, angle, from_eye_m });
                    }
                }
            }
        }
    }
}

/// Something can hang from lamp to lamp over a town centre's avenue: the feet of two posts, one on each side, each the next one on from the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Across {
    pub feet: [DVec3; 2],
    /// Its own number on this ring, the same for everybody: which avenue, and how many decimetres along the ring.
    pub number: [i64; 2],
}

impl StreetLamps {
    /// Every way from a lamp of a town centre's avenue to the next one across it that comes within `reach_m` of `eye` (the plan's metres), on
    /// the `floor` of the ring laid out as `grid`.
    pub fn across(&self, grid: &RingGrid, floor: &Floor, eye: DVec3, reach_m: f64) -> Vec<Across> {
        let rows = self.lattices(grid).split_off(self.streets.len());
        let Some(first) = rows.first() else { return Vec::new() };
        let radius = grid.radius_m;
        let x0 = floor.origin_x + floor.ends_x[0];
        let s = det_math::atan2(eye.z, -eye.y) * radius;
        let a = eye.x - x0;
        let steps = |at: (f64, f64), from: f64, to: f64| ((from - at.0) / at.1).floor() as i64..=((to - at.0) / at.1).ceil() as i64;
        let mut out = Vec::new();
        for k in steps(first.round, first.ways.evened(s - reach_m), first.ways.evened(s + reach_m)).filter(|k| first.ways.is_town(*k)) {
            let mut posts: Vec<(f64, usize, DVec3)> = Vec::new();
            for (n, l) in rows.iter().enumerate() {
                let more = reach_m + l.along.1;
                let along = steps(l.along, a - more, a + more).map(|m| l.along.0 + m as f64 * l.along.1).filter(|x| (0.0..=grid.length_m).contains(x));
                posts.extend(along.map(|x| (x, n, floor.standing(x0 + x, l.round_at(k) / radius).0)));
            }
            posts.sort_by(|a, b| a.0.total_cmp(&b.0));
            for two in posts.windows(2).filter(|t| t[0].1 != t[1].1) {
                let feet = [two[0].2, two[1].2];
                let way = feet[1] - feet[0];
                let nearest = feet[0] + way * ((eye - feet[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                if nearest.distance(eye) <= reach_m {
                    out.push(Across { feet, number: [k, (10.0 * two[0].0).round() as i64] });
                }
            }
        }
        out
    }
}

/// How far the light under the shade reaches out from its middle, in shares of the shade's width.
const LIGHT_WIDE: f32 = 0.4;

impl Post {
    /// Half a side of the square as large as the light under the shade: what shows of a lamp in an eye or a wet street
    /// (assets/shaders/pbr/86-shiny.wgsl `shiny_lamp` knows squares).
    pub fn light_half_m(&self) -> f32 {
        0.5 * LIGHT_WIDE * self.shade_m.0 * std::f32::consts::PI.sqrt()
    }
}

/// The post's two meshes, its foot at the origin and up +y: the pole with its shade, and the light under
/// the shade.
pub fn post_meshes(post: &Post) -> [(Vec<Vertex>, Vec<u32>); 2] {
    const SIDES: u32 = 8;
    const ROUND: u32 = 16;
    let (wide, deep) = post.shade_m;
    let (mut solid, mut light) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    // The pole goes a little way into the ground and up into the shade.
    tube(&mut solid, SIDES, post.pole_m / 2.0, post.pole_m / 2.0, -0.1, post.height_m);
    // The shade: a shallow cone, open below, with its rim standing 3 cm past the light.
    let rim = post.height_m - 0.03;
    tube(&mut solid, ROUND, wide / 2.0, wide / 2.0, rim, post.height_m + deep * 0.3);
    tube(&mut solid, ROUND, wide / 2.0, post.pole_m / 2.0, post.height_m + deep * 0.3, post.height_m + deep);
    disc(&mut solid, ROUND, post.pole_m / 2.0, post.height_m + deep, true);
    disc(&mut solid, ROUND, wide / 2.0, post.height_m, false);
    // The light: a disc under it, a hand's breadth in from the rim.
    disc(&mut light, ROUND, wide * LIGHT_WIDE, post.height_m - 0.015, false);
    [solid, light]
}

/// A round wall from `y0`, `r0` wide, to `y1`, `r1` wide, its outside drawn.
fn tube((v, i): &mut (Vec<Vertex>, Vec<u32>), sides: u32, r0: f32, r1: f32, y0: f32, y1: f32) {
    let first = v.len() as u32;
    let lean = Vec3::new(y1 - y0, r0 - r1, 0.0).normalize_or_zero();
    for k in 0..=sides {
        let (s, c) = turn(k, sides);
        let normal = [c * lean.x, lean.y, s * lean.x];
        for (r, y) in [(r0, y0), (r1, y1)] {
            v.push(Vertex { position: [c * r, y, s * r], normal, uv: [k as f32 / sides as f32, y] });
        }
    }
    for k in 0..sides {
        let at = first + 2 * k;
        i.extend([at, at + 1, at + 2, at + 2, at + 1, at + 3]);
    }
}

/// A flat round face at `y`, seen from above or from below.
fn disc((v, i): &mut (Vec<Vertex>, Vec<u32>), sides: u32, r: f32, y: f32, up: bool) {
    let first = v.len() as u32;
    let normal = [0.0, if up { 1.0 } else { -1.0 }, 0.0];
    v.push(Vertex { position: [0.0, y, 0.0], normal, uv: [0.5, 0.5] });
    for k in 0..=sides {
        let (s, c) = turn(k, sides);
        v.push(Vertex { position: [c * r, y, s * r], normal, uv: [0.5 + 0.5 * c, 0.5 + 0.5 * s] });
    }
    for k in 0..sides {
        let (a, b) = (first + 1 + k, first + 2 + k);
        i.extend(if up { [first, b, a] } else { [first, a, b] });
    }
}

fn turn(k: u32, sides: u32) -> (f32, f32) {
    let (s, c) = det_math::sin_cos(std::f64::consts::TAU * f64::from(k % sides) / f64::from(sides));
    (s as f32, c as f32)
}

#[cfg(test)]
#[path = "street_lamps_tests.rs"]
mod tests;
