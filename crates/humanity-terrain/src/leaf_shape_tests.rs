use super::*;
use crate::crop_mesh::LeafLook;
use crate::plant_mesh::PlantVisualRegistry;

fn shipped() -> PlantVisualRegistry {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron");
    PlantVisualRegistry::from_ron(&std::fs::read_to_string(path).expect("data/plants_visual.ron")).expect("it parses")
}

/// EVERY SHAPE IN THE FILE IS A LEAF, AND EVERY NAME IS A SHAPE: its numbers are within bounds, some plant has it, and no plant names one
/// that is not there. They number no more than their pictures' places on the card.
#[test]
fn every_shape_is_sound_and_some_plant_s() {
    let all = shipped();
    assert!((20..=100).contains(&all.leaf_shapes.len()), "{} shapes", all.leaf_shapes.len());
    let wrong: Vec<String> = all.leaf_shapes.iter().flat_map(|(id, s)| s.problems().into_iter().map(move |p| format!("{id}: {p}"))).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let mut named = std::collections::BTreeSet::new();
    for (id, crop) in &all.crops {
        let of = crop.leaves.iter().map(|l| (&l.shape, &l.shaped)).chain(crop.flowers.iter().map(|f| (&f.shape, &f.shaped)));
        for (name, shaped) in of.filter_map(|(name, shaped)| Some((name.clone()?, shaped))) {
            let kind = all.leaf_shapes.keys().position(|k| *k == name).unwrap_or_else(|| panic!("{id} has leaves of the shape {name}, which is none"));
            assert_eq!(shaped.as_ref().map(|s| s.kind as usize), Some(kind + 1), "{id}'s {name}");
            named.insert(name);
        }
        let bare = |l: &&LeafLook| l.shape.is_none() && l.outline.is_empty();
        assert!(crop.leaves.iter().find(bare).is_none(), "{id} has leaves of no shape and no outline");
    }
    // The trees' and the bushes' crowns name theirs too.
    for (id, crown) in all.plants.iter().filter_map(|(id, p)| Some((id, p.crown.as_ref()?))) {
        let kind = all.leaf_shapes.keys().position(|k| *k == crown.shape).unwrap_or_else(|| panic!("{id}'s crown has leaves of the shape {}, which is none", crown.shape));
        assert_eq!(crown.shaped.as_ref().map(|s| s.kind as usize), Some(kind + 1), "{id}'s {}", crown.shape);
        named.insert(crown.shape.clone());
    }
    // And so do the planet's trees that stand in gardens and streets, every one of them.
    for (id, plant) in all.plants.iter().filter(|(_, p)| p.planet_tree.is_some()) {
        let leaf = plant.planet_leaf.as_ref().unwrap_or_else(|| panic!("{id}'s single leaves are triangles"));
        let kind = all.leaf_shapes.keys().position(|k| *k == leaf.shape).unwrap_or_else(|| panic!("{id} has leaves of the shape {}, which is none", leaf.shape));
        assert_eq!(leaf.shaped.as_ref().map(|s| s.kind as usize), Some(kind + 1), "{id}'s {}", leaf.shape);
        named.insert(leaf.shape.clone());
    }
    let unused: Vec<&String> = all.leaf_shapes.keys().filter(|k| !named.contains(*k)).collect();
    assert!(unused.is_empty(), "no plant has {unused:?}");
}

/// THE BLADE FITS ITS PICTURE: just within the blade's edge the picture has leaf, just beyond it has none, on both sides, for every shape;
/// and its middle has leaf from its foot to its tip.
#[test]
fn a_blade_s_edge_is_its_picture_s() {
    const PX: usize = 256;
    for (id, shape) in shipped().leaf_shapes {
        let (outline, picture) = (Outline::of(&shape), shape.picture(PX));
        let on = |(along, across): (f32, f32)| {
            let place = |v: f32| (v * PX as f32) as usize;
            (0.0..1.0).contains(&along) && (0.0..1.0).contains(&across) && picture[place(along) * PX + place(across)].inside > 0.0
        };
        for k in 4..=36 {
            let t = k as f32 / 40.0;
            assert!(on(outline.spot(t, 0.0, MOST_PIECES)), "{id}: a hole in its middle at {t}");
            // A tooth may be missing there, and a very narrow place is less than a dot.
            for side in [-1.0f32, 1.0] {
                if outline.wide(t, MOST_PIECES) > 0.3 {
                    assert!(on(outline.spot(t, side * 0.9, MOST_PIECES)), "{id}: no leaf within its edge at {t}, side {side}");
                    assert!(!on(outline.spot(t, side * 1.07, MOST_PIECES)), "{id}: leaf beyond its edge at {t}, side {side}");
                }
            }
        }
        let ribs = picture.iter().filter(|d| d.inside > 0.0 && d.thick > 1.2).count();
        let all = picture.iter().filter(|d| d.inside > 0.0).count();
        assert!(picture.iter().all(|d| d.thick > 0.5 && d.thick <= MOST_THICK && d.high.abs() < 0.1 && (0.0..=MOST_INSIDE).contains(&d.inside)), "{id}");
        assert!(all * 4 > PX * PX && ribs * 3 < all, "{id}: {all} dots of leaf, {ribs} of rib");
        // A leaf's ribs are thicker than what lies between them, or no light would show them.
        assert!(ribs * 200 > all, "{id}: {ribs} of {all} dots are rib");
    }
}

/// A PETAL OF TWO PIECES IS AS LARGE AS THE SAME OF MANY, so that a flower does not turn into a star a few steps off; a leaf ends in its point
/// however many it has.
#[test]
fn a_petal_of_few_pieces_is_as_broad() {
    let area = |o: &Outline, n: usize| o.rows(n).windows(2).map(|w| (w[1] - w[0]) * (o.wide(w[0], n) + o.wide(w[1], n)) * 0.5).sum::<f32>();
    let mut petals = 0;
    for (id, shape) in shipped().leaf_shapes {
        let o = Outline::of(&shape);
        if !shape.petal {
            assert!((1..=MOST_PIECES).all(|n| o.wide(1.0, n) == 0.0), "{id} has no point");
            continue;
        }
        petals += 1;
        let (two, many) = (area(&o, 2), area(&o, MOST_PIECES));
        assert!((two / many - 1.0).abs() < 0.2, "{id}: {two} of two pieces, {many} of many");
        assert!(o.wide(1.0, MOST_PIECES) < 0.5, "{id} is cut off: {}", o.wide(1.0, MOST_PIECES));
    }
    assert!(petals >= 6, "{petals} petals");
}

/// THE WAY TO THE EDGE IS THE NEAREST ONE: the same as by asking every dot, on a leaf with a hole in it, with dots taller than wide.
#[test]
fn the_way_to_the_edge_is_the_nearest() {
    const PX: usize = 40;
    let on: Vec<bool> = (0..PX * PX)
        .map(|i| {
            let (x, y) = ((i % PX) as f32 - 18.0, (i / PX) as f32 - 21.0);
            x * x + y * y * 0.8 < 300.0 && (x - 5.0) * (x - 5.0) + y * y > 9.0 && i % 97 != 0
        })
        .collect();
    let (wide, tall) = (0.4, 1.1);
    let quick = ways_out(&on, PX, wide, tall);
    for row in 0..PX as i32 {
        for dot in 0..PX as i32 {
            let mut nearest = f32::MAX;
            for r in -1..=PX as i32 {
                for d in -1..=PX as i32 {
                    let within = (0..PX as i32).contains(&r) && (0..PX as i32).contains(&d);
                    if !within || !on[(r * PX as i32 + d) as usize] {
                        nearest = nearest.min(glam::Vec2::new((d - dot) as f32 * wide, (r - row) as f32 * tall).length());
                    }
                }
            }
            let got = quick[(row * PX as i32 + dot) as usize];
            assert!((got - nearest).abs() < 1.0e-3, "row {row}, dot {dot}: {got}, not {nearest}");
        }
    }
}

/// A BLADE'S ROWS go up from its foot to its tip, none twice, however many; and a round foot has more of them than its middle.
#[test]
fn the_rows_of_a_blade_go_up() {
    for (id, shape) in shipped().leaf_shapes {
        let outline = Outline::of(&shape);
        for pieces in 1..=MOST_PIECES {
            let rows = outline.rows(pieces);
            assert_eq!((rows.len(), rows[0], rows[pieces]), (pieces + 1, 0.0, 1.0), "{id} of {pieces}");
            assert!(rows.windows(2).all(|w| w[0] < w[1]), "{id} of {pieces}: {rows:?}");
        }
    }
    let poppy = Outline::of(&LeafShape { wide: 1.2, at: 0.62, point: 0.36, foot: Some(0.5), heart: 0.0, notch: 0.0, lobes: 0, deep: 0.0, teeth: 0, veins: 0, rise: 0.0, lines: 9, rib: 0.0, puff: 0.008, petal: true });
    let rows = poppy.rows(8);
    assert!(rows[8] - rows[7] < 0.06, "a round tip is cut straight across: {rows:?}");
}
