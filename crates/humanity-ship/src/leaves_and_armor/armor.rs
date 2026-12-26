//! `data/ship/armor_lotus.ron`: the petals of steel round the open bow. A petal is an arc that turns at its foot; open its
//! edges curl to the inside of the flower, shut it lies round the ship's middle line like a tile on a dome.

use std::f64::consts::{PI, TAU};

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::{ease, round, Checked, Skin};
use crate::det_math;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorLotus {
    /// The lengths are for a ship of this size.
    pub for_blocks: u32,
    /// Petals in a row.
    pub petals: u32,
    pub first: f64,
    /// The outer row first.
    pub rows: Vec<PetalRow>,
    pub bends_deg: f64,
    pub point_m: f64,
    pub outline: PetalOutline,
    pub curls: f64,
    pub overlaps_m: f64,
    pub steel_m: f64,
    pub shuts_min: f64,
    pub later: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PetalRow {
    pub long_m: f64,
    /// At its foot when it is open, from straight out toward the bow.
    pub leans_deg: f64,
    pub out_m: f64,
    pub ahead_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PetalOutline {
    pub wide_m: f64,
    pub foot: f64,
    pub widest_at: f64,
    pub narrows: f64,
}

/// A line across a petal, from edge to edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PetalLine {
    /// Its middle, aft of the middle of the still ring and out from the ship's middle line, metres.
    pub x: f64,
    pub r: f64,
    /// How far it leans toward the bow from straight out, radians.
    pub lean: f64,
    pub half_m: f64,
    /// How far its edge curls to the inside while the petal is open, and how far one edge stands over the other while it is shut.
    pub curl_m: f64,
    pub over_m: f64,
    /// How far its row has shut, 0 to 1.
    pub stage: f64,
}

impl ArmorLotus {
    /// What its lengths are multiplied by on a ship of `blocks` blocks round.
    pub fn scale(&self, blocks: u32) -> f64 {
        f64::from(blocks) / f64::from(self.for_blocks)
    }

    /// Where petal `petal` of row `row` stands round the ship, radians.
    pub fn theta(&self, row: usize, petal: usize) -> f64 {
        (petal as f64 + row as f64 / self.rows.len() as f64 + self.first) / f64::from(self.petals) * TAU
    }

    /// How far a row leans at its foot when it is shut, radians: so far that its point comes `point_m` from the middle line.
    fn shut_lean(&self, row: &PetalRow) -> f64 {
        let half = self.bends_deg.to_radians() / 2.0;
        det_math::acos((half * (self.point_m - row.out_m) / (row.long_m * det_math::sin(half))).clamp(-1.0, 1.0)) - half
    }

    /// How far row `row` has come when the whole lotus is `shut` (0 to 1): the inner row goes first.
    pub fn stage(&self, row: usize, shut: f64) -> f64 {
        let last = self.rows.len() - 1;
        ease(0.0, 1.0, (shut - (last - row) as f64 * self.later) / (1.0 - last as f64 * self.later))
    }

    /// How wide a petal is at `along` (0 to 1).
    pub fn wide_m(&self, along: f64) -> f64 {
        let o = &self.outline;
        let part = if along < o.widest_at {
            o.foot + (1.0 - o.foot) * det_math::sin(along / o.widest_at * PI / 2.0)
        } else {
            det_math::powf(det_math::cos((along - o.widest_at) / (1.0 - o.widest_at) * PI / 2.0).max(0.0), o.narrows)
        };
        o.wide_m * part
    }

    /// A line across a petal of row `row`, `along` from 0 at its foot to 1 at its point, the lotus `shut` from 0 to 1.
    pub fn line(&self, row: usize, along: f64, shut: f64) -> PetalLine {
        let o = &self.rows[row];
        let (open, k, stage) = (o.leans_deg.to_radians(), self.bends_deg.to_radians() / o.long_m, self.stage(row, shut));
        let a = open + (self.shut_lean(o) - open) * stage;
        let lean = a + k * along * o.long_m;
        let ((sa, ca), (st, ct)) = (det_math::sin_cos(a), det_math::sin_cos(lean));
        let half_m = self.wide_m(along) / 2.0;
        PetalLine {
            x: -o.ahead_m - (ca - ct) / k,
            r: o.out_m + (st - sa) / k,
            lean,
            half_m,
            curl_m: self.curls * half_m * ease(0.0, 0.16, along),
            over_m: self.overlaps_m * ease(0.0, 0.12, along),
            stage,
        }
    }

    /// A point of a petal: `along` from 0 at its foot to 1 at its point, `across` from -1 to 1 from edge to edge, the lotus `shut`
    /// from 0 to 1. LOCKSTEP: `petal_place` in assets/shaders/ship_outside.wgsl. `inward`: so many metres off its middle, for its two faces.
    pub fn point(&self, row: usize, petal: usize, along: f64, across: f64, shut: f64, inward: f64) -> DVec3 {
        let l = self.line(row, along, shut);
        let (st, ct) = det_math::sin_cos(l.lean);
        let (side, theta, q) = (l.half_m * across, self.theta(row, petal), l.stage);
        let on = |lift: f64| (l.x - ct * lift, l.r - st * lift);
        let (x, r) = on(l.curl_m * det_math::powf(across.abs(), 1.7) + inward);
        let as_open = round(x, r, side, theta);
        if q == 0.0 {
            return as_open;
        }
        let (x, r) = on(l.over_m * across + inward);
        as_open.lerp(round(x, r, 0.0, theta + side / r.max(30.0)), q)
    }

    /// One face of a petal as a skin of `along` by `across` pieces, `inward` metres off its middle.
    pub fn skin(&self, row: usize, petal: usize, shut: f64, inward: f64, along: usize, across: usize) -> Skin {
        Skin::of(along, across, |s, v| self.point(row, petal, 0.995 * det_math::powf(s, 0.92), v, shut, inward))
    }
}

impl Checked for ArmorLotus {
    fn check(&self) -> Result<(), String> {
        if self.for_blocks == 0 || self.petals == 0 || self.rows.is_empty() || self.petals as usize * self.rows.len() > 400 {
            return Err("for_blocks, petals and rows must not be empty, and all petals together 400 at most".into());
        }
        if self.rows.iter().any(|r| !(r.long_m > 0.0 && r.out_m > self.point_m) || r.leans_deg.abs() > 85.0) {
            return Err("a petal must be longer than nothing, stand farther out than point_m and lean by 85 degrees at most".into());
        }
        let o = &self.outline;
        if !(o.wide_m > 0.0 && o.narrows > 0.0) || !(0.0..=1.0).contains(&o.foot) || !(0.01..=0.99).contains(&o.widest_at) {
            return Err("the outline needs a width and a power above 0, foot from 0 to 1 and widest_at between 0 and 1".into());
        }
        if !(1.0..=120.0).contains(&self.bends_deg) || !(self.steel_m > 0.0) || !(self.shuts_min > 0.0) {
            return Err("bends_deg must be 1 to 120, steel_m and shuts_min more than 0".into());
        }
        if !(self.later >= 0.0) || self.later * (self.rows.len() - 1) as f64 > 0.9 {
            return Err("later is too large: the last row would have no time left".into());
        }
        Ok(())
    }
}
