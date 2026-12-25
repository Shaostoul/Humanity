//! The shipped standing.ron, mistakes in one, who stands how, and the change from one way to another. How each way
//! stands on the shipped bodies: src/engine/animation_standing_tests.rs. Each was seen red first, 2026-12-25, in
//! GitHub's run 51807360991 (a branch that is never merged); what was broken for it is named at each test.

use super::*;
use crate::{fixtures, Animator, Graph, LocomotionInput};

fn shipped() -> String {
    std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/standing.ron")).expect("data/characters/standing.ron")
}

fn grips() -> Grips {
    Grips::parse(&std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/grips.ron")).unwrap()).unwrap()
}

/// A MISTAKE IN THE FILE IS NAMED, never drawn: each of these is one word or number away from the shipped file.
/// Red with the feet's limit at 100 m: "apart_m: ()".
#[test]
fn a_mistake_in_the_file_is_named() {
    let (h, grips, text) = (fixtures::humanoid(), grips(), shipped().replace("\r\n", "\n"));
    let said = |text: &str| Standing::parse(text).and_then(|s| s.check(&h, &grips));
    assert_eq!(said(&text), Ok(()));
    for (from, to, names) in [
        ("apart_m: 0.18", "apart_m: 18.0", "apart_m"),
        ("weight_left: 0.08", "weight_left: 8.0", "weight_left"),
        ("keep_s: (25.0, 70.0)", "keep_s: (70.0, 25.0)", "keep_s"),
        ("id: \"arms_folded\"", "id: \"at_ease\"", "listed twice"),
        ("id: \"at_ease\", often: 3.0,", "id: \"at_ease\", often: 3.0, when: WithSomebody,", "first"),
        ("(at_s: 2.8, takes_s: 0.6)", "(at_s: 0.8, takes_s: 0.6)", "talking"),
        ("(at_s: 18.0, takes_s: 0.8)", "(at_s: 18.0, takes_s: 8.0)", "takes_s"),
        ("\"spine\": (-3.0, 3.0, 0.0)", "\"spline\": (-3.0, 3.0, 0.0)", "spline"),
        ("\"spine\": (-3.0, 3.0, 0.0)", "\"hips\": (-3.0, 3.0, 0.0)", "arms_folded"),
        ("on: \"hips\", at: (-0.172", "on: \"rightHand\", at: (-0.172", "rightHand"),
        ("fingers: (1.0, 0.35, -0.45), grip: \"relaxed\"", "fingers: (1.0, 0.35, -0.45), grip: \"claw\"", "claw"),
        ("sway_m: 0.006", "swing_m: 0.006", "swing_m"),
    ] {
        let wrong = text.replacen(from, to, 1);
        assert_ne!(wrong, text, "{from} is not in the file");
        let e = said(&wrong).expect_err(names);
        assert!(e.contains("standing.ron") && e.contains(names), "{to}: {e}");
    }
}

/// SOMEBODY KEEPS A WAY OF STANDING FOR A WHILE and then takes another, each as often as the file says; one that is not
/// for now is never taken. Red with everybody keeping the first way they took: "another way at 0.00 of the looks".
#[test]
fn everybody_picks_for_themselves_and_now_and_then_again() {
    let s = Standing::parse(&shipped()).unwrap();
    let (mut many, mut changes) = (vec![0.0_f32; s.ways.len()], 0);
    let (people, times) = (200_u64, 100_u64);
    for seed in 0..people {
        let mut was = None;
        for t in 0..times {
            let way = s.way_at(seed * 31, t as f32 * 10.0, &|_| true);
            many[way] += 1.0;
            changes += usize::from(was.is_some_and(|w| w != way));
            was = Some(way);
            assert_eq!(s.ways[s.way_at(seed * 31, t as f32 * 10.0, &|_| false)].when, When::Always);
        }
    }
    let often: f32 = s.ways.iter().map(|w| w.often).sum();
    for (w, n) in s.ways.iter().zip(&many) {
        let (is, wants) = (n / (people * times) as f32, w.often / often);
        assert!((is - wants).abs() < 0.03, "{} is picked {is:.3} of the time, not {wants:.3}", w.id);
    }
    // Ten seconds apart, and one way kept for 25 to 70: no more than a third of the looks find another.
    let share = changes as f32 / (people * times) as f32;
    assert!((0.1..0.34).contains(&share), "another way at {share:.2} of the looks");
}

/// SEEN IN A MIRROR: left and right change places, and what leaned or turned to the left does so to the right.
/// Red with the sides not changing places: a hand pointing (-0.95, -1.0, -0.6) on the same side as before.
#[test]
fn the_other_way_round_is_a_mirror() {
    let s = Standing::parse(&shipped()).unwrap();
    let hip = s.ways.iter().find(|w| w.id == "hand_on_hip").unwrap();
    let (is, was) = (s.whole(hip, 0).mirrored(), s.whole(hip, 0));
    let flip = |t: Three| (-t.0, t.1, t.2);
    assert_eq!(is.points["leftUpperArm"], flip(was.points["rightUpperArm"]));
    assert_eq!(is.hands[0].at, was.hands[1].at.map(flip));
    assert_eq!(is.hands[0].on.as_deref(), Some("hips"));
    assert_eq!(is.bends["spine"], (was.bends["spine"].0, -was.bends["spine"].1, -was.bends["spine"].2));
    let twice = is.mirrored();
    assert_eq!((twice.points, twice.bends), (was.points, was.bends));
}

/// ONE WAY EASES INTO THE NEXT wherever the graph has somebody stand, and only there: over the seconds it was given,
/// never at once, and a change asked for meanwhile waits its turn. A clip whose joint never moves holds one frame of it.
/// Red with a change that takes no time: every look showed the new way in full.
#[test]
fn one_way_of_standing_eases_into_the_next() {
    let h = fixtures::humanoid();
    let (joints, map) = fixtures::body_rig();
    let skel = Skeleton::from_skin(&joints, &map, &h).unwrap();
    let hips = skel.joint_by_role(&h, "hips").unwrap();
    let mut clips = ClipSet::default();
    for (id, deg, speed) in [("walk", 0.0, 1.4), (STAND, 10.0, 0.0), ("stand_other", 50.0, 0.0), ("stand_third", 90.0, 0.0)] {
        let mut rotations = vec![None; skel.joint_count()];
        rotations[hips] = Some(vec![Quat::from_rotation_y(f32::to_radians(deg))]);
        clips.insert(id, Clip { name: id.into(), duration: 1.0, fps: 10.0, frames: 10, looped: true, speed_mps: speed, rotations, translations: vec![None; skel.joint_count()], contacts: Vec::new() });
    }
    let text = r#"(id: "it", initial: "idle", smoothing_s: 0.1, teleport_mps: 14.0, states: [
        (id: "idle", param: Speed, samples: [(at: 0.0, clip: "stand")]),
        (id: "move", param: Speed, samples: [(at: 1.0, clip: "walk")]),
    ], transitions: [(from: ["idle"], to: "move", when: [(param: Speed, test: AbsAbove, value: 0.5)], blend_s: 0.1)])"#;
    let graph = Graph::resolve(&Graph::parse(text).unwrap(), &clips).unwrap();
    let mut anim = Animator::new(&graph);
    let mut pose = Pose::default();
    let mut turned = |anim: &mut Animator, clip: usize, speed: f32| {
        anim.stand_as(clip, 0.5);
        anim.update(&graph, &clips, &skel, &h, &LocomotionInput { speed, ..Default::default() }, 0.05, &mut pose);
        pose.joints[hips].r.to_axis_angle().1.to_degrees()
    };
    assert!((turned(&mut anim, 1, 0.0) - 10.0).abs() < 0.1, "at first they simply stand so");
    let on_the_way: Vec<f32> = (0..10).map(|_| turned(&mut anim, 2, 0.0)).collect();
    assert!(on_the_way[0] < 14.0 && on_the_way.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 8.0), "{on_the_way:?}");
    assert!((on_the_way[9] - 50.0).abs() < 0.1, "{on_the_way:?}");
    // Half way to the third they are asked back: they get there first.
    for _ in 0..5 {
        turned(&mut anim, 3, 0.0);
    }
    let asked_back: Vec<f32> = (0..30).map(|_| turned(&mut anim, 2, 0.0)).collect();
    assert!(asked_back.iter().any(|d| *d > 89.0) && (asked_back[29] - 50.0).abs() < 0.1, "{asked_back:?}");
    // Walking, no way of standing shows.
    let walks: Vec<f32> = (0..10).map(|_| turned(&mut anim, 1, 1.4)).collect();
    assert!(walks[9] < 0.1, "{walks:?}");
}
