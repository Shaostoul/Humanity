//! THE SHARED WARDROBE ON THE GPU (2026-12-25; `humanity_animation::look::wardrobe`; docs/design/character-animation.md
//! section 16).
//!
//! A garment sewn for a shared body is more vertices BEHIND the body's own in the same three buffers (vertices, shape
//! targets, indices), and what shows of a body and its clothes in one outfit is a few more ranges of the index
//! buffer. So everybody past the near tier wears real clothes with nothing new to bind, no skinning of their own, and
//! no memory each: the vertex shader reads a sleeve as it reads an arm, with the person's own rows of the palette. The
//! shadow pool skins the body and each garment as ranges of their own (renderer/shadow_pool.rs).
//!
//! The room is allocated once, with the body. It fills from the front and nothing in it is moved; when it is full the
//! engine empties it (`skin_wardrobe_clear`) and what people wear now is written again.

use super::*;
use super::skinning::{packed_deltas, MORPH_DELTA_BYTES};
use humanity_core::skin_data::MorphDeltas;
use humanity_core::vertex::SkinnedVertex;

/// Region numbers from here on are a body's wardrobe's (`skin_wardrobe_region`), not the body's own.
pub const WARDROBE_REGION: usize = 1 << 20;

/// A range of a body's index buffer, over the vertices from `vertex_base`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Part {
    pub first: u32,
    pub count: u32,
    pub vertex_base: u32,
    pub vertex_count: u32,
}

/// The room behind a body's own vertices and indices: where it starts, how far it is full and where it ends.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Room {
    vertices: [u32; 3],
    indices: [u32; 3],
    targets: usize,
    pub parts: Vec<Part>,
}

impl Room {
    /// Room for more behind what is there: (there, more) vertices and indices.
    pub fn new(vertices: (usize, usize), indices: (usize, usize), targets: usize) -> Self {
        let of = |(there, more): (usize, usize)| [there as u32, there as u32, (there + more) as u32];
        Room { vertices: of(vertices), indices: of(indices), targets, parts: Vec::new() }
    }

    /// Where `n` more go, or None when they do not fit.
    pub(super) fn take(of: &mut [u32; 3], n: usize) -> Option<u32> {
        let at = of[1];
        let end = u32::try_from(n).ok().and_then(|n| at.checked_add(n)).filter(|&end| end <= of[2])?;
        of[1] = end;
        Some(at)
    }

    fn clear(&mut self) {
        self.vertices[1] = self.vertices[0];
        self.indices[1] = self.indices[0];
        self.parts.clear();
    }
}

impl Renderer {
    /// Put a garment's vertices in `body`'s wardrobe with how each of the body's shape targets moves them. Returns where
    /// they start and how many they are, or None when there is no room.
    pub fn skin_wardrobe_points(&mut self, body: usize, vertices: &[SkinnedVertex], morphs: &[MorphDeltas]) -> Option<(u32, u32)> {
        let b = self.skinning.as_mut()?.bodies.get_mut(body)?;
        let room = b.room.as_mut()?;
        let at = Room::take(&mut room.vertices, vertices.len())?;
        let deltas = packed_deltas(morphs, room.targets, vertices.len());
        self.queue.write_buffer(&b.vertices, at as u64 * SkinnedVertex::BYTES as u64, bytemuck::cast_slice(vertices));
        if !deltas.is_empty() {
            self.queue.write_buffer(&b.morphs, at as u64 * (room.targets * MORPH_DELTA_BYTES) as u64, bytemuck::cast_slice(&deltas));
        }
        self.simpler_points(body, at, simpler_figures::points_of(vertices));
        Some((at, vertices.len() as u32))
    }

    /// Triangles over the vertices `points` names (`skin_wardrobe_points`; None: the body's own), counted from the first of
    /// them, as a region of `body` to draw (`skin_middle`). None when there is no room.
    pub fn skin_wardrobe_region(&mut self, body: usize, points: Option<(u32, u32)>, indices: &[u32]) -> Option<usize> {
        let b = self.skinning.as_mut()?.bodies.get_mut(body)?;
        let (vertex_base, vertex_count) = points.unwrap_or((0, b.vertex_count));
        let room = b.room.as_mut()?;
        let first = Room::take(&mut room.indices, indices.len())?;
        let moved: Vec<u32> = indices.iter().map(|i| i + vertex_base).collect();
        if !moved.is_empty() {
            self.queue.write_buffer(&b.regions.first()?.0, first as u64 * 4, bytemuck::cast_slice(&moved));
        }
        room.parts.push(Part { first, count: indices.len() as u32, vertex_base, vertex_count });
        let region = WARDROBE_REGION + room.parts.len() - 1;
        self.simpler_ask(body, region, vertex_base, indices);
        Some(region)
    }

    /// Empty `body`'s wardrobe: nothing it named may be drawn again.
    pub fn skin_wardrobe_clear(&mut self, body: usize) {
        let Some(sk) = self.skinning.as_mut() else { return };
        let round = sk.thinning.round();
        let Some(b) = sk.bodies.get_mut(body) else { return };
        if let Some(room) = b.room.as_mut() {
            room.clear();
        }
        if let Some(simpler) = b.simpler.as_mut() {
            simpler.wardrobe_cleared(round);
        }
    }

    /// How much of `body`'s wardrobe is taken, bytes, and how much it holds.
    pub fn skin_wardrobe_bytes(&self, body: usize) -> (u64, u64) {
        let Some(room) = self.skinning.as_ref().and_then(|sk| sk.bodies.get(body)).and_then(|b| b.room.as_ref()) else { return (0, 0) };
        let a_vertex = (SkinnedVertex::BYTES + room.targets * MORPH_DELTA_BYTES) as u64;
        let of = |end: usize| (room.vertices[end] - room.vertices[0]) as u64 * a_vertex + (room.indices[end] - room.indices[0]) as u64 * 4;
        (of(1), of(2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The room fills from behind the body to its end and not past it, and emptied it starts behind the body again.
    /// Seen red with `take` comparing against where it starts: "the first garment fits", None against Some(100).
    #[test]
    fn a_wardrobe_fills_from_behind_the_body_and_never_past_its_end() {
        let mut room = Room::new((100, 50), (300, 60), 15);
        assert_eq!(Room::take(&mut room.vertices, 30), Some(100), "the first garment fits");
        assert_eq!(Room::take(&mut room.vertices, 20), Some(130), "the next right behind it, to the end");
        assert_eq!(Room::take(&mut room.vertices, 1), None, "past the end");
        assert_eq!(Room::take(&mut room.indices, 61), None);
        assert_eq!(Room::take(&mut room.indices, 60), Some(300), "what did not fit took nothing");
        assert_eq!(Room::take(&mut room.indices, usize::MAX), None);
        room.parts.push(Part { first: 300, count: 60, vertex_base: 100, vertex_count: 30 });
        room.clear();
        assert_eq!((room.vertices, room.indices, room.parts.len()), ([100, 100, 150], [300, 300, 360], 0));
    }
}
