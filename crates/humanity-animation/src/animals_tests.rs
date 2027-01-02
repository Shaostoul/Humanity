use super::*;
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Bodies {
    Bodies::parse(&std::fs::read_to_string(data().join(FILE)).expect("the file is there")).expect("the shipped file reads")
}

/// EVERY BODY IS AN ANIMAL'S of data/creatures.csv, and its model is there.
#[test]
fn animals_shipped_bodies_have_their_creature_and_their_model() {
    let creatures = std::fs::read_to_string(data().join("creatures.csv")).expect("the creatures");
    let all = shipped();
    assert!(all.of("chicken").is_some() && all.of("sheep").is_some());
    for b in &all.bodies {
        assert!(creatures.lines().any(|l| l.split(',').next() == Some(&b.creature)), "{} is no creature", b.creature);
        for model in [Some(&b.model), b.far_model.as_ref()].into_iter().flatten() {
            assert!(data().parent().expect("the repository").join(model).is_file(), "{}: no {model}", b.creature);
        }
    }
}

/// STANDING, IT IS ITS MODEL: no bone has moved a corner.
#[test]
fn animals_stand_as_their_model_does() {
    for b in &shipped().bodies {
        for (i, m) in b.pose(Doing::default()).iter().enumerate() {
            let at = b.joint_at(i) + Vec3::new(0.03, 0.05, 0.02);
            assert!(m.transform_point3(at).distance(at) < 0.004, "{}: joint {i} is {} off", b.creature, m.transform_point3(at).distance(at));
        }
    }
}

/// A FOOT THAT IS DOWN STAYS WHERE IT IS while the animal walks over it, on the ground and never under it.
#[test]
fn animals_feet_on_the_ground_stay_where_they_are() {
    for b in &shipped().bodies {
        for (n, l) in b.legs.iter().enumerate() {
            let (foot, ankle) = (b.bones.len() + 3 * n + 2, Vec3::from(l.ankle));
            let mut planted: Option<Vec3> = None;
            let (mut steps, mut highest) = (0, 0.0_f32);
            for k in 0..400 {
                let walked_m = k as f32 * b.stride_m / 100.0;
                let now = b.pose(Doing { walked_m, walks: 1.0, ..Default::default() })[foot];
                let at = now.transform_point3(ankle) + Vec3::Z * walked_m;
                let down = (walked_m / b.stride_m - l.beat).rem_euclid(1.0) < b.ground_share;
                match (down, planted) {
                    (true, Some(was)) => assert!(at.distance(was) < 0.005, "{}: leg {n} slides {} m", b.creature, at.distance(was)),
                    (true, None) => (planted, steps) = (Some(at), steps + 1),
                    (false, _) => planted = None,
                }
                highest = highest.max(at.y - ankle.y);
                let toe = now.transform_point3(l.toe.into()).y;
                assert!(at.y > ankle.y - 0.005 && toe > -0.006, "{}: leg {n} is in the ground: {} {toe}", b.creature, at.y);
            }
            assert!(steps >= 4 && highest > b.lift_m * 0.9, "{}: leg {n} took {steps} steps, {highest} m high", b.creature);
        }
    }
}

/// ITS MOUTH COMES DOWN TO THE GRASS, with its feet where they were.
#[test]
fn animals_reach_the_ground_to_peck_and_to_graze() {
    for b in &shipped().bodies {
        let pose = b.pose(Doing { low: 1.0, ..Default::default() });
        let head = b.bone("head").expect("a head");
        let mouth = pose[head].transform_point3(b.bones[head].to.into());
        assert!((-0.01..0.08).contains(&mouth.y), "{}: its mouth is {} m up", b.creature, mouth.y);
        for (n, l) in b.legs.iter().enumerate() {
            let at = pose[b.bones.len() + 3 * n + 2].transform_point3(l.ankle.into());
            assert!(at.distance(l.ankle.into()) < 0.006, "{}: foot {n} moved {} m", b.creature, at.distance(l.ankle.into()));
        }
    }
}

/// A CORNER FOLLOWS THE BONE IT IS ON, all of its shares together are one, and no left foot follows a right leg.
#[test]
fn animals_corners_follow_the_bones_they_are_on() {
    for b in &shipped().bodies {
        for (i, (from, to, _)) in b.lines().enumerate() {
            for at in [from.lerp(to, 0.5), to] {
                let (joints, weights) = b.bind(at);
                assert_eq!(weights.iter().map(|w| *w as u32).sum::<u32>(), 65_535);
                let own: u32 = (0..4).filter(|k| joints[*k] as usize == i).map(|k| weights[k] as u32).sum();
                let foot = i >= b.bones.len() && (i - b.bones.len()) % 3 == 2;
                assert!(own > if foot { 40_000 } else { 20_000 }, "{}: bone {i} has {own} of its own middle or end", b.creature);
                if foot {
                    let leg = (i - b.bones.len()) / 3;
                    let others = (0..4).filter(|k| weights[*k] > 0 && joints[*k] as usize >= b.bones.len());
                    assert!(others.clone().all(|k| (joints[k] as usize - b.bones.len()) / 3 == leg), "{}: foot {leg} follows another leg", b.creature);
                }
            }
        }
    }
}

/// A ROW THAT CANNOT MOVE IS REFUSED, with the reason.
#[test]
fn animals_refuse_a_body_that_does_not_hang_together() {
    let text = std::fs::read_to_string(data().join(FILE)).expect("the file is there");
    for (is, other, why) in [("of: Some(\"neck\")", "of: Some(\"horn\")", "head"), ("stride_m: 0.20", "stride_m: 0.0", "stride"), ("(\"neck\", 24.0)", "(\"wing\", 24.0)", "wing")] {
        assert!(text.contains(is), "{is} is in the file");
        let told = Bodies::parse(&text.replacen(is, other, 1)).expect_err(why);
        assert!(told.contains(why), "{told}");
    }
}
