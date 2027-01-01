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
/// The reload starts when that last round leaves, not when the trigger is pulled again.
///
/// RED 2027-01-01 with endless always on: the shot after the magazine still fired.
/// RED 2027-01-01 again with reload starting only on the empty trigger: after the gap the musket still reloaded.
#[test]
fn realistic_waits_for_the_reload_when_the_magazine_is_empty() {
    let mut round = start_gun(Pick { gun: "musket_0".into(), lane: 1, distance_m: 25.0 }, false);
    let gun = shots().get("musket_0").unwrap().clone();
    let mag = gun.magazine.n as u32;
    let mut now = 0.0;
    for i in 0..mag {
        fire_when_ready(&mut round, &mut now, 10 + i as u64);
        now += 0.01;
    }
    let refused = round.fire(aim_at_paper(&round, now), 99, now);
    assert_eq!(refused.unwrap_err(), Refuse::Reloading, "an empty magazine waits for the reload");
    now = gun.reload_s.n as f64 + 0.01;
    let next = round.fire(aim_at_paper(&round, now), 100, now);
    assert!(next.is_ok(), "once reload_s has run, the next shot fires: {next:?}");
}

/// TEN SHOTS IN REALISTIC: each of the 18 guns takes no longer than its rounds a minute allow,
/// plus its reloads where the magazine holds more than one.
///
/// RED 2027-01-01 with reload starting on the empty trigger: matchlock_0 took 540 s, allowed 270.
#[test]
fn ten_realistic_shots_of_each_gun_fit_its_rate_and_reloads() {
    let shots = shots();
    let n = 10u32;
    for gun in &shots.guns {
        let mut round = start_gun(Pick { gun: gun.id.clone(), lane: 1, distance_m: 25.0 }, false);
        let mut now = 0.0;
        for i in 0..n {
            fire_when_ready(&mut round, &mut now, 1 + i as u64);
        }
        let done = round.result();
        let gap = 60.0 / gun.rounds_a_minute.n.max(0.5) as f64;
        let mag = gun.magazine.n as u32;
        let reloads = if mag <= 1 { 0 } else { (n - 1) / mag };
        let allowed = (n - 1) as f64 * gap + reloads as f64 * gun.reload_s.n as f64;
        assert!(done.time_s <= allowed + 0.2, "{}: ten shots took {} s, allowed {allowed}: {done:?}", gun.id, done.time_s);
    }
}

/// LANE 1'S RAIL stays on lane 1: its moving paper does not run behind lanes 2 and 3.
///
/// RED 2027-01-01 with lanes 3 m apart: the rail of lane 1 reached past lane 2.
#[test]
fn lane_1_rail_does_not_run_behind_the_other_lanes() {
    let range = range();
    let rail = targets().rail("rail_50m").expect("rail_50m").length_m.n;
    let lane1 = range.lane(1).expect("lane 1");
    let lane2 = range.lane(2).expect("lane 2");
    assert!(lane2.x - lane1.x + 1e-4 >= rail, "lanes are at least the rail's travel apart: {} vs {rail}", lane2.x - lane1.x);
    let round = start_gun(Pick { gun: "rifle_rimfire_0".into(), lane: 1, distance_m: 25.0 }, true);
    let mut far = f32::MIN;
    for i in 0..120 {
        let at = round.live().centre(3, i as f64 * 0.1).expect("rail");
        far = far.max(at.x);
    }
    assert!(far < lane2.x, "lane 1's rail stays left of lane 2: far {far}, lane 2 at {}", lane2.x);
}

/// AN UNREADABLE BEST FILE is set aside, and the next save does not write over it.
///
/// RED 2027-01-01 with load treating a bad file as empty and leaving it in place: the bad bytes were gone after save.
#[test]
fn an_unreadable_best_file_is_set_aside_before_the_next_save() {
    let dir = std::env::temp_dir().join(format!("humanity-range-best-bad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(BEST_FILE);
    std::fs::write(&path, b"not json").unwrap();
    let loaded = Best::load(&path);
    assert!(loaded.tries.is_empty(), "an unreadable file gives no tries");
    assert!(!path.exists(), "the unreadable file is moved aside");
    let aside = dir.join("range_best.unreadable.json");
    assert_eq!(std::fs::read(&aside).unwrap(), b"not json", "the bad bytes are kept");
    let mut best = Best::default();
    best.keep(Try { gun: "musket_0".into(), lane: 1, distance_m: 25.0, shots: 10, hits: 1, score: 1, time_s: 1.0 });
    best.save(&path).expect("save");
    assert_eq!(std::fs::read(&aside).unwrap(), b"not json", "the next save does not write over the set-aside file");
    assert_eq!(Best::load(&path).get("musket_0", 1, 25.0).unwrap().score, 1);
    let _ = std::fs::remove_dir_all(&dir);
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
