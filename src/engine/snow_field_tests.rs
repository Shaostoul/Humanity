//! How snow lies (engine/snow_field.rs): the holes feet leave, and a surface without a gap in it.

use super::*;

fn rules() -> SnowRules {
    SnowRules::from_ron(humanity_core::embedded_data::WEATHER_SNOW_RON).expect("the shipped snow.ron reads")
}

/// The square `2^size` metres wide that `p` is in.
fn square_at(size: u8, p: Vec2) -> SquareId {
    let at = (p / (1_u32 << size) as f32).floor().as_ivec2();
    SquareId { size, i: at.x, j: at.y }
}

/// How high the surface of a square is over the level ground at `p`, from the corner nearest to it.
fn high_at(id: SquareId, corners: &[Vertex], p: Vec2) -> f32 {
    let at = p - id.middle();
    let far = |v: &Vertex| Vec2::new(v.position[0], v.position[2]).distance_squared(at);
    // The border hangs under the same places: the higher of the nearest is the surface.
    let near = corners.iter().map(far).fold(f32::MAX, f32::min);
    corners.iter().filter(|v| far(v) < near + 1e-6).map(|v| v.position[1]).fold(f32::MIN, f32::max)
}

/// Seen red (2026-12-26) with a foot let through the ground: "called `Result::unwrap_err()` on an `Ok` value"
#[test]
fn the_shipped_snow_reads_and_a_foot_that_goes_through_is_refused() {
    assert!(rules().reach_m > 50.0);
    let deeper = humanity_core::embedded_data::WEATHER_SNOW_RON.replacen("sinks: 0.8", "sinks: 1.4", 1);
    assert!(SnowRules::from_ron(&deeper).unwrap_err().contains("foot.sinks"));
}

/// A FOOT LEAVES A HOLE: in snow 20 cm deep a step presses it down to a few centimetres where the sole was, pushes up its edge, and
/// leaves what is a metre away alone; new snow fills it.
///
/// Seen red (2026-12-26) with a foot that presses nothing down: "it was 0.20366831 m deep and is 0.20366831"
#[test]
fn a_foot_leaves_a_hole_that_new_snow_fills() {
    let (r, depth, foot) = (rules(), 0.2, Vec2::new(5.1, -3.2));
    let mut holes = Holes::default();
    let id = square_at(1, foot);
    let under = Under::read(id, |_| Some(7.0)).expect("ground");
    let before = surface(&r, id, &under, &holes, depth).0;
    let made = Made::now(id, &holes, depth);
    assert!(made.still_right(id, &holes, depth));
    holes.step(r.foot(), foot, Vec2::new(0.6, 0.8));
    assert!(!made.still_right(id, &holes, depth), "the square is made again");
    let after = surface(&r, id, &under, &holes, depth).0;
    let (was, is) = (high_at(id, &before, foot), high_at(id, &after, foot));
    assert!(was > 0.12 && is < 0.3 * was && is > 0.0, "it was {was} m deep and is {is}");
    let highest = |c: &[Vertex]| c.iter().zip(&before).map(|(a, b)| a.position[1] - b.position[1]).fold(f32::MIN, f32::max);
    assert!((0.01..0.05).contains(&highest(&after)), "the edge stands {} m over the snow", highest(&after));
    let aside = foot + Vec2::new(0.0, 0.9);
    let there = square_at(1, aside);
    let under = Under::read(there, |_| Some(7.0)).expect("ground");
    let (a, b) = (surface(&r, there, &under, &holes, depth).0, surface(&r, there, &under, &Holes::default(), depth).0);
    assert_eq!(high_at(there, &a, aside), high_at(there, &b, aside));
    holes.fill(&r, 0.2);
    assert_eq!(holes.at((foot.x / STEP_M) as i32, (foot.y / STEP_M) as i32), 0, "filled");
}

/// NO GAP AND NO HOLE IN IT: as the player walks, the squares drawn cover all the ground within reach once each, before the finer
/// ones are made and after; and there are few enough to draw.
///
/// Seen red (2026-12-26) with a square given up once one of its quarters is there: "0 squares over [17.342487, 38.242252] from [0.7, 39.6]"
#[test]
fn the_squares_cover_the_ground_once_each() {
    let r = rules();
    let mut there = std::collections::HashSet::new();
    let mut most = 0;
    for step in 0..400 {
        let eye = Vec2::new(0.35 * step as f32, 40.0 - 0.2 * step as f32);
        let (drawn, missing) = squares(eye, r.reach_m, &|id| there.contains(&id));
        for k in 0..60 {
            let p = eye + Vec2::from_angle(k as f32 * 2.4) * (0.4 * r.reach_m * (k as f32 / 60.0).powi(2));
            let over = drawn.iter().filter(|id| id.away(p) == 0.0).count();
            let near = missing.iter().any(|(_, id)| id.size == WIDEST && id.away(p) == 0.0);
            assert!(over == 1 || (over == 0 && near) || drawn.iter().any(|id| (p - id.corner()).abs().min_element() < 1e-3), "{over} squares over {p} from {eye}");
        }
        most = most.max(drawn.len());
        there.extend(missing.iter().take(6).map(|m| m.1));
    }
    let (drawn, missing) = squares(Vec2::new(139.65, -39.8), r.reach_m, &|_| true);
    assert!(missing.is_empty() && drawn.iter().any(|id| id.size == 1), "the finest are at the feet");
    assert!(most.max(drawn.len()) < 160, "{} squares", drawn.len());
}

/// ON A SLOPE AND AT THE SEA: it follows the ground, thins out where it is steep, and lies under the ground where there is water.
///
/// Seen red (2026-12-26) with snow as deep on a cliff: "0.2971325 on a cliff"
#[test]
fn it_follows_the_ground_and_leaves_cliffs_and_water_bare() {
    let (r, id) = (rules(), square_at(2, Vec2::new(9.0, 9.0)));
    let over = |slope: f32| {
        let under = Under::read(id, |p| Some(p.x * slope)).expect("ground");
        let c = surface(&r, id, &under, &Holes::default(), 0.3).0;
        let p = id.middle();
        high_at(id, &c, p) + under.base - p.x * slope
    };
    assert!(over(0.0) > 0.2 && over(0.3) > 0.2, "{} on level ground, {} on a slope", over(0.0), over(0.3));
    assert!(over(2.0) < 0.0, "{} on a cliff", over(2.0));
    let shore = Under::read(id, |p| (p.x > 9.0).then_some(1.0)).expect("some of it is land");
    let c = surface(&r, id, &shore, &Holes::default(), 0.3).0;
    assert!(high_at(id, &c, Vec2::new(8.3, 9.0)) < 0.0, "over water");
    assert!(Under::read(id, |_| None).is_none(), "a square of water has no snow");
}

/// Faces look up, and each corner's own direction does too: a surface lit from below is black.
///
/// Seen red (2026-12-26) with a face of each cell turned over: "assertion failed: (b - a).cross(d - a).y > 0.0"
#[test]
fn its_faces_look_up() {
    let (r, id) = (rules(), square_at(1, Vec2::ZERO));
    let mut holes = Holes::default();
    holes.step(r.foot(), Vec2::new(1.0, 1.0), Vec2::X);
    let (c, f) = surface(&r, id, &Under::read(id, |_| Some(0.0)).expect("ground"), &holes, 0.25);
    let level = (CELL_STEPS * CELL_STEPS * 6) as usize;
    for t in f[..level].chunks_exact(3) {
        let [a, b, d] = [t[0], t[1], t[2]].map(|i| Vec3::from(c[i as usize].position));
        assert!((b - a).cross(d - a).y > 0.0);
    }
    assert!(c.iter().all(|v| v.normal[1] > 0.0 && (Vec3::from(v.normal).length() - 1.0).abs() < 1e-3));
}

/// A picture of it, tests/snapshots/snow_walk.png: somebody walked away from the camera and somebody crossed their way, 22 cm of snow,
/// the Sun low at the right. The shape is the game's own; the light is only a sun, its shadow and a blue sky.
#[cfg(feature = "native")]
#[test]
#[ignore = "draws a picture: just snapshot snow_walk"]
fn snapshot_snow_walk() {
    const N: usize = 480;
    let (r, depth) = (rules(), 0.22);
    let mut holes = Holes::default();
    let mut walk = |from: Vec2, way: Vec2, bend: f32, steps: usize| {
        let (mut at, mut way) = (from, way.normalize());
        for k in 0..steps {
            way = Vec2::from_angle(bend).rotate(way);
            at += way * 0.68;
            let side = if k % 2 == 0 { 0.1 } else { -0.1 };
            holes.step(r.foot(), at + way.perp() * side, Vec2::from_angle(-0.12 * side.signum()).rotate(way));
        }
    };
    walk(Vec2::new(7.2, 14.5), Vec2::new(-0.05, -1.0), 0.02, 20);
    walk(Vec2::new(1.0, 10.6), Vec2::new(1.0, -0.12), -0.01, 18);
    let tops: Vec<f32> = (0..N * N).map(|k| ((k % N) as i32, (k / N) as i32)).map(|(x, z)| r.deep_at(Vec2::new(x as f32, z as f32) * STEP_M, depth, 0.0, holes.at(x, z))).collect();
    let top = |p: Vec3| {
        let q = (Vec2::new(p.x, p.z) / STEP_M).clamp(Vec2::ZERO, Vec2::splat(N as f32 - 2.0));
        let (c, f) = (q.floor(), q - q.floor());
        let h = |a: usize, b: usize| tops[(c.y as usize + b) * N + c.x as usize + a];
        (h(0, 0) * (1.0 - f.x) + h(1, 0) * f.x) * (1.0 - f.y) + (h(0, 1) * (1.0 - f.x) + h(1, 1) * f.x) * f.y
    };
    let (w, h) = (960_u32, 540_u32);
    let (eye, aim) = (Vec3::new(7.0, 1.7, 14.2), Vec3::new(7.2, 0.0, 10.6));
    let ahead = (aim - eye).normalize();
    let right = ahead.cross(Vec3::Y).normalize();
    let up = right.cross(ahead);
    let sun = Vec3::new(0.93, 0.30, -0.2).normalize();
    let sky = Vec3::new(0.24, 0.42, 0.85);
    let mut seen = Vec::with_capacity((w * h) as usize);
    for k in 0..w * h {
        let (x, y) = ((k % w) as f32 + 0.5, (k / w) as f32 + 0.5);
        let ray = (ahead + right * ((x / w as f32 - 0.5) * 1.9) + up * ((0.5 - y / h as f32) * 1.07)).normalize();
        let mut t = if ray.y < 0.0 { (0.35 - eye.y) / ray.y } else { 1.0e9 };
        while t < 14.0 && eye.y + ray.y * t > top(eye + ray * t) {
            t += 0.004 + 0.0015 * t;
        }
        if t >= 14.0 {
            seen.push([0.30, 0.45, 0.72, 1.0]);
            continue;
        }
        let p = eye + ray * t;
        let e = STEP_M;
        let n = Vec3::new(top(p - Vec3::X * e) - top(p + Vec3::X * e), 2.0 * e, top(p - Vec3::Z * e) - top(p + Vec3::Z * e)).normalize();
        let shaded = (1..90).any(|s| top(p + sun * (0.02 * s as f32)) > p.y + sun.y * 0.02 * s as f32 + 0.004);
        // How much of the sky it sees, from how high the snow stands round it.
        let open = (0..8).map(|a| Vec2::from_angle(a as f32 * 0.785)).map(|d| 1.0 - ((top(p + Vec3::new(d.x, 0.0, d.y) * 0.12) - p.y) / 0.12).clamp(0.0, 1.0)).sum::<f32>() / 8.0;
        let light = sky * (0.35 + 0.65 * open) + if shaded { Vec3::ZERO } else { Vec3::new(2.6, 2.05, 1.45) * n.dot(sun).max(0.0) };
        let c = light * Vec3::new(0.82, 0.86, 0.90);
        seen.push([c.x, c.y, c.z, 1.0]);
    }
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the shipped look reads");
    crate::renderer::test_pictures::save("snow_walk", &seen, &look, (w, h));
}
