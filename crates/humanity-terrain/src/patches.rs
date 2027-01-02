//! A WIDE MESH IN PATCHES (2027-01-02, docs/design/local-light-shadows.md section 10).
//!
//! All the plants of a garden are one mesh, as wide as the home's plot and up to 700,000 triangles heavy. A lamp on the path between
//! them reaches nine metres, and drew the whole garden into every side of its shadow map. Cut into patches of a few metres the mesh is
//! the same, drawn the same, from the same two buffers: only its triangles are put in another order, patch by patch, and each patch is
//! told apart, so that whoever needs a corner of the garden can draw that corner.

use humanity_core::vertex::Vertex;

/// How wide a patch is, metres. Narrower ones leave out more of what a lamp does not reach, and there are more of them to ask.
pub const PATCH_M: f32 = 5.0;
/// A mesh of fewer triangles is not worth cutting.
pub const LEAST_TRIANGLES: usize = 20_000;
/// Nor does one get more patches along a side than this, however wide it is.
const MOST_ALONG: usize = 32;

/// One patch of a mesh: a run of its indices, and a sphere that holds it, in the mesh's own space (centre x, y, z, radius), padded for
/// the wind as the mesh's own is (`bounding_sphere` in src/renderer/mesh.rs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch {
    pub first: u32,
    pub count: u32,
    pub bounds: [f32; 4],
}

/// Puts the triangles in the order of the patches they lie in and says where each patch is. A mesh that is light or narrow is left as it
/// is and has none.
pub fn cut(vertices: &[Vertex], indices: &mut Vec<u32>) -> Vec<Patch> {
    cut_from(vertices, indices, LEAST_TRIANGLES)
}

fn cut_from(vertices: &[Vertex], indices: &mut Vec<u32>, least: usize) -> Vec<Patch> {
    if indices.len() / 3 < least.max(1) || indices.len() % 3 != 0 {
        return Vec::new();
    }
    let at = |i: u32| vertices[i as usize].position;
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for p in indices.iter().map(|&i| at(i)) {
        for (k, v) in [p[0], p[2]].into_iter().enumerate() {
            (lo[k], hi[k]) = (lo[k].min(v), hi[k].max(v));
        }
    }
    let along = [0, 1].map(|k| (((hi[k] - lo[k]) / PATCH_M).ceil() as usize).clamp(1, MOST_ALONG));
    if along[0] * along[1] < 4 {
        return Vec::new();
    }
    // By where a triangle's middle is.
    let patch_of = |t: &[u32]| {
        let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
        let cell = |k: usize, axis: usize| {
            let middle = (a[axis] + b[axis] + c[axis]) / 3.0;
            (((middle - lo[k]) / (hi[k] - lo[k]).max(1.0e-3) * along[k] as f32) as usize).min(along[k] - 1)
        };
        cell(0, 0) + cell(1, 2) * along[0]
    };
    let of: Vec<usize> = indices.chunks_exact(3).map(patch_of).collect();
    let mut starts = vec![0usize; along[0] * along[1] + 1];
    of.iter().for_each(|&p| starts[p + 1] += 1);
    for p in 1..starts.len() {
        starts[p] += starts[p - 1];
    }
    let (mut next, mut sorted) = (starts.clone(), vec![0u32; indices.len()]);
    for (t, &p) in indices.chunks_exact(3).zip(&of) {
        sorted[next[p] * 3..next[p] * 3 + 3].copy_from_slice(t);
        next[p] += 1;
    }
    *indices = sorted;
    starts
        .windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| Patch { first: w[0] as u32 * 3, count: (w[1] - w[0]) as u32 * 3, bounds: sphere(vertices, &indices[w[0] * 3..w[1] * 3]) })
        .collect()
}

/// A sphere round what these indices draw: the box's middle, the farthest corner from it, and the wind's share.
fn sphere(vertices: &[Vertex], indices: &[u32]) -> [f32; 4] {
    let points = || indices.iter().map(|&i| glam::Vec3::from(vertices[i as usize].position));
    let (lo, hi) = points().fold((glam::Vec3::INFINITY, glam::Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let middle = (lo + hi) * 0.5;
    let far = points().map(|p| p.distance_squared(middle)).fold(0.0, f32::max).sqrt();
    [middle.x, middle.y, middle.z, far * 1.1 + 0.05]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A garden of upright blades, one each half metre, `wide` by `deep` metres, planted in no order at all.
    fn garden(wide: usize, deep: usize) -> (Vec<Vertex>, Vec<u32>) {
        let (mut v, mut i) = (Vec::new(), Vec::new());
        let n = wide * deep * 4;
        for k in 0..n {
            // (A step that shares no factor with n visits every place once.)
            let step = (n / 2 + 1..).find(|s| (2..=*s).all(|d| s % d != 0 || n % d != 0)).expect("one");
            let place = k * step % n;
            let (x, z) = ((place % (wide * 2)) as f32 * 0.5 - 3.0, (place / (wide * 2)) as f32 * 0.5 + 7.0);
            for p in [[x, 0.0, z], [x + 0.1, 0.0, z], [x, 0.8, z + 0.1]] {
                i.push(v.len() as u32);
                v.push(Vertex { position: p, normal: [0.0, 1.0, 0.0], uv: [0.0; 2] });
            }
        }
        (v, i)
    }

    /// A cut garden draws the very triangles it drew, each in one patch, inside that patch's sphere, and a patch is no wider than
    /// it should be: what a lamp does not reach can be left out.
    #[test]
    fn a_garden_in_patches_has_every_blade_once_where_its_patch_is() {
        let (v, before) = garden(24, 17);
        let mut after = before.clone();
        let patches = cut_from(&v, &mut after, 100);
        let blades = |i: &[u32]| {
            let mut all: Vec<[u32; 3]> = i.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
            all.sort();
            all
        };
        assert_ne!(before, after, "nothing was put in order");
        assert_eq!(blades(&before), blades(&after));
        assert_eq!(patches.len(), 5 * 4, "24 by 17 metres in patches of five");
        let mut next = 0;
        for p in &patches {
            assert_eq!((p.first, p.count % 3), (next, 0), "the patches follow each other");
            next += p.count;
            let middle = glam::Vec3::from_slice(&p.bounds[..3]);
            for &i in &after[p.first as usize..(p.first + p.count) as usize] {
                assert!(glam::Vec3::from(v[i as usize].position).distance(middle) < p.bounds[3], "{p:?} does not hold corner {i}");
            }
            assert!(p.bounds[3] < PATCH_M, "{p:?} is as wide as a garden");
        }
        assert_eq!(next as usize, after.len(), "blades in no patch");
    }

    /// A light mesh, or one that is no wider than a patch, stays as it was.
    #[test]
    fn what_is_light_or_narrow_is_not_cut() {
        for ((v, i), least) in [(garden(24, 17), 100_000), (garden(4, 4), 10), ((Vec::new(), Vec::new()), 0)] {
            let mut same = i.clone();
            assert!(cut_from(&v, &mut same, least).is_empty());
            assert_eq!(same, i);
        }
    }
}
