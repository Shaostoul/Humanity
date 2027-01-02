//! CLEAR WATER (2026-12-23, docs/design/water-rendering.md section 2.7): the sea near you bends what lies under it,
//! mirrors what stands over it, and people, posts and boats stand in it.
//!
//! WHY A PASS OF ITS OWN. The sea is the planet's, so it was drawn with the planet, before the home, its things
//! and the people: a swimmer was drawn whole over the water, and the water could show nothing but the ground
//! under it through a veil. Now, while the eye is near a sea, `render_celestial_onto` leaves the sea's patches
//! out and keeps what they need (`keep`: the camera's block and the patches' own, copied as they are for that
//! pass, since the scene writes over both). `render_clear_water_onto` draws them after everything that is not
//! see-through and before the glass, over a picture of all that (renderer/scene_copy.rs) and with a depth of its
//! own, in which the waves hide each other. What is nearer than the water, the picture's distances say.
//!
//! The light is worked out in assets/shaders/pbr/92-clear-water.wgsl. A view that is not the window's (a mirror,
//! a camera screen, a map tile), and an eye higher than `HIGHEST_M`, draw the sea as before: over a kilometre off
//! the two look the same, and the shader goes over from the one to the other.
//!
//! The daylight under water is there whatever the level: it fails with depth, red first.
//!
//! LAKES AND RIVERS are drawn with it (engine/map_lakes.rs, 93-lakes.wgsl): flat sheets of the same type of
//! material, so everything said of the sea's patches here is said of them too.

use std::cell::{Cell, RefCell};

use glam::DVec3;
use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

use super::camera::Camera;
use super::{pipeline, taa, RenderObject, Renderer};

/// Its file under the data folder.
pub const FILE: &str = "water/clear_water.ron";
/// The level a new install starts at.
pub const DEFAULT_LEVEL: &str = "full";
/// Above this height over the sea it is drawn as from afar, metres: 92-clear-water.wgsl is wholly there from
/// 1,900 m on (`SEA_CLEAR_TO`), so nothing changes when the pass stops.
pub const HIGHEST_M: f64 = 2_000.0;
/// The most patches of sea the pass has room for (frame_water.rs draws at most 1,024 and 128).
const ROOM: usize = 2_048;
/// A patch's block in the object buffer, bytes.
const SLOT: u64 = 256;

/// One of the levels Settings offers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    pub clear: bool,
    pub mirror_steps: u32,
    pub net: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Water {
    pub levels: Vec<Level>,
}

impl Water {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let w: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !w.levels.iter().any(|l| l.id == DEFAULT_LEVEL) {
            return Err(format!("there is no level called {DEFAULT_LEVEL}"));
        }
        if let Some(l) = w.levels.iter().find(|l| l.mirror_steps > 64 || !(0.0..=3.0).contains(&l.net)) {
            return Err(format!("{}: at most 64 mirror_steps, and net from 0 to 3", l.id));
        }
        Ok(w)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in water/clear_water.ron reads (a test reads it)")
    }

    /// The level `id` names, or the default's.
    pub fn level(&self, id: &str) -> &Level {
        let named = |id: &str| self.levels.iter().find(|l| l.id == id);
        named(id).or_else(|| named(DEFAULT_LEVEL)).expect("parse wants the default")
    }
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [Level] {
    static LEVELS: std::sync::OnceLock<Vec<Level>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| Water::read().levels)
}

/// The sea the eye is at (`Camera::sea`): its middle in the render frame, its radius, and how it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeaHere {
    pub centre: DVec3,
    pub radius: f64,
    pub net: f32,
    pub mirror_steps: f32,
    /// How deep a white disc can be seen in it, metres (sea_clearness.rs).
    pub seen_m: f32,
}

impl SeaHere {
    /// The camera block's rows for an eye at `eye` (`CameraUniforms::sea`). In 64 bits: the two lengths taken
    /// from each other are 6,400 km.
    pub fn rows(&self, eye: DVec3) -> [[f32; 4]; 2] {
        let to = eye - self.centre;
        let r = to.length().max(1.0);
        let up = (to / r).as_vec3();
        [[up.x, up.y, up.z, (r - self.radius) as f32], [self.net, self.mirror_steps, 1.0, self.seen_m]]
    }

    fn height(&self, eye: DVec3) -> f64 {
        eye.distance(self.centre) - self.radius
    }
}

/// What the pass draws from: copies of the blocks as the planet's pass had them.
struct Kept {
    camera: wgpu::Buffer,
    objects: wgpu::Buffer,
    object_group: wgpu::BindGroup,
}

/// The renderer's own.
pub struct ClearWater {
    water: Water,
    /// The level Settings chose.
    pub level: String,
    /// The showcase pin `clear_water`: a level whatever Settings says.
    pub pin: Option<String>,
    /// The sea that is drawn this frame: its middle and its radius (frame_water.rs), None without one.
    pub ball: Option<(DVec3, f64)>,
    /// How clear each sea is, and the one the eye is at, metres (sea_clearness.rs; frame_water.rs asks).
    pub seas: super::sea_clearness::Seas,
    pub seen_m: f32,
    /// A lake lies within reach this frame (engine/map_meshes.rs says so before the planet's pass).
    pub lake_near: bool,
    /// The planet's pass leaves the sea to this one.
    armed: Cell<bool>,
    /// The patches it left: the slot in `Kept::objects`, the mesh, the material.
    patches: RefCell<Vec<(u32, usize, usize)>>,
    kept: Option<Kept>,
    copy: super::scene_copy::SceneCopy,
    depth: Option<((u32, u32), wgpu::TextureView)>,
}

impl Default for ClearWater {
    fn default() -> Self {
        Self {
            water: Water::read(),
            level: DEFAULT_LEVEL.to_string(),
            pin: None,
            ball: None,
            seas: super::sea_clearness::Seas::read(),
            seen_m: 0.0,
            lake_near: false,
            armed: Cell::new(false),
            patches: RefCell::default(),
            kept: None,
            copy: Default::default(),
            depth: None,
        }
    }
}

impl ClearWater {
    fn now(&self) -> &Level {
        self.water.level(self.pin.as_deref().unwrap_or(&self.level))
    }

    /// The sea here, for the camera's block.
    pub fn here(&self) -> Option<SeaHere> {
        let l = self.now();
        self.ball.map(|(centre, radius)| SeaHere { centre, radius, net: l.net, mirror_steps: l.mirror_steps as f32, seen_m: self.seen_m })
    }

    /// data/water/clear_water.ron or data/water/seas.ron was saved.
    pub fn reread(&mut self) {
        self.water = Water::read();
        self.seas = super::sea_clearness::Seas::read();
    }

    /// Whether the planet's pass leaves the sea to this one, now.
    pub fn armed(&self) -> bool {
        self.armed.get()
    }

    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        let depth = self.depth.as_ref().map_or(0, |((w, h), _)| 4 * u64::from(*w) * u64::from(*h));
        self.copy.vram_bytes() + depth + self.kept.as_ref().map_or(0, |k| k.objects.size() + k.camera.size())
    }
}

/// Whether a material of this type is water: the sea's waves, the calm layer under them (frame_water.rs), a lake.
fn is_sea(material_type: f32) -> bool {
    pipeline::shader_class(material_type) == pipeline::ShaderClass::Water
}

impl Renderer {
    /// Call right before the main view's planet pass: whether the sea is this pass's this frame. `inside_air`:
    /// the eye is inside a planet's air, where the sea is the last thing of the planet's list.
    pub fn arm_clear_water(&mut self, camera: &Camera, inside_air: bool) {
        let lake = std::mem::take(&mut self.clear_water.lake_near);
        let near = camera.sea.is_some_and(|s| lake || s.height(camera.drawn_from().as_dvec3()) < HIGHEST_M);
        let flat = camera.projection_matrix().w_axis.w > 0.5; // orthographic: a drawing, not an eye
        let on = self.clear_water.now().clear && inside_air && near && !flat && !self.water_caster_mats.is_empty();
        self.clear_water.armed.set(on);
        self.clear_water.patches.borrow_mut().clear();
        if !on {
            self.clear_water.copy.drop_picture();
            self.clear_water.depth = None;
        } else if self.clear_water.kept.is_none() {
            let buffer = |label, size| {
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            };
            let objects = buffer("clear_water_patches", SLOT * ROOM as u64 + super::pipeline::OBJECT_WINDOW);
            let object_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("clear_water_patches"),
                layout: &self.pipeline.object_bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &objects,
                        offset: 0,
                        size: wgpu::BufferSize::new(super::pipeline::OBJECT_WINDOW),
                    }),
                }],
            });
            self.clear_water.kept = Some(Kept { camera: buffer("clear_water_camera", self.camera_buffer.size()), objects, object_group });
        }
    }

    /// Keep the sea's patches of the planet pass's see-through list, whose blocks start at `first_slot` of the
    /// object buffer, and copy those. Whether they are this pass's.
    pub(super) fn keep_for_clear_water(&self, encoder: &mut wgpu::CommandEncoder, first_slot: usize, list: &[RenderObject]) -> bool {
        let w = &self.clear_water;
        let (true, Some(kept)) = (w.armed.get(), &w.kept) else { return false };
        // By what they are, not by `water_caster_mats`: the calm layer under the waves is not in that list, and left
        // with the planet it would be painted over the bottom in the picture.
        let sea = |o: &RenderObject| self.materials.get(o.material).is_some_and(|m| is_sea(m.material_type));
        let Some(first) = list.iter().position(sea) else { return true };
        // They lie together, the last of the list inside a planet's air (renderer/celestial_order.rs).
        let run = &list[first..list.len().min(first + ROOM).min(super::MAX_OBJECTS.saturating_sub(first_slot))];
        encoder.copy_buffer_to_buffer(&self.camera_buffer, 0, &kept.camera, 0, self.camera_buffer.size());
        encoder.copy_buffer_to_buffer(&self.object_buffer, SLOT * (first_slot + first) as u64, &kept.objects, 0, SLOT * run.len() as u64);
        w.patches.borrow_mut().extend(run.iter().enumerate().filter(|(_, o)| sea(o)).map(|(i, o)| (i as u32, o.mesh, o.material)));
        true
    }

    /// Draw the sea over `view`. Call when everything that is not see-through is drawn and its distances are read
    /// (`view_distance_scene`), before what is see-through.
    pub fn render_clear_water_onto(&mut self, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.clear_water");
        self.clear_water.armed.set(false);
        let size = self.depth_size();
        if self.clear_water.patches.borrow().is_empty() {
            humanity_core::frame_costs::set_vram("vram.clear_water", self.clear_water.vram_bytes());
            return;
        }
        let device = self.device.clone();
        self.clear_water.copy.fit(&device, size);
        if self.clear_water.depth.as_ref().is_none_or(|(s, _)| *s != size) {
            let depth = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("clear_water_depth"),
                    size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.depth_texture.format(),
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            self.clear_water.depth = Some((size, depth));
        }
        humanity_core::frame_costs::set_vram("vram.clear_water", self.clear_water.vram_bytes());
        let w = &self.clear_water;
        let (Some(kept), Some((_, depth)), Some(copy), Some(far)) = (&w.kept, &w.depth, w.copy.view(), self.view_distance.view()) else { return };
        let camera = pipeline::camera_bind_group(
            &device,
            &self.pipeline.camera_bind_group_layout,
            "Clear Water Camera BG",
            kept.camera.as_entire_buffer_binding(),
            &self.lights_buffer,
            &self.tile_counts_buffer,
            &self.tile_indices_buffer,
            &self.env_regions_buffer,
            &self.room_gi,
            self.local_shadows.colour_binding(&self.film_blur, &self.surface_marks),
        );
        // The picture rides in the slot of a material's own colour, which the sea has none of: every other view
        // binds a single white pixel there, and that is how the shader knows (`sea_has_picture`).
        let textures = self.build_albedo_group_from_view(copy, &self.albedo_sampler);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("clear_water") });
        w.copy.take(&device, &mut encoder, view, far, None, self.pass_timer("gpu.scene_copy"));
        {
            let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear_water"),
                timestamp_writes: self.pass_timer("gpu.clear_water"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    }),
                    motion,
                    near,
                    surf,
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(self.pipeline.overlay_for(pipeline::ShaderClass::Water));
            pass.set_bind_group(0, &camera, &[]);
            pass.set_bind_group(3, &textures.colour, &[]);
            pass.set_vertex_buffer(1, self.dummy_instance_buf.slice(..));
            // The waves before the calm layer under them, which then shows only through their gaps and is not
            // worked out where they cover it.
            let patches = w.patches.borrow();
            for calm in [false, true] {
                let mut bound = usize::MAX;
                for &(slot, mesh, material) in patches.iter() {
                    let (Some(mesh), Some(m)) = (self.meshes.get(mesh), self.materials.get(material)) else { continue };
                    if (m.metallic > 0.5) != calm {
                        continue;
                    }
                    if bound != material {
                        bound = material;
                        pass.set_bind_group(2, &m.bind_group, &[]);
                    }
                    pass.set_bind_group(1, &kept.object_group, &[SLOT as u32 * slot]);
                    mesh.bind_vertices(&mut pass);
                    pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(mesh.indices(), mesh.base_vertex, 0..1);
                }
            }
        }
        self.queue.hand_in(encoder);
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "clear_water_tests.rs"]
mod tests;
