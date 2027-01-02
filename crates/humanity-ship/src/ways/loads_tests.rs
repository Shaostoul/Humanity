//! The checks on what may go where (loads.rs), on the shipped files and the shipped ship.

use super::*;
use crate::ways::lowest::{Under, LANE_DOOR_M};
use crate::ways::{HALL_ROAD, LANE, TRAM};

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// WHAT THE FILE ALLOWS REALLY GOES THROUGH: under the trams, which hang lowest over a hall's road; through a lane's doors; and, for people, in
/// a tram, which is made for as many tonnes as the file says.
#[test]
fn loads_fit_the_ways_they_are_allowed_on() {
    let loads = Loads::load(&data_dir()).unwrap_or_else(|e| panic!("{e}"));
    let low = crate::ring_plots::world_ship(&data_dir()).expect("the world ship reads").lowest.clone().expect("its lowest floor");
    // (The car's own floor and what is under it are 0.2 m thick.)
    let under_a_tram = low.hung_y - 0.2 - low.y;
    assert!(low.road.clear_m < under_a_tram, "the road is to be clear for {} m, and a tram hangs at {under_a_tram:.2}", low.road.clear_m);
    assert!(low.lane.clear_m < LANE_DOOR_M, "a lane is to be clear for {} m, and its doors are {LANE_DOOR_M}", low.lane.clear_m);
    assert!((0..low.floor.plates()).any(|n| matches!(low.under(n), Under::Lane { .. })), "no lane anywhere");

    let kinds = Kinds::from_ron(&std::fs::read_to_string(data_dir().join(KINDS_FILE)).expect("kinds.ron")).expect("it reads");
    let car = kinds.get(TRAM).and_then(|k| k.tram.as_ref()).expect("the tram");
    let people = loads.classes.iter().find(|c| c.id == "people").expect("people are carried");
    assert_eq!((people.load_t, people.whole_t), (car.weighs.load_t, car.weighs.empty_t + car.weighs.load_t), "loads.ron and kinds.ron do not agree on a tram's weight");
    assert!(people.high_m < f64::from(car.car.height_m), "{} m go into no car of {}", people.high_m, car.car.height_m);

    assert!(loads.most_t(HALL_ROAD) > loads.most_t(LANE) && loads.most_t(LANE) > loads.most_t("street"), "the heaviest goes where no door is");
    assert_eq!(loads.most_t("no such way"), None);
}

/// A WRONG ROW IS NAMED.
#[test]
fn loads_wrong_rows_are_named() {
    let kinds = Kinds::from_ron(&std::fs::read_to_string(data_dir().join(KINDS_FILE)).expect("kinds.ron")).expect("it reads");
    let with = |load: f64, high: f64, wide: f64, way: &str| {
        let class = Class { id: "a".into(), load_t: load, whole_t: 20.0, high_m: high, wide_m: wide, speed_kmh: 5.0, ways: vec![way.into()] };
        Loads { classes: vec![class] }.check(&kinds)
    };
    with(10.0, 4.0, 2.5, LANE).expect("a good row");
    for (load, high, wide, way, says) in [(30.0, 4.0, 2.5, LANE, "no less than"), (10.0, 5.0, 2.5, LANE, "m high"), (10.0, 4.0, 9.0, LANE, "m wide"), (10.0, 4.0, 2.5, "canal", "no 'canal'")] {
        let why = with(load, high, wide, way).expect_err("a wrong row");
        assert!(why.contains("loads.ron: a: ") && why.contains(says), "{why}");
    }
}
