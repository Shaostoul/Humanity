//! The lawns of data/ship/lawns.ron, their patches of blades and their flowers (lawns.rs).

use super::*;
use crate::gardens::GardenPlan;
use crate::ship_looks::{Pattern, ShipLooks};

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn lawns() -> Lawns {
    Lawns::load(&data()).expect("data/ship/lawns.ron")
}

/// EVERY GREEN GROUND HAS ITS GRASS. Each lawn grows on a drawn row of looks.ron, and each row drawn as a lawn has
/// one, or it would be a flat sheet close by; the Commons', the town square's and the mall's gardens, every
/// homestead's open grass and the strips along the streets are laid in ground that something grows on. And no garden's ground is a look
/// for far off, whose patches are wider than you see at once: bare, it is one flat colour where you stand.
#[test]
fn every_green_ground_has_its_grass() {
    let (lawns, looks) = (lawns(), ShipLooks::load(&data()).expect("data/ship/looks.ron"));
    for l in &lawns.lawns {
        let row = looks.looks.iter().find(|r| r.material == l.look);
        assert!(row.is_some_and(|r| r.pattern != Pattern::Void), "a lawn grows on {}, which looks.ron does not draw", l.look);
    }
    for r in looks.looks.iter().filter(|r| r.pattern == Pattern::Lawn) {
        assert!(lawns.on(&r.material).is_some(), "{} is drawn as a lawn, and nothing grows on it", r.material);
    }
    assert!(lawns.on("street_strip").is_some(), "the streets' strips are bare soil");
    let plans = GardenPlan::load_all(&data());
    let green = [
        "commons_court",
        "commons_green",
        "fore_green",
        "hub_green",
        "lawn_and_beds",
        "mall_arcade",
        "open_grass",
        "open_meadow",
        "orchard",
        "park_orchard",
        "south_orchard",
        "town_back",
        "town_roof",
        "town_square",
        "wild_garden",
    ];
    for id in green {
        let plan = &plans.iter().find(|(p, _)| p == id).unwrap_or_else(|| panic!("no garden plan {id}")).1;
        let grows = plan.ground.iter().map(|g| &g.look).chain(&plan.floor).any(|look| lawns.on(look).is_some());
        assert!(grows, "{id} lays nothing that grows");
    }
    for (id, plan) in &plans {
        for look in plan.ground.iter().map(|g| &g.look).chain(&plan.floor).filter(|look| lawns.on(look).is_none()) {
            let row = looks.looks.iter().find(|r| r.material == *look).unwrap_or_else(|| panic!("{id} is laid in {look}, which looks.ron has not"));
            assert!(row.size_m.0 <= 3.0, "{id} is laid in {look}, whose patches are {} m wide, and nothing grows on it", row.size_m.0);
        }
    }
}

/// THE EARTH HAS GRASS (the operator), AND SO HAS A HOME: in every garden a homestead may have, tall along the far edge and the
/// street's, and mown before the front door and along the walk to it; and so on the open grass by its fence and in its middle.
#[test]
fn a_homes_grass_is_mown_near_the_house_and_tall_at_the_edge() {
    let design = crate::ship_structure::HomeDesign::built_in("homestead").expect("the shipped homestead");
    let plans = GardenPlan::load_all(&data());
    let mut gardens = 0;
    for (id, plan) in &plans {
        let (tall, mown): (&[(f32, f32)], &[(f32, f32)]) = match plan.zone.as_str() {
            "room-garden" if plan.place.is_none() => (&[(9.0, 0.4), (25.0, 0.4), (0.4, 12.0), (0.4, 18.0)], &[(29.0, 29.0), (24.0, 33.0), (14.0, 32.4)]),
            "room-grass" => (&[(0.4, 36.0), (0.4, 45.0)], &[(6.5, 40.0), (12.5, 54.0)]),
            _ => continue,
        };
        gardens += 1;
        let ground = plan.ground_on(&design.body.zones);
        let look = |at: (f32, f32)| {
            let of = |g: &&(crate::gardens::GroundArea, f32)| { let (x0, z0, x1, z1) = g.0.rect(); (x0..x1).contains(&at.0) && (z0..z1).contains(&at.1) };
            ground.iter().find(of).map(|g| g.0.look.as_str())
        };
        for at in tall {
            assert_eq!(look(*at), Some("meadow"), "{id} at {at:?}");
        }
        for at in mown {
            assert_eq!(look(*at), Some("mown_lawn"), "{id} at {at:?}");
        }
    }
    assert!(gardens >= 5, "only {gardens} gardens of a homestead's were looked at");
}

/// The triangles and the corners of a blade of `pieces`: one that is cut off has two corners at its tip.
fn made_of(pieces: usize, cut: bool) -> (usize, usize) {
    match (pieces, cut) {
        (1, _) => (1, 3),
        (n, true) => (2 * n, 2 * n + 2),
        (n, false) => (2 * n - 1, 2 * n + 1),
    }
}

/// A BLADE OF MORE PIECES IS THE SAME BLADE, BOWED: its foot and its tip where the one of two pieces has them, its corners on one curve that
/// falls over more and more, narrower to its point, and about as much leaf. The nearest grass of the meadow is such.
#[test]
fn a_blade_of_more_pieces_is_bowed() {
    let at = |pieces: u32| (0..=pieces).map(|k| Blade::at(k, pieces, false)).collect::<Vec<_>>();
    let (two, four) = (at(2), at(4));
    assert_eq!((two[0], two[2], two[1]), (four[0], four[4], four[2]), "the same foot, tip and middle");
    let steeper = |w: &[(f32, f32, f32)]| (w[1].1 - w[0].1) / (w[1].0 - w[0].0);
    let falls: Vec<f32> = four.windows(2).map(steeper).collect();
    assert!(falls.windows(2).all(|w| w[1] > w[0] + 0.2), "it falls over by {falls:?}, piece by piece");
    assert!(four.windows(2).all(|w| w[1].0 > w[0].0 && w[1].2 < w[0].2), "{four:?}");
    for cut in [false, true] {
        let leaf = |pieces: u32| Blade::leaf(pieces, cut);
        assert!((leaf(1) - 0.5).abs() < 1e-6 && leaf(2) > 0.6 && (leaf(4) / leaf(2) - 1.0).abs() < 0.08, "{} {} {}", leaf(1), leaf(2), leaf(4));
    }
    let lawns = lawns();
    let nearest = lawns.lawns[lawns.on("meadow").expect("the meadow")].blades[0];
    assert!(nearest.pieces >= 4 && nearest.to_m < 3.0, "{nearest:?}");
}

/// As the settings are shipped.
const AS_IT_SAYS: Making = Making { blades: 1.0, wide: 1.0, bent: true };

/// A PATCH IS BLADES THAT STAND. In every row, fullness and variant: as many blades as the row says (the short turf three times its
/// share), fewer and wider
/// when they are made so; each with its foot on the ground inside the patch, no higher than the patch; every triangle seen
/// from the side its normal is on; and the feet spread evenly, about a quarter of them in a quarter of the patch.
#[test]
fn a_patch_is_blades_that_stand() {
    for lawn in lawns().lawns.iter().filter(|l| !l.blades.is_empty()) {
        for (row, of) in lawn.blades.iter().enumerate() {
            let quad = if of.between.is_some() { 2 } else { 0 };
            let (each, corners) = made_of(of.pieces as usize, lawn.cut);
            for (full, variant) in lawn.fulls(row).flat_map(|f| (0..=AT_THE_EDGE).map(move |v| (f, v))) {
                let (vs, is) = lawn.patch(row, full, variant, &AS_IT_SAYS);
                let turf = if full == 0 { 3.0 } else { 1.0 };
                let blades = (of.per_m2 as f32 * of.patch_m().powi(2) * FULL[full] * turf).round() as usize;
                // An ear of grass is five triangles, after the blades.
                assert_eq!(is.len() / 3, blades * each + quad + 5 * lawn.ears(row, full, &AS_IT_SAYS), "{} row {row}", lawn.look);
                faces_as_it_is_lit(&vs, &is, lawn.tall_m());
                let feet: Vec<&Vertex> = vs.iter().skip(quad * 2).step_by(corners).take(blades).collect();
                assert_eq!(feet.len(), blades);
                let inside = of.patch_m() * 0.5 + of.wide_mm * 0.001;
                assert!(feet.iter().all(|v| v.position[1] == 0.0 && v.position[0].abs() <= inside && v.position[2].abs() <= inside), "a foot outside its patch");
                assert!(vs.iter().all(|v| (0.0..=1.0).contains(&v.position[1])), "a blade higher than its patch");
                let quarter = feet.iter().filter(|v| v.position[0] > 0.0 && v.position[2] > 0.0).count() as f32 / blades as f32;
                assert!((0.1..0.4).contains(&quarter), "{} row {row}: {quarter} of the blades stand in a quarter of the patch", lawn.look);
            }
            let quarter = Making { blades: 0.25, wide: 4.0, bent: true };
            let ears = 5 * lawn.ears(row, EVEN, &quarter);
            let (few, is) = lawn.patch(row, EVEN, 0, &quarter);
            let (all, _) = lawn.patch(row, EVEN, 0, &AS_IT_SAYS);
            // The first blade, where it is widest: a corner and the next, at one height.
            let wide = |vs: &[Vertex]| {
                let at: Vec<Vec3> = vs[quad * 2..].iter().take(corners).map(|v| Vec3::from(v.position)).collect();
                at.windows(2).filter(|p| p[0].y == p[1].y).map(|p| (p[0] - p[1]).length()).fold(0.0, f32::max)
            };
            let blades = (of.per_m2 as f32 * of.patch_m().powi(2) * 0.25).round() as usize;
            assert!(is.len() / 3 == blades * each + quad + ears && (wide(&few) / wide(&all) - 4.0).abs() < 0.01, "a quarter of the blades are four times as wide");
            let (straight, is) = lawn.patch(row, EVEN, 0, &Making { bent: false, ..quarter });
            assert!(is.len() / 3 == blades + quad + ears && wide(&straight) >= wide(&few), "made straight, a blade is one triangle and no narrower");
        }
        let blades = |variant: u32| lawn.patch(0, EVEN, variant, &AS_IT_SAYS).0.iter().map(|v| v.position).collect::<Vec<_>>();
        assert_ne!(blades(0), blades(1), "every patch is the same one");
    }
}

/// THE GROUND BETWEEN THE BLADES IS AS DARK AS THE FILE SAYS, once the engine has multiplied it by the row's `light` and `lightest` as it does
/// the whole patch; and beside its own it carries the next distance's and the one before's, or the ground's own where there is none.
#[test]
fn the_ground_between_the_blades_is_as_dark_as_it_says() {
    for lawn in &lawns().lawns {
        for (row, of) in lawn.blades.iter().enumerate() {
            let Some(own) = of.between else { continue };
            let next = lawn.blades.get(row + 1).and_then(|b| b.between).unwrap_or(1.0);
            let before = if row == 0 { own } else { lawn.blades[row - 1].between.unwrap_or(1.0) };
            let (vs, _) = lawn.patch(row, EVEN, 0, &AS_IT_SAYS);
            let whole = vs[0].uv[0] as u32;
            assert_eq!(whole & LEAF as u32, 0, "{} row {row} begins with a blade", lawn.look);
            let is = [(whole >> 8 & 255) as f32 / 255.0, (whole & 255) as f32 / 255.0, vs[0].uv[1]].map(|v| v * of.light * lawn.lightest());
            for (is, says) in is.into_iter().zip([own, next, before]) {
                assert!((is - says).abs() < 0.01, "{} row {row}: {is}, not {says}", lawn.look);
            }
        }
    }
}

/// Every triangle of a mesh one high, stretched to `tall_m`, is seen from the side it is lit on.
fn faces_as_it_is_lit(vs: &[Vertex], is: &[u32], tall_m: f32) {
    let stretch = Vec3::new(1.0, tall_m, 1.0);
    for t in is.chunks(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(vs[k as usize].position) * stretch);
        let faces = (b - a).cross(c - a);
        // Its normals go by the inverse of the stretch, as the vertex stage has it.
        let lit = Vec3::from(vs[t[0] as usize].normal) / stretch;
        assert!(faces.dot(lit) > 0.0, "a triangle is seen from behind: {a} {b} {c}, lit from {lit}");
    }
}

/// A BLADE'S CORNERS LOOK THE WAY ITS FACE DOES, in the patch as it stands: at its foot and at its tip, where two corners share a
/// height, the two together look square to the blade, and each is turned 35 degrees to its own side, as a hollow blade's edges are.
#[test]
fn a_blades_corners_look_the_way_its_face_does() {
    // (Without its ears, which are flat.)
    for lawn in lawns().lawns.iter().map(|l| Lawn { ears: None, ..l.clone() }) {
        for row in 0..lawn.blades.len() {
            let (vs, is) = lawn.patch(row, EVEN, 0, &AS_IT_SAYS);
            let stretch = Vec3::new(1.0, lawn.tall_m(), 1.0);
            let at = |k: u32| Vec3::from(vs[k as usize].position);
            let looks = |k: u32| (Vec3::from(vs[k as usize].normal) / stretch).normalize();
            let mut pairs = 0;
            for t in is.chunks(3).filter(|t| vs[t[0] as usize].uv[0] as u32 & LEAF as u32 != 0) {
                let face = ((at(t[1]) - at(t[0])) * stretch).cross((at(t[2]) - at(t[0])) * stretch).normalize();
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let end = at(a).y == at(b).y && (at(a).y == 0.0 || is.chunks(3).all(|o| !o.contains(&a) || o.iter().all(|k| at(*k).y <= at(a).y)));
                    if !end {
                        continue;
                    }
                    pairs += 1;
                    let (la, lb, to_a) = (looks(a), looks(b), ((at(a) - at(b)) * stretch).normalize());
                    assert!((la + lb).normalize().dot(face) > 0.999, "{} row {row}: a blade facing {face} looks {la} and {lb}", lawn.look);
                    assert!((la.dot(to_a) - 0.5735).abs() < 0.01 && (lb.dot(to_a) + 0.5735).abs() < 0.01, "{} row {row}: {la} and {lb} are not turned to their own sides", lawn.look);
                }
            }
            assert!(pairs > 0, "{} row {row} has no blade with two corners at one height", lawn.look);
        }
    }
}

/// NO BLADE COMES THROUGH A FENCE. The patch for a ground's edge has every blade and ear on its own side of two of its sides, low x and
/// low z, from its foot to its tip, where any other patch has some that lean out over them.
#[test]
fn no_blade_leans_out_over_the_edge() {
    for lawn in lawns().lawns.iter().filter(|l| !l.blades.is_empty()) {
        for (row, of) in lawn.blades.iter().enumerate() {
            let out = |variant: u32| {
                let half = of.patch_m() * 0.5 + 0.002;
                lawn.patch(row, EVEN, variant, &AS_IT_SAYS).0.iter().filter(|v| v.position[0] < -half || v.position[2] < -half).count()
            };
            // One that leans straight along the edge is as wide as it is to both sides of its middle.
            let blades = lawn.count(row, EVEN, &AS_IT_SAYS);
            assert!(out(AT_THE_EDGE) * 20 <= blades, "{} row {row}: {} corners of {blades} blades are over the edge", lawn.look, out(AT_THE_EDGE));
            assert!(row > 0 || out(0) > 12, "{}: only {} corners of {blades} blades lean out of any other patch", lawn.look, out(0));
        }
    }
}

/// A BORDER IS LOW IN FRONT AND TALL AT THE BACK, as its file says it: there is something for every depth of it; each kind comes up in
/// its turn, as often as its share; and none stands where it may not.
#[test]
fn a_border_has_a_plant_for_every_depth() {
    let lawns = lawns();
    let border = lawns.lawns[lawns.on("garden_border").expect("the border")].planted.as_ref().expect("it is planted");
    let mut seen = std::collections::BTreeMap::new();
    for depth in (0..=40).map(|n| n as f32 / 40.0) {
        for dealt in (0..=100).map(|n| n as f32 / 100.0) {
            let kind = border.kind(depth, dealt).unwrap_or_else(|| panic!("nothing stands {depth} deep"));
            assert!((kind.depth.0..=kind.depth.1).contains(&depth), "{} stands {depth} deep", kind.plant);
            *seen.entry(kind.plant.as_str()).or_insert(0) += 1;
        }
    }
    assert_eq!(seen.len(), border.kinds.len(), "a kind that never comes up: {seen:?}");
    let two = Planted { kinds: vec![Kind { share: 3.0, depth: (0.0, 1.0), ..border.kinds[0].clone() }, Kind { share: 1.0, depth: (0.0, 1.0), ..border.kinds[1].clone() }], ..border.clone() };
    let first = (0..1000).filter(|n| two.kind(0.5, *n as f32 / 1000.0).is_some_and(|k| k.plant == border.kinds[0].plant)).count();
    assert!((740..=760).contains(&first), "a share of three to one comes up {first} times of 1000");
}

/// A SLIP IN THE FILE IS SAID, not drawn: blades from far to near, a tint that would turn one black, more
/// blades than a card can draw, a lawn twice, a border with a bare place in it.
#[test]
fn a_slip_in_the_file_is_said() {
    let text = std::fs::read_to_string(data().join(LAWNS_FILE)).expect("the file");
    let slips = [
        ("to_m: 9,", "to_m: 3,", "nearest to the farthest"),
        ("(0.86, 0.96, 0.84)", "(0.0, 0.96, 0.84)", "a tint"),
        ("per_m2: 3800", "per_m2: 380000", "per_m2"),
        ("share: (-0.42, 0.24)", "share: (0.24, -0.42)", "dry's share"),
        ("clumps: 1,", "clumps: 4,", "clumps"),
        ("look: \"meadow\"", "look: \"mown_lawn\"", "two lawns"),
        ("tall_cm: (4.5, 8)", "tall_cm: (8, 4.5)", "less to more"),
        ("flowers_to_m: (3.5, 11, 30)", "flowers_to_m: (3.5, 11, 340)", "flowers_to_m"),
        ("close_to_m: 2.4", "close_to_m: 26", "close_to_m"),
        ("pieces: 4", "pieces: 40", "pieces"),
        ("back_s: 0.2", "back_s: 20", "brush"),
        ("under: Some(\"violet\")", "under: Some(\"moss\")", "none of its kinds"),
        ("wide_m: 1.0", "wide_m: 100", "stripes"),
        ("(plant: \"hollyhock\", depth: (0.7, 1.0)", "(plant: \"hollyhock\", depth: (1.0, 0.7)", "less to more"),
    ];
    for (was, now, says) in slips {
        assert!(text.contains(was), "the file has no {was}");
        let wrong = Lawns::parse(&text.replacen(was, now, 1)).expect_err(now);
        assert!(wrong.contains(says), "{now}: {wrong}");
    }
    let mut lawns = lawns();
    let border = lawns.on("garden_border").expect("the border");
    lawns.lawns[border].planted.as_mut().expect("it is planted").kinds.truncate(1);
    assert_eq!(lawns.lawns[border].wrong().as_deref(), Some("nothing is planted 0.25 deep in it"));
}
