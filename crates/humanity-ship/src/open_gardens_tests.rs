//! Tests of open_gardens.rs: whose house a spot is in, and the walk through the gardens.

use super::*;
use crate::ship_structure::{OpenPlots, Plot};
use crate::wall_collision::{door_panel_segment, resolve, ship_wall_segments, WallSegment};

const RADIUS: f32 = 0.3;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The shipped ship, the player's home on r0-30-0, so the homes round it are others'.
fn shipped() -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&data(), Some("r0-30-0")).expect("the shipped ship assembles")
}

/// Somebody walking straight from `a` to `b`, a tenth of a metre a step, as far as they get.
fn walk(a: Vec3, b: Vec3, walls: &[WallSegment]) -> Vec3 {
    let mut p = a;
    for _ in 0..3000 {
        let left = Vec3::new(b.x - p.x, 0.0, b.z - p.z);
        if left.length() < 1e-3 {
            break;
        }
        p = resolve(p, p + left.normalize() * left.length().min(0.1), RADIUS, walls, &[]);
    }
    p
}

fn arrives(a: Vec3, b: Vec3, walls: &[WallSegment]) -> bool {
    let end = walk(a, b, walls);
    (end.x - b.x).hypot(end.z - b.z) < 0.5
}

/// A spot of the home on `plot`, its own metres, at the height of an eye over its ground.
fn at(plot: &Plot, x: f32, z: f32) -> Vec3 {
    plot.home_to_ship(Vec3::new(x, 1.7, z))
}

fn homes(ship: &ShipStructure) -> Vec<&Plot> {
    ship.standing_plots().into_iter().filter(|p| p.kind == "homestead").collect()
}

/// THE GARDEN, THE GRASS AND THE HENS' RUN ARE NO HOUSE, AND EVERY OTHER ROOM IS, in every house design there is.
#[test]
fn the_rooms_are_the_house_and_the_garden_is_not() {
    for id in HomeDesign::built_in_of("homestead") {
        let body = &HomeDesign::built_in_ref(id).expect("a shipped design").body;
        for z in &body.zones {
            let middle = (z.origin.0 + z.size.0 / 2.0, z.origin.2 + z.size.2 / 2.0);
            let open = matches!(z.room_type.as_deref(), Some("garden" | "ranch"));
            assert_eq!(body.indoors(middle.0, middle.1), !open, "{id}: the middle of {}", z.id);
        }
        assert!(body.indoors(33.9, 34.3) && !body.indoors(33.9, 33.6), "{id}: either side of the front wall");
        let doors = outside_doors(body);
        assert!(doors.iter().any(|d| (d.center - Vec3::new(31.5, 0.0, 34.05)).length() < 0.2), "{id}: the front door leads outside");
        assert!(doors.len() >= 3 && doors.iter().all(|d| !d.is_window && d.center.y < 0.1), "{id}: {} doors", doors.len());
    }
}

/// EVERY HOME ON THE SHIP HAS ITS HOUSE WHERE IT WAS DEALT ONE, whichever way round it stands, and a plot nobody knows is all
/// house: the server lets no one onto what it cannot tell.
#[test]
fn a_ships_houses_stand_where_they_were_dealt() {
    let ship = crate::test_homes::ship_with_columns(4);
    let of = ship.plots.iter().map(|p| (p.id.as_str(), p.kind.as_str(), p.origin, p.turned));
    let houses = Houses::of(&data(), &ship.id, of);
    let plots: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind == "homestead").collect();
    assert!(plots.len() > 100 && plots.iter().any(|p| p.turned) && plots.iter().any(|p| !p.turned));
    for p in plots {
        assert!(houses.inside(&p.id, at(p, 31.0, 36.0)), "{}: its living room", p.id);
        assert!(!houses.inside(&p.id, at(p, 15.0, 15.0)) && !houses.inside(&p.id, at(p, 2.5, 44.0)), "{}: its garden and its grass", p.id);
    }
    assert!(houses.inside("r0-9999-0", Vec3::ZERO));
}

/// NO FENCES BETWEEN HOMES (the operator, 2026-12-31: "I can't hop fences."): with nobody's leave somebody walks straight from
/// one street through two gardens to the next street, and along the gardens from home to home; the house's door stays
/// shut to them, and opens when its household lets them in.
#[test]
fn a_body_walks_through_two_gardens_to_the_next_street() {
    let ship = shipped();
    let walls = ship_wall_segments(&ship);
    let homes = homes(&ship);
    let behind = |p: &Plot, q: &Plot| (q.origin.0 - p.origin.0 - p.size.0).abs() < 0.01 && (q.origin.2 - p.origin.2).abs() < 0.01;
    let (mut through, mut along) = (0, 0);
    for p in &homes {
        for q in homes.iter().filter(|q| behind(p, q) && p.turned != q.turned) {
            let (a, b) = (at(p, -3.5, 27.5), at(q, -3.5, 27.5));
            assert!(arrives(a, b, &walls), "from {}'s street through both gardens to {}'s: stopped at {:?}", p.id, q.id, walk(a, b, &walls) - a);
            assert!(arrives(b, a, &walls), "and back");
            through += 1;
        }
        // The home beside it on its street: along the metre of ground between the gardens and the street.
        for q in homes.iter().filter(|q| q.turned == p.turned && (q.origin.0 - p.origin.0).abs() < 0.01 && (q.origin.2 - p.origin.2 - p.size.2).abs() < 0.01) {
            let (a, b) = (Vec3::from(p.origin) + Vec3::new(0.0, 1.7, p.size.2 - 4.0), Vec3::from(q.origin) + Vec3::new(0.0, 1.7, 4.0));
            let off = if p.turned { p.size.0 + 0.5 } else { -0.5 };
            let (a, b) = (a + Vec3::X * off, b + Vec3::X * off);
            assert!(arrives(a, b, &walls), "along the gardens from {} to {}: stopped at {:?}", p.id, q.id, walk(a, b, &walls) - a);
            along += 1;
        }
    }
    assert!(through >= 2 && along >= 2, "{through} pairs back to back and {along} side by side stand round r0-30-0");

    // The front door, half a metre before it: shut to whoever was not let in.
    let front = |ship: &ShipStructure, p: &Plot| {
        let d = at(p, 31.5, 34.05);
        house_doors(ship).into_iter().find(|q| (q.center.x - d.x).hypot(q.center.z - d.z) < 0.3).unwrap_or_else(|| panic!("{} has no front door", p.id))
    };
    for p in homes.iter().filter(|p| p.id != "r0-30-0") {
        let door = front(&ship, p);
        assert!(door.others_only, "{}: its door opens to a stranger", p.id);
        let mut shut = walls.clone();
        assert!(arrives(at(p, 31.5, 31.0), at(p, 31.5, 36.0), &shut), "{}: nothing but its door is in the doorway", p.id);
        shut.push(door_panel_segment(door.center, door.rotation, door.size));
        assert!(!arrives(at(p, 31.5, 31.0), at(p, 31.5, 36.0), &shut), "{}: walked in through the shut door", p.id);
        assert!(!arrives(at(p, 33.0, 31.0), at(p, 33.0, 36.0), &shut), "{}: walked in through the wall", p.id);
        let mut let_in = ship.clone();
        let_in.open = OpenPlots { plots: [p.id.clone()].into_iter().collect(), lit: None };
        assert!(!front(&let_in, p).others_only, "{}: shut to somebody its household let in", p.id);
    }
}

/// WHOEVER WANTS A FENCE HAS ONE: put round the player's own garden it stops the walk, from the home behind and back.
#[test]
fn a_fence_somebody_puts_up_stops_the_walk() {
    let mut design = HomeDesign::built_in("homestead").expect("the homestead");
    for fenced in [false, true] {
        design.body.put_fence(fenced);
        let ship = crate::test_homes::ship_with_columns(4).assemble(design.clone(), "r0-30-0").expect("a home on it");
        let walls = ship_wall_segments(&ship);
        let own = ship.home_plot().expect("its plot");
        let (garden, next) = (at(own, 30.0, 27.5), at(own, 38.0, 27.5));
        assert_eq!(arrives(garden, next, &walls), !fenced, "fenced: {fenced}");
        assert_eq!(arrives(next, garden, &walls), !fenced, "fenced: {fenced}, back again");
    }
}

/// A FENCE COMES AND GOES: round every house design's garden, with the gap where the front walk comes in, and taken away again the
/// home is as it was made, which is no work of its person's own on the house.
#[test]
fn a_fence_comes_and_goes() {
    for id in HomeDesign::built_in_of("homestead") {
        let built = &HomeDesign::built_in_ref(id).expect("a shipped design").body;
        assert!(!built.is_fenced(), "{id} comes with a fence round it");
        let mut body = built.clone();
        body.put_fence(true);
        let fenced = |x: f32, z: f32| {
            let on = |p: f32, a: f32, b: f32| p >= a.min(b) && p <= a.max(b);
            body.open_shell.iter().any(|s| s.part == ShellPart::Fence && s.height == 0.9 && on(x, s.a.0, s.b.0) && on(z, s.a.1, s.b.1))
        };
        assert!(body.is_fenced() && fenced(0.0, 10.0) && fenced(0.0, 45.0) && fenced(34.0, 27.5) && fenced(20.0, 0.0), "{id}: a side has none");
        assert!(!fenced(0.0, 31.0) && !fenced(34.0, 45.0), "{id}: it stands across the front walk, or before the house's back wall");
        assert!(body.same_plan(built), "{id}: a fence counts as a changed house");
        body.put_fence(false);
        assert_eq!(body.open_shell, built.open_shell, "{id}");
    }
}

/// A server, where nobody's home stands round anybody, opens no line and hangs no door.
#[test]
fn a_ship_with_nobody_aboard_opens_nothing() {
    let mut ship = shipped();
    ship.stand = None;
    assert!(house_doors(&ship).is_empty());
    let p = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("r0-32-0").clone();
    assert!(!arrives(at(&p, -3.5, 27.5), at(&p, 3.0, 27.5), &ship_wall_segments(&ship)));
}
