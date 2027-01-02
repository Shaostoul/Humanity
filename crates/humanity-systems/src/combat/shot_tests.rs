//! A shot is a line: it hits, it misses, it stops at a wall, it goes over a low fence, and the same
//! seed gives the same answer.

use super::*;
use crate::ai::CreatureGround;
use humanity_ship::wall_collision::WallSegment;

const REACH: f32 = 40.0;
const SEED: u64 = 7;

fn muzzle() -> Vec3 {
    Vec3::new(0.0, 1.4, 0.0)
}

fn ahead() -> Vec3 {
    Vec3::Z
}

fn person_at(z: f32) -> Body {
    Body { id: 1, feet: Vec3::new(0.0, 0.0, z), tall: PERSON_M.0, wide: PERSON_M.1 }
}

fn wall_across(z: f32, y1: f32) -> WallSegment {
    WallSegment { y0: 0.0, y1, ..WallSegment::at_every_height((-2.0, z), (2.0, z), 0.05) }
}

fn ground_with(wall: WallSegment) -> CreatureGround {
    CreatureGround { walls: vec![wall], ..Default::default() }
}

fn shot<'a>(bodies: &'a [Body], ground: Option<&'a CreatureGround>, spread_deg: f32, seed: u64) -> Shot<'a> {
    Shot {
        muzzle: muzzle(),
        dir: ahead(),
        seed,
        spread_deg,
        reach_m: REACH,
        bodies,
        targets: &[],
        ground,
        wall: None,
    }
}

/// IT HITS: a body in the line, no spread.
///
/// RED 2027-01-01 with first_hit always missing: "a body in the line is hit: Hit { met: Nothing, ... }".
#[test]
fn it_hits() {
    let bodies = [person_at(8.0)];
    let hit = first_hit(&shot(&bodies, None, 0.0, SEED));
    assert_eq!(hit.met, Met::Body(1), "a body in the line is hit: {hit:?}");
    assert!(hit.far < REACH, "it ends at the body, not at the reach");
}

/// IT MISSES: a body beside the line.
///
/// RED 2027-01-01 with first_hit always hitting the first body: "a body beside the line is missed: Hit { met: Body(1), ... }".
#[test]
fn it_misses() {
    let bodies = [Body { id: 1, feet: Vec3::new(3.0, 0.0, 8.0), tall: PERSON_M.0, wide: PERSON_M.1 }];
    let hit = first_hit(&shot(&bodies, None, 0.0, SEED));
    assert_eq!(hit.met, Met::Nothing, "a body beside the line is missed: {hit:?}");
}

/// IT STOPS AT A WALL: a wall between the muzzle and a body, the wall is met, the body is not.
///
/// RED 2027-01-01 with walls left unread: "the wall is met first: Hit { met: Body(1), ... }".
#[test]
fn it_stops_at_a_wall() {
    let bodies = [person_at(8.0)];
    let ground = ground_with(wall_across(4.0, 3.0));
    let hit = first_hit(&shot(&bodies, Some(&ground), 0.0, SEED));
    assert_eq!(hit.met, Met::Wall, "the wall is met first: {hit:?}");
    assert!((hit.at.z - 4.0).abs() < 0.05, "it ends at the wall: {hit:?}");
}

/// IT GOES OVER A LOW FENCE: a fence 0.6 m high, a body behind it, the body is hit.
///
/// RED 2027-01-01 with every wall treated as stopping the line at any height: "the shot goes over the fence and hits the body: Hit { met: Wall, ... }".
#[test]
fn it_goes_over_a_low_fence() {
    let bodies = [person_at(8.0)];
    let ground = ground_with(wall_across(4.0, 0.6));
    assert!(ground.between(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 8.0)), "a body cannot walk through the fence");
    let hit = first_hit(&shot(&bodies, Some(&ground), 0.0, SEED));
    assert_eq!(hit.met, Met::Body(1), "the shot goes over the fence and hits the body: {hit:?}");
}

/// THE SAME SEED, THE SAME ANSWER: spread from one seed twice, and from another seed.
///
/// RED 2027-01-01 with spread drawn from the thread's generator: "the same seed twice" with two different Hits.
#[test]
fn the_same_seed_gives_the_same_answer() {
    let bodies = [person_at(8.0)];
    let a = first_hit(&shot(&bodies, None, 2.0, SEED));
    let b = first_hit(&shot(&bodies, None, 2.0, SEED));
    assert_eq!(a, b, "the same seed twice");
    assert_ne!(a.flies, ahead(), "spread moves the line off the aim");
    let other = first_hit(&shot(&bodies, None, 2.0, SEED + 1));
    assert_ne!(a.flies, other.flies, "another seed flies another way");
}

/// A SHUT DOOR is a wall in CreatureGround, so the line stops at it as at a wall.
#[test]
fn it_stops_at_a_shut_door() {
    let bodies = [person_at(8.0)];
    let ground = ground_with(wall_across(4.0, 2.2));
    let hit = first_hit(&shot(&bodies, Some(&ground), 0.0, SEED));
    assert_eq!(hit.met, Met::Wall, "the shut door is met first: {hit:?}");
}

/// A TARGET in the line is met as a body is.
#[test]
fn it_hits_a_target() {
    let targets = [Target { id: 9, at: Vec3::new(0.0, 1.2, 8.0), half: 0.25 }];
    let shot = Shot {
        muzzle: muzzle(),
        dir: ahead(),
        seed: SEED,
        spread_deg: 0.0,
        reach_m: REACH,
        bodies: &[],
        targets: &targets,
        ground: None,
        wall: None,
    };
    let hit = first_hit(&shot);
    assert_eq!(hit.met, Met::Target(9), "a target in the line is hit: {hit:?}");
}
