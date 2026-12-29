//! THE FLOOR MAP'S SURFACE (docs/design/ship-homes-and-logistics.md section 10.4; the shader's half is
//! assets/shaders/pbr/87-floor-map.wgsl, which says how it draws): the picture of a dot a plot and the mist's picture on the
//! graphics card, and the numbers its material carries. What is in them is engine/floor_map_picture.rs's.
//!
//! THE COST is the picture's 0.6 MB on the card with the mist's 1.4 MB, and the dots the map covers: no light, no
//! shadow and no pass of its own. When somebody moves, the picture of plots is made again: a dot a plot round the ring, 304 high.

use super::model_materials::{colour_levels, halved, mean};
use super::Renderer;

/// Material type 31, the map's own (`90-fragment-main.wgsl`).
pub const MATERIAL_TYPE_FLOOR_MAP: f32 = 31.0;

/// The light its brightest line gives off by day at a glow of 1, in the render's units: the shader's number too.
pub const BRIGHTEST: f32 = 1.35;

/// What the map's material is made of.
pub struct FloorMapSurface<'a> {
    /// The picture of the plots (RGBA), and its size.
    pub plots: (Vec<u8>, u32, u32),
    /// The seamless picture of the mist (RGBA), and its side.
    pub mist: (&'a [u8], u32),
    /// A plot along the ship, a street, a plot round it and a cross path, metres of the ship.
    pub measures: [f32; 4],
    /// Metres of the map in one of the ship's.
    pub to_map: f32,
    pub roughness: f32,
    pub glow: f32,
}

/// What of the map changes from frame to frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// The plot somebody points at, as its place in the picture, and how strongly it is lit, 0 to 1.
    pub pointed: Option<(f32, f32)>,
    /// The mist's clock, seconds; 0 stands still.
    pub mist_s: f32,
    /// How brightly the lines and the mist shine now, 1 as by day.
    pub glow: f32,
    pub mist: f32,
}

impl Renderer {
    /// The map's material, made or made again in `slot`.
    pub fn set_floor_map(&mut self, slot: Option<usize>, s: FloorMapSurface) -> usize {
        let idx = slot.unwrap_or_else(|| self.add_material_full(s.measures, 0.0, s.roughness, MATERIAL_TYPE_FLOOR_MAP, s.glow));
        self.update_material_full(idx, s.measures, s.to_map, s.roughness, MATERIAL_TYPE_FLOOR_MAP, s.glow);
        let plots = colour_levels(s.plots.0, s.plots.1, s.plots.2);
        let mist = halved(s.mist.0.to_vec(), s.mist.1, s.mist.1, |four| [mean(four, 0), mean(four, 1), mean(four, 2), 255]);
        let colour = self.upload_levels(&[&plots], wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureViewDimension::D2);
        let data = self.upload_levels(&[&mist], wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureViewDimension::D2Array);
        let group = self.build_albedo_group_with(&colour, &self.bark_sampler, &self.tree_atlas_view, &data);
        self.materials[idx].albedo_bind_group = Some(group);
        self.materials[idx].albedo_texture = None;
        humanity_core::frame_costs::set_vram_keyed("vram.textures", idx as u64, plots.bytes() + mist.bytes());
        idx
    }

    /// This frame's part of it.
    pub fn floor_map_now(&mut self, idx: usize, now: Moment) {
        let (at, strength) = now.pointed.unwrap_or((-1.0, 0.0));
        self.update_material_params2(idx, [at, strength, now.mist_s, now.mist]);
        if let Some(mat) = self.materials.get(idx) {
            // params.w, after base_color (16 B) and params' other three.
            self.queue.write_buffer(&mat.buffer, 28, bytemuck::bytes_of(&now.glow));
        }
    }
}
