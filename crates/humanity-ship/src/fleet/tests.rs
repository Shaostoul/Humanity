//! The made-up fleet: a ship's number makes it, the list ends where the people do, the generator builds every ship, and in a
//! day no two meet.

use std::collections::HashMap;
use std::path::Path;

use glam::{DMat3, DVec3};

use super::*;
use crate::ship_gen::{generate, load_orders, GenData};
use crate::station::orbit;

const DATA: &str = concat!(env!("HUMANITY_REPO_ROOT"), "/data");

fn shipped() -> (TestFleet, GenData) {
    let gen = GenData::load(Path::new(DATA)).expect("the generator's data");
    (TestFleet::load(Path::new(DATA), &gen.rules).expect("the test fleet"), gen)
}

/// Our own ship's circle: one turn of the Earth.
fn circle_m() -> f64 {
    orbit::axis_from_period(orbit::REAL_SECONDS_PER_DAY, orbit::MU_EARTH)
}

/// SHIP N IS MADE FROM N AND NOTHING ELSE: made alone it is the one in the list, a shorter list is the first of a longer one,
/// so turning the switch from 10 to all moves nobody, and the first of all is ours.
#[test]
fn a_ship_alone_is_the_ship_of_that_number_in_the_list() {
    let (file, _) = shipped();
    let list = Fleet::made_up(&file, 3000);
    assert_eq!(list, Fleet::made_up(&file, 3000));
    let few = Fleet::made_up(&file, 10);
    assert_eq!((&few.ships[..], few.ships.len()), (&list.ships[..10], 10));
    for i in [0, 1, 2, 73, 2999] {
        let there = list.ships[i];
        assert_eq!(file.record(i as u64 + 1, there.place_m()), there, "ship {}", i + 1);
    }
    let ours = list.ships[0];
    assert_eq!((ours.state, ours.place_cm, ours.kind()), (state::OURS, [0; 3], Kind { pairs: 8, length: 3, disc: 4 }));
    assert!(list.ships[1..].iter().all(|s| s.state == state::MADE_UP && s.place_cm != [0; 3]));
    // Nearest places first.
    let out = |s: &ShipRecord| DVec3::new(s.place_m().x, s.place_m().y, s.place_m().z / file.cloud.along).length();
    assert!(out(&list.ships[1]) < out(&list.ships[500]) && out(&list.ships[500]) < out(&list.ships[2999]));
}

/// Our own ship in this file is the one the game has, with as many people as its homes feed. (The spec sheet's 126,000 are
/// from before the eight town centers and the rows kept for the race track, the sea and the stream took 1,144 homes.)
#[test]
fn ship_1_is_ours() {
    let (file, gen) = shipped();
    let orders = load_orders(Path::new(DATA)).unwrap();
    let own = &orders.iter().find(|(id, _)| id == "steel_ship").expect("our own order").1;
    let made = file.orders(file.kind(OUR_NUMBER), 0);
    assert_eq!(made.len(), 1);
    assert_eq!(Order { name_key: own.name_key.clone(), ..made[0].1.clone() }, *own);
    let people = file.people(file.kind(OUR_NUMBER));
    assert!((people as f64 / 120_700.0 - 1.0).abs() < 0.03, "{people} people");
    assert_eq!(generate("ours", own, &gen.rules, &gen.bow).figures.homes, file.homes(file.kind(OUR_NUMBER)));
}

/// THE LIST ENDS WHERE THE PEOPLE DO, AND ITS LAST SHIP IS AS ANY OTHER. The crews come to the file's number with the last
/// ship and not before; every thousand in a row, the first, the middle and the last among them, has the same people a ship
/// on the whole, the same share of ships with rings in rings, of discs out alone and of sails; and a ship says nothing of
/// the next one.
#[test]
fn the_list_ends_at_eight_billion_people_and_never_drifts() {
    let (file, _) = shipped();
    let n = u64::from(file.ships());
    let ships: Vec<ShipRecord> = (1..=n).map(|i| file.record(i, DVec3::X)).collect();
    let people: Vec<f64> = ships.iter().map(|s| file.people(s.kind()) as f64).collect();
    let all: f64 = people.iter().sum();
    assert!(all >= 8.0e9 && all - people[people.len() - 1] < 8.0e9, "{all} people on {n} ships");
    println!("{n} ships, {:.0} people a ship, {:.0} km each in the middle", all / n as f64, file.cloud.apart_m(file.ships()) / 1e3);
    let counts = |of: &dyn Fn(&ShipRecord) -> bool| ships.iter().map(|s| f64::from(u8::from(of(s)))).collect::<Vec<f64>>();
    let what: [(&str, Vec<f64>, f64); 5] = [
        ("people", people.clone(), 0.15),
        ("rings in rings", counts(&|s| s.pairs.count_ones() > 1), 0.2),
        ("discs out alone", counts(&|s| s.pairs == 0), 0.45),
        ("sails", counts(&|s| s.has(parts::SAIL)), 0.15),
        ("the widest rings", counts(&|s| s.pairs >> 3 == 1), 0.2),
    ];
    for (what, of, off) in &what {
        let mean = of.iter().sum::<f64>() / n as f64;
        for (i, thousand) in of.chunks_exact(1000).enumerate() {
            let here = thousand.iter().sum::<f64>() / 1000.0;
            assert!((here / mean - 1.0).abs() < *off, "{what} in thousand {i}: {here} against {mean} on the whole");
        }
        println!("{what}: {mean:.3} a ship");
    }
    // Next to each other: as often alike as two from anywhere, and no larger one after a larger one.
    let mut kinds: HashMap<Kind, f64> = HashMap::new();
    ships.iter().for_each(|s| *kinds.entry(s.kind()).or_default() += 1.0 / n as f64);
    let chance: f64 = kinds.values().map(|share| share * share).sum();
    let alike = ships.windows(2).filter(|s| s[0].kind() == s[1].kind()).count() as f64 / n as f64;
    assert!((alike / chance - 1.0).abs() < 0.12, "{alike} of neighbours are alike, {chance} by chance");
    let mean = all / n as f64;
    let (with, own) = people.windows(2).fold((0.0, 0.0), |(w, o), p| (w + (p[0] - mean) * (p[1] - mean), o + (p[0] - mean).powi(2)));
    assert!((with / own).abs() < 0.015, "neighbours go together: {}", with / own);
    let looks: std::collections::HashSet<[u8; 12]> = ships.windows(2).filter(|s| s[0].to_bytes()[20..] == s[1].to_bytes()[20..]).map(|s| s[0].to_bytes()[20..].try_into().unwrap()).collect();
    assert!(looks.len() < 20, "{} ships look just like the next one", looks.len());
}

/// Every order the file can make is one the generator builds as written.
/// Seen red 2026-12-26 with the rings' lengths in steps of one pair of rows: "59 refused", every one a glass roof whose last
/// hall had four pairs left to span.
#[test]
fn the_generator_builds_every_ship_the_file_can_make() {
    let (file, gen) = shipped();
    let kinds = file.every_kind();
    assert_eq!(kinds.len(), 4 + 15 * 3 * 2);
    let mut asked = std::collections::HashSet::new();
    let refused: Vec<String> = kinds
        .iter()
        .flat_map(|k| file.orders(*k, 0))
        .filter(|(_, o)| asked.insert(format!("{o:?}")))
        .filter_map(|(_, o)| {
            let plan = generate("test_fleet", &o, &gen.rules, &gen.bow);
            (!plan.refusals.is_empty()).then(|| format!("{:?}, {:?}, {:?}: {:?}", o.size, o.head, o.tail, plan.refusals))
        })
        .collect();
    assert!(asked.len() >= 24, "{} orders", asked.len());
    assert!(refused.is_empty(), "{} refused:\n{}", refused.len(), refused.join("\n"));
}

/// What a record says of a ship is what the generator makes of its orders: the shape drawn from the 32 bytes far off and
/// the plan built near by are the same ship. Every pair of rings stands inside the next with room to spare, about one waist.
#[test]
fn a_record_says_what_the_plans_of_its_orders_are() {
    let (file, gen) = shipped();
    for kind in file.every_kind() {
        let ship = ShipRecord { pairs: kind.pairs, length: kind.length, disc: kind.disc, ..Default::default() };
        let plans: Vec<_> = file.orders(kind, 0).iter().map(|(_, o)| generate("test_fleet", o, &gen.rules, &gen.bow)).collect();
        let named = |what: &str| plans[0].parts.iter().any(|p| p.id.starts_with(what));
        assert_eq!(named("stern_disc"), ship.disc > 0, "the disc of {kind:?}");
        if kind.pairs == 0 {
            assert_eq!((file.homes(kind), plans.len()), (0, 1));
            continue;
        }
        assert_eq!(named("spine."), file.spined(kind), "the spine of {kind:?}");
        assert_eq!(named("head."), file.spined(kind), "the mast of {kind:?}");
        assert_eq!(plans.len(), kind.pairs.count_ones() as usize);
        for ((_, ring), plan) in file.rings_of(kind).zip(&plans) {
            assert_eq!(plan.rings.len(), 2);
            assert!((plan.rings[0].radius_m - ring.radius_m).abs() < 1e-6, "{} against {}", plan.rings[0].radius_m, ring.radius_m);
            assert!((plan.rings[0].x1 - plan.rings[0].x0 - ring.long_m).abs() < 1e-6);
            assert_eq!(plan.figures.homes, 2 * ring.homes, "the homes of {kind:?}");
        }
        for (wide, within) in plans.iter().zip(plans.iter().skip(1)) {
            let roof = file.build.shape.vaults().map_or(0.0, |v| v.spring_m + v.rise_m);
            assert!(wide.rings[0].radius_m - roof - within.rings[0].hull_radius_m > 450.0, "the room between two of {kind:?}");
            assert!(within.rings[1].x1 - within.rings[0].x0 < wide.rings[1].x1 - wide.rings[0].x0);
        }
    }
}

/// 32 bytes there and back, and a server's ship takes a made-up one's place with them.
#[test]
fn a_record_is_32_bytes_and_a_real_ship_takes_a_made_up_ones_place() {
    let (file, _) = shipped();
    let mut fleet = Fleet::made_up(&file, 10);
    for ship in &fleet.ships {
        assert_eq!(*ship, ShipRecord::from_bytes(&ship.to_bytes()));
    }
    // Every field in its own bytes: a record whose bytes all differ.
    let bytes: [u8; 32] = std::array::from_fn(|i| i as u8 + 1);
    assert_eq!(ShipRecord::from_bytes(&bytes).to_bytes(), bytes);

    let real = ShipRecord { seed: 0xABCD, pairs: 0b0101, length: 2, disc: 0, state: state::REAL, ..Default::default() };
    let before = fleet.ships[4];
    assert_eq!(fleet.put(4, real), Some(before));
    assert_eq!(fleet.ships[4], ShipRecord { place_cm: before.place_cm, ..real }, "it stands where the other stood");
    assert_eq!(fleet.put(10, real), None, "there is no eleventh place");
    assert!(file.homes(fleet.ships[4].kind()) > 10_000, "a real ship's homes come from its record");
    // One that names sizes this file has no row for is drawn without them, and never read past the end.
    let odd = Kind { pairs: 0xF1, length: 200, disc: 99 };
    assert_eq!(file.homes(odd), file.homes(Kind { pairs: 1, length: 3, disc: 0 }));
    assert_eq!((file.people(Kind { pairs: 0, ..odd }), file.orders(odd, 9).len()), (0, 1));
}

/// NO TWO MEET. Every pair of the whole list that the laying out let within 160 km of each other, by their true orbits
/// over a day: none closer than 100 km. The farthest come as far ahead and behind as the file says.
#[test]
fn in_a_day_no_two_ships_of_the_list_come_within_100_km() {
    let (file, _) = shipped();
    let all = file.cloud.places(file.ships(), file.ships());
    assert_eq!(all.len(), file.ships() as usize);
    let slides = |p: &DVec3| p.z.abs() + 2.0 * p.x.hypot(p.y);
    let farthest = all.iter().map(slides).fold(0.0, f64::max);
    assert!(farthest < file.cloud.reach_m && farthest > 0.85 * file.cloud.reach_m, "{farthest} m");
    // It thins out toward its edge (a cloud as full there as in the middle looked cut out, 2026-12-26): of a ball filled
    // evenly 27 in 100 are in the last tenth of the way out, here at most 2; and half of all are as near as the file says, where
    // they are at one moment.
    let out = |p: &DVec3| (p.x.hypot(p.y)).hypot(p.z / file.cloud.along) * file.cloud.along.hypot(2.0) / file.cloud.reach_m;
    let share = |n: usize| n as f64 / all.len() as f64;
    let (rim, half) = (share(all.iter().filter(|p| out(p) > 0.9).count()), share(all.iter().filter(|p| cloud::moving(**p, circle_m(), 0.0, (0.0, 1.0)).at.length() < file.cloud.reach_m / 3.0).count()));
    assert!(rim < 0.02 && (0.45..0.65).contains(&half), "{rim} at the rim, {half} within a third");
    let watched = 160_000.0;
    let mut boxes: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    let cell = |p: &DVec3| [(p.x / watched).floor() as i32, (p.y / watched).floor() as i32, (p.z / (3.0 * watched)).floor() as i32];
    let mut pairs = Vec::new();
    for (i, p) in all.iter().enumerate() {
        let [x, y, z] = cell(p);
        for (dx, dy, dz) in (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (-1..=1).map(move |c| (a, b, c)))) {
            for &j in boxes.get(&[x + dx, y + dy, z + dz]).into_iter().flatten() {
                let near = cloud::closest(*p, all[j]);
                assert!(near >= file.cloud.closest_m, "ships {i} and {j} were laid {near:.0} m apart");
                if near < watched {
                    pairs.push((i, j));
                }
            }
        }
        boxes.entry([x, y, z]).or_default().push(i);
    }
    assert!(pairs.len() > 5_000, "{} pairs to watch", pairs.len());
    let a = circle_m();
    let mut closest = (f64::MAX, 0, 0);
    for hour in 0..24 {
        let turn = f64::from(hour) / 24.0 * std::f64::consts::TAU;
        let turned = turn.sin_cos();
        let mut at: HashMap<usize, DVec3> = HashMap::new();
        for &(i, j) in &pairs {
            let mut of = |k: usize| *at.entry(k).or_insert_with(|| cloud::moving(all[k], a, turn, turned).at);
            let d = of(i).distance(of(j));
            if d < closest.0 {
                closest = (d, i, j);
            }
        }
    }
    println!("{} pairs watched, the closest {:.1} km", pairs.len(), closest.0 / 1e3);
    assert!(closest.0 >= 100e3, "ships {} and {} come within {:.1} km", closest.1 + 1, closest.2 + 1, closest.0 / 1e3);
}

/// A ship is where the station code's own Kepler orbit puts it, a day later it is there again, and what it moves by each
/// radian is what it moves by.
#[test]
fn a_ship_flies_the_orbit_its_place_says() {
    let a = circle_m();
    for place in [DVec3::ZERO, DVec3::new(4.0e5, -2.0e5, 9.0e5), DVec3::new(-6.0e6, 5.0e6, -1.5e7), DVec3::new(1.0e3, 0.0, 0.0)] {
        let out = place.x.hypot(place.y) / a;
        let lowest = place.y.atan2(place.x).to_degrees();
        for turn in [0.0, 0.7, 2.9, 5.5] {
            let turned = f64::sin_cos(turn);
            let got = cloud::moving(place, a, turn, turned);
            // The same orbit in elements: as long as ours, as drawn out as tilted, lowest at the node.
            let elements = orbit::OrbitDef {
                period: orbit::PeriodSpec::SemiMajorAxisM(a),
                eccentricity: out,
                inclination_deg: out.to_degrees(),
                raan_deg: lowest,
                arg_periapsis_deg: 0.0,
                mean_anomaly_at_epoch_deg: (turn + place.z / a).to_degrees() - lowest,
                epoch_game_seconds: 0.0,
            };
            let (p, _) = orbit::propagate(&elements, orbit::MU_EARTH, orbit::REAL_SECONDS_PER_DAY, 0.0, orbit::REAL_SECONDS_PER_DAY);
            // Out of the engine's axes (the pole is y) and into the frame that travels.
            let p = DMat3::from_rotation_z(-turn) * DVec3::new(p.x, -p.z, p.y) - DVec3::X * a;
            assert!(got.at.distance(p) < 0.01, "{place} after {turn}: {} against {p}", got.at);

            let day = turn + std::f64::consts::TAU;
            assert!(got.at.distance(cloud::moving(place, a, day, day.sin_cos()).at) < 1e-3, "{place}: a day later it is somewhere else");
            let step = |t: f64| cloud::moving(place, a, t, t.sin_cos()).at;
            let slope = (step(turn + 1e-5) - step(turn - 1e-5)) / 2e-5;
            assert!(got.per_rad.distance(slope) < 0.1, "{place} after {turn}: {} against {slope}", got.per_rad);
        }
    }
    // Ours, in the middle, never moves.
    assert!(cloud::moving(DVec3::ZERO, a, 1.0, f64::sin_cos(1.0)).at.length() < 1e-6);
}

/// Leaves stand only on a ship with a disc, which then has its stern to the star, in every colour of the file; names are words.
#[test]
fn sails_stand_behind_discs_and_names_are_words() {
    let (file, _) = shipped();
    let fleet = Fleet::made_up(&file, 4000);
    let sails: Vec<usize> = fleet.ships.iter().filter(|s| s.has(parts::SAIL)).map(|s| usize::from(s.sail)).collect();
    assert!((0..file.sail.colors.len()).all(|row| sails.contains(&row)) && sails.len() > 1500, "{} sails", sails.len());
    assert!(sails.iter().all(|row| *row < file.sail.colors.len()));
    assert!(fleet.ships.iter().filter(|s| s.has(parts::SAIL)).all(|s| s.disc > 0 && s.facing & 3 == Facing::Star as u8));
    let mut names: Vec<String> = fleet.ships.iter().map(|s| file.name(s.seed)).collect();
    for (ship, name) in fleet.ships.iter().zip(&names) {
        assert!(name.starts_with("UHS ") && name.split(' ').count() == 3, "\"{name}\"");
        assert!((0.0..24.0).contains(&ship.hour(12.0)));
    }
    names.sort();
    names.dedup();
    assert!(names.len() > 2500, "{} names for 4,000 ships", names.len());
    let twice = |l: &[String]| l.iter().collect::<std::collections::HashSet<_>>().len() != l.len();
    assert!(!twice(&file.names.first) && !twice(&file.names.second), "a word is there twice");
}

/// A slip in the file says what is wrong, by its name.
#[test]
fn a_file_that_asks_for_nonsense_says_so() {
    let (_, gen) = shipped();
    let text = std::fs::read_to_string(Path::new(DATA).join(TEST_FLEET_FILE)).unwrap();
    let bad = |from: &str, to: &str| {
        assert!(text.contains(from), "the shipped file has no \"{from}\"");
        TestFleet::from_ron(&text.replacen(from, to, 1), &gen.rules).expect_err(to)
    };
    assert!(bad("closest_m: 140000.0", "closest_m: 200000.0").contains("at most half"));
    assert!(bad("reach_m: 3.2e7", "reach_m: 5.0e7").contains("may reach"));
    assert!(bad("people: 8.0e9", "people: 8.0e11").contains("hold only"));
    assert!(bad("counts: [10, 1000]", "counts: [0]").contains("counts"));
    assert!(bad("blocks: [16, 32]", "blocks: [16, 40]").contains("no tier has 40 blocks"));
    assert!(bad("row_pairs: 9", "row_pairs: 10").contains("16 blocks"));
    assert!(bad("length: 3, disc: true", "length: 4, disc: true").contains("ours"));
    assert!(bad("star: 3.0, path: 5.0, pole: 2.0", "star: 0.0, path: 0.0, pole: 0.0").contains("facing"));
    assert_eq!(offered(Path::new(DATA)).unwrap(), [10, 1000]);
}
