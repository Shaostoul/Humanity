//! The bodies that are grown, held to what a body is: it weighs what it should, it has no holes, it stands on its feet.

use std::collections::{HashMap, HashSet};

use super::*;
use crate::pose::{affine_rows, apply_rows};

pub(super) fn shipped() -> Vec<BodyPlan> {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/species/bodies");
    let mut all: Vec<_> = std::fs::read_dir(dir).expect("the folder is there").map(|f| f.unwrap().path()).collect();
    all.sort();
    all.iter().map(|p| BodyPlan::from_ron(&std::fs::read_to_string(p).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).collect()
}

fn four_legs() -> BodyPlan {
    shipped().into_iter().find(|p| p.id == "four_legs").expect("it ships")
}

/// What data/species/parts/body.ron says of the legs of each body: what share they are of a mammal's of its weight, how high
/// they hold it, and the least share of the time a foot is down.
pub(super) fn legs_of(plan: &BodyPlan) -> (f32, f32, f32) {
    match plan.id.as_str() {
        "four_legs" => (1.0, 0.85, 0.3),
        "six_low_legs" => (0.8, 0.45, 0.4),
        "many_legs" => (0.6, 0.5, 0.4),
        "trestle" => (1.05, 0.78, 0.45),
        "cluster" => (0.72, 0.86, 0.55),
        other => panic!("how long are the legs of {other}?"),
    }
}

/// One of `kg` that stands as its kind does.
pub(super) fn ask(plan: &BodyPlan, kg: f32, weapon: &str, code: u64) -> Ask {
    let (reach, stands, _) = legs_of(plan);
    Ask { size_m: (kg / 1000.0).cbrt(), hips_m: 0.151 * kg.powf(0.37) * reach * stands, parts: vec![weapon.into(), "hide".into()], code }
}

/// The bones of one without its skin, which is what takes time to grow.
pub(super) fn bare(plan: &BodyPlan, ask: &Ask) -> Grown {
    let g = Growing::new(plan, ask);
    let flesh = g.cones(1.0);
    g.grown(ask, SkinnedModelData::default(), 1.0, flesh, Vec::new())
}

/// Those a test looks at: every body with every weapon, light and heavy, some codes of each.
fn some(codes: u64) -> Vec<(BodyPlan, Ask)> {
    let mut all = Vec::new();
    for plan in shipped() {
        let of = match plan.id.as_str() {
            "trestle" => [("ram_plate", 40.0), ("cutting_wheel", 90.0), ("ram_plate", 160.0)],
            "cluster" => [("milky_quartz", 30.0), ("fools_gold", 90.0), ("smoky_quartz", 220.0)],
            _ => [("bite", 12.0), ("claws", 60.0), ("ram", 200.0)],
        };
        for (weapon, kg) in of {
            all.extend((0..codes).map(|c| (plan.clone(), ask(&plan, kg, weapon, c * 7919))));
        }
    }
    all
}

pub(super) fn part<'a>(g: &'a Grown, material: &str) -> &'a SkinnedPrimitiveData {
    g.model.primitives.iter().find(|p| p.material == material).unwrap_or_else(|| panic!("it has {material}"))
}

fn at(v: &SkinnedVertex) -> Vec3 {
    Vec3::from(v.position)
}

fn volume(p: &SkinnedPrimitiveData) -> f32 {
    p.indices.chunks_exact(3).map(|t| { let [a, b, c] = [t[0], t[1], t[2]].map(|i| at(&p.vertices[i as usize])); a.dot(b.cross(c)) / 6.0 }).sum()
}

/// IT WEIGHS WHAT ITS SPECIES WEIGHS, whatever its proportions are, and its skin faces outward.
/// RED 2026-12-23: with a third too much let pass, 1.282 of its weight.
#[test]
fn a_grown_body_weighs_what_it_should() {
    // A machine is as thick as it was drawn.
    for (plan, a) in some(2).into_iter().filter(|(plan, _)| !plan.made) {
        let g = grow(&plan, &a);
        let share = volume(part(&g, "skin")) / a.size_m.powi(3);
        assert!((0.94..1.06).contains(&share), "{share:.3} of its weight: {a:?}");
    }
}

/// IT HAS NO HOLES: every edge of its skin is shared by two triangles, or by four where two folds touch.
/// RED 2026-12-23: with the grid ending at its nose, 8 open edges.
#[test]
fn a_grown_body_has_no_holes() {
    for (plan, a) in some(2) {
        let g = grow(&plan, &a);
        let skin = part(&g, "skin");
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for t in skin.indices.chunks_exact(3) {
            for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((i.min(j), i.max(j))).or_default() += 1;
            }
        }
        let open = edges.values().filter(|n| *n % 2 == 1).count();
        assert_eq!(open, 0, "{a:?}");
        // The frame inside a machine is thin.
        let least = if plan.made { 1_500 } else { 4_000 };
        assert!((least..16_000).contains(&skin.vertices.len()), "{} points: {a:?}", skin.vertices.len());
    }
}

/// IT STANDS ON THE FLOOR, and on nothing but its feet: the lowest of each foot's toes is within 2 cm of the floor for one of
/// 60 kg, and nothing above its insteps comes near.
/// RED 2026-12-23: with its toes lower, a foot 2.8 cm under the floor.
#[test]
fn a_grown_body_stands_on_its_feet() {
    for (plan, a) in some(2) {
        let g = grow(&plan, &a);
        let near = 0.05 * a.size_m;
        for l in &g.legs {
            let toes = l.joints[3] as u16;
            let lowest = part(&g, "skin").vertices.iter().filter(|v| v.joints[0] == toes).map(|v| v.position[1]).fold(f32::MAX, f32::min);
            assert!(lowest.abs() < near, "a foot at {lowest} m: {a:?}");
        }
        let feet: Vec<u16> = g.legs.iter().flat_map(|l| [l.joints[2] as u16, l.joints[3] as u16]).collect();
        for v in g.model.primitives.iter().flat_map(|p| &p.vertices) {
            assert!(v.position[1] > -near, "through the floor at {:?}: {a:?}", v.position);
            assert!(v.position[1] > near || feet.contains(&v.joints[0]), "bone {} lies on the floor at {:?}: {a:?}", g.skeleton.names[v.joints[0] as usize], v.position);
        }
    }
}

/// EVERY POINT MOVES WITH ITS BONES: their shares come to the whole, no point hangs on a bone far from it, and a body whose
/// bones are not turned is the body as it was grown.
/// RED 2026-12-23: with the rounding not made up, 65534 of 65535.
#[test]
fn a_grown_body_moves_with_its_bones() {
    let plan = four_legs();
    let a = ask(&plan, 60.0, "bite", 5);
    let g = grow(&plan, &a);
    let n = g.skeleton.joint_count();
    assert_eq!(g.model.joints.len(), n);
    let mut model = Vec::new();
    crate::pose::model_matrices(&g.skeleton, &g.skeleton.rest_pose(), &mut model);
    for v in g.model.primitives.iter().flat_map(|p| &p.vertices) {
        assert_eq!(v.weights.iter().map(|w| u32::from(*w)).sum::<u32>(), 65535);
        let mut moved = Vec3::ZERO;
        for (j, w) in v.joints.iter().zip(v.weights).filter(|(_, w)| *w > 0) {
            let j = *j as usize;
            assert!(j < n);
            moved += apply_rows(&affine_rows(&(model[j] * g.skeleton.inverse_bind[j])), at(v)) * (f32::from(w) / 65535.0);
        }
        assert!(moved.distance(at(v)) < 1e-4, "{moved} for {:?}", v.position);
        // The left hind foot never carries the right one, nor the head.
        let sides = v.joints.iter().zip(v.weights).filter(|(_, w)| *w > 0).map(|(j, _)| g.skeleton.names[*j as usize].contains('~'));
        assert!(at(v).x.abs() < 0.1 * a.size_m || sides.clone().all(|right| !right) || at(v).x < 0.0, "{:?} moves with the other side", v.position);
    }
    // Lift one front foot: that leg moves and nothing else does.
    let leg = g.legs.iter().find(|l| l.side > 0.0 && g.skeleton.names[l.joints[0]] == "fore.upper").expect("it has a fore leg");
    let mut pose = g.skeleton.rest_pose();
    pose.joints[leg.joints[1]].r = Quat::from_rotation_x(0.6);
    crate::pose::model_matrices(&g.skeleton, &pose, &mut model);
    let under: Vec<u16> = leg.joints[1..].iter().map(|j| *j as u16).collect();
    let lifted = |v: &SkinnedVertex| -> Vec3 {
        v.joints.iter().zip(v.weights).map(|(j, w)| (model[*j as usize] * g.skeleton.inverse_bind[*j as usize]).transform_point3(at(v)) * (f32::from(w) / 65535.0)).sum()
    };
    let skin = part(&g, "skin");
    assert!(skin.vertices.iter().filter(|v| v.joints[0] == under[2]).all(|v| lifted(v).distance(at(v)) > 0.02), "the foot goes with its knee");
    let still = |v: &&SkinnedVertex| !v.joints.iter().zip(v.weights).any(|(j, w)| w > 0 && under.contains(j));
    assert!(skin.vertices.iter().filter(still).all(|v| lifted(v).distance(at(v)) < 1e-4), "nothing else does");
}

/// A MACHINE IS HARD. Each of its blocks is closed, faces outward and is fixed to one bone, so none of it bends; what a part of the
/// species leaves out is gone and what comes with it is there; and one seen from afar has less than half its points.
///
/// RED 2026-12-23 with each of: it bends; inside out; an end left open; the plates stay on; as many points from afar.
#[test]
fn a_machine_is_hard() {
    let plan = shipped().into_iter().find(|p| p.id == "trestle").expect("it ships");
    let with = |parts: &[&str], coarse: f32| {
        let a = Ask { parts: parts.iter().map(|p| p.to_string()).collect(), ..ask(&plan, 90.0, "", 3) };
        grow_with(&plan, &a, coarse, None)
    };
    let hard = |g: &Grown| -> Vec<SkinnedPrimitiveData> { g.model.primitives.iter().filter(|p| p.material != "skin").cloned().collect() };
    let plated = with(&["steel_plate", "ram_plate", "leads"], 1.0);
    // Its faces share no points, so what is one place is one place to a hundredth of a millimetre.
    let place = |v: &SkinnedVertex| v.position.map(|x| (x * 1e5).round() as i32);
    let mut edges: HashMap<_, i32> = HashMap::new();
    let mut inside = 0.0;
    for p in hard(&plated) {
        assert!(p.vertices.iter().all(|v| v.weights == [65535, 0, 0, 0]), "some of its {} bends", p.material);
        // A bolt's head has no underside.
        for t in p.indices.chunks_exact(3).filter(|_| p.material != "steel") {
            let c = [t[0], t[1], t[2]].map(|i| &p.vertices[i as usize]);
            for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
                *edges.entry((place(a), place(b))).or_default() += 1;
                *edges.entry((place(b), place(a))).or_default() -= 1;
            }
            let [a, b, d] = c.map(at);
            let out = c.iter().map(|v| Vec3::from(v.normal)).sum::<Vec3>();
            assert!((b - a).cross(d - a).dot(out) >= -1e-9, "a face of its {} looks inward", p.material);
        }
        inside += volume(&p);
    }
    assert!(edges.values().all(|n| *n == 0), "a block is open: {} edges", edges.values().filter(|n| **n != 0).count());
    let share = inside / plated.size_m.powi(3);
    assert!((0.1..0.6).contains(&share), "its hard parts are {share:.3} of its size");
    let names = |g: &Grown| -> std::collections::BTreeSet<String> { g.model.primitives.iter().map(|p| p.material.clone()).collect() };
    for cell in plan::CELLS {
        assert!(names(&plated).contains(cell), "it has no {cell}");
    }
    let plating = |g: &Grown| part(g, "shell").vertices.len();
    let (open, bare) = (with(&["open_frame", "ram_plate"], 1.0), with(&["steel_plate"], 1.0));
    assert!(part(&plated, "bare").vertices.len() > part(&bare, "bare").vertices.len(), "its ram has an edge of its own");
    assert!(volume(part(&open, "shell")) < 0.3 * volume(part(&bare, "shell")), "its plating is off: {} points", plating(&open));
    let count = |g: &Grown| hard(g).iter().map(|p| p.vertices.len()).sum::<usize>();
    let far = with(&["steel_plate", "ram_plate", "leads"], 2.0);
    assert!(count(&far) * 2 < count(&plated), "{} points from afar, {} from near", count(&far), count(&plated));
    assert!(count(&plated) < 24_000, "{} points", count(&plated));
}

/// A CRYSTAL HAS SIX FLAT SIDES AND ONE POINT. Every one of them on it is closed, faces outward, is fixed to one bone and is the same
/// from afar; each of its sides is flat, and what they come to is narrower than a tenth of it. One that grew as cubes has none.
///
/// RED 2026-12-23 with each of: no point; inside out; open below.
#[test]
fn crystals_have_six_sides_and_a_point() {
    let plan = shipped().into_iter().find(|p| p.id == "cluster").expect("it ships");
    let with = |part: &str, coarse: f32| grow_with(&plan, &Ask { parts: vec![part.into()], ..ask(&plan, 90.0, "", 3) }, coarse, None);
    let (near, far, cubes) = (with("milky_quartz", 1.0), with("milky_quartz", 2.0), with("fools_gold", 1.0));
    let shell = part(&near, "shell");
    // A side of four corners and one of three, six times, and the six it stands on.
    const EACH: usize = 6 * 4 + 6 * 3 + 6;
    let points: Vec<&plan::Block> = plan.blocks.iter().filter(|b| b.of == "shell").collect();
    assert!(points.iter().all(|b| b.point > 0.0));
    assert_eq!((shell.vertices.len() % EACH, part(&far, "shell").vertices.len()), (0, shell.vertices.len()));
    assert!(shell.vertices.len() / EACH >= points.len(), "{} of {}", shell.vertices.len() / EACH, points.len());
    let place = |v: &SkinnedVertex| v.position.map(|x| (x * 1e5).round() as i32);
    for one in shell.vertices.chunks_exact(EACH) {
        assert!(one.iter().all(|v| v.weights == [65535, 0, 0, 0] && v.joints[0] == one[0].joints[0]), "it bends");
        let corners: HashSet<_> = one.iter().map(place).collect();
        assert_eq!(corners.len(), 13, "six at its foot, six at its shoulder, and its tip");
        // Its tip is where six of its faces meet, and lies over its middle, near enough.
        let mut met: HashMap<_, usize> = HashMap::new();
        one.iter().for_each(|v| *met.entry(place(v)).or_default() += 1);
        let tip = one.iter().find(|v| met[&place(v)] == 6).map(at).expect("a point");
        let feet: Vec<Vec3> = one[EACH - 6..].iter().map(at).collect();
        let foot = feet.iter().sum::<Vec3>() / 6.0;
        let along = (tip - foot).normalize();
        let wide = feet.iter().map(|p| p.distance(foot)).fold(0.0, f32::max);
        assert!((tip - foot).length() > wide, "{tip} over {foot}, {wide} m wide");
        // Seen from its middle every face looks away.
        let middle = one.iter().map(at).sum::<Vec3>() / EACH as f32;
        for v in one {
            assert!((at(v) - middle).dot(Vec3::from(v.normal)) > 0.0, "a face looks inward at {}", at(v));
        }
        assert!(Vec3::from(one[EACH - 1].normal).dot(along) < -0.9, "it stands on its foot");
    }
    let mut edges: HashMap<_, i32> = HashMap::new();
    for t in shell.indices.chunks_exact(3) {
        let c = [t[0], t[1], t[2]].map(|i| place(&shell.vertices[i as usize]));
        for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
            *edges.entry((a, b)).or_default() += 1;
            *edges.entry((b, a)).or_default() -= 1;
        }
    }
    assert!(edges.values().all(|n| *n == 0), "one is open");
    assert!(volume(shell) > 0.0);
    assert!(volume(part(&cubes, "shell")) > volume(shell), "cubes are thicker");
    let all = |g: &Grown| g.model.primitives.iter().filter(|p| p.material != "skin").map(|p| p.vertices.len()).sum::<usize>();
    assert!(all(&near) < 6_000 && all(&cubes) < 8_000, "{} and {} points", all(&near), all(&cubes));
}

/// NO TWO SPECIES ARE BUILT ALIKE, the same code is the same body everywhere, and a part of a species shows on it.
/// RED 2026-12-23: with its code not used, two codes had one body.
#[test]
fn a_species_has_a_body_of_its_own() {
    let plan = four_legs();
    let skin = |a: &Ask| part(&grow(&plan, a), "skin").clone();
    let one = skin(&ask(&plan, 60.0, "bite", 1));
    // Not assert_eq: that prints both bodies whole, some megabytes of them.
    assert!(one == skin(&ask(&plan, 60.0, "bite", 1)), "one code, two bodies");
    assert!(one != skin(&ask(&plan, 60.0, "bite", 2)), "two codes, one body");
    let has = |weapon: &str, what: &str| grow(&plan, &ask(&plan, 60.0, weapon, 1)).model.primitives.iter().any(|p| p.material == what);
    assert!(has("bite", "tooth") && !has("bite", "horn"));
    assert!(!has("ram", "tooth") && has("ram", "horn"));
    // Claws to strike with reach further than claws to walk on.
    let ahead = |weapon: &str| {
        let g = grow(&plan, &ask(&plan, 60.0, weapon, 1));
        let foot = g.legs.iter().map(|l| l.foot.z).fold(f32::MIN, f32::max);
        part(&g, "claw").vertices.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max) - foot
    };
    assert!(ahead("claws") > ahead("bite") + 0.03, "{} against {}", ahead("claws"), ahead("bite"));
}

/// A PLAN WITH A MISTAKE IN IT IS REFUSED, in words that say where.
///
/// RED 2026-12-23: with nothing found wrong, a bone hung on one that is not there was read.
#[test]
fn a_wrong_plan_says_what_is_wrong() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/species/bodies/four_legs.ron")).unwrap();
    let wrong = |from: &str, to: &str| {
        assert!(text.contains(from), "the file still has {from}");
        BodyPlan::from_ron(&text.replacen(from, to, 1)).expect_err(to)
    };
    assert!(wrong("under: \"spine\"", "under: \"spin\"").contains("spin"));
    assert!(wrong("on: \"hips\", hip:", "on: \"hip\", hip:").contains("hind"));
    assert!(wrong("upper: 0.435", "upper: 0.1").contains("too short"));
    assert!(wrong("size_by: {\"neck\"", "size_by: {\"throat\"").contains("throat"));
    assert!(wrong("(leg: \"fore\"", "(leg: \"four\"").contains("fore"));
    assert!(wrong("\"withers\": (0.4", "\"withers\": (9.4").contains("withers"));
}

/// How long one takes, printed: `just test-lib --crate humanity-animation -- how_long --ignored --nocapture`.
#[test]
#[ignore = "prints times, holds nothing"]
fn how_long_one_takes() {
    for (plan, a) in some(1) {
        let from = std::time::Instant::now();
        let g = grow(&plan, &a);
        eprintln!("{}, {:.0} kg {}: {:.0} ms, {} points", plan.id, a.size_m.powi(3) * 1000.0, a.parts[0], from.elapsed().as_secs_f32() * 1000.0, g.model.vertex_count());
    }
}
