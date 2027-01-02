//! A BODY OF ONE'S OWN, BY FILES ALONE (2027-01-01; docs/user/creating/characters.md, "Change the body"). A line in data/characters/characters.ron's `bodies` and a small file in
//! data/characters/bodies/ that says which body it is `like`: whatever it does not say is as there. Its `points` are an .obj any 3D program opens,
//! with the skin's points in MakeHuman's order, and its `skin` is a picture. Neither needs to be there at first: the game writes both as they are
//! now, to begin from. Clothes, hair and bones follow, as they are fitted to the points by their numbers.

use glam::{Quat, Vec3};
use humanity_core::look_data::{BaseShared, BodyBase};
use humanity_core::skin_data::SkinnedModelData;
use serde::Deserialize;

/// A file of data/characters/bodies/ with a body made from another.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnBody {
    pub id: String,
    #[serde(default)]
    pub description: String,
    /// The body it is like, by the id a look names (characters.ron's `bodies`). Others see that one: nothing of this file is sent.
    pub like: String,
    /// Where its points are: an .obj beside this file.
    #[serde(default)]
    pub points: Option<String>,
    /// What its skin looks like: a .png beside this file.
    #[serde(default)]
    pub skin: Option<String>,
}

impl OwnBody {
    /// None: the file is a whole body's, with everything in it.
    pub fn read(text: &str, file: &str) -> Result<Option<Self>, String> {
        let said = text.lines().map(|l| l.split("//").next().unwrap_or("")).any(|l| l.split(|c: char| c == '(' || c == ',' || c.is_whitespace()).any(|w| w.starts_with("like:")));
        if !said {
            return Ok(None);
        }
        let it: Self = crate::parse_ron(text, file)?;
        for name in it.points.iter().chain(&it.skin) {
            if name.contains(['/', '\\', ':']) || name.starts_with('.') {
                return Err(format!("{file}: {name} has to lie beside it in data/characters/bodies"));
            }
        }
        Ok(Some(it))
    }
}

/// How many points the skin has: MakeHuman's first ones. The rest help: clothes hang on them, and the joints are their means.
pub fn skin_points(shared: &BaseShared) -> usize {
    shared.regions.iter().take_while(|&&r| r != 255).count()
}

/// A body's skin as an .obj: its points in their order, metres, feet on the floor, with where each lies in the skin's picture.
pub fn written(id: &str, model: &SkinnedModelData, base: &BodyBase, shared: &BaseShared) -> String {
    use std::fmt::Write;
    let n = skin_points(shared);
    let mut out = format!(
        "# {id}: move these points as you like, in any 3D program, and save over this file. Keep how many there are and their order.\n# Metres, up is y, the face looks along z. Shape made from MakeHuman's (CC0).\no {id}\n"
    );
    for p in &base.positions[..n] {
        let _ = writeln!(out, "v {:.6} {:.6} {:.6}", p[0], p[1], p[2]);
    }
    for v in model.primitives.iter().flat_map(|p| &p.vertices) {
        let _ = writeln!(out, "vt {:.6} {:.6}", v.uv[0], 1.0 - v.uv[1]);
    }
    let mut first = 0;
    for p in &model.primitives {
        for t in p.indices.chunks_exact(3) {
            let at = |k: usize| base.sole(first + t[k] as usize).filter(|&v| (v as usize) < n).map(|v| (v + 1, first + t[k] as usize + 1));
            if let (Some(a), Some(b), Some(c)) = (at(0), at(1), at(2)) {
                let _ = writeln!(out, "f {}/{} {}/{} {}/{}", a.0, a.1, b.0, b.1, c.0, c.1);
            }
        }
        first += p.vertices.len();
    }
    out
}

/// An .obj's points, in the file's order.
pub fn points(obj: &str) -> Result<Vec<Vec3>, String> {
    let mut out = Vec::new();
    for (k, line) in obj.lines().enumerate() {
        let mut words = line.split_whitespace();
        if words.next() != Some("v") {
            continue;
        }
        let mut number = || words.next().and_then(|w| w.parse::<f32>().ok()).filter(|x| x.is_finite() && x.abs() < 100.0);
        match (number(), number(), number()) {
            (Some(x), Some(y), Some(z)) => out.push(Vec3::new(x, y, z)),
            _ => return Err(format!("line {}: a point needs three numbers, in metres", k + 1)),
        }
    }
    Ok(out)
}

/// THE BODY TAKES THE SHAPE OF THESE POINTS: its skin, all that helps it, its joints and the mesh drawn from far away. It stands on the floor.
pub fn reshape(to: &[Vec3], model: &mut SkinnedModelData, base: &mut BodyBase, shared: &BaseShared) -> Result<(), String> {
    let n = skin_points(shared);
    if to.len() != n {
        return Err(format!("it has {} points, and a body's skin has {n}: none may be added, left out or joined", to.len()));
    }
    if model.joints.len() != shared.joint_verts.len() || model.joints.iter().any(|j| j.scale != [1.0; 3] || Quat::from_array(j.rotation).dot(Quat::IDENTITY).abs() < 0.999_999) {
        return Err("the body it is like has bones that are turned or scaled at rest".into());
    }
    let was: Vec<Vec3> = base.positions.iter().map(|&p| Vec3::from(p)).collect();
    let low = |p: &[Vec3]| p.iter().fold(f32::MAX, |m, p| m.min(p.y));
    let up = Vec3::Y * (low(&was[..n]) - low(to));
    let mut moved: Vec<Vec3> = to.iter().zip(&was).map(|(a, b)| *a + up - *b).collect();
    // (A file's six decimals are no change.)
    if moved.iter().all(|d| d.length() < 2.0e-6) {
        return Ok(());
    }
    moved.extend(carried(&was, n, &moved, shared));
    for (p, d) in base.positions.iter_mut().zip(&moved) {
        *p = (Vec3::from(*p) + *d).to_array();
    }
    let before = normals(model);
    let at = |follow: &[(u32, f32); 3]| follow.iter().map(|&(v, w)| moved[v as usize] * w).sum::<Vec3>();
    for (v, follow) in model.primitives.iter_mut().flat_map(|p| &mut p.vertices).zip(&base.follow) {
        v.position = (Vec3::from(v.position) + at(follow)).to_array();
    }
    let after = normals(model);
    for (v, (a, b)) in model.primitives.iter_mut().flat_map(|p| &mut p.vertices).zip(before.into_iter().zip(after)) {
        if a != Vec3::ZERO && b != Vec3::ZERO {
            v.normal = (Quat::from_rotation_arc(a, b) * Vec3::from(v.normal)).to_array();
        }
    }
    let joints: Vec<Vec3> = shared.joint_verts.iter().map(|l| l.iter().map(|&v| moved[v as usize]).sum::<Vec3>() / l.len() as f32).collect();
    for (k, j) in model.joints.iter_mut().enumerate() {
        let d = joints[k] - j.parent.map_or(Vec3::ZERO, |p| joints[p]);
        j.translation = (Vec3::from(j.translation) + d).to_array();
        for row in 0..3 {
            j.inverse_bind[3][row] -= (0..3).map(|c| j.inverse_bind[c][row] * joints[k][c]).sum::<f32>();
        }
    }
    Ok(())
}

/// How far what helps the skin goes with it: each such point as the skin round it, the nearest most. One just over the skin follows what lies within
/// a centimetre or two; in the head more, so that an eye stays round; and one deep inside, as a joint's, follows all that lies round it.
fn carried(was: &[Vec3], n: usize, moved: &[Vec3], shared: &BaseShared) -> Vec<Vec3> {
    let head: Vec<Option<u8>> = ["head", "scalp"].iter().map(|r| shared.region(r)).collect();
    (n..was.len())
        .map(|h| {
            let off = |s: usize| (was[s] - was[h]).length_squared();
            let near = (0..n).map(off).fold(f32::MAX, f32::min).sqrt();
            let reach = if head.contains(&Some(shared.lies_on[h])) { 2.0 * near + 0.020 } else { 1.5 * near + 0.006 };
            let (mut sum, mut all) = (Vec3::ZERO, 0.0);
            for s in (0..n).filter(|&s| off(s) < reach * reach) {
                let w = (1.0 - off(s) / (reach * reach)).powi(2);
                sum += moved[s] * w;
                all += w;
            }
            sum / all.max(1.0e-9)
        })
        .collect()
}

/// Every vertex's normal from the faces round its place, whatever seams the picture has there.
fn normals(model: &SkinnedModelData) -> Vec<Vec3> {
    let key = |p: [f32; 3]| p.map(|x| (x * 1.0e5).round() as i32);
    let mut at: std::collections::HashMap<[i32; 3], Vec3> = Default::default();
    for p in &model.primitives {
        for t in p.indices.chunks_exact(3) {
            let [a, b, c]: [[f32; 3]; 3] = std::array::from_fn(|k| p.vertices[t[k] as usize].position);
            let n = (Vec3::from(b) - Vec3::from(a)).cross(Vec3::from(c) - Vec3::from(a));
            [a, b, c].into_iter().for_each(|q| *at.entry(key(q)).or_default() += n);
        }
    }
    model.primitives.iter().flat_map(|p| &p.vertices).map(|v| at.get(&key(v.position)).copied().unwrap_or_default().normalize_or_zero()).collect()
}

/// An adult of the shipped bodies is 7.5 heads high, a child of twelve about 7 and a younger one less.
const HEADS: f32 = 7.05;
/// Nor is anybody shorter than this an adult by their body alone (one's own height slider comes on top, `player_look::grown_up`), metres.
const TALL_M: f32 = 1.5;

/// HAS IT AN ADULT'S SIZE AND PROPORTIONS? Measured on the points themselves, whatever a file says: only adults are ever seen in swimwear, and
/// anybody else keeps ordinary clothes on. This is a rule of ours and no setting.
pub fn an_adults(positions: &[[f32; 3]], shared: &BaseShared) -> bool {
    let over = |of: &dyn Fn(u8) -> bool| {
        let y = || positions.iter().zip(&shared.regions).filter(|(_, r)| **r != 255 && of(**r)).map(|(p, _)| p[1]);
        y().fold(f32::MIN, f32::max) - y().fold(f32::MAX, f32::min)
    };
    let head = [shared.region("head"), shared.region("scalp")];
    let (tall, head) = (over(&|_| true), over(&|r| head.contains(&Some(r))));
    tall >= TALL_M && head > 0.05 && tall / head >= HEADS
}
