//! WHERE THE BLADES OF GRASS ARE DRAWN: one shared tuft, once for each `GrassInstance` of the frame. On a planet in the
//! celestial pass, after the ground (celestial.rs); beside the ship's streets in the scene pass (scene_draw.rs), whose
//! render space the ship stands in.

use super::*;

impl Renderer {
    /// This frame's tufts aboard: as `set_grass_instances`, but they stand in the scene, and `glow` is the light the
    /// brightest tips send (scene units).
    pub fn set_grass_aboard(&mut self, inst: &[mesh::GrassInstance], glow: [f32; 3]) {
        self.set_grass_instances(inst);
        self.grass_aboard = !inst.is_empty();
        if self.grass_aboard {
            // Its base color is what the tips send; how much of it each tuft has comes with it (0 on a planet).
            self.update_material_full(self.grass_material, [glow[0], glow[1], glow[2], 1.0], 0.0, 0.92, 23.0, 0.0);
        }
    }

    /// Draw them. Object slot `slot` must hold a model matrix that changes nothing, and group 0 be bound.
    pub(super) fn draw_grass(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize) {
        let (Some(mesh), Some(placed), Some(material)) = (&self.grass_mesh, &self.grass_instance_buf, self.materials.get(self.grass_material)) else { return };
        if self.grass_n == 0 || slot >= MAX_OBJECTS {
            return;
        }
        // The vegetation class's opaque pipeline, picked by class like every other draw's.
        pass.set_pipeline(self.pipeline.opaque_for(pipeline::shader_class(material.material_type)));
        // The vertex stage builds each tuft's own matrix; the shared layout still wants group 1 bound.
        pass.set_bind_group(1, &self.object_bind_group, &[256 * slot as u32]);
        pass.set_bind_group(2, &material.bind_group, &[]);
        pass.set_bind_group(3, &self.default_texture_bind_group, &[]);
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_vertex_buffer(2, mesh.vertex_buffer.slice(..));
        pass.set_vertex_buffer(1, placed.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(mesh.indices(), mesh.base_vertex, 0..self.grass_n);
    }
}
