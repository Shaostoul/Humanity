//! What plays when. Seen red (2026-12-24): a stretch every other time ("the jet has a hole at 0.42 s"), a splash at the
//! nozzle's own moment ("it lands 0.05 s after it was opened"), and a draw that may give the last one again.

use std::path::Path;

use super::*;

const SHIPPED: &str = humanity_core::embedded_data::WATER_FOUNTAINS_RON;
const FRAME: f32 = 1.0 / 60.0;

fn town() -> (Setup, Look, Pieces) {
    let f = Fountains::parse(SHIPPED).expect("the shipped file reads");
    (f.setups["town"].clone(), f.look, Pieces::read(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")))
}

/// The first ring's floor.
fn ring() -> Fall {
    Fall { turn: Vec3::X * (9.80665f32 / 2286.0).sqrt(), pull: 9.80665 }
}

#[test]
fn the_shipped_fountains_read_and_a_broken_file_says_why() {
    let (setup, _, all) = town();
    for names in setup.spouts.iter().flat_map(|s| [&s.jets, &s.drops]) {
        assert!(!all.meant(names).is_empty(), "no piece is called {names:?}");
    }
    let with = |a: &str, b: &str| {
        assert!(SHIPPED.contains(a), "the file has no {a}");
        Fountains::parse(&SHIPPED.replacen(a, b, 1)).unwrap_err()
    };
    assert!(with("speed_m_s: 9.92", "speed_m_s: 900.0").contains("60 metres a second"));
    assert!(with("level_m: 0.37", "level_m: 0.05").contains("level_m is over its bottom_m"));
    assert!(with("outline: [(-2.05, -2.05), (2.05, -2.05), ", "outline: [").contains("three corners"));
    assert!(with("way: (0.0, 1.0, 0.0)", "way: (0.0, 0.0, 0.0)").contains("points somewhere"));
    assert!(with("mirror_steps: 22", "mirror_steps: 1000").contains("mirror_steps"));
    assert!(with("net: 1.0", "nets: 1.0").contains("nets"));
    assert!(with("hiss: ", "hiss: 5").contains("hiss is 5"));
}

#[test]
fn a_jet_leaves_without_a_gap_lands_when_it_falls_and_never_plays_the_same_twice_running() {
    let (setup, look, all) = town();
    let mut p = Playback::new(5);
    let (mut lands_at, mut last, mut born) = (None, None, Vec::new());
    for n in 0..60 * 8 {
        let before = p.playing.len();
        let presses = p.step(FRAME, true, &setup, &look, &ring(), &all);
        let _ = before;
        if lands_at.is_none() && !presses.is_empty() {
            lands_at = Some(n as f32 * FRAME);
        }
        for q in p.playing.iter().filter(|q| q.leaves != Vec3::ZERO && last.is_none_or(|(b, _)| q.born > b)).cloned().collect::<Vec<_>>() {
            if let Some((_, piece)) = last {
                assert_ne!(piece, q.piece.first, "the same stretch twice running at {} s", q.born);
            }
            born.push(q.born);
            last = Some((q.born, q.piece.first));
        }
    }
    let jet = all.named["jet_1"];
    let every = f64::from(jet.tall_m / 9.92);
    for pair in born.windows(2) {
        assert!((pair[1] - pair[0] - every).abs() < 0.12 * every, "the jet has a hole at {:.2} s", pair[0]);
    }
    // 5 m up and down again to the water, 5 cm under the nozzle: 2.03 s.
    let lands = lands_at.expect("it lands");
    assert!((1.98..2.08).contains(&lands), "it lands {lands:.2} s after it was opened");
    // Everything it lands on is where a jet lands on the ring: 0.89 m from the nozzle, to spinward, which is +z here
    // or -z, and nowhere else.
    let splash = p.playing.iter().filter(|q| q.leaves == Vec3::ZERO && q.piece.count > 4000).map(|q| q.at).next();
    if let Some(at) = splash {
        assert!((at.z.abs() - 0.89).abs() < 0.03 && at.x.abs() < 0.01, "it lands at {at}");
    }
    assert!(p.playing.len() < 160, "{} pieces play at once", p.playing.len());
}

/// Drops past the pool wet the rim and the floor, never the water, and dry once it is shut.
#[test]
fn the_stone_round_a_fountain_is_wet_and_dries_when_it_is_shut() {
    let (setup, look, all) = town();
    let w = setup.wets.clone().expect("the town's fountain wets its rim");
    let kinds = crate::renderer::surface_marks::MarkKind::parse(humanity_core::embedded_data::MARKS_KINDS_RON).unwrap();
    assert!(kinds.iter().any(|k| k.id == w.mark), "no mark is called {}", w.mark);
    let mut p = Playback::new(3);
    p.soak(&setup, &ring());
    for _ in 0..600 {
        p.step(FRAME, true, &setup, &look, &ring(), &all);
    }
    let wet = p.spots.len();
    assert!((40..200).contains(&wet), "{wet} spots");
    let outline = &setup.pool.as_ref().unwrap().outline;
    let (mut rim, mut floor) = (0, 0);
    for s in &p.spots {
        let past = past(outline, s.at.x, s.at.z);
        assert!(past > 0.0, "a spot on the water, at {}", s.at);
        assert_eq!(s.at.y, if past <= w.rim_wide_m { w.rim_high_m } else { 0.0 });
        if past <= w.rim_wide_m { rim += 1 } else { floor += 1 }
    }
    assert!(rim > 10 && floor > 10, "{rim} on the rim and {floor} on the floor");
    assert!(p.spots.iter().zip(p.spots.iter().skip(1)).all(|(a, b)| a.born <= b.born));
    for _ in 0..(w.dry_s as usize + 6) * 10 {
        p.step(0.1, false, &setup, &look, &ring(), &all);
    }
    assert!(p.spots.is_empty(), "{} spots are still wet", p.spots.len());
}

#[test]
fn a_closed_spout_runs_dry_and_the_pool_is_left_alone() {
    let (setup, look, all) = town();
    let mut p = Playback::new(9);
    for _ in 0..60 * 4 {
        p.step(FRAME, true, &setup, &look, &ring(), &all);
    }
    assert!(!p.playing.is_empty());
    let mut quiet = 0.0;
    for _ in 0..60 * 6 {
        let presses = p.step(FRAME, false, &setup, &look, &ring(), &all);
        quiet = if presses.is_empty() { quiet + FRAME } else { 0.0 };
    }
    assert!(p.playing.is_empty(), "{} pieces still play", p.playing.len());
    assert!(quiet > 3.0, "something still fell into it {quiet} s ago");
    // Opened again it starts from the nozzle.
    p.step(FRAME, true, &setup, &look, &ring(), &all);
    let presses = p.step(FRAME, true, &setup, &look, &ring(), &all);
    assert!(!p.playing.is_empty() && presses.is_empty());
}

#[test]
fn half_as_large_goes_half_as_high() {
    let (setup, ..) = town();
    let small = setup.sized(0.5);
    let high = |s: &Setup| s.spouts[0].at.1 + s.spouts[0].speed_m_s.powi(2) / (2.0 * 9.80665);
    assert!((high(&small) - 0.5 * high(&setup)).abs() < 1.0e-3, "{} and {} m high", high(&small), high(&setup));
    assert_eq!(small.pool.as_ref().unwrap().outline[2], (1.025, 1.475));
}

#[test]
fn what_lands_weighs_what_a_jet_weighs() {
    let (setup, look, all) = town();
    let mut p = Playback::new(3);
    let mut push = 0.0;
    for n in 0..60 * 8 {
        for q in p.step(FRAME, true, &setup, &look, &ring(), &all) {
            if n >= 60 * 4 {
                // Metres of water on a bell-shaped patch: its volume times the water's weight, for a frame.
                push += q.head_m * std::f32::consts::TAU * q.wide_m * q.wide_m * 1000.0 * 9.80665 * FRAME;
            }
        }
    }
    // 4.87 litres a second at 9.94 m/s are 48 newtons, of which `press` goes into the pool; the drops round it add a little.
    let newtons = push / 4.0;
    assert!((8.0..13.0).contains(&newtons), "it presses with {newtons} N");
}
