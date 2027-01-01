//! What lies across a street (streets.rs).

use super::*;
use crate::ring_plots::{world_plan, world_ship, STREET_PURPOSE};
use crate::ship_looks::ShipLooks;
use crate::ship_structure::{CorridorAxis, HomeDesign};

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// THE FILE SAYS WHAT IS WRONG WITH IT: a band that ends before it begins, more bands, looks or openings than the shader's
/// table holds, strips that stand open in one avenue and not in the other, a word it does not know.
#[test]
fn streets_file_is_checked() {
    let kind = |id: &str, bands: &str, more: &str| format!("(id: \"{id}\", name: \"n\", level: Grass, speed_kmh: 25.0, goes_first: 1, across: [{bands}]{more})");
    let file = |town: &str, open: &str, open_too: &str| {
        let street = kind("street", "(to_m: 6.0, look: \"b\")", "");
        format!("(kinds: [{}, {}, {street}])", kind("town_avenue", town, open), kind("avenue", "(to_m: 8.0)", open_too))
    };
    let read = |text: &str| Kinds::from_ron(text).and_then(|k| Streets::of(&k));
    let s = read(&file("(to_m: 2.0, look: \"a\", open: \"c\"), (to_m: 8.0)", "", "")).expect("this one reads");
    assert_eq!(s.looks(), ["a", "c", "b"]);
    let ten: Vec<String> = (1..=10).map(|m| format!("(to_m: {m}.0)")).collect();
    let both = |o: &str| file("(to_m: 2.0)", o, o);
    for (bad, says) in [
        (file("", "", ""), "one band at least"),
        (file(&ten.join(", "), "", ""), "1 to 9 bands"),
        (file("(to_m: 2.0), (to_m: 2.0)", "", ""), "must end past"),
        (file("(to_m: 1.0, look: \"a\"), (to_m: 2.0, look: \"c\", open: \"d\"), (to_m: 3.0, look: \"e\")", "", ""), "5"),
        (file("(to_m: 2.0, colour: 3)", "", ""), "colour"),
        (both(", openings_m: [(3.0, 5.0), (4.0, 6.0)]"), "openings_m"),
        (both(", openings_m: [(1.0, 2.0), (3.0, 4.0), (5.0, 6.0), (7.0, 8.0), (9.0, 10.0), (11.0, 12.0), (13.0, 14.0)]"), "up to 6"),
        (file("(to_m: 2.0)", ", openings_m: [(1.0, 2.0)]", ", openings_m: [(1.0, 3.0)]"), "must be alike"),
    ] {
        let e = read(&bad).expect_err(&bad);
        assert!(e.contains(says) && e.contains(KINDS_FILE), "{bad}: {e}");
    }
}

/// THE BANDS FILL THE STREET: the last one ends at its far edge, a wider street's and a narrower one's; and every look they name
/// is a row of looks.ron.
#[test]
fn streets_bands_fill_the_whole_width() {
    let s = Streets::load(&data_dir()).expect("kinds.ron");
    for way in Way::ALL {
        for wide in [7.5012, 11.5, 5.0, 14.0] {
            let laid = s.laid(way, wide);
            assert_eq!((laid[0].from, laid.last().unwrap().to), (0.0, wide), "{laid:?}");
            assert!(laid.windows(2).all(|w| w[0].to == w[1].from), "one begins where the last ends: {laid:?}");
        }
    }
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    for name in s.looks() {
        assert_eq!(looks.of(name).material, name, "{name} is a row of looks.ron");
    }
}

/// TWO WHEELCHAIRS CAN ALWAYS PASS, AND THE ROAD KEEPS TWO LANES (the operator's orders, 2026-12-24): every avenue of the
/// shipped ship as wide as its bands say, a sidewalk of 1.5 m on both sides, a planted strip beside each and a road two
/// carts wide; and wherever people cross a strip, at the streets, at the parks' gates and at the town centre's doors, it
/// stands open for at least 1.8 m to each side of the middle of their way.
#[test]
fn streets_strips_stand_open_where_people_cross() {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let streets = Streets::load(&data_dir()).expect("kinds.ron");
    let looks = streets.looks();
    let grid = &plan.rings[0].grid;
    for (way, wide, walk_m, road_m) in [(Way::TownAvenue, grid.town_path_m, 2.0, 5.5), (Way::Avenue, grid.path_around_m, 1.5, 3.5)] {
        let laid = streets.laid(way, wide);
        let of = |name: &str| laid.iter().filter(|b| b.look.is_some_and(|l| looks[l] == name)).map(|b| b.to - b.from).collect::<Vec<_>>();
        let walks = of("street_sidewalk");
        assert!(walks.len() == 2 && walks.iter().all(|w| (w - walk_m).abs() < 0.002), "{way:?}: {walks:?}");
        assert_eq!(of("street_strip").len(), 2, "{way:?} has a strip on both sides");
        let road = of("street_road");
        assert!(road.len() == 1 && (road[0] - road_m).abs() < 0.002, "{way:?}: {road:?} m of road between its curbs, one piece");
        for b in laid.iter().filter(|b| b.look.is_some_and(|l| looks[l] == "street_strip")) {
            assert_eq!(b.open.map(|l| looks[l]), Some("street_sidewalk"), "{way:?}: a strip opens as the sidewalk");
        }
    }
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let (street, pitch) = floor.streets_x();
    let gates = ship.plots.iter().filter_map(|p| Some((p.id.clone(), ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)).ok()?)));
    let walks = ship.corridors.iter().map(|c| (c.to_zone.clone(), ship.corridor_geometry(c).expect("a corridor of the shipped ship")));
    let mut looked = 0;
    for (id, g) in gates.chain(walks).filter(|(_, g)| g.axis == CorridorAxis::Z) {
        for off in [-1.8, 0.0, 1.8] {
            let along = (f64::from(g.lat) + off - street).rem_euclid(pitch);
            assert!(streets.open_at(along), "{id}'s way onto the avenue, {along:.1} m along, comes up against a planted strip");
        }
        looked += 1;
    }
    assert!(looked >= 6, "{looked} ways onto an avenue");
    for along in [0.1, 3.0, 5.9] {
        assert!(streets.open_at(along), "a street's lane, {along} m along, is crossed by a strip");
    }
    // They are still planted strips: more than half of their length is beds.
    let open: f64 = streets.openings_m.iter().map(|o| o.1 - o.0).sum();
    assert!(open < pitch / 2.0, "{open} m of {pitch} stand open");
}

/// Which looks lie on (x, z) of the near streets, one for each piece there.
fn under(pieces: &[Stretch], x: f64, z: f64) -> Vec<usize> {
    pieces.iter().filter(|p| (p.from.0..p.to.0).contains(&x) && (p.from.1..p.to.1).contains(&z)).map(|p| p.look).collect()
}

/// MAIN STREET HAS A SIDEWALK ON BOTH SIDES AND A ROAD BETWEEN THEM, all along it and across the mouths of the
/// streets; a street round the ring has its lane between two strips of grass; no two pieces lie on one another; and
/// every front walk and gate onto an avenue comes out on its sidewalk.
#[test]
fn streets_near_floor_is_laid_in_bands() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let flat = ship.floor.expect("the ship has its floor");
    let streets = Streets::load(&data_dir()).expect("kinds.ron");
    let looks = streets.looks();
    let is = |name: &str| looks.iter().position(|l| *l == name).expect(name);
    let [walk, strip, curb, road] = ["street_sidewalk", "street_strip", "street_curb", "street_road"].map(is);
    let floor: Vec<Stretch> = ship.zones.iter().filter(|z| z.purpose == STREET_PURPOSE).flat_map(|z| streets.near(&flat, z)).collect();
    let spine = ship.zones.iter().find(|z| z.id == SPINE_ID).expect("Main Street");
    let (x0, x1) = (f64::from(spine.origin.0), f64::from(spine.origin.0 + spine.body.width));
    let (street, pitch) = flat.streets_x();
    let mut x = x0 + 0.37;
    while x < x1 {
        let open = streets.open_at((x - street).rem_euclid(pitch));
        let bed = if open { walk } else { strip };
        for (z, want) in [(-11.4, walk), (-9.6, walk), (-9.0, bed), (-8.55, curb), (-8.4, road), (-5.75, road), (-3.1, road), (-2.9, curb), (-2.4, bed), (-1.9, walk), (-0.1, walk)] {
            assert_eq!(under(&floor, x, z), [want], "at ({x}, {z})");
        }
        x += 1.7;
    }
    let mut lanes = 0;
    for z in ship.zones.iter().filter(|z| z.purpose == STREET_PURPOSE && !runs_along(z)) {
        let (left, right) = (f64::from(z.origin.0), f64::from(z.origin.0 + z.body.width));
        let (z0, z1) = (f64::from(z.origin.2), f64::from(z.origin.2 + z.body.depth));
        let mut at = z0.max(0.1) + 0.2;
        while at < z1 - 1.5 {
            for (x, want) in [(right - 0.1, true), (right - 3.9, true), (right + 0.5, false), (left - 0.5, false)] {
                assert_eq!(under(&floor, x, at), if want { vec![road] } else { vec![] }, "{} at ({x}, {at})", z.id);
            }
            at += 5.3;
            lanes += 1;
        }
    }
    assert!(lanes > 50, "{lanes} spots looked at");
    let mut walks = 0;
    let gates = ship.plots.iter().filter_map(|p| Some((p.id.clone(), ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)).ok()?)));
    for (id, g) in gates.filter(|(_, g)| g.axis == CorridorAxis::Z) {
        assert_eq!(under(&floor, f64::from(g.lat), f64::from(g.start + g.end) / 2.0), [walk], "{id}'s gate opens onto a sidewalk, x {}", g.lat);
        walks += 1;
    }
    assert!(walks > 0, "a park's gate opens onto an avenue");
}
