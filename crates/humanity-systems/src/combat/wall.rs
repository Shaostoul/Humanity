//! THE WALL BETWEEN THE SIDES (2027-01-01; docs/design/combat-on-two-rings.md, piece P3): a shot that
//! crosses from the guns side of ring 1 to the quiet side ends at the line. People and trams pass:
//! this is not a wall a body walks into. Which towns are which side is `data/combat/places.ron`.
//! The line is where [`harm_by_place`] changes from guns firing to guns putting themselves away,
//! read off the ship as it is. Ring 2 has guns on both sides, so it has no such wall.
//!
//! No shot leaves its own ring (Claude, pull request 267): the two rings turn against each other,
//! so a shot that would cross from one ring to the other ends at the ring's end.

use glam::Vec3;
use humanity_ship::at_home::Homes;
use humanity_ship::floor::Floor;
use humanity_ship::home_cells::RingMap;

use super::places::{harm_by_place, Guns, Places, Spot};

/// How near a plane counts as on the line, metres.
const ON_M: f32 = 0.001;

/// One plane of the wall: z on the ship, and whether the quiet side is the +z side of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub z: f32,
    /// Quiet side is z greater than [`Self::z`].
    pub quiet_positive: bool,
}

/// The wall between the sides of ring 1, from the places and the ship.
#[derive(Debug, Clone, PartialEq)]
pub struct SideWall {
    pub lines: Vec<Line>,
    pub round_m: f32,
    pub ring1_x: [f32; 2],
    /// How many rings the ship has. Ring 2 is x past ring 1's aft end, when there is a second ring.
    pub ring_count: usize,
    places: Places,
    floor: Floor,
    rings: Vec<RingMap>,
}

impl SideWall {
    /// The wall of this ship and these places. Empty lines when ring 1 has no two sides.
    pub fn of(places: &Places, floor: Floor, rings: &[RingMap]) -> SideWall {
        let mut wall = SideWall {
            lines: Vec::new(),
            round_m: floor.round_m() as f32,
            ring1_x: [floor.ends_x[0] as f32, floor.ends_x[1] as f32],
            ring_count: rings.len(),
            places: places.clone(),
            floor,
            rings: rings.to_vec(),
        };
        wall.lines = wall.find_lines();
        wall
    }

    /// How far along the line from `from` the way `flies` a shot ends at a wall of the ship, if it
    /// would leave its own ring or, on ring 1, enter the quiet side from the guns side. None when
    /// it does not. A shot from the quiet side is not stopped by the wall between the sides. A
    /// shot along the line is not stopped. A shot that starts on the line and flies toward the
    /// quiet side ends at once. A shot that would leave its own ring ends at the ring's end.
    pub fn along(&self, from: Vec3, flies: Vec3, reach: f32) -> Option<f32> {
        if flies == Vec3::ZERO {
            return None;
        }
        let leave = self.leave_ring(from, flies, reach);
        let side = self.side_along(from, flies, reach);
        match (leave, side) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    /// True when [`Self::along`] stopped the shot because it would leave its own ring, not because
    /// of the wall between the sides.
    pub fn leaves_ring(&self, from: Vec3, flies: Vec3, reach: f32) -> bool {
        let Some(far) = self.along(from, flies, reach) else { return false };
        self.leave_ring(from, flies, reach).is_some_and(|t| (t - far).abs() < 1e-4)
    }

    fn side_along(&self, from: Vec3, flies: Vec3, reach: f32) -> Option<f32> {
        if self.lines.is_empty() || !self.on_ring1(from.x) {
            return None;
        }
        if let Some(line) = self.line_under(from) {
            return toward_quiet(line, flies).then_some(0.0);
        }
        if self.side_at(from) != Some(Guns::Yes) {
            return None;
        }
        if flies.z.abs() < 1e-8 {
            return None;
        }
        let mut best: Option<f32> = None;
        let round = self.round_m.max(1.0);
        let z0 = from.z;
        let z1 = from.z + flies.z * reach;
        let (z_lo, z_hi) = if z0 < z1 { (z0, z1) } else { (z1, z0) };
        let k0 = ((z_lo - ON_M) / round).floor() as i32 - 1;
        let k1 = ((z_hi + ON_M) / round).ceil() as i32 + 1;
        for line in &self.lines {
            for k in k0..=k1 {
                let z = line.z + k as f32 * round;
                let t = (z - from.z) / flies.z;
                if t <= 0.0 || t > reach {
                    continue;
                }
                let at = from + flies * t;
                if !self.on_ring1(at.x) {
                    continue;
                }
                let after = from + flies * (t + 0.05).min(reach);
                if self.side_at(after) != Some(Guns::Away) {
                    continue;
                }
                if best.is_none_or(|b| t < b) {
                    best = Some(t);
                }
            }
        }
        best
    }

    /// How far along the shot it would leave the ring the muzzle stands on.
    fn leave_ring(&self, from: Vec3, flies: Vec3, reach: f32) -> Option<f32> {
        if flies.x.abs() < 1e-8 {
            return None;
        }
        let ring = self.ring_at_x(from.x);
        let mut best: Option<f32> = None;
        for bound in self.ring1_x {
            let t = (bound - from.x) / flies.x;
            if t < 0.0 || t > reach {
                continue;
            }
            let step = if t + 0.05 < reach { t + 0.05 } else { reach };
            let after = from.x + flies.x * step;
            if t == 0.0 {
                let ahead = from.x + flies.x * 0.05;
                if self.ring_at_x(ahead) == ring {
                    continue;
                }
            } else if self.ring_at_x(after) == ring {
                continue;
            }
            if best.is_none_or(|b| t < b) {
                best = Some(t);
            }
        }
        best
    }

    /// Ring 1 while `x` is on the first ring's floor; ring 2 past its aft end, when the ship has a second ring.
    fn ring_at_x(&self, x: f32) -> u8 {
        if x >= self.ring1_x[0] && x <= self.ring1_x[1] {
            1
        } else if self.ring_count > 1 && x > self.ring1_x[1] {
            2
        } else {
            1
        }
    }

    fn find_lines(&self) -> Vec<Line> {
        let x = (self.ring1_x[0] + self.ring1_x[1]) * 0.5;
        let round = self.floor.round_m();
        let mut lines = Vec::new();
        let mut prev = self.side_at(Vec3::new(x, 0.0, 0.0));
        let mut z = 0.0;
        while z < round {
            z += 1.0;
            let now = self.side_at(Vec3::new(x, 0.0, z as f32));
            if now != prev {
                if matches!((prev, now), (Some(Guns::Yes), Some(Guns::Away)) | (Some(Guns::Away), Some(Guns::Yes))) {
                    let mut lo = z - 1.0;
                    let mut hi = z;
                    for _ in 0..24 {
                        let mid = (lo + hi) * 0.5;
                        if self.side_at(Vec3::new(x, 0.0, mid as f32)) == prev {
                            lo = mid;
                        } else {
                            hi = mid;
                        }
                    }
                    lines.push(Line { z: hi as f32, quiet_positive: now == Some(Guns::Away) });
                }
                prev = now;
            }
        }
        lines
    }

    fn side_at(&self, p: Vec3) -> Option<Guns> {
        let spot = Spot::on(Some(&self.floor), &self.rings, &Homes::default(), p);
        if spot.ring != 1 {
            return None;
        }
        Some(harm_by_place(&self.places, spot).guns)
    }

    fn on_ring1(&self, x: f32) -> bool {
        x >= self.ring1_x[0] && x <= self.ring1_x[1]
    }

    fn line_under(&self, p: Vec3) -> Option<Line> {
        if !self.on_ring1(p.x) {
            return None;
        }
        let round = self.round_m.max(1.0);
        self.lines.iter().copied().find(|line| {
            let mut d = (p.z - line.z).rem_euclid(round);
            if d > round * 0.5 {
                d -= round;
            }
            d.abs() <= ON_M
        })
    }
}

fn toward_quiet(line: Line, flies: Vec3) -> bool {
    if line.quiet_positive { flies.z > 1e-8 } else { flies.z < -1e-8 }
}

#[cfg(test)]
#[path = "wall_tests.rs"]
mod tests;
