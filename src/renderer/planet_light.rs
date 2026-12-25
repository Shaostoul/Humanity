//! WHAT A PLANET GIVES A SHIP BESIDE IT (2026-12-25): the sunlight it sends back, and its shadow.
//!
//! The world ship holds the disc at its stern at the Sun and rides in its shade, so the Sun lights nothing of it but
//! the disc's back. What lights the rest from outside is Earth, 17 degrees wide from the ship's orbit: about
//! 580 lux at the ship's noon, when the whole day side is before the bow, and nothing at its midnight.
//!
//! How much: a ball that sends the share `albedo` of the light back evenly from every place (Lambert's sphere) gives
//! two thirds of it straight back, falling with the phase as (sin a + (pi - a) cos a) / pi. Earth is no such ball, but
//! from half to nearly full it shines like one with its own albedo: that is how the light of the Moon's dark side is
//! read (Goode and others 2001, "Earthshine observations of the Earth's reflectance": 0.297, and the
//! catalog's 0.306). A thin crescent is brighter than that, and the glint and the clouds of the hour are not in it.
//!
//! Its colour is the body's own on the map, the mean of its picture: for Earth 1.21 times as much blue as green beside
//! sunlight, and measured the same (0.21 magnitudes bluer in B - V than the Sun's 0.65: "The colour of the dark side of the
//! Moon", Astronomy & Astrophysics 563, A38, 2014).

use glam::{DVec3, Vec3};
use humanity_core::cosmos::SolBody;

/// Half the Sun's width from Earth, radians.
const SUN_HALF_WIDE: f64 = 0.004_65;

/// A planet's light where the ship is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanetLight {
    /// The way to its middle, and the sine of half its width as seen from here.
    pub dir: Vec3,
    pub wide: f32,
    /// Its light on a surface that faces it: colour, and how strong, as the Sun's (`key_lights::CELESTIAL_SUN_I`).
    pub rgb: [f32; 3],
    pub strength: f32,
}

impl PlanetLight {
    /// Of `body`, whose middle is `to_planet_m` from here, with the Sun toward `sun_dir`. None inside it.
    pub fn of(body: &SolBody, to_planet_m: DVec3, sun_dir: DVec3) -> Option<Self> {
        let wide = body.radius_km * 1000.0 / to_planet_m.length();
        let dir = to_planet_m.normalize_or_zero();
        if !(wide > 0.0 && wide < 1.0) || sun_dir == DVec3::ZERO {
            return None;
        }
        // How far round from its day side we stand.
        let cos_a = (-dir).dot(sun_dir.normalize()).clamp(-1.0, 1.0);
        let a = cos_a.acos();
        let phase = (a.sin() + (std::f64::consts::PI - a) * cos_a) / std::f64::consts::PI;
        let share = 2.0 / 3.0 * body.albedo * wide * wide * phase;
        let own = body.map_color.map(humanity_core::run_materials::srgb_to_linear);
        let mean = super::light::luminance(own).max(1.0e-3);
        Some(Self {
            dir: dir.as_vec3(),
            wide: wide as f32,
            rgb: std::array::from_fn(|c| super::key_lights::SUN_RGB[c] * own[c] / mean),
            strength: super::key_lights::CELESTIAL_SUN_I * share.max(0.0) as f32,
        })
    }

    /// `CameraUniforms::planet_light`: the way to it, w = the sine of half its width; its light over pi, the unit of
    /// everything that lights the shade.
    pub fn rows(&self) -> [[f32; 4]; 2] {
        let k = self.strength * std::f32::consts::FRAC_1_PI;
        [self.dir.extend(self.wide).to_array(), [self.rgb[0] * k, self.rgb[1] * k, self.rgb[2] * k, 0.0]]
    }
}

/// How much of the Sun is left past a planet of `radius_m` whose middle is `to_planet_m` from here: 1 beside it, 0 in its
/// full shadow, and between them over the half degree the Sun is wide. (The air's red rim is not in it.)
pub fn sun_past_planet(to_planet_m: DVec3, radius_m: f64, sun_dir: DVec3) -> f32 {
    let half = (radius_m / to_planet_m.length().max(1.0)).min(1.0).asin();
    let apart = to_planet_m.normalize_or_zero().dot(sun_dir.normalize_or_zero()).clamp(-1.0, 1.0).acos();
    let most = (half / SUN_HALF_WIDE).min(1.0).powi(2);
    let (from, to) = ((half - SUN_HALF_WIDE).abs(), half + SUN_HALF_WIDE);
    let t = ((apart - from) / (to - from)).clamp(0.0, 1.0);
    (1.0 - most * (1.0 - t * t * (3.0 - 2.0 * t))) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::cosmos;

    /// The ship's orbit's radius, metres.
    const ORBIT_M: f64 = 42_164_000.0;

    fn lux(l: &PlanetLight) -> f32 {
        l.strength * super::super::light::luminance(l.rgb) * super::super::light::LUX_PER_UNIT
    }

    /// EARTH LIGHTS THE SHIP'S BOW AT ITS NOON, about 580 lux of it, a third of that from the side, nothing at midnight;
    /// bluer than the Sun by what was measured.
    #[test]
    fn earth_lights_the_ship_by_its_phase() {
        let earth = cosmos::find_body("earth").expect("earth");
        let sun = DVec3::X;
        let at = |deg: f64| PlanetLight::of(earth, -DVec3::new(deg.to_radians().cos(), 0.0, deg.to_radians().sin()) * ORBIT_M, sun).expect("outside it");
        let noon = at(0.0);
        assert!((560.0..600.0).contains(&lux(&noon)), "at the ship's noon: {} lux", lux(&noon));
        assert!((noon.dir - Vec3::NEG_X).length() < 1.0e-6 && (noon.wide - 0.1511).abs() < 1.0e-3, "before the bow, 17 degrees wide: {noon:?}");
        let side = lux(&at(90.0)) / lux(&noon);
        assert!((side - 0.3183).abs() < 1.0e-3, "half lit it gives 1 / pi of that: {side}");
        assert!(lux(&at(180.0)) < 1.0e-3, "and at midnight nothing: {}", lux(&at(180.0)));
        let sun_rgb = super::super::key_lights::SUN_RGB;
        let bluer = (noon.rgb[2] / noon.rgb[1]) / (sun_rgb[2] / sun_rgb[1]);
        assert!((1.15..1.28).contains(&bluer), "blue beside green, times sunlight's: {bluer}");
        assert_eq!(PlanetLight::of(earth, DVec3::X * 100.0, sun), None, "nothing of the kind from inside it");
    }

    /// EARTH'S SHADOW PASSES OVER THE SHIP around its midnight near an equinox, for 70 minutes, and in June it misses it.
    #[test]
    fn earths_shadow_takes_the_sun_from_the_ship_near_an_equinox() {
        let earth = cosmos::find_body("earth").expect("earth");
        let minutes = |sky: f64| -> f64 {
            let (star, equator) = (cosmos::sun_from_earth(sky), cosmos::earth_equator(sky));
            (0..14_400)
                .map(|k| {
                    let round = f64::from(k) / 14_400.0 * std::f64::consts::TAU;
                    let ship = equator * DVec3::new(round.cos(), 0.0, round.sin()) * ORBIT_M;
                    0.1 * f64::from(1.0 - sun_past_planet(-ship, earth.radius_km * 1000.0, star))
                })
                .sum()
        };
        // 2026-03-20 and 2026-06-21, seconds after J2000.0.
        let day = |unix_days: f64| unix_days * 86_400.0 + 43_200.0 - cosmos::J2000_UNIX_S;
        let (march, june) = (minutes(day(20_532.0)), minutes(day(20_625.0)));
        assert!((67.0..72.0).contains(&march), "at the March equinox {march} minutes of full Sun are lost");
        assert_eq!(june, 0.0, "and in June none");
        let beside = sun_past_planet(DVec3::new(0.0, ORBIT_M, 0.0), 6.371e6, DVec3::X);
        assert_eq!(beside, 1.0, "with Earth to the side the Sun is whole");
        assert_eq!(sun_past_planet(DVec3::X * ORBIT_M, 6.371e6, DVec3::X), 0.0);
        let moon = sun_past_planet(DVec3::X * 4.0e9, 1.737e6, DVec3::X);
        assert!((moon - 0.991).abs() < 0.002, "a small body far off takes only its own share: {moon}");
    }
}
