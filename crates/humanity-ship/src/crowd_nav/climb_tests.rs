//! Tests of the ways from one storey to another (climb.rs) and of the floors round them (floor.rs).

use super::*;
use crate::crowd_nav::floor::{floor_rects, floor_rects_near};
use crate::crowd_nav::{FloorRect, BODY_RADIUS_M};
use crate::ship_structure::HomeDesign;

/// 3 m up along z over 5 m, 1.4 m wide, 17 steps.
fn flight() -> Climb {
    Climb { low: Vec3::new(1.0, 10.0, 2.0), high: Vec3::new(1.0, 13.0, 7.0), half_width: 0.7, step_m: 3.0 / 17.0 }
}

fn wall(a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) -> WallSegment {
    WallSegment { y0, y1, ..WallSegment::at_every_height(a, b, 0.05) }
}

/// WHERE FEET ARE ON A FLIGHT: on the floor before it and past it, on its slope between, and nowhere on it for whoever stands beside
/// it, under it or a storey over it.
///
/// RED 2026-12-23 with each of: feet are under the steps; it is stood on from beside it; it is stood on from under it.
#[test]
fn feet_on_a_flight_are_on_its_slope() {
    let k = flight();
    assert!((k.run() - 5.0).abs() < 1e-4 && k.along().distance(Vec2::Y) < 1e-4);
    assert_eq!((k.end(false, 0.3), k.end(true, 0.3)), (Vec3::new(1.0, 10.0, 1.6), Vec3::new(1.0, 13.0, 7.4)));
    let mut last = k.feet_at(-0.1).y;
    for i in 0..=51 {
        let p = k.feet_at(0.1 * i as f32);
        assert!(p.y >= last && p.y - last < 0.2, "from {last} to {p:?}");
        last = p.y;
        if (1..50).contains(&i) {
            assert!(k.place_of(p).is_some_and(|s| (s - 0.1 * i as f32).abs() < 1e-3), "{p:?}");
        }
    }
    let middle = k.feet_at(2.5);
    for (off, on) in [(Vec3::X * 0.9, true), (Vec3::X * 1.1, false), (Vec3::Y * 0.5, true), (Vec3::Y * 1.0, false), (Vec3::Y * -1.0, false), (Vec3::Z * 3.0, false)] {
        assert_eq!(k.place_of(middle + off).is_some(), on, "{off:?} off its middle");
    }
}

/// WHAT STANDS ON A FLIGHT OR RIGHT BEFORE IT SHUTS IT, for as wide a body as it is in the way of; what stands beside it, or on another
/// storey, does not.
///
/// RED 2026-12-23 with each of: nothing stands in the way; a lamp over it shuts it; a wall across it is walked through; a wall
/// is slipped through where two pieces meet; only the flight itself is looked at; the wall of another storey shuts it.
#[test]
fn a_flight_is_shut_by_what_stands_on_it() {
    let k = flight();
    let open = |walls: &[WallSegment], things: &[Footprint]| k.open(0.3, walls, things);
    let crate_at = |x: f32, z: f32, y0: f32| Footprint { centre: (x, z), half: (0.2, 0.2), yaw: 0.0, y0, y1: y0 + 1.0 };
    assert!(open(&[], &[]));
    for (x, z, y0, is) in [(1.0, 4.5, 11.4, false), (1.6, 4.5, 11.4, true), (1.0, 4.5, 14.0, true), (1.0, 1.7, 10.0, false), (1.0, 0.8, 10.0, true), (1.0, 7.4, 13.0, false), (1.0, 7.4, 10.0, true)] {
        assert_eq!(open(&[], &[crate_at(x, z, y0)]), is, "a crate at ({x}, {z}), {y0} m up");
    }
    assert!(k.open(0.3, &[], &[crate_at(1.55, 4.5, 11.4)]) && !k.open(0.6, &[], &[crate_at(1.55, 4.5, 11.4)]), "a wide one does not get past it");
    for (z, y0, y1, is) in [(4.5, 10.0, 13.0, false), (1.8, 10.0, 12.0, false), (7.2, 13.0, 15.0, false), (7.2, 10.0, 12.9, true), (1.8, 13.0, 15.0, true)] {
        assert_eq!(open(&[wall((0.3, z), (1.7, z), y0, y1)], &[]), is, "a wall across it at z {z}, {y0} to {y1} m up");
    }
    assert!(open(&[wall((0.2, 1.0), (0.2, 8.0), 10.0, 16.0)], &[]), "a wall along it");
}

/// A FLOOR WITH A HOLE IN IT is what is left round the hole, all of it, once.
///
/// RED 2026-12-23 with each of: a hole leaves nothing; the hole is still floor.
#[test]
fn a_floor_is_what_is_left_round_a_hole() {
    let floor = FloorRect { min: (0.0, 0.0), max: (10.0, 6.0) };
    let area = |r: &[FloorRect]| r.iter().map(|r| (r.max.0 - r.min.0) * (r.max.1 - r.min.1)).sum::<f32>();
    for (min, max, gone) in [((3.0, 2.0), (5.0, 3.0), 2.0), ((-1.0, -1.0), (2.0, 7.0), 12.0), ((8.0, 4.0), (12.0, 9.0), 4.0), ((11.0, 0.0), (12.0, 6.0), 0.0), ((0.0, 0.0), (10.0, 6.0), 60.0)] {
        let left = floor.without(&FloorRect { min, max });
        assert!((area(&left) - (60.0 - gone)).abs() < 1e-3, "{min:?} to {max:?}: {left:?}");
        let (x, z) = ((min.0 + max.0) * 0.5, (min.1 + max.1) * 0.5);
        assert!(!left.iter().any(|r| r.contains(x, z)), "{left:?}");
    }
}

/// EVERY STAIR ABOARD JOINS TWO FLOORS, as the ship ships, with the house that has two storeys on it: a person can step onto it at
/// both its ends, nothing stands on it, and the floor it comes up through is open over it. Asked for only what is near a place, the floors
/// are the same there.
///
/// RED 2026-12-23 with each of: the floor over the stairs is shut; a landing is no floor; near is everywhere; the stairs next
/// door open nothing; anybody climbs anything.
#[test]
fn every_stair_aboard_joins_two_floors() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let house = HomeDesign::built_in("homestead_tower").expect("the house with two storeys");
    let ship = ShipStructure::load_ship_file(&data).and_then(|s| s.assemble(house, "p1")).expect("the ship with that house on it");
    let walls = crate::wall_collision::ship_wall_segments(&ship);
    let all = ship_climbs(&ship, |_| true);
    assert!(all.len() >= 7, "six flights to a station and the house's own: {}", all.len());
    let on = |floors: &[FloorRect], p: Vec3| floors.iter().any(|f| f.contains(p.x, p.z));
    for k in &all {
        assert!(k.open(BODY_RADIUS_M, &walls, &[]), "something stands on {k:?}");
        for up in [false, true] {
            let end = k.end(up, BODY_RADIUS_M);
            let floors = floor_rects(&ship, end.y);
            assert!(on(&floors, end), "no floor at {end:?}, where {k:?} ends");
            assert!(!up || !on(&floors, k.feet_at(k.run() - 0.5)), "the floor over the head of {k:?} is not open");
            let here = floor_rects_near(&ship, end.y, |a, b| a.0 <= end.x + 6.0 && b.0 >= end.x - 6.0 && a.1 <= end.z + 6.0 && b.1 >= end.z - 6.0);
            for i in 0..169 {
                let p = end + Vec3::new((i % 13) as f32 - 6.0, 0.0, (i / 13) as f32 - 6.0) * 0.97;
                assert_eq!(on(&here, p), on(&floors, p), "at {p:?}, round {end:?}");
            }
            assert!(floor_rects_near(&ship, end.y, |_, _| false).is_empty());
        }
        assert!(k.takes(BODY_RADIUS_M, 0.2) && !k.takes(BODY_RADIUS_M, 0.15), "a step of {:.3} m", k.step_m);
    }
}
