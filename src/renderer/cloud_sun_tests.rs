//! The Sun's light on a cloud, at the cloud's own height and place (`cloud_sun_air`, 40-clouds.wgsl).
use super::air_rows;
use crate::renderer::{atmo_luts::{AirParams, OZONE_TAU}, atmosphere::od_to_space};

/// The twin of `cloud_sun_air`: the share of the Sun's light that reaches a place `km` over the ground of a planet of `planet_km`, the
/// Sun's middle at `mu` from straight up there. Black with the planet in the way.
fn sun_air(rows: [[f32; 4]; 2], planet_km: f32, km: f32, mu: f32) -> [f32; 3] {
    let [gas, rest] = rows;
    let r = planet_km + km.max(0.0);
    let air = od_to_space(r, mu, planet_km, gas[3]) / gas[3];
    if air > 1.0e6 {
        return [0.0; 3];
    }
    let haze = od_to_space(r, mu, planet_km, rest[1]) / rest[1];
    let across = r * (1.0 - mu * mu).max(0.0).sqrt() / (planet_km + rest[3]);
    let ozone = rest[2] / (1.0 - across * across).max(1.0e-4).sqrt();
    std::array::from_fn(|c| (-(gas[c] * air + rest[0] * haze + OZONE_TAU[c] * ozone)).exp())
}

fn earth() -> humanity_terrain::planet::PlanetDef {
    ron::from_str(humanity_core::embedded_data::PLANET_EARTH_RON).expect("earth.ron parses")
}

/// The Sun `deg` degrees over the horizon of a place `km` up.
fn on_earth(km: f32, deg: f32) -> [f32; 3] {
    let def = earth();
    sun_air(air_rows(&def), (def.radius / 1000.0) as f32, km, deg.to_radians().sin())
}

/// The clouds ask by a shorter sum than the sky's table (the ozone as one thin layer): it must come to the same light.
#[test]
fn a_cloud_gets_the_sun_through_the_skys_own_air() {
    let (air, shell_m) = AirParams::of(&earth()).expect("Earth has air");
    for km in [0.6, 2.0, 6.0, 12.0] {
        for deg in [90.0, 45.0, 20.0, 10.0, 5.0, 2.0, 1.0, 0.0, -1.0, -2.0, -4.0f32] {
            let r = air.rp + (km as f64 * 1000.0 / shell_m) as f32;
            let sky = air.from_space(r, deg.to_radians().sin());
            let cloud = on_earth(km, deg);
            for c in 0..3 {
                assert!((sky[c] - cloud[c]).abs() < 0.03, "{km} km up, the Sun at {deg}, colour {c}: the sky's air {sky:?}, a cloud's {cloud:?}");
            }
        }
    }
}

/// What the eye knows of an evening: white by day, orange with a low Sun, and the high clouds lit when the low ones are dark.
#[test]
fn a_low_sun_is_orange_and_leaves_the_high_clouds_last() {
    let noon = on_earth(2.0, 70.0);
    assert!(noon[2] > 0.7 * noon[0], "by day a cloud is white: {noon:?}");
    let evening = on_earth(2.0, 4.0);
    assert!(evening[0] > 0.3 && evening[1] < 0.6 * evening[0] && evening[2] < 0.3 * evening[1], "orange: {evening:?}");
    let last = on_earth(2.0, 0.5);
    assert!(last[1] < 0.25 * last[0], "then red: {last:?}");
    let (low, high) = (on_earth(2.0, -2.0), on_earth(11.0, -2.0));
    assert!(low[0] < 1.0e-3 && high[0] > 0.1, "the Sun 2 degrees down: low {low:?}, high {high:?}");
}

/// A planet without air has no colours to give; its rows say so, and the shader then fades by its plain curve.
#[test]
fn a_planet_without_air_gives_no_rows() {
    let mut bare = earth();
    bare.atmosphere_color = None;
    assert_eq!(air_rows(&bare), [[0.0; 4]; 2]);
    assert!(air_rows(&earth())[0][3] > 1.0);
}

/// Every way a cloud is drawn asks for the light at its own place, near by, from afar and at Low.
#[test]
fn every_cloud_asks_for_the_sun_at_its_own_place() {
    let part = |f: &str| std::fs::read_to_string(format!("{}/assets/shaders/pbr/{f}", env!("HUMANITY_REPO_ROOT"))).expect(f);
    let (clouds, made, far) = (part("40-clouds.wgsl"), part("41-cloud-bodies.wgsl"), part("42-cloud-far.wgsl"));
    assert_eq!(clouds.matches("* cloud_sun_at(").count(), 3, "Low's march, its bright rim, and the other clouds' march");
    assert_eq!(made.matches("* cloud_sun_at(").count(), 1, "the made clouds");
    assert_eq!(far.matches("* cloud_sun_at(").count(), 1, "the far view");
    let whole = clouds.clone() + &made + &far;
    assert_eq!(whole.matches("smoothstep(-0.05, 0.3,").count(), 1, "the plain curve is for the Moon and for a planet without air alone");
    let bare = clouds.split("fn layer_sun_energy()").nth(1).expect("layer_sun_energy");
    assert!(bare[..bare.find("\n}").expect("its end")].contains("let sun = bare_sun();"), "the clouds round the camera take the Sun as it is at the camera");
    let o = OZONE_TAU;
    assert!(clouds.contains(&format!("const CLOUD_OZONE: vec3<f32> = vec3<f32>({}, {}, {});", o[0], o[1], o[2])), "another ozone than the sky's");
}
