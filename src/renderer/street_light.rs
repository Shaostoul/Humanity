//! THE STREETS' LAMPS AT ONE SPOT, on the processor (2026-12-25): `street_lamps` of pbr/87-street-lamps.wgsl again, without a
//! surface to fall on.
//!
//! A ring has about 55,000 of them on a regular lattice, so they stand in no list: the spot itself says which are near. Whatever
//! goes by the list of lamps alone knows nothing of them. The eye did (exposure.rs), and on Main Street at midnight it took the
//! night's faint amber for white under the lamps, so a yellow wall came out olive and the paving lilac.

use glam::Vec3;

/// The rows the shader has of them this frame, in the same frame of reference.
#[derive(Debug, Clone, Copy)]
pub(super) struct StreetLight {
    /// `CameraUniforms::street_lamps`.
    pub lamps: [[f32; 4]; 8],
    /// A point of the ring's axis, and the way along it.
    pub axis: Vec3,
    pub along: Vec3,
    pub floor_radius_m: f32,
    /// Where the deck begins and ends along the axis, from that point.
    pub ends_m: [f32; 2],
}

impl StreetLight {
    /// The light of the lamps round `p`, over pi as a plain wall gives it back (`particle_pool::light_at`).
    pub fn at(&self, p: Vec3) -> Vec3 {
        let [lamp, down, lines @ .., evens, shifts] = &self.lamps;
        let (colour, reach) = (Vec3::new(lamp[0], lamp[1], lamp[2]), lamp[3]);
        let (down, high) = (Vec3::new(down[0], down[1], down[2]), down[3]);
        let from_axis = p - self.axis;
        let a = from_axis.dot(self.along);
        let out_there = from_axis - self.along * a;
        let r = out_there.length().max(1.0e-3);
        let over = self.floor_radius_m - r;
        // An eye's places ahead lie on a level while the deck bends up to meet them: 0.8 m in 60.
        if reach <= 0.0 || a < self.ends_m[0] || a > self.ends_m[1] || over > high || over < -1.0 {
            return Vec3::ZERO;
        }
        let fall = out_there / r;
        let round = self.floor_radius_m * fall.dot(down.cross(self.along)).atan2(fall.dot(down));
        // The nearest of what comes every `step`.
        let nearest = |to: f32, step: f32| if step > 0.0 { to - (to / step + 0.5).floor() * step } else { to };
        // Where the spot is from the middle of the nearest town's avenue, then with what that one is wider taken out.
        let [eye_round, group, wider, _] = *evens;
        let from_town = nearest(eye_round + round, group);
        let evened = from_town - from_town.clamp(-wider, wider);
        let mut falls = 0.0;
        for (i, &[to_a, to_round, step_a, step_round]) in lines.iter().enumerate().filter(|(_, l)| l[2] > 0.0) {
            // The nearest along each way, and the next past the spot along the shorter of the two.
            let (x, y) = (nearest(to_a - a, step_a), nearest(to_round - evened, step_round));
            let next = |v: f32, step: f32| if v > 0.0 { v - step } else { v + step };
            let other = if step_round < step_a { (x, next(y, step_round)) } else { (next(x, step_a), y) };
            for (x, y) in [(x, y), other] {
                // Its own place round the ring: a town's avenue's lamps where they stand there, and the width put back.
                let mut stands = evened + y;
                if i > 1 && stands.abs() < 0.5 * step_round {
                    stands += shifts[i - 2];
                }
                let y = stands + if stands == 0.0 { 0.0 } else { stands.signum() * wider } - from_town;
                let up = high - over;
                let far = (x * x + y * y + up * up).sqrt().max(1.0e-3);
                // The shade: all of its light well under it, none level with it.
                let t = (up / far / 0.25).clamp(0.0, 1.0);
                falls += super::light::falloff(far, reach) * t * t * (3.0 - 2.0 * t);
            }
        }
        colour * (falls * std::f32::consts::FRAC_1_PI)
    }
}

/// A colour in one number, 8 bits a channel as its square root: what the ground sends back of the lamps' light
/// (`CameraUniforms::street_lamps` row 6 w; the shader's `street_back` takes it apart).
#[cfg(feature = "native")]
pub(crate) fn packed(c: [f32; 3]) -> f32 {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0).sqrt() * 255.0).round());
    r * 65536.0 + g * 256.0 + b
}

impl super::Renderer {
    /// None by day, off a ring, and while the showcase pin holds the lamps off.
    pub(super) fn street_light(&self) -> Option<StreetLight> {
        let shade = self.ring_shade_now().filter(|_| !self.street_lamps_off && self.street_lamps[0][3] > 0.0)?;
        let [axis, along] = self.ring_light.rows[0].map(|r| Vec3::new(r[0], r[1], r[2]));
        Some(StreetLight { lamps: self.street_lamps, axis, along: along.normalize_or_zero(), floor_radius_m: shade.floor_radius_m, ends_m: shade.ends_m })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A street along x, 2,286 m from the axis, its lamps 4 m high and 20 m apart, 5 m to one side: one overhead, the next, half way
    /// between two and over the lamps. The copy's words are the shader's.
    #[test]
    fn a_spot_on_a_street_has_the_light_of_the_lamps_beside_it() {
        let line = [3.0, 5.0, 20.0, 400.0];
        let street = StreetLight {
            lamps: [[1.0, 0.85, 0.6, 16.0], [0.0, -1.0, 0.0, 4.0], line, [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4]],
            axis: Vec3::Y * 2286.0,
            along: Vec3::X,
            floor_radius_m: 2286.0,
            ends_m: [-1000.0, 1000.0],
        };
        // Down is -y, so round the ring the way it is counted is down x along: +z.
        let at = |x: f32, y: f32, z: f32| street.at(Vec3::new(x, y, z));
        let one = |d: f32, up: f32| {
            let t = (up / d / 0.25).min(1.0);
            super::super::light::falloff(d, 16.0) * t * t * (3.0 - 2.0 * t) * std::f32::consts::FRAC_1_PI
        };
        let near = |a: Vec3, b: f32, what: &str| assert!((a.x - b).abs() < 1e-2 * b && (a.z - 0.6 * a.x).abs() < 1e-6, "{what}: {a}, not {b}");
        near(at(3.0, 0.0, 5.0), one(4.0, 4.0), "under a lamp");
        near(at(23.0, 0.0, 5.0), one(4.0, 4.0), "under the next");
        near(at(13.0, 0.0, 5.0), 2.0 * one((116.0f32).sqrt(), 4.0), "half way between two");
        near(at(3.0, 1.7, 0.0), one((25.0 + 2.3f32 * 2.3).sqrt(), 2.3), "an eye across the street");
        assert_eq!(at(3.0, 4.5, 5.0), Vec3::ZERO, "over the lamps");
        assert_eq!(at(3.0, 0.0, 30.0), Vec3::ZERO, "past their reach");
        assert_eq!(at(1001.0, 0.0, 5.0), Vec3::ZERO, "past the deck's end");
        // The avenues: every eighth is a town's, 4 m wider than the 62.5 m from one to the next allow for, and its lamps stand 0.65 m
        // nearer its middle than the others' do. The eye is 3 m round from the middle of one.
        let avenue = [0.0, -2.05, 20.0, 62.5];
        let evens = [3.0, 504.0, 2.0, 0.0];
        let towns = StreetLight { lamps: [street.lamps[0], street.lamps[1], [0.0; 4], [0.0; 4], avenue, [0.0; 4], evens, [0.65, 0.0, 0.0, 0.0]], ..street };
        let round = |s: f32| {
            let turn = s / 2286.0;
            Vec3::new(0.0, 2286.0 - 2286.0 * turn.cos(), 2286.0 * turn.sin())
        };
        for (s, what) in [(-1.4 - 2.0, "a town's"), (62.5 - 2.05 + 2.0, "the next"), (-62.5 - 2.05 - 2.0, "the one before"), (504.0 - 1.4 - 2.0, "the next town's")] {
            near(towns.at(round(s - 3.0)), one(4.0, 4.0), what);
        }
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-street-lamps.wgsl"));
        for words in ["dot(fall, cross(down.xyz, along)), dot(fall, down.xyz)", "near = to - floor(to / apart + 0.5) * apart", "apart.y < apart.x", "smoothstep(0.0, 0.25, -dot(dir, fall))",
            "u - clamp(u, -evens.z, evens.z)", "at = at + camera.street_lamps[7][i - 4]", "at + sign(at) * evens.z - u"] {
            assert!(shader.contains(words), "the shader no longer says {words:?}: keep this file its copy");
        }
    }

    /// WHAT THE LIT GROUND SENDS BACK UP. One lamp's pool on level ground, each patch of it sending its light back as chalk does,
    /// added up over the pool for a level patch that faces down: the shader's short formula says the same, at every height a body,
    /// a table or a sill has and as far out as the lamp lights.
    /// Seen red 2026-12-25 with the formula at the lamp's own light on the floor (nothing for the height).
    #[test]
    fn the_light_a_lit_street_sends_back_is_its_pool_added_up() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-street-lamps.wgsl"));
        let number = |name: &str| -> f64 {
            let words = format!("const {name}: f32 = ");
            let at = shader.find(&words).unwrap_or_else(|| panic!("the shader has {name}")) + words.len();
            shader[at..].split(';').next().and_then(|v| v.parse().ok()).expect("a number")
        };
        let (back, back_up) = (number("STREET_BACK"), number("STREET_BACK_UP"));
        for words in ["let rise = down.w + STREET_BACK_UP * max(over, 0.0);", "back + back_left * back_left / (1.0 + far2) * rise * inverseSqrt(far2)", "lamp.rgb * (back * STREET_BACK / PI)"] {
            assert!(shader.contains(words), "the shader no longer says {words:?}: change this test with it");
        }
        // A lamp that is no street's has the same sum, one lamp at a time.
        for words in ["let rise = high + STREET_BACK_UP * max(deck.w, 0.0);", "left * left / (1.0 + far2) * rise * inverseSqrt(far2) * STREET_BACK / PI", "let high = above + deck.w;"] {
            assert!(shader.contains(words), "the shader no longer says {words:?}: change this test with it");
        }
        // A street's lamp, a square's and a garden's, how high and how far each lights.
        for (high, reach, street) in [(4.0f64, 16.0f64, true), (3.5, 12.0, false), (2.4, 8.0, false)] {
            let left = |d2: f64| (1.0 - (d2 / (reach * reach)).powi(2)).max(0.0).powi(2) / (1.0 + d2);
            let on_floor = |r2: f64| {
                let d2 = r2 + high * high;
                // (A street lamp's shade lets none out level with it.)
                let t = if street { (high / d2.sqrt() / 0.25).min(1.0) } else { 1.0 };
                left(d2) * t * t * (3.0 - 2.0 * t) * high / d2.sqrt()
            };
            let added_up = |out: f64, h: f64| {
                let (rings, far) = (300, 24.0);
                (0..rings)
                    .map(|i| {
                        let q = (f64::from(i) + 0.5) / f64::from(rings) * far;
                        let round = (q * 8.0).ceil().max(12.0) as i32;
                        let ring: f64 = (0..round).map(|j| (f64::from(j) + 0.5) / f64::from(round) * std::f64::consts::TAU).map(|a| on_floor((out + q * a.cos()).powi(2) + (q * a.sin()).powi(2))).sum();
                        ring / f64::from(round) * h * h / (std::f64::consts::PI * (q * q + h * h).powi(2)) * std::f64::consts::TAU * q * far / f64::from(rings)
                    })
                    .sum::<f64>()
            };
            let (mut off, mut spots) = (0.0, 0);
            // (Seven metres over a garden's lamp comes a seventh of what comes a metre over the ground, and the short formula gives a third of that.)
            for h in [0.3, 1.0, 1.6, 2.5, 4.0, 7.0].into_iter().filter(|h| street || *h < 7.0) {
                let most = added_up(0.0, h);
                for out in [0.0, 2.0, 4.0, 6.0, 8.0, 10.0] {
                    let rise = high + back_up * h;
                    let d2 = out * out + rise * rise;
                    let (short, long) = (back * left(d2) * rise / d2.sqrt(), added_up(out, h));
                    let one = (short - long).abs() / most;
                    assert!(one < if street { 0.18 } else { 0.25 }, "{h} m up, {out} m from under the lamp: {short}, added up {long}");
                    (off, spots) = (off + one, spots + 1);
                }
            }
            assert!(off / f64::from(spots) < if street { 0.06 } else { 0.08 }, "{high} m high: {} off on average", off / f64::from(spots));
        }
    }

    /// The ground's colour comes back out of its one number, to an eighth-bit step of its square root; a colour out of range is held.
    #[cfg(feature = "native")]
    #[test]
    fn a_colour_in_one_number_comes_back() {
        for c in [[0.37f32, 0.33, 0.29], [0.0, 1.0, 0.04], [2.0, -1.0, 0.5]] {
            let n = packed(c) as u32;
            let back = [n >> 16, (n >> 8) & 255, n & 255].map(|v| (v as f32 / 255.0).powi(2));
            for (a, b) in c.iter().zip(back) {
                assert!((a.clamp(0.0, 1.0) - b).abs() < 5e-3, "{c:?} came back as {back:?}");
            }
        }
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-street-lamps.wgsl"));
        assert!(shader.contains("vec3<u32>(packed >> 16u, (packed >> 8u) & 255u, packed & 255u)) / 255.0"), "the shader takes it apart another way");
    }
}
