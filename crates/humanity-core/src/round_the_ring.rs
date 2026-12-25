//! COUNTING ROUND A RING: a ring ship's floor is written down flat, x along the ring and z round it, and z runs from Main
//! Street half way round each way, where the numbers start again (docs/design/ship-generator.md 11.3). Two people a step apart
//! over that line are a whole circumference apart in numbers. Whoever measures between two places aboard asks here. `round_m` is
//! how far it is right round the floor, metres (`ShipStructure::round_m`); None on a ship that is no ring.

use glam::Vec3;

/// From `b` to `a`, metres, the shorter way round.
pub fn apart(a: Vec3, b: Vec3, round_m: Option<f32>) -> Vec3 {
    let d = a - b;
    let short = round_m.filter(|r| *r > 0.0).map_or(d.z, |r| d.z - (d.z / r).round() * r);
    Vec3::new(d.x, d.y, short)
}

/// `p` counted the way round that is nearest to `to`.
pub fn counted_near(p: Vec3, to: Vec3, round_m: Option<f32>) -> Vec3 {
    round_m.filter(|r| *r > 0.0).map_or(p, |r| p + Vec3::Z * (((to.z - p.z) / r).round() * r))
}

/// `p`, and where it comes within `m` metres of the line half way round, `p` as it is counted on that line's other side too:
/// whoever looks for what is near looks from both.
pub fn counted_both_ways(p: Vec3, m: f32, round_m: Option<f32>) -> impl Iterator<Item = Vec3> {
    let other = round_m.filter(|r| *r > 0.0 && p.z.abs() + m > r / 2.0).map(|r| Vec3::new(p.x, p.y, p.z - r.copysign(p.z)));
    std::iter::once(p).chain(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half way round a ring its numbers start again: two people 2 m apart across that line are 2 m apart, each stands beside the
    /// other when counted from them, and either is looked for from both sides. Far from the line, and on a ship that is no
    /// ring, nothing changes.
    #[test]
    fn two_people_across_the_line_half_way_round_are_near_each_other() {
        let (round, x) = (14_364.0_f32, 5.0);
        let (a, b) = (Vec3::new(x, 1.7, round / 2.0 - 1.0), Vec3::new(x, 1.7, 1.0 - round / 2.0));
        assert!((apart(a, b, Some(round)) - Vec3::new(0.0, 0.0, -2.0)).length() < 0.01, "{}", apart(a, b, Some(round)));
        assert!(apart(a, b, None).length() > 14_000.0);
        for (p, to) in [(a, b), (b, a)] {
            let near = counted_near(p, to, Some(round));
            assert!(((near - to).length() - 2.0).abs() < 0.01, "{p} from {to}: {near}");
        }
        assert_eq!((counted_near(b, a, None), counted_near(Vec3::ZERO, Vec3::X, Some(round))), (b, Vec3::ZERO));
        let seen: Vec<Vec3> = counted_both_ways(a, 50.0, Some(round)).collect();
        assert!(seen.len() == 2 && (seen[1] - b).length() < 2.01, "{seen:?}");
        assert_eq!(counted_both_ways(Vec3::ZERO, 50.0, Some(round)).count(), 1);
        assert_eq!(counted_both_ways(a, 50.0, None).count(), 1);
    }
}
