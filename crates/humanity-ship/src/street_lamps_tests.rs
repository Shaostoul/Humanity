//! The checks on the streets' lamps (street_lamps.rs), on the shipped files and the shipped ship.

use super::*;
use crate::ring_plots::{cell_designs, world_plan, world_ship};
use crate::sunline::Sunline;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> StreetLamps {
    StreetLamps::load(&data_dir()).expect("data/ship/street_lamps.ron parses")
}

/// The shader looks at the two lamps of a row nearest a spot and at the nearest street: the shipped
/// lamps reach no farther, and a file that would is refused with the reason.
#[test]
fn street_lamps_reach_no_farther_than_the_shader_looks() {
    let (plan, _, _) = world_plan(&data_dir()).expect("the world ship generates");
    let grid = &plan.rings[0].grid;
    let lamps = shipped();
    lamps.fits(grid).expect("the shipped lamps fit");
    let mut far = lamps.clone();
    far.light.reach_m = 40.0;
    let why = far.fits(grid).expect_err("40 m is past the next lamp");
    assert!(why.contains("past the next lamp"), "{why}");
}

/// NO POST STANDS IN ANYBODY'S WAY: every lamp of a block and a pair of rows keeps clear of the berth and
/// the gate's walk of the homes on its side of the street, of the roof's columns, of the crossing
/// streets, and of every front walk onto Main Street; and no lamp's pole stands on a walk between the
/// places drawn as themselves. (It may stand at a walk's very edge, as a lamp by a gate does: its shade then hangs over
/// the walk, higher than anybody reaches.)
#[test]
fn street_lamps_stand_in_nobodys_way() {
    let (plan, data, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let ring = &plan.rings[0];
    let (grid, rules, lamps) = (&ring.grid, &data.rules, shipped());
    let (cell, path, main) = (rules.grid.cell_around_m, rules.grid.path_min_m, grid.path_around_m);
    let half = f64::from(lamps.post.shade_m.0) / 2.0;
    let column = rules.structure.roof_column_width_m / 2.0;
    let mut looked = 0;
    for r in &lamps.streets {
        assert!((0.0..=path).contains(&r.across_m) && (r.across_m - path / 2.0).abs() > column + half, "{r:?} stands in the street's middle, where the columns do");
        for k in 0..r.count {
            let round = r.first_m + f64::from(k) * grid.block_pitch_m / f64::from(r.count);
            assert!(round + half < grid.block_pitch_m - main && round > half, "{r:?}: lamp {k} stands on Main Street, {round} m round");
            let z = round % cell;
            for &(a, b) in &rules.structure.roof_column_clear_m {
                // The homes at the fore side of a street are turned over.
                let (a, b) = if r.across_m > path / 2.0 { (a, b) } else { (cell - b, cell - a) };
                assert!(z + half <= a || z - half >= b, "{r:?}: lamp {k} stands {z:.2} m along a home's street, in its berth or on its gate's walk ({a} to {b})");
                looked += 1;
            }
        }
    }
    let doors: Vec<f64> = cell_designs(rules).into_iter().flatten().map(|d| f64::from(d.door.0)).collect();
    assert!(!doors.is_empty(), "no shared place opens onto Main Street");
    let along = rules.grid.cell_along_m;
    for r in &lamps.main_streets {
        for k in 0..r.count {
            let x = r.first_m + f64::from(k) * grid.pair_pitch_m / f64::from(r.count);
            assert!(x - half > path && x + half < grid.pair_pitch_m, "{r:?}: lamp {k} stands in the mouth of a street, {x} m along");
            for walk in doors.iter().flat_map(|d| [path + d, path + 2.0 * along - d]) {
                assert!((x - walk).abs() > 1.2 + half, "{r:?}: lamp {k}, {x} m along, stands on a front walk at {walk}");
                looked += 1;
            }
        }
    }
    // The places drawn as themselves, where they stand.
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let walks: Vec<_> = ship.corridors.iter().map(|c| ship.corridor_geometry(c).expect("a corridor of the shipped ship")).collect();
    assert!(!walks.is_empty(), "no walks to check");
    assert!(lamps.post.height_m - lamps.post.shade_m.1 > 2.5, "a shade people could touch must keep off their walks too");
    let mut near = 0;
    lamps.near(grid, &floor, floor.to_plan(DVec3::new(17.0, 0.0, 27.0)), |s| {
        near += 1;
        let DVec3 { x, z, .. } = floor.to_plane(s.foot).1;
        for w in &walks {
            let (a, b) = (w.end_from, w.end_to);
            let reach = f64::from(w.width) / 2.0 + f64::from(lamps.post.pole_m) / 2.0 + 0.1;
            let (dx, dz) = if a.x == b.x { (reach, 0.0) } else { (0.0, reach) };
            let inside = x > f64::from(a.x.min(b.x)) - dx && x < f64::from(a.x.max(b.x)) + dx && z > f64::from(a.z.min(b.z)) - dz && z < f64::from(a.z.max(b.z)) + dz;
            assert!(!inside, "a post stands at ({x:.1}, {z:.1}) on the walk from {a} to {b}");
        }
    });
    eprintln!("{looked} ways checked, {near} posts within {} m of r0-32-0, {} walks", lamps.post.drawn_m, walks.len());
    assert!(looked > 20 && near > 100, "{looked} ways, {near} posts");
}

/// NO POST STANDS IN A HEDGE OR A STONE WALL. A thick fence (home_fence.rs) stands half on each side of its plot's edge, so
/// it reaches over the street's: every post of every row keeps clear of both edges of its street by the thickest of
/// them, its leaves and stones, and the post's own half.
///
/// The fault (BUG-NEW-22, 2026-12-25): the row 12 cm from the plots' line stood in the grass's wall along the home street.
///
/// Seen red 2026-12-25 with that row put back: "Row { across_m: 0.12, first_m: 16.15, count: 8 } stands 0.12 m from a
/// plot's edge, where a hedge or a wall may reach 0.41 m".
#[test]
fn street_lamps_stand_in_no_thick_fence() {
    let (plan, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    let lamps = shipped();
    let shapes = crate::home_variety::Finishes::load(&data_dir()).expect("data/homes/finishes.ron").fence_shapes;
    let thick = shapes.iter().map(|s| f64::from(s.thick_m)).fold(0.0, f64::max);
    assert!(thick > 0.3, "the thickest fence is {thick} m");
    let clear = thick / 2.0 + 0.1 + f64::from(lamps.post.pole_m) / 2.0;
    for (r, wide) in lamps.streets.iter().map(|r| (r, data.rules.grid.path_min_m)).chain(lamps.main_streets.iter().map(|r| (r, plan.rings[0].grid.path_around_m))) {
        let off = r.across_m.min(wide - r.across_m);
        assert!(off >= clear, "{r:?} stands {off:.2} m from a plot's edge, where a hedge or a wall may reach {clear:.2} m");
    }
}

/// THE STREETS ARE BRIGHT ENOUGH TO WALK BY AND NEVER DARK BETWEEN THE LAMPS (the operator's orders,
/// 2026-12-22: the streets were almost black at night): over the whole paving the lamps give at least
/// twice the night's own light, and the darkest spot gets at least a fifth of the average (EN 13201-2's
/// rule for walkways, its P classes).
#[test]
fn street_lamps_light_the_whole_path() {
    let (plan, data, _) = world_plan(&data_dir()).expect("the world ship generates");
    let grid = &plan.rings[0].grid;
    let lamps = shipped();
    let night = f64::from(Sunline::load(&data_dir()).expect("sunline.ron").night.lux);
    let (path, main) = (data.rules.grid.path_min_m, grid.path_around_m);
    let lattices = lamps.lattices(grid);
    // One repeat of a street in the middle of a block, and of a Main Street between two streets.
    let street = (grid.round_path_x(3), grid.round_path_x(3) + path - 1.0, 60.0, 60.0 + grid.block_pitch_m / 8.0);
    let mains = (grid.round_path_x(3) + 20.0, grid.round_path_x(3) + 20.0 + grid.pair_pitch_m / 4.0, 1.0 - main / 2.0, main / 2.0);
    for (name, (a0, a1, s0, s1)) in [("a street", street), ("Main Street", mains)] {
        let (mut sum, mut least, mut n) = (0.0, f64::MAX, 0);
        let mut a = a0;
        while a <= a1 {
            let mut s = s0;
            while s <= s1 {
                let e: f64 = lattices.iter().map(|l| on_the_ground(&lamps, l, a, s)).sum();
                (sum, least, n) = (sum + e, least.min(e), n + 1);
                s += 0.25;
            }
            a += 0.25;
        }
        let mean = sum / f64::from(n);
        eprintln!("{name}: {mean:.3} lux on average, {least:.3} at its darkest; the night's own light is {night}");
        assert!(mean >= 2.0 * night, "{name} gets {mean:.3} on average, the night alone {night}");
        assert!(least >= 0.2 * mean, "{name}'s darkest spot gets {least:.3}, under a fifth of its average {mean:.3}");
    }
}

/// What a row's lamps give level ground `a` along the ring and `s` round it, over the lamps near it. The
/// shader's own sum (87-street-lamps.wgsl), square on to the ground.
fn on_the_ground(lamps: &StreetLamps, l: &Lattice, a: f64, s: f64) -> f64 {
    let (h, reach) = (f64::from(lamps.post.height_m), f64::from(lamps.light.reach_m));
    let near = |at: (f64, f64), x: f64| at.0 - x - ((at.0 - x) / at.1).round() * at.1;
    let (da, ds) = (near(l.along, a), near(l.round, s));
    let mut sum = 0.0;
    for (da, ds) in (-1..=1).map(|k| if l.runs_round { (da, ds + f64::from(k) * l.round.1) } else { (da + f64::from(k) * l.along.1, ds) }) {
        let d = (da * da + ds * ds + h * h).sqrt();
        let down = h / d;
        let t = (down / 0.25).clamp(0.0, 1.0);
        let left = (1.0 - (d / reach).powi(4)).max(0.0);
        sum += f64::from(lamps.light.candela()) / (1.0 + d * d) * left * left * down * (t * t * (3.0 - 2.0 * t));
    }
    sum
}

/// THE LIGHT IS WHERE THE POSTS ARE: the shader's rows, worked out for an eye anywhere on the ring, point
/// at the lamp of each row nearest it, and the lattice closes: rows for the same eye a whole turn round
/// are the same.
#[test]
fn street_lamps_shine_from_their_posts() {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let ring = &plan.rings[0];
    let (grid, lamps) = (&ring.grid, shipped());
    let turn = std::f64::consts::TAU * ring.radius_m;
    let mut checked = 0;
    for (along, round) in [(1300.0, 30.0), (1341.7, 7100.0), (700.2, -3000.4), (1299.0, -7181.0)] {
        let eye = DVec3::new(ring.x0 + along, -ring.radius_m * (round / ring.radius_m).cos(), ring.radius_m * (round / ring.radius_m).sin());
        let rows = lamps.rows(grid, along, round);
        for (a, b) in rows.iter().flatten().zip(lamps.rows(grid, along, round + turn).iter().flatten()) {
            // Two lamps can be as near each other's way round: the step apart, the same lattice.
            let step = rows.iter().find(|r| r.contains(a)).map_or(1.0, |r| r[2].max(r[3]));
            let off = (a - b).abs();
            assert!(off < 2e-3 || (off - step).abs() < 2e-3 || (off - rows[0][3]).abs() < 2e-3 || (off - rows[2][2]).abs() < 2e-3, "the lattice does not close: {a} and {b}");
        }
        let mut posts = Vec::new();
        lamps.near(grid, &floor, eye, |s| posts.push((s.foot.x - eye.x, s.foot.z.atan2(-s.foot.y) * ring.radius_m - round)));
        for r in rows.iter().filter(|r| r[2] > 0.0) {
            let (da, ds) = (f64::from(r[0]), f64::from(r[1]));
            assert!(da.abs() <= f64::from(r[2]) / 2.0 + 1e-3 && ds.abs() <= f64::from(r[3]) / 2.0 + 1e-3, "{r:?} is not the nearest");
            assert!(posts.iter().any(|p| (p.0 - da).abs() < 1e-2 && ((p.1 - ds).abs() < 1e-2 || ((p.1 - ds).abs() - turn).abs() < 1e-2)), "no post stands where {r:?} shines from");
            checked += 1;
        }
    }
    assert_eq!(checked, 16);
}

/// The post is drawn from outside: every triangle faces the way its corners' normals do, its light is
/// under its shade, and it stands as tall as the file says.
#[test]
fn street_lamps_posts_are_right_side_out() {
    let lamps = shipped();
    let [solid, light] = post_meshes(&lamps.post);
    for (name, (v, i)) in [("the pole and shade", &solid), ("the light", &light)] {
        assert!(!i.is_empty(), "{name} is not drawn");
        for t in i.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|k| &v[k as usize]);
            let at = p.map(|v| Vec3::from(v.position));
            let face = (at[1] - at[0]).cross(at[2] - at[0]);
            let normal: Vec3 = p.iter().map(|v| Vec3::from(v.normal)).sum();
            assert!(face.dot(normal) > 0.0, "{name}: a triangle at {} is inside out", at[0]);
        }
    }
    let top = |v: &[Vertex]| v.iter().map(|v| v.position[1]).fold(f32::MIN, f32::max);
    assert!((top(&solid.0) - lamps.post.height_m - lamps.post.shade_m.1).abs() < 1e-4);
    assert!(top(&light.0) < lamps.post.height_m && light.0.iter().all(|v| v.normal[1] < 0.0), "the light looks down from under the shade");
    eprintln!("a post is {} triangles", (solid.1.len() + light.1.len()) / 3);
}

/// A broken file says what is wrong with it.
#[test]
fn street_lamps_say_what_is_wrong() {
    let text = std::fs::read_to_string(data_dir().join(STREET_LAMPS_FILE)).expect("the file reads");
    for (from, to, says) in [
        ("reach_m: 16.0", "reach_m: 3.0", "must reach the ground"),
        ("lumens: 4800.0", "lumens: -1.0", "lumens"),
        ("first_m: 17.5, count: 4", "first_m: 17.5, count: 0", "one lamp or more"),
        ("height_m: 4.0", "height: 4.0", "height"),
    ] {
        assert!(text.contains(from), "the shipped file no longer says {from}");
        let why = StreetLamps::from_ron(&text.replacen(from, to, 1)).expect_err(to);
        assert!(why.contains(says), "{to}: {why}");
    }
}
