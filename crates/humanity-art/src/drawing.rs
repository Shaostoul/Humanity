//! WHAT A HAND DRAWS WITH CHALK OR A SPRAY CAN (2026-12-24, docs/design/surface-marks.md): suns, houses, a
//! hopscotch, a greeting; fat letters with a rim and a fade. A drawing is a list of strokes in data/art/drawings.ron, in metres, and the letters are strokes too
//! (data/art/letters.ron). Here the strokes are drawn as a hand draws them: a line wanders a little, is pressed
//! harder here than there, and a shape is colored in by rubbing to and fro. A can (`Part::can`) covers evenly, with a
//! soft edge and a mist of fine drops round it, and may fade from one color into another.
//!
//! How the chalk then catches on the high grains of a stone is the surface shader's
//! (assets/shaders/pbr/87-art.wgsl); a dot says only how much of the stone it covers there on average.

use std::collections::BTreeMap;

use humanity_core::det_math::{cos, sin};
use serde::Deserialize;

use crate::{dice, noise, Picture};

/// A place on a drawing, metres to the right of its lower left corner and up from it; or in a letter's box, 1 high.
pub type At = (f32, f32);

/// One line of a drawing or a letter.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Stroke {
    /// Straight from point to point.
    Line(Vec<At>),
    /// One smooth line through the points. A point that is there twice is a corner.
    Curve(Vec<At>),
    /// Round a middle: how far out it goes to the side and up, and from where to where, in whole turns to the left
    /// from the right-hand side (0 to 1 is once round).
    Round(At, At, (f32, f32)),
    /// Words: their lower left corner, and how tall.
    Words(String, At, f32),
    /// A line of writing too small to read, as on a note seen from across the street: its lower left corner, how long it is
    /// and how tall.
    Scribble(At, f32, f32),
}

/// A part of a drawing: a stroke, and how it is drawn.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub draw: Stroke,
    /// One of the file's `colors`.
    pub color: String,
    #[serde(default = "firm")]
    pub press: f32,
    #[serde(default = "a_stick")]
    pub wide_m: f32,
    /// With a spray can instead of a stick of chalk. What it fills, it fills evenly.
    #[serde(default)]
    pub can: bool,
    /// With a pen or a printer's ink: even, and with a sharp edge. What it fills, it fills evenly.
    #[serde(default)]
    pub pen: bool,
    /// The can's or the pen's other color: it fades from `color` at the foot of what is drawn to this one at its top.
    #[serde(default)]
    pub fade: Option<String>,
    /// Colored in instead of drawn round: rubbed to and fro, this many degrees from level.
    #[serde(default)]
    pub filled: Option<f32>,
    /// Drawn over once more.
    #[serde(default)]
    pub twice: bool,
    /// Again and again round a middle, so many in all.
    #[serde(default)]
    pub around: Option<(At, u32)>,
    /// And once more mirrored, left for right, about an upright line this far from the left edge.
    #[serde(default)]
    pub mirrored: Option<f32>,
}

fn firm() -> f32 {
    0.85
}

fn a_stick() -> f32 {
    0.018
}

/// One drawing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub id: String,
    /// What it is drawn with: a row of data/marks/kinds.ron.
    #[serde(default = "chalk")]
    pub kind: String,
    pub size_m: At,
    /// How fine its picture is, when not as fine as the file's.
    #[serde(default)]
    pub dot_m: Option<f32>,
    /// The color of the sheet it is drawn on. None: on the ground itself.
    #[serde(default)]
    pub sheet: Option<String>,
    /// Whether it may be laid the other way round, left for right. Not when there are words in it.
    #[serde(default = "yes")]
    pub may_mirror: bool,
    pub parts: Vec<Part>,
}

fn yes() -> bool {
    true
}

fn chalk() -> String {
    "chalk".into()
}

/// data/art/drawings.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawings {
    pub dot_m: f32,
    pub colors: BTreeMap<String, [f32; 3]>,
    pub drawings: Vec<Drawing>,
}

/// data/art/letters.ron: how wide each letter is, and its strokes, in a box 1 high.
pub type Letters = BTreeMap<char, (f32, Vec<Stroke>)>;

/// The letters a file holds, or what is wrong with it.
pub fn letters(text: &str) -> Result<Letters, String> {
    let all: Letters = ron::from_str(text).map_err(|e| e.to_string())?;
    for (c, (wide, strokes)) in &all {
        if !(0.05..=2.0).contains(wide) || strokes.iter().any(|s| matches!(s, Stroke::Words(..)) || !s.is_fine()) {
            return Err(format!("the letter {c}: it is 0.05 to 2 wide, and drawn with Line, Curve and Round"));
        }
    }
    Ok(all)
}

/// How long a Line or a Curve may be, in points, and how many parts a drawing may have.
const MOST: usize = 400;

impl Stroke {
    fn is_fine(&self) -> bool {
        let near = |p: &At| p.0.abs() <= 10.0 && p.1.abs() <= 10.0;
        match self {
            Self::Line(p) | Self::Curve(p) => (2..=MOST).contains(&p.len()) && p.iter().all(near),
            Self::Round(at, out, (from, to)) => near(at) && near(out) && from.abs() <= 4.0 && to.abs() <= 4.0 && from != to,
            Self::Words(text, at, tall) => !text.is_empty() && text.chars().count() <= 40 && near(at) && *tall > 0.0 && *tall <= 2.0,
            Self::Scribble(at, long, tall) => near(at) && (0.005..=0.5).contains(tall) && *long > 0.0 && *long <= 10.0,
        }
    }

    /// Its lines, each a row of points and whether it is smooth.
    pub(crate) fn lines(&self, letters: &Letters) -> Vec<(Vec<At>, bool)> {
        match self {
            Self::Line(p) => p.windows(2).map(|w| (w.to_vec(), false)).collect(),
            Self::Curve(p) => vec![(p.clone(), true)],
            Self::Round((x, y), (a, b), (from, to)) => {
                let n = (((to - from).abs() * 28.0).ceil() as usize).max(4);
                let at = |i: usize| (from + (to - from) * i as f32 / n as f32) * std::f32::consts::TAU;
                vec![((0..=n).map(|i| (x + a * cos(at(i)), y + b * sin(at(i)))).collect(), true)]
            }
            Self::Words(text, (x, y), tall) => {
                let mut on = *x;
                let mut out = Vec::new();
                for c in text.chars() {
                    let Some((wide, strokes)) = letters.get(&c) else { continue };
                    for (p, smooth) in strokes.iter().flat_map(|s| s.lines(letters)) {
                        out.push((p.iter().map(|(u, v)| (on + u * tall, y + v * tall)).collect(), smooth));
                    }
                    on += (wide + 0.16) * tall;
                }
                out
            }
            Self::Scribble((x, y), long, tall) => {
                let seed = (x * 977.0 + y * 3571.0).round() as i32 * 64;
                let mut out = Vec::new();
                let mut on = 0.0;
                for word in 0.. {
                    let die = |i: i32| dice(seed + 32 * word + i, 91);
                    // Two to nine letters, each a stroke up and one down, now and then a tall one.
                    let n = 4 + (die(0) * 14.0) as i32;
                    let step = 0.30 * tall;
                    if on + n as f32 * step > *long {
                        break;
                    }
                    let up = |i: i32| if i % 2 == 0 { 0.08 * die(i + 1) } else if die(i + 1) > 0.8 { 1.0 } else { 0.42 + 0.14 * die(i + 1) };
                    out.push(((0..=n).map(|i| (x + on + i as f32 * step, y + up(i) * tall)).collect(), true));
                    on += n as f32 * step + 0.55 * tall;
                }
                out
            }
        }
    }
}

impl Drawings {
    /// What a file holds, or what is wrong with it; `letters` are what its words are written with.
    pub fn parse(text: &str, letters: &Letters) -> Result<Self, String> {
        let all: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if all.drawings.iter().filter_map(|d| d.dot_m).chain([all.dot_m]).any(|d| !(0.002..=0.05).contains(&d)) || all.colors.values().flatten().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("dot_m goes from 0.002 to 0.05, and a color's numbers from 0 to 1".into());
        }
        for (i, d) in all.drawings.iter().enumerate() {
            let wrong = |what: &str| Err(format!("{}: {what}", d.id));
            if all.drawings[..i].iter().any(|o| o.id == d.id) {
                return wrong("it is there twice");
            }
            if !(0.05..=8.0).contains(&d.size_m.0) || !(0.05..=8.0).contains(&d.size_m.1) || d.parts.len() > MOST {
                return wrong("size_m goes from 0.05 to 8, and there are up to 400 parts");
            }
            for p in &d.parts {
                if let Some(c) = [Some(&p.color), p.fade.as_ref(), d.sheet.as_ref()].into_iter().flatten().find(|c| !all.colors.contains_key(*c)) {
                    return wrong(&format!("no color is called {c}"));
                }
                if p.fade.is_some() && !p.can && !p.pen {
                    return wrong("only a can or a pen fades from one color into another: say can: true or pen: true");
                }
                let middle = p.around.is_none_or(|(at, n)| (1..=60).contains(&n) && at.0.abs() <= 10.0 && at.1.abs() <= 10.0);
                if !p.draw.is_fine() || !(0.0..=1.0).contains(&p.press) || !(0.004..=0.6).contains(&p.wide_m) || !middle {
                    return wrong("a stroke has 2 to 400 points, press goes from 0 to 1, wide_m from 0.004 to 0.6, and around from 1 to 60");
                }
                if let Stroke::Words(text, ..) = &p.draw {
                    if let Some(c) = text.chars().find(|c| !letters.contains_key(c)) {
                        return wrong(&format!("there is no letter {c} in letters.ron"));
                    }
                    if d.may_mirror || p.mirrored.is_some() {
                        return wrong("words cannot be mirrored: say may_mirror: false");
                    }
                }
            }
        }
        Ok(all)
    }

    /// Every drawing's picture, in the file's order.
    pub fn draw(&self, letters: &Letters) -> Vec<Picture> {
        self.drawings.iter().map(|d| self.one(d, letters)).collect()
    }

    /// The picture of one drawing in these colors.
    pub fn one(&self, d: &Drawing, letters: &Letters) -> Picture {
        let mut hand = Hand { on: Picture::empty(d.size_m, d.dot_m.unwrap_or(self.dot_m)), strokes: 0 };
        if let Some([r, g, b]) = d.sheet.as_ref().and_then(|c| self.colors.get(c)) {
            hand.on.dots.fill([*r, *g, *b, 1.0]);
        }
        for p in &d.parts {
            let of = |c: &String| self.colors.get(c).copied().unwrap_or([1.0; 3]);
            let (color, top) = (of(&p.color), of(p.fade.as_ref().unwrap_or(&p.color)));
            let lines = p.draw.lines(letters);
            let ((mx, my), n) = p.around.unwrap_or(((0.0, 0.0), 1));
            for k in 0..n {
                let turn = k as f32 / n as f32 * std::f32::consts::TAU;
                let (c, s) = (cos(turn), sin(turn));
                let turned = |(x, y): At| (mx + (x - mx) * c - (y - my) * s, my + (x - mx) * s + (y - my) * c);
                for flip in [None, p.mirrored].into_iter().take(1 + usize::from(p.mirrored.is_some())) {
                    let at = |q: &At| {
                        let (x, y) = turned(*q);
                        (flip.map_or(x, |m| 2.0 * m - x), y)
                    };
                    let these: Vec<(Vec<At>, bool)> = lines.iter().map(|(l, smooth)| (l.iter().map(at).collect(), *smooth)).collect();
                    for _ in 0..1 + usize::from(p.twice) {
                        if p.can || p.pen {
                            hand.sprays(&these, p, (color, top));
                        } else {
                            hand.draws(&these, p, color);
                        }
                    }
                }
            }
        }
        hand.on
    }
}

/// The hand that draws, and how many strokes it has made: no two wander alike.
struct Hand {
    on: Picture,
    strokes: u32,
}

/// A smooth line through `p`, `n` steps between each two (Catmull and Rom, 1974).
fn smooth(p: &[At], n: usize) -> Vec<At> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = Vec::with_capacity(p.len() * n);
    for i in 0..p.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        // A corner, a point that is there twice, is the end of one line and the beginning of the next.
        if b == c {
            continue;
        }
        for k in 0..n {
            let t = k as f32 / n as f32;
            let on = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
            out.push((on(a.0, b.0, c.0, d.0), on(a.1, b.1, c.1, d.1)));
        }
    }
    out.push(at(p.len() as isize - 1));
    out
}

impl Hand {
    fn draws(&mut self, lines: &[(Vec<At>, bool)], p: &Part, color: [f32; 3]) {
        if let Some(turn) = p.filled {
            let shape: Vec<At> = lines.iter().flat_map(|(l, s)| if *s { smooth(l, 5) } else { l.clone() }).collect();
            let rubbed = self.rubbing(&shape, turn.to_radians(), p.wide_m);
            return self.lays(&rubbed, p.wide_m, p.press, color);
        }
        for (l, s) in lines {
            let line = self.wanders(l, *s);
            self.lays(&[line], p.wide_m, p.press, color);
        }
    }

    /// Paint from a can, or a pen's ink, along these lines, or over all of the shape they go round.
    fn sprays(&mut self, lines: &[(Vec<At>, bool)], p: &Part, (foot, top): ([f32; 3], [f32; 3])) {
        self.strokes += 1;
        let (k, r) = (self.strokes * 4, p.wide_m / 2.0);
        let lines: Vec<Vec<At>> = lines.iter().map(|(l, s)| if *s { smooth(l, 8) } else { l.clone() }).collect();
        let shape: Vec<At> = lines.iter().flatten().copied().collect();
        let filled = p.filled.is_some();
        // Its edge is as soft as the can is far away, and some of the mist goes wide.
        let (soft, mist) = if p.pen { (1.4 * self.on.dot_m, 1.0e-4) } else { (0.006 + 0.05 * r, 0.02 + 0.35 * r) };
        let Some((from, wide, near)) = self.nearest(&lines, r + mist.max(soft)) else { return };
        let (lo, hi) = shape.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.1), hi.max(q.1)));
        let pic = &mut self.on;
        let mut edges = Vec::new();
        for (i, (d, _)) in near.into_iter().enumerate() {
            let (x, y) = (from.0 + i % wide, from.1 + i / wide);
            let at = ((x as f32 + 0.5) * pic.dot_m, (y as f32 + 0.5) * pic.dot_m);
            if filled && i % wide == 0 {
                edges = crossed(&shape, at.1);
            }
            // Inside, a line out to the right cuts the edge an odd number of times.
            let past = if filled && edges.iter().filter(|e| at.0 < **e).count() % 2 == 1 { -d.max(r) } else { d - r };
            let mut lies = (0.5 - past / soft).clamp(0.0, 1.0);
            lies = lies * lies * (3.0 - 2.0 * lies);
            // The mist's drops: fewer the farther out.
            let thin = (1.0 - past.max(0.0) / mist).clamp(0.0, 1.0);
            if !p.pen && dice((y * pic.wide + x) as i32, k) < 0.22 * thin * thin * thin {
                lies = lies.max(0.55 * thin);
            }
            // The hand that holds the can goes up and down by 6 cm, so a large fade has no bands in it.
            let t = ((at.1 - lo + 0.06 * (noise(at.0 * 7.0, k + 1) - 0.5)) / (hi - lo).max(1.0e-3)).clamp(0.0, 1.0);
            let color = std::array::from_fn(|c| foot[c] + (top[c] - foot[c]) * t * t * (3.0 - 2.0 * t));
            cover(&mut pic.dots[y * pic.wide + x], color, p.press.max(0.0) * lies * if p.pen { 1.0 } else { 0.98 });
        }
    }

    /// A line as a hand draws it: up to 4 mm beside where it should be, less on a small one.
    fn wanders(&mut self, l: &[At], is_smooth: bool) -> Vec<At> {
        self.strokes += 1;
        let k = self.strokes * 4;
        let (a, b) = (l[0], l[l.len() - 1]);
        let line = if is_smooth {
            smooth(l, 5)
        } else {
            let n = ((far(b.0 - a.0, b.1 - a.1) / 0.03).round() as usize).max(2);
            (0..=n).map(|i| i as f32 / n as f32).map(|t| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)).collect()
        };
        let across = line.iter().map(|q| far(q.0 - a.0, q.1 - a.1)).fold(0.0, f32::max);
        let by = 2.0 * (0.05 * across).min(0.004);
        let off = |i: usize, k: u32| (noise(i as f32 * 0.31, k) - 0.5) * by;
        line.iter().enumerate().map(|(i, q)| (q.0 + off(i, k), q.1 + off(i, k + 1))).collect()
    }

    /// The strokes that color a shape in, `turn` from level.
    fn rubbing(&mut self, shape: &[At], turn: f32, wide_m: f32) -> Vec<Vec<At>> {
        self.strokes += 1;
        let k = self.strokes * 4;
        let (c, s) = (cos(turn), sin(turn));
        let q: Vec<At> = shape.iter().map(|(x, y)| (x * c + y * s, y * c - x * s)).collect();
        let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
        let gap = wide_m * 0.92;
        let mut out = Vec::new();
        for n in 0..((hi - lo) / gap).floor() as i32 {
            let v = lo + (n as f32 + 0.3 + 0.4 * dice(n, k)) * gap;
            // Where that line cuts the shape's edge: in and out in turn.
            let mut cuts: Vec<f32> = (0..q.len()).map(|i| (q[i], q[(i + 1) % q.len()])).filter(|(a, b)| (a.1 > v) != (b.1 > v)).map(|(a, b)| a.0 + (v - a.1) / (b.1 - a.1) * (b.0 - a.0)).collect();
            cuts.sort_by(f32::total_cmp);
            for (j, cut) in cuts.chunks_exact(2).enumerate() {
                // The hand stops short of the edge, now more and now less.
                let short = |k: u32| 0.4 * wide_m + 0.008 * dice(n * 8 + j as i32, k);
                let (from, to) = (cut[0] + short(k + 1), cut[1] - short(k + 2));
                if to > from {
                    let slant = (dice(n, k + 3) - 0.5) * 0.5 * gap;
                    out.push([(from, v - slant), (to, v + slant)].map(|(x, y)| (x * c - y * s, x * s + y * c)).to_vec());
                }
            }
        }
        out
    }

    /// Chalk along these lines, all of them one layer: where two of them pass over a dot the nearer one counts.
    fn lays(&mut self, lines: &[Vec<At>], wide_m: f32, press: f32, color: [f32; 3]) {
        self.strokes += 1;
        let (r, dot, k) = (wide_m / 2.0, self.on.dot_m, self.strokes * 4);
        let Some((from, wide, near)) = self.nearest(lines, r + dot) else { return };
        for (i, (d, along)) in near.into_iter().enumerate() {
            let edge = ((r - d) / dot + 0.5).clamp(0.0, 1.0);
            if edge <= 0.0 {
                continue;
            }
            // Pressed harder here than there, and thinner toward the sides.
            let side = (d / r).min(1.0);
            let hard = press * (0.78 + 0.34 * noise(along * 9.0, k)) * (0.92 + 0.16 * noise(along * 47.0, k + 1)) * (1.0 - 0.25 * side * side);
            let at = (from.1 + i / wide) * self.on.wide + from.0 + i % wide;
            cover(&mut self.on.dots[at], color, (hard * edge).clamp(0.0, 0.97));
        }
    }

    /// The dots within `reach` of these lines, as a part of the picture: its first dot, how many dots wide it is, and for each dot
    /// how far the nearest line is and how far along them all that is. None when that part is off the picture.
    fn nearest(&self, lines: &[Vec<At>], reach: f32) -> Option<((usize, usize), usize, Vec<(f32, f32)>)> {
        let (pic, dot) = (&self.on, self.on.dot_m);
        // The part of the picture they lie in, in dots.
        let ends = lines.iter().flatten().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
        let first = |m: f32| ((m - reach) / dot).floor().max(0.0) as usize;
        let last = |m: f32, n: usize| (((m + reach) / dot).ceil().max(0.0) as usize).min(n);
        let (x0, y0, x1, y1) = (first(ends[0]), first(ends[1]), last(ends[2], pic.wide), last(ends[3], pic.high));
        if lines.is_empty() || x0 >= x1 || y0 >= y1 {
            return None;
        }
        let wide = x1 - x0;
        let mut near = vec![(f32::MAX, 0.0f32); wide * (y1 - y0)];
        let mut run = 0.0;
        for w in lines.iter().flat_map(|l| l.windows(2)) {
            let ((ax, ay), (bx, by)) = (w[0], w[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let long = far(dx, dy);
            for y in first(ay.min(by)).max(y0)..last(ay.max(by), y1) {
                for x in first(ax.min(bx)).max(x0)..last(ax.max(bx), x1) {
                    let (px, py) = ((x as f32 + 0.5) * dot - ax, (y as f32 + 0.5) * dot - ay);
                    let t = ((px * dx + py * dy) / (long * long).max(1.0e-12)).clamp(0.0, 1.0);
                    let d = far(px - t * dx, py - t * dy);
                    let at = &mut near[(y - y0) * wide + x - x0];
                    if d < at.0 {
                        *at = (d, run + t * long);
                    }
                }
            }
            run += long;
        }
        Some(((x0, y0), wide, near))
    }
}

/// `lies` of a dot covered with `color`, over what was there.
fn cover(was: &mut [f32; 4], color: [f32; 3], lies: f32) {
    if lies <= 0.0 {
        return;
    }
    let all = was[3] + lies - was[3] * lies;
    for c in 0..3 {
        was[c] = (was[c] * was[3] * (1.0 - lies) + color[c] * lies) / all.max(1.0e-6);
    }
    was[3] = all;
}

/// Where a level line `y` up crosses the edge of a shape.
fn crossed(shape: &[At], y: f32) -> Vec<f32> {
    let edge = |i: usize| (shape[i], shape[(i + 1) % shape.len()]);
    (0..shape.len()).map(edge).filter(|(a, b)| (a.1 > y) != (b.1 > y)).map(|(a, b)| a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0)).collect()
}

/// How long a step is.
fn far(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

#[cfg(test)]
#[path = "drawing_tests.rs"]
mod tests;
