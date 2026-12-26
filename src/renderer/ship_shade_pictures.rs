//! The ship's shade in a picture without the game: the camera's group with the shadow atlas in it, and one frame's view from the star
//! (ship_shade.rs), for the snapshot tests of the leaves and the outside.

use super::*;
use crate::renderer::big_leaves::BigLeaves;
use crate::renderer::local_shadows::{self, pack_table, AtlasView, FromAbove, SUN_SLOPE};
use crate::renderer::shadow_transmit::{NOTHING_M, TRANSMIT_DIVISOR, TRANSMIT_FORMAT};
use crate::renderer::ship_outside::ShipOutside;

const SIDE: u32 = 2048;

pub struct Shades {
    /// The camera's group: its numbers, and the shadow atlas as pipeline.rs has it.
    pub layout: wgpu::BindGroupLayout,
    shade: ShipShade,
    /// The atlas and a stand-in for it, one tile each; what is let through.
    atlas: wgpu::TextureView,
    empty: wgpu::TextureView,
    through: wgpu::TextureView,
    sampler: wgpu::Sampler,
    table: wgpu::Buffer,
}

impl Shades {
    pub fn new(device: &wgpu::Device) -> Self {
        use wgpu::BindingType as T;
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let buffer = |ty| T::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let (both, pixel) = (wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::ShaderStages::FRAGMENT);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera with shadows"),
            entries: &[
                entry(0, both, buffer(wgpu::BufferBindingType::Uniform)),
                entry(8, pixel, T::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false }),
                entry(9, pixel, T::Sampler(wgpu::SamplerBindingType::Comparison)),
                entry(10, pixel, buffer(wgpu::BufferBindingType::Storage { read_only: true })),
                entry(11, pixel, T::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
            ],
        });
        let picture = |side: u32, format, dimension| {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("ship shade"),
                size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), ..Default::default() })
        };
        let (depth, layers) = (wgpu::TextureFormat::Depth32Float, wgpu::TextureViewDimension::D2Array);
        Self {
            shade: ShipShade::new(device),
            atlas: picture(SIDE, depth, layers),
            empty: picture(1, depth, layers),
            through: picture(SIDE / TRANSMIT_DIVISOR, TRANSMIT_FORMAT, wgpu::TextureViewDimension::D2),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor { compare: Some(wgpu::CompareFunction::LessEqual), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
            // Zeros: no view.
            table: device.create_buffer(&wgpu::BufferDescriptor { label: Some("ship shade"), size: 1024, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            layout,
        }
    }

    /// The group of a camera whose numbers are in `held`.
    pub fn group(&self, device: &wgpu::Device, held: &wgpu::Buffer) -> wgpu::BindGroup {
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera with shadows"),
            layout: &self.layout,
            entries: &[
                entry(0, held.as_entire_binding()),
                entry(8, wgpu::BindingResource::TextureView(&self.atlas)),
                entry(9, wgpu::BindingResource::Sampler(&self.sampler)),
                entry(10, self.table.as_entire_binding()),
                entry(11, wgpu::BindingResource::TextureView(&self.through)),
            ],
        })
    }

    /// The star's view for this picture, in the order of `render_shadow_atlas`: what is solid, the nearest leaves, all of them. `leaves` and
    /// `outside` have sent their numbers.
    pub fn draw(&self, device: &wgpu::Device, queue: &wgpu::Queue, ask: &ShipShadeAsk, leaves: &BigLeaves, outside: &ShipOutside) {
        let level = ShadowLevel { sun_tile: SIDE, ..local_shadows::parse_levels(None).remove(0) };
        let seen = view(&level, ask, ask.middle, false).expect("a view").view;
        let v = AtlasView {
            view_proj: seen.view_proj,
            tile: (0, 0, SIDE),
            origin: seen.toward,
            ortho: true,
            texel_m: seen.texel_m,
            range: 0.0,
            partial: true,
            beyond: None,
            deep_m: seen.deep_m,
            light: SUN_SLOPE,
        };
        let mut rows = pack_table(&[], &[], std::slice::from_ref(&v), None, FromAbove::default(), SIDE, 1.0, 1);
        rows[2] = row(rows[0][1] as usize, &seen, ask.middle);
        queue.write_buffer(&self.table, 0, bytemuck::cast_slice(&rows));
        let [solids, film] = self.shade.groups(device, queue, &told(&v, ask.middle), &self.empty, &self.atlas);
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.atlas,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            outside.shade(&mut pass, &solids);
        }
        leaves.shade_nearest(&mut encoder, &film, None);
        {
            let nothing = wgpu::Color { r: 1.0, g: 1.0, b: 1.0, a: f64::from(NOTHING_M) };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.through,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(nothing), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            leaves.shade(&mut pass, &film);
        }
        queue.submit([encoder.finish()]);
    }
}
