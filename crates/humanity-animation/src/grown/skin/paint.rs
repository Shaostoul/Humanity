//! A skin painted: each layer of its plan says, for a place on the standing body, how high it is there and how dark, and the
//! picture is what they come to. Everything is worked out from the place in space, so what lies on two sides of a cut in the
//! picture (`laid`) still meets.

use glam::{IVec2, Vec2, Vec3};

use super::cover::{Cover, Strewn};
use super::laid::{texels, Laid};
use super::look::{Layer, SkinPlan};
use super::noise::{cells, noise, ridges, rough, smooth};

/// A picture's colour is this much darker than what it shows, so that it can show more than the species' own colour: whoever
/// draws it multiplies that by as much.
pub const BRIGHT: f32 = 1.6;
/// Nothing is drawn steeper than this, or its far side would go black.
const STEEPEST: f32 = 1.2;

/// Pictures of a surface, both `px` wide and high, row 0 at the top, four bytes a texel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Painted {
    pub px: u32,
    /// The colour (sRGB) as a share of the species' own, over `BRIGHT`; and how open it is to the light round it.
    pub colour: Vec<u8>,
    /// The relief's x and y (128 is flat), how rough it is, and how much of a metal, which only a machine's plating is.
    pub surface: Vec<u8>,
}

/// What is at a place: how high (body sizes), how far down in a gap (0 to 1), and how much lighter than the rest.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mark {
    pub high: f32,
    pub gap: f32,
    pub light: f32,
}

/// A place on the skin.
#[derive(Debug, Clone, Copy)]
struct Spot {
    at: Vec3,
    along: Vec3,
    bends: f32,
}

/// A layer with what it needs to have ready.
struct Ready<'a> {
    layer: &'a Layer,
    strewn: Strewn,
    /// So that no two species have their patches in the same places.
    off: Vec3,
}

impl Ready<'_> {
    fn mark(&self, s: &Spot) -> Mark {
        let p = s.at + self.off;
        match *self.layer {
            Layer::Cells { size, deep, dark, vary } => {
                let (line, own) = cells(p / size);
                let line = 1.0 - smooth(0.0, 0.3, line);
                Mark { high: -deep * line, gap: dark * line, light: vary * (own - 0.5) }
            }
            Layer::Folds { every, long, deep, dark, at_joints } => {
                let on = s.along * s.at.dot(s.along);
                let fold = smooth(0.35, 0.95, ridges(on / every + (s.at - on) / long + self.off, 2));
                let more = |a: f32, b: f32| a + (b - a) * s.bends;
                Mark { high: -fold * more(deep, at_joints.0), gap: fold * more(dark, at_joints.1), light: 0.0 }
            }
            Layer::Scales { size, tilt, keel, dark, vary } => {
                // Each rises to its rear edge, so where two lie over each other the higher is the one in front.
                let mut top: Option<(f32, f32, f32, f32)> = None;
                for d in self.strewn.near(s.at) {
                    let q = (s.at - d.at) / d.size;
                    let (x, y) = (q.dot(d.along), q.dot(d.across));
                    if q.dot(d.out).abs() > 0.9 || x < -0.95 || y.abs() > 0.86 {
                        continue;
                    }
                    let edge = 1.0 - (y.abs() / 0.86).powf(2.2) - ((x + 0.1).max(0.0) / 1.2).powf(2.2);
                    if edge < 0.0 {
                        continue;
                    }
                    let ridge = keel * (1.0 - y.abs() * 3.2).max(0.0) * smooth(-0.4, 0.3, x);
                    let high = d.size * (tilt * x + ridge + 0.05 * (1.0 - 2.0 * y * y) - 0.1 * (1.0 - smooth(0.0, 0.16, edge)));
                    if top.is_none_or(|t| high > t.0) {
                        top = Some((high, x, edge, d.own));
                    }
                }
                let Some((high, x, edge, own)) = top else {
                    return Mark { high: -0.16 * size, gap: 0.9, light: 0.0 };
                };
                let gap = dark * (1.0 - smooth(0.0, 0.3, edge) + 1.0 - smooth(-0.8, 0.25, x)).min(1.0);
                Mark { high, gap, light: vary * (own - 0.5) + 0.12 * smooth(0.2, 0.9, x) }
            }
            Layer::Warts { size, share, high, light } => {
                let mut up = 0.0_f32;
                for d in self.strewn.near(s.at).filter(|d| d.own < share) {
                    let r = (s.at - d.at).length() / (d.size * (0.25 + 0.3 * d.own / share));
                    up = up.max((1.0 - r * r).max(0.0).powi(2) * d.size);
                }
                Mark { high: high * up, gap: 0.0, light: light * up / size }
            }
            Layer::Lumps { size, high, vary, hangs, dark } => {
                let q = p / size;
                let pushed = q + Vec3::new(noise(q * 0.6 + 31.7), noise(q * 0.6 + 63.4), noise(q * 0.6 + 95.1)) * 0.9;
                let n = rough(Vec3::new(pushed.x, pushed.y * hangs, pushed.z), 3);
                Mark { high: high * n, gap: dark * smooth(0.05, -0.5, n), light: vary * n }
            }
            Layer::Blotches { size, share, dark } => {
                let from = 0.5 - share;
                Mark { light: -dark * smooth(from - 0.07, from + 0.07, rough(p / size + 50.0, 2)), ..Default::default() }
            }
            Layer::Hairs { fine, long, deep, vary } => {
                let on = s.along * s.at.dot(s.along);
                let n = noise(on / long + (s.at - on) / fine + self.off);
                Mark { high: deep * n, gap: 0.0, light: vary * n }
            }
        }
    }
}

pub(super) fn to_srgb(light: f32) -> u8 {
    let c = light.clamp(0.0, 1.0);
    let c = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0 + 0.5) as u8
}

fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// A picture being painted: which piece has each texel, and how high it is there, in texels' own measure of steepness.
pub(super) struct Canvas {
    px: u32,
    owner: Vec<u16>,
    high: Vec<f32>,
    /// How many texels go to one of what `high` is measured in, the way it is steepest.
    steep: Vec<f32>,
    out: Painted,
}

const NOBODY: u16 = u16::MAX;

impl Canvas {
    pub(super) fn new(px: u32) -> Canvas {
        let n = (px * px) as usize;
        Canvas { px, owner: vec![NOBODY; n], high: vec![0.0; n], steep: vec![0.0; n], out: Painted { px, colour: vec![0; n * 4], surface: vec![0; n * 4] } }
    }

    fn free(&self, c: IVec2) -> Option<usize> {
        let px = self.px as i32;
        (c.min_element() >= 0 && c.max_element() < px).then(|| (c.y * px + c.x) as usize).filter(|i| self.owner[*i] == NOBODY)
    }

    /// Put one texel: whose it is, how high, the colour as a share of the species' own, how open and how rough.
    pub(super) fn put(&mut self, i: usize, piece: u16, high: f32, steep: f32, colour: Vec3, open: f32, rough: f32) {
        (self.owner[i], self.high[i], self.steep[i]) = (piece, high, steep);
        let c = colour / BRIGHT;
        self.out.colour[i * 4..i * 4 + 4].copy_from_slice(&[to_srgb(c.x), to_srgb(c.y), to_srgb(c.z), byte(open)]);
        self.out.surface[i * 4 + 2] = byte(rough);
    }

    /// How much of a metal the texel is that was put there.
    pub(super) fn metal(&mut self, i: usize, share: f32) {
        self.out.surface[i * 4 + 3] = byte(share);
    }

    /// The relief from the heights, and what nobody painted filled from what is near it. `wraps`: its right side goes on at its
    /// left.
    pub(super) fn done(mut self, wraps: bool) -> Painted {
        let px = self.px as i32;
        for y in 0..px {
            for x in 0..px {
                let i = (y * px + x) as usize;
                if self.owner[i] == NOBODY {
                    continue;
                }
                let near = |dx: i32, dy: i32| {
                    let (mut x, y) = (x + dx, y + dy);
                    if wraps {
                        x = x.rem_euclid(px);
                    }
                    let j = (x >= 0 && y >= 0 && x < px && y < px).then_some((y * px + x) as usize)?;
                    (self.owner[j] == self.owner[i]).then(|| self.high[j])
                };
                let slope = |before: Option<f32>, after: Option<f32>| match (before, after) {
                    (Some(a), Some(b)) => (b - a) * 0.5,
                    (Some(a), None) => self.high[i] - a,
                    (None, Some(b)) => b - self.high[i],
                    (None, None) => 0.0,
                };
                // The shader's relief leans along the picture's x, and up it, which is against its y.
                let lean = Vec2::new(-slope(near(-1, 0), near(1, 0)), slope(near(0, -1), near(0, 1))) * self.steep[i];
                let lean = lean.clamp_length_max(STEEPEST);
                let lean = lean / (1.0 + lean.length_squared()).sqrt();
                let pack = |v: f32| (v * 127.0 + 128.5) as u8;
                self.out.surface[i * 4..i * 4 + 2].copy_from_slice(&[pack(lean.x), pack(lean.y)]);
            }
        }
        let had: Vec<bool> = self.owner.iter().map(|o| *o != NOBODY).collect();
        fill(&mut self.out.colour, &had, self.px as usize);
        fill(&mut self.out.surface, &had, self.px as usize);
        self.out
    }
}

/// Give every texel nobody painted the mean of what is painted near it, so that a smaller copy of the picture has no dark rims.
fn fill(rgba: &mut [u8], had: &[bool], px: usize) {
    // Copies of half the size, each texel the mean of what there is under it.
    let mut copies: Vec<(usize, Vec<([f32; 4], f32)>)> = vec![(px, rgba.chunks_exact(4).zip(had).map(|(t, h)| ([0, 1, 2, 3].map(|c| f32::from(t[c])), f32::from(u8::from(*h)))).collect())];
    while let Some((n, last)) = copies.last().filter(|c| c.0 > 1) {
        let half = n / 2;
        let next = (0..half * half).map(|i| {
            let (x, y) = (i % half * 2, i / half * 2);
            let under = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)].map(|(x, y)| last[y * n + x]);
            let all: f32 = under.iter().map(|u| u.1).sum();
            (std::array::from_fn(|c| if all > 0.0 { under.iter().map(|u| u.0[c] * u.1).sum::<f32>() / all } else { 0.0 }), all * 0.25)
        });
        let next = (half, next.collect());
        copies.push(next);
    }
    // And back up: what has nothing takes what the copy above it has.
    for k in (0..copies.len() - 1).rev() {
        let (above, below) = copies.split_at_mut(k + 1);
        let ((n, here), (half, from)) = (&mut above[k], &below[0]);
        for (i, t) in here.iter_mut().enumerate().filter(|(_, t)| t.1 == 0.0) {
            t.0 = from[(i / *n / 2).min(half - 1) * half + (i % *n / 2).min(half - 1)].0;
        }
    }
    for ((t, h), from) in rgba.chunks_exact_mut(4).zip(had).zip(&copies[0].1) {
        if !h {
            t.copy_from_slice(&from.0.map(|c| (c + 0.5) as u8));
        }
    }
}

/// How much of the back's colour is at a place: all of it on top, none under the belly.
pub(super) fn on_top(c: &Cover, at: Vec3, out: Vec3, off: Vec3) -> f32 {
    smooth(-0.45, 0.35, out.y + 0.55 * (at.y / c.tall - 0.62 + 0.22 * noise((at + off) / 0.22)))
}

/// The colour of a skin's back or belly or between, as a share of the species' own.
pub(super) fn between(skin: &SkinPlan, top: f32) -> Vec3 {
    Vec3::from(skin.belly).lerp(Vec3::from(skin.back), top)
}

/// Paint `skin` on a body's skin that is `laid` on a picture `px` wide. `size_m` is what its lengths are measured in.
pub fn paint(skin: &SkinPlan, c: &Cover, laid: &Laid, size_m: f32, px: u32, seed: u64) -> Painted {
    let off = Vec3::new((seed % 97) as f32, (seed / 97 % 89) as f32, (seed / 8633 % 83) as f32) * 1.37;
    let layers: Vec<Ready> = skin
        .layers
        .iter()
        .enumerate()
        .map(|(i, layer)| {
            let strewn = match layer {
                Layer::Scales { size, .. } | Layer::Warts { size, .. } => Strewn::over(c, *size, 0.3, seed ^ (i as u64 + 1)),
                _ => Strewn::default(),
            };
            Ready { layer, strewn, off }
        })
        .collect();
    let mut canvas = Canvas::new(px);
    let texel = |canvas: &mut Canvas, i: usize, piece: u16, of: [usize; 3], share: [f32; 3], steep: f32| {
        let mix = |a: &[Vec3]| (0..3).map(|k| a[of[k]] * share[k]).sum::<Vec3>();
        let one = |a: &[f32]| (0..3).map(|k| a[of[k]] * share[k]).sum::<f32>();
        let (at, out) = (mix(&c.at), mix(&c.out).normalize_or(Vec3::Y));
        let along = mix(&c.along);
        let spot = Spot { at, along: (along - out * along.dot(out)).normalize_or(Vec3::Z), bends: one(&c.bends) };
        let m = layers.iter().map(|l| l.mark(&spot)).fold(Mark::default(), |a, m| Mark { high: a.high + m.high, gap: a.gap + m.gap, light: a.light + m.light });
        let gap = m.gap.min(1.0);
        let low = at.y / c.tall;
        let feet = skin.feet * (0.55 * smooth(0.3, 0.03, low) + 0.45 * smooth(0.16, 0.02, low));
        let colour = between(skin, on_top(c, at, out, off)) * ((1.0 + m.light).max(0.05) * (1.0 - 0.75 * gap) * (1.0 - feet));
        let rough = skin.rough.0 + (skin.rough.1 - skin.rough.0) * gap.max(feet);
        canvas.put(i, piece, m.high, steep, colour, one(&c.open) * (1.0 - 0.5 * gap), rough);
    };
    // First what lies on the skin, then a rim of a texel round each piece, for what is drawn between two texels.
    for rim in [false, true] {
        for (t, piece) in laid.triangles.iter().zip(&laid.piece) {
            let q = t.map(|i| laid.at[i as usize]);
            let of = t.map(|i| laid.of[i as usize] as usize);
            let area = (q[1] - q[0]).perp_dot(q[2] - q[0]);
            if area.abs() < 1e-9 {
                continue;
            }
            let [a, b, d] = of.map(|i| c.at[i]);
            let face = (b - a).cross(d - a).normalize_or(Vec3::Y);
            let (u, v) = laid.ways[usize::from(*piece)];
            let runs = |w: Vec3| (w - face * w.dot(face)).length();
            let steep = runs(u).max(runs(v)) * laid.scale * size_m;
            let share = |c: IVec2| {
                let p = c.as_vec2() + 0.5;
                let (u, v) = ((p - q[0]).perp_dot(q[2] - q[0]) / area, (q[1] - q[0]).perp_dot(p - q[0]) / area);
                [1.0 - u - v, u, v]
            };
            if !rim {
                for c in texels(q) {
                    if let Some(i) = canvas.free(c) {
                        texel(&mut canvas, i, *piece, of, share(c), steep);
                    }
                }
                continue;
            }
            let (lo, hi) = (q[0].min(q[1]).min(q[2]).floor().as_ivec2() - 1, q[0].max(q[1]).max(q[2]).floor().as_ivec2() + 1);
            for c in (lo.y..=hi.y).flat_map(|y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y))) {
                let Some(i) = canvas.free(c) else { continue };
                let s = share(c);
                // How far outside each side it is, in texels.
                let away = (0..3).map(|k| -s[k] * area.abs() / q[(k + 1) % 3].distance(q[(k + 2) % 3]).max(1e-6)).fold(0.0, f32::max);
                if away < 1.3 {
                    texel(&mut canvas, i, *piece, of, s, steep);
                }
            }
        }
    }
    canvas.done(false)
}
