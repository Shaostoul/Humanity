//! Crowd navigation rung 3a (docs/design/crowd-navigation.md, section 10): whoever is upstairs is not safe there, and whoever
//! comes for them comes by the stairs.
//!
//! Two storeys, 16 x 10 m each, the upper one's floor open over each flight.

use super::attacker_tests::{Scene, DT};
use super::*;
use glam::Vec2;
use humanity_ship::crowd_nav::{ship_climbs, Climb, CrowdParams, FloorRect, Footprint};
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
use humanity_ship::sight::SlabBox;
use humanity_ship::wall_collision::{SegmentKind, WallSegment};

const UP_M: f32 = 3.0;

/// A flight of 17 steps up along x, its middle at `z`.
fn flight(z: f32) -> Climb {
    Climb { low: Vec3::new(4.8, 0.0, z), high: Vec3::new(9.6, UP_M, z), half_width: 0.7, step_m: UP_M / 17.0 }
}

fn wall(a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) -> WallSegment {
    WallSegment { y0, y1, ..WallSegment::at_every_height(a, b, 0.05) }
}

fn two_storeys(flights: &[Climb]) -> CreatureGround {
    let whole = FloorRect { min: (0.0, 0.0), max: (16.0, 10.0) };
    let mut upper = vec![whole];
    for k in flights {
        let hole = FloorRect { min: (k.low.x, k.low.z - 0.8), max: (k.high.x, k.low.z + 0.8) };
        upper = upper.iter().flat_map(|r| r.without(&hole)).collect();
    }
    let slabs = upper.iter().map(|r| SlabBox { min: Vec3::new(r.min.0, UP_M - 0.2, r.min.1), max: Vec3::new(r.max.0, UP_M, r.max.1) }).collect();
    let corners = [(0.0, 0.0), (16.0, 0.0), (16.0, 10.0), (0.0, 10.0), (0.0, 0.0)];
    CreatureGround {
        walls: corners.windows(2).map(|w| wall(w[0], w[1], 0.0, 6.0)).collect(),
        floors: vec![(0.0, vec![whole]), (UP_M, upper)],
        climbs: flights.to_vec(),
        slabs,
        params: CrowdParams { accel: 20.0, turn_rate: 12.0, ..Default::default() },
        ..Default::default()
    }
}

/// The front of each step of `k`, as the ship's own flights have them.
fn steps_of(k: &Climb) -> Vec<WallSegment> {
    let n = ((k.high.y - k.low.y) / k.step_m).round() as usize;
    (0..n)
        .map(|i| {
            let x = k.low.x + k.run() * i as f32 / n as f32;
            WallSegment { kind: SegmentKind::Step, ..wall((x, k.low.z - 0.7), (x, k.low.z + 0.7), 0.0, k.step_m * (i + 1) as f32) }
        })
        .collect()
}

/// `secs` go by. Whoever is watched stands on a floor or on a flight all the while, and gets from one place to the next by
/// walking there.
fn watched(s: &mut Scene, who: &[hecs::Entity], secs: f32, mut each: impl FnMut(&Scene)) {
    for _ in 0..(secs / DT) as usize {
        let before: Vec<Vec3> = who.iter().map(|e| s.at(*e)).collect();
        s.tick();
        let ground = s.data.get::<CreatureGround>(CreatureGround::KEY).unwrap();
        for (e, was) in who.iter().zip(before) {
            let p = s.at(*e);
            // On the very line where a flight meets the floor it is on neither: a centimetre to one side of it, it is.
            let stands = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|side| p + side * 0.01).iter().any(|p| {
                ground.climbs.iter().any(|k| k.place_of(*p).is_some()) || matches!(ground.place_of(*p), Some(storeys::Place::Floor(y)) if (p.y - y).abs() < 0.05)
            });
            assert!(stands, "it stands on nothing at {p:?}, from {was:?}");
            assert!((p - was).length() < 0.6, "from {was:?} to {p:?} in one step");
        }
        each(s);
    }
}

fn goes(s: &mut Scene, to: Vec3) {
    s.data.insert(PLAYER_FEET_KEY, to);
}

/// UPSTAIRS IS NO REFUGE, NOR IS DOWNSTAIRS: one that stands right under somebody goes round by the stairs and bites them there, and
/// comes down after them again; never through the floor.
///
/// RED 2026-12-23 with each of: they stay under whom they are after; they do not climb; they go up and never down.
#[test]
fn upstairs_is_no_refuge() {
    let mut s = Scene::new(two_storeys(&[flight(5.0)]), Vec3::new(2.0, UP_M, 2.0));
    let a = s.attacker("hive_drone", Vec3::new(2.0, 0.0, 2.0));
    watched(&mut s, &[a], 15.0, |_| ());
    assert_eq!((s.state(a).as_str(), s.at(a).y), ("attacking", UP_M), "at {:?}", s.at(a));
    let had = s.bites();
    assert!(had > 0);
    goes(&mut s, Vec3::new(2.0, 0.0, 8.0));
    watched(&mut s, &[a], 15.0, |_| ());
    assert!(s.bites() > had && s.at(a).y == 0.0, "at {:?}", s.at(a));
}

/// NOBODY WALKS OFF AN EDGE: a step that would end over the open flight is not taken, and one along beside it is.
///
/// RED 2026-12-23 with off the edge.
#[test]
fn nobody_walks_off_an_edge() {
    let ground = two_storeys(&[flight(5.0)]);
    let (beside, over, along) = (Vec3::new(7.0, UP_M, 4.0), Vec3::new(7.0, UP_M, 4.6), Vec3::new(7.6, UP_M, 4.0));
    assert_eq!(ground.held(beside, over, 0.3), beside);
    assert!(ground.held(beside, along, 0.3).distance(along) < 1e-3, "{:?}", ground.held(beside, along, 0.3));
}

/// A FLIGHT WITH SOMETHING ON IT IS NO WAY: it waits under whoever it is after, and takes another flight where there is one,
/// though that is further.
///
/// RED 2026-12-23 with each of: a cupboard is walked through; it looks for the way once.
#[test]
fn a_blocked_flight_is_no_way() {
    let cupboard = Footprint { centre: (7.2, 5.0), half: (0.3, 0.5), yaw: 0.0, y0: 1.4, y1: 3.2 };
    let person = Vec3::new(2.0, UP_M, 2.0);
    let mut s = Scene::new(CreatureGround { furniture: vec![cupboard], ..two_storeys(&[flight(5.0)]) }, person);
    let a = s.attacker("hive_drone", Vec3::new(8.0, 0.0, 2.0));
    watched(&mut s, &[a], 15.0, |s| assert_eq!(s.at(a).y, 0.0));
    let under = s.at(a) - person;
    assert!(s.bites() == 0 && Vec2::new(under.x, under.z).length() < 1.5, "at {:?}", s.at(a));

    let other = flight(8.0);
    s.data.insert(CreatureGround::KEY, CreatureGround { furniture: vec![cupboard], ..two_storeys(&[flight(5.0), other]) });
    let mut by_it = false;
    watched(&mut s, &[a], 15.0, |s| {
        let p = s.at(a);
        by_it |= other.place_of(p).is_some();
        assert!(flight(5.0).place_of(p).is_none(), "through the cupboard, at {p:?}");
    });
    assert!(by_it && s.bites() > 0, "at {:?}", s.at(a));
}

/// A DOOR UPSTAIRS IS A DOOR: it comes up and waits outside while it is shut, and goes in once it is open.
///
/// RED 2026-12-23 with the nearest flight, wherever it leads.
#[test]
fn a_door_upstairs_keeps_it_out() {
    let room = |shut: bool| {
        let mut g = two_storeys(&[flight(5.0)]);
        g.walls.extend([wall((4.0, 0.0), (4.0, 1.0), UP_M, 6.0), wall((4.0, 2.0), (4.0, 10.0), UP_M, 6.0)]);
        g.walls.extend(shut.then(|| wall((4.0, 1.0), (4.0, 2.0), UP_M, 6.0)));
        g
    };
    let mut s = Scene::new(room(true), Vec3::new(2.0, UP_M, 8.0));
    let a = s.attacker("hive_drone", Vec3::new(12.0, 0.0, 2.0));
    watched(&mut s, &[a], 20.0, |s| assert!(s.at(a).y < UP_M || s.at(a).x > 4.0, "through the wall, at {:?}", s.at(a)));
    assert_eq!((s.bites(), s.at(a).y), (0, UP_M), "it waits up there, not at {:?}", s.at(a));
    s.data.insert(CreatureGround::KEY, room(false));
    watched(&mut s, &[a], 10.0, |_| ());
    assert!(s.bites() > 0, "at {:?}", s.at(a));
}

/// WHO CLIMBS WHAT IS A MATTER OF SIZE: one whose hips are lower than a step stays below, and goes up a ramp; with more legs it climbs
/// twice as high; one that is wider than the flight goes up neither.
///
/// RED 2026-12-23 with each of: they stay under whom they are after; hips do not matter; many legs climb no higher; width does
/// not matter.
#[test]
fn a_low_one_takes_the_ramp_and_a_wide_one_nothing() {
    let climbs = |side: f32, pairs: u8, step_m: f32| {
        let mut s = Scene::new(two_storeys(&[Climb { step_m, ..flight(5.0) }]), Vec3::new(2.0, UP_M, 2.0));
        let a = s.attacker("hive_drone", Vec3::new(2.0, 0.0, 2.0));
        s.world.get::<&mut humanity_core::ecs::components::Creature>(a).unwrap().body_side = side;
        s.world.insert_one(a, Shape { pairs, ..Shape::ANIMAL }).unwrap();
        watched(&mut s, &[a], 15.0, |_| ());
        s.at(a).y == UP_M
    };
    // An animal's hips are one body size up.
    let step = flight(5.0).step_m;
    let all = [climbs(0.5, 2, step), climbs(step * 0.9, 2, step), climbs(step * 0.9, 2, 0.0), climbs(step * 0.6, 3, step), climbs(step * 0.4, 7, step), climbs(1.5, 2, step), climbs(1.5, 2, 0.0)];
    assert_eq!(all, [true, false, true, true, false, false, false]);
}

/// ONE BEHIND ANOTHER: four of them after the same person go up in a row, none in another, and all get there.
///
/// RED 2026-12-23 with each of: they stand in each other; they step on where one stands.
#[test]
fn they_go_up_one_behind_another() {
    let k = flight(5.0);
    let mut s = Scene::new(two_storeys(&[k]), Vec3::new(2.0, UP_M, 2.0));
    let all: Vec<hecs::Entity> = (0..4).map(|i| s.attacker("hive_drone", Vec3::new(1.0 + 0.7 * i as f32, 0.0, 5.0))).collect();
    let mut most = 0;
    watched(&mut s, &all, 20.0, |s| {
        let mut on: Vec<f32> = all.iter().filter_map(|e| k.place_of(s.at(*e))).collect();
        on.sort_by(f32::total_cmp);
        most = most.max(on.len());
        assert!(on.windows(2).all(|w| w[1] - w[0] > 0.49), "one stands in another: {on:?}");
    });
    assert!(all.iter().all(|e| s.at(*e).y == UP_M), "{:?}", all.iter().map(|e| s.at(*e)).collect::<Vec<_>>());
    assert!(most >= 2, "the test means nothing unless they are on it together: {most}");
}

fn sent(to: Vec3) -> Errand {
    Errand { to, facing: to, near_m: 0.6, notice_m: 0.0, past_walls: false, deafened: false, leaves: false, within: None }
}

/// ALL OF THEM ONE WAY: one that goes up and one that comes down are never on a flight together, and both get where they go.
///
/// RED 2026-12-23 with each of: up and down at once; there, a storey under it.
#[test]
fn a_flight_is_gone_up_or_down_and_not_both() {
    let (k, low, high) = (flight(5.0), Vec3::new(2.0, 0.0, 5.0), Vec3::new(13.0, UP_M, 5.0));
    let mut s = Scene::new(two_storeys(&[k]), Vec3::new(15.0, 0.0, 9.0));
    let (up, down) = (s.attacker("hive_drone", low), s.attacker("hive_drone", high));
    s.world.insert_one(up, sent(high)).unwrap();
    s.world.insert_one(down, sent(low)).unwrap();
    watched(&mut s, &[up, down], 20.0, |s| {
        let on = [up, down].iter().filter(|e| k.place_of(s.at(**e)).is_some()).count();
        assert!(on < 2, "they meet on it: {:?} and {:?}", s.at(up), s.at(down));
    });
    assert_eq!((s.state(up), s.state(down)), (WORKING.to_string(), WORKING.to_string()), "{:?} and {:?}", s.at(up), s.at(down));
    assert_eq!((s.at(up).y, s.at(down).y), (UP_M, 0.0));
}

/// ON THE STAIRS THEY ARE REACHED TOO, from under them and from over them, past the steps between; and when they are gone the one that
/// stood and bit there goes on to a floor.
///
/// RED 2026-12-23 with each of: past them and on; a step hides them; it stands there for ever.
#[test]
fn on_the_stairs_they_are_bitten_too() {
    let k = flight(5.0);
    let mut ground = two_storeys(&[k]);
    ground.walls.extend(steps_of(&k));
    for from in [Vec3::new(2.0, 0.0, 5.0), Vec3::new(12.0, UP_M, 5.0)] {
        let mut s = Scene::new(ground.clone(), k.feet_at(2.4));
        let a = s.attacker("hive_drone", from);
        watched(&mut s, &[a], 8.0, |_| ());
        assert!(s.bites() > 0 && k.place_of(s.at(a)).is_some(), "from {from:?} at {:?}, {}", s.at(a), s.state(a));
        goes(&mut s, Vec3::new(200.0, 0.0, 0.0));
        watched(&mut s, &[a], 4.0, |_| ());
        assert!(k.place_of(s.at(a)).is_none(), "it stands on the stairs for ever, at {:?}", s.at(a));
    }
}

/// NOTHING IS SEEN OR BITTEN THROUGH A FLOOR, and a stair's own steps hide nobody who stands on it.
///
/// RED 2026-12-23 with each of: they bite through the floor; a step hides them.
#[test]
fn a_floor_is_between_and_a_step_is_not() {
    let k = flight(5.0);
    let mut ground = two_storeys(&[k]);
    ground.walls.extend(steps_of(&k));
    let (low, up) = (Vec3::new(2.0, 0.0, 2.0), Vec3::new(2.0, UP_M, 2.0));
    assert!(ground.between(low, up) && ground.between(up, low));
    let (foot, middle, head) = (k.feet_at(-0.5), k.feet_at(2.4), k.feet_at(k.run() + 0.5));
    for (a, b) in [(foot, middle), (middle, foot), (middle, head), (head, middle)] {
        assert!(!ground.between(a, b), "{a:?} and {b:?}");
    }
    ground.walls.push(wall((6.0, 4.3), (6.0, 5.7), 0.0, 6.0));
    assert!(ground.between(foot, middle), "a wall across it");
}

/// STAIRS TAKE TIME: half as fast along them as over the floor.
///
/// RED 2026-12-23 with as fast as on the floor.
#[test]
fn it_is_half_as_fast_on_the_stairs() {
    let k = flight(5.0);
    let mut s = Scene::new(two_storeys(&[k]), Vec3::new(14.0, UP_M, 5.0));
    let a = s.attacker("hive_drone", Vec3::new(1.0, 0.0, 5.0));
    let strikes = Strikes { blow: 5.0, door: 5.0, every_s: 1.2, leaves: Leaves::Nothing };
    s.world.insert_one(a, Fights { speed_mps: 2.0, gathers: 20.0, turns: 9.0, strikes, sense: Sense::default() }).unwrap();
    let mut on_s = 0.0;
    watched(&mut s, &[a], 15.0, |s| on_s += if k.place_of(s.at(a)).is_some() { DT } else { 0.0 });
    assert!((on_s - k.run() / 1.0).abs() < 0.3, "{on_s:.2} s on {:.2} m of stairs at 2 m/s", k.run());
}

/// PUT SOMEWHERE ELSE, IT IS THERE: one that is taken off the stairs (sent back, or set down again) does not jump back onto them.
///
/// RED 2026-12-23 with back onto the stairs.
#[test]
fn one_taken_off_the_stairs_stays_off() {
    let k = flight(5.0);
    let mut s = Scene::new(two_storeys(&[k]), Vec3::new(2.0, UP_M, 2.0));
    let a = s.attacker("hive_drone", Vec3::new(2.0, 0.0, 5.0));
    for _ in 0..(8.0 / DT) as usize {
        s.tick();
        if k.place_of(s.at(a)).is_some_and(|d| d > 1.5) {
            break;
        }
    }
    assert!(k.place_of(s.at(a)).is_some(), "the test means nothing unless it is on the stairs");
    let put = Vec3::new(14.0, 0.0, 9.0);
    s.world.get::<&mut Transform>(a).unwrap().position = put;
    s.tick();
    assert!(s.at(a).distance(put) < 0.5, "it is back at {:?}", s.at(a));
    watched(&mut s, &[a], 12.0, |_| ());
    assert!(s.bites() > 0, "and it comes up again");
}

/// ONE THAT WANDERS STAYS ON THE FLOOR IT IS ON, though it chose where to go lower down.
///
/// RED 2026-12-23 with a wanderer goes to the height it chose.
#[test]
fn a_wanderer_does_not_sink() {
    let k = flight(5.0);
    let mut s = Scene::new(two_storeys(&[k]), Vec3::new(200.0, 0.0, 0.0));
    let a = s.attacker("hive_drone", Vec3::new(2.0, 0.0, 2.0));
    watched(&mut s, &[a], 0.5, |_| ());
    s.world.get::<&mut Transform>(a).unwrap().position = Vec3::new(12.0, UP_M, 5.0);
    watched(&mut s, &[a], 20.0, |s| assert!((s.at(a).y - UP_M).abs() < 1e-3, "it sinks: {:?}", s.at(a)));
    let went = s.at(a) - Vec3::new(12.0, UP_M, 5.0);
    assert!(went.length() > 0.5, "it did not go anywhere, so the test means nothing");
}

/// THE STAIRS ABOARD, as they ship: up the stair of the house with two storeys, and from the street down all six flights to a tram
/// station, in the walls, the floors and the doors a server knows.
///
/// RED 2026-12-23 with each of: the server knows no stairs; they do not climb; the server knows no landings.
#[test]
fn the_ships_own_stairs_are_climbed() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let house = HomeDesign::built_in("homestead_tower").expect("the house with two storeys");
    let ship = ShipStructure::load_ship_file(&data).and_then(|s| s.assemble(house, "p1")).expect("the ship with that house on it");
    let climbs = ship_climbs(&ship, |_| true);
    let params = walk_from_ron(&std::fs::read(data.join("crowd/creatures.ron")).unwrap()).unwrap();
    let around = ship_ground::ShipGround::of(&ship, None, [0.0].into_iter(), params);
    let near = |a: Vec3, b: Vec3| Vec2::new(a.x - b.x, a.z - b.z).length() < 6.0;

    let at_home = climbs.iter().find(|k| k.low.y == 0.0 && k.high.y == 3.0).expect("the house's own stair");
    let hall = climbs.iter().find(|k| k.low.y < -17.9).expect("a station's first flight");
    let street = climbs.iter().find(|k| k.high.y.abs() < 0.01 && k.low.y < -1.0 && near(k.low, hall.low)).expect("its last, up to the street");
    let trips = [(at_home.end(false, 0.6), at_home.end(true, 0.6), 10.0), (street.end(true, 0.6), hall.end(false, 0.6), 60.0)];
    for (from, person, secs) in trips {
        let mut s = Scene::new(around.round(&[from, person]), person);
        let a = s.attacker("hive_drone", from);
        watched(&mut s, &[a], secs, |_| ());
        assert!(s.bites() > 0, "from {from:?} to {person:?} it got to {:?}", s.at(a));
    }
}
