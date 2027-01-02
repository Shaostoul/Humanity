//! THE PAPERS ON THE NOTICE BOARDS (2027-01-01, docs/design/surface-marks.md, "Papers on the notice boards"): which paper of
//! data/art/papers.ron hangs where (data/art/boards.ron), all of them side by side in one picture, and the sheets and pins as a mesh.
//! Nothing here knows a board's place: the engine hangs a set on each of a board's faces (src/engine/board_papers.rs).

use serde::Deserialize;

use crate::drawing::{At, Drawing, Drawings, Part, Stroke};
use crate::{dice, Picture};

/// The paper that is no row of papers.ron: the streets round the board, worked out where it stands.
pub const MAP: &str = "map";

/// How far a sheet lies off the cork, and each one over another off that one, metres.
const OFF_M: f32 = 0.0015;
const OVER_M: f32 = 0.0035;
/// Into how many pieces a sheet is bent, across and down.
const BENT: (usize, usize) = (4, 6);

/// data/art/boards.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boards {
    /// The machine of data/machines/catalog.ron they hang on, and its cork's middle: how high over its foot and how far before its middle, metres.
    pub machine: String,
    pub cork_m: At,
    /// How large a paper hangs, as a part of how large it is drawn.
    pub scale: f32,
    /// How wide and how high a board's cork is, metres.
    pub face_m: At,
    /// How far off the papers are still drawn, metres.
    pub seen_m: f32,
    /// How far the foot of a sheet comes off the cork, metres.
    pub lifts_m: f32,
    /// How large the head of a pin is, metres across.
    pub pin_m: f32,
    pub map: Streets,
    pub sets: Vec<Vec<Hung>>,
}

/// One paper on a board.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hung {
    pub paper: String,
    /// Its middle, from the cork's lower left corner, metres.
    pub at: At,
    /// Degrees to the left from upright.
    #[serde(default)]
    pub turn: f32,
    #[serde(default = "one")]
    pub size: f32,
    /// The color of its pin, of papers.ron. One in the middle above, or with `two` one in each upper corner.
    pub pin: String,
    #[serde(default)]
    pub two: bool,
}

fn one() -> f32 {
    1.0
}

/// How the map of the streets is drawn, its colors those of papers.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Streets {
    /// The sheet, as large as it is drawn, and how many metres of the ship lie in one of its own.
    pub size_m: At,
    pub one_to: f32,
    pub sheet: String,
    /// The plots by the letter they have on the ship's own map (crates/humanity-ship/src/home_cells.rs), and what a house is drawn with.
    pub plots: Vec<(String, String)>,
    pub other: String,
    pub house: String,
    pub tree: String,
    /// The dot where the board stands, and how large it is.
    pub here: (String, f32),
}

/// What lies round a board: how far it is to the right and up of it on the ship's floor, how wide and how high, metres, and its letter.
pub type Plot = (At, At, char);

/// A corner of a mesh: where, which way it looks, and where in the picture, from its upper left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    pub at: [f32; 3],
    pub out: [f32; 3],
    pub uv: [f32; 2],
}

/// Sheets and pins in front of a cork whose middle is at zero, x to the right, y up and z out of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
}

/// All the papers side by side in one picture, and where each of them is in it: from, and how wide and high, as parts of it, from its
/// upper left. After the papers a spot for each color, for the pins.
#[derive(Debug, Clone, PartialEq)]
pub struct Together {
    pub picture: Picture,
    pub papers: Vec<(At, At)>,
    pub colors: Vec<(String, At)>,
}

impl Boards {
    /// What a file holds, or what is wrong with it.
    pub fn parse(text: &str, papers: &Drawings) -> Result<Self, String> {
        let all: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let (w, h) = all.face_m;
        if !(0.05..=1.0).contains(&all.scale) || !(0.3..=4.0).contains(&w) || !(0.3..=4.0).contains(&h) || !(0.0..=0.03).contains(&all.lifts_m) || !(0.002..=0.03).contains(&all.pin_m) {
            return Err("scale goes from 0.05 to 1, face_m from 0.3 to 4, lifts_m from 0 to 0.03 and pin_m from 0.002 to 0.03".into());
        }
        if !(100.0..=20_000.0).contains(&all.map.one_to) || !(1.0..=200.0).contains(&all.seen_m) || all.sets.is_empty() {
            return Err("one_to goes from 100 to 20000, seen_m from 1 to 200, and there is at least one set".into());
        }
        let m = &all.map;
        let named = m.plots.iter().map(|(_, c)| c).chain([&m.sheet, &m.other, &m.house, &m.tree, &m.here.0]).chain(all.sets.iter().flatten().map(|p| &p.pin));
        if let Some(c) = named.into_iter().find(|c| !papers.colors.contains_key(*c)) {
            return Err(format!("papers.ron has no color called {c}"));
        }
        for (n, set) in all.sets.iter().enumerate() {
            let wrong = |p: &Hung, what: &str| Err(format!("set {}, {}: {what}", n + 1, p.paper));
            for (i, p) in set.iter().enumerate() {
                if p.paper != MAP && !papers.drawings.iter().any(|d| d.id == p.paper) {
                    return wrong(p, "papers.ron has no such paper");
                }
                if set[..i].iter().any(|o| o.paper == p.paper) {
                    return wrong(p, "it hangs there twice");
                }
                if !(0.3..=3.0).contains(&p.size) || p.turn.abs() > 30.0 {
                    return wrong(p, "size goes from 0.3 to 3, and turn up to 30 degrees either way");
                }
                if all.sheet(p, papers).iter().any(|(x, y)| !(0.0..=w).contains(x) || !(0.0..=h).contains(y)) {
                    return wrong(p, "it hangs over the edge of the cork");
                }
            }
        }
        Ok(all)
    }

    /// How large it hangs, metres.
    fn size(&self, p: &Hung, papers: &Drawings) -> At {
        let (w, h) = if p.paper == MAP { self.map.size_m } else { papers.drawings.iter().find(|d| d.id == p.paper).map_or((0.1, 0.1), |d| d.size_m) };
        (w * self.scale * p.size, h * self.scale * p.size)
    }

    /// Its corners on the cork, once round from the lower left.
    fn sheet(&self, p: &Hung, papers: &Drawings) -> [At; 4] {
        let (w, h) = self.size(p, papers);
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y)| p.on(x * w, y * h))
    }

    /// A set as a mesh, its papers looked up in `all`, and its map, if it has one, as a mesh of its own over the whole of a picture.
    pub fn mesh(&self, set: &[Hung], papers: &Drawings, all: &Together) -> (Mesh, Option<Mesh>) {
        let (mut sheets, mut map) = (Mesh::default(), None);
        let shapes: Vec<[At; 4]> = set.iter().map(|p| self.sheet(p, papers)).collect();
        // How many lie under each of them, one on the other.
        let mut lies: Vec<usize> = Vec::new();
        for (i, s) in shapes.iter().enumerate() {
            lies.push((0..i).filter(|k| over(&shapes[*k], s)).map(|k| lies[k] + 1).max().unwrap_or(0));
        }
        for (i, p) in set.iter().enumerate() {
            let off = OFF_M + OVER_M * lies[i] as f32;
            // One that lies under another is held down by it.
            let held = shapes[i + 1..].iter().any(|s| over(&shapes[i], s));
            let lifts = if held { (0.3 * self.lifts_m).min(0.5 * OVER_M) } else { self.lifts_m * (0.55 + 0.9 * dice(i as i32, p.paper.len() as u32)) };
            let size = self.size(p, papers);
            if p.paper == MAP {
                bend(map.get_or_insert_with(Mesh::default), p, size, off, lifts, ((0.0, 0.0), (1.0, 1.0)));
            } else if let Some(k) = papers.drawings.iter().position(|d| d.id == p.paper) {
                bend(&mut sheets, p, size, off, lifts, all.papers[k]);
            }
            if let Some((_, uv)) = all.colors.iter().find(|(c, _)| *c == p.pin) {
                let high = 0.5 * size.1 - 1.6 * self.pin_m;
                let side = 0.5 * size.0 - 1.6 * self.pin_m;
                for x in if p.two { [Some(-side), Some(side)] } else { [Some(0.0), None] }.into_iter().flatten() {
                    sheets.pin(p.on(x, high), off, 0.5 * self.pin_m, *uv);
                }
            }
        }
        // From the cork's corner to its middle.
        for c in sheets.corners.iter_mut().chain(map.iter_mut().flat_map(|m| &mut m.corners)) {
            c.at[0] -= 0.5 * self.face_m.0;
            c.at[1] -= 0.5 * self.face_m.1;
        }
        (sheets, map)
    }

    /// The streets round a board that stands in their middle, as a drawing like the others.
    pub fn streets(&self, plots: &[Plot]) -> Drawing {
        let m = &self.map;
        let (w, h) = m.size_m;
        let part = |draw: Stroke, color: &str, filled: bool, wide_m: f32| Part { draw, color: color.to_string(), press: 1.0, wide_m, can: false, pen: true, fade: None, filled: filled.then_some(0.0), twice: false, around: None, mirrored: None };
        let mut parts = Vec::new();
        for (n, ((x, y), (wide, high), letter)) in plots.iter().enumerate() {
            let (a, b) = (0.5 * wide / m.one_to, 0.5 * high / m.one_to);
            let (x, y) = (0.5 * w + x / m.one_to, 0.5 * h + y / m.one_to);
            if x + a < 0.0 || y + b < 0.0 || x - a > w || y - b > h {
                continue;
            }
            let corners = |a: f32, b: f32| Stroke::Line(vec![(x - a, y - b), (x + a, y - b), (x + a, y + b), (x - a, y + b), (x - a, y - b)]);
            let color = m.plots.iter().find(|(l, _)| l.contains(*letter)).map_or(&m.other, |(_, c)| c);
            // Round at its corners, for the pen is.
            let pen = 0.5 * a.min(b);
            parts.push(part(corners(a - 0.5 * pen, b - 0.5 * pen), color, true, pen));
            let die = |k: u32| dice(n as i32, 40 + k);
            let tree = |k: u32, r: f32| part(Stroke::Round((x + a * (1.4 * die(k) - 0.7), y + b * (1.4 * die(k + 1) - 0.7)), (r, r), (0.0, 1.0)), &m.tree, true, 0.004);
            if "htxgn".contains(*letter) {
                let (u, v) = (0.42 * a, 0.42 * b);
                let (dx, dy) = ((die(0) - 0.5) * 0.5 * a, (die(1) - 0.5) * 0.5 * b);
                parts.push(part(Stroke::Line(vec![(x + dx - u, y + dy - v), (x + dx + u, y + dy - v), (x + dx + u, y + dy + v), (x + dx - u, y + dy + v), (x + dx - u, y + dy - v)]), &m.house, true, 0.004));
            } else if *letter == 'p' {
                parts.extend((0..4).map(|k| tree(2 * k, 0.16 * a.min(b) * (1.0 + 0.5 * die(20 + k)))));
            }
        }
        let (here, r) = (m.here.0.as_str(), m.here.1);
        let dot = |r: f32, color: &str| part(Stroke::Round((0.5 * w, 0.5 * h), (r, r), (0.0, 1.0)), color, true, 0.004);
        parts.extend([dot(r, &m.sheet), dot(0.72 * r, here), dot(0.28 * r, &m.sheet)]);
        Drawing { id: MAP.into(), kind: "pen".into(), size_m: m.size_m, dot_m: None, sheet: Some(m.sheet.clone()), may_mirror: false, parts }
    }
}

impl Hung {
    /// Where a place on it, metres from its middle, is on the cork.
    fn on(&self, x: f32, y: f32) -> At {
        let (c, s) = (humanity_core::det_math::cos(self.turn.to_radians()), humanity_core::det_math::sin(self.turn.to_radians()));
        (self.at.0 + x * c - y * s, self.at.1 + x * s + y * c)
    }
}

/// Whether two such sheets lie over each other: no line goes between them along an edge of either.
fn over(a: &[At; 4], b: &[At; 4]) -> bool {
    let apart = |p: &[At; 4], q: &[At; 4]| {
        (0..4).any(|i| {
            let (from, to) = (p[i], p[(i + 1) % 4]);
            q.iter().all(|c| (to.0 - from.0) * (c.1 - from.1) - (to.1 - from.1) * (c.0 - from.0) <= 0.0)
        })
    };
    !apart(a, b) && !apart(b, a)
}

/// One sheet, held above and coming off the cork toward its foot, its corners most.
fn bend(mesh: &mut Mesh, p: &Hung, (w, h): At, off: f32, lifts: f32, ((u0, v0), (du, dv)): (At, At)) {
    let (across, down) = BENT;
    let first = mesh.corners.len() as u32;
    // Now one corner more and now the other.
    let side = 0.5 * (dice((p.at.0 * 1000.0) as i32, 7) - 0.5);
    let high = |x: f32, t: f32| lifts * t * t * (0.25 + 0.75 * x * x * (1.0 + side * x));
    let (c, s) = (humanity_core::det_math::cos(p.turn.to_radians()), humanity_core::det_math::sin(p.turn.to_radians()));
    for j in 0..=down {
        for i in 0..=across {
            let (u, t) = (i as f32 / across as f32, j as f32 / down as f32);
            let (x, d) = (2.0 * u - 1.0, 0.01);
            // How steep it is to the right and upward.
            let right = (high(x + d, t) - high(x - d, t)) / (d * w);
            let up = -(high(x, t + d) - high(x, t - d)) / (2.0 * d * h);
            let (nx, ny) = (-right, -up);
            let long = (nx * nx + ny * ny + 1.0).sqrt();
            let at = p.on((u - 0.5) * w, (0.5 - t) * h);
            mesh.corners.push(Corner { at: [at.0, at.1, off + high(x, t)], out: [(nx * c - ny * s) / long, (nx * s + ny * c) / long, 1.0 / long], uv: [u0 + u * du, v0 + t * dv] });
        }
    }
    let wide = across as u32 + 1;
    for j in 0..down as u32 {
        for i in 0..across as u32 {
            let k = first + j * wide + i;
            mesh.triangles.extend([k, k + wide, k + wide + 1, k, k + wide + 1, k + 1]);
        }
    }
}

impl Mesh {
    /// The head of a pin at `at`, `r` across its half: a low dome with its rim on the sheet.
    fn pin(&mut self, (x, y): At, off: f32, r: f32, (u, v): At) {
        const ROUND: u32 = 10;
        let first = self.corners.len() as u32;
        for (out, high, up) in [(1.0, 0.0, 0.25), (0.96, 0.45, 0.45), (0.62, 0.80, 0.85)] {
            for k in 0..ROUND {
                let turn = k as f32 / ROUND as f32 * std::f32::consts::TAU;
                let (c, s) = (humanity_core::det_math::cos(turn), humanity_core::det_math::sin(turn));
                let side = (1.0f32 - up * up).sqrt();
                self.corners.push(Corner { at: [x + out * r * c, y + out * r * s, off + high * r], out: [side * c, side * s, up], uv: [u, v] });
            }
        }
        self.corners.push(Corner { at: [x, y, off + 0.92 * r], out: [0.0, 0.0, 1.0], uv: [u, v] });
        for ring in 0..2 {
            for k in 0..ROUND {
                let (a, b) = (first + ring * ROUND + k, first + ring * ROUND + (k + 1) % ROUND);
                self.triangles.extend([a, b, b + ROUND, a, b + ROUND, a + ROUND]);
            }
        }
        let (rim, top) = (first + 2 * ROUND, first + 3 * ROUND);
        self.triangles.extend((0..ROUND).flat_map(|k| [rim + k, rim + (k + 1) % ROUND, top]));
    }
}

/// Every one of these pictures in one, each with a rim of its own edge round it so that nothing of a neighbour shows in the smaller
/// copies, in rows as the tallest come first; then a spot of each of these colors.
pub fn together(papers: &[Picture], colors: &Drawings) -> Together {
    const RIM: usize = 8;
    const SPOT: usize = 24;
    let dot_m = papers.first().map_or(0.0024, |p| p.dot_m);
    let mut order: Vec<usize> = (0..papers.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(papers[*i].high), *i));
    // As wide as makes it about square, in whole eighths.
    let all: usize = papers.iter().map(|p| (p.wide + 2 * RIM) * (p.high + 2 * RIM)).sum();
    let widest = papers.iter().map(|p| p.wide + 2 * RIM).max().unwrap_or(SPOT);
    let wide = (((all as f32 * 1.15).sqrt() as usize).max(widest)).next_multiple_of(8);
    let mut from = vec![(0usize, 0usize); papers.len()];
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in order {
        let (w, h) = (papers[i].wide + 2 * RIM, papers[i].high + 2 * RIM);
        if x + w > wide {
            (x, y, row) = (0, y + row, 0);
        }
        from[i] = (x + RIM, y + RIM);
        (x, row) = (x + w, row.max(h));
    }
    let names: Vec<(&String, &[f32; 3])> = colors.colors.iter().collect();
    let a_row = (wide / SPOT).max(1);
    let foot = y + row;
    let high = (foot + names.len().div_ceil(a_row) * SPOT).next_multiple_of(8);
    let mut picture = Picture { wide, high, dot_m, dots: vec![[0.5, 0.5, 0.5, 1.0]; wide * high] };
    for (p, (x0, y0)) in papers.iter().zip(&from) {
        for y in 0..p.high + 2 * RIM {
            for x in 0..p.wide + 2 * RIM {
                let of = |at: usize, n: usize| at.saturating_sub(RIM).min(n - 1);
                picture.dots[(y0 + y - RIM) * wide + x0 + x - RIM] = p.dots[of(y, p.high) * p.wide + of(x, p.wide)];
            }
        }
    }
    let spot = |n: usize| (n % a_row * SPOT, foot + n / a_row * SPOT);
    for (n, (_, c)) in names.iter().enumerate() {
        let (x, y) = spot(n);
        for d in 0..SPOT * SPOT {
            picture.dots[(y + d / SPOT) * wide + x + d % SPOT] = [c[0], c[1], c[2], 1.0];
        }
    }
    // A picture's dots begin at its foot, and what the graphics card looks up at its top.
    let (w, h) = (wide as f32, high as f32);
    let papers = papers.iter().zip(&from).map(|(p, (x, y))| ((*x as f32 / w, 1.0 - (y + p.high) as f32 / h), (p.wide as f32 / w, p.high as f32 / h))).collect();
    let colors = names.iter().enumerate().map(|(n, (c, _))| ((*c).clone(), ((spot(n).0 as f32 + 0.5 * SPOT as f32) / w, 1.0 - (spot(n).1 as f32 + 0.5 * SPOT as f32) / h))).collect();
    Together { picture, papers, colors }
}

#[cfg(test)]
#[path = "boards_tests.rs"]
mod tests;
