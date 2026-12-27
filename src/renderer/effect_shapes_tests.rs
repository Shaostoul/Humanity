//! The surfaces and strips of the effects: their forms, the ways lightning takes, that the shaders read
//! what is written here, and, on a real card, that each of them is painted.

use super::*;
use crate::renderer::flash_guard::MOST_PAST;

/// EVERY FORM IS ONE METRE ACROSS and stands where its words say, so a file's `size` is metres: round its
/// middle for a ball and a box, up from its foot for the others, flat on the floor for a plate and a
/// ring. And each is found where the card is told to look for it.
/// Seen red 2026-12-23 with a ball twice as big: "Ball is (-1.0, 1.0) wide".
#[test]
fn every_form_is_a_metre_across() {
    let (all, ranges) = corners();
    let mut from = 0;
    for (form, range) in FORMS.iter().zip(&ranges) {
        assert_eq!(FORMS[*form as usize], *form, "their order is the order they are drawn from");
        assert_eq!((range.start, range.len() % 3), (from, 0), "{form:?}");
        from = range.end;
        let of = |k: usize| {
            let v = all[range.start as usize..range.end as usize].iter().map(|c| c[k]);
            v.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
        };
        let near = |a: (f32, f32), lo: f32, hi: f32| (a.0 - lo).abs() < 0.01 && (a.1 - hi).abs() < 0.01;
        assert!(near(of(0), -0.5, 0.5), "{form:?} is {:?} wide", of(0));
        let (lo, hi) = match form {
            Form::Ball | Form::Box => (-0.5, 0.5),
            Form::Dome | Form::Tube | Form::Sheet => (0.0, 1.0),
            Form::Disc | Form::Ring => (0.0, 0.0),
        };
        assert!(near(of(1), lo, hi), "{form:?} is {:?} high", of(1));
        let normals = all[range.start as usize..range.end as usize].iter().map(|c| Vec3::new(c[3], c[4], c[5]).length());
        assert!(normals.into_iter().all(|n| (n - 1.0).abs() < 1e-3), "{form:?}");
    }
    assert_eq!(from as usize, all.len());
}

/// LIGHTNING STARTS AND ENDS WHERE IT IS SENT, strays as far as it is told and no farther, is the same
/// each time for the same seed and another for another; with nothing jagged it is a straight line.
/// Seen red 2026-12-23 with its last point moved: it ended 8 cm beside its mark.
#[test]
fn a_bolt_goes_where_it_is_sent() {
    let (a, b) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 2.0, -1.0));
    let off = |p: &Vec3| {
        let t = (*p - a).dot(b - a) / (b - a).length_squared();
        p.distance(a + (b - a) * t)
    };
    let most = |points: &[Vec3]| points.iter().map(off).fold(0.0, f32::max);
    let one = bolt(a, b, 0.15, 5, 7);
    assert_eq!((one.len(), one[0], one[32]), (33, a, b));
    assert!(most(&one) > 0.05 && most(&one) < 5.0 * 0.15 * 2.0, "{}", most(&one));
    assert_eq!(one, bolt(a, b, 0.15, 5, 7));
    assert_ne!(one, bolt(a, b, 0.15, 5, 8));
    assert!(most(&bolt(a, b, 0.0, 5, 7)) < 1e-4);
    let side = forks(&one, 3, 0.15, 7);
    assert_eq!(side.len(), 3);
    assert!(side.iter().all(|f| one.contains(&f[0]) && f[0].distance(*f.last().unwrap()) < 5.0 * 0.36), "each leaves the bolt and is shorter");
    assert!(forks(&[], 3, 0.1, 1).is_empty());
}

/// A STRIP HAS NO GAPS: two triangles for every step, each step starting where the last one ended.
#[test]
fn a_strip_is_one_piece() {
    let mut out = Pieces::default();
    let paint = Paint { width_m: 0.1, color: Vec3::ONE, covers: 0.0, beads: 0.0, beads_run: 0.0 };
    out.strip(&[(Vec3::ZERO, 1.0, 1.0)], paint, 1.0, false);
    assert!(out.is_empty(), "one point is no strip");
    let points = [(Vec3::ZERO, 1.0, 1.0), (Vec3::X, 1.0, 1.0), (Vec3::new(1.0, 1.0, 0.0), 0.5, 0.5)];
    out.strip(&points, paint, 1.0, false);
    assert_eq!(out.corners.len(), 12);
    assert_eq!((out.corners[2].at, out.corners[5].at), (out.corners[6].at, out.corners[7].at));
    assert_eq!(out.corners[11].run[0], 2.0, "metres along it");
    assert_eq!(out.corners[11].half_m, 0.025);
    out.surface(Form::Ball, Instance::of(&Surface::default(), Vec3::ZERO, Quat::IDENTITY, 1.0, NOW, &[]), 9.0, false);
    let away: Vec<f32> = out.sorted().iter().map(|p| p.away).collect();
    assert_eq!(away, [9.0, 1.0], "farthest first");
}

const NOW: Now = Now { strong: 1.0, light: 1.0, grown: 1.0, gone: 0.0, filled: 1.0, age_s: 0.0, speed: 1.0 };

/// NOTHING GOES PAST A POINT MORE OFTEN THAN IT MAY (`MOST_PAST`), whatever a file says and however big or fast it is
/// played: its lines, its patches (they drift, and go round with it) and its two sides, read from what the card is
/// told a tenth of a second later. And what a file asks for within that is what it gets.
/// Seen red 2026-12-23 with two of its numbers told in each other's place.
#[test]
fn nothing_goes_past_a_point_too_often() {
    const STEP_S: f32 = 0.1;
    let wild = Surface { size: (4.0, 1.0, 2.0), turns: 20.0, lines: 50.0, lines_speed: 10.0, uneven: 1.0, uneven_m: 0.1, uneven_speed: 9.0, ..Default::default() };
    let calm = Surface { turns: 0.05, lines: 2.0, lines_speed: 0.1, uneven_m: 2.0, uneven_speed: 0.5, ..wild.clone() };
    let flat = Surface { uneven: 0.0, ..wild.clone() };
    // How often in a second its lines, its patches and its sides go past.
    let past = |s: &Surface, size: f32, speed: f32| {
        let at = |age_s: f32| Instance::of(s, Vec3::ZERO, Quat::IDENTITY, size, Now { age_s, speed, ..NOW }, &[]);
        let (a, b) = (at(0.0), at(STEP_S));
        let way = |i: &Instance| Vec3::new(i.model[0][0], i.model[1][0], i.model[2][0]).normalize();
        let turned = way(&a).angle_between(way(&b)) / STEP_S;
        let rim = turned * s.size.0 * size * 0.5;
        [(b.look[3] - a.look[3]) * b.look[2] / STEP_S, ((b.uneven[2] - a.uneven[2]) / STEP_S + rim) * b.uneven[1] * 0.5 * s.uneven, turned / std::f32::consts::PI]
    };
    for (size, speed) in [(1.0, 1.0), (3.0, 1.0), (1.0, 4.0)] {
        for s in [&wild, &flat] {
            let p = past(s, size, speed);
            assert!(p.iter().all(|n| *n < MOST_PAST * 1.02), "{p:?} at {size} times its size and {speed} times its speed");
            assert!(p.iter().any(|n| *n > MOST_PAST * 0.9), "held and not stopped: {p:?}");
        }
    }
    let p = past(&calm, 1.0, 1.0);
    assert!((p[0] - 0.2).abs() < 0.005 && (p[2] - 0.1).abs() < 0.005, "a calm one goes at its own pace: {p:?}");
}

/// NO SURFACE IS WITHOUT ANY THICKNESS, whatever its file says and however little it has grown: the shader
/// divides by how far it goes each way. (On a card this cannot be seen failing everywhere: some turn what is
/// no number back into nothing before it is stored.)
/// Seen red 2026-12-23 with only the scale held above nothing: "(0.0, 2.0, 2.0) grown 1: 0 way 0".
#[test]
fn a_flat_surface_never_divides_by_nothing() {
    for (size, grown) in [((0.0, 2.0, 2.0), 1.0), ((2.0, 0.0, 2.0), 1.0), ((2.0, 2.0, 0.0), 1.0), ((0.0, 0.0, 0.0), 1.0), ((2.0, 2.0, 2.0), 0.0)] {
        let s = Surface { size, ..Default::default() };
        let i = Instance::of(&s, Vec3::ZERO, Quat::from_rotation_x(0.6), 1.0, Now { grown, ..NOW }, &[]);
        for way in 0..3 {
            let square: f32 = i.model.iter().map(|row| row[way] * row[way]).sum();
            assert!(square > 0.9e-8 && (1.0 / square).is_finite(), "{size:?} grown {grown}: {square} way {way}");
        }
    }
}

/// NO SURFACE HIDES MORE THAN ALL OF WHAT IS BEHIND IT, however strong it is played: the picture behind is
/// kept by one less this number, so at 2 it was taken away twice and shown in opposite colours (the row's
/// strong stand of "Dissolve", 2026-12-23). A faint one still hides less.
#[test]
fn a_strong_surface_never_hides_more_than_all() {
    let hides = |covers: f32, strong: f32, light: f32| {
        let s = Surface { covers, ..Default::default() };
        Instance::of(&s, Vec3::ZERO, Quat::IDENTITY, 1.0, Now { strong, light, ..NOW }, &[]).color[3]
    };
    assert_eq!([0.0, 0.4, 1.0].map(|strong| hides(1.0, strong, 1.0)), [0.0, 0.4, 1.0]);
    // Its light has no part in it, and a file that asks for more than all of it gets all.
    assert_eq!([0.4, 2.0, 5.0].map(|light| hides(1.0, 0.4, light)), [0.4; 3]);
    assert_eq!(hides(3.0, 1.0, 2.0), 1.0);
}

/// THE CARD READS EACH NUMBER WHERE IT WAS WRITTEN: the shader's instance is as many fours as this one, in
/// the same order.
/// Seen red 2026-12-23 with one of the shader's names changed: "edgy" for "edge".
#[test]
fn the_shader_and_the_app_agree_on_a_surface() {
    let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_surface.wgsl"));
    let body = shader.split("struct In {").nth(1).unwrap().split("};").next().unwrap();
    let names: Vec<&str> = body.lines().filter_map(|l| l.split(')').nth(1)?.trim().split(':').next()).collect();
    assert_eq!(names, ["unit", "normal", "row0", "row1", "row2", "color", "edge", "look", "uneven", "form", "hit0", "hit1", "hit2", "hit3", "more"]);
    assert_eq!(INSTANCE_BYTES as usize, (names.len() - 2) * 16);
    assert_eq!(std::mem::offset_of!(Instance, uneven), 6 * 16);
    assert_eq!(std::mem::offset_of!(Instance, hits), 8 * 16);
}

/// On a real card (never on GitHub's, which has none).
#[cfg(feature = "native")]
mod on_the_card {
    use super::*;
    use crate::renderer::particle_pool::tests::on_the_card::{camera_layout, paint, pool, scene_format};
    use crate::renderer::test_gpu::{open, Ask, Gpu};

    /// What `pieces` paint over grey, seen from the middle of the scene, a wall `wall` metres away.
    fn painted(gpu: &Gpu, pieces: &Pieces, soft: bool, wall: f32) -> Vec<[f32; 4]> {
        let pool = pool(gpu);
        let mut pass = ShapePass::new(&gpu.device, &gpu.queue, scene_format(), &camera_layout(&gpu.device), pool.seen_layout());
        pass.write(&gpu.device, &gpu.queue, pieces, Vec3::ZERO, 1.0);
        paint(gpu, &pool, soft, wall, &|rp, camera, seen| pieces.sorted().iter().for_each(|p| pass.draw(rp, camera, seen, p)))
    }

    const GREY: f32 = 0.25;

    /// How many of the picture's 1024 dots are brighter than the grey behind.
    fn lit(picture: &[[f32; 4]]) -> usize {
        assert!(picture.iter().flatten().all(|v| (0.0..10_000.0).contains(v)), "nothing is endless or less than nothing");
        picture.iter().filter(|p| p[0] > GREY + 0.02).count()
    }

    fn one(s: &Surface, now: Now, hits: &[(Vec3, f32)]) -> Pieces {
        let mut out = Pieces::default();
        // Tipped toward the eye, so that what lies flat is seen too.
        out.surface(s.form, Instance::of(s, Vec3::new(0.0, -0.3, -3.0), Quat::from_rotation_x(0.6), 1.0, now, hits), 3.0, false);
        out
    }

    /// A RING THAT FILLS goes round from the way it points, clockwise as you look down on it, and is there no farther than it
    /// is filled: looked at from right above, with that way up in the picture. Seen red 2026-12-23 with it going the other way
    /// round: "filled 0.25: [0, 0, 0, 54] of [54, 54, 54, 54]", the quarter on the left.
    #[test]
    #[ignore]
    fn a_ring_fills_like_a_clock() {
        let Some(gpu) = open(Ask::new("effect shapes")) else { return };
        let s = Surface { form: Form::Ring, size: (2.4, 1.0, 2.4), face: 1.0, light: 3.0, filled: vec![0.0, 1.0], ..Default::default() };
        // Its own up toward the eye, and the way it points up in the picture.
        let turn = Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y));
        let quarters = |filled: f32| {
            let mut out = Pieces::default();
            out.surface(s.form, Instance::of(&s, Vec3::new(0.0, 0.0, -2.0), turn, 1.0, Now { filled, ..NOW }, &[]), 2.0, false);
            let picture = painted(&gpu, &out, true, 20.0);
            // Right of the middle at the top first, then on round as a clock's hands go.
            let part = |x: usize, y: usize| lit(&(0..256).map(|i| picture[(y * 16 + i / 16) * 32 + x * 16 + i % 16]).collect::<Vec<_>>());
            [part(1, 0), part(1, 1), part(0, 1), part(0, 0)]
        };
        let whole = quarters(1.0);
        assert!(whole.iter().all(|q| *q > 4), "{whole:?}");
        assert_eq!(quarters(0.0), [0; 4]);
        for (filled, there) in [(0.25, 1), (0.5, 2), (0.75, 3)] {
            let q = quarters(filled);
            for i in 0..4 {
                assert!(if i < there { q[i] + 2 >= whole[i] } else { q[i] <= 2 }, "filled {filled}: {q:?} of {whole:?}");
            }
        }
    }

    /// EVERY FORM IS PAINTED, IS GONE WHEN IT IS EATEN AWAY, AND HIDES WHAT IS BEHIND IT ONLY WHEN IT IS TOLD
    /// TO; one behind the wall is not seen; and a strip is, however thin or far.
    /// Seen red 2026-12-23 with how much it hides worked out from its glow: a black ball left the grey as it was.
    #[test]
    #[ignore]
    fn every_form_and_a_strip_are_painted() {
        let Some(gpu) = open(Ask::new("effect shapes")) else { return };
        for form in FORMS {
            let s = Surface { form, size: (2.0, 2.0, 2.0), face: 0.5, ..Default::default() };
            let whole = lit(&painted(&gpu, &one(&s, NOW, &[]), true, 20.0));
            assert!(whole > 20, "{form:?} painted {whole} dots");
            assert_eq!(lit(&painted(&gpu, &one(&s, Now { gone: 1.0, ..NOW }, &[]), true, 20.0)), 0, "{form:?} is gone");
            let half = lit(&painted(&gpu, &one(&s, Now { gone: 0.5, ..NOW }, &[]), true, 20.0));
            assert!(half > 0 && half < whole, "{form:?}, half gone: {half} of {whole}");
            assert_eq!(lit(&painted(&gpu, &one(&s, NOW, &[]), true, 0.5)), 0, "{form:?} is behind the wall");
        }
        // Black paint that does not glow: only something that covers can make the grey darker, and it does.
        let dark = |covers: f32| {
            let s = Surface { size: (3.0, 3.0, 3.0), color: (0.0, 0.0, 0.0), edge: 0.0, face: 0.0, covers, ..Default::default() };
            painted(&gpu, &one(&s, NOW, &[]), true, 20.0)[16 * 32 + 16][0]
        };
        assert!((dark(0.0) - GREY).abs() < 0.01 && dark(1.0) < 0.02, "{} {}", dark(0.0), dark(1.0));
        // Four times its light, or a file that says to hide more than all of it, leaves nothing less than black.
        for (covers, light) in [(1.0, 4.0), (0.6, 4.0), (5.0, 1.0)] {
            let s = Surface { size: (3.0, 3.0, 3.0), color: (0.0, 0.0, 0.0), edge: 0.0, face: 0.0, covers, top: 3.0, ..Default::default() };
            lit(&painted(&gpu, &one(&s, Now { light, ..NOW }, &[]), true, 20.0));
        }
        for width in [0.2, 0.0005] {
            let mut out = Pieces::default();
            let paint = Paint { width_m: width, color: Vec3::splat(if width < 0.01 { 400.0 } else { 2.0 }), covers: 0.0, beads: 0.0, beads_run: 0.0 };
            out.strip(&[(Vec3::new(-3.0, 0.0, -4.0), 1.0, 1.0), (Vec3::new(3.0, 0.0, -4.0), 1.0, 1.0)], paint, 4.0, false);
            let across = lit(&painted(&gpu, &out, true, 20.0));
            assert!((20..200).contains(&across), "a strip {width} m wide lit {across} dots, unbroken from side to side");
        }
    }

    /// A SHIELD GLOWS WHERE IT GOES THROUGH A WALL AND WHERE IT IS STRUCK, and the simple version for a
    /// weaker card does not read the scene at all.
    #[test]
    #[ignore]
    fn a_surface_glows_where_it_is_touched_and_struck() {
        let Some(gpu) = open(Ask::new("effect shapes")) else { return };
        let light = |picture: &[[f32; 4]]| picture.iter().map(|p| p[0] - GREY).sum::<f32>();
        let s = Surface { size: (4.0, 4.0, 4.0), face: 0.02, edge: 0.05, touch_m: 0.5, ..Default::default() };
        let open = light(&painted(&gpu, &one(&s, NOW, &[]), true, 20.0));
        // The wall goes through the middle of it.
        let through = light(&painted(&gpu, &one(&s, NOW, &[]), true, 1.4));
        let simple = light(&painted(&gpu, &one(&s, NOW, &[]), false, 1.4));
        // The wall hides the far half of it in both, so they are told from each other and not from the open one.
        assert!(through > simple + 1.0 && simple < open + 1.0, "open {open}, through a wall {through}, the simple version {simple}");
        let struck = light(&painted(&gpu, &one(&s, NOW, &[(Vec3::new(0.0, 0.0, -1.0), 0.1)]), true, 20.0));
        let after = light(&painted(&gpu, &one(&s, NOW, &[(Vec3::new(0.0, 0.0, -1.0), 1.4)]), true, 20.0));
        assert!(struck > open + 1.0 && struck - open > 2.0 * (after - open), "open {open}, struck {struck}, later {after}");
    }
}
