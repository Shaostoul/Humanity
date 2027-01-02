//! WHAT LIES CLOSE UNDER THE SKIN (docs/design/bodies-from-bones.md, "Bones and cords under the skin"): a collarbone is 12 to 15 mm wide and the
//! body's points lie 18 mm apart, so it cannot be a shape of the body, nor can the cords of the neck. Each is a line in the recipe (`bones` in
//! `data/characters/recipes/person.ron`), and the finer skin (`finer`) rises over it.
//!
//! Each point of the finer skin knows where it lies on the body as made (the middle of the two it was made between), and is measured there:
//! how far beside the line, how far along it, and whether the line runs behind the skin. So a bone stays in its place whatever the sliders do.

use crate::library::LoadedBody;
use crate::muscles::Placer;
use glam::{Vec3, Vec4};
use humanity_core::body_recipe::{BodyRecipe, BoneLine};
use humanity_core::look_data::BodyBase;

/// Between two of a line's places it is drawn in this many straight pieces.
const PIECES: usize = 12;
/// Skin this near the hem of swimwear, and nearer, stays as it is under the cloth; from the second number on the bone shows whole (metres).
const HEM_M: (f32, f32) = (0.006, 0.02);

/// One line on one body.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Its numbers, in metres on this body.
    pub bone: BoneLine,
    /// The left one's way and how long it is; the right one is its mirror image.
    way: Vec<Vec3>,
    long: f32,
    /// Each base vertex measured (`at`).
    pub field: Vec<Vec4>,
}

fn ramp(x: f32, from: f32, to: f32) -> f32 {
    ((x - from) / (to - from)).clamp(0.0, 1.0)
}

impl Line {
    fn new(bone: BoneLine, places: &[Vec3]) -> Self {
        let way = way(places);
        let long = way.windows(2).map(|w| w[0].distance(w[1])).sum();
        Line { bone, way, long, field: Vec::new() }
    }

    /// Further from a line than this, metres, it has no say, whatever the skin there faces. (Past its end it goes on straight and the numbers jump: of
    /// two points on a forearm one lay before the collarbone and one past it, so the middle of them lay on it, and got more points than its arm.)
    const REACH_M: f32 = 0.08;

    /// A place of the body as made, and which way its skin faces: metres beside the line (above 0 on the side `above` is for), how far along it
    /// (0 to 1, past either end too), and its say (0 to 1: whether the line runs behind the skin there, within `deep`).
    pub fn at(&self, p: Vec3, n: Vec3) -> Vec4 {
        let mirror = Vec3::new(if p.x < 0.0 { -1.0 } else { 1.0 }, 1.0, 1.0);
        let (p, n) = (p * mirror, n * mirror);
        let last = self.way.len() - 2;
        // The nearest place of it, seen straight down through the skin: of those behind the skin, or where there is none, of all, with no say
        // (a point between the two has to know its side).
        let mut best: [Option<(f32, Vec4)>; 2] = [None, None];
        for (k, w) in self.way.windows(2).enumerate() {
            let (d, r) = (w[1] - w[0], p - w[0]);
            let (dn, rn) = (d.dot(n), r.dot(n));
            let (flat, from) = (d - n * dn, r - n * rn);
            let long = flat.length().max(1.0e-6);
            let past = from.dot(flat) / (long * long);
            let t = past.clamp(0.0, 1.0);
            let (off, deep) = (from - flat * t, rn - dn * t);
            let behind = (0.0..=self.bone.deep).contains(&deep);
            let far = off.length_squared();
            let slot = &mut best[usize::from(!behind)];
            if slot.is_some_and(|(b, _)| b <= far) {
                continue;
            }
            // Past an end the line goes on straight.
            let over = if (k == 0 && past < 0.0) || (k == last && past > 1.0) { (past - t) * long } else { 0.0 };
            let beside = (far - over * over).max(0.0).sqrt() * off.dot(n.cross(flat)).signum();
            let along = (k as f32 + t) / (last + 1) as f32 + over / self.long;
            let say = if behind && far < Self::REACH_M * Self::REACH_M { ramp(deep, 0.0, 0.1 * self.bone.deep) * ramp(self.bone.deep - deep, 0.0, 0.3 * self.bone.deep) } else { 0.0 };
            *slot = Some((far, Vec4::new(beside, along, say, 0.0)));
        }
        best[0].or(best[1]).map_or(Vec4::ZERO, |(_, m)| m)
    }

    /// How far the skin stands out at a point so measured, metres: a ridge, a hollow on the one side of it and another on the other.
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

    /// How much of it shows on somebody of this shape (`PersonInputs::shape`): more on the thin, less on the heavy.
    pub fn shows(&self, names: &[String], shape: &[(usize, f32)]) -> f32 {
        let share = |end: &str| shape.iter().filter(|(t, _)| names.get(*t).is_some_and(|n| n.ends_with(end))).map(|(_, w)| w).sum::<f32>().clamp(0.0, 1.0);
        1.0 + (self.bone.thin - 1.0) * share("weight_min") + (self.bone.heavy - 1.0) * share("weight_max")
    }

    /// Whether the skin has to be finer at a point so measured than elsewhere (`wide` times as many half widths to either side).
    pub fn near(&self, f: Vec4, wide: f32) -> bool {
        f.z > 0.0 && f.x.abs() < wide * self.bone.wide && (-self.bone.ends.0..=1.0).contains(&f.y)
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

/// Every line of the recipe on one body.
pub fn lines(recipe: &BodyRecipe, placer: &Placer, body: &LoadedBody, base: &BodyBase) -> Result<Vec<Line>, String> {
    let out = crate::look::facing(body, base);
    let mut all = Vec::with_capacity(recipe.bones.len());
    for def in &recipe.bones {
        let mut bone = def.clone();
        for x in [&mut bone.wide, &mut bone.out, &mut bone.above, &mut bone.below, &mut bone.deep] {
            *x *= placer.scale;
        }
        let places = def.along.iter().map(|p| placer.place(p, 1.0)).collect::<Result<Vec<Vec3>, String>>().map_err(|e| format!("bone {}: {e}", def.id))?;
        let mut line = Line::new(bone, &places);
        // (A point clothes hang on faces nowhere, and is no skin.)
        line.field = base.positions.iter().zip(&out).map(|(&p, &n)| if n == Vec3::ZERO { Vec4::ZERO } else { line.at(Vec3::from(p), n) }).collect();
        if !line.field.iter().any(|&f| line.near(f, 1.0)) {
            return Err(format!("bone {}: it runs under no skin", def.id));
        }
        all.push(line);
    }
    Ok(all)
}

/// How much of a bone shows in skin that lies this far in under swimwear (below 0: outside it).
pub fn past_the_hem(under: f32) -> f32 {
    ramp(-under, HEM_M.0, HEM_M.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bone 10 cm long, straight along +X from 2 cm aside, 1 cm under skin that faces +Z.
    fn line() -> Line {
        let bone = BoneLine { id: "b".into(), along: Vec::new(), wide: 0.008, out: 0.004, above: 0.003, hollow: (0.35, 0.35), below: 0.001, ends: (0.05, 0.25), deep: 0.045, thin: 1.5, heavy: 0.2 };
        Line::new(bone, &[Vec3::new(0.02, 0.0, -0.01), Vec3::new(0.12, 0.0, -0.01)])
    }

    /// OVER A BONE THE SKIN STANDS OUT, ON ONE SIDE OF IT LIES A HOLLOW, on both sides of the body alike, evenly along it, and past its ends, away
    /// from it, and where it lies too deep nothing moves.
    #[test]
    fn skin_rises_over_a_bone_and_nowhere_else() {
        let l = line();
        let at = |x: f32, y: f32, z: f32| l.lift(l.at(Vec3::new(x, y, z), Vec3::Z)) * 1000.0;
        assert!((3.0..4.01).contains(&at(0.06, 0.0, 0.0)), "{} mm over it", at(0.06, 0.0, 0.0));
        let beside = [at(0.055, 0.018, 0.0), at(0.055, -0.018, 0.0)];
        assert!(beside.iter().any(|b| (-3.1..-2.0).contains(b)) && beside.iter().any(|b| (-1.1..0.0).contains(b)), "{beside:?} mm beside it: a hollow and a shallow one");
        assert!((at(-0.055, 0.018, 0.0) - beside[0]).abs() < 1e-4, "the right side is its mirror image");
        // (Measured to the line's corners it went up and down between them.)
        let along: Vec<f32> = (0..40).map(|i| at(0.05 + i as f32 * 0.0005, 0.004, 0.0)).collect();
        assert!(along.windows(2).all(|w| (w[0] - w[1]).abs() < 0.05), "{along:?}");
        for (what, mm) in [("5 cm beside it", at(0.06, 0.05, 0.0)), ("past its end", at(0.13, 0.0, 0.0)), ("5 cm over it", at(0.06, 0.0, 0.04)), ("behind it", at(0.06, 0.0, -0.02))] {
            assert!(mm.abs() < 0.01, "{what}: {mm} mm");
        }
        // (Nor has it a say there: far along the way it points, a forearm would get finer skin for it.)
        let say = |x: f32| l.at(Vec3::new(x, 0.0, 0.0), Vec3::Z).z;
        assert!(say(0.13) > 0.9 && say(0.25) == 0.0 && say(-0.25) == 0.0, "{} just past its end, {} far off", say(0.13), say(0.25));
        let names = ["muscle_max", "weight_min", "muscle_max_weight_max"].map(String::from);
        assert!((l.shows(&names, &[(0, 1.0)]) - 1.0).abs() < 1e-6, "muscles alone hide nothing");
        assert!((l.shows(&names, &[(1, 1.0)]) - 1.5).abs() < 1e-6 && (l.shows(&names, &[(0, 0.5), (2, 0.5)]) - 0.6).abs() < 1e-6, "thin and heavy people");
    }
}
