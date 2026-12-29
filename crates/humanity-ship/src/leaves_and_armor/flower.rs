//! `data/ship/flower.ron`: the big leaves of colored film before the disc. A leaf is an arc that turns as one piece at its
//! foot; its edges curl toward the bow, so that it is a spoon.

use std::f64::consts::{PI, TAU};

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::{ease, round, Checked, Skin};
use crate::det_math;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flower {
    /// The lengths are for a ship of this size.
    pub for_blocks: u32,
    /// Leaves in a crown.
    pub leaves: u32,
    pub first_deg: f64,
    pub hinge: Hinge,
    pub crowns: Vec<Crown>,
    pub outline: Outline,
    pub spoon: Spoon,
    /// In the order a leaf passes them.
    pub positions: Vec<Position>,
    /// The id of the position the ship arrives in, and of the one it has every day after.
    pub arrives: String,
    pub every_day: String,
    pub put_away_hours: f64,
    pub opening: Opening,
    pub keel: Keel,
    pub film: Film,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hinge {
    pub out_m: f64,
    pub behind_ring_m: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crown {
    pub id: String,
    /// At the foot and at the end, all the way back, from straight out toward the stern.
    pub leans_deg: (f64, f64),
    pub long_m: f64,
    pub wide_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    pub drawn_from_m: f64,
    pub blade_from_m: f64,
    pub stem_m: f64,
    pub tip_m: f64,
    pub widens: f64,
    pub narrows: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spoon {
    pub curls: f64,
    pub room_deg: f64,
    pub keel_room_m: f64,
    pub takes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub id: String,
    /// At the hinge, from all the way back; minus is toward the bow.
    pub turn_deg: f64,
    /// From the position before.
    pub hours: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keel {
    /// At its foot and at its end.
    pub deep_m: (f64, f64),
    pub half_wide_m: f64,
    pub half_wide_share: f64,
    pub tube_m: f64,
    /// One for each crown.
    pub sleeve_m: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Film {
    pub pane_m: f64,
    pub strong_tape_m: f64,
    pub cells_to_m: f64,
    pub strip_m: f64,
    pub hair_line_every_m: f64,
    pub hair_line_m: f64,
}

/// The one movement from the sleeves to a position ([`Flower::opened`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opening {
    /// Until here of the movement the keels slide out.
    pub slid_at: f64,
    /// How far the feet lean toward the stern meanwhile; 90 is straight back.
    pub foot_leans_deg: f64,
    /// How much of the swing's time each crown begins after the one before.
    pub each_later: f64,
    /// The shares of a leaf's own swing between which its film unfolds.
    pub film_spreads: (f64, f64),
    pub folded_half_m: f64,
    /// To slide out, and to swing as far as the everyday position.
    pub hours: (f64, f64),
}

/// How the leaves of one crown stand at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stands {
    /// At the hinge, from all the way back.
    pub turn_deg: f64,
    /// How long the keel is, with what of it is still in the sleeve. The end comes out first.
    pub out_m: f64,
    /// How far the film is unfolded, 0 to 1.
    pub film: f64,
}

/// A place on a leaf's middle line: how far aft of the still ring's middle, how far from the ship's, and how far the leaf leans
/// there from straight out toward the stern, radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnArc {
    pub x: f64,
    pub r: f64,
    pub lean: f64,
}

/// All of one line across a leaf that a place on it needs besides how far across it is. The shader that draws the leaves is given
/// these (assets/shaders/big_leaves.wgsl), so there is one shape of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    /// How far along the whole leaf this line of it is.
    pub along: f64,
    pub on: OnArc,
    /// Half as wide as the leaf is there with its film unfolded.
    pub whole_half_m: f64,
    /// Half as wide as it is now, and how high its edge is curled up, toward the bow.
    pub half_m: f64,
    pub curl_m: f64,
}

impl Row {
    /// How far aft, how far out, and how far to the side a place `across` it is, from -1 to 1. LOCKSTEP: `leaf_place` in the shader.
    pub fn place(&self, across: f64) -> (f64, f64, f64) {
        let a = across.abs();
        let lift = self.curl_m * (0.75 * det_math::powf(a, 1.35) + 0.25 * a * a);
        let (sl, cl) = det_math::sin_cos(self.on.lean);
        (self.on.x - cl * lift, self.on.r + sl * lift, self.half_m * across)
    }
}

/// A blade narrower than the stem has no curl, one wider than this the whole of it, metres.
const CURLS_FROM_M: f64 = 600.0;

/// The share of a leaf's lines that its stem has.
const STEM_LINES: f64 = 1.0 / 16.0;

impl Flower {
    /// What its lengths are multiplied by on a ship of `blocks` blocks round.
    pub fn scale(&self, blocks: u32) -> f64 {
        f64::from(blocks) / f64::from(self.for_blocks)
    }

    /// Where leaf `leaf` of crown `crown` stands round the ship, radians.
    pub fn theta(&self, crown: usize, leaf: usize) -> f64 {
        self.first_deg.to_radians() + (leaf as f64 + crown as f64 / self.crowns.len() as f64) / f64::from(self.leaves) * TAU
    }

    /// Which of the positions has this id, as the number [`Self::turn_deg`] takes.
    pub fn position(&self, id: &str) -> Option<f64> {
        self.positions.iter().position(|p| p.id == id).map(|i| i as f64)
    }

    /// How far the leaves are turned at `position`: 0 is the first of the positions, 1.5 half the way from the second to the third.
    pub fn turn_deg(&self, position: f64) -> f64 {
        let last = self.positions.len() - 1;
        let p = position.clamp(0.0, last as f64);
        let i = (p as usize).min(last.saturating_sub(1));
        let (a, b) = (self.positions[i].turn_deg, self.positions[(i + 1).min(last)].turn_deg);
        a + (b - a) * (p - i as f64)
    }

    /// How long the leaves take from one position to another, hours.
    pub fn hours(&self, from: f64, to: f64) -> f64 {
        let (from, to) = (from.min(to), from.max(to));
        self.positions.iter().enumerate().skip(1).map(|(i, p)| p.hours * (to.min(i as f64) - from.max(i as f64 - 1.0)).max(0.0)).sum()
    }

    /// How far crown `c` bends on for each metre along it, radians.
    fn bend(c: &Crown) -> f64 {
        (c.leans_deg.1 - c.leans_deg.0).to_radians() / c.long_m
    }

    /// The middle line of crown `crown`'s leaves `along` metres from the foot, turned by `turn_deg`.
    pub fn arc(&self, crown: usize, along: f64, turn_deg: f64) -> OnArc {
        let c = &self.crowns[crown];
        let (a, k) = ((c.leans_deg.0 + turn_deg).to_radians(), Self::bend(c));
        let t = a + k * along;
        let ((sa, ca), (st, ct)) = (det_math::sin_cos(a), det_math::sin_cos(t));
        OnArc { x: self.hinge.behind_ring_m + (ca - ct) / k, r: self.hinge.out_m + (st - sa) / k, lean: t }
    }

    /// How far from the ship's middle line the place `along` was when the outline was drawn.
    pub fn drawn_out(&self, crown: usize, along: f64) -> f64 {
        let c = &self.crowns[crown];
        let (a, k) = (c.leans_deg.0.to_radians(), Self::bend(c));
        self.outline.drawn_from_m + (det_math::sin(a + k * along) - det_math::sin(a)) / k
    }

    /// How many metres from the foot the place is that was `out_m` from the ship's middle line when the outline was drawn.
    pub fn along_at(&self, crown: usize, out_m: f64) -> f64 {
        let c = &self.crowns[crown];
        let (a, k) = (c.leans_deg.0.to_radians(), Self::bend(c));
        (det_math::asin((det_math::sin(a) + k * (out_m - self.outline.drawn_from_m)).clamp(-1.0, 1.0)) - a) / k
    }

    /// How many metres from the foot the blade of crown `crown` begins: before that it is all stem.
    pub fn blade_from(&self, crown: usize) -> f64 {
        self.along_at(crown, self.outline.blade_from_m)
    }

    /// What share of a leaf of crown `crown` carries solar cells.
    pub fn cells_share(&self, crown: usize) -> f64 {
        const PIECES: usize = 64;
        let (mut cells, mut all) = (0.0, 0.0);
        for i in 0..PIECES {
            let along = self.crowns[crown].long_m * (i as f64 + 0.5) / PIECES as f64;
            let wide = self.wide_m(crown, along);
            all += wide;
            if self.drawn_out(crown, along) < self.film.cells_to_m {
                cells += wide;
            }
        }
        cells / all
    }

    /// How wide a leaf of crown `crown` is `along` metres from its foot.
    pub fn wide_m(&self, crown: usize, along: f64) -> f64 {
        let (c, o) = (&self.crowns[crown], &self.outline);
        let u = (self.drawn_out(crown, along) - o.blade_from_m) / (self.drawn_out(crown, c.long_m) - o.blade_from_m);
        // To within a millimetre of its end the end is a point.
        if u >= 1.0 - 1.0e-7 {
            return o.tip_m;
        }
        let shape = |u: f64| det_math::powf(u, o.widens) * det_math::powf(1.0 - u, o.narrows);
        let blade = if u > 0.0 { c.wide_m * shape(u) / shape(o.widens / (o.widens + o.narrows)) } else { 0.0 };
        blade.max(o.stem_m * ((1.0 - u) * 20.0).min(1.0))
    }

    /// Crown `crown` all out and unfolded, turned by `turn_deg`.
    pub fn whole(&self, crown: usize, turn_deg: f64) -> Stands {
        Stands { turn_deg, out_m: self.crowns[crown].long_m, film: 1.0 }
    }

    /// How each crown stands when the flower is `open` of its way from the sleeves, 0, to the position `to`, 1.
    pub fn opened(&self, open: f64, to: f64) -> Vec<Stands> {
        let (o, to_deg) = (&self.opening, self.turn_deg(to));
        let slid = ease(0.0, o.slid_at, open);
        let gone = ((open - o.slid_at) / (1.0 - o.slid_at)).clamp(0.0, 1.0);
        let long = 1.0 - (self.crowns.len() - 1) as f64 * o.each_later;
        let stands = |(i, c): (usize, &Crown)| {
            // The one that leans least goes first, for it stands farthest toward the bow in every position.
            let before = self.crowns.iter().filter(|other| other.leans_deg.0 < c.leans_deg.0).count() as f64;
            let swung = ease(0.0, 1.0, (gone - before * o.each_later) / long);
            let from_deg = o.foot_leans_deg - c.leans_deg.0;
            Stands {
                turn_deg: from_deg + (to_deg - from_deg) * swung,
                out_m: self.keel.sleeve_m[i] + (c.long_m - self.keel.sleeve_m[i]) * slid,
                film: ease(o.film_spreads.0, o.film_spreads.1, swung),
            }
        };
        self.crowns.iter().enumerate().map(stands).collect()
    }

    /// The line across crown `crown`'s leaves `from_foot` metres from the foot, as they stand.
    pub fn row(&self, crown: usize, from_foot: f64, stands: &Stands) -> Row {
        let along = from_foot + self.crowns[crown].long_m - stands.out_m;
        let (whole, s) = (self.wide_m(crown, along) / 2.0, &self.spoon);
        let folded = whole.min(self.opening.folded_half_m);
        let half = folded + (whole - folded) * stands.film;
        let room = s.takes * (from_foot * det_math::sin(s.room_deg.to_radians()) - s.keel_room_m).max(0.0) / s.curls;
        let curl_m = s.curls * half.min(room) * ease(self.outline.stem_m, CURLS_FROM_M, 2.0 * whole);
        Row { along, on: self.arc(crown, from_foot, stands.turn_deg), whole_half_m: whole, half_m: half, curl_m }
    }

    /// How far from its foot the line at `share` of all of a leaf's lines stands: closer together at both ends of the blade, where the
    /// outline turns fastest.
    fn line_at(&self, crown: usize, share: f64) -> f64 {
        let (long, blade) = (self.crowns[crown].long_m, self.blade_from(crown));
        if share < STEM_LINES {
            return blade * share / STEM_LINES;
        }
        blade + (long - blade) * (1.0 - det_math::cos((share - STEM_LINES) / (1.0 - STEM_LINES) * PI)) / 2.0
    }

    /// So many lines across and one more, from the foot to the end. Each stays at its place of the leaf while that slides out; those
    /// still in the sleeve wait at its mouth.
    pub fn rows(&self, crown: usize, stands: Stands, pieces: usize) -> impl Iterator<Item = Row> + '_ {
        let inside = self.crowns[crown].long_m - stands.out_m;
        (0..=pieces).map(move |i| self.row(crown, (self.line_at(crown, i as f64 / pieces as f64) - inside).max(0.0), &stands))
    }

    /// A point of a leaf: `along` metres from its foot, `across` from -1 to 1 from edge to edge, turned by `turn_deg`.
    pub fn point(&self, crown: usize, leaf: usize, along: f64, across: f64, turn_deg: f64) -> DVec3 {
        let (x, r, side) = self.row(crown, along, &self.whole(crown, turn_deg)).place(across);
        round(x, r, side, self.theta(crown, leaf))
    }

    /// One leaf as a skin of `along` by `across` pieces, its rows where `rows` has them.
    pub fn skin(&self, crown: usize, leaf: usize, turn_deg: f64, along: usize, across: usize) -> Skin {
        Skin::of(along, across, |s, v| self.point(crown, leaf, self.line_at(crown, s), v, turn_deg))
    }

    /// Half as wide as the keel is there, metres.
    pub fn keel_half_m(&self, crown: usize, along: f64) -> f64 {
        (self.keel.half_wide_share * self.keel_deep_m(crown, along)).min(self.keel.half_wide_m)
    }

    /// How many of its bays lie before that place; each is as long as the keel is deep there.
    pub fn keel_bays(&self, crown: usize, along: f64) -> f64 {
        let (foot, end) = self.keel.deep_m;
        let long = self.crowns[crown].long_m;
        if (end - foot).abs() < 1.0e-6 {
            return along / foot;
        }
        long / (end - foot) * det_math::ln(self.keel_deep_m(crown, along) / foot)
    }

    /// How deep the keel is there, metres, on the side toward the star.
    pub fn keel_deep_m(&self, crown: usize, along: f64) -> f64 {
        let (foot, end) = self.keel.deep_m;
        foot + (end - foot) * (along / self.crowns[crown].long_m).clamp(0.0, 1.0)
    }
}

impl Checked for Flower {
    fn check(&self) -> Result<(), String> {
        let n = self.crowns.len();
        if self.for_blocks == 0 || self.leaves == 0 || n == 0 || self.positions.is_empty() {
            return Err("for_blocks, leaves, crowns and positions must not be empty".into());
        }
        if self.leaves as usize * n > 400 {
            return Err(format!("{} leaves are more than the 400 there is room for", self.leaves as usize * n));
        }
        for c in &self.crowns {
            if !(c.long_m > 0.0 && c.wide_m > 0.0) || (c.leans_deg.0 - c.leans_deg.1).abs() < 0.01 || c.leans_deg.0.abs().max(c.leans_deg.1.abs()) > 85.0 {
                return Err(format!("the {} leaves must be longer and wider than nothing, and lean differently at foot and end, by 85 degrees at most", c.id));
            }
        }
        let o = &self.outline;
        if !(o.widens > 0.0 && o.narrows > 0.0 && o.stem_m > 0.0 && o.tip_m > 0.0) || (0..n).any(|i| self.drawn_out(i, self.crowns[i].long_m) <= o.blade_from_m) {
            return Err("the outline's numbers must be more than 0, and every leaf must reach farther out than blade_from_m".into());
        }
        if !(self.spoon.curls > 0.0) {
            return Err("the spoon must curl by more than 0".into());
        }
        for id in [&self.arrives, &self.every_day] {
            if self.position(id).is_none() {
                return Err(format!("\"{id}\" is none of the positions"));
            }
        }
        if self.positions.iter().any(|p| !(p.hours >= 0.0) || p.turn_deg.abs() > 90.0) || !(self.put_away_hours >= 0.0) {
            return Err("a position turns by 90 degrees at most, and no time is less than 0".into());
        }
        let o = &self.opening;
        if !(o.slid_at > 0.0 && o.slid_at < 1.0 && o.each_later >= 0.0 && o.each_later * ((n - 1) as f64) < 0.9 && o.film_spreads.0 < o.film_spreads.1 && o.film_spreads.1 <= 1.0) {
            return Err("in the opening slid_at must lie between 0 and 1, the last crown needs a tenth of the time, and film_spreads are two shares up to 1, the smaller first".into());
        }
        if !(o.foot_leans_deg.abs() <= 120.0 && o.folded_half_m > 0.0 && o.hours.0 >= 0.0 && o.hours.1 >= 0.0) {
            return Err("in the opening the feet lean by 120 degrees at most, the folded film is wider than nothing, and no time is less than 0".into());
        }
        if !(self.keel.deep_m.0 > 0.0 && self.keel.deep_m.1 > 0.0) {
            return Err("the keel must be deeper than 0 at its foot and at its end".into());
        }
        if self.keel.sleeve_m.len() != n {
            return Err(format!("sleeve_m needs one number for each of the {n} crowns"));
        }
        let f = &self.film;
        if [f.pane_m, f.strong_tape_m, f.strip_m, f.hair_line_every_m, f.hair_line_m].iter().any(|v| !(*v > 0.0)) {
            return Err("the film's sizes must be more than 0".into());
        }
        Ok(())
    }
}
