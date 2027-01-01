//! The ship levels' tests (Maps increment 3). Each was seen red first; what broke it and what it
//! said is in its comment.

use super::*;
use crate::fibonacci::HomesteadMeshes;
use crate::home_structure::FloorSlab;

fn shipped() -> ShipStructure {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the shipped ship assembles at r0-32-0")
}

/// Every vertex of every family of `m`, with its normal.
fn all_vertices(m: &HomesteadMeshes) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    let mut take = |vs: &[humanity_core::vertex::Vertex]| {
        out.extend(vs.iter().map(|v| (Vec3::from(v.position), Vec3::from(v.normal))));
    };
    for f in &m.floors {
        take(&f.0);
    }
    for w in &m.material_walls {
        take(&w.0);
    }
    for g in &m.trim {
        take(&g.verts);
    }
    for (v, _) in [&m.walls, &m.windows, &m.mirrors, &m.ceilings, &m.ceilings_opaque] {
        take(v);
    }
    out
}

/// The undersides of `slabs` at a body's corner `o` that a mesh still draws: (the slab's
/// footprint, its underside) for each slab with a downward face at its underside inside it. A
/// greenhouse's roof is no floor and is not drawn as its slab.
fn undersides_drawn(m: &HomesteadMeshes, o: Vec3, slabs: &[FloorSlab]) -> Vec<(f32, f32)> {
    let verts = all_vertices(m);
    slabs
        .iter()
        .filter(|s| s.top > 0.5 && s.greenhouse.is_none())
        .filter(|s| {
            let (x0, z0, x1, z1) = s.rect();
            let y = o.y + s.underside();
            // A slab's underside is one quad over its footprint: its corners are its vertices.
            verts.iter().any(|(p, n)| {
                n.y < -0.9 && (p.y - y).abs() < 0.01 && p.x >= o.x + x0 - 0.01 && p.x <= o.x + x1 + 0.01 && p.z >= o.z + z0 - 0.01 && p.z <= o.z + z1 + 0.01
            })
        })
        .map(|s| (s.top, o.y + s.underside()))
        .collect()
}

/// The shipped ship has four levels: the home pods on the lowest floor 18 m down, Basement 2
/// (2026-12-18, home-grid.md section 3); the trams' platforms hung half way, Basement 1 (2026-12-31,
/// ship-network.md step 1e); the ring's floor every other zone stands on, named the
/// ground; and the houses' roofs 3 m over it, which reaches the highest top. On the ring
/// (2026-12-18) the shared places stood 0.24 m over the homes, two 34 m cells round where the floor
/// curves up; since master plan 1.12 (2026-12-19) each takes one 55 m plot round, as a home does,
/// and stands level with the homes.
///
/// Seen red 2026-10-22 with the floors not merged (`dedup_by` left out): "the shipped ship has
/// 44 levels: [0.0, 0.0, 0.0, ..., 3.0, 3.0, 3.0]" (every body's storeys, one level each). Seen red
/// 2026-12-18 on the ring with floors merged only within a millimetre: "the shipped ship has 3
/// levels: [0.0, 0.23697281, 3.0]". Seen red 2026-12-18 when the home pods went in, before this
/// test knew of them: "the shipped ship has 3 levels: [-18.0, 0.0, 3.0]". Seen red 2026-12-22 with
/// the town hall's roof 4.25 m up, a storey nobody can reach: "the shipped ship has 4 levels: [-18.0,
/// 0.0, 3.0, 4.25]"; it stands 3.5 m up now, within a step of the houses' roofs. Seen red 2027-01-01 when
/// the trams came up off the floor: "the shipped ship has 4 levels: [-18.0, -9.0, 0.0, 3.0]".
#[test]
fn the_shipped_ship_has_the_deck_and_the_upper_floor() {
    let ship = shipped();
    let levels = ship_levels(&ship);
    let floors: Vec<f32> = levels.iter().map(|l| l.floor).collect();
    assert_eq!(levels.len(), 4, "the shipped ship has {} levels: {floors:?}", levels.len());
    assert_eq!(levels[0], ShipLevel { ordinal: -2, floor: -18.0, top: -9.0 });
    assert_eq!(levels[1], ShipLevel { ordinal: -1, floor: -9.0, top: 0.0 });
    assert_eq!(levels[2], ShipLevel { ordinal: 0, floor: 0.0, top: 3.0 });
    assert_eq!((levels[3].ordinal, levels[3].floor), (1, 3.0));
    let commons = ship.zones.iter().find(|z| z.id == "commons").expect("the ring has its Commons");
    assert!(commons.origin.1.abs() < 1e-3, "the Commons stands level with the homes, one plot round as they are: {}", commons.origin.1);
    assert!(levels[3].top >= commons.origin.1 + commons.body.height - 1e-3, "the top level reaches the highest top");
    assert_eq!((levels[0].name(), levels[0].short_name()), ("Basement 2".to_string(), "B2".to_string()));
    assert_eq!((levels[1].name(), levels[1].short_name()), ("Basement 1".to_string(), "B1".to_string()));
    assert_eq!((levels[2].name(), levels[2].short_name()), ("Storey 1 (ground)".to_string(), "1".to_string()));
    assert_eq!((levels[3].name(), levels[3].short_name()), ("Storey 2".to_string(), "2".to_string()));
    assert_eq!(level_at(&levels, 1.7), Some(2), "standing on the deck");
    assert_eq!(level_at(&levels, 3.0 + 1.7), Some(3), "standing upstairs");
    assert_eq!(level_at(&levels, 2.995), Some(3), "on the upper floor within its tolerance");
    assert_eq!(level_at(&levels, -9.0 + 1.7), Some(1), "standing on a tram's platform");
    assert_eq!(level_at(&levels, -18.0 + 1.7), Some(0), "standing in the home pod");
    assert_eq!(level_at(&levels, -30.0), Some(0), "under the lowest floor is the lowest level");
    assert_eq!(level_at(&[], 0.0), None);
}

/// A level under the deck datum is a basement: ordinal -1, "Basement 1", "B1"; the deck's own
/// level stays the ground (ordinal 0), whatever stands under it.
///
/// Seen red 2026-10-22 with the lowest level taken as the ground: "ordinals [0, 1, 2], want
/// [-1, 0, 1]".
#[test]
fn a_level_under_the_deck_is_a_basement() {
    let body = |h: f32| ron::from_str::<HomeStructure>(&format!("(width: 10.0, depth: 8.0, height: {h})")).expect("a body literal parses");
    let cellar = body(3.0);
    let mut house = body(6.0);
    house.floors = vec![FloorSlab {
        a: (0.0, 0.0),
        b: (house.width, house.depth),
        top: 3.0,
        thickness: 0.25,
        material: Default::default(),
        label: None,
        roof_eaves: None, climbs: None, greenhouse: None,
    }];
    let bodies = [(Vec3::new(0.0, -3.0, 0.0), &cellar), (Vec3::ZERO, &house)];
    let levels = levels_of(&bodies);
    let ordinals: Vec<i32> = levels.iter().map(|l| l.ordinal).collect();
    assert_eq!(ordinals, vec![-1, 0, 1], "ordinals {ordinals:?}, want [-1, 0, 1]");
    assert_eq!((levels[0].name(), levels[0].short_name()), ("Basement 1".to_string(), "B1".to_string()));
    assert_eq!(levels[1].name(), "Storey 1 (ground)");
}

/// The ground level cuts each two-storey home (the player's own at r0-32-0 and every neighbour's) at
/// its storey's top, 3 m, and no one-storey zone: the shared places and the streets stay whole
/// (the Commons, First Street and the cabin block until 2026-12-18). The top level cuts nothing
/// (the whole ship is the view). The shipped homestead's second storey is its house's roof, under
/// the cell's glass.
///
/// Seen red 2026-10-22 with `storey_cut` cutting every body at the storey the level is on, above
/// it or not: "the ground level cuts a one-storey body at (65.0, 20.0): The Commons is cut". Seen red
/// 2026-12-22 once the town hall's roof stood 3.5 m up, on the houses' roofs' level and half a metre
/// over its floor: "nothing is above the top level".
#[test]
fn the_ground_level_cuts_the_two_storey_homes_and_no_one_storey_zone() {
    let ship = shipped();
    let levels = ship_levels(&ship);
    let ground = by_ordinal(&levels, 0).expect("the ground level");
    let cuts = level_cuts(&ship, &ground);
    for z in ship.zones.iter().filter(|z| z.body.storeys().len() == 1) {
        assert!(
            !cuts.iter().any(|c| c.min == (z.origin.0, z.origin.2)),
            "the ground level cuts a one-storey body at ({:.1}, {:.1}): {} is cut",
            z.origin.0,
            z.origin.2,
            z.label
        );
    }
    let home = &ship.zones[ship.home_zone_index()];
    assert!(cuts.iter().any(|c| c.min == (home.origin.0, home.origin.2) && (c.cut_y - 3.0).abs() < 1e-4), "the player's own home is cut at 3 m");
    for plot in ship.standing_neighbours().into_iter().filter(|p| p.kind == "homestead") {
        assert!(cuts.iter().any(|c| c.min == (plot.origin.0, plot.origin.2) && (c.cut_y - 3.0).abs() < 1e-4), "neighbour {} is cut at 3 m", plot.id);
    }
    assert!(level_cuts(&ship, levels.last().expect("a top level")).is_empty(), "nothing is above the top level");
}

/// THE CUTAWAY DRAWS NO FLOOR OVER THE LEVEL SHOWN. Drawn at the ground level, no upper-floor
/// slab's underside is drawn anywhere in the player's own home or a neighbour's (their storeys
/// over the ground are cut away by `HomeStructure::cut_away`, the editor's rule); drawn whole,
/// they are (the control: the check can see them). A place with no upper floor keeps its walls whole, as
/// the Commons did to its 8 m roof until 2026-12-23: here, its roofs off and its first wall 4.5 m.
///
/// Seen red 2026-10-22 twice: with `level_meshes` leaving the zones uncut, "at the ground level
/// the home at (0.0, 0.0) still draws 23 slab undersides"; and with the neighbours drawn whole
/// (`generate_meshes_at(None)`), "at the ground level neighbour p2 still draws 23 slab undersides".
#[test]
fn the_ground_level_draws_no_floor_over_it() {
    let ship = shipped();
    let levels = ship_levels(&ship);
    let t0 = std::time::Instant::now();
    let whole = ship.generate_meshes();
    let whole_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = std::time::Instant::now();
    let ground = level_meshes(&ship, &by_ordinal(&levels, 0).expect("the ground level")).expect("the ground level cuts something").whole();
    let cut_ms = t1.elapsed().as_secs_f64() * 1000.0;
    println!("whole ship meshes {whole_ms:.1} ms, the ground level's {cut_ms:.1} ms");

    let home = &ship.zones[ship.home_zone_index()];
    let ho = home.origin_vec();
    assert!(!undersides_drawn(&whole, ho, &home.body.floors).is_empty(), "the whole ship draws the home's upper floor (the control)");
    let left = undersides_drawn(&ground, ho, &home.body.floors);
    assert!(left.is_empty(), "at the ground level the home at ({:.1}, {:.1}) still draws {} slab undersides", ho.x, ho.z, left.len());

    let view = crate::neighbours::neighbour_view(&ship);
    let n = view.neighbours.iter().find(|n| n.plot.id == "r0-30-0").expect("r0-30-0 is a neighbour's");
    let no = Vec3::new(n.plot.origin.0, n.plot.origin.1, n.plot.origin.2);
    assert!(!undersides_drawn(&whole, no, &n.design.body.floors).is_empty(), "the whole ship draws r0-30-0's upper floor (the control)");
    let left = undersides_drawn(&ground, no, &n.design.body.floors);
    assert!(left.is_empty(), "at the ground level neighbour r0-30-0 still draws {} slab undersides", left.len());

    const TALL_M: f32 = 4.5;
    let mut open = ship.clone();
    let commons = open.zones.iter_mut().find(|z| z.id == "commons").expect("the Commons");
    commons.body.floors.clear();
    commons.body.walls[0].height = TALL_M;
    let (at, body) = (commons.origin_vec(), commons.body.clone());
    let ground = level_meshes(&open, &by_ordinal(&levels, 0).expect("the ground level")).expect("the ground level cuts something").whole();
    let top = all_vertices(&ground)
        .iter()
        .filter(|(p, _)| p.x >= at.x - 0.5 && p.x <= at.x + body.width + 0.5 && p.z >= at.z - 0.5 && p.z <= at.z + body.depth + 0.5)
        .map(|(p, _)| p.y)
        .fold(f32::MIN, f32::max);
    assert!((top - TALL_M).abs() < 0.3, "the Commons' tall wall reaches {top:.2} m at the ground level, not its {TALL_M} m");
}

/// The Maps page's level view and the game's whole view of the neighbours are both kept: moving
/// between them re-bakes neither (ship/neighbours.rs keeps two).
///
/// Seen red 2026-10-22 with the cache keeping one view: "moving between the level and the whole
/// view made 4 views, want 2".
#[test]
fn the_level_view_and_the_whole_view_are_both_kept() {
    let ship = shipped();
    let _alone = crate::neighbours::views_alone();
    let before = crate::neighbours::views_made();
    for _ in 0..2 {
        let _ = crate::neighbours::neighbour_view_at(&ship, None);
        let _ = crate::neighbours::neighbour_view_at(&ship, Some(0.0));
    }
    let made = crate::neighbours::views_made() - before;
    assert!(made <= 2, "moving between the level and the whole view made {made} views, want 2");
}
