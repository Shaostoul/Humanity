//! The sea's patches drawn so that they meet (2026-12-23, humanity_terrain::sea_borders): each frame every drawn patch
//! gets the list of triangles for the levels of its neighbours, and the number the vertex step reads
//! (`sea_cell_m` in 00-bindings-vertex.wgsl). Nothing is uploaded for it: a list is made once and shared.

use humanity_core::vertex::Vertex;
use humanity_terrain::planet_chunks::PatchId;
use humanity_terrain::sea_borders::{borders, list_edges, triangles, LISTS, POINTS};
use wgpu::util::DeviceExt;

/// The lists of triangles made so far (at most 125, 3 KB each).
/// reuse: not a reuse: what a list holds follows from its number alone.
#[derive(Default)]
pub struct SeaLists(Vec<Option<(wgpu::Buffer, u32)>>);

impl SeaLists {
    fn get(&mut self, device: &wgpu::Device, list: usize) -> &(wgpu::Buffer, u32) {
        self.0.resize_with(LISTS, || None);
        self.0[list].get_or_insert_with(|| {
            let t = triangles(list_edges(list));
            let made = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("sea patch triangles"),
                contents: bytemuck::cast_slice(&t),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_SRC,
            });
            (made, t.len() as u32)
        })
    }
}

impl super::Renderer {
    /// Tells each patch of one shell of the sea how it meets the others drawn with it: `drawn` is every one, with its
    /// mesh. Answers how many levels the most different neighbours are apart.
    pub fn join_sea(&mut self, drawn: impl Iterator<Item = (PatchId, usize)>) -> u8 {
        let (ids, meshes): (Vec<PatchId>, Vec<usize>) = drawn.unzip();
        let (borders, most) = borders(&ids);
        for (mesh, b) in meshes.into_iter().zip(borders) {
            // A patch that is all land has no points: its mesh is one triangle of nothing.
            let Some(mesh) = self.meshes.get_mut(mesh).filter(|m| m.vertex_buffer.size() == (POINTS * std::mem::size_of::<Vertex>()) as u64) else { continue };
            if mesh.told != b.code() {
                let (list, count) = self.sea_lists.get(&self.device, b.list());
                (mesh.index_buffer, mesh.index_count, mesh.told) = (list.clone(), *count, b.code());
            }
        }
        most
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "sea_borders_tests.rs"]
mod tests;
