//! The checks on what stands along the streets (street_things.rs), on the shipped files and the shipped ship.

use super::*;
use crate::floor::Plate;
use crate::home_variety::Finishes;
use crate::ring_plots::{world_plan, world_ship, STREET_PURPOSE};
use crate::ship_structure::{CorridorAxis, HomeDesign};
use crate::street_lamps::StreetLamps;
use crate::streets::Streets;

/// What its rows ask for and the catalog has not got yet, with the room each is to keep to: (width, depth) in metres. A name leaves this
/// list with the change that puts its machine in data/machines/catalog.ron.
const AWAITED: [(&str, (f64, f64)); 3] = [("drinking_tap", (0.45, 0.45)), ("street_bins", (0.90, 0.40)), ("notice_board", (1.80, 0.35))];

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> StreetThings {
    StreetThings::load(&data_dir()).expect("data/ship/street_things.ron reads")
}

fn catalog() -> MachineHome {
    MachineHome::load_ship(&data_dir()).expect("the ship's machines read")
}

/// One of them where it stands on its street: from and to along the street, and from and to across it, metres.
struct Lies {
    row: usize,
    along: [f64; 2],
    across: [f64; 2],
}

/// Every one of the rows on `way`, each as the box its machine fills on the ground.
fn lying(things: &StreetThings, home: &MachineHome, way: Way) -> Vec<Lies> {
    let mut out = Vec::new();
    for (row, r) in things.rows.iter().enumerate().filter(|(_, r)| r.way() == Some(way)) {
        let (wide, deep) = match home.catalog.get(&r.machine) {
            Some(d) => (f64::from(d.size.0), f64::from(d.size.2)),
            None => AWAITED.iter().find(|a| a.0 == r.machine).unwrap_or_else(|| panic!("{} is in no catalog and nobody waits for it", r.machine)).1,
        };
        // Its back is to the road or the fence: it looks straight across its street.
        let straight = if way == Way::Street { [90.0, 270.0] } else { [0.0, 180.0] };
        assert!(straight.contains(&r.faces), "{r:?} does not look across its street");
        for m in &r.at_m {
            out.push(Lies { row, along: [m - wide / 2.0, m + wide / 2.0], across: [r.across_m - deep / 2.0, r.across_m + deep / 2.0] });
        }
    }
    out
}

/// A FILE THAT CANNOT BE RIGHT SAYS WHERE, and the shipped one names machines this app has, or waits for.
#[test]
fn street_things_file_reads_and_a_wrong_row_is_named() {
    let (things, home) = (shipped(), catalog());
    for r in &things.rows {
        let (known, awaited) = (home.catalog.contains_key(&r.machine), AWAITED.iter().any(|a| a.0 == r.machine));
        assert!(known != awaited, "{}: in the catalog {known}, waited for {awaited}", r.machine);
    }
    let row = |on: &str, at: &str, every: &str| format!("(drawn_m: 90.0, rows: [(machine: \"street_bench\", on: \"{on}\", across_m: 1.0, faces: 0.0, at_m: [{at}], every: {every})])");
    StreetThings::from_ron(&row("street", "3.0", "(2, 1)")).expect("a good row");
    for (on, at, every, says) in [("lane", "3.0", "(1, 0)", "town_avenue, avenue, street"), ("street", "-3.0", "(1, 0)", "metres from 0 up"), ("street", "", "(1, 0)", "metres from 0 up"), ("street", "3.0", "(2, 2)", "so many")] {
        let why = StreetThings::from_ron(&row(on, at, every)).expect_err("a wrong row");
        assert!(why.contains("row 1 (street_bench)") && why.contains(says), "{why}");
    }
}

/// NOTHING STANDS IN ANYBODY'S WAY ON AN AVENUE. Each is in a strip that is paved there, off the sidewalk and off the road; clear of
/// every front walk and gate that comes out onto it; clear of the lamps in the same strip; and no two stand in one another.
#[test]
fn street_things_leave_an_avenue_free() {
    let (plan, _, _) = world_plan(&data_dir()).expect("the world ship generates");
    let (grid, things, home) = (&plan.rings[0].grid, shipped(), catalog());
    let (streets, lamps) = (Streets::load(&data_dir()).expect("kinds.ron"), StreetLamps::load(&data_dir()).expect("street_lamps.ron"));
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let (street, pitch) = ship.floor.expect("the ship has its floor").streets_x();
    let gates = ship.plots.iter().filter_map(|p| ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)).ok());
    let walks = ship.corridors.iter().map(|c| ship.corridor_geometry(c).expect("a corridor of the shipped ship"));
    let ways: Vec<(f64, f64)> = gates
        .chain(walks)
        .filter(|g| g.axis == CorridorAxis::Z)
        .map(|g| ((f64::from(g.lat) - street).rem_euclid(pitch), f64::from(g.width) / 2.0 + 0.2))
        .collect();
    assert!(ways.len() >= 6, "{} ways onto an avenue", ways.len());
    let mut looked = 0;
    for (way, wide) in [(Way::TownAvenue, grid.town_path_m), (Way::Avenue, grid.path_around_m)] {
        let strips: Vec<_> = streets.laid(way, wide).into_iter().filter(|b| b.look != b.open).collect();
        let lying = lying(&things, &home, way);
        for (n, l) in lying.iter().enumerate() {
            let what = format!("row {} on {way:?}, {:?} m along and {:?} m across", l.row + 1, l.along, l.across);
            // The curb beside a strip is 15 cm wide, and no wheel rolls on it.
            let strip = strips.iter().find(|b| l.across[1] > b.from && l.across[0] < b.to).unwrap_or_else(|| panic!("{what}: in no strip"));
            let (from, to) = if strip.from < wide / 2.0 { (strip.from, strip.to + 0.15) } else { (strip.from - 0.15, strip.to) };
            assert!(l.across[0] > from - 0.011 && l.across[1] < to + 0.011, "{what}: the strip is {from:.2} to {to:.2}");
            for s in 0..=20 {
                let along = l.along[0] + (l.along[1] - l.along[0]) * f64::from(s) / 20.0;
                assert!(streets.open_at(along), "{what}: stands in the plants at {along:.2}");
            }
            for &(at, half) in &ways {
                assert!(l.along[1] < at - half || l.along[0] > at + half, "{what}: in the way at {at:.2} m, {half:.2} m to each side");
            }
            assert!(l.along[0] > 6.3 && l.along[1] < pitch - 0.3, "{what}: in the mouth of a street");
            let pole = f64::from(lamps.post.pole_m) / 2.0 + 0.1;
            for r in &lamps.avenues {
                let across = if way == Way::TownAvenue { r.in_town_m } else { r.across_m };
                for k in (0..r.count).filter(|_| across > l.across[0] - pole && across < l.across[1] + pole) {
                    let at = r.first_m + f64::from(k) * pitch / f64::from(r.count);
                    assert!(at < l.along[0] - pole || at > l.along[1] + pole, "{what}: a lamp stands at {at:.2}");
                }
            }
            for o in &lying[n + 1..] {
                let clear = o.along[0] > l.along[1] + 0.2 || o.along[1] < l.along[0] - 0.2 || o.across[0] > l.across[1] || o.across[1] < l.across[0];
                assert!(clear, "{what}: row {} stands in it", o.row + 1);
            }
            looked += 1;
        }
    }
    assert!(looked >= 12, "{looked} looked at");
}

/// NOTHING STANDS IN ANYBODY'S WAY ON A STREET BETWEEN HOMES. Each is in the grass beside the lane, clear of the thickest hedge; out of
/// every home's berth and gate on its side; clear of the lamps; and no two stand in one another.
#[test]
fn street_things_leave_a_street_free() {
    let (plan, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    let (grid, rules, things, home) = (&plan.rings[0].grid, &data.rules, shipped(), catalog());
    let lamps = StreetLamps::load(&data_dir()).expect("street_lamps.ron");
    let (cell, path) = (rules.grid.cell_around_m, rules.grid.path_min_m);
    let hedge = Finishes::load(&data_dir()).expect("data/homes/finishes.ron").fence_shapes.iter().map(|s| f64::from(s.thick_m)).fold(0.0, f64::max) / 2.0;
    let lying = lying(&things, &home, Way::Street);
    for (n, l) in lying.iter().enumerate() {
        let what = format!("row {} on a street, {:?} m along and {:?} m across", l.row + 1, l.along, l.across);
        let fore = l.across[0] < path / 2.0;
        let (from, to) = if fore { (hedge, 1.0) } else { (path - 1.0, path - hedge) };
        assert!(l.across[0] > from + 0.05 && l.across[1] < to, "{what}: the grass is {from:.2} to {to:.2}");
        assert!(l.along[0] > 0.3 && l.along[1] < 4.0 * cell - 0.3, "{what}: in the mouth of an avenue");
        let (a, b) = (l.along[0] % cell, l.along[1] % cell);
        assert!(a < b, "{what}: across two homes' line, where the floor bends");
        for &(c, d) in &rules.structure.roof_column_clear_m {
            // The homes at the fore side of a street are turned over.
            let (c, d) = if fore { (cell - d, cell - c) } else { (c, d) };
            assert!(b <= c || a >= d, "{what}: in a home's berth or on its gate's walk ({c} to {d})");
        }
        let pole = f64::from(lamps.post.pole_m) / 2.0 + 0.1;
        for r in lamps.streets.iter().filter(|r| (r.across_m < path / 2.0) == fore) {
            for k in 0..r.count {
                // A town's avenue is wider than the others, and the lamps of its block are spread over that.
                let at = r.first_m + f64::from(k) * grid.block_pitch_m / f64::from(r.count);
                assert!(at < l.along[0] - pole || at > l.along[1] + pole, "{what}: a lamp stands at {at:.2}");
            }
        }
        for o in lying[n + 1..].iter().filter(|o| (o.across[0] < path / 2.0) == fore) {
            assert!(o.along[0] > l.along[1] + 0.2 || o.along[1] < l.along[0] - 0.2, "{what}: row {} stands in it", o.row + 1);
        }
    }
    assert!(lying.len() >= 6, "{} looked at", lying.len());
}

/// THE ONES NEAR SOMEBODY ARE THE SAME FROM WHEREVER THEY LOOK, and on every ring: each stands on the ground there, none in a town's
/// place, and none by the street in front of anything but a home.
#[test]
fn street_things_near_are_the_same_from_everywhere() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let (floor, things) = (ship.floor.expect("the ship has its floor"), shipped());
    let map = ship.rings.first().expect("the first ring's map");
    let near = |p: Vec3, reach: f32| {
        let mut out = Vec::new();
        things.near(&floor, map, p, reach, |s| out.push(s));
        out
    };
    // On Main Street before the town hall, at home number 1's gate, and on the far side of the ring.
    let round = floor.round_m() as f32;
    for (at, least) in [(Vec3::new(20.0, 0.0, -5.0), 15), (Vec3::new(-3.0, 0.0, 31.0), 8), (Vec3::new(20.0, 0.0, round / 2.0), 8)] {
        let here = near(at, 90.0);
        assert!(here.len() >= least, "{} things within 90 m of {at}", here.len());
        let beside = near(at + Vec3::new(21.0, 0.0, 17.0), 130.0);
        for s in &here {
            let (x, z) = (f64::from(s.foot.x), f64::from(s.foot.z));
            assert!(beside.contains(s), "{s:?} is gone from 27 m further on");
            assert!((f64::from(s.foot.y) - floor.ground_y(x, z).expect("ground")).abs() < 0.001, "{s:?} is not on the ground");
            let inside = ship.zones.iter().filter(|z| z.purpose != STREET_PURPOSE && z.origin.1 > -1.0).find(|b| {
                let (x0, z0) = (b.origin.0, b.origin.2);
                s.foot.x > x0 && s.foot.x < x0 + b.body.width && s.foot.z > z0 && s.foot.z < z0 + b.body.depth
            });
            assert!(inside.is_none(), "{s:?} stands in {}", inside.map_or("", |z| &z.id));
        }
        let most = here.iter().map(|s| Vec3::new(s.foot.x - at.x, 0.0, s.foot.z - at.z).length()).fold(0.0, f32::max);
        assert!(most <= 90.01 && near(at, 5.0).len() < here.len(), "the farthest is {most} m off");
    }
    // Round the ring and back to the same place they are the same ones, a whole turn on.
    let (a, b) = (near(Vec3::new(20.0, 0.0, 30.0), 60.0), near(Vec3::new(20.0, 0.0, 30.0 + round), 60.0));
    assert_eq!(a.iter().map(|s| (s.row, (s.foot.x * 10.0).round() as i64)).collect::<Vec<_>>(), b.iter().map(|s| (s.row, (s.foot.x * 10.0).round() as i64)).collect::<Vec<_>>());
    // And none past the ring's ends.
    let Plate { z, .. } = floor.plate(0);
    assert!(near(Vec3::new(floor.ends_x[1] as f32 + 95.0, 0.0, z[0] as f32), 90.0).is_empty());
}

/// SOMEBODY CAN SIT DOWN ON A STREET'S BENCH: it stands as a machine of the catalog, with its back to the road and its seats.
#[test]
fn street_things_bench_has_its_seats() {
    let (things, home) = (shipped(), catalog());
    let bench = things.rows.iter().position(|r| r.machine == "street_bench").expect("a bench");
    let s = Stand { row: bench, foot: Vec3::new(19.3, 0.04, -9.07), faces: 180.0 };
    let p = placed(&home, "street_bench", &s).expect("the catalog has it");
    assert_eq!((p.placed.pos, p.placed.rotation), ((19.3, 0.04, -9.07), 180.0));
    assert!(p.placed.model.is_some() && home.catalog["street_bench"].anchors.len() == 3, "{:?}", p.placed.model);
    assert!(placed(&home, "no such thing", &s).is_none());
}
