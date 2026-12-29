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
            for (detail, wilt) in [(Detail::Whole, 0.0), (Detail::Plain, 0.0), (Detail::Coarse, 0.0), (Detail::Whole, 1.0), (Detail::Close, 0.0)] {
                let b = built(&look, Growing { t, wilt, detail, ..HEALTHY }, 11);
                assert!(b.indices.len() >= 12, "{id} at {t}: {} corners of faces", b.indices.len());
                for v in &b.vertices {
                    assert!(v.position.iter().chain(&v.normal).all(|x| x.is_finite()), "{id} at {t}: {v:?}");
                    assert!((v.direction().length() - 1.0).abs() < 1.0e-3, "{id} at {t}: {v:?}");
                }
                let (mut wrong, mut faces) = (0, 0);
                for f in b.indices.chunks(3) {
                    let c: [_; 3] = std::array::from_fn(|i| b.vertices[f[i] as usize]);
                    assert!(c.iter().all(|v| v.uv == c[0].uv), "{id} at {t}: a face of two colours");
                    let [p, q, r] = c.map(|v| Vec3::from(v.position));
                    let square = (q - p).cross(r - p);
                    if square.length() > 1.0e-8 {
                        faces += 1;
                        wrong += usize::from(square.dot(c.iter().map(|v| v.direction()).sum()) < 0.0);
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
        // Of a plain one: near by a spike of flowers is no body but its flowers.
        let fruit = |t: f32| {
            let b = built(&look, Growing { t, detail: Detail::Plain, ..HEALTHY }, 5);
            b.indices.iter().filter(|i| organ(&b, **i) == 2).count()
        };
        // A garlic's bulb is there from the start.
        if let Some(from) = look.fruit.iter().map(|f| f.from).reduce(f32::min).filter(|from| *from > 0.02) {
            assert_eq!(fruit(from - 0.02), 0, "{id} bears before its time");
            assert!(fruit(1.0) > 0, "{id} bears nothing");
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

/// NO CORNER SHOWS FROM WHERE YOU STAND (2026-12-27): a bowed edge cut into as many straight pieces as `smooth` says stands off its bow by
/// less than shows from there, and one piece fewer would show.
#[test]
fn a_blade_has_as_many_pieces_as_it_takes() {
    for (wide, from) in [(0.17, WHOLE_FROM_M), (0.05, WHOLE_FROM_M), (0.17, PLAIN_FROM_M)] {
        let edge = |x: f32| 2.0 * wide * x * (1.0 - x);
        let off = |n: usize| {
            let straight = |x: f32| {
                let near = (x * n as f32).floor().min(n as f32 - 1.0) / n as f32;
                let far = near + 1.0 / n as f32;
                edge(near) + (edge(far) - edge(near)) * (x - near) * n as f32
            };
            (0..=2000).map(|i| i as f32 / 2000.0).map(|x| (edge(x) - straight(x)).abs()).fold(0.0, f32::max)
        };
        let n = smooth(0.4, wide, 0.0, from);
        assert!(n > 2 && off(n) <= from * SHOWS * 1.01 && off(n - 1) > from * SHOWS, "{wide} m wide from {from} m on: {n} pieces, {} m off", off(n));
    }
    // A strap that bows needs them for its bow.
    assert!(smooth(0.6, 0.02, 2.0, WHOLE_FROM_M) > smooth(0.6, 0.02, 0.0, WHOLE_FROM_M));
}

/// RIGHT BEFORE YOUR EYES IT IS THE SAME PLANT, only finer: with its leaves and petals of many small pieces each stem, leaf and flower
/// stands where it stood, so that nothing jumps as you come near; and no plant costs more than ten times as much.
#[test]
fn close_by_it_is_the_same_plant_but_finer() {
    let ends = |b: &PlantMeshBuilder| b.vertices.iter().map(|v| Vec3::from(v.position)).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
    let mut finer = 0;
    for (id, look) in shipped() {
        let (whole, close) = (built(&look, HEALTHY, 9), built(&look, Growing { detail: Detail::Close, ..HEALTHY }, 9));
        let (n, m) = (whole.indices.len() / 3, close.indices.len() / 3);
        let shaped = look.leaves.iter().any(|l| l.shaped.is_some() && l.torn == 0.0) || look.flowers.iter().any(|f| f.shaped.is_some() && !f.ball);
        assert_eq!(m > n, shaped, "{id}: {n} triangles whole, {m} close by");
        finer += usize::from(shaped);
        eprintln!("{id}: {n} triangles whole, {m} close by");
        assert!(m <= n * 10, "{id}: {n} triangles whole, {m} close by");
        let ((l, h), (cl, ch)) = (ends(&whole), ends(&close));
        let apart = (l - cl).abs().max((h - ch).abs()).max_element();
        assert!(apart <= 0.012 + (h - l).max_element() * 0.03, "{id} is {apart} m larger or smaller close by");
    }
    assert!(finer >= 20, "{finer} plants have leaves of a shape");
}

/// A SPIKE IS MADE OF FLOWERS (2026-12-25): a lavender's, a sage's and a grass's plume are smooth bodies from a few steps off, which close by
/// looked like strings of beads and cigars. Near by each is as many small ones as its row says, on all sides of it, no longer and hardly
/// wider than the body they make.
#[test]
fn a_spike_is_made_of_flowers() {
    let spiked: Vec<_> = shipped().into_iter().filter(|(_, l)| l.fruit.iter().any(|f| f.florets.is_some())).collect();
    assert!(spiked.len() >= 3, "{} plants have florets", spiked.len());
    for (id, look) in spiked {
        // One spike on a stem straight up, and nothing else.
        let mut fruit = look.fruit.iter().find(|f| f.florets.is_some()).expect("just asked").clone();
        fruit.count = 1;
        let stem = look.stem.clone().map(|s| StemLook { count: 1, lean: 0.0, ..s });
        let one = CropLook { stem, leaves: vec![], flowers: vec![], fruit: vec![fruit.clone()], ..look };
        let florets = fruit.florets.expect("it has them");
        let (near, off) = (built(&one, HEALTHY, 3), built(&one, Growing { detail: Detail::Plain, ..HEALTHY }, 3));
        let of = |b: &PlantMeshBuilder, what: u32| (0..b.vertices.len()).filter(|i| organ(b, *i as u32) == what).map(|i| Vec3::from(b.vertices[i].position)).collect::<Vec<_>>();
        let (kites, body) = (of(&near, 1), of(&off, 2));
        assert_eq!(kites.len(), florets.count as usize * 8, "{id}: its corners near by");
        assert!(of(&near, 2).is_empty() && !body.is_empty() && of(&off, 1).is_empty(), "{id}: florets near by, a body farther off");
        let ends = |p: &[Vec3]| p.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.y), h.max(p.y)));
        let ((low, high), (from, to)) = (ends(&kites), ends(&body));
        assert!((low - from).abs() < 0.02 && (high - to).abs() < 0.03, "{id}: florets from {low} to {high} m, the body from {from} to {to}");
        let middle = body.iter().sum::<Vec3>() / body.len() as f32;
        let out = |p: &Vec3| Vec3::new(p.x - middle.x, 0.0, p.z - middle.z);
        let sides = kites.iter().map(|p| out(p).normalize_or_zero()).sum::<Vec3>().length() / kites.len() as f32;
        assert!(sides < 0.25, "{id}: its florets stand to one side, {sides}");
        // From the side you see their faces and not their edges.
        let level: Vec<f32> = near.vertices.iter().enumerate().filter(|(i, _)| organ(&near, *i as u32) == 1).map(|(_, v)| v.direction().with_y(0.0).length()).collect();
        let level = level.iter().sum::<f32>() / level.len() as f32;
        assert!(level > 0.6, "{id}: its florets face up and down, {level}");
        let wide = |p: &[Vec3]| p.iter().map(|p| out(p).length()).fold(0.0, f32::max);
        assert!(wide(&kites) < wide(&body) + florets.length, "{id}: {} m wide near by, {} m farther off", wide(&kites), wide(&body));
    }
}

/// EACH STEM HAS ITS LEAVES ALL ROUND IT, and a clump's leaves are at every height: counted over all the stems at once, the leaves of one of
/// thirteen came out on nearly one side of it, and those of all of them in two rings (seen in a drawing, 2026-12-25).
#[test]
fn each_stem_has_leaves_all_round_it() {
    let stem = StemLook { count: 13, height: 1.0, radius: 0.002, lean: 0.0, colour: [0.1, 0.2, 0.05] };
    let mut look = shipped().into_iter().find(|(id, _)| id == "meadow_sage").expect("a sage").1;
    let leaf = LeafLook { on: LeafAt::Stem { from: 0.2, to: 0.8, opposite: false }, count: 13 * 5, length: 0.05, steps: 1, rise: (0.0, 0.0), sizes: vec![], shape: None, shaped: None, ..look.leaves[0].clone() };
    (look.stem, look.leaves, look.fruit) = (Some(stem), vec![leaf], vec![]);
    let b = built(&look, HEALTHY, 3);
    // Eight corners a leaf, the first its foot, the third its tip.
    let leaves: Vec<Vec3> = (0..b.vertices.len()).filter(|i| organ(&b, *i as u32) == 1).map(|i| Vec3::from(b.vertices[i].position)).collect();
    let leaves: Vec<(Vec3, Vec3)> = leaves.chunks(8).map(|c| (c[0], (c[2] - c[0]).normalize())).collect();
    assert_eq!(leaves.len(), 13 * 5);
    for stem in 0..13 {
        let sum: Vec3 = leaves.iter().skip(stem).step_by(13).map(|l| l.1).sum();
        assert!(sum.length() < 2.0, "stem {stem}: its five leaves point one way, {}", sum.length());
    }
    let mut heights: Vec<f32> = leaves.iter().map(|l| l.0.y).collect();
    heights.sort_by(f32::total_cmp);
    let gap = heights.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    assert!(gap < 0.06, "a gap of {gap} m between the leaves of a clump");
}

/// EVERY CORNER OF A SHAPED LEAF KNOWS WHERE ON IT IT LIES: which shape it is of, its foot at 0, its tip at 1, its middle rib at a half and
/// its two edges at both sides, at every detail; and no stem or fruit is taken for a leaf.
#[test]
fn a_leaf_s_corners_know_where_they_lie() {
    let hosta = shipped().into_iter().find(|(id, _)| id == "hosta").expect("a hosta").1;
    let kind = hosta.leaves[0].shaped.as_ref().expect("its leaves have a shape").kind;
    let petal = hosta.flowers[0].shaped.as_ref().expect("its petals too").kind;
    for detail in [Detail::Close, Detail::Whole, Detail::Plain, Detail::Coarse] {
        let b = built(&hosta, Growing { detail, ..HEALTHY }, 3);
        let spots: Vec<_> = b.vertices.iter().map(|v| v.leaf_spot()).filter(|s| s.kind == kind).collect();
        assert!(spots.len() > 20, "{detail:?}: {} corners of leaf", spots.len());
        let ends = |of: fn(&LeafSpot) -> f32| spots.iter().map(of).fold((1.0f32, 0.0f32), |(l, h), v| (l.min(v), h.max(v)));
        let ((foot, tip), (left, right)) = (ends(|s| s.along), ends(|s| s.across));
        assert!(foot < 0.12 && tip > 0.99, "{detail:?}: along from {foot} to {tip}");
        assert!(left < 0.08 && right > 0.92, "{detail:?}: across from {left} to {right}");
        assert!(spots.iter().filter(|s| (s.across - 0.5).abs() < 0.002).count() * 4 > spots.len(), "{detail:?}: few corners on the middle rib");
        for v in &b.vertices {
            let organ = (v.uv[0].round() as u32) >> 19 & 7;
            assert!([0, kind, petal].contains(&v.leaf_spot().kind) && (v.leaf_spot().kind == 0 || organ == 1), "{detail:?}: {:?} on organ {organ}", v.leaf_spot());
        }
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

/// A DOUBLE FLOWER CLOSES OVER ITS MIDDLE: a rose's highest petals stand round its middle, and its lowest reach far out, where it was one
/// flat disc like a daisy's (seen at home 1, 2026-12-25). With the inner rows no steeper than a daisy's it is one.
#[test]
fn a_double_flower_closes_over_its_middle() {
    let mut look = shipped().into_iter().find(|(name, _)| name == "rose").expect("it is in the file").1;
    look.leaves.clear();
    look.stem.as_mut().expect("its stems").lean = 0.0;
    (look.flowers[0].on, look.flowers[0].count, look.flowers[0].shut) = (FlowerAt::Top(0.0), 1, 0.0);
    // How far out its highest quarter is on the whole, as a share of its reach.
    let shut_in = |look: &CropLook| {
        let b = built(look, HEALTHY, 5);
        let petals: Vec<Vec3> = b.vertices.iter().enumerate().filter(|(i, _)| organ(&b, *i as u32) == 1).map(|(_, v)| Vec3::from(v.position)).collect();
        let (low, high) = petals.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let middle = (low + high) * 0.5;
        let out = |p: &Vec3| Vec3::new(p.x - middle.x, 0.0, p.z - middle.z).length();
        let top: Vec<f32> = petals.iter().filter(|p| p.y > low.y + (high.y - low.y) * 0.75).map(out).collect();
        top.iter().sum::<f32>() / top.len() as f32 / petals.iter().map(out).fold(0.0, f32::max)
    };
    let double = shut_in(&look);
    look.flowers[0].inner = 0.5;
    let single = shut_in(&look);
    assert!(double < 0.53 && single > double + 0.1, "its highest petals stand {double} of its reach out, a flat one's {single}");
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
