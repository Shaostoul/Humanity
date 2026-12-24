//! A dry-stone wall as it is laid (stone_wall.rs), of the shipped stones with the shipped numbers.

use super::*;
use crate::home_fence::{each_once, FenceRun, FenceShape};
use crate::home_variety::Finishes;
use crate::stones::{Detail, Stones};

fn shape() -> FenceShape {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    Finishes::load(&data).expect("data/homes/finishes.ron").fence_shapes.into_iter().find(|s| s.stones.is_some()).expect("a dry-stone wall")
}

fn sort() -> StoneSort {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    Stones::load(&data).expect("data/homes/stones.ron").sort(&shape().stones.expect("its stones").of).expect("its sort").clone()
}

/// A run `len` metres long from `x`.
fn run(x: f32, len: f32) -> Run {
    Run { from: Vec3::new(x, 0.0, 0.0), along: Vec3::X, len, height: 0.9, ends: (End::Open, End::Open), colour: [1.0; 3] }
}

/// The faces of forty walls 20 m long, each with how tall it is.
fn faces() -> Vec<(Vec<Place>, f32)> {
    let wall = shape().stones.expect("its stones");
    (0..40)
        .map(|n| {
            let mut c = Chance(n);
            let long = through(20.0, wall.through_m, &mut c);
            (face(20.0, 0.72, &wall, &long, &mut c), 0.72)
        })
        .collect()
}

/// THE STONES FILL THE FACE: no gap and no two in one place, all of them wide and tall enough to be a stone, with some
/// wedged in and a long one through the wall about every metre.
#[test]
fn a_walls_face_is_filled_with_stones() {
    for (places, tall) in faces() {
        let area: f32 = places.iter().map(|p| (p.along.1 - p.along.0) * (p.up.1 - p.up.0)).sum();
        assert!((area - 20.0 * tall).abs() < 0.01, "stones over {area:.3} m2 of {:.3}", 20.0 * tall);
        for (n, a) in places.iter().enumerate() {
            assert!(a.along.0 >= 0.0 && a.along.1 <= 20.001 && a.up.0 >= 0.0 && a.up.1 <= tall + 1e-4, "{a:?} is outside the face");
            let (wide, high) = (a.along.1 - a.along.0, a.up.1 - a.up.0);
            assert!(wide > 0.028 && high > 0.028 && wide < 0.56, "{a:?} is {wide:.3} by {high:.3} m");
            let over = |(a0, a1): (f32, f32), (b0, b1): (f32, f32)| a1.min(b1) - a0.max(b0) > 1e-3;
            assert!(!places[..n].iter().any(|b| over(a.along, b.along) && over(a.up, b.up)), "{a:?} stands where another does");
        }
        let of = |role: Role| places.iter().filter(|p| p.role == role).count();
        assert!((12..=22).contains(&of(Role::Through)), "{} through stones in 20 m", of(Role::Through));
        assert!(of(Role::Wedge) >= 10, "{} wedges in 20 m", of(Role::Wedge));
        assert!((350..900).contains(&places.len()), "{} stones in 20 m of one face", places.len());
    }
}

/// NO UPRIGHT JOINT RUNS ON UP THE WALL. The end of a stone stands over the middle of those below it: joints longer
/// than a big stone is tall (32 cm) are fewer than one every two metres.
#[test]
fn a_walls_joints_are_broken() {
    let mut long = 0;
    for (places, _) in faces() {
        // Every upright edge, joined to the one it goes on from within a centimetre and a half.
        let mut edges: Vec<(f32, (f32, f32))> = places.iter().filter(|p| p.along.0 > 0.01).map(|p| (p.along.0, p.up)).collect();
        edges.sort_by(|a, b| a.1.0.total_cmp(&b.1.0));
        let mut joints: Vec<(f32, (f32, f32))> = Vec::new();
        for (t, up) in edges {
            match joints.iter_mut().find(|j| (j.0 - t).abs() < 0.015 && up.0 <= j.1.1 + 0.006 && up.1 > j.1.1) {
                Some(j) => *j = (t, (j.1.0, up.1)),
                None => joints.push((t, up)),
            }
        }
        long += joints.iter().filter(|j| j.1.1 - j.1.0 > 0.32).count();
    }
    eprintln!("{:.2} upright joints over 32 cm a metre", long as f32 / 800.0);
    assert!(long < 400, "{long} upright joints over 32 cm in 800 m of wall");
}

/// THE WALL STANDS WHERE ITS CORE DOES, a little over it: every stone's corners lie within the wall's thickness and
/// the few centimetres a through stone stands out, none under the ground by more than a joint and none much taller
/// than the wall; none is stretched past what a copy can carry; each looks outward; no two that touch are the same kind;
/// and it is laid the same twice, and not the same as the wall next to it.
#[test]
fn a_wall_is_laid_on_its_line() {
    let (shape, sort) = (shape(), sort());
    let (wall, thick) = (shape.stones.clone().expect("its stones"), shape.thick_m);
    let kinds: Vec<Vec<Vec3>> = sort.kinds().iter().map(|k| k.mesh(Detail::Breaks).0.iter().map(|v| Vec3::from(v.position)).collect()).collect();
    let r = Run { along: Vec3::NEG_Z, from: Vec3::new(3.0, 0.0, 40.0), ..run(0.0, 34.0) };
    let laid = lay(&r, thick, &wall, &sort);
    assert_eq!(laid, lay(&r, thick, &wall, &sort));
    let next = lay(&Run { from: r.from + Vec3::X * 34.0, ..r }, thick, &wall, &sort);
    assert!(laid.iter().zip(&next).filter(|(a, b)| a.kind == b.kind).count() * 2 < laid.len(), "two walls side by side are laid alike");
    for s in &laid {
        assert!(s.stretch.min_element() > 0.1 && s.stretch.max_element() < 2.55, "stretched by {:?}", s.stretch);
        assert!((s.turn.length() - 1.0).abs() < 1e-4);
        for p in &kinds[s.kind] {
            let q = s.at + s.turn * (*p * s.stretch) - r.from;
            let (t, across) = (q.dot(r.along), q.dot(r.across()));
            assert!(t > -0.08 && t < r.len + 0.08 && across.abs() < thick * 0.5 + 0.07, "a stone reaches {t:.2} m along the wall and {across:.2} m across it");
            assert!(q.y > -0.04 && q.y < r.height + 0.06, "a stone reaches {:.2} m up", q.y);
        }
        if s.out != Vec3::ZERO {
            assert!((s.turn * Vec3::Z).dot(s.out) > 0.97, "a stone's face looks {:?} on a side that looks {:?}", s.turn * Vec3::Z, s.out);
            // It hides the joints' dark: its middle is well out from the wall's.
            assert!((s.at - r.at((s.at - r.from).dot(r.along), 0.0, 0.0)).dot(s.out) > 0.05 || s.out.dot(r.along).abs() > 0.9);
        }
    }
    // Side by side on one face, and one over the other.
    let half = |s: &LaidStone| s.stretch * sort.kinds()[s.kind].size() * 0.5;
    let face: Vec<(&LaidStone, Vec3)> = laid.iter().filter(|s| s.out.dot(r.across()) > 0.9).map(|s| (s, half(s))).collect();
    let mut touching = 0;
    for (n, (a, ha)) in face.iter().enumerate() {
        for (b, hb) in &face[..n] {
            let off = (a.at - b.at).abs();
            if off.z < ha.x + hb.x + 0.012 && off.y < ha.y + hb.y + 0.012 {
                touching += 1;
                assert!(a.kind != b.kind, "two of the kind {} touch at {:?}", a.kind, a.at);
            }
        }
    }
    assert!(touching > 1_000, "{touching} pairs touch");
}

/// THE DARK LIES BETWEEN THE STONES' FACES AND THE CORE, over all of the wall: every tile's corners stand outside the
/// core and inside the faces, each looks outward, and together they cover both faces from end to end.
#[test]
fn the_dark_in_the_joints_covers_the_core() {
    let (r, thick) = (run(5.0, 34.0), shape().thick_m);
    let tiles = inside(&r, thick);
    let mut covered = 0.0;
    for t in &tiles {
        assert!((t.turn * Vec3::Z).dot(t.out) > 0.97 && t.stretch.max_element() < 2.55, "{t:?}");
        for v in &tile().0 {
            let p = t.at + t.turn * (Vec3::from(v.position) * t.stretch) - r.from;
            assert!(p.x > -1e-3 && p.x < r.len + 1e-3 && p.y > -1e-3 && p.y < r.height - TOP_M + 1e-3, "{p:?} of {t:?}");
            if t.out.dot(r.across()).abs() > 0.9 {
                let deep = stone_half(thick, p.y / r.height) - p.z.abs();
                assert!(deep > 0.03 && deep < JOINT_M, "a tile {:.3} m inside the face", deep);
            }
        }
        if t.out.dot(r.across()).abs() > 0.9 {
            covered += t.stretch.x * t.stretch.y;
        }
    }
    let faces = 2.0 * r.len * (r.height - TOP_M);
    assert!((covered / faces - 1.0).abs() < 0.02, "{covered:.1} m2 of tiles on faces of {faces:.1}");
}

/// ONE WALL ON A LINE TWO HOMES SHARE. Two neighbours' walls on one line, laid from opposite ends, are one; where one of
/// them has a gate the other's stands; and a wall on another line, or a fence of another shape, is left as it is.
#[test]
fn neighbours_share_one_wall() {
    let shape = shape();
    let fence = |run: Run, shape: &FenceShape| FenceRun { run, shape: shape.clone(), look: "field_stone".into() };
    let back = |x: f32, len: f32| Run { along: Vec3::NEG_X, from: Vec3::new(x + len, 0.0, 0.0), ..run(0.0, len) };
    let ends = |runs: &[FenceRun]| runs.iter().map(|f| (f.run.from.x.min(f.run.from.x + f.run.along.x * f.run.len), f.run.len)).collect::<Vec<_>>();
    let both = each_once(vec![fence(run(0.0, 34.0), &shape), fence(back(0.0, 34.0), &shape)]);
    assert_eq!(ends(&both), [(0.0, 34.0)]);
    // A gate from 10 to 12 in the first.
    let gated = each_once(vec![fence(run(0.0, 10.0), &shape), fence(run(12.0, 22.0), &shape), fence(back(0.0, 34.0), &shape)]);
    assert_eq!(ends(&gated), [(0.0, 10.0), (12.0, 22.0), (10.0, 2.0)]);
    assert_eq!(gated[2].run.ends, (End::Joined, End::Joined));
    let apart = Run { from: Vec3::new(0.0, 0.0, 5.0), ..run(0.0, 34.0) };
    let other = FenceShape { id: "other".into(), ..shape.clone() };
    assert_eq!(each_once(vec![fence(run(0.0, 34.0), &shape), fence(apart, &shape), fence(run(0.0, 34.0), &other)]).len(), 3);
}
