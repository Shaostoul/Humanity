//! WHAT A CAMPFIRE IS BUILT OF (2026-12-26): a ring of stones, and logs leaning together over a bed of ash. Until then a built one was drawn as
//! one grey box. Its flames are an effect of their own (data/effects/campfire.ron). In metres, standing on its foot, in the 1 x 0.6 x 1 m that its
//! blueprint has (data/blueprints/basic.ron).

use humanity_core::vertex::Vertex;
use glam::Vec3;

type Shape = (Vec<Vertex>, Vec<u32>);

/// The stones' ring, from the middle to the middle of a stone.
const RING_M: f32 = 0.395;
const STONES: usize = 13;
const LOGS: usize = 5;

/// A number between 0 and 1 that is always the same for `a` and `b`.
fn dice(a: usize, b: usize) -> f32 {
    let mut x = (a as u32).wrapping_mul(747_796_405).wrapping_add((b as u32).wrapping_mul(2_891_336_453)).wrapping_add(1_013_904_223);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

/// A closed skin of `round` by `up` steps: `at` tells where each of its corners is. The first step along closes on itself; its two ends are points.
fn skin(out: &mut Shape, round: usize, up: usize, at: &dyn Fn(f32, f32) -> Vec3) {
    let first = out.0.len() as u32;
    let corner = |i: usize, j: usize| at((i % round) as f32 / round as f32, j as f32 / up as f32);
    for j in 0..=up {
        for i in 0..=round {
            // Its way out, from the corners beside it.
            let along = corner(i + 1, j) - corner(i + round - 1, j);
            let over = corner(i, (j + 1).min(up)) - corner(i, j.saturating_sub(1));
            let end = if j == 0 { corner(0, 0) - corner(0, 1) } else { corner(0, up) - corner(0, up - 1) };
            let normal = if j == 0 || j == up { end.normalize_or(Vec3::Y) } else { over.cross(along).normalize_or(Vec3::Y) };
            out.0.push(Vertex { position: corner(i, j).to_array(), normal: normal.to_array(), uv: [i as f32 / round as f32, j as f32 / up as f32] });
        }
    }
    let row = round as u32 + 1;
    for j in 0..up as u32 {
        for i in 0..round as u32 {
            let a = first + j * row + i;
            let (b, c, d) = (a + 1, a + row, a + row + 1);
            if j > 0 {
                out.1.extend([a, c, b]);
            }
            if j + 1 < up as u32 {
                out.1.extend([b, c, d]);
            }
        }
    }
}

/// Its stones: no two alike, worn round, each sunk a little into the ground.
pub fn stones() -> Shape {
    let mut out = Shape::default();
    for k in 0..STONES {
        let turn = (k as f32 + 0.3 * (dice(k, 1) - 0.5)) / STONES as f32 * std::f32::consts::TAU;
        let size = Vec3::new(0.092 + 0.018 * dice(k, 2), 0.068 + 0.03 * dice(k, 3), 0.078 + 0.02 * dice(k, 4));
        let middle = Vec3::new(turn.cos() * RING_M, size.y * 0.72, turn.sin() * RING_M);
        // Its long side lies along the ring.
        let (out_way, along) = (Vec3::new(turn.cos(), 0.0, turn.sin()), Vec3::new(-turn.sin(), 0.0, turn.cos()));
        let bumps = [0, 1, 2].map(|n| Vec3::new(dice(k, 10 + n) - 0.5, dice(k, 20 + n) - 0.5, dice(k, 30 + n) - 0.5).normalize_or(Vec3::X));
        skin(&mut out, 14, 9, &|u, v| {
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            let (high, wide) = (-(v * std::f32::consts::PI).cos(), (v * std::f32::consts::PI).sin());
            let way = Vec3::new(c * wide, high, s * wide);
            // Three flat places worn into it, and a slight wave.
            let worn: f32 = bumps.iter().map(|b| (way.dot(*b) - 0.62).max(0.0) * 0.55).sum();
            let r = 1.0 - worn + 0.03 * (way.x * 7.0 + way.z * 5.0 + k as f32).sin();
            middle + (along * way.x * size.x + Vec3::Y * way.y * size.y + out_way * way.z * size.z) * r
        });
    }
    out
}

/// Its logs, leaning on each other, and the ash they stand in.
pub fn logs() -> Shape {
    let mut out = Shape::default();
    for k in 0..LOGS {
        let turn = (k as f32 + 0.35 * (dice(k, 5) - 0.5)) / LOGS as f32 * std::f32::consts::TAU + 0.5;
        let foot = Vec3::new(turn.cos() * 0.27, 0.02, turn.sin() * 0.27);
        // Past the middle, so that each rests on the others.
        let head = Vec3::new(-turn.cos() * 0.055, 0.37 + 0.07 * dice(k, 6), -turn.sin() * 0.055) + Vec3::new(-turn.sin(), 0.0, turn.cos()) * 0.04;
        let way = (head - foot).normalize();
        let (x, z) = way.any_orthonormal_pair();
        let r = 0.037 + 0.012 * dice(k, 7);
        skin(&mut out, 12, 12, &|u, v| {
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            // Flat ends, a hand's breadth of taper, and bark that is not smooth.
            let along = ((v - 1.0 / 12.0) / (10.0 / 12.0)).clamp(0.0, 1.0);
            let bark = 1.0 + 0.07 * (u * std::f32::consts::TAU * 4.0 + k as f32).sin() + 0.05 * (along * 17.0 + u * 9.0 * std::f32::consts::TAU.recip() + k as f32).sin();
            let round = if v <= 0.0 || v >= 1.0 { 0.0 } else { r * (1.0 - 0.18 * along) * bark };
            foot + (head - foot) * along + (x * c + z * s) * round
        });
    }
    // The ash: a low heap, higher in the middle.
    skin(&mut out, 24, 6, &|u, v| {
        let (s, c) = (u * std::f32::consts::TAU).sin_cos();
        if v <= 0.0 {
            return Vec3::ZERO;
        }
        let far = 1.0 - (v - 1.0 / 6.0) / (5.0 / 6.0);
        let high = 0.045 * (1.0 - far * far) + 0.006 * (c * 9.0 * far + 1.0).sin() * (s * 7.0 * far).cos() * (1.0 - far);
        Vec3::new(c * far * 0.35, high.max(0.0), s * far * 0.35)
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A CAMPFIRE IS STONES ROUND LOGS: all of it lies in the room its blueprint gives it, stands on the ground, and shows its skin's outside; the
    /// stones leave the middle free for the fire, and the logs are higher than the stones.
    /// Seen red 2026-12-26 with the ring of stones 33 cm from the middle and not 39.5: "a stone comes to 0.23550425 m from the middle".
    #[test]
    fn a_campfire_is_stones_round_logs() {
        for (name, (corners, faces)) in [("stones", stones()), ("logs", logs())] {
            assert!(faces.iter().all(|i| (*i as usize) < corners.len()), "{name}");
            for c in &corners {
                let p = Vec3::from(c.position);
                assert!(p.x.abs() <= 0.5 && p.z.abs() <= 0.5 && (-0.05..=0.6).contains(&p.y), "{name}: {p} is outside its blueprint");
                assert!((Vec3::from(c.normal).length() - 1.0).abs() < 1e-3, "{name}: {:?}", c.normal);
            }
            let mut wrong = 0;
            for f in faces.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(corners[f[k] as usize].position));
                let face = (b - a).cross(c - a);
                let out = Vec3::from(corners[f[0] as usize].normal) + Vec3::from(corners[f[1] as usize].normal) + Vec3::from(corners[f[2] as usize].normal);
                wrong += usize::from(face.length() > 1e-7 && face.dot(out) < 0.0);
            }
            assert!(wrong * 50 < faces.len() / 3, "{name}: {wrong} of {} faces show their inside", faces.len() / 3);
        }
        let near = stones().0.iter().map(|c| Vec3::from(c.position).with_y(0.0).length()).fold(9.0, f32::min);
        assert!(near > 0.28, "a stone comes to {near} m from the middle");
        let high = |s: Shape| s.0.iter().map(|c| c.position[1]).fold(0.0, f32::max);
        assert!(high(logs()) > high(stones()) + 0.1);
    }
}
