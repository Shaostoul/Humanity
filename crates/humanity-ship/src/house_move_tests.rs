//! Tests of moving house (house_move.rs).

use super::*;

const FIRST: &str = "homestead";
/// Every house of the kind: the ones the neighbours are dealt.
fn houses() -> Vec<(&'static str, HomeDesign)> {
    HomeDesign::built_in_of(FIRST).map(|id| (id, HomeDesign::built_in(id).expect("a shipped design"))).collect()
}

fn house(id: &str) -> HomeDesign {
    HomeDesign::built_in(id).unwrap_or_else(|| panic!("{id} is built in"))
}

/// The one-person household as its file lays it out, in the first house.
fn household() -> MachineHome {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines").join("home_cell.ron");
    MachineHome::load(&path).expect("data/machines/home_cell.ron loads")
}

fn piece(id: &str, machine: &str, at: Vec3, rotation: f32, in_house: &HomeDesign) -> MachineInstance {
    let frame = in_house.machine_frame();
    MachineInstance {
        id: id.into(),
        machine: machine.into(),
        room: String::new(),
        offset: offset_of(frame, at),
        rotation,
        zone: HOME_ZONE_ID.into(),
        screen_source: None,
        screen_size_m: None,
    }
}

/// `home` moved out of `from` into `to`, both as they ship.
fn moved(home: &MachineHome, from: &str, to: &str) -> (MachineHome, Moved) {
    let (mut home, from, to) = (home.clone(), house(from), house(to));
    let said = furnish(&mut home, &household(), &house(FIRST), &from, &from, &to);
    (home, said)
}

/// Where piece `id` of `home`, standing in `design`, is, in home-local metres.
fn at(home: &MachineHome, design: &str, id: &str) -> Vec3 {
    let i = home.all_instances().into_iter().find(|i| i.id == id).unwrap_or_else(|| panic!("{id} is gone"));
    local(house(design).machine_frame(), i.offset)
}

/// Every pair of the home's pieces that stand in one another, and every one that stands in a stair.
fn clashes(home: &MachineHome, design: &HomeDesign) -> Vec<String> {
    let all: Vec<(String, Block)> = blocks(home, design.machine_frame()).into_iter().collect();
    let stairs: Vec<Block> = design.body.structures.iter().filter_map(stair).collect();
    let mut out = Vec::new();
    for (i, (a, ab)) in all.iter().enumerate() {
        out.extend(all[i + 1..].iter().filter(|(_, bb)| ab.meets(bb)).map(|(b, _)| format!("{a} in {b}")));
        out.extend(stairs.iter().filter(|s| s.meets(ab)).map(|_| format!("{a} in the stair")));
    }
    out
}

/// THE HOUSEHOLD FITS EVERY HOUSE: moved out of the first house into each of the others, every piece is
/// there, in the room it says it is in, with nothing out on the grass, and no two stand in one another
/// that did not in the first house. Seen red 2026-12-22 with the houses' own spots not read:
/// "homestead_tower: ["bed_1 in the stair", "nightstand_1 in the stair"]".
#[test]
fn a_new_homes_things_fit_every_house_of_its_kind() {
    let home = household();
    let first = clashes(&home, &house(FIRST));
    let ids = |h: &MachineHome| h.all_instances().into_iter().map(|i| i.id).collect::<std::collections::BTreeSet<_>>();
    let all = houses();
    assert!(all.len() >= 5, "only {} houses", all.len());
    for (id, design) in all {
        let (there, said) = moved(&home, FIRST, id);
        assert_eq!(ids(&there), ids(&home), "{id}: a piece was lost or made");
        assert_eq!(said, Moved::default(), "{id}");
        let new: Vec<String> = clashes(&there, &design).into_iter().filter(|c| !first.contains(c)).collect();
        assert!(new.is_empty(), "{id}: {new:?}");
        for i in there.all_instances().into_iter().filter(|i| i.zone == HOME_ZONE_ID) {
            let stands = room_at(&design, local(design.machine_frame(), i.offset)).map(|z| room_of(&z.id).to_string());
            assert_eq!(stands.as_deref(), Some(i.room.as_str()), "{id}: {} says it is in {}", i.id, i.room);
        }
    }
}

/// THERE AND BACK: a home moved through every house and into the first again is laid out as it was, in the
/// order it was, so nothing drifts however often a person moves. Seen red 2026-12-22 with every piece taken
/// for one the person placed: "homestead: table_1 went from (0.0, 0.0, -3.45) to (-0.29999924, 0.0, -3.5499992)".
#[test]
fn moving_there_and_back_leaves_a_home_as_it_was() {
    let home = household();
    for (id, _) in houses() {
        let (there, _) = moved(&home, FIRST, id);
        let (back, _) = moved(&there, id, FIRST);
        for (a, b) in home.all_instances().iter().zip(back.all_instances()) {
            assert_eq!(a.id, b.id, "{id}: the order changed");
            assert!(near(a.offset, b.offset) && a.rotation == b.rotation && a.room == b.room, "{id}: {} went from {:?} to {:?}", a.id, a.offset, b.offset);
        }
    }
    // The tower's bed is upstairs.
    let (tower, _) = moved(&home, FIRST, "homestead_tower");
    assert!((at(&tower, "homestead_tower", "bed_1").y - 3.0).abs() < 0.01);
}

/// WHAT A PERSON PLACED COMES ALONG: a shelf keeps its place in its greenhouse wherever that stands, what is
/// on a table goes with the table, a chair standing where the new house has its stair stands beside it, and
/// a shelf in the barn is out on the grass of a house with none, clear of everything, and counted. Seen red
/// 2026-12-22 with nothing standing on another piece: "homestead_tower: the clock is at [33.71, 0.55, 36.5],
/// the nightstand at [29.317999, 3, 37.68]".
#[test]
fn what_a_person_placed_comes_along() {
    let first = house(FIRST);
    let mut home = household();
    let tropical = |d: &HomeDesign| d.body.zones.iter().find(|z| z.id == "room-tropical").map(|z| Vec3::new(z.origin.0, 0.0, z.origin.2)).unwrap();
    let in_glass = tropical(&first) + Vec3::new(7.4, 0.0, 0.5);
    home.instances.push(piece("my_shelf", "shelf", in_glass, 0.0, &first));
    let table = at(&home, FIRST, "nightstand_1");
    let top = home.catalog["nightstand"].size.1;
    home.instances.push(piece("my_clock", "thermometer", table + Vec3::new(0.1, top, 0.0), 0.0, &first));
    let stairs = Vec3::new(33.35, 0.0, 37.6);
    home.instances.push(piece("my_chair", "chair", stairs, 0.0, &first));

    for (id, design) in houses() {
        let (there, said) = moved(&home, FIRST, id);
        assert_eq!(said.outside, 0, "{id}");
        let off = at(&there, id, "my_shelf") - tropical(&design) - (in_glass - tropical(&first));
        assert!(off.length() < 0.01, "{id}: the shelf is {off} from its place");
        let (stand, clock) = (at(&there, id, "nightstand_1"), at(&there, id, "my_clock"));
        assert!((clock.y - stand.y - top).abs() < 0.01 && ((clock - stand).length() - (top * top + 0.01).sqrt()).abs() < 0.01, "{id}: the clock is at {clock}, the nightstand at {stand}");
        let mine: Vec<String> = clashes(&there, &design).into_iter().filter(|c| c.contains("my_")).collect();
        assert!(mine.is_empty(), "{id}: {mine:?}");
    }

    // Out of the barn, into a house without one.
    let barn = house("homestead_barn");
    let (mut there, _) = moved(&home, FIRST, "homestead_barn");
    there.instances.push(piece("barn_shelf", "shelf", Vec3::new(24.0, 0.0, 38.0), 0.0, &barn));
    there.instances.push(piece("barn_shelf_2", "shelf", Vec3::new(26.0, 0.0, 38.0), 0.0, &barn));
    let (back, said) = moved(&there, "homestead_barn", FIRST);
    assert_eq!(said.outside, 2);
    for id in ["barn_shelf", "barn_shelf_2"] {
        assert_eq!(room_at(&first, at(&back, FIRST, id)).map(|z| z.id.as_str()), Some("room-grass"), "{id} is at {}", at(&back, FIRST, id));
    }
    let mine: Vec<String> = clashes(&back, &first).into_iter().filter(|c| c.contains("barn_")).collect();
    assert!(mine.is_empty(), "{mine:?}");
}

/// A GRID A PERSON LAID OUT stays a grid where its room keeps its size, and comes apart into the same pieces,
/// by the same names, where its cells have to go different ways. Seen red 2026-12-22 with every grid moved by
/// its first cell: "the grid came apart".
#[test]
fn a_grid_keeps_its_pieces_when_its_room_changes_shape() {
    let first = house(FIRST);
    let mut home = household();
    let rows = |room: &str, at: Vec3, prefix: &str| MachineArray {
        machine: "chair".into(),
        room: room.into(),
        origin: offset_of(first.machine_frame(), at),
        rows: 2,
        cols: 2,
        spacing: (10.0, 16.0),
        rotation: 0.0,
        id_prefix: prefix.into(),
        zone: HOME_ZONE_ID.into(),
    };
    // Its corners by the four corners of the open grass, which is 13 x 21 m here and 21 x 13 in the long house.
    home.arrays.push(rows("room-grass", Vec3::new(1.5, 0.0, 36.0), "lawn"));
    let (there, said) = moved(&home, FIRST, "homestead_long");
    assert_eq!(said.outside, 0);
    assert!(!there.arrays.iter().any(|a| a.id_prefix == "lawn"), "the grid came apart");
    let long = house("homestead_long");
    for n in 0..4 {
        let p = at(&there, "homestead_long", &format!("lawn_{n}"));
        assert_eq!(room_at(&long, p).map(|z| z.id.as_str()), Some("room-grass"), "lawn_{n} is at {p}");
    }
    assert!(there.arrays.iter().any(|a| a.id_prefix == "warm_bed"), "the beds stay a grid");
}
