//! CLEAR TANKS AND PIPES (docs/design/clear-pipes-and-tanks.md): the liquid that stands in a clear tank or goes
//! through a clear pipe, at its true level and speed.
//!
//! One draw for all of them: a 48-sided shape round each tube, whose shader (assets/shaders/clear_vessels.wgsl) follows
//! the line of sight through the liquid and shows the picture of everything solid from where it comes out. The clear
//! wall round it is glass like any other, drawn after it with everything else that is see-through, so the lamps glint
//! in it and the room stands in it by the rules every window has.
//!
//! WHERE IN THE FRAME. After everything solid, since that is the picture it bends (renderer/scene_copy.rs), and before
//! the glass. A frame with no tube in view takes no picture and costs nothing. A view that is not the window's (a
//! mirror, a camera screen) shows the clear wall without its liquid.
//!
//! What stands in each tube comes from engine/clear_vessels.rs, made anew every frame.

use glam::{Quat, Vec3};

use super::camera::Camera;
use super::{scene_copy::SceneCopy, scene_target::SCENE_FORMAT, taa, Renderer};

const BODY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/clear_vessels.wgsl"));
const BINDINGS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/00-bindings-vertex.wgsl"));
const WATER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/92-clear-water.wgsl"));

/// Corners of the shape drawn round a tube: `SIDES` in the shader, two triangles each.
const CORNERS: u32 = 48 * 6;

/// A tube with a liquid in it, in render space, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tube {
    /// The middle of its foot, and from standing upright to how it lies.
    pub foot: Vec3,
    pub turn: Quat,
    /// How far the liquid reaches from its middle, and how long the tube is.
    pub radius: f32,
    pub long: f32,
    /// How high the liquid stands: `long` or more is full.
    pub level: f32,
    /// How the surface leans, metres up for each metre across, along its own x and z.
    pub lean: [f32; 2],
    /// What a metre of the liquid takes of red, green and blue light (exp(-takes x metres) is left).
    pub takes: [f32; 3],
    /// One bubble in each so many metres of it, 0 for none, and how far they have gone.
    pub bubble_every: f32,
    pub gone: f32,
    pub seed: f32,
}

impl Tube {
    fn packed(&self) -> [f32; 20] {
        let (f, q, t) = (self.foot, self.turn, self.takes);
        [
            f.x, f.y, f.z, self.radius,
            q.x, q.y, q.z, q.w,
            self.long, self.level, self.lean[0], self.lean[1],
            t[0], t[1], t[2], self.bubble_every,
            self.gone, self.seed, 0.0, 0.0,
        ]
    }

    /// Whether any of it can be in a view of these planes: the ball round it against each.
    fn in_view(&self, view_proj: &glam::Mat4) -> bool {
        let middle = self.foot + self.turn * Vec3::new(0.0, self.long * 0.5, 0.0);
        let ball = (self.long * 0.5).hypot(self.radius);
        let rows = view_proj.transpose();
        let side = |p: glam::Vec4| p.dot(middle.extend(1.0)) >= -ball * p.truncate().length();
        side(rows.w_axis + rows.x_axis) && side(rows.w_axis - rows.x_axis) && side(rows.w_axis + rows.y_axis) && side(rows.w_axis - rows.y_axis) && side(rows.w_axis)
    }
}

const STRIDE: usize = std::mem::size_of::<[f32; 20]>();

struct Step {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

/// The renderer's own.
#[derive(Default)]
pub struct ClearVessels {
    /// This frame's, those in view, and how many there were before that was asked.
    tubes: Vec<[f32; 20]>,
    step: Option<Step>,
    instances: Option<(wgpu::Buffer, usize)>,
    copy: SceneCopy,
}

/// The text of `src` from `start`, which stands in it once, to the end of that block.
pub(super) fn block<'a>(src: &'a str, start: &str) -> &'a str {
    let from = src.find(start).unwrap_or_else(|| panic!("the megashader has no {start:?}"));
    let end = src[from..].find("\n}").map_or(src.len(), |e| from + e + 2);
    &src[from..end]
}

/// The whole shader: the megashader's own text for what it shares with it, then its own.
pub(super) fn source() -> String {
    let (bindings, water) = (BINDINGS.replace("\r\n", "\n"), WATER.replace("\r\n", "\n"));
    let mut out = String::new();
    for (src, start) in [
        (&bindings, "struct CameraUniforms {"),
        (&bindings, "fn taa_jitter("),
        (&bindings, "fn taa_motion("),
        (&water, "fn sea_on_screen("),
        (&water, "fn sea_far_at("),
        (&water, "fn sea_light_at("),
    ] {
        out.push_str(block(src, start));
        out.push('\n');
    }
    out.push_str(BODY);
    out
}

fn build(device: &wgpu::Device, camera: &wgpu::BindGroupLayout) -> Step {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("clear_vessels"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("clear_vessels"), source: wgpu::ShaderSource::Wgsl(source().into()) });
    let whole = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("clear_vessels"),
        bind_group_layouts: &[Some(camera), Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("clear_vessels"),
        layout: Some(&whole),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_tube"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: STRIDE as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
            })],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_tube"),
            targets: &taa::scene_targets(SCENE_FORMAT, wgpu::BlendState::REPLACE, true),
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState { cull_mode: Some(wgpu::Face::Back), ..Default::default() },
        // As everything solid in the scene: the larger depth is the nearer.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("clear_vessels"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    Step { pipeline, layout, sampler }
}

impl ClearVessels {
    /// This frame's tubes; those out of view are left out. Call before the scene is drawn.
    pub fn set(&mut self, camera: &Camera, tubes: &[Tube]) {
        let view = camera.view_projection_matrix();
        self.tubes.clear();
        self.tubes.extend(tubes.iter().filter(|t| t.level > 0.0 && t.long > 0.0 && t.in_view(&view)).map(Tube::packed));
    }

    /// Whether it will ask for the picture's distances this frame (renderer/view_distance.rs).
    pub(super) fn wanted(&self) -> bool {
        !self.tubes.is_empty()
    }
}

impl Renderer {
    /// Draw the liquids over `view`. Call when everything solid is drawn and its distances are read
    /// (`view_distance_scene`), before what is see-through.
    pub fn render_clear_vessels_onto(&mut self, view: &wgpu::TextureView) {
        let _cost = humanity_core::frame_costs::stage("cpu.clear_vessels");
        if self.clear_vessels.tubes.is_empty() {
            self.clear_vessels.copy.drop_picture();
            humanity_core::frame_costs::set_vram("vram.clear_vessels", 0);
            return;
        }
        let (device, size) = (self.device.clone(), self.depth_size());
        let mut v = std::mem::take(&mut self.clear_vessels);
        v.copy.fit(&device, size);
        let step = v.step.get_or_insert_with(|| build(&device, &self.pipeline.camera_bind_group_layout));
        if v.instances.as_ref().is_none_or(|(_, room)| *room < v.tubes.len()) {
            let room = v.tubes.len().next_power_of_two().max(16);
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("clear_vessels"),
                size: (room * STRIDE) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            v.instances = Some((buffer, room));
        }
        humanity_core::frame_costs::set_vram("vram.clear_vessels", v.copy.vram_bytes());
        if let (Some((instances, _)), Some(picture), Some(far)) = (&v.instances, v.copy.view(), self.view_distance.view()) {
            self.queue.write_buffer(instances, 0, bytemuck::cast_slice(&v.tubes));
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("clear_vessels"),
                layout: &step.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(picture) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&step.sampler) },
                ],
            });
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("clear_vessels") });
            v.copy.take(&device, &mut encoder, view, far, None, self.pass_timer("gpu.vessels_copy"));
            {
                let [motion, near, surf] = self.motion_attachments(taa::MotionLoad::Load);
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("clear_vessels"),
                    timestamp_writes: self.pass_timer("gpu.clear_vessels"),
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
                        view: &self.depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                pass.set_pipeline(&step.pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &group, &[]);
                pass.set_vertex_buffer(0, instances.slice(..));
                pass.draw(0..CORNERS, 0..v.tubes.len() as u32);
            }
            self.queue.hand_in(encoder);
        }
        self.clear_vessels = v;
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "clear_vessels_tests.rs"]
mod tests;
