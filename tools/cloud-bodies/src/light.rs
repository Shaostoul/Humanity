//! How sunlight gets about inside a body, worked out ahead for every way the Sun can stand, so the game only looks it up.
//!
//! In a cloud light bounces from drop to drop, hundreds of times, and hardly any is lost: that is why a thick cloud is white where the
//! Sun is and grey, not black, where it is not. For each place in a body this follows light backwards from there, bounce by
//! bounce, and asks at every bounce how much sunlight gets straight there from each of 26 sides. Nine numbers a place
//! (spherical harmonics: the smooth shapes a light from all round can be written in) then say what comes there with the Sun anywhere.
//!
//! WHAT THE NINE HOLD: the light that has bounced once or more in the thinned cloud and comes to the place, over the Sun's own on a
//! face turned to it, for each way of the Sun. Drops throw light on mostly forward (0.85 on average), and light that keeps its way
//! might as well not have met a drop, so the many bounces go through a cloud of a seventh the thickness that throws light evenly (the
//! similarity rule, van de Hulst 1980). The first bounce, and the bright rim with the Sun behind, are the game's own to add.
//!
//! THE CHECK is exact. With light of one strength from every side there is that strength everywhere inside: no light is lost, so none
//! can be missing. So the mean over all ways of the Sun is known at every place without following anything, and the dice only say how
//! it leans. `follow` prints how far off the dice were before they are put right by it.
use crate::{CELLS, ROOM};

/// Cells of light a side: light in a cloud is smooth, so half as many as the body has.
const LIGHT: usize = 32;
/// What a full cloud takes from a ray, a metre, and what of it holds the least water: the game's `ext_km` and CLOUD_V2_BASE_FRAC.
const SIGMA: f32 = 0.045;
const LEAST: f32 = 0.30;
const EDGE_M: f32 = 12.0;
/// What of the thickness the many bounces go through: 1 less the mean cosine of a drop's throw.
const THIN: f32 = 0.15;
/// The nine are kept from this much below 0 to this much above.
const MOST: f32 = 1.0;

/// A body as the game reads it: how deep and how wet each cell of its box, and the box in metres.
struct Body {
    deep: Vec<f32>,
    water: Vec<f32>,
    side: [f32; 3],
}

impl Body {
    fn read(file: &std::path::Path, wide: f32, high: f32) -> Body {
        let picture = image::open(file).unwrap_or_else(|e| panic!("{}: {e}", file.display())).into_rgb16();
        let mut b = Body { deep: vec![0.0; CELLS.pow(3)], water: vec![0.0; CELLS.pow(3)], side: [wide * ROOM, wide * ROOM, high * ROOM] };
        for c in 0..CELLS.pow(3) {
            let (i, j, k) = (c % CELLS, c / CELLS % CELLS, c / (CELLS * CELLS));
            let p = picture.get_pixel((i + CELLS * (k % 8)) as u32, (j + CELLS * (k / 8)) as u32).0;
            b.water[c] = p[0] as f32 / 65535.0;
            b.deep[c] = (p[1] as f32 / 65535.0 * 2.0 - 1.0) * wide;
        }
        b
    }

    /// What a metre of the thinned cloud takes from a ray at `p`, the box from 0 to 1 each way.
    fn takes(&self, p: [f32; 3]) -> f32 {
        let deep = between(&self.deep, p);
        if deep <= 0.0 {
            return 0.0;
        }
        SIGMA * THIN * (deep / EDGE_M).min(1.0) * (LEAST + (1.0 - LEAST) * between(&self.water, p))
    }

    fn inside(p: [f32; 3]) -> bool {
        p.iter().all(|v| (0.0..=1.0).contains(v))
    }

    fn on(&self, p: [f32; 3], way: [f32; 3], metres: f32) -> [f32; 3] {
        [0, 1, 2].map(|a| p[a] + way[a] * metres / self.side[a])
    }
}

/// What `v`, one number a cell of the body's box, is at `p`.
fn between(v: &[f32], p: [f32; 3]) -> f32 {
    let (mut i, mut t) = ([0usize; 3], [0.0f32; 3]);
    for a in 0..3 {
        let q = (p[a] * CELLS as f32 - 0.5).clamp(0.0, CELLS as f32 - 1.001);
        (i[a], t[a]) = (q as usize, q.fract());
    }
    let at = |x: usize, y: usize, z: usize| v[i[0] + x + CELLS * (i[1] + y + CELLS * (i[2] + z))];
    let row = |y: usize, z: usize| at(0, y, z) + (at(1, y, z) - at(0, y, z)) * t[0];
    let level = |z: usize| row(0, z) + (row(1, z) - row(0, z)) * t[1];
    level(0) + (level(1) - level(0)) * t[2]
}

/// The nine smooth shapes, for a way with z up.
fn shapes(v: [f32; 3]) -> [f32; 9] {
    let [x, y, z] = v;
    [
        0.282095,
        0.488603 * y,
        0.488603 * z,
        0.488603 * x,
        1.092548 * x * y,
        1.092548 * y * z,
        0.315392 * (3.0 * z * z - 1.0),
        1.092548 * x * z,
        0.546274 * (x * x - y * y),
    ]
}

/// The 26 ways from a cube's middle to its faces, edges and corners, each with its share of all ways: the shares that add up every
/// polynomial up to the seventh degree exactly (Lebedev 1976).
fn ways() -> Vec<([f32; 3], f32)> {
    let mut out = Vec::new();
    for x in -1..=1i32 {
        for y in -1..=1i32 {
            for z in -1..=1i32 {
                let n = x * x + y * y + z * z;
                let share = [0.0, 1.0 / 21.0, 4.0 / 105.0, 9.0 / 280.0][n as usize];
                if n > 0 {
                    out.push(([x, y, z].map(|v| v as f32 / (n as f32).sqrt()), share));
                }
            }
        }
    }
    out
}

fn dice(r: &mut u32) -> f32 {
    *r ^= *r << 13;
    *r ^= *r >> 17;
    *r ^= *r << 5;
    (*r >> 8) as f32 / 16777216.0
}

/// Work out the light in the body of `file`, `wide` metres across and `high` high, and write it beside it: LIGHT levels, the lowest
/// first, eight in a row, three pictures under each other with three of the nine each, 16 bits, the middle of the scale 0.
pub fn follow(file: &std::path::Path, out: &std::path::Path, wide: f32, high: f32, paths: usize, threads: usize) {
    let body = Body::read(file, wide, high);
    let ways = ways();
    let step = body.side.iter().fold(f32::MAX, |a, b| a.min(*b)) / CELLS as f32;
    // How thick the thinned cloud is from each cell of the body straight out, for each way.
    let mut out_of = vec![0.0f32; ways.len() * CELLS.pow(3)];
    each(&mut out_of, CELLS * CELLS, threads, |row, cells| {
        let (way, k) = (ways[row / CELLS].0, row % CELLS);
        for (c, thick) in cells.iter_mut().enumerate() {
            let mut p = [c % CELLS, c / CELLS, k].map(|v| (v as f32 + 0.5) / CELLS as f32);
            loop {
                p = body.on(p, way, step * 0.5);
                if !Body::inside(p) {
                    break;
                }
                *thick += body.takes(p) * step;
                p = body.on(p, way, step * 0.5);
            }
        }
    });
    let straight = |w: usize, p: [f32; 3]| (-between(&out_of[w * CELLS.pow(3)..(w + 1) * CELLS.pow(3)], p)).exp();
    let shaped: Vec<[f32; 9]> = ways.iter().map(|w| shapes(w.0)).collect();
    let cap = SIGMA * THIN;
    let mut nine = vec![0.0f32; 9 * LIGHT.pow(3)];
    let off = std::sync::Mutex::new((0.0f64, 0usize));
    each(&mut nine, 9 * LIGHT, threads, |row, cells| {
        let mut r = (row as u32 + 77).wrapping_mul(2654435761) | 1;
        for (i, nine) in cells.chunks_mut(9).enumerate() {
            let from = [i, row % LIGHT, row / LIGHT].map(|v| (v as f32 + 0.5) / LIGHT as f32);
            // Far from the cloud no place is ever asked for.
            if between(&body.deep, from) < -0.15 * wide {
                continue;
            }
            let mut got = vec![0.0f32; ways.len()];
            for _ in 0..paths {
                let mut p = from;
                'bounce: loop {
                    let (z, a) = (1.0 - 2.0 * dice(&mut r), dice(&mut r) * std::f32::consts::TAU);
                    let flat = (1.0 - z * z).sqrt();
                    let way = [flat * a.cos(), flat * a.sin(), z];
                    // On to the next drop: as if the cloud were full everywhere, and then as often as it is.
                    loop {
                        p = body.on(p, way, -(1.0 - dice(&mut r)).ln() / cap);
                        if !Body::inside(p) {
                            break 'bounce;
                        }
                        if dice(&mut r) * cap < body.takes(p) {
                            break;
                        }
                    }
                    for (w, g) in got.iter_mut().enumerate() {
                        *g += straight(w, p) / paths as f32;
                    }
                }
            }
            // Of light from every side alike, all that did not come straight came by a bounce.
            let came: f32 = got.iter().zip(&ways).map(|(g, w)| g * w.1).sum();
            let due: f32 = 1.0 - ways.iter().enumerate().map(|(w, s)| straight(w, from) * s.1).sum::<f32>();
            if due > 0.05 {
                let mut off = off.lock().expect("the sum");
                *off = (off.0 + ((came / due - 1.0).abs()) as f64, off.1 + 1);
            }
            let put_right = if came > 1.0e-6 { due / came } else { 0.0 };
            // One bounce sends light evenly, a share of 1 / 4 pi each way; the shares of the ways are of the whole round, 4 pi.
            for ((g, way), s) in got.iter().zip(&ways).zip(&shaped) {
                for (n, s) in nine.iter_mut().zip(s) {
                    *n += g * put_right * way.1 * s;
                }
            }
        }
    });
    let (sum, places) = *off.lock().expect("the sum");
    let top = nine.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    println!("  {}: light at {places} places, the dice {:.1}% off before they were put right, the largest number {top:.3}", file.display(), 100.0 * sum / places.max(1) as f64);
    assert!(top < MOST, "a number past the scale: {top}");
    let (across, down) = (LIGHT * 8, LIGHT * LIGHT / 8);
    let mut points = vec![0u16; across * down * 3 * 3];
    for (c, nine) in nine.chunks(9).enumerate() {
        let (i, j, k) = (c % LIGHT, c / LIGHT % LIGHT, c / (LIGHT * LIGHT));
        for (n, v) in nine.iter().enumerate() {
            let o = 3 * ((j + LIGHT * (k / 8) + down * (n / 3)) * across + i + LIGHT * (k % 8)) + n % 3;
            points[o] = ((v / MOST * 0.5 + 0.5) * 65535.0).round() as u16;
        }
    }
    let picture: image::ImageBuffer<image::Rgb<u16>, Vec<u16>> = image::ImageBuffer::from_raw(across as u32, 3 * down as u32, points).expect("its size");
    picture.save(out).expect("the picture");
}

/// `f` on every row of `v`, `long` numbers each, the rows shared out among the threads.
fn each(v: &mut [f32], long: usize, threads: usize, f: impl Fn(usize, &mut [f32]) + Sync) {
    let rows = std::sync::Mutex::new(v.chunks_mut(long).enumerate());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let Some((n, row)) = rows.lock().expect("the rows").next() else { break };
                f(n, row);
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 26 ways' shares add up to all of it, and the nine shapes are each of their own size and stand square to each other: what a light
    /// that is one of them comes back as.
    #[test]
    fn the_ways_add_up_the_shapes() {
        let ways = ways();
        for a in 0..9 {
            for b in 0..9 {
                let sum: f32 = ways.iter().map(|(v, s)| shapes(*v)[a] * shapes(*v)[b] * s).sum::<f32>() * 4.0 * std::f32::consts::PI;
                assert!((sum - f32::from(a == b)).abs() < 1.0e-4, "{a} with {b}: {sum}");
            }
        }
    }
}
