use super::*;
use crate::plant_mesh::PlantVisualRegistry;

const HEALTHY: Growing = Growing { t: 1.0, wilt: 0.0, detail: Detail::Whole, soil: OPEN_GROUND };

fn shipped() -> Vec<(String, CropLook)> {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron");
    let all = PlantVisualRegistry::from_ron(&std::fs::read_to_string(path).expect("data/plants_visual.ron")).expect("it parses");
    let mut crops: Vec<_> = all.crops.into_iter().collect();
    crops.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(crops.len() >= 20, "the beds' crops: {}", crops.len());
    crops
}

fn built(look: &CropLook, growing: Growing, seed: u64) -> PlantMeshBuilder {
    let mut b = PlantMeshBuilder::new();
    build_crop(&mut b, look, growing, seed);
    b
}

fn organ(b: &PlantMeshBuilder, i: u32) -> u32 {
    (b.vertices[i as usize].uv[0].round() as u32) >> 19 & 7
}

/// EVERY CROP CAN BE DRAWN AT EVERY AGE: sick or well, whole or plain, its corners are there, of finite places and of
/// length-one normals; a face's three corners are of one colour (the packed colour is a whole number, and one between
/// two others is none of them); and a face is lit from the side it is seen from.
/// Seen red 2026-12-25 with the two sides of a leaf changed over: "faces are lit from behind: arugula at 0.05, wilted 0, whole true: 240 of 300 ...".
#[test]
fn every_crop_is_drawn_at_every_age() {
    let mut behind = Vec::new();
    for (id, look) in shipped() {
        for t in [0.05, 0.3, 0.6, 0.8, 1.0] {
            for (detail, wilt) in [(Detail::Whole, 0.0), (Detail::Plain, 0.0), (Detail::Coarse, 0.0), (Detail::Whole, 1.0)] {
                let b = built(&look, Growing { t, wilt, detail, ..HEALTHY }, 11);
                assert!(b.indices.len() >= 12, "{id} at {t}: {} corners of faces", b.indices.len());
                for v in &b.vertices {
                    assert!(v.position.iter().chain(&v.normal).all(|x| x.is_finite()), "{id} at {t}: {v:?}");
                    assert!((Vec3::from(v.normal).length() - 1.0).abs() < 1.0e-3, "{id} at {t}: {v:?}");
                }
                let (mut wrong, mut faces) = (0, 0);
                for f in b.indices.chunks(3) {
                    let c: [_; 3] = std::array::from_fn(|i| b.vertices[f[i] as usize]);
                    assert!(c.iter().all(|v| v.uv == c[0].uv), "{id} at {t}: a face of two colours");
                    let [p, q, r] = c.map(|v| Vec3::from(v.position));
                    let square = (q - p).cross(r - p);
                    if square.length() > 1.0e-8 {
                        faces += 1;
                        wrong += usize::from(square.dot(c.iter().map(|v| Vec3::from(v.normal)).sum()) < 0.0);
                    }
                }
                // A ruffled leaf may fold over itself at an edge.
                if wrong * 50 > faces {
                    behind.push(format!("{id} at {t}, wilted {wilt}, {detail:?}: {wrong} of {faces}"));
                }
            }
        }
    }
    assert!(behind.is_empty(), "faces are lit from behind:\n{}", behind.join("\n"));
}

/// A CROP IS AS LARGE AS THE PLANT AND STAYS IN ITS BED. This is what was wrong: a lettuce a metre across, and a carrot whose root
/// came out of the bed's side. Full grown, each is between a hand and a little over a person high (a banana and a palm stay under a
/// room's five metres by far) and no wider than its vines reach;
/// nothing goes further than 5 cm into the soil; and what lies on the ground lies on the soil it has, also where its foot is near the
/// edge.
/// Seen red 2026-12-25 with vines let over the edge: "cucumber, seed 0: 0.097647265 m off its soil".
#[test]
fn a_crop_is_as_large_as_the_plant_and_stays_in_its_bed() {
    for (id, look) in shipped() {
        for seed in 0..12 {
            // A plot of 1 m, the plant 20 cm from two of its edges.
            let soil = ([-0.2, -0.2], [0.8, 0.8]);
            let b = built(&look, Growing { soil, ..HEALTHY }, seed);
            let (lo, hi) = b.vertices.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())));
            let a_tree = ["banana", "palm"].contains(&id.as_str());
            assert!((0.05..=if a_tree { 3.4 } else { 2.3 }).contains(&hi.y), "{id} is {} m tall", hi.y);
            // Past the edge of its bed a leaf hangs down.
            let on = |v: &[f32; 3]| (soil.0[0]..soil.1[0]).contains(&v[0]) && (soil.0[1]..soil.1[1]).contains(&v[2]);
            for v in b.vertices.iter().map(|v| v.position).filter(on) {
                assert!(v[1] > -0.05, "{id} goes {} m into the soil", -v[1]);
            }
            let wide = (hi.x - lo.x).max(hi.z - lo.z);
            assert!(wide < if a_tree { 3.4 } else if look.runner.is_some() { 2.0 } else { 1.9 }, "{id} is {wide} m wide");
            if look.runner.is_some() {
                // Its fruit, and its vines where they lie on the ground.
                for (i, v) in b.vertices.iter().enumerate() {
                    let on_the_ground = organ(&b, i as u32) == 2 || organ(&b, i as u32) == 4 && v.position[1] < 0.02;
                    let out = |x: f32| (soil.0[0] - x).max(x - soil.1[0]).max(0.0);
                    let off = out(v.position[0]).max(out(v.position[2]));
                    assert!(!on_the_ground || off < 0.06, "{id}, seed {seed}: {off} m off its soil at {:?}", v.position);
                }
            }
        }
    }
    let of = |name: &str| shipped().into_iter().find(|(id, _)| id == name).expect("it has its look").1;
    let wide = |look: &CropLook| {
        let b = built(look, HEALTHY, 3);
        b.vertices.iter().map(|v| Vec3::new(v.position[0], 0.0, v.position[2]).length()).fold(0.0, f32::max) * 2.0
    };
    let lettuce = wide(&of("lettuce"));
    assert!((0.25..0.5).contains(&lettuce), "a head of lettuce is {lettuce} m across");
}

/// IT GROWS: older, a crop is taller and has more of everything; its fruit shows only once it bears and turns from green to ripe; and a
/// dead one hangs lower than it stood and is browner.
/// Seen red 2026-12-25 with fruit that stays green: "green, then red: 0.6732238 and 1.9924124".
#[test]
fn a_crop_grows_bears_and_wilts() {
    let tall = |b: &PlantMeshBuilder| b.vertices.iter().map(|v| v.position[1]).fold(0.0, f32::max);
    let mut shrink = Vec::new();
    for (id, look) in shipped() {
        let at = |t: f32| built(&look, Growing { t, ..HEALTHY }, 5);
        let (young, half, old) = (at(0.1), at(0.5), at(1.0));
        let stake = look.stake.map_or(0.0, |s| s.0);
        // No two leaves rise alike, and the highest says how tall it is.
        if stake == 0.0 && !(tall(&young) < tall(&half) && tall(&half) < tall(&old) * 1.15) {
            shrink.push(format!("{id}: {} {} {} m", tall(&young), tall(&half), tall(&old)));
        }
        assert!(young.indices.len() < old.indices.len(), "{id} has as much of everything at a tenth of its age");
        let fruit = |b: &PlantMeshBuilder| b.indices.iter().filter(|i| organ(b, **i) == 2).count();
        // A garlic's bulb is there from the start.
        if let Some(from) = look.fruit.iter().map(|f| f.from).reduce(f32::min).filter(|from| *from > 0.02) {
            assert_eq!(fruit(&at(from - 0.02)), 0, "{id} bears before its time");
            assert!(fruit(&old) > 0, "{id} bears nothing");
        }
    }
    assert!(shrink.is_empty(), "no taller for being older:\n{}", shrink.join("\n"));
    let tomato = shipped().into_iter().find(|(id, _)| id == "tomato").expect("a tomato").1;
    let red = |t: f32, wilt: f32, what: u32| {
        let b = built(&tomato, Growing { t, wilt, ..HEALTHY }, 5);
        let of: Vec<f32> = (0..b.vertices.len() as u32)
            .filter(|i| organ(&b, *i) == what)
            .map(|i| {
                let c = crate::planet_surface::unpack_uv_to_color(b.vertices[i as usize].uv).0;
                c[0] / (c[1] + 1.0e-3)
            })
            .collect();
        of.iter().sum::<f32>() / of.len() as f32
    };
    assert!(red(0.65, 0.0, 2) < 1.5 && red(1.0, 0.0, 2) > 3.0, "green, then red: {} and {}", red(0.65, 0.0, 2), red(1.0, 0.0, 2));
    assert!(red(1.0, 1.0, 1) > 2.0 * red(1.0, 0.0, 1), "a dead tomato's leaves are brown");
}

/// A BANANA'S BUNCH HANGS FROM THE TOP OF ITS STEM, whole or plain: its fruit is a stem's length up and never at the end of a leaf, it
/// hangs beside the stem and not in it, and each fruit's tip is higher than its foot.
#[test]
fn a_banana_s_bunch_hangs_beside_its_stem() {
    let banana = shipped().into_iter().find(|(id, _)| id == "banana").expect("a banana").1;
    let stem = banana.stem.clone().expect("a false stem");
    for seed in 0..12 {
        for fine in [true, false] {
            let b = built(&banana, Growing { detail: if fine { Detail::Whole } else { Detail::Plain }, ..HEALTHY }, seed);
            let fruit: Vec<Vec3> = (0..b.vertices.len() as u32).filter(|i| organ(&b, *i) == 2).map(|i| b.vertices[i as usize].position.into()).collect();
            assert!(fruit.len() > 100, "seed {seed}: {} corners of fruit", fruit.len());
            for p in &fruit {
                let out = Vec3::new(p.x, 0.0, p.z).length();
                assert!((0.5..stem.height * 1.2).contains(&p.y), "seed {seed}, whole {fine}: a fruit is {} m up", p.y);
                assert!((stem.radius * 0.5..0.8).contains(&out), "seed {seed}, whole {fine}: a fruit is {out} m from the middle of the stem");
            }
            // A fruit is one rod: its first ring is its foot, its last its tip.
            let sides = if fine { banana.fruit[0].sides as usize } else { 3 };
            let rings = if fine { banana.fruit[0].outline.len() } else { 3 };
            for one in fruit.chunks(sides * rings) {
                let mean = |ring: &[Vec3]| ring.iter().map(|p| p.y).sum::<f32>() / sides as f32;
                assert!(mean(&one[..sides]) < mean(&one[one.len() - sides..]), "seed {seed}, whole {fine}: a fruit hangs its tip");
            }
        }
    }
}

/// NO TWO ARE ALIKE, AND ONE STAYS THE SAME: the same seed gives the same plant to the last bit; another gives another.
/// Seen red 2026-12-25 with one seed for all: "assertion `left != right` failed: arugula".
#[test]
fn the_same_seed_gives_the_same_crop() {
    let places = |look: &CropLook, seed: u64| built(look, HEALTHY, seed).vertices.iter().map(|v| v.position).collect::<Vec<_>>();
    for (id, look) in shipped() {
        assert_eq!(places(&look, 4), places(&look, 4), "{id}");
        assert_ne!(places(&look, 4), places(&look, 5), "{id}");
    }
}

/// FARTHER OFF IT COSTS LESS: built plain, a crop has at most two thirds of its corners, and stands as tall as it does.
/// Seen red 2026-12-25 with every leaf kept: "bean: 1599 corners plain, 2127 whole".
#[test]
fn a_plain_crop_costs_less() {
    for (id, look) in shipped() {
        let (fine, plain) = (built(&look, HEALTHY, 9), built(&look, Growing { detail: Detail::Plain, ..HEALTHY }, 9));
        assert!(plain.vertices.len() * 3 <= fine.vertices.len() * 2, "{id}: {} corners plain, {} whole", plain.vertices.len(), fine.vertices.len());
        let tall = |b: &PlantMeshBuilder| b.vertices.iter().map(|v| v.position[1]).fold(0.0, f32::max);
        assert!((tall(&plain) / tall(&fine) - 1.0).abs() < 0.3, "{id}: {} m plain, {} m whole", tall(&plain), tall(&fine));
        // Coarse, no more than a few hundred triangles, and still about as tall.
        let coarse = built(&look, Growing { detail: Detail::Coarse, ..HEALTHY }, 9);
        eprintln!("{id}: {} triangles whole, {} plain, {} coarse; {:.2} m tall", fine.indices.len() / 3, plain.indices.len() / 3, coarse.indices.len() / 3, tall(&fine));
        assert!(coarse.indices.len() <= plain.indices.len() && coarse.indices.len() / 3 <= 900, "{id}: {} triangles coarse, {} plain", coarse.indices.len() / 3, plain.indices.len() / 3);
        assert!((tall(&coarse) / tall(&fine) - 1.0).abs() < 0.4, "{id}: {} m coarse, {} m whole", tall(&coarse), tall(&fine));
    }
}

/// A FLOWER OPENS PETAL BY PETAL, from a bud, in a colour that changes from its foot to its tip, and not every plant in the same: a rose
/// built close by has many colours in one petal where a far one has a dot; all in bud it has no petal; and its plants come in each of
/// its four colours.
#[test]
fn a_flower_opens_petal_by_petal() {
    let mut rose = shipped().into_iter().find(|(id, _)| id == "rose").expect("a rose").1;
    rose.leaves.clear();
    let colours = |b: &PlantMeshBuilder| b.vertices.iter().map(|v| v.uv.map(f32::to_bits)).collect::<std::collections::BTreeSet<_>>().len();
    let (near, far) = (built(&rose, HEALTHY, 1), built(&rose, Growing { detail: Detail::Coarse, ..HEALTHY }, 1));
    assert!(colours(&near) > 60 && colours(&far) < 12, "{} colours close by, {} far off", colours(&near), colours(&far));
    let shut = |share: f32| {
        let mut look = rose.clone();
        look.flowers[0].shut = share;
        built(&look, HEALTHY, 1).indices.len() / 3
    };
    assert!(shut(1.0) * 4 < shut(0.0), "all in bud a rose has {} triangles, all open {}", shut(1.0), shut(0.0));
    // The mean colour of what is not green, by plant.
    let own: Vec<Vec3> = (0..4)
        .map(|seed| {
            let b = built(&rose, HEALTHY, seed);
            let petals: Vec<Vec3> = (0..b.vertices.len() as u32).filter(|i| organ(&b, *i) == 1).map(|i| crate::planet_surface::unpack_uv_to_color(b.vertices[i as usize].uv).0.into()).collect();
            petals.iter().sum::<Vec3>() / petals.len() as f32
        })
        .collect();
    for (n, a) in own.iter().enumerate() {
        assert!(own[..n].iter().all(|b| a.distance(*b) > 0.08), "two of four roses are of one colour: {own:?}");
    }
}

/// A ROUND HEAD HAS ITS PETALS ALL OVER IT, below its middle too. An allium's was a smooth purple cone in a thin collar (seen on the
/// town hall's roof, 2026-12-25).
#[test]
fn a_round_head_has_petals_all_over() {
    let quarters = |id: &str| {
        let mut look = shipped().into_iter().find(|(name, _)| name == id).expect("it is in the file").1;
        look.leaves.clear();
        (look.flowers[0].count, look.flowers[0].to) = (1, 2.0);
        let b = built(&look, HEALTHY, 5);
        let petals: Vec<Vec3> = b.vertices.iter().enumerate().filter(|(i, _)| organ(&b, *i as u32) == 1).map(|(_, v)| Vec3::from(v.position)).collect();
        assert!(!petals.is_empty(), "{id}: no petals");
        let (low, high) = petals.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let middle = (low + high) * 0.5;
        petals.iter().map(|p| [p.x > middle.x, p.y > middle.y, p.z > middle.z]).collect::<std::collections::BTreeSet<_>>().len()
    };
    for id in ["allium", "chive", "clover"] {
        assert_eq!(quarters(id), 8, "{id}");
    }
}

/// A CLUMP'S STEMS COME OUT OF ALL OF ITS FOOT, not of a ring round a bare middle, as lavender's did (2026-12-25).
#[test]
fn a_clump_is_full_in_the_middle() {
    let mut look = shipped().into_iter().find(|(name, _)| name == "lavender").expect("it is in the file").1;
    (look.leaves, look.fruit) = (Vec::new(), Vec::new());
    let feet: Vec<f32> = built(&look, HEALTHY, 3).vertices.iter().filter(|v| v.position[1] < 0.004).map(|v| Vec3::new(v.position[0], 0.0, v.position[2]).length()).collect();
    let edge = feet.iter().copied().fold(0.0, f32::max);
    let inside = feet.iter().filter(|r| **r < edge * 0.6).count();
    assert!(edge > 0.03 && inside * 5 > feet.len(), "{inside} of {} corners at its foot are within 0.6 of its {edge} m", feet.len());
}
