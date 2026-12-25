//! A hedge's leaves close by (hedge_leaves.rs), on the shipped hedge.

use super::*;
use crate::home_fence::each_once;
use crate::home_variety::Finishes;

fn hedge() -> (FenceShape, Leaves) {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let shapes = Finishes::load(&data).expect("data/homes/finishes.ron").fence_shapes;
    let shape = shapes.into_iter().find(|s| s.leaves.is_some()).expect("a hedge with leaves");
    let leaves = shape.leaves.clone().expect("its leaves");
    (shape, leaves)
}

fn triangles(m: &Mesh) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    m.1.chunks_exact(3).map(|t| [0, 1, 2].map(|k| Vec3::from(m.0[t[k] as usize].position)))
}

/// How much of a hedge the triangles of `m` that face you cover, looked at straight on along the middle of a
/// piece: its side at +z between 0.15 and 0.6 m up, or its top from above, 0.3 m wide.
fn covered(m: &Mesh, top: bool) -> f32 {
    let side = |a: (f32, f32), b: (f32, f32), p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    // Seen from over it, a hedge's length goes up the picture and +z to its right.
    let seen = |v: Vec3| if top { (v.z, v.x) } else { (v.x, v.y) };
    let ((x, wide), (y, high)) = if top { ((-0.15, 0.3), (0.3, 1.4)) } else { ((0.3, 1.4), (0.15, 0.45)) };
    let near: Vec<[Vec3; 3]> = triangles(m)
        .filter(|[a, b, c]| {
            let out = (*b - *a).cross(*c - *a);
            if top { out.y > 0.0 } else { out.z > 0.0 && a.z > 0.1 }
        })
        .collect();
    let (across, up) = if top { (24, 60) } else { (60, 24) };
    let mut hit = 0;
    for i in 0..across {
        for j in 0..up {
            let p = (x + wide * (i as f32 + 0.5) / across as f32, y + high * (j as f32 + 0.5) / up as f32);
            let over = near.iter().any(|t| {
                let [a, b, c] = t.map(seen);
                side(a, b, p) >= 0.0 && side(b, c, p) >= 0.0 && side(c, a, p) >= 0.0
            });
            hit += usize::from(over);
        }
    }
    hit as f32 / (across * up) as f32
}

/// A HEDGE CLOSE BY IS LEAVES OVER EACH OTHER, WITH THE DARK BETWEEN THEM. Looked at straight on, its
/// leaves hide most of its side and not all of it, at both details; on its top, which stands in the light,
/// they hide all but a little; the dark skin behind them is whole; nothing is a leaf's length outside the
/// body; the top is no straight edge; and a piece keeps to its triangles.
#[test]
fn a_hedges_leaves_hide_its_side_and_let_the_dark_through() {
    let (shape, leaves) = hedge();
    for height in [0.9f32, 1.2] {
        for (detail, most) in [(Detail::Each, 42_000), (Detail::Fewer, 11_500)] {
            for kind in 0..KINDS {
                let what = format!("{height} m tall, {detail:?}, kind {kind}");
                let p = piece(&shape, &leaves, height, kind, detail);
                let (share, over) = (covered(&p.leaves, false), covered(&p.leaves, true));
                eprintln!("{what}: {:.1}% of its side hidden, {:.1}% of its top", share * 100.0, over * 100.0);
                assert!((0.6..0.97).contains(&share), "{what}: its leaves hide {share:.2} of its side");
                assert!(over > 0.95, "{what}: its leaves hide {over:.2} of its top");
                assert!(covered(&p.inside, false) > 0.999 && covered(&p.inside, true) > 0.999, "{what}: a hole in the dark behind them");
                let long = leaves.long_cm.1 * 0.01;
                for v in p.leaves.0.iter().chain(&p.inside.0) {
                    let [x, y, z] = v.position;
                    let out = z.abs() < shape.thick_m * 0.5 + 0.08 + long && y < height + 0.08 + long && x > -long && x < PIECE_M + long;
                    assert!(out, "{what}: something at {:?}", v.position);
                }
                // The highest leaf in every 5 cm of it.
                let mut top = [0.0f32; 40];
                for v in &p.leaves.0 {
                    let at = (v.position[0] / 0.05).clamp(0.0, 39.0) as usize;
                    top[at] = top[at].max(v.position[1] - height);
                }
                let (low, high) = top.iter().fold((f32::MAX, f32::MIN), |(l, h), t| (l.min(*t), h.max(*t)));
                assert!(low > 0.0 && high - low > 0.015, "{what}: its top runs from {low:.3} to {high:.3} m over the body's");
                let count = (p.leaves.1.len() + p.inside.1.len()) / 3;
                let bytes = (p.leaves.0.len() + p.inside.0.len()) * 32 + count * 12;
                eprintln!("{what}: {count} triangles, {:.2} MB", bytes as f32 / 1e6);
                assert!(count < most, "{what}: {count} triangles");
            }
            let end = end_piece(&shape, &leaves, height, detail);
            assert!(end.leaves.0.iter().all(|v| v.position[0] < leaves.long_cm.1 * 0.01 && v.position[0] > -0.2), "{height} m tall, {detail:?}: its end faces back");
            assert!(triangles(&end.leaves).count() > 100);
        }
    }
}

fn run(from: Vec3, along: Vec3, len: f32) -> FenceRun {
    let run = Run { from, along, len, height: 0.9, ends: (End::Open, End::Open), colour: [1.0; 3] };
    FenceRun { run, shape: hedge().0, look: "clipped_hedge".into() }
}

/// THE PIECES LIE END TO END ALONG THE WHOLE HEDGE, stretched or pressed by no more than half, with an end at each
/// end of it facing out, but where it goes on as another home's.
#[test]
fn the_pieces_cover_a_hedge_from_end_to_end() {
    for len in [1.7f32, 2.9, 3.1, 10.0, 22.8, 34.5] {
        let r = run(Vec3::new(5.0, 0.0, -3.0), Vec3::NEG_Z, len).run;
        let laid: Vec<Laid> = laid(r).collect();
        let mut at = 0.0;
        for l in laid.iter().filter(|l| l.kind.is_some()) {
            assert!((l.at - (r.from + r.along * at)).length() < 1e-3 && l.along == r.along, "{len} m: a piece at {:?}, not {at} m along", l.at);
            assert!((0.7..1.51).contains(&l.stretch), "{len} m: a piece stretched {}", l.stretch);
            at += PIECE_M * l.stretch;
        }
        assert!((at - len).abs() < 1e-3, "{len} m of hedge has {at} m of leaves");
        let ends: Vec<(Vec3, Vec3)> = laid.iter().filter(|l| l.kind.is_none()).map(|l| (l.at, l.along)).collect();
        assert_eq!(ends, [(r.from, r.along), (r.from + r.along * len, -r.along)]);
        let goes_on = super::laid(Run { ends: (End::Corner, End::Joined), ..r });
        assert_eq!(goes_on.filter(|l| l.kind.is_none()).map(|l| l.at).collect::<Vec<_>>(), [r.from]);
    }
}

/// ONLY WHAT IS NEAR IS LAID, AND ONCE. The pieces found round an eye are those within the reach of it,
/// each with its distance from the hedge's face; two neighbours' hedges on one line have one row of leaves;
/// and one that crosses it keeps its own.
#[test]
fn leaves_are_laid_near_the_eye_and_once_on_a_shared_line() {
    let long = run(Vec3::ZERO, Vec3::X, 34.0);
    let eye = Vec3::new(10.0, 1.6, 2.0);
    let near = laid_near(std::slice::from_ref(&long), eye, 6.0);
    assert!(near.iter().all(|(_, l, d)| *d < 6.0 && l.at.x > 2.0 && l.at.x < 18.0), "{near:?}");
    assert_eq!(near.len(), 6, "{near:?}");
    let closest = near.iter().map(|n| n.2).fold(f32::MAX, f32::min);
    // 2 m aside less half its thickness, and 0.7 m over its top.
    assert!((closest - ((4.0f32 + 0.49).sqrt() - 0.25)).abs() < 1e-3, "{closest} m off");
    let shared = each_once(vec![long.clone(), run(Vec3::new(34.0, 0.0, 0.02), Vec3::NEG_X, 34.0), run(Vec3::new(10.0, 0.0, -5.0), Vec3::Z, 10.0)]);
    let laid = laid_near(&shared, eye, 6.0);
    let along = |x: bool| laid.iter().filter(|(_, l, _)| l.kind.is_some() && (l.along.x != 0.0) == x).count();
    assert_eq!(along(true), 6, "one row of leaves on the line two hedges share");
    assert!(along(false) >= 4, "the hedge across it has its own");
}

/// Leaves no plant has are refused, and say so.
#[test]
fn leaves_that_cannot_be_are_refused() {
    let (_, good) = hedge();
    assert_eq!(good.wrong(), None);
    for (bad, said) in [
        (Leaves { long_cm: (7.0, 4.0), ..good.clone() }, "long_cm"),
        (Leaves { wide: 0.0, ..good.clone() }, "wide"),
        (Leaves { per_m2: 90_000.0, ..good.clone() }, "per_m2"),
    ] {
        assert!(bad.wrong().is_some_and(|w| w.starts_with(said)), "{bad:?}: {:?}", bad.wrong());
    }
}
