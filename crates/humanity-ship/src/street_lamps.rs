//! THE STREETS' LAMPS (ship generator rung 3g, 2026-12-23, docs/design/ship-generator.md section 9): a
//! post every so many metres along every street and every Main Street of a ring, so a person can walk
//! home at night. How bright, how tall and where is data/ship/street_lamps.ron.
//!
//! NO LIST OF THEM. A ring has about 55,000. They stand on a regular lattice, as the homes do, so nobody
//! keeps them: the renderer is given the lattice round the eye once a frame (`StreetLamps::rows`), and
//! the shader works out from it which lamps are near the spot it draws (87-street-lamps.wgsl). So every
//! street of the ring is lit, the one you walk and the one overhead, at the same cost, with no most, and
//! no place where lamps start or stop.
//!
//! THE POSTS near you are drawn with the homes that stand on the far plots (engine/plot_copies.rs).

use crate::det_math;
use crate::floor::Floor;
use crate::ship_gen::RingGrid;
use glam::{DVec3, Vec3};
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const STREET_LAMPS_FILE: &str = "ship/street_lamps.ron";

/// The most rows of lamps to one kind of street: what the shader's rows hold.
const MOST_ROWS: usize = 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetLamps {
    pub light: LampLight,
    pub post: Post,
    pub streets: Vec<Row>,
    pub main_streets: Vec<Row>,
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

/// One row of lamps along every street of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub across_m: f64,
    pub first_m: f64,
    /// Lamps to one repeat of the street.
    pub count: u32,
}

/// Where the lamps of one row stand on a ring: every `along.1` metres along the ring from `along.0` of its
/// fore end, and every `round.1` round the floor from `round.0` of its lowest point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lattice {
    pub along: (f64, f64),
    pub round: (f64, f64),
    /// Which of the two its lamps follow one another along: round the ring for a street, along it for a
    /// Main Street.
    pub runs_round: bool,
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
        for (name, rows) in [("streets", &self.streets), ("main_streets", &self.main_streets)] {
            if rows.len() > MOST_ROWS || rows.iter().any(|r| r.count == 0) {
                return Err(format!("{STREET_LAMPS_FILE}: {name} takes up to {MOST_ROWS} rows, of one lamp or more each"));
            }
        }
        Ok(())
    }

    /// Where each row's lamps stand on a ring: the streets' first, then the Main Streets'.
    pub fn lattices(&self, grid: &RingGrid) -> Vec<Lattice> {
        let main = grid.path_around_m;
        let streets = self.streets.iter().map(|r| Lattice {
            along: (grid.round_path_x(0) + r.across_m, grid.pair_pitch_m),
            round: (main / 2.0 + r.first_m, grid.block_pitch_m / f64::from(r.count)),
            runs_round: true,
        });
        let mains = self.main_streets.iter().map(|r| Lattice {
            along: (grid.round_path_x(0) + r.first_m, grid.pair_pitch_m / f64::from(r.count)),
            round: (r.across_m - main / 2.0, grid.block_pitch_m),
            runs_round: false,
        });
        streets.chain(mains).collect()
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
    /// point and `along` from the ring's fore end: from the eye to one lamp of each row, along then round,
    /// and how far apart they stand. Rows that are not there reach nothing (their step is 0).
    pub fn rows(&self, grid: &RingGrid, along: f64, round: f64) -> [[f32; 4]; 2 * MOST_ROWS] {
        let mut out = [[0.0; 4]; 2 * MOST_ROWS];
        let to = |at: (f64, f64), eye: f64| (at.0 - eye - ((at.0 - eye) / at.1).round() * at.1) as f32;
        let lattices = self.lattices(grid);
        let (streets, mains) = lattices.split_at(self.streets.len());
        for (rows, first) in [(streets, 0), (mains, MOST_ROWS)] {
            for (l, row) in rows.iter().zip(&mut out[first..]) {
                *row = [to(l.along, along), to(l.round, round), l.along.1 as f32, l.round.1 as f32];
            }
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
            let steps = |at: (f64, f64), eye: f64| {
                let from = ((eye - reach - at.0) / at.1).ceil() as i64;
                let to = ((eye + reach - at.0) / at.1).floor() as i64;
                (from..=to).map(move |k| at.0 + k as f64 * at.1)
            };
            for along in steps(l.along, a).filter(|x| (0.0..=grid.length_m).contains(x)) {
                for round in steps(l.round, s) {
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
    disc(&mut light, ROUND, wide * 0.4, post.height_m - 0.015, false);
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
