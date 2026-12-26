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
    pub reach_m: f64,
    pub along: f64,
    pub closest_m: f64,
}

/// How much of the cloud is within `r` of its middle, of 1 each: at every place it is as full as the square of 1 less the
/// square of `r`, so it is fullest in the middle and has no edge one could see.
fn within(r: f64) -> f64 {
    let q = r * r;
    r * q * (35.0 + q * (15.0 * q - 42.0)) / 8.0
}

/// The `r` that has the share `u` of the cloud within it.
fn shell(u: f64) -> f64 {
    let (mut low, mut high) = (0.0, 1.0);
    // Thirty halvings of 12,500 km are a centimetre.
    for _ in 0..30 {
        let r = 0.5 * (low + high);
        if within(r) < u {
            low = r;
        } else {
            high = r;
        }
    }
    0.5 * (low + high)
}

/// How far out a place may be: what 32-bit centimetres reach.
const REACH_M: f64 = 2.0e7;
/// A place that comes too close to an earlier one is thrown again, this often at most. A cloud of 160,000 with 312 km for
/// each needs 1.8 throws a ship and 17 for the unluckiest.
const THROWS: u64 = 200;
/// What a ship's number is mixed with for its place, apart from all it is drawn for (`super::Draw`).
const PLACE: u64 = 0x50_4C_41_43_45;

/// How close two places come in an orbit, by the straight-line rule the cloud is laid out with: `d` apart on the wheel
/// and `s` along the path, they slide past each other by up to `2 d`.
pub fn closest(a: DVec3, b: DVec3) -> f64 {
    let d = hypot(a.x - b.x, a.y - b.y);
    hypot(d, ((a.z - b.z).abs() - 2.0 * d).max(0.0))
}

impl Cloud {
    /// Err when `all` ships do not fit it.
    pub(super) fn check(&self, all: u32) -> Result<(), String> {
        if !(self.reach_m > 0.0 && self.along > 0.0 && self.closest_m > 0.0) {
            return Err("cloud: its numbers must be above 0".into());
        }
        // Past half the room a ship has, the places that are left run out and a throw seldom finds one.
        let apart = self.apart_m(all);
        if self.closest_m > 0.5 * apart {
            return Err(format!("cloud: {all} ships have {:.0} km each in the middle, and closest_m must be at most half of that", apart / 1e3));
        }
        let out = self.out_m() * self.along.max(1.0);
        if out > REACH_M {
            return Err(format!("cloud: its places reach {:.0} km out and may reach {:.0}", out / 1e3, REACH_M / 1e3));
        }
        Ok(())
    }

    /// How far out across the path the cloud goes. It is a ball drawn `along` times as long along the path, and its ships
    /// slide along the path by up to twice their distance from the hub, so the farthest comes the root of `along` squared
    /// plus 4 times as far as this.
    fn out_m(&self) -> f64 {
        self.reach_m / (self.along * self.along + 4.0).sqrt()
    }

    /// How far apart `all` ships stand in the middle of the cloud, where each has the least room (35 eighths of the ships an even
    /// cloud would have there, as [`within`] says), in the densest even layers of a flat grid (cos 30 of a cube).
    pub fn apart_m(&self, all: u32) -> f64 {
        let out = self.out_m();
        let room = 4.0 / 3.0 * std::f64::consts::PI * self.along * out * out * out / f64::from(all.max(1)) * 8.0 / 35.0;
        cbrt(room / 0.866_025_403_784_438_6)
    }

    /// The first `count` places of `all`, from the middle outward: ours, which is the middle, and the others thrown at random,
    /// no two closer than `closest_m`. A larger `count` never moves the first ones.
    pub fn places(&self, count: u32, all: u32) -> Vec<DVec3> {
        let (near, widest) = (self.closest_m, self.out_m());
        // Boxes to look for neighbours in: two that come within `near` are less than `near` apart on the wheel and
        // less than 2.24 of it along the path.
        let cell = |p: DVec3| [(p.x / near).floor() as i32, (p.y / near).floor() as i32, (p.z / (3.0 * near)).floor() as i32];
        let mut boxes: HashMap<[i32; 3], Vec<DVec3>> = HashMap::with_capacity(count as usize);
        boxes.insert(cell(DVec3::ZERO), vec![DVec3::ZERO]);
        let mut places = Vec::with_capacity(count as usize);
        places.extend((count > 0).then_some(DVec3::ZERO));
        for i in 1..count {
            for throw in 0..THROWS {
                let at = |k: u64| (mix(u64::from(i) + 1, &[PLACE, throw, k]) >> 11) as f64 / (1u64 << 53) as f64;
                // A place on the shell of ship `i`: somewhere in its own share of the room, and any way from the middle.
                let out = widest * shell((f64::from(i - 1) + at(1)) / f64::from(all.max(2) - 1));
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
