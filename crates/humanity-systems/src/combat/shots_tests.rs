//! How each gun behaves: every marksmanship gun has a row, and every number is one a real gun has.

use super::*;

fn shipped() -> Shots {
    Shots::load(&humanity_core::storage::data_dir()).expect("data/combat/shots.ron")
}

fn gear() -> EquipmentRegistry {
    shipped_equipment().expect("data/equipment.csv")
}

/// EVERY MARKSMANSHIP GUN HAS A ROW.
///
/// RED 2027-01-01 with shots.ron missing, and again with matchlock_0 left out.
#[test]
fn every_marksmanship_gun_has_a_row() {
    let shots = shipped();
    let gear = gear();
    shots.check_against(&gear).expect("every marksmanship gun has a row");
    let n = gear.defs.values().filter(|d| d.skill == MARKSMANSHIP).count();
    assert_eq!(n, 18, "equipment.csv has 18 marksmanship rows, got {n}");
    assert_eq!(shots.guns.len(), 18);
}

/// A GUN WITHOUT A ROW FAILS.
///
/// RED 2027-01-01 with check_against always Ok.
#[test]
fn a_gun_without_a_row_fails() {
    let mut shots = shipped();
    shots.guns.retain(|g| g.id != "matchlock_0");
    let err = shots.check_against(&gear()).expect_err("a missing gun is refused");
    assert!(err.contains("matchlock_0"), "{err}");
}

/// A NUMBER OUTSIDE THE RANGE REAL GUNS HAVE FAILS.
///
/// RED 2027-01-01 with inside() never refusing.
#[test]
fn a_number_outside_the_range_real_guns_have_fails() {
    let mut shots = shipped();
    shots.guns[0].magazine.n = 0.0;
    let err = shots.check().expect_err("magazine 0 is outside the range real guns have");
    assert!(err.contains("magazine"), "{err}");

    let mut shots = shipped();
    shots.guns[0].rounds_a_minute.n = 10_000.0;
    let err = shots.check().expect_err("10 000 rounds a minute is outside the range real guns have");
    assert!(err.contains("rounds_a_minute"), "{err}");
}

/// EACH NUMBER WITH ITS SOURCE.
///
/// RED 2027-01-01 with an empty source accepted.
#[test]
fn each_number_has_its_source() {
    let shots = shipped();
    for gun in &shots.guns {
        for (name, m) in [
            ("rounds_a_minute", &gun.rounds_a_minute),
            ("magazine", &gun.magazine),
            ("reload_s", &gun.reload_s),
            ("spread_deg", &gun.spread_deg),
            ("kick_j", &gun.kick_j),
        ] {
            assert!(!m.source.trim().is_empty(), "{} {name} has no source", gun.id);
        }
        assert!(!gun.stands_for.trim().is_empty(), "{} stands_for is empty", gun.id);
    }

    let mut shots = shipped();
    shots.guns[0].kick_j.source.clear();
    let err = shots.check().expect_err("a number with no source is refused");
    assert!(err.contains("source"), "{err}");
}

/// THE SHIPPED FILE PARSES, AND EVERY NUMBER IS INSIDE THE RANGE REAL GUNS HAVE.
///
/// RED 2027-01-01 with shots.ron missing.
#[test]
fn the_shipped_shots_from_ron_are_inside_the_range_real_guns_have() {
    let shots = shipped();
    shots.check().expect("shipped numbers sit in the range real guns have");
    shots.check_against(&gear()).expect("every marksmanship gun has a row");
}
