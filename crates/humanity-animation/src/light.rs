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
    /// Where the head was.
    pub head: Vec3,
}

/// The light on `mesh`, whose head's joint is at `head`. `quick`: what `last` was told where it has the same points, the rest from
/// fewer ways.
pub fn of(mesh: &PersonMesh, look: &LookLibrary, body: &LoadedBody, head: Option<Vec3>, quick: bool, last: Option<&PersonMesh>) -> Light {
    let last = last.filter(|_| quick);
    let stands = head.unwrap_or_default();
    let kept = last.and_then(|last| hair_of(mesh, look, last, stands - last.light.head));
    let skin = last.map(|last| skin_of(mesh, last)).filter(|s| !s.is_empty());
    let (kept, skin) = match (kept, skin) {
        (Some(hair), Some(skin)) => return Light { hair, skin, head: stands },
        some => some,
    };
    let laid = crate::hair_light::laid_out(mesh, look);
    crate::steps::done("hair laid out");
    let hair = kept.unwrap_or_else(|| laid.as_ref().map_or_else(Vec::new, |(parts, grid)| crate::hair_light::of(mesh, parts, grid, quick)));
    crate::steps::done("light in the hair");
    let skin = skin.unwrap_or_else(|| head.map_or_else(Vec::new, |at| crate::skin_light::of(mesh, look, body, at, laid.as_ref().map(|l| &l.1), quick, false)));
    crate::steps::done("light on the head");
    Light { hair, skin, head: stands }
}

/// The head's skin with every point asked for itself, the finer ones too, which `of` tells the mean of their neighbours: what that is
/// compared with.
pub fn of_every_point(mesh: &PersonMesh, look: &LookLibrary, body: &LoadedBody, head: Vec3) -> Vec<(usize, Vec<Told>)> {
    crate::skin_light::of(mesh, look, body, head, crate::hair_light::laid_out(mesh, look).as_ref().map(|l| &l.1), false, true)
}

/// What the hair was told, if it is the same hair: point for point, or by what lay at the same place on the head, which went by `moved`.
/// (None where it is not, and an empty list for who has none.)
fn hair_of(mesh: &PersonMesh, look: &LookLibrary, last: &PersonMesh, moved: Vec3) -> Option<Vec<(usize, Vec<[f32; 4]>)>> {
    let hair = |m: &PersonMesh| -> Vec<(usize, Part, usize)> {
        let of = |p: &Part| matches!(*p, Part::Garment(g) if look.garments.get(g).is_some_and(|g| g.def.kind == crate::look::GarmentKind::Hair));
        m.parts.iter().zip(&m.model.primitives).enumerate().filter(|(_, (p, _))| of(p)).map(|(k, (p, q))| (k, *p, q.vertices.len())).collect()
    };
    let (now, was) = (hair(mesh), hair(last));
    if now.len() != was.len() || now.iter().zip(&was).any(|(a, b)| a.1 != b.1) {
        return None;
    }
    let told = |k: usize| last.light.hair.iter().find(|h| h.0 == k).map(|h| &h.1);
    let points = |m: &PersonMesh, k: usize, by: Vec3| -> Vec<Vec3> { m.model.primitives[k].vertices.iter().map(|v| Vec3::from(v.position) + by).collect() };
    let of = |(a, b): (&(usize, Part, usize), &(usize, Part, usize))| {
        let told = told(b.0)?;
        Some((a.0, if a.2 == b.2 { told.clone() } else { by_place(&points(mesh, a.0, Vec3::ZERO), &points(last, b.0, moved), told)? }))
    };
    now.iter().zip(&was).map(of).collect()
}

/// What was told to the nearest of `was`, which lie within a centimetre of nearly all of `now`, or None: it is other hair.
fn by_place(now: &[Vec3], was: &[Vec3], told: &[[f32; 4]]) -> Option<Vec<[f32; 4]>> {
    let cell = |p: Vec3| -> (i32, i32, i32) { (p * 100.0).floor().as_ivec3().into() };
    let mut grid: crate::cells::Map<(i32, i32, i32), Vec<u32>> = Default::default();
    for (i, p) in was.iter().enumerate() {
        grid.entry(cell(*p)).or_default().push(i as u32);
    }
    let found = crate::cores::each(now, |&p| {
        let c = cell(p);
        let near = |c: (i32, i32, i32)| grid.get(&c).into_iter().flatten().map(|&i| (was[i as usize].distance_squared(p), i)).min_by(|a, b| a.0.total_cmp(&b.0));
        let round = || (0..27).filter_map(|k| near((c.0 + k % 3 - 1, c.1 + k / 3 % 3 - 1, c.2 + k / 9 - 1))).min_by(|a, b| a.0.total_cmp(&b.0));
        near(c).or_else(round).and_then(|(_, i)| told.get(i as usize).copied())
    });
    if found.iter().filter(|t| t.is_none()).count() * 50 > found.len() {
        return None;
    }
    let mut before = *found.iter().flatten().next()?;
    Some(found.into_iter().map(|t| { before = t.unwrap_or(before); before }).collect())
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
        Some((k, neighbours(&q.indices, found)))
    })
    .collect()
}

/// What is told to each point where some are not known: the mean of the neighbours that are, and then of those, until nobody has one.
fn neighbours(indices: &[u32], mut known: Vec<Option<Told>>) -> Vec<Told> {
    let mut left = known.iter().filter(|t| t.is_none()).count();
    while left > 0 {
        let mut sums = vec![(Vec3::ZERO, 0.0, 0.0, 0.0_f32); known.len()];
        for t in indices.chunks_exact(3) {
            for &new in t.iter().filter(|&&i| known[i as usize].is_none()) {
                let sum = &mut sums[new as usize];
                for o in t.iter().filter_map(|&i| known[i as usize]) {
                    *sum = (sum.0 + o.way, sum.1 + o.way.length(), sum.2 + o.cosine, sum.3 + 1.0);
                }
            }
        }
        let mut found = 0;
        for (told, (way, long, cosine, n)) in known.iter_mut().zip(sums).filter(|(t, s)| t.is_none() && s.3 > 0.0) {
            *told = Some(Told { way: way.normalize_or_zero() * (long / n), cosine: cosine / n });
            found += 1;
        }
        if found == 0 {
            break;
        }
        left -= found;
    }
    known.into_iter().map(|t| t.unwrap_or(Told { way: Vec3::ZERO, cosine: 0.0 })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point between two takes their mean, one beyond it the next round's, and one that nothing touches is told of no light.
    #[test]
    fn a_point_between_two_is_told_their_mean() {
        let told = |way: Vec3, cosine| Some(Told { way, cosine });
        let (a, b) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(-0.6, 0.8, 0.0));
        let all = neighbours(&[0, 2, 1, 2, 3, 3], vec![told(a, 0.2), told(b, 0.4), None, None, None]);
        assert!(all[2].way.distance(Vec3::Y) < 1e-5 && (all[2].cosine - 0.3).abs() < 1e-6, "{:?}", all[2]);
        assert_eq!((all[3], all[0]), (all[2], Told { way: a, cosine: 0.2 }));
        assert_eq!(all[4].way, Vec3::ZERO);
    }

    /// Hair whose points are not the same ones is told what lay at the same place; other hair is told nothing of it.
    #[test]
    fn hair_takes_the_light_of_what_lay_there() {
        let was: Vec<Vec3> = (0..1000).map(|k| Vec3::new((k % 10) as f32, (k / 10 % 10) as f32, (k / 100) as f32) * 0.008).collect();
        let told: Vec<[f32; 4]> = was.iter().map(|p| [p.x, p.y, p.z, 1.0]).collect();
        let now: Vec<Vec3> = was.iter().skip(3).rev().map(|p| *p + Vec3::splat(0.0005)).collect();
        let got = by_place(&now, &was, &told).expect("the same hair");
        assert!(got.iter().zip(&now).all(|(t, p)| Vec3::new(t[0], t[1], t[2]).distance(*p) < 0.002));
        let away: Vec<Vec3> = was.iter().map(|p| *p + Vec3::X * 0.5).collect();
        assert!(by_place(&away, &was, &told).is_none());
    }
}
