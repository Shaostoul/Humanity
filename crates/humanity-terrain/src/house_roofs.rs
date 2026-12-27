//! WHICH ROOFS STAND ON A HOUSE'S PLAN (2026-12-27, docs/design/whole-earth-maps.md, "Rung 8 in detail").
//!
//! An ordinary house, with a wing or two, is covered with the largest rectangles that fit in it (`Plan::rectangles`), and where
//! two of their roofs run into each other the higher hides the lower. A ROW OF HOUSES has a front that steps back and forth, and
//! there those rectangles lie nearly on top of each other: a dozen roofs of nearly one height cut through each other. So a row
//! is cut across instead, at its steps, into lengths that lie side by side, and lengths that step by less than `STEP_M` are
//! one. Each has its ridge along the row, so a row that hardly steps has one roof, and one that does has a roof a house, as
//! real rows have. A step that lies under a longer roof goes up to it (`Roofs::over`).

use glam::Vec2;

/// How far a row's front may step and still lie under one roof, metres.
const STEP_M: f32 = 1.4;
/// A shorter length of a row is no house of its own, metres.
const SHORT_M: f32 = 3.2;

/// A rectangle of a plan with a roof on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Roofed {
    pub lo: Vec2,
    pub hi: Vec2,
    /// Whether the ridge runs along y. None: along the longer side.
    pub along_y: Option<bool>,
}

/// Whether two of `rects` cover nearly the same ground: more than half of the smaller.
fn doubled(rects: &[(Vec2, Vec2)]) -> bool {
    let area = |lo: Vec2, hi: Vec2| (hi - lo).max(Vec2::ZERO).element_product();
    let both = |a: &(Vec2, Vec2), b: &(Vec2, Vec2)| area(a.0.max(b.0), a.1.min(b.1));
    rects.iter().enumerate().any(|(i, a)| rects[i + 1..].iter().any(|b| both(a, b) > 0.5 * area(a.0, a.1).min(area(b.0, b.1))))
}

/// A stretch of a row: from `s.0` to `s.1` along it, from `t.0` to `t.1` across it.
#[derive(Clone, Copy, Debug)]
struct Length {
    s: (f32, f32),
    t: (f32, f32),
}

impl Length {
    fn long(&self) -> f32 {
        self.s.1 - self.s.0
    }

    /// This and the next as one, over all of both.
    fn with(&self, next: &Length) -> Length {
        Length { s: (self.s.0, next.s.1), t: (self.t.0.min(next.t.0), self.t.1.max(next.t.1)) }
    }

    /// How far the two step, at the side where they step the most.
    fn step(&self, next: &Length) -> f32 {
        (self.t.0 - next.t.0).abs().max((self.t.1 - next.t.1).abs())
    }
}

/// Neighbours that step little, or of which one is too short to be a house, made one, the smallest step first.
fn joined(mut row: Vec<Length>) -> Vec<Length> {
    loop {
        let worth = |i: usize| {
            let (a, b) = (&row[i], &row[i + 1]);
            let most = if a.long().min(b.long()) < SHORT_M { 2.0 * STEP_M } else { STEP_M };
            let step = a.step(b);
            (step < most).then_some((i, step))
        };
        let Some((i, _)) = (0..row.len().saturating_sub(1)).filter_map(worth).min_by(|a, b| a.1.total_cmp(&b.1)) else { return row };
        let one = row[i].with(&row[i + 1]);
        row.splice(i..=i + 1, [one]);
    }
}

/// The roofs of a plan whose largest rectangles are `rects`. `cells` says which cells between the lines `xs` and `ys` lie in it.
pub(crate) fn roofs(rects: Vec<(Vec2, Vec2)>, xs: &[f32], ys: &[f32], cells: &[Vec<bool>]) -> Vec<Roofed> {
    let plain = |rects: Vec<(Vec2, Vec2)>| -> Vec<Roofed> { rects.into_iter().map(|(lo, hi)| Roofed { lo, hi, along_y: None }).collect() };
    if rects.len() < 3 || !doubled(&rects) || xs.len() < 2 || ys.len() < 2 {
        return plain(rects);
    }
    let size = Vec2::new(xs[xs.len() - 1] - xs[0], ys[ys.len() - 1] - ys[0]);
    let along_y = size.y > size.x;
    let (along, across) = if along_y { (ys, xs) } else { (xs, ys) };
    let inside = |i: usize, j: usize| if along_y { cells[j][i] } else { cells[i][j] };
    let mut row = Vec::new();
    for i in 0..along.len() - 1 {
        let held: Vec<usize> = (0..across.len() - 1).filter(|j| inside(i, *j)).collect();
        let (Some(first), Some(last)) = (held.first(), held.last()) else { return plain(rects) };
        if last - first + 1 != held.len() {
            // Two arms side by side: no row.
            return plain(rects);
        }
        row.push(Length { s: (along[i], along[i + 1]), t: (across[*first], across[*last + 1]) });
    }
    let at = |s: f32, t: f32| if along_y { Vec2::new(t, s) } else { Vec2::new(s, t) };
    joined(row).iter().map(|l| Roofed { lo: at(l.s.0, l.t.0), hi: at(l.s.1, l.t.1), along_y: Some(along_y) }).collect()
}

/// How far a wall at `p` goes up past the eaves to meet the roofs over it, metres, for roofs of `pitch`: 0 at a roof's edge.
pub(crate) fn over(roofs: &[Roofed], pitch: f32, p: Vec2) -> f32 {
    let in_from_edge = |r: &Roofed| {
        let along_y = r.along_y?;
        let (from, to) = (p - r.lo, r.hi - p);
        let held = from.min_element() > -0.05 && to.min_element() > -0.05;
        let deep = if along_y { from.x.min(to.x) } else { from.y.min(to.y) };
        held.then_some(deep.max(0.0))
    };
    roofs.iter().filter_map(in_from_edge).fold(0.0, f32::max) * pitch
}

#[cfg(test)]
#[path = "house_roofs_tests.rs"]
mod tests;
