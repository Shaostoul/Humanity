use super::*;
use crate::ship_structure::ShipStructure;

fn shipped() -> ShipStructure {
    ShipStructure::load_ship_file(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship loads")
}

/// A change to a ship, by name.
type Change = (&'static str, fn(&mut ShipStructure));

/// The first place that has what `wanted` looks for in its body.
fn place(ship: &mut ShipStructure, wanted: fn(&HomeStructure) -> bool) -> &mut ShipZone {
    ship.zones.iter_mut().find(|z| wanted(&z.body)).expect("the ship has such a place")
}

fn with_floor(ship: &mut ShipStructure) -> &mut ShipZone {
    place(ship, |b| !b.floors.is_empty())
}

fn with_door(ship: &mut ShipStructure) -> &mut Opening {
    let walls = &mut place(ship, |b| b.walls.iter().any(|w| !w.openings.is_empty())).body.walls;
    walls.iter_mut().find_map(|w| w.openings.first_mut()).expect("a door")
}

/// A piece of the ship of one of `kinds`, in one of its places or in the pods under the homes.
fn piece(ship: &mut ShipStructure, kinds: &[StructureKind]) -> Option<&mut PlacedStructure> {
    let bodies = ship.zones.iter_mut().map(|z| &mut z.body).chain(ship.pod.iter_mut().map(|p| &mut p.body));
    bodies.flat_map(|b| b.structures.iter_mut()).find(|p| structure_type(&p.type_id).is_some_and(|t| kinds.contains(&t.kind)))
}

/// WHAT SHUTS NOBODY OUT. The newest ship and the released game's differed in the names of some shops and in fittings
/// (2027-01-01), and nobody with the released game could come in. Seen red with the fingerprint over the whole written ship:
/// each of these was another ship.
#[test]
fn names_looks_and_lamps_are_the_same_ship() {
    let ship = shipped();
    let (frame, built) = (ship.ship_hash(), ship.built_hash());
    let changes: [Change; 7] = [
        ("a place's name", |s| s.zones[0].label = "Another name".into()),
        ("what a place is for", |s| s.zones[0].purpose = "another purpose".into()),
        ("a neighbourhood's name", |s| s.plots[0].neighbourhood = "Another".into()),
        ("what a wall is made of", |s| place(s, |b| !b.walls.is_empty()).body.walls[0].material += 1),
        ("a floor's name", |s| with_floor(s).body.floors[0].label = Some("Another".into())),
        ("a place's lamps", |s| place(s, |b| !b.lights.is_empty()).body.lights.clear()),
        ("the order of the places", |s| s.zones.reverse()),
    ];
    for (what, change) in changes {
        let mut other = ship.clone();
        change(&mut other);
        assert_eq!((other.ship_hash(), other.built_hash()), (frame.clone(), built.clone()), "{what} shuts people out");
        assert!(!built_otherwise(&ship, &other.named()), "{what} is told as a wall that stands elsewhere");
    }
}

/// A WALL OR A DOOR THAT STANDS ELSEWHERE lets people in, and is told. Seen red with walls counted for the frame.
#[test]
fn walls_and_doors_let_people_in_and_are_told() {
    let ship = shipped();
    let mut changes: Vec<Change> = vec![
        ("a wall moved", |s| place(s, |b| !b.walls.is_empty()).body.walls[0].a.0 += 1.0),
        ("a wall gone", |s| drop(place(s, |b| !b.walls.is_empty()).body.walls.remove(0))),
        ("a door moved", |s| with_door(s).at += 0.5),
        ("a door locked", |s| with_door(s).locked ^= true),
    ];
    let guards = [StructureKind::Wall, StructureKind::Guard, StructureKind::Handrail];
    if piece(&mut ship.clone(), &guards).is_some() {
        changes.push(("a guard moved", |s| piece(s, &[StructureKind::Wall, StructureKind::Guard, StructureKind::Handrail]).expect("a guard").pos.0 += 1.0));
    }
    for (what, change) in changes {
        let mut other = ship.clone();
        change(&mut other);
        assert_eq!(other.ship_hash(), ship.ship_hash(), "{what} shuts people out");
        assert!(built_otherwise(&ship, &other.named()), "{what} is not told");
    }
}

/// WHAT ONE STANDS ON AND RIDES MUST BE THE SAME, or somebody walks in the air.
#[test]
fn what_one_stands_on_and_rides_is_the_frame() {
    let ship = shipped();
    let changes: [Change; 11] = [
        ("a place moved", |s| s.zones[0].origin.0 += 1.0),
        ("a place made wider", |s| s.zones[0].body.width += 1.0),
        ("a place gone", |s| drop(s.zones.remove(0))),
        ("a floor higher", |s| with_floor(s).body.floors[0].top += 0.5),
        ("a lift moved", |s| piece(s, &[StructureKind::Elevator]).expect("a lift").pos.0 += 1.0),
        ("a passage moved", |s| s.corridors[0].lat += 1.0),
        ("a plot moved", |s| s.plots[1].origin.2 += 1.0),
        ("a plot turned", |s| s.plots[1].turned ^= true),
        ("a tram that stands longer", |s| s.trams[0].running.stand_s += 1.0),
        ("another ring", |s| s.floor.as_mut().expect("the ring's floor").radius_m += 1.0),
        ("a lower road", |s| std::sync::Arc::make_mut(s.lowest.as_mut().expect("the lowest floor")).y -= 1.0),
    ];
    for (what, change) in changes {
        let mut other = ship.clone();
        change(&mut other);
        assert_ne!(other.ship_hash(), ship.ship_hash(), "{what}, and people would still meet");
    }
}

/// Whichever plot the player's home stands on, the ship is the same one, its walls included.
#[test]
fn a_home_on_a_plot_changes_neither() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = shipped();
    let with_home = ShipStructure::load_and_assemble_shipped(&data, Some("r0-30-0")).expect("a home on a plot");
    assert_eq!(with_home.named(), ship.named());
    assert_eq!(ShipPlots::of_ship(&ship).named(), ship.named(), "the server says it as the game works it out");
}

/// NOBODY ENDS INSIDE A WALL. Somebody whose ship still has a wall where the server's has open floor arrives where the server stands
/// them, in the middle of that wall: their own game puts them beside it, and they can walk on. Here a wall, each thicker than the
/// last, stands through a dozen of the spots people arrive on, and they meet on the same ship all the same.
///
/// Seen red 2027-01-02 with the body left where it was put: "0 m from the wall it stands in".
#[test]
fn whoever_arrives_inside_a_wall_of_their_own_ship_stands_beside_it() {
    use crate::wall_collision::{resolve, PLAYER_RADIUS};
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (server, mut theirs) = (ShipPlots::load(&data).expect("the server's ship"), shipped());
    // So far from each other that no two of the walls stand in each other's way.
    let mut spots: Vec<glam::Vec3> = Vec::new();
    for s in &server.arrivals.spots {
        if spots.len() < 12 && spots.iter().all(|t| t.distance(*s) > 8.0) {
            spots.push(*s);
        }
    }
    assert!(spots.len() > 5, "only {} spots far enough apart", spots.len());
    let town = theirs.zone_index("town-centre").expect("the first town");
    let (origin, like) = (theirs.zones[town].origin, theirs.zones[town].body.walls[0].clone());
    let floor = spots[0].y - crate::ship_structure::SPAWN_EYE_HEIGHT_M - origin.1;
    for (i, s) in spots.iter().enumerate() {
        let (x, z) = (s.x - origin.0, s.z - origin.2);
        let (dx, dz) = [(1.5, 0.0), (0.0, 1.5), (1.0, 1.0)][i % 3];
        let wall = InteriorWall { a: (x - dx, z - dz), b: (x + dx, z + dz), base: floor, height: 3.0, openings: Vec::new(), thickness: Some(0.1 + 0.05 * i as f32), ..like.clone() };
        theirs.zones[town].body.walls.push(wall);
    }
    assert_eq!(theirs.ship_hash(), server.ship_hash, "they come in");
    let walls = crate::wall_collision::ship_wall_segments(&theirs);
    for s in &spots {
        let at = resolve(*s, *s, PLAYER_RADIUS, &walls, &[]);
        let gap = |w: &crate::wall_collision::WallSegment| {
            let (a, b, p) = (glam::Vec2::from(w.a), glam::Vec2::from(w.b), glam::vec2(at.x, at.z));
            let along = if a == b { 0.0 } else { ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0) };
            p.distance(a + (b - a) * along) - w.half_thickness
        };
        let near = walls.iter().filter(|w| w.stops_body(at.y)).map(gap).fold(f32::INFINITY, f32::min);
        assert!(near > PLAYER_RADIUS - 0.02, "{near} m from the wall it stands in, at {at}");
        assert!(at.distance(*s) < 2.0, "put {} m away from where they arrived", at.distance(*s));
    }
}
