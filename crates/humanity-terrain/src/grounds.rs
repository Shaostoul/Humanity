//! WHAT LIES ON A TOWN HALL'S GREEN (2026-12-27, docs/design/towns-on-earth.md section 5): paths, beds and what grows in them, by a
//! file beside the building's own (`data/towns/halls/<design>_grounds.ron`). The green is level (`towns`), so none of it asks for
//! the ground's height.

use std::path::Path;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use crate::house_mesh::HouseMesh;
use crate::houses::{Build, Dice, Face, Paint, Part, Wears};
use crate::shrubs::Habit;
use crate::towns::TOWNS_DIR;
use humanity_core::vertex::Vertex;

/// A rectangle in the building's metres: x along the house, z from its back to its front and on over the green.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    pub from: (f32, f32),
    pub to: (f32, f32),
}

/// A kind of plant, or stone: how often it stands beside the others, and how wide and how high it may be.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub name: String,
    pub habit: Habit,
    pub paint: Paint,
    pub wide_m: (f32, f32),
    pub high_m: (f32, f32),
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grounds {
    pub paths: Vec<Rect>,
    pub path: Paint,
    pub beds: Vec<Rect>,
    pub soil: Paint,
    /// Metres from one plant to the next.
    pub apart_m: f32,
    pub kinds: Vec<Kind>,
}

/// How high a path and a bed lie over the green, metres, and how far they go into it.
const PATH_UP_M: f32 = 0.04;
const BED_UP_M: f32 = 0.09;
const INTO_M: f32 = 0.2;

impl Grounds {
    /// Of the building `design`. None: it has no such file.
    pub fn load(data_dir: &Path, design: &str) -> Option<Result<Self, String>> {
        let file = data_dir.join(TOWNS_DIR).join("halls").join(format!("{design}_grounds.ron"));
        let text = std::fs::read_to_string(&file).ok()?;
        Some(Self::parse(&text).map_err(|e| format!("{}: {e}", file.display())))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let g: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if g.paths.iter().chain(&g.beds).any(|r| !(r.to.0 > r.from.0 && r.to.1 > r.from.1)) {
            return Err("a path or a bed ends before it begins".into());
        }
        if !(g.apart_m > 0.2) || g.kinds.is_empty() || g.kinds.iter().any(|k| !(k.paint.weight > 0.0)) {
            return Err("plants stand 0.2 m apart at least, and each kind has a weight over 0".into());
        }
        Ok(g)
    }

    /// All of it, a mesh a paint, in the building's metres, y up; the green lies at `green` in them.
    pub fn meshes(&self, green: f32) -> Vec<(Paint, HouseMesh)> {
        let b = Build::new();
        let mut out: Vec<(Paint, HouseMesh)> = Vec::new();
        let any = Wears::Part(Part::Base, 0);
        let mut put = |paint: &Paint, faces: Vec<Face>| {
            let k = out.iter().position(|o| o.0.look == paint.look && o.0.colour == paint.colour).unwrap_or_else(|| {
                out.push((paint.clone(), HouseMesh::default()));
                out.len() - 1
            });
            faces.iter().for_each(|f| lay(&mut out[k].1, f, green));
        };
        // The builder's y is the other way than the building's z.
        let level = |r: &Rect, up: f32| b.stands(any, Vec2::new((r.from.0 + r.to.0) * 0.5, -(r.from.1 + r.to.1) * 0.5), Vec2::X, Vec3::new(r.to.0 - r.from.0, r.to.1 - r.from.1, up + INTO_M), -INTO_M, crate::house_details::ALL_BUT_UNDER);
        self.paths.iter().for_each(|r| put(&self.path, level(r, PATH_UP_M)));
        for (i, r) in self.beds.iter().enumerate() {
            put(&self.soil, level(r, BED_UP_M));
            let mut dice = Dice::of_spot((i as f64, f64::from(r.from.0)));
            let (wide, deep) = (r.to.0 - r.from.0, r.to.1 - r.from.1);
            let (nx, nz) = ((wide / self.apart_m).round().max(1.0), (deep / self.apart_m).round().max(1.0));
            for k in 0..(nx * nz) as i32 {
                let (x, z) = (k as f32 % nx, (k as f32 / nx).floor());
                let kind = &self.kinds[usize::from(dice.pick(self.kinds.iter().map(|k| k.paint.weight)))];
                let size = (dice.between(kind.wide_m), dice.between(kind.high_m));
                // Off its place in the row, but all of it over the bed as far as it goes.
                let keep = |v: f32, long: f32| v.clamp((size.0 * 0.4).min(long * 0.5), (long - size.0 * 0.4).max(long * 0.5));
                let at = Vec2::new(keep((x + 0.5 + dice.between((-0.3, 0.3))) / nx * wide, wide), keep((z + 0.5 + dice.between((-0.3, 0.3))) / nz * deep, deep));
                let mut faces = b.grown(kind.habit, any, Vec2::new(r.from.0 + at.x, -(r.from.1 + at.y)), size, &mut dice);
                faces.iter_mut().for_each(|f| f.raise(BED_UP_M * 0.7));
                put(&kind.paint, faces);
            }
        }
        out
    }
}

/// A face of the builder's (y back, z up) in the building's metres (y up, z to the front).
fn lay(m: &mut HouseMesh, f: &Face, green: f32) {
    let n = m.vertices.len() as u32;
    let turned = |p: Vec3| Vec3::new(p.x, p.z, -p.y);
    let corners = if f.is_triangle() { 3 } else { 4 };
    for i in 0..corners {
        let p = f.corners[i];
        let normal = turned(f.about.map_or_else(|| f.normal(), |m| (p - m).normalize_or(Vec3::Z)));
        m.vertices.push(Vertex { position: (turned(p) + Vec3::Y * green).to_array(), normal: normal.to_array(), uv: f.uv[i].to_array() });
    }
    m.indices.extend([n, n + 1, n + 2]);
    if corners == 4 {
        m.indices.extend([n, n + 2, n + 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// Every hall's grounds lie on its level lot, beside the house, and leave the middle of the green free for what lands there.
    #[test]
    fn grounds_lie_on_the_green() {
        let mut seen = 0;
        for hall in crate::towns::load(&data()).into_iter().filter_map(|t| t.hall) {
            let Some(g) = Grounds::load(&data(), &hall.design) else { continue };
            let g = g.expect("it reads");
            seen += 1;
            let (w, d, end) = (hall.house_m.0 as f32, hall.house_m.1 as f32, (hall.house_m.1 + hall.green_m) as f32);
            let meshes = g.meshes(-0.12);
            let bytes: usize = meshes.iter().map(|m| m.1.vertices.len() * 32 + m.1.indices.len() * 4).sum();
            println!("[towns] the grounds of {}: {} meshes, {:.2} MB", hall.design, meshes.len(), bytes as f64 / 1e6);
            assert!(meshes.len() > 3 && bytes < 3_000_000);
            for v in meshes.iter().flat_map(|m| &m.1.vertices) {
                let [x, y, z] = v.position;
                assert!((-0.3..=w + 0.3).contains(&x) && (d - 0.01..=end + 0.3).contains(&z) && y > -0.5 && y < 1.6, "{:?}", v.position);
            }
            for r in &g.beds {
                let (mid, free) = ((w * 0.5, d + (end - d) * 0.5), 8.5);
                let near = (r.from.0.max(mid.0.min(r.to.0)) - mid.0, r.from.1.max(mid.1.min(r.to.1)) - mid.1);
                assert!(near.0.hypot(near.1) > free, "the bed {r:?} lies where a ship lands");
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn a_file_that_makes_no_sense_is_refused() {
        let text = std::fs::read_to_string(data().join("towns/halls/shore_hall_grounds.ron")).unwrap();
        assert!(Grounds::parse(&text).is_ok());
        assert!(Grounds::parse(&text.replacen("apart_m: ", "apart_m: -", 1)).is_err());
        assert!(Grounds::parse(&text.replacen("beds:", "bed:", 1)).is_err());
    }
}
