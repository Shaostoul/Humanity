//! Many attackers: a test that prints the time for 6, 50, 100 and 200, and what costs the most.

use super::*;

fn shipped() -> Many {
    Many::load(&humanity_core::storage::data_dir()).expect("data/combat/many.ron")
}

/// THE COUNTS THE PLAN NAMES are the ones the file holds.
///
/// RED 2027-01-01 with measure_all still returning "not built yet", and with counts left empty.
#[test]
fn the_counts_are_six_fifty_one_hundred_and_two_hundred() {
    let many = shipped();
    assert_eq!(many.counts, vec![6, 50, 100, 200]);
    assert_eq!(many.step_s, 0.1, "a server step is a tenth of a second");
}

/// A TEST THAT PRINTS THE TIME FOR 6, 50, 100 AND 200, AND WHAT COSTS THE MOST.
///
/// RED 2027-01-01 with measure_all still returning "not built yet".
#[test]
fn a_step_with_6_50_100_and_200_prints_its_time_and_what_costs_most() {
    let many = shipped();
    let counted = measure_all().expect("the measurement runs");
    assert_eq!(counted.len(), many.counts.len(), "one row for each count");
    let names = ["doors", "ground", "attack", "ai", "combat"];
    for (row, n) in counted.iter().zip(&many.counts) {
        assert_eq!(row.n, *n, "the count");
        assert_eq!(row.alive, *n, "{n} attackers are still about after the timed steps");
        assert!(row.first_ms.is_finite() && row.first_ms > 0.0, "{n}: first step {} ms", row.first_ms);
        assert!(row.step_ms.is_finite() && row.step_ms > 0.0, "{n}: step {} ms", row.step_ms);
        assert_eq!(row.parts.len(), names.len(), "{n}: every part of the step is timed");
        for (part, name) in row.parts.iter().zip(names) {
            assert_eq!(part.name, name);
            assert!(part.ms.is_finite() && part.ms >= 0.0, "{n}: {name} {} ms", part.ms);
        }
        let top = row.parts.iter().max_by(|a, b| a.ms.partial_cmp(&b.ms).unwrap()).unwrap();
        assert_eq!(row.costliest, top.name, "{n}: what costs the most is the longest part");
        println!(
            "B1 {n} attackers: first step {:.3} ms, step {:.3} ms; what costs the most: {} ({:.3} ms); doors {:.3}, ground {:.3}, attack {:.3}, ai {:.3}, combat {:.3}",
            row.first_ms,
            row.step_ms,
            row.costliest,
            top.ms,
            row.parts[0].ms,
            row.parts[1].ms,
            row.parts[2].ms,
            row.parts[3].ms,
            row.parts[4].ms,
        );
    }
}
