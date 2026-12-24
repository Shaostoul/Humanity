//! Numbers that look like chance and are the same every time, in space: what the patterns of a skin are made of.

use glam::{IVec3, Vec3};

/// A number from 0 to 1 for a corner of space.
fn hash(c: IVec3) -> u32 {
    let mut h = c.x.wrapping_mul(73_856_093) as u32 ^ c.y.wrapping_mul(19_349_663) as u32 ^ c.z.wrapping_mul(83_492_791) as u32;
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn share(h: u32) -> f32 {
    (h >> 8) as f32 / (1_u32 << 24) as f32
}

/// From -1 to 1, smooth, a hill or a hollow to every 1 of `p`.
pub fn noise(p: Vec3) -> f32 {
    let (c, f) = (p.floor(), p - p.floor());
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let c = c.as_ivec3();
    let at = |x: i32, y: i32, z: i32| share(hash(c + IVec3::new(x, y, z)));
    let along = |y: i32, z: i32| at(0, y, z) + (at(1, y, z) - at(0, y, z)) * u.x;
    let across = |z: i32| along(0, z) + (along(1, z) - along(0, z)) * u.y;
    (across(0) + (across(1) - across(0)) * u.z) * 2.0 - 1.0
}

/// Noise with finer noise on it, `n` times, from -1 to 1.
pub fn rough(p: Vec3, n: u32) -> f32 {
    layered(p, n, noise)
}

/// The same with sharp ridges where it passes through the middle: 1 on a ridge.
pub fn ridges(p: Vec3, n: u32) -> f32 {
    layered(p, n, |p| 1.0 - noise(p).abs() * 2.0)
}

fn layered(mut p: Vec3, n: u32, of: impl Fn(Vec3) -> f32) -> f32 {
    let (mut much, mut sum, mut all) = (1.0, 0.0, 0.0);
    for _ in 0..n {
        sum += much * of(p);
        all += much;
        p = p * 2.03 + 17.1;
        much *= 0.5;
    }
    sum / all
}

/// Space cut into cells of about 1, each round a point of its own: how much further the next cell's point is than this one's
/// (0 on the line between two), and a number of this cell's own, from 0 to 1.
pub fn cells(p: Vec3) -> (f32, f32) {
    let c = p.floor().as_ivec3();
    let (mut near, mut next, mut own) = (f32::MAX, f32::MAX, 0);
    for z in -1..=1 {
        for y in -1..=1 {
            for x in -1..=1 {
                let c = c + IVec3::new(x, y, z);
                let h = hash(c);
                let off = Vec3::new((h & 0x3ff) as f32, (h >> 10 & 0x3ff) as f32, (h >> 20 & 0x3ff) as f32) / 1023.0;
                let d = (c.as_vec3() + 0.1 + off * 0.8).distance_squared(p);
                if d < near {
                    (next, near, own) = (near, d, h);
                } else if d < next {
                    next = d;
                }
            }
        }
    }
    (next.sqrt() - near.sqrt(), share(own.wrapping_mul(0x9e37_79b9)))
}

/// 0 up to `from`, 1 from `to` on, smooth between. `from` may be the larger.
pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Numbers from 0 to 1, one after another.
#[derive(Debug, Clone)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed)
    }

    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut h = self.0;
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((h ^ (h >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    }

    /// From -0.5 to 0.5.
    pub fn either(&mut self) -> f32 {
        self.roll() - 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NOISE IS NOISE: it keeps between its ends, uses most of the way between them, and has no jumps.
    #[test]
    fn noise_is_smooth_and_uses_its_range() {
        let mut dice = Dice::new(7);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for _ in 0..4000 {
            let p = Vec3::new(dice.either(), dice.either(), dice.either()) * 60.0;
            let n = noise(p);
            (lo, hi) = (lo.min(n), hi.max(n));
            assert!((noise(p + Vec3::splat(1e-3)) - n).abs() < 0.02, "a jump at {p}");
            let (line, own) = cells(p);
            assert!(line >= 0.0 && line < 2.0 && (0.0..1.0).contains(&own));
        }
        assert!(lo >= -1.0 && lo < -0.6 && hi <= 1.0 && hi > 0.6, "{lo} to {hi}");
    }
}
