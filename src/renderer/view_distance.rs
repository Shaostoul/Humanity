//! HOW FAR OFF THE THING IN EACH PIXEL IS (2026-12-23): one picture of metres ahead of the eye, for the passes
//! that work on the finished picture: the near shade (near_shade.rs), the light in the air (lit_air.rs) and water.
//!
//! A planet's ground and the home's things are drawn one after the other with depths of their own, and the
//! second clears the first (docs/design/render-frame.md). So the ground's is read before that
//! ([`Renderer::read_ground_distance`]) and the scene's joins it after ([`Renderer::view_distance_scene`]): a
//! foot and the ground under it are then in one picture. Four smaller copies let a pass look far to the side
//! of a pixel without reading all over the graphics card's memory. It is made only while somebody asked for
//! it that frame.

use bytemuck::{Pod, Zeroable};

use super::{Camera, Renderer};

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
/// The picture and its smaller copies.
pub const LEVELS: u32 = 5;
const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/view_distance.wgsl"));

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Read {
    proj: [f32; 4],
}

struct Steps {
    read_layout: wgpu::BindGroupLayout,
    smaller_layout: wgpu::BindGroupLayout,
    read: wgpu::ComputePipeline,
    smaller: wgpu::ComputePipeline,
    /// The ground's projection and the scene's: two blocks, for both are written before either is read.
    blocks: [wgpu::Buffer; 2],
}

struct Picture {
    size: (u32, u32),
    all: wgpu::TextureView,
    levels: Vec<wgpu::TextureView>,
}

#[derive(Default)]
pub struct ViewDistance {
    /// Some pass reads it this frame.
    wanted: bool,
    steps: Option<Steps>,
    picture: Option<Picture>,
    /// The ground of this frame is in it.
    ground: bool,
    /// This frame's picture is whole.
    ready: bool,
}

fn sizes(size: (u32, u32)) -> impl Iterator<Item = (u32, u32)> {
    (0..LEVELS).map(move |l| ((size.0 >> l).max(1), (size.1 >> l).max(1)))
}

impl Steps {
    fn new(device: &wgpu::Device) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("view_distance"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let storage = |binding, access| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::StorageTexture { access, format: FORMAT, view_dimension: wgpu::TextureViewDimension::D2 },
            count: None,
        };
        let picture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let block = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(size_of::<Read>() as u64) },
            count: None,
        };
        let read_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("view_distance_read"),
            entries: &[block(0), picture(1, wgpu::TextureSampleType::Depth), storage(2, wgpu::StorageTextureAccess::ReadWrite)],
        });
        let smaller_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("view_distance_smaller"),
            entries: &[picture(3, wgpu::TextureSampleType::Float { filterable: false }), storage(4, wgpu::StorageTextureAccess::WriteOnly)],
        });
        let pipeline = |group: &wgpu::BindGroupLayout, entry: &str| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("view_distance"), bind_group_layouts: &[Some(group)], immediate_size: 0 });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let buffer = || {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("view_distance"),
                size: size_of::<Read>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Self { read: pipeline(&read_layout, "cs_read"), smaller: pipeline(&smaller_layout, "cs_smaller"), read_layout, smaller_layout, blocks: [buffer(), buffer()] }
    }
}

impl Picture {
    fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("view_distance"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: LEVELS.min(size.0.max(size.1).ilog2() + 1),
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let levels = (0..texture.mip_level_count())
            .map(|l| texture.create_view(&wgpu::TextureViewDescriptor { base_mip_level: l, mip_level_count: Some(1), ..Default::default() }))
            .collect();
        Self { size, all: texture.create_view(&Default::default()), levels }
    }
}

impl ViewDistance {
    /// The video memory it holds now.
    pub fn vram_bytes(&self) -> u64 {
        self.picture.as_ref().map_or(0, |p| sizes(p.size).map(|(w, h)| 4 * u64::from(w) * u64::from(h)).sum())
    }

    /// The picture and its smaller copies, once this frame's is whole.
    pub fn view(&self) -> Option<&wgpu::TextureView> {
        self.picture.as_ref().filter(|_| self.ready).map(|p| &p.all)
    }

    /// Get the picture ready for a view of this size. False: nobody wants one, or the view is a drawing.
    fn begin(&mut self, device: &wgpu::Device, camera: &Camera, size: (u32, u32)) -> bool {
        if !self.wanted {
            // Nobody asks: give the memory back.
            self.picture = None;
            return false;
        }
        if camera.projection_matrix().w_axis.w > 0.5 {
            return false; // orthographic: a drawing, not an eye
        }
        if self.steps.is_none() {
            self.steps = Some(Steps::new(device));
        }
        if self.picture.as_ref().is_none_or(|p| p.size != size) {
            self.picture = Some(Picture::new(device, size));
            self.ground = false;
        }
        true
    }

    fn read(&self, r: &Renderer, which: usize, proj: glam::Mat4, keep: bool, smaller: bool) {
        let (Some(s), Some(p)) = (&self.steps, &self.picture) else { return };
        let block = Read { proj: [proj.z_axis.z, proj.w_axis.z, f32::from(u8::from(keep)), 0.0] };
        r.queue.write_buffer(&s.blocks[which], 0, bytemuck::bytes_of(&block));
        let group = r.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("view_distance_read"),
            layout: &s.read_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: s.blocks[which].as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&r.depth_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&p.levels[0]) },
            ],
        });
        let copies: Vec<wgpu::BindGroup> = p
            .levels
            .windows(2)
            .filter(|_| smaller)
            .map(|w| {
                r.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("view_distance_smaller"),
                    layout: &s.smaller_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&w[0]) },
                        wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&w[1]) },
                    ],
                })
            })
            .collect();
        let mut encoder = r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("view_distance") });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("view_distance"), timestamp_writes: r.compute_pass_timer("gpu.view_distance") });
            pass.set_pipeline(&s.read);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(p.size.0.div_ceil(8), p.size.1.div_ceil(8), 1);
            pass.set_pipeline(&s.smaller);
            for (g, (w, h)) in copies.iter().zip(sizes(p.size).skip(1)) {
                pass.set_bind_group(0, g, &[]);
                pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
            }
        }
        // Handed in with the picture's other passes: a submit here would send the half of them that is there by now by itself, and wait
        // for the helpers that finish them (renderer/hand_in.rs).
        r.queue.hand_in(encoder);
    }
}

impl Renderer {
    /// Read how far off a planet's ground is, before the scene pass clears its depth, where the near shade or the
    /// air will ask. Call once a frame after the celestial passes; `ground` is false where there is none near
    /// enough to matter.
    pub fn read_ground_distance(&mut self, camera: &Camera, ground: bool) {
        let (shade, air, water) = (self.near_shade_wanted(), self.lit_air_wanted(), self.moving_water_wanted(camera));
        let mut v = std::mem::take(&mut self.view_distance);
        v.wanted = shade || air || water || self.clear_water.armed() || self.clear_vessels.wanted() || self.camera_blur.wanted();
        v.ready = false;
        v.ground = false;
        if v.begin(&self.device, camera, self.depth_size()) && ground {
            v.read(self, 0, camera.celestial_projection(), false, false);
            v.ground = true;
        }
        self.view_distance = v;
    }

    /// Read the scene's as well. Call when everything that is not see-through is drawn.
    pub fn view_distance_scene(&mut self, camera: &Camera) {
        let mut v = std::mem::take(&mut self.view_distance);
        if v.begin(&self.device, camera, self.depth_size()) {
            v.read(self, 1, camera.projection_matrix(), v.ground, true);
            v.ready = true;
        }
        self.view_distance = v;
        humanity_core::frame_costs::set_vram("vram.view_distance", self.view_distance.vram_bytes());
    }

    /// How large the picture being drawn now is: the window's, or an off-screen view's.
    pub(super) fn depth_size(&self) -> (u32, u32) {
        (self.depth_texture.width(), self.depth_texture.height())
    }
}
