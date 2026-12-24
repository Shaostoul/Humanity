//! THE SKY CUBE (2026-12-22, docs/design/renderer-roadmap.md section 4, rung 3a): the sky round a
//! person on a planet and the ground under it, as a small cube with a mip for each roughness, made
//! every frame from the sky's picture ([`super::sky_view`]) by a compute pass
//! (assets/shaders/sky_cube.wgsl). The reflections pass ([`super::reflect`]) reads it for everything
//! glossy outdoors. Every frame, so nothing here can go stale: it is no reuse.
//!
//! Its frame is the person's own: +y the local up, +x the level direction toward the Sun.

use glam::Vec3;

use super::{atmo_luts, sky_view};

/// A face's side at the sharpest mip, in texels: 0.7 degrees each.
pub const SIZE: u32 = 128;
/// The mips, from a mirror (roughness 0) to a surface that scatters all round (1), a fifth of the way
/// each. The shader's `sky_cube_mip` (96-reflect.wgsl) says the same.
pub const MIPS: u32 = 6;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Where each mip's uniform starts in the one buffer (WebGPU's least alignment for an offset).
const UNIFORM_STRIDE: u64 = 256;

/// The colour the land has on average, under and round a person outdoors, and snow's. The picture knows no
/// ground, so a surface that mirrors downward reads this until a reflection can see the ground itself.
const GROUND: Vec3 = Vec3::new(0.15, 0.14, 0.11);
const SNOW: Vec3 = Vec3::splat(0.8);
/// Snow this deep hides the ground, metres.
const SNOW_HIDES_M: f32 = 0.03;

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
    table: [f32; 4],
    units: [f32; 4],
    day: [f32; 4],
    moon: [f32; 4],
    moon_at: [f32; 4],
    flash: [f32; 4],
    ground: [f32; 4],
}

/// What lights the place the cube is made for, in the scene's units.
#[derive(Clone, Copy, Debug)]
pub struct CubeSky {
    /// The leading light's (the Sun's, or by night the Moon's) on level ground over the clouds, over pi.
    pub day: Vec3,
    /// The Moon's light above the air while it leads, and the level direction to it in the cube's frame (x and z).
    pub moon: Option<(Vec3, [f32; 2])>,
    /// A flash of lightning on level ground, over pi.
    pub flash: Vec3,
    /// Whether the clouds over the camera are known (`Renderer::cloud_shade_rows`), and less as it rises through them.
    pub clouds: f32,
    /// How deep the snow lies, metres.
    pub snow_m: f32,
    /// This frame's exposure, which the cube is kept at.
    pub exposure: f32,
}

fn uniforms(m: u32, sky: &CubeSky) -> SkyCubeUniforms {
    let (moon, at) = sky.moon.unwrap_or((Vec3::ZERO, [1.0, 0.0]));
    let ground = GROUND.lerp(SNOW, (sky.snow_m / SNOW_HIDES_M).clamp(0.0, 1.0));
    SkyCubeUniforms {
        mip: [(SIZE >> m) as f32, mip_roughness(m), sky.exposure, sky.clouds],
        table: [sky_view::SKY_VIEW_W, sky_view::SKY_VIEW_H, sky_view::PICTURE_W, sky_view::PICTURE_H].map(|n| n as f32),
        units: [atmo_luts::SUN_UNITS, atmo_luts::NIGHT_SKY, sky_view::MOON_ROW as f32, 0.0],
        day: sky.day.extend(0.0).to_array(),
        moon: moon.extend(if sky.moon.is_some() { 1.0 } else { 0.0 }).to_array(),
        moon_at: [at[0], at[1], 0.0, 0.0],
        flash: sky.flash.extend(0.0).to_array(),
        ground: ground.extend(0.0).to_array(),
    }
}

/// Where `toward` stands in the cube's frame, laid level: its x (toward the Sun, `ahead`) and z.
pub fn level_in_cube(toward: Vec3, up: Vec3, ahead: Vec3) -> [f32; 2] {
    let level = level_toward(toward, up);
    [level.dot(ahead), level.dot(ahead.cross(up))]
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
                    layout: &pso.get_bind_group_layout(0),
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

    /// Make the cube from this frame's picture of the sky (call after the celestial pass drew that).
    pub fn encode(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, sky: &CubeSky, timestamp_writes: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        for m in 0..MIPS {
            queue.write_buffer(&self.uniforms, UNIFORM_STRIDE * m as u64, bytemuck::bytes_of(&uniforms(m, sky)));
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
