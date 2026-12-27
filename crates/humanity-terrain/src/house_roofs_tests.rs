//! Which roofs a row of houses gets: side by side, one where it hardly steps, and a house with a wing keeps its own.

use super::*;

/// The lines and cells of a row of houses along x, `steps` its fronts' and backs' places across it, each `wide` metres.
fn row(steps: &[(f32, f32)], wide: f32) -> (Vec<f32>, Vec<f32>, Vec<Vec<bool>>) {
    let xs: Vec<f32> = (0..=steps.len()).map(|i| i as f32 * wide).collect();
    let mut ys: Vec<f32> = steps.iter().flat_map(|s| [s.0, s.1]).collect();
    ys.sort_by(f32::total_cmp);
    ys.dedup();
    let cells = steps.iter().map(|s| ys.windows(2).map(|y| y[0] >= s.0 && y[1] <= s.1).collect()).collect();
    (xs, ys, cells)
}

/// The largest rectangles of such a row, as `Plan::rectangles` finds them: the one over all of it and each house's own.
fn largest(steps: &[(f32, f32)], wide: f32) -> Vec<(Vec2, Vec2)> {
    let (lo, hi) = steps.iter().fold((f32::MIN, f32::MAX), |s, t| (s.0.max(t.0), s.1.min(t.1)));
    let own = steps.iter().enumerate().map(|(i, s)| (Vec2::new(i as f32 * wide, s.0), Vec2::new((i + 1) as f32 * wide, s.1)));
    std::iter::once((Vec2::new(0.0, lo), Vec2::new(steps.len() as f32 * wide, hi))).chain(own).collect()
}

fn laid(steps: &[(f32, f32)]) -> Vec<Roofed> {
    let (xs, ys, cells) = row(steps, 7.0);
    roofs(largest(steps, 7.0), &xs, &ys, &cells)
}

#[test]
fn a_row_that_hardly_steps_has_one_roof() {
    let r = laid(&[(0.0, 10.0), (1.0, 11.0), (0.0, 10.0), (1.0, 11.0)]);
    assert_eq!(r, vec![Roofed { lo: Vec2::new(0.0, 0.0), hi: Vec2::new(28.0, 11.0), along_y: Some(false) }]);
}

#[test]
fn a_row_that_steps_far_has_a_roof_a_house_and_none_lie_in_each_other() {
    let r = laid(&[(0.0, 10.0), (3.0, 13.0), (0.0, 10.0), (3.0, 13.0)]);
    assert_eq!(r.len(), 4);
    for (a, b) in r.iter().zip(&r[1..]) {
        assert_eq!(a.hi.x, b.lo.x, "side by side");
        assert_eq!(a.along_y, Some(false));
    }
}

#[test]
fn a_house_with_a_wing_keeps_its_rectangles() {
    let rects = vec![(Vec2::ZERO, Vec2::new(14.0, 8.0)), (Vec2::ZERO, Vec2::new(6.0, 13.0))];
    let cells = vec![vec![true, true], vec![true, false]];
    let r = roofs(rects.clone(), &[0.0, 6.0, 14.0], &[0.0, 8.0, 13.0], &cells);
    assert_eq!(r.iter().map(|r| (r.lo, r.hi)).collect::<Vec<_>>(), rects);
    assert!(r.iter().all(|r| r.along_y.is_none()));
}

#[test]
fn a_wall_under_a_longer_roof_goes_up_to_it() {
    let r = laid(&[(0.0, 10.0), (1.0, 11.0), (0.0, 10.0), (1.0, 11.0)]);
    assert_eq!(over(&r, 0.5, Vec2::new(3.0, 0.0)), 0.0, "at the roof's edge");
    assert!((over(&r, 0.5, Vec2::new(9.0, 1.0)) - 0.5).abs() < 1e-5, "a metre in under it");
    assert_eq!(over(&r, 0.5, Vec2::new(9.0, 30.0)), 0.0, "beside it");
}
