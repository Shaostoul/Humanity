//! The checks on the streets' lamps (street_lamps.rs), on the shipped files and the shipped ship.

use super::*;
use crate::ring_plots::{cell_designs, world_plan, world_ship};
use crate::streets::{Streets, Way};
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
/// streets, and of every front walk onto an avenue; an avenue's stand in its planted strips; and no lamp's pole stands on a walk between the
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
    let doors: Vec<f64> = cell_designs(rules).into_iter().flatten().map(|[d, _]| f64::from(d.door.0)).collect();
    assert!(!doors.is_empty(), "no shared place opens onto Main Street");
    let along = rules.grid.cell_along_m;
    let streets = Streets::load(&data_dir()).expect("streets.ron");
    for r in &lamps.avenues {
        for (way, wide, across) in [(Way::Avenue, main, r.across_m), (Way::TownAvenue, grid.town_path_m, r.in_town_m)] {
            let pole = f64::from(lamps.post.pole_m) / 2.0;
            let strip = streets.laid(way, wide).into_iter().any(|b| b.look != b.open && b.from <= across - pole && b.to >= across + pole);
            assert!(strip, "{r:?} stands in no planted strip of {way:?}");
        }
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
            let reach = f64::from(w.width) / 2.0 + f64::from(lamps.post.pole_m) / 2.0 + 0.05;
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
    let ways = plan.rings[0].grid.ways_round();
    let streets = lamps.streets.iter().map(|r| (r.across_m, data.rules.grid.path_min_m));
    // An avenue is wider in a town centre, and its lamps stand elsewhere there.
    let avenues = lamps.avenues.iter().flat_map(|r| [(r.across_m, ways.path), (r.in_town_m, ways.town)]);
    for (across, wide) in streets.chain(avenues) {
        let off = across.min(wide - across);
        assert!(off >= clear, "a post {across} m across a street of {wide} m stands {off:.2} m from a plot's edge, where a hedge or a wall may reach {clear:.2} m");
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
    let path = data.rules.grid.path_min_m;
    // One repeat of a street in the middle of a block, and of a town centre's avenue and another between two streets.
    let street = (grid.round_path_x(3), grid.round_path_x(3) + path - 1.0, 60.0, 60.0 + grid.block_pitch_m / 8.0);
    let avenue = |k: u64| {
        let ((from, wide), x) = (grid.path_at(k), grid.round_path_x(3) + 20.0);
        (x, x + grid.pair_pitch_m / 4.0, from, from + wide)
    };
    for (name, (a0, a1, s0, s1)) in [("a street", street), ("Main Street", avenue(0)), ("Avenue 3", avenue(3))] {
        let rows = lamps.rows(grid, a0, s0);
        let (mut sum, mut least, mut n) = (0.0, f64::MAX, 0);
        let mut a = a0;
        while a <= a1 {
            let mut s = s0;
            while s <= s1 {
                let e = on_the_ground(&lamps, &rows, a - a0, s - s0);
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

/// What the lamps give level ground `a` along the ring and `s` round it from the eye `rows` are for. The
/// shader's own sum (87-street-lamps.wgsl), square on to the ground.
fn on_the_ground(lamps: &StreetLamps, rows: &[[f32; 4]; ROWS], a: f64, s: f64) -> f64 {
    let (h, reach) = (f64::from(lamps.post.height_m), f64::from(lamps.light.reach_m));
    let mut sum = 0.0;
    for (da, ds) in near_spot(rows, a, s) {
        let d = (da * da + ds * ds + h * h).sqrt();
        let down = h / d;
        let t = (down / 0.25).clamp(0.0, 1.0);
        let left = (1.0 - (d / reach).powi(4)).max(0.0);
        sum += f64::from(lamps.light.candela()) / (1.0 + d * d) * left * left * down * (t * t * (3.0 - 2.0 * t));
    }
    sum
}

/// THE LIGHT IS WHERE THE POSTS ARE: for an eye anywhere on the ring and spots all round it, on streets and avenues, a town
/// centre's wider ones among them and either side of where the floor closes, the lamps the shader finds near the spot are
/// the posts that stand there, every one of them within the light's reach.
#[test]
fn street_lamps_shine_from_their_posts() {
    let (plan, _, floor) = world_plan(&data_dir()).expect("the world ship generates");
    let ring = &plan.rings[0];
    let (grid, mut lamps) = (&ring.grid, shipped());
    lamps.post.drawn_m = 70.0;
    let reach = f64::from(lamps.light.reach_m);
    let turn = std::f64::consts::TAU * ring.radius_m;
    let (town, plain) = (grid.path_at(8), grid.path_at(3));
    let mut checked = 0;
    for (along, round) in [(1300.0, 30.0), (1296.0, -4.0), (1341.7, 7100.0), (700.2, town.0 + 2.0), (702.0, plain.0 + 9.0), (1299.0, -7181.0), (1310.0, turn / 2.0 - 1.0)] {
        let eye = DVec3::new(ring.x0 + along, -ring.radius_m * (round / ring.radius_m).cos(), ring.radius_m * (round / ring.radius_m).sin());
        let rows = lamps.rows(grid, along, round);
        let mut posts = Vec::new();
        lamps.near(grid, &floor, eye, |s| {
            let ds = s.foot.z.atan2(-s.foot.y) * ring.radius_m - round;
            posts.push((s.foot.x - eye.x, ds - (ds / turn).round() * turn));
        });
        let same = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-2 && (p.1 - q.1).abs() < 1e-2;
        for i in 0..400 {
            let (a, s) = (f64::from(i % 20) * 3.9 - 37.0, f64::from(i / 20) * 3.7 - 35.0);
            let found: Vec<_> = near_spot(&rows, a, s).into_iter().map(|(da, ds)| (a + da, s + ds)).collect();
            let close = |p: &(f64, f64)| (p.0 - a).hypot(p.1 - s) < reach;
            for p in found.iter().filter(|p| close(p)) {
                assert!(posts.iter().any(|q| same(*p, *q)), "at ({a}, {s}) from the eye at ({along}, {round}): light from {p:?}, where no post stands");
                checked += 1;
            }
            for q in posts.iter().filter(|q| close(q)) {
                assert!(found.iter().any(|p| same(*p, *q)), "at ({a}, {s}) from the eye at ({along}, {round}): the post at {q:?} gives no light");
            }
        }
    }
    assert!(checked > 1000, "{checked} lamps looked at");
}

/// The lamps the shader looks at for a spot `a` along and `s` round from the eye `rows` are for: how far each is from the
/// spot, along then round. The steps of 87-street-lamps.wgsl, on the same rows.
fn near_spot(rows: &[[f32; 4]; ROWS], a: f64, s: f64) -> Vec<(f64, f64)> {
    let rows = rows.map(|r| r.map(f64::from));
    let [eye, group, half, _] = rows[4];
    let u = eye + s - ((eye + s) / group + 0.5).floor() * group;
    let v = u - u.clamp(-half, half);
    let mut out = Vec::new();
    for (i, row) in rows[..4].iter().enumerate().filter(|(_, r)| r[2] > 0.0) {
        let apart = [row[2], row[3]];
        let to = [row[0] - a, row[1] - v];
        let mut near = [0, 1].map(|k| to[k] - (to[k] / apart[k] + 0.5).floor() * apart[k]);
        let next = usize::from(apart[1] < apart[0]);
        for _ in 0..2 {
            let mut at = v + near[1];
            if i > 1 && at.abs() < 0.5 * apart[1] {
                at += rows[5][i - 2];
            }
            out.push((near[0], at + if at == 0.0 { 0.0 } else { half.copysign(at) } - u));
            near[next] -= if near[next] > 0.0 { apart[next] } else { -apart[next] };
        }
    }
    out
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
    // What an eye or a wet street mirrors of it is a square as large as the light is.
    let (v, i) = &light;
    let corner = |k: &u32| Vec3::from(v[*k as usize].position);
    let area: f32 = i.chunks_exact(3).map(|t| 0.5 * (corner(&t[1]) - corner(&t[0])).cross(corner(&t[2]) - corner(&t[0])).length()).sum();
    let square = (2.0 * lamps.post.light_half_m()).powi(2);
    assert!((square - area).abs() < 0.05 * area, "a square of {square} m2 for a light of {area}");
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
