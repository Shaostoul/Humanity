//! Newcomers arrive apart, on the shipped ship and its shipped rule (arrivals.rs).

use super::*;
use crate::ship_structure::ShipPlots;
use crate::wall_collision::ship_wall_segments;

fn data() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> ShipPlots {
    ShipPlots::load(&data()).expect("the shipped ship loads")
}

/// Middle to middle across the floor.
fn apart(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x) * (a.x - b.x) + (a.z - b.z) * (a.z - b.z)).sqrt()
}

/// `n` people arriving one after another, each staying where they arrived.
fn arrive(plots: &ShipPlots, n: usize) -> Vec<Vec3> {
    let mut here: Vec<Vec3> = Vec::new();
    for i in 0..n {
        let at = plots.arrivals.free(here.iter().copied()).unwrap_or_else(|| panic!("newcomer {i} has nowhere to arrive"));
        here.push(at);
    }
    here
}

fn nearest_two(people: &[Vec3]) -> f32 {
    let pairs = people.iter().enumerate().flat_map(|(i, a)| people[i + 1..].iter().map(move |b| apart(*a, *b)));
    pairs.fold(f32::INFINITY, f32::min)
}

/// EVERY SPOT IS OPEN PAVING of the Commons: on its floor, in none of its rooms, lawns and beds, and clear of the
/// ship's own walls and of what stands there, by the rule's own lengths.
#[test]
fn every_spot_is_clear_of_walls_rooms_and_furniture() {
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship loads");
    let rule = Rule::load(&data()).expect("the shipped rule loads");
    let plots = shipped();
    assert_eq!(rule.places.first().map(String::as_str), Some("commons"));
    assert!(plots.arrivals.spots.len() > 1000, "{} spots", plots.arrivals.spots.len());
    let z = &ship.zones[ship.zone_index("commons").expect("the ship has a Commons")];
    let machines = MachineHome::load_ship(&data()).expect("the ship's machines load");
    let prints: Vec<Footprint> = machines.placements(&Default::default(), Some(&ship.zone_rects())).iter().map(Footprint::of_placed).collect();
    let walls = ship_wall_segments(&ship);
    for s in &plots.arrivals.spots {
        let (x, d) = (s.x - z.origin.0, s.z - z.origin.2);
        assert!(x > 0.0 && d > 0.0 && x < z.body.width && d < z.body.depth, "{s:?} is off the Commons");
        assert!((s.y - z.origin.1 - SPAWN_EYE_HEIGHT_M).abs() < 1e-4, "{s:?} is not a person's eye over the floor");
        for r in &z.body.zones {
            let gap = from_box((x, d), (r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2));
            assert!(gap >= rule.from_rooms_m - 1e-4, "{s:?} is {gap} m from {}", r.id);
        }
        for w in walls.iter().filter(|w| w.stops_body(s.y)) {
            let gap = from_line((s.x, s.z), w.a, w.b) - w.half_thickness;
            assert!(gap >= rule.from_things_m - 1e-3, "{s:?} is {gap} m from the wall {w:?}");
        }
        for p in prints.iter().filter(|p| p.stops_body(z.origin.1)) {
            assert!(p.distance(s.x, s.z) >= rule.from_things_m - 1e-3, "{s:?} stands in {p:?}");
        }
    }
}

/// HUNDREDS ARRIVE AT ONCE AND NOBODY INSIDE ANOTHER: the first sixty with room to spare, three hundred still with a
/// clear step between them, and past what the paving holds everybody is still given a spot.
#[test]
fn hundreds_arrive_apart_near_the_arrival_point() {
    let plots = shipped();
    let first = arrive(&plots, 60);
    let middle = plots.guest_spawn.expect("the ship has a Commons");
    assert!(apart(first[0], middle) < 0.75, "the first arrives at the arrival point, not {} m off", apart(first[0], middle));
    assert!(first[..10].iter().all(|p| apart(*p, middle) < 9.0), "the first ten arrive around it: {:?}", &first[..10]);
    assert!(nearest_two(&first) >= 2.5 - 1e-3, "sixty: {} m", nearest_two(&first));
    let many = arrive(&plots, 300);
    assert!(nearest_two(&many) >= 1.0 - 1e-3, "three hundred: {} m", nearest_two(&many));
    assert_eq!(arrive(&plots, 600).len(), 600, "more than the paving holds: still a spot for each");
}

/// Somebody who stands anywhere is given room, whoever has walked off frees their spot, and a person on another
/// storey is in nobody's way.
#[test]
fn a_spot_is_free_by_who_stands_near_it_now() {
    let plots = shipped();
    let first = plots.arrivals.free(std::iter::empty()).unwrap();
    let beside = first + Vec3::new(0.7, 0.0, 0.3);
    let next = plots.arrivals.free([beside].into_iter()).unwrap();
    assert!(apart(next, beside) >= 2.5, "{next:?} is {} m from the person at {beside:?}", apart(next, beside));
    assert_eq!(plots.arrivals.free([first + Vec3::new(0.0, 0.0, 200.0)].into_iter()), Some(first), "they walked off");
    assert_eq!(plots.arrivals.free([first + Vec3::Y * 3.3].into_iter()), Some(first), "on the floor above");
}

/// The shipped file is the one the exe carries, and a slip in it is refused with the reason.
#[test]
fn the_rule_refuses_what_makes_no_sense() {
    let text = std::fs::read_to_string(data().join(ARRIVALS_FILE)).expect("the shipped rule is there");
    assert!(Rule::parse(&text).is_ok());
    for (was, bad) in [("step_m: 0.5", "step_m: 0.0"), ("[2.5, 1.5, 1.0]", "[]"), ("[2.5, 1.5, 1.0]", "[1.0, 2.5]"), ("from_rooms_m: 0.6", "from_rooms_m: -1.0")] {
        assert!(text.contains(was), "the shipped rule has {was}");
        assert!(Rule::parse(&text.replace(was, bad)).is_err(), "{bad} is refused");
    }
}
