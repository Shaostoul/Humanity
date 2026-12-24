//! What stands off a skin as a shape of its own: plates of horn in rows, each fixed to one bone so that it never bends, and fur in
//! tufts on cards, which breaks up the body's outline.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};
use humanity_core::skin_data::SkinnedPrimitiveData;
use humanity_core::vertex::SkinnedVertex;

use super::cover::{Cover, Strewn};
use super::look::{Fur, Plates};
use super::noise::{noise, rough, smooth, Dice};
use super::paint::{on_top, Canvas, Painted, BRIGHT};
use crate::grown::field::{field, Cone};
use crate::grown::{Grown, Mesh};

/// A row of plates over a body, as its plan has it, in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub from: Vec3,
    pub to: Vec3,
    /// The way its middle faces, square to the row.
    pub toward: Vec3,
    pub bone: u16,
    pub plates: u32,
    /// How many shields each plate is made of, side by side.
    pub shields: u32,
    /// How far round it goes to each side, radians, and how far a rear edge stands off.
    pub round: f32,
    pub lift: f32,
    /// The leg it is on, by its place: only that leg's flesh carries it.
    pub leg: Option<usize>,
}

/// How many shields lie side by side in their picture.
const ACROSS: u32 = 4;
/// Points along a plate, and across each of its shields.
const ALONG: u32 = 6;
const EACH: u32 = 5;
/// How far a plate goes on over the next, in plates.
const OVER: f32 = 1.4;

/// Every plate of a body.
pub(crate) fn plates(body: &Grown) -> SkinnedPrimitiveData {
    let mut mesh = Mesh::default();
    let mut count = 0;
    let trunk: Vec<&Cone> = body.flesh.iter().filter(|c| usize::from(c.bones.0.max(c.bones.1)) < body.trunk).collect();
    let all: Vec<&Cone> = body.flesh.iter().collect();
    for row in &body.rows {
        // On its trunk they go a little way out over its shoulders, and no further along a leg.
        let (flesh, over) = match row.leg.map(|l| body.legs[l].joints.map(|j| j as u16)) {
            Some(leg) => (all.iter().copied().filter(|c| leg.contains(&c.bones.0) || leg.contains(&c.bones.1)).collect(), None),
            None => (all.clone(), Some(&trunk[..])),
        };
        for i in 0..row.plates {
            plate(&mut mesh, row, (&flesh, over), body.size_m, i, count);
            count += 1;
        }
    }
    mesh.primitive("plate")
}

/// How far out from `at` the flesh ends that way, if there is any.
fn skin_from(flesh: &[&Cone], at: Vec3, way: Vec3, s: f32) -> Option<f32> {
    let mut r = 0.9 * s;
    for _ in 0..80 {
        let d = field(flesh.iter().copied(), at + way * r);
        if d < 0.002 * s {
            return Some(r);
        }
        r -= d * 0.8;
        if r < 0.02 * s {
            break;
        }
    }
    None
}

/// One plate of a row. It lies on `flesh.0`, but no more than a little off `flesh.1`.
fn plate(mesh: &mut Mesh, row: &Row, flesh: (&[&Cone], Option<&[&Cone]>), s: f32, i: u32, own: u32) {
    let line = row.to - row.from;
    let (n, ahead) = (row.plates as f32, line.normalize_or(Vec3::NEG_Z));
    let up = (row.toward - ahead * row.toward.dot(ahead)).normalize_or(Vec3::Y);
    let cols = row.shields * EACH;
    // How far out the flesh is each way, along the plate; one that finds none, or a limb beside it, goes on from the last.
    let mut far = vec![vec![0.1 * s; cols as usize + 1]; ALONG as usize + 1];
    let turned = |c: u32| Quat::from_axis_angle(ahead, (c as f32 / cols as f32 * 2.0 - 1.0) * row.round) * up;
    let foot = |a: u32| row.from + line * ((i as f32 + a as f32 / ALONG as f32 * OVER) / n);
    for a in 0..=ALONG {
        let mut last: Option<f32> = None;
        // From the middle out to both sides.
        let middle = cols / 2;
        let order = (0..=middle).rev().map(|c| (c, c == middle)).chain((middle + 1..=cols).map(|c| (c, c == middle + 1)));
        for (c, first) in order {
            if first && c > middle {
                last = Some(far[a as usize][middle as usize]);
            }
            let (at, way) = (foot(a), turned(c));
            let most = flesh.1.and_then(|f| skin_from(f, at, way, s)).map_or(f32::MAX, |r| r + 0.05 * s);
            let hit = skin_from(flesh.0, at, way, s).map(|r| r.min(most));
            let r = match (hit, last) {
                (Some(r), Some(l)) => r.clamp(l - 0.08 * s, l + 0.05 * s),
                (Some(r), None) => r,
                (None, l) => l.unwrap_or(0.1 * s),
            };
            far[a as usize][c as usize] = r;
            last = Some(r);
        }
    }
    let place = |u: f32, c: u32, off: f32| {
        // Between the lines that were measured.
        let k = (u * ALONG as f32).clamp(0.0, ALONG as f32 - 1e-3);
        let (a, t) = (k as usize, k.fract());
        let r = far[a][c as usize] + (far[a + 1][c as usize] - far[a][c as usize]) * t;
        row.from + line * ((i as f32 + u * OVER) / n) + turned(c) * (r + off)
    };
    let fixed = ([row.bone, 0, 0, 0], [65535, 0, 0, 0]);
    let first = mesh.vertices.len();
    // Which of the picture's shields come first, so that no two plates are alike.
    let shift = (own * 7 % 4) as f32;
    // Its top: each shield domed, with a ridge along it, the rear edge round.
    let top = |a: u32, c: u32| {
        let (v, x) = (c as f32 / cols as f32 * 2.0 - 1.0, c as f32 / EACH as f32);
        let w = x.fract() * 2.0 - 1.0;
        let w = if c % EACH == 0 { 1.0 } else { w };
        let u = a as f32 / ALONG as f32 * (1.0 - 0.1 * v.abs().powf(2.4) - 0.13 * w.abs().powf(2.2));
        let off = row.lift * (0.12 + 0.88 * u) * (1.0 - 0.5 * v.abs().powi(3)) + 0.018 * s + 0.022 * s * (1.0 - w * w) * (0.3 + 0.7 * u) + 0.02 * s * (1.0 - w.abs() * 2.6).max(0.0) * u;
        // The first of a row has none before it to lie under, so its front edge is down on the skin.
        let off = if i == 0 { off * smooth(0.0, 0.4, u) } else { off };
        (place(u, c, off), Vec2::new((x + shift) / ACROSS as f32, u.clamp(0.01, 0.99)), u)
    };
    for a in 0..=ALONG {
        for c in 0..=cols {
            let (at, uv, _) = top(a, c);
            mesh.point(at, Vec3::ZERO, uv, fixed.0, fixed.1);
        }
    }
    let id = |a: u32, c: u32| first as u32 + a * (cols + 1) + c;
    for a in 0..ALONG {
        for c in 0..cols {
            mesh.indices.extend([id(a, c), id(a, c + 1), id(a + 1, c + 1), id(a, c), id(a + 1, c + 1), id(a + 1, c)]);
        }
    }
    // Its rim, from there down into the skin: along one side, the rear, and the other side.
    let edge: Vec<(u32, u32)> = (0..ALONG).map(|a| (a, 0)).chain((0..cols).map(|c| (ALONG, c))).chain((0..=ALONG).rev().map(|a| (a, cols))).collect();
    let rim = mesh.vertices.len() as u32;
    for (a, c) in &edge {
        let (at, uv, u) = top(*a, *c);
        mesh.point(at, Vec3::ZERO, uv, fixed.0, fixed.1);
        mesh.point(place(u, *c, -0.004 * s), Vec3::ZERO, uv, fixed.0, fixed.1);
    }
    for e in 0..edge.len() as u32 - 1 {
        let q = rim + e * 2;
        mesh.indices.extend([q, q + 3, q + 1, q, q + 2, q + 3]);
    }
    mesh.face_out(first);
}

/// One shield of a plate: `w` across it from -1 to 1, `u` from its front to its rear edge.
fn shield(w: f32, u: f32, own: f32) -> (f32, f32, f32) {
    let a = w.abs();
    let groove = 1.0 - smooth(0.0, 0.16, 1.0 - a);
    // It grew from its middle outward, a ring at a time.
    let ring = (a * 0.9).max(0.98 - u * 0.9);
    let lines = (ring * 24.0 + noise(Vec3::new(w * 3.0, u * 3.0, own)) * 2.2).sin() * (0.5 + 0.5 * noise(Vec3::new(w * 2.0 + 9.0, u * 2.0, own)));
    let keel = (1.0 - a * 3.4).max(0.0) * u;
    let worn = rough(Vec3::new(w * 4.0 + own * 3.1, u * 5.0, own), 3);
    let high = 0.5 * keel + 0.028 * lines * (1.0 - groove) - 0.7 * groove + 0.1 * worn;
    let gap = (0.62 * groove + 0.025 * (1.0 - lines) + 0.5 * (1.0 - smooth(0.0, 0.38, u))).min(1.0);
    (high, gap, 0.5 * keel + 0.35 * smooth(0.82, 1.0, u) + 0.22 * worn)
}

/// The picture of the plates: a few shields side by side, going on from its right side to its left.
pub(crate) fn plate_picture(p: &Plates, px: u32, seed: u64) -> Painted {
    let mut canvas = Canvas::new(px);
    // A shield is some 0.15 of a body's size wide, and its patterns are 0.018 of it high.
    let steep = px as f32 / ACROSS as f32 / 0.15 * 0.018;
    for i in 0..(px * px) as usize {
        let (x, y) = ((i as u32 % px) as f32 + 0.5, (i as u32 / px) as f32 + 0.5);
        let x = x / px as f32 * ACROSS as f32;
        let own = (seed % 101) as f32 * 0.7 + x.floor() * 7.7;
        let (high, gap, pale) = shield(x.fract() * 2.0 - 1.0, y / px as f32, own);
        let light = p.light * ((0.8 + 0.15 * (own * 12.9).sin()) * (1.0 - gap) + 0.65 * pale);
        canvas.put(i, 0, high, steep, Vec3::splat(light.max(0.02)), 1.0 - 0.6 * gap, p.rough + (0.9 - p.rough) * gap);
    }
    canvas.done(true)
}

/// What the tufts are named by, from its back to its belly, and how much of the back's colour each has.
pub const TUFTS: [(&str, f32); 3] = [("fur_back", 0.9), ("fur_side", 0.5), ("fur_belly", 0.1)];

/// The fur of a body, as cards that each show one tuft: of all of them, one in `one_in`.
pub(crate) fn tufts(f: &Fur, body: &Grown, c: &Cover, skin: &[SkinnedVertex], one_in: u32, seed: u64) -> Vec<SkinnedPrimitiveData> {
    const ROWS: usize = 4;
    let s = body.size_m;
    let mut parts: [Mesh; 3] = Default::default();
    let mut dice = Dice::new(seed ^ 0xf0f0);
    let strewn = Strewn::over(c, f.apart, 0.55, seed ^ 0x7f);
    for (i, d) in strewn.dots.iter().enumerate() {
        let grain = c.grain[d.on as usize];
        // None on its toes, none in its eyes.
        if i as u32 % one_in != 0 || grain < 0.35 || body.eyes.iter().any(|e| e.distance(d.at * s) < 0.075 * s) {
            continue;
        }
        let at = grain.clamp(0.0, 1.0);
        let long = (f.long.1 + (f.long.0 - f.long.1) * smooth(0.3, 1.0, at)) * (0.8 + 0.5 * dice.roll()) * (one_in as f32).powf(0.25);
        let wide = d.size * 0.85 * (one_in as f32).sqrt();
        let roll = Quat::from_axis_angle(d.along, dice.either() * 1.0);
        let across = roll * d.across;
        let mut way = (d.along + d.out * (f.stands + 0.25 * dice.roll()) + d.across * (dice.either() * 0.4)).normalize_or(d.along);
        let mut p = d.at - d.out * 0.012 - way * 0.01;
        let top = on_top(c, d.at, d.out, Vec3::ZERO);
        let part = &mut parts[if top > 0.7 { 0 } else if top > 0.3 { 1 } else { 2 }];
        let of = &skin[d.on as usize];
        let first = part.vertices.len() as u32;
        for r in 0..ROWS {
            let v = r as f32 / (ROWS - 1) as f32;
            let half = across * (wide * (0.5 - 0.12 * v));
            // It is lit as the body under it is, and a little as it stands itself.
            let out = (d.out + way * 0.25).normalize_or(d.out);
            for (side, u) in [(-1.0, 0.02), (1.0, 0.98)] {
                part.point((p + half * side) * s, out, Vec2::new(u, v), of.joints, of.weights);
            }
            p += way * (long / (ROWS - 1) as f32);
            // Its tip hangs, and lies back on the body.
            way = (way + Vec3::NEG_Y * 0.24 - d.out * 0.12).normalize_or(way);
        }
        for r in 0..ROWS as u32 - 1 {
            let a = first + r * 2;
            // Seen from both sides.
            part.indices.extend([a, a + 1, a + 3, a, a + 3, a + 2, a, a + 3, a + 1, a, a + 2, a + 3]);
        }
    }
    parts.into_iter().zip(TUFTS).filter(|(m, _)| !m.indices.is_empty()).map(|(m, (name, _))| m.primitive(name)).collect()
}

/// The picture of one tuft, `px` wide and high: its hairs run down it from their roots to their tips, light and dark in the
/// colour and where there are none in the alpha. It is there twice, side by side, since hair is drawn from the left half of a
/// picture. And how light it is on the whole.
pub fn tuft_picture(px: u32, seed: u64) -> (Vec<u8>, f32) {
    let (wide, high) = (px as usize / 2, px as usize);
    let (mut light, mut there) = (vec![0.0_f32; wide * high], vec![0.0_f32; wide * high]);
    let mut dice = Dice::new(seed);
    const HAIRS: usize = 46;
    for h in 0..HAIRS {
        // Evenly over the root, drawn together toward the tip into a few points.
        let root = 0.06 + 0.88 * (h as f32 + dice.roll()) / HAIRS as f32;
        let bunch = ((root * 4.0).floor() + 0.5) / 4.0;
        let tip = (root + (bunch - root) * 0.55 + dice.either() * 0.1).clamp(0.04, 0.96);
        let (long, own, bend) = (0.62 + 0.38 * dice.roll(), 0.72 + 0.5 * dice.roll(), dice.either() * 0.08);
        let thick = 0.026 + 0.014 * dice.roll();
        for y in 0..high {
            let v = (y as f32 + 0.5) / high as f32;
            let t = v / long;
            if t >= 1.0 {
                break;
            }
            let x = (root + (tip - root) * t * t + bend * (t * PI).sin()) * wide as f32;
            let half = (thick * (1.0 - t).powf(0.6)).max(0.004) * wide as f32;
            for i in ((x - half - 1.0).max(0.0) as usize)..((x + half + 2.0).max(0.0) as usize).min(wide) {
                let from = (i as f32 + 0.5 - x) / half;
                let covers = ((1.0 - from.abs()) * half + 0.5).clamp(0.0, 1.0);
                if covers > 0.0 {
                    // Round, so that light runs along it, darker at the root where hair shades hair.
                    let shade = own * (0.34 + 0.66 * smooth(0.0, 0.7, v)) * (0.75 + 0.25 * (from * 0.25 * TAU).cos());
                    let k = y * wide + i;
                    light[k] += (shade - light[k]) * covers;
                    there[k] = there[k].max(covers);
                }
            }
        }
    }
    let all: f32 = there.iter().sum::<f32>().max(1.0);
    let mean = light.iter().zip(&there).map(|(l, a)| l * a).sum::<f32>() / all;
    // Behind the hairs the mean, so that no smaller copy has a dark rim.
    let texel = |k: usize| {
        let l = light[k] * there[k].min(1.0) + mean * (1.0 - there[k].min(1.0));
        let c = super::paint::to_srgb(l * 0.8);
        [c, c, c, (there[k] * 255.0 + 0.5) as u8]
    };
    let mut rgba = Vec::with_capacity(high * wide * 8);
    for row in (0..high).map(|y| y * wide..(y + 1) * wide) {
        for _ in 0..2 {
            row.clone().for_each(|k| rgba.extend(texel(k)));
        }
    }
    (rgba, mean * 0.8)
}

/// What the plates' and the tufts' colours are multiplied by when they are drawn, for a species of `own` colour.
pub fn plate_colour(p: &Plates, own: [f32; 3]) -> [f32; 3] {
    let grey = own.iter().sum::<f32>() / 3.0;
    own.map(|c| (c * p.own + grey * (1.0 - p.own)) * BRIGHT)
}
