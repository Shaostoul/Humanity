//! Directions aboard on the shipped ship, and up and down in the two-storey test home (Maps increment
//! 4, rungs 1 and 2; route.rs).

use super::*;
use crate::ship_structure::HomeDesign;
use crate::wall_collision::EYE_HEIGHT_M;

/// Your home on r0-32-0 on the ship with the homes beside Main Street alone: what these walk is there, and each asks for its ways over and over.
fn shipped() -> ShipStructure {
    let home = HomeDesign::built_in("homestead").expect("the homestead is built in");
    crate::test_homes::ship_with_columns(2).assemble(home, "r0-32-0").expect("the shipped ship assembles at r0-32-0")
}

/// Where you arrive in your home on r0-32-0: its front door (the design's spawn, on the plot).
fn front_door(ship: &ShipStructure) -> Vec3 {
    let plot = ship.home_plot().expect("r0-32-0 is the home's plot");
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
/// home through its gate onto Street 17, along it to Main Street, and along Main Street to Street 15, which the Commons lies
/// open to beside it (the Commons' middle on Main Street is 9 m further), the places in that order; every leg's metres add up to the route's
/// length, which is the line's; it is longer than the straight line and shorter than going round
/// every box; and no piece of the line crosses a wall that stops a body on the deck.
///
/// Seen red 2026-12-20 with `join` drawing a straight line across a walled place too: "the walk
/// crosses no wall: ["(31.675, 35.3)-(1.0, 31.0) across (29.0, 34.0)-(29.0, 37.4)", ...]".
#[test]
fn a_walk_from_your_front_door_reaches_the_commons_along_the_streets_through_no_wall() {
    let ship = shipped();
    let door = front_door(&ship);
    let (ways, nodes) = Ways::build(&ship, &[], &[("plot:r0-32-0".to_string(), door)]);
    let start = nodes[0].expect("the front door is a node of the ways");
    let commons = ways.place_index("zone:commons").expect("the Commons is a place");
    let r = ways.route(start, Goal::Place(commons)).expect("a walk reaches the Commons");
    let places: Vec<&str> = r.legs.iter().map(|l| ways.places[l.place].id.as_str()).collect();
    assert_eq!(places, ["plot:r0-32-0", "zone:street-16", "zone:spine", "zone:street-14", "zone:commons"], "the places walked through, in order");
    let legs: f32 = r.legs.iter().map(|l| l.length_m).sum();
    assert!((legs - r.length_m).abs() < 0.01 && (line_length(&r.line) - r.length_m).abs() < 0.01, "legs {legs}, line {}, route {}", line_length(&r.line), r.length_m);
    let end = *r.line.last().unwrap();
    assert!(ways.places[commons].holds(end), "it ends in the Commons: {end:?}");
    let straight = door.distance(end);
    assert!(r.length_m > straight && r.length_m < straight * 1.6, "{} m against {straight} m straight", r.length_m);
    let crossed = walls_crossed(&ship, &r.line, door.y);
    assert!(crossed.is_empty(), "the walk crosses no wall: {crossed:?}");
}

/// HALF WAY ROUND THE RING IS NO END OF A STREET: with the two columns of homes on each side of the line where the floor's numbers
/// start again open, a walk from the street before the one to the home past it is as long as the ground between them, in both
/// directions, and its line goes on without a leap.
#[test]
fn a_walk_goes_on_past_half_way_round_the_ring() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let file = crate::home_cells::Homes::load(&data).expect("homes.ron");
    // Five plates a block, four of them columns of homes.
    let half = shipped().floor.expect("the shipped ship has a floor").plates() / 5 * 2;
    let ship = crate::ring_plots::world_ship_of(&data, &crate::home_cells::Homes { columns: vec![0, -1, half - 1, -half], ..file }).expect("the world ship");
    let home = |col: i64| crate::home_cells::PlotKey::at(0, 32, col as u64, 2 * half as u64).to_string();
    let (before, past) = (home(half - 1), home(half));
    let street_by = |id: &str| {
        let door = &ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("no plot {id}")).door;
        let z = ship.zones.iter().find(|z| z.id == door.zone).expect("its street");
        (format!("zone:{}", z.id), Vec3::new(z.origin.0 + z.body.width / 2.0, z.origin.1, z.origin.2 + z.body.depth / 2.0))
    };
    let (ways, nodes) = Ways::build(&ship, &[], &[street_by(&before), street_by(&past)]);
    assert!(ways.round_m.is_some_and(|r| r > 10_000.0), "{:?}", ways.round_m);
    for (from, to) in [(0, &past), (1, &before)] {
        let r = ways.route(nodes[from].expect("a street is a place"), Goal::Place(ways.place_index(&format!("plot:{to}")).expect("a home is a place"))).expect("a walk past half way round");
        assert!((20.0..150.0).contains(&r.length_m) && (line_length(&r.line) - r.length_m).abs() < 0.1, "to {to}: {} m, its line {} m: {:?}", r.length_m, line_length(&r.line), r.line);
    }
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

/// YOUR HOME'S LIFT TAKES A ROUTE DOWN TO YOUR POD: from your front door across your home to the lift,
/// a ride down its 18 m at the car's own speed (the home lift's 1 m/s, so 18 s), then across the pod
/// to a point in its workshop, three legs in that order. The ride is no metres on foot; the times of
/// the legs add up to the route's; the line goes straight down the shaft, and through no wall of
/// either level. None of the ways stands in a neighbour's pod (their lift is theirs, and aboard here it
/// has the one stop, their home not being put together round it), and a point in no place at all is no
/// node.
///
/// Seen red 2026-12-22 with a neighbour's lifts let in: "the ways keep out of a neighbour's pod:
/// ["zone:pod-r0-30-0", "zone:pod-r0-38-0", ...]".
#[test]
fn your_homes_lift_takes_a_route_down_to_your_pod() {
    let ship = shipped();
    let pod_of = |id: &str| ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("no zone {id}")).origin_vec() + Vec3::new(6.0, 0.0, 4.5);
    let points = [
        ("plot:r0-32-0".to_string(), front_door(&ship)),
        ("zone:pod-r0-32-0".to_string(), pod_of("pod-r0-32-0")),
        ("zone:nowhere".to_string(), Vec3::ZERO),
    ];
    let (ways, nodes) = Ways::build(&ship, &[], &points);
    let start = nodes[0].unwrap();
    assert!(nodes[2].is_none(), "a point in no place is no node");
    let r = ways.route(start, Goal::Node(nodes[1].unwrap())).expect("a way reaches your pod");
    let legs: Vec<(By, &str)> = r.legs.iter().map(|l| (l.by, ways.places[l.place].id.as_str())).collect();
    assert_eq!(legs, [(By::Across, "plot:r0-32-0"), (By::Lift, "zone:pod-r0-32-0"), (By::Across, "zone:pod-r0-32-0")], "the legs, in order");
    let ride = &r.legs[1];
    assert!(!ride.up && ride.length_m == 0.0 && (ride.time_s - 18.0).abs() < 0.1, "an 18 s ride down: {ride:?}");
    let seconds: f32 = r.legs.iter().map(|l| l.time_s).sum();
    assert!((seconds - r.time_s).abs() < 0.01 && (r.time_s - ride.time_s - r.length_m / WALK_MPS).abs() < 0.01, "{seconds} s of legs, {} s in all", r.time_s);
    let shaft: Vec<&[Vec3]> = r.line.windows(2).filter(|w| w[0].y != w[1].y).collect();
    assert_eq!(shaft.len(), 1, "it changes level once: {:?}", r.line);
    assert!((shaft[0][0].x - shaft[0][1].x).abs() < 1e-3 && (shaft[0][0].z - shaft[0][1].z).abs() < 1e-3, "straight down the shaft: {:?}", shaft[0]);
    for floor in [shaft[0][0].y, shaft[0][1].y] {
        let on: Vec<Vec3> = r.line.iter().copied().filter(|p| p.y == floor).collect();
        let crossed = walls_crossed(&ship, &on, floor);
        assert!(crossed.is_empty(), "the walk at {floor} m crosses no wall: {crossed:?}");
    }
    let theirs: Vec<&str> = ways.nodes.iter().map(|n| ways.places[n.place].id.as_str()).filter(|id| id.starts_with("zone:pod-") && *id != "zone:pod-r0-32-0").collect();
    assert!(theirs.is_empty(), "the ways keep out of a neighbour's pod: {theirs:?}");
}

/// EVERY WAY UP IN A TWO-STOREY HOME IS A WAY, AND THE QUICKEST ONE FROM WHERE YOU STAND IS TAKEN: in
/// the two-storey test home, standing at the foot of its stairs the route to the head of them climbs
/// the stairs (one flight, its metres the slope's, more than its 3 m rise); standing in its elevator's
/// car the way to the car's upper landing is a ride (3 m at 1.5 m/s, 2 s); and standing at the foot of
/// its ladder the way to the hatch over it is the ladder. Every one of them goes back down the same
/// way. And with every stair, lift and ladder taken out, no route goes up: a floor over your head is
/// not a place you can walk to.
///
/// Seen red 2026-12-22 with every place given its ground floor alone: "the two ends are on two floors:
/// left: 0, right: 0".
#[test]
fn every_way_up_in_a_two_storey_home_is_a_way() {
    let ship = crate::test_homes::two_storey_ship();
    let plot = format!("plot:{}", ship.home_plot().expect("the home's plot").id);
    let home = ship.zones.iter().find(|z| z.id == HOME_ZONE_ID).unwrap();
    let up = |ship: &ShipStructure, a: Vec3, b: Vec3| {
        let (ways, nodes) = Ways::build(ship, &[], &[(plot.clone(), a), (plot.clone(), b)]);
        let (a, b) = (nodes[0].unwrap(), nodes[1].unwrap());
        assert_ne!(ways.nodes[a].floor, ways.nodes[b].floor, "the two ends are on two floors");
        (ways.route(a, Goal::Node(b)), ways.route(b, Goal::Node(a)))
    };
    let climbs_here = climbs(&ship);
    let ends = |by: By| climbs_here.iter().find(|c| c.by == by).map(|c| (c.line[0], c.line[3], c.length_m)).unwrap_or_else(|| panic!("the home has no {by:?}"));
    let car = open_lifts(&ship).into_iter().find(|l| l.key.0 == HOME_ZONE_ID && l.stops.len() > 1).expect("the home has an elevator with two stops");
    let ways_up = [
        (By::Stairs, ends(By::Stairs).0, ends(By::Stairs).1),
        (By::Lift, car.base, car.base + Vec3::Y * car.stops[1]),
        (By::Ladder, ends(By::Ladder).0, ends(By::Ladder).1),
    ];
    for (by, foot, head) in ways_up {
        let (there, back) = up(&ship, foot, head);
        for (r, goes_up) in [(there, true), (back, false)] {
            let r = r.unwrap_or_else(|| panic!("no way {} by {by:?}", if goes_up { "up" } else { "down" }));
            let changes: Vec<(By, bool)> = r.legs.iter().filter(|l| l.by != By::Across).map(|l| (l.by, l.up)).collect();
            assert_eq!(changes, [(by, goes_up)], "one change of level, by {by:?}: {:?}", r.legs);
        }
    }
    let flight = ends(By::Stairs).2;
    assert!(flight > 3.0 && flight < 8.0, "the flight is its slope's metres: {flight}");
    let ride = (car.stops[1] - car.stops[0]) / car.speed_m_s();
    assert!((ride - 2.0).abs() < 0.01, "3 m at 1.5 m/s is 2 s: {ride}");
    let mut bare = ship.clone();
    bare.zones.iter_mut().for_each(|z| z.body.structures.clear());
    let (there, _) = up(&bare, ways_up[0].1, ways_up[0].2);
    assert!(there.is_none(), "with no way up, no route: {there:?}");
    assert!(home.body.storeys().len() > 1);
}

/// THE TRAM IS THE WAY TO THE FAR END: from the town centre's square to the green at the hub end you go
/// down to the station, ride, and come up there, through no wall on the way, sooner than the walk along
/// Main Street; from one end to the other is one ride, not two with a wait between; and next door you
/// walk.
#[test]
fn the_tram_is_the_way_to_the_far_end() {
    let ship = shipped();
    let at = |id: &str, x: f32, z: f32| {
        let o = ship.zones.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("no zone {id}")).origin_vec();
        (format!("zone:{id}"), o + Vec3::new(x, 0.0, z))
    };
    let points = [at("town-centre", 38.0, 5.0), at("fore-green", 38.0, 5.0)];
    let (ways, nodes) = Ways::build(&ship, &[], &points);
    let place = |id: &str| ways.place_index(&format!("zone:{id}")).unwrap_or_else(|| panic!("no place {id}"));
    let way = |from: usize, to: &str| ways.route(nodes[from].unwrap(), Goal::Place(place(to))).unwrap_or_else(|| panic!("no way to {to}"));
    let r = way(0, "hub-green");
    let by: Vec<By> = r.legs.iter().map(|l| l.by).filter(|b| *b != By::Across).collect();
    assert_eq!(by, [By::Lift, By::Tram, By::Lift], "down, along and up: {:?}", r.legs);
    assert_eq!(r.rides(), Rides { lift: true, tram: true });
    let ride = r.legs.iter().find(|l| l.by == By::Tram).unwrap();
    assert_eq!((ride.place, ride.up, ride.length_m), (place("hub-platform"), false, 0.0));
    let walk = points[0].1.distance(ship.zones.iter().find(|z| z.id == "hub-green").unwrap().origin_vec()) / WALK_MPS;
    assert!(ride.time_s > 200.0 && r.time_s < walk * 0.6, "{:.0} s, {:.0} s of it waiting and riding; the walk is {walk:.0} s", r.time_s, ride.time_s);
    // Through the station's opening and the platform's doors, at the platforms' own depth.
    let deep = ways.places[place("hub-platform")].min.y;
    for part in r.line.split(|p| p.y != deep).filter(|part| part.len() > 1) {
        let crossed = walls_crossed(&ship, part, deep);
        assert!(crossed.is_empty(), "the way down there crosses no wall: {crossed:?}");
    }
    let whole = way(1, "hub-green");
    assert_eq!(whole.legs.iter().filter(|l| l.by == By::Tram).count(), 1, "one ride from end to end: {:?}", whole.legs);
    assert!(way(0, "mall").rides().none(), "next door is a walk");
    // Before either door of a car, that is the door you go in by.
    let track = &ship.tram_tracks()[0];
    let town = track.line.calls_at.iter().position(|s| s == "town").unwrap();
    let doors = track.boards_at(town);
    assert_eq!(doors.len(), 2);
    let points: Vec<_> = doors.iter().map(|(on, _)| ("zone:town-platform".to_string(), *on)).collect();
    let (ways, nodes) = Ways::build(&ship, &[], &points);
    for ((on, aboard), n) in doors.iter().zip(&nodes) {
        let r = ways.route(n.unwrap(), Goal::Place(place("hub-green"))).expect("a way from the platform");
        let first = r.line.iter().find(|p| p.distance(*on) > 0.5).unwrap();
        assert!(first.distance(*aboard) < 0.01, "from before the door at {on:?} the way goes to {first:?}");
    }
}

/// WHERE YOU STAND JOINS THE WAYS: a point on Street 17 a few metres from Main Street is in that
/// street, and joined to it, the shortest walk from it to the Commons is the front door's walk less
/// the part through your home and up the street, so shorter than from the front door. Standing in
/// your door corridor, in no place's box, you are at the nearest place.
///
/// Seen red 2026-12-20 with `add_point` joining the new node to nothing: "assertion failed:
/// from_street.walk_s() > 0.0 && ..."; and with `place_near` looking no further than the boxes:
/// "in the doorway you are at your plot or your street: None". And 2026-12-22 with `add_point` joining no
/// door: "from Vec3(0.39999998, 0.0, 31.0) in the doorway to zone:commons, straight on: [...]", its
/// second point (1.0, 0.0, 31.0), back inside.
#[test]
fn where_you_stand_joins_the_ways() {
    let ship = shipped();
    let (mut ways, nodes) = Ways::build(&ship, &[], &[("plot:r0-32-0".to_string(), front_door(&ship))]);
    let street = ways.place_index("zone:street-16").unwrap();
    let p = &ways.places[street];
    let here = Vec3::new((p.min.x + p.max.x) / 2.0, p.min.y, p.min.z + 3.0);
    assert_eq!(ways.place_at(here), Some(street), "a point on the street is in it");
    let you = ways.add_point(street, here);
    let commons = ways.place_index("zone:commons").unwrap();
    let from_street = ways.route(you, Goal::Place(commons)).expect("a walk from the street reaches the Commons");
    let from_door = ways.route(nodes[0].unwrap(), Goal::Place(commons)).unwrap();
    assert!(from_street.length_m < from_door.length_m, "{} m from the street, {} m from the door", from_street.length_m, from_door.length_m);
    assert!(from_street.time_s > 0.0 && (from_street.time_s - from_street.length_m / WALK_MPS).abs() < 1e-3, "a walk's time is its metres at the walking pace");
    // In your door corridor, between your plot and the street, you are in no place's box, and at
    // the nearest of the two.
    let plot = &ship.home_plot().unwrap();
    let gate = Vec3::new(plot.origin.0 - 0.5, plot.origin.1, plot.origin.2 + 31.0);
    assert_eq!(ways.place_at(gate), None, "the door corridor is no place");
    let near = ways.place_near(gate, 2.0).map(|i| ways.places[i].id.as_str());
    assert!(matches!(near, Some("plot:r0-32-0") | Some("zone:street-16")), "in the doorway you are at your plot or your street: {near:?}");
    // From there the way goes straight on, out to the street and in to your home, never back to the
    // step on the other side first.
    let home = ways.place_index("plot:r0-32-0").unwrap();
    for (place, to, x) in [(home, commons, -1.0), (street, home, 1.0)] {
        let at = gate + Vec3::X * x * -0.9;
        let you = ways.add_point(place, at);
        let r = ways.route(you, Goal::Place(to)).expect("a way from the doorway");
        assert!((r.line[1].x - at.x) * x > 0.0, "from {at:?} in the doorway to {}, straight on: {:?}", ways.places[to].id, &r.line[..3]);
    }
}

/// HEADING ONLY FOR THE NEXT TURN GETS YOU THERE (Guide me, rung 3): a body that knows nothing but
/// where `next_turn` points, asking the way again each quarter metre as the guide does
/// (engine/guide.rs), sliding along the walls and the furniture as you do and riding a lift when the
/// turn is over or under it, comes from your front door to every machine of your household in the
/// house and the pod, to the Commons, and back to your door from the pod.
///
/// Seen red 2027-01-01 on the headless walk, with the yard before the pod's roller door counted as the pod: led back in and out again for ever;
/// and out of the town stop's door and in again, with that door counted as one into the yard behind it.
/// Seen red 2026-12-22 with `next_turn` going on to the corner past the reach, and no door joined: "22 of
/// 80 not reached: composter_1: still at Vec3(31.14008, 0.0, 34.40365) after 595 m, heading for ...".
#[cfg(feature = "native")]
#[test]
fn heading_only_for_the_next_turn_gets_you_there() {
    let ship = shipped();
    let door = front_door(&ship);
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let household = crate::machines::MachineHome::load(&data.join("machines/home_cell.ron")).expect("home_cell.ron loads");
    let (things, prints) = crate::finds::things_of(&household, &ship);
    let (mut ways, _) = Ways::build(&ship, &prints, &[]);
    let walls = everyones_walls(&ship);
    let furniture: Vec<WallSegment> = prints.iter().flat_map(|f| f.walls()).collect();
    // From `from` to the point `at` in `place`: how far it walked, or where it stuck.
    let mut follow = |from: Vec3, place: &str, at: Vec3| -> Result<f32, String> {
        let there = ways.place_index(place).ok_or("no such place")?;
        let (mut feet, mut line, mut asked, mut gone) = (from, Vec::new(), None, 0.0);
        // The way's length when it was last asked for, and how far they had walked then.
        let mut told: Option<(f32, f32)> = None;
        for _ in 0..12_000 {
            let on_the_way = go_on(&mut line, feet);
            if (ways.stands_on_a_floor(feet) || !on_the_way) && asked.is_none_or(|a: Vec3| a.distance(feet) > 0.25) {
                let mark = ways.mark();
                let goal = ways.add_point(there, at);
                let here = ways.place_near(feet, 2.0).ok_or(format!("off the ship at {feet:?}"))?;
                let you = ways.add_point(here, feet);
                let r = ways.route(you, Goal::Node(goal));
                ways.rewind(mark);
                let r = r.ok_or(format!("no way from {feet:?}"))?;
                if r.length_m < 2.0 && r.rides().none() {
                    return Ok(gone);
                }
                // Asked for again it is no longer than what was left (crowd_nav/path.rs), but for the walls and the furniture
                // they slid round on the way here.
                if let Some((long, walked)) = told.filter(|(long, walked)| r.length_m > long - (gone - walked) + 1.0) {
                    return Err(format!("sent back at {feet:?}: {:.1} m to go, and {:.1} m were left", r.length_m, long - (gone - walked)));
                }
                told = Some((r.length_m, gone));
                (line, asked) = (r.line, Some(feet));
            }
            let turn = next_turn(&line, 0.6).ok_or("nowhere to head")?;
            let to = Vec3::new(turn.x - feet.x, 0.0, turn.z - feet.z);
            if to.length() <= 0.25 && (turn.y - feet.y).abs() > 1.0 {
                feet.y = turn.y;
                continue;
            }
            // A step at a run, 5 m/s at 60 frames a second, against what stands near.
            let eye = feet + Vec3::Y * EYE_HEIGHT_M;
            let step = eye + to.normalize_or_zero() * to.length().min(5.0 / 60.0);
            let close = |a: f32, b: f32, x: f32| a.min(b) - 2.0 < x && a.max(b) + 2.0 > x;
            let near: Vec<WallSegment> = walls.iter().chain(&furniture).filter(|w| close(w.a.0, w.b.0, eye.x) && close(w.a.1, w.b.1, eye.z)).cloned().collect();
            let next = crate::wall_collision::resolve(eye, step, crate::wall_collision::PLAYER_RADIUS, &near, &[]);
            gone += next.distance(eye);
            feet = Vec3::new(next.x, feet.y, next.z);
        }
        Err(format!("still at {feet:?} after {gone:.0} m, heading for {:?} along {:?}", next_turn(&line, 0.6), &line[..line.len().min(6)]))
    };
    let mut goals: Vec<(String, String, Vec3, Vec3)> = things
        .iter()
        .filter_map(|t| match t.zone.as_str() {
            "home" => Some((t.id.clone(), "plot:r0-32-0".to_string(), door, t.at)),
            "pod-r0-32-0" => Some((t.id.clone(), "zone:pod-r0-32-0".to_string(), door, t.at)),
            _ => None,
        })
        .collect();
    let commons = ship.zones.iter().find(|z| z.id == "commons").expect("the Commons");
    goals.push(("the Commons".to_string(), "zone:commons".to_string(), door, commons.origin_vec() + Vec3::new(5.0, 0.0, 5.0)));
    let bench = things.iter().find(|t| t.id == "pod_workbench").expect("the pod's workbench").at;
    goals.push(("your door from the pod".to_string(), "plot:r0-32-0".to_string(), bench, door));
    // Along the lowest floor to the cargo hall, out at your pod's roller door, and home again.
    let low = ship.lowest.as_ref().expect("a lowest floor");
    let hall = crate::ways::cargo::entrance(&data, low).expect("the cargo hall");
    goals.push(("the cargo hall".to_string(), crate::ways::walk::PLACE.to_string(), door, hall));
    goals.push(("your door from the cargo hall".to_string(), "plot:r0-32-0".to_string(), hall, door));
    // And the town's tram stop: out at the door of its foot to both, and in again.
    let foot = ship.zones.iter().find(|z| z.id == "town-foot").expect("the town stop's foot");
    let in_it = foot.origin_vec() + Vec3::new(foot.body.width - 3.0, 0.0, 4.0);
    goals.push(("the cargo hall from the town's stop".to_string(), crate::ways::walk::PLACE.to_string(), in_it, hall));
    goals.push(("your door from the town's stop".to_string(), "plot:r0-32-0".to_string(), in_it, door));
    goals.push(("the town's stop from the cargo hall".to_string(), "zone:town-foot".to_string(), hall, in_it));
    assert!(goals.len() > 20, "{} places to go", goals.len());
    let lost: Vec<String> = goals.iter().filter_map(|(what, place, from, at)| follow(*from, place, *at).err().map(|e| format!("{what}: {e}"))).collect();
    assert!(lost.is_empty(), "{} of {} not reached:\n{}", lost.len(), goals.len(), lost.join("\n"));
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
    let (mut ways, nodes) = Ways::build(&ship, &prints, &[("plot:r0-32-0".to_string(), door)]);
    let from = nodes[0].expect("your front door joins the ways");
    let shared: Vec<(&str, usize, Vec3)> = things.iter().filter(|t| crate::ring_plots::pod_plot(&t.zone).is_none())
        .filter_map(|t| Some((t.id.as_str(), ways.place_index(&format!("zone:{}", t.zone))?, t.at))).collect();
    assert!(shared.len() > 20, "the shared places hold the ship's machines: {}", shared.len());
    // One at a time, as a person asks: every two of them joined would be 130,000 walks.
    let mut lost = Vec::new();
    for (id, place, at) in &shared {
        let mark = ways.mark();
        let n = ways.add_point(*place, *at);
        if ways.route(from, Goal::Node(n)).is_none() {
            lost.push(*id);
        }
        ways.rewind(mark);
    }
    assert!(lost.is_empty(), "no walk reaches {} of {} machines: {lost:?}", lost.len(), shared.len());
}

/// WHERE A PERSON GOING ALONG A WAY HEADS: the end of the straight stretch they are on, through a door
/// whose mouths lie along it; within the reach of a corner, the point the reach along the way, round it,
/// never the next corner past what stands inside this one; the lift's other end from inside its car or
/// at its door; the way's end when nothing is that far; nowhere for no way. And what they are told of
/// next: the ride after the walk they are on, the ride they are at, nothing on the last walk.
///
/// Seen red 2026-12-22 with `next_turn` going on to the corner past the reach: "0.4 m from a corner, just
/// round it: Some(Vec3(0.4, 0.0, 5.0))".
#[test]
fn a_person_going_along_a_way_heads_for_its_next_turn_and_hears_of_its_next_ride() {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let line = [p(0.0, 0.0, 0.0), p(0.4, 0.0, 0.0), p(0.4, 0.0, 5.0), p(0.4, -18.0, 5.0), p(4.0, -18.0, 5.0)];
    let near = |at: Option<Vec3>, want: Vec3| at.is_some_and(|a| a.distance(want) < 1e-4);
    let turn = next_turn(&line, 0.6);
    assert!(near(turn, p(0.4, 0.0, 0.2)), "0.4 m from a corner, just round it: {turn:?}");
    assert_eq!(next_turn(&line[1..], 0.6), Some(line[2]), "at the corner, the next one");
    assert_eq!(next_turn(&line[2..], 0.6), Some(line[3]), "in the car, its other stop");
    let door = [p(0.4, 0.0, 4.7), line[2], line[3], line[4]];
    assert_eq!(next_turn(&door, 0.6), Some(line[3]), "at the lift, where it goes");
    let doorway = [p(3.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(-1.0, 0.0, 0.0), p(-1.0, 0.0, 8.0)];
    assert_eq!(next_turn(&doorway, 0.6), Some(doorway[3]), "straight on through a door, to the turn past it");
    assert_eq!(next_turn(&line[..2], 0.6), Some(line[1]), "the end, nearer than the reach");
    assert_eq!(next_turn(&[], 0.6), None);
    let leg = |by| Leg { by, place: 0, floor: 0, up: false, length_m: 1.0, time_s: 1.0 };
    let legs = [leg(By::Across), leg(By::Lift), leg(By::Across)];
    assert_eq!((next_leg(&legs), next_leg(&legs[1..]), next_leg(&legs[2..]), next_leg(&[])), (Some(1), Some(0), None, None));
}

/// BETWEEN TWO FLOORS A PERSON GOES ON ALONG THE WAY THEY HAD: riding a lift down, the way starts at
/// their feet and still leads to the lower stop and out; the turn they passed is gone; a metre and a
/// half off it, it is not theirs any more and is left as it was. A way that comes back past itself is
/// not cut short. And only on a floor do feet stand on one: in the house, at the pod's foot of the
/// lift, not 5 m down its shaft, nor a stair's tread up.
///
/// Seen red 2026-12-22 with `go_on` looking all the way along: "still all of it ahead: [Vec3(0.6, 0.0,
/// 1.0), Vec3(0.6, 0.0, 0.0)]".
#[test]
fn between_two_floors_a_person_goes_on_along_the_way_they_had() {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let way = vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, -18.0, 0.0), p(5.0, -18.0, 0.0)];
    let mut line = way.clone();
    assert!(go_on(&mut line, p(1.2, -7.0, 0.1)), "in the car, 7 m down");
    assert_eq!(line, [p(1.0, -7.0, 0.0), way[2], way[3]]);
    let mut off = way.clone();
    assert!(!go_on(&mut off, p(1.0, 0.0, 1.5)) && off == way, "1.5 m off the way: {off:?}");
    // Down one side of a wall and back up the other: beside its start, not near its end.
    let mut back = vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 9.0), p(0.6, 0.0, 9.0), p(0.6, 0.0, 0.0)];
    assert!(go_on(&mut back, p(0.4, 0.0, 1.0)));
    assert_eq!(back.len(), 4, "still all of it ahead: {back:?}");

    let ship = shipped();
    let (ways, _) = Ways::build(&ship, &[], &[]);
    let lift = lifts(&ship).into_iter().find(|l| l.key.0 == "pod-r0-32-0").expect("your pod's lift");
    let (foot, door) = (lift.base, front_door(&ship));
    assert!(ways.stands_on_a_floor(door) && ways.stands_on_a_floor(foot), "in the house and in the pod");
    assert!(!ways.stands_on_a_floor(foot + Vec3::Y * 5.0) && !ways.stands_on_a_floor(door + Vec3::Y * 0.17), "in the shaft, and a tread up");
}

/// WHAT A REQUEST COSTS (a measurement, run by hand: `node scripts/lib-tests.js --crate
/// humanity-ship route::tests::what_a_request_costs --ignored --nocapture`):
/// the way from your front door to the Commons, and the one down your lift to your pod, on the shipped
/// ship with your household's machines in it, the median of five: the first request (the ways built:
/// the door report, every wall, the places' floors, and the navigation mesh of each floor the way is
/// the first to need) and a later one over the kept ways (its points added, the route, the points
/// taken away). Then where the first one's time goes. The
/// figures are recorded in the design's cost table (docs/design/maps-zoom-to-anything.md, 5.11).
#[cfg(feature = "native")]
#[test]
#[ignore = "a measurement, run by hand"]
fn what_a_request_costs() {
    let ship = shipped();
    let door = front_door(&ship);
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let household = crate::machines::MachineHome::load(&data.join("machines/home_cell.ron")).expect("home_cell.ron loads");
    let (_, prints) = crate::finds::things_of(&household, &ship);
    let walk = |ways: &mut Ways, to: &str| {
        let mark = ways.mark();
        let (home, there) = (ways.place_index("plot:r0-32-0").unwrap(), ways.place_index(to).unwrap());
        let you = ways.add_point(home, door);
        assert!(ways.route(you, Goal::Place(there)).is_some());
        ways.rewind(mark);
    };
    for to in ["zone:commons", "zone:pod-r0-32-0"] {
        let (mut first, mut later) = (Vec::new(), Vec::new());
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let (mut ways, _) = Ways::build(&ship, &prints, &[]);
            walk(&mut ways, to);
            first.push(t.elapsed().as_secs_f64() * 1000.0);
            let t = std::time::Instant::now();
            walk(&mut ways, to);
            later.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        for (what, ms) in [("the first request", &mut first), ("a later request", &mut later)] {
            ms.sort_by(f64::total_cmp);
            eprintln!("to {to}, {what}: {:.2} ms median of {:?}", ms[2], ms.iter().map(|m| (m * 100.0).round() / 100.0).collect::<Vec<_>>());
        }
    }
    // What the app adds to a request: the ship's levels (each time), and whether the ship and its
    // machines are still what the ways were made from (once in every 40 steps guided).
    let each = |what: &str, f: &mut dyn FnMut()| {
        let mut ms: Vec<f64> = (0..5).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1000.0 }).collect();
        ms.sort_by(f64::total_cmp);
        eprintln!("{what}: {:.3} ms median", ms[2]);
    };
    each("the ship's levels", &mut || drop(crate::levels::ship_levels(&ship)));
    each("the ship's hash", &mut || drop(ship.ship_hash()));
    each("its machines", &mut || drop(crate::finds::things_of(&household, &ship)));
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
    let (ways, _) = Ways::build(&ship, &prints, &[("plot:r0-32-0".to_string(), door)]);
    let mut built: Vec<String> = Vec::new();
    let mut meshes = 0.0;
    for (i, p) in ways.places.iter().enumerate() {
        for (k, f) in p.floors.iter().enumerate().filter(|(k, _)| ways.meshes[i][*k].is_some()) {
            let input = NavInput { min: (p.min.x, p.min.z), max: (p.max.x, p.max.z), feet_y: f.y, walls: &ways.walls, footprints: &ways.footprints, floor: &ways.ground[i][k], radius: crate::crowd_nav::BODY_RADIUS_M };
            meshes += time(&mut || drop(NavMesh::build(&input)));
            built.push(format!("{} floor {k}", p.id));
        }
    }
    eprintln!("  the door report {doors:.1} ms (with the walls inside it), every wall {walls:.1} ms, the places' floors {floors:.1} ms, {} meshes {meshes:.1} ms ({built:?})", built.len());
}
