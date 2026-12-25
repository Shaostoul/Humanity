//! SEE-THROUGH THINGS IN THEIR TRUE ORDER (2026-12-23; docs/design/see-through-order.md): glass, plastic film,
//! holograms and hair's soft edge are laid over the picture farthest first, whatever order they were listed in, so
//! a window's glint is never painted over by the curtain behind it.
//!
//! A home's windows are ONE mesh, and so are its glass walls, a tent's film and a street's glazing, so ordering
//! whole meshes is not enough: the near and the far pane of one mesh cannot both be in the right place. A
//! see-through mesh is therefore built in PANES ([`panes`]): its triangles sorted into flat pieces, a few metres
//! across at most, that each face one way. The order ([`order`]) is made anew every frame, over the panes of what
//! is near and over whole meshes farther off.
//!
//! WHY NOT A BLEND THAT NEEDS NO ORDER. The usual one (McGuire and Bavoil 2013, weighted and blended) averages the
//! layers' colours, which washes out what this game's glass is mostly made of: a clear pane with one glint
//! thousands of times brighter than the rest. Keeping every layer of every pixel and sorting them there would be
//! exact, but Direct3D 12 through our graphics library cannot test depth before such a write, and it would hold
//! about 80 MB. Order costs neither memory nor graphics time, and is wrong only where two panes pass through each
//! other, which glass does not do.

use glam::{Mat3, Vec3};
use humanity_core::vertex::Vertex;

use super::mesh::Mesh;
use super::RenderObject;

/// A pane is no larger than this across, metres in the mesh's own space, unless one triangle is.
const PANE_M: f32 = 3.0;
/// Triangles facing one way are one pane when they lie this close to one plane, metres.
const PLANE_M: f32 = 0.1;
/// Farther than this, metres, a mesh keeps its place as a whole: panes behind each other are a pixel or two apart.
const NEAR_M: f32 = 60.0;
/// A mesh in more pieces than this is drawn whole: it is not glazing, and its pieces would each be a draw.
const MOST_PANES: usize = 512;

/// A flat piece of a see-through mesh: a run of its indices, and the box it fills in the mesh's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pane {
    pub first: u32,
    pub count: u32,
    pub low: Vec3,
    pub high: Vec3,
}

/// The mesh's triangles in panes: the indices in their new order, and the panes over them. Every triangle is there
/// once; a mesh that is not glazing comes back as it was, with no panes.
pub fn panes(vertices: &[Vertex], indices: &[u32]) -> (Vec<u32>, Vec<Pane>) {
    let at = |i: u32| vertices.get(i as usize).map_or(Vec3::ZERO, |v| Vec3::from(v.position));
    let cell = |v: f32, size: f32| (v / size).floor() as i32;
    let mut keyed: Vec<([i32; 4], u32)> = Vec::with_capacity(indices.len() / 3);
    for (t, tri) in indices.chunks_exact(3).enumerate() {
        let [a, b, c] = [at(tri[0]), at(tri[1]), at(tri[2])];
        let (middle, n) = ((a + b + c) / 3.0, (b - a).cross(c - a));
        // The way it faces, by its longest part: 0 to 2 along x, y, z and 3 to 5 against them.
        let m = n.abs();
        let axis = if m.x >= m.y && m.x >= m.z { 0 } else if m.y >= m.z { 1 } else { 2 };
        let faces = axis + if n[axis] < 0.0 { 3 } else { 0 };
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        keyed.push(([faces as i32, cell(middle[axis], PLANE_M), cell(middle[u], PANE_M), cell(middle[v], PANE_M)], t as u32));
    }
    keyed.sort_unstable();
    let (mut sorted, mut out) = (Vec::with_capacity(indices.len()), Vec::<Pane>::new());
    let mut last = None;
    for (key, t) in keyed {
        let tri = &indices[t as usize * 3..t as usize * 3 + 3];
        if last != Some(key) {
            last = Some(key);
            out.push(Pane { first: sorted.len() as u32, count: 0, low: Vec3::INFINITY, high: Vec3::NEG_INFINITY });
        }
        if let Some(p) = out.last_mut() {
            p.count += 3;
            for &i in tri {
                (p.low, p.high) = (p.low.min(at(i)), p.high.max(at(i)));
            }
        }
        sorted.extend_from_slice(tri);
    }
    if out.len() > MOST_PANES || !indices.len().is_multiple_of(3) {
        return (indices.to_vec(), Vec::new());
    }
    (sorted, out)
}

impl Mesh {
    /// A mesh that is drawn see-through, in panes.
    pub fn see_through(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let (sorted, panes) = panes(vertices, indices);
        Self { panes, ..Self::from_vertices(device, vertices, &sorted) }
    }
}

/// One draw of the see-through list: some indices of `object`'s mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Piece {
    pub object: usize,
    pub first: u32,
    pub count: u32,
    /// How far its nearest point is from the eye.
    far: f32,
}

/// The distance from the origin to the nearest point of the box from `low` to `high`.
fn to_box(low: Vec3, high: Vec3) -> f32 {
    low.max(Vec3::ZERO.min(high)).length()
}

/// What to draw, farthest first, for an eye at `eye`; `mesh` gives an object's mesh. `listed` keeps the list's own
/// order, as it was before 2026-12-23 (the showcase pin `see_through`).
pub(super) fn order<'a>(objects: &[RenderObject], eye: Vec3, listed: bool, mesh: impl Fn(&RenderObject) -> Option<&'a Mesh>) -> Vec<Piece> {
    let mut out = Vec::with_capacity(objects.len() * 2);
    for (object, o) in objects.iter().enumerate() {
        let Some(m) = mesh(o) else { continue };
        let [x, y, z, radius] = m.bounds;
        // The eye in the object's own turn, so a pane's box stays a box; the size is laid on.
        let turn = Mat3::from_quat(o.rotation.inverse());
        let from = turn * (eye - o.position);
        // A mesh of no known size counts from its middle; one the eye is inside is the nearest there is.
        let whole = ((Vec3::new(x, y, z) * o.scale - from).length() - radius.max(0.0) * o.scale.abs().max_element()).max(0.0);
        if listed || m.panes.is_empty() || whole > NEAR_M {
            out.push(Piece { object, first: 0, count: m.index_count, far: whole });
            continue;
        }
        out.extend(m.panes.iter().map(|p| {
            let (a, b) = (p.low * o.scale - from, p.high * o.scale - from);
            Piece { object, first: p.first, count: p.count, far: to_box(a.min(b), a.max(b)) }
        }));
    }
    if !listed {
        // Two at one distance keep the list's order, so nothing swaps from frame to frame.
        out.sort_by(|a, b| b.far.total_cmp(&a.far));
    }
    // Neighbours of one mesh that follow each other are one draw.
    out.dedup_by(|next, kept| {
        let joins = next.object == kept.object && kept.first + kept.count == next.first;
        if joins {
            kept.count += next.count;
        }
        joins
    });
    out
}

#[cfg(all(test, feature = "native"))]
#[path = "see_through_tests.rs"]
mod tests;
