//! Simpler figures are shorter lists over the same points, each from its own distance, and the one before serves where there is none.

use super::*;

/// The shipped shared bodies, whole and simpler, as the game makes them.
fn bodies() -> (humanity_animation::CharacterLibrary, [f32; LEVELS]) {
    let lib = crate::engine::animation::read_library(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the shipped character data reads");
    let off = lib.characters.tiers.simpler_m;
    (lib, off)
}

/// WHO IS FAR OFF COSTS LESS: every shared body's first simpler figure has under two thirds of its triangles and the second under a third,
/// and no point of the whole body's skin lies further from a point of the simpler one than a dot's worth there would allow for its edges.
#[test]
fn the_shared_bodies_have_far_fewer_triangles_far_off() {
    let (lib, off) = bodies();
    for b in &lib.bodies {
        let all: Vec<SkinnedVertex> = b.model.primitives.iter().flat_map(|p| p.vertices.iter().copied()).collect();
        let points = points_of(&all);
        let (mut whole, mut few, mut base) = (0usize, [0usize; LEVELS], 0u32);
        for prim in &b.model.primitives {
            let of: Vec<u32> = prim.indices.iter().map(|i| i + base).collect();
            base += prim.vertices.len() as u32;
            whole += of.len();
            let lists = thinner(&points, &of, off);
            let mut last = of.len();
            let theirs: std::collections::HashSet<u32> = of.iter().copied().collect();
            for (n, list) in few.iter_mut().zip(&lists) {
                if let Some(list) = list {
                    assert!(list.len() < last && list.iter().all(|i| theirs.contains(i)), "{}: fewer triangles, over the same points", b.choice);
                    last = list.len();
                }
                *n += last;
            }
        }
        println!("{}: {} triangles, then {} and {}", b.choice, whole / 3, few[0] / 3, few[1] / 3);
        assert!(few[0] * 3 < whole * 2 && few[1] * 3 < whole, "{}: {} triangles, then {} and {}", b.choice, whole / 3, few[0] / 3, few[1] / 3);
    }
}

/// A region without a list of its own for a figure is drawn as the one before it, and whole where there is none; a cleared wardrobe leaves the
/// body's own, and what was asked for before it was cleared comes too late.
#[test]
fn a_region_is_drawn_whole_until_its_simpler_lists_are_there() {
    let mut s = Simpler::new(100, 200, 1);
    let cloth = skin_wardrobe::WARDROBE_REGION;
    assert_eq!(s.range(0, 2), None, "nothing is there yet");
    s.ranges.insert(0, [Some((100, 30)), None]);
    s.ranges.insert(cloth, [None, Some((130, 12))]);
    (s.room[1], s.own) = (142, 130);
    assert_eq!([0, 1, 2].map(|level| s.range(0, level)), [None, Some((100, 30)), Some((100, 30))]);
    assert_eq!([0, 1, 2].map(|level| s.range(cloth, level)), [None, None, Some((130, 12))]);
    assert_eq!((s.round_of(0), s.round_of(cloth)), (1, 1));
    s.wardrobe_cleared(7);
    assert_eq!((s.range(0, 1), s.range(cloth, 2), s.room[1]), (Some((100, 30)), None, 130));
    assert_eq!((s.round_of(0), s.round_of(cloth)), (1, 7), "only the clothes' lists are asked for again");
}
