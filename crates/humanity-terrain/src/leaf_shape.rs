//! A LEAF OR A PETAL FROM A FEW NUMBERS (2026-12-25; the operator: "How can we do leaf and flower/petal and plant shapes using simple
//! math? ... A leaf typically has a left/right side. The shape from that could be simple vectors. Then leafs have veins and stuff in
//! them. They're not all perfectly opaque, many are translucent.").
//!
//! One row of `leaf_shapes` in data/plants_visual.ron says where a leaf is widest, how sharp its two ends are, its lobes, teeth and
//! the heart at its foot, and how its veins run. From the same numbers come two things that fit each other:
//! - its OUTLINE ([`Outline`]), which `crop_mesh` builds the blade along, with few pieces far off and many close by;
//! - its PICTURE ([`LeafShape::picture`]), worked out once for every kind: how thick the leaf is at each place, how its upper face rises
//!   and sinks, and how far it is to its edge. The light that comes through a leaf goes by it (the renderer's leaf_pictures.rs).
//!
//! WHERE A PLACE IS, on both: a leaf lies flat in its box, 0 to 1 along from the end of its foot to its tip, 0 to 1 across from
//! where it is widest to where it is widest, its middle rib at 0.5.

use serde::Deserialize;

use crate::det_math::{cos, exp, ln, powf, sin};

/// How many places of an outline are worked out beforehand, and read between.
const PLACES: usize = 512;

/// One kind of leaf or petal. Lengths are shares of its own length.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafShape {
    /// How wide it usually is; a plant's own leaves may be wider or narrower (`LeafLook::width`).
    pub wide: f32,
    /// Where along it is widest, over 0 (its foot) and under 1 (its tip).
    pub at: f32,
    /// How sharp its tip is: 1 pointed, 0.4 round.
    pub point: f32,
    /// How sharp its foot is. Left out: as its tip.
    #[serde(default)]
    pub foot: Option<f32>,
    /// How far the two halves of its foot reach back beside the stalk.
    #[serde(default)]
    pub heart: f32,
    /// How deep the bay in its tip is, as in a cherry's petal.
    #[serde(default)]
    pub notch: f32,
    /// How many lobes each side has, and how deep it goes in between them, 0 to 1 to the rib.
    #[serde(default)]
    pub lobes: u32,
    #[serde(default)]
    pub deep: f32,
    /// How many teeth each side has. They are in its picture, not in its outline: a blade is built round them.
    #[serde(default)]
    pub teeth: u32,
    /// How many side ribs leave the middle rib on each side, and how far along each climbs on its way to the edge.
    #[serde(default)]
    pub veins: u32,
    #[serde(default)]
    pub rise: f32,
    /// Instead of side ribs: how many fine ribs run from its foot to its tip on each side, as in a hosta, a lily or a petal.
    #[serde(default)]
    pub lines: u32,
    /// How stout its middle rib is, 0 none.
    #[serde(default = "whole")]
    pub rib: f32,
    /// How far it swells between its ribs.
    #[serde(default = "swells")]
    pub puff: f32,
    /// It is a petal: thicker at its foot.
    #[serde(default)]
    pub petal: bool,
}

fn whole() -> f32 {
    1.0
}

fn swells() -> f32 {
    0.008
}

/// What a kind's picture says of one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafDot {
    /// How thick it is, 1 an ordinary leaf, at most [`MOST_THICK`].
    pub thick: f32,
    /// How high its upper face stands, in lengths of the leaf (below 0: sunk).
    pub high: f32,
    /// How far it is to the nearest place of its edge, a lobe's or a tooth's too, in lengths of the leaf; 0 outside.
    pub inside: f32,
}

/// The thickest a rib is, in ordinary leaves.
pub const MOST_THICK: f32 = 4.0;
/// Farther from its edge than this a place is told to be no farther.
pub const MOST_INSIDE: f32 = 0.25;

impl LeafShape {
    /// What is wrong with it, in words.
    pub fn problems(&self) -> Vec<String> {
        let within = |name: &str, v: f32, from: f32, to: f32| (!(from..=to).contains(&v)).then(|| format!("{name} is {v}, not {from} to {to}"));
        [
            within("wide", self.wide, 0.01, 2.0),
            within("at", self.at, 0.05, 0.95),
            within("point", self.point, 0.1, 3.0),
            within("foot", self.foot.unwrap_or(1.0), 0.1, 3.0),
            within("heart", self.heart, 0.0, 0.6),
            within("notch", self.notch, 0.0, 0.5),
            within("deep", self.deep, 0.0, 0.95),
            within("rise", self.rise, 0.0, 0.8),
            within("rib", self.rib, 0.0, 1.2),
            within("puff", self.puff, 0.0, 0.05),
            (self.veins > 0 && self.lines > 0).then(|| "it has both veins and lines".to_string()),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// How wide it is at `t` along its middle, before the widest place is made 1.
    fn half(&self, t: f32) -> f32 {
        let even = powf(t, -std::f32::consts::LN_2 / ln(self.at));
        let sharp = if t < self.at { self.foot.unwrap_or(self.point) } else { self.point };
        let whole = powf(sin(std::f32::consts::PI * even).max(0.0), sharp);
        if self.lobes == 0 {
            return whole;
        }
        let between = 0.5 + 0.5 * cos(std::f32::consts::TAU * t * self.lobes as f32);
        whole * (1.0 - self.deep * powf(between, 1.6))
    }

    /// How far its edge lies back towards the foot from its middle at `t`, where it is `wide` of its widest: farthest half way out,
    /// and not at all on the middle, so that a heart is open beside the stalk and a petal's bay at its tip.
    fn back(&self, t: f32, wide: f32) -> f32 {
        let out = 1.9 * wide * exp(1.0 - 1.9 * wide);
        if t < self.at {
            let up = t / self.at;
            self.heart * out * (1.0 - up * up)
        } else {
            let up = (t - self.at) / (1.0 - self.at);
            -self.notch * out * up * up
        }
    }

    /// The share of its width that is missing at `t` beside a tooth.
    fn tooth(&self, t: f32) -> f32 {
        if self.teeth == 0 {
            return 0.0;
        }
        (1.0 - (t * self.teeth as f32).fract()) * 0.075 * ((1.0 - t) * 7.0).min(1.0)
    }

    /// Its thickness and the height of its upper face at `t` along and the share `out` of the way to its edge, on its `right` or its
    /// left, where it is `wide` of its widest.
    fn face(&self, t: f32, out: f32, right: bool, wide: f32) -> (f32, f32) {
        // The ribs of a narrow leaf are as much finer.
        let slight = (self.wide / 0.4).min(1.0);
        let bump = |d: f32, w: f32| exp(-(d * d) / (w * w * slight * slight));
        let puff = self.puff * slight;
        let from_rib = out * wide * self.wide * 0.5;
        let (mut thick, mut high) = (0.86, 0.0);
        if self.veins > 0 {
            // Each side rib leaves the middle at its own place and bows up towards the edge; those on the left a little higher.
            let go = out * out.sqrt();
            let left_at = (t - self.rise * go) / (1.0 - 0.35 * self.rise * go);
            let n = (left_at - 0.05) / 0.8 * self.veins as f32 - if right { 0.23 } else { 0.47 };
            let nearest = n.round().clamp(0.0, (self.veins - 1) as f32);
            let slim = (1.0 - 0.55 * out) * (1.0 - 0.45 * t);
            let vein = bump((n - nearest) * 0.69 / self.veins as f32, 0.0052 * slim + 0.0014);
            // The cushion between two of them, and the rungs across it.
            let to_middle = ((n - nearest).abs() * 2.0).min(1.0);
            let cushion = 1.0 - (1.0 - to_middle) * (1.0 - to_middle);
            let rung = out * 9.0 + 0.5 * sin(nearest * 2.4 + out * 3.0);
            let rung = bump((rung - rung.round()) * wide * self.wide * 0.5 / 9.0, 0.0022);
            thick += 0.95 * vein * slim + 0.22 * rung * (1.0 - vein);
            high += puff * (cushion * (1.0 - bump(from_rib, 0.03)) - 0.5) - slight * (0.0035 * vein * slim + 0.001 * rung);
        } else if self.lines > 0 {
            // Closer together where it is narrow.
            let n = out * self.lines as f32;
            let line = bump((n - n.round()) * wide * self.wide * 0.5 / self.lines as f32, 0.0035 + 0.002 * (1.0 - t)) * (wide * 2.0).min(1.0);
            thick += if n >= 0.5 { 0.42 * line } else { 0.0 };
            high += puff * (0.5 - 0.5 * cos(std::f32::consts::TAU * n)) * (wide * 1.6).min(1.0);
        }
        if self.rib > 0.0 {
            let rib = self.rib * bump(from_rib, 0.0045 + 0.011 * (1.0 - t));
            thick += 2.9 * rib * (1.0 - t);
            high -= slight * 0.006 * rib * (1.0 - 0.6 * t);
        }
        if self.petal {
            thick += 0.5 * (1.0 - t) * (1.0 - t) * (1.0 - t);
        }
        (thick.min(MOST_THICK), high)
    }

    /// Its picture, `px` dots each way: row by row from its foot to its tip, each from its left to its right as seen from above with
    /// the tip up.
    pub fn picture(&self, px: usize) -> Vec<LeafDot> {
        let o = Outline::of(self);
        let (tall, wide) = ((o.high - o.low) / px as f32, self.wide / px as f32);
        let mut dots = vec![LeafDot { thick: 1.0, high: 0.0, inside: 0.0 }; px * px];
        let mut on = vec![false; px * px];
        for dot in 0..px {
            let across = (dot as f32 + 0.5) / px as f32 * 2.0 - 1.0;
            let far = across.abs();
            // The first and the last place of the middle where the leaf is wide enough to come here, and how high a line from the
            // middle at each place to its edge, which may go back or ahead, passes here.
            let first = o.wide.iter().position(|w| *w >= far).unwrap_or(0);
            let last = o.wide.iter().rposition(|w| *w >= far).unwrap_or(PLACES);
            let out = |i: usize| (far / o.wide[i].max(1.0e-3)).min(1.0);
            let passes = |i: usize| i as f32 / PLACES as f32 - out(i) * o.back[i];
            let mut i = first;
            for row in 0..px {
                let along = o.low + (row as f32 + 0.5) * tall;
                while i < last && passes(i) < along {
                    i += 1;
                }
                let t = i as f32 / PLACES as f32;
                let (thick, high) = self.face(t, out(i), across > 0.0, o.wide[i]);
                dots[row * px + dot] = LeafDot { thick, high, inside: 0.0 };
                on[row * px + dot] = along >= passes(first) && along <= passes(last) && far <= o.wide[i] * (1.0 - self.tooth(t));
            }
        }
        for (dot, way) in dots.iter_mut().zip(ways_out(&on, px, wide, tall)) {
            dot.inside = way.min(MOST_INSIDE);
        }
        dots
    }
}

/// How far each of `px` by `px` dots, `wide` and `tall` apart, is from the nearest one that is not `on`; the picture's own edge is
/// none either. By columns and then by rows, each the lowest of the bowls that stand on its dots.
fn ways_out(on: &[bool], px: usize, wide: f32, tall: f32) -> Vec<f32> {
    const FAR: f32 = 1.0e9;
    // The heights of one line, with nothing before its first dot and after its last.
    let along = |line: &mut [f32], step: f32| {
        let step = step * step;
        let mut bowls: Vec<(f32, f32, f32)> = Vec::with_capacity(px + 2);
        let ends = [(-1.0, 0.0)].into_iter().chain(line.iter().enumerate().map(|(i, h)| (i as f32, *h))).chain([(px as f32, 0.0)]);
        for (at, height) in ends {
            if height >= FAR {
                continue;
            }
            let mut from = -FAR;
            while let Some((other, theirs, theirs_from)) = bowls.last().copied() {
                from = (height + step * at * at - theirs - step * other * other) / (2.0 * step * (at - other));
                if from > theirs_from {
                    break;
                }
                bowls.pop();
                from = -FAR;
            }
            bowls.push((at, height, from));
        }
        let mut k = 0;
        for (i, h) in line.iter_mut().enumerate() {
            while k + 1 < bowls.len() && bowls[k + 1].2 < i as f32 {
                k += 1;
            }
            let (at, height, _) = bowls[k];
            *h = (i as f32 - at) * (i as f32 - at) * step + height;
        }
    };
    let mut ways: Vec<f32> = on.iter().map(|on| if *on { FAR } else { 0.0 }).collect();
    let mut line = vec![0.0; px];
    for dot in 0..px {
        for (row, h) in line.iter_mut().enumerate() {
            *h = ways[row * px + dot];
        }
        along(&mut line, tall);
        for (row, h) in line.iter().enumerate() {
            ways[row * px + dot] = *h;
        }
    }
    for row in ways.chunks_mut(px) {
        along(row, wide);
    }
    ways.into_iter().map(f32::sqrt).collect()
}

/// A row of `leaf_shapes` as a plant's leaves have it: its place in the list by name, from 1, and its outline.
#[derive(Debug, Clone, PartialEq)]
pub struct Shaped {
    pub kind: u8,
    pub outline: Outline,
}

/// The most pieces a blade is built of along an outline.
pub const MOST_PIECES: usize = 24;

/// The outline of one kind, worked out: how wide it is and how far its edge lies back at each place along its middle.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    wide: Vec<f32>,
    back: Vec<f32>,
    /// How wide it is without its lobes, for a blade of too few pieces to have them.
    whole: Vec<f32>,
    lobes: usize,
    /// Where along its middle a blade of so many pieces has its rows (`rows`), from one piece up.
    rows: Vec<Vec<f32>>,
    /// How wide a blade of so many pieces ends, from one piece up: 0, but for a petal, which is cut off straight as broad as keeps its last
    /// piece as large as its round tip is. Run to a point there, it was a star's ray from a few steps off.
    tips: Vec<f32>,
    /// The ends of its box, in lengths from the end of its stalk: below 0 where a heart reaches back.
    low: f32,
    high: f32,
}

impl Outline {
    pub fn of(shape: &LeafShape) -> Self {
        let places = || (0..=PLACES).map(|i| i as f32 / PLACES as f32);
        let widths = |shape: &LeafShape| {
            let wide: Vec<f32> = places().map(|t| shape.half(t)).collect();
            let most = wide.iter().copied().fold(1.0e-6, f32::max);
            wide.into_iter().map(|w| w / most).collect::<Vec<f32>>()
        };
        let wide = widths(shape);
        // As wide as the lobes and the bays between them are on the whole.
        let whole = widths(&LeafShape { lobes: 0, ..shape.clone() }).into_iter().map(|w| w * (1.0 - 0.35 * if shape.lobes > 0 { shape.deep } else { 0.0 })).collect();
        let back: Vec<f32> = places().zip(&wide).map(|(t, w)| shape.back(t, *w)).collect();
        let ends = places().zip(&back).map(|(t, b)| t - b);
        let (low, high) = ends.fold((0.0f32, 1.0f32), |(l, h), e| (l.min(e), h.max(e)));
        let mut outline = Self { wide, back, whole, lobes: shape.lobes as usize, rows: Vec::new(), tips: Vec::new(), low, high };
        outline.rows = (1..=MOST_PIECES).map(|n| outline.laid(n, shape.wide)).collect();
        outline.tips = (1..=MOST_PIECES).map(|n| if shape.petal { outline.blunt(outline.rows[n - 1][n - 1]) } else { 0.0 }).collect();
        outline
    }

    fn read(of: &[f32], t: f32) -> f32 {
        let x = t.clamp(0.0, 1.0) * PLACES as f32;
        let i = (x as usize).min(PLACES - 1);
        of[i] + (of[i + 1] - of[i]) * (x - i as f32)
    }

    /// How wide a blade of `pieces` is at `t` along its middle, as a share of its widest place.
    pub fn wide(&self, t: f32, pieces: usize) -> f32 {
        if t >= 1.0 {
            return self.tips[pieces.clamp(1, MOST_PIECES) - 1];
        }
        Self::read(if pieces < self.lobes * 2 { &self.whole } else { &self.wide }, t)
    }

    /// How wide a piece from `from` to the tip has to end to be as large as the leaf is there.
    fn blunt(&self, from: f32) -> f32 {
        let rest = &self.wide[((from * PLACES as f32) as usize).min(PLACES)..];
        let mean = rest.iter().sum::<f32>() / rest.len() as f32;
        (2.0 * mean - Self::read(&self.wide, from)).clamp(0.0, 1.0)
    }

    /// Where it is widest.
    pub fn widest(&self) -> f32 {
        let most = (0..=PLACES).max_by(|a, b| self.wide[*a].total_cmp(&self.wide[*b])).unwrap_or(0);
        most as f32 / PLACES as f32
    }

    /// Where along its middle a blade of `pieces` has its rows, its two ends too.
    pub fn rows(&self, pieces: usize) -> &[f32] {
        &self.rows[pieces.clamp(1, MOST_PIECES) - 1]
    }

    /// How far its edge lies back towards its foot from its middle at `t`, in lengths.
    pub fn back(&self, t: f32) -> f32 {
        Self::read(&self.back, t)
    }

    /// Where in its box a corner of a blade of `pieces` lies that is at `t` along its middle and `out` towards its edge, -1 its left
    /// edge and 1 its right: along and across.
    pub fn spot(&self, t: f32, out: f32, pieces: usize) -> (f32, f32) {
        ((t - out.abs() * self.back(t) - self.low) / (self.high - self.low), 0.5 + 0.5 * out * self.wide(t, pieces))
    }

    /// The rows of a blade of `pieces`: at even ways along the edge of a leaf `width` of its length wide, so that a round foot gets a
    /// row where it is needed, and a deep bay its own.
    fn laid(&self, pieces: usize, width: f32) -> Vec<f32> {
        let edge = |i: usize| {
            let t = i as f32 / PLACES as f32;
            glam::Vec2::new(self.wide[i] * width * 0.5, t - self.back[i])
        };
        let mut gone = Vec::with_capacity(PLACES + 1);
        gone.push(0.0);
        for i in 1..=PLACES {
            gone.push(gone[i - 1] + edge(i).distance(edge(i - 1)));
        }
        let all = gone[PLACES];
        (0..=pieces)
            .map(|k| {
                if k == pieces {
                    return 1.0;
                }
                let want = all * k as f32 / pieces as f32;
                let i = gone.partition_point(|g| *g < want).clamp(1, PLACES);
                let share = (want - gone[i - 1]) / (gone[i] - gone[i - 1]).max(1.0e-9);
                (i as f32 - 1.0 + share.clamp(0.0, 1.0)) / PLACES as f32
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "leaf_shape_tests.rs"]
mod tests;
