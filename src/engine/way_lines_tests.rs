use std::collections::HashSet;

use humanity_ship::ring_plots::{world_plan, SharedPlaces};
use humanity_ship::ship_gen::ShipPlan;

use super::*;
use crate::engine::path_stones::{tests::shader, Paths};
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> Ways {
    Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read").ways.expect("lines are shipped")
}

/// The world ship and the doors of its first ring's places.
fn the_ring() -> (ShipPlan, Places) {
    let (plan, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    let shared = SharedPlaces::load(&data_dir()).expect("the shared places read");
    let doors = crate::engine::street_ways::places(&plan.rings[0].grid, &data.rules, &shared);
    (plan, doors)
}

/// The front door of somebody who lives on the third street round the ring, so many blocks round it.
fn door_at(g: &RingGrid, blocks: f64) -> [f64; 2] {
    [g.round_path_x(2) + g.round_path_m / 2.0, g.ways_round().from_evened(blocks * g.block_pitch_m)]
}

/// Which way a line leads by its byte: on, back, or both ways to a door at a share of the piece.
fn read(code: u8) -> (bool, bool, Option<f64>) {
    match u32::from(code) {
        0 => (false, false, None),
        1 => (true, false, None),
        2 => (false, true, None),
        c => {
            let (by, place) = ((c - 3) / DOORS, (c - 3) % DOORS);
            (by != 1, by != 0, Some((f64::from(place) + 0.5) / f64::from(DOORS)))
        }
    }
}

/// Seen red (2026-12-25), while a swell might come ten times a second: "called `Result::unwrap_err()` on an `Ok` value".
#[test]
fn a_broken_bundle_says_why() {
    let good = shipped();
    assert!(good.check().is_ok());
    let broken = |change: &dyn Fn(&mut Ways)| {
        let mut w = good.clone();
        change(&mut w);
        w.check().unwrap_err()
    };
    // Six lines side by side are strong stripes.
    let six = broken(&|w| {
        w.lines.push(w.lines[0].clone());
        for l in [&mut w.main_m, &mut w.avenue_m, &mut w.round_m] {
            l.push(1.0);
        }
    });
    assert!(six.contains("lines"), "{six}");
    assert!(broken(&|w| w.avenue_m.truncate(2)).contains("avenue_m"));
    assert!(broken(&|w| w.swell_s = 0.2).contains("swell_s"), "a swell five times a second would flash");
    assert!(broken(&|w| w.lines[0].glow[0] = 7.0).contains("glow"));
}

/// THE LINES LEAD THERE: from every crossing a line starts at, whoever follows it street by street comes to a door of a
/// place it is for, the nearest one, by a way that is no longer than the streets allow.
/// Seen red (2026-12-25), when the last stretch to a door counted nine times: "line 0 leads one way from crossing 0, 2 on:
/// []".
#[test]
fn following_a_line_leads_to_the_nearest_door() {
    let (plan, places) = the_ring();
    let (ways, g) = (shipped(), &plan.rings[0].grid);
    let s = Streets::of(g);
    // Somebody lives half way round.
    let home = door_at(g, 30.4);
    let net = Net::lay(&ways, g, 8, &places, Some(home));
    let around = g.block_pitch_m * g.blocks as f64;
    // On a net of streets the shortest way is as far along as round, and a town's own street counts as wide as the others.
    let apart = |(m, k): (usize, usize), [x, y]: [f64; 2]| {
        let turn = (m as f64 * g.block_pitch_m - g.ways_round().evened(y)).rem_euclid(around);
        (s.first_m + k as f64 * g.pair_pitch_m - x).abs() + turn.min(around - turn)
    };
    for (n, line) in ways.lines.iter().enumerate() {
        let doors: Vec<[f64; 2]> = match &line.to {
            To::Place(name) => places.get(name).unwrap_or_else(|| panic!("a place is called {name}: {:?}", places.keys())).clone(),
            To::Home => vec![home],
        };
        assert!(!doors.is_empty());
        // Each town's own Main street: eight of them, evenly round.
        for m in (0..8).map(|t| (t as f64 * s.blocks as f64 / 8.0).round() as usize) {
            for k in 0..=s.pairs {
                let nearest = doors.iter().map(|d| apart((m, k), *d)).fold(f64::MAX, f64::min);
                let (mut here, mut gone) = (s.crossing(m, k), 0.0);
                let door = loop {
                    // The one line that leads away from here.
                    let away: Vec<(usize, bool)> = s.at(here).filter(|&(piece, starts)| { let (on, back, _) = read(net.pieces[piece][n]); if starts { on } else { back } }).collect();
                    assert_eq!(away.len(), 1, "line {n} leads one way from crossing {m}, {k} on: {away:?}");
                    let (piece, starts) = away[0];
                    let (first, last, long) = s.ends(piece);
                    if let (_, _, Some(share)) = read(net.pieces[piece][n]) {
                        gone += long * if starts { share } else { 1.0 - share };
                        break (piece, share);
                    }
                    gone += long;
                    assert!(gone < around, "line {n} from {m}, {k} never ends");
                    here = if starts { last } else { first };
                };
                assert!(doors.iter().any(|d| { let (piece, place) = s.door(*d); piece == door.0 && (f64::from(place) + 0.5) / f64::from(DOORS) == door.1 }), "line {n} ends at no door of its place");
                // A door's place is rounded to 1.3 m, and the crossings' width is not in the shares. To keep to the streets
                // that carry them all it may go a hundredth further.
                assert!(gone > nearest - 6.0 && gone < nearest * 1.011 + 6.0, "line {n} from {m}, {k}: {gone:.0} m, the nearest is {nearest:.0} m away");
            }
        }
        // And from their own front door, whatever street that is on.
        let own = net.pieces[s.door(home).0][n];
        assert!(own != 0, "line {n} passes the person's own door");
    }
}

/// QUIET STREETS STAY QUIET, and nobody else's computer has the line to your home.
/// Seen red (2026-12-24), when a way took any of the streets that were as short: "54% of the streets have lines".
#[test]
fn most_streets_have_no_line_and_a_home_is_not_told() {
    let (plan, places) = the_ring();
    let (ways, g) = (shipped(), &plan.rings[0].grid);
    let home = door_at(g, 30.4);
    let (without, with) = (Net::lay(&ways, g, 8, &places, None), Net::lay(&ways, g, 8, &places, Some(home)));
    let n = ways.lines.iter().position(|l| l.to == To::Home).expect("one leads home");
    assert!(without.pieces.iter().all(|p| p[n] == 0));
    assert!(with.pieces.iter().any(|p| p[n] != 0));
    let some = without.pieces.iter().filter(|p| **p != [0; 2 * EACH]).count() as f64 / without.pieces.len() as f64;
    assert!((0.05..0.5).contains(&some), "{:.0}% of the streets have lines", some * 100.0);
}

/// The table fits the numbers it is sent as, and the shader reads back what was laid.
/// Seen red (2026-12-25), when the third line was looked for in the second number: "piece 0, line 2: U32(0), not 1".
#[test]
fn the_shader_reads_the_table() {
    let (plan, places) = the_ring();
    let g = &plan.rings[0].grid;
    let net = Net::lay(&shipped(), g, 8, &places, Some(door_at(g, 30.4)));
    let rows = net.rows();
    assert!(rows.iter().flatten().all(|v| *v >= 0.0 && *v < 16_777_216.0 && v.fract() == 0.0));
    // As much of it as the interpreter carries at once.
    let from = net.pieces.iter().position(|p| p.iter().filter(|c| **c != 0).count() >= 3).expect("a street has three lines") & !1;
    let part: Vec<[f32; 4]> = std::iter::once(rows[0]).chain(rows[1 + from / 2..].iter().take(8).copied()).collect();
    let module = Evaluator::parse(&shader(Some(&part))).expect("the part parses");
    let ev = Evaluator::new(&module);
    for i in 0..16 {
        let piece = ev.call("way_piece", vec![Value::U32(0), Value::U32(i)]).expect("way_piece runs");
        for n in 0..MOST {
            let code = ev.call("way_code", vec![piece.clone(), Value::U32(n as u32)]).expect("way_code runs");
            let laid = net.pieces[from + i as usize][n];
            assert!(matches!(code, Value::U32(c) if c == u32::from(laid)), "piece {i}, line {n}: {code:?}, not {laid}");
            for t in [0.01, 0.3, 0.7, 0.99] {
                let leads = ev.call("way_leads", vec![Value::U32(u32::from(laid)), Value::F32(t)]).expect("way_leads runs").floats().unwrap()[0];
                let (on, back, door) = read(laid);
                let wanted = match door {
                    None => f32::from(on) - f32::from(back),
                    Some(d) => if f64::from(t) < d { f32::from(on) } else { -f32::from(back) },
                };
                assert_eq!(leads, wanted, "piece {i}, line {n}, {t}: {laid}");
            }
        }
    }
}

/// THE FIVE LOOKS: none reaches further to the side than a line is drawn, each is another shape than the others, goes on without a seam where one
/// piece of street ends and the next begins, and from far off, where it is a plain band, is as bright as from near.
/// Seen red (2026-12-25), with the bolt's average a quarter too wide: "look 2: it covers 0.015727943 m to each side, and
/// 0.0197 from far off".
#[test]
fn every_look_is_its_own_and_keeps_its_light() {
    let module = Evaluator::parse(&shader(Some(&[[0.0; 4]]))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let number = |f: &str, args: Vec<Value>| ev.call(f, args).unwrap_or_else(|e| panic!("{f}: {e:?}")).floats().unwrap()[0];
    let shape = |look: u32, u: f32, s: f32, long: f32| number("way_shape", vec![Value::U32(look), Value::F32(u), Value::F32(s), Value::F32(long)]);
    let mut seen: Vec<Vec<bool>> = Vec::new();
    // As large as it is laid close by, and as it is from high up, where each stroke is wider too.
    const BOLD: (f32, f32) = (1.12, 0.009);
    for look in 0..5 {
        let long = 68.0;
        // Whole laps of all but the vine's slow sway: 6.8 m of the 68.
        let (mut inside, across, along) = (Vec::new(), 50, 272);
        for i in 0..across * along {
            let u = ((i % across) as f32 + 0.5) / across as f32 * 0.2 - 0.1;
            let s = ((i / across) as f32 + 0.5) / along as f32 * 6.8;
            let d = shape(look, u, s, long);
            // Laid smaller, and with its outline (WAY_SCALE, WAY_RIM, WAY_REACH).
            assert!(d > 0.0 || u.abs() * 0.62 + 0.011 < 0.07, "look {look} reaches {u} m to the side");
            inside.push(d < 0.0);
        }
        let bold = (0..across * along).filter(|i| {
            let u = ((i % across) as f32 + 0.5) / across as f32 * 0.24 - 0.12;
            let s = ((i / across) as f32 + 0.5) / along as f32 * 6.8 * BOLD.0;
            shape(look, u / BOLD.0, s / BOLD.0, long) * BOLD.0 < BOLD.1
        });
        let covers = bold.count() as f32 / inside.len() as f32 * 0.12;
        let half = number("way_half", vec![Value::U32(look)]);
        assert!((covers / half - 1.0).abs() < 0.14, "look {look}: it covers {covers} m to each side, and {half} from far off");
        for k in 0..12 {
            let u = k as f32 / 11.0 * 0.12 - 0.06;
            // Only what is near enough to be drawn.
            let (a, b) = (shape(look, u, long - 1.0e-4, long).min(3.0e-3), shape(look, u, 1.0e-4, long).min(3.0e-3));
            assert!((a - b).abs() < 1.0e-3, "look {look} has a seam at {u}: {a} and {b}");
        }
        for (other, o) in seen.iter().enumerate() {
            let same = o.iter().zip(&inside).filter(|(a, b)| **a && **b).count() as f32 / inside.iter().filter(|i| **i).count() as f32;
            assert!(same < 0.85, "look {look} lies {:.0}% on look {other}", same * 100.0);
        }
        seen.push(inside);
    }
}

/// FROM 30 M UP A LINE STILL IS A SHAPE: arrowheads, leaves and houses, not an even band. Along each line at least a sixth of what
/// a pixel there sees of it comes and goes, and no two lines come and go alike; as close as you stand to one it is as thin as before.
/// Seen red (2026-12-26), when a plain band took over from 2 cm a pixel: "line 0 is an even band from 30 m up:
/// 0.00000016421635".
#[test]
fn a_line_is_still_a_shape_from_thirty_metres() {
    let rows = shipped().rows_with(1.0, None, &[]);
    let module = Evaluator::parse(&shader(Some(&rows))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let zero = || Value::vec(&[0.0; 3]);
    let laid = || Value::Composite(vec![Value::Composite(vec![zero(), Value::vec(&[0.0, 1.0, 0.0]), Value::F32(0.0), Value::F32(0.8), Value::F32(1.0), zero()]), zero(), zero(), Value::F32(0.0)]);
    let sends = |n: u32, u: f32, s: f32, px: f32| {
        let f = Value::F32;
        let args = vec![Value::U32(0), Value::U32(n), f(u), f(s), f(68.0), Value::vec(&[px, px]), f(10.0), f(0.0), f(0.0), f(1.0), laid()];
        let Value::Composite(out) = ev.call("way_draw", args).expect("way_draw runs") else { panic!("a struct") };
        out[1].floats().unwrap()[..3].iter().sum::<f32>()
    };
    // Of a line's light, how much of each pixel: across the line and along it, by pixels as wide as 30 m up.
    let seen = |n: u32, px: f32| -> Vec<f32> {
        let of: Vec<f32> = (0..9 * 90).map(|i| sends(n, ((i % 9) as f32 - 4.0) * px, (i / 9) as f32 * px + 20.0, px)).collect();
        let most = of.iter().copied().fold(0.0, f32::max);
        of.iter().map(|v| v / most).collect()
    };
    let shapes: Vec<Vec<f32>> = (0..5).map(|n| seen(n, 0.027)).collect();
    // How far a line is from being the same all along, and from another line.
    let apart = |a: &[f32], b: &[f32]| (a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>()) / a.iter().sum::<f32>();
    for (n, a) in shapes.iter().enumerate() {
        let even: Vec<f32> = (0..a.len()).map(|i| (0..90).map(|k| a[k * 9 + i % 9]).sum::<f32>() / 90.0).collect();
        assert!(apart(a, &even) > 0.16, "line {n} is an even band from 30 m up: {}", apart(a, &even));
        for (m, b) in shapes.iter().enumerate().skip(n + 1) {
            assert!(apart(a, b) > 0.3, "lines {n} and {m} look alike from 30 m up: {}", apart(a, b));
        }
    }
    let covers = |n: u32, px: f32| (0..48 * 90).map(|i| sends(n, ((i % 48) as f32 - 23.5) * 0.005, (i / 48) as f32 * 0.025 + 20.0, px)).sum::<f32>();
    for n in 0..5 {
        let grows = covers(n, 0.027) / covers(n, 0.004);
        assert!((1.6..5.0).contains(&grows), "line {n} is {grows} times as much from 30 m up as at your feet");
    }
}

/// A NAME COMES BACK as it was drawn, dot by dot, where the line's row says it lies.
/// Seen red (2026-12-25), with sixteen shades divided by sixteen: "dot 0, 1".
#[test]
fn the_shader_reads_a_name() {
    let ways = shipped();
    let name = Name { wide: 7, dots: (0..7 * NAME_DOTS).map(|i| (i * 7 % 16) as u8).collect() };
    let mut names = vec![None; ways.lines.len()];
    names[1] = Some(Name { wide: 3, dots: vec![15; 3 * NAME_DOTS as usize] });
    names[3] = Some(name.clone());
    let rows = ways.rows_with(1.0, Some(0.5), &names);
    let row = rows[LINE_ROWS * 3 + 3];
    assert_eq!((row[1], rows[3][1]), (7.0, 0.0), "how long the fourth line's name is, and the first has none");
    // As much as the interpreter carries: the name alone.
    let module = Evaluator::parse(&shader(Some(&rows[row[0] as usize..]))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let dot = |x: i32, y: i32| ev.call("way_dot", vec![Value::U32(0), Value::I32(7), Value::I32(x), Value::I32(y)]).expect("way_dot runs").floats().unwrap()[0];
    for x in 0..7 {
        for y in 0..NAME_DOTS as i32 {
            let drawn = name.dots[(x * NAME_DOTS as i32 + y) as usize];
            assert!((dot(x, y) - f32::from(drawn) / 15.0).abs() < 1.0e-4, "dot {x}, {y}");
        }
    }
    assert_eq!([dot(-1, 3), dot(7, 3), dot(2, -1), dot(2, 32)], [0.0; 4], "and nothing beside it");
}

/// THEY TURN CORNERS: on every way through a crossing, how far to the side and how far along are a metre a metre, with
/// no jump, from the middle of the lane where it comes in to the middle of the lane where it goes out.
/// Seen red (2026-12-25), with a bend that began 35 cm early: "0 to 2 starts -0.3499999 m on, -0 m aside".
#[test]
fn a_line_goes_round_a_corner_without_a_break() {
    let module = Evaluator::parse(&shader(Some(&[[0.0; 4]]))).expect("the part parses");
    let ev = Evaluator::new(&module);
    // An avenue 8 m wide and a street round the ring 6 m wide, and a lane of each that no other has.
    let (size, lane) = ([8.0f32, 6.0], [7.22f32, 4.49]);
    let turn = |x: f32, y: f32, a: u32, b: u32| {
        let v = ev.call("way_turn", vec![Value::F32(x), Value::F32(y), Value::vec(&size), Value::vec(&lane), Value::U32(a), Value::U32(b)]).expect("way_turn runs").floats().unwrap();
        [v[0], v[1], v[2]]
    };
    // Where each arm's lane meets the crossing's edge.
    let edge = [[0.0, lane[0]], [size[1], lane[0]], [lane[1], 0.0], [lane[1], size[0]]];
    for a in 0..4u32 {
        for b in (0..4u32).filter(|b| *b != a) {
            let [u, s, _] = turn(edge[a as usize][0], edge[a as usize][1], a, b);
            assert!(u.abs() < 1.0e-3 && s.abs() < 1.0e-3, "{a} to {b} starts {s} m on, {u} m aside");
            let [u, s, long] = turn(edge[b as usize][0], edge[b as usize][1], a, b);
            assert!(u.abs() < 1.0e-3 && (s - long).abs() < 1.0e-3, "{a} to {b} ends {s} m on of {long}, {u} m aside");
            let mut on_it = HashSet::new();
            for i in 0..60 * 80 {
                let (x, y) = ((i % 60) as f32 * 0.1 + 0.05, (i / 60) as f32 * 0.1 + 0.05);
                let [u, s, _] = turn(x, y, a, b);
                if u.abs() > 0.2 || s < 0.05 || s > long - 0.05 {
                    continue;
                }
                on_it.insert((s * 2.0) as i32);
                let h = 0.004;
                let (dx, dy) = (turn(x + h, y, a, b), turn(x, y + h, a, b));
                let steep = |k: usize, at: f32| ((dx[k] - at) / h).hypot((dy[k] - at) / h);
                assert!((steep(0, u) - 1.0).abs() < 0.08, "{a} to {b} at {x}, {y}: {} m aside a metre", steep(0, u));
                // Along it, the inside of the bend is shorter than the middle and the outside longer.
                assert!((0.6..2.4).contains(&steep(1, s)), "{a} to {b} at {x}, {y}: {} m on a metre", steep(1, s));
            }
            assert!(on_it.len() as f32 > long * 2.0 - 2.0, "{a} to {b}: no gap along {long} m, {} halves seen", on_it.len());
        }
    }
}
