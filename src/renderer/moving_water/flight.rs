//! How a thing thrown in a turning ring flies (2026-12-24, docs/design/water-effects.md).
//!
//! Nothing pulls on it: it goes straight on at the speed it left with, while the floor, which turns, comes up
//! to meet it. Seen from the floor that is a fall with a drift: a drop let go 5 m up lands 22 cm behind, a jet 5 m high
//! comes down 88 cm ahead. Worked out from the one straight line and the one turn, so it is exact however long it flies,
//! and arranged so that no two numbers of the ring's own size (2 km) are taken from each other: a millimetre
//! stays a millimetre in 32 bits. On a planet the turn is 0 and it is a plain fall; in a hall without
//! weight the pull is 0 too, and it goes straight on.
//!
//! `flies` in assets/shaders/moving_water/00-water.wgsl is the same sum on the graphics card.

use glam::Vec3;

/// How a place turns and pulls, in the axes of something that stands there with y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// It turns about this line, radians a second. Level: along the ring's axis.
    pub turn: Vec3,
    /// How hard the floor pulls, m/s2.
    pub pull: f32,
}

impl Fall {
    /// A planet's ground, or any place that does not turn as one would notice.
    pub fn plain(pull: f32) -> Self {
        Self { turn: Vec3::ZERO, pull }
    }

    /// Where a thing is `t` seconds after it left `from` at `speed`, and how fast it goes then.
    pub fn flies(&self, from: Vec3, speed: Vec3, t: f32) -> (Vec3, Vec3) {
        let (w, g) = (self.turn.length(), self.pull);
        let axis = if w > 1e-6 { self.turn / w } else { Vec3::Z };
        let on = Vec3::Y.cross(axis);
        let a = w * t;
        let a2 = a * a;
        // (a - sin a) / a^3 and (1 - cos a) / a^2.
        let p = (1.0 - a2 / 10.0 * (1.0 - a2 / 42.0)) / 6.0;
        let q = (1.0 - a2 / 12.0 * (1.0 - a2 / 30.0)) / 2.0;
        let (s, c) = (a * (1.0 - a2 * p), 1.0 - a2 * q);
        let x0 = from.dot(on);
        let (vx, vy) = (speed.dot(on) - w * from.y, speed.y + w * x0);
        let (x, y) = (x0 + vx * t + g * a * t * t * p, from.y + vy * t - g * t * t * q);
        let (ax, ay) = (vx + g * t * a * q, vy - g * t * (1.0 - a2 * p));
        let (x_now, y_now) = (x * c + y * s, y * c - x * s);
        let side = speed.dot(axis);
        (on * x_now + Vec3::Y * y_now + axis * (from.dot(axis) + side * t), on * (ax * c + ay * s + w * y_now) + Vec3::Y * (ay * c - ax * s - w * x_now) + axis * side)
    }

    /// When it comes down through the height `level`, seconds, if it does within `most`.
    pub fn lands(&self, from: Vec3, speed: Vec3, level: f32, most: f32) -> Option<f32> {
        let step = 0.02;
        let mut t = step;
        let mut was = from.y;
        while t <= most {
            let y = self.flies(from, speed, t).0.y;
            if y <= level && y < was {
                let (mut lo, mut hi) = (t - step, t);
                for _ in 0..16 {
                    let mid = 0.5 * (lo + hi);
                    if self.flies(from, speed, mid).0.y > level { lo = mid } else { hi = mid }
                }
                return Some(hi);
            }
            was = y;
            t += step;
        }
        Some(most)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    /// The first ring: 2,286 m, one g on its floor.
    fn ring() -> Fall {
        Fall { turn: Vec3::Z * (9.80665f64 / 2286.0).sqrt() as f32, pull: 9.80665 }
    }

    /// The same flight in 64 bits, the long way round: into the frame that does not turn, straight on, and back.
    fn exact(from: DVec3, speed: DVec3, t: f64) -> DVec3 {
        let (r, w) = (2286.0f64, (9.80665f64 / 2286.0).sqrt());
        let p = DVec3::new(from.x, from.y - r, from.z);
        let v = speed + DVec3::new(-w * p.y, w * p.x, 0.0);
        let q = p + v * t;
        let (s, c) = (w * t).sin_cos();
        DVec3::new(q.x * c + q.y * s, q.y * c - q.x * s + r, q.z)
    }

    #[test]
    fn a_flight_in_the_ring_is_right_to_a_tenth_of_a_millimetre() {
        for (from, speed) in [
            (Vec3::new(0.0, 0.42, 0.0), Vec3::new(0.0, 9.92, 0.0)),
            (Vec3::new(1.5, 0.0, -2.0), Vec3::new(3.0, 12.0, -4.0)),
            (Vec3::new(-2.0, 5.0, 0.0), Vec3::ZERO),
        ] {
            for i in 0..=30 {
                let t = i as f32 * 0.1;
                let (at, goes) = ring().flies(from, speed, t);
                let right = exact(from.as_dvec3(), speed.as_dvec3(), f64::from(t));
                let off = at.as_dvec3().distance(right);
                assert!(off < 1.0e-4, "off by {:.2} mm after {t} s", off * 1000.0);
                let e = 1.0e-4;
                let rate = (exact(from.as_dvec3(), speed.as_dvec3(), f64::from(t) + e) - exact(from.as_dvec3(), speed.as_dvec3(), f64::from(t) - e)) / (2.0 * e);
                assert!(goes.as_dvec3().distance(rate) < 2.0e-3, "after {t} s it goes {goes}, not {rate}");
            }
        }
    }

    #[test]
    fn a_jet_comes_down_ahead_and_a_drop_behind() {
        // Up there it weighs less, but the floor turns away from under it: 5 m take 9.919 m/s and not the 9.903 of a planet.
        let v = 9.919f32;
        let high = (0..100).map(|i| ring().flies(Vec3::ZERO, Vec3::Y * v, i as f32 * 0.02).0.y).fold(0.0, f32::max);
        assert!((high - 5.0).abs() < 0.002, "it goes {high} m high");
        let t = ring().lands(Vec3::ZERO, Vec3::Y * v, 0.0, 5.0).expect("it comes down");
        let x = ring().flies(Vec3::ZERO, Vec3::Y * v, t).0.x;
        assert!((x - 0.8815).abs() < 0.002, "5 m up it lands {x} m on, not 0.8815");
        let t = ring().lands(Vec3::Y * 5.0, Vec3::ZERO, 0.0, 5.0).expect("it falls");
        let x = ring().flies(Vec3::Y * 5.0, Vec3::ZERO, t).0.x;
        assert!((x + 0.221).abs() < 0.002, "let go 5 m up it lands {x} m on, not -0.221");
    }

    #[test]
    fn without_a_turn_it_only_falls_and_without_weight_it_goes_on() {
        let (at, goes) = Fall::plain(9.8).flies(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 0.0, -1.0), 0.5);
        assert!(at.distance(Vec3::new(1.5, 2.0 - 1.225, 2.5)) < 1e-5 && goes.distance(Vec3::new(1.0, -4.9, -1.0)) < 1e-5);
        let (at, goes) = Fall::plain(0.0).flies(Vec3::ZERO, Vec3::X, 10.0);
        assert_eq!((at, goes), (Vec3::X * 10.0, Vec3::X));
        assert_eq!(Fall::plain(0.0).lands(Vec3::Y, Vec3::X, 0.0, 3.0), None);
    }
}
