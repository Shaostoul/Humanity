//! HOW SNOW LIES (2026-12-26, docs/design/snow.md): its height over the ground at any place, the holes feet leave in it, and the
//! squares its surface is made of. No renderer and no planet here: the ground is a function, a place is metres east and south of
//! a point nearby. What asks for the squares and draws them is engine/snow.rs.

use std::collections::HashMap;

use glam::{IVec2, Vec2, Vec3};
use humanity_core::vertex::Vertex;
use serde::Deserialize;

/// Holes are kept in squares this wide, metres, of so many steps each way: the finest of the surface's own squares.
const CELL_M: f32 = 2.0;
const CELL_STEPS: i32 = 64;
const STEP_M: f32 = CELL_M / CELL_STEPS as f32;
/// So many squares with holes are kept; the oldest go first. A hundred are a walk of some two hundred metres.
const KEEP: usize = 400;
/// A square is cut into four when it is nearer than this share of its width.
const SPLITS: f32 = 0.75;
/// The widest squares are two to this, metres, and the narrowest two to the first power.
const WIDEST: u8 = 5;
/// How much lower than the ground the surface runs where no snow lies, metres.
const UNDER_M: f32 = 0.06;

/// The waves the wind leaves (data/weather/snow.ron).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Waves {
    share: f32,
    most_m: f32,
    long_m: f32,
    wide_m: f32,
}

/// What a foot does to it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Foot {
    long_m: f32,
    wide_m: f32,
    sinks: f32,
    side_m: f32,
    edge: f32,
}

/// data/weather/snow.ron.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SnowRules {
    pub from_m: f32,
    pub reach_m: f32,
    waves: Waves,
    foot: Foot,
    fills_m: f32,
}

impl SnowRules {
    pub(crate) fn from_ron(text: &str) -> Result<Self, String> {
        let v: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let (w, f) = (v.waves, v.foot);
        let is = |name: &str, x: f32, low: f32, high: f32| if (low..=high).contains(&x) { Ok(()) } else { Err(format!("{name}: from {low} to {high}")) };
        is("from_m", v.from_m, 0.01, 1.0)?;
        is("reach_m", v.reach_m, 16.0, 400.0)?;
        is("waves.share", w.share, 0.0, 0.9)?;
        is("waves.most_m", w.most_m, 0.0, 1.0)?;
        is("waves.long_m", w.long_m, 0.2, 50.0)?;
        is("waves.wide_m", w.wide_m, 0.2, 50.0)?;
        is("foot.long_m", f.long_m, 0.05, 1.0)?;
        is("foot.wide_m", f.wide_m, 0.05, 1.0)?;
        is("foot.sinks", f.sinks, 0.0, 1.95)?;
        is("foot.side_m", f.side_m, 0.01, 0.3)?;
        is("foot.edge", f.edge, 0.0, 1.0)?;
        is("fills_m", v.fills_m, 0.01, 5.0)?;
        Ok(v)
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A soft random height, 0 to 1, with a hill or a hollow about every metre of `p`.
fn rolls(p: Vec2) -> f32 {
    let (at, f) = (p.floor(), p - p.floor());
    let corner = |dx: i32, dy: i32| {
        let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        (h ^ (h >> 15)) as f32 / u32::MAX as f32
    };
    let (u, v) = (smooth(f.x), smooth(f.y));
    let (near, far) = (corner(0, 0) * (1.0 - u) + corner(1, 0) * u, corner(0, 1) * (1.0 - u) + corner(1, 1) * u);
    near * (1.0 - v) + far * v
}

/// How a hole or its pushed-up edge changes the depth, in hundredths of it, one for each step each way.
type Cell = Vec<i8>;

/// The holes, and when each square of them last changed.
#[derive(Default)]
pub(crate) struct Holes {
    cells: HashMap<IVec2, (Cell, u64)>,
    count: u64,
}

impl Holes {
    pub(crate) fn clear(&mut self) {
        self.cells.clear();
    }

    /// At a step of the finest grid: from -95 (nearly down to the ground) over 0 (untouched) to the pushed-up edge's.
    fn at(&self, x: i32, z: i32) -> i8 {
        let cell = IVec2::new(x.div_euclid(CELL_STEPS), z.div_euclid(CELL_STEPS));
        self.cells.get(&cell).map_or(0, |c| c.0[(z.rem_euclid(CELL_STEPS) * CELL_STEPS + x.rem_euclid(CELL_STEPS)) as usize])
    }

    /// A foot goes down with its middle at `at`, pointing along `ahead`.
    pub(crate) fn step(&mut self, foot: &Foot, at: Vec2, ahead: Vec2) {
        let ahead = ahead.normalize_or(Vec2::Y);
        let half = Vec2::new(foot.long_m, foot.wide_m) * 0.5;
        let out = half.x + 3.0 * foot.side_m;
        let (from, to) = (((at - out) / STEP_M).floor().as_ivec2(), ((at + out) / STEP_M).ceil().as_ivec2());
        self.count += 1;
        for z in from.y..=to.y {
            for x in from.x..=to.x {
                let p = Vec2::new(x as f32, z as f32) * STEP_M - at;
                let (u, v) = (p.dot(ahead), p.dot(ahead.perp()));
                // The sole is narrower at its waist, a little behind the middle.
                let waist = 1.0 - 0.2 * (-((u / half.x + 0.12) / 0.3).powi(2)).exp();
                let r = Vec2::new(u / half.x, v / (half.y * waist)).length();
                let past = if r > 1.0 { (1.0 - 1.0 / r) * p.length() } else { 0.0 };
                let (sinks, edge) = (0.0 * foot.sinks, foot.edge);
                let is = if past < foot.side_m { sinks + (edge - sinks) * smooth(past / foot.side_m) } else { edge * (1.0 - smooth((past - foot.side_m) / (2.0 * foot.side_m))) };
                let is = (is * 100.0).round() as i8;
                if is == 0 {
                    continue;
                }
                let cell = IVec2::new(x.div_euclid(CELL_STEPS), z.div_euclid(CELL_STEPS));
                let c = self.cells.entry(cell).or_insert_with(|| (vec![0; (CELL_STEPS * CELL_STEPS) as usize], 0));
                c.1 = self.count;
                let was = &mut c.0[(z.rem_euclid(CELL_STEPS) * CELL_STEPS + x.rem_euclid(CELL_STEPS)) as usize];
                // What is pressed stays pressed: an edge is pushed up only on snow nobody trod on.
                *was = if is < 0 { is.min(*was) } else if *was < 0 { *was } else { is.max(*was) };
            }
        }
        while self.cells.len() > KEEP {
            let Some(oldest) = self.cells.iter().min_by_key(|(_, c)| c.1).map(|(k, _)| *k) else { break };
            self.cells.remove(&oldest);
        }
    }

    /// New snow, `fell_m` of it, falls into the holes.
    pub(crate) fn fill(&mut self, rules: &SnowRules, fell_m: f32) {
        let left = (1.0 - fell_m / rules.fills_m).clamp(0.0, 1.0);
        self.count += 1;
        let count = self.count;
        self.cells.retain(|_, (c, changed)| {
            c.iter_mut().for_each(|v| *v = (f32::from(*v) * left) as i8);
            *changed = count;
            c.iter().any(|v| *v != 0)
        });
    }

    /// The last change in or right beside a square of the surface.
    fn changed(&self, id: SquareId) -> u64 {
        if id.steps_wide() > 2 {
            return 0;
        }
        let low = ((id.corner() - STEP_M) / CELL_M).floor().as_ivec2();
        let high = ((id.corner() + id.wide_m() + STEP_M) / CELL_M).floor().as_ivec2();
        (low.y..=high.y).flat_map(|z| (low.x..=high.x).map(move |x| IVec2::new(x, z))).filter_map(|c| self.cells.get(&c)).map(|c| c.1).max().unwrap_or(0)
    }
}

impl SnowRules {
    pub(crate) fn foot(&self) -> &Foot {
        &self.foot
    }

    /// How deep the snow is at `p`, metres, where it is `depth` deep all round, on ground that rises by `slope` metres a metre, with
    /// what feet did to it there in hundredths. None lies on what is steeper than some fifty degrees.
    fn deep_at(&self, p: Vec2, depth: f32, slope: f32, trodden: i8) -> f32 {
        let up = 1.0 / (1.0 + slope * slope).sqrt();
        let w = &self.waves;
        // Wind blows them long and narrow, and bends them.
        let bent = p + Vec2::new(0.0, 0.8 * w.wide_m * (rolls(p / (3.0 * w.long_m)) - 0.5));
        let q = Vec2::new(bent.x / w.long_m, bent.y / w.wide_m);
        let wave = 1.3 * (rolls(q) - 0.5) + 0.7 * (rolls(q * 2.3 + 17.0) - 0.5);
        let deep = (depth + wave * (w.share * depth).min(w.most_m)).max(0.0);
        deep * smooth((up + 1.55) / 0.25) * (1.0 + 0.01 * f32::from(trodden))
    }
}

/// One square of the surface: `2^size` metres wide, the `i`th eastward and the `j`th southward of its width.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct SquareId {
    size: u8,
    i: i32,
    j: i32,
}

impl SquareId {
    pub(crate) fn wide_m(self) -> f32 {
        (1_u32 << self.size) as f32
    }

    fn corner(self) -> Vec2 {
        Vec2::new(self.i as f32, self.j as f32) * self.wide_m()
    }

    pub(crate) fn middle(self) -> Vec2 {
        self.corner() + 0.5 * self.wide_m()
    }

    /// So many faces each way.
    fn faces(self) -> i32 {
        if self.size <= 2 { 64 } else { 32 }
    }

    /// How many steps of the finest grid one of its faces is wide.
    fn steps_wide(self) -> i32 {
        ((self.wide_m() / STEP_M) as i32) / self.faces()
    }

    /// How many of its faces share one height of the ground: that is smoother than the snow.
    fn faces_a_ground(self) -> i32 {
        if self.size <= 2 { 4 } else { 1 }
    }

    fn away(self, eye: Vec2) -> f32 {
        let (low, high) = (self.corner(), self.corner() + self.wide_m());
        (low - eye).max(eye - high).max(Vec2::ZERO).length()
    }

    fn quarters(self) -> [Self; 4] {
        let (size, i, j) = (self.size - 1, self.i * 2, self.j * 2);
        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| Self { size, i: i + a, j: j + b })
    }
}

/// Which squares are drawn from `eye`, and which are missing for a better picture with how near each is: a square gives way to its
/// four quarters only once all four are there, so there is never a hole.
pub(crate) fn squares(eye: Vec2, reach_m: f32, there: &dyn Fn(SquareId) -> bool) -> (Vec<SquareId>, Vec<(f32, SquareId)>) {
    fn go(id: SquareId, eye: Vec2, there: &dyn Fn(SquareId) -> bool, drawn: &mut Vec<SquareId>, missing: &mut Vec<(f32, SquareId)>) {
        let near = id.away(eye);
        if !there(id) {
            return missing.push((near, id));
        }
        if id.size > 1 && near < SPLITS * id.wide_m() {
            let quarters = id.quarters();
            if quarters.iter().any(|q| there(*q)) {
                return quarters.iter().for_each(|q| go(*q, eye, there, drawn, missing));
            }
            missing.extend(quarters.iter().filter(|q| !there(**q)).map(|q| (q.away(eye), *q)));
        }
        drawn.push(id);
    }
    let (mut drawn, mut missing) = (Vec::new(), Vec::new());
    let wide = f32::from(1_u16 << WIDEST);
    let (low, high) = (((eye - reach_m) / wide).floor().as_ivec2(), ((eye + reach_m) / wide).floor().as_ivec2());
    for j in low.y..=high.y {
        for i in low.x..=high.x {
            let id = SquareId { size: WIDEST, i, j };
            if id.away(eye) < reach_m {
                go(id, eye, there, &mut drawn, &mut missing);
            }
        }
    }
    missing.sort_by(|a, b| a.0.total_cmp(&b.0));
    (drawn, missing)
}

/// The ground's heights under one square, read once: every so many faces, with one more all round; none where there is water.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Under {
    /// What the heights are counted from.
    pub base: f32,
    heights: Vec<Option<f32>>,
}

impl Under {
    pub(crate) fn read(id: SquareId, mut ground: impl FnMut(Vec2) -> Option<f32>) -> Option<Self> {
        let n = id.faces() / id.faces_a_ground();
        let wide = id.wide_m() / n as f32;
        let heights: Vec<_> = (-1..=n + 1).flat_map(|z| (-1..=n + 1).map(move |x| (x, z))).map(|(x, z)| ground(id.corner() + Vec2::new(x as f32, z as f32) * wide)).collect();
        let base = heights.iter().flatten().copied().next()?;
        Some(Self { base, heights: heights.into_iter().map(|h| h.map(|h| h - base)).collect() })
    }

    /// The height over `base` at `p`, metres from the square's corner, and how steep it is there.
    fn at(&self, id: SquareId, p: Vec2) -> Option<(f32, f32)> {
        let n = id.faces() / id.faces_a_ground();
        let wide = id.wide_m() / n as f32;
        let q = p / wide + 1.0;
        let c = q.floor().clamp(Vec2::ZERO, Vec2::splat((n + 1) as f32));
        let f = q - c;
        let h = |dx: usize, dz: usize| self.heights[(c.y as usize + dz) * (n + 3) as usize + c.x as usize + dx];
        let (a, b, d, e) = (h(0, 0)?, h(1, 0)?, h(0, 1)?, h(1, 1)?);
        let height = (a * (1.0 - f.x) + b * f.x) * (1.0 - f.y) + (d * (1.0 - f.x) + e * f.x) * f.y;
        let slope = Vec2::new((b - a) * (1.0 - f.y) + (e - d) * f.y, (d - a) * (1.0 - f.x) + (e - b) * f.x) / wide;
        Some((height, slope.length()))
    }
}

/// The surface over one square, metres from its middle and from its ground's `base`, with a border that hangs down all round so
/// that no gap shows where a finer square meets a coarser one; and the last change of the holes that it holds.
pub(crate) fn surface(rules: &SnowRules, id: SquareId, under: &Under, holes: &Holes, depth: f32) -> (Vec<Vertex>, Vec<u32>) {
    let n = id.faces();
    let (wide, steps) = (id.wide_m() / n as f32, id.steps_wide());
    let first = IVec2::new(id.i, id.j) * n * steps;
    let row = (n + 3) as usize;
    let mut tops = Vec::with_capacity(row * row);
    for z in -1..=n + 1 {
        for x in -1..=n + 1 {
            let p = Vec2::new(x as f32, z as f32) * wide;
            // A coarse face is wider than a foot: no hole shows in it.
            let trodden = if steps <= 2 { holes.at(first.x + x * steps, first.y + z * steps) } else { 0 };
            tops.push(under.at(id, p).map_or(-0.3, |(ground, slope)| {
                let deep = rules.deep_at(id.corner() + p, depth, slope, trodden);
                ground + if deep < 0.004 { -UNDER_M } else { deep }
            }));
        }
    }
    let top = |x: i32, z: i32| tops[(z + 1) as usize * row + (x + 1) as usize];
    let half = 0.5 * id.wide_m();
    let corner = |x: i32, z: i32, down: f32| {
        let normal = Vec3::new(top(x - 1, z) - top(x + 1, z), 2.0 * wide, top(x, z - 1) - top(x, z + 1)).normalize();
        let p = Vec2::new(x as f32, z as f32) * wide;
        Vertex { position: [p.x - half, top(x, z) - down, p.y - half], normal: normal.to_array(), uv: (id.corner() + p).to_array() }
    };
    let mut corners: Vec<Vertex> = (0..=n).flat_map(|z| (0..=n).map(move |x| (x, z))).map(|(x, z)| corner(x, z, 0.0)).collect();
    let mut faces = Vec::with_capacity((6 * n * n + 48 * n) as usize);
    let k = |x: i32, z: i32| (z * (n + 1) + x) as u32;
    for z in 0..n {
        for x in 0..n {
            faces.extend([k(x, z), k(x + 1, z), k(x, z + 1), k(x + 1, z), k(x, z + 1), k(x + 1, z + 1)]);
        }
    }
    // The border, seen from both sides.
    let hangs = 0.03 + 0.25 * wide;
    let sides: [fn(i32, i32) -> (i32, i32); 4] = [|s, _| (s, 0), |s, n| (s, n), |s, _| (0, s), |s, n| (n, s)];
    for side in sides {
        let low = corners.len() as u32;
        corners.extend((0..=n).map(|s| side(s, n)).map(|(x, z)| corner(x, z, hangs)));
        for s in 0..n {
            let ((ax, az), (bx, bz)) = (side(s, n), side(s + 1, n));
            let (a, b, c, d) = (k(ax, az), k(bx, bz), low + s as u32, low + s as u32 + 1);
            faces.extend([a, b, c, b, d, c, a, c, b, b, c, d]);
        }
    }
    (corners, faces)
}

/// What a square was made with, so that whoever keeps it knows when it is out of date.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Made {
    depth: f32,
    changed: u64,
}

impl Made {
    pub(crate) fn now(id: SquareId, holes: &Holes, depth: f32) -> Self {
        Self { depth, changed: holes.changed(id) }
    }

    /// Whether a square made then is still right: no foot went into it since, and it is as deep to a finger's width.
    pub(crate) fn still_right(&self, id: SquareId, holes: &Holes, depth: f32) -> bool {
        (self.depth - depth).abs() < 0.01_f32.min(0.1 * depth) && self.changed == holes.changed(id)
    }
}

#[cfg(test)]
#[path = "snow_field_tests.rs"]
mod tests;
