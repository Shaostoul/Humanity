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
//! - `shared_hair`: their hair (2026-12-28; until then painted on the head, so that long hair was gone past fifteen metres):
//!   the same style from the same recipe with fewer and wider strips (`far` in hair.ron), and the scalp it grows out of.
//!
//! What a near person has and these do not: the detail sliders' shape, brows and lashes (painted), hair that swings, the
//! space suit as cloth (painted too), the skin laid deeper at the openings of the clothes, and plates.

use humanity_core::skin_data::MorphDeltas;

use super::*;

/// Is this kind of garment worn from the shared wardrobe as part of an outfit? Hair is there too, by itself (`shared_hair`);
/// the rest (brows, lashes, the space suit) stays painted on the shared body.
pub fn is_shared(kind: GarmentKind) -> bool {
    matches!(kind, GarmentKind::Clothes | GarmentKind::Shoes | GarmentKind::Gloves | GarmentKind::Hat | GarmentKind::Pack)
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
    Some(sewn_for_all(body, base, humanoid, gar, if gar.def.two_sided { &[false, true] } else { &[false] }))
}

fn sewn_for_all(body: &LoadedBody, base: &BodyBase, humanoid: &HumanoidDef, gar: &Garment, sides: &[bool]) -> SharedGarment {
    let sewn_on = |at: &[[f32; 3]], skeleton: &Skeleton| -> Vec<SkinnedVertex> {
        let placed = gar.data.place(at);
        let legs = leg_pairs(skeleton, humanoid);
        let hang = Hang::new(skeleton, humanoid, &legs);
        let sewn = Sewn::new(gar, &placed, hang.as_ref(), &legs);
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
    SharedGarment { vertices, morphs }
}

/// Triangles over a garment's own vertices with, for one that is seen from both sides, the back of each: wound the other way over
/// the second half of the vertices.
fn both_sides(gar: &Garment, mut indices: Vec<u32>) -> Vec<u32> {
    if gar.def.two_sided {
        let n = gar.data.drawn.len() as u32;
        for i in (0..indices.len()).step_by(3) {
            indices.extend_from_slice(&[indices[i] + n, indices[i + 2] + n, indices[i + 1] + n]);
        }
    }
    indices
}

/// The hair of everybody past the near tier: one mesh for all who wear a style on a body, with the scalp it grows out of.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SharedHair {
    pub made: SharedGarment,
    /// Triangles over `made`: the hair; the scalp under it, in the hair's color; and the skin outside the hairline, which the
    /// body's own painted hair would cover.
    pub hair: Vec<u32>,
    pub scalp: Vec<u32>,
    pub skin: Vec<u32>,
}

/// The primitives of a shared body that are its painted hair (which its own hair takes the place of) and its skin.
pub fn painted_hair(body: &LoadedBody) -> Option<(usize, usize)> {
    let of = |material: &str| body.primitive_regions.iter().position(|&r| body.def.regions[r].material == material);
    Some((of("hair")?, of("skin")?))
}

/// The most points and indices one garment of hair takes on this body (`shared_hair`).
pub fn shared_hair_size(body: &LoadedBody, look: &LookLibrary, gar: &Garment) -> (usize, usize) {
    let own = if gar.grown.is_some() { look.hair.far.size() } else { (gar.data.drawn.len(), gar.data.indices.len() * 2) };
    // (Half as much again as the painted hair: cut along the hairline it has more points.)
    let scalp = painted_hair(body).map_or((0, 0), |(k, _)| (body.model.primitives[k].vertices.len() * 3 / 2, body.model.primitives[k].indices.len() * 3 / 2));
    (own.0 + scalp.0, own.1 + scalp.1)
}

/// Grow or place the hair `g` on a body as made, with these slider values and under this hat, as it is drawn from far off.
pub fn shared_hair(body: &LoadedBody, base: &BodyBase, look: &LookLibrary, humanoid: &HumanoidDef, g: usize, detail: &BTreeMap<String, f32>, hat: Option<usize>) -> Option<SharedHair> {
    let gar = look.garments.get(g).filter(|x| x.def.kind == GarmentKind::Hair)?;
    let mut out = SharedHair::default();
    let skin: Vec<Vec3> = base.positions.iter().map(|&p| Vec3::from(p)).collect();
    let hats: Vec<usize> = hat.into_iter().filter(|&h| look.garments.get(h).is_some_and(Garment::has_crown)).collect();
    let placed: Vec<Vec<[f32; 3]>> = hats.iter().map(|&h| look.garments[h].data.place(&base.positions)).collect();
    if let Some(style) = gar.grown {
        let hidden = vec![false; skin.len()];
        let (hair, moves, _, _) = grow_hair(look, humanoid, &body.skeleton, (detail, &hats), style, (&skin, &skin, &skin_triangles(body, base)), &hidden, &[], &placed, &[], Some(&look.hair.far));
        out.made.vertices = hair.points.iter().map(|p| {
            let (joints, weights) = moves(p.at);
            SkinnedVertex { position: p.at.to_array(), normal: p.out.to_array(), uv: p.uv, joints, weights }
        }).collect();
        out.hair = hair.triangles.iter().flat_map(|t| [t[0], t[1], t[2], t[0], t[2], t[1]]).collect();
        out.made.morphs = follows(body, base, look, &out.made.vertices);
    } else {
        // (Its two sides share their points, as grown hair's do: from afar nobody sees that the inside is lit as the outside is, and a
        // point carries fifteen shapes of the body.)
        out.made = sewn_for_all(body, base, humanoid, gar, &[false]);
        let joint = body.skeleton.joint_by_role(humanoid, "head").map(|j| body.skeleton.rest_position(j));
        if let Some((crown, head, most)) = super::crown_on(look, joint, &hats, &placed, (&skin, &skin_triangles(body, base))) {
            out.made.vertices.iter_mut().for_each(|v| v.position = crown.press(Vec3::from(v.position), &head, most).to_array());
        }
        out.hair = gar.data.indices.chunks_exact(3).flat_map(|t| [t[0], t[1], t[2], t[0], t[2], t[1]]).collect();
    }
    if let Some((painted, _)) = painted_hair(body) {
        // The painted hair is a shell 6 mm off the scalp: under hair it lies on it, as on somebody near (`build_person`).
        let first: usize = body.model.primitives[..painted].iter().map(|p| p.vertices.len()).sum();
        let prim = &body.model.primitives[painted];
        let of = |k: usize| base.sole(first + k).map(|vi| vi as usize);
        let mut verts: Vec<SkinnedVertex> = prim.vertices.iter().enumerate().map(|(k, v)| SkinnedVertex { position: of(k).map_or(v.position, |vi| base.positions[vi]), ..*v }).collect();
        let values = hair_recipe::HairValues::of(detail);
        let inside = |k: usize| of(k).filter(|_| gar.grown.is_some()).map_or(1.0, |vi| crate::hair::inside(&look.hair, Vec3::from(look.shared.raw[vi]), &values) - HAIRED_M);
        let deep: Vec<f32> = (0..verts.len()).map(inside).collect();
        let crate::look::Cut { more: scalp, less: skin, .. } = cut_along(&mut verts, &prim.indices, &deep);
        let from = out.made.vertices.len() as u32;
        (out.scalp, out.skin) = (scalp.iter().map(|i| i + from).collect(), skin.iter().map(|i| i + from).collect());
        for (all, more) in out.made.morphs.iter_mut().zip(follows(body, base, look, &verts)) {
            all.positions.extend(more.positions);
            all.normals.extend(more.normals);
        }
        out.made.vertices.extend(verts);
    }
    Some(out)
}

/// How each of the body's shape targets moves points that lie about its head and shoulders: as it moves the skin next to them.
fn follows(body: &LoadedBody, base: &BodyBase, look: &LookLibrary, points: &[SkinnedVertex]) -> Vec<MorphDeltas> {
    let about: Vec<u8> = ["scalp", "head", "neck", "torso", "upper_arms"].iter().filter_map(|r| look.shared.region(r)).collect();
    let mut skin: Vec<u32> = skin_triangles(body, base).into_iter().flatten().filter(|&v| look.shared.regions.get(v as usize).is_some_and(|r| about.contains(r))).collect();
    skin.sort_unstable();
    skin.dedup();
    // The four nearest, each by how near it is.
    let next: Vec<[(u32, f32); 4]> = points.iter().map(|p| {
        let mut four = [(u32::MAX, f32::MAX); 4];
        for &v in &skin {
            let d = Vec3::from(base.positions[v as usize]).distance_squared(Vec3::from(p.position));
            if d < four[3].1 {
                four[3] = (v, d);
                four.sort_by(|a, b| a.1.total_cmp(&b.1));
            }
        }
        let near = four.map(|(v, d)| (v, if v == u32::MAX { 0.0 } else { 1.0 / (d + 1.0e-6) }));
        let all: f32 = near.iter().map(|x| x.1).sum::<f32>().max(1.0e-9);
        near.map(|(v, by)| (v, by / all))
    }).collect();
    base.targets.iter().map(|moves| {
        let mut skin = vec![Vec3::ZERO; base.positions.len()];
        for &(vi, d) in moves {
            if let Some(s) = skin.get_mut(vi as usize) {
                *s = Vec3::from(d);
            }
        }
        let by = |four: &[(u32, f32); 4]| four.iter().filter(|x| x.0 != u32::MAX).map(|&(v, by)| skin[v as usize] * by).sum::<Vec3>().to_array();
        MorphDeltas { positions: next.iter().map(by).collect(), normals: vec![[0.0; 3]; points.len()] }
    }).collect()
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
        gar.hide_listed(&look.shared.regions, &skin, &mut hidden);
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
        let indices: Vec<u32> = gar.data.indices.chunks_exact(3).filter(|t| !t.iter().any(|&k| under[gar.data.drawn[k as usize].0 as usize])).flatten().copied().collect();
        out.worn.push((*g, both_sides(gar, indices)));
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
