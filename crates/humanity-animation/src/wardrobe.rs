//! THE SHARED WARDROBE (2026-12-25; docs/design/character-animation.md section 16): the clothes of everybody
//! farther off than the near tier.
//!
//! A near person has a mesh of their own, about 6 MB of video memory each, so only the nearest sixteen do. Everybody
//! else is the shared body, and until now their clothes were painted on it: past fifteen metres a shoe was a bare foot
//! with its toes, in the colour of the shoe. A garment does not have to be made for each person, though. The shared
//! body carries its shape as shape targets, and so can a garment on it: each is sewn ONCE for a body, with the same
//! targets, and everybody who wears it draws the same points, shaped and moved by their own numbers.
//!
//! - `shared_garment`: a garment on the body as made, and how each of the body's shape targets moves it. It is placed
//!   by the very code that dresses a near person (`Sewn`), so somebody walking up keeps their clothes.
//! - `outfit`: which of the body's triangles still show under these garments, and which of the shoes' under the
//!   trousers. The body under cloth is not drawn at all: a person in the heaviest outfit of the ship is 48,056
//!   triangles, where the painted body was 27,860.
//!
//! What a near person has and these do not: the detail sliders' shape, hair of their own (it is painted on the head),
//! the space suit as cloth (painted too), the skin laid deeper at the openings of the clothes, and plates.

use humanity_core::skin_data::MorphDeltas;

use super::*;

/// Is this kind of garment worn from the shared wardrobe? The rest (hair, brows, lashes, the space suit) stays painted
/// on the shared body.
pub fn is_shared(kind: GarmentKind) -> bool {
    matches!(kind, GarmentKind::Clothes | GarmentKind::Shoes | GarmentKind::Gloves | GarmentKind::Hat)
}

/// A garment on a body as made, with the body's shape targets.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SharedGarment {
    pub vertices: Vec<SkinnedVertex>,
    /// How each of the body's shape targets moves them, in the body's own order.
    pub morphs: Vec<MorphDeltas>,
}

/// What shows of a body and its clothes when they are worn together.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Outfit {
    /// The triangles of each of the body's primitives that show, over that primitive's own vertices; None shows whole.
    pub body: Vec<Option<Vec<u32>>>,
    /// Each garment and its triangles that show, over its `SharedGarment::vertices`.
    pub worn: Vec<(usize, Vec<u32>)>,
    /// How much higher the shoes stand the person (metres on the body as made), and each foot's ankle and ball over
    /// the sole (`FootRig::in_shoes`).
    pub lift: f32,
    pub heel: [f32; 2],
    pub ball: [f32; 2],
}

/// Sew a garment for a body. None for a garment without a mesh.
pub fn shared_garment(body: &LoadedBody, base: &BodyBase, look: &LookLibrary, humanoid: &HumanoidDef, g: usize) -> Option<SharedGarment> {
    let gar = look.garments.get(g).filter(|x| is_shared(x.def.kind) && !x.data.drawn.is_empty())?;
    let sewn_on = |at: &[[f32; 3]], skeleton: &Skeleton| -> Vec<SkinnedVertex> {
        let placed = gar.data.place(at);
        let legs = leg_pairs(skeleton, humanoid);
        let hang = Hang::new(skeleton, humanoid, &legs);
        let sewn = Sewn::new(gar, &placed, hang.as_ref(), &legs);
        let sides: &[bool] = if gar.def.two_sided { &[false, true] } else { &[false] };
        sides.iter().flat_map(|&flip| (0..gar.data.drawn.len()).map(move |k| (k, flip))).map(|(k, flip)| sewn.vertex(k, flip)).collect()
    };
    let vertices = sewn_on(&base.positions, &body.skeleton);
    let morphs = base
        .targets
        .iter()
        .enumerate()
        .map(|(t, moves)| {
            let mut at = base.positions.clone();
            for &(vi, d) in moves {
                if let Some(p) = at.get_mut(vi as usize) {
                    *p = (Vec3::from(*p) + Vec3::from(d)).to_array();
                }
            }
            let shaped = body.reshaped(&[(t, 1.0)]);
            let moved = sewn_on(&at, shaped.as_ref().unwrap_or(&body.skeleton));
            let by = |of: fn(&SkinnedVertex) -> [f32; 3]| moved.iter().zip(&vertices).map(|(a, b)| (Vec3::from(of(a)) - Vec3::from(of(b))).to_array()).collect();
            MorphDeltas { positions: by(|v| v.position), normals: by(|v| v.normal) }
        })
        .collect();
    Some(SharedGarment { vertices, morphs })
}

/// What shows of `body` in `garments` (indices into `LookLibrary::garments`; those that are not shared are left out).
pub fn outfit(body: &LoadedBody, base: &BodyBase, look: &LookLibrary, humanoid: &HumanoidDef, garments: &[usize]) -> Outfit {
    let skin: Vec<Vec3> = base.positions.iter().map(|&p| Vec3::from(p)).collect();
    let skin_n = outward(&skin, &skin_triangles(body, base));
    let worn: Vec<(usize, &Garment, Vec<[f32; 3]>)> = garments
        .iter()
        .filter_map(|&g| look.garments.get(g).map(|gar| (g, gar)))
        .filter(|(_, gar)| is_shared(gar.def.kind) && !gar.data.drawn.is_empty())
        .map(|(g, gar)| (g, gar, gar.data.place(&base.positions)))
        .collect();
    let mut hidden = vec![false; skin.len()];
    let mut clothes: Vec<Cloth> = Vec::new();
    for (_, gar, at) in &worn {
        gar.hide_listed(&look.shared.regions, &mut hidden);
        let cloth = Cloth::new(gar, at, 0);
        gar.hide_under(&cloth, &look.shared.regions, &skin, &skin_n, &mut hidden);
        if gar.def.kind == GarmentKind::Clothes {
            clothes.push(cloth);
        }
    }
    let mut first = 0usize;
    let shows = body
        .model
        .primitives
        .iter()
        .map(|prim| {
            let shows = |tri: &&[u32]| !tri.iter().any(|&k| base.left_out(first + k as usize, &hidden));
            let kept: Vec<u32> = prim.indices.chunks_exact(3).filter(shows).flatten().copied().collect();
            first += prim.vertices.len();
            (kept.len() < prim.indices.len()).then_some(kept)
        })
        .collect();
    let mut out = Outfit { body: shows, ..Default::default() };
    // The shoes' vertices as they stand on the feet, for the soles.
    let mut shoes = SkinnedModelData::default();
    for (g, gar, at) in &worn {
        let under = if gar.ends_a_limb() {
            let points: Vec<Vec3> = at.iter().map(|&p| Vec3::from(p)).collect();
            let sewn = Sewn::new(gar, at, None, &[]);
            // (Only a shoe has a sole.)
            if gar.def.kind == GarmentKind::Shoes {
                shoes.primitives.push(SkinnedPrimitiveData { material: String::new(), vertices: (0..gar.data.drawn.len()).map(|k| sewn.vertex(k, false)).collect(), indices: Vec::new(), morphs: Vec::new() });
            }
            under_the_clothes(&points, &outward(&points, &gar.cloth()), &clothes)
        } else {
            vec![false; at.len()]
        };
        let mut indices: Vec<u32> = gar.data.indices.chunks_exact(3).filter(|t| !t.iter().any(|&k| under[gar.data.drawn[k as usize].0 as usize])).flatten().copied().collect();
        if gar.def.two_sided {
            // The back of every triangle, wound the other way over the second half of the vertices.
            let n = gar.data.drawn.len() as u32;
            for i in (0..indices.len()).step_by(3) {
                indices.extend_from_slice(&[indices[i] + n, indices[i + 2] + n, indices[i + 1] + n]);
            }
        }
        out.worn.push((*g, indices));
    }
    if let (Some(rig), false) = (FootRig::new(&body.skeleton, humanoid), shoes.primitives.is_empty()) {
        // They stand on their shoes and what shows of their feet, as a near person does: a heel inside a shoe may
        // reach below its sole.
        let firsts: Vec<usize> = body.model.primitives.iter().scan(0, |next, p| {
            let first = *next;
            *next += p.vertices.len();
            Some(first)
        }).collect();
        let shod: [Vec<Vec3>; 2] = std::array::from_fn(|side| {
            let shows = |&&(p, k): &&(usize, usize)| base.sole(firsts[p] + k).is_some_and(|vi| !hidden[vi as usize]);
            let skin = body.foot_vertices[side].iter().filter(shows).map(|&(p, k)| body.model.primitives[p].vertices[k].position);
            let shoe = feet_of(&shoes, &rig)[side].iter().map(|&(p, k)| shoes.primitives[p].vertices[k].position).collect::<Vec<_>>();
            skin.chain(shoe).map(Vec3::from).collect()
        });
        let (heel, ball) = (rig.heel_h, rig.ball_h);
        let (in_shoes, lift) = rig.with_soles(&body.skeleton, &shod);
        out.lift = lift;
        out.heel = [0, 1].map(|i| in_shoes.heel_h[i] - heel[i]);
        out.ball = [0, 1].map(|i| in_shoes.ball_h[i] - ball[i]);
    }
    out
}
