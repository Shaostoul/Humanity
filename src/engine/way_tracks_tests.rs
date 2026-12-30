use humanity_ship::ring_plots::{world_plan, SharedPlaces};
use humanity_ship::ship_gen::ShipPlan;

use super::*;
use crate::engine::path_stones::{tests::shader, Paths};
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};

/// The world ship, the shipped lines, and those laid on its first ring for somebody who lives on the third street round it.
pub(in crate::engine) fn laid() -> (ShipPlan, Ways, Net, Vec<Left>) {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let paths = Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read");
    let ways = paths.ways.clone().expect("lines are shipped");
    let (plan, data, _) = world_plan(&dir).expect("the world ship generates");
    let g = &plan.rings[0].grid;
    let doors = crate::engine::street_ways::places(g, &data.rules, &SharedPlaces::load(&dir).expect("the shared places read"));
    let home = [g.round_path_x(2) + g.round_path_m / 2.0, g.ways_round().from_evened(2.4 * g.block_pitch_m)];
    let net = Net::lay(&ways, g, paths.towns, &doors, Some(home));
    let left = (0..ways.lines.len()).map(|l| Left::of(&net, &ways, g, l)).collect();
    (plan, ways, net, left)
}

/// The first ring's floor, counted from the plan's own start.
pub(in crate::engine) fn floor_of(plan: &ShipPlan) -> Floor {
    Floor::new(&plan.rings[0], 0.0).expect("a ring has a floor")
}

/// The eye on a ring's floor, so far along it and round it, in the plan's metres.
pub(in crate::engine) fn eye_at(g: &RingGrid, f: &Floor, along: f64, round: f64, up: f64) -> DVec3 {
    let (sin, cos) = (round / g.radius_m).sin_cos();
    DVec3::new(f.origin_x + f.ends_x[0] + along, -(g.radius_m - up) * cos, (g.radius_m - up) * sin)
}

/// THE SHADER DRAWS THE SAME LINE: over a crossing, from every arm to every other, what stands so far along the track stands so
/// far along the shader's line and in its middle, and both are as long.
/// Seen red (2026-12-26), with a bend a little off its round: "0 to 2, 1.1749778714378212 m along: [-0.0040863752, 1.1633782, 11.749779,
/// 0.31830204]".
#[test]
fn a_turn_is_the_shaders() {
    let module = Evaluator::parse(&shader(Some(&[[0.0; 4]]))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let v2 = |a: f64, b: f64| Value::Composite(vec![Value::F32(a as f32), Value::F32(b as f32)]);
    for (size, lane) in [([11.5, 4.0], [10.5, 1.4]), ([7.5, 4.0], [6.39, 4.0 - 1.0]), ([6.0, 6.0], [1.2, 4.69])] {
        for (from, to) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))).filter(|(a, b)| a != b) {
            let turn = Turn { size, lane, from, to };
            for k in 0..=40 {
                let s = turn.long() * f64::from(k) / 40.0;
                let ([x, y], way) = turn.at(s);
                let args = vec![Value::F32(x as f32), Value::F32(y as f32), v2(size[0], size[1]), v2(lane[0], lane[1]), Value::U32(from as u32), Value::U32(to as u32)];
                let got = ev.call("way_turn", args).expect("way_turn runs").floats().unwrap();
                assert!(got[0].abs() < 2.0e-3 && (f64::from(got[1]) - s).abs() < 2.0e-3 && (f64::from(got[2]) - turn.long()).abs() < 1.0e-3, "{from} to {to}, {s} m along: {got:?}");
                assert!((way[0].hypot(way[1]) - 1.0).abs() < 1.0e-9);
                // The way it says it goes is the way to where it is a little later.
                let ([x1, y1], _) = turn.at((s + 1.0e-4).min(turn.long()));
                assert!((x1 - x) * way[0] + (y1 - y) * way[1] >= -1.0e-9, "{from} to {to} goes back at {s}");
            }
        }
    }
}

/// THE METRES LEFT ARE THE WAY TO THE DOOR: from anywhere near a town centre, on every line, whoever goes on step by step comes nearer by
/// each step, never jumps, and is at a door when none are left.
/// Seen red (2026-12-26), with the same bend: "line 1: 0.061375199577382716 m in a step of 0.04998456584800384".
#[test]
fn the_metres_left_lead_to_the_door() {
    let (plan, ways, net, left) = laid();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let mut walked = 0;
    for (line, l) in left.iter().enumerate() {
        let tracks = Tracks::near((g, f), &net, &ways, l, eye, 220.0);
        assert!(!tracks.stretches.is_empty(), "line {line} lies by the town centre");
        for (i, t) in tracks.stretches.iter().enumerate() {
            let all = t.left_m + t.long_m;
            assert!(t.left_m >= 0.0 && t.long_m > 0.0 && all.is_finite());
            // What comes in where another begins has as much left.
            if let Some(n) = t.next {
                let n = &tracks.stretches[n];
                assert!((t.left_m - n.left_m - n.long_m).abs() < 1.0e-6, "line {line}: {} left, and then {}", t.left_m, n.left_m + n.long_m);
            }
            let mut last = tracks.at(i, 0.0).expect("it begins near").at;
            if all > 180.0 || last.distance(eye) > 60.0 {
                continue;
            }
            let steps = (all / 0.05).ceil();
            for k in 1..=steps as usize {
                let Some(now) = tracks.at(i, all * k as f64 / steps) else { panic!("line {line}: nothing {k} steps on of {steps}") };
                // On the paving, not on the ground under it (BUG-891).
                let over = f.radius_m - f.rise(now.at.z.atan2(-now.at.y)) - now.at.y.hypot(now.at.z);
                assert!((over - humanity_ship::ship_gen::PATH_DEPTH_M).abs() < 0.002, "line {line}: {over} m over the ground");
                let went = now.at.distance(last);
                assert!((0.8 * all / steps..1.02 * all / steps).contains(&went), "line {line}: {went} m in a step of {}", all / steps);
                assert!((now.ahead.length() - 1.0).abs() < 1.0e-9 && now.ahead.dot(now.up).abs() < 1.0e-6);
                last = now.at;
            }
            walked += 1;
            assert!(tracks.at(i, all + PAST_M + 0.1).is_none(), "it goes on past its door");
        }
    }
    assert!(walked > 4, "{walked} stretches were walked to a door");
}

/// WHERE TWO WAYS MEET, WHAT COMES ON ONE COMES ON THE OTHER: things a fixed way apart are at the crossing at the same moment by every way
/// there, each thing is on one stretch at a time, and all of them go toward the door.
#[test]
fn things_that_meet_are_one() {
    let (plan, ways, net, left) = laid();
    let (g, f) = (&plan.rings[0].grid, &floor_of(&plan));
    let eye = eye_at(g, f, g.round_path_x(g.pairs / 2) + 3.0, 5.0, 1.7);
    let mut met = 0;
    for l in &left {
        let tracks = Tracks::near((g, f), &net, &ways, l, eye, 80.0);
        for shift in [0.0, 1.3, 2.9] {
            let all: Vec<_> = tracks.each(5.0, shift).collect();
            for (i, s, n, left) in &all {
                let t = &tracks.stretches[*i];
                assert!(*s > -1.0e-9 && *s <= t.long_m + 1.0e-9 && (*left - (*n as f64 * 5.0 + shift)).abs() < 1.0e-9);
                assert!((t.left_m + t.long_m - s - left).abs() < 1.0e-9);
            }
            let mut on: Vec<(usize, i64)> = all.iter().map(|(i, _, n, _)| (*i, *n)).collect();
            let many = on.len();
            on.sort_unstable();
            on.dedup();
            assert_eq!(on.len(), many, "one is there twice");
            for t in &tracks.stretches {
                met += usize::from(t.next.is_some_and(|n| tracks.stretches.iter().filter(|u| u.next == Some(n)).count() > 1));
            }
        }
    }
    assert!(met > 0, "no two ways meet here");
}
