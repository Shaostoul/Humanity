//! The grass round the eye (lawns.rs), on the shipped lawns. No GPU: what is chosen, not how it looks.

use super::*;
use std::collections::BTreeSet;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// One ground of the shipped look `look`, from `lo` to `hi`, grown.
fn grown(look: &str, lo: Vec3, hi: Vec3) -> Grown {
    grown_in_parts(look, &[(lo, hi)])
}

/// The same, on several areas, each from a low corner to a high one.
fn grown_in_parts(look: &str, parts: &[(Vec3, Vec3)]) -> Grown {
    let quad = |(lo, hi): &(Vec3, Vec3)| [*lo, Vec3::new(hi.x, lo.y, lo.z), *hi, Vec3::new(lo.x, lo.y, hi.z)].map(|p| Vertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [p.x, p.z] });
    let faces = (0..parts.len() as u32).flat_map(|n| [0, 2, 1, 0, 3, 2].map(|c| n * 4 + c)).collect();
    let ground = [(look.to_string(), (parts.iter().flat_map(quad).collect(), faces))].into();
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    Grown { lay: growing(&ground, &[], Some(&looks), &data()), grass: Some(SHIPPED), ..Grown::default() }
}

/// The grass settings as shipped, at Ultra, and with the most ground cover besides (data/gui/graphics_presets.json).
const SHIPPED: Grass = Grass { far_m: 22.0, cover: 1.0, detail: 0.6, tufts: 200_000.0 };
const ULTRA: Grass = Grass { far_m: 80.0, cover: 1.0, detail: 1.0, tufts: 500_000.0 };
const THREEFOLD: Grass = Grass { cover: 3.0, ..ULTRA };

const AS_IT_IS: Stands = &|_| (Quat::IDENTITY, Vec3::ZERO);

/// IN THE MIDDLE OF A LAWN ITS COST IS WHAT WAS STATED. Standing on 180 by 180 m of each lawn, or on a flower bed of 8 by
/// 8 (three of the town square's planters each way), and looking along it, a view a hundred degrees wide: at each of
/// the three settings no more triangles and places than the module's own words say, and every one of a mesh that is
/// made; none past its reach, none from under the floor, and none with the pin off or a grass setting at 0.
#[test]
fn a_lawn_keeps_to_its_budget() {
    let lawns = Lawns::load(&data()).expect("data/ship/lawns.ron");
    // Told together at the end, so that one run tells what each costs.
    let mut over: Vec<String> = Vec::new();
    for look in lawns.lawns.iter().map(|l| l.look.clone()) {
        let side = if ["flower_bed", "street_strip", "garden_border", "home_verge", "under_a_tree"].contains(&look.as_str()) { 4.0 } else { 90.0 };
        let mut g = grown(&look, Vec3::new(40.0 - side, 0.0, 40.0 - side), Vec3::new(40.0 + side, 0.0, 40.0 + side));
        let eye = Vec3::new(40.2, 1.7, 40.3);
        let to = Vec3::new(1.0, -0.35, 0.2).normalize();
        let planted = g.lay.as_ref().is_some_and(|l| l.lawns.lawns.iter().any(|l| l.look == look && l.planted.is_some()));
        for (grass, most) in [(SHIPPED, 530_000), (ULTRA, 900_000), (THREEFOLD, 2_600_000)] {
            let most = if planted { 800_000 } else if look == "flower_bed" { most.max(740_000) } else { most };
            g.grass = Some(grass);
            let seen = g.groups(eye, AS_IT_IS, &|p, r| (p - eye).dot(to) > (p - eye).length() * 0.64 - r);
            let lay = g.lay.as_ref().expect("the lawn");
            let triangles: usize = seen.iter().map(|(p, group)| lay.mesh(*p, &grass.making()).1.len() / 3 * group.len()).sum();
            let places: usize = seen.values().map(Vec::len).sum();
            eprintln!("{look} to {} m, cover {}: {triangles} triangles in view, {places} places in {} draws", grass.far_m, grass.cover, seen.len());
            if !(20_000..most).contains(&triangles) {
                over.push(format!("{look}: {triangles} triangles in view at {grass:?}, not under {most}"));
            }
            // A border's kinds and a lawn's flowers, each in three variants at four distances, are a draw each where they are in view.
            if places >= 8_000 || seen.len() > 110 {
                over.push(format!("{look}: {places} places in {} draws at {grass:?}", seen.len()));
            }
            let made: BTreeSet<Part> = lay.parts().into_iter().collect();
            assert!(seen.keys().all(|p| made.contains(p)), "{look} is drawn with a mesh nobody makes");
        }
        g.grass = Some(SHIPPED);
        let nothing = |g: &Grown, eye: Vec3| g.groups(eye, AS_IT_IS, &|_, _| true).is_empty();
        // A border's plants are seen from farther than a lawn's blades and flowers.
        let past = if planted { lawns.plants_to_m.2 + 3.0 } else { 38.0 };
        assert!(nothing(&g, Vec3::new(40.0, 1.7, 40.0 + side + past)), "{look} is drawn from {past} m off");
        assert!(nothing(&g, Vec3::new(40.0, -3.0, 40.0)), "{look} is drawn for an eye under its floor");
        for none in [Grass { cover: 0.0, ..SHIPPED }, Grass { detail: 0.0, ..SHIPPED }] {
            g.grass = Some(none);
            assert!(nothing(&g, eye), "{look} is drawn at {none:?}");
        }
        g.grass = Some(SHIPPED);
        g.off = true;
        assert!(nothing(&g, eye), "{look} is drawn with the pin off");
    }
    assert!(over.is_empty(), "{}", over.join("\n"));
}

/// THE STREETS ARE PLANTED, AND A STREET COSTS NO MORE THAN A LAWN. On the sidewalk of a street with a town centre, looking along it, with
/// its two strips and those of the next street over as long as they can be seen: flowers of three kinds or more within twenty steps, leaves
/// all along to where they end, and at the most the settings allow a third of a lawn's triangles, in no more places than one.
#[test]
fn the_streets_strips_are_planted() {
    let streets = humanity_ship::streets::Streets::load(&data()).expect("data/ways/kinds.ron");
    let looks = streets.looks();
    let mut quads: Vec<Vertex> = Vec::new();
    for (way, wide, from) in [(humanity_ship::streets::Way::TownAvenue, 11.5, 0.0), (humanity_ship::streets::Way::Avenue, 7.5, 40.0)] {
        for b in streets.laid(way, wide).iter().filter(|b| b.look.is_some_and(|l| looks[l] == "street_strip")) {
            let (z0, z1) = (from + b.from as f32, from + b.to as f32);
            for part in -6..6 {
                // Open at the crossings, as the real ones are.
                let (x0, x1) = (part as f32 * 37.0 + 8.0, (part + 1) as f32 * 37.0);
                quads.extend([[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [x, z] }));
            }
        }
    }
    let shipped = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let mut g = Grown { lay: growing(&[("street_strip".to_string(), (quads, vec![]))].into(), &[], Some(&shipped), &data()), ..Grown::default() };
    let eye = Vec3::new(3.0, 1.7, 1.2);
    let to = Vec3::new(1.0, -0.1, 0.15).normalize();
    for (grass, most) in [(SHIPPED, 110_000), (ULTRA, 210_000), (THREEFOLD, 580_000)] {
        g.grass = Some(grass);
        let seen = g.groups(eye, AS_IT_IS, &|p, r| (p - eye).dot(to) > (p - eye).length() * 0.64 - r);
        let lay = g.lay.as_ref().expect("the strips");
        let triangles: usize = seen.iter().map(|(p, group)| lay.mesh(*p, &grass.making()).1.len() / 3 * group.len()).sum();
        let places: usize = seen.values().map(Vec::len).sum();
        eprintln!("a street to {} m, cover {}: {triangles} triangles in view, {places} places in {} draws", grass.far_m, grass.cover, seen.len());
        assert!((8_000..most).contains(&triangles) && places < 8_000, "{triangles} triangles in {places} places at {grass:?}");
        let near: BTreeSet<usize> = seen.iter().filter_map(|(p, group)| match p {
            Part::Plant { plant, .. } if group.iter().any(|c| (Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2]) - eye).length() < 15.0) => Some(*plant),
            _ => None,
        }).collect();
        assert!(near.len() >= 3, "{} kinds of flowers within twenty steps", near.len());
        let farthest = seen.iter().filter(|(p, _)| matches!(p, Part::Patch { .. })).flat_map(|(_, group)| group.iter().map(|c| c.pos_fade[0])).fold(0.0, f32::max);
        assert!(farthest > grass.far_m.min(60.0) * 0.85, "the last leaves stand {farthest} m along at {grass:?}");
    }
}

/// THE LAWNS FOLLOW THE PLANET'S FOUR GRASS SETTINGS. Blades stand as far as Grass: draw distance and no farther; past
/// what Grass: tuft cap allows, the farthest are left out and the nearest stay.
#[test]
fn the_lawns_follow_the_planets_grass_settings() {
    let mut g = grown("mown_lawn", Vec3::ZERO, Vec3::new(300.0, 0.0, 300.0));
    let eye = Vec3::new(150.0, 1.7, 150.0);
    let mut farthest = |grass: Grass| {
        g.grass = Some(grass);
        let groups = g.groups(eye, AS_IT_IS, &|_, _| true);
        let lay = g.lay.as_ref().expect("the lawn");
        let (mut far, mut near, mut blades) = (0.0_f32, f32::MAX, 0);
        for (part, group) in &groups {
            let Part::Patch { lawn, row, full, .. } = *part else { continue };
            blades += lay.lawns.lawns[lawn].count(row, full, &grass.making()) * group.len();
            for c in group {
                let d = (Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2]) - eye).length();
                (far, near) = (far.max(d), near.min(d));
            }
        }
        (far, near, blades)
    };
    for far_m in [13.0, 22.0, 60.0, 80.0, 140.0] {
        let (far, _, _) = farthest(Grass { far_m, ..ULTRA });
        assert!(far <= far_m && far > far_m - 3.0, "the farthest blades stand {far} m off, with a draw distance of {far_m} m");
    }
    let capped = Grass { tufts: 20_000.0, ..ULTRA };
    let ((all, _, more), (far, near, blades)) = (farthest(ULTRA), farthest(capped));
    assert!(more > capped.most_blades() && blades <= capped.most_blades(), "{more} blades, and {blades} with a cap of {}", capped.most_blades());
    assert!(far < all - 5.0 && near < 2.0, "the cap leaves blades from {near} to {far} m, of {all}");
}

/// A MEADOW ABOARD IS THE PLANET'S. As high; as much leaf to a square metre (`GRASS_TARGET_LAI`), the same at every blade
/// detail and three times that at three times the ground cover; greener, being watered; and in the planet's clumps, with thin
/// places and thick ones and about its own thickness on the whole, where a mown lawn is even.
#[test]
fn a_meadow_aboard_is_the_planets() {
    use humanity_terrain::grass::{grass_senescence, GRASS_HEIGHT_MAX_M, GRASS_HEIGHT_MIN_M, GRASS_TARGET_LAI};
    let lawns = Lawns::load(&data()).expect("data/ship/lawns.ron");
    let meadow = &lawns.lawns[lawns.on("meadow").expect("the meadow")];
    let high = (meadow.tall_cm.0 * 0.01, meadow.tall_cm.1 * 0.01);
    assert!((high.0 - GRASS_HEIGHT_MIN_M).abs() < 1e-3 && (high.1 - GRASS_HEIGHT_MAX_M).abs() < 1e-3, "a meadow of {high:?} m");
    // The blades of its nearest row, all but the two triangles of the dark between them, as they stand on the whole.
    let leaf = |lawn: &Lawn, grass: Grass| {
        let tall = Vec3::new(1.0, lawn.tall_m() / HIGHEST, 1.0);
        let (vs, is) = lawn.patch(0, EVEN, 0, &grass.making());
        let at = |i: u32| Vec3::from(vs[i as usize].position) * tall;
        let all: f32 = is[6..].chunks_exact(3).map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() * 0.5).sum();
        all / (PATCH_M * PATCH_M)
    };
    let shipped = leaf(meadow, SHIPPED);
    eprintln!("a meadow has {shipped:.2} square metres of leaf to a square metre, a mown lawn {:.2}", leaf(&lawns.lawns[lawns.on("mown_lawn").expect("the lawn")], SHIPPED));
    assert!((shipped / GRASS_TARGET_LAI - 1.0).abs() < 0.15, "{shipped} square metres of leaf to a square metre, the planet's has {GRASS_TARGET_LAI}");
    for detail in [0.1, 0.4, 1.0] {
        let other = leaf(meadow, Grass { detail, ..SHIPPED });
        assert!((other / shipped - 1.0).abs() < 0.1, "{other} square metres of leaf at a detail of {detail}, {shipped} as shipped");
    }
    let threefold = leaf(meadow, Grass { cover: 3.0, ..SHIPPED });
    assert!((threefold / shipped - 3.0).abs() < 0.3, "{threefold} square metres of leaf at three times the ground cover of {shipped}");
    // How dead a blade is on the whole: less than on the planet where the ground is neither dry nor wet, since aboard somebody waters it.
    let dry = meadow.dry.expect("a meadow dries");
    let mean = |of: &dyn Fn(u64) -> f32| (0..1000).map(of).sum::<f32>() / 1000.0;
    let ours = mean(&|n| (dry.share.0 + (dry.share.1 - dry.share.0) * n as f32 / 1000.0).max(0.0));
    let spots: Vec<(f64, f64)> = (0..400).map(|i| (field((i % 20) as f32 * 31.0), field((i / 20) as f32 * 31.0))).collect();
    let theirs = spots.iter().map(|&(lat, lon)| mean(&|n| grass_senescence(lat, lon, n))).sum::<f32>() / spots.len() as f32;
    assert!(ours > theirs * 0.2 && ours < theirs * 0.8, "{ours} of a blade is dead aboard, {theirs} on the planet");
    // How full its patches are.
    let fulls = |look: &str| {
        let g = grown(look, Vec3::ZERO, Vec3::new(120.0, 0.0, 120.0));
        let mut of = [0; FULL.len()];
        for eye in (0..36).map(|i| Vec3::new((i % 6) as f32 * 20.0 + 10.0, 1.7, (i / 6) as f32 * 20.0 + 10.0)) {
            for (part, group) in g.groups(eye, AS_IT_IS, &|_, _| true) {
                if let Part::Patch { row: 0, full, .. } = part {
                    of[full] += group.len();
                }
            }
        }
        of
    };
    let of = fulls("meadow");
    let (all, blades) = (of.iter().sum::<usize>() as f32, of.iter().zip(FULL).map(|(n, f)| *n as f32 * f).sum::<f32>());
    assert!((blades / all - 1.0).abs() < 0.12, "the patches of a meadow are {} times as full as its row says: {of:?}", blades / all);
    assert!(of[0] as f32 > all * 0.03 && of[FULL.len() - 1] as f32 > all * 0.03, "a meadow without thin places or without clumps: {of:?}");
    let even = fulls("mown_lawn");
    assert!(even.iter().enumerate().all(|(n, c)| (n == EVEN) == (*c > 0)), "a mown lawn in clumps: {even:?}");
}

/// A LAWN'S PATCHES COVER IT AND END WHERE IT DOES, on a ground of no whole number of patches, 5.3 by 3.1 m: seen
/// from close by, each spot of it lies under exactly one patch, and none reaches past its edge.
#[test]
fn a_lawns_patches_cover_it_and_end_where_it_does() {
    let (lo, hi) = (Vec3::new(120.2, 0.4, -3.7), Vec3::new(125.5, 0.4, -0.6));
    let g = grown("mown_lawn", lo, hi);
    let groups = g.groups(Vec3::new(122.9, 1.2, -2.0), AS_IT_IS, &|_, _| true);
    // Each patch's middle and how wide it lies each way: a quarter turn swaps the two.
    let patches: Vec<(f32, f32, f32, f32)> = groups
        .iter()
        .filter(|(p, _)| matches!(p, Part::Patch { row: 0, .. }))
        .flat_map(|(_, group)| group)
        .map(|c| {
            let n = c.tint[3] as u32;
            let by = Vec3::new((n & 255) as f32, 0.0, (n >> 16) as f32) * 0.01 * PATCH_M;
            let lies = (Quat::from_array(c.turn) * by).abs();
            (c.pos_fade[0], c.pos_fade[2], lies.x, lies.z)
        })
        .collect();
    assert_eq!(patches.len(), 11 * 6, "the patches of 5.3 by 3.1 m");
    // A stretch is kept to the hundredth, so a patch may end a few millimetres from where it should.
    let near = 0.006;
    for &(x, z, w, d) in &patches {
        assert!(x - w * 0.5 > lo.x - near && x + w * 0.5 < hi.x + near && z - d * 0.5 > lo.z - near && z + d * 0.5 < hi.z + near, "a patch over the edge at {x} {z}");
    }
    for i in 0..100 {
        let at = lo + (hi - lo) * Vec3::new((i as f32 * 0.7549).fract(), 0.0, (i as f32 * 0.5698).fract());
        let over = patches.iter().filter(|p| (at.x - p.0).abs() < p.2 * 0.5 - near && (at.z - p.1).abs() < p.3 * 0.5 - near).count();
        let touch = patches.iter().filter(|p| (at.x - p.0).abs() < p.2 * 0.5 + near && (at.z - p.1).abs() < p.3 * 0.5 + near).count();
        assert!(over <= 1 && touch >= 1, "{at} lies under {over} patches and near {touch}");
    }
}

/// THE SAME FLOWERS STAND WHERE THEY STOOD, in drifts. Looked at from two places, a flower of the ground between them
/// is where it was; a kind flowers in some parts of a lawn and not in others; and along the edge there are more.
#[test]
fn flowers_stand_where_they_stood_and_in_drifts() {
    let g = grown("mown_lawn", Vec3::ZERO, Vec3::new(60.0, 0.0, 60.0));
    let lay = g.lay.as_ref().expect("the lawn");
    let daisy = lay.plant("daisy").expect("the daisy");
    // Where the daisies are, centimetres.
    let from = |eye: Vec3| -> Vec<[i32; 2]> {
        let groups = g.groups(eye, AS_IT_IS, &|_, _| true);
        let all = groups.iter().filter(|(p, _)| matches!(p, Part::Plant { plant, .. } if *plant == daisy)).flat_map(|(_, c)| c);
        let mut at: Vec<[i32; 2]> = all.map(|c| [c.pos_fade[0], c.pos_fade[2]].map(|v| (v * 100.0).round() as i32)).collect();
        at.sort_unstable();
        at.dedup();
        at
    };
    let within = |v: &[[i32; 2]], x: (i32, i32), z: (i32, i32)| v.iter().filter(|p| p[0] >= x.0 && p[0] < x.1 && p[1] >= z.0 && p[1] < z.1).copied().collect::<Vec<_>>();
    let (one, other) = (from(Vec3::new(28.0, 1.7, 30.0)), from(Vec3::new(34.0, 1.7, 30.0)));
    let middle = |v: &[[i32; 2]]| within(v, (2100, 4100), (2000, 4000));
    assert!(middle(&one).len() > 100, "{} daisies in 20 by 20 m", middle(&one).len());
    assert_eq!(middle(&one), middle(&other), "a flower moved with the eye");
    // Of 100 squares of 2 m, some full and some bare.
    let squares: Vec<usize> = (0..100).map(|n| (2100 + n % 10 * 200, 2000 + n / 10 * 200)).map(|(x, z)| within(&one, (x, x + 200), (z, z + 200)).len()).collect();
    let (bare, full) = (squares.iter().filter(|n| **n == 0).count(), squares.iter().filter(|n| **n > 8).count());
    assert!(bare > 15 && full > 10, "{bare} of 100 squares have no daisy and {full} many: {squares:?}");
    // The strip of the first metre against the next ones.
    let edge = from(Vec3::new(30.0, 1.7, 8.0));
    let (strip, next) = (within(&edge, (1500, 4500), (0, 100)).len(), within(&edge, (1500, 4500), (100, 1100)).len() / 10);
    assert!(strip > next * 2, "{strip} daisies in the first metre from the edge, {next} in each of the next");
}

/// A BORDER STANDS LOW IN FRONT AND TALL AT THE BACK, whichever side of it the back is, and keeps to its bed: every plant and flower the
/// file names is a row of data/plants_visual.ron; on a bed of 12 by 2 m the plants of its back third are at least twice as tall as those
/// of its front third; each has its foot in the bed; they stand in groups of a kind; and the same plant stands there from wherever you
/// look. Between them something low covers the soil: no bare spot is wider than 70 cm, but behind the tall ones along the wall. And none
/// reaches through that wall.
#[test]
fn a_border_is_low_in_front_and_tall_at_the_back() {
    for turn in 0..4 {
        let (lo, hi) = if turn % 2 == 0 { (Vec3::ZERO, Vec3::new(12.0, 0.0, 2.0)) } else { (Vec3::ZERO, Vec3::new(2.0, 0.0, 12.0)) };
        let round = [lo, Vec3::new(hi.x, 0.0, lo.z), hi, Vec3::new(lo.x, 0.0, hi.z)];
        // Its front edge is the first two corners.
        let quad: Vec<Vertex> = (0..4).map(|n| round[(n + turn) % 4]).map(|p| Vertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [p.x, p.z] }).collect();
        let front = |p: Vec3| [p.z, hi.x - p.x, hi.z - p.z, p.x][turn];
        let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
        let mut g = Grown { lay: growing(&[("garden_border".to_string(), (quad, vec![]))].into(), &[], Some(&looks), &data()), ..Grown::default() };
        g.grass = Some(ULTRA);
        let lay = g.lay.as_ref().expect("the border");
        assert_eq!(lay.plants.len(), lay.lawns.plants().len(), "a plant of data/ship/lawns.ron is no row of data/plants_visual.ron");
        let stand = |eye: Vec3| -> Vec<(usize, Vec3, f32)> {
            let mut all: Vec<_> = g
                .groups(eye, AS_IT_IS, &|_, _| true)
                .into_iter()
                .filter_map(|(p, group)| if let Part::Plant { plant, .. } = p { Some((plant, group)) } else { None })
                .flat_map(|(plant, group)| group.into_iter().map(move |c| (plant, Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2]), ((c.tint[3] as u32 >> 8) & 255) as f32 * 0.01)))
                .collect();
            all.sort_by(|a, b| (a.1.x, a.1.z).partial_cmp(&(b.1.x, b.1.z)).expect("places"));
            all
        };
        let all = stand((lo + hi) * 0.5 + Vec3::Y * 1.7);
        assert!((280..400).contains(&all.len()), "{} plants on 24 square metres", all.len());
        let spots = (1..40).flat_map(|i| (1..240).map(move |k| (i as f32 * 0.05, k as f32 * 0.05)));
        let bare = spots.map(|(i, k)| if turn % 2 == 0 { Vec3::new(k, 0.0, i) } else { Vec3::new(i, 0.0, k) });
        // Where its widest one keeps off the wall and those behind it close up.
        let row = lay.lawns.lawns.iter().find(|l| l.look == "garden_border").and_then(|l| l.planted.as_ref()).expect("the border's row");
        let widest = row.kinds.iter().filter_map(|k| Some(lay.nth(lay.plant(&k.plant)?)?.wide_m * k.size.1)).fold(0.0, f32::max);
        let to = 2.0 - (widest + 0.03).min(1.0) / 0.75;
        let bare = bare.filter(|s| front(*s) < to).map(|s| all.iter().map(|a| Vec3::new(a.1.x - s.x, 0.0, a.1.z - s.z).length()).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
        assert!(bare < 0.35, "turned {turn}: a bare spot {} m wide", bare * 2.0);
        assert!(all.iter().all(|(_, p, _)| p.cmpge(lo - 1e-3).all() && p.x <= hi.x + 1e-3 && p.z <= hi.z + 1e-3), "a plant beside its bed");
        // None hangs over an open edge by more than its row allows, and a step (its kinds' own widths, at the size it stands in).
        for (kind, at, _) in &all {
            let k = row.kinds.iter().find(|k| Some(*kind) == lay.plant(&k.plant)).expect("a kind of the row");
            let (reach, sides) = (lay.nth(*kind).expect("it is built").wide_m * k.size.0, [at.x - lo.x, hi.x - at.x, at.z - lo.z, hi.z - at.z]);
            let back = [3, 0, 2, 1][turn];
            let nearest = (0..4).filter(|n| *n != back).map(|n| sides[n]).fold(f32::MAX, f32::min);
            assert!(reach - nearest < row.over_cm * 0.01 + 0.14, "turned {turn}: a {} {nearest} m from the edge reaches {reach} m", k.plant);
            assert!(sides[back] >= reach, "turned {turn}: a {} {} m from the wall behind it reaches {reach} m", k.plant, sides[back]);
        }
        // The groups, without what covers the soil between them.
        let border = lay.lawns.lawns.iter().find(|l| l.look == "garden_border").and_then(|l| l.planted.as_ref()).expect("the border's row");
        let under = lay.plants.iter().position(|p| Some(p.0) == border.under.as_ref()).expect("something covers its soil");
        let all: Vec<_> = all.into_iter().filter(|a| a.0 != under).collect();
        let tall = |from: f32, to: f32| {
            let of: Vec<f32> = all.iter().filter(|(_, p, _)| (from..to).contains(&front(*p))).map(|a| a.2).collect();
            of.iter().sum::<f32>() / of.len().max(1) as f32
        };
        assert!(tall(1.34, 2.01) > tall(0.0, 0.66) * 2.0, "turned {turn}: {} m in front, {} m at the back", tall(0.0, 0.66), tall(1.34, 2.01));
        // The nearest of each is of its kind two times in five, where one time in four was a mixture.
        let alike = all.iter().filter(|a| all.iter().filter(|b| b.1 != a.1).min_by(|b, c| b.1.distance(a.1).total_cmp(&c.1.distance(a.1))).is_some_and(|b| b.0 == a.0)).count();
        assert!(alike * 5 > all.len() * 2, "{alike} of {} plants stand next to one of their kind", all.len());
        let from_the_end: Vec<_> = stand(hi + Vec3::Y * 1.7).into_iter().filter(|a| a.0 != under).collect();
        assert_eq!(all.iter().map(|a| (a.0, a.1)).collect::<Vec<_>>(), from_the_end.iter().map(|a| (a.0, a.1)).collect::<Vec<_>>(), "a plant moved with the eye");
    }
}

/// WHAT YOU WALK THROUGH GIVES WAY: with your feet in a border, those of its plants within a leg's reach of them lean, each from where it
/// has its foot, and nothing else of it moves, near or far.
#[test]
fn a_border_gives_way_to_your_legs() {
    let (lo, hi) = (Vec3::ZERO, Vec3::new(8.0, 0.0, 2.0));
    let mut g = grown("garden_border", lo, hi);
    let feet = Vec3::new(4.0, 0.0, 1.0);
    let stand = |g: &Grown| -> Vec<CopyInstance> {
        g.groups(feet + Vec3::Y * 1.7, AS_IT_IS, &|_, _| true).into_iter().filter(|(p, _)| matches!(p, Part::Plant { .. })).flat_map(|(_, group)| group).collect()
    };
    let was = stand(&g);
    g.step(feet);
    let is = stand(&g);
    assert_eq!(was.len(), is.len());
    let mut leaning = 0;
    for (was, is) in was.iter().zip(&is) {
        assert_eq!((was.pos_fade, was.tint), (is.pos_fade, is.tint), "a plant moved off its place");
        let away = Vec3::new(is.pos_fade[0], 0.0, is.pos_fade[2]).distance(feet);
        let over = (Quat::from_array(is.turn) * Vec3::Y).angle_between(Vec3::Y).to_degrees();
        assert!(if away < 0.45 { over > 0.5 } else { away < 0.55 || was.turn == is.turn }, "a plant {away} m from your legs leans {over} degrees");
        leaning += usize::from(over > 2.0);
    }
    assert!(leaning > 5 && leaning * 4 < is.len(), "{leaning} of {} plants lean", is.len());
}

/// A ROUND BED IS PLANTED ROUND ITS MIDDLE, AND THE LAWN CLOSES OVER ITS EDGE: on a mown lawn of 8 by 8 m with one of 1.05 m heaped on it
/// every plant of it has its foot in the round and on its soil, no bare spot in it is wider than 70 cm, no daisy stands in it, and the only
/// patches of blades left in it are those that reach over its edge; without it the lawn has some in its middle.
#[test]
fn a_round_bed_is_planted_and_the_lawn_closes_over_its_edge() {
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let quad = [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)].map(|(x, z)| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [x, z] });
    let ground = [("mown_lawn".to_string(), (quad.to_vec(), vec![0, 2, 1, 0, 3, 2]))].into();
    let (middle, mound) = (Vec3::new(4.1, 0.0, 3.9), Mound { at: (0.0, 0.0), r: 1.05 });
    let grown = |heaps: &[Heap]| Grown { lay: growing(&ground, heaps, Some(&looks), &data()), grass: Some(ULTRA), ..Grown::default() };
    let bed = grown(&[Heap { look: "under_a_tree".into(), at: middle, mound }]);
    let off = |p: Vec3| Vec3::new(p.x - middle.x, 0.0, p.z - middle.z).length();
    let feet = |g: &Grown, eye: Vec3| -> (Vec<Vec3>, Vec<Vec3>) {
        let seen = g.groups(eye, AS_IT_IS, &|_, _| true);
        let of = |patch: bool| seen.iter().filter(|(p, _)| matches!(p, Part::Patch { .. }) == patch && matches!(p, Part::Patch { .. } | Part::Plant { .. })).flat_map(|(_, c)| c).map(|c| Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2])).collect();
        (of(false), of(true))
    };
    let eye = Vec3::new(4.0, 1.7, 1.5);
    let ((plants, blades), (_, without)) = (feet(&bed, eye), feet(&grown(&[]), eye));
    let inside: Vec<_> = plants.iter().filter(|p| off(**p) < 1.05).collect();
    assert!((30..60).contains(&inside.len()), "{} plants on its three and a half square metres", inside.len());
    for p in &inside {
        assert!((p.y - mound.height(off(**p)).max(0.0) - LIFT_M).abs() < 1.0e-3, "{p:?} stands on no soil");
    }
    let spots = (0..40).flat_map(|i| (0..40).map(move |k| Vec3::new(3.1 + i as f32 * 0.05, 0.0, 2.9 + k as f32 * 0.05))).filter(|s| off(*s) < 0.95);
    let bare = spots.map(|s| inside.iter().map(|p| Vec3::new(p.x - s.x, 0.0, p.z - s.z).length()).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
    assert!(bare < 0.35, "a bare spot {} m wide in it", bare * 2.0);
    assert!(without.iter().any(|p| off(*p) < 0.5), "the lawn had no blades there");
    assert!(blades.iter().all(|p| off(*p) > 1.05 - PATCH_M * 0.73) && blades.iter().any(|p| off(*p) < 1.05), "blades in its middle, or none over its edge");
}

/// A lawn with everything on it that grows or lies there: three grounds side by side, a round bed, a raised one, two trees in flower, feet that
/// went through the border, by day when its visitors fly.
fn everything_at_once() -> Grown {
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let quad = |x0: f32, z0: f32, x1: f32, z1: f32| [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(|(x, z)| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [x, z] });
    let ground = |q: [Vertex; 4]| (q.to_vec(), vec![0, 2, 1, 0, 3, 2]);
    let grounds = [
        ("mown_lawn".to_string(), ground(quad(0.0, 0.0, 30.0, 24.0))),
        ("meadow".to_string(), ground(quad(30.0, 0.0, 70.0, 60.0))),
        ("garden_border".to_string(), ground(quad(0.0, 24.0, 30.0, 26.0))),
    ];
    let heaps = [Heap { look: "under_a_tree".into(), at: Vec3::new(9.1, 0.0, 12.9), mound: Mound { at: (0.0, 0.0), r: 1.05 } }];
    let mut g = Grown { lay: growing(&grounds.into(), &heaps, Some(&looks), &data()), grass: Some(SHIPPED), now: (11.0, 400.0), ..Grown::default() };
    let tree = |x: f32, z: f32| Blossom { foot: Vec3::new(x, 0.0, z), reach: 3.0, tall: 5.0, colour: Vec3::new(0.9, 0.6, 0.7) };
    g.blossoms = vec![tree(9.1, 12.9), tree(29.0, 8.0)];
    g.blocks = vec![Block { at: Vec3::new(14.0, 0.0, 16.0), turn: Quat::from_rotation_y(0.4), size: Vec3::new(2.0, 0.4, 1.0) }];
    (0..12).for_each(|n| g.step(Vec3::new(12.0 + n as f32 * 0.2, 0.0, 25.0)));
    g
}

/// HOWEVER MANY CORES LIST THE LAWNS, AND WHEREVER THEIR WALKS ARE CUT, THE LIST IS THE SAME TO THE BYTE: every blade, flower, visitor and
/// petal, each once and in the same order, from three spots of a place that has all of them.
/// Seen red 2027-01-01 with the last row of each piece left out.
#[test]
fn the_lawns_are_the_same_however_many_list_them() {
    let g = everything_at_once();
    for eye in [Vec3::new(13.0, 1.7, 20.0), Vec3::new(33.0, 1.6, 9.0), Vec3::new(4.0, 1.2, 25.4)] {
        let seen = |p: Vec3, r: f32| (p - eye).dot(Vec3::new(0.6, -0.1, -0.79)) > (p - eye).length() * 0.3 - r;
        let listed = |hands: usize, cells: usize| g.groups_between(hands, cells, eye, AS_IT_IS, &seen);
        let one = listed(1, usize::MAX);
        let has = |what: fn(&Part) -> bool| one.keys().any(what);
        assert!(has(|p| matches!(p, Part::Patch { .. })) && has(|p| matches!(p, Part::Plant { .. })) && has(|p| matches!(p, Part::Petals { .. })), "from {eye}: {:?}", one.keys());
        for (hands, cells) in [(1, 40), (5, 40), (5, CELLS_A_PIECE), (5, usize::MAX)] {
            let many = listed(hands, cells);
            assert!(one.keys().eq(many.keys()), "{hands} hands, {cells} cells a piece: other things");
            for (part, copies) in &one {
                assert!(copies == &many[part], "{part:?}, {hands} hands, {cells} cells a piece");
            }
        }
    }
    assert!(g.groups(Vec3::new(13.0, 1.7, 20.0), AS_IT_IS, &|_, _| true).keys().any(|p| matches!(p, Part::Visitor { .. })), "nobody visits a flower at 11");
}

/// WHAT IS PLANTED STANDS IN ITS OWN SHADE: every corner of a border's plants is told how open it stands, near and far, and is no
/// blade of grass; it looks the way it did before it was told; and low in the plants there is less light than in their upper halves.
#[test]
fn what_is_planted_stands_in_its_own_shade() {
    let g = grown("garden_border", Vec3::ZERO, Vec3::new(12.0, 0.0, 2.0));
    let lay = g.lay.as_ref().expect("a border grows");
    let made_of = PlantVisualRegistry::from_ron(&std::fs::read_to_string(data().join(PLANTS_FILE)).expect("the plants' file")).expect("it reads");
    assert!(lay.plants.len() > 5);
    let (mut low, mut high) = ((0.0, 0), (0.0, 0));
    for (id, plant) in &lay.plants {
        for (variant, row) in plant.looks.iter().enumerate() {
            for (((vs, _), _), detail) in row.iter().zip(DETAILS) {
                let mut b = PlantMeshBuilder::new();
                build_crop(&mut b, made_of.crop(id).expect("its row"), Growing { t: 1.0, wilt: 0.0, detail, soil: OPEN_GROUND }, variant as u64);
                let ((untold, _), _) = one_high(b.vertices, b.indices);
                assert_eq!(vs.len(), untold.len());
                for (v, was) in vs.iter().zip(&untold) {
                    let open = v.leaf_open();
                    assert!(open.iter().all(|o| *o > 0.0) && v.leaf_spot().kind != 255, "{id}: {v:?}");
                    assert!((v.direction() - was.direction()).length() < 2.0e-3 && v.position == was.position, "{id}: {v:?} was {was:?}");
                    let sum = if v.position[1] < 0.5 { &mut low } else { &mut high };
                    *sum = (sum.0 + open[0], sum.1 + 1);
                }
            }
        }
    }
    let mean = |s: (f32, i32)| s.0 / s.1 as f32;
    assert!(mean(low) < mean(high) - 0.05, "low in the plants {} of the light from above, high in them {}", mean(low), mean(high));
}

/// NOTHING OF A LAWN GROWS WHERE A BED STANDS: on a meadow of 16 by 16 m with a bed of 2 by 1 m on it, turned askew, no flower has its
/// foot in it and no patch of blades its middle, though both do without it; and beside it everything stands as it did.
#[test]
fn nothing_of_a_lawn_grows_through_a_bed() {
    let mut g = grown("meadow", Vec3::ZERO, Vec3::new(16.0, 0.0, 16.0));
    let bed = Block { at: Vec3::new(10.0, 0.0, 12.0), turn: Quat::from_rotation_y(0.5), size: Vec3::new(2.0, 0.4, 1.0) };
    let feet = |g: &Grown| -> Vec<(Part, Vec3)> {
        let seen = g.groups(Vec3::new(10.0, 1.7, 9.0), AS_IT_IS, &|_, _| true);
        // The blades of an arm's length are the first row's, and the next begin before the bed does.
        let what = seen.into_iter().filter(|(p, _)| matches!(p, Part::Plant { .. } | Part::Patch { row: 0 | 1, .. }));
        what.flat_map(|(p, group)| group.into_iter().map(move |c| (p, Vec3::new(c.pos_fade[0], 0.0, c.pos_fade[2])))).collect()
    };
    let free = feet(&g);
    g.blocks = vec![bed];
    let round = feet(&g);
    let (flowers, blades): (Vec<_>, Vec<_>) = free.iter().copied().filter(|(_, at)| bed.covers(*at, 0.0)).partition(|(p, _)| matches!(p, Part::Plant { .. }));
    assert!(flowers.len() > 5 && blades.len() > 3, "{} flowers and {} patches where the bed will stand", flowers.len(), blades.len());
    assert!(round.iter().all(|(_, at)| !bed.covers(*at, 0.0)), "something grows through the bed");
    let beside = |all: &[(Part, Vec3)]| all.iter().copied().filter(|(_, at)| !bed.covers(*at, 0.11)).collect::<Vec<_>>();
    assert_eq!(beside(&free), beside(&round), "beside the bed something else grows");
}

/// A PLANT IS DRAWN WHILE ANY OF IT CAN BE SEEN, AND NO LONGER: standing in a border of 20 by 2 m and looking along it, every one that has
/// its foot before you is there, and none that stands farther behind you than it is large.
#[test]
fn a_plant_behind_you_is_not_drawn() {
    let g = grown("garden_border", Vec3::ZERO, Vec3::new(20.0, 0.0, 2.0));
    let eye = Vec3::new(10.0, 1.7, 1.0);
    let feet = |in_view: InView| -> Vec<(f32, f32)> {
        let plants = g.groups(eye, AS_IT_IS, in_view).into_iter().filter(|(p, _)| matches!(p, Part::Plant { .. }));
        plants.flat_map(|(_, group)| group.into_iter().map(|c| (c.pos_fade[0], c.pos_fade[2])).collect::<Vec<_>>()).collect()
    };
    let (all, ahead) = (feet(&|_, _| true), feet(&|p, r| p.x + r > eye.x));
    assert!(all.iter().filter(|p| p.0 > eye.x).all(|p| ahead.contains(p)), "a plant before you is not drawn");
    let behind = ahead.iter().map(|p| eye.x - p.0).fold(0.0, f32::max);
    assert!(behind > 0.0 && behind < 2.0, "a plant {behind} m behind you is drawn");
}

/// BUTTERFLIES AND BEES COME BY DAY: to a border of 12 by 2 m in flower two at least, and never more than the file's most, however large
/// the meadow; at night none.
#[test]
fn butterflies_and_bees_come_by_day() {
    let come = |look: &str, hi: Vec3, hour: f32| {
        let mut g = grown(look, Vec3::ZERO, hi);
        g.now = (hour, 4321.0);
        let most = g.lay.as_ref().and_then(|l| l.lawns.visitors.as_ref()).expect("visitors").most;
        let seen = g.groups(hi * 0.5 + Vec3::Y * 1.7, AS_IT_IS, &|_, _| true);
        (seen.into_iter().filter(|(p, _)| matches!(p, Part::Visitor { .. })).map(|(_, group)| group.len()).sum::<usize>(), most)
    };
    let (border, meadow) = (Vec3::new(12.0, 0.0, 2.0), Vec3::new(60.0, 0.0, 60.0));
    let (at_noon, most) = come("garden_border", border, 12.0);
    // A butterfly is two of them, one for each wing.
    assert!((2..=most * 2).contains(&at_noon), "{at_noon} at a border at noon");
    assert_eq!(come("garden_border", border, 23.0).0, 0, "at night");
    let on_the_meadow = come("meadow", meadow, 12.0).0;
    assert!((4..=most * 2).contains(&on_the_meadow), "{on_the_meadow} in the meadow");
}

/// PETALS LIE UNDER A TREE IN FLOWER, on the lawn it stands in and no farther out than its reach, more by its trunk than at the edge; and
/// some are in the air.
#[test]
fn petals_lie_under_a_tree_in_flower() {
    let mut g = grown("mown_lawn", Vec3::ZERO, Vec3::new(20.0, 0.0, 20.0));
    let tree = Blossom { foot: Vec3::new(10.0, 0.0, 19.0), reach: 2.4, tall: 6.0, colour: Vec3::ONE };
    let eye = Vec3::new(8.0, 1.7, 15.0);
    let lie = |g: &Grown| -> Vec<Vec3> {
        let seen = g.groups(eye, AS_IT_IS, &|_, _| true).into_iter().filter(|(p, _)| matches!(p, Part::Petals { .. }));
        seen.flat_map(|(_, group)| group).map(|c| Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2])).collect()
    };
    assert!(lie(&g).is_empty(), "petals without a tree");
    g.blossoms = vec![tree];
    let all = lie(&g);
    assert!((20..80).contains(&all.len()), "{} patches", all.len());
    let away = |p: &Vec3| Vec3::new(p.x - 10.0, 0.0, p.z - 19.0).length();
    assert!(all.iter().all(|p| away(p) < 2.4 && p.z < 20.0 && (0.0..0.1).contains(&p.y)), "petals beside the lawn or the tree");
    // A ring has as many places as it is wide and far out.
    let thick = |from: f32, to: f32| all.iter().filter(|p| (from..to).contains(&away(p))).count() as f32 / (to * to - from * from);
    assert!(thick(0.0, 1.2) > thick(1.8, 2.4) * 1.5, "{} by the trunk, {} at the edge", thick(0.0, 1.2), thick(1.8, 2.4));
    assert_eq!(g.groups(eye, AS_IT_IS, &|_, _| true).get(&Part::Falling).map(Vec::len), Some(petals::FALLING as usize));
}

/// THE EDGE OF A LAWN IS CUT CLEAN: the patches along it are those over whose low sides no blade leans, and each lies with one of them
/// along the edge; in a corner, with both.
#[test]
fn the_edge_of_a_lawn_is_cut_clean() {
    let (lo, hi) = (Vec3::ZERO, Vec3::new(8.0, 0.0, 8.0));
    let g = grown("mown_lawn", lo, hi);
    let mut at_edge = 0;
    for (part, group) in g.groups(Vec3::new(4.0, 1.7, 4.0), AS_IT_IS, &|_, _| true) {
        let Part::Patch { row, variant, .. } = part else { continue };
        for c in group {
            let at = Vec3::new(c.pos_fade[0], 0.0, c.pos_fade[2]);
            let half = PATCH_M * 0.6;
            let edges = [(-Vec3::X, at.x - lo.x), (-Vec3::Z, at.z - lo.z), (Vec3::X, hi.x - at.x), (Vec3::Z, hi.z - at.z)].into_iter().filter(|(_, off)| *off < half).map(|e| e.0).collect::<Vec<_>>();
            if row > 1 {
                continue;
            }
            assert_eq!(variant == AT_THE_EDGE, !edges.is_empty(), "the patch at {at}");
            let kept: Vec<Vec3> = [-Vec3::X, -Vec3::Z].map(|side| Quat::from_array(c.turn) * side).to_vec();
            for e in &edges {
                assert!(kept.iter().any(|k| k.dot(*e) > 0.99), "at {at} the blades lean out over its side {e}");
                at_edge += 1;
            }
        }
    }
    assert!(at_edge > 50, "only {at_edge} patches along the edge");
}

/// WALKING PAST A HOME LEAVES THE GRASS STANDING: with other grounds round you the same meshes are drawn, and they are made anew only
/// when a lawn or a plant is of another make. All blades were gone for some seconds at every home come near (seen in the game,
/// 2026-12-25).
#[test]
fn other_grounds_keep_the_meshes() {
    let laid = |what: Option<Lay>| {
        lay(what);
        GROWN.with(|g| g.borrow().count)
    };
    let on = |look: &str, wide: f32| grown(look, Vec3::ZERO, Vec3::splat(wide) * Vec3::new(1.0, 0.0, 1.0)).lay;
    let first = laid(on("mown_lawn", 8.0));
    assert_eq!(laid(on("mown_lawn", 20.0)), first, "a wider lawn made every mesh anew");
    assert_eq!(laid(on("garden_border", 4.0)), first, "another ground of the same file made every mesh anew");
    let mut other = on("garden_border", 4.0).expect("the border");
    other.lawns.lawns[0].tall_cm.1 += 1.0;
    assert_eq!(laid(Some(other)), first + 1, "higher blades are drawn with the old meshes");
    let mut other = on("garden_border", 4.0).expect("the border");
    let rose = other.plants.get_mut("rose").expect("a rose");
    rose.recipe.flowers.clear();
    let before = laid(on("garden_border", 4.0));
    assert_eq!(laid(Some(other)), before + 1, "a rose of another make is drawn with the old meshes");
    assert_eq!(laid(None), before + 2);
}

/// WHERE TWO AREAS OF ONE LAWN MEET there is no edge: a floor laid round a bed is several areas, and a patch cut clean at each of
/// their sides drew a dark line across the lawn (seen in home 1's garden, 2026-12-25). Beside the bed the edge stays.
#[test]
fn a_lawn_in_parts_shows_no_seam() {
    // Eight metres by eight, a bed two by two out of its low corner: one part along it, one behind both.
    let parts = [(Vec3::new(2.0, 0.0, 0.0), Vec3::new(8.0, 0.0, 2.0)), (Vec3::new(0.0, 0.0, 2.0), Vec3::new(8.0, 0.0, 8.0))];
    let g = grown_in_parts("mown_lawn", &parts);
    let (mut seam, mut beside_the_bed) = (0, 0);
    for (part, group) in g.groups(Vec3::new(4.0, 1.7, 4.0), AS_IT_IS, &|_, _| true) {
        let Part::Patch { row: 0 | 1, variant, .. } = part else { continue };
        for c in group {
            let (x, z) = (c.pos_fade[0], c.pos_fade[2]);
            if (z - 2.0).abs() < 0.4 && (0.6..7.4).contains(&x) {
                let bed = z > 2.0 && x < 2.0;
                // At the bed's corner a patch lies half beside it.
                if bed {
                    beside_the_bed += 1;
                } else if x > 2.6 {
                    seam += 1;
                }
                assert!((x - 2.0).abs() < 0.6 || (variant == AT_THE_EDGE) == bed, "the patch at {x}, {z} is {variant}");
            }
        }
    }
    assert!(seam >= 16 && beside_the_bed >= 2, "{seam} patches along the seam, {beside_the_bed} beside the bed");
}

/// A BLADE HAS ITS GROUND'S COLOUR: `Ground::at` is the shader's own sum, so over a lawn it comes to the same mean,
/// about a third of the second colour, and never leaves the two.
#[test]
fn a_patch_takes_its_grounds_colour() {
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    let g = Ground::of(looks.of("mown_lawn"));
    let share = |c: Vec3| (c - g.first).dot(g.second - g.first) / (g.second - g.first).length_squared();
    let all: Vec<f32> = (0..4000).map(|i| share(g.at((i % 80) as f32 * 1.7 - 40.0, (i / 80) as f32 * 2.3 - 50.0, PATCH_M))).collect();
    let mean = all.iter().sum::<f32>() / all.len() as f32;
    let (least, most) = all.iter().fold((1.0_f32, 0.0_f32), |(l, m), v| (l.min(*v), m.max(*v)));
    assert!((mean - 0.3).abs() < 0.08 && least >= -1e-4 && most <= 1.0001, "a share of {mean} of the second colour, from {least} to {most}");
    assert!(most - least > 0.3, "the lawn is one flat green: {least} to {most}");
    let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
    for line in ["let t = clamp(0.3 + n * 1.6 * (0.5 + variation), 0.0, 1.0);", "n = n + (ship_noise(uv / scale * freq, period * i32(freq)) - 0.5) * amp * keep;"] {
        assert!(wgsl.contains(line), "the shader sums a ground's colour another way than Ground::at: no {line}");
    }
}

/// A FAR LAWN SHOWS NO SQUARES (BUG-NEW-30): patches two and four metres wide have each one colour, so neighbours have to be as good as alike, and
/// what is uneven in a lawn lies inside them: lighter and darker places, which meet at their sides, and the same green over the whole of each.
#[test]
fn wide_patches_show_no_squares() {
    let (looks, lawns) = (ShipLooks::load(&data()).expect("data/ship/looks.ron"), Lawns::load(&data()).expect("data/ship/lawns.ron"));
    let light = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let mut wide_rows = 0;
    for (n, of) in lawns.lawns.iter().enumerate() {
        let lo = Vec3::new(-60.0, 0.0, -60.0);
        let area = Area { lawn: n, lo, hi: Vec3::new(60.0, 0.0, 60.0), ground: Ground::of(looks.of(&of.look)), back: Vec3::Z, goes_on: Default::default(), heap: None };
        for row in (0..of.blades.len()).filter(|r| of.blades[*r].patch_m() > 1.0) {
            wide_rows += 1;
            let wide = of.blades[row].patch_m();
            let side = (100.0 / wide) as usize;
            let tint = |i: usize, k: usize| light(Cell { at: lo + Vec3::new(10.0 + wide * i as f32, 0.0, 10.0 + wide * k as f32), size: (wide, wide), eye_m: 1.7 }.patch(&area, of, row, None).2.tint);
            for (i, k) in (1..side).flat_map(|i| (1..side).map(move |k| (i, k))) {
                let (here, beside, before) = (tint(i, k), tint(i - 1, k), tint(i, k - 1));
                for other in [beside, before] {
                    let most = if wide > 3.0 { 0.07 } else { 0.15 };
                    assert!((here / other - 1.0).abs() < most, "{} row {row}: a patch of {wide} m at {i}, {k} has {here} beside {other}", of.look);
                }
            }
            // Its own places, in squares of a fifth of it: the corners of its blades with their lightness.
            let mut whole = Vec::new();
            for variant in 0..VARIANTS {
                let (vs, _) = of.patch(row, EVEN, variant, &Making { blades: 4.0, wide: 1.0, bent: false });
                let (mut sum, mut many) = ([[0.0_f32; 5]; 5], [[0.0_f32; 5]; 5]);
                // The feet of its blades; the dark ground under them is no leaf.
                for v in vs.iter().filter(|v| v.position[1] <= 1e-3 && v.uv[0] >= 524_288.0) {
                    let at = |c: f32| (((c / wide + 0.5) * 5.0) as usize).min(4);
                    let red = (v.uv[0] as u32 % 65_536 / 256) as f32;
                    sum[at(v.position[0])][at(v.position[2])] += red;
                    many[at(v.position[0])][at(v.position[2])] += 1.0;
                }
                let all = sum.iter().flatten().sum::<f32>() / many.iter().flatten().sum::<f32>();
                let inner = (1..4).flat_map(|i| (1..4).map(move |k| (i, k))).map(|(i, k)| sum[i][k] / many[i][k].max(1.0));
                let (least, most) = inner.fold((f32::MAX, 0.0_f32), |(l, m), v| (l.min(v), m.max(v)));
                assert!(most > least * 1.05, "{} row {row}, variant {variant}: one flat green, {least} to {most}", of.look);
                whole.push(all);
            }
            let (least, most) = whole.iter().fold((f32::MAX, 0.0_f32), |(l, m), v| (l.min(*v), m.max(*v)));
            assert!(most < least * 1.04, "{} row {row}: its variants are {whole:?} light", of.look);
        }
    }
    assert!(wide_rows > 4, "{wide_rows} rows of wide patches");
}

/// A LAWN SEEN FROM A ROOF HAS NO RINGS AND NO SQUARES (BUG-NEW-31): from 20 m over it every patch, its blades and the dark between them
/// together, is as light as the ground it lies on, whatever its distance and with the mower's stripes gone before the patches are too
/// wide for them; and for somebody standing on it nothing is changed.
#[test]
fn from_above_a_lawn_is_one_green() {
    let light = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
    for look in ["mown_lawn", "meadow"] {
        let mut g = grown(look, Vec3::new(-70.0, 0.0, -70.0), Vec3::new(70.0, 0.0, 70.0));
        g.grass = Some(ULTRA);
        let (ground, how) = (Ground::of(looks.of(look)), ULTRA.making());
        let lay = g.lay.as_ref().expect("it grows");
        let reaches = lay.sort(&lay.lawns.lawns[lay.areas[0].lawn], ULTRA.far_m).reaches;
        // By how far off in metres: the lightest, the darkest and the mean patch there.
        let look_from = |high: f32| {
            let eye = Vec3::new(0.0, high, 0.0);
            let mut rings: BTreeMap<usize, Vec<f32>> = BTreeMap::new();
            for (part, copies) in g.groups(eye, AS_IT_IS, &|_, _| true) {
                let Part::Patch { lawn, row, .. } = part else { continue };
                let of = &lay.lawns.lawns[lawn];
                for c in copies {
                    let [x, y, z, fade] = c.pos_fade;
                    let away = (Vec3::new(x, y, z) - eye).length();
                    let tint = Vec3::new(c.tint[0], c.tint[1], c.tint[2]);
                    assert!(tint.max_element() < 1.0, "{look}: a patch {away} m off is {tint}, and the shader takes no more than 1");
                    // Of two that share a place, the one that is going, with what is there of both.
                    if fade > 0.0 || away > 60.0 {
                        continue;
                    }
                    let up = (high / away).min(1.0);
                    let next = reaches.iter().position(|r| r.0 == row).and_then(|n| reaches.get(n + 1)).map(|r| r.0);
                    let tall = of.tall_m() * 0.8;
                    let both = (1.0 + fade) * of.from_above(row, tall, up, &how) - fade * next.map_or(1.0, |n| of.from_above(n, tall, up, &how));
                    let own = light(tint) / (of.blades[row].light * of.lightest()) / light(ground.at(x, z, of.blades[row].patch_m()));
                    rings.entry((away / 2.0) as usize * 2).or_default().push(own * both);
                }
            }
            rings.into_iter().filter(|(_, v)| v.len() > 30).map(|(m, v)| (m, v.iter().sum::<f32>() / v.len() as f32, v)).collect::<Vec<_>>()
        };
        let above = look_from(20.0);
        assert!(above.len() > 12, "{look}: {} rings", above.len());
        for (m, mean, v) in &above {
            println!("{look}, 20 m up, {m} m off: {mean:.3}, {:.3} to {:.3}", v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(0.0, f32::max));
            // A meadow is thick here and thin there, and dry in places, which is its own.
            assert!(look == "meadow" || (mean - 1.0).abs() < 0.06, "{look}: {m} m off it is {mean} as light as its ground");
        }
        for pair in above.windows(2) {
            assert!(look == "meadow" || (pair[0].1 / pair[1].1 - 1.0).abs() < 0.04, "{look}: a ring between {} and {} m, {} beside {}", pair[0].0, pair[1].0, pair[0].1, pair[1].1);
        }
    }
    let lawns = Lawns::load(&data()).expect("data/ship/lawns.ron");
    let of = &lawns.lawns[lawns.lawns.iter().position(|l| l.look == "mown_lawn").expect("the mown lawn")];
    let standing = evened(of, &[Some((2, 0.0)), None], 0.07, (1.7, 15.0), &ULTRA.making());
    assert_eq!(standing, 1.0, "somebody standing on it sees what was made for them");
    // Its stripes: whole at half the way, gone where the wider patches begin.
    let reaches = of.reaches(ULTRA.far_m);
    let (wide, late) = soon(&reaches, 2, reaches[2].1 * 0.9, of).expect("a row after it");
    assert!(wide > 1.5 && late == 1.0, "the next patches are {wide} m wide, and {late} of the way there");
    assert_eq!(soon(&reaches, 2, reaches[2].1 * 0.5, of), Some((wide, 0.0)));
}

/// A PATCH AND THE ONE THAT TAKES ITS PLACE ARE TOGETHER AS THICK AS ONE, run in the shader's own function: with `t` of the closing
/// band behind the eye, what is left of a patch's blades and what has come of the next one's add up to about a whole patch, blade
/// heights and all; whole at either end, nothing at the other; a blade goes down as one; and the dark on the ground stays.
#[test]
fn blades_come_and_go_one_by_one() {
    use crate::renderer::shader_loader::{assembled_pbr_source, wgsl_eval::{Evaluator, Value}};
    let module = Evaluator::parse(assembled_pbr_source()).expect("the megashader parses");
    let shader = Evaluator::new(&module);
    let stands = |v: &Vertex, fade: f32| -> Vec<f32> {
        let at = shader.call("lawn_stands", vec![Value::vec(&v.position), Value::F32(v.uv[0]), Value::F32(fade)]).and_then(|p| p.floats());
        at.expect("lawn_stands runs")
    };
    let lawns = Lawns::load(&data()).expect("data/ship/lawns.ron");
    for lawn in lawns.lawns.iter().filter(|l| !l.blades.is_empty()) {
        // The nearest row's patch goes, the next row's comes: the blades' tips, the last corner of each, past the four corners of the dark
        // ground.
        let corners = |row: usize| match lawn.blades[row].pieces as usize {
            1 => 3,
            n => 2 * n + if lawn.cut { 2 } else { 1 },
        };
        let bent = corners(0);
        let patch = |row: usize| lawn.patch(row, EVEN, 0, &Making { blades: 1.0, wide: 1.0, bent: true }).0;
        let (goes, comes) = (patch(0), patch(1));
        let tips = |vs: &[Vertex], each: usize| -> Vec<Vertex> { vs[4..].chunks_exact(each).map(|b| b[each - 1]).collect() };
        let (going, coming) = (tips(&goes, bent), tips(&comes, corners(1)));
        let left = |tips: &[Vertex], fade: f32| tips.iter().map(|v| stands(v, fade)[1]).sum::<f32>() / tips.iter().map(|v| v.position[1]).sum::<f32>();
        for t in [0.1, 0.25, 0.5, 0.75, 0.9] {
            let both = left(&going, -t) + left(&coming, t);
            assert!((both - 1.0).abs() < 0.2, "{}: at {t} the two patches are {both} of one", lawn.look);
            assert!((left(&going, -t) - (1.0 - t)).abs() < 0.15, "{}: at {t}, {} of the going patch stands", lawn.look, left(&going, -t));
        }
        assert_eq!((left(&going, 0.0), left(&going, -1.0)), (1.0, 0.0), "{}: whole, and gone", lawn.look);
        for blade in goes[4..].chunks_exact(bent).take(40) {
            let shares: Vec<f32> = blade[2..].iter().map(|v| stands(v, -0.5)[1] / v.position[1]).collect();
            assert!(shares.iter().all(|s| (s - shares[0]).abs() < 1e-4), "{}: a blade goes down in pieces: {shares:?}", lawn.look);
            assert!(shares[0] > 0.0 || blade.iter().all(|v| stands(v, -0.5) == [0.0; 3]), "{}: a blade that is gone is drawn", lawn.look);
        }
        for dark in &goes[..4] {
            assert_eq!(stands(dark, -0.7), dark.position, "{}: the dark on the ground moved", lawn.look);
        }
    }
}

/// THE SHADER KNOWS A PATCH: the material this module makes is the one `is_lawn` asks for, drawn by the grass's own
/// program, and it stands up, bends and darkens a blade by how far up it is.
#[test]
fn the_shader_knows_a_patch() {
    assert_eq!(crate::renderer::pipeline::shader_class(BLADES.0), crate::renderer::pipeline::ShaderClass::Grass);
    assert!(BLADES.1 > 0.5);
    let wgsl = crate::renderer::shader_loader::assembled_pbr_source();
    assert!(wgsl.contains(&format!("const LAWN_FOOT: f32 = {};", humanity_ship::lawns::FOOT)), "how light a blade's foot is differs");
    for line in [
        "return material.params.z >= 22.5 && material.params.z < 23.5 && material.params.w > 0.5;",
        "if (is_lawn()) { return lawn_sway(lawn_stands(vpos, vuv_x, g_inst_data.w), t); }",
        "if (is_lawn()) { out.uv = vec2<f32>(vertex.inst_pos_fade.w, vertex.position.y); }",
    ] {
        assert!(wgsl.contains(line), "the shader has no {line}");
    }
}
