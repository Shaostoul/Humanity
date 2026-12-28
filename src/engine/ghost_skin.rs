//! THE GHOST'S SKIN AS POINTS THINGS COME OFF (2026-12-26, docs/design/bodies-from-bones.md; the operator: "Let's have all the
//! skin surface be the emitters"). A thousand spots of what the person wears and of their bare skin, chosen once for the mesh
//! they have and stood with it every frame. The sparks (engine/ghost.rs) and the star smoke leave from the same ones.
//!
//! HOW THEY ARE CHOSEN. Several times as many are laid out by area over the triangles, and of those the one farthest from
//! all taken so far is taken next. So they lie evenly whatever the mesh is cut like, two layers lying on each other count
//! once, and the first hundred are spread as evenly as the whole thousand.

use glam::{Mat4, Vec3};
use humanity_animation::library::LoadedBody;
use humanity_animation::look::{GarmentKind, LookLibrary, Part};
use humanity_core::skin_data::SkinnedModelData;

use super::anchor_probe::{reshaped, skinned};

/// How many points there are.
pub(crate) const POINTS: usize = 1000;
/// Laid out for each that is taken.
const TO_CHOOSE_FROM: usize = 5;

/// A point of the ghost's skin or of what it wears, this frame. Point k stays on one spot of the body until the person
/// changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinPoint {
    /// Metres from its eyes, in the world's directions.
    pub at: Vec3,
    /// Away from the body, of length 1.
    pub out: Vec3,
    /// Metres a second against its eyes: its bones and its turning, without the flight.
    pub moves: Vec3,
    /// How much of the ghost is there at this spot, 0 to 1: from its own eyes only its hands and forearms are.
    pub there: f32,
}

/// One spot: how much of each corner of its triangle it is, and 1 or -1 for which way round the triangle is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    shares: [f32; 3],
    round: f32,
}

/// The spots of one person's mesh.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Spots {
    /// The mesh they were chosen on.
    pub key: u64,
    /// Three for each spot: primitive and vertex.
    corners: Vec<(usize, usize)>,
    spots: Vec<Spot>,
    /// The whole surface they stand for, square metres at the mesh's own size.
    pub m2: f32,
}

/// Whether a piece of a person is skin, hair or something worn: no eyes, no brows, no lashes. (The hair is in it since 2026-12-28: a ghost all of
/// smoke has the outline its person has.)
pub(crate) fn gives_off(part: Part, body: &LoadedBody, look: Option<&LookLibrary>) -> bool {
    match part {
        Part::Region(r) => body.def.regions.get(r).is_some_and(|r| r.finish != "eye" && r.material != "brows"),
        Part::Garment(g) | Part::Legs(g) => {
            look.and_then(|l| l.garments.get(g)).is_some_and(|g| !matches!(g.def.kind, GarmentKind::Brows | GarmentKind::Lashes))
        }
        Part::Ply(..) => true,
    }
}

impl Spots {
    /// Choose them on a mesh at rest, on the primitives `of` names.
    pub(crate) fn choose(key: u64, model: &SkinnedModelData, weights: &[(usize, f32)], of: impl Fn(usize) -> bool) -> Self {
        // Every triangle with the area up to its end.
        let (mut tris, mut m2) = (Vec::<([(usize, usize); 3], [Vec3; 3], f64)>::new(), 0.0_f64);
        for (pi, prim) in model.primitives.iter().enumerate().filter(|(pi, _)| of(*pi)) {
            for t in prim.indices.chunks_exact(3) {
                let [Some(a), Some(b), Some(c)] = [t[0], t[1], t[2]].map(|vi| reshaped(prim, vi as usize, weights)) else { continue };
                let area = (b - a).cross(c - a).length() * 0.5;
                if area > 0.0 {
                    m2 += f64::from(area);
                    tris.push(([t[0], t[1], t[2]].map(|vi| (pi, vi as usize)), [a, b, c], m2));
                }
            }
        }
        let mut chosen = Spots { key, m2: m2 as f32, ..Default::default() };
        if tris.is_empty() {
            return chosen;
        }
        let many = POINTS * TO_CHOOSE_FROM;
        let laid: Vec<(usize, [f32; 3], Vec3)> = (0..many)
            .map(|k| {
                let upto = (k as f64 + 0.5) / many as f64 * m2;
                let t = tris.partition_point(|t| t.2 < upto).min(tris.len() - 1);
                // (Two steps that never fall into a pattern together.)
                let (u, v) = ((k as f32 * 0.754_877_7).fract(), (k as f32 * 0.569_840_3).fract());
                let (u, v) = if u + v > 1.0 { (1.0 - u, 1.0 - v) } else { (u, v) };
                let shares = [1.0 - u - v, u, v];
                let [a, b, c] = tris[t].1;
                (t, shares, a * shares[0] + b * shares[1] + c * shares[2])
            })
            .collect();
        let mut away = vec![f32::MAX; many];
        let mut next = 0;
        for _ in 0..POINTS {
            let (t, shares, at) = laid[next];
            let (corners, [a, b, c], _) = tris[t];
            let normal: Vec3 = corners.iter().map(|&(pi, vi)| Vec3::from(model.primitives[pi].vertices[vi].normal)).sum();
            let round = if (b - a).cross(c - a).dot(normal) < 0.0 { -1.0 } else { 1.0 };
            chosen.corners.extend(corners);
            chosen.spots.push(Spot { shares, round });
            let mut farthest = -1.0;
            for (i, (far, one)) in away.iter_mut().zip(&laid).enumerate() {
                *far = far.min(one.2.distance_squared(at));
                if *far > farthest {
                    (farthest, next) = (*far, i);
                }
            }
        }
        chosen
    }

    /// Where they stand on the posed body, and the way out of it at each: from its eyes, in the world's directions.
    pub(crate) fn stand(&self, model: &SkinnedModelData, weights: &[(usize, f32)], rows: &[[f32; 4]], from_eyes: &Mat4) -> Vec<[Vec3; 2]> {
        let corners = skinned(model, &self.corners, weights, rows, from_eyes, 1);
        corners
            .chunks_exact(3)
            .zip(&self.spots)
            .map(|(c, s)| {
                let out = (c[1] - c[0]).cross(c[2] - c[0]) * s.round;
                [c[0] * s.shares[0] + c[1] * s.shares[1] + c[2] * s.shares[2], out.normalize_or(Vec3::Y)]
            })
            .collect()
    }
}
