//! Tests of garden_edge.rs: the walk through the gardens, and the fence somebody puts round their own.

use super::*;
use crate::door_panels::ship_panel_placements;
use crate::ship_structure::{HomeDesign, OpenPlots, Plot, ShipStructure};
use crate::wall_collision::{door_panel_segment, resolve, ship_wall_segments, WallSegment};
use glam::Vec3;

const RADIUS: f32 = 0.3;

/// EVERY GATE IN A FENCE IS A GATE: the hens' runs had the front door of a house in their fences, so a run looked like a shed.
#[test]
fn every_gate_in_a_fence_is_a_gate() {
    let mut gates = 0;
    for id in HomeDesign::built_in_of("homestead") {
        let design = HomeDesign::built_in(id).expect("a shipped design");
        for w in design.body.walls.iter().filter(|w| w.part == ShellPart::Fence) {
            for o in w.openings.iter().filter(|o| o.kind == crate::home_structure::OpeningKind::Door) {
                assert_eq!(o.style, "gate", "{id}: the fence from {:?} to {:?}", w.a, w.b);
                gates += 1;
            }
        }
    }
    assert!(gates >= 5, "{gates} gates in the shipped homes");
}

/// The shipped ship, the player's home on r0-30-0, so the homes round it are others'.
fn shipped() -> ShipStructure {
    ShipStructure::load_and_assemble_shipped(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), Some("r0-30-0")).expect("the shipped ship assembles")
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
    let view = crate::neighbours::neighbour_view(&ship);
    let own = ship.corridors.iter().find(|c| ship.is_plot_door(c)).and_then(|c| ship.corridor_geometry(c).expect("the front walk resolves").ground);
    let ground = |p: &Plot| view.on_plot(&p.id).map_or(own, |n| n.tube.as_ref().and_then(|t| t.ground)).unwrap_or_else(|| panic!("{} is not open to its street", p.id));
    for p in &homes {
        for q in homes.iter().filter(|q| behind(p, q) && p.turned != q.turned) {
            let (a, b) = (at(p, -3.5, 27.5), at(q, -3.5, 27.5));
            assert!(arrives(a, b, &walls), "from {}'s street through both gardens to {}'s: stopped at {:?}", p.id, q.id, walk(a, b, &walls) - a);
            assert!(arrives(b, a, &walls), "and back");
            through += 1;
        }
        // The home beside it on its street: along the metre of ground between the gardens and the street.
        for q in homes.iter().filter(|q| q.turned == p.turned && (q.origin.0 - p.origin.0).abs() < 0.01 && (q.origin.2 - p.origin.2 - p.size.2).abs() < 0.01) {
            // Where hens' run stands on the street at the line, the way goes round it by the street.
            let (here, there) = (ground(p), ground(q));
            if here.hi < q.origin.2 - 0.01 || there.lo > q.origin.2 + 0.01 {
                continue;
            }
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
        ship_panel_placements(ship).into_iter().find(|q| q.into.is_some() && (q.center.x - d.x).hypot(q.center.z - d.z) < 0.3).unwrap_or_else(|| panic!("{} has no front door", p.id))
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

/// NO LINE NOBODY CAN SEE: the garden at the row kept free for the stream ends at a meadow, and somebody walks over it to the next
/// street and back (until 2027-01-01 nothing stood there, and the walk ended at the garden's edge before an open field).
#[test]
fn a_body_walks_from_the_last_garden_over_the_meadow() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-34-2")).expect("the shipped ship assembles");
    let walls = ship_wall_segments(&ship);
    let meadow = |p: &Plot| ship.plots.iter().find(|q| q.kind.starts_with("meadow") && (q.origin.0 - p.origin.0 - p.size.0).abs() < 0.01 && (q.origin.2 - p.origin.2).abs() < 0.01);
    let mut over = 0;
    for p in homes(&ship) {
        let Some(q) = meadow(p).filter(|q| q.turned && !p.turned) else { continue };
        let (a, b) = (at(p, -3.5, 27.5), at(q, -3.5, 27.5));
        assert!(arrives(a, b, &walls), "from {}'s street over {} to the next: stopped at {:?}", p.id, q.id, walk(a, b, &walls) - a);
        assert!(arrives(b, a, &walls), "and back");
        over += 1;
    }
    assert!(over >= 2, "{over} homes round r0-34-2 have a meadow behind them");
}

/// And so behind every home there is: another home, or ground people walk on, or a town centre's place, or the herds' fence.
#[test]
fn something_stands_behind_every_garden() {
    use crate::home_cells::PlotKey;
    use crate::ship_gen::CellKind;
    let data = crate::ship_gen::GenData::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the generator's data");
    let ship = shipped();
    let cols = ship.rings[0].cols;
    let kinds: std::collections::HashMap<(u64, u64), CellKind> = {
        let order = &data.orders.iter().find(|(id, _)| *id == ship.id).expect("the ship's order").1;
        crate::ship_gen::generate(&ship.id, order, &data.rules, &data.bow).rings[0].grid.cell_kinds(&data.rules).into_iter().collect()
    };
    let stands: std::collections::HashSet<PlotKey> = ship.plots.iter().filter_map(|p| crate::ring_plots::cell_of(&p.id)).collect();
    let mut meadows = 0;
    for p in ship.plots.iter().filter(|p| p.kind == "homestead") {
        let key = PlotKey::of(&p.id).expect("a home names its cell");
        let cell = (key.row ^ 1, key.column(cols).expect("on the ring"));
        let behind = kinds[&cell];
        let held = stands.contains(&PlotKey::at(0, cell.0, cell.1, cols));
        assert!(held || matches!(behind, CellKind::Centre(_) | CellKind::Grass(_)), "nobody can walk on behind {}, where there is {behind:?}", p.id);
        meadows += usize::from(matches!(behind, CellKind::Kept(_)));
    }
    assert!(meadows >= 30, "{meadows} homes lie at the stream's row");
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
