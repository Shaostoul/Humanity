//! CLOTH FALLS FROM A LARGE CHEST (2026-12-31; the operator, of a T-shirt over one: "There's a weird deformation"): a garment's points
//! are sewn to the skin's, so a slider that makes a chest larger drew the shirt in under it, into the fold, like paint. A shirt has
//! one length of cloth there: it hangs from where the chest stands out furthest and comes back to the body lower down, and across it
//! spans from side to side. So the front of the cloth is taken as a height over the plane behind it, and from every place it may run
//! back no faster than so many metres a metre, downward and to the sides (`falls` in data/characters/cuts.ron). Only what a slider
//! adds counts: on the body as made the cloth lies as it was sewn.

use glam::Vec3;

/// How fine the heights are taken, and how many of them across, metres.
const CELL_M: f32 = 0.01;
const ACROSS: usize = 61;

/// The cloth's front as heights (z) over x and y, and how high it hangs there.
struct Front {
    low: f32,
    rows: usize,
    hangs: Vec<f32>,
}

impl Front {
    fn of(at: &[Vec3], tris: &[[u32; 3]], rate: f32) -> Option<Self> {
        let (low, high) = tris.iter().flatten().map(|&k| at[k as usize].y).fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
        let rows = ((high - low) / CELL_M).ceil() as usize + 2;
        if !(high > low) || rows > 400 {
            return None;
        }
        let mut hangs = vec![f32::MIN; ACROSS * rows];
        let cell = |p: Vec3| (p.x / CELL_M + (ACROSS / 2) as f32, (p.y - low) / CELL_M);
        for t in tris {
            let c = t.map(|k| at[k as usize]);
            if (c[1] - c[0]).cross(c[2] - c[0]).z <= 0.0 {
                continue;
            }
            let s = c.map(cell);
            let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
            if area < 1e-6 {
                continue;
            }
            let span = |v: [f32; 3], most: usize| (v[0].min(v[1]).min(v[2]).floor().max(0.0) as usize, (v[0].max(v[1]).max(v[2]).ceil().max(0.0) as usize).min(most - 1));
            let ((x0, x1), (y0, y1)) = (span(s.map(|p| p.0), ACROSS), span(s.map(|p| p.1), rows));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (px, py) = (x as f32 - s[0].0, y as f32 - s[0].1);
                    let u = (px * (s[2].1 - s[0].1) - py * (s[2].0 - s[0].0)) / area;
                    let v = ((s[1].0 - s[0].0) * py - (s[1].1 - s[0].1) * px) / area;
                    if u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001 {
                        let h = &mut hangs[y * ACROSS + x];
                        *h = h.max(c[0].z + (c[1].z - c[0].z) * u + (c[2].z - c[0].z) * v);
                    }
                }
            }
        }
        // Down from every place, and to the sides along each row.
        let (step, slant) = (rate * CELL_M, rate * CELL_M * std::f32::consts::SQRT_2);
        for y in (0..rows).rev() {
            for x in 0..ACROSS {
                if y + 1 < rows {
                    let above = &hangs[(y + 1) * ACROSS..(y + 2) * ACROSS];
                    let from = (above[x] - step).max(above[x.saturating_sub(1)] - slant).max(above[(x + 1).min(ACROSS - 1)] - slant);
                    hangs[y * ACROSS + x] = hangs[y * ACROSS + x].max(from);
                }
            }
            let row = &mut hangs[y * ACROSS..(y + 1) * ACROSS];
            for x in 1..ACROSS {
                row[x] = row[x].max(row[x - 1] - step);
                let back = ACROSS - 1 - x;
                row[back] = row[back].max(row[back + 1] - step);
            }
        }
        Some(Self { low, rows, hangs })
    }

    /// How far in front of `p` the cloth hangs there, metres (0 where it lies on it).
    fn before(&self, p: Vec3) -> f32 {
        let (x, y) = ((p.x / CELL_M + (ACROSS / 2) as f32).clamp(0.0, ACROSS as f32 - 1.001), ((p.y - self.low) / CELL_M).clamp(0.0, self.rows as f32 - 1.001));
        let (i, j, f, g) = (x as usize, y as usize, x.fract(), y.fract());
        let at = |i: usize, j: usize| self.hangs[j * ACROSS + i].max(p.z);
        ((at(i, j) * (1.0 - f) + at(i + 1, j) * f) * (1.0 - g) + (at(i, j + 1) * (1.0 - f) + at(i + 1, j + 1) * f) * g - p.z).max(0.0)
    }
}

/// Let a garment's front fall from what stands out above it: `points` on the body as it is, `sewn` on the body as made, `tris` its cloth,
/// `share` how much of each point is the trunk's and not an arm's, `rate` how fast it runs back, metres a metre.
pub fn fall(points: &mut [Vec3], sewn: &[Vec3], tris: &[[u32; 3]], share: &[f32], rate: f32) {
    let Some((now, made)) = Front::of(points, tris, rate).zip(Front::of(sewn, tris, rate)) else { return };
    let mut faces = vec![Vec3::ZERO; points.len()];
    for t in tris {
        let [a, b, c] = t.map(|k| points[k as usize]);
        t.iter().for_each(|&k| faces[k as usize] += (b - a).cross(c - a));
    }
    // (What is none of this cloth, an outfit's trousers under its shirt, stays where it is.)
    for (v, p) in points.iter_mut().enumerate().filter(|(v, _)| faces[*v] != Vec3::ZERO) {
        // (The back of a shirt and its inner sides face the other way.)
        let front = (faces[v].normalize_or_zero().z * 2.0 + 0.5).clamp(0.0, 1.0) * share[v];
        if front > 0.0 {
            p.z += (now.before(*p) - made.before(sewn[v])).max(0.0) * front;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of cloth 50 cm by 60, 1 cm between its points, facing forward; `out` how far forward it lies at a place.
    fn sheet(out: impl Fn(f32, f32) -> f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let at = (0..61 * 51).map(|i| ((i % 51) as f32 * 0.01 - 0.25, (i / 51) as f32 * 0.01 + 0.8)).map(|(x, y)| Vec3::new(x, y, out(x, y))).collect();
        let tris = (0..60u32).flat_map(|r| (0..50u32).flat_map(move |c| { let k = r * 51 + c; [[k, k + 1, k + 52], [k, k + 52, k + 51]] })).collect();
        (at, tris)
    }

    /// UNDER TWO ROUND SHAPES IT HANGS, and between them it spans: nowhere does it run back faster than it may, nowhere does it go into
    /// them, above them it lies as it did; on the body as made not a point moves, nor does the back of the shirt.
    #[test]
    fn a_shirt_hangs_from_what_stands_out() {
        let body = |_: f32, y: f32| 0.02 * (y * 9.0).sin();
        let chest = |x: f32, y: f32| body(x, y) + [-0.09, 0.09].map(|m: f32| (0.11f32.powi(2) - (x - m).powi(2) - (y - 1.1).powi(2)).max(0.0).sqrt()).into_iter().fold(0.0, f32::max);
        let ((sewn, tris), (now, _)) = (sheet(body), sheet(chest));
        let share = vec![1.0; sewn.len()];
        let mut still = sewn.clone();
        fall(&mut still, &sewn, &tris, &share, 0.8);
        assert_eq!(still, sewn);
        let mut hung = now.clone();
        fall(&mut hung, &sewn, &tris, &share, 0.8);
        let at = |p: &[Vec3], x: f32, y: f32| p[((y - 0.8) * 100.0).round() as usize * 51 + ((x + 0.25) * 100.0).round() as usize].z;
        let steepest = |p: &[Vec3]| (80..109).map(|k| k as f32 * 0.01).map(|y| (at(p, 0.09, y + 0.01) - at(p, 0.09, y)) / 0.01).fold(0.0, f32::max);
        eprintln!("under it the cloth runs back {:.1} metres a metre, {:.1} as sewn; between them {:.3} m out, {:.3} as sewn", steepest(&hung), steepest(&now), at(&hung, 0.0, 1.1), at(&now, 0.0, 1.1));
        assert!(steepest(&now) > 2.0 && steepest(&hung) < 1.1);
        assert!(at(&hung, 0.0, 1.05) > at(&now, 0.0, 1.05) + 0.005);
        assert!(hung.iter().zip(&now).all(|(a, b)| a.z >= b.z - 1e-5 && a.x == b.x && a.y == b.y));
        assert!((at(&hung, 0.09, 1.3) - at(&now, 0.09, 1.3)).abs() < 0.002);
        let back: Vec<[u32; 3]> = tris.iter().map(|t| [t[0], t[2], t[1]]).collect();
        let mut behind = now.clone();
        fall(&mut behind, &sewn, &back, &share, 0.8);
        assert_eq!(behind, now);
    }

    /// AN OUTFIT'S TROUSERS STAY WHERE THEY ARE (2027-01-02): points that are none of the cloth that falls, below its hem, were moved half as
    /// far forward as the hem had gone, and under a very large chest the backs of a man's ankles stood 3 cm out of his trousers.
    #[test]
    fn what_is_below_the_hem_does_not_fall() {
        let chest = |x: f32, y: f32| (0.15f32.powi(2) - x.powi(2) - (y - 0.95).powi(2)).max(0.0).sqrt();
        let ((mut sewn, tris), (mut now, _)) = (sheet(|_, _| 0.0), sheet(chest));
        let ankle = Vec3::new(0.02, 0.16, -0.02);
        sewn.push(ankle);
        now.push(ankle);
        let hem = now[25].z;
        fall(&mut now, &sewn, &tris, &vec![1.0; sewn.len()], 0.8);
        eprintln!("the hem goes {:.3} m forward, the ankle {:.3}", now[25].z - hem, now[now.len() - 1].z - ankle.z);
        assert!(now[25].z > 0.02);
        assert_eq!(now[now.len() - 1], ankle);
    }
}
