//! Tests of living_strings.rs: the colored glass over the towns' avenues, on the shipped files and the shipped ship. Its picture is taken
//! with the living lines' (living_lines_tests.rs, `snapshot_glass_strings`).

use humanity_core::embedded_data::MARKS_LIVING_RON;
use humanity_ship::street_lamps::StreetLamps;

use super::*;
use crate::engine::living_lines::Living;
use crate::engine::way_tracks::tests::{eye_at, floor_of, laid as lines};

fn shipped() -> (Living, StreetLamps) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    (Living::parse(MARKS_LIVING_RON).expect("the shipped file reads"), StreetLamps::load(&data).expect("the shipped lamps read"))
}

/// IT HANGS FROM LAMP TO LAMP, OVER EVERYBODY'S HEAD: along Main Street, from one side to the other and back without a gap, and lower than
/// 2.8 m is nothing, however far it sways.
/// Seen red (2026-12-26) with every second wire left out: "only 9 wires over 170 m of Main Street"
#[test]
fn glass_hangs_from_lamp_to_lamp_over_everybodys_head() {
    let (living, lamps) = shipped();
    let (plan, ..) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let eye = eye_at(g, f, g.length_m * 0.5, 0.0, 1.7);
    let s = &living.strings[0];
    let ways = lamps.across(g, f, eye, s.seen_m);
    assert!(ways.len() >= 16, "only {} wires over {} m of Main Street", ways.len(), 2.0 * s.seen_m);
    for two in ways.windows(2) {
        assert!(two[0].feet[1].distance(two[1].feet[0]) < 1.0e-6, "a wire ends where none begins: {two:?}");
    }
    let mut posts = Vec::new();
    lamps.near(g, f, eye, |p| posts.push(p.foot));
    for way in &ways {
        for foot in way.feet {
            assert!(posts.iter().any(|p| p.distance(foot) < 1.0e-6), "no lamp stands at {foot}");
        }
        // How far its lowest corner hangs under the hook, by the piece's own parts.
        let reach = |piece: usize| {
            let thing = &living.things[&s.pieces[piece].is];
            let shapes = crate::engine::miniatures::shapes(&thing.parts, crate::engine::living_strips::CM, false);
            shapes.values().flat_map(|s| s.points.iter().map(|p| Vec3::from(p.position))).collect::<Vec<_>>()
        };
        let corners: Vec<Vec<Vec3>> = (0..s.pieces.len()).map(reach).collect();
        for how in [&s.real, &s.show] {
            let hung = s.on(how, way, Some(1234.5));
            assert!(hung.len() >= 4, "{} pieces on a wire", hung.len());
            for p in hung {
                let up = DVec3::new(0.0, -p.light.y, -p.light.z).normalize();
                let high = (p.at - p.light).dot(up);
                let lowest = corners[p.piece].iter().map(|c| (p.turned * (*c * how.size)).y).fold(0.0f32, f32::min);
                assert!(high + f64::from(lowest) > 2.8, "{} hangs {:.2} m over the street", s.pieces[p.piece].is, high + f64::from(lowest));
            }
        }
    }
}

/// ONLY OVER THE TOWNS' AVENUES: an avenue between two towns has none, nor has a street.
/// Seen red (2026-12-26) with wires over every avenue: "left: [Across { feet: [DVec3(2082.16, -2221.654864218497, 676.5955639032736), …", "right: []"
#[test]
fn glass_hangs_in_towns_alone() {
    let (_, lamps) = shipped();
    let (plan, ..) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let between = g.ways_round().from_evened(3.0 * g.block_pitch_m);
    assert!(!g.ways_round().is_town(3), "the third avenue is no town's");
    let mut posts = 0;
    let eye = eye_at(g, f, g.length_m * 0.5, between, 1.7);
    lamps.near(g, f, eye, |_| posts += 1);
    assert!(posts > 10, "it has lamps");
    assert_eq!(lamps.across(g, f, eye, 85.0), Vec::new());
}

/// THE SAME FOR EVERYBODY, AND IT NEVER FLICKERS: whoever looks, from wherever, sees the same glass on a wire; it sways there and back in
/// two seconds or more, so at most once a second to either side; and for less motion it hangs still.
/// Seen red (2026-12-26) with a sway five times as quick: "piece 0 passes its rest 90 times a minute"
#[test]
fn glass_sways_slowly_and_the_same_for_everybody() {
    let (living, lamps) = shipped();
    let (plan, ..) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let s = &living.strings[0];
    let from = |along: f64| lamps.across(g, f, eye_at(g, f, g.length_m * 0.5 + along, 0.0, 1.7), 40.0);
    let (here, there) = (from(0.0), from(30.0));
    let both: Vec<_> = here.iter().filter_map(|a| there.iter().find(|b| b.number == a.number).map(|b| (a, b))).collect();
    assert!(both.len() >= 3, "both see {} of the wires", both.len());
    for (a, b) in both {
        assert_eq!(s.on(&s.show, a, Some(77.0)), s.on(&s.show, b, Some(77.0)));
    }
    let way = &here[0];
    let still = s.on(&s.show, way, None);
    let turned = |now_s: f64| -> Vec<f32> { s.on(&s.show, way, Some(now_s)).iter().zip(&still).map(|(a, b)| a.turned.angle_between(b.turned).to_degrees()).collect() };
    // How often in a minute one piece passes the way it hangs at rest: twice for there and back.
    for n in 0..still.len() {
        let side = |now_s: f64| (s.on(&s.show, way, Some(now_s))[n].light - still[n].light).dot(DVec3::X);
        let passes = (0..600).filter(|k| side(f64::from(*k) * 0.1).signum() != side(f64::from(*k + 1) * 0.1).signum()).count();
        assert!((10..=60).contains(&passes), "piece {n} passes its rest {passes} times a minute");
    }
    assert!((0..60).map(|k| turned(f64::from(k)).into_iter().fold(0.0, f32::max)).fold(0.0, f32::max) > 0.8 * s.show.sways, "it sways");
}

/// ITS LIGHT LIES UNDER IT, in its own outer color, and a color goes to the shader and back as good as it was.
/// Seen red (2026-12-26) with the light in the glass's inner color: "left: [1.0, 0.84, 0.46]", "right: [0.02, 0.64, 0.7]"
#[test]
fn glass_throws_its_own_color_under_it() {
    let (living, lamps) = shipped();
    let (plan, ..) = lines();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let s = &living.strings[0];
    let way = lamps.across(g, f, eye_at(g, f, g.length_m * 0.5, 0.0, 1.7), 40.0)[0];
    let (_, up, ahead) = frame(&way);
    for how in [&s.real, &s.show] {
        for p in s.on(how, &way, Some(9.0)) {
            let c = s.cast(how, (up, ahead), &p, 1.0);
            let aside = (c.at - p.at) - up * (c.at - p.at).dot(up);
            assert!(aside.length() <= how.light.wanders_m + 0.02, "its light lies {} m aside", aside.length());
            assert_eq!(c.dye, s.dyes[p.dye].0);
            let bits = dye_bits(c.dye);
            assert!(bits < 1 << 15, "a mark carries fifteen bits");
            for (n, v) in c.dye.iter().enumerate() {
                let back = (f32::from(bits >> (5 * n) & 31) / 31.0).powi(2);
                assert!((back - v).abs() < 0.035, "{v} came back as {back}");
            }
        }
    }
}

/// A file that would hang glass at somebody's head, or make it flicker, is refused with the reason.
/// Seen red (2026-12-26) with any time to sway in taken: "sways: 7.0, every_s: 0.5: Living { uses: Show, …"
#[test]
fn glass_strings_say_what_is_wrong() {
    let broken = |from: &str, to: &str| {
        let text = MARKS_LIVING_RON.replacen(from, to, 1);
        assert_ne!(text, MARKS_LIVING_RON, "{from} is in the file");
        Living::parse(&text).expect_err(to)
    };
    for (from, to, why) in [
        ("high_m: 3.8", "high_m: 2.9", "over everybody's head"),
        ("sways: 7.0, every_s: 6.0", "sways: 7.0, every_s: 0.5", "would flicker"),
        ("( is: \"glass_bell\"", "( is: \"glass_bel\"", "no thing is called glass_bel"),
        ("dyed: (\"glass\", \"glass_heart\")", "dyed: (\"glass\", \"glas_heart\")", "no finish is called glas_heart"),
    ] {
        let said = broken(from, to);
        assert!(said.contains(why), "{to}: {said}");
    }
}
