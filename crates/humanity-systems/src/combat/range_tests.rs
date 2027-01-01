//! A whole round at the range, without a screen.

use super::*;
use crate::combat::shots::Shots;
use crate::combat::targets::Targets;

fn range() -> Range {
    Range::load(&humanity_core::storage::data_dir()).expect("data/combat/range.ron")
}

fn shots() -> Shots {
    Shots::load(&humanity_core::storage::data_dir()).expect("data/combat/shots.ron")
}

fn targets() -> Targets {
    Targets::load(&humanity_core::storage::data_dir()).expect("data/combat/targets.ron")
}

fn gear() -> EquipmentRegistry {
    shipped_equipment().expect("data/equipment.csv")
}

fn pick() -> Pick {
    Pick { gun: "rifle_rimfire_0".into(), lane: 1, distance_m: 25.0 }
}

fn start(endless: bool) -> Round {
    start_gun(pick(), endless)
}

fn start_gun(pick: Pick, endless: bool) -> Round {
    Round::start(&range(), &shots(), targets(), &gear(), pick, endless, 0.0).expect("a round")
}

fn aim_at_paper(round: &Round, now: f64) -> glam::Vec3 {
    let paper = round.live().centre(2, now).expect("paper");
    (paper - round.muzzle()).normalize()
}

fn fire_when_ready(round: &mut Round, now: &mut f64, seed: u64) -> Fired {
    loop {
        match round.fire(aim_at_paper(round, *now), seed, *now) {
            Ok(f) => return f,
            Err(Refuse::TooSoon) | Err(Refuse::Reloading) => *now += 0.05,
            Err(e) => panic!("fire refused: {e:?}"),
        }
    }
}

/// THE SHIPPED FILE PARSES, AND NAMES LANES AND DISTANCES.
///
/// RED 2027-01-01 with range.ron missing.
#[test]
fn the_shipped_range_from_ron_names_lanes_and_distances() {
    let r = range();
    r.check().expect("the shipped file is whole");
    assert!(r.lanes.len() >= 2, "more than one lane");
    assert!(r.has_distance(25.0), "25 m is a distance");
}

/// A WHOLE ROUND: pick a gun, a lane, a distance; fire the round; shots, hits and the time are kept.
///
/// RED 2027-01-01 with fire() never counting a hit: hits 0 after a round aimed at the paper.
#[test]
fn a_whole_round_records_shots_hits_and_the_time() {
    let mut round = start(true);
    let n = range().shots.n as u32;
    let mut now = 0.0;
    let mut hits = 0;
    for i in 0..n {
        let fired = fire_when_ready(&mut round, &mut now, 1 + i as u64);
        if fired.hit {
            hits += 1;
        }
        now += 0.01;
    }
    assert!(round.over(), "the round is over after {n} shots");
    let done = round.result();
    assert_eq!(done.shots, n, "every shot of the round is counted");
    assert_eq!(done.hits, hits);
    assert!(done.hits > 0, "a round aimed at the paper hits: {done:?}");
    assert!(done.time_s > 0.0, "the time of the round is kept: {done:?}");
    assert_eq!(done.gun, "rifle_rimfire_0");
    assert_eq!(done.lane, 1);
    assert!((done.distance_m - 25.0).abs() < 1e-4);
}

/// PICKING: an unknown gun, lane or distance is refused.
///
/// RED 2027-01-01 with start() accepting any pick.
#[test]
fn a_pick_that_is_not_on_the_rack_is_refused() {
    let bad = Pick { gun: "no_such_gun".into(), lane: 1, distance_m: 25.0 };
    assert_eq!(Round::start(&range(), &shots(), targets(), &gear(), bad, true, 0.0).unwrap_err(), Refuse::UnknownPick);
    let bad = Pick { gun: "rifle_rimfire_0".into(), lane: 99, distance_m: 25.0 };
    assert_eq!(Round::start(&range(), &shots(), targets(), &gear(), bad, true, 0.0).unwrap_err(), Refuse::UnknownPick);
    let bad = Pick { gun: "rifle_rimfire_0".into(), lane: 1, distance_m: 12.0 };
    assert_eq!(Round::start(&range(), &shots(), targets(), &gear(), bad, true, 0.0).unwrap_err(), Refuse::UnknownPick);
}

/// THE BEST TRY is kept, a worse try does not replace it, and it is written on this computer only.
///
/// RED 2027-01-01 with keep() always replacing: the worse try became the best.
#[test]
fn the_best_try_is_kept_on_this_computer_only() {
    let dir = std::env::temp_dir().join(format!("humanity-range-best-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(BEST_FILE);

    let mut best = Best::default();
    let first = Try { gun: "musket_0".into(), lane: 1, distance_m: 25.0, shots: 10, hits: 6, score: 40, time_s: 30.0 };
    assert!(best.keep(first.clone()), "the first try is kept");
    let worse = Try { score: 20, time_s: 10.0, ..first.clone() };
    assert!(!best.keep(worse), "a worse try does not replace the best");
    assert_eq!(best.get("musket_0", 1, 25.0).unwrap().score, 40);
    let better = Try { score: 50, time_s: 40.0, ..first };
    assert!(best.keep(better), "a better score is kept");
    best.save(&path).expect("written on this computer");
    let read = Best::load(&path);
    assert_eq!(read.get("musket_0", 1, 25.0).unwrap().score, 50);
    assert!(path.exists(), "the best try is a file on this computer");
    let _ = std::fs::remove_dir_all(&dir);
}

/// REALISTIC uses the magazine: after the last round, the next shot waits for the reload.
///
/// RED 2027-01-01 with endless always on: the shot after the magazine still fired.
#[test]
fn realistic_waits_for_the_reload_when_the_magazine_is_empty() {
    let mut round = start_gun(Pick { gun: "musket_0".into(), lane: 1, distance_m: 25.0 }, false);
    let mag = shots().get("musket_0").unwrap().magazine.n as u32;
    let mut now = 0.0;
    for i in 0..mag {
        fire_when_ready(&mut round, &mut now, 10 + i as u64);
        now += 0.01;
    }
    now += 60.0;
    let refused = round.fire(aim_at_paper(&round, now), 99, now);
    assert_eq!(refused.unwrap_err(), Refuse::Reloading, "an empty magazine waits for the reload");
}

/// FORGIVING keeps endless rounds: the magazine does not empty.
///
/// RED 2027-01-01 with Forgiving using the magazine: Reloading after one musket shot.
#[test]
fn forgiving_keeps_endless_rounds() {
    let mut round = start_gun(Pick { gun: "musket_0".into(), lane: 1, distance_m: 25.0 }, true);
    let mut now = 0.0;
    fire_when_ready(&mut round, &mut now, 1);
    now += 30.0;
    let second = round.fire(aim_at_paper(&round, now), 2, now);
    assert!(second.is_ok(), "Forgiving fires again without a reload: {second:?}");
}
