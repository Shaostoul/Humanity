//! The sky's light held to what has been measured. The published figures (light falling on level ground
//! under a clear sky with no Moon, far from towns):
//! - sunrise or sunset, 400 lux; the end of civil twilight (the Sun 6 degrees down), 3.4 lux, from the
//!   Electro-Optics Handbook (both as Wikipedia's "Lux" lists them), and "about 0.3 footcandle", 3.2
//!   lux, from the National Research Council's "Night Vision", 1987, chapter 3;
//! - the end of nautical twilight (12 down): under 0.003 footcandle, 0.03 lux, from the same chapter;
//! - a clear night with airglow and stars, 0.002 lux (Schlyter, "Radiometry and photometry in
//!   astronomy");
//! - by day, 10,000 to 25,000 lux in the shade under an open sky and 32,000 to 100,000 in the Sun's own
//!   light (Wikipedia's "Lux" and "Daylight" again).
//! The model is asked to come within a factor of three through the dusk, where the light falls by a
//! factor of 100,000: 1.5 magnitudes, less than a hazy evening differs from a clear one.

use super::*;
use crate::renderer::light::LUX_PER_UNIT;

/// The shipped Earth's air.
fn earth() -> AirParams {
    let def = ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses");
    AirParams::of(&def).expect("Earth has air").0
}

fn lum(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn mu(elevation_deg: f32) -> f32 {
    elevation_deg.to_radians().sin()
}

/// The sky's light on level ground, in lux (without the night's own glow).
fn sky_lux(air: &AirParams, ms: &[[f32; 3]], elevation_deg: f32) -> f32 {
    lum(air.sky_light(air.rp, mu(elevation_deg), ms).level) * std::f32::consts::PI * LUX_PER_UNIT
}

/// THE DUSK IS LIT AS A REAL ONE IS (BUG-141). Until 2026-12-22 the sky went black together when the Sun
/// was 8.6 degrees down, because the march asked where the Sun stood at the camera and not at each
/// place along the way.
#[test]
fn the_ground_gets_the_light_measured_through_a_dusk() {
    let air = earth();
    let ms = air.multiple_scattering();
    let whole = |deg: f32| sky_lux(&air, &ms, deg);
    for (deg, published) in [(-0.83, 400.0), (-6.0, 3.3)] {
        let lux = whole(deg);
        assert!((published / 3.0..published * 3.0).contains(&lux), "the Sun at {deg} degrees: {lux} lux, published {published}");
    }
    let nautical = whole(-12.0);
    assert!((0.002..0.03).contains(&nautical), "12 degrees down: {nautical} lux, published under 0.03");
    let night = NIGHT_SKY * std::f32::consts::PI * LUX_PER_UNIT;
    assert!((0.0002..0.002).contains(&night), "a night with no Moon: {night} lux");
    assert!(whole(-18.0) < night, "the Sun's last light is gone 18 degrees down: {} lux", whole(-18.0));
    // Dimmer with every degree, and never by more than a factor of six: no step, no sudden black.
    let mut last = whole(0.0);
    for deg in 1..=16 {
        let lux = whole(-(deg as f32));
        assert!(lux < last && lux > last / 6.0, "{deg} degrees down: {lux} lux after {last}");
        last = lux;
    }
}

/// A clear day's light is the measured one, the sky's and the Sun's, and most of the sky's is its haze's:
/// until 2026-12-23 the air had a sixth of a clear day's, and the sky over a noon desert was navy.
#[test]
fn a_clear_day_is_as_bright_as_a_real_one() {
    let air = earth();
    for deg in [25.0, 35.0, 50.0, 65.0, 80.0] {
        let sky = sky_lux(&air, &air.multiple_scattering(), deg);
        let sun = lum(air.from_space(air.rp, mu(deg))) * SUN_UNITS * LUX_PER_UNIT;
        assert!((10_000.0..25_000.0).contains(&sky), "the Sun {deg} up: the sky gives {sky} lux");
        assert!((32_000.0..105_000.0).contains(&sun), "the Sun {deg} up: {sun} lux square on");
    }
    // Clean air is bluer and darker, and lets more of the Sun through.
    let clean = AirParams { haze: 0.0, ..air };
    assert!(sky_lux(&clean, &clean.multiple_scattering(), 50.0) < 0.75 * sky_lux(&air, &air.multiple_scattering(), 50.0));
    assert!(lum(clean.from_space(clean.rp, 1.0)) > lum(air.from_space(air.rp, 1.0)));
}

/// By day the sky gives a tenth to a third of the light on open ground, blue.
#[test]
fn a_clear_day_s_shade_is_blue_and_a_part_as_bright() {
    let air = earth();
    let ms = air.multiple_scattering();
    for deg in [20.0, 35.0, 50.0, 65.0, 80.0] {
        let whole = sky_lux(&air, &ms, deg);
        let sun = lum(air.from_space(air.rp, mu(deg))) * mu(deg) * SUN_UNITS * LUX_PER_UNIT;
        let share = whole / (whole + sun);
        assert!((0.1..0.34).contains(&share), "the Sun {deg} up: the sky gives {share} of the light");
        let level = air.sky_light(air.rp, mu(deg), &ms).on_level();
        assert!(level[2] > level[0] * 1.2, "the Sun {deg} up: the shade is not blue, {level:?}");
    }
}

/// THE SEVEN SUMS SAY HOW MUCH LIGHT FALLS ON A WALL: the light on surfaces facing every way, from
/// `SkyLight::on`, against the sky and the ground added up straight over the half each one faces.
/// Ramamoorthi and Hanrahan measured their form at 1% off on average and 9% at worst over real skies; a
/// low Sun's glow is a hard case for it, so a tenth of the brightest side is allowed.
#[test]
fn the_light_on_a_wall_is_the_sky_it_faces() {
    let air = earth();
    let ms = air.multiple_scattering();
    for deg in [70.0, 35.0, 10.0, -3.0, -7.0] {
        let sums = air.sky_light(air.rp, mu(deg), &ms);
        let (rings, round) = (24, 24);
        let mut sky = Vec::new();
        for i in 0..rings {
            let y = (i as f32 + 0.5) / rings as f32;
            for j in 0..round {
                let az = (j as f32 + 0.5) / round as f32 * std::f32::consts::PI;
                let c = air.sky(air.rp, y, az.cos(), mu(deg), &ms).map(|c| c * SUN_UNITS);
                let flat = (1.0 - y * y).sqrt();
                sky.push(([flat * az.cos(), y, flat * az.sin()], c));
            }
        }
        let each = 2.0 * std::f32::consts::PI / (rings * round) as f32;
        // The two halves of the sky are alike, so each direction counts twice, once on either side.
        let straight = |n: [f32; 3]| -> f32 {
            let mut light = 0.0;
            for (d, c) in &sky {
                for side in [d[2], -d[2]] {
                    let facing = n[0] * d[0] + n[1] * d[1] + n[2] * side;
                    // The ground opposite: the same patch of directions turned upside down.
                    let below = n[0] * d[0] - n[1] * d[1] + n[2] * side;
                    light += (lum(*c) * facing.max(0.0) + lum(sums.level) * GROUND_ALBEDO * below.max(0.0)) * each * 0.5;
                }
            }
            light / std::f32::consts::PI
        };
        let ways = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.6, 0.8, 0.0], [-0.6, 0.8, 0.0], [0.0, -1.0, 0.0]];
        let most = ways.iter().map(|n| straight(*n)).fold(0.0, f32::max);
        for n in ways {
            let (got, want) = (lum(sums.on(n[1], n[0])), straight(n));
            assert!((got - want).abs() < 0.10 * most, "the Sun {deg}, facing {n:?}: {got}, added up straight {want}, the brightest side {most}");
        }
        assert!((lum(sums.on(1.0, 0.0)) / lum(sums.on_level()) - 1.0).abs() < 0.05, "the Sun {deg}: up by the sums and level ground differ");
    }
    // A wall that faces the sunset is brighter than its other side, and more orange.
    let sums = air.sky_light(air.rp, mu(-3.0), &ms);
    let (toward, away) = (sums.on(0.0, 1.0), sums.on(0.0, -1.0));
    assert!(lum(toward) > lum(away) * 1.5, "toward {toward:?}, away {away:?}");
    assert!(toward[0] / toward[2] > away[0] / away[2] * 1.1, "toward {toward:?}, away {away:?}");
}

/// A dusk is orange where the Sun went down and blue overhead, and the blue is the ozone's: without
/// it the light overhead, which has crossed a lot of air, has lost its blue (Hulburt 1953).
#[test]
fn a_dusk_is_orange_low_down_and_blue_overhead() {
    let air = earth();
    let ms = air.multiple_scattering();
    let up = air.sky(air.rp, 1.0, 0.0, mu(-6.0), &ms);
    assert!(up[2] > up[0] * 1.5 && up[2] > up[1] * 1.5, "overhead with the Sun 6 down: {up:?}");
    let low = air.sky(air.rp, mu(2.0), 1.0, mu(-6.0), &ms);
    assert!(low[0] > low[2] * 1.5, "over the place the Sun went down: {low:?}");
    let dry = AirParams { ozone: 0.0, ..air };
    let without = dry.sky(dry.rp, 1.0, 0.0, mu(-6.0), &dry.multiple_scattering());
    assert!(up[2] / up[1] > without[2] / without[1] * 1.15, "the ozone makes no difference: {up:?} without {without:?}");
}

/// The Sun's own light: white-gold overhead, red and dim at the horizon, none from under the ground's
/// edge. (`sun_colour` keeps the last light's colour while the disc sinks; `sun_share` takes the light.)
#[test]
fn the_low_sun_is_red_and_its_disc_sinks_behind_the_edge() {
    let air = earth();
    let r = air.rp * (1.0 + 2.0 / 6_371_000.0);
    let high = air.from_space(r, 1.0);
    let low = air.from_space(r, mu(1.0));
    assert!(high[1] > 0.6 && high[0] / high[2] < 1.8, "overhead: {high:?}");
    assert!(low[0] > low[1] * 2.0 && low[1] > low[2] * 2.0, "one degree up: {low:?}");
    assert_eq!(air.from_space(r, mu(-1.0)), [0.0; 3], "from under the edge");
    let set = air.sun_colour(r, mu(-1.0));
    assert!(set[0] > 0.0 && set[0] >= set[1] && set[1] >= set[2], "just gone: {set:?}");

    assert_eq!(sun_share(r, mu(1.0), air.rp), 1.0);
    assert_eq!(sun_share(r, mu(-1.0), air.rp), 0.0);
    let edge = sun_share(air.rp, 0.0, air.rp);
    assert!((edge - 0.5).abs() < 1e-3, "half the disc at the edge: {edge}");
    let (mut last, mut steps) = (1.0, 0);
    for i in 0..=60 {
        let s = sun_share(air.rp, mu(0.30 - 0.01 * i as f32), air.rp);
        assert!(s <= last && last - s < 0.06, "the disc jumps: {last} to {s}");
        steps += (s < last) as i32;
        last = s;
    }
    assert!(steps > 40 && last == 0.0, "the disc never sank");
    // Ten kilometres up the ground's edge lies 3.2 degrees lower, and the Sun is still up.
    let high_up = air.rp * (1.0 + 10_000.0 / 6_371_000.0);
    assert_eq!(sun_share(high_up, mu(-2.5), air.rp), 1.0);
    assert_eq!(sun_share(high_up, mu(-3.7), air.rp), 0.0);
}

/// Any planet's air gives numbers that can be drawn, thin or thick, from the ground, from the top of the
/// air and from outside it, at any hour.
#[test]
fn every_air_gives_light_that_can_be_drawn() {
    let e = earth();
    let mars = AirParams { tint: [0.85, 0.55, 0.35], density_mul: 0.18, ozone: 0.0, haze: 0.01, ..e };
    let thick = AirParams { density_mul: 4.0, haze: 2.0, ..e };
    for air in [e, mars, thick] {
        let ms = air.multiple_scattering();
        assert!(ms.iter().flatten().all(|v| v.is_finite() && *v >= 0.0));
        for r in [air.rp, air.top(), 1.0, 1.4] {
            for v in [-1.0, -0.2, -0.001, 0.0, 0.001, 0.3, 1.0] {
                for s in [-1.0, -0.3, -0.05, 0.0, 0.4, 1.0] {
                    for az in [-1.0, 0.0, 1.0] {
                        let c = air.sky(r, v, az, s, &ms);
                        assert!(c.iter().all(|x| x.is_finite() && *x >= 0.0), "{air:?} r {r} v {v} s {s}: {c:?}");
                    }
                }
            }
        }
    }
}

/// The table keeps the darkest dusk: a 16-bit number holds the fourth root of the light 18 degrees
/// down to a part in a hundred.
#[test]
fn the_table_holds_the_last_of_the_dusk() {
    let light = [1.0e-10, 3.0e-9, 2.0e-2];
    let bits = to_table(light).map(f32_to_f16_bits);
    let back = from_table(bits.map(from_half));
    for c in 0..3 {
        assert!((back[c] / light[c] - 1.0).abs() < 0.01, "{light:?} came back {back:?}");
    }
}

fn from_half(h: u16) -> f32 {
    let man = (h & 0x3ff) as f32;
    match ((h >> 10) & 0x1f) as i32 {
        0 => man * 2f32.powi(-24),
        e => (1.0 + man / 1024.0) * 2f32.powi(e - 15),
    }
}

/// The hand-rolled f16 encoder against known IEEE 754 half values.
#[test]
fn f16_encoding_matches_known_values() {
    assert_eq!(f32_to_f16_bits(0.0), 0x0000);
    assert_eq!(f32_to_f16_bits(1.0), 0x3c00);
    assert_eq!(f32_to_f16_bits(-2.0), 0xc000);
    assert_eq!(f32_to_f16_bits(0.5), 0x3800);
    assert_eq!(f32_to_f16_bits(65504.0), 0x7bff); // largest finite half
    assert_eq!(f32_to_f16_bits(1.0e9), 0x7c00); // overflow -> +inf
    assert_eq!(f32_to_f16_bits(f32::INFINITY), 0x7c00);
    // Round-trip precision inside [0,1]: half has 11 mantissa bits, so error <= 2^-11 relative.
    for i in 0..=100 {
        let x = i as f32 / 100.0;
        let back = from_half(f32_to_f16_bits(x));
        assert!((back - x).abs() <= x.max(0.001) / 1024.0, "x={x} back={back}");
    }
}
