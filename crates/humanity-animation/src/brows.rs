//! BROWS HAIR BY HAIR (2026-12-28, docs/design/bodies-from-bones.md, "Single hairs up close"). A card with a picture of a brow
//! on it is right from across a room; up close it was a stroke of a pencil, and on fair hair gold and black at once. Here short
//! strips grow out of the skin where the picture has its brow, and the graphics card draws those as single hairs, as it
//! does lashes (`strands`). By the nose they stand up; further out they lie along the brow, those of its lower edge pointing up
//! and those of its upper edge down, so that they meet.
//!
//! The numbers and each brow's shape are `data/characters/hair.ron`'s (`brows`). The strips are never drawn: the card is
//! what one sees from further off, and what tells where on this person's face the brow is.

use crate::hair::{Hair, HairPoint, HairStrip};
use crate::lashes::crosses;
use glam::{Vec2, Vec3};
use humanity_core::hair_recipe::{BrowShape, Brows};
use humanity_core::vertex::SkinnedVertex;

/// The pieces of a brow's hair, root to tip.
const PIECES: u32 = 4;
/// The most points a person's brows have.
pub const MOST_POINTS: usize = (Brows::MOST_STRIPS * 2 * (PIECES + 1)) as usize;

/// A chance from 0 to 1 that is always the same for the same strip.
fn chance(strip: u32, what: u32) -> f32 {
    let mut h = (strip.wrapping_mul(0x9E37_79B9) ^ what.wrapping_mul(0x85EB_CA6B)).wrapping_add(0x27D4_EB2F);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A brow's hairs on the card `card` with the triangles `tris`, over the skin `skin`; `joint` is the head's, `size` how large this
/// head is beside the body's own. Their strips, each point as the mesh holds it, and how full of hairs each strip is.
pub fn brows(card: &[SkinnedVertex], tris: &[u32], skin: &[[Vec3; 3]], def: &Brows, shape: &BrowShape, joint: u16, size: f32) -> (Hair, Vec<SkinnedVertex>, Vec<f32>) {
    let (mut hair, mut points, mut full) = (Hair::default(), Vec::new(), Vec::new());
    // Where a place of the picture lies on the face, and which way the card faces there. (A card ends close round its brow: past its
    // edge the nearest place on it counts. Left out there, 7 of 60 strips were missing, 2026-12-28.)
    let place = |at: Vec2| -> Option<(Vec3, Vec3)> {
        let on = tris.chunks_exact(3).filter_map(|t| {
            let v = [0, 1, 2].map(|k| &card[t[k] as usize]);
            let [a, b, c] = v.map(|v| Vec2::from(v.uv));
            let whole = (b - a).perp_dot(c - a);
            let n = v.iter().map(|v| Vec3::from(v.normal)).sum::<Vec3>().normalize_or(Vec3::Z);
            // (The back of a card has the same picture.)
            if whole.abs() < 1.0e-9 || n.z <= 0.0 {
                return None;
            }
            let (x, y) = ((at - a).perp_dot(c - a) / whole, (b - a).perp_dot(at - a) / whole);
            let (x, y) = (x.max(0.0), y.max(0.0));
            let (x, y) = (x / (x + y).max(1.0), y / (x + y).max(1.0));
            let [p, q, r] = v.map(|v| Vec3::from(v.position));
            Some(((a + (b - a) * x + (c - a) * y).distance_squared(at), p + (q - p) * x + (r - p) * y, n))
        });
        let (_, p, n) = on.min_by(|a, b| a.0.total_cmp(&b.0))?;
        // It faces as the card does on the whole at that place along the brow. (A card is a flat cushion: along its lower edge its
        // triangles face down, and a hair looking for the skin that way found it two centimetres off, by the eye.)
        let along = |v: &SkinnedVertex| (-((v.uv[0] - at.x) / 0.08).powi(2)).exp();
        let whole: Vec3 = card.iter().filter(|v| v.normal[2] > 0.0 && v.position[0] * p.x > 0.0).map(|v| Vec3::from(v.normal) * along(v)).sum();
        Some((p, whole.normalize_or(n)))
    };
    let near: Vec<[Vec3; 3]> = {
        let (low, high) = card.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(v.position.into()), h.max(v.position.into())));
        let (low, high) = (low - Vec3::splat(0.02), high + Vec3::splat(0.02));
        skin.iter().filter(|t| t.iter().any(|p| p.cmpge(low).all() && p.cmple(high).all())).copied().collect()
    };
    // The skin under a place of the card, looked for along the way the card faces.
    let sole = |at: Vec3, n: Vec3| near.iter().filter_map(|t| crosses(at + n * 0.012, -n, t)).filter(|d| (0.0..0.024).contains(d)).fold(None, |m: Option<f32>, d| Some(m.map_or(d, |m| m.min(d)))).map(|d| at + n * (0.012 - d));
    let BrowShape(_, ends, other, cells) = shape;
    let cell = |t: f32| {
        let at = (t * cells.len() as f32 - 0.5).clamp(0.0, cells.len() as f32 - 1.0);
        let (a, b, by) = (cells[at as usize], cells[(at as usize + 1).min(cells.len() - 1)], at.fract());
        Vec3::new(a.0, a.1, a.2).lerp(Vec3::new(b.0, b.1, b.2), by)
    };
    for side in 0..2u32 {
        // A place of the brow: `t` from the nose to the temple, `s` from its lower edge to its upper one.
        let uv = |t: f32, s: f32| {
            let c = cell(t);
            let (from, to, down) = if side == 0 { (ends.0, ends.1, 0.0) } else { *other };
            Vec2::new(from + (to - from) * t, c.x + (c.y - c.x) * s + down)
        };
        for i in 0..def.along * def.rows {
            let seed = side * 4096 + i;
            let t = ((i / def.rows) as f32 + chance(seed, 1)) / def.along as f32;
            let s = ((i % def.rows) as f32 + chance(seed, 2)) / def.rows as f32;
            // Where it stands up it starts low, or it would reach past the brow's upper edge.
            let stands = 1.0 - smooth(t / def.up_to);
            let root = s * (1.0 - 0.55 * stands);
            let (Some((at, n)), Some((back, _)), Some((on, _))) = (place(uv(t, root)), place(uv((t - 0.06).max(0.0), 0.5)), place(uv((t + 0.06).min(1.0), 0.5))) else { continue };
            let goes = (on - back - n * (on - back).dot(n)).normalize_or_zero();
            let up = n.cross(goes);
            let up = if up.y < 0.0 { -up } else { up };
            let turn = (def.up_deg * stands + def.meet_deg * (1.0 - 2.0 * s) * (1.0 - stands) + def.stray_deg * (2.0 * chance(seed, 3) - 1.0)).to_radians();
            let long = (def.long_mm.0 + (def.long_mm.1 - def.long_mm.0) * smooth(t / def.up_to)) * (0.75 + 0.5 * chance(seed, 4)) * (1.0 - 0.35 * smooth((t - 0.8) / 0.2)) * 0.001 * size;
            let first = points.len() as u32;
            let mut p = at;
            for k in 0..=PIECES {
                let along = k as f32 / PIECES as f32;
                // It bends over towards the temple on its way.
                let turn = turn * (1.0 - 0.35 * along);
                let way = goes * turn.cos() + up * turn.sin();
                if k > 0 {
                    p += way * (long / PIECES as f32);
                }
                let on_skin = sole(p, n).unwrap_or(p) + n * (def.lift_mm * 0.001 * smooth(along * 1.5) + 0.0001);
                let wide = way.cross(n).normalize_or_zero() * (def.wide_mm * 0.0005 * size);
                for (across, to) in [(0.0, -1.0), (1.0, 1.0)] {
                    let (at, uv) = (on_skin + wide * to, [across, along]);
                    hair.points.push(HairPoint { at, out: n, uv });
                    points.push(SkinnedVertex { position: at.to_array(), normal: n.to_array(), uv, joints: [joint, 0, 0, 0], weights: [65535, 0, 0, 0] });
                }
            }
            hair.strips.push(HairStrip { full: 1.0, first, pieces: PIECES, column: 0, coat: false, springs: 0, blunt: false, stands: 1.0 });
            full.push(cell(t).z);
        }
    }
    (hair, points, full)
}
