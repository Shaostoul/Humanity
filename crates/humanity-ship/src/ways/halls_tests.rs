//! What stands on the lowest floor: that the shipped file fits it, that its pieces close, and what they cost.

use std::collections::BTreeSet;

use glam::Vec3;

use super::*;
use crate::ring_plots::world_ship;
use crate::ship_looks::ShipLooks;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (std::sync::Arc<Lowest>, Halls) {
    let ship = world_ship(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    (ship.lowest.clone().expect("the world ship has a lowest floor"), Halls::load(&data_dir()).unwrap_or_else(|e| panic!("{e}")))
}

/// THE SHIPPED FILE FITS THE SHIP: every look it names is in looks.ron, its floor ends where the road begins, and its lamps
/// give the floor what a good vehicle hall has.
#[test]
fn halls_the_shipped_file_fits() {
    let (low, halls) = shipped();
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    for m in &halls.made_of {
        if let Made::Look(l) = &m.is {
            assert!(looks.looks.iter().any(|r| r.material == *l), "'{}' is made in '{l}', which looks.ron has not", m.id);
        }
    }
    for b in low.road.across.iter().chain(&low.lane.across) {
        assert!(halls.made_of.iter().any(|m| m.is == Made::Look(b.look.clone())), "the roads are laid in '{}', which halls.ron has not", b.look);
    }
    let floor = halls.parts.iter().find(|p| p.of == "floor" && p.on.contains(&On::Hall)).expect("a hall has a floor");
    assert_eq!(floor.x.1, Across::Aft(low.road.wide_m() as f32), "the floor ends at the road");
    let lux = halls.lux(&low);
    assert!((75.0..150.0).contains(&lux), "{lux} lux in the halls");
}

/// WHAT IS WRONG IN THE FILE IS SAID BY NAME.
#[test]
fn halls_that_do_not_fit_are_refused_by_name() {
    let text = std::fs::read_to_string(data_dir().join(HALLS_FILE)).expect("halls.ron");
    for (from, to, says) in [
        ("(of: \"ceiling\", on", "(of: \"cieling\", on", "cieling"),
        ("y: (14.2, 14.3)", "y: (14.3, 14.2)", "ends under where it begins"),
        ("z: At(0.9, 50.4)", "z: At(50.4, 0.9)", "no length round the ring"),
        ("lumens: 20000.0),\n        (of: \"dark\"", "lumens: 20000.0),\n        (of: \"dark\", lumens: 5.0", "is no Lamp"),
    ] {
        assert!(text.contains(from), "the file has changed: {from}");
        let e = Halls::from_ron(&text.replacen(from, to, 1)).expect_err(says);
        assert!(e.contains(says), "{e}");
    }
}

/// A DOZEN OR TWO PIECES ARE THE WHOLE FLOOR round the middle of the ring, each within its budget; and the whole ring has no more than a few
/// hundred, since most of it is alike.
#[test]
fn halls_most_pieces_are_alike_and_each_is_small() {
    let (low, halls) = shipped();
    let blocks = low.floor.plates() / low.floor.per();
    let mut keys = BTreeSet::new();
    for h in 0..low.halls.len() {
        keys.extend((0..blocks).map(|b| halls.key(&low, Space::Hall(h), b, |_, _| false)));
    }
    let of_halls = keys.len();
    for s in 0..low.strips.len() {
        keys.extend((0..blocks).map(|b| halls.key(&low, Space::Strip(s), b, |_, _| false)));
    }
    println!("{of_halls} kinds of hall and {} of strip, of {} pieces", keys.len() - of_halls, blocks as usize * (low.halls.len() + low.strips.len()));
    for space in [Space::Hall(16), Space::Strip(16), Space::Hall(18), Space::Hall(36)] {
        for block in [0, 1] {
            let key = halls.key(&low, space, block, |_, _| false);
            let shapes = halls.shapes(&low, space, block, &key);
            let (corners, triangles) = shapes.values().fold((0, 0), |n, (v, i)| (n.0 + v.len(), n.1 + i.len() / 3));
            println!("{space:?} block {block}: {} meshes, {corners} corners, {triangles} triangles", shapes.len());
            assert!(shapes.len() <= 8 && corners < 60_000, "{space:?}: {} meshes, {corners} corners", shapes.len());
            assert!(shapes.values().all(|(v, i)| i.iter().all(|k| (*k as usize) < v.len())));
        }
    }
    assert!(keys.len() < 700, "{} kinds of piece", keys.len());
}

/// A PIECE ENDS WHERE THE NEXT BEGINS: the floor of a hall's block and the next one's meet at their joint to the millimetre, each
/// seen from its own middle plate.
#[test]
fn halls_floors_meet_at_the_joints() {
    let (low, halls) = shipped();
    let floor_slot = halls.made("floor").expect("a floor");
    let edge = |block: i64, first: bool| {
        let key = halls.key(&low, Space::Hall(16), block, |_, _| false);
        let shapes = halls.shapes(&low, Space::Hall(16), block, &key);
        let at = origin(&low, Space::Hall(16), block);
        // Into the plan's own metres, where every plate lies as it does.
        let pose = low.floor.pose(middle(&low, block));
        let road = halls.made("road").expect("a road");
        let all: Vec<glam::DVec3> = [floor_slot, road].iter().flat_map(|s| shapes[s].0.iter()).filter(|v| v.direction().y > 0.9).map(|v| pose.point(at + Vec3::from(v.position).as_dvec3())).collect();
        let round = |p: &glam::DVec3| p.z.atan2(-p.y);
        let most = all.iter().map(round).fold(if first { f64::MAX } else { f64::MIN }, |a, b| if first { a.min(b) } else { a.max(b) });
        let there: Vec<f64> = all.iter().filter(|p| (round(p) - most).abs() < 1e-7).map(|p| p.y.hypot(p.z)).collect();
        (most, there.iter().sum::<f64>() / there.len() as f64)
    };
    for block in [0, 1, 2] {
        let (end, next) = (edge(block, false), edge(block + 1, true));
        let gap = (end.0 - next.0) * end.1;
        assert!(gap.abs() < 0.02 && (end.1 - next.1).abs() < 0.02, "block {block} ends {gap} m from the next, {} m over it", end.1 - next.1);
    }
}

/// THE LAMPS AND THE RAILS NEAR SOMEBODY are the ones the pieces show: a body at the road's edge in home 1's hall has lamps over
/// it and is held by the rail.
#[test]
fn halls_lamps_and_rails_are_where_they_are_drawn() {
    let (low, halls) = shipped();
    let p = Vec3::new(21.0, low.y as f32 + 1.7, 30.0);
    let lamps = halls.lamps_near(&low, p, 20.0);
    assert!(!lamps.is_empty() && lamps.iter().all(|l| (l.a.y - (low.y as f32)) > 2.0 && l.lumens > 0.0), "{lamps:?}");
    let rail = (24.5 - 1.68) as f32;
    let walls = halls.walls_near(&low, p, 6.0, |_, _| false);
    assert!(walls.iter().any(|w| (w.a.0 - rail).abs() < 0.05 && w.a.1 < 30.0 && w.b.1 > 30.0), "no rail at {rail}: {walls:?}");
    // And home 2's closed pod, one cell on, unless somebody else draws it.
    let by_it = Vec3::new(30.0, low.y as f32 + 1.7, 95.0);
    let pods = |drawn: bool| halls.walls_near(&low, by_it, 8.0, |_, _| drawn).len();
    assert!(pods(false) > pods(true), "{} walls with its pod and {} without", pods(false), pods(true));
}
