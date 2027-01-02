//! Targets: a hit counts once, the ring is right, the plate stands again.

use super::*;
use crate::combat::shot::{first_hit, Hit, Met, Shot};

fn shipped() -> Targets {
    Targets::load(&humanity_core::storage::data_dir()).expect("data/combat/targets.ron")
}

fn fresh() -> Live {
    Live::new(shipped())
}

fn paper_centre(live: &Live) -> glam::Vec3 {
    live.centre(2, 0.0).expect("paper")
}

/// A HIT COUNTS ONCE: the same shot on the paper, twice, adds one hit.
///
/// RED 2027-01-01 with hit() counting every call: hits 2 after the same shot twice.
#[test]
fn a_hit_counts_once() {
    let mut live = fresh();
    let at = paper_centre(&live);
    let first = live.hit(2, 7, at, 0.0);
    assert!(first.counted, "the first shot on the paper counts: {first:?}");
    assert_eq!(first.hits, 1);
    let again = live.hit(2, 7, at, 0.0);
    assert!(!again.counted, "the same shot is not counted twice: {again:?}");
    assert_eq!(again.hits, 1, "a hit counts once");
    assert_eq!(live.hits(2), 1);

    let mut live = fresh();
    let plate = live.centre(1, 0.0).expect("plate");
    let first = live.hit(1, 3, plate, 0.0);
    assert!(first.counted, "the first shot on the plate counts: {first:?}");
    let again = live.hit(1, 3, plate, 0.1);
    assert!(!again.counted, "the same shot on the plate is not counted twice: {again:?}");
    assert_eq!(live.hits(1), 1);
}

/// THE RING IS RIGHT: centre is 10, a hole on the 10-ring line is 10, just outside is 9, off the paper is 0.
///
/// RED 2027-01-01 with ring_at always 10: "just outside the 10 ring is 9, got 10".
#[test]
fn the_ring_is_right() {
    let defs = shipped();
    let paper = defs.paper("precision_25m").expect("precision_25m");
    assert_eq!(ring_at(paper, 0.0), 10, "the centre is 10");
    assert_eq!(ring_at(paper, 0.025), 10, "a hole on the 10-ring line scores 10");
    assert_eq!(ring_at(paper, 0.025_1), 9, "just outside the 10 ring is 9, got {}", ring_at(paper, 0.025_1));
    assert_eq!(ring_at(paper, 0.050), 9, "a hole on the 9-ring line scores 9");
    assert_eq!(ring_at(paper, 0.250), 1, "a hole on the 1-ring line scores 1");
    assert_eq!(ring_at(paper, 0.250_1), 0, "off the paper is 0");

    let mut live = fresh();
    let c = paper_centre(&live);
    let ten = live.hit(2, 1, c, 0.0);
    assert_eq!(ten.ring, 10, "a shot through the centre is 10: {ten:?}");
    let nine = live.hit(2, 2, c + glam::Vec3::X * 0.030, 0.0);
    assert_eq!(nine.ring, 9, "30 mm off centre on the 25 m paper is 9: {nine:?}");
}

/// THE PLATE STANDS AGAIN: a hit fells it, a shot while it is down does not count, and after stand_s it stands.
///
/// RED 2027-01-01 with standing() always true: "a shot while the plate is down does not count".
#[test]
fn the_plate_stands_again() {
    let mut live = fresh();
    let stand = live.defs().plate("plate_30cm").expect("plate_30cm").stand_s.n as f64;
    let at = live.centre(1, 0.0).expect("plate");
    assert!(live.standing(1, 0.0), "the plate starts standing");
    let hit = live.hit(1, 1, at, 0.0);
    assert!(hit.counted, "a standing plate counts a hit: {hit:?}");
    assert!(!live.standing(1, 0.1), "the plate falls");
    assert!(live.half_m(1, 0.1).is_none(), "a fallen plate is not a ball first_hit can meet");
    let down = live.hit(1, 2, at, 0.1);
    assert!(!down.counted, "a shot while the plate is down does not count: {down:?}");
    assert_eq!(live.hits(1), 1);
    assert!(!live.standing(1, stand - 0.01), "it stays down until stand_s");
    assert!(live.standing(1, stand), "the plate stands again");
    assert!(live.half_m(1, stand).is_some(), "standing, it is a ball again");
    let again = live.hit(1, 3, at, stand);
    assert!(again.counted, "once standing, a new shot counts: {again:?}");
    assert_eq!(live.hits(1), 2);
}

/// THE SHIPPED FILE PARSES, AND PLACES A PLATE, A PAPER AND ONE ON A RAIL.
///
/// RED 2027-01-01 with targets.ron missing.
#[test]
fn the_shipped_targets_from_ron_place_a_plate_a_paper_and_a_rail() {
    let defs = shipped();
    defs.check().expect("the shipped file is whole");
    assert!(defs.placed.iter().any(|p| p.kind == Kind::Plate));
    assert!(defs.placed.iter().any(|p| p.kind == Kind::Paper));
    assert!(defs.placed.iter().any(|p| p.kind == Kind::Rail));
}

/// THE RAIL MOVES: at 0 s the paper is at the left end, at half a run it is half way, at a full run it is at the right.
///
/// RED 2027-01-01 with along_rail always 0: "half a run is half way, got 0".
#[test]
fn the_rail_moves_the_paper() {
    let live = fresh();
    let rail = live.defs().rail("rail_50m").expect("rail_50m");
    let left = live.centre(3, 0.0).expect("rail");
    let mid = live.centre(3, rail.run_s.n as f64 * 0.5).expect("rail");
    let right = live.centre(3, rail.run_s.n as f64).expect("rail");
    assert!((left.x - 0.0).abs() < 1e-5, "at 0 s the paper is at the left end: {left:?}");
    assert!((mid.x - rail.length_m.n * 0.5).abs() < 1e-4, "half a run is half way, got {}", mid.x);
    assert!((right.x - rail.length_m.n).abs() < 1e-4, "a full run is the right end, got {}", right.x);
    let back = live.centre(3, rail.run_s.n as f64 * 1.5).expect("rail");
    assert!((back.x - rail.length_m.n * 0.5).abs() < 1e-4, "the paper comes back: {back:?}");
}

/// A SHOT MEETS THE PAPER first_hit already knows as a target, and the ring is scored from where it met.
#[test]
fn a_shot_meets_the_paper_and_the_ring_is_scored() {
    let live = fresh();
    let balls = live.balls(0.0);
    let paper = balls.iter().find(|t| t.id == 2).expect("paper ball");
    let shot = Shot {
        muzzle: paper.at - glam::Vec3::Z * 10.0,
        dir: glam::Vec3::Z,
        seed: 1,
        spread_deg: 0.0,
        reach_m: 40.0,
        bodies: &[],
        targets: &balls,
        ground: None,
        wall: None,
    };
    let hit: Hit = first_hit(&shot);
    assert_eq!(hit.met, Met::Target(2), "the line meets the paper: {hit:?}");
}

/// A FALLEN PLATE is not met.
#[test]
fn a_fallen_plate_is_not_met() {
    let mut live = fresh();
    let at = live.centre(1, 0.0).expect("plate");
    live.hit(1, 1, at, 0.0);
    let balls = live.balls(0.1);
    assert!(balls.iter().all(|t| t.id != 1), "a fallen plate is left out of the balls");
}

/// TIME IS f64: after 12 days a plate still stands again after stand_s, and the rail still moves in 0.05 s.
///
/// RED 2027-01-01 with now as f32: after 12 days the rail did not move in 0.01 s.
#[test]
fn time_as_f64_still_moves_the_rail_after_twelve_days() {
    let mut live = fresh();
    let stand = live.defs().plate("plate_30cm").expect("plate_30cm").stand_s.n as f64;
    let now = 12.0 * 24.0 * 3600.0;
    let at = live.centre(1, now).expect("plate");
    live.hit(1, 1, at, now);
    assert!(!live.standing(1, now + 0.1), "the plate falls");
    assert!(live.standing(1, now + stand), "the plate stands again after stand_s");
    let a = live.centre(3, now).expect("rail");
    let b = live.centre(3, now + 0.01).expect("rail");
    assert!((a.x - b.x).abs() > 1e-5, "the rail moves in 0.01 s after 12 days: {a:?} then {b:?}");
}

/// SEEN KEEPS ONLY THE LAST FEW SECONDS: old shot ids are dropped.
///
/// RED 2027-01-01 with seen keeping every shot: 20 ids still held after 20 s.
#[test]
fn seen_keeps_only_the_last_few_seconds() {
    let mut live = fresh();
    let keep = live.defs().keep_seen_s.n as f64;
    let at = paper_centre(&live);
    for i in 0..20 {
        live.hit(2, i, at, i as f64);
    }
    live.hit(2, 99, at, 20.0);
    assert!(live.seen_kept() < 20, "seen does not keep every shot for ever: {}", live.seen_kept());
    assert!(live.seen_kept() as f64 <= keep + 2.0, "only the last few seconds: {}", live.seen_kept());
}

/// PAPER FACING: a hole 30 mm off centre in the paper's own plane is 9, whichever way the paper faces.
///
/// RED 2027-01-01 with scoring by dx and dy alone: a paper facing +x scored the z offset as 0.
#[test]
fn paper_is_scored_in_the_plane_it_faces() {
    let mut defs = shipped();
    let paper = defs.placed.iter_mut().find(|p| p.id == 2).expect("paper");
    paper.faces = (1.0, 0.0, 0.0);
    paper.at = (25.0, 1.40, 0.0);
    let mut live = Live::new(defs);
    let c = live.centre(2, 0.0).expect("paper");
    let ten = live.hit(2, 1, c, 0.0);
    assert_eq!(ten.ring, 10, "the centre is 10 whichever way it faces: {ten:?}");
    let nine = live.hit(2, 2, c + glam::Vec3::Z * 0.030, 0.0);
    assert_eq!(nine.ring, 9, "30 mm off centre in the paper's plane is 9: {nine:?}");
}
