//! WHERE THE BODY'S PAINTED CLOTHES MEET (2026-12-31; the operator's picture of December 30: shirt and trousers met in steps). A body
//! with nothing on is painted as if it wore a shirt and trousers, each face of MakeHuman's mesh in one colour, so the colours met along
//! whole faces, up and down by as much as 2.3 cm. Here an even line is laid through that edge, on the mesh as MakeHuman made it, and the
//! triangles are cut along it (`look.rs`, as the hairline is): every body's sliders then carry the line along.
//! Only where nothing worn covers any of that edge: a collar leaves the neck open to view, and what the line gave to the painted shirt
//! there stood over the real one in the shirt's colour.

use glam::{Vec2, Vec3};

/// The painted parts that meet round the body's middle, the upper one first (materials of `characters.ron`). Cuffs and ankles are even
/// as they are.
pub const MEET: [(&str, &str); 2] = [("skin", "shirt"), ("shirt", "trousers")];

/// How far round the body the edge is evened out, radians (a gauss curve's width), and how far from it anything changes its colour, metres.
const EVENED: f32 = 0.45;
const REACH_M: f32 = 0.035;

/// One edge between two painted parts, and the even line through it.
#[derive(Debug, Clone)]
pub struct Seam {
    /// The regions above and below it.
    pub above: usize,
    pub below: usize,
    middle: Vec2,
    /// The edge as made: its points, and which way round the body each lies.
    on: Vec<(Vec3, f32)>,
}

impl Seam {
    /// From the points both parts have, on the mesh as MakeHuman made it. None where they do not meet.
    pub fn new(above: usize, below: usize, on: impl IntoIterator<Item = Vec3>) -> Option<Self> {
        let on: Vec<Vec3> = on.into_iter().collect();
        if on.len() < 8 {
            return None;
        }
        let flat = |p: &Vec3| Vec2::new(p.x, p.z);
        let (low, high) = on.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(flat(p)), h.max(flat(p))));
        let middle = (low + high) * 0.5;
        Some(Self { above, below, middle, on: on.into_iter().map(|p| (p, turn(flat(&p) - middle))).collect() })
    }

    /// How far above the line a place of `region` lies, metres (below it: under 0). What is not near the edge stays on its own side: the
    /// shoulders are higher than the collar.
    pub fn over(&self, p: Vec3, region: usize) -> f32 {
        let a = turn(Vec2::new(p.x, p.z) - self.middle);
        let (mut sum, mut all) = (0.0, 0.0);
        for (q, t) in &self.on {
            let d = (t - a + 3.0 * std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI) - std::f32::consts::PI;
            let w = (-(d / EVENED).powi(2)).exp();
            sum += q.y * w;
            all += w;
        }
        let over = p.y - sum / all.max(1.0e-12);
        let side = self.side(region);
        if over * side > 0.0 || self.on.iter().any(|(q, _)| q.distance_squared(p) < REACH_M * REACH_M) {
            over
        } else {
            side * REACH_M
        }
    }

    /// Which side of the line a region's own is: 1 above, -1 below.
    pub fn side(&self, region: usize) -> f32 {
        if region == self.above {
            1.0
        } else {
            -1.0
        }
    }
}

/// Which way round the body's middle, radians.
fn turn(p: Vec2) -> f32 {
    p.x.atan2(p.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A waist 30 cm wide whose edge goes up and down by 2 cm from point to point, and is 3 cm higher at the back.
    fn waist() -> Vec<Vec3> {
        (0..44)
            .map(|k| {
                let a = k as f32 / 44.0 * 2.0 * std::f32::consts::PI;
                Vec3::new(0.15 * a.sin(), 1.0 - 0.015 * a.cos() + if k % 2 == 0 { 0.01 } else { -0.01 }, 0.1 * a.cos())
            })
            .collect()
    }

    /// AN EVEN LINE goes through a jagged edge (2 cm from point to point): within 2 mm of its middle all round, the slope to the back kept
    /// but for a twentieth, which is what evening over `EVENED` takes off it (1.55 mm at most, measured 2027-01-01).
    #[test]
    fn a_line_through_a_jagged_edge_is_even() {
        let seam = Seam::new(3, 7, waist()).unwrap();
        for k in 0..90 {
            let a = k as f32 * 4.0_f32.to_radians();
            let p = Vec3::new(0.15 * a.sin(), 1.0 - 0.015 * a.cos(), 0.1 * a.cos());
            assert!(seam.over(p, 3).abs() < 0.002, "{k}: {}", seam.over(p, 3));
        }
        assert!(Seam::new(3, 7, waist().into_iter().take(5)).is_none());
    }

    /// Only what is near the edge changes its side: a shoulder above the collar stays the shirt's.
    #[test]
    fn what_is_far_from_the_edge_keeps_its_side() {
        let seam = Seam::new(3, 7, waist()).unwrap();
        let (near, far) = (Vec3::new(0.15, 1.012, 0.0), Vec3::new(0.25, 1.10, 0.0));
        assert!(seam.over(near, 7) > 0.01 && seam.over(near, 3) > 0.01);
        assert!(seam.over(far, 7) == -REACH_M && seam.over(far, 3) > 0.09);
    }
}
