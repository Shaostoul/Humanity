//! THE SKY CUBE (2026-12-22, docs/design/renderer-roadmap.md section 4, rung 3a): the sky round a
//! person on a planet and the ground under it, as a small cube with a mip for each roughness, made
//! every frame from the sky-view table ([`super::sky_view`]) by a compute pass
//! (assets/shaders/sky_cube.wgsl). The reflections pass ([`super::reflect`]) reads it for everything
//! glossy outdoors. Every frame, so nothing here can go stale: it is no reuse.
//!
//! Its frame is the person's own: +y the local up, +x the level direction toward the Sun.

use glam::Vec3;

/// A face's side at the sharpest mip, in texels: 0.7 degrees each.
pub const SIZE: u32 = 128;
/// The mips, from a mirror (roughness 0) to a surface that scatters all round (1), a fifth of the way
/// each. The shader's `sky_cube_mip` (96-reflect.wgsl) says the same.
pub const MIPS: u32 = 6;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Where each mip's uniform starts in the one buffer (WebGPU's least alignment for an offset).
const UNIFORM_STRIDE: u64 = 256;

/// The colour the land has on average, under and round a person outdoors. The table knows no ground, so
/// a surface that mirrors downward reads this until a reflection can see the ground itself.
const GROUND: [f32; 3] = [0.15, 0.14, 0.11];

/// The roughness mip `m` is filtered for.
pub fn mip_roughness(m: u32) -> f32 {
    m as f32 / (MIPS - 1) as f32
}

/// The video memory the cube takes.
pub fn bytes() -> u64 {
    (0..MIPS).map(|m| 6 * 8 * ((SIZE >> m) as u64).pow(2)).sum()
}

/// GPU twin of `SkyCubeUniforms` in sky_cube.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct SkyCubeUniforms {
    mip: [f32; 4],
    ground: [f32; 4],
    sun: [f32; 4],
}

/// The Sun over the place the cube is made for.
#[derive(Clone, Copy, Debug)]
pub struct CubeSun {
    pub colour: [f32; 3],
    /// Its strength as the lit surfaces have it (`evaluate_light`), the day's share included.
    pub strength: f32,
    /// The sine of its height over the horizon.
    pub height: f32,
}

fn uniforms(m: u32, sun: CubeSun) -> SkyCubeUniforms {
    let light = super::sky_ambient::SKY_LUT_EXPOSURE * super::sky_ambient::SKY_AMBIENT_LUT_SCALE;
    SkyCubeUniforms {
        mip: [(SIZE >> m) as f32, mip_roughness(m), light, sun.strength * sun.height.max(0.0) / std::f32::consts::PI],
        ground: [GROUND[0], GROUND[1], GROUND[2], 0.0],
        sun: [sun.colour[0], sun.colour[1], sun.colour[2], 0.0],
    }
}

/// The level direction toward the Sun for a person whose up is `up`; any level one with the Sun
/// straight overhead (the sky is then the same all round).
pub fn level_toward(sun: Vec3, up: Vec3) -> Vec3 {
    let level = sun - up * sun.dot(up);
    if level.length_squared() > 1.0e-8 {
        level.normalize()
    } else {
        up.any_orthonormal_vector()
    }
}

pub struct SkyCube {
    _texture: wgpu::Texture,
    /// All six faces and every mip, for the reader.
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    pso: wgpu::ComputePipeline,
    mips: Vec<wgpu::BindGroup>,
}

impl SkyCube {
    pub fn new(device: &wgpu::Device, sky_table: &wgpu::TextureView) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Sky Cube"),
            size: wgpu::Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 6 },
            mip_level_count: MIPS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("Sky Cube"),
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Sky Cube Sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Sky Cube Uniforms"),
            size: UNIFORM_STRIDE * MIPS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Sky Cube Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pso = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Sky Cube Pipeline"),
            layout: None,
            module: &module,
            entry_point: Some("cs_sky_cube"),
            compilation_options: Default::default(),
            cache: None,
        });
        let layout = pso.get_bind_group_layout(0);
        let mips = (0..MIPS)
            .map(|m| {
                let face = texture.create_view(&wgpu::TextureViewDescriptor {
                    label: Some("Sky Cube Mip"),
                    dimension: Some(wgpu::TextureViewDimension::D2Array),
                    base_mip_level: m,
                    mip_level_count: Some(1),
                    ..Default::default()
                });
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Sky Cube Bind Group"),
                    layout: &layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                buffer: &uniforms,
                                offset: UNIFORM_STRIDE * m as u64,
                                size: wgpu::BufferSize::new(std::mem::size_of::<SkyCubeUniforms>() as u64),
                            }),
                        },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(sky_table) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&face) },
                    ],
                })
            })
            .collect();
        Self { _texture: texture, view, sampler, uniforms, pso, mips }
    }

    /// Make the cube from this frame's sky table (call after the celestial pass drew that).
    pub fn encode(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, sun: CubeSun, timestamp_writes: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        for m in 0..MIPS {
            queue.write_buffer(&self.uniforms, UNIFORM_STRIDE * m as u64, bytemuck::bytes_of(&uniforms(m, sun)));
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Sky Cube Pass"), timestamp_writes });
        pass.set_pipeline(&self.pso);
        for (m, group) in self.mips.iter().enumerate() {
            pass.set_bind_group(0, group, &[]);
            let tiles = (SIZE >> m).div_ceil(8);
            // The six faces are one workgroup deep.
            pass.dispatch_workgroups(tiles, tiles, 6);
        }
    }
}

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/sky_cube.wgsl"));
