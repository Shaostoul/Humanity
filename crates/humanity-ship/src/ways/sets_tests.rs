//! The checks on what fills the halls (sets.rs), on the shipped files and the shipped ship.

use super::*;
use crate::crowd_nav::Footprint;
use crate::machines::MachineHome;
use crate::street_things::{placed, Stand};

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (Things, Sets) {
    let things = Things::load(&data_dir()).expect("things.ron reads");
    let sets = Sets::load(&data_dir(), &things).unwrap_or_else(|e| panic!("{e}"));
    (things, sets)
}

/// What one of them fills, told from the set's corner: what it is, and its box.
type Fills = (String, Vec3, Vec3);

fn filled(set: &Set, things: &Things, home: &MachineHome) -> Vec<Fills> {
    let machines = set.machines().map(|(id, foot, faces)| {
        let shown = placed(home, id, &Stand { row: 0, foot, faces }).unwrap_or_else(|| panic!("the set '{}' has a '{id}', which is no row of catalog.ron", set.id));
        let f = Footprint::of_placed(&shown.placed);
        let (x0, z0, x1, z1) = f.bounds();
        (id.to_string(), Vec3::new(x0, f.y0, z0), Vec3::new(x1, f.y1, z1))
    });
    let things = set.things().into_iter().filter_map(|(id, at, turned)| {
        let (lo, hi) = solid(things.of(id)?, at, turned)?;
        Some((id.to_string(), lo, hi))
    });
    machines.chain(things).collect()
}

/// EVERY SET LEAVES ITS WAYS FREE: the walk along the fore wall, the road, the way across from the town's tram stop and the one to the
/// yards' doors, and the loader's way through the middle; and all of it is in the hall, which is 55 m each way.
#[test]
fn hall_sets_leave_their_ways_free() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    let mut looked = 0;
    for set in &sets.sets {
        for (id, lo, hi) in filled(set, &things, &home).iter().filter(|f| f.2.y > IN_THE_WAY_M.0 && f.1.y < IN_THE_WAY_M.1) {
            let what = format!("'{}': the {id} from {lo} to {hi}", set.id);
            assert!(lo.x > 3.5 && hi.x < 46.6, "{what} stands on the walk along the wall or on the road");
            assert!(lo.z > 8.7 && hi.z < 50.3, "{what} stands in a way across the hall");
            assert!(hi.x < 22.6 || lo.x > 27.4, "{what} stands in the loader's way");
            looked += 1;
        }
    }
    assert!(looked > 200, "{looked} looked at");
}

/// NO TWO OF THEM STAND IN ONE ANOTHER. What holds others is left out of it: shelves and what is on them, a table and what is mended on it.
#[test]
fn hall_sets_stand_clear_of_one_another() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    for set in &sets.sets {
        let all: Vec<Fills> = filled(set, &things, &home).into_iter().filter(|f| f.0 != "pallet_racks").collect();
        for (n, a) in all.iter().enumerate() {
            for b in &all[n + 1..] {
                // A finger's width is none: what stands on a bench touches it.
                let deep = (a.2.min(b.2) - a.1.max(b.1)).min_element();
                assert!(deep < 0.02, "'{}': the {} at {} and the {} at {} are {deep:.2} m in one another", set.id, a.0, a.1, b.0, b.1);
            }
        }
        // And every pallet that is up stands on a shelf.
        for (id, at, _) in set.things().into_iter().filter(|(id, at, _)| id.starts_with("pallet_") && *id != "pallet_racks" && at.y > 1.0) {
            // (Shelves turned a quarter run round the ring.)
            let held = set.things().into_iter().filter(|t| t.0 == "pallet_racks").any(|(_, r, turned)| {
                let (along, across) = if turned % 2 == 0 { (at.x - r.x, at.z - r.z) } else { (at.z - r.z, at.x - r.x) };
                along.abs() < 8.0 && across.abs() < 0.01
            });
            assert!(held && [1.75, 3.5].iter().any(|y| (at.y - y).abs() < 0.001), "the {id} at {at} hangs in the air");
        }
    }
}

/// IT STANDS WHERE NOBODY'S HOME HAS ITS BERTH, and is found from its own floor alone.
#[test]
fn hall_sets_stand_under_no_home() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    let ship = crate::ring_plots::world_ship(&data_dir()).expect("the world ship reads");
    let low = ship.lowest.clone().expect("its lowest floor");
    assert!(!sets.stand.is_empty(), "nothing stands anywhere");
    for s in &sets.stand {
        let col = low.floor.cell_col(s.plate).expect("a cell, no avenue");
        // Hall n lies between the rows 2n - 3 and 2n - 2 of cells, counted from 0.
        let beside = [2 * s.hall - 3, 2 * s.hall - 2];
        // The fore cell's craft stands this side of the middle, and the aft cell's beyond it (data/ways/halls.ron).
        let all = filled(sets.of(&s.set).expect("its set"), &things, &home);
        for (row, on) in [(beside[0], all.iter().find(|f| f.1.x < 23.0)), (beside[1], all.iter().find(|f| f.2.x > 24.5))] {
            assert!(on.is_none() || !low.is_home(row, col), "{s:?}: its {} stands on the berth of a home", on.map_or("", |f| &f.0));
        }
        let hall = low.halls[s.hall - 1];
        let mid = Vec3::new((hall[0] + hall[1]) as f32 * 0.5, low.y as f32, low.floor.plate(s.plate).middle() as f32);
        assert_eq!(sets.near(&low, mid, 10.0).count(), 1);
        // (Between its hall and the next one, and the next may be filled too.)
        assert_eq!(sets.near(&low, mid + Vec3::X * 37.0, 5.0).count(), 0);
    }
}

/// A WRONG ROW IS NAMED, and a thing turned a quarter looks where a machine turned as far does.
#[test]
fn hall_sets_wrong_rows_are_named() {
    let (things, _) = shipped();
    let set = |row: &str| format!("(sets: [(id: \"a\", rows: [{row}])], stand: [(set: \"a\", hall: 1, plate: 1)])");
    Sets::from_ron(&set("(is: Thing(\"cup\"), at: [(1.0, 0.0, 1.0)], faces: 90.0)"), &things).expect("a good row");
    for (row, says) in [
        ("(is: Thing(\"no such thing\"), at: [(1.0, 0.0, 1.0)])", "no such thing"),
        ("(is: Thing(\"cup\"), at: [(1.0, 0.0, 1.0)], faces: 45.0)", "by quarters"),
        ("(is: Lot([], 0.5), at: [(1.0, 0.0, 1.0)])", "a Lot needs"),
        ("(is: Thing(\"cup\"), at: [(1.0, 0.0, 1.0)], again: [(50, 1.0, 0.0, 0.0), (50, 0.0, 0.0, 1.0)])", "more than 2,000"),
    ] {
        let why = Sets::from_ron(&set(row), &things).expect_err("a wrong row");
        assert!(why.contains("the set 'a'") && why.contains(says), "{why}");
    }
    let (lo, hi) = super::super::things::turn(Vec3::new(-0.1, 0.0, 1.0), Vec3::new(0.1, 1.0, 2.0), 1);
    assert_eq!((lo, hi), (Vec3::new(1.0, 0.0, -0.1), Vec3::new(2.0, 1.0, 0.1)));
    let turned = glam::Quat::from_rotation_y(90.0_f32.to_radians()) * Vec3::new(0.0, 0.5, 1.5);
    assert!(turned.cmpge(lo - 0.001).all() && turned.cmple(hi + 0.001).all(), "{turned}");
}
