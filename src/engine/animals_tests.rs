use super::*;
use humanity_core::skin_data::SkinnedModelData;

fn data() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A corner of the model where the pose has it, as the card works it out.
fn moved(model: &SkinnedModelData, pose: &[Mat4], i: usize) -> Vec3 {
    let v = &model.primitives[0].vertices[i];
    (0..4).map(|k| pose[v.joints[k] as usize].transform_point3(v.position.into()) * (v.weights[k] as f32 / 65_535.0)).sum()
}

/// EVERY SHIPPED ANIMAL HAS ITS MODEL, its pictures and its bones inside it: standing it is the model itself, on the ground and
/// with its face to the front; walking, grazing and looking round, no corner goes under the ground or far from where it was.
#[test]
fn animals_models_bend_and_stay_whole() {
    let all = read(&data(), 4).expect("the file reads");
    assert!(all.len() >= 2, "{} animals have a model", all.len());
    for k in &all {
        let name = &k.body.creature;
        assert!(matches!(k.look, Some(ModelLook::Surfaced { .. })), "{name}: no pictures of its own");
        let model = bound(&k.body, &k.vertices, &k.indices);
        assert!(model.joints.len() <= 64 && model.primitives[0].vertices.len() == k.vertices.len());
        let box_of = |at: &dyn Fn(usize) -> Vec3| (0..k.vertices.len()).map(at).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let (lo, hi) = box_of(&|i| k.vertices[i].position.into());
        assert!(lo.y.abs() < 0.01, "{name} stands {} m off the ground", lo.y);
        for j in 0..k.body.joints() {
            let at = k.body.joint_at(j);
            assert!(at.cmpge(lo).all() && at.cmple(hi).all(), "{name}: joint {j} at {at} is outside its model");
        }
        let still = k.body.pose(Doing::default());
        let off = (0..k.vertices.len()).map(|i| moved(&model, &still, i).distance(k.vertices[i].position.into())).fold(0.0, f32::max);
        assert!(off < 0.004, "{name}: standing, a corner is {off} m from the model's");
        // What is before it is its head: the farthest corner to the front is nearer the head's bone than any leg's.
        let front = (0..k.vertices.len()).max_by(|&a, &b| k.vertices[a].position[2].total_cmp(&k.vertices[b].position[2])).expect("corners");
        assert!(k.vertices[front].position[1] > hi.y * 0.5, "{name} looks the other way");
        for (walks, low, turned) in [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, -1.0)] {
            for step in 0..12 {
                let pose = k.body.pose(Doing { walked_m: k.body.stride_m * step as f32 / 12.0, walks, low, turned, ..Default::default() });
                let (l, h) = box_of(&|i| moved(&model, &pose, i));
                assert!(l.y > -0.045, "{name}: {} m under the ground at walk {walks}, low {low}, step {step}", -l.y);
                assert!(h.y < hi.y * 1.15 && (h - l).max_element() < (hi - lo).max_element() * 1.5, "{name}: {l} to {h} of {lo} to {hi}");
            }
        }
    }
}

/// WHAT IT DOES FOLLOWS FROM WHERE IT IS TAKEN: it strides while it walks, lifts its head for it, and pecks when it stands.
#[test]
fn animals_walk_as_far_as_they_are_taken_and_peck_when_they_stand() {
    let all = Bodies::parse(&std::fs::read_to_string(data().join(FILE)).expect("the file")).expect("it reads");
    let hen = all.of("chicken").expect("the hen");
    let dt = 1.0 / 60.0;
    let mut m = Moving::new(Vec3::ZERO, 0.0, 77);
    let mut at = Vec3::ZERO;
    for _ in 0..120 {
        at.z += 0.3 * dt;
        m.step(hen, at, 0.0, false, dt);
    }
    assert!((m.doing.walked_m - 0.6).abs() < 1e-3 && m.doing.walks == 1.0 && m.doing.low == 0.0, "{:?}", m.doing);
    let (mut lowest, mut highest, mut scratched) = (1.0_f32, 0.0_f32, [0; 2]);
    for _ in 0..7200 {
        m.step(hen, at, 1.2, false, dt);
        (lowest, highest) = (lowest.min(m.doing.low), highest.max(m.doing.low));
        if let Some((leg, ..)) = m.doing.scrapes {
            scratched[leg] += 1;
        }
    }
    assert!(scratched.iter().all(|s| (20..2400).contains(s)), "two minutes of a hen, and she scratched {scratched:?} sixtieths of a second with each foot");
    assert!(m.doing.walks == 0.0 && (m.yaw - 1.2).abs() < 1e-3, "{m:?}");
    assert!(lowest < 0.05 && highest > 0.95, "its head went from {lowest} to {highest}");
    // At night she settles where she stands, and gets up to walk.
    (0..1200).for_each(|_| m.step(hen, at, 1.2, true, dt));
    assert_eq!((m.doing.rests, m.doing.low, m.doing.turned, m.doing.scrapes), (1.0, 0.0, 0.0, None));
    for _ in 0..90 {
        at.z += 0.3 * dt;
        m.step(hen, at, 1.2, true, dt);
    }
    assert_eq!((m.doing.rests, m.doing.walks), (0.0, 1.0));
    // Put somewhere else at once (the herd spawned anew), it has not run there.
    let before = m.doing.walked_m;
    m.step(hen, at + Vec3::X * 30.0, 1.2, false, dt);
    assert_eq!(m.doing.walked_m, before);
}

/// THE FLOCK LETS YOU THROUGH: an ewe you walk up to steps aside on her feet and no faster than she walks, never through her fence, and goes back to her
/// grass when you have gone.
#[test]
fn animals_step_aside_for_you_and_go_back() {
    let yard = ((-3.0, -20.0), (3.0, 20.0));
    let ewe = || Stands { creature: "sheep".into(), key: 1, at: Vec3::ZERO, turn: Quat::IDENTITY, doing: Doing { low: 1.0, ..Default::default() }, dead: false };
    let (dt, mut a, mut was) = (1.0 / 60.0, Aside::default(), Vec3::ZERO);
    for n in 0..1_800 {
        // Somebody walks by from her right to her left, 40 cm before her, then is gone.
        let feet = [Vec3::new(-6.0 + n as f32 * dt * 1.4, 0.0, 0.4)];
        let mut s = ewe();
        a.step(&mut s, 0.0, 1.4, yard, &feet, dt);
        assert!(s.at.distance(was) <= SHY_PACE * dt + 1e-4, "she went {} m in a frame", s.at.distance(was));
        assert!(s.at.x.abs() <= 3.0 && s.at.z.abs() <= 20.0, "she is out of her yard: {}", s.at);
        if s.at.distance(was) > 2e-3 && n > 300 {
            assert!(s.doing.walks > 0.0, "she slides at {n}");
        }
        was = s.at;
        if n == 300 {
            assert!(s.at.distance(feet[0]) > 0.9, "she stands in them: {} m", s.at.distance(feet[0]));
        }
    }
    assert!(was.length() < 0.01 && a.walks == 0.0 && a.is == 0.0, "she came back to {was}");
    let mut s = ewe();
    a.step(&mut s, 0.0, 1.4, yard, &[], dt);
    assert!(s.doing.low > 0.99, "and grazes");
}

/// QUIET SOUNDS, FEW OF THEM: of six hens round you one is heard now and then, in no fixed time and never two at once; none that pecks, sleeps
/// or is dead, and none from across the street. And every call is a sound there is.
#[test]
fn animals_call_now_and_then() {
    let text = std::fs::read_to_string(data().join(FILE)).expect("the file is there");
    let hen = Bodies::parse(&text).expect("it reads").bodies.into_iter().find(|b| b.creature == "chicken").expect("a hen");
    let voice = hen.voice.expect("she has a voice");
    let sounds = std::fs::read_to_string(data().join("sounds.toml")).expect("the sounds");
    assert!(voice.calls.iter().all(|c| sounds.contains(&format!("[sfx.{c}]"))), "{:?}", voice.calls);
    let stand = |key: u64, doing: Doing, dead: bool| Stands { creature: "chicken".into(), key, at: Vec3::ZERO, turn: Quat::IDENTITY, doing, dead };
    // Ten minutes of them, at 20 pictures a second: when one was heard.
    let listen = |near: &[(f32, Stands)]| {
        let mut calling = Calling::default();
        (0..12_000).filter(|_| calling.heard(near, 0.05, |_| Some(&voice)).is_some()).map(|n| n as f32 * 0.05).collect::<Vec<f32>>()
    };
    let six: Vec<(f32, Stands)> = (0..6).map(|k| (2.0 + k as f32, stand(k, Doing::default(), false))).collect();
    let heard = listen(&six);
    let apart: Vec<f32> = heard.windows(2).map(|w| w[1] - w[0]).collect();
    assert!((30..=130).contains(&heard.len()), "{} calls in ten minutes", heard.len());
    assert!(apart.iter().all(|s| *s >= HUSH_S - 0.1), "two at once: {apart:?}");
    assert!(apart.iter().any(|s| *s > 10.0) && apart.iter().any(|s| *s < 8.0), "they go by a clock: {apart:?}");
    for (why, doing, dead, far) in [
        ("pecks", Doing { low: 1.0, ..Default::default() }, false, 2.0),
        ("sleeps", Doing { rests: 1.0, ..Default::default() }, false, 2.0),
        ("is dead", Doing::default(), true, 2.0),
        ("is far", Doing::default(), false, 30.0),
    ] {
        let near: Vec<(f32, Stands)> = (0..6).map(|k| (far, stand(k, doing, dead))).collect();
        assert!(listen(&near).is_empty(), "one that {why} is heard");
    }
}
