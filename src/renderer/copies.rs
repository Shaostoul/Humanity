//! ONE MESH DRAWN MANY TIMES (2026-12-22, the ship generator's rung 3c,
//! docs/design/ship-generator.md section 9): the homes that stand on the ship's far plots, a few
//! thousand of a handful of designs.
//!
//! WHAT IT IS. A copy is a mesh and a material the renderer already has, drawn at a list of
//! placements (`CopyInstance`: where, which way it is turned, what its colours are multiplied by, and
//! its dissolve). Every copy goes through the ordinary pipelines, so it is lit, shaded and coloured by
//! the same code as the homes drawn one at a time: the placement arrives on vertex slot 1, which every
//! pipeline already declares (`mesh::instance_layout`; the grass and the terrain patches use it too),
//! and `vs_main` takes it when its last number says so. No new pipeline, which would cost seconds of
//! every start (but one, for the leaves nearest the eye, whose teeth are cut out: `TOOTHED`).
//!
//! WHO CHOOSES what stands is the engine (engine/plot_copies.rs), afresh each frame: render space
//! moves with the eye, so there is nothing to keep, and a few thousand placements are some tens of
//! kilobytes.
//!
//! WHERE THEY ARE DRAWN: the live view's scene pass (the solid ones, after the other solids up to
//! `before`, which hide much of them, and before the ship they stand on, much of which they hide) and its transparent pass (the glass ones, first: the glass nearer the eye is then
//! blended over them). A mirror and a camera screen leave them out, and they cast no shadow of their
//! own; the picture under each home carries the shade at the foot of its walls.

use super::*;

/// Where one copy stands: `mesh::instance_layout`, 48 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CopyInstance {
    /// xyz = where the mesh's origin stands (render space), w = its dissolve (`RenderObject::fade`).
    pub pos_fade: [f32; 4],
    /// How it is turned: a unit quaternion.
    pub turn: [f32; 4],
    /// rgb = what its colours are multiplied by (each over 0). w marks a copy: 1, or for one that is
    /// stretched its three stretches (`stretched`).
    pub tint: [f32; 4],
}

impl CopyInstance {
    pub fn new(position: Vec3, turn: Quat, tint: [f32; 3], fade: f32) -> Self {
        CopyInstance { pos_fade: position.extend(fade).to_array(), turn: turn.to_array(), tint: [tint[0], tint[1], tint[2], 1.0] }
    }

    /// The same copy, stretched along its mesh's own axes before it is turned: each from 0.01 to 2.55, to
    /// the hundredth. The three go in the mark as the digits of one whole number, in base 256, which an f32
    /// holds exactly.
    pub fn stretched(mut self, by: Vec3) -> Self {
        let digit = |s: f32| (s * 100.0).round().clamp(1.0, 255.0) as u32;
        self.tint[3] = (digit(by.x) | digit(by.y) << 8 | digit(by.z) << 16) as f32;
        self
    }
}

/// What a material of type 23 has in its fourth number (`add_material_full`'s last) when it draws a lawn's plants as leaves with teeth:
/// their mesh goes round them, and what lies between them is cut out by the picture of their kind (`leaf_is_cut` in 81-leaves.wgsl). For the
/// nearest only: the card has to work out every dot of such a leaf before it knows what the leaf hides.
pub const TOOTHED: f32 = 2.0;

/// Whether `material` is such a one.
fn cuts_teeth(material: &Material) -> bool {
    pipeline::shader_class(material.material_type) == ShaderClass::Grass && material.emissive > (1.0 + TOOTHED) * 0.5
}

/// One mesh in one material at a run of the frame's placements.
#[derive(Clone, Debug, PartialEq)]
pub struct CopyDraw {
    pub mesh: usize,
    pub material: usize,
    pub at: std::ops::Range<u32>,
    pub see_through: bool,
}

/// This frame's copies.
#[derive(Default)]
pub struct Copies {
    /// Showcase pin `standing_homes` "0": none are placed (the red twin).
    pub off: bool,
    /// The solid ones are drawn before this place in the scene's list, whose rest they stand on.
    pub before: usize,
    draws: Vec<CopyDraw>,
    placed: u32,
    buffer: Option<wgpu::Buffer>,
    room: usize,
}

impl Copies {
    /// How many copies this frame places, and in how many draws (the probe report).
    pub fn counts(&self) -> (u32, usize) {
        (self.placed, self.draws.len())
    }

    /// Whether there is a copy to draw, see-through or not.
    pub(super) fn any(&self, see_through: bool) -> bool {
        self.draws.iter().any(|d| d.see_through == see_through && !d.at.is_empty())
    }

    /// The memory its placements take, bytes.
    pub fn vram_bytes(&self) -> u64 {
        self.room as u64 * mesh::INSTANCE_STRIDE
    }
}

/// The object slot a pass's copies ride: standing still, no dissolve of its own.
pub(super) const COPY_SLOT: RenderObject = RenderObject { position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh: usize::MAX, material: usize::MAX, fade: 0.0 };

impl Renderer {
    /// Set this frame's copies: `draws` count into `placed`. Empty lists draw nothing.
    pub fn set_copies(&mut self, placed: &[CopyInstance], draws: Vec<CopyDraw>) {
        self.copies.placed = placed.len() as u32;
        self.copies.draws = draws;
        if placed.is_empty() {
            self.copies.draws.clear();
            return;
        }
        if self.copies.room < placed.len() {
            let room = (placed.len() * 3 / 2).max(1024);
            self.copies.buffer = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Copy Placements"),
                size: room as u64 * mesh::INSTANCE_STRIDE,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.copies.room = room;
        }
        if let Some(b) = &self.copies.buffer {
            self.queue.write_buffer(b, 0, bytemuck::cast_slice(placed));
        }
    }

    /// Draw the solid copies, or the see-through ones, into `pass`. Object slot `slot` must hold
    /// `COPY_SLOT`, and group 0 be bound; the pass's pipeline, slot 1 and its groups 1 to 3 are left as
    /// the last copy had them.
    pub(super) fn draw_copies(&self, pass: &mut wgpu::RenderPass<'_>, slot: usize, see_through: bool) {
        let Some(buffer) = &self.copies.buffer else { return };
        if slot >= MAX_OBJECTS || !self.copies.any(see_through) {
            return;
        }
        pass.set_bind_group(1, &self.object_bind_group, &[256 * slot as u32]);
        let mut bound: Option<(ShaderClass, bool)> = None;
        let mut first = !see_through;
        for d in self.copies.draws.iter().filter(|d| d.see_through == see_through && !d.at.is_empty()) {
            let (Some(mesh), Some(material)) = (self.meshes.get(d.mesh), self.materials.get(d.material)) else { continue };
            let class = pipeline::shader_class(material.material_type);
            if class == ShaderClass::Grass && first {
                first = false;
                bound = None;
                self.draw_grass_depth(pass, buffer);
            }
            let teeth = cuts_teeth(material);
            if bound != Some((class, teeth)) {
                let pso = if teeth {
                    Some(&self.pipeline.toothed_grass_pipeline)
                } else if see_through {
                    self.pipeline.transparent_for(class)
                } else {
                    Some(self.pipeline.opaque_for(class))
                };
                let Some(pso) = pso else { continue };
                bound = Some((class, teeth));
                pass.set_pipeline(pso);
            }
            self.draw_copy(pass, d, (mesh, material), buffer);
        }
    }

    fn draw_copy(&self, pass: &mut wgpu::RenderPass<'_>, d: &CopyDraw, (mesh, material): (&Mesh, &Material), buffer: &wgpu::Buffer) {
        pass.set_bind_group(2, &material.bind_group, &[]);
        pass.set_bind_group(3, material.albedo_group().unwrap_or(&self.default_texture_bind_group), &[]);
        mesh.bind_vertices(pass);
        pass.set_vertex_buffer(1, buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(mesh.indices(), mesh.base_vertex, d.at.clone());
    }

    /// Every solid copy of grass for its depth alone, before the first of them is lit, so that of the blades one before another
    /// only the nearest is. MEASURED 2026-12-25 in the Commons' meadow (engine/lawns.rs): 3.2 ms with it, 5.0 without.
    /// Leaves with teeth are not among them: what is cut out of them would hide what is behind it.
    fn draw_grass_depth(&self, pass: &mut wgpu::RenderPass<'_>, buffer: &wgpu::Buffer) {
        pass.set_pipeline(&self.pipeline.grass_depth_pipeline);
        for d in self.copies.draws.iter().filter(|d| !d.see_through && !d.at.is_empty()) {
            let (Some(mesh), Some(material)) = (self.meshes.get(d.mesh), self.materials.get(d.material)) else { continue };
            if pipeline::shader_class(material.material_type) == ShaderClass::Grass && !cuts_teeth(material) {
                self.draw_copy(pass, d, (mesh, material), buffer);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PLACEMENT IS WHAT THE VERTEX SHADER READS (2026-12-22): its size is the instance slot's
    /// stride, it is marked as a copy, and no other user of that slot is: the grass and every classic
    /// draw leave the mark at 0.
    #[test]
    fn copies_are_marked_and_nothing_else_is() {
        assert_eq!(std::mem::size_of::<CopyInstance>() as u64, mesh::INSTANCE_STRIDE);
        let c = CopyInstance::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY, [0.9, 1.0, 1.1], -0.25);
        assert_eq!((c.pos_fade, c.turn, c.tint), ([1.0, 2.0, 3.0, -0.25], [0.0, 0.0, 0.0, 1.0], [0.9, 1.0, 1.1, 1.0]));
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
        assert!(shader.contains("let is_copy = !is_grass && vertex.inst_grass.w > 0.5;"), "the shader reads the mark");
        let grass = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/src/engine/frame_sky_body.rs"));
        let at = grass.find("GrassInstance {").expect("the grass is placed there");
        let last = grass[at..].split("grass: [").nth(1).and_then(|t| t.split(']').next()).expect("its last four numbers");
        let w = last.split(',').map(str::trim).filter(|s| !s.is_empty()).next_back();
        assert_eq!(w, Some("0.0"), "a blade of grass must not be marked as a copy");
    }

    /// A COPY'S SHADE IS NO ROOM'S NUMBER (BUG-798, 2026-12-25): a pane inside a room carries that room's number
    /// where a copy carries its shade, so the fragment takes it only from a pane that is no copy. Every far home's
    /// greenhouse mirrored the lamps of the room nearest the player, evenly white at midnight.
    #[test]
    fn copies_shade_is_no_rooms_number() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
        let asks: Vec<&str> = shader.lines().filter(|l| l.contains("inst_data.y") && !l.trim_start().starts_with("//")).collect();
        assert!(asks.iter().any(|l| l.contains("if (")), "a pane still asks for its room");
        for l in asks.iter().filter(|l| l.contains("if (")) {
            assert!(l.contains("in.inst_data.x <= 0.0 &&"), "asked of a copy too: {}", l.trim());
        }
    }

    /// A STRETCHED COPY IS STILL MARKED, AND ITS STRETCHES COME OUT AS THEY WENT IN (2026-12-24), read as the
    /// shader reads them, from the least to the most; and an unstretched one has none.
    #[test]
    fn copies_carry_their_stretch_in_the_mark() {
        let read = |c: &CopyInstance| {
            let n = c.tint[3] as u32;
            if c.tint[3] > 1.5 { Vec3::new((n & 255) as f32, (n >> 8 & 255) as f32, (n >> 16) as f32) * 0.01 } else { Vec3::ONE }
        };
        let plain = CopyInstance::new(Vec3::ZERO, Quat::IDENTITY, [1.0; 3], 0.0);
        assert_eq!(read(&plain), Vec3::ONE);
        for by in [Vec3::ONE, Vec3::new(0.01, 0.01, 0.01), Vec3::splat(2.55), Vec3::new(0.2, 1.37, 2.55), Vec3::new(2.55, 0.01, 0.99)] {
            let c = plain.stretched(by);
            assert!(c.tint[3] > 0.5 && read(&c).abs_diff_eq(by, 0.0051), "{by:?} came out as {:?}", read(&c));
        }
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
        assert!(shader.contains("vec3<f32>(f32(n & 255u), f32((n >> 8u) & 255u), f32(n >> 16u)) * 0.01"), "the shader reads them so");
    }

    /// THE SHADER TURNS A COPY AS THE ENGINE MEANS (2026-12-22): the matrix `vs_main` builds from the
    /// quaternion, written out here step for step, is glam's own, for turns about each way and a
    /// home's turn round the ring.
    #[test]
    fn copies_turn_as_the_shader_builds_it() {
        let of = |q: Quat| {
            let v = q.xyz();
            let (q2, w2) = (v * 2.0, q.w * v * 2.0);
            let sq = v * q2;
            let (xy, xz, yz) = (v.x * q2.y, v.x * q2.z, v.y * q2.z);
            glam::Mat3::from_cols(
                Vec3::new(1.0 - sq.y - sq.z, xy + w2.z, xz - w2.y),
                Vec3::new(xy - w2.z, 1.0 - sq.x - sq.z, yz + w2.x),
                Vec3::new(xz + w2.y, yz - w2.x, 1.0 - sq.x - sq.y),
            )
        };
        for q in [Quat::IDENTITY, Quat::from_rotation_x(-2.1), Quat::from_rotation_y(0.7), Quat::from_rotation_z(1.3), Quat::from_euler(glam::EulerRot::XYZ, 0.4, -1.1, 2.6)] {
            assert!(of(q).abs_diff_eq(glam::Mat3::from_quat(q), 1e-5), "{q:?}");
        }
    }
}
