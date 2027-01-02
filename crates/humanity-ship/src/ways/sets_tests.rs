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

/// Which place of the homes the set is dealt to.
fn homes_place<'a>(sets: &'a Sets, set: &Set) -> Option<&'a Place> {
    sets.homes.iter().find(|p| p.deal.iter().any(|d| d.0 == set.id))
}

/// WHAT STANDS ON THE HOMES' PLACES STAYS ON THEM: on a berth off the strip people walk along the wall; the line round every home's berth is
/// where its set stands, in the first hall, in any, and in the last, which is the others turned half round; each pod wears its dress; and
/// every set is dealt as often as the file says.
#[test]
fn hall_sets_keep_to_the_homes_places() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    for set in &sets.sets {
        let Some(place) = homes_place(&sets, set) else { continue };
        let (wide, long) = place.size_m;
        let from = if place.id == "berth" { Vec3::new(2.1, 0.0, 0.2) } else { Vec3::ZERO };
        for (id, lo, hi) in filled(set, &things, &home) {
            assert!(lo.x > from.x && hi.x < wide - from.z && lo.z > from.z && hi.z < long - from.z, "'{}': the {id} from {lo} to {hi} stands over the edge", set.id);
        }
    }
    let berth = sets.homes.iter().find(|p| p.id == "berth").expect("a berth");
    let (wide, long) = berth.size_m;
    let halls = Halls::load(&data_dir()).expect("halls.ron");
    let ship = crate::ring_plots::world_ship(&data_dir()).expect("the world ship reads");
    // (With a home in every cell: the shipped ring has none beside its first hall and its last.)
    let low = ship.lowest.as_deref().cloned().expect("its lowest floor").all_homes();
    let (yellow, paint) = halls.goes_in("yellow");
    let (mut berths, mut dealt) = (0, std::collections::BTreeMap::new());
    for hall in [0, 1, 17, low.halls.len() - 1] {
        // (Plate 7 is the sixth home's from Main Street, past the first avenue.)
        for plate in [7, 8] {
            let Under::Cell(col) = low.under(plate) else { panic!("plate {plate} is no cell") };
            let block = halls::block_of(&low, plate);
            let key = halls.key(&low, halls::Space::Hall(hall), block, |_, _| false);
            let origin = halls::origin(&low, halls::Space::Hall(hall), block).as_vec3();
            let shape = halls.shapes(&low, halls::Space::Hall(hall), block, &key);
            let lines: Vec<Vec3> = shape[&yellow].0.iter().filter(|v| Some(v.uv) == paint).map(|v| Vec3::from(v.position) + origin).collect();
            // (The block's shapes are as its middle plate sees them, and a plate beside that one leans, the ring being round.)
            let pose = low.floor.seen_from(halls::middle(&low, block), plate);
            for row in halls::homes_beside(&low, hall).into_iter().flatten().filter(|r| low.is_home(*r, col)) {
                let set = &sets.sets[0];
                let here = berth.here(&low, set, hall, plate, (row, col));
                let (a, b) = here.of((Vec3::ZERO, Vec3::new(wide, 0.0, long)));
                for (x, z) in [(a.x, a.z), (b.x, a.z), (a.x, b.z), (b.x, b.z)] {
                    let corner = pose.point(glam::DVec3::new(f64::from(x), low.y, f64::from(z))).as_vec3();
                    assert!(lines.iter().any(|l| l.distance(corner) < 0.05), "hall {} plate {plate}: no yellow corner at {x}, {z}", hall + 1);
                }
                berths += 1;
            }
        }
    }
    assert_eq!(berths, 12, "one a plate in each of the end halls, two in the others");
    for place in &sets.homes {
        dealt.clear();
        for row in 0..70 {
            for col in 0..60 {
                *dealt.entry(place.dealt(row, col).unwrap_or_default()).or_insert(0) += 1;
            }
        }
        let all: u32 = place.deal.iter().map(|d| d.1).sum();
        for (id, share) in &place.deal {
            let (got, wants) = (f64::from(*dealt.get(id.as_str()).unwrap_or(&0)), 4200.0 * f64::from(*share) / f64::from(all));
            assert!((got / wants - 1.0).abs() < 0.25, "'{id}' is dealt {got} times of 4,200 and not about {wants:.0}");
        }
    }
    // The ribs on a pod's refuge lie on its walls, on the fore side of a strip and on the aft one, and the yard ends before the pod.
    let (pod, yard) = (sets.homes.iter().find(|p| p.id == "pod").expect("a pod"), sets.homes.iter().find(|p| p.id == "yard").expect("a yard"));
    let set = sets.of("pod_dress").expect("its dress");
    let ribs = things.of("pod_dress").expect("as a thing").blocks.iter().filter(|b| b.y == (0.0, 3.0)).flat_map(|b| b.boxes());
    let ribs: Vec<(Vec3, Vec3)> = ribs.collect();
    assert!(ribs.len() > 12, "{} ribs", ribs.len());
    let mut pods = 0;
    for (row, plate, corner) in low.pods_near(Vec3::new(low.strips[5][0] as f32, low.y as f32, low.floor.plate(7).z[0] as f32), 60.0) {
        let Under::Cell(col) = low.under(plate) else { continue };
        let cell = (low.cell_m().0 as f32, low.cell_m().1 as f32);
        let [room, refuge] = [low.pod.room, low.pod.refuge].map(|b| if row % 2 == 1 { low.pod.turned(cell, b) } else { b }).map(|(a, b)| (corner + a, corner + b));
        let here = pod.here(&low, set, row / 2, plate, (row, col));
        for (a, b) in ribs.iter().map(|b| here.of(*b)) {
            let out = (refuge.0 - b).max(a - refuge.1).with_y(f32::MIN).max_element();
            assert!(out.abs() < 0.02 && b.y < refuge.1.y + 0.1, "row {row}: the rib from {a} to {b} is {out:.2} m off the refuge from {} to {}", refuge.0, refuge.1);
        }
        let (a, b) = yard.here(&low, set, row / 2, plate, (row, col)).of((Vec3::ZERO, Vec3::new(yard.size_m.0, 0.0, yard.size_m.1)));
        assert!((room.0 - b).max(a - room.1).with_y(0.0).max_element() > 0.3, "row {row}: the yard from {a} to {b} reaches the pod from {} to {}", room.0, room.1);
        pods += 1;
    }
    assert!(pods >= 2, "{pods} pods looked at");
}

/// EVERY SET LEAVES ITS WAYS FREE: the walk along the fore wall, the road, the way across from the town's tram stop and the one to the
/// yards' doors, and the loader's way through the middle; and all of it is in the hall, which is 55 m each way.
#[test]
fn hall_sets_leave_their_ways_free() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    let mut looked = 0;
    for set in sets.sets.iter().filter(|s| homes_place(&sets, s).is_none()) {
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

/// NO TWO OF THEM STAND IN ONE ANOTHER. What holds others is left out of it: shelves and what is on them, a frame and the mech in it, a table and what is mended on it.
#[test]
fn hall_sets_stand_clear_of_one_another() {
    let (things, sets) = shipped();
    let home = MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    for set in &sets.sets {
        let all: Vec<Fills> = filled(set, &things, &home).into_iter().filter(|f| f.0 != "pallet_racks" && f.0 != "mech_frame").collect();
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
        let near = |p: Vec3, reach: f32| sets.near(&low, p, reach).filter(|h| h.home.is_none()).count();
        assert_eq!(near(mid, 10.0), 1);
        // (Between its hall and the next one, and the next may be filled too.)
        assert_eq!(near(mid + Vec3::X * 37.0, 5.0), 0);
    }
}

/// A WRONG ROW IS NAMED, and a thing turned a quarter looks where a machine turned as far does.
#[test]
fn hall_sets_wrong_rows_are_named() {
    let (things, _) = shipped();
    let set = |row: &str| format!("(sets: [(id: \"a\", rows: [{row}])], stand: [(set: \"a\", hall: 1, plate: 1)], homes: [])");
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
