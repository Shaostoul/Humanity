//! Directions aboard on the shipped ship (Maps increment 4, rung 1; route.rs).

use super::*;
use crate::ship_structure::HomeDesign;
use crate::wall_collision::EYE_HEIGHT_M;

fn shipped() -> ShipStructure {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    ShipStructure::load_and_assemble_shipped(&data, Some("p1")).expect("the shipped ship assembles at p1")
}

/// Where you arrive in your home on p1: its front door (the design's spawn, on the plot).
fn front_door(ship: &ShipStructure) -> Vec3 {
    let plot = ship.home_plot().expect("p1 is the home's plot");
    let design = HomeDesign::built_in(&plot.kind).expect("its design is built in");
    let at = ShipStructure::plot_spawn(plot, &design);
    Vec3::new(at.x, plot.origin.1, at.z)
}

/// Whether segment p-q crosses segment a-b properly (each pair of ends on opposite sides).
fn crosses(p: Vec2, q: Vec2, a: Vec2, b: Vec2) -> bool {
    let side = |o: Vec2, d: Vec2, x: Vec2| (d - o).perp_dot(x - o);
    let (s1, s2) = (side(a, b, p), side(a, b, q));
    let (s3, s4) = (side(p, q, a), side(p, q, b));
    s1 * s2 < -1e-6 && s3 * s4 < -1e-6
}

/// The walls a route's line crosses (each by its ends), on the deck at `floor`: every wall that stops
/// a body standing there, by the walk's own rule (`WallSegment::stops_body`).
fn walls_crossed(ship: &ShipStructure, line: &[Vec3], floor: f32) -> Vec<String> {
    let walls = everyones_walls(ship);
    let mut out = Vec::new();
    for w in walls.iter().filter(|w| w.stops_body(floor + EYE_HEIGHT_M)) {
        let (a, b) = (Vec2::new(w.a.0, w.a.1), Vec2::new(w.b.0, w.b.1));
        for s in line.windows(2) {
            if crosses(Vec2::new(s[0].x, s[0].z), Vec2::new(s[1].x, s[1].z), a, b) {
                out.push(format!("{:?}-{:?} across {:?}-{:?}", (s[0].x, s[0].z), (s[1].x, s[1].z), w.a, w.b));
            }
        }
    }
    out
}

/// A WALK FROM YOUR FRONT DOOR REACHES THE COMMONS ALONG THE STREETS, THROUGH NO WALL: out of your
/// home through its gate onto Street 17, along it to Main Street, along Main Street to Street 14 and
/// up it into the Commons, the places in that order; every leg's metres add up to the route's
/// length, which is the line's; it is longer than the straight line and shorter than going round
/// every box; and no piece of the line crosses a wall that stops a body on the deck.
///
/// Seen red 2026-12-20 with `join` drawing a straight line across a walled place too: "the walk
/// crosses no wall: ["(31.675, 35.3)-(1.0, 31.0) across (29.0, 34.0)-(29.0, 37.4)", ...]".
#[test]
fn a_walk_from_your_front_door_reaches_the_commons_along_the_streets_through_no_wall() {
    let ship = shipped();
    let door = front_door(&ship);
    let (ways, nodes) = Ways::build(&ship, &[], &[("plot:p1".to_string(), door)]);
    let start = nodes[0].expect("the front door is a node of the ways");
    let commons = ways.place_index("zone:commons").expect("the Commons is a place");
    let r = ways.route(start, Goal::Place(commons)).expect("a walk reaches the Commons");
    let places: Vec<&str> = r.legs.iter().map(|(p, _)| ways.places[*p].id.as_str()).collect();
    assert_eq!(places, ["plot:p1", "zone:street-16", "zone:spine", "zone:street-13", "zone:commons"], "the places walked through, in order");
    let legs: f32 = r.legs.iter().map(|(_, m)| m).sum();
    assert!((legs - r.length_m).abs() < 0.01 && (line_length(&r.line) - r.length_m).abs() < 0.01, "legs {legs}, line {}, route {}", line_length(&r.line), r.length_m);
    let end = *r.line.last().unwrap();
    assert!(ways.places[commons].holds(end), "it ends in the Commons: {end:?}");
    let straight = door.distance(end);
    assert!(r.length_m > straight && r.length_m < straight * 1.6, "{} m against {straight} m straight", r.length_m);
    let crossed = walls_crossed(&ship, &r.line, door.y);
    assert!(crossed.is_empty(), "the walk crosses no wall: {crossed:?}");
}

/// A WALK INTO A WALLED PLACE GOES ROUND WHAT STANDS IN IT: a table standing square across the
/// straight line from the Commons' door to a point beyond it, the route bends round the table (its
/// line no shorter than a walk round a 2 m table's corner) and no piece of it passes through it.
///
/// Seen red 2026-12-20 with the furniture left out of the Commons' navigation mesh (`footprints`
/// passed as empty to `NavInput`): "the walk goes round the table: it crossed it at (-216.0, 53.3)".
#[test]
fn a_walk_into_a_walled_place_goes_round_what_stands_in_it() {
    let ship = shipped();
    let (bare, _) = Ways::build(&ship, &[], &[]);
    let commons = bare.place_index("zone:commons").unwrap();
    let door = bare.nodes.iter().find(|n| n.place == commons).expect("the Commons has a door").at;
    // Five metres in from the door, a table, and beyond it the point to reach.
    let inward = Vec3::new(1.0, 0.0, 0.0);
    let table_at = door + inward * 5.0;
    let goal = door + inward * 10.0;
    let table = Footprint { centre: (table_at.x, table_at.z), half: (0.5, 1.0), yaw: 0.0, y0: door.y, y1: door.y + 0.75 };
    let (ways, nodes) = Ways::build(&ship, &[table], &[("zone:commons".to_string(), goal)]);
    let (from, to) = (ways.nodes.iter().position(|n| n.place == commons).unwrap(), nodes[0].unwrap());
    let r = ways.route(from, Goal::Node(to)).expect("a walk reaches the point past the table");
    for s in r.line.windows(2) {
        for k in 0..=20 {
            let p = s[0].lerp(s[1], k as f32 / 20.0);
            assert!(!table.contains(p.x, p.z), "the walk goes round the table: it crossed it at ({:.1}, {:.1})", p.x, p.z);
        }
    }
    assert!(r.length_m > 10.0, "longer than the straight 10 m: {}", r.length_m);
}

/// NO WALK REACHES THE DECK BELOW YET: your home pod is a place of the ship, 18 m under your home,
/// and no door joins it to the deck (its lift is rung 2's leg), so a route from your front door to it
/// is none, and so is one to a point in no place at all.
///
/// Seen red 2026-12-20 with `route` ending where it got to when the goal is out of reach: "no walk
/// reaches your pod: Some(Route { line: [Vec3(31.675, 0.0, 35.3)], length_m: 0.0, legs: [] })".
#[test]
fn no_walk_reaches_the_deck_below_yet() {
    let ship = shipped();
    let pod = ship.zones.iter().find(|z| z.id == "pod-p1").expect("p1 has its pod").origin_vec() + Vec3::new(4.0, 0.0, 4.0);
    let (ways, nodes) = Ways::build(&ship, &[], &[("plot:p1".to_string(), front_door(&ship)), ("zone:pod-p1".to_string(), pod), ("zone:nowhere".to_string(), Vec3::ZERO)]);
    let (start, below) = (nodes[0].unwrap(), nodes[1].expect("the pod is a place, so its point is a node"));
    assert!(nodes[2].is_none(), "a point in no place is no node");
    let r = ways.route(start, Goal::Node(below));
    assert!(r.is_none(), "no walk reaches your pod: {r:?}");
}

/// WHERE YOU STAND JOINS THE WAYS: a point on Street 17 a few metres from Main Street is in that
/// street, and joined to it, the shortest walk from it to the Commons is the front door's walk less
/// the part through your home and up the street, so shorter than from the front door. Standing in
/// your door corridor, in no place's box, you are at the nearest place.
///
/// Seen red 2026-12-20 with `add_point` joining the new node to nothing: "assertion failed:
/// from_street.walk_s() > 0.0 && ..."; and with `place_near` looking no further than the boxes:
/// "in the doorway you are at your plot or your street: None".
#[test]
fn where_you_stand_joins_the_ways() {
    let ship = shipped();
    let (mut ways, nodes) = Ways::build(&ship, &[], &[("plot:p1".to_string(), front_door(&ship))]);
    let street = ways.place_index("zone:street-16").unwrap();
    let p = &ways.places[street];
    let here = Vec3::new((p.min.x + p.max.x) / 2.0, p.min.y, p.min.z + 3.0);
    assert_eq!(ways.place_at(here), Some(street), "a point on the street is in it");
    let you = ways.add_point(street, here);
    let commons = ways.place_index("zone:commons").unwrap();
    let from_street = ways.route(you, Goal::Place(commons)).expect("a walk from the street reaches the Commons");
    let from_door = ways.route(nodes[0].unwrap(), Goal::Place(commons)).unwrap();
    assert!(from_street.length_m < from_door.length_m, "{} m from the street, {} m from the door", from_street.length_m, from_door.length_m);
    assert!(from_street.walk_s() > 0.0 && (from_street.walk_s() - from_street.length_m / WALK_MPS).abs() < 1e-3);
    // In your door corridor, between your plot and the street, you are in no place's box, and at
    // the nearest of the two.
    let plot = &ship.home_plot().unwrap();
    let gate = Vec3::new(plot.origin.0 - 0.5, plot.origin.1, plot.origin.2 + 31.0);
    assert_eq!(ways.place_at(gate), None, "the door corridor is no place");
    let near = ways.place_near(gate, 2.0).map(|i| ways.places[i].id.as_str());
    assert!(matches!(near, Some("plot:p1") | Some("zone:street-16")), "in the doorway you are at your plot or your street: {near:?}");
}

/// EVERY MACHINE IN A SHARED PLACE IS WALKED TO, each one, not only the one a find stands at: a
/// chair tucked under a table, its middle in no floor a walk reaches, is walked to the nearest floor
/// beside it that joins the place's doors. Needs the ship's machines (`finds`, the native build).
///
/// Seen red 2026-12-20 with `walk_inside` giving up when an end's nearest floor is a pocket the
/// doors do not reach: "no walk reaches 4 of 74 machines: ["mess_chair_1", "mess_chair_5",
/// "mess_chair_9", "mess_chair_13"]".
#[cfg(feature = "native")]
#[test]
fn every_machine_in_a_shared_place_is_walked_to() {
    let ship = shipped();
    let door = front_door(&ship);
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (things, prints) = crate::finds::ship_things(&data, &ship);
    let mut points = vec![("plot:p1".to_string(), door)];
    let (ways0, _) = Ways::build(&ship, &prints, &[]);
    let shared: Vec<&crate::finds::ShipThing> = things.iter().filter(|t| {
        let id = format!("zone:{}", t.zone);
        ways0.place_index(&id).is_some() && crate::ring_plots::pod_plot(&t.zone).is_none()
    }).collect();
    assert!(shared.len() > 20, "the shared places hold the ship's machines: {}", shared.len());
    points.extend(shared.iter().map(|t| (format!("zone:{}", t.zone), t.at)));
    let (ways, nodes) = Ways::build(&ship, &prints, &points);
    let from = nodes[0].expect("your front door joins the ways");
    let lost: Vec<&str> = shared.iter().zip(&nodes[1..]).filter(|(_, n)| n.map_or(true, |n| ways.route(from, Goal::Node(n)).is_none())).map(|(t, _)| t.id.as_str()).collect();
    assert!(lost.is_empty(), "no walk reaches {} of {} machines: {lost:?}", lost.len(), shared.len());
}

/// WHAT A REQUEST COSTS (a measurement, run by hand: `node scripts/lib-tests.js --crate
/// humanity-ship route::tests::what_a_request_costs --ignored --nocapture`):
/// the walk from your front door to the Commons on the shipped ship, the median of five: the first
/// request (the ways built: the door report, every wall, the places' floors, and your home's
/// navigation mesh, which the walk is the first to need) and a later one over the kept ways (its
/// points added, the walk, the points taken away). Then where the first one's time goes. The
/// figures are recorded in the design's cost table (docs/design/maps-zoom-to-anything.md, 5.11).
#[cfg(feature = "native")]
#[test]
#[ignore = "a measurement, run by hand"]
fn what_a_request_costs() {
    let ship = shipped();
    let door = front_door(&ship);
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (_, prints) = crate::finds::ship_things(&data, &ship);
    let walk = |ways: &mut Ways| {
        let mark = ways.mark();
        let (home, commons) = (ways.place_index("plot:p1").unwrap(), ways.place_index("zone:commons").unwrap());
        let you = ways.add_point(home, door);
        assert!(ways.route(you, Goal::Place(commons)).is_some());
        ways.rewind(mark);
    };
    let (mut first, mut later) = (Vec::new(), Vec::new());
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let (mut ways, _) = Ways::build(&ship, &prints, &[]);
        walk(&mut ways);
        first.push(t.elapsed().as_secs_f64() * 1000.0);
        let t = std::time::Instant::now();
        walk(&mut ways);
        later.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    for (what, ms) in [("the first request", &mut first), ("a later request", &mut later)] {
        ms.sort_by(f64::total_cmp);
        eprintln!("{what}: {:.2} ms median of {:?}", ms[2], ms.iter().map(|m| (m * 100.0).round() / 100.0).collect::<Vec<_>>());
    }
    // Where it goes: the door report, every wall, the places' floors and open checks, the meshes.
    let time = |f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        f();
        t.elapsed().as_secs_f64() * 1000.0
    };
    let doors = time(&mut || drop(crate::door_points::door_points(&ship)));
    let walls = time(&mut || drop(crate::wall_collision::everyones_walls(&ship)));
    let floors = time(&mut || {
        for p in &crate::door_points::door_points(&ship).places {
            drop(crate::crowd_nav::floor::floor_rects(&ship, p.min[1]));
        }
    });
    let (ways, _) = Ways::build(&ship, &prints, &[("plot:p1".to_string(), door)]);
    let built: Vec<&str> = ways.meshes.iter().zip(&ways.places).filter(|(m, _)| m.is_some()).map(|(_, p)| p.id.as_str()).collect();
    let mut meshes = 0.0;
    for (i, p) in ways.places.iter().enumerate().filter(|(i, _)| ways.meshes[*i].is_some()) {
        let input = NavInput { min: (p.min.x, p.min.z), max: (p.max.x, p.max.z), feet_y: p.min.y, walls: &ways.walls, footprints: &ways.footprints, floor: &ways.floors[i], radius: crate::crowd_nav::BODY_RADIUS_M };
        meshes += time(&mut || drop(NavMesh::build(&input)));
    }
    eprintln!("  the door report {doors:.1} ms (with the walls inside it), every wall {walls:.1} ms, the places' floors {floors:.1} ms, {} meshes {meshes:.1} ms ({built:?})", built.len());
}
