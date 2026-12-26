//! WHERE THE SHIPS OUT THERE FLY (docs/design/ship-generator.md section 12.1): a cloud round our own ship that stays
//! together, because every orbit in it takes exactly as long as ours.
//!
//! A PLACE is three lengths. Seen along our path the fleet turns once an orbit like a wheel, and the first two say where
//! on the wheel a ship is. In elements: its orbit is as long and tilted as the place is far from the hub (its
//! eccentricity and its inclination are both that distance over the orbit's size), and lowest where it crosses our
//! plane. The third says how far ahead of the wheel's hub it flies. While the wheel turns, a ship slides forward and back
//! along the path by up to twice its distance from the hub.
//!
//! WHERE A SHIP IS comes back in THE FRAME THAT TRAVELS with our circle: x away from the planet, y ahead along the
//! path, z square to both, as the orbit turns; metres from the point on the circle where our ship's reference is.
//! Positions are true ones, by Kepler's equation, in f64.

use std::collections::HashMap;

use glam::DVec3;
use serde::Deserialize;

use crate::det_math::{cbrt, hypot, sin_cos};
use crate::town_life::mix;

/// The cloud's rows of `data/ship/test_fleet.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cloud {
    pub apart_m: f64,
    pub along: f64,
    pub closest_m: f64,
}

/// How far out a place may be: what 32-bit centimetres reach.
const REACH_M: f64 = 2.0e7;
/// A place that comes too close to an earlier one is thrown again, this often at most. The shipped cloud needs 1.8 throws
/// a ship and 17 for the unluckiest.
const THROWS: u64 = 200;

/// How close two places come in an orbit, by the straight-line rule the cloud is laid out with: `d` apart on the wheel
/// and `s` along the path, they slide past each other by up to `2 d`.
pub fn closest(a: DVec3, b: DVec3) -> f64 {
    let d = hypot(a.x - b.x, a.y - b.y);
    hypot(d, ((a.z - b.z).abs() - 2.0 * d).max(0.0))
}

impl Cloud {
    /// Err when `most` ships do not fit it.
    pub(super) fn check(&self, most: u32) -> Result<(), String> {
        if !(self.apart_m > 0.0 && self.along > 0.0 && self.closest_m > 0.0) {
            return Err("cloud: its numbers must be above 0".into());
        }
        // Past half the room a ship has, the places that are left run out and a throw seldom finds one.
        if self.closest_m > 0.5 * self.apart_m {
            return Err(format!("cloud: closest_m {} must be at most half of apart_m {}", self.closest_m, self.apart_m));
        }
        let out = self.shell_m(f64::from(most) + 1.0);
        if out * self.along.max(1.0) > REACH_M {
            return Err(format!("cloud: {most} ships reach {:.0} km out and it holds up to {:.0}", out * self.along.max(1.0) / 1e3, REACH_M / 1e3));
        }
        Ok(())
    }

    /// How far out across the path the shell lies that has room for `ships` inside it. The cloud's shells are balls drawn
    /// `along` times as long along the path.
    fn shell_m(&self, ships: f64) -> f64 {
        // The room a ship has in the densest even layers of a flat grid (cos 30 of a cube).
        let room = 0.866_025_403_784_438_6 * self.apart_m * self.apart_m * self.apart_m;
        cbrt(ships * room * 3.0 / (4.0 * std::f64::consts::PI * self.along))
    }

    /// The first `count` places from the middle outward, thrown at random and no two closer than `closest_m`. Ours is the
    /// middle, and keeps the same distance. More places never move the first ones.
    pub fn places(&self, seed: u64, count: u32) -> Vec<DVec3> {
        let near = self.closest_m;
        // Boxes to look for neighbours in: two that come within `near` are less than `near` apart on the wheel and
        // less than 2.24 of it along the path.
        let cell = |p: DVec3| [(p.x / near).floor() as i32, (p.y / near).floor() as i32, (p.z / (3.0 * near)).floor() as i32];
        let mut boxes: HashMap<[i32; 3], Vec<DVec3>> = HashMap::with_capacity(count as usize);
        boxes.insert(cell(DVec3::ZERO), vec![DVec3::ZERO]);
        let mut places = Vec::with_capacity(count as usize);
        for i in 0..count {
            for throw in 0..THROWS {
                let at = |k: u64| (mix(seed, &[u64::from(i), throw, k]) >> 11) as f64 / (1u64 << 53) as f64;
                // A place on the shell of ship `i`: somewhere in its own share of the room, and any way from the middle.
                let out = self.shell_m(f64::from(i) + at(1));
                let up = 2.0 * at(2) - 1.0;
                let (s, c) = sin_cos(std::f64::consts::TAU * at(3));
                let flat = (1.0 - up * up).max(0.0).sqrt();
                let p = DVec3::new(out * flat * c, out * flat * s, self.along * out * up);
                let [x, y, z] = cell(p);
                let free = (x - 1..=x + 1).all(|x| {
                    (y - 1..=y + 1).all(|y| (z - 1..=z + 1).all(|z| boxes.get(&[x, y, z]).is_none_or(|there| there.iter().all(|q| closest(p, *q) >= near))))
                });
                // After the last throw it stands where it fell: two ships too close are better than one missing.
                if free || throw + 1 == THROWS {
                    boxes.entry([x, y, z]).or_default().push(p);
                    places.push(p);
                    break;
                }
            }
        }
        places
    }
}

/// Where a ship is in the frame that travels, and how that changes with each radian our own ship goes on: metres, metres a
/// radian.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moving {
    pub at: DVec3,
    pub per_rad: DVec3,
}

/// The ship at `place`, when our own ship has gone `turn` radians round its circle (`turn_sin_cos` of it) from where the
/// wheel's first direction points. `a_m`: the circle's radius, and half every orbit's length.
///
/// The sums are the orbit's plain ones with the angles that vanish on a circle taken out of them (the eccentric longitude
/// in place of the eccentric anomaly), so a ship near the hub is worked out as well as any.
pub fn moving(place: DVec3, a_m: f64, turn: f64, turn_sin_cos: (f64, f64)) -> Moving {
    // How long the orbit is drawn out, and which way it is lowest.
    let (ex, ey) = (place.x / a_m, place.y / a_m);
    let e = hypot(ex, ey);
    let (cw, sw) = if e > 0.0 { (ex / e, ey / e) } else { (1.0, 0.0) };
    // As much tilted as drawn out.
    let (si, ci) = sin_cos(e);
    // Kepler's equation: f - ex sin f + ey cos f = the mean longitude. Newton's steps from a guess good to e squared;
    // three hold it to a millimetre up to an eccentricity of 0.3.
    let mean = turn + place.z / a_m;
    let (sm, cm) = sin_cos(mean);
    let mut f = mean + ex * sm - ey * cm;
    let (mut sf, mut cf) = sin_cos(f);
    for _ in 0..3 {
        f -= (f - ex * sf + ey * cf - mean) / (1.0 - ex * cf - ey * sf);
        (sf, cf) = sin_cos(f);
    }
    // In the orbit's own plane, from the planet: along where it is lowest, and square to that.
    let (c, s) = (cf * cw + sf * sw, sf * cw - cf * sw);
    let round = (1.0 - e * e).max(0.0).sqrt();
    let (x, y) = (a_m * (c - e), a_m * round * s);
    let faster = 1.0 / (1.0 - e * c);
    let (dx, dy) = (-a_m * s * faster, a_m * round * c * faster);
    // Into the frame that has turned `turn` with us; the orbit's lowest point is where it crosses our plane.
    let (st, ct) = turn_sin_cos;
    let (cr, sr) = (cw * ct + sw * st, sw * ct - cw * st);
    let at = DVec3::new(x * cr - y * ci * sr, x * sr + y * ci * cr, y * si);
    let per_rad = DVec3::new(dx * cr - dy * ci * sr + at.y, dx * sr + dy * ci * cr - at.x, dy * si);
    Moving { at: DVec3::new(at.x - a_m, at.y, at.z), per_rad }
}
