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

/// WHAT FITS IS SAID WHERE A LANE BEGINS: over the door it goes in by, in the hall it leaves and not where it comes out.
#[test]
fn halls_a_lane_s_door_says_how_high_and_how_heavy() {
    let (low, halls, signs, _) = aboard();
    let none: Says = [Vec::new(), Vec::new()];
    // (Every paint is in one mesh, and tells its colour by where it looks in the picture of them.)
    let (slot, red) = halls.goes_in(&signs.limits.ring);
    let over = |hall: usize, block: i64| {
        let shapes = signs.shapes(&halls, &low, hall, block, &none, &Vec::new());
        shapes.get(&slot).map_or(0, |(v, _)| v.iter().filter(|v| Some(v.uv) == red).count())
    };
    let (mut with, last) = ([0, 0], low.halls.len() - 1);
    for block in 0..low.floor.plates() / low.floor.per() {
        for n in crate::ways::halls::plates(&low, block) {
            let Under::Lane { aft } = low.under(n) else { continue };
            with[usize::from(aft)] += 1;
            let (enters, ends) = if aft { (0, last) } else { (last, 0) };
            assert!(over(enters, block) > 0 && over(ends, block) == 0, "block {block}: a lane that runs {} says nothing where it begins", if aft { "aft" } else { "fore" });
        }
    }
    assert!(with.iter().all(|n| *n > 10), "{with:?} lanes looked at");
}

/// WHAT A LIMIT SAYS STANDS INSIDE ITS RED RING, every corner of it: seen in the game on 1 Jan 2027, "8.5 m" and "185 t" ran over it.
#[test]
fn signs_a_limit_is_written_inside_its_ring() {
    let (_, _, signs, _) = aboard();
    for says in ["8.5 m", "12.5 m", "185 t", "24 t", "3 t"] {
        let (tall, long) = (signs.tall_in_the_ring(says), signs.long(says));
        assert!(long > 0.9, "{says}: {long}");
        let corner = (0.5 * tall).hypot(0.5 * tall * long);
        assert!(corner < RING - signs.stroke * 0.5, "{says}, {tall} tall, reaches {corner}");
        assert!(tall > 0.14, "{says} is only {tall} tall");
    }
}

/// A number on a wall is read from left to right by who looks at it, and a board's face is toward who comes.
#[test]
fn halls_a_sign_is_read_from_its_front() {
    let (low, halls, signs, cargo) = aboard();
    let hall = low.middle_hall;
    let says = Signs::says(&low, &Signs::leads(&low, cargo), hall, 0);
    // Every door to a tram has its picture over it, in one hall's wall and block alone.
    let blocks = 0..low.floor.plates() / low.floor.per();
    let stops: Vec<_> = blocks.flat_map(|b| (0..low.halls.len()).map(move |h| (h, b))).filter_map(|(h, b)| Some((h, b, Signs::stops(&low, h, b))).filter(|s| !s.2.is_empty())).collect();
    assert_eq!(stops.iter().map(|s| s.2.len()).sum::<usize>(), low.through.len(), "{stops:?}");
    let (at, block, doors) = stops.first().expect("a door to a tram");
    let with = signs.shapes(&halls, &low, *at, *block, &says, doors);
    let count = |s: &Shapes| s.values().map(|(v, _)| v.len()).sum::<usize>();
    assert!(count(&with) > count(&signs.shapes(&halls, &low, *at, *block, &says, &Vec::new())), "no picture over the door");
    let mut shapes = signs.shapes(&halls, &low, hall, 0, &says, &Vec::new());
    for (k, (v, ix)) in with {
        let (into, iix) = shapes.entry(k).or_default();
        let base = into.len() as u32;
        into.extend(v);
        iix.extend(ix.iter().map(|i| base + i));
    }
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
