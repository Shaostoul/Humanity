//! A GARDEN TREE'S WOOD, DRAWN (2026-12-25, docs/design/home-grid.md section 13.7): the lines and thicknesses of `humanity_terrain::tree_wood`
//! as bark you can stand in front of. In the packed colours of the garden plants' material, like the leaves on it (`tree_garden`).
//!
//! WHERE A BRANCH LEAVES ITS PARENT it starts in that one's middle, no thicker than it, so nothing of it comes out behind; where it comes out
//! of the bark it has a collar, a third thicker than itself, as a real one has.
//!
//! THE FOOT is the only part that is not round: it runs out into the kind's roots, each a ridge that starts on the trunk and goes down into
//! the soil, wider the lower it is, no two alike.
//!
//! A HEALED CUT is a ring of bark round a paler face that has sunk in a little. A fruit tree's trunk ends in one, where its leader was.
//!
//! A CHILD of `tree_mesh`, as `tree_garden` is and for the same reason.

use super::tree_garden::{Detail, THIN_M};
use super::*;
use glam::Vec3;
use humanity_terrain::tree_wood::{Cut, Limbs, Part, Stem};
use std::f32::consts::TAU;

/// The colours of its wood: the old, this year's, and where it was cut.
pub(super) struct Barks {
    pub old: [f32; 3],
    pub young: [f32; 3],
    pub cut: [f32; 3],
}

/// A corner of a ring round a stem: where it is and which way its bark looks.
type Corner = (Vec3, Vec3);

/// Of how many sides a stem is, by its part: more the nearer it is.
fn sides(detail: Detail, part: Part) -> usize {
    let of = match detail {
        Detail::Close => [16, 8, 6, 4],
        Detail::Full => [12, 7, 5, 3],
        Detail::Plain => [8, 5, 3, 3],
    };
    of[part as usize]
}

/// The thinnest wood that is drawn, half as wide as it is, in metres: narrower than a pixel it is left out.
fn thinnest(detail: Detail) -> f32 {
    match detail {
        Detail::Close => 0.0,
        Detail::Full => 0.0015,
        Detail::Plain => THIN_M,
    }
}

/// The wood of `tree` whose foot has so many `roots`. What comes out of the soil is drawn however thin it is, for the leaves to stand on.
pub(super) fn wood_of(tree: &Limbs, roots: u32, barks: &Barks, detail: Detail) -> PlantMeshBuilder {
    let mut b = PlantMeshBuilder::new();
    for s in tree.stems.iter().filter(|s| s.on.is_none() || s.thick[0] >= thinnest(detail)) {
        let colour = if s.part == Part::Shoot { barks.young } else { barks.old };
        let n = sides(detail, s.part);
        if s.part == Part::Trunk && detail != Detail::Plain {
            skin(&mut b, &foot_and_trunk(s, roots, n), colour);
            continue;
        }
        let parent = s.on.map(|(on, t)| tree.stems[on].thick_at(t)).filter(|_| s.part != Part::Shoot && detail != Detail::Plain);
        skin(&mut b, &rings(s, parent, n, detail), colour);
    }
    if detail != Detail::Plain {
        tree.cuts.iter().for_each(|c| healed(&mut b, c, barks));
    }
    b
}

/// The side of a stem that a ring's first corner is on: square to `way`, and as near as can be to where the `last` ring's was, or the bark
/// between the two is twisted like the paper of a sweet.
fn side_of(way: Vec3, last: Option<Vec3>) -> Vec3 {
    let near = last.unwrap_or(if way.y.abs() > 0.9 { Vec3::X } else { Vec3::Y });
    (near - way * near.dot(way)).normalize()
}

/// `n` corners round `at`, `r` from it and square to `way`, the first of them on the side `a`.
fn ring(at: Vec3, way: Vec3, a: Vec3, r: f32, n: usize) -> Vec<Corner> {
    let b = way.cross(a);
    let out = (0..n).map(|i| {
        let q = i as f32 / n as f32 * TAU;
        a * q.cos() + b * q.sin()
    });
    out.map(|o| (at + o * r, o)).collect()
}

/// The bark between one ring and the next, all along.
fn skin(b: &mut PlantMeshBuilder, rings: &[Vec<Corner>], colour: [f32; 3]) {
    let mut last: Option<u32> = None;
    for r in rings {
        let first = b.vertices.len() as u32;
        for (p, out) in r {
            b.corner(p.to_array(), out.to_array(), colour);
        }
        if let Some(before) = last {
            let n = r.len() as u32;
            for i in 0..n {
                let j = (i + 1) % n;
                b.face(before + i, first + j, first + i);
                b.face(before + i, before + j, first + j);
            }
        }
        last = Some(first);
    }
}

/// Which way a stem goes at `t`, turning evenly from point to point, so that its bark has no kink.
fn way_at(s: &Stem, t: f32) -> Vec3 {
    let last = s.line.len() - 1;
    let at = |k: usize| (s.line[(k + 1).min(last)] - s.line[k.saturating_sub(1)]).normalize();
    let x = t.clamp(0.0, 1.0) * last as f32;
    let k = (x as usize).min(last - 1);
    at(k).lerp(at(k + 1), x - k as f32).normalize()
}

/// The rings of a limb, a branch or a shoot, and with a `parent` (how thick that is there) its collar.
fn rings(s: &Stem, parent: Option<f32>, n: usize, detail: Detail) -> Vec<Vec<Corner>> {
    let last = s.line.len() - 1;
    // From an arm's length on, a branch does with every second point, and a shoot, a pixel or two thick there, is straight; far off so does
    // a limb.
    let keeps = |k: usize| k == 0 || k == last || match (detail, s.part) {
        (Detail::Close, _) | (_, Part::Trunk) | (Detail::Full, Part::Limb) => true,
        (_, Part::Limb | Part::Branch) => k % 2 == 0,
        (_, Part::Shoot) => false,
    };
    let mut along: Vec<f32> = (0..=last).filter(|k| keeps(*k)).map(|k| k as f32 / last as f32 * s.long).collect();
    // Out of the bark, and where its collar has gone.
    let collar = parent.map(|p| (p * 1.05, p * 1.05 + s.thick[0] * 1.3)).filter(|c| c.1 < s.long * 0.6);
    if let Some((from, to)) = collar {
        along.retain(|x| *x == 0.0 || *x > to + 0.01);
        along.splice(1..1, [from, to]);
    }
    let thick = |nth: usize, x: f32| {
        let r = s.thick_at(x / s.long);
        match (nth, parent.filter(|_| collar.is_some())) {
            (0, Some(p)) => r.min(p * 0.8),
            (1, Some(p)) => (r * 1.32).min(p * 0.95),
            _ => r,
        }
    };
    let mut side = None;
    let round = along.iter().enumerate().map(|(nth, &x)| {
        let way = way_at(s, x / s.long);
        let a = side_of(way, side);
        side = Some(a);
        ring(s.at(x / s.long).0, way, a, thick(nth, x), n)
    });
    round.collect()
}

/// The trunk's rings, from under the soil up, its foot run out into `roots`.
fn foot_and_trunk(s: &Stem, roots: u32, n: usize) -> Vec<Vec<Corner>> {
    let foot = s.thick[0];
    let last = s.line.len() - 1;
    let mut along: Vec<f32> = [-0.9, 0.0, 0.35, 0.9, 1.8, 3.2].iter().map(|k| k * foot).collect();
    along.extend((1..=last).map(|k| k as f32 / last as f32 * s.long).filter(|x| *x > 4.2 * foot));
    // How far a root stands out on the side `q`, 0 to 1, and the whole foot at `y` over the soil.
    let root = |q: f32| (0.5 + 0.5 * (q * roots as f32 + 0.6 * (q * 2.0 + 1.0).sin()).cos()).powf(1.7) * (0.8 + 0.2 * (q + 2.0).sin());
    let flare = |y: f32, q: f32| 1.0 + (-y / (1.05 * foot)).exp() * (0.12 + 1.7 * root(q));
    let mut rings: Vec<Vec<Corner>> = Vec::new();
    let mut side = None;
    for &x in &along {
        let t = x.max(0.0) / s.long;
        // Level at the soil and in it.
        let (at, way) = if x <= 0.0 { (s.line[0] + Vec3::Y * x, Vec3::Y) } else { (s.at(t).0, way_at(s, t)) };
        let a = side_of(way, side);
        side = Some(a);
        let round = ring(at, way, a, s.thick_at(t), n).into_iter().enumerate();
        rings.push(round.map(|(i, (p, out))| (at + (p - at) * flare(x, i as f32 / n as f32 * TAU), out)).collect());
    }
    // Its bark looks where its ridges and hollows turn it.
    let places: Vec<Vec<Vec3>> = rings.iter().map(|r| r.iter().map(|c| c.0).collect()).collect();
    for (k, r) in rings.iter_mut().enumerate() {
        let (under, over) = (&places[k.saturating_sub(1)], &places[(k + 1).min(places.len() - 1)]);
        for (i, c) in r.iter_mut().enumerate() {
            let round = places[k][(i + 1) % n] - places[k][(i + n - 1) % n];
            let looks = round.cross(over[i] - under[i]).normalize_or_zero();
            c.1 = if looks == Vec3::ZERO { c.1 } else if looks.dot(c.1) < 0.0 { -looks } else { looks };
        }
    }
    rings
}

/// A cut that has healed: its lip of bark and the paler face within.
fn healed(b: &mut PlantMeshBuilder, c: &Cut, barks: &Barks) {
    const SIDES: usize = 8;
    let ring_at = |out: f32, r: f32| ring(c.at + c.way * out, c.way, side_of(c.way, None), r, SIDES);
    let r = c.thick * if c.out > 0.0 { 0.92 } else { 0.9 };
    let end = if c.out > 0.0 { c.out + c.thick * 0.45 } else { c.thick * 0.5 };
    let stub = if c.out > 0.0 {
        [ring_at(c.out * 0.7, c.thick * 1.45), ring_at(c.out + c.thick * 0.12, c.thick * 1.15), ring_at(end, r)]
    } else {
        [ring_at(0.0, c.thick), ring_at(c.thick * 0.35, c.thick * 1.04), ring_at(end, r)]
    };
    skin(b, &stub, barks.old);
    let inner = ring_at(end - 0.12 * r, 0.72 * r);
    // From the lip into the hollow its bark looks out of the cut and to the middle of it.
    let hollow = |ring: &[Corner]| -> Vec<Corner> { ring.iter().map(|(p, out)| (*p, (c.way * 0.92 - *out * 0.39).normalize())).collect() };
    skin(b, &[hollow(&ring_at(end, r)), hollow(&inner)], barks.old);
    let looks = c.way.to_array();
    let middle = b.corner((c.at + c.way * (end - 0.02 * r)).to_array(), looks, barks.cut);
    for i in 0..SIDES {
        let (p, q) = (inner[i].0, inner[(i + 1) % SIDES].0);
        let (p, q) = (b.corner(p.to_array(), looks, barks.cut), b.corner(q.to_array(), looks, barks.cut));
        b.face(middle, p, q);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_terrain::plant_mesh::PlantVisualRegistry;
    use humanity_terrain::tree_wood::{grow, Size};

    /// THE WOOD OF EVERY TREE IS WHOLE: its bark looks outward and so do its faces, it is twisted nowhere, its foot runs out into its roots and
    /// down into the soil, nothing of a branch comes out behind what it stands on, and it costs what `tree_garden`'s budget leaves for it.
    #[test]
    fn a_garden_trees_wood_is_whole_from_its_roots_up() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("data/plants_visual.ron");
        let all = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let barks = Barks { old: [0.4, 0.28, 0.18], young: [0.3, 0.3, 0.2], cut: [0.5, 0.4, 0.3] };
        let mut said = String::new();
        let mut wrong = 0;
        for (id, def) in &all.plants {
            let Some(crown) = &def.crown else { continue };
            let size = Size { tall: def.height_m, wide: def.spread_m, foot: def.stem_radius, leaves: crown.leaves, leaf: crown.leaf.0 };
            let tree = grow(&crown.wood, size, 3);
            for (detail, most) in [(Detail::Close, 17_000), (Detail::Full, 6_500), (Detail::Plain, 1_500)] {
                let mesh = wood_of(&tree, crown.wood.roots, &barks, detail);
                let place = |i: u32| Vec3::from(mesh.vertices[i as usize].position);
                let inward = mesh.indices.chunks_exact(3).filter(|t| {
                    let face = (place(t[1]) - place(t[0])).cross(place(t[2]) - place(t[0]));
                    let bark: Vec3 = t.iter().map(|i| Vec3::from(mesh.vertices[*i as usize].normal)).sum();
                    face.length() > 1.0e-9 && face.dot(bark) < 0.0
                }).count();
                let count = mesh.indices.len() / 3;
                // Round the trunk at the soil, and a hand over it.
                let far_out = |lo: f32, hi: f32| {
                    let at = mesh.vertices.iter().filter(|v| (lo..hi).contains(&v.position[1])).map(|v| v.position[0].hypot(v.position[2]));
                    at.fold((f32::MAX, 0.0f32), |(a, b), r| (a.min(r), b.max(r)))
                };
                let (low, soil) = (mesh.vertices.iter().map(|v| v.position[1]).fold(f32::MAX, f32::min), far_out(-0.004, 0.004));
                let rooted = detail == Detail::Plain || crown.wood.bare == 0.0 || (low < -0.5 * def.stem_radius && soil.1 > 2.0 * def.stem_radius && soil.0 < 1.6 * def.stem_radius);
                let good = count > 0 && inward * 200 < count && count <= most && rooted;
                wrong += !good as usize;
                said += &format!("\n{} {id} {detail:?}: {count} triangles of {most}, {inward} of them inside out; from {low:.3} m, at the soil {:.3} to {:.3} m out", if good { "good " } else { "WRONG" }, soil.0, soil.1);
            }
            // Each corner of a ring is on the side where the last one's was, however steeply the stem turns.
            for s in &tree.stems {
                for two in rings(s, None, 8, Detail::Close).windows(2) {
                    let turned = two[0][0].1.dot(two[1][0].1);
                    assert!(turned > 0.9, "{id}: the bark of a {:?} is twisted, {turned}", s.part);
                }
            }
            // Behind the bark of what it stands on: the first ring of a limb or a branch lies within that one.
            for s in tree.stems.iter().filter(|s| matches!(s.part, Part::Limb | Part::Branch)) {
                let Some((on, t)) = s.on else { continue };
                let (thick, along) = (tree.stems[on].thick_at(t), tree.stems[on].at(t).1);
                for (p, _) in &rings(s, Some(thick), 8, Detail::Close)[0] {
                    let from = *p - s.line[0];
                    assert!((from - along * from.dot(along)).length() < thick * 1.001, "{id}: a branch's foot comes out behind its limb");
                }
            }
        }
        assert!(said.contains("good ") && wrong == 0, "{said}");
    }
}
