//! THE OPENING BETWEEN THE LIDS (2026-12-25, docs/design/surface-finishes.md): where it lies on a person's own eyeball,
//! measured on their shaped face, so the shader can draw what goes with it: the upper lid's shade, the tears along the
//! lower one, the pink corner by the nose. No two faces have it in the same place, and no one curve fits them all.

use glam::{Vec2, Vec3};

/// Places on the ball, as how far round it they lie from its front, radians: x toward the nose, y up. Both eyes together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lids {
    /// The corner by the nose and the one by the temple.
    pub nose: Vec2,
    pub far: Vec2,
    /// The highest point of the upper lid's edge and the lowest of the lower one's.
    pub up: Vec2,
    pub low: Vec2,
}

impl Lids {
    /// As the shader takes them (assets/shaders/pbr/88-surface-finishes.wgsl, `eye_look`).
    pub fn rows(&self) -> [[f32; 4]; 2] {
        [[self.nose.x, self.nose.y, self.far.x, self.far.y], [self.up.x, self.up.y, self.low.x, self.low.y]]
    }

    pub(crate) fn between(a: Lids, b: Lids) -> Lids {
        Lids { nose: (a.nose + b.nose) * 0.5, far: (a.far + b.far) * 0.5, up: (a.up + b.up) * 0.5, low: (a.low + b.low) * 0.5 }
    }
}

/// What the lids leave open of a ball: from its corner by the temple to the one by the nose, how far down and up it goes.
#[derive(Debug, Clone, PartialEq)]
pub struct Opening {
    pub lids: Lids,
    /// Where the first upright line is, and each one's lower and upper end.
    from: f32,
    edge: Vec<Vec2>,
}

/// From one upright line to the next, and how far past a corner the lids' edges still count, radians.
const STEP: f32 = 2.0 * REACH / (STEPS - 1) as f32;
const PAST: f32 = 0.12;

impl Opening {
    /// Where its upright lines are.
    pub fn columns(&self) -> impl Iterator<Item = f32> + '_ {
        (0..self.edge.len()).map(|k| self.from + k as f32 * STEP)
    }

    /// Its lower and upper edge at `x`; past a corner, where that corner is.
    pub fn at(&self, x: f32) -> (f32, f32) {
        let f = ((x - self.from) / STEP).clamp(0.0, (self.edge.len() - 1) as f32);
        let k = f as usize;
        let e = self.edge[k].lerp(self.edge[(k + 1).min(self.edge.len() - 1)], f - k as f32);
        (e.x, e.y)
    }

    /// How far open it stands at `x`, closing to nothing a little past its corners.
    pub fn gap(&self, x: f32) -> f32 {
        let last = self.from + (self.edge.len() - 1) as f32 * STEP;
        let past = (self.from - x).max(x - last).max(0.0);
        let (low, high) = self.at(x);
        (high - low) * (1.0 - past / PAST).max(0.0)
    }
}

/// An eyeball, metres: its middle, its size, and which side of the head it is on (1 the left, +X).
#[derive(Debug, Clone, Copy)]
pub struct Ball {
    pub middle: Vec3,
    pub radius: f32,
    pub side: f32,
}

/// How far to each side it looks, radians, and in how many steps.
const REACH: f32 = 1.3;
const STEPS: usize = 81;
/// An opening lower than this is a corner, radians (a fifth of a millimetre).
const CLOSED: f32 = 0.013;

impl Ball {
    /// From the front and the back of the ball as drawn.
    pub fn new(front: Vec3, back: Vec3) -> Ball {
        let middle = (front + back) * 0.5;
        Ball { middle, radius: (front - back).length() * 0.5, side: if middle.x < 0.0 { -1.0 } else { 1.0 } }
    }

    /// Where a point lies on the ball as seen from its middle.
    pub fn place(&self, p: Vec3) -> Vec2 {
        let d = (p - self.middle).normalize_or_zero();
        Vec2::new(-d.x * self.side, d.y).normalize_or_zero() * d.z.clamp(-1.0, 1.0).acos()
    }

    /// The way from its middle to such a place.
    pub fn toward(&self, at: Vec2) -> Vec3 {
        let a = at.length();
        let k = if a > 1.0e-6 { a.sin() / a } else { 1.0 };
        Vec3::new(-at.x * k * self.side, at.y * k, a.cos())
    }

    /// The opening the skin leaves over it; None where there is none (a ball with no lids, or shut eyes).
    pub fn opening(&self, skin: impl Iterator<Item = [Vec3; 3]>) -> Option<Opening> {
        let across = |k: usize| (k as f32 / (STEPS - 1) as f32 * 2.0 - 1.0) * REACH;
        // What the skin covers of each upright line over the ball: skin that stands out of it, in front.
        let mut covered: Vec<Vec<Vec2>> = vec![Vec::new(); STEPS];
        for tri in skin {
            let far = tri.map(|p| (p - self.middle).length());
            if far.iter().any(|&d| d > self.radius * 1.02) || far.iter().all(|&d| d < self.radius) || tri.iter().any(|p| p.z < self.middle.z) {
                continue;
            }
            let at = tri.map(|p| self.place(p));
            for (k, line) in covered.iter_mut().enumerate() {
                let x = across(k);
                let mut span = Vec2::new(f32::MAX, f32::MIN);
                for (a, b) in [(at[0], at[1]), (at[1], at[2]), (at[2], at[0])] {
                    if (a.x - x) * (b.x - x) <= 0.0 && a.x != b.x {
                        let y = a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x);
                        span = Vec2::new(span.x.min(y), span.y.max(y));
                    }
                }
                if span.x <= span.y {
                    line.push(span);
                }
            }
        }
        // The gaps between what is covered, from below up.
        let gaps: Vec<Vec<Vec2>> = covered
            .into_iter()
            .map(|mut line| {
                line.sort_by(|a, b| a.x.total_cmp(&b.x));
                let mut top = f32::MAX;
                let mut out = Vec::new();
                for s in line {
                    if s.x - top > CLOSED {
                        out.push(Vec2::new(top, s.x));
                    }
                    top = if top == f32::MAX { s.y } else { top.max(s.y) };
                }
                out
            })
            .collect();
        let tall = |g: &Vec2| g.y - g.x;
        let first = STEPS / 2;
        let middle = *gaps[first].iter().max_by(|a, b| tall(a).total_cmp(&tall(b)))?;
        // From the middle out to both corners, always into the gap that goes on from the last.
        let mut edge = vec![(across(first), middle)];
        let mut ends = [Vec2::ZERO; 2];
        for (end, step) in ends.iter_mut().zip([1_isize, -1]) {
            let (mut k, mut last) = (first as isize, middle);
            loop {
                k += step;
                let shared = |g: &Vec2| g.y.min(last.y) - g.x.max(last.x);
                let next = usize::try_from(k).ok().and_then(|k| gaps.get(k)).and_then(|line| line.iter().copied().filter(|g| shared(g) > 0.0).max_by(|a, b| shared(a).total_cmp(&shared(b))));
                let Some(gap) = next else { break };
                edge.push((across(k as usize), gap));
                last = gap;
            }
            // Half a step on, about where the two lids meet.
            *end = Vec2::new(across((k - step) as usize) + step as f32 * REACH / (STEPS - 1) as f32, (last.x + last.y) * 0.5);
        }
        edge.sort_by(|a, b| a.0.total_cmp(&b.0));
        let up = edge.iter().max_by(|a, b| a.1.y.total_cmp(&b.1.y))?;
        let low = edge.iter().min_by(|a, b| a.1.x.total_cmp(&b.1.x))?;
        let lids = Lids { nose: ends[0], far: ends[1], up: Vec2::new(up.0, up.1.y), low: Vec2::new(low.0, low.1.x) };
        // The shader measures from each lid's furthest point to the corners, which must lie to its two sides.
        (lids.nose.x > lids.up.x.max(lids.low.x) + CLOSED && lids.far.x < lids.up.x.min(lids.low.x) - CLOSED).then(|| Opening { lids, from: edge[0].0, edge: edge.iter().map(|e| e.1).collect() })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Skin before a ball with a slit in it: on the ball's own round a rhombus from -0.8 to 0.7 across, up to 0.3 and down
    /// to -0.4, in a wide frame.
    pub(crate) fn mask(ball: &Ball) -> Vec<[Vec3; 3]> {
        let on = |x: f32, y: f32| ball.middle + ball.toward(Vec2::new(x, y)) * ball.radius * 1.05;
        let slit = [(0.7, 0.0), (0.0, 0.3), (-0.8, 0.0), (0.0, -0.4)];
        let frame = [(1.4, 0.0), (0.0, 1.4), (-1.4, 0.0), (0.0, -1.4)];
        let mut skin = Vec::new();
        // Each side of the frame in short pieces, so that it follows the ball.
        for k in 0..4 {
            let (a, b, c, d) = (slit[k], slit[(k + 1) % 4], frame[k], frame[(k + 1) % 4]);
            let mix = |p: (f32, f32), q: (f32, f32), t: f32| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
            for i in 0..20 {
                let (s, t) = (i as f32 / 20.0, (i + 1) as f32 / 20.0);
                let (p, q, r, u) = (mix(a, b, s), mix(a, b, t), mix(c, d, s), mix(c, d, t));
                skin.push([on(p.0, p.1), on(q.0, q.1), on(r.0, r.1)]);
                skin.push([on(q.0, q.1), on(u.0, u.1), on(r.0, r.1)]);
            }
        }
        skin
    }

    /// A ball behind a flat mask with a slit in it: the opening is the slit.
    #[test]
    fn a_slit_in_a_mask_is_found() {
        let ball = Ball::new(Vec3::new(0.03, 0.0, 0.015), Vec3::new(0.03, 0.0, -0.015));
        assert!((ball.radius - 0.015).abs() < 1e-7 && ball.side == 1.0);
        let there = Vec2::new(-0.6, 0.35);
        assert!((ball.place(ball.middle + ball.toward(there) * 0.02) - there).length() < 1e-5, "there and back");
        let on = |x: f32, y: f32| ball.middle + ball.toward(Vec2::new(x, y)) * ball.radius * 1.05;
        let skin = mask(&ball);
        let open = ball.opening(skin.iter().copied()).expect("an opening");
        let l = open.lids;
        for (what, is, want) in [("nose", l.nose, Vec2::new(0.7, 0.0)), ("far", l.far, Vec2::new(-0.8, 0.0)), ("up", l.up, Vec2::new(0.0, 0.3)), ("low", l.low, Vec2::new(0.0, -0.4))] {
            assert!((is - want).length() < 0.05, "{what}: {is:?}, made at {want:?}");
        }
        // As high as the slit is, and none past its corners.
        assert!((open.gap(0.0) - 0.7).abs() < 0.05 && (open.gap(0.35) - 0.35).abs() < 0.05, "{} and {} open", open.gap(0.0), open.gap(0.35));
        assert!(open.gap(1.1) == 0.0 && open.gap(-1.1) == 0.0);
        assert!(ball.opening(std::iter::empty()).is_none(), "no skin, no lids");
        // Shut: the frame without the slit.
        let shut: Vec<[Vec3; 3]> = (0..4).map(|k| [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)][k..k + 2].to_vec()).map(|c| [on(0.0, 0.0), on(c[0].0, c[0].1), on(c[1].0, c[1].1)]).collect();
        assert!(ball.opening(shut.into_iter()).is_none(), "shut eyes have no opening");
    }
}
