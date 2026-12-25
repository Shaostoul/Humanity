//! The sea's waves against published numbers and against themselves. Each test was seen red once: the fault is named
//! at its assertion.

use super::*;

fn sea(wind: (f32, f32)) -> (SeaWaves, DVec3) {
    let p = DVec3::new(0.3, 0.7, -0.5).normalize() * 6_371_000.0;
    let mut s = SeaWaves::new(Look::read(), 7, p, 9.81);
    s.blow(p, wind, None, false);
    (s, p)
}

/// Places round `p` on the ground, `far` metres apart.
fn round_about(s: &SeaWaves, p: DVec3, far: f64) -> Vec<DVec3> {
    (0..400).map(|i| p + s.sheet.east * (f64::from(i % 20) * far) + s.sheet.north * (f64::from(i / 20) * far)).collect()
}

fn root_mean_square(v: impl Iterator<Item = f32>) -> f32 {
    let (n, sum) = v.fold((0.0, 0.0), |(n, sum), x| (n + 1.0, sum + x * x));
    (sum / n as f32).sqrt()
}

#[test]
fn the_built_in_file_reads_and_a_wrong_one_is_refused() {
    let l = Look::read();
    assert_eq!(l.band(3).1, l.sizes[2].shortest_m);
    let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/water/sea_waves.ron"));
    assert!(Look::parse(text).is_ok());
    assert!(Look::parse(&text.replace("shortest_m: 0.16", "shortest_m: 0.01")).is_err(), "finer than its points");
    assert!(Look::parse(&text.replace("every_m: 311.0", "every_m: 40.0")).is_err(), "a hole between two sizes");
}

/// The World Meteorological Organization's Beaufort scale gives the height of waves in the open sea: 2 m for 8 to 10.7
/// m/s, 4 m for 13.9 to 17.1, 9 m for 24.5 to 28.4. Here the wind has blown over 300 km, so the strongest raises less.
/// (Red: the weight without its gravity squared.)
#[test]
fn a_wind_raises_waves_as_high_as_the_beaufort_scale_says() {
    let mut l = Look::read();
    l.swell.height_m = 0.0;
    for (wind, low, high) in [(2.0, 0.05, 0.3), (9.4, 1.5, 2.5), (15.5, 3.0, 5.5), (26.0, 6.0, 11.0)] {
        let s = Sea::of(&l, wind, 0.0, 0.0, 9.81);
        let third_highest = 4.0 * s.sums(0.16, 1543.0).0.sqrt();
        assert!((low..high).contains(&third_highest), "{wind} m/s raises {third_highest} m, wanted {low} to {high}");
    }
}

/// (Red: the swell's weight without its square.)
#[test]
fn in_a_calm_only_the_swell_is_left_and_it_is_as_high_as_asked() {
    let mut l = Look::read();
    l.swell.height_m = 2.0;
    let s = Sea::of(&l, 0.0, 0.0, 0.0, 9.81);
    let third_highest = 4.0 * s.sums(0.16, 1543.0).0.sqrt();
    assert!((third_highest - 2.0).abs() < 0.05, "{third_highest}");
}

/// The spread over every way must bring no height of its own. (Red: `spread_whole` without its quarter.)
#[test]
fn the_ways_waves_travel_share_out_their_height_and_add_none() {
    for s in [0.1f32, 0.5, 1.0, 4.0, 9.77, 25.0] {
        let whole: f64 = (0..3600)
            .map(|i| {
                let toward = 0.5 + 0.5 * (f64::from(i) * std::f64::consts::TAU / 3600.0).cos();
                f64::from(spread_whole(s)) * toward.powf(f64::from(s)) * std::f64::consts::TAU / 3600.0
            })
            .sum();
        assert!((whole - 1.0).abs() < 0.004, "s {s}: {whole}");
    }
}

/// The table's waves together are as high as the spectrum says. (Red: `high` made with the whole of the side's square.)
#[test]
fn the_water_that_floats_a_boat_is_as_high_as_its_spectrum() {
    let (s, p) = sea((12.0, 0.0));
    let wanted = s.sea.sums(FELT_M, 1543.0).0.sqrt();
    let got = root_mean_square(round_about(&s, p, 71.0).into_iter().map(|q| s.height_at(q, 500.0)));
    assert!((got / wanted - 1.0).abs() < 0.12, "{got} m against {wanted} m");
}

/// A wave that travels with the wind falls behind where it has passed: where the sea rises along the wind it will sink.
/// (Red: the clock's sign.)
#[test]
fn waves_travel_with_the_wind_and_turn_with_it() {
    for wind in [(10.0f32, 0.0f32), (0.0, 10.0), (-7.0, -7.0)] {
        let (mut s, p) = sea(wind);
        s.look.swell.height_m = 0.0;
        s.blow(p, wind, None, true);
        let along = (s.sheet.east * f64::from(wind.0) + s.sheet.north * f64::from(wind.1)).normalize();
        let across = p.normalize().cross(along);
        let places = round_about(&s, p, 71.0);
        let mut heights = |t: f64, off: DVec3| -> Vec<f32> {
            s.set_clock(100.0 + t);
            places.iter().map(|q| s.height_at(*q + off, 500.0)).collect()
        };
        let now = heights(0.0, DVec3::ZERO);
        let rises = |v: Vec<f32>| -> Vec<f32> { v.iter().zip(&now).map(|(a, b)| a - b).collect() };
        let (later, ahead, aside) = (heights(0.05, DVec3::ZERO), heights(0.0, along * 0.2), heights(0.0, across * 0.2));
        let (later, ahead, aside) = (rises(later), rises(ahead), rises(aside));
        let with = |a: &[f32], b: &[f32]| {
            let both: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
            both / (a.iter().map(|x| x * x).sum::<f32>() * b.iter().map(|x| x * x).sum::<f32>()).sqrt()
        };
        assert!(with(&later, &ahead) < -0.5, "{wind:?}: along {}", with(&later, &ahead));
        assert!(with(&later, &aside).abs() < 0.3, "{wind:?}: across {}", with(&later, &aside));
    }
}

/// (Red: `follow` without its shift.)
#[test]
fn a_new_sheet_leaves_the_waves_where_they_are() {
    let (mut s, p) = sea((10.0, 3.0));
    let there = p + s.sheet.east * 195_000.0;
    let there = there.normalize() * p.length();
    let places: Vec<DVec3> = round_about(&s, there, 9.0);
    let before: Vec<f32> = places.iter().map(|q| s.height_at(*q, 500.0)).collect();
    let old = s.sheet;
    assert!(!s.sheet.follow(there) && s.sheet != old, "a new sheet is laid here");
    // The wind's own way over the new sheet.
    let after: Vec<f32> = places.iter().map(|q| s.height_at(*q, 500.0)).collect();
    let off = root_mean_square(before.iter().zip(&after).map(|(a, b)| a - b));
    assert!(off < 0.1 * root_mean_square(before.into_iter()), "{off} m");
}

/// The clock starts again every 17 minutes. (Red: `rounds` not made whole.)
#[test]
fn the_sea_goes_on_when_the_clock_starts_again() {
    let (mut s, p) = sea((9.0, 0.0));
    s.set_clock(ROUND_S - 0.001);
    let before = s.height_at(p, 500.0);
    s.set_clock(ROUND_S + 0.001);
    assert!((s.height_at(p, 500.0) - before).abs() < 0.02);
}

/// (Red: `breaks_at` given the whole share for each size.)
#[test]
fn a_gale_is_whiter_than_a_breeze_and_a_calm_is_not_white() {
    assert_eq!(white_share(2.0), 0.0);
    assert!((white_share(10.0) - 0.0099).abs() < 0.001, "Monahan's 1% at 10 m/s");
    let at = |u: f32| sea((u, 0.0)).0.breaks_at();
    assert!(at(2.0).iter().all(|b| *b >= 10.0));
    // How far from its middle the squeeze must stray, in its own width: farther in a breeze.
    let strays = |u: f32| {
        let (s, _) = sea((u, 0.0));
        s.breaks_at()[1] / s.sea.sums(12.0, 60.0).1.sqrt()
    };
    assert!(strays(8.0) > strays(20.0) + 0.5, "{} {}", strays(8.0), strays(20.0));
}
