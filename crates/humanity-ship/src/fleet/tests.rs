//! The made-up fleet: the same seed gives the same ships, the generator builds every one of them, and in a day no two meet.

use std::collections::HashMap;
use std::path::Path;

use glam::{DMat3, DVec3};

use super::*;
use crate::ship_gen::{generate, GenData};
use crate::station::orbit;

const DATA: &str = concat!(env!("HUMANITY_REPO_ROOT"), "/data");

fn shipped() -> (TestFleet, GenData) {
    (TestFleet::load(Path::new(DATA)).expect("the test fleet"), GenData::load(Path::new(DATA)).expect("the generator's data"))
}

/// Our own ship's circle: one turn of the Earth.
fn circle_m() -> f64 {
    orbit::axis_from_period(orbit::REAL_SECONDS_PER_DAY, orbit::MU_EARTH)
}

/// The same numbers give the same ships, and a smaller fleet is the first of a larger one, so turning the switch from
/// 1,000 to 160,000 moves nobody.
#[test]
fn the_same_seed_gives_the_same_ships_always() {
    let (file, gen) = shipped();
    let a = Fleet::made_up(&file, &gen.rules, 3000);
    assert_eq!(a, Fleet::made_up(&file, &gen.rules, 3000));
    let few = Fleet::made_up(&file, &gen.rules, 10);
    assert_eq!(few.ships[..], a.ships[..10]);
    assert_eq!(few.ships.len(), 10);
    let other = TestFleet { seed: file.seed + 1, ..file.clone() };
    assert_ne!(few, Fleet::made_up(&other, &gen.rules, 10), "another seed gives other ships");
    // Nearest places first.
    let out = |s: &ShipRecord| DVec3::new(s.place_m().x, s.place_m().y, s.place_m().z / file.cloud.along).length();
    assert!(out(&a.ships[0]) < out(&a.ships[500]) && out(&a.ships[500]) < out(&a.ships[2999]));
}

/// Every order the file can make is one the generator builds as written.
/// Seen red 2026-12-26 with the rings' lengths in steps of one pair of rows: "59 refused", every one a glass roof whose last
/// hall had four pairs left to span.
#[test]
fn the_generator_builds_every_ship_the_file_can_make() {
    let (file, gen) = shipped();
    let orders = file.every_order();
    assert!(orders.len() > 60, "{} orders", orders.len());
    let refused: Vec<String> = orders
        .iter()
        .filter_map(|o| {
            let plan = generate("test_fleet", o, &gen.rules, &gen.bow);
            (!plan.refusals.is_empty()).then(|| format!("{:?}, {}, {:?}: {:?}", o.size, o.hull_material, o.head, plan.refusals))
        })
        .collect();
    assert!(refused.is_empty(), "{} refused:\n{}", refused.len(), refused.join("\n"));
}

/// What a record says of a ship is what the generator makes of its order: the shape drawn from the 32 bytes far off and
/// the plan built near by are the same ship.
#[test]
fn a_record_says_what_the_plan_of_its_order_is() {
    let (file, gen) = shipped();
    let fleet = Fleet::made_up(&file, &gen.rules, 400);
    let (mut spines, mut drums) = (0, 0);
    for ship in &fleet.ships {
        let plan = generate("test_fleet", &file.order(ship.seed), &gen.rules, &gen.bow);
        let named = |what: &str| plan.parts.iter().any(|p| p.id.starts_with(what));
        let ring = &plan.rings[0];
        assert_eq!(plan.rings.len(), usize::from(ship.rings));
        assert!((ring.radius_m - ship.radius_m()).abs() <= 0.125, "{} against {}", ring.radius_m, ship.radius_m());
        assert!((ring.x1 - ring.x0 - ship.ring_m()).abs() <= 0.125, "{} against {}", ring.x1 - ring.x0, ship.ring_m());
        assert_eq!(named("spine."), ship.has(parts::SPINE), "the spine of {ship:?}");
        assert_eq!(named("head."), ship.has(parts::MAST), "the mast of {ship:?}");
        assert_eq!(matches!(plan.shape, RingShape::Band { .. }), ship.has(parts::BAND));
        assert_eq!(plan.figures.homes, file.homes(&gen.rules, ship), "the homes of {ship:?}");
        assert!(!ship.has(parts::SAIL) || ship.has(parts::DISC) && ship.facing & 3 == Facing::Star as u8);
        spines += usize::from(ship.has(parts::SPINE));
        drums += usize::from(!ship.has(parts::BAND));
    }
    assert!(spines > 10 && drums > 100, "the sample has {spines} spines and {drums} drums");
}

/// 32 bytes there and back, and a server's ship takes a made-up one's place with them.
#[test]
fn a_record_is_32_bytes_and_a_real_ship_takes_a_made_up_ones_place() {
    let (file, gen) = shipped();
    let mut fleet = Fleet::made_up(&file, &gen.rules, 10);
    for ship in &fleet.ships {
        assert_eq!(*ship, ShipRecord::from_bytes(&ship.to_bytes()));
    }
    // Every field in its own bytes: a record whose bytes all differ.
    let bytes: [u8; 32] = std::array::from_fn(|i| i as u8 + 1);
    assert_eq!(ShipRecord::from_bytes(&bytes).to_bytes(), bytes);

    let real = ShipRecord { seed: 0xABCD, radius_q: 4 * 1500, ring_q: 4 * 1700, rings: 4, state: state::REAL, lived: 255, ..Default::default() };
    let before = fleet.ships[4];
    assert_eq!(fleet.put(4, real), Some(before));
    assert_eq!(fleet.ships[4], ShipRecord { place_cm: before.place_cm, ..real }, "it stands where the other stood");
    assert_eq!(fleet.put(10, real), None, "there is no eleventh place");
    assert!(file.homes(&gen.rules, &fleet.ships[4]) > 10_000, "a real ship's homes come from its record");
}

/// NO TWO MEET. Every pair of the whole fleet that the laying out let within 160 km of each other, by their true orbits
/// over a day: none closer than 100 km. (The whole cloud was worked out pair by pair on paper first: 103 km.)
#[test]
fn in_a_day_no_two_of_160000_ships_come_within_100_km() {
    let file = TestFleet::load(Path::new(DATA)).unwrap();
    let places = file.cloud.places(file.seed, file.most());
    assert_eq!(places.len(), 160_000);
    let watched = 160_000.0;
    let mut boxes: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    let cell = |p: &DVec3| [(p.x / watched).floor() as i32, (p.y / watched).floor() as i32, (p.z / (3.0 * watched)).floor() as i32];
    let all: Vec<DVec3> = std::iter::once(DVec3::ZERO).chain(places).collect();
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
    assert!(pairs.len() > 10_000, "{} pairs to watch", pairs.len());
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
    assert!(closest.0 >= 100e3, "ships {} and {} come within {:.1} km", closest.1, closest.2, closest.0 / 1e3);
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

/// Most ships are small, and the largest are there: what makes a sky of them look like one.
#[test]
fn most_ships_are_small_and_the_names_are_words() {
    let (file, gen) = shipped();
    let fleet = Fleet::made_up(&file, &gen.rules, 4000);
    let of = |r: f64| fleet.ships.iter().filter(|s| (s.radius_m() - r).abs() < 0.2).count() as f64 / 4000.0;
    assert!((of(290.3) - 0.52).abs() < 0.03 && (of(580.6) - 0.26).abs() < 0.03, "{} and {}", of(290.3), of(580.6));
    assert!(of(5080.25) > 0.0005 && of(5080.25) < 0.006, "{}", of(5080.25));
    let sails = fleet.ships.iter().filter_map(|s| file.sail_wide_m(s).map(|w| w / 2.0 / s.radius_m())).collect::<Vec<_>>();
    assert!(sails.iter().all(|w| (3.0..=6.0).contains(w)) && sails.len() > 400, "{} sails", sails.len());
    let mut names: Vec<String> = fleet.ships.iter().map(|s| file.name(s.seed)).collect();
    for (ship, name) in fleet.ships.iter().zip(&names) {
        assert!(name.starts_with("UHS ") && name.split(' ').count() == 3, "\"{name}\"");
        let homes = file.homes(&gen.rules, ship);
        let people = file.people(ship, homes);
        assert!(people > 0 && people < homes * 4, "{people} people in {homes} homes");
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
    let text = std::fs::read_to_string(Path::new(DATA).join(TEST_FLEET_FILE)).unwrap();
    let bad = |from: &str, to: &str| {
        assert!(text.contains(from), "the shipped file has no \"{from}\"");
        TestFleet::from_ron(&text.replacen(from, to, 1)).expect_err(to)
    };
    assert!(bad("closest_m: 130000.0", "closest_m: 200000.0").contains("at most half"));
    assert!(bad("counts: [10, 1000, 160000]", "counts: [0]").contains("counts"));
    assert!(bad("\"tin_wheel\", \"glass_band\"]", "\"tin_whale\"]").contains("tin_whale"));
    assert!(bad("row_pairs: (3, 3, 3)", "row_pairs: (4, 3, 3)").contains("290.3"));
    assert!(bad("apart_m: 312000.0", "apart_m: 900000.0").contains("holds up to"));
    assert!(bad("star: 3.0, path: 5.0, pole: 2.0", "star: 0.0, path: 0.0, pole: 0.0").contains("facing"));
}
