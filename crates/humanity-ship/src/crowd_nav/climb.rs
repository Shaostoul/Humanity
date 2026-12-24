//! THE WAYS FROM ONE STOREY TO ANOTHER ON FOOT (crowd navigation rung 3a, 2026-12-23;
//! docs/design/crowd-navigation.md, section 3.3): each flight of stairs and each ramp aboard, as whoever walks sees it.
//!
//! The mesh is one storey's. A [`Climb`] joins two of them: a walk goes to one of its ends over the floor there, along it, and
//! on over the other floor. Who may use one is decided by their size: they have to fit between its sides, and their
//! legs have to be long enough for its steps (`Climb::takes`). Nobody here climbs a ladder or rides a lift yet, so neither is one.

use glam::{Vec2, Vec3};

use super::{Footprint, CELL_M};
use crate::lifts::{climbs, WayUp};
use crate::ship_structure::{ShipStructure, ShipZone};
use crate::structure::{MeshShape, StructureKind};
use crate::wall_collision::{sight_blocked, WallSegment, EYE_HEIGHT_M};

/// One flight of stairs or one ramp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    /// The middle of its low end and of its high end, ship metres.
    pub low: Vec3,
    pub high: Vec3,
    /// Half its width, metres.
    pub half_width: f32,
    /// How high one step of it is, metres; 0 for a ramp.
    pub step_m: f32,
}

/// How far beside it or over it somebody's feet can be and still stand on it, metres.
const BESIDE_M: f32 = 0.3;
const OVER_M: f32 = 0.6;
/// It is looked along in pieces this long, metres: shorter than a step's going.
const PIECE_M: f32 = 0.25;

impl Climb {
    /// `way` as a climb; None for a ladder or a lift.
    pub fn of(way: &WayUp) -> Option<Climb> {
        let ty = way.ty;
        if ty.kind != StructureKind::Stairs {
            return None;
        }
        let [_, low, high, _] = way.line(0.0);
        let step_m = if ty.shape == MeshShape::Steps { ty.size.1 / ty.steps.max(1) as f32 } else { 0.0 };
        Some(Climb { low, high, half_width: ty.size.0 * 0.5, step_m })
    }

    /// The way it goes up, across the floor, a unit vector.
    pub fn along(&self) -> Vec2 {
        Vec2::new(self.high.x - self.low.x, self.high.z - self.low.z).normalize_or_zero()
    }

    /// How long it is, across the floor, metres.
    pub fn run(&self) -> f32 {
        Vec2::new(self.high.x - self.low.x, self.high.z - self.low.z).length()
    }

    /// Where a body this wide joins it at its low end or its high one: on the floor there, clear of the edge.
    pub fn end(&self, up: bool, radius: f32) -> Vec3 {
        let clear = radius + CELL_M;
        self.feet_at(if up { self.run() + clear } else { -clear })
    }

    /// Where feet are that are `s` metres along it, across the floor, from its low end: on its slope, half way up each step, and
    /// on the floor before it and past it.
    pub fn feet_at(&self, s: f32) -> Vec3 {
        let (run, a) = (self.run().max(1e-3), self.along());
        let up = if s <= 0.0 {
            0.0
        } else if s >= run {
            self.high.y - self.low.y
        } else {
            ((self.high.y - self.low.y) * s / run + self.step_m * 0.5).min(self.high.y - self.low.y)
        };
        Vec3::new(self.low.x + a.x * s, self.low.y + up, self.low.z + a.y * s)
    }

    /// How far along it feet at `p` stand, or None when they are not on it.
    pub fn place_of(&self, p: Vec3) -> Option<f32> {
        let (d, a) = (Vec2::new(p.x - self.low.x, p.z - self.low.z), self.along());
        let (s, beside) = (d.dot(a), d.perp_dot(a).abs());
        let on = s > 0.0 && s < self.run() && beside <= self.half_width + BESIDE_M && (p.y - self.feet_at(s).y).abs() <= OVER_M;
        on.then_some(s)
    }

    /// Can a body this wide, whose legs take a step this high, go up it?
    pub fn takes(&self, radius: f32, step_m: f32) -> bool {
        radius <= self.half_width && self.step_m <= step_m
    }

    /// Is nothing standing on it or right before its ends, where a body this wide steps onto it: no furniture, and no wall or shut door
    /// across it?
    pub fn open(&self, radius: f32, walls: &[WallSegment], furniture: &[Footprint]) -> bool {
        let (clear, middle) = (radius + CELL_M, (self.low + self.high) * 0.5);
        let whole = self.run() + 2.0 * clear;
        let reach = whole * 0.5 + 0.5;
        let near = |x: f32, z: f32, r: f32| (x - middle.x).abs() <= reach + r && (z - middle.z).abs() <= reach + r;
        let furniture: Vec<&Footprint> = furniture.iter().filter(|f| near(f.centre.0, f.centre.1, f.half.0 + f.half.1)).collect();
        let walls: Vec<&WallSegment> = walls
            .iter()
            .filter(|w| w.a.0.min(w.b.0) <= middle.x + reach && w.a.0.max(w.b.0) >= middle.x - reach && w.a.1.min(w.b.1) <= middle.z + reach && w.a.1.max(w.b.1) >= middle.z - reach)
            .collect();
        let pieces = (whole / PIECE_M).ceil().max(1.0) as usize;
        let at = |i: usize, more: f32| self.feet_at(whole * i as f32 / pieces as f32 - clear + more);
        (0..pieces).all(|i| {
            // Each reaches a little into the next, so a wall right where two meet is across one of them.
            let (a, b) = (at(i, 0.0), at(i + 1, 0.01));
            let across: Vec<[f32; 4]> = walls.iter().filter(|w| w.stops_body(a.y + EYE_HEIGHT_M)).map(|w| [w.a.0, w.a.1, w.b.0, w.b.1]).collect();
            !furniture.iter().any(|f| f.stops_body(b.y) && f.distance(b.x, b.z) < radius) && !sight_blocked((a.x, a.z), (b.x, b.z), &across)
        })
    }
}

/// Every flight and ramp in the zones that are `near` that joins two storeys: one that ends no higher than a step is only a rise in a
/// floor.
pub fn ship_climbs(ship: &ShipStructure, near: impl Fn(&ShipZone) -> bool) -> Vec<Climb> {
    climbs(ship, near).filter_map(|w| Climb::of(&w)).filter(|c| c.high.y - c.low.y > crate::wall_collision::STEP_UP_M).collect()
}

#[cfg(test)]
#[path = "climb_tests.rs"]
mod tests;
