//! CLOTH WITH A PATTERN (2027-01-01, docs/design/bodies-from-bones.md, "Patterns on cloth"; the operator: "Or there could just be procedural
//! designs. That way it's not all just simple colors."). A pattern is a file of data/patterns (`humanity_core::patterns`), and a garment says how
//! its cloth lies when it is laid out flat (`Plan`). From the two a picture is painted, once, which the garment then wears like any other.
//!
//! Nothing is sent but which pattern, how large, how far turned, a number and some colors (`Worn`): the same picture comes out on every computer.
//!
//! On the flat cloth x is metres round the body from the middle of the front, more to the wearer's left, and y metres over the floor. It runs on
//! over the side seams, and its joints are where real ones are sewn: at the middle of the back, on the shoulders and between the legs.

use std::collections::BTreeMap;

use humanity_core::det_math::{cos, sin};
use humanity_core::patterns::{light_of, From, Layer, LayerKind, Pattern, Way, Worn};
use serde::Deserialize;

use crate::drawing::{At, Letters, Stroke};

/// How a garment's cloth lies flat: assets/models/characters/swim/<id>.plan.ron, made with the garment.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// The garment's id.
    pub of: String,
    /// How much its picture shows: so far to either side together, and from so low to so high, metres.
    pub wide_m: f32,
    pub low_m: f32,
    pub high_m: f32,
    /// The side seam: how far round it is, from `low_m` up, at so many places, evenly.
    pub side_m: Vec<f32>,
    /// The front piece's outline, as one cuts it out.
    pub front: Vec<At>,
    /// The hems, piece by piece: from where to where.
    pub hems: Vec<(At, At)>,
}

impl Plan {
    pub fn read(text: &str) -> Result<Self, String> {
        let it: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let fine = it.wide_m > 0.01 && it.high_m > it.low_m + 0.01 && it.side_m.len() > 1 && it.side_m.iter().all(|x| x.is_finite());
        fine.then_some(it).ok_or_else(|| "a plan has a width, a height and a side seam".into())
    }

    /// How far round the side seam is at this height.
    fn side(&self, y: f32) -> f32 {
        let last = self.side_m.len() - 1;
        let at = ((y - self.low_m) / (self.high_m - self.low_m) * last as f32).clamp(0.0, last as f32);
        let i = (at as usize).min(last - 1);
        self.side_m[i] + (self.side_m[i + 1] - self.side_m[i]) * (at - i as f32)
    }

    /// For each dot how far it is from the nearest hem, metres, as far as `FAR`.
    fn hem(&self, px: usize) -> Vec<f32> {
        let (dx, dy) = (self.wide_m / px as f32, (self.high_m - self.low_m) / px as f32);
        let mut out = vec![FAR; px * px];
        for &(a, b) in &self.hems {
            let cols = |x: f32| ((x + self.wide_m * 0.5) / dx).clamp(0.0, px as f32) as usize;
            let rows = |y: f32| ((y - self.low_m) / dy).clamp(0.0, px as f32) as usize;
            for j in rows(a.1.min(b.1) - FAR)..rows(a.1.max(b.1) + FAR) {
                for i in cols(a.0.min(b.0) - FAR)..cols(a.0.max(b.0) + FAR) {
                    let p = ((i as f32 + 0.5) * dx - self.wide_m * 0.5, (j as f32 + 0.5) * dy + self.low_m);
                    let d = &mut out[j * px + i];
                    *d = d.min(off(p, a, b));
                }
            }
        }
        out
    }
}

/// Further than this from a hem no band runs along it.
const FAR: f32 = 0.06;

/// A sign for a mark: shapes in a box 1 wide and 1 high, its middle at (0.5, 0.5).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Shape {
    /// A corner at each point, filled.
    Filled(Vec<At>),
    /// A line from point to point, so wide.
    Line(Vec<At>, f32),
}

/// What marks are made of: data/art/sewn_letters.ron and data/art/signs.ron.
#[derive(Debug, Clone, PartialEq)]
pub struct Signs {
    pub letters: Letters,
    pub signs: BTreeMap<String, Vec<Shape>>,
}

impl Signs {
    pub fn read(letters: &str, signs: &str) -> Result<Self, String> {
        let letters = crate::drawing::letters(letters).map_err(|e| format!("sewn_letters.ron: {e}"))?;
        let signs: BTreeMap<String, Vec<Shape>> = ron::from_str(signs).map_err(|e| format!("signs.ron: {e}"))?;
        let points = |s: &Shape| match s {
            Shape::Filled(p) => p.len() > 2,
            Shape::Line(p, wide) => p.len() > 1 && *wide > 0.0,
        };
        match signs.iter().find(|(_, s)| s.is_empty() || !s.iter().all(points)) {
            Some((name, _)) => Err(format!("signs.ron: {name}: a filled shape has three points or more, a line two and a width")),
            None => Ok(Self { letters, signs }),
        }
    }
}

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

fn tone(c: Rgb, by: f32) -> Rgb {
    c.map(|x| x * by)
}

/// 0 below `a`, 1 over `b`, soft between.
fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a point is from the line between two.
fn off(p: At, a: At, b: At) -> f32 {
    let (dx, dy, px, py) = (b.0 - a.0, b.1 - a.1, p.0 - a.0, p.1 - a.1);
    let long = dx * dx + dy * dy;
    let t = if long > 0.0 { ((px * dx + py * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
    ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt()
}

/// A number from 0 to 1 for a place of a grid; `k` tells one grid from the next.
fn dice(i: i32, j: i32, k: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ (j as u32).wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35) ^ 0x51ED_270B;
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB_352D);
    h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// Soft hills through such numbers.
fn hills(x: f32, y: f32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (f, g) = (x - i, y - j);
    let (u, v) = (f * f * (3.0 - 2.0 * f), g * g * (3.0 - 2.0 * g));
    let at = |a: i32, b: i32| dice(i as i32 + a, j as i32 + b, k);
    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// A dot of the flat cloth.
struct Dot {
    x: f32,
    y: f32,
    /// Behind the side seam more than 0.
    side: f32,
    hem: f32,
    /// How wide a dot is: an edge is as soft.
    px: f32,
}

/// A layer made ready.
struct Ready {
    of: Layer,
    colors: Vec<Rgb>,
    line: Option<(Rgb, f32)>,
    k: u32,
    /// Its own turn and the wearer's together, and their size.
    way: (f32, f32),
    size: f32,
    /// A mark: its lines with half their width, its filled shapes, and how far from its middle it reaches.
    lines: Vec<(At, At, f32)>,
    filled: Vec<Vec<At>>,
    reach: f32,
    low: f32,
}

/// What a layer lays on a dot: a color, and how much of it.
type Lay<'a> = &'a mut dyn FnMut(Rgb, f32);

impl Ready {
    fn new(of: &Layer, n: usize, worn: &Worn, plan: &Plan, signs: &Signs) -> Self {
        // What repeats is as large and as turned as the wearer has it. What has its own place keeps it.
        let (size, turn) = if of.repeats() { (worn.size, worn.turn) } else { (1.0, 0.0) };
        let way = (of.turn.unwrap_or(0.0) + turn) * std::f32::consts::PI / 180.0;
        let color = |c: &String| light_of(c).unwrap_or([0.5; 3]);
        let (mut lines, mut filled) = (Vec::new(), Vec::new());
        let tall = of.size_m;
        if let Some(words) = &of.words {
            let all = Stroke::Words(words.clone(), (0.0, 0.0), tall).lines(&signs.letters);
            let end = all.iter().flat_map(|(p, _)| p).fold(0.0_f32, |m, p| m.max(p.0));
            for (p, _) in &all {
                lines.extend(p.windows(2).map(|w| ((w[0].0 - end * 0.5, w[0].1 - tall * 0.5), (w[1].0 - end * 0.5, w[1].1 - tall * 0.5), tall * 0.07)));
            }
        }
        for shape in of.sign.iter().filter_map(|s| signs.signs.get(s)).flatten() {
            let at = |p: &At| ((p.0 - 0.5) * tall, (p.1 - 0.5) * tall);
            match shape {
                Shape::Filled(p) => filled.push(p.iter().map(at).collect()),
                Shape::Line(p, wide) => lines.extend(p.windows(2).map(|w| (at(&w[0]), at(&w[1]), wide * tall * 0.5))),
            }
        }
        let corners = lines.iter().flat_map(|(a, b, _)| [*a, *b]).chain(filled.iter().flatten().copied());
        let reach = corners.fold(0.0_f32, |m, p| m.max((p.0 * p.0 + p.1 * p.1).sqrt())) + tall * 0.2;
        Self {
            of: of.clone(),
            colors: of.colors.iter().map(color).collect(),
            line: of.line.as_ref().map(|l| (color(&l.color), l.wide_m * 0.5)),
            k: (n as u32 + 1) * 100 + u32::from(of.seed) * 7919 + u32::from(worn.number) * 104_729,
            way: (cos(way), sin(way)),
            size,
            lines,
            filled,
            reach,
            low: plan.low_m,
        }
    }

    /// One of its colors by a number from 0 to 1.
    fn one(&self, t: f32) -> Rgb {
        self.colors[((t * self.colors.len() as f32) as usize).min(self.colors.len() - 1)]
    }

    fn lay(&self, dot: &Dot, lay: Lay) {
        // Turned, and as large as the wearer has it: everything below is in the file's own metres.
        let (c, s) = self.way;
        let turned = |x: f32, y: f32| ((x * c + y * s) / self.size, (-x * s + y * c) / self.size);
        let px = dot.px / self.size;
        let (x, y) = turned(dot.x, dot.y);
        match self.of.kind {
            LayerKind::Wash => self.wash(dot, x, y, lay),
            LayerKind::Bands => self.bands(dot, lay),
            LayerKind::Cells => self.cells(x, y, px, lay),
            LayerKind::Points => self.points(x, y, px, lay),
            LayerKind::Scales => self.scales(x, y, px, lay),
            LayerKind::Leaves => self.leaves(x, y, px, lay),
            LayerKind::Stars => self.stars(x, y, px, lay),
            LayerKind::Brush => self.brush(x, y, px, lay),
            LayerKind::Mark => self.mark(dot, lay),
            LayerKind::LightNet => {}
        }
    }

    fn wash(&self, dot: &Dot, x: f32, y: f32, lay: Lay) {
        let size = self.of.size_m;
        let along = match self.of.way {
            Some(Way::Across | Way::Round) => x,
            _ if self.of.turn.is_some() => y,
            _ => (dot.y - self.low) / self.size,
        };
        let winds = hills(x / size * 3.0, y / size * 3.0, self.k) - 0.5 + 0.5 * (hills(x / size * 7.0, y / size * 7.0, self.k + 1) - 0.5);
        let t = (along / size + self.of.bent.unwrap_or(0.3) * winds).clamp(0.0, 1.0) * (self.colors.len() - 1) as f32;
        let i = (t as usize).min(self.colors.len() - 2);
        lay(mix(self.colors[i], self.colors[i + 1], t - i as f32), 1.0);
    }

    fn bands(&self, dot: &Dot, lay: Lay) {
        let l = &self.of;
        if l.below_m.is_some_and(|h| dot.y > h) {
            return;
        }
        let across = match l.from.unwrap_or_default() {
            From::Front => dot.x,
            From::Side => dot.side,
            From::Hem => dot.hem,
        };
        if l.within_m.is_some_and(|w| across.abs() > w) {
            return;
        }
        let across = if l.both { across.abs() } else { across };
        let (c, s) = self.way;
        let (mut u, v) = ((across * c + dot.y * s) / self.size, (-across * s + dot.y * c) / self.size);
        let (px, wide) = (dot.px / self.size, l.size_m);
        if let Some((long, high)) = l.wave_m {
            let t = v / long * std::f32::consts::TAU;
            u += high * (sin(t) + 0.35 * sin(t * 0.37 + 1.7)) * 0.5;
        }
        u += l.bent.unwrap_or(0.0) * wide * 4.0 * (hills(u / wide / 9.0, v / wide / 9.0, self.k) - 0.5);
        if let Some(every) = l.every_m {
            let u = u - l.shift_m.unwrap_or(0.0);
            let n = (u / every).round();
            let half = wide * 0.5 * (1.0 - l.differs.unwrap_or(0.0).min(1.0) * dice(n as i32, 3, self.k));
            lay(self.colors[(n as i32).rem_euclid(self.colors.len() as i32) as usize], 1.0 - soft(-px, px, (u - n * every).abs() - half));
        }
        for (n, at) in l.at_m.iter().enumerate() {
            lay(self.colors[n % self.colors.len()], 1.0 - soft(-px, px, (u - at).abs() - wide * 0.5));
        }
    }

    fn cells(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (l, k, s) = (&self.of, self.k, self.of.size_m);
        let bent = l.bent.unwrap_or(0.0) * s;
        let (x, y) = (x + bent * (hills(x / s * 1.3, y / s * 1.3, k + 5) - 0.5), y + bent * (hills(x / s * 1.3, y / s * 1.3, k + 6) - 0.5));
        let (i, j, loose) = ((x / s).floor() as i32, (y / s).floor() as i32, l.loose.unwrap_or(0.8));
        let middle = |i: i32, j: i32| ((i as f32 + 0.5 + loose * (dice(i, j, k) - 0.5)) * s, (j as f32 + 0.5 + loose * (dice(i, j, k + 1) - 0.5)) * s);
        let mut near = (f32::MAX, (0.0, 0.0), (0, 0));
        for a in i - 2..=i + 2 {
            for b in j - 2..=j + 2 {
                let m = middle(a, b);
                let d = (x - m.0).powi(2) + (y - m.1).powi(2);
                if d < near.0 {
                    near = (d, m, (a, b));
                }
            }
        }
        let (_, m, (a, b)) = near;
        if dice(a, b, k + 2) > l.share {
            return;
        }
        if !self.colors.is_empty() {
            lay(tone(self.one(dice(a, b, k + 3)), 1.0 + l.differs.unwrap_or(0.0) * (dice(a, b, k + 4) - 0.5)), 1.0);
        }
        if let Some((color, half)) = self.line {
            // How far it is to the line half way to the nearest of the others.
            let mut edge = f32::MAX;
            for p in i - 2..=i + 2 {
                for q in j - 2..=j + 2 {
                    if (p, q) != (a, b) {
                        let o = middle(p, q);
                        let (dx, dy) = (o.0 - m.0, o.1 - m.1);
                        edge = edge.min((((m.0 + o.0) * 0.5 - x) * dx + ((m.1 + o.1) * 0.5 - y) * dy) / (dx * dx + dy * dy).sqrt().max(1e-9));
                    }
                }
            }
            lay(color, 1.0 - soft(-px, px, edge - half));
        }
    }

    fn points(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (k, s) = (self.k, self.of.size_m);
        let (i, j) = ((x / s).floor() as i32, (y / s).floor() as i32);
        if dice(i, j, k) > self.of.share {
            return;
        }
        let r = self.of.radius.unwrap_or(0.3) * s * (0.4 + 0.6 * dice(i, j, k + 1));
        let room = (s * 0.5 - r).max(0.0);
        let at = |c: i32, d: f32| (c as f32 + 0.5) * s + 2.0 * room * (d - 0.5);
        let d = ((x - at(i, dice(i, j, k + 2))).powi(2) + (y - at(j, dice(i, j, k + 3))).powi(2)).sqrt();
        lay(self.one(dice(i, j, k + 4)), 1.0 - soft(-px, px, d - r));
    }

    fn scales(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (k, s) = (self.k, self.of.size_m);
        let (r, row) = (s * 0.56, s * 0.5);
        let low = (y / row).floor() as i32;
        // (The lowest row that reaches here lies over those above it.)
        for j in low - 1..low + 3 {
            let aside = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
            let i = (x / s - aside).round();
            let (cx, cy) = ((i + aside) * s, j as f32 * row + r * 0.15);
            let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            if d <= r {
                let (i, down) = (i as i32, (cy + r - y) / (2.0 * r));
                let own = 1.0 + self.of.differs.unwrap_or(0.25) * (dice(i, j, k + 1) - 0.5);
                lay(tone(self.one(dice(i, j, k)), own * (1.12 - 0.38 * (down * 1.2).clamp(0.0, 1.0))), 1.0);
                if let Some((color, half)) = self.line {
                    lay(color, soft(-px, px, d - (r - half * 2.0)));
                }
                return;
            }
        }
    }

    fn leaves(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (k, s, loose) = (self.k, self.of.size_m, self.of.loose.unwrap_or(0.8));
        let (i, j) = ((x / s).floor() as i32, (y / s).floor() as i32);
        let mut here: Vec<(f32, i32, i32)> = Vec::with_capacity(9);
        for a in i - 1..=i + 1 {
            for b in j - 1..=j + 1 {
                if dice(a, b, k) <= self.of.share {
                    here.push((dice(a, b, k + 5), a, b));
                }
            }
        }
        here.sort_by(|p, q| p.0.total_cmp(&q.0));
        for (_, a, b) in here {
            let (cx, cy) = ((a as f32 + 0.5 + loose * (dice(a, b, k + 1) - 0.5)) * s, (b as f32 + 0.5 + loose * (dice(a, b, k + 2) - 0.5)) * s);
            let (t, half) = (dice(a, b, k + 3) * std::f32::consts::TAU, s * (0.5 + 0.28 * dice(a, b, k + 4)));
            let (dx, dy, c, n) = (x - cx, y - cy, cos(t), sin(t));
            let u = (dx * c + dy * n) / half;
            if u.abs() >= 1.0 {
                continue;
            }
            // Along it, and aside from its bent middle rib.
            let v = -dx * n + dy * c - half * 0.12 * u * u;
            let cover = 1.0 - soft(-px, px, v.abs() - half * 0.34 * (1.0 - u * u) * (1.0 - 0.35 * u));
            if cover <= 0.0 {
                continue;
            }
            lay(tone(self.one(dice(a, b, k + 6)), 1.0 + 0.35 * (dice(a, b, k + 7) - 0.5) + if v > 0.0 { 0.10 } else { -0.06 }), cover);
            if let Some((color, wide)) = self.line {
                let rib = v.abs() - wide * (1.6 - u);
                let side = ((u * 5.0 - v.abs() / half * 6.0).rem_euclid(1.0) - 0.5).abs() * half / 5.0 - wide * 0.6;
                lay(color, cover * 0.8 * (1.0 - soft(-px, px, rib.min(side))));
            }
        }
    }

    fn stars(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (k, s) = (self.k, self.of.size_m);
        let (i, j) = ((x / s).floor() as i32, (y / s).floor() as i32);
        // Where a square's star is, and how large.
        let star = |a: i32, b: i32| {
            let large = dice(a, b, k + 3);
            (dice(a, b, k) <= self.of.share).then(|| ((a as f32 + 0.5 + 0.7 * (dice(a, b, k + 1) - 0.5)) * s, (b as f32 + 0.5 + 0.7 * (dice(a, b, k + 2) - 0.5)) * s, s * (0.022 + 0.11 * large * large * large)))
        };
        if let Some((color, half)) = self.line {
            for a in i - 2..i + 2 {
                for b in j - 2..j + 3 {
                    let Some(p) = star(a, b) else { continue };
                    for (n, (u, v)) in [(1, 0), (0, 1), (1, 1), (1, -1)].into_iter().enumerate() {
                        let Some(q) = star(a + u, b + v).filter(|_| dice(a, b, k + 10 + n as u32) < 0.3) else { continue };
                        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                        let long = (dx * dx + dy * dy).sqrt().max(1e-9);
                        let along = ((x - p.0) * dx + (y - p.1) * dy) / long;
                        // (It stops short of both stars, as on a chart.)
                        if along > p.2 * 1.9 && along < long - q.2 * 1.9 {
                            lay(color, 1.0 - soft(-px, px, (((x - p.0) * dy - (y - p.1) * dx) / long).abs() - half));
                        }
                    }
                }
            }
        }
        for a in i - 1..=i + 1 {
            for b in j - 1..=j + 1 {
                let Some((cx, cy, r)) = star(a, b) else { continue };
                let (dx, dy) = ((x - cx).abs() / r, (y - cy).abs() / r);
                // The large ones have four points, the small ones are dots.
                let d = if r > s * 0.05 { (dx.sqrt() + dy.sqrt()).powi(2) / 1.9 - 1.25 } else { (dx * dx + dy * dy).sqrt() - 0.8 };
                lay(self.one(dice(a, b, k + 4)), 1.0 - soft(-px, px, d * r * 0.5));
            }
        }
    }

    fn brush(&self, x: f32, y: f32, px: f32, lay: Lay) {
        let (k, wide) = (self.k, self.of.size_m);
        let long = wide * self.of.long.unwrap_or(6.0);
        for pass in 0..2 {
            let (at, n) = (y + pass as f32 * wide * 0.5, pass as u32);
            let row = (at / wide).floor() as i32;
            for j in row - 1..=row + 1 {
                let u = (x + dice(j, pass, k) * long) / long;
                let i = u.floor() as i32;
                let u = u - i as f32;
                if dice(i, j, k + 1 + n) > self.of.share {
                    continue;
                }
                let middle = (j as f32 + 0.5) * wide + wide * 0.5 * (dice(i, j, k + 3 + n) - 0.5) + wide * 0.22 * sin(u * 3.0 + dice(i, j, k + 5) * 6.0);
                let v = (at - middle) / wide;
                if v.abs() > 0.62 {
                    continue;
                }
                // Each hair of it begins and ends by itself, and runs dry towards the end.
                let hair = ((v + 1.0) * 22.0) as i32;
                let (from, to) = (0.05 + 0.07 * dice(hair, i * 7 + j, k + 6), 0.97 - 0.30 * dice(hair, i * 7 + j, k + 7).powi(2));
                let edge = 0.5 + 0.07 * (hills(u * 9.0, j as f32 * 3.1 + i as f32, k + 8) - 0.5);
                let dry = hills(u * long / wide * 1.2, hair as f32 * 0.83 + (j * 31 + i * 17) as f32, k + 9);
                let least = (px / wide).max(0.03);
                let cover = soft(from, from + 0.02, u) * (1.0 - soft(to, to + 0.03, u)) * (1.0 - soft(edge - least, edge + least, v.abs())) * (1.0 - 0.9 * soft(0.45, 0.8, dry * (0.45 + 0.75 * u)));
                lay(tone(self.one(dice(i, j, k + 10)), 0.9 + 0.25 * dice(hair, i + j * 5, k + 11)), cover);
            }
        }
    }

    fn mark(&self, dot: &Dot, lay: Lay) {
        let l = &self.of;
        let Some((aside, up)) = l.place_m else { return };
        // At the side it stands on both, and reads the same way on both.
        let x = if l.from == Some(From::Side) { (dot.side - aside) * dot.x.signum() } else { dot.x - aside };
        let y = dot.y - up;
        if x.abs() > self.reach || y.abs() > self.reach || l.below_m.is_some_and(|h| dot.y > h) {
            return;
        }
        let (c, s) = self.way;
        let p = (x * c + y * s, -x * s + y * c);
        let mut d = f32::MAX;
        for &(a, b, half) in &self.lines {
            d = d.min(off(p, a, b) - half);
        }
        for shape in &self.filled {
            d = d.min(inside(p, shape));
        }
        lay(self.colors[0], 1.0 - soft(-dot.px, dot.px, d));
    }
}

/// How far a point is from a filled shape's edge, below 0 inside it.
fn inside(p: At, shape: &[At]) -> f32 {
    let (mut d, mut within) = (f32::MAX, false);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + shape.len() - 1) % shape.len()];
        d = d.min(off(p, a, b));
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            within = !within;
        }
    }
    if within { -d } else { d }
}

/// Ready to paint: its rows can be painted on several cores at once.
pub struct Painter<'a> {
    plan: &'a Plan,
    ground: Rgb,
    layers: Vec<Ready>,
    hems: Vec<f32>,
    px: usize,
}

impl<'a> Painter<'a> {
    /// For a picture `px` dots wide and high.
    pub fn new(pattern: &Pattern, worn: &Worn, plan: &'a Plan, signs: &Signs, px: usize) -> Self {
        let dyed = pattern.dyed(&worn.palette());
        let on = |l: &Layer| l.kind.on_cloth() && (l.on.is_empty() || l.on.contains(&plan.of));
        let layers: Vec<Ready> = dyed.layers.iter().enumerate().filter(|(_, l)| on(l)).map(|(n, l)| Ready::new(l, n, worn, plan, signs)).collect();
        let hems = if layers.iter().any(|l| l.of.from == Some(From::Hem)) { plan.hem(px) } else { Vec::new() };
        Self { plan, ground: light_of(&dyed.ground.color).unwrap_or([0.5; 3]), layers, hems, px }
    }

    /// Its rows `from` to `to`, counted from the top, in light (linear red, green and blue).
    pub fn rows(&self, from: usize, to: usize) -> Vec<Rgb> {
        let (plan, px) = (self.plan, self.px);
        let (dx, dy) = (plan.wide_m / px as f32, (plan.high_m - plan.low_m) / px as f32);
        let mut out = Vec::with_capacity(px * (to - from));
        for j in (from..to).map(|row| px - 1 - row) {
            let y = plan.low_m + (j as f32 + 0.5) * dy;
            let seam = plan.side(y);
            for i in 0..px {
                let x = (i as f32 + 0.5) * dx - plan.wide_m * 0.5;
                let dot = Dot { x, y, side: x.abs() - seam, hem: self.hems.get(j * px + i).copied().unwrap_or(FAR), px: dx.max(dy) * 0.6 };
                let mut c = self.ground;
                for l in &self.layers {
                    l.lay(&dot, &mut |color, cover| c = mix(c, color, (cover * l.of.amount).clamp(0.0, 1.0)));
                }
                out.push(c);
            }
        }
        out
    }
}

/// The front piece alone, cut out of the painted cloth, `px` dots high: so many dots wide, and each dot red, green, blue and how much of it is
/// cloth, as a screen's bytes. For a page that shows what there is to choose.
pub fn front(pattern: &Pattern, worn: &Worn, plan: &Plan, signs: &Signs, px: usize) -> (usize, Vec<[u8; 4]>) {
    let (low, high) = plan.front.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let half = plan.front.iter().fold(0.0_f32, |m, p| m.max(p.0.abs()));
    // (A square of it: the painter's pictures are as wide as they are high.)
    let side = (high - low).max(half * 2.0) * 1.04;
    let (middle, last) = ((high + low) * 0.5, plan.side_m.len() - 1);
    let (from, to) = (middle - side * 0.5, middle + side * 0.5);
    let crop = Plan { wide_m: side, low_m: from, high_m: to, side_m: (0..=last).map(|i| plan.side(from + side * i as f32 / last as f32)).collect(), ..plan.clone() };
    let light = Painter::new(pattern, worn, &crop, signs, px).rows(0, px);
    let dot = side / px as f32;
    let out = light.iter().enumerate().map(|(i, c)| {
        let p = (((i % px) as f32 + 0.5) * dot - side * 0.5, to - ((i / px) as f32 + 0.5) * dot);
        let cloth = 1.0 - soft(-dot * 0.5, dot * 0.5, inside(p, &plan.front));
        let [r, g, b] = c.map(|v| ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8);
        [r, g, b, (cloth * 255.0).round() as u8]
    });
    (px, out.collect())
}

/// Its color from far away.
pub fn mean(pattern: &Pattern, worn: &Worn, plan: &Plan, signs: &Signs) -> Rgb {
    let all = Painter::new(pattern, worn, plan, signs, 64).rows(0, 64);
    let sum = all.iter().fold([0.0; 3], |s: Rgb, c| std::array::from_fn(|k| s[k] + c[k]));
    sum.map(|x| x / all.len() as f32)
}

#[cfg(test)]
#[path = "cloth_tests.rs"]
mod tests;
