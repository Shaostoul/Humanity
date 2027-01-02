//! A place held or lost: tests with made-up crowds, hour by hour.

use super::*;

fn shipped() -> Hold {
    Hold::load(&humanity_core::storage::data_dir()).expect("data/combat/hold.ron")
}

fn crowd(people: u32, aliens: u32) -> Crowd {
    Crowd { people, aliens }
}

/// THE SHIPPED FILE READS, and Town 1 of ring 2 is the first place.
///
/// RED 2027-01-01 with Hold::load still refusing the file.
#[test]
fn the_shipped_hold_file_reads() {
    let rules = shipped();
    assert_eq!(rules.streets, 37, "37 streets round a ring");
    assert_eq!(rules.towns, 8);
    assert_eq!((rules.first_ring, rules.first_town), (2, 1), "the first task of the back ring");
    assert!(rules.few >= 1);
    assert!(rules.most_count >= rules.few);
    assert!(rules.floor <= rules.lost_at);
    assert!(rules.lost_at < rules.held_at);
}

/// RING 2 TOWN 1 STARTS LOST. Ring 1 starts held: no aliens come there.
///
/// RED 2027-01-01 with start always 0.5.
#[test]
fn ring_2_town_1_starts_lost_and_ring_1_starts_held() {
    let rules = shipped();
    let lost = rules.start(2);
    let held = rules.start(1);
    assert_eq!(who(&rules, lost), Holds::Aliens, "ring 2 starts lost");
    assert_eq!(who(&rules, held), Holds::People, "ring 1 starts held");
    assert_eq!(lost, rules.start_ring2);
    assert_eq!(held, rules.start_ring1);
}

/// MORE PEOPLE TAKE A STREET FASTER. Hour by hour, four people pass two.
///
/// RED 2027-01-01 with after_hours leaving the hold as it was.
#[test]
fn more_people_take_a_street_faster_hour_by_hour() {
    let rules = shipped();
    let start = rules.start(2);
    let two = hour_by_hour(&rules, 2, start, crowd(2, 0), 4);
    let four = hour_by_hour(&rules, 2, start, crowd(4, 0), 4);
    assert_eq!(two.len(), 4);
    assert_eq!(four.len(), 4);
    for hour in 1..=4 {
        let a = two[(hour - 1) as usize];
        let b = four[(hour - 1) as usize];
        assert_eq!(a.hour, hour);
        assert_eq!(b.hour, hour);
        assert!(b.hold > a.hold, "hour {hour}: four people {} vs two {}", b.hold, a.hold);
        assert!(a.hold > start, "hour {hour}: two people raised it from {start} to {}", a.hold);
    }
}

/// STANDING LONGER TAKES A STREET. One hour is not enough; enough hours hold it.
///
/// RED 2027-01-01 with after_hours leaving the hold as it was.
#[test]
fn standing_longer_takes_a_street() {
    let rules = shipped();
    let start = rules.start(2);
    let one = after_hours(&rules, 2, start, crowd(4, 0), 1.0);
    assert_ne!(who(&rules, one), Holds::People, "one hour with four people is not yet held");
    let mut hours = 1u32;
    let mut hold = start;
    while who(&rules, hold) != Holds::People && hours < 48 {
        hold = after_hours(&rules, 2, hold, crowd(4, 0), 1.0);
        hours += 1;
    }
    assert_eq!(who(&rules, hold), Holds::People, "standing long enough holds the street");
    assert!(hours > 1, "it took more than one hour");
}

/// ALIENS STANDING THERE LOSE THE STREET, hour by hour.
///
/// RED 2027-01-01 with after_hours leaving the hold as it was.
#[test]
fn aliens_standing_there_lose_the_street_hour_by_hour() {
    let rules = shipped();
    let start = 1.0;
    let hours = hour_by_hour(&rules, 2, start, crowd(0, 4), 6);
    assert_eq!(hours.len(), 6);
    let mut last = start;
    for row in &hours {
        assert!(row.hold <= last, "hour {}: {} rose from {last}", row.hour, row.hold);
        if last > 0.0 {
            assert!(row.hold < last, "hour {}: {} fell from {last}", row.hour, row.hold);
        }
        last = row.hold;
    }
    assert_eq!(who(&rules, last), Holds::Aliens, "six hours of four aliens lose a held street");
}

/// WHEN NOBODY STANDS IT GOES BACK SLOWLY, hour by hour, slower than aliens standing there.
///
/// RED 2027-01-01 with after_hours leaving the hold as it was.
#[test]
fn when_nobody_stands_it_goes_back_slowly_hour_by_hour() {
    let rules = shipped();
    let start = 1.0;
    let empty = hour_by_hour(&rules, 2, start, crowd(0, 0), 8);
    let aliens = hour_by_hour(&rules, 2, start, crowd(0, 4), 8);
    assert_eq!(empty.len(), 8);
    let mut last = start;
    for (e, a) in empty.iter().zip(aliens.iter()) {
        assert!(e.hold < last, "hour {}: empty {} fell from {last}", e.hour, e.hold);
        assert!(e.hold > a.hold, "hour {}: empty {} is slower than aliens {}", e.hour, e.hold, a.hold);
        last = e.hold;
    }
    assert!(last > rules.floor, "eight empty hours have not yet reached the floor");
}

/// GOING BACK NEVER SO FAR THAT FEW PEOPLE HAVE NOTHING TO DO.
/// After a long empty spell the street sits on the floor: still lost, still a foothold, and few
/// people standing there still have hours of work to hold it again.
///
/// RED 2027-01-01 with after_hours leaving the hold as it was, and with the floor unused.
#[test]
fn going_back_never_so_far_that_few_people_have_nothing_to_do() {
    let rules = shipped();
    let mut hold = 1.0;
    for _ in 0..80 {
        hold = after_hours(&rules, 2, hold, crowd(0, 0), 1.0);
    }
    assert!((hold - rules.floor).abs() < 1e-9, "going back stopped at the floor, got {hold}");
    assert_eq!(who(&rules, hold), Holds::Aliens, "on the floor the street is lost");
    assert!(hold > rules.start_ring2, "the floor is a foothold above the start");
    let few = crowd(rules.few, 0);
    let after_one = after_hours(&rules, 2, hold, few, 1.0);
    assert!(after_one > hold, "few people still raise it");
    assert_ne!(who(&rules, after_one), Holds::People, "one hour of few people is not yet held: they still have work");
    let mut hours = 1u32;
    let mut now = after_one;
    while who(&rules, now) != Holds::People && hours < 48 {
        now = after_hours(&rules, 2, now, few, 1.0);
        hours += 1;
    }
    assert_eq!(who(&rules, now), Holds::People, "few people can hold the street again");
    assert!(hours > 1, "they still had work after the first hour");
}

/// AN EMPTY WEEK ON RING 1: every street stays held, hour by hour. No aliens come there.
///
/// RED 2027-01-01 with after_hours sending an empty street back whatever the ring.
#[test]
fn an_empty_week_on_ring_1_leaves_every_street_held() {
    let rules = shipped();
    let mut streets = vec![rules.start(1); rules.streets as usize];
    for hour in 1..=168 {
        for street in &mut streets {
            *street = after_hours(&rules, 1, *street, crowd(0, 0), 1.0);
        }
        for (i, &hold) in streets.iter().enumerate() {
            assert_eq!(who(&rules, hold), Holds::People, "hour {hour}, street {}: hold {hold}", i + 1);
            assert!((hold - rules.start_ring1).abs() < 1e-9, "hour {hour}, street {}: hold {hold}", i + 1);
        }
        assert_eq!(town_who(&rules, &streets), Holds::People, "hour {hour}: ring 1 town still held");
    }
}

/// FEW PEOPLE WALKING A WEEK NEVER HOLD THE TOWN. Twenty who share out the streets do.
/// The crowd does the work: nobody writes 1.0 onto a street by hand.
///
/// RED 2027-01-01 with the old test writing 1.0 into three streets.
#[test]
fn few_people_walking_a_week_never_hold_the_town_and_twenty_sharing_do() {
    let rules = shipped();
    let week = 168u32;
    let mut few_town = vec![rules.start(2); rules.streets as usize];
    for hour in 0..week {
        let mut standing = vec![0u32; rules.streets as usize];
        for person in 0..rules.few {
            let street = ((hour + person) % u32::from(rules.streets)) as usize;
            standing[street] += 1;
        }
        for (i, street) in few_town.iter_mut().enumerate() {
            *street = after_hours(&rules, 2, *street, crowd(standing[i], 0), 1.0);
        }
        assert_ne!(town_who(&rules, &few_town), Holds::People, "hour {}: few walking held the town", hour + 1);
    }

    let mut twenty = vec![rules.start(2); rules.streets as usize];
    for _hour in 0..week {
        let mut standing = vec![0u32; rules.streets as usize];
        for person in 0..20u32 {
            standing[(person % u32::from(rules.streets)) as usize] += 1;
        }
        for (i, street) in twenty.iter_mut().enumerate() {
            *street = after_hours(&rules, 2, *street, crowd(standing[i], 0), 1.0);
        }
    }
    assert_eq!(town_who(&rules, &twenty), Holds::People, "twenty sharing the streets hold the town");
}

/// A TOWN IS HELD WHEN ENOUGH STREETS ARE HELD, and lost when enough are lost.
///
/// RED 2027-01-01 with town_who always Neither.
#[test]
fn a_town_is_held_when_enough_streets_are_held() {
    let rules = shipped();
    let need = streets_to_hold(&rules) as usize;
    let mut streets = vec![0.0; rules.streets as usize];
    assert_eq!(town_who(&rules, &streets), Holds::Aliens, "every street lost: the town is lost");
    for street in streets.iter_mut().take(need) {
        *street = 1.0;
    }
    assert_eq!(town_who(&rules, &streets), Holds::People, "{need} streets held: the town is held");
    streets[0] = 0.0;
    assert_ne!(town_who(&rules, &streets), Holds::People, "one street short: the town is not held");
}

/// MORE PEOPLE THAN THE STREET COUNTS DO NOT TAKE IT FASTER.
///
/// RED 2027-01-01 with take_per_person_hour counting every person on the street.
#[test]
fn more_people_than_the_street_counts_do_not_take_it_faster() {
    let rules = shipped();
    let start = rules.start(2);
    let counted = after_hours(&rules, 2, start, crowd(rules.most_count, 0), 1.0);
    let crowd_of_a_hundred = after_hours(&rules, 2, start, crowd(100, 0), 1.0);
    assert!((counted - crowd_of_a_hundred).abs() < 1e-9, "a hundred counted as {}: {counted} vs {crowd_of_a_hundred}", rules.most_count);
    let fewer = after_hours(&rules, 2, start, crowd(rules.most_count.saturating_sub(1).max(1), 0), 1.0);
    assert!(counted > fewer, "up to most_count, more people still take it faster");
}

/// A BIG CROWD DOES NOT LOSE TO A SMALL ONE. The cut is on the surplus, not on the count:
/// 50 people against 8 aliens still take the street; 50 aliens against 8 people take it back
/// no faster than most_count aliens would.
///
/// RED 2027-01-01 with after_hours cutting the people to most_count before comparing them
/// with the aliens: 50 against 8 counted as 6 against 8, and the hold fell.
#[test]
fn a_big_crowd_does_not_lose_to_a_small_one() {
    let rules = shipped();
    let start = 0.5;
    let after_people = after_hours(&rules, 2, start, crowd(50, 8), 1.0);
    assert!(after_people > start, "50 people against 8 aliens: hold rose from {start} to {after_people}");
    let after_aliens = after_hours(&rules, 2, start, crowd(8, 50), 1.0);
    let most_aliens = after_hours(&rules, 2, start, crowd(0, rules.most_count), 1.0);
    assert!(after_aliens < start, "50 aliens against 8 people: hold fell from {start} to {after_aliens}");
    assert!(after_aliens >= most_aliens - 1e-9, "50 aliens fell faster than most_count: {after_aliens} vs {most_aliens}");
}

/// A BROKEN FILE IS REFUSED.
///
/// RED 2027-01-01 with from_ron accepting a file whose lost_at sits above held_at.
#[test]
fn a_broken_hold_file_is_refused() {
    let bad = r#"(
        start_ring1: 1.0, start_ring2: 0.0, held_at: 0.25, lost_at: 0.75,
        take_per_person_hour: 0.10, most_count: 6, lose_per_alien_hour: 0.08, back_per_hour: 0.03,
        floor: 0.20, few: 3, town_held_share: 0.5, streets: 37, towns: 8,
        first_ring: 2, first_town: 1,
    )"#;
    assert!(Hold::from_ron(bad.as_bytes()).is_err(), "lost_at above held_at is refused");
}
