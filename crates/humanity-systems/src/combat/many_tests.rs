//! Many attackers: a test that prints the time for 6, 50, 100 and 200, and what costs the most.

use super::*;

fn shipped() -> Many {
    Many::load_from_repo().expect("data/combat/many.ron")
}

/// THE COUNTS THE PLAN NAMES are the ones the file holds.
///
/// RED 2027-01-01 with measure_all still returning "not built yet", and with counts left empty.
#[test]
fn the_counts_are_six_fifty_one_hundred_and_two_hundred() {
    let many = shipped();
    assert_eq!(many.counts, vec![6, 50, 100, 200]);
    assert_eq!(many.people, vec![1, 20]);
    assert_eq!(many.step_s, 0.1, "a server step is a tenth of a second");
}

/// A TEST THAT PRINTS THE TIME FOR 6, 50, 100 AND 200, AND WHAT COSTS THE MOST.
/// Two moments of each count, with one person and with twenty: on the way, and at the people
/// once the fight has run. At the people it was a fight: at least one hit landed.
///
/// RED 2027-01-01 with measure_all still returning "not built yet".
/// RED 2027-01-01 again with the fight never reaching the people: hits stayed 0.
#[test]
fn a_step_with_6_50_100_and_200_prints_its_time_and_what_costs_most() {
    let many = shipped();
    let counted = measure_all().expect("the measurement runs");
    assert_eq!(counted.len(), many.counts.len() * many.people.len() * 2, "each count, each crowd, two moments");
    let names = ["doors", "ground", "attack", "ai", "combat"];
    for row in &counted {
        assert!(many.counts.contains(&row.n), "the count {}", row.n);
        assert!(many.people.contains(&row.people), "the people {}", row.people);
        assert!(row.moment == "on the way" || row.moment == "at the people", "{}", row.moment);
        assert_eq!(row.alive, row.n, "{} attackers are still about after the timed steps", row.n);
        assert!(row.first_ms.is_finite() && row.first_ms > 0.0, "{}: first step {} ms", row.n, row.first_ms);
        assert!(row.step_ms.is_finite() && row.step_ms > 0.0, "{}: step {} ms", row.n, row.step_ms);
        assert_eq!(row.parts.len(), names.len(), "{}: every part of the step is timed", row.n);
        for (part, name) in row.parts.iter().zip(names) {
            assert_eq!(part.name, name);
            assert!(part.ms.is_finite() && part.ms >= 0.0, "{}: {name} {} ms", row.n, part.ms);
        }
        let top = row.parts.iter().max_by(|a, b| a.ms.partial_cmp(&b.ms).unwrap()).unwrap();
        assert_eq!(row.costliest, top.name, "{}: what costs the most is the longest part", row.n);
        if row.moment == "at the people" {
            assert!(row.hits >= many.least_hits, "{} attackers, {} people: hits {}, in reach {}", row.n, row.people, row.hits, row.in_reach);
        }
        println!(
            "B1 {} attackers, {} people, {}: first step {:.3} ms, step {:.3} ms; what costs the most: {} ({:.3} ms); doors {:.3}, ground {:.3}, attack {:.3}, ai {:.3}, combat {:.3}; hits {}, in reach {}",
            row.n,
            row.people,
            row.moment,
            row.first_ms,
            row.step_ms,
            row.costliest,
            top.ms,
            row.parts[0].ms,
            row.parts[1].ms,
            row.parts[2].ms,
            row.parts[3].ms,
            row.parts[4].ms,
            row.hits,
            row.in_reach,
        );
    }
}
