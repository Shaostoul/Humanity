//! The wall between the sides: both directions, along the line, and a shot that starts on it.

use super::*;
use crate::ai::CreatureGround;
use crate::combat::places::{Places, FILE};
use crate::combat::shot::{first_hit, Body, Hit, Met, Shot, PERSON_M};
use humanity_ship::at_home::Homes;
use humanity_ship::ship_structure::ShipStructure;

const REACH: f32 = 400.0;
const SEED: u64 = 7;
const BESIDE_M: f32 = 80.0;

fn shipped() -> Places {
    Places::load(&humanity_core::storage::data_dir()).expect("data/combat/places.ron")
}

fn ship() -> ShipStructure {
    ShipStructure::ship_for_relay(&humanity_core::storage::data_dir()).expect("the shipped ship")
}

fn wall_of(places: &Places, ship: &ShipStructure) -> SideWall {
    SideWall::of(places, ship.floor.expect("the ring's floor"), &ship.rings)
}

fn mid_x(ship: &ShipStructure) -> f32 {
    let floor = ship.floor.expect("the ring's floor");
    ((floor.ends_x[0] + floor.ends_x[1]) / 2.0) as f32
}

fn town_z(ship: &ShipStructure, town: u8) -> f32 {
    let floor = ship.floor.expect("the ring's floor");
    let map = ship.rings.first().expect("ring 1");
    let col = map.squares[(town - 1) as usize].1;
    floor.plate(floor.plate_of(col)).middle() as f32
}

fn wrap_near(z: f32, near: f32, round: f32) -> f32 {
    let mut z = z;
    while z - near > round * 0.5 {
        z -= round;
    }
    while near - z > round * 0.5 {
        z += round;
    }
    z
}

fn wrap_dist(a: f32, b: f32, round: f32) -> f32 {
    let mut d = (a - b).rem_euclid(round);
    if d > round * 0.5 {
        d = round - d;
    }
    d
}

/// The line between two towns, from the wall itself, at the copy nearest those towns.
fn line_between(wall: &SideWall, ship: &ShipStructure, town_a: u8, town_b: u8) -> Line {
    let a = town_z(ship, town_a);
    let b = town_z(ship, town_b);
    let round = wall.round_m;
    let mut d = b - a;
    while d > round * 0.5 {
        d -= round;
    }
    while d < -round * 0.5 {
        d += round;
    }
    let mid = a + d * 0.5;
    let line = wall
        .lines
        .iter()
        .copied()
        .min_by(|l, m| wrap_dist(l.z, mid, round).total_cmp(&wrap_dist(m.z, mid, round)))
        .unwrap_or_else(|| panic!("a line between town {town_a} and town {town_b}: {:?}", wall.lines));
    Line { z: wrap_near(line.z, mid, round), quiet_positive: line.quiet_positive }
}

fn shot<'a>(muzzle: Vec3, dir: Vec3, bodies: &'a [Body], wall: &'a SideWall) -> Shot<'a> {
    Shot {
        muzzle,
        dir,
        seed: SEED,
        spread_deg: 0.0,
        reach_m: REACH,
        bodies,
        targets: &[],
        ground: None,
        wall: Some(wall),
    }
}

fn person_at(x: f32, z: f32) -> Body {
    Body { id: 1, feet: Vec3::new(x, 0.0, z), tall: PERSON_M.0, wide: PERSON_M.1 }
}

fn hit_of(muzzle: Vec3, dir: Vec3, bodies: &[Body], wall: &SideWall) -> Hit {
    first_hit(&shot(muzzle, dir, bodies, wall))
}

/// GUNS TO QUIET, THE 3|4 LINE: a shot from town 4 toward town 3 ends at the line, and a body on the quiet side is not hit.
///
/// RED 2027-01-01 with SideWall::along always missing: the body on the quiet side was hit.
#[test]
fn a_shot_from_the_guns_side_to_the_quiet_side_ends_at_the_line() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let toward_quiet = if line.quiet_positive { Vec3::Z } else { -Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z - toward_quiet.z * BESIDE_M);
    let body_z = line.z + toward_quiet.z * BESIDE_M;
    let bodies = [person_at(x, body_z)];
    let hit = hit_of(muzzle, toward_quiet, &bodies, &wall);
    assert_eq!(hit.met, Met::Side, "the shot ends at the line: {hit:?}");
    assert!((hit.at.z - line.z).abs() < 0.05, "it ends on the line: {hit:?}");
}

/// THE OTHER LINE, 6|7: the same, from town 6 toward town 7.
///
/// RED 2027-01-01 with SideWall::along always missing: the body on the quiet side was hit.
#[test]
fn a_shot_from_town_6_to_town_7_ends_at_the_line() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 7, 6);
    let toward_quiet = if line.quiet_positive { Vec3::Z } else { -Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z - toward_quiet.z * BESIDE_M);
    let bodies = [person_at(x, line.z + toward_quiet.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_quiet, &bodies, &wall);
    assert_eq!(hit.met, Met::Side, "the shot ends at the 6|7 line: {hit:?}");
}

/// QUIET TO GUNS: a shot from town 3 toward town 4 is not stopped; the wall is one way.
///
/// RED 2027-01-01 with the wall stopping both ways: the body on the guns side was not hit.
#[test]
fn a_shot_from_the_quiet_side_to_the_guns_side_passes() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let toward_guns = if line.quiet_positive { -Vec3::Z } else { Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z - toward_guns.z * BESIDE_M);
    let bodies = [person_at(x, line.z + toward_guns.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_guns, &bodies, &wall);
    assert_eq!(hit.met, Met::Body(1), "a shot from the quiet side passes: {hit:?}");
}

/// ALONG THE LINE: a shot that stays on the line is not stopped.
///
/// RED 2027-01-01 with a shot along the line treated as crossing: Met::Side.
#[test]
fn a_shot_along_the_line_is_not_stopped() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let muzzle = Vec3::new(x, 1.4, line.z);
    let bodies = [person_at(x + 40.0, line.z)];
    let hit = hit_of(muzzle, Vec3::X, &bodies, &wall);
    assert_eq!(hit.met, Met::Body(1), "along the line the shot goes on: {hit:?}");
}

/// A SHOT THAT STARTS ON THE LINE, toward the quiet side, ends at once.
///
/// RED 2027-01-01 with SideWall::along always missing: it flew on to the body.
#[test]
fn a_shot_that_starts_on_the_line_toward_the_quiet_side_ends_there() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let toward_quiet = if line.quiet_positive { Vec3::Z } else { -Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z);
    let bodies = [person_at(x, line.z + toward_quiet.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_quiet, &bodies, &wall);
    assert_eq!(hit.met, Met::Side, "starting on the line toward quiet, it ends there: {hit:?}");
    assert!(hit.far < 0.05, "it ends at the start: {hit:?}");
}

/// A SHOT THAT STARTS ON THE LINE, toward the guns side, goes on.
///
/// RED 2027-01-01 with every shot that starts on the line ending there: the body was not hit.
#[test]
fn a_shot_that_starts_on_the_line_toward_the_guns_side_goes_on() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let toward_guns = if line.quiet_positive { -Vec3::Z } else { Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z);
    let bodies = [person_at(x, line.z + toward_guns.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_guns, &bodies, &wall);
    assert_eq!(hit.met, Met::Body(1), "starting on the line toward guns, it goes on: {hit:?}");
}

/// PEOPLE AND TRAMS PASS: the wall is not a wall a body walks into.
///
/// RED 2027-01-01 if the line were put into CreatureGround: between would be true.
#[test]
fn people_and_trams_pass() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let homes = Homes::of(&ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 3, 4);
    let toward_quiet = if line.quiet_positive { 1.0 } else { -1.0 };
    let guns = Vec3::new(x, 0.0, line.z - toward_quiet * BESIDE_M);
    let quiet = Vec3::new(x, 0.0, line.z + toward_quiet * BESIDE_M);
    let ground = CreatureGround::default();
    assert!(!ground.between(guns, quiet), "a person walks through the line");
    assert!(!ground.between(quiet, guns), "and the other way");
    let guns_spot = crate::combat::places::Spot::aboard(&ship, &homes, guns);
    let quiet_spot = crate::combat::places::Spot::aboard(&ship, &homes, quiet);
    assert_eq!((guns_spot.ring, quiet_spot.ring), (1, 1));
    assert_ne!(guns_spot.town, quiet_spot.town, "the two feet stand in different towns");
}

/// THE TOWNS ARE DATA: with only town 5 on the guns side, a shot from town 5 toward town 4 ends at the new line.
///
/// RED 2027-01-01 with the lines written as town 3|4 and 6|7 in code.
#[test]
fn the_lines_follow_the_towns_in_the_file() {
    let text = std::fs::read_to_string(humanity_core::storage::data_dir().join(FILE)).unwrap();
    let edited = text.replace("towns: [4, 5, 6]", "towns: [5]").replace("towns: [7, 8, 1, 2, 3]", "towns: [7, 8, 1, 2, 3, 4, 6]");
    let places = Places::from_ron(edited.as_bytes()).expect("the edited file");
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let x = mid_x(&ship);
    let line = line_between(&wall, &ship, 4, 5);
    let toward_quiet = if line.quiet_positive { Vec3::Z } else { -Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z - toward_quiet.z * BESIDE_M);
    let bodies = [person_at(x, line.z + toward_quiet.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_quiet, &bodies, &wall);
    assert_eq!(hit.met, Met::Side, "the line followed the file: {hit:?}");
}

/// NO SHOT LEAVES ITS OWN RING: a shot on ring 2 toward ring 1 ends at the ring's end.
///
/// RED 2027-01-01 with along asking only when the muzzle is on ring 1: the body on ring 1 was hit.
#[test]
fn a_shot_on_ring_2_toward_ring_1_ends_at_the_ring() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let floor = ship.floor.expect("floor");
    let x1 = floor.ends_x[1] as f32;
    let z = town_z(&ship, 5);
    let muzzle = Vec3::new(x1 + 20.0, 1.4, z);
    let bodies = [Body { id: 1, feet: Vec3::new(x1 - 20.0, 0.0, z), tall: PERSON_M.0, wide: PERSON_M.1 }];
    let hit = first_hit(&shot(muzzle, -Vec3::X, &bodies, &wall));
    assert_eq!(hit.met, Met::Ring, "a shot leaving ring 2 ends at the ring: {hit:?}");
}

/// A SHOT ON RING 1 TOWARD RING 2 ends at the ring's end as well.
///
/// RED 2027-01-01 with no ring end: the body on ring 2 was hit.
#[test]
fn a_shot_on_ring_1_toward_ring_2_ends_at_the_ring() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let floor = ship.floor.expect("floor");
    let x1 = floor.ends_x[1] as f32;
    let z = town_z(&ship, 5);
    let muzzle = Vec3::new(x1 - 20.0, 1.4, z);
    let bodies = [Body { id: 1, feet: Vec3::new(x1 + 20.0, 0.0, z), tall: PERSON_M.0, wide: PERSON_M.1 }];
    let hit = first_hit(&shot(muzzle, Vec3::X, &bodies, &wall));
    assert_eq!(hit.met, Met::Ring, "a shot leaving ring 1 ends at the ring: {hit:?}");
}

/// RING 2 HAS NO SUCH WALL: guns on both sides, a shot from town 3 toward town 4 goes on.
#[test]
fn ring_2_has_no_wall_between_sides() {
    let places = shipped();
    let ship = ship();
    let wall = wall_of(&places, &ship);
    let floor = ship.floor.expect("floor");
    let x = (floor.ends_x[1] + 10.0) as f32;
    let line = line_between(&wall, &ship, 3, 4);
    let toward_quiet = if line.quiet_positive { Vec3::Z } else { -Vec3::Z };
    let muzzle = Vec3::new(x, 1.4, line.z - toward_quiet.z * BESIDE_M);
    let bodies = [person_at(x, line.z + toward_quiet.z * BESIDE_M)];
    let hit = hit_of(muzzle, toward_quiet, &bodies, &wall);
    assert_eq!(hit.met, Met::Body(1), "ring 2 has no wall between sides: {hit:?}");
}
