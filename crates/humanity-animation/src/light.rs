//! What a person's own mesh is told of the light: their hair how much reaches each point of it (`hair_light`), the skin of their head
//! which part of the world each place sees (`skin_light`). It is most of the work of a mesh, so a quick one, shown until the whole one
//! is there, takes over what the last one was told wherever it has the same point.

use glam::Vec3;
use humanity_core::vertex::SkinnedVertex;

use crate::library::LoadedBody;
use crate::look::{LookLibrary, Part, PersonMesh};
use crate::skin_light::Told;

/// By primitive of the mesh, a number or four for each of its points.
#[derive(Debug, Clone, Default)]
pub struct Light {
    pub hair: Vec<(usize, Vec<[f32; 4]>)>,
    pub skin: Vec<(usize, Vec<Told>)>,
}

/// The light on `mesh`, whose head's joint is at `head`. `quick`: what `last` was told where it has the same points, the rest from
/// fewer ways.
pub fn of(mesh: &PersonMesh, look: &LookLibrary, body: &LoadedBody, head: Option<Vec3>, quick: bool, last: Option<&PersonMesh>) -> Light {
    let last = last.filter(|_| quick);
    let kept = last.and_then(|last| hair_of(mesh, look, last));
    let skin = last.map(|last| skin_of(mesh, last)).filter(|s| !s.is_empty());
    let (kept, skin) = match (kept, skin) {
        (Some(hair), Some(skin)) => return Light { hair, skin },
        some => some,
    };
    let laid = crate::hair_light::laid_out(mesh, look);
    crate::steps::done("hair laid out");
    let hair = kept.unwrap_or_else(|| laid.as_ref().map_or_else(Vec::new, |(parts, grid)| crate::hair_light::of(mesh, parts, grid, quick)));
    crate::steps::done("light in the hair");
    let skin = skin.unwrap_or_else(|| head.map_or_else(Vec::new, |at| crate::skin_light::of(mesh, look, body, at, laid.as_ref().map(|l| &l.1), quick)));
    crate::steps::done("light on the head");
    Light { hair, skin }
}

/// What the hair was told, if it is the same hair: as many points in each of its parts. (None where it is not, and an empty list for
/// who has none.)
fn hair_of(mesh: &PersonMesh, look: &LookLibrary, last: &PersonMesh) -> Option<Vec<(usize, Vec<[f32; 4]>)>> {
    let hair = |m: &PersonMesh| -> Vec<(usize, Part, usize)> {
        let of = |p: &Part| matches!(*p, Part::Garment(g) if look.garments.get(g).is_some_and(|g| g.def.kind == crate::look::GarmentKind::Hair));
        m.parts.iter().zip(&m.model.primitives).enumerate().filter(|(_, (p, _))| of(p)).map(|(k, (p, q))| (k, *p, q.vertices.len())).collect()
    };
    let (now, was) = (hair(mesh), hair(last));
    let same = now.len() == was.len() && now.iter().zip(&was).all(|(a, b)| (a.1, a.2) == (b.1, b.2));
    let told = |k: usize| last.light.hair.iter().find(|h| h.0 == k).map(|h| h.1.clone());
    same.then(|| now.iter().zip(&was).map(|(a, b)| Some((a.0, told(b.0)?))).collect()).flatten()
}

/// What the skin was told, by each point's place in the skin's picture. A point that is new, on the line of a hem or of the hair,
/// takes the mean of its neighbours.
fn skin_of(mesh: &PersonMesh, last: &PersonMesh) -> Vec<(usize, Vec<Told>)> {
    // (The two eyes have one picture: which side it is on tells them apart.)
    let place = |v: &SkinnedVertex| (v.uv[0].to_bits(), v.uv[1].to_bits() ^ u32::from(v.position[0] < 0.0));
    let mut was: crate::cells::Map<(u32, u32), Told> = Default::default();
    for (k, told) in &last.light.skin {
        was.extend(last.model.primitives[*k].vertices.iter().map(place).zip(told.iter().copied()));
    }
    let skin = mesh.parts.iter().zip(&mesh.model.primitives).enumerate().filter(|(_, (part, _))| matches!(part, Part::Region(_)));
    skin.filter_map(|(k, (_, q))| {
        let found: Vec<Option<Told>> = q.vertices.iter().map(|v| was.get(&place(v)).copied()).collect();
        if !found.iter().flatten().any(|t| t.way != Vec3::ZERO) {
            return None;
        }
        let mut round: crate::cells::Map<u32, (Vec3, f32, f32)> = Default::default();
        for t in q.indices.chunks_exact(3) {
            for (&new, other) in t.iter().flat_map(|a| t.iter().map(move |b| (a, b))).filter(|(a, _)| found[**a as usize].is_none()) {
                if let Some(o) = found[*other as usize] {
                    let sum = round.entry(new).or_default();
                    *sum = (sum.0 + o.way, sum.1 + o.cosine, sum.2 + 1.0);
                }
            }
        }
        let new = |i: usize| round.get(&(i as u32)).map_or(Told { way: Vec3::ZERO, cosine: 0.0 }, |(way, cosine, n)| Told { way: *way / *n, cosine: cosine / n });
        Some((k, found.iter().enumerate().map(|(i, t)| t.unwrap_or_else(|| new(i))).collect()))
    })
    .collect()
}
