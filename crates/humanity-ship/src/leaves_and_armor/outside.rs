//! What the ship's outside is built of beside its leaves and petals: the still rings' faces, the skin over the drums' hulls, and
//! the posts that carry the leaves and the petals. Shapes only, in metres aft of the bow drum's front end; the renderer turns each
//! hoop round the ship by itself (src/renderer/ship_outside.rs), so nothing here is a mesh.

use std::f64::consts::TAU;

use glam::DVec3;

use super::{round, LeavesAndArmor, Piece, ShipEdges};
use crate::det_math;

/// What a face is, and so how it is painted. LOCKSTEP: `KIND_` in assets/shaders/ship_outside.wgsl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    /// A drum's hull, seen from outside.
    Hull = 0,
    /// Its two ends, and the plates that run in the still rings' slots.
    DrumEnd = 1,
    /// The still ring's outer face, with the stripes.
    RingOut = 2,
    /// Its rims, where its lamps stand.
    RingRim = 3,
    RingSide = 4,
    /// The slot a drum's plate runs in, between magnets.
    RingSlot = 5,
    RingIn = 6,
    /// A post's legs.
    Leg = 7,
    /// What a leaf or a petal turns on.
    Axle = 8,
    /// What holds a petal of armor to its axle.
    Bracket = 9,
    /// A ram's housing, and the sleeves on the axle.
    Housing = 10,
    /// A ram's polished rod.
    Rod = 11,
}

/// A face all round the ship, from one place of its cut to the next (along the ship, out from its middle line). It looks to the left
/// of the way from the first to the second, seen with the bow at the left and out upward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hoop {
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// The drum it turns with; None stands still.
    pub drum: Option<usize>,
    pub kind: Kind,
}

/// A bar from `a` to `b`, half so wide toward `side` and half so deep the third way at each end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    pub a: DVec3,
    pub b: DVec3,
    pub side: DVec3,
    pub half: (f64, f64),
    pub round: bool,
    pub kind: Kind,
}

/// How far the skin of plates stands off the hull itself, metres: a stone breaks on it before it reaches the hull.
pub const SKIN_OFF_M: f64 = 2.5;

/// The faces between the places of a cut, one after the other.
fn faces(cut: &[(f64, f64, Kind)], drum: Option<usize>, out: &mut Vec<Hoop>) {
    out.extend(cut.windows(2).map(|w| Hoop { from: (w[0].0, w[0].1), to: (w[1].0, w[1].1), drum, kind: w[0].2 }));
}

impl LeavesAndArmor {
    /// Every face that goes all round the ship.
    pub fn hoops(&self, ship: &ShipEdges) -> Vec<Hoop> {
        let (r, mut out) = (&self.ring, Vec::new());
        let (inner, outer) = r.edges_m(ship.floor_r);
        let (half, slot, rim) = (r.wide_m / 2.0, &r.slot, &r.rim);
        let (low, high) = (ship.floor_r + slot.from_floor_m.0, ship.floor_r + slot.from_floor_m.1);
        let beside = |x: f64| ship.drums.iter().any(|d| x >= d.0 - 1.0 && x <= d.1 + 1.0);
        for x in ship.still_rings(r.gap_m) {
            // Drums nearer to each other than this ring is wide have none between them.
            if ship.drums.iter().any(|d| x + half > d.0 + 1.0 && x - half < d.1 - 1.0) {
                continue;
            }
            let mut cut = vec![(x - half, inner, Kind::RingSide)];
            if beside(x - r.gap_m / 2.0) {
                cut.extend([(x - half, low, Kind::RingSlot), (x - half + slot.deep_m, low, Kind::RingSlot), (x - half + slot.deep_m, high, Kind::RingSlot), (x - half, high, Kind::RingSide)]);
            }
            cut.extend([
                (x - half, outer, Kind::RingRim),
                (x - half + rim.wide_m, outer, Kind::RingRim),
                (x - half + rim.wide_m, outer - rim.tall_m, Kind::RingOut),
                (x + half - rim.wide_m, outer - rim.tall_m, Kind::RingRim),
                (x + half - rim.wide_m, outer, Kind::RingRim),
                (x + half, outer, Kind::RingSide),
            ]);
            if beside(x + r.gap_m / 2.0) {
                cut.extend([(x + half, high, Kind::RingSlot), (x + half - slot.deep_m, high, Kind::RingSlot), (x + half - slot.deep_m, low, Kind::RingSlot), (x + half, low, Kind::RingSide)]);
            }
            cut.extend([(x + half, inner, Kind::RingIn), (x - half, inner, Kind::RingIn)]);
            faces(&cut, None, &mut out);
        }
        // The drums: the skin over the hull, the end of what lies under the floor, and the plate that runs in the slot.
        let (skin, off, reach) = (ship.hull_r + SKIN_OFF_M, 0.5, r.gap_m / 2.0 - half + slot.deep_m - r.clear_m);
        for (n, (a, b)) in ship.drums.iter().enumerate() {
            let (a, b, low, high) = (a - off, b + off, low + r.clear_m, high - r.clear_m);
            let cut = [
                (a, ship.floor_r, Kind::DrumEnd),
                (a, low, Kind::DrumEnd),
                (a - reach + off, low, Kind::DrumEnd),
                (a - reach + off, high, Kind::DrumEnd),
                (a, high, Kind::DrumEnd),
                (a, skin, Kind::Hull),
                (b, skin, Kind::DrumEnd),
                (b, high, Kind::DrumEnd),
                (b + reach - off, high, Kind::DrumEnd),
                (b + reach - off, low, Kind::DrumEnd),
                (b, low, Kind::DrumEnd),
                (b, ship.floor_r, Kind::DrumEnd),
            ];
            faces(&cut, Some(n), &mut out);
        }
        out
    }

    /// The posts at the still rings: under every leaf's hinge four legs and the axle it turns on, under every petal of armor that
    /// stands off the ring the same.
    /// `shut`: how far the armor has shut, 0 to 1, which its brackets and rams follow.
    pub fn bars(&self, ship: &ShipEdges, shut: f64) -> Vec<Bar> {
        let (rings, p, mut out) = (ship.still_rings(self.ring.gap_m), &self.ring.posts, Vec::new());
        let foot_r = self.ring.edges_m(ship.floor_r).1 - self.ring.rim.tall_m - 1.0;
        let (Some(&bow), Some(&stern)) = (rings.first(), rings.last()) else { return out };
        // A post for a hinge `x`, `r` out, at the angle `theta`, on the ring whose middle is at `ring`; legs at these places along the axle.
        let mut post = |ring: f64, x: f64, r: f64, theta: f64, half_axle: f64, at_axle: &[f64], at_foot: &[f64]| {
            let side = round(0.0, 0.0, 1.0, theta);
            out.push(Bar { a: round(x, r, -half_axle, theta), b: round(x, r, half_axle, theta), side: DVec3::X, half: (p.axle_half_m, p.axle_half_m), round: true, kind: Kind::Axle });
            if r < foot_r + 2.0 * p.axle_half_m {
                return;
            }
            for (top, foot) in at_axle.iter().zip(at_foot) {
                for along in [-p.feet_m, p.feet_m] {
                    out.push(Bar { a: round(ring + along, foot_r, *foot, theta), b: round(x, r, *top, theta), side, half: p.leg_half_m, round: false, kind: Kind::Leg });
                }
            }
            // A bar across from leg to leg, a third of the way up.
            let up = 0.36;
            for (i, w) in at_axle.windows(2).enumerate() {
                let at = |top: f64, foot: f64| round(ring + (x - ring) * up, foot_r + (r - foot_r) * up, foot + (top - foot) * up, theta);
                out.push(Bar { a: at(w[0], at_foot[i]), b: at(w[1], at_foot[i + 1]), side: DVec3::X, half: (p.leg_half_m.1, p.leg_half_m.1), round: false, kind: Kind::Leg });
            }
        };
        if self.stands_on_last(super::Carries::BigLeaves) {
            let (f, scale) = (&self.flower, self.flower.scale(ship.blocks));
            let (top, foot) = (p.apart_m.1, p.apart_m.0);
            for crown in 0..f.crowns.len() {
                for leaf in 0..f.leaves as usize {
                    post(stern, stern + f.hinge.behind_ring_m * scale, f.hinge.out_m * scale, f.theta(crown, leaf), top + 8.0, &[-top, top], &[-foot, foot]);
                }
            }
        }
        let (a, scale) = (&self.armor, self.armor.scale(ship.blocks));
        for (n, row) in a.rows.iter().enumerate() {
            let half = a.wide_m(0.0) / 2.0 * scale * 0.96;
            let legs = [-0.8, 0.0, 0.8].map(|v| v * half);
            for petal in 0..a.petals as usize {
                post(bow, bow - row.ahead_m * scale, row.out_m * scale, a.theta(n, petal), half, &legs, &legs);
            }
        }
        for row in 0..a.rows.len() {
            for petal in 0..a.petals as usize {
                self.foot_of_armor(ship, row, petal, bow, shut, &mut out);
            }
        }
        out
    }

    /// Where a ram of row `row` is hinged to the still ring, aft of the ring's middle and out from the ship's middle line, metres: `arm_m`
    /// from the axle, or as far as the ring goes inward, and turned so far past the shut petal that it never pulls in a line with the axle.
    pub fn ram_foot(&self, row: usize, scale: f64, ring_inner: f64) -> (f64, f64) {
        let (o, r) = (&self.armor.rows[row], &self.look.natural.armor.rams);
        let (sin, cos) = det_math::sin_cos(self.armor.line(row, 0.0, 1.0).lean + r.before_deg.to_radians());
        let (x, out) = (-o.ahead_m * scale, o.out_m * scale);
        let arm = (r.arm_m * scale).min((out - ring_inner - 4.0) / -cos).max(10.0);
        (x - sin * arm, out + cos * arm)
    }

    /// Brackets, sleeves and rams of one petal.
    fn foot_of_armor(&self, ship: &ShipEdges, row: usize, petal: usize, bow: f64, shut: f64, out: &mut Vec<Bar>) {
        let (a, look, scale) = (&self.armor, &self.look.natural.armor, self.armor.scale(ship.blocks));
        let (o, theta, axle) = (&a.rows[row], a.theta(row, petal), self.ring.posts.axle_half_m);
        let foot = a.wide_m(0.0) / 2.0;
        // A place of the petal, metres along it, to the side and off its plate to the inside.
        let on = |own: f64, side: f64, inward: f64, shut: f64| {
            let along = own / o.long_m;
            a.point(row, petal, along, side / (a.wide_m(along) / 2.0), shut, inward) * scale + DVec3::X * bow
        };
        let turns_on = |side: f64| round(bow - o.ahead_m * scale, o.out_m * scale, side * scale, theta);
        let across = round(0.0, 0.0, 1.0, theta);
        let b = &look.brackets;
        for part in [-0.6, -0.2, 0.2, 0.6] {
            let side = part * foot;
            out.push(Bar { a: turns_on(side), b: on(b.reach_m, side, 5.0, shut), side: across, half: b.half_m, round: false, kind: Kind::Bracket });
            out.push(Bar { a: turns_on(side - 17.0), b: turns_on(side + 17.0), side: DVec3::X, half: (axle + 4.0, axle + 4.0), round: true, kind: Kind::Housing });
        }
        let r = &look.rams;
        let (x, at) = self.ram_foot(row, scale, self.ring.edges_m(ship.floor_r).0);
        for part in [-r.beside, r.beside] {
            let side = part * foot;
            let from = round(bow + x, at, side * scale, theta);
            let to = on(look.begins_m, side, 4.0, shut);
            // The housing is as long as the ram is when the petal is shut, but for the rod's eye.
            let housing = (on(look.begins_m, side, 4.0, 1.0) - from).length() - 14.0;
            let way = (to - from).normalize();
            let end = from + way * housing;
            out.push(Bar { a: from, b: end, side: across, half: (r.housing_m, r.housing_m), round: true, kind: Kind::Housing });
            let (half, rim) = (self.ring.wide_m / 2.0, self.ring.edges_m(ship.floor_r).1);
            if x < -half || at > rim {
                // Its hinge stands before the ring: an arm of steel carries it.
                let on_ring = round(bow - half + 12.0, at.min(rim - 10.0), side * scale, theta);
                out.push(Bar { a: on_ring, b: from + (from - on_ring).normalize() * 4.0, side: across, half: (12.0, 7.0), round: false, kind: Kind::Bracket });
            }
            out.push(Bar { a: end - way * 5.0, b: end + way * 1.5, side: across, half: (r.housing_m * 1.3, r.housing_m * 1.3), round: true, kind: Kind::Housing });
            out.push(Bar { a: end, b: to, side: across, half: (r.rod_m, r.rod_m), round: true, kind: Kind::Rod });
            out.push(Bar { a: to - across * 8.0, b: to + across * 8.0, side: way, half: (r.housing_m, r.housing_m), round: true, kind: Kind::Housing });
        }
    }

    /// Whether our ship's last still ring carries this.
    fn stands_on_last(&self, what: super::Carries) -> bool {
        self.ring.ours.bow_to_stern.iter().rev().find_map(|p| if let Piece::StillRing { carries } = p { Some(*carries) } else { None }) == Some(what)
    }

    /// Where the middle of each strip with the ship's name stands round a drum, radians, half way between two eighths.
    pub fn name_strips(&self) -> Vec<f64> {
        let n = self.look.hull.names.times;
        (0..n).map(|i| (f64::from(i) + 0.5) / f64::from(n) * TAU).collect()
    }
}
