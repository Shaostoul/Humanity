//! The stones of data/homes/stones.ron as they are made (stones.rs).

use super::*;

fn sorts() -> Vec<StoneSort> {
    Stones::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/homes/stones.ron").stones
}

/// Every shipped stone, with its sort.
fn stones() -> Vec<(StoneSort, Stone)> {
    sorts().into_iter().flat_map(|s| s.kinds().into_iter().map(move |k| (s.clone(), k))).collect()
}

/// EVERY STONE IS A STONE AT EVERY DETAIL: every triangle is drawn from outside, no place is farther out than its block
/// and its dents, it fills most of its block, every normal is a direction that looks the way its surface does, and
/// it keeps to the triangles the budget was reckoned with (docs/design/home-grid.md section 13.1).
#[test]
fn every_stone_is_whole_at_every_detail() {
    let all = stones();
    assert!(all.len() >= 24, "{} kinds of stone", all.len());
    let mut bytes = 0;
    for (sort, stone) in &all {
        let deep: f32 = sort.dents.iter().map(|d| d.deep_mm * 0.001).sum();
        for (detail, most) in Detail::ALL.into_iter().zip([5_000, 1_000, 400, 110]) {
            let (verts, indices) = stone.mesh(detail);
            let what = format!("{} {}, {detail:?}", sort.id, stone.seed);
            let out = stone.half + deep + 1e-4;
            for v in &verts {
                let (p, n) = (Vec3::from(v.position), Vec3::from(v.normal));
                assert!(p.abs().cmple(out).all(), "{what}: {p:?} is outside its block of {:?}", stone.half);
                assert!((n.length() - 1.0).abs() < 1e-3, "{what}: a normal of {n:?}");
            }
            let (mut inward, mut volume) = (0, 0.0);
            for t in indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| &verts[t[k] as usize]);
                let [p, q, r] = [a, b, c].map(|v| Vec3::from(v.position));
                let faces = (q - p).cross(r - p);
                let normal = Vec3::from(a.normal) + Vec3::from(b.normal) + Vec3::from(c.normal);
                inward += usize::from(faces.length() > 1e-7 && faces.dot(normal) < 0.0);
                volume += p.dot(q.cross(r)) / 6.0;
            }
            assert!(inward * 50 <= indices.len() / 3, "{what}: {inward} of {} triangles face away from their normals", indices.len() / 3);
            // Its open side, a wall stone's back or an upright one's foot, is flat, and adds what a cone to it holds.
            let block = stone.size().element_product();
            assert!(volume > block * 0.45 && volume < block * 1.1, "{what}: it fills {volume:.4} m3 of a block of {block:.4}");
            assert!(indices.len() / 3 <= most, "{what}: {} triangles", indices.len() / 3);
            bytes += verts.len() * 32 + indices.len() * 4;
        }
    }
    eprintln!("{} kinds of stone: {:.2} MB", all.len(), bytes as f32 / 1e6);
    assert!(bytes < 3_000_000, "{bytes} bytes of stones");
}

/// A THIN STONE IS NOT TURNED INSIDE OUT: one 4 cm deep, thinner than what is seen of a stone's side, still goes
/// from its back to its face without turning round.
#[test]
fn a_thin_stone_is_whole() {
    let mut sort = sorts().remove(0);
    sort.shapes.iter_mut().for_each(|s| s.size_cm.2 = 4.0);
    for stone in sort.kinds() {
        let (verts, indices) = stone.mesh(Detail::Chips);
        let volume: f32 = indices.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].position))).map(|[p, q, r]| p.dot(q.cross(r)) / 6.0).sum();
        let block = stone.size().element_product();
        assert!(volume > block * 0.3 && volume < block * 1.2, "stone {}: {volume:.5} m3 of a block of {block:.5}", stone.seed);
    }
}

/// NO STONE IS A BOX. Its edges are round and soft: a side and the next one meet in the same places and face the
/// same way there, at every detail, so the light runs on over the edge, where a box's sides face two ways; and its
/// corners stand inside the block's. Its surface is dented, by millimetres on average.
#[test]
fn a_stone_has_soft_edges_and_a_dented_face() {
    for (sort, stone) in stones() {
        for detail in Detail::ALL {
            let what = format!("{} {}, {detail:?}", sort.id, stone.seed);
            let mut met: std::collections::HashMap<[u32; 3], Vec3> = Default::default();
            let mut shared = 0;
            for v in stone.mesh(detail).0 {
                let n = Vec3::from(v.normal);
                if let Some(other) = met.insert(v.position.map(f32::to_bits), n) {
                    shared += 1;
                    assert!(other.dot(n) > 0.999, "{what}: a hard edge at {:?}, which faces {other:?} and {n:?}", v.position);
                }
            }
            assert!(shared >= 12, "{what}: its sides meet in {shared} places");
        }
        let what = format!("{} {}", sort.id, stone.seed);
        let bare = Stone { dents: Vec::new(), ..stone.clone() }.mesh(Detail::Dents).0;
        let corner = bare.iter().map(|v| (Vec3::from(v.position) / stone.half).element_product().abs()).fold(0.0, f32::max);
        assert!(corner < 0.95, "{what}: it has the corner of a box");
        let dented = stone.mesh(Detail::Dents).0;
        let off = dented.iter().zip(&bare).map(|(a, b)| (Vec3::from(a.position) - Vec3::from(b.position)).length()).sum::<f32>() / bare.len() as f32;
        assert!((0.001..0.008).contains(&off), "{what}: its dents are {:.1} mm deep on average", off * 1000.0);
    }
}

/// NO TWO STONES OF A SHAPE ARE THE SAME, turned half round or not: their faces lie millimetres apart on average.
#[test]
fn no_two_kinds_are_alike() {
    for sort in sorts() {
        let kinds = sort.kinds();
        for (n, shape) in sort.shapes.iter().enumerate() {
            let of = &kinds[sort.kinds_of(n)];
            assert_eq!(of.len(), shape.kinds as usize);
            for (i, a) in of.iter().enumerate() {
                for b in &of[..i] {
                    let (a, b) = (a.mesh(Detail::Dents).0, b.mesh(Detail::Dents).0);
                    let off = a.iter().zip(&b).map(|(a, b)| (Vec3::from(a.position) - Vec3::from(b.position)).length()).sum::<f32>() / a.len() as f32;
                    assert!(a.len() == b.len() && off > 0.002, "two of the {} {} lie {:.1} mm apart", sort.id, shape.id, off * 1000.0);
                }
            }
        }
    }
}

/// A FILE THAT MAKES NO STONES SAYS WHY.
#[test]
fn a_wrong_stone_is_refused_in_words() {
    let text = std::fs::read_to_string(Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(STONES_FILE)).expect("the file");
    assert!(Stones::parse(&text).is_ok());
    for (from, to, says) in [
        ("round_mm: 10.0", "round_mm: 0.0", "round_mm must be"),
        ("breaks: (4, 7)", "breaks: (7, 4)", "breaks must go"),
        ("all_round: true", "all_round: false", "a shape with all_round"),
        ("deep_mm: 10.0", "deep_mm: 400.0", "deep_mm must be"),
    ] {
        assert!(text.contains(from), "{from} is not in the file");
        let wrong = Stones::parse(&text.replace(from, to)).expect_err(to);
        assert!(wrong.contains(says), "{to}: {wrong}");
    }
}
