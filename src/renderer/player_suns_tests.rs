//! The players' suns: what the file may say, that a person's sun is always the same one, and that its colour is real.

use super::*;

fn shipped() -> SunKinds {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(FILE);
    SunKinds::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// ONE SEED IS ONE STAR, in every number of it, and five hundred people have five hundred different ones, of every kind
/// there is, each within what the file says of its kind.
#[test]
fn one_seed_is_one_star_and_no_two_are_alike() {
    let kinds = shipped();
    let stars: Vec<Star> = (0..500).map(|seed| kinds.star(seed).unwrap()).collect();
    assert_eq!(stars, (0..500).map(|seed| kinds.star(seed).unwrap()).collect::<Vec<_>>());
    for (i, a) in stars.iter().enumerate() {
        assert!(stars[..i].iter().all(|b| b.color != a.color || b.pattern != a.pattern), "{i} is somebody else's");
    }
    for k in &kinds.kinds {
        let of: Vec<_> = stars.iter().filter(|s| s.kind == k.name).collect();
        let part = k.chance / kinds.kinds.iter().map(|k| k.chance).sum::<f32>();
        assert!((of.len() as f32 / 500.0 - part).abs() < 0.07, "{} of 500 are a {}, and {part} should be", of.len(), k.name);
        for s in of {
            let within = |v: f32, (low, high): (f32, f32)| (low * 0.999..=high * 1.001).contains(&v);
            assert!(within(s.temperature_k, k.temperature_k) && within(s.across_m / kinds.across_m, k.size), "{s:?}");
            assert!(within(s.turn_s, k.turn_s) && within(s.color.into_iter().fold(0.0, f32::max), k.light), "{s:?}");
            assert!((k.spots.0..=k.spots.1).contains(&s.spots) && s.axis.is_normalized(), "{s:?}");
            assert!(s.spot.iter().zip(s.color).all(|(spot, face)| *spot <= face * 0.9), "its spots are darker: {s:?}");
        }
    }
    assert!(SunKinds::default().star(1).is_none(), "no file, no star");
}

/// THE COLOUR IS THE ONE SOMETHING THAT HOT GLOWS IN: the CIE's own place for 3,000, 6,500 and 10,000 K, to one in two
/// hundred; and hotter is brighter, bluer and less red.
#[test]
fn a_star_glows_as_hot_things_do() {
    for (kelvin, x, y) in [(3000.0, 0.4369, 0.4041), (6500.0, 0.3135, 0.3237), (10_000.0, 0.2807, 0.2884)] {
        let c = observed(kelvin);
        let all: f64 = c.iter().sum();
        assert!((c[0] / all - x).abs() < 0.005 && (c[1] / all - y).abs() < 0.005, "{kelvin} K is at {:.4}, {:.4}", c[0] / all, c[1] / all);
    }
    let tint = |k: f32| {
        let c = black_body(k);
        (c[2] / c[0], c.iter().sum::<f32>())
    };
    for pair in [3000.0, 4000.0, 5772.0, 8000.0, 15_000.0, 30_000.0].windows(2) {
        assert!(tint(pair[0]).0 < tint(pair[1]).0 && tint(pair[0]).1 < tint(pair[1]).1, "{pair:?}");
    }
}

/// A FILE THAT WOULD FLICKER OR MAKES NO SENSE IS REFUSED, in words that say which kind and which number.
#[test]
fn a_file_that_would_flicker_is_refused() {
    let with = |line: &str| {
        SunKinds::parse(&format!(
            "(across_m: 0.05, glow_reach: 2.0, vivid: 1.0, kinds: [(name: \"One\", chance: 1.0, temperature_k: (3000, 4000), size: (1, 1), light: (1, 1), grain: (0, 1), grains: (4, 5), spots: (0, 6), spot_size: (0.1, 0.2), corona: (0, 1), {line})])"
        ))
    };
    assert!(with("turn_s: (30, 60)").is_ok());
    let e = with("turn_s: (2, 60)").unwrap_err();
    assert!(e.contains("One") && e.contains("turn_s") && e.contains("30"), "{e}");
    assert!(with("turn_s: (60, 40)").is_err(), "the larger first");
    assert!(with("turn_s: (30, 60)").is_ok() && SunKinds::parse("(across_m: 0.05, glow_reach: 0.5, vivid: 1.0, kinds: [])").unwrap_err().contains("glow_reach"));
    let none = "(across_m: 0.05, glow_reach: 2.0, vivid: 1.0, kinds: [])";
    assert!(SunKinds::parse(none).is_err());
}

/// THEY STAND WHERE THE MAP SAYS, turned and moved with the home; what is not there is not drawn; and with Reduce motion
/// time passes and nothing turns.
#[test]
fn suns_stand_where_the_map_says_and_turn_slowly() {
    let mut suns = Suns::default();
    let stand = |seed: u64, x: f32, there: f32| Standing { seed, at: Vec3::new(x, 1.0, 0.0), there };
    suns.stand(vec![stand(1, 1.0, 1.0)]);
    let home = (Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), Vec3::new(0.0, 0.0, 100.0));
    assert!(suns.instances(&|_| home, false).is_empty(), "no kinds yet");
    suns.set_kinds(shipped());
    suns.stand(vec![stand(1, 1.0, 1.0), stand(2, 2.0, 0.0), stand(3, 3.0, 0.5)]);
    let first = suns.instances(&|_| home, false);
    assert_eq!(first.len(), 2);
    assert!((Vec3::new(first[0].place[0], first[0].place[1], first[0].place[2]) - Vec3::new(0.0, 1.0, 99.0)).length() < 1e-4, "{:?}", first[0].place);
    assert_eq!(first[1].color[3], 0.5);
    let still = suns.instances(&|_| home, true);
    suns.step(1.0);
    let turned = suns.instances(&|_| home, false)[0].axis[3] - first[0].axis[3];
    assert!(turned > 0.0 && turned <= std::f32::consts::TAU / LEAST_TURN_S, "{turned} in a second");
    assert_eq!(suns.instances(&|_| home, true), still);
}

/// A BALL OF TWENTY FACES, each the same, looking out, its corners the way the card counts a front; the sheet for the
/// glow is before them. And the card reads each number where it was written.
#[test]
fn a_sun_has_twenty_faces_and_the_shader_agrees() {
    let all = corners();
    let (glow, ball) = all.split_at(6);
    assert!(glow.iter().all(|c| c[3] == 0.0) && ball.iter().all(|c| c[3] == 1.0));
    assert_eq!(ball.len(), 20 * 3);
    for f in ball.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::new(f[i][0], f[i][1], f[i][2]));
        let out = Vec3::new(f[0][4], f[0][5], f[0][6]);
        assert!((a.distance(b) - 1.0515).abs() < 1e-3 && (b.distance(c) - 1.0515).abs() < 1e-3, "{a} {b} {c}");
        assert!((b - a).cross(c - a).normalize().dot(out) > 0.999 && a.is_normalized(), "{a} {b} {c}");
    }
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/player_sun.wgsl"));
    let names: Vec<&str> = shader.split("struct In {").nth(1).unwrap().split("};").next().unwrap().lines().filter_map(|l| l.split(')').nth(1)?.trim().split(':').next()).collect();
    assert_eq!(names, ["corner", "out", "place", "color", "axis", "spot", "skin", "more"]);
    assert_eq!(INSTANCE_BYTES as usize, (names.len() - 2) * 16);
    assert!(shader.contains(&format!("vec3<f32>({}, {}, {})", 0.4346, 0.5132, 0.6417)) && crate::renderer::sun_disc::LIMB_ALPHA == [0.4346, 0.5132, 0.6417]);
}
