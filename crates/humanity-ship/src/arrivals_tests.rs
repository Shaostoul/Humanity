//! Newcomers arrive apart at the map in the first town's square, on the shipped ship and its shipped rule (arrivals.rs).

use super::*;
use crate::ship_structure::ShipPlots;
use crate::wall_collision::ship_wall_segments;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> ShipPlots {
    ShipPlots::load(&data()).expect("the shipped ship loads")
}

/// Numbers from 0 to 1, the same every run.
fn deals() -> impl FnMut() -> f32 {
    let mut n = 7u32;
    move || {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (n >> 16) as f32 / 65_536.0
    }
}

/// Middle to middle across the floor.
fn apart(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x) * (a.x - b.x) + (a.z - b.z) * (a.z - b.z)).sqrt()
}

/// `n` people arriving one after another, each staying where they arrived.
fn arrive(plots: &ShipPlots, n: usize) -> Vec<Vec3> {
    let (mut here, mut deal): (Vec<Vec3>, _) = (Vec::new(), deals());
    for i in 0..n {
        let at = plots.arrivals.free(here.iter().copied(), deal()).unwrap_or_else(|| panic!("newcomer {i} has nowhere to arrive"));
        here.push(at);
    }
    here
}

fn nearest_two(people: &[Vec3]) -> f32 {
    let pairs = people.iter().enumerate().flat_map(|(i, a)| people[i + 1..].iter().map(move |b| apart(*a, *b)));
    pairs.fold(f32::INFINITY, f32::min)
}

/// EVERY SPOT IS OPEN GROUND of the first town's square: on its floor, clear of the ship's own walls, planters, posts and what
/// stands there by the rule's own length, and in none of the planters.
#[test]
fn every_spot_is_clear_of_walls_planters_and_furniture() {
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship loads");
    let rule = Rule::load(&data()).expect("the shipped rule loads");
    let plots = shipped();
    let spots = &plots.arrivals.spots;
    assert!(spots.len() > 4000 && plots.arrivals.at_the_map > 3000, "{} spots, {} at the map", spots.len(), plots.arrivals.at_the_map);
    let z = &ship.zones[ship.zone_index("town-centre").expect("the ship has its first town")];
    let square = z.body.zones.iter().find(|r| r.id == "town-square").expect("and its square");
    let machines = MachineHome::load_ship(&data()).expect("the ship's machines load");
    let prints: Vec<Footprint> = machines.placements(&Default::default(), Some(&ship.zone_rects())).iter().map(Footprint::of_placed).collect();
    let walls = ship_wall_segments(&ship);
    let (_, garden) = GardenPlan::for_place(&data(), "town-centre").into_iter().find(|(_, p)| p.zone == rule.room).expect("the square's garden");
    assert!(garden.plants.len() >= 6);
    for s in spots {
        let (x, d) = (s.x - z.origin.0 - square.origin.0, s.z - z.origin.2 - square.origin.2);
        assert!(x > 0.0 && d > 0.0 && x < square.size.0 && d < square.size.2, "{s:?} is off the square");
        assert!((s.y - z.origin.1 - SPAWN_EYE_HEIGHT_M).abs() < 1e-4, "{s:?} is not a person's eye over the floor");
        for w in walls.iter().filter(|w| w.stops_body(s.y)) {
            let gap = from_line((s.x, s.z), w.a, w.b) - w.half_thickness;
            assert!(gap >= rule.from_things_m - 1e-3, "{s:?} is {gap} m from the wall {w:?}");
        }
        for p in prints.iter().filter(|p| p.stops_body(z.origin.1)) {
            assert!(p.distance(s.x, s.z) >= rule.from_things_m - 1e-3, "{s:?} stands in {p:?}");
        }
        for tree in &garden.plants {
            assert!(from_line((x, d), tree.at, tree.at) > 1.0, "{s:?} is in the planter of the {}", tree.plant);
        }
    }
}

/// HUNDREDS ARRIVE AT ONCE AND NOBODY INSIDE ANOTHER: the first sixty on the map or round it with room to spare, four hundred
/// still a clear step apart, and past what the square holds everybody is still given a spot.
#[test]
fn hundreds_arrive_apart_on_and_round_the_map() {
    let plots = shipped();
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship loads");
    let map = FloorMapFile::load(&data()).expect("floor_map.ron");
    let (lo, hi) = lies_in(&ship, &map).expect("the map lies in a square");
    let off = |p: &Vec3| from_box((p.x, p.z), (lo.x, lo.z, hi.x, hi.z));
    let first = arrive(&plots, 60);
    assert!(first.iter().all(|p| off(p) <= 2.0 + 1e-3), "sixty at the map: {:?}", first.iter().map(off).fold(0.0, f32::max));
    assert!(nearest_two(&first) >= 2.5 - 0.02, "sixty: {} m", nearest_two(&first));
    let halves = first.iter().filter(|p| p.z > (lo.z + hi.z) * 0.5).count();
    assert!((12..=48).contains(&halves), "all over it, not in one corner: {halves} of 60 in the far half");
    let many = arrive(&plots, 400);
    assert!(nearest_two(&many) >= 1.0 - 0.02, "four hundred: {} m", nearest_two(&many));
    assert!(many.iter().any(|p| off(p) > 2.0), "further out on the square when the near spots are taken");
    let crowd = || plots.arrivals.spots.iter().step_by(2).copied();
    assert!(plots.arrivals.free(crowd(), 0.5).is_some(), "more than the square holds: still a spot for one more");
}

/// Somebody who stands anywhere is given room, and a person on another storey is in nobody's way; which spot it is, chance says.
#[test]
fn a_spot_is_free_by_who_stands_near_it_now() {
    let plots = shipped();
    let first = plots.arrivals.free(std::iter::empty(), 0.4).unwrap();
    let beside = first + Vec3::new(0.7, 0.0, 0.3);
    for deal in [0.0, 0.399, 0.4, 0.401, 0.9999, 1.0] {
        let next = plots.arrivals.free([beside].into_iter(), deal).unwrap();
        assert!(apart(next, beside) >= 2.5 - 0.02, "{next:?} is {} m from the person at {beside:?}", apart(next, beside));
    }
    assert_eq!(plots.arrivals.free([first + Vec3::new(0.0, 0.0, 200.0)].into_iter(), 0.4), Some(first), "they walked off");
    assert_eq!(plots.arrivals.free([first + Vec3::Y * 3.3].into_iter(), 0.4), Some(first), "on the floor above");
    assert_ne!(plots.arrivals.free(std::iter::empty(), 0.8), Some(first), "another number, another spot");
}

/// WHOEVER ARRIVES HAS THE MAP BEFORE THEM: at least 8 m of it ahead of everybody, and nobody is turned who stands elsewhere.
#[test]
fn a_newcomer_is_turned_to_the_map() {
    let plots = shipped();
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship loads");
    let map = FloorMapFile::load(&data()).expect("floor_map.ron");
    let (lo, hi) = lies_in(&ship, &map).expect("the map lies in a square");
    for s in &plots.arrivals.spots {
        let way = facing(&ship, &map, *s).unwrap_or_else(|| panic!("{s:?} is at no map"));
        let on_it = |k: &i32| { let p = *s + way * (*k as f32 * 0.25); p.x >= lo.x && p.x <= hi.x && p.z >= lo.z && p.z <= hi.z };
        let ahead = (0..240).filter(on_it).count() as f32 * 0.25;
        assert!((way.length() - 1.0).abs() < 1e-5 && way.y == 0.0 && ahead > 8.0, "{ahead} m of the map before somebody at {s:?}");
    }
    assert_eq!(facing(&ship, &map, plots.guest_spawn.expect("the Commons")), None);
    assert_eq!(facing(&ship, &map, lo + Vec3::new(3.0, 6.0, 3.0)), None, "on a roof over it");
}

/// SOMEBODY NEW IN A WORLD OF THEIR OWN SEES THE RING RISE (2027-01-02): they stand on one of the free spots, at the end of the
/// map, and look along it round the ring, with nearly the whole map before them.
#[test]
fn who_is_alone_stands_at_the_end_of_the_map_and_looks_round_the_ring() {
    let plots = shipped();
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship loads");
    let map = FloorMapFile::load(&data()).expect("floor_map.ron");
    let rule = Rule::load(&data()).expect("newcomers.ron");
    let at = plots.arrivals.alone(&ship, &map, &rule.alone).expect("a spot for one person alone");
    assert!(plots.arrivals.spots.contains(&at), "a spot that is free for anybody, clear of walls and things");
    let (lo, hi) = lies_in(&ship, &map).expect("the map lies in a square");
    let way = facing(&ship, &map, at).expect("the map is before them");
    assert!(way.z.abs() > 0.98, "they look round the ring (z), not along the ship: {way:?}");
    let ahead = if way.z > 0.0 { hi.z - at.z } else { at.z - lo.z };
    assert!(ahead > (hi.z - lo.z) * 0.9, "{ahead} m of the map's {} m before them", hi.z - lo.z);
    assert_eq!(Arrivals::default().alone(&ship, &map, &rule.alone), None, "a ship without spots has none");
}

/// The shipped file is the one the exe carries, and a slip in it is refused with the reason.
#[test]
fn the_rule_refuses_what_makes_no_sense() {
    let text = std::fs::read_to_string(data().join(NEWCOMERS_FILE)).expect("the shipped rule is there");
    assert!(Rule::parse(&text).is_ok());
    for (was, bad) in [("step_m: 0.5", "step_m: 0.0"), ("hour: 8.0", "hour: 24.0"), ("[2.5, 1.5, 1.0]", "[]"), ("[2.5, 1.5, 1.0]", "[1.0, 2.5]"), ("round_map_m: 2.0", "round_map_m: -1.0"), ("look_down_deg: 14.0", "look_down_deg: 90.0")] {
        assert!(text.contains(was), "the shipped rule has {was}");
        assert!(Rule::parse(&text.replace(was, bad)).is_err(), "{bad} is refused");
    }
}
