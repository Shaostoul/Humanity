//! Ways in: every street of the back ring, and never without a way in.

use super::*;
use crate::combat::hold::{self, Hold};

fn shipped() -> WaysIn {
    WaysIn::load(&humanity_core::storage::data_dir()).expect("data/combat/ways_in.ron")
}

fn hold_rules() -> Hold {
    Hold::load(&humanity_core::storage::data_dir()).expect("data/combat/hold.ron")
}

fn kind_ids(rules: &WaysIn) -> Vec<&str> {
    rules.kinds.iter().map(|k| k.id.as_str()).collect()
}

/// THE SHIPPED FILE READS, and it is the back ring's 37 streets.
///
/// RED 2027-01-02 with WaysIn::from_ron still refusing the file.
#[test]
fn the_shipped_ways_in_file_reads() {
    let rules = shipped();
    let hold = hold_rules();
    assert_eq!(rules.ring, 2, "the back ring");
    assert_eq!(rules.streets, 37, "37 streets round a ring");
    assert_eq!(rules.streets, hold.streets, "the same streets hold.ron counts");
    assert!(rules.least_open >= 1);
    assert!(rules.several >= 2, "several ways in");
    let ids = kind_ids(&rules);
    for name in ["street", "tram", "below", "lift"] {
        assert!(ids.contains(&name), "the plan names {name}");
    }
}

/// EVERY STREET OF THE BACK RING HAS SEVERAL WAYS IN, of the kinds the plan names.
///
/// RED 2027-01-02 with ways_of always 0.
#[test]
fn every_street_of_the_back_ring_has_several_ways_in() {
    let rules = shipped();
    let open = start(&rules);
    for street in 1..=rules.streets {
        let n = ways_of(&rules, street);
        assert!(n >= rules.several, "street {street} has {n} ways, several is {}", rules.several);
        assert_eq!(open_count(&open, street), n, "street {street} starts with every way open");
        for kind in &rules.kinds {
            assert!(kind.count >= 1, "street {street}: {} has a way", kind.id);
        }
    }
}

/// THE OTHER SIDE CLOSES AND OPENS THEM. The holder does not.
///
/// RED 2027-01-02 with other_side always None, and close leaving the count as it was.
#[test]
fn the_other_side_closes_and_opens_them() {
    let rules = shipped();
    assert_eq!(other_side(Holds::People), Some(Side::Aliens), "people hold it: aliens are the other side");
    assert_eq!(other_side(Holds::Aliens), Some(Side::People), "aliens hold it: people are the other side");
    assert_eq!(other_side(Holds::Neither), None, "neither holds it: both sides may act");

    let mut open = start(&rules);
    let street = 1;
    let before = open_count(&open, street);
    close(&rules, &mut open, 2, street, "tram", Side::People, Holds::Aliens).expect("people are the other side");
    assert_eq!(open_count(&open, street), before - 1, "the tram is closed");
    let holder = close(&rules, &mut open, 2, street, "lift", Side::Aliens, Holds::Aliens);
    assert!(holder.is_err(), "the holder does not close a way");
    assert_eq!(open_count(&open, street), before - 1, "the lift still stands");
    open_way(&rules, &mut open, 2, street, "tram", Side::People, Holds::Aliens).expect("people open it again");
    assert_eq!(open_count(&open, street), before, "the tram stands again");
}

/// NO STREET IS EVER WITHOUT A WAY IN. Close every way that may be closed, on every street:
/// one still stands. Then open them all, and close in the other order: still one.
///
/// RED 2027-01-02 with close always Ok, even of the last way, and open_count always 0.
#[test]
fn no_street_is_ever_without_a_way_in() {
    let rules = shipped();
    let hold = hold_rules();
    // Ring 2 starts lost: aliens hold every street, so people are the other side.
    let who = hold::who(&hold, hold.start(2));
    assert_eq!(who, Holds::Aliens);
    let by = other_side(who).expect("people are the other side");

    let mut open = start(&rules);
    for street in 1..=rules.streets {
        for kind in &rules.kinds {
            for _ in 0..kind.count {
                if kind.id == "street" {
                    let prev = if street == 1 { rules.streets } else { street - 1 };
                    let next = if street == rules.streets { 1 } else { street + 1 };
                    let _ = close_passage(&rules, &mut open, 2, street, prev, by, who);
                    let _ = close_passage(&rules, &mut open, 2, street, next, by, who);
                } else {
                    let _ = close(&rules, &mut open, 2, street, &kind.id, by, who);
                }
                assert!(
                    open_from_outside(&rules, &open, street) >= rules.least_open,
                    "street {street} after closing {}: {} from outside",
                    kind.id,
                    open_from_outside(&rules, &open, street)
                );
            }
        }
        assert!(open_from_outside(&rules, &open, street) >= rules.least_open, "street {street} still has a way in");
        for kind in ["tram", "below", "lift"] {
            let last = close(&rules, &mut open, 2, street, kind, by, who);
            assert!(last.is_err(), "street {street}: closing {kind} would take the last way from outside");
        }
        assert!(open_from_outside(&rules, &open, street) >= rules.least_open);
    }

    // Open every street again, then close in the other order of kinds.
    for street in 1..=rules.streets {
        for kind in rules.kinds.iter().rev() {
            for _ in 0..kind.count {
                if kind.id == "street" {
                    let prev = if street == 1 { rules.streets } else { street - 1 };
                    let next = if street == rules.streets { 1 } else { street + 1 };
                    let _ = open_passage(&rules, &mut open, 2, street, prev, by, who);
                    let _ = open_passage(&rules, &mut open, 2, street, next, by, who);
                } else {
                    let _ = open_way(&rules, &mut open, 2, street, &kind.id, by, who);
                }
            }
        }
        assert_eq!(open_count(&open, street), ways_of(&rules, street), "street {street} open again");
        for kind in rules.kinds.iter().rev() {
            for _ in 0..kind.count {
                if kind.id == "street" {
                    let prev = if street == 1 { rules.streets } else { street - 1 };
                    let next = if street == rules.streets { 1 } else { street + 1 };
                    let _ = close_passage(&rules, &mut open, 2, street, prev, by, who);
                    let _ = close_passage(&rules, &mut open, 2, street, next, by, who);
                } else {
                    let _ = close(&rules, &mut open, 2, street, &kind.id, by, who);
                }
                assert!(open_from_outside(&rules, &open, street) >= rules.least_open, "street {street} still has a way in");
            }
        }
    }
}

/// RING 1 NOBODY CLOSES A WAY: no aliens come there (places.ron). The ways still stand.
///
/// RED 2027-01-02 with close always Ok on every ring.
#[test]
fn ring_1_nobody_closes_a_way() {
    let rules = shipped();
    let mut open = start(&rules);
    let street = 19;
    let before = open_count(&open, street);
    assert!(before >= rules.several);
    let shut = close(&rules, &mut open, 1, street, "tram", Side::Aliens, Holds::People);
    // Ring 1 starts held. Closing is the back ring's fight.
    assert!(shut.is_err(), "ring 1: nobody closes a way");
    assert_eq!(open_count(&open, street), before);
}

/// A FILE THAT DOES NOT READ IS REFUSED, so a broken edit does not seal a street.
///
/// RED 2027-01-02 with from_ron accepting anything.
#[test]
fn a_broken_ways_in_file_is_refused() {
    assert!(WaysIn::from_ron(b"not ron").is_err());
    assert!(WaysIn::from_ron(b"(ring: 2, streets: 37, least_open: 0, several: 2, kinds: [(id: \"tram\", count: 1, from_outside: true)])").is_err());
}

fn close_all_may(rules: &WaysIn, open: &mut Open, street: u16, by: Side, who: Holds) {
    for kind in &rules.kinds {
        if kind.id == "street" {
            let prev = if street == 1 { rules.streets } else { street - 1 };
            let next = if street == rules.streets { 1 } else { street + 1 };
            let _ = close_passage(rules, open, 2, street, prev, by, who);
            let _ = close_passage(rules, open, 2, street, next, by, who);
        } else {
            for _ in 0..kind.count {
                let _ = close(rules, open, 2, street, &kind.id, by, who);
            }
        }
    }
}

/// TWO NEIGHBOURS THAT CLOSE EVERYTHING THEY MAY STILL HAVE A WAY FROM OUTSIDE EACH.
/// A way to the neighbour is not a way in from outside.
///
/// RED 2027-01-02 with least_open counting a street passage as a way in.
#[test]
fn two_neighbours_that_close_everything_they_may_still_have_a_way_from_outside_each() {
    let rules = shipped();
    let hold = hold_rules();
    let who = hold::who(&hold, hold.start(2));
    let by = other_side(who).expect("people are the other side");
    let mut open = start(&rules);
    close_all_may(&rules, &mut open, 5, by, who);
    close_all_may(&rules, &mut open, 6, by, who);
    assert!(
        open_from_outside(&rules, &open, 5) >= rules.least_open,
        "street 5 still has a way from outside: {}",
        open_from_outside(&rules, &open, 5)
    );
    assert!(
        open_from_outside(&rules, &open, 6) >= rules.least_open,
        "street 6 still has a way from outside: {}",
        open_from_outside(&rules, &open, 6)
    );
}

/// CLOSING THE PASSAGE 5-6 FROM STREET 5 LOWERS STREET 6 AS WELL.
///
/// RED 2027-01-02 with each street's way to the neighbour closed on its own.
#[test]
fn closing_the_passage_5_6_from_street_5_lowers_street_6_as_well() {
    let rules = shipped();
    let hold = hold_rules();
    let who = hold::who(&hold, hold.start(2));
    let by = other_side(who).expect("people are the other side");
    let mut open = start(&rules);
    let five = open_count(&open, 5);
    let six = open_count(&open, 6);
    close_passage(&rules, &mut open, 2, 5, 6, by, who).expect("the passage 5-6");
    assert_eq!(open_count(&open, 5), five - 1, "street 5 lost the passage");
    assert_eq!(open_count(&open, 6), six - 1, "street 6 lost the same passage");
}

/// THE PASSAGE BETWEEN 37 AND 1 is one way, because the streets are a ring.
///
/// RED 2027-01-02 with street 37 and street 1 not neighbours.
#[test]
fn the_passage_between_37_and_1() {
    let rules = shipped();
    let hold = hold_rules();
    let who = hold::who(&hold, hold.start(2));
    let by = other_side(who).expect("people are the other side");
    let mut open = start(&rules);
    let first = open_count(&open, 1);
    let last = open_count(&open, rules.streets);
    close_passage(&rules, &mut open, 2, 1, rules.streets, by, who).expect("the passage 1-37");
    assert_eq!(open_count(&open, 1), first - 1, "street 1 lost the passage");
    assert_eq!(open_count(&open, rules.streets), last - 1, "street 37 lost the same passage");
    open_passage(&rules, &mut open, 2, rules.streets, 1, by, who).expect("street 37 opens it again");
    assert_eq!(open_count(&open, 1), first, "street 1 has it again");
    assert_eq!(open_count(&open, rules.streets), last, "street 37 has it again");
}

/// THE TWO FILES AGREE ON HOW MANY STREETS A RING HAS.
///
/// RED 2027-01-02 with ways_in.ron streets left unchecked against hold.ron.
#[test]
fn ways_in_and_hold_count_the_same_streets() {
    let rules = shipped();
    let hold = hold_rules();
    assert_eq!(rules.streets, hold.streets, "ways_in.ron and hold.ron count the same streets");
}
