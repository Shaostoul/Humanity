//! LASHES HAIR BY HAIR (2026-12-25, docs/design/bodies-from-bones.md, "Single hairs up close"). From across a room a card
//! with a picture of lashes on it is right; up close it stood round the eye as a black border. Here a row of strips
//! grows out of each lid's edge as this person's face has it, and the graphics card draws those as single hairs that end
//! in points, as it does the hair of the head (`strands`, renderer/strands.rs). They hang on the lids' own joints
//! (`face`), so they go with a blink.
//!
//! The numbers are `data/characters/hair.ron`'s (`lashes`). The strips themselves are never drawn: the card is what one
//! sees from further off.

use crate::face::FaceRig;
use crate::hair::{Hair, HairPoint, HairStrip};
use glam::{Vec2, Vec3};
use humanity_core::hair_recipe::{Lashes, LidLashes};
use humanity_core::vertex::SkinnedVertex;

/// The pieces of a lash, root to tip.
const PIECES: u32 = 4;
/// The most points a person's lashes have.
pub const MOST_POINTS: usize = (Lashes::MOST_STRIPS * 2 * (PIECES + 1)) as usize;

/// Where along the lid the lashes are longest, from the temple (0) to the nose (1).
const LONGEST: f32 = 0.38;

/// One side of a strip: its points, which way the lid faces there, and how much it goes with its lid.
struct Side {
    at: Vec<Vec3>,
    out: Vec3,
    share: f32,
}

impl FaceRig {
    /// The lashes `id` on this person's lids, whose skin near the eyes is `skin`: their strips, and each point as the
    /// mesh holds it. Nothing where there are no lids.
    pub fn lashes(&self, skin: &[[Vec3; 3]], def: &Lashes, id: &str) -> (Hair, Vec<SkinnedVertex>) {
        let (mut hair, mut points) = (Hair::default(), Vec::new());
        let long = def.long(id);
        for side in 0..2 {
            for (up, lid, long) in [(true, &def.upper, long.0), (false, &def.lower, long.1)] {
                let sides = self.row(side, up, lid, long * self.size, skin);
                let joint = self.first + side + if up { 0 } else { 2 };
                for pair in sides.windows(2) {
                    hair.strips.push(HairStrip { full: 1.0, first: points.len() as u32, pieces: PIECES, column: 0, coat: false, springs: 0, blunt: false, stands: 1.0 });
                    for k in 0..=PIECES as usize {
                        for (across, s) in pair.iter().enumerate() {
                            let (at, uv) = (s.at[k], [across as f32, k as f32 / PIECES as f32]);
                            hair.points.push(HairPoint { at, out: s.out, uv });
                            let lids = (s.share * 65535.0).round() as u16;
                            points.push(SkinnedVertex { position: at.to_array(), normal: s.out.to_array(), uv, joints: [self.head as u16, joint as u16, 0, 0], weights: [65535 - lids, lids, 0, 0] });
                        }
                    }
                }
            }
        }
        (hair, points)
    }

    /// The sides of one lid's strips, from the temple to the nose.
    fn row(&self, side: usize, up: bool, def: &LidLashes, long: f32, skin: &[[Vec3; 3]]) -> Vec<Side> {
        let Some(e) = self.eyes[side].as_ref() else { return Vec::new() };
        let (Some(temple), Some(nose)) = (e.open.columns().next(), e.open.columns().last()) else { return Vec::new() };
        let (from, to) = (temple * def.from, nose * def.to);
        let n = def.strips as usize;
        // Where the row comes out of the skin: the way there from the eyeball's middle, and how far.
        let mut roots: Vec<(f32, Vec3, f32)> = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let x = from + (to - from) * i as f32 / n as f32;
            let (low, high) = e.open.at(x);
            let way = e.ball.toward(Vec2::new(x, if up { high + def.in_lid } else { low - def.in_lid }));
            let last = roots.last().map_or(e.ball.radius * 1.1, |r| r.2);
            let reach = e.ball.radius..e.ball.radius * 1.6;
            let far = skin.iter().filter_map(|t| crosses(e.ball.middle, way, t)).filter(|d| reach.contains(d)).fold(0.0_f32, f32::max);
            roots.push((x, way, if far > 0.0 { far } else { last }));
        }
        // A lid's edge is smooth; its triangles are not.
        for _ in 0..2 {
            for i in 1..n {
                roots[i].2 = (roots[i - 1].2 + 2.0 * roots[i].2 + roots[i + 1].2) * 0.25;
            }
        }
        (roots.iter().enumerate())
            .map(|(i, &(x, way, far))| {
                let off = (i as f32 / n as f32 - LONGEST).abs() / LONGEST.max(1.0 - LONGEST);
                let step = long * (1.0 - def.short * off * off) / PIECES as f32;
                let level = Vec3::new(way.x * (1.0 + def.fan), 0.0, way.z).normalize_or(Vec3::Z);
                // (A fifth of a millimetre into the skin, so that none stands on air.)
                let mut at = vec![e.ball.middle + way * (far - 0.0002)];
                for k in 0..PIECES {
                    let turn = (def.turn.0 + (def.turn.1 - def.turn.0) * (k as f32 + 0.5) / PIECES as f32).to_radians();
                    at.push(at[k as usize] + (level * turn.cos() + Vec3::Y * (if up { turn.sin() } else { -turn.sin() })) * step);
                }
                Side { at, out: way, share: e.goes(x, up) }
            })
            .collect()
    }
}

/// How far along `way` from `from` a triangle is met, from either of its sides.
pub(crate) fn crosses(from: Vec3, way: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
    let h = way.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1.0e-14 {
        return None;
    }
    let s = from - t[0];
    let u = s.dot(h) / det;
    let q = s.cross(e1);
    let v = way.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then(|| e2.dot(q) / det)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eyes::{tests::mask, Ball};

    /// LASHES GROW OUT OF THE LIDS: on a ball behind a mask with a slit in it, every one comes out of the mask just
    /// outside the slit and goes away from the ball, the upper ones upwards and the lower ones downwards; the longest is as long
    /// as the file says; and each goes with its own lid, most in the middle.
    #[test]
    fn lashes_grow_out_of_the_lids() {
        let def = humanity_core::hair_recipe::HairRecipe::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"))).unwrap().lashes;
        let ball = Ball::new(Vec3::new(0.03, 0.0, 0.015), Vec3::new(0.03, 0.0, -0.015));
        let skin = mask(&ball);
        let open = ball.opening(skin.iter().copied()).expect("an opening");
        let face = FaceRig::new(&[ball], &skin, [None; 2], 3, 10, 0.0, 1.0);
        let id = def.long_mm[1].0.clone();
        let (hair, points) = face.lashes(&skin, &def, &id);
        assert_eq!((hair.strips.len() as u32, points.len()), (def.upper.strips + def.lower.strips, hair.points.len()), "one eye's");
        assert!(points.len() * 2 <= MOST_POINTS);
        let mut longest = [0.0_f32; 2];
        for (i, s) in hair.strips.iter().enumerate() {
            let up = (i as u32) < def.upper.strips;
            for across in 0..2 {
                let k = |piece: u32| (s.first + piece * 2 + across) as usize;
                let at = |piece: u32| hair.points[k(piece)].at;
                let place = ball.place(at(0));
                let (low, high) = open.at(place.x);
                let past = if up { place.y - high } else { low - place.y };
                assert!((past - def.upper.in_lid).abs() < 0.01, "strip {i}: {past} outside the opening");
                // (Its triangles are flat, so between their corners they lie a little nearer the ball.)
                assert!((ball.radius * 0.98..ball.radius * 1.06).contains(&(at(0) - ball.middle).length()), "strip {i} comes out of the mask");
                let long: f32 = (0..s.pieces).map(|p| at(p).distance(at(p + 1))).sum();
                longest[usize::from(!up)] = longest[usize::from(!up)].max(long);
                assert!((0..s.pieces).all(|p| (at(p + 1) - ball.middle).length() > (at(p) - ball.middle).length()), "strip {i} goes out");
                assert!(if up { at(s.pieces).y > at(0).y } else { at(s.pieces).y < at(0).y }, "strip {i} turns its own way");
                let v = &points[k(0)];
                assert_eq!((v.joints[0], v.joints[1], u32::from(v.weights[0]) + u32::from(v.weights[1])), (3, if up { 10 } else { 12 }, 65535));
                assert!((1..=s.pieces).all(|p| points[k(p)].weights == v.weights), "a lash goes as one");
            }
        }
        let long = def.long(&id);
        assert!((longest[0] - long.0).abs() < 0.0005 && (longest[1] - long.1).abs() < 0.0005, "{longest:?}, {long:?} in the file");
        let share = |strip: u32| points[hair.strips[strip as usize].first as usize].weights[1];
        assert!(share(def.upper.strips / 2) > 2 * share(0), "the middle of a lid goes furthest");
    }
}
