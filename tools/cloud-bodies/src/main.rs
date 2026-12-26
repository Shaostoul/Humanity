//! Makes the bodies of the game's clouds: runs the moist air of a recipe (`air.rs`), takes the biggest cloud that came of it, and
//! writes how deep each place lies in it and how much water it holds as a picture the game reads (src/renderer/cloud_bodies.rs).
//!
//!   cargo run --release -- <recipe's name>... [threads=4] [coarse=2]     (recipes.txt; writes ../../data/clouds/bodies/<name>.png)
//!
//! coarse=2 is a draft: cells twice as big, half as many each way, a sixteenth of the time. Any number of a recipe can be said here too
//! (top=1100), and watch=13 tells from the thirteenth minute on where the air is fastest and what it is like there.
//!
//!   cargo run --release -- light <recipe's name>... [threads=4] [paths=96]     (reads <name>.png, writes <name>-light.png: src/light.rs)
//!
//! THE PICTURE: 512 by 512 points of 16 bits, 64 pieces of 64 by 64: the levels of the box, the lowest first, eight in a row. Red: its
//! water, in shares of the most the body holds. Green: how deep the place lies under the cloud's skin, in shares of the cloud's width;
//! the middle of the scale is the skin, full is one width inside, nothing one width outside. The box is ROOM times as wide and as high as
//! the cloud, the cloud's base UNDER of its height over the box's floor.
mod air;
mod light;
use air::Air;

/// LOCKSTEP with src/renderer/cloud_bodies.rs and assets/shaders/pbr/41-cloud-bodies.wgsl.
const CELLS: usize = 64;
const ROOM: f32 = 1.25;
const UNDER: f32 = 0.08;
/// Where a cloud begins: 0.05 g of water in a cubic metre.
const SKIN: f32 = 5.0e-5;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let said = |k: &str, usual: usize| args.iter().find_map(|a| a.strip_prefix(k)).map_or(usual, |v| v.parse().expect(k));
    let (threads, coarse) = (said("threads=", 4), said("coarse=", 1) as f32);
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let recipes = std::fs::read_to_string(here.join("recipes.txt")).expect("recipes.txt");
    let out = here.join("../../data/clouds/bodies");
    std::fs::create_dir_all(&out).expect("the folder of the bodies");
    let lit = args.first().is_some_and(|a| a == "light");
    for name in args.iter().skip(usize::from(lit)).filter(|a| !a.contains('=')) {
        let line = recipes.lines().find(|l| l.split_whitespace().next() == Some(name)).unwrap_or_else(|| panic!("no recipe {name}"));
        let words: Vec<&str> = line.split_whitespace().collect();
        let (aspect, minutes): (f32, f32) = (words[1].parse().expect("aspect"), words[2].parse().expect("minutes"));
        let get = |k: &str, usual: f32| {
            // A number said on the command line goes before the recipe's own.
            let own: f32 = args.iter().map(String::as_str).chain(words[3..].iter().copied()).find_map(|w| w.strip_prefix(k)?.strip_prefix('=')).map_or(usual, |v| v.parse().expect(k));
            match k {
                "n" | "nz" => own / coarse,
                "h" => own * coarse,
                _ => own,
            }
        };
        println!("{name}: {line}");
        if lit {
            let wide = get("light", 1000.0);
            light::follow(&out.join(format!("{name}.png")), &out.join(format!("{name}-light.png")), wide, wide * aspect, said("paths=", 96), threads);
            continue;
        }
        let cloud = Cloud::biggest(air::run(get("minutes", minutes), threads, get));
        cloud.write(aspect, &out.join(format!("{name}.png")));
    }
}

/// The biggest cloud of some air, moved to the middle of its box.
struct Cloud {
    air: Air,
    /// Its middle, cells; half the disc it covers from above, its lowest and its highest level, metres.
    middle: [f32; 2],
    half: f32,
    base: f32,
    top: f32,
}

impl Cloud {
    fn biggest(mut air: Air) -> Cloud {
        let (n, nz) = (air.n, air.nz);
        let at = |i: usize, j: usize, k: usize| i + n * (j + n * k);
        // The cells that hang together, each with its cloud's number.
        let mut whose = vec![0u32; air.water.len()];
        let (mut best, mut most, mut next) = (0u32, 0usize, 0u32);
        for start in 0..whose.len() {
            if whose[start] != 0 || air.water[start] <= SKIN {
                continue;
            }
            next += 1;
            whose[start] = next;
            let (mut todo, mut count) = (vec![start], 0);
            while let Some(c) = todo.pop() {
                count += 1;
                let (i, j, k) = (c % n, c / n % n, c / (n * n));
                let mut ask = |d: usize| {
                    if whose[d] == 0 && air.water[d] > SKIN {
                        whose[d] = next;
                        todo.push(d);
                    }
                };
                ask(at((i + 1) % n, j, k));
                ask(at((i + n - 1) % n, j, k));
                ask(at(i, (j + 1) % n, k));
                ask(at(i, (j + n - 1) % n, k));
                if k + 1 < nz {
                    ask(at(i, j, k + 1));
                }
                if k > 0 {
                    ask(at(i, j, k - 1));
                }
            }
            if count > most {
                (best, most) = (next, count);
            }
        }
        assert!(most > 100, "no cloud came of it: {most} cells");
        // The air goes round sideways, so its middle is that of angles; then the cloud is moved to the box's.
        let turn = std::f32::consts::TAU / n as f32;
        let mut sums = [0.0f64; 4];
        for c in (0..whose.len()).filter(|c| whose[*c] == best) {
            let (x, y) = ((c % n) as f32 * turn, (c / n % n) as f32 * turn);
            for (s, v) in sums.iter_mut().zip([x.sin(), x.cos(), y.sin(), y.cos()]) {
                *s += v as f64;
            }
        }
        let shift = |s: f64, c: f64| ((s.atan2(c) as f32 / turn).round() as i32 - n as i32 / 2).rem_euclid(n as i32) as usize;
        let (sx, sy) = (shift(sums[0], sums[1]), shift(sums[2], sums[3]));
        let mut water = vec![0.0f32; air.water.len()];
        let mut feet = Vec::new();
        let (mut low, mut high) = (nz, 0);
        for k in 0..nz {
            for j in 0..n {
                for i in 0..n {
                    let from = at((i + sx) % n, (j + sy) % n, k);
                    let own = whose[from] == best;
                    // The other clouds go; the damp air about this one stays, so its skin keeps its slope.
                    water[at(i, j, k)] = if own || whose[from] == 0 { air.water[from] } else { 0.0 };
                    if own {
                        feet.push([i as f32 + 0.5, j as f32 + 0.5]);
                        low = low.min(k);
                        high = high.max(k + 1);
                    }
                }
            }
        }
        air.water = water;
        // The smallest disc over it, near enough: its middle steps towards whatever lies farthest off.
        let mut middle = [n as f32 * 0.5; 2];
        let off = |m: [f32; 2], p: &[f32; 2]| (p[0] - m[0]).hypot(p[1] - m[1]);
        for step in 0..400 {
            let far = feet.iter().max_by(|a, b| off(middle, a).total_cmp(&off(middle, b))).expect("a cloud");
            let share = 0.3 / (1.0 + step as f32 * 0.2);
            middle = [middle[0] + (far[0] - middle[0]) * share, middle[1] + (far[1] - middle[1]) * share];
        }
        let half = feet.iter().map(|p| off(middle, p)).fold(0.0, f32::max) + 0.5;
        let h = air.h;
        println!("  {most} cells of {h} m, {:.0} m wide, {:.0} m high", 2.0 * half * h, (high - low) as f32 * h);
        Cloud { air, middle, half: half * h, base: low as f32 * h, top: high as f32 * h }
    }

    /// The picture, for a cloud `aspect` as high as it is wide: what it is in truth is stretched to that, so its depths are true for it.
    fn write(&self, aspect: f32, file: &std::path::Path) {
        let wide = 2.0 * self.half;
        let stretch = aspect * wide / (self.top - self.base);
        println!("  {:.2} as high as wide, drawn {stretch:.2} times as high", (self.top - self.base) / wide);
        let deep = self.depths(stretch);
        let most = self.air.water.iter().fold(0.0f32, |a, b| a.max(*b));
        let mut points = vec![0u16; 512 * 512 * 3];
        for c in 0..CELLS * CELLS * CELLS {
            let (i, j, k) = (c % CELLS, c / CELLS % CELLS, c / (CELLS * CELLS));
            let q = |v: usize| (v as f32 + 0.5) / CELLS as f32;
            let place = [
                self.middle[0] + (q(i) - 0.5) * ROOM * wide / self.air.h,
                self.middle[1] + (q(j) - 0.5) * ROOM * wide / self.air.h,
                (self.base + (q(k) * ROOM - UNDER) * (self.top - self.base)) / self.air.h,
            ];
            let o = 3 * ((j + CELLS * (k / 8)) * 512 + i + CELLS * (k % 8));
            points[o] = (look(&self.air, &self.air.water, place).max(0.0) / most * 65535.0) as u16;
            points[o + 1] = ((look(&self.air, &deep, place) / wide * 0.5 + 0.5).clamp(0.0, 1.0) * 65535.0) as u16;
        }
        let picture: image::ImageBuffer<image::Rgb<u16>, Vec<u16>> = image::ImageBuffer::from_raw(512, 512, points).expect("its size");
        picture.save(file).expect("the picture");
        println!("  written: {}", file.display());
    }

    /// How deep each cell's middle lies under the skin, metres, below 0 outside, with the levels `stretch` times as far apart: the
    /// front that goes out from the skin at one speed (fast sweeping, Zhao 2005).
    fn depths(&self, stretch: f32) -> Vec<f32> {
        let (n, nz, w) = (self.air.n, self.air.nz, &self.air.water);
        let step = [self.air.h, self.air.h, self.air.h * stretch];
        let jump = [1, n, n * n];
        let mut d = vec![f32::MAX; w.len()];
        let place = |c: usize| [c % n, c / n % n, c / (n * n)];
        let size = [n, n, nz];
        for c in 0..w.len() {
            // Beside the skin: how far along each axis the water crosses its edge.
            let mut near = 0.0f32;
            let p = place(c);
            for a in 0..3 {
                let mut way = f32::MAX;
                for up in [false, true] {
                    if if up { p[a] + 1 == size[a] } else { p[a] == 0 } {
                        continue;
                    }
                    let o = if up { c + jump[a] } else { c - jump[a] };
                    if (w[o] > SKIN) != (w[c] > SKIN) {
                        way = way.min(step[a] * ((SKIN - w[c]) / (w[o] - w[c])).clamp(0.02, 1.0));
                    }
                }
                if way < f32::MAX {
                    near += 1.0 / (way * way);
                }
            }
            if near > 0.0 {
                d[c] = 1.0 / near.sqrt();
            }
        }
        for sweep in 0..16 {
            for m in 0..w.len() {
                let mut p = place(m);
                for a in 0..3 {
                    if sweep >> a & 1 == 1 {
                        p[a] = size[a] - 1 - p[a];
                    }
                }
                let c = p[0] + n * (p[1] + n * p[2]);
                let mut from: Vec<(f32, f32)> = Vec::with_capacity(3);
                for a in 0..3 {
                    let low = if p[a] > 0 { d[c - jump[a]] } else { f32::MAX };
                    let high = if p[a] + 1 < size[a] { d[c + jump[a]] } else { f32::MAX };
                    if low.min(high) < f32::MAX {
                        from.push((low.min(high), step[a]));
                    }
                }
                from.sort_by(|a, b| a.0.total_cmp(&b.0));
                // The way in from the nearest side alone, then with the second, then the third.
                let mut x = f32::MAX;
                let (mut a, mut b, mut e) = (0.0f32, 0.0f32, -1.0f32);
                for &(v, s) in &from {
                    if x <= v {
                        break;
                    }
                    let k = 1.0 / (s * s);
                    (a, b, e) = (a + k, b + v * k, e + v * v * k);
                    x = (b + (b * b - a * e).max(0.0).sqrt()) / a;
                }
                if x < d[c] {
                    d[c] = x;
                }
            }
        }
        for (d, w) in d.iter_mut().zip(w) {
            if *w <= SKIN {
                *d = -*d;
            }
        }
        d
    }
}

/// What `v` is at a place in cells, between the eight cells round it.
fn look(air: &Air, v: &[f32], p: [f32; 3]) -> f32 {
    let size = [air.n, air.n, air.nz];
    let (mut i, mut t) = ([0usize; 3], [0.0f32; 3]);
    for a in 0..3 {
        let q = (p[a] - 0.5).clamp(0.0, size[a] as f32 - 1.001);
        (i[a], t[a]) = (q as usize, q.fract());
    }
    let mut sum = 0.0;
    for c in 0..8 {
        let (x, y, z) = (c & 1, c >> 1 & 1, c >> 2 & 1);
        let share = |a: usize, on: usize| if on == 1 { t[a] } else { 1.0 - t[a] };
        sum += share(0, x) * share(1, y) * share(2, z) * v[i[0] + x + air.n * (i[1] + y + air.n * (i[2] + z))];
    }
    sum
}
