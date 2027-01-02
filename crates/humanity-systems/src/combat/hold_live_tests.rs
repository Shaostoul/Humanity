//! Live hold: real bodies on a ring 2 street change who holds it.

use super::*;
use crate::combat::hold::{self, Hold};
use humanity_ship::at_home::Homes;
use humanity_ship::ship_structure::ShipStructure;

fn rules() -> Hold {
    Hold::load(&humanity_core::storage::data_dir()).expect("data/combat/hold.ron")
}

fn ship() -> ShipStructure {
    ShipStructure::ship_for_relay(&humanity_core::storage::data_dir()).expect("the shipped ship")
}

fn maps<'a>(ship: &'a ShipStructure, homes: &'a Homes) -> Maps<'a> {
    Maps::of(ship, homes)
}

/// Feet on ring 2, town `town`, street `street`. Ring 2 lies past ring 1, so x is shifted.
fn on_street(ship: &ShipStructure, town: u8, street: u16) -> glam::Vec3 {
    let homes = Homes::of(ship);
    let maps = Maps::of(ship, &homes);
    let floor = ship.floor.expect("the ring's floor");
    let map = ship.rings.get(1).expect("ring 2");
    let col = map.squares[(town - 1) as usize].1;
    let z = floor.plate(floor.plate_of(col)).middle() as f32;
    let row = (u64::from(street.saturating_sub(1)) * 2).min(map.rows.saturating_sub(1));
    let x = (maps.ring1_x0 + maps.ring2_shift + map.row_x(row) + map.along_m / 2.0) as f32;
    glam::Vec3::new(x, 0.0, z)
}

/// RING 2'S ROWS ARE SHIFTED along the ship, and two streets of town 1 are two places.
///
/// RED 2027-01-02 with ring2_shift always 0: every ring 2 body named street 37.
#[test]
fn ring_2_feet_name_their_street_and_town() {
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    assert!(maps.ring2_shift > 100.0, "ring 2 is further along: shift {}", maps.ring2_shift);
    assert!(maps.ring2_x.is_some(), "ring 2 has two ends");
    let a = on_street(&ship, 1, 5);
    let b = on_street(&ship, 1, 18);
    assert_eq!(ring2_place(&maps, a), Some((1, 5)), "street 5 of town 1 at {a}");
    assert_eq!(ring2_place(&maps, b), Some((1, 18)), "street 18 of town 1 at {b}");
    let ring1 = {
        let floor = ship.floor.expect("floor");
        glam::Vec3::new(((floor.ends_x[0] + floor.ends_x[1]) / 2.0) as f32, 0.0, a.z)
    };
    assert_eq!(ring2_place(&maps, ring1), None, "ring 1 is not a ring 2 street");
}

/// A RING 2 STREET CHANGES HOLD AS BODIES STAND THERE.
///
/// RED 2027-01-02 with step leaving the hold as it was.
#[test]
fn a_ring_2_street_changes_hold_as_bodies_stand_there() {
    let rules = rules();
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    let mut live = Live::start(&rules);
    let start = live.street(1, 5);
    assert_eq!(hold::who(&rules, start), Holds::Aliens, "ring 2 starts lost");
    let feet = on_street(&ship, 1, 5);
    let people: Vec<Body> = (0..4).map(|i| Body { feet: feet + glam::Vec3::Z * (i as f32), person: true }).collect();
    let crowd = crowds(&rules, &maps, &people);
    assert_eq!(crowd[0][4], Crowd { people: 4, aliens: 0 }, "four people on town 1 street 5");
    for _ in 0..3 {
        step(&rules, &mut live, &crowd, 3600.0);
    }
    assert!(live.street(1, 5) > start, "standing raised the street from {start} to {}", live.street(1, 5));
    assert_eq!(live.street(1, 6), start, "the next street, nobody on it, stays as it started");
    assert_eq!(live.street(2, 5), start, "the same street of town 2, nobody there");
}

/// ALIENS STANDING THERE LOSE THE STREET.
///
/// RED 2027-01-02 with step leaving the hold as it was.
#[test]
fn aliens_standing_on_a_ring_2_street_lose_it() {
    let rules = rules();
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    let mut live = Live::start(&rules);
    live.streets[0][4] = 1.0;
    let feet = on_street(&ship, 1, 5);
    let aliens: Vec<Body> = (0..4).map(|i| Body { feet: feet + glam::Vec3::Z * (i as f32), person: false }).collect();
    let crowd = crowds(&rules, &maps, &aliens);
    assert_eq!(crowd[0][4], Crowd { people: 0, aliens: 4 });
    for _ in 0..6 {
        step(&rules, &mut live, &crowd, 3600.0);
    }
    assert_eq!(hold::who(&rules, live.street(1, 5)), Holds::Aliens, "six hours of four aliens lose a held street");
}

/// RING 1 BODIES DO NOT MOVE RING 2 HOLD. Ring 1 stays held.
///
/// RED 2027-01-02 with every body counted on town 1 street 1: "nobody counted on ring 2".
#[test]
fn ring_1_bodies_do_not_change_ring_2_hold() {
    let rules = rules();
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    let floor = ship.floor.expect("floor");
    let on_ring1 = glam::Vec3::new(((floor.ends_x[0] + floor.ends_x[1]) / 2.0) as f32, 0.0, 0.0);
    let crowd = crowds(&rules, &maps, &[Body { feet: on_ring1, person: true }, Body { feet: on_ring1, person: false }]);
    assert!(crowd.iter().flatten().all(|c| c.people == 0 && c.aliens == 0), "nobody counted on ring 2");
    let mut live = Live::start(&rules);
    let before = live.clone();
    step(&rules, &mut live, &crowd, 3600.0);
    assert_eq!(live, before, "the whole hold stayed as it was");
}

/// FEET THAT ARE NOT ON A RING 2 STREET COUNT FOR NOTHING.
///
/// RED 2027-01-02 with ring2_place asking only Spot: the still part between the rings named street 1.
#[test]
fn feet_off_a_ring_2_street_count_for_nothing() {
    let rules = rules();
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    let floor = ship.floor.expect("floor");
    let on = on_street(&ship, 1, 5);
    let low = ship.lowest.as_ref().expect("the lowest floor");
    let mut xs: Vec<f64> = low.ends.iter().map(|e| e.under_m).collect();
    xs.sort_by(|a, b| a.total_cmp(b));
    let gap = glam::Vec3::new(((floor.ends_x[1] + xs[2]) / 2.0) as f32, 0.0, on.z);
    let behind = glam::Vec3::new((xs[3] + 500.0) as f32, 0.0, on.z);
    let high = glam::Vec3::new(on.x, 300.0, on.z);
    let hall = glam::Vec3::new(on.x, low.y as f32, on.z);
    for (feet, why) in [(gap, "the still part between the rings"), (behind, "far behind the ship"), (high, "300 m up"), (hall, "the hall under the street")] {
        assert_eq!(ring2_place(&maps, feet), None, "{why} at {feet}");
        let crowd = crowds(&rules, &maps, &[Body { feet, person: true }]);
        assert!(crowd.iter().flatten().all(|c| c.people == 0 && c.aliens == 0), "{why} counted");
    }
    assert_eq!(ring2_place(&maps, on_street(&ship, 1, 1)), Some((1, 1)), "the first street counts");
    assert_eq!(ring2_place(&maps, on_street(&ship, 1, 1)), Some((1, 1)), "the first street counts");
    assert_eq!(ring2_place(&maps, on_street(&ship, 1, rules.streets)), Some((1, rules.streets)), "the last street counts");
}

/// A TOWN IS HELD WHEN ENOUGH OF ITS STREETS ARE HELD.
///
/// RED 2027-01-02 with town_who always Neither: "town 1 starts lost" left: Neither, right: Aliens.
#[test]
fn a_town_is_held_from_its_live_streets() {
    let rules = rules();
    let mut live = Live::start(&rules);
    assert_eq!(town_who(&rules, &live, 1), Holds::Aliens, "town 1 starts lost");
    let need = hold::streets_to_hold(&rules) as usize;
    for street in live.streets[0].iter_mut().take(need) {
        *street = 1.0;
    }
    assert_eq!(town_who(&rules, &live, 1), Holds::People, "{need} streets held: town 1 is held");
    assert_eq!(town_who(&rules, &live, 2), Holds::Aliens, "town 2 was not touched");
}

/// HOLD IS SAVED AND READ BACK.
///
/// RED 2027-01-02 with from_str given empty text: Error("EOF while parsing a value").
#[test]
fn live_hold_is_saved_and_read_back() {
    let rules = rules();
    let mut live = Live::start(&rules);
    live.streets[0][4] = 0.6;
    let json = serde_json::to_string(&live).expect("saved");
    let back: Live = serde_json::from_str(&json).expect("read");
    assert_eq!(back, live);
}

/// DEAD ALIENS AND AWAY PEOPLE DO NOT COUNT. A living alien on the street does.
///
/// RED 2027-01-02 with bodies_of counting every attacker, dead or not.
#[test]
fn dead_aliens_and_away_people_do_not_count() {
    let rules = rules();
    let ship = ship();
    let homes = Homes::of(&ship);
    let maps = maps(&ship, &homes);
    let feet = on_street(&ship, 1, 5);
    let mut world = hecs::World::new();
    world.spawn((
        humanity_core::ecs::components::Transform { position: feet, ..Default::default() },
        crate::attacks::Attacker,
        humanity_core::ecs::components::Dead::default(),
    ));
    world.spawn((
        humanity_core::ecs::components::Transform { position: feet, ..Default::default() },
        crate::attacks::Attacker,
    ));
    let bodies = bodies_of(&world, &[(feet, true)]);
    let crowd = crowds(&rules, &maps, &bodies);
    assert_eq!(crowd[0][4], Crowd { people: 0, aliens: 1 }, "away people and the dead alien are left out");
}
