//! What stands on the lowest floor: that the shipped file fits it, that its pieces close, and what they cost.

use std::collections::BTreeSet;

use glam::Vec3;

use super::*;
use crate::ring_plots::world_ship;
use crate::ship_looks::ShipLooks;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (std::sync::Arc<Lowest>, Halls) {
    let ship = world_ship(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    (ship.lowest.clone().expect("the world ship has a lowest floor"), Halls::load(&data_dir()).unwrap_or_else(|e| panic!("{e}")))
}

/// THE SHIPPED FILE FITS THE SHIP: every look it names is in looks.ron, its floor ends where the road begins, and its lamps
/// give the floor what a good vehicle hall has.
#[test]
fn halls_the_shipped_file_fits() {
    let (low, halls) = shipped();
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    for m in &halls.made_of {
        if let Made::Look(l) = &m.is {
            assert!(looks.looks.iter().any(|r| r.material == *l), "'{}' is made in '{l}', which looks.ron has not", m.id);
        }
    }
    for b in low.road.across.iter().chain(&low.lane.across) {
        assert!(halls.made_of.iter().any(|m| m.is == Made::Look(b.look.clone())), "the roads are laid in '{}', which halls.ron has not", b.look);
    }
    let floor = halls.parts.iter().find(|p| p.of == "floor" && p.on.contains(&On::Hall)).expect("a hall has a floor");
    assert_eq!(floor.x.1, Across::Aft(low.road.wide_m() as f32), "the floor ends at the road");
    let lux = halls.lux(&low);
    assert!((75.0..150.0).contains(&lux), "{lux} lux in the halls");
}

/// THE DECK DOES NOT HIDE THE HALLS' CEILING (BUG-NEW): its plate lies over the ceiling, and the walls reach up to it. The deck was drawn
/// down to the girders' feet, so the halls had a flat dark slab over them in place of their girders, ribs and ducts.
#[test]
fn halls_the_ceiling_is_under_the_decks_plate() {
    let (low, halls) = shipped();
    let (plan, ..) = crate::ring_plots::world_plan(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    // How high over the halls' floor the plate is, on the plane, whose y 0 is LEVEL_M over the grass.
    let plate = plan
        .parts
        .iter()
        .filter(|p| p.role == "deck")
        .map(|p| match p.shape {
            crate::ship_gen::Shape::Ring { r_out, .. } => (low.floor.radius_m - r_out - crate::ship_gen::LEVEL_M - low.y) as f32,
            _ => panic!("the deck is a ring"),
        })
        .fold(f32::MAX, f32::min);
    let ceilings: Vec<&Part> = halls.parts.iter().filter(|p| p.of == "ceiling").collect();
    assert!(!ceilings.is_empty(), "the halls have a ceiling");
    for p in ceilings {
        assert!(p.y.0 < plate - 0.02 && p.y.1 > plate, "a ceiling {:?} over the floor, and the deck's plate at {plate}", p.y);
    }
    assert!(halls.wall.top_m > plate, "the walls reach the plate: {} and {plate}", halls.wall.top_m);
}

/// WHAT IS WRONG IN THE FILE IS SAID BY NAME.
#[test]
fn halls_that_do_not_fit_are_refused_by_name() {
    let text = std::fs::read_to_string(data_dir().join(HALLS_FILE)).expect("halls.ron");
    for (from, to, says) in [
        ("(of: \"ceiling\", on", "(of: \"cieling\", on", "cieling"),
        ("y: (14.1, 14.3)", "y: (14.3, 14.1)", "ends under where it begins"),
        ("z: At(0.9, 50.4)", "z: At(50.4, 0.9)", "no length round the ring"),
        ("lumens: 20000.0),\n        (of: \"dark\"", "lumens: 20000.0),\n        (of: \"dark\", lumens: 5.0", "is no Lamp"),
    ] {
        assert!(text.contains(from), "the file has changed: {from}");
        let e = Halls::from_ron(&text.replacen(from, to, 1)).expect_err(says);
        assert!(e.contains(says), "{e}");
    }
}

/// A DOZEN OR TWO PIECES ARE THE WHOLE FLOOR round the middle of the ring, each within its budget; and the whole ring has no more than a few
/// hundred, since most of it is alike.
#[test]
fn halls_most_pieces_are_alike_and_each_is_small() {
    let (low, halls) = shipped();
    let blocks = low.floor.plates() / low.floor.per();
    let mut keys = BTreeSet::new();
    for h in 0..low.halls.len() {
        keys.extend((0..blocks).map(|b| halls.key(&low, Space::Hall(h), b, |_, _| false)));
    }
    let of_halls = keys.len();
    for s in 0..low.strips.len() {
        keys.extend((0..blocks).map(|b| halls.key(&low, Space::Strip(s), b, |_, _| false)));
    }
    println!("{of_halls} kinds of hall and {} of strip, of {} pieces", keys.len() - of_halls, blocks as usize * (low.halls.len() + low.strips.len()));
    for space in [Space::Hall(16), Space::Strip(16), Space::Hall(18), Space::Hall(36)] {
        for block in [0, 1] {
            let key = halls.key(&low, space, block, |_, _| false);
            let shapes = halls.shapes(&low, space, block, &key);
            let (corners, triangles) = shapes.values().fold((0, 0), |n, (v, i)| (n.0 + v.len(), n.1 + i.len() / 3));
            println!("{space:?} block {block}: {} meshes, {corners} corners, {triangles} triangles", shapes.len());
            assert!(shapes.len() <= 8 && corners < 60_000, "{space:?}: {} meshes, {corners} corners", shapes.len());
            assert!(shapes.values().all(|(v, i)| i.iter().all(|k| (*k as usize) < v.len())));
        }
    }
    assert!(keys.len() < 700, "{} kinds of piece", keys.len());
}

/// WHAT RUNS ALONG A WALL STOPS AT ITS DOORS, by their jambs, and what is over a door goes on. At every tram stop the door is one of those.
///
/// Seen 2027-01-01 in the game: the painted band and the kerb went across the door of the town's stop.
#[test]
fn halls_a_band_on_a_wall_stops_at_a_door() {
    let door = [[4800, 7200, 0, 2500]];
    let near = |a: Vec<(f32, f32)>, b: &[(f32, f32)]| a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1e-3 && (p.1 - q.1).abs() < 1e-3);
    assert!(near(past_doors((5.0, 50.1), (0.0, 1.15), &door, 0.3), &[(7.5, 50.1)]));
    assert!(near(past_doors((0.0, 50.1), (0.0, 0.18), &door, 0.3), &[(0.0, 4.5), (7.5, 50.1)]));
    assert!(near(past_doors((0.0, 50.1), (12.1, 12.4), &door, 0.3), &[(0.0, 50.1)]));
    let (low, halls) = shipped();
    for t in &low.through {
        let hall = if t.side == Side::Fore { t.strip } else { t.strip + 1 };
        let mid = (t.opening.z[0] + t.opening.z[1]) * 0.5;
        let plate = low.floor.plate_at(mid);
        let block = block_of(&low, plate);
        let key = halls.key(&low, Space::Hall(hall), block, |_, _| false);
        let doors = &key.doors[(plate - plates(&low, block).start) as usize][usize::from(t.side == Side::Fore)];
        let at = ((mid - low.floor.plate(plate).z[0]) * 1000.0) as i64;
        assert!(doors.iter().any(|d| d[0] < at && at < d[1] && d[2] == 0), "the stop at {mid} has no door in hall {hall}: {doors:?}");
    }
}

/// A PIECE ENDS WHERE THE NEXT BEGINS: the floor of a hall's block and the next one's meet at their joint to the millimetre, each
/// seen from its own middle plate.
#[test]
fn halls_floors_meet_at_the_joints() {
    let (low, halls) = shipped();
    let floor_slot = halls.made("floor").expect("a floor");
    let edge = |block: i64, first: bool| {
        let key = halls.key(&low, Space::Hall(16), block, |_, _| false);
        let shapes = halls.shapes(&low, Space::Hall(16), block, &key);
        let at = origin(&low, Space::Hall(16), block);
        // Into the plan's own metres, where every plate lies as it does.
        let pose = low.floor.pose(middle(&low, block));
        let road = halls.made("road").expect("a road");
        let all: Vec<glam::DVec3> = [floor_slot, road].iter().flat_map(|s| shapes[s].0.iter()).filter(|v| v.direction().y > 0.9).map(|v| pose.point(at + Vec3::from(v.position).as_dvec3())).collect();
        let round = |p: &glam::DVec3| p.z.atan2(-p.y);
        let most = all.iter().map(round).fold(if first { f64::MAX } else { f64::MIN }, |a, b| if first { a.min(b) } else { a.max(b) });
        let there: Vec<f64> = all.iter().filter(|p| (round(p) - most).abs() < 1e-7).map(|p| p.y.hypot(p.z)).collect();
        (most, there.iter().sum::<f64>() / there.len() as f64)
    };
    for block in [0, 1, 2] {
        let (end, next) = (edge(block, false), edge(block + 1, true));
        let gap = (end.0 - next.0) * end.1;
        assert!(gap.abs() < 0.02 && (end.1 - next.1).abs() < 0.02, "block {block} ends {gap} m from the next, {} m over it", end.1 - next.1);
    }
}

/// BLOCKS THAT LOOK ALIKE SHARE THEIR SHAPES (BUG-NEW-3), so the shapes made for one have to fit the other: on both sides of Main Street,
/// whose blocks are counted from below zero.
#[test]
fn halls_a_piece_fits_every_block_it_is_used_for() {
    let (low, halls) = shipped();
    for space in [Space::Hall(16), Space::Strip(16), Space::Hall(low.halls.len() - 1)] {
        let mut made: Vec<(Key, i64, Shapes)> = Vec::new();
        let (mut shared, mut across) = (0, 0);
        for block in -12..12 {
            let key = halls.key(&low, space, block, |_, _| false);
            let shapes = halls.shapes(&low, space, block, &key);
            let Some((_, first, was)) = made.iter().find(|(k, ..)| *k == key) else {
                made.push((key, block, shapes));
                continue;
            };
            shared += 1;
            across += usize::from(*first < 0 && block >= 0);
            assert_eq!(was.keys().collect::<Vec<_>>(), shapes.keys().collect::<Vec<_>>());
            for (a, b) in was.values().zip(shapes.values()) {
                assert_eq!(a.0.len(), b.0.len());
                let off = a.0.iter().zip(&b.0).map(|(v, w)| Vec3::from(v.position).distance(Vec3::from(w.position))).fold(0.0, f32::max);
                assert!(off < 0.002, "{space:?}: the shapes of block {first} are {off} m off in block {block}");
            }
        }
        assert!(shared > 0 && across > 0, "{space:?}: {shared} blocks share their shapes, {across} over Main Street");
    }
}

/// THE LAMPS AND THE RAILS NEAR SOMEBODY are the ones the pieces show: a body at the road's edge in home 1's hall has lamps over
/// it and is held by the rail.
#[test]
fn halls_lamps_and_rails_are_where_they_are_drawn() {
    let (low, halls) = shipped();
    let p = Vec3::new(21.0, low.y as f32 + 1.7, 30.0);
    let lamps = halls.lamps_near(&low, p, 20.0);
    assert!(!lamps.is_empty() && lamps.iter().all(|l| (l.a.y - (low.y as f32)) > 2.0 && l.lumens > 0.0), "{lamps:?}");
    // Those behind the fire wall come in by and by as somebody walks up to it, and in the middle of the hall there are none of them.
    let wall = low.strips[low.strip_at(30.0).expect("the strip beside home 1")][0] as f32;
    let behind = |x: f32| halls.lamps_near(&low, Vec3::new(x, p.y, p.z), 26.0).iter().filter(|l| l.a.x > wall).map(|l| l.lumens).fold(0.0, f32::max);
    assert_eq!(behind(wall - 5.0), 0.0, "lamps behind the wall light the hall");
    assert!(behind(wall - 2.0) > 0.0 && behind(wall - 0.5) > behind(wall - 2.0), "{} then {}", behind(wall - 2.0), behind(wall - 0.5));
    let rail = (24.5 - 1.68) as f32;
    let walls = halls.walls_near(&low, p, 6.0, |_, _| false);
    assert!(walls.iter().any(|w| (w.a.0 - rail).abs() < 0.05 && w.a.1 < 30.0 && w.b.1 > 30.0), "no rail at {rail}: {walls:?}");
    // And home 2's closed pod, one cell on, unless somebody else draws it.
    let by_it = Vec3::new(30.0, low.y as f32 + 1.7, 95.0);
    let pods = |drawn: bool| halls.walls_near(&low, by_it, 8.0, |_, _| drawn).len();
    assert!(pods(false) > pods(true), "{} walls with its pod and {} without", pods(false), pods(true));
}

/// YOU WALK OUT OF YOUR POD INTO THE HALL, and out of a tram stop's foot into the hall beside it: nothing invisible stands at a zone's
/// edge there, and beside the doors the walls hold.
#[test]
fn halls_are_walked_into_from_a_pod_and_from_a_tram_stop() {
    use crate::wall_collision::{resolve, ship_wall_segments, EYE_HEIGHT_M, PLAYER_RADIUS};
    use crate::ways::lowest::Side;
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).expect("the ship with home 1");
    let low = ship.lowest.clone().expect("its lowest floor");
    let halls = Halls::load(&data).expect("halls.ron");
    let own = ship_wall_segments(&ship);
    let home = low.floor.plate_at(20.0);
    // A person's feet, a step at a time; the doors of the ship's own rooms stand open.
    let walk = |way: &[(f32, f32)]| -> Vec3 {
        let eye = low.y as f32 + EYE_HEIGHT_M;
        let mut at = Vec3::new(way[0].0, eye, way[0].1);
        for &(x, z) in &way[1..] {
            let to = Vec3::new(x, eye, z);
            for _ in 0..400 {
                let step = (to - at).clamp_length_max(0.1);
                if step.length() < 1e-3 {
                    break;
                }
                let near = |s: &&crate::wall_collision::WallSegment| (s.a.0.min(s.b.0) - at.x < 3.0) && (at.x - s.a.0.max(s.b.0) < 3.0) && (s.a.1.min(s.b.1) - at.z < 3.0) && (at.z - s.a.1.max(s.b.1) < 3.0);
                let walls: Vec<_> = own.iter().filter(near).copied().chain(halls.walls_near(&low, at, 4.0, |row, n| row == 32 && low.floor.nearest(n) == home)).collect();
                at = resolve(at, at + step, PLAYER_RADIUS, &walls, &[]);
            }
        }
        Vec3::new(at.x, 0.0, at.z)
    };
    let door = low.openings(16, Side::Fore, home + 1).first().copied().expect("home 1's yard has its door");
    let z = ((door.z[0] + door.z[1]) * 0.5) as f32;
    let out = walk(&[(32.5, 44.0), (32.5, 48.0), (28.5, z), (19.0, z)]);
    assert!(out.distance(Vec3::new(19.0, 0.0, z)) < 0.05, "from the pod's roller door they come to {out:?}, not into the hall at z {z}");
    let held = walk(&[(28.5, z), (28.5, z + 6.0), (19.0, z + 6.0)]);
    assert!(held.x > 24.0, "beside the yard's door they walk through the fire wall, to {held:?}");
    // The stop under the square.
    let foot = ship.zones.iter().find(|q| q.id == "town-foot").expect("the town's stop").origin_vec();
    let out = walk(&[(foot.x + 3.0, foot.z + 4.0), (foot.x + 13.0, foot.z + 4.0)]);
    assert!((out.x - foot.x - 13.0).abs() < 0.05, "from the stop's foot they come to {out:?}, {} m out", out.x - foot.x);
    let held = walk(&[(foot.x + 7.0, foot.z + 7.0), (foot.x + 13.0, foot.z + 7.0)]);
    assert!(held.x < foot.x + 8.6, "beside the stop's door they walk through its wall, to {held:?}");
}

/// A HALL'S ROAD IS AS HIGH AS ITS SIGNS SAY: nothing of the hall stands on the two lanes or hangs over them lower than that, and nor do the
/// boards with the signs themselves.
#[test]
fn halls_nothing_hangs_over_the_road_lower_than_its_signs_say() {
    let (low, halls) = shipped();
    let signs = signs::Signs::load(&data_dir(), &halls).unwrap_or_else(|e| panic!("{e}"));
    let clear = low.road.clear_m as f32;
    assert!(signs.boards.up_m >= clear, "the boards hang {} m over the road, and say {clear}", signs.boards.up_m);
    let [a, b] = low.halls[low.middle_hall];
    let (wide, long) = ((b - a) as f32, low.cell_m().1 as f32);
    let from = wide - low.road.wide_m() as f32;
    // (The rail between the road and the carts' track stands a hand's breadth into the lane beside it.)
    let lanes = [from, from - 0.15 + low.road.across.iter().filter(|b| b.runs.is_some()).map(|b| b.to_m as f32).fold(0.0, f32::max)];
    let mut looked = 0;
    for p in halls.parts.iter().filter(|p| p.on.iter().any(|on| matches!(on, On::Hall | On::HallLane | On::HallTram))) {
        for (lo, hi) in boxes(p, wide, long).into_iter().filter(|(lo, hi)| lo.x < lanes[1] && hi.x > lanes[0]) {
            assert!(hi.y < 0.02 || lo.y >= clear, "{} from {lo} to {hi} is in the way of what is {clear} m high", p.of);
            looked += 1;
        }
    }
    assert!(looked > 20, "{looked} looked at");
}
