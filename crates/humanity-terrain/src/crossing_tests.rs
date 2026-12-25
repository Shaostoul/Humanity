//! TESTS OF THE CORE, TOGETHER WITH TERRAIN (the crate split, 2026-10-31,
//! docs/design/crate-split.md): written beside the core's code, they reach into this crate to do it,
//! so each moved up WHOLE to the lowest crate that may use everything it reaches. Nothing in a test
//! changed but its paths. From dev_travel.rs: the sun and the moon over the ground, placed by the
//! heightmap's latitude and longitude.

use humanity_core::dev_travel::*;
use humanity_core::cosmos::{earth_turn, on_earths_sky};
use humanity_core::dev_travel::fixtures::model_sun_from_earth;
use glam::DVec3;

/// Where a world direction stands over the turning Earth at game hour
/// `hour` on the date `t` (the ground point it is overhead of), through the
/// game's own chain: Earth's turn (`cosmos::earth_turn`), undone, then the
/// terrain's latitude and longitude.
fn ground_point(dir: DVec3, t: f64, hour: f64) -> (f64, f64) {
    crate::planet_heightmap::dir_to_latlon_deg_f64(earth_turn(hour, t).inverse() * dir)
}

/// The sun-frame relation (v0.878), locked against the REAL longitude
/// convention: at game hour H the subsolar longitude must be (12-H)*15
/// degrees. Composes planet_spin_from_time with the same Ry rotation the
/// render applies and the terrain's dir_to_latlon convention, so a
/// handedness change anywhere breaks HERE, not in a night-time surprise.
#[test]
fn spin_puts_the_subsolar_longitude_where_the_clock_says() {
    // A sun direction with nonzero azimuth so phase errors can't hide.
    let sun_world = DVec3::new(0.6, 0.2, 0.75).normalize();
    let sun_az = (-sun_world.z).atan2(sun_world.x);
    for (hour, want_lon_deg) in [
        (12.0, 0.0),
        (18.0, -90.0), // evening at lon 0: subsolar has moved west
        (6.0, 90.0),   // morning at lon 0: subsolar still to the east
        (15.0, -45.0),
    ] {
        let spin = planet_spin_from_time(hour, sun_az);
        // Subsolar direction in the PLANET-LOCAL frame.
        let local = glam::DQuat::from_rotation_y(-spin) * sun_world;
        let (_, lon) = crate::planet_heightmap::dir_to_latlon_deg(
            glam::Vec3::new(local.x as f32, local.y as f32, local.z as f32),
        );
        let diff = (lon as f64 - want_lon_deg).rem_euclid(360.0);
        let diff = diff.min(360.0 - diff);
        assert!(
            diff < 0.01,
            "hour {hour}: subsolar lon {lon} (want {want_lon_deg})"
        );
    }
    // Continuity: one game second of a 24-hour day advances the spin by
    // TAU/86400.
    let a = planet_spin_from_time(10.0, sun_az);
    let b = planet_spin_from_time(10.0 + 24.0 / 86_400.0, sun_az);
    let step = (b - a).rem_euclid(std::f64::consts::TAU);
    assert!(
        (step - std::f64::consts::TAU / 86_400.0).abs() < 1e-12,
        "spin rate must be one turn per game day"
    );
}

/// The sun-clock relation (2026-08-18 incident): the game clock is
/// LON-0 mean solar time, so the local hour at a site is
/// hour + lon/15 - and the ipc camera "time" pin converts the other
/// way (global = local - lon/15). This test drives the FULL chain
/// (latlon_to_dir -> earth_turn -> dot with the sun) at 4 latitudes x 4
/// local hours on 4 dates and demands the astronomical elevation, the
/// Sun's declination in it (2026-12-24; Earth stood upright until then).
/// Feeding the local hour straight in as global (the old HUD/pin
/// behavior) fails the Silverdale-noon cell by ~62 degrees - the test is
/// unfakeable.
#[test]
fn local_solar_time_puts_the_sun_at_the_astronomical_elevation() {
    for t in [827_236_800.0, 835_315_200.0, 845_812_800.0, 851_148_000.0] {
        let sun_world = model_sun_from_earth(t);
        let dec = on_earths_sky(sun_world, t).1;
        for (lat, lon) in [
            (47.645f64, -122.6925f64), // Silverdale (the incident site)
            (0.0, 0.0),                // null island
            (-33.9, 151.2),            // Sydney
            (65.0, -18.4),             // Iceland
        ] {
            for t_local in [6.0f64, 9.0, 12.0, 16.0] {
                // The ipc conversion under test.
                let h_global = (t_local - lon / 15.0).rem_euclid(24.0);
                let d = crate::planet_heightmap::latlon_to_dir(
                    lat as f32, lon as f32,
                );
                let up = earth_turn(h_global, t)
                    * DVec3::new(d.x as f64, d.y as f64, d.z as f64);
                let el_engine =
                    up.normalize().dot(sun_world).asin().to_degrees();
                // Astronomical elevation:
                // sin(el) = sin(lat) sin(dec) + cos(lat) cos(dec) cos(hour_angle).
                let ha = ((t_local - 12.0) * 15.0f64).to_radians();
                let la = lat.to_radians();
                let el_expected =
                    (la.sin() * dec.sin() + la.cos() * dec.cos() * ha.cos()).asin().to_degrees();
                assert!(
                    (el_engine - el_expected).abs() < 0.01,
                    "date {t} lat {lat} lon {lon} local {t_local}: \
                     engine {el_engine:.1} vs astronomical {el_expected:.1}"
                );
            }
        }
    }
}

/// BUG-140 seen from the ground: the Moon crosses an observer's meridian
/// at the hour its phase says, a new Moon at noon, a first quarter at
/// 18:00 (high in the south at dusk), a full Moon at midnight and a last
/// quarter at 06:00. The phase instants are the US Naval Observatory's
/// (https://aa.usno.navy.mil/api/moon/phases/date?date=2026-09-01&nump=12,
/// fetched 2026-10-21, UT), for an observer at longitude 0, so the game
/// clock is their local time. The Moon must stand within 6.5 degrees of
/// the meridian: 2.5 for the model's lunar error (see
/// `cosmos::tests::the_moon_keeps_the_naval_observatory_phases`) and 4 because a
/// phase is an angle along the ecliptic, and Earth's equator leans to it
/// (2026-12-24), so a quarter Moon really is a little early or late. Red
/// check, run: under the mirror a first-quarter Moon crossed at 06:00.
#[test]
fn the_moon_crosses_the_meridian_at_the_hour_its_phase_says() {
    let mut table = String::new();
    let mut worst = 0.0_f64;
    for (when, what, t, transit_hour) in [
        ("2026-10-10 15:50", "New Moon", 844_919_400.0, 12.0),
        ("2026-10-18 16:12", "First Quarter", 845_611_920.0, 18.0),
        ("2026-10-26 04:12", "Full Moon", 846_259_920.0, 0.0),
        ("2026-11-01 20:28", "Last Quarter", 846_836_880.0, 6.0),
    ] {
        let at = |id: &str| {
            humanity_core::cosmos::body_world_position_3d_au(humanity_core::cosmos::find_body(id).expect(id), t)
        };
        let moon = (at("moon") - at("earth")).normalize();
        let (_, lon) = ground_point(moon, t, transit_hour);
        worst = worst.max(lon.abs());
        table.push_str(&format!("\n  {when} {what:<13} at {transit_hour:4.1} h the Moon is over longitude {lon:8.2}"));
    }
    println!("the Moon over the ground at its phase's transit hour:{table}");
    assert!(worst < 6.5, "the Moon is not on the meridian at its phase's hour:{table}");
}

/// THE SUN'S TRACK OVER THE GROUND: on four dates and six game hours the Sun
/// is overhead of the longitude the clock says, `(12 - hour) * 15` degrees,
/// and of the latitude the date says: the equator in March, the Tropic of
/// Cancer in June, the Tropic of Capricorn in December (2026-12-24; the
/// equator all year until Earth leaned).
#[test]
fn the_sun_goes_over_the_ground_by_the_hour_and_the_date() {
    for (date, t, over) in [
        ("2026-03-20 00:00", 827_236_800.0, -0.24),
        ("2026-06-21 12:00", 835_315_200.0, 23.44),
        ("2026-10-21 00:00", 845_812_800.0, -10.62),
        ("2026-12-21 18:00", 851_148_000.0, -23.44),
    ] {
        let sun = model_sun_from_earth(t);
        for hour in [0.0, 6.0, 9.5, 12.0, 18.0, 20.2] {
            let (lat, lon) = ground_point(sun, t, hour);
            let want = (12.0 - hour) * 15.0;
            let off = (lon - want + 540.0).rem_euclid(360.0) - 180.0;
            assert!(off.abs() < 1e-9, "{date} hour {hour}: the sun stands over {lon}, the clock says {want}");
            assert!((lat - over).abs() < 0.1, "{date}: the sun stands over latitude {lat}, not {over}");
        }
    }
}
