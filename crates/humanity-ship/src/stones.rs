//! A STONE FROM A RECIPE (2026-12-24; docs/design/home-grid.md section 13.1).
//!
//! WHY. The dry-stone walls' stones had five flat faces and one shade each, which reads as cut blocks. The
//! operator: "can we apply like a shader or dynamically soften the edges to make the rocks look more real
//! instead of so low polygon? Kinda like the fractal idea we've been playing with forever?"
//!
//! HOW. A stone is a block whose edges are worn round, cut by a few flat breaks and sometimes missing a
//! corner, its surface pushed in and out by dents in several sizes, the small ones inside the large: the
//! same rule at every scale, which is what makes a broken stone look like one. All of it is one function
//! from a place on a cube to a place on the stone (`Stone::at`), so every level of detail is that function
//! read at more or fewer places (`Detail`), and no level is a different stone. What the stones are like is
//! data (data/homes/stones.ron), and nothing here knows of walls: kerbs, garden edges, steps and boulders
//! can be made of the same.
//!
//! A SORT is one row of the file, a KIND one stone of it. The kinds are made once and laid many times,
//! each time turned, stretched and tinted (`stone_wall.rs` lays them, src/engine/stones.rs draws them).

use std::path::Path;

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::home_fence::{Chance, Mesh};
use crate::home_structure::planar_uv;

/// The file, under data/.
pub const STONES_FILE: &str = "homes/stones.ron";

/// The file (`STONES_FILE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stones {
    pub stones: Vec<StoneSort>,
}

/// One sort of stone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoneSort {
    pub id: String,
    /// How far its edges are worn round, millimetres.
    pub round_mm: f32,
    /// How many flat breaks a stone has, at least and at most.
    pub breaks: (u32, u32),
    /// How far the deepest break cuts in, as a share of the stone's half size there.
    pub break_deep: f32,
    /// The share of the stones with a corner knocked off, and how deep, centimetres.
    pub corner: f32,
    pub corner_cm: (f32, f32),
    /// How far a face may lean from square: metres a metre.
    pub face_lean: f32,
    /// Its dents, a row for each size of them.
    pub dents: Vec<Dent>,
    pub shapes: Vec<StoneShape>,
    /// What a stone's colour is multiplied by; each stone is dealt one.
    pub tints: Vec<(f32, f32, f32)>,
}

/// Dents of one size: how far apart, and how deep.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dent {
    pub wide_cm: f32,
    pub deep_mm: f32,
}

/// Stones of about one shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoneShape {
    pub id: String,
    /// How many different ones there are.
    pub kinds: u32,
    /// How wide, how tall and how deep, before it is stretched to its place.
    pub size_cm: (f32, f32, f32),
    /// Seen from both sides, as one that stands on edge along a wall's top; else only its face is, and
    /// its back is left open.
    #[serde(default)]
    pub all_round: bool,
}

impl StoneShape {
    /// Its size, metres.
    pub fn size(&self) -> Vec3 {
        Vec3::new(self.size_cm.0, self.size_cm.1, self.size_cm.2) * 0.01
    }
}

impl Stones {
    /// Parse the file's text and check that each sort can be made.
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (n, sort) in s.stones.iter().enumerate() {
            if s.stones[..n].iter().any(|o| o.id == sort.id) {
                return Err(format!("two sorts of stone are named {}", sort.id));
            }
            if let Some(wrong) = sort.wrong() {
                return Err(format!("the stones {}: {wrong}", sort.id));
            }
        }
        Ok(s)
    }

    /// The file from `data_dir`; one this version cannot read is the copy built into the exe, and the log
    /// and the screen say so.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, STONES_FILE, Self::parse)
    }

    pub fn sort(&self, id: &str) -> Option<&StoneSort> {
        self.stones.iter().find(|s| s.id == id)
    }
}

impl StoneSort {
    /// What is wrong with these numbers, if anything: a stone turned inside out, or more than can be made.
    fn wrong(&self) -> Option<String> {
        let within = |what: &str, v: f32, lo: f32, hi: f32| (!(lo..=hi).contains(&v)).then(|| format!("{what} must be {lo} to {hi}, not {v}"));
        if self.breaks.0 > self.breaks.1 || self.breaks.1 > 20 {
            return Some(format!("breaks must go from fewer to more, 20 at most, not {:?}", self.breaks));
        }
        if self.corner_cm.0 > self.corner_cm.1 {
            return Some(format!("corner_cm must go from shallow to deep, not {:?}", self.corner_cm));
        }
        if self.tints.is_empty() || !self.shapes.iter().any(|s| s.all_round) || self.shapes.iter().all(|s| s.all_round) {
            return Some("it needs a tint, a shape with all_round and one without".into());
        }
        let numbers = [
            within("round_mm", self.round_mm, 0.5, 100.0),
            within("break_deep", self.break_deep, 0.0, 0.5),
            within("corner", self.corner, 0.0, 1.0),
            within("corner_cm", self.corner_cm.0, 0.0, 20.0),
            within("corner_cm", self.corner_cm.1, 0.0, 20.0),
            within("face_lean", self.face_lean, 0.0, 0.5),
        ];
        let dents = self.dents.iter().flat_map(|d| [within("wide_cm", d.wide_cm, 0.5, 200.0), within("deep_mm", d.deep_mm, 0.0, d.wide_cm * 3.0)]);
        let shapes = self.shapes.iter().flat_map(|s| {
            let (w, t, d) = s.size_cm;
            [w, t, d].map(|v| within("size_cm", v, 2.0, 500.0)).into_iter().chain([within("kinds", s.kinds as f32, 1.0, 40.0)])
        });
        let tints = self.tints.iter().flat_map(|&(r, g, b)| [r, g, b].map(|v| within("a tint", v, 0.05, 2.0)));
        numbers.into_iter().chain(dents).chain(shapes).chain(tints).flatten().next()
    }

    /// How many different stones it has.
    pub fn count(&self) -> usize {
        self.shapes.iter().map(|s| s.kinds as usize).sum()
    }

    /// Every stone of it, shape by shape.
    pub fn kinds(&self) -> Vec<Stone> {
        let each = self.shapes.iter().flat_map(|s| (0..s.kinds).map(move |_| s));
        each.enumerate().map(|(n, s)| Stone::cut(self, s, n as u32 + 1)).collect()
    }

    /// Which of `kinds` are of the shape `shape`.
    pub fn kinds_of(&self, shape: usize) -> std::ops::Range<usize> {
        let before: u32 = self.shapes[..shape].iter().map(|s| s.kinds).sum();
        before as usize..(before + self.shapes[shape].kinds) as usize
    }

    /// The shape that has to be stretched or pressed least to be `wide` by `tall`, metres, of those seen from
    /// both sides or of the others; one that would have to be stretched more than `MOST_STRETCH` only when
    /// all would.
    pub fn shape_for(&self, wide: f32, tall: f32, all_round: bool) -> usize {
        let off = |a: f32, b: f32| (a / b).max(b / a);
        let far = |s: &StoneShape| {
            let size = s.size();
            let more = if (wide / size.x).max(tall / size.y) > MOST_STRETCH { 1000.0 } else { 0.0 };
            more + off(wide, size.x) * off(tall, size.y)
        };
        let fit = self.shapes.iter().enumerate().filter(|(_, s)| s.all_round == all_round);
        fit.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map_or(0, |(n, _)| n)
    }
}

/// How finely a stone is drawn, the finest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// A place every 8 mm: every size of dent, down to the chips.
    Chips,
    /// Every 2 cm.
    Dents,
    /// Every 5 cm: the breaks, and the large dents.
    Breaks,
    /// The block with its edges cut.
    Block,
}

impl Detail {
    pub const ALL: [Detail; 4] = [Detail::Chips, Detail::Dents, Detail::Breaks, Detail::Block];

    /// How far apart the places are that the stone is read at, metres; none between the edges of a block.
    fn cell(self) -> Option<f32> {
        match self {
            Detail::Chips => Some(0.008),
            Detail::Dents => Some(0.022),
            Detail::Breaks => Some(0.05),
            Detail::Block => None,
        }
    }
}

/// The most a stone is stretched where another shape would do: a copy carries 2.55 at most
/// (src/renderer/copies.rs), and past it a stone would not fill its place.
const MOST_STRETCH: f32 = 2.5;
/// How much of a stone in a wall is seen from its side, metres: past that one step does.
const SEEN_M: f32 = 0.05;
/// How much wider apart the places are on a stone seen all round, which is large.
const WIDER: f32 = 1.6;

/// One stone: its middle at the origin, its width along x, its height along y, its face toward +z.
#[derive(Debug, Clone, PartialEq)]
pub struct Stone {
    half: Vec3,
    round: f32,
    /// Its flat breaks: the way each faces, and how far from the middle it cuts.
    breaks: Vec<(Vec3, f32)>,
    /// Its dents: how far apart and how deep, metres.
    dents: Vec<(f32, f32)>,
    seed: u32,
    all_round: bool,
}

impl Stone {
    /// The stone `n` of `sort`, of the shape `shape`.
    fn cut(sort: &StoneSort, shape: &StoneShape, n: u32) -> Stone {
        let (mut c, half, all_round) = (Chance(n.wrapping_mul(0x9e37_79b1)), shape.size() * 0.5, shape.all_round);
        // How far out the block reaches the way `n` faces.
        let reach = |n: Vec3| n.abs().dot(half);
        let mut breaks = Vec::new();
        // Its face, never quite square.
        for z in if all_round { &[1.0, -1.0][..] } else { &[1.0][..] } {
            let way = Vec3::new(c.within(-1.0, 1.0) * sort.face_lean, c.within(-1.0, 1.0) * sort.face_lean, *z).normalize();
            breaks.push((way, reach(way) - c.within(0.004, 0.012)));
        }
        let count = c.within(sort.breaks.0 as f32, sort.breaks.1 as f32 + 0.999) as u32;
        for _ in 0..count {
            let z = c.within(if all_round { -1.0 } else { 0.1 }, 1.0) * 0.6;
            let way = (Vec3::new(c.within(-1.0, 1.0), c.within(-1.0, 1.0), z) / half).normalize();
            breaks.push((way, reach(way) * (1.0 - sort.break_deep * c.within(0.4, 1.0))));
        }
        if c.next() < sort.corner {
            let mut side = || if c.next() < 0.5 { -1.0 } else { 1.0 };
            let (x, y) = (side(), side());
            let way = Vec3::new(x, y, c.within(0.4, 1.0)).normalize();
            breaks.push((way, reach(way) - c.within(sort.corner_cm.0, sort.corner_cm.1) * 0.01));
        }
        // However the numbers are set, a break leaves the stone's middle in it.
        breaks.iter_mut().for_each(|(way, at)| *at = at.max(reach(*way) * 0.3));
        let round = (sort.round_mm * 0.001).min(half.min_element() * 0.45);
        Stone { half, round, breaks, dents: sort.dents.iter().map(|d| (d.wide_cm * 0.01, d.deep_mm * 0.001)).collect(), seed: n, all_round }
    }

    /// Its size before it is stretched, metres.
    pub fn size(&self) -> Vec3 {
        self.half * 2.0
    }

    /// How far its dents push `p` out, those of them at least `fine` apart.
    fn dent(&self, p: Vec3, fine: f32) -> f32 {
        self.dents.iter().zip(0u32..).filter(|((wide, _), _)| *wide >= fine).map(|((wide, deep), k)| deep * noise(p / *wide, self.seed * 16 + k)).sum()
    }

    /// The place on the stone of `c`, a place on the cube from -1 to 1, and the way its surface faces there;
    /// dents nearer than `fine` to each other are left out.
    fn at(&self, c: Vec3, fine: f32) -> (Vec3, Vec3) {
        // A block with round edges.
        let block = c * self.half;
        let inner = self.half - self.round;
        let middle = block.clamp(-inner, inner);
        let mut way = (block - middle).normalize();
        let mut p = middle + way * self.round;
        // Past a break, it is drawn in toward the middle as far as the break, the one it is most past.
        let past = self.breaks.iter().filter_map(|&(b, at)| Some((at / p.dot(b), b)).filter(|(s, _)| (0.0..1.0).contains(s)));
        if let Some((s, b)) = past.min_by(|a, b| a.0.total_cmp(&b.0)) {
            let over = p.dot(b) * (1.0 - s);
            p *= s;
            // Its surface is the break's from 5 mm past the edge of it on.
            way = way.lerp(b, (over / 0.005).min(1.0)).normalize_or(b);
        }
        // Then its dents, and the way it faces between them.
        const STEP: f32 = 0.002;
        let out = self.dent(p, fine);
        let slope = Vec3::from_array([Vec3::X, Vec3::Y, Vec3::Z].map(|a| (self.dent(p + a * STEP, fine) - out) / STEP));
        (p + way * out, (way - (slope - way * slope.dot(way))).normalize_or(way))
    }

    /// Where its width, height or depth is read (`half` of it), from -1 to 1: at each side of its edges and
    /// every `cell` between them.
    fn lines(&self, half: f32, cell: Option<f32>) -> Vec<f32> {
        let edge = 1.0 - self.round / half;
        let n = cell.map_or(1.0, |c| (2.0 * half * edge / c).round().max(1.0)) as usize;
        std::iter::once(-1.0).chain((0..=n).map(|i| edge * (2.0 * i as f32 / n as f32 - 1.0))).chain([1.0]).collect()
    }

    /// Its mesh. One of a wall has no back, one seen all round no foot, since neither is ever seen. Texture
    /// coordinates are its metres, from a place of its own in its look's patches.
    pub fn mesh(&self, detail: Detail) -> Mesh {
        let cell = detail.cell().map(|c| if self.all_round { c * WIDER } else { c });
        // Places so far apart cannot show dents nearer to each other than this.
        let fine = cell.map_or(f32::MAX, |c| c * 1.2);
        let deep = match cell {
            _ if self.all_round => self.lines(self.half.z, cell),
            None => vec![-1.0, 1.0],
            Some(c) => {
                let edge = 1.0 - self.round / self.half.z;
                // A thin stone's side is seen all of it.
                let seen = (1.0 - SEEN_M / self.half.z).max(-edge);
                let n = ((SEEN_M - self.round) / c).round().max(1.0) as usize;
                std::iter::once(-1.0).chain((0..=n).map(|i| seen + (edge - seen) * i as f32 / n as f32)).chain([1.0]).collect()
            }
        };
        let lines = [self.lines(self.half.x, cell), self.lines(self.half.y, cell), deep];
        let sides = [(2, 1.0), (0, 1.0), (0, -1.0), (1, 1.0), if self.all_round { (2, -1.0) } else { (1, -1.0) }];
        let patch = Chance(self.seed).shade();
        let (mut verts, mut indices) = Mesh::default();
        for (axis, sign) in sides {
            let (across, up) = ((axis + 1) % 3, (axis + 2) % 3);
            let (base, wide) = (verts.len() as u32, lines[across].len() as u32);
            let mut out = Vec3::ZERO;
            out[axis] = sign;
            for &v in &lines[up] {
                for &u in &lines[across] {
                    let mut c = out;
                    (c[across], c[up]) = (u, v);
                    let (p, n) = self.at(c, fine);
                    let [s, t] = planar_uv(p.to_array(), out.to_array());
                    verts.push(Vertex { position: p.to_array(), normal: n.to_array(), uv: [patch[0] + s, patch[1] + t] });
                }
            }
            for j in 0..lines[up].len() as u32 - 1 {
                for i in 0..wide - 1 {
                    let a = base + j * wide + i;
                    let [b, c, d] = [a + 1, a + wide + 1, a + wide];
                    // Drawn from outside: the pipeline draws (a, b, c) from the side (b - a) x (c - a) looks to.
                    indices.extend(if sign > 0.0 { [a, b, c, a, c, d] } else { [a, c, b, a, d, c] });
                }
            }
        }
        (verts, indices)
    }
}

/// A number from -1 to 1 for each corner of a grid of cubes a metre wide, mixed smoothly in between: the same on
/// every computer, since it is whole numbers up to the mixing.
fn noise(p: Vec3, seed: u32) -> f32 {
    let cell = p.floor();
    let t = p - cell;
    let mix = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let at = cell.as_ivec3();
    let mut sum = 0.0;
    for k in 0..8 {
        let step = glam::IVec3::new(k & 1, (k >> 1) & 1, k >> 2);
        let c = at + step;
        let mut h = (c.x as u32).wrapping_mul(0x27d4_eb2d).wrapping_add((c.y as u32).wrapping_mul(0x1656_67b1));
        h = h.wrapping_add((c.z as u32).wrapping_mul(0x9e37_79b1)).wrapping_add(seed.wrapping_mul(0x85eb_ca6b));
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
        h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
        h ^= h >> 16;
        let share = (Vec3::ONE - mix) + step.as_vec3() * (mix * 2.0 - 1.0);
        sum += share.x * share.y * share.z * ((h >> 8) as f32 / 8_388_608.0 - 1.0);
    }
    sum
}

#[cfg(test)]
#[path = "stones_tests.rs"]
mod tests;
