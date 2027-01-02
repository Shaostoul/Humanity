//! BONES CLOSE UNDER THE SKIN (docs/design/bodies-from-bones.md, "Bones and muscles under the skin"): a collarbone is 12 to 15 mm wide and the
//! body's points lie 18 mm apart, so it cannot be a shape of the body. It is a line in the recipe (`bones` in
//! `data/characters/recipes/person.ron`), and the finer skin (`finer`) rises over it.
//!
//! Worked out once for a body: for each of its points how far beside the line it lies, how far along it, and whether the line runs behind the
//! skin there at all. Between two points these go in proportion, so a new point of the finer skin knows its own, whatever the sliders did.

use crate::library::LoadedBody;
use crate::muscles::Placer;
use glam::{Vec3, Vec4};
use humanity_core::body_recipe::{BodyRecipe, BoneLine};
use humanity_core::look_data::BodyBase;

/// Between two of a line's places it is drawn in this many pieces.
const PIECES: usize = 12;
/// Skin this near the hem of swimwear, and nearer, stays as it is under the cloth; from the second number on the bone shows whole (metres).
const HEM_M: (f32, f32) = (0.006, 0.02);

/// One line on one body.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Its numbers, in metres on this body.
    pub bone: BoneLine,
    /// For each base vertex: metres beside it (above 0 the side `above` is for), how far along (0 to 1, past either end too), and its say (0 to
    /// 1: whether the line runs behind the skin there).
    pub field: Vec<Vec4>,
    /// The regions of the body its ridge runs through: it shows only where all of them are bare.
    pub regions: Vec<u8>,
}

fn ramp(x: f32, from: f32, to: f32) -> f32 {
    ((x - from) / (to - from)).clamp(0.0, 1.0)
}

impl Line {
    /// How far the skin stands out at a point with these numbers (`field`), metres: a ridge, a hollow above it and a shallower one below.
    pub fn lift(&self, f: Vec4) -> f32 {
        let (b, [side, along, say, _]) = (&self.bone, f.to_array());
        if say <= 0.0 {
            return 0.0;
        }
        let bell = |x: f32, wide: f32| (-(x / wide).powi(2)).exp();
        let ridge = b.out * bell(side, b.wide);
        let above = b.above * bell(side - 2.3 * b.wide, 1.5 * b.wide) * bell(along - b.hollow.0, b.hollow.1);
        let below = b.below * bell(side + 2.2 * b.wide, 1.4 * b.wide);
        say * ramp(along, -b.ends.0, b.ends.0) * ramp(1.0 - along, 0.0, b.ends.1) * (ridge - above - below)
    }

    /// Whether it shows on somebody: bare skin over all of it.
    pub fn bare(&self, of: &[bool]) -> bool {
        self.regions.iter().all(|&r| of.get(r as usize) == Some(&true))
    }

    /// How much of it shows on somebody of this shape (`PersonInputs::shape`): more on the thin, less on the heavy.
    pub fn shows(&self, names: &[String], shape: &[(usize, f32)]) -> f32 {
        let share = |end: &str| shape.iter().filter(|(t, _)| names.get(*t).is_some_and(|n| n.ends_with(end))).map(|(_, w)| w).sum::<f32>().clamp(0.0, 1.0);
        1.0 + (self.bone.thin - 1.0) * share("weight_min") + (self.bone.heavy - 1.0) * share("weight_max")
    }

    /// Whether the skin has to be finer at a point with these numbers than elsewhere.
    pub fn near(&self, f: Vec4) -> bool {
        f.z > 0.0 && f.x.abs() < 3.0 * self.bone.wide && (-self.bone.ends.0..=1.0).contains(&f.y)
    }
}

/// A smooth way through the places (Catmull and Rom's).
fn way(places: &[Vec3]) -> Vec<Vec3> {
    let at = |i: isize| places[i.clamp(0, places.len() as isize - 1) as usize];
    let mut out = Vec::with_capacity(places.len() * PIECES);
    for i in 0..places.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..PIECES {
            let t = k as f32 / PIECES as f32;
            out.push((b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5);
        }
    }
    out.push(at(places.len() as isize - 1));
    out
}

/// Every line of the recipe on this body, the left side's and its mirror image in one. `out`: where the skin faces at each base vertex.
pub fn lines(recipe: &BodyRecipe, placer: &Placer, base: &BodyBase, out: &[Vec3], regions: &[u8]) -> Result<Vec<Line>, String> {
    let mut all = Vec::with_capacity(recipe.bones.len());
    for def in &recipe.bones {
        let mut bone = def.clone();
        for x in [&mut bone.wide, &mut bone.out, &mut bone.above, &mut bone.below, &mut bone.deep] {
            *x *= placer.scale;
        }
        let side = |s: f32| -> Result<Vec<Vec3>, String> { Ok(way(&def.along.iter().map(|p| placer.place(p, s)).collect::<Result<Vec<_>, _>>().map_err(|e| format!("bone {}: {e}", def.id))?)) };
        let (left, right) = (side(1.0)?, side(-1.0)?);
        let long: f32 = left.windows(2).map(|w| w[0].distance(w[1])).sum();
        let (mut field, mut through) = (vec![Vec4::ZERO; base.positions.len()], std::collections::BTreeSet::new());
        for (v, (&p, &n)) in base.positions.iter().zip(out).enumerate() {
            let p = Vec3::from(p);
            if n == Vec3::ZERO {
                continue; // a point clothes hang on
            }
            let mirror = if p.x < 0.0 { -1.0 } else { 1.0 };
            let line = if p.x < 0.0 { &right } else { &left };
            // The nearest place of the line that lies behind the skin, seen straight down through it; where none does, the nearest of all,
            // with no say (a point between the two has to know its side).
            let seen = line.iter().enumerate().map(|(k, &q)| {
                let r = p - q;
                let deep = r.dot(n);
                (k, r - n * deep, deep)
            });
            let nearer = |a: &(usize, Vec3, f32), b: &(usize, Vec3, f32)| a.1.length_squared().total_cmp(&b.1.length_squared());
            let behind = seen.clone().filter(|s| (0.0..=bone.deep).contains(&s.2)).min_by(nearer);
            let Some((k, flat, deep)) = behind.or_else(|| seen.min_by(nearer)) else { continue };
            let on = (line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)]).normalize_or_zero();
            let (past, whole) = (flat.dot(on), line.len() - 1);
            let end = k == 0 || k == whole;
            let along = k as f32 / whole as f32 + if end { past / long } else { 0.0 };
            let beside = if end { (flat.length_squared() - past * past).max(0.0).sqrt() } else { flat.length() };
            let beside = beside * (flat.dot(n.cross(on)) * mirror).signum();
            field[v] = Vec4::new(beside, along, ramp(deep, 0.0, 0.1 * bone.deep) * ramp(bone.deep - deep, 0.0, 0.3 * bone.deep), 0.0);
            if behind.is_some() && beside.abs() < bone.wide && (0.0..0.9).contains(&along) {
                through.extend(regions.get(v).copied());
            }
        }
        if through.is_empty() {
            return Err(format!("bone {}: it runs under no skin", def.id));
        }
        all.push(Line { bone, field, regions: through.into_iter().collect() });
    }
    Ok(all)
}

/// How much of a bone shows in skin that lies this far in under swimwear (below 0: outside it).
pub fn past_the_hem(under: f32) -> f32 {
    ramp(-under, HEM_M.0, HEM_M.1)
}

/// The lines of one body, from its own mesh.
pub fn of(recipe: &BodyRecipe, placer: &Placer, body: &LoadedBody, base: &BodyBase, regions: &[u8]) -> Result<Vec<Line>, String> {
    lines(recipe, placer, base, &crate::look::facing(body, base), regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bone() -> BoneLine {
        BoneLine { id: "b".into(), along: Vec::new(), wide: 0.008, out: 0.004, above: 0.003, hollow: (0.35, 0.35), below: 0.001, ends: (0.05, 0.25), deep: 0.045, thin: 1.5, heavy: 0.2 }
    }

    /// OVER A BONE THE SKIN STANDS OUT, ABOVE IT LIES A HOLLOW, and past its ends and away from it nothing moves.
    #[test]
    fn skin_rises_over_a_bone_and_nowhere_else() {
        let l = Line { bone: bone(), field: Vec::new(), regions: Vec::new() };
        let at = |side: f32, along: f32| l.lift(Vec4::new(side, along, 1.0, 0.0)) * 1000.0;
        assert!((3.0..4.01).contains(&at(0.0, 0.4)), "{} mm over it", at(0.0, 0.4));
        assert!((-3.1..-2.0).contains(&at(0.019, 0.35)), "{} mm in the hollow", at(0.019, 0.35));
        assert!(at(0.05, 0.4).abs() < 0.01 && at(-0.05, 0.4).abs() < 0.01, "5 cm away");
        assert!(at(0.0, 1.0) == 0.0 && at(0.0, -0.06) == 0.0, "past its ends");
        assert_eq!(l.lift(Vec4::new(0.0, 0.4, 0.0, 0.0)), 0.0, "where the line does not run behind the skin");
        let names = ["muscle_max", "weight_min", "muscle_max_weight_max"].map(String::from);
        assert!((l.shows(&names, &[(0, 1.0)]) - 1.0).abs() < 1e-6, "muscles alone hide nothing");
        assert!((l.shows(&names, &[(1, 1.0)]) - 1.5).abs() < 1e-6 && (l.shows(&names, &[(0, 0.5), (2, 0.5)]) - 0.6).abs() < 1e-6, "thin and heavy people");
        let on = Line { regions: vec![1, 2], ..l };
        assert!(on.bare(&[false, true, true]) && !on.bare(&[true, true, false]) && !on.bare(&[true]), "it shows where all of it is bare");
    }
}
