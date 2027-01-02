//! THE SHAPES OF WHAT MOVES AND STANDS ON THE LOWEST FLOOR (2027-01-01, docs/design/ship-network.md section 4): data/ways/things.ron's
//! blocks, as meshes in the same paints as the halls (`halls::Halls::made_of`), so a whole cart is one draw and its lamps another.

use std::path::Path;

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use super::halls::{Halls, Shapes};
use super::smooth::Smooth;
use crate::det_math;

pub const THINGS_FILE: &str = "ways/things.ron";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Form {
    #[default]
    Box,
    /// Round, lying across: a wheel.
    RoundX,
    /// Round, standing: a post.
    RoundY,
    /// Round, lying along.
    RoundZ,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub of: String,
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub z: (f32, f32),
    #[serde(default, rename = "as")]
    pub form: Form,
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub again: Option<(u32, f32, f32, f32)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub id: String,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default)]
    pub smooth: Vec<Smooth>,
    /// Nobody bumps into it by itself: it lies on something that stops you already, or is too slight to.
    #[serde(default)]
    pub bare: bool,
}

/// data/ways/things.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Things {
    pub things: Vec<Thing>,
}

impl Things {
    pub fn load(data_dir: &Path) -> Result<Things, String> {
        let text = std::fs::read_to_string(data_dir.join(THINGS_FILE)).map_err(|e| format!("data/{THINGS_FILE}: {e}"))?;
        ron::from_str(&text).map_err(|e| format!("data/{THINGS_FILE}: {e}"))
    }

    /// Everything in it is made of something the halls have, and has a size.
    pub fn check(&self, halls: &Halls) -> Result<(), String> {
        for t in &self.things {
            for b in &t.blocks {
                if halls.made(&b.of).is_none() {
                    return Err(format!("data/{THINGS_FILE}: '{}' has a block of '{}', which data/{} has no row for", t.id, b.of, super::halls::HALLS_FILE));
                }
                if [b.x, b.y, b.z].iter().any(|(a, c)| c <= a) {
                    return Err(format!("data/{THINGS_FILE}: a block of '{}' in '{}' has no size", b.of, t.id));
                }
            }
            for s in &t.smooth {
                if halls.made(&s.of).is_none() {
                    return Err(format!("data/{THINGS_FILE}: '{}' has a smooth body of '{}', which data/{} has no row for", t.id, s.of, super::halls::HALLS_FILE));
                }
                s.check().map_err(|e| format!("data/{THINGS_FILE}: a smooth body of '{}' in '{}': {e}", s.of, t.id))?;
            }
        }
        Ok(())
    }

    pub fn of(&self, id: &str) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }
}

impl Block {
    /// It and all its likes, as boxes.
    pub fn boxes(&self) -> Vec<(Vec3, Vec3)> {
        let (lo, hi) = (Vec3::new(self.x.0, self.y.0, self.z.0), Vec3::new(self.x.1, self.y.1, self.z.1));
        let (times, x, y, z) = self.again.unwrap_or((1, 0.0, 0.0, 0.0));
        let mut out: Vec<(Vec3, Vec3)> = (0..times).map(|k| Vec3::new(x, y, z) * k as f32).map(|by| (lo + by, hi + by)).collect();
        if self.mirror {
            out.extend(out.clone().into_iter().map(|(a, b)| (Vec3::new(-b.x, a.y, a.z), Vec3::new(-a.x, b.y, b.z))));
        }
        out
    }
}

impl Thing {
    /// Every block and body of it, as the box it fills.
    pub fn bounds(&self) -> Vec<(Vec3, Vec3)> {
        self.blocks.iter().flat_map(Block::boxes).chain(self.smooth.iter().flat_map(Smooth::boxes)).collect()
    }

    /// The box of all that is in the way of somebody walking, leaving out what hangs over their head and what lies flat on the floor.
    pub fn stops(&self) -> Option<(Vec3, Vec3)> {
        self.bounds().into_iter().filter(|(lo, hi)| lo.y < 1.9 && hi.y > 0.05).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    }

    /// Its meshes, by what they are made of.
    pub fn shapes(&self, halls: &Halls) -> Shapes {
        let mut out = Shapes::new();
        self.stand(halls, Vec3::ZERO, 0, &mut out);
        out
    }

    /// It standing at `at`, turned so many quarters round as `turn` does, put among what `out` has.
    pub fn stand(&self, halls: &Halls, at: Vec3, turned: u32, out: &mut Shapes) {
        for b in &self.blocks {
            let (slot, colour) = halls.goes_in(&b.of);
            let (v, ix) = out.entry(slot).or_default();
            for (lo, hi) in b.boxes() {
                let (lo, hi) = turn(lo, hi, turned);
                let (lo, hi) = (lo + at, hi + at);
                match (b.form, turned % 2) {
                    (Form::Box, _) => block(v, ix, colour, lo, hi),
                    (Form::RoundX, 0) | (Form::RoundZ, 1) => round(v, ix, colour, lo, hi, 0),
                    (Form::RoundY, _) => round(v, ix, colour, lo, hi, 1),
                    (Form::RoundX | Form::RoundZ, _) => round(v, ix, colour, lo, hi, 2),
                }
            }
        }
        for s in &self.smooth {
            let (slot, colour) = halls.goes_in(&s.of);
            let (v, ix) = out.entry(slot).or_default();
            s.stand(v, ix, colour, at, turned);
        }
    }
}

/// A place round the foot of a thing that is turned `quarters` of a turn: one quarter takes what looked along z to x, as a yaw of 90 does.
pub fn quarter(p: Vec3, quarters: u32) -> Vec3 {
    match quarters % 4 {
        0 => p,
        1 => Vec3::new(p.z, p.y, -p.x),
        2 => Vec3::new(-p.x, p.y, -p.z),
        _ => Vec3::new(-p.z, p.y, p.x),
    }
}

/// A box, turned the same way.
pub fn turn(lo: Vec3, hi: Vec3, quarters: u32) -> (Vec3, Vec3) {
    let (a, b) = (quarter(lo, quarters), quarter(hi, quarters));
    (a.min(b), a.max(b))
}

/// A box made of `of`, put among what `out` has.
pub fn a_box(halls: &Halls, of: &str, lo: Vec3, hi: Vec3, out: &mut Shapes) {
    let (slot, colour) = halls.goes_in(of);
    let (v, ix) = out.entry(slot).or_default();
    block(v, ix, colour, lo, hi);
}

/// A flat face, its corners counter-clockwise from before it.
fn face(v: &mut Vec<Vertex>, ix: &mut Vec<u32>, corners: &[(Vec3, [f32; 2])], normal: Vec3) {
    let base = v.len() as u32;
    v.extend(corners.iter().map(|(p, uv)| Vertex { position: p.to_array(), normal: normal.to_array(), uv: *uv }));
    ix.extend((2..corners.len() as u32).flat_map(|k| [base, base + k - 1, base + k]));
}

fn block(v: &mut Vec<Vertex>, ix: &mut Vec<u32>, colour: Option<[f32; 2]>, lo: Vec3, hi: Vec3) {
    for axis in 0..3 {
        // The two axes across it, turned so that u x w points along `axis`.
        let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
        for out in [false, true] {
            let corner = |a: bool, b: bool| {
                let mut p = Vec3::ZERO;
                p[axis] = if out { hi[axis] } else { lo[axis] };
                p[u] = if a { hi[u] } else { lo[u] };
                p[w] = if b { hi[w] } else { lo[w] };
                (p, colour.unwrap_or([p[u], p[w]]))
            };
            let mut normal = Vec3::ZERO;
            normal[axis] = if out { 1.0 } else { -1.0 };
            let mut c = [corner(false, false), corner(true, false), corner(true, true), corner(false, true)];
            if !out {
                c.reverse();
            }
            face(v, ix, &c, normal);
        }
    }
}

/// A round bar lying along `axis`, as wide as its box is across.
fn round(v: &mut Vec<Vertex>, ix: &mut Vec<u32>, colour: Option<[f32; 2]>, lo: Vec3, hi: Vec3, axis: usize) {
    const SIDES: u32 = 14;
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let rim = |k: u32, far: bool| {
        let (s, c) = det_math::sin_cos(k as f32 / SIDES as f32 * std::f32::consts::TAU);
        let (mut p, mut n) = (mid, Vec3::ZERO);
        p[axis] = if far { hi[axis] } else { lo[axis] };
        (p[u], p[w]) = (mid[u] + c * half[u], mid[w] + s * half[w]);
        (n[u], n[w]) = (c, s);
        (p, n)
    };
    let uv = |p: Vec3| colour.unwrap_or([p[axis], p[u]]);
    let base = v.len() as u32;
    for k in 0..=SIDES {
        for far in [false, true] {
            let (p, n) = rim(k, far);
            v.push(Vertex { position: p.to_array(), normal: n.to_array(), uv: uv(p) });
        }
    }
    for k in 0..SIDES {
        let (a, b, c, d) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
        ix.extend([a, c, d, a, d, b]);
    }
    for far in [false, true] {
        let mut normal = Vec3::ZERO;
        normal[axis] = if far { 1.0 } else { -1.0 };
        let mut c: Vec<(Vec3, [f32; 2])> = (0..SIDES).map(|k| rim(k, far).0).map(|p| (p, uv(p))).collect();
        if !far {
            c.reverse();
        }
        face(v, ix, &c, normal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> (Halls, Things) {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        (Halls::load(&data).expect("halls.ron"), Things::load(&data).expect("things.ron"))
    }

    /// Every thing of the file is made of what the halls have, its faces look outward and it stands on the floor.
    #[test]
    fn things_are_made_of_what_the_halls_have_and_face_outward() {
        let (halls, things) = shipped();
        things.check(&halls).unwrap();
        // What a machine of the cargo hall lifts hangs under its own height; as low as it ever comes, that is over the floor too.
        let cargo = crate::ways::cargo::Cargo::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), &halls, &things).expect("cargo.ron");
        // The goods lift's door is told from its upper edge, and so is the mover's plate; its platform stands in a pit as deep as its own frame.
        let goods = crate::ways::goods::Goods::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), &things).expect("goods.ron");
        let of_the_lift = |id: &str| [(&goods.parts.door, goods.door_at.0), (&goods.parts.plate, goods.mover.plate_m.0), (&goods.parts.platform, 0.3)].into_iter().find(|p| p.0 == id).map(|p| p.1);
        let over = |id: &str| cargo.stores.iter().filter(|s| [&s.machine.carriage, &s.machine.forks].into_iter().any(|m| m == id)).map(|s| s.lowest_m()).fold(f32::MAX, f32::min);
        for t in &things.things {
            let up = Some(over(&t.id)).filter(|m| *m < f32::MAX).or(of_the_lift(&t.id)).unwrap_or(0.0);
            for (v, ix) in t.shapes(&halls).values() {
                // (A craft eight metres long may have more of them than a crate.)
                let long = t.bounds().iter().fold(0.0, |m: f32, (lo, hi)| m.max((*hi - *lo).max_element()));
                assert!(ix.len() / 3 < if long > 5.5 { 4500 } else { 3000 }, "'{}' has {} triangles", t.id, ix.len() / 3);
                for k in ix.chunks(3) {
                    let [a, b, c] = [k[0], k[1], k[2]].map(|i| Vec3::from(v[i as usize].position));
                    let n = Vec3::from(v[k[0] as usize].normal) + Vec3::from(v[k[1] as usize].normal) + Vec3::from(v[k[2] as usize].normal);
                    assert!((b - a).cross(c - a).dot(n) > 0.0, "a face of '{}' looks into it at {a:?}", t.id);
                    // (The halls' floor lies a centimetre under its zero, and what is painted on it between the two.)
                    assert!(a.y + up >= -0.01, "'{}' goes into the floor at {a:?}", t.id);
                }
            }
        }
    }
}
