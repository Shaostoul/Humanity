//! THE FAR HOMES' PICTURES ON THE GPU (ship generator rung 3b, 2026-12-22,
//! docs/design/ship-generator.md section 9): each garden seen from above
//! (`humanity_ship::plot_bake`) as two layers of one array texture, and each ring floor's table
//! (`humanity_ship::plot_floor`) saying which one every cell shows. `ship_homes` in
//! assets/shaders/pbr/90-fragment-main.wgsl reads both.
//!
//! BINDINGS. The table rides the floor material's own albedo slot (group 3, binding 0), which the
//! ship look never read; the pictures ride binding 11. Only the ring floors' materials carry them,
//! so nothing else is rebuilt when they arrive. The table is RGBA8 without sRGB: its bytes are
//! numbers.

use humanity_ship::plot_bake::Level;
use humanity_ship::plot_floor::PlotFloor;

use super::Renderer;

/// The pictures' own key among the textures' memory (the others are material numbers).
const PICTURES_KEY: u64 = u64::MAX;

/// Every garden's pictures, resident.
pub struct PlotPictures {
    view: wgpu::TextureView,
    /// Bytes on the GPU, its smaller copies included.
    pub bytes: u64,
}

impl Renderer {
    /// Upload the pictures: layer 2n is garden n's colour, 2n + 1 its surface, each with every
    /// smaller copy. None with nothing to upload.
    pub fn upload_plot_pictures(&self, pictures: &[Vec<Level>]) -> Option<PlotPictures> {
        let first = pictures.first()?.first()?;
        let (px, levels) = (first.px, pictures[0].len() as u32);
        // An array view of one layer pair is still an array: the shader's binding is one.
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Far homes from above"),
            size: wgpu::Extent3d { width: px, height: px, depth_or_array_layers: pictures.len() as u32 * 2 },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut bytes = 0;
        for (n, picture) in pictures.iter().enumerate() {
            for (mip, level) in picture.iter().enumerate() {
                for (k, texels) in [&level.colour, &level.surface].into_iter().enumerate() {
                    let layer = (n * 2 + k) as u32;
                    self.write_rgba8(&texture, mip as u32, layer, texels, level.px, level.px);
                    bytes += texels.len() as u64;
                }
            }
        }
        humanity_core::frame_costs::set_vram_keyed("vram.textures", PICTURES_KEY, bytes);
        let view = texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        Some(PlotPictures { view, bytes })
    }

    /// Give material `idx` (a ring floor's) its table and the pictures.
    pub fn set_plot_floor(&mut self, idx: usize, floor: &PlotFloor, pictures: &PlotPictures) {
        if idx >= self.materials.len() {
            return;
        }
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Ring floor's homes"),
            size: wgpu::Extent3d { width: floor.width, height: floor.height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.write_rgba8(&texture, 0, 0, floor.texels.as_flattened(), floor.width, floor.height);
        let table = texture.create_view(&wgpu::TextureViewDescriptor::default());
        // The tiling sampler: smooth between the smaller copies, and sharp along a floor seen at a
        // slant (8 times anisotropic).
        let group = self.build_albedo_group_with(&table, &self.bark_sampler, &self.tree_atlas_view, &pictures.view);
        self.materials[idx].albedo_bind_group = Some(group);
        humanity_core::frame_costs::set_vram_keyed("vram.textures", idx as u64, floor.texels.len() as u64 * 4);
    }

    fn write_rgba8(&self, texture: &wgpu::Texture, mip_level: u32, layer: u32, texels: &[u8], width: u32, height: u32) {
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture, mip_level, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, aspect: wgpu::TextureAspect::All },
            texels,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * width), rows_per_image: Some(height) },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }
}
