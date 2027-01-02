//! A figure's fewer triangles far off: still her shape, still whole, and no point that was not there.

use super::*;

/// A sleeve: `rows` rings of `round` points, radius 5 cm, 40 cm long, open at both ends, with a bump half way down.
fn sleeve(rows: u32, round: u32) -> (Vec<Vec3>, Vec<u32>) {
    let points = (0..rows).flat_map(|r| {
        (0..round).map(move |k| {
            let (along, turn) = (r as f32 / (rows - 1) as f32, k as f32 / round as f32 * std::f32::consts::TAU);
            let wide = 0.05 + 0.02 * (-((along - 0.5) * 8.0).powi(2)).exp();
            Vec3::new(turn.cos() * wide, along * 0.4, turn.sin() * wide)
        })
    });
    let mut of = Vec::new();
    for r in 0..rows - 1 {
        for k in 0..round {
            let (a, b) = (r * round + k, r * round + (k + 1) % round);
            of.extend([a, a + round, b, b, a + round, b + round]);
        }
    }
    (points.collect(), of)
}

/// How often each edge is used, by the places of its two ends.
fn edges(points: &[Vec3], of: &[u32]) -> HashMap<[[u32; 3]; 2], u32> {
    let mut all = HashMap::new();
    for t in of.chunks_exact(3) {
        for j in 0..3 {
            let mut e = [t[j], t[(j + 1) % 3]].map(|p| points[p as usize].to_array().map(f32::to_bits));
            e.sort_unstable();
            *all.entry(e).or_insert(0) += 1;
        }
    }
    all
}

/// How far `p` is from the nearest of the triangles.
fn off(points: &[Vec3], of: &[u32], p: Vec3) -> f32 {
    let to = |t: &[u32]| {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| points[i as usize]);
        let (n, sides) = ((b - a).cross(c - a), [(a, b), (b, c), (c, a)]);
        if sides.iter().all(|(s, e)| (*e - *s).cross(p - *s).dot(n) >= 0.0) {
            return (p - a).dot(n).abs() / n.length();
        }
        let beside = |(s, e): (Vec3, Vec3)| (s + (e - s) * ((p - s).dot(e - s) / (e - s).length_squared()).clamp(0.0, 1.0)).distance(p);
        sides.into_iter().map(beside).fold(f32::MAX, f32::min)
    };
    of.chunks_exact(3).map(to).fold(f32::MAX, f32::min)
}

/// FEWER TRIANGLES IN THE SAME SHAPE: a sleeve of 3,080 triangles keeps less than a third of them, and no point of it is further from
/// what is left than was allowed.
/// Seen red on 2027-01-02: with three times the allowed way, and the ends and seams free: 131 mm off.
#[test]
fn a_sleeve_keeps_its_shape_with_far_fewer_triangles() {
    let (points, of) = sleeve(56, 28);
    let few = thinned(&points, &of, 0.003, &|_| 1.0);
    assert!(few.len() * 3 < of.len(), "{} of {} triangles are left", few.len() / 3, of.len() / 3);
    let worst = points.iter().map(|p| off(&points, &few, *p)).fold(0.0, f32::max);
    assert!(worst < 0.0045, "the surface moved {:.1} mm where 3 are allowed on the average round a point", worst * 1000.0);
}

/// IT STAYS WHOLE: no hole opens and no triangle hangs by an edge of its own; the open ends keep every point they had.
/// Seen red on 2027-01-02: with the points of an open end free to go.
#[test]
fn a_thinned_sleeve_has_no_hole_and_keeps_its_ends() {
    let (points, of) = sleeve(56, 28);
    let few = thinned(&points, &of, 0.003, &|_| 1.0);
    let open = |of: &[u32]| {
        let mut all: Vec<_> = edges(&points, of).into_iter().filter(|(_, n)| *n != 2).collect();
        all.sort_unstable();
        all
    };
    assert_eq!(open(&few), open(&of));
    assert_eq!(open(&of).len(), 2 * 28);
}

/// A SEAM OF THE PICTURE HOLDS: where two points share one place the place stays, and each side keeps its own point, so no picture is
/// stretched across.
/// Seen red on 2027-01-02: with the points of a seam free to go.
#[test]
fn a_seam_of_the_picture_keeps_both_its_sides() {
    let (mut points, mut of) = sleeve(30, 24);
    // The sleeve's picture is cut along its first line of points: the last column of triangles has points of its own there.
    let first = points.len() as u32;
    points.extend((0..30).map(|r| points[r * 24]).collect::<Vec<_>>());
    for t in of.chunks_exact_mut(3) {
        if t.iter().any(|&p| p < first && p % 24 == 23) {
            t.iter_mut().filter(|p| **p % 24 == 0).for_each(|p| *p = first + *p / 24);
        }
    }
    let few = thinned(&points, &of, 0.003, &|_| 1.0);
    assert!(few.len() * 2 < of.len());
    for r in 0..30 {
        assert!(few.contains(&(r * 24)) && few.contains(&(first + r)), "the seam lost a point at row {r}");
    }
    for t in few.chunks_exact(3) {
        let column = |p: u32| if p < first { p % 24 } else { 24 };
        let (least, most) = t.iter().fold((99, 0), |(a, b), &p| (a.min(column(p)), b.max(column(p))));
        assert!(most - least < 12, "a triangle from column {least} to {most} stretches the picture across the sleeve");
    }
}

/// WHAT IS DEAR STAYS LONGER: with the points of the elbow ten times as dear, more of them are left than before.
/// Seen red on 2027-01-02: with a dear point no dearer than another.
#[test]
fn points_told_dear_are_kept_longer() {
    let (points, of) = sleeve(56, 28);
    let elbow = |p: u32| (24..32).contains(&(p / 28));
    let left = |few: &[u32]| few.iter().filter(|p| elbow(**p)).collect::<std::collections::HashSet<_>>().len();
    let (plain, bent) = (thinned(&points, &of, 0.003, &|_| 1.0), thinned(&points, &of, 0.003, &|p| if elbow(p) { 10.0 } else { 1.0 }));
    assert!(left(&bent) > left(&plain) * 3 / 2, "{} points of the elbow are left, {} without", left(&bent), left(&plain));
}

/// The same list every time, and nothing of nothing.
/// Seen red on 2027-01-02: with the order of the edges changed between two calls.
#[test]
fn the_same_surface_gives_the_same_list() {
    let (points, of) = sleeve(40, 20);
    assert_eq!(thinned(&points, &of, 0.002, &|_| 1.0), thinned(&points, &of, 0.002, &|_| 1.0));
    assert!(thinned(&points, &[], 0.002, &|_| 1.0).is_empty());
}
