//! The sign-in puzzle's rule (puzzle.rs). The website's solver is held to the same numbers by
//! scripts/tests/puzzle-web.test.js, which reads `KNOWN_ANSWER` from puzzle.rs.

use super::*;

fn seed_0_to_31() -> [u8; 32] {
    let mut s = [0u8; 32];
    for (i, b) in s.iter_mut().enumerate() {
        *b = i as u8;
    }
    s
}

/// The pinned answer is what this side's solver finds (the web test pins the website's to it).
/// The pinned numbers were found by web/shared/puzzle.js, so this test passing is also the first
/// proof the two sides agree. Seen red 2026-11-27 with the part index moved before the nonce in
/// `input`: "left: [136, 251, 61, 281], right: [8, 100, 1132, 306]".
#[test]
fn the_known_answer_is_what_the_solver_finds() {
    let p = Puzzle::new(seed_0_to_31(), 8, 4).unwrap();
    let found = solve(&p, || false, |_| {}).expect("not stopped");
    assert_eq!(found, KNOWN_ANSWER.to_vec(), "the rule changed on this side: the website would no longer agree");
    assert!(check(&p, &KNOWN_ANSWER));
}

#[test]
fn an_answer_is_good_only_for_its_own_puzzle() {
    let p = Puzzle::new([7u8; 32], 10, 8).unwrap();
    let answer = solve(&p, || false, |_| {}).unwrap();
    assert!(check(&p, &answer), "the solver's own answer");
    // Another seed (another connection's challenge): a replayed answer.
    let other = Puzzle { seed: [8u8; 32], ..p };
    assert!(!check(&other, &answer), "an answer for one challenge passed another's");
    // One part short, one too many, parts swapped, one nonce changed.
    assert!(!check(&p, &answer[..7]));
    let mut long = answer.clone();
    long.push(answer[0]);
    assert!(!check(&p, &long));
    let mut swapped = answer.clone();
    swapped.swap(0, 1);
    assert!(answer[0] == answer[1] || !check(&p, &swapped), "parts are bound to their index");
    let mut wrong = answer.clone();
    wrong[3] = wrong[3].wrapping_add(1);
    // A neighbour nonce is good by chance once in 2^10: find one that is not, to be sure.
    while part_good(&p, 3, wrong[3]) {
        wrong[3] = wrong[3].wrapping_add(1);
    }
    assert!(!check(&p, &wrong));
    // More bits than the answer was found for: the answer is checked against the asked bits.
    let harder = Puzzle { bits: 30, ..p };
    assert!(!check(&harder, &answer), "an answer for 10 bits passed for 30 (by chance 1 in 2^160)");
}

#[test]
fn leading_zero_bits_reads_the_first_bytes_big_endian() {
    let mut h = [0xffu8; 32];
    assert_eq!(leading_zero_bits(&h), 0);
    h[0] = 0x0f;
    assert_eq!(leading_zero_bits(&h), 4);
    h[0] = 0;
    h[1] = 0x01;
    assert_eq!(leading_zero_bits(&h), 15);
    let zero = [0u8; 32];
    assert_eq!(leading_zero_bits(&zero), 64);
}

/// An app takes no puzzle past the cap, whatever a server sends (review of 2026-11-28, finding 4:
/// up to 32 bits and 64 parts were taken, and a 32-bit part has no answer about one time in three).
/// Seen red 2026-11-28 with `new` checking 32 and 64 again: "17 bits is past the cap".
#[test]
fn a_puzzle_out_of_range_is_not_made() {
    assert!(Puzzle::new([0; 32], 0, 8).is_none());
    assert!(Puzzle::new([0; 32], CAP_BITS, CAP_PARTS).is_some(), "the cap itself is taken");
    assert!(Puzzle::new([0; 32], CAP_BITS + 1, 8).is_none(), "17 bits is past the cap");
    assert!(Puzzle::new([0; 32], 12, 0).is_none());
    assert!(Puzzle::new([0; 32], 12, CAP_PARTS + 1).is_none(), "9 parts is past the cap");
    assert!(Puzzle::from_hex_seed("zz", 12, 8).is_none());
    assert!(Puzzle::from_hex_seed(&"ab".repeat(32), 12, 8).is_some());
}

#[test]
fn a_stop_ends_the_solve() {
    // Past the cap on purpose (built directly, not through `new`): a puzzle that would run for minutes.
    let p = Puzzle { seed: [1u8; 32], bits: 30, parts: 8 };
    let mut asked = 0;
    let out = solve(&p, || { asked += 1; asked > 2 }, |_| {});
    assert!(out.is_none(), "Cancel did not stop the solve");
}

/// A solve always ends: a part with no answer within its limit gives up instead of wrapping round
/// the nonces forever (review of 2026-11-28, finding 4). Seen red 2026-11-28 with the limit check
/// removed from `solve_within`: "has been running for over 60 seconds", killed at 180 s.
#[test]
fn a_solve_with_no_answer_in_reach_gives_up() {
    // 40 bits: no answer in 20,000 tries but by a one-in-fifty-million chance.
    let p = Puzzle { seed: [2u8; 32], bits: 40, parts: 1 };
    let started = std::time::Instant::now();
    assert!(solve_within(&p, 20_000, || false, |_| {}).is_none(), "a solve with no answer in reach gave up");
    assert!(started.elapsed().as_secs() < 5, "and gave up at once");
    // `solve`'s own limit: 64 times a part's average, so a 16-bit part gets 4,194,304 tries.
    assert_eq!(GIVE_UP_FACTOR.saturating_mul(1 << CAP_BITS), 4_194_304);
}

/// What a check costs the relay, measured: printed in microseconds (run with --nocapture; the
/// design doc states the release number). In a debug build the bound is loose; it exists so a
/// change that made a check allocate or loop would show.
#[test]
fn a_check_costs_microseconds() {
    let p = Puzzle::new([3u8; 32], 12, 8).unwrap();
    let answer = solve(&p, || false, |_| {}).unwrap();
    let rounds = 2_000u32;
    let start = std::time::Instant::now();
    for _ in 0..rounds {
        assert!(check(std::hint::black_box(&p), std::hint::black_box(&answer)));
    }
    let per = start.elapsed().as_secs_f64() * 1e6 / f64::from(rounds);
    // And a wrong answer stops at its first bad part: what a flood of garbage costs.
    let garbage = [u32::MAX; 8];
    let start = std::time::Instant::now();
    for _ in 0..rounds {
        let _ = check(std::hint::black_box(&p), std::hint::black_box(&garbage));
    }
    let per_bad = start.elapsed().as_secs_f64() * 1e6 / f64::from(rounds);
    // And the solver's speed on this machine (one thread): what the design's solve times rest on.
    let tries = 200_000u32;
    let start = std::time::Instant::now();
    let hits = (0..tries).filter(|&n| part_good(std::hint::black_box(&p), 0, n)).count();
    let rate = f64::from(tries) / start.elapsed().as_secs_f64();
    println!("puzzle check, 8 parts: {per:.2} us good, {per_bad:.2} us wrong; solver {rate:.0} tries/s ({hits} hits)");
    // What the puzzle stands in front of: one Dilithium3 sign-in check (a wrong signature costs
    // the same as a right one), the work a flood would otherwise make the relay do per attempt.
    let kp = crate::pq_crypto::DilithiumKeypair::from_seed(&crate::pq_crypto::derive_dilithium_seed(&[9u8; 32]));
    let sig = kp.sign(b"hum/identify/v2\nexample");
    let checks = 50u32;
    let start = std::time::Instant::now();
    for _ in 0..checks {
        let _ = crate::pq_crypto::verify_dilithium(std::hint::black_box(&kp.public_key()), b"hum/identify/v2\nexample", &sig);
    }
    let dil = start.elapsed().as_secs_f64() * 1e6 / f64::from(checks);
    println!("one Dilithium3 check: {dil:.1} us ({:.0} puzzle checks)", dil / per);
    assert!(per < 2_000.0, "a check took {per} us");
}
