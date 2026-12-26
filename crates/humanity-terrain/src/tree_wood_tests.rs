//! The rules of `tree_wood`, asked of every tree and bush of data/plants_visual.ron that has a crown.

use super::*;
use crate::plant_mesh::{PlantVisualDef, PlantVisualRegistry};

/// Every recipe with a `wood`, and how large it says.
fn kinds() -> Vec<(String, Wood, Size)> {
    let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
    let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
    let size = |def: &PlantVisualDef| def.crown.as_ref().map(|c| Size { tall: def.height_m, wide: def.spread_m, foot: def.stem_radius, leaves: c.leaves, leaf: c.leaf.0 });
    let mut out: Vec<_> = all.plants.iter().filter_map(|(id, def)| Some((id.clone(), def.crown.as_ref()?.wood.clone(), size(def)?))).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    let some = |what: &dyn Fn(&Wood) -> bool| out.iter().any(|k| what(&k.1));
    assert!(some(&|w| w.open) && some(&|w| !w.open) && some(&|w| w.buds == Buds::Facing) && some(&|w| w.bare == 0.0), "every way to grow is somebody's");
    out
}

/// Degrees from `a` to `b` round `axis`, 0 to 360.
fn turned(axis: Vec3, a: Vec3, b: Vec3) -> f32 {
    let flat = |v: Vec3| (v - axis * v.dot(axis)).normalize();
    let (a, b) = (flat(a), flat(b));
    a.cross(b).dot(axis).atan2(a.dot(b)).to_degrees().rem_euclid(360.0)
}

/// ONE RULE FOR THE THICKNESS: the trunk is as thick over its roots as the recipe says; no stem gets thicker on its way; and across, a trunk
/// or a limb is as large at its foot as all that it carries together, near enough, while no branch is thicker than what it stands on is there.
#[test]
fn a_trunk_is_as_thick_as_all_its_branches_together() {
    for (id, wood, size) in kinds() {
        let tree = grow(&wood, size, 3);
        assert!((tree.stems[0].thick[0] - size.foot).abs() < 1.0e-5, "{id}: {} m of {}", tree.stems[0].thick[0], size.foot);
        for (i, s) in tree.stems.iter().enumerate() {
            assert!(s.thick.len() == s.line.len() && s.thick.windows(2).all(|w| w[1] <= w[0] + 1.0e-6), "{id}: stem {i} thickens on its way: {:?}", s.thick);
            let carried: f32 = tree.stems.iter().filter(|c| c.on.is_some_and(|o| o.0 == i)).map(|c| c.thick[0].powi(2)).sum();
            let share = carried / s.thick[0].powi(2);
            match s.part {
                Part::Trunk | Part::Limb => assert!((0.88..1.001).contains(&share), "{id}: stem {i} carries {share} of its cross-section"),
                _ => assert!(share < 1.001, "{id}: branch {i} carries {share} of its cross-section"),
            }
            if let Some((on, t)) = s.on {
                assert!(on < i, "{id}: stem {i} stands on a later one");
                let (p, _) = tree.stems[on].at(t);
                assert!(p.distance(s.line[0]) < 1.0e-4 && s.thick[0] <= tree.stems[on].thick_at(0.0), "{id}: stem {i} leaves {on} elsewhere");
            }
        }
    }
}

/// BRANCHES COME FROM WHERE LEAVES SAT: round its shoot each leaf stands 137.5 degrees from the last, or facing it, two by two; and a
/// trunk that goes on sends out its limbs in the same order, the lower ones longer.
#[test]
fn leaves_and_limbs_follow_one_order() {
    for (id, wood, size) in kinds() {
        let tree = grow(&wood, size, 3);
        let mut off: Vec<f32> = Vec::new();
        for (i, s) in tree.stems.iter().enumerate().filter(|(_, s)| s.part == Part::Shoot) {
            let own: Vec<&LeafPlace> = tree.leaves.iter().filter(|l| l.on == i).collect();
            // Facing: the second of each two to its first.
            let pairs: Vec<_> = match wood.buds {
                Buds::InTurn => own.windows(2).map(|w| (w[0], w[1])).collect(),
                Buds::Facing => own.chunks_exact(2).map(|w| (w[0], w[1])).collect(),
            };
            let want = if wood.buds == Buds::Facing { 180.0 } else { 137.5 };
            let along = (s.line[s.line.len() - 1] - s.line[0]).normalize();
            // Either way round: a stem's far side counts them the other way.
            off.extend(pairs.iter().map(|(a, b)| turned(along, a.way, b.way)).map(|d| (d - want).abs().min((360.0 - d - want).abs())));
        }
        off.sort_by(f32::total_cmp);
        assert!(off.len() > 200 && off[off.len() / 2] < 25.0, "{id}: of {} leaves half are over {:?} degrees off", off.len(), off.get(off.len() / 2));
        let limbs: Vec<&Stem> = tree.stems.iter().filter(|s| s.part == Part::Limb).collect();
        assert!(limbs.len() + 2 > wood.limbs as usize, "{id}: {} limbs of {}", limbs.len(), wood.limbs);
        if !wood.open {
            for w in limbs.windows(2).filter(|_| wood.buds == Buds::InTurn) {
                let round = turned(Vec3::Y, w[0].at(0.0).1, w[1].at(0.0).1);
                assert!((round - 137.5).abs().min((360.0 - round - 137.5).abs()) < 25.0, "{id}: a limb {round} degrees round from the last");
            }
            let mean = |l: &[&Stem]| l.iter().map(|s| s.long).sum::<f32>() / l.len() as f32;
            let (low, high) = limbs.split_at(limbs.len() / 2);
            assert!(mean(low) > mean(high) * 1.2, "{id}: the lower limbs are {} m long, the upper {}", mean(low), mean(high));
        }
    }
}

/// A TREE KEEPS TO ITS CROWN: its leaves reach nearly as far as the recipe says and no farther, none hangs about its bare trunk, and there are as many
/// as asked for; and the middle of an open one is empty, as a fruit tree's is kept.
#[test]
fn a_tree_fills_its_crown_and_an_open_one_has_no_middle() {
    for (id, wood, size) in kinds() {
        let tree = grow(&wood, size, 3);
        let (mut low, mut top, mut far) = (f32::MAX, 0.0f32, 0.0f32);
        for l in &tree.leaves {
            (low, top, far) = (low.min(l.foot.y), top.max(l.foot.y), far.max(Vec3::new(l.foot.x, 0.0, l.foot.z).length()));
        }
        assert!(low > size.tall * wood.bare && top > size.tall * 0.8 && top < size.tall * 1.03, "{id}: leaves from {low} to {top} m of {}", size.tall);
        assert!(far > size.wide * 0.42 && far < size.wide * 0.62, "{id}: leaves {far} m out, of a crown {} m wide", size.wide);
        let count = tree.leaves.len() as f32 / size.leaves as f32;
        assert!((0.85..1.1).contains(&count), "{id}: {} leaves of {}", tree.leaves.len(), size.leaves);
        // A sixteenth of the crown's round lies within a quarter of the way out.
        let high: Vec<_> = tree.leaves.iter().filter(|l| l.foot.y > size.tall * (wood.bare + 1.0) * 0.5).collect();
        let within = high.iter().filter(|l| Vec3::new(l.foot.x, 0.0, l.foot.z).length() < size.wide * 0.125).count() as f32 / high.len() as f32;
        // A bush's middle nobody looks into.
        assert!(wood.bare < 0.1 || if wood.open { within < 0.055 } else { within > 0.1 }, "{id}: {within} of its upper leaves are in its middle");
    }
}

/// A TREE THAT IS LOOKED AFTER has no shoot from its root and no water sprout, and its cuts have healed; left to itself the same tree has both.
#[test]
fn a_neglected_tree_has_suckers_and_a_kept_one_has_none() {
    for (id, wood, size) in kinds() {
        let from_the_ground = |t: &Limbs| t.stems.iter().filter(|s| s.on.is_none()).count();
        let kept = grow(&wood, size, 3);
        let feet = if wood.bare == 0.0 { wood.limbs as usize } else { 1 };
        assert!(wood.suckers == 0 && wood.sprouts == 0 && from_the_ground(&kept) == feet, "{id}: nobody has pruned it");
        assert_eq!(kept.cuts.len(), if wood.bare == 0.0 { 0 } else { wood.cuts as usize + wood.open as usize }, "{id}");
        for c in kept.cuts.iter().filter(|c| c.out > 0.0) {
            assert!(c.at.y > 0.0 && c.at.y < size.tall * wood.bare && c.thick < c.out, "{id}: a cut at {} m", c.at.y);
        }
        let wild = grow(&Wood { suckers: 5, sprouts: 8, ..wood }, size, 3);
        let upright = |t: &Limbs| t.stems.iter().filter(|s| s.part == Part::Branch && s.at(0.5).1.y > 0.93).count();
        assert!(from_the_ground(&wild) == feet + 5 && upright(&wild) >= upright(&kept) + 9, "{id}: {} upright shoots, and {} when kept", upright(&wild), upright(&kept));
    }
}

/// THE SAME TREE EVERY TIME for one seed and another for the next; and a younger one is the same tree, smaller.
#[test]
fn a_seed_is_a_tree() {
    let (_, wood, size) = kinds().remove(0);
    let ends = |t: &Limbs| -> Vec<Vec3> { t.stems.iter().map(|s| s.line[s.line.len() - 1]).collect() };
    let one = grow(&wood, size, 3);
    assert_eq!(ends(&one), ends(&grow(&wood, size, 3)));
    assert_ne!(ends(&one)[1], ends(&grow(&wood, size, 4))[1]);
    let young = one.clone().scaled(0.5);
    assert!(ends(&young).iter().zip(ends(&one)).all(|(a, b)| a.distance(b * 0.5) < 1.0e-5));
    assert!((young.stems[0].thick[0] - size.foot * 0.5).abs() < 1.0e-6 && (young.middle() - one.middle() * 0.5).length() < 1.0e-4);
}
