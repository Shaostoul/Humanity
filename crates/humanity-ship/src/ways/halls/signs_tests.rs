//! The signs of the lowest floor: that they lead where they say, and are read the right way round.

use super::*;
use crate::ring_plots::world_ship;

fn aboard() -> (Lowest, Halls, Signs, Vec3) {
    let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let low = Lowest::clone(world_ship(&data).unwrap_or_else(|e| panic!("{e}")).lowest.as_ref().expect("a lowest floor"));
    let halls = Halls::load(&data).unwrap_or_else(|e| panic!("{e}"));
    let signs = Signs::load(&data, &halls).unwrap_or_else(|e| panic!("{e}"));
    let cargo = crate::ways::cargo::entrance(&data, &low).expect("the cargo hall");
    (low, halls, signs, cargo)
}

/// Whoever follows the boards from any hall, avenue by avenue, comes to the cargo hall, and to a tram.
#[test]
fn halls_the_boards_lead_to_the_cargo_hall_and_to_a_tram() {
    let (low, _, _, cargo) = aboard();
    let leads = Signs::leads(&low, cargo);
    assert!(leads.iter().filter(|l| l.0 == "tram").count() >= 2, "{leads:?}");
    let blocks = low.floor.plates() / low.floor.per();
    for what in ["cargo", "tram"] {
        for start in 0..low.halls.len() {
            for (block, way) in [(0, 0), (1, 1), (2, 0), (-3, 1)] {
                let (mut hall, mut block, mut way, mut there) = (start, block, way, false);
                for _ in 0..blocks as usize + low.halls.len() {
                    if leads.iter().any(|l| l.0 == what && l.1 == hall && crate::ways::halls::block_of(&low, low.floor.nearest(low.floor.plate_at(l.2))) == low.floor.nearest(block * low.floor.per()).div_euclid(low.floor.per())) {
                        there = true;
                        break;
                    }
                    let says = Signs::says(&low, &leads, hall, block);
                    let Some((_, arrow)) = says[way].iter().find(|r| r.0 == what) else {
                        // Nothing ahead: who turns round is told.
                        assert!(says[1 - way].iter().any(|r| r.0 == what), "hall {hall} block {block}: no board says {what}");
                        way = 1 - way;
                        continue;
                    };
                    let on = if way == 0 { 1 } else { -1 };
                    match arrow {
                        Arrow::On => block += on,
                        // Left is aft for who goes on round the ring; they come out in the next hall and see its boards again.
                        _ => hall = if (*arrow == Arrow::Left) == (way == 0) { hall + 1 } else { hall - 1 },
                    }
                }
                assert!(there, "from hall {start} the boards never come to {what}");
            }
        }
    }
}

/// A number on a wall is read from left to right by who looks at it, and a board's face is toward who comes.
#[test]
fn halls_a_sign_is_read_from_its_front() {
    let (low, halls, signs, cargo) = aboard();
    let hall = low.middle_hall;
    let says = Signs::says(&low, &Signs::leads(&low, cargo), hall, 0);
    let shapes = signs.shapes(&halls, &low, hall, 0, &says);
    let faces: usize = shapes.values().map(|(_, i)| i.len() / 3).sum();
    assert!((200..30_000).contains(&faces), "{faces} faces");
    for (v, ix) in shapes.values() {
        for t in ix.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(v[i as usize].position));
            let n = (b - a).cross(c - a);
            assert!(n.length() < 1e-9 || n.dot(Vec3::from(v[t[0] as usize].normal)) > 0.0, "a face looks backward at {a:?}");
        }
    }
}
