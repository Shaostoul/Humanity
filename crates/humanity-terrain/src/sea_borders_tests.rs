//! crates/humanity-terrain/src/sea_borders.rs: the sea has no open edge.
//!
//! Each was seen red 2026-12-23: with every patch drawn as if its neighbours were as fine as itself (as it was),
//! "of 538368 pieces of edge 9456 meet nothing"; with every point's waves chosen by its own patch alone, "two patches
//! put one point 0.7505 m apart".

use super::*;
use crate::planet_chunks::patch_corners;
use glam::DVec3;

const EARTH_M: f64 = 6_371_000.0;

/// The whole sphere covered once, cut finer round `eye` until there are about `most` patches: like the sea's own
/// choice when it has reached its limit, but with neighbours up to four levels apart.
fn cover(eye: DVec3, most: usize, uneven: bool) -> Vec<PatchId> {
    let size = |id: &PatchId| {
        let c = patch_corners(id);
        let mid = (c[0] + c[1] + c[2]).normalize();
        let wide = (c[0] - c[1]).length();
        // Some of them are wanted finer than they need be, so that neighbours differ by more than a level.
        let odd = if uneven && (id.path ^ u64::from(id.face)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 61 == 0 { 6.0 } else { 1.0 };
        odd * wide / ((mid - eye).length() - wide).max(wide * 0.2)
    };
    let mut have: Vec<(f64, PatchId)> = (0..20).map(PatchId::root).map(|id| (size(&id), id)).collect();
    while have.len() < most {
        let k = (0..have.len()).filter(|&k| have[k].1.depth < 20).max_by(|&a, &b| have[a].0.total_cmp(&have[b].0)).expect("some can be cut");
        let id = have.swap_remove(k).1;
        have.extend((0..4).map(|i| id.child(i)).map(|c| (size(&c), c)));
    }
    let mut out: Vec<PatchId> = have.into_iter().map(|h| h.1).collect();
    // No further apart than the triangles can bridge: a patch beside one that is finer still is cut too.
    loop {
        let (_, most) = borders(&out);
        if most <= MOST_LEVELS {
            return out;
        }
        let all: HashSet<Edge> = out.iter().flat_map(|id| { let c = corners(id); [0, 1, 2].map(|k| edge_name(id.face, c[(k + 1) % 3], c[(k + 2) % 3])) }).collect();
        let deep: Vec<(PatchId, u8)> = out.iter().map(|id| (*id, (0..3).map(|k| levels_past(id, k, &corners(id), &all)).max().unwrap_or(0))).collect();
        let gone: HashSet<PatchId> = deep.iter().filter(|d| d.1 > MOST_LEVELS).filter_map(|d| d.0.parent()).collect();
        out.retain(|id| !gone.iter().any(|g| g == id || g.is_ancestor_of(id)));
        let top: Vec<PatchId> = gone.iter().filter(|g| !gone.iter().any(|o| o.is_ancestor_of(g))).copied().collect();
        out.extend(top);
    }
}

fn covers() -> [Vec<PatchId>; 4] {
    let over = |up_m: f64| DVec3::new(0.31, 0.62, -0.72).normalize() * (1.0 + up_m / EARTH_M);
    [cover(over(2.0), 700, false), cover(over(150.0), 700, false), cover(over(150.0), 700, true), cover(over(400_000.0), 500, true)]
}

/// Point (r, c) of a patch, as its name and as its place on the sphere, built as `build_water_patch_mesh_at` does.
fn lattice(id: &PatchId) -> (Vec<u64>, Vec<DVec3>) {
    let (n, on_face, on_sphere) = (PATCH_TESS, corners(id), patch_corners(id));
    let (mut names, mut places) = (Vec::new(), Vec::new());
    for r in 0..=n {
        for c in 0..=r {
            let w = [n - r, r - c, c];
            names.push(name(id.face, [0, 1, 2].map(|i| (0..3).map(|k| on_face[k][i] / n * w[k]).sum())));
            places.push((0..3).map(|k| on_sphere[k] * f64::from(w[k])).sum::<DVec3>().normalize() * EARTH_M);
        }
    }
    (names, places)
}

/// How far apart a patch's points are, as the shader has it for a point of the border.
fn cell_m(id: &PatchId, b: &Borders, mark: u8) -> f64 {
    let levels = match mark {
        0 => 0,
        1..=3 => b.edges[usize::from(mark) - 1],
        _ => b.corners[usize::from(mark) - 4],
    };
    crate::planet_chunks::vertex_spacing_m(id.depth, EARTH_M) * f64::from(1u32 << levels)
}

/// A sea of six trains, each let through as far as the points are close enough together to carry it.
fn height_m(p: DVec3, cell_m: f64) -> f64 {
    let trains = [(1500.0, 1.2), (700.0, 0.8), (360.0, 0.6), (60.0, 0.5), (16.0, 0.3), (6.0, 0.1)];
    let gate = |long: f64| {
        let t = ((cell_m - long * 0.111) / (long * 0.074)).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    };
    trains.iter().enumerate().map(|(i, &(long, high))| high * gate(long) * (p.dot(DVec3::new(0.8, 0.1 * i as f64, 0.6).normalize()) / long * std::f64::consts::TAU).sin()).sum()
}

/// EVERY PIECE OF EVERY EDGE IS THE EDGE OF TWO TRIANGLES, over the whole sphere, whatever the levels of the patches.
#[test]
fn the_sea_has_no_open_edge() {
    for cover in covers() {
        let (borders, most) = borders(&cover);
        assert!(borders.iter().any(|b| b.edges != [0; 3]), "neighbours of different levels are in it");
        let mut open: HashMap<(u64, u64), i32> = HashMap::new();
        let mut all = 0;
        for (id, b) in cover.iter().zip(&borders) {
            let names = lattice(id).0;
            for t in triangles(b.edges).chunks(3) {
                for k in 0..3 {
                    let (from, to) = (names[t[k] as usize], names[t[(k + 1) % 3] as usize]);
                    // One way in one triangle, the other way in its neighbour.
                    *open.entry((from.min(to), from.max(to))).or_default() += if from < to { 1 } else { -1 };
                    all += 1;
                }
            }
        }
        let bad = open.values().filter(|&&n| n != 0).count();
        assert_eq!(bad, 0, "of {all} pieces of edge {bad} meet nothing ({} patches, up to {most} levels apart)", cover.len());
    }
}

/// A POINT IS AT ONE HEIGHT, whichever patch draws it: the coarsest patch at it says which waves it carries.
#[test]
fn a_point_stands_at_one_height_whichever_patch_draws_it() {
    let marks: Vec<u8> = (0..=PATCH_TESS).flat_map(|r| (0..=r).map(move |c| mark(r, c))).collect();
    for cover in covers() {
        let mut stood: HashMap<u64, f64> = HashMap::new();
        let (mut apart, mut shared) = (0.0f64, 0);
        for (id, b) in cover.iter().zip(borders(&cover).0) {
            let (names, places) = lattice(id);
            let used: HashSet<u32> = triangles(b.edges).into_iter().collect();
            for i in used.into_iter().map(|i| i as usize) {
                let at = height_m(places[i], cell_m(id, &b, marks[i]));
                if let Some(other) = stood.insert(names[i], at) {
                    apart = apart.max((at - other).abs());
                    shared += 1;
                }
            }
        }
        assert!(shared > 5000, "patches share points: {shared}");
        assert!(apart < 1.0e-3, "two patches put one point {apart:.4} m apart");
    }
}

/// EVERY LIST OF TRIANGLES COVERS THE WHOLE PATCH ONCE, all of them facing the same way.
#[test]
fn every_list_covers_the_patch_once() {
    let flat: Vec<(f64, f64)> = (0..=PATCH_TESS).flat_map(|r| (0..=r).map(move |c| (f64::from(r), f64::from(c)))).collect();
    for list in 0..LISTS {
        let edges = list_edges(list);
        assert_eq!(Borders { edges, corners: [0; 3] }.list(), list);
        let mut area = 0.0;
        for t in triangles(edges).chunks(3) {
            let [a, b, c] = [flat[t[0] as usize], flat[t[1] as usize], flat[t[2] as usize]];
            let turned = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            assert!(turned > 0.0, "{edges:?}: a triangle lies the other way round or flat: {t:?}");
            area += turned / 2.0;
        }
        assert_eq!(area, f64::from(PATCH_TESS * PATCH_TESS) / 2.0, "{edges:?}");
    }
    assert_eq!(triangles([0; 3]).len(), (PATCH_TESS * PATCH_TESS * 3) as usize);
}

/// The number a draw carries holds all six, exactly, in an f32 (00-bindings-vertex.wgsl `sea_cell_m` reads it).
#[test]
fn the_number_a_draw_carries_holds_every_edge_and_corner() {
    let b = Borders { edges: [1, 2, 4], corners: [3, 15, 7] };
    let n = b.code() as u32;
    assert_eq!([n & 7, n >> 3 & 7, n >> 6 & 7], [1, 2, 4]);
    assert_eq!([n >> 9 & 15, n >> 13 & 15, n >> 17 & 15], [3, 15, 7]);
    assert!(Borders { edges: [4; 3], corners: [15; 3] }.code() < 16_777_216.0);
}
