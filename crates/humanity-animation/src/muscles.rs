//! How a person's skin moves when a muscle grows or shrinks (docs/design/bodies-from-bones.md, rung 1),
//! worked out once for each body when the library loads: for each value a look can carry
//! (`BodyRecipe::value_ids`), the base vertices it moves and by how much at full. `look::build_person`
//! adds them to the face and body sliders' movement, so the fold guard, the clothes, the skeleton and the
//! normals treat both alike, and a frame costs nothing.
//!
//! A person keeps the MakeHuman surface: skin made of blended round shapes looks like clay, and
//! everybody notices a wrong human. So where MakeHuman's artists made a muscle's shape by hand, the
//! recipe's strands only DIVIDE it (the front of the arm from the back, the left of the chest from the
//! right), and all of a shape's muscles together at full are that shape exactly. Where they made none
//! (the neck, and from the neck to the shoulders), the strands push the skin outward themselves.

use glam::Vec3;
use humanity_core::body_recipe::{BodyRecipe, Place, SkinMove};
use humanity_core::look_data::{BaseShared, BodyBase, DetailTargets, DETAIL_UNIT_M};
use humanity_core::skin_data::SkinnedModelData;

use crate::humanoid::HumanoidDef;
use crate::skeleton::Skeleton;

/// One value's movement of the skin: base vertices and metres at -1 (`low`) and at 1 (`high`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MuscleMoves {
    pub id: String,
    pub low: Vec<(u32, Vec3)>,
    pub high: Vec<(u32, Vec3)>,
}

/// How often the skin's outward directions and a push's strength are evened out over their neighbours:
/// without it every bump of the mesh is pushed its own way and the skin comes out lumpy.
const EVEN_NORMALS: usize = 12;
const EVEN_PUSH: usize = 10;
/// A garment's fitting points hang off the body's skin: one this near moves with its nearest skin (metres).
const HELPER_REACH_M: f32 = 0.06;
/// Movement smaller than this is none (metres).
const STILL_M: f32 = 2.0e-5;

/// A strand on this body: its two ends and its thickness.
type Strand = (Vec3, Vec3, f32);

/// How far a point is from the nearest of these strands, in thicknesses.
fn away(strands: &[Strand], p: Vec3) -> f32 {
    strands
        .iter()
        .map(|&(a, b, r)| {
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1.0e-12)).clamp(0.0, 1.0);
            (p - a - d * t).length() / r
        })
        .fold(f32::MAX, f32::min)
}

/// A muscle's say over a point that far away, beside the other muscles of the same shape.
fn say(away: f32) -> f32 {
    1.0 / (away.powi(4) + 1.0e-4)
}

/// The skin's neighbours by base vertex (the drawn body's triangles) and its outward directions, evened.
struct Surface {
    drawn: Vec<u32>,
    around: Vec<Vec<u32>>,
    out: Vec<Vec3>,
}

impl Surface {
    fn new(model: &SkinnedModelData, base: &BodyBase) -> Self {
        let nb = base.positions.len();
        let (mut around, mut out) = (vec![Vec::new(); nb], vec![Vec3::ZERO; nb]);
        let mut g = 0usize;
        for prim in &model.primitives {
            for tri in prim.indices.chunks_exact(3) {
                let (Some(a), Some(b), Some(c)) = (base.sole(g + tri[0] as usize), base.sole(g + tri[1] as usize), base.sole(g + tri[2] as usize)) else { continue };
                let at = |k: u32| Vec3::from(base.positions[k as usize]);
                let n = (at(b) - at(a)).cross(at(c) - at(a));
                for (k, x, y) in [(a, b, c), (b, c, a), (c, a, b)] {
                    out[k as usize] += n;
                    around[k as usize].extend([x, y]);
                }
            }
            g += prim.vertices.len();
        }
        for l in &mut around {
            l.sort_unstable();
            l.dedup();
        }
        let drawn: Vec<u32> = (0..nb as u32).filter(|&v| !around[v as usize].is_empty()).collect();
        let mut s = Surface { drawn, around, out };
        let mut out = std::mem::take(&mut s.out);
        s.even(&mut out, EVEN_NORMALS);
        s.out = out.into_iter().map(Vec3::normalize_or_zero).collect();
        s
    }

    /// Each value halfway to its neighbours' mean, `times` over.
    fn even<T: Copy + Default + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(&self, values: &mut Vec<T>, times: usize) {
        for _ in 0..times {
            let was = values.clone();
            for &v in &self.drawn {
                let near = &self.around[v as usize];
                let sum = near.iter().fold(T::default(), |s, &k| s + was[k as usize]);
                values[v as usize] = was[v as usize] * 0.5 + sum * (0.5 / near.len() as f32);
            }
        }
    }
}

/// Finds a recipe's places on one body.
pub struct Placer<'a> {
    skeleton: &'a Skeleton,
    humanoid: &'a HumanoidDef,
    /// The recipe's metres times this are this body's.
    pub scale: f32,
}

impl<'a> Placer<'a> {
    pub fn new(recipe: &BodyRecipe, skeleton: &'a Skeleton, humanoid: &'a HumanoidDef) -> Result<Self, String> {
        let mut p = Self { skeleton, humanoid, scale: 1.0 };
        p.scale = p.joint("head")?.y / recipe.head_m;
        Ok(p)
    }

    fn joint(&self, role: &str) -> Result<Vec3, String> {
        self.skeleton.joint_by_role(self.humanoid, role).map(|j| self.skeleton.rest_position(j)).ok_or_else(|| format!("bone {role}, which this body does not have"))
    }

    /// `side`: 1 the left (+X), -1 its mirror image.
    pub fn place(&self, p: &Place, side: f32) -> Result<Vec3, String> {
        let bone = |b: &str| self.joint(&if side < 0.0 { b.replacen("left", "right", 1) } else { b.to_string() });
        let (a, b) = (bone(&p.bone)?, bone(&p.toward)?);
        Ok(a + (b - a) * p.at + Vec3::new(p.off.0 * side, p.off.1, p.off.2) * self.scale)
    }
}

/// Every value's movement on one body. Errs on a bone or a shape the recipe names that is not there.
pub fn muscle_moves(recipe: &BodyRecipe, details: &DetailTargets, shared: &BaseShared, model: &SkinnedModelData, base: &BodyBase, skeleton: &Skeleton, humanoid: &HumanoidDef) -> Result<Vec<MuscleMoves>, String> {
    let at = |v: u32| Vec3::from(base.positions[v as usize]);
    let placer = Placer::new(recipe, skeleton, humanoid)?;
    let (scale, place) = (placer.scale, |p: &Place, side: f32| placer.place(p, side));
    // The strands of each value, and for each value its muscle. The left is +X.
    let mut out: Vec<MuscleMoves> = Vec::new();
    let mut strands: Vec<Vec<Strand>> = Vec::new();
    let mut of: Vec<usize> = Vec::new();
    for (mi, m) in recipe.muscles.iter().enumerate() {
        let one = |side: f32| -> Result<Vec<Strand>, String> { m.strands.iter().map(|s| Ok((place(&s.from, side)?, place(&s.to, side)?, s.radius * scale))).collect::<Result<_, String>>().map_err(|e| format!("muscle {}: {e}", m.id)) };
        let (left, right) = (one(1.0)?, one(-1.0)?);
        for (id, s) in m.value_ids().into_iter().zip(if m.paired { vec![left, right] } else { vec![left.into_iter().chain(right).collect()] }) {
            out.push(MuscleMoves { id, ..Default::default() });
            strands.push(s);
            of.push(mi);
        }
    }
    // The hand-made shapes, each divided between the muscles that name it.
    let mut shapes: Vec<&str> = recipe.muscles.iter().filter_map(|m| if let SkinMove::Sculpt(n) = &m.skin { Some(n.as_str()) } else { None }).collect();
    shapes.sort_unstable();
    shapes.dedup();
    for shape in shapes {
        let named = |v: usize| matches!(&recipe.muscles[of[v]].skin, SkinMove::Sculpt(n) if n == shape);
        let mut found = false;
        for (side, prefix) in [(None, ""), (Some(1.0f32), "l-"), (Some(-1.0), "r-")] {
            // A one-sided shape belongs to that side's muscles.
            let takers: Vec<usize> = (0..out.len()).filter(|&v| named(v) && side.is_none_or(|s| strands[v].iter().any(|(a, _, _)| a.x * s > 0.0))).collect();
            for (grows, end) in [(true, "incr"), (false, "decr")] {
                let Some(t) = details.index(&format!("{prefix}{shape}-{end}")) else { continue };
                found = true;
                for &(v, d) in &details.targets[t].1 {
                    let says: Vec<f32> = takers.iter().map(|&k| say(away(&strands[k], at(v)))).collect();
                    let all: f32 = says.iter().sum();
                    for (&k, s) in takers.iter().zip(&says) {
                        let d = Vec3::new(d[0] as f32, d[1] as f32, d[2] as f32) * (DETAIL_UNIT_M * s / all);
                        if d.length() > STILL_M {
                            (if grows { &mut out[k].high } else { &mut out[k].low }).push((v, d));
                        }
                    }
                }
            }
        }
        if !found {
            return Err(format!("it names the shape {shape:?}, which makehuman_details.bin does not have"));
        }
    }
    // The ones that push the skin themselves.
    if recipe.muscles.iter().any(|m| matches!(m.skin, SkinMove::Push { .. })) {
        let skin = Surface::new(model, base);
        // The skeleton's own points stay: a thicker neck moves no joint.
        let joints: std::collections::HashSet<u32> = shared.joint_verts.iter().flatten().copied().collect();
        // The head's own skin stays as well: pushed along evened directions the ears folded over
        // themselves (30 triangles turned over on the male body with every muscle at full, 2026-12-24).
        let head: Vec<u8> = ["head", "scalp"].iter().filter_map(|r| shared.region(r)).collect();
        let loose: Vec<u32> = (0..base.positions.len() as u32).filter(|v| skin.around[*v as usize].is_empty() && !joints.contains(v)).collect();
        for (v, moves) in out.iter_mut().enumerate() {
            let SkinMove::Push { grow, shrink } = recipe.muscles[of[v]].skin else { continue };
            let mut push = vec![0.0f32; base.positions.len()];
            for &k in skin.drawn.iter().filter(|&&k| !head.contains(&shared.regions[k as usize])) {
                let x = (1.0 - away(&strands[v], at(k))).clamp(0.0, 1.0);
                push[k as usize] = x * x * (3.0 - 2.0 * x);
            }
            skin.even(&mut push, EVEN_PUSH);
            let most = push.iter().copied().fold(0.0f32, f32::max);
            if most <= 0.0 {
                return Err(format!("muscle {}: no skin lies within its strands", recipe.muscles[of[v]].id));
            }
            let mut there: Vec<(u32, Vec3)> = skin.drawn.iter().map(|&k| (k, skin.out[k as usize] * (push[k as usize] / most))).filter(|(_, d)| d.length() * grow * scale > STILL_M).collect();
            // The clothes' fitting points move with the skin nearest to them.
            let on_skin = there.len();
            for &h in loose.iter().filter(|&&h| away(&strands[v], at(h)) < 1.5) {
                let near = there[..on_skin].iter().map(|&(k, d)| (at(k).distance_squared(at(h)), d)).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, d)) = near.filter(|(d2, _)| *d2 < HELPER_REACH_M * HELPER_REACH_M) {
                    there.push((h, d));
                }
            }
            moves.high = there.iter().map(|&(k, d)| (k, d * (grow * scale))).collect();
            moves.low = there.iter().map(|&(k, d)| (k, d * (-shrink * scale))).collect();
        }
    }
    Ok(out)
}
