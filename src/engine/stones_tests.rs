//! The walls' stones round the eye (stones.rs), on the shipped wall. No GPU: what is chosen, not how it looks.

use super::*;
use humanity_ship::home_fence::{End, Run};
use humanity_ship::home_variety::Finishes;

/// The shipped dry-stone wall, 100 m of it along +x, laid, its kinds' slots numbered by kind and detail.
fn laid() -> Laid {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let shape = Finishes::load(&data).expect("data/homes/finishes.ron").fence_shapes.into_iter().find(|s| s.stones.is_some()).expect("a dry-stone wall");
    let sorts = Stones::load(&data).expect("data/homes/stones.ron");
    let wall = shape.stones.clone().expect("its stones");
    let sort = sorts.sort(&wall.of).expect("its sort");
    let run = Run { from: Vec3::ZERO, along: Vec3::X, len: 100.0, height: 0.9, ends: (End::Open, End::Open), colour: [1.0; 3] };
    let made = Wall { stones: lay(&run, shape.thick_m, &wall, sort), inside: inside(&run, shape.thick_m), fence: FenceRun { run, shape, look: "field_stone".into() } };
    let kinds: Vec<[usize; Detail::ALL.len()]> = (0..sort.count()).map(|k| std::array::from_fn(|d| k * 10 + d)).collect();
    let looks = [("field_stone".to_string(), (1, true)), (wall.inside.clone(), (2, true))].into();
    Laid { kinds: [(wall.of.clone(), kinds)].into(), tile: Some(9999), looks, walls: vec![made], sorts: Some(sorts), ..Laid::default() }
}

const AS_IT_IS: Stands = &|_| (Quat::IDENTITY, Vec3::ZERO);

/// BESIDE A WALL ITS COST IS WHAT WAS STATED, AND PAST ITS REACH THERE IS NONE. From 65 cm off the face of a wall
/// that goes on past the reach both ways: every detail is drawn, no more than a draw for each kind and detail, and
/// the triangles all round and in a view along it are within the budget (the module's own words). Fifty metres
/// off, nothing.
#[test]
fn a_wall_near_by_keeps_to_its_budget() {
    let laid = laid();
    let sort = &laid.sorts.as_ref().expect("the sorts").stones[0];
    let of: Vec<[usize; 4]> = sort.kinds().iter().map(|k| Detail::ALL.map(|d| k.mesh(d).1.len() / 3)).collect();
    let count = |groups: &BTreeMap<Group, Vec<CopyInstance>>| -> usize {
        groups.iter().map(|(&(d, mesh, _), g)| g.len() * if d < DARK { of[mesh / 10][mesh % 10] } else { 2 }).sum()
    };
    let eye = Vec3::new(50.0, 1.5, 0.9);
    let all = laid.groups(eye, AS_IT_IS, &|_, _| true);
    for d in 0..=DARK {
        assert!(all.keys().any(|k| k.0 == d), "nothing is drawn at detail {d}");
    }
    assert!(all.len() <= sort.count() * Detail::ALL.len() + 1, "{} draws", all.len());
    // Looking along it, a view a hundred degrees wide.
    let look = Vec3::new(1.0, -0.3, -0.7).normalize();
    let seen = laid.groups(eye, AS_IT_IS, &|p, r| (p - eye).dot(look) > (p - eye).length() * 0.64 - r);
    let (round, view) = (count(&all), count(&seen));
    let places: usize = seen.values().map(Vec::len).sum();
    eprintln!("a wall from beside it: {round} triangles all round, {view} in view, {places} places in {} draws", seen.len());
    assert!((200_000..700_000).contains(&round) && (100_000..350_000).contains(&view), "{round} triangles all round, {view} in view");
    assert!(places < 5_000, "{places} places");
    assert!(laid.groups(Vec3::new(50.0, 1.5, 50.0), AS_IT_IS, &|_, _| true).is_empty(), "stones are drawn from 50 m off");
}

/// EVERY STONE IS THERE AT EVERY DISTANCE, AND CHANGES WITHOUT A JUMP. Walking away from the wall, a stone on the
/// face toward you is drawn once, or twice where one detail gives way to the next, and then the two share the
/// screen between them; the far face's are not drawn at all.
#[test]
fn a_stone_gives_way_to_its_next_detail_without_a_gap() {
    let laid = laid();
    let near: Vec<&LaidStone> = laid.walls[0].stones.iter().filter(|s| (s.at.x - 50.0).abs() < 0.3 && s.out.z > 0.9).collect();
    assert!(near.len() >= 4, "{} stones in the middle of the wall", near.len());
    for step in 0..380 {
        let eye = Vec3::new(50.0, 1.5, 0.8 + step as f32 * 0.1);
        let drawn = laid.groups(eye, AS_IT_IS, &|_, _| true);
        for s in &near {
            let fades: Vec<f32> = drawn.values().flatten().filter(|c| Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2]) == s.at).map(|c| c.pos_fade[3]).collect();
            match fades.as_slice() {
                [f] => assert!(*f == 0.0 || (s.at - eye).length() > BREAKS_M, "one detail {:.1} m off, faded {f}", (s.at - eye).length()),
                [a, b] => assert_eq!(*a, -*b, "{:.1} m off", (s.at - eye).length()),
                more => panic!("{:.1} m off: drawn {} times", (s.at - eye).length(), more.len()),
            }
        }
    }
    let eye = Vec3::new(50.0, 1.5, 3.0);
    let behind = laid.walls[0].stones.iter().filter(|s| s.out.z < -0.9 && shows(s, eye)).count();
    assert_eq!(behind, 0, "stones of the far face are drawn");
}

/// A stone's place in the wall comes through the home's own turn and place on the ring, stretched as it was laid.
#[test]
fn a_stone_is_placed_by_its_home() {
    let laid = laid();
    let home = (Quat::from_rotation_y(1.2) * Quat::from_rotation_x(0.4), Vec3::new(3.0, -20.0, 7.0));
    let here = laid.groups(Vec3::new(50.0, 1.5, 0.9), AS_IT_IS, &|_, _| true);
    let there = laid.groups(
        home.0 * Vec3::new(50.0, 1.5, 0.9) + home.1,
        &|p| {
            assert_eq!(p.z, 0.0, "it asks for the plate its wall stands on");
            home
        },
        &|_, _| true,
    );
    let mut seen = 0;
    for (a, b) in here.values().flatten().zip(there.values().flatten()) {
        let (p, q) = (Vec3::new(a.pos_fade[0], a.pos_fade[1], a.pos_fade[2]), Vec3::new(b.pos_fade[0], b.pos_fade[1], b.pos_fade[2]));
        assert!((home.0 * p + home.1 - q).length() < 1e-3, "{p:?} went to {q:?}");
        let (t, u) = (Quat::from_array(a.turn), Quat::from_array(b.turn));
        assert!((home.0 * t).dot(u).abs() > 0.9999, "turned otherwise");
        assert_eq!(a.tint, b.tint);
        assert!(a.tint[3] > 1.5, "it carries its stretch");
        seen += 1;
    }
    assert!(seen > 2_000, "{seen} places");
}
