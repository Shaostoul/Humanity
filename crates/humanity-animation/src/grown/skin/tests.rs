//! The skins of grown bodies, held to what one can tell a skin by.

use std::collections::HashMap;

use super::*;
use crate::grown::tests::{ask, part, shipped};
use crate::grown::grow_with;
use humanity_core::skin_data::SkinnedModelData;

fn skins() -> Vec<SkinPlan> {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/species/skins");
    let mut all: Vec<_> = std::fs::read_dir(dir).expect("the folder is there").map(|f| f.unwrap().path()).collect();
    all.sort();
    all.iter().map(|p| SkinPlan::from_ron(&std::fs::read_to_string(p).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).collect()
}

fn skin(id: &str) -> SkinPlan {
    skins().into_iter().find(|s| s.id == id).expect("it ships")
}

fn body(id: &str, coarse: f32) -> Grown {
    let plan = shipped().into_iter().find(|p| p.id == id).expect("it ships");
    grow_with(&plan, &ask(&plan, 60.0, "bite", 3), coarse, Some(1.0))
}

fn triangles(p: &SkinnedPrimitiveData) -> impl Iterator<Item = [usize; 3]> + '_ {
    p.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| i as usize))
}

fn count(m: &SkinnedModelData, material: &str) -> usize {
    m.primitives.iter().filter(|p| p.material == material).map(|p| p.vertices.len()).sum()
}

/// A DRESSED BODY IS THE BODY THAT WAS GROWN, with a place on its picture for every point: the same shape, no two pieces of skin on
/// one place of the picture, and all of it on the picture.
#[test]
fn a_dressed_body_keeps_its_shape() {
    const PX: u32 = 256;
    for plan in shipped() {
        let bare = body(&plan.id, 1.6);
        let mut worn = bare.clone();
        let pictures = dress(&mut worn, &skin("hide"), 3, PX, 1);
        assert_eq!((pictures.skin.colour.len(), pictures.skin.surface.len()), ((PX * PX * 4) as usize, (PX * PX * 4) as usize));
        let (was, now) = (part(&bare, "skin"), part(&worn, "skin"));
        assert_eq!(was.indices.len(), now.indices.len());
        let (mut stretched, mut taken, mut twice) = (0, HashMap::new(), 0);
        for (t, b) in triangles(now).enumerate() {
            for c in laid::texels(b.map(|i| glam::Vec2::from(now.vertices[i].uv) * PX as f32)) {
                twice += usize::from(taken.insert(c, t).is_some());
            }
        }
        assert!(twice * 100 < taken.len(), "{}: {twice} of {} texels lie under two triangles", plan.id, taken.len());
        for (a, b) in triangles(was).zip(triangles(now)) {
            for (i, j) in a.iter().zip(b) {
                let (v, w) = (&was.vertices[*i], &now.vertices[j]);
                assert_eq!((v.position, v.normal, v.joints, v.weights), (w.position, w.normal, w.joints, w.weights));
                assert!(w.uv.iter().all(|c| (0.0..=1.0).contains(c)), "{:?} is off the picture", w.uv);
            }
            // A triangle that is long on the body and short on the picture would smear.
            let side = |i: usize, j: usize| {
                let (v, w) = (&now.vertices[b[i]], &now.vertices[b[j]]);
                let uv = |v: &humanity_core::vertex::SkinnedVertex| glam::Vec2::from(v.uv);
                (Vec3::from(v.position).distance(Vec3::from(w.position)), uv(v).distance(uv(w)))
            };
            let (on_body, on_picture) = [side(0, 1), side(1, 2), side(2, 0)].into_iter().fold((0.0_f32, 0.0_f32), |a, s| (a.0.max(s.0), a.1.max(s.1)));
            stretched += usize::from(on_picture < 0.05 * on_body);
        }
        assert_eq!(stretched, 0, "{}", plan.id);
    }
}

/// THE CUTS IN A PICTURE NEVER SHOW: where one point of the skin lies on two pieces of the picture, both say the same.
///
/// RED 2026-12-23: with each piece painted for itself, 646 of 1148 points on a cut differed.
#[test]
fn a_cut_does_not_show() {
    const PX: u32 = 1024;
    let mut b = body("four_legs", 1.6);
    let plain = SkinPlan { layers: vec![look::Layer::Lumps { size: 0.4, high: 0.0, vary: 0.4, hangs: 1.0, dark: 0.0 }], ..skin("hide") };
    let pictures = dress(&mut b, &plain, 3, PX, 1);
    let mut places: HashMap<[u32; 3], Vec<[f32; 2]>> = HashMap::new();
    for v in &part(&b, "skin").vertices {
        places.entry(v.position.map(f32::to_bits)).or_default().push(v.uv);
    }
    // The darkest and the lightest of a texel and those round it: a point lies between texels, and may lie where one lump
    // meets the next.
    let round = |uv: &[f32; 2]| {
        let [x, y] = uv.map(|c| (c * PX as f32) as i32);
        let all = (-1..=1).flat_map(|j| (-1..=1).map(move |i| (x + i, y + j))).filter(|(i, j)| (0..PX as i32).contains(i) && (0..PX as i32).contains(j));
        all.map(|(i, j)| pictures.skin.colour[((j * PX as i32 + i) * 4) as usize]).fold((u8::MAX, 0), |(lo, hi), c| (lo.min(c), hi.max(c)))
    };
    let twice: Vec<Vec<(u8, u8)>> = places.values().filter(|p| p.len() > 1).map(|p| p.iter().map(round).collect()).collect();
    assert!(twice.len() > 200, "{} points lie on a cut", twice.len());
    let off = twice.iter().filter(|c| c.iter().map(|r| r.0).max() > c.iter().map(|r| r.1.saturating_add(3)).min()).count();
    assert!(off * 200 < twice.len(), "{off} of {} points on a cut differ", twice.len());
}

/// ONE CAN TELL WHICH SKIN IT IS: no two skins come out alike, in how light and how rough they are and how much relief they have, and
/// only the ones that should have plates and fur.
///
/// RED 2026-12-23 with all paint is one paint.
#[test]
fn no_two_skins_look_alike() {
    let mut seen: Vec<(String, [f32; 3])> = Vec::new();
    for s in skins() {
        let mut b = body("four_legs", 1.6);
        let pictures = dress(&mut b, &s, 3, 512, 1);
        assert_eq!(count(&b.model, "plate") > 0, s.id == "horn_plate", "{}", s.id);
        assert_eq!(pictures.plate.is_some(), s.id == "horn_plate", "{}", s.id);
        assert_eq!(shapes::TUFTS.iter().any(|t| count(&b.model, t.0) > 0), s.id == "fur", "{}", s.id);
        // A machine is told by its plating.
        let p = pictures.shell.as_ref().unwrap_or(&pictures.skin);
        assert_eq!(pictures.shell.is_some(), s.shell.is_some(), "{}", s.id);
        let n = p.surface.len() as f32 / 4.0;
        let mean = |c: usize, of: &[u8]| of.chunks_exact(4).map(|t| f32::from(t[c]) / 255.0).sum::<f32>() / n;
        let relief = p.surface.chunks_exact(4).map(|t| (f32::from(t[0]) - 128.0).hypot(f32::from(t[1]) - 128.0) / 127.0).sum::<f32>() / n;
        let looks = [mean(1, &p.colour), mean(2, &p.surface), relief];
        for (other, had) in seen.iter().filter(|o| o.0 != "horn_plate" && s.id != "horn_plate") {
            let apart = looks.iter().zip(had).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(apart > 0.05, "{} and {other}: {looks:.3?} against {had:.3?}", s.id);
        }
        seen.push((s.id, looks));
    }
}

/// PLATES LIE ON THE BODY: every one is fixed to one bone, faces outward, covers its back, and stands off the skin by no more than a
/// tenth of its size; and one lies over the next.
///
/// RED 2026-12-23, twice: with a plate 21 cm off the skin, and with the plates inside out.
#[test]
fn plates_lie_on_the_body() {
    // A machine has none: what is hard of it is its own (made.rs).
    for plan in shipped().into_iter().filter(|p| !p.made) {
        let mut b = body(&plan.id, 1.6);
        dress(&mut b, &skin("horn_plate"), 3, 64, 1);
        let plates = part(&b, "plate");
        let s = b.size_m;
        assert!(plates.vertices.iter().all(|v| v.weights == [65535, 0, 0, 0] && usize::from(v.joints[0]) < b.skeleton.joint_count()));
        let mut high = 0;
        for v in &plates.vertices {
            let (at, out) = (Vec3::from(v.position), Vec3::from(v.normal));
            let d = crate::grown::field::field(&b.flesh, at) / s;
            assert!(d < 0.16, "{}: a plate {d:.2} off the skin at {at}", plan.id);
            high += usize::from(d > 0.1);
            assert!(out.is_normalized());
        }
        assert!(high * 20 < plates.vertices.len(), "{}: {high} of {} points stand far off", plan.id, plates.vertices.len());
        // Its top faces the sky, over the middle of its back.
        let back = b.back[1..b.back.len() - 1].iter().map(|j| b.skeleton.rest_model[*j].w_axis.truncate());
        for joint in back {
            let over: Vec<f32> = triangles(plates).filter_map(|t| {
                let [p, q, r] = t.map(|i| Vec3::from(plates.vertices[i].position));
                let n = (q - p).cross(r - p);
                let flat = |a: Vec3, b: Vec3, c: Vec3| (b - a).cross(c - a).y;
                let within = [flat(p, q, joint), flat(q, r, joint), flat(r, p, joint)];
                (within.iter().all(|w| *w >= 0.0) || within.iter().all(|w| *w <= 0.0)).then_some(n.y)
            }).collect();
            assert!(over.iter().any(|y| *y > 0.0), "{}: nothing over its back at {joint}", plan.id);
        }
    }
}

/// FUR GROWS ON ALL OF IT but its toes and its eyes, lies toward its tail, and moves with the skin under it.
///
/// RED 2026-12-23, twice: with no fur, and with it against the grain, 482 of 789 lying back.
#[test]
fn fur_lies_the_way_it_grows() {
    let mut b = body("four_legs", 1.6);
    dress(&mut b, &skin("fur"), 3, 64, 1);
    let (mut back, mut tufts) = (0, 0);
    for p in b.model.primitives.iter().filter(|p| shapes::TUFTS.iter().any(|t| t.0 == p.material)) {
        for card in p.vertices.chunks_exact(8) {
            assert!(card.iter().all(|v| (v.joints, v.weights) == (card[0].joints, card[0].weights)), "a card bends with one place");
            let (root, tip) = (Vec3::from(card[0].position), Vec3::from(card[6].position));
            assert!(root.distance(tip) < 0.45 * b.size_m, "{}", root.distance(tip));
            assert!(!b.eyes.iter().any(|e| e.distance(root) < 0.04 * b.size_m), "a tuft in its eye");
            assert_eq!((card[0].uv[1], card[6].uv[1]), (0.0, 1.0));
            tufts += 1;
            back += usize::from(tip.z < root.z || tip.y < root.y);
        }
    }
    assert!((250..2500).contains(&tufts), "{tufts} tufts");
    assert!(back * 10 > tufts * 9, "{back} of {tufts} lie back or hang");
}

/// THE FAR ONE IS THE SAME ANIMAL: the same bones, so that both can be drawn by one pose, a third of the points or fewer, whole, and
/// as large.
///
/// RED 2026-12-23 with it grown nine times as coarse: more than 3 % off its height.
#[test]
fn one_seen_from_afar_is_the_same_with_fewer_points() {
    for plan in shipped() {
        let a = ask(&plan, 60.0, "bite", 3);
        let far = grow_with(&plan, &a, FAR, None);
        let near = grow_with(&plan, &a, 1.0, Some(far.girth));
        assert_eq!((&near.legs, &near.skeleton.names, &near.skeleton.rest_model), (&far.legs, &far.skeleton.names, &far.skeleton.rest_model));
        let (n, f) = (part(&near, "skin"), part(&far, "skin"));
        assert!(f.vertices.len() * 3 < n.vertices.len() + 300, "{}: {} against {}", plan.id, f.vertices.len(), n.vertices.len());
        // All of it hangs together: no toe or leg came off. What is made hangs together by its blocks, with skin only at its joints.
        let mut whole: Vec<usize> = (0..f.vertices.len()).collect();
        fn root(of: &mut [usize], mut i: usize) -> usize {
            while of[i] != i {
                of[i] = of[of[i]];
                i = of[i];
            }
            i
        }
        for t in triangles(f) {
            let r = t.map(|i| root(&mut whole, i));
            whole[r[1]] = r[0];
            let r2 = root(&mut whole, r[2]);
            whole[r2] = root(&mut whole, r[0]);
        }
        let mut sizes: HashMap<usize, usize> = HashMap::new();
        for i in 0..f.vertices.len() {
            *sizes.entry(root(&mut whole, i)).or_default() += 1;
        }
        let most = *sizes.values().max().unwrap();
        let off: Vec<(usize, [f32; 3])> = sizes.iter().filter(|(_, n)| **n < most).map(|(i, n)| (*n, f.vertices[*i].position)).collect();
        assert!(plan.made || f.vertices.len() - most < 40, "{}: pieces of so many points came off, there: {off:.2?}", plan.id);
        let tall = |p: &SkinnedPrimitiveData| p.vertices.iter().map(|v| v.position[1]).fold(0.0, f32::max);
        assert!((tall(n) / tall(f) - 1.0).abs() < 0.03);
    }
}

/// A SKIN WITH A MISTAKE IN IT IS REFUSED, in words that say where.
///
/// RED 2026-12-23: with nothing found wrong, hairs a tenth of a millimetre apart were read.
#[test]
fn a_wrong_skin_says_what_is_wrong() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/species/skins/fur.ron")).unwrap();
    let wrong = |from: &str, to: &str| {
        assert!(text.contains(from), "the file still has {from}");
        SkinPlan::from_ron(&text.replacen(from, to, 1)).expect_err(to)
    };
    assert!(wrong("fine: 0.012", "fine: 0.0001").contains("0.0001"));
    assert!(wrong("apart: 0.115", "apart: 0.01").contains("tufts"));
    assert!(wrong("feet: 0.2", "feet: 2.0").contains("feet"));
    assert!(wrong("Hairs(", "Hair(").contains("Hair"));
}

/// A TUFT IS HAIRS: dense at its root, thin at its tip, the same twice side by side.
#[test]
fn a_tuft_thins_toward_its_tip() {
    let (rgba, light) = shapes::tuft_picture(128, 1);
    assert_eq!(rgba.len(), 128 * 128 * 4);
    assert!((0.2..0.9).contains(&light), "{light}");
    let solid = |rows: std::ops::Range<usize>| {
        let n = rows.len() * 128;
        rows.flat_map(|y| (0..128).map(move |x| (y * 128 + x) * 4 + 3)).filter(|i| rgba[*i] > 100).count() as f32 / n as f32
    };
    assert!(solid(0..20) > 0.75 && solid(108..128) < 0.35, "{} at its root, {} at its tip", solid(0..20), solid(108..128));
    for row in rgba.chunks_exact(128 * 4) {
        assert_eq!(row[..64 * 4], row[64 * 4..]);
    }
}

/// How long a skin takes, printed: `just test-lib --crate humanity-animation -- how_long --ignored --nocapture`.
#[test]
#[ignore = "prints times, holds nothing"]
fn how_long_a_skin_takes() {
    for plan in shipped() {
        let a = ask(&plan, 60.0, "bite", 3);
        for s in skins() {
            let from = std::time::Instant::now();
            let mut far = grow_with(&plan, &a, FAR, None);
            dress(&mut far, &s, 3, FAR_PX, 4);
            let first = from.elapsed().as_secs_f32();
            let mut near = grow_with(&plan, &a, 1.0, Some(far.girth));
            let grown = from.elapsed().as_secs_f32();
            dress(&mut near, &s, 3, NEAR_PX, 1);
            let of = |g: &Grown| g.model.primitives.iter().map(|p| format!("{} {}", p.material, p.vertices.len())).collect::<Vec<_>>().join(", ");
            eprintln!("{} {}: far {:.2} s ({}), grown {:.2} s, all {:.2} s ({})", plan.id, s.id, first, of(&far), grown, from.elapsed().as_secs_f32(), of(&near));
        }
    }
}
