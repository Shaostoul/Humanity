//! The checks on the pasture belt's fence (pasture_fence.rs), on the shipped files and the shipped ship.

use super::*;
use crate::ring_plots::world_plan;
use crate::ship_gen::{GenData, ShipPlan};

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> (PastureFence, ShipPlan, GenData) {
    let (plan, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    (PastureFence::load(&data_dir()).expect("data/ship/pasture_fence.ron parses"), plan, data)
}

/// NO COW MEETS A STAIR, AND NO FENCE BARS ONE (ship-animals.md rung 3: "every stair still reached"). A line from the
/// middle of each grass cell out through each of its four sides crosses the fence, unless grass of the same block goes
/// on there, and then nothing is in the way. And a kept cell has no fence of its own on its street.
#[test]
fn pasture_fence_runs_wherever_the_grass_ends() {
    let (fence, plan, data) = shipped();
    let (ring, rules) = (&plan.rings[0], &data.rules);
    let grid = &ring.grid;
    let of = fence.of(grid, rules);
    let (deep, wide) = (rules.grid.cell_along_m, rules.grid.cell_around_m);
    let long = [fence.share(deep).1, fence.share(wide).1];
    // Panels that a line crosses, going along the ring at `round` (or round it at `along`), near this spot.
    let crossed = |along: f64, round: f64, going_along: bool| {
        let near = |p: &&Panel| {
            if going_along {
                !p.kind.runs_along() && (p.along - along).abs() < 1.0 && (p.round - round).abs() <= long[1] / 2.0 + 1e-6
            } else {
                p.kind.runs_along() && (p.round - round).abs() < 1.0 && (p.along - along).abs() <= long[0] / 2.0 + 1e-6
            }
        };
        of.panels.iter().filter(near).count()
    };
    let per = grid.cells_around / grid.blocks;
    let kinds = grid.cell_kinds(rules);
    let grass = |row: u64, col: u64| matches!(kinds[(row * grid.cells_around + col) as usize].1, CellKind::Grass(_));
    let (mut open, mut barred, mut kept) = (0, 0, 0);
    for (row, col) in (0..grid.cells_around).flat_map(|c| [(70u64, c), (71, c)]) {
        let (x, s) = (grid.row_x(rules, row), grid.cell_s(col));
        // A little off the middle, where two panels would meet.
        let (mx, ms) = (x + deep * 0.47, s + wide * 0.47);
        let street = if row == 70 { x } else { x + deep };
        if !grass(row, col) {
            assert_eq!(crossed(street, ms, true), 0, "the stair, ramp or shaft at ({row}, {col}) is fenced off from its street");
            kept += 1;
            continue;
        }
        let sides = [
            (crossed(street, ms, true), false),
            (crossed(x + if row == 70 { deep } else { 0.0 }, ms, true), grass(if row == 70 { 71 } else { 70 }, col)),
            (crossed(mx, s, false), col % per > 0 && grass(row, col - 1)),
            (crossed(mx, s + wide, false), col % per + 1 < per && grass(row, col + 1)),
        ];
        for (panels, goes_on) in sides {
            assert_eq!(panels, usize::from(!goes_on), "({row}, {col}): grass goes on {goes_on}, {panels} panels in the way");
            if goes_on { open += 1 } else { barred += 1 }
        }
    }
    eprintln!("{} panels round the ring; {open} ways open, {barred} barred, {kept} stairs, ramps and shafts passed", of.panels.len());
    assert!(open > 1000 && barred > 700 && kept == 8, "{open} open, {barred} barred, {kept} kept");
}

/// EVERY BLOCK HAS FOUR GATES, and those in its ends face the next block's over the Main Street.
#[test]
fn pasture_fence_has_a_gate_in_every_side_of_a_block() {
    let (fence, plan, data) = shipped();
    let grid = &plan.rings[0].grid;
    let of = fence.of(grid, &data.rules);
    let gates: Vec<&Panel> = of.panels.iter().filter(|p| p.kind.is_gate()).collect();
    assert_eq!(gates.len() as u64, 4 * grid.blocks);
    let ends: Vec<&&Panel> = gates.iter().filter(|p| p.kind == Kind::GateAlong).collect();
    assert_eq!(ends.len() as u64, 2 * grid.blocks);
    // In order round the ring: the first block's own two, then each Main Street's two. The seam's are the last and the first.
    let mut facing = 0;
    for k in 0..grid.blocks as usize {
        let (a, b) = (ends[2 * k + 1], ends[(2 * k + 2) % ends.len()]);
        let over = (b.round - a.round).rem_euclid(std::f64::consts::TAU * grid.radius_m);
        let wide = grid.path_at((k as u64 + 1) % grid.blocks).1;
        assert!((over - wide - 2.0 * f64::from(fence.inset_m)).abs() < 1e-6, "gates {over} m apart over an avenue {wide} m wide");
        facing += usize::from((a.along - b.along).abs() < 3.0);
    }
    eprintln!("{facing} of {} Main Streets have their two gates face to face", grid.blocks);
    assert!(facing as u64 * 10 >= grid.blocks * 8, "only {facing} face one another");
}

/// THE PANELS NEAR AN EYE ARE ALL OF THEM, wherever it is: on the grass, over the seam where the way round starts again,
/// high up, and on the ring's axis with a reach across it.
#[test]
fn pasture_fence_near_misses_none() {
    let (fence, plan, data) = shipped();
    let grid = &plan.rings[0].grid;
    let of = fence.of(grid, &data.rules);
    let floor = Floor::new(&plan.rings[0], plan.rings[0].x0).expect("the ring's floor");
    let (r, x0) = (grid.radius_m, plan.rings[0].x0);
    let x = x0 + grid.row_x(&data.rules, 71);
    let at = |up: f64, angle: f64| DVec3::new(x, -(r - up) * angle.cos(), (r - up) * angle.sin());
    let mut most = 0;
    for (eye, reach) in [(at(1.7, 0.3), 420.0), (at(1.7, 0.0), 420.0), (at(1.7, 3.1415), 420.0), (at(300.0, -1.2), 420.0), (at(r - 5.0, 0.4), 2400.0), (at(900.0, 2.0), 2300.0)] {
        let mut got = 0;
        of.near(&floor, eye, reach, |_, s| {
            assert!((s.foot.distance(eye) - s.from_eye_m).abs() < 1e-9 && s.from_eye_m <= reach);
            got += 1;
        });
        let have = of.panels.iter().filter(|p| floor.standing(x0 + p.along, p.round / r).0.distance(eye) <= reach).count();
        assert_eq!(got, have, "from {eye} over {reach} m");
        most = most.max(got);
    }
    assert!(most == of.panels.len(), "the eye on the axis sees them all: {most} of {}", of.panels.len());
}

/// Every panel is drawn from outside, stands as tall as the file says and is as long as its share of a plot's side.
#[test]
fn pasture_fence_panels_are_right_side_out() {
    let (fence, _, data) = shipped();
    let sides = [data.rules.grid.cell_along_m, data.rules.grid.cell_around_m];
    for (kind, (v, i)) in Kind::ALL.into_iter().zip(fence.meshes(&data.rules)) {
        for t in i.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|k| &v[k as usize]);
            let at = p.map(|v| Vec3::from(v.position));
            let face = (at[1] - at[0]).cross(at[2] - at[0]);
            assert!(face.normalize().dot(Vec3::from(p[0].normal)) > 0.999, "{kind:?}: a triangle at {} is inside out", at[0]);
        }
        let top = v.iter().map(|v| v.position[1]).fold(f32::MIN, f32::max);
        assert!((top - fence.height_m).abs() < 1e-5, "{kind:?} is {top} m tall");
        let (run, side) = if kind.runs_along() { (0, sides[0]) } else { (2, sides[1]) };
        let long = 2.0 * v.iter().map(|v| v.position[run].abs()).fold(0.0, f32::max) - fence.post_m;
        assert!((f64::from(long) - fence.share(side).1).abs() < 1e-4 && (2.0..3.5).contains(&long), "{kind:?} is {long} m long");
        eprintln!("{kind:?}: {long:.2} m, {} triangles", i.len() / 3);
    }
}

/// A broken file says what is wrong with it.
#[test]
fn pasture_fence_says_what_is_wrong() {
    let text = std::fs::read_to_string(data_dir().join(PASTURE_FENCE_FILE)).expect("the file reads");
    for (from, to, says) in [
        ("post_m: 0.12", "post_m: 0.0", "thickness"),
        ("0.9, 1.2]", "0.9, 1.4]", "between the ground"),
        ("[0.16, 0.38, 0.62, 0.9, 1.2]", "[]", "rail"),
        ("height_m: 1.3", "height: 1.3", "height"),
    ] {
        assert!(text.contains(from), "the shipped file no longer says {from}");
        let why = PastureFence::from_ron(&text.replacen(from, to, 1)).expect_err(to);
        assert!(why.contains(says), "{to}: {why}");
    }
}
