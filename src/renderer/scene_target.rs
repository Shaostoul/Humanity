//! THE SCENE TARGET and THE PRESENT PASS (HDR scene target; the plan of
//! record is docs/design/hdr-scene-target.md).
//!
//! THE SCENE TARGET HOLDS LIGHT. Every scene pass draws linear radiance into a
//! [`SceneTarget`] (`Rgba16Float`), so lamps, the Sun and a fire keep how
//! bright they are past display white, and every blend (haze over ground,
//! cloud over sky, glass over a room) adds light as light adds. [`PresentPass`]
//! shows the finished frame on the display target: the Sun's glare, the look
//! somebody chose (renderer/picture_look.rs), the ONE tone curve (renderer/tone_curve.rs), the ONE dither, the 8-bit write. egui
//! draws after that, on the display target, and is never touched by any of
//! this. Until 2026-09-27 every shader tone-mapped its own output and wrote
//! 8-bit display values; until 2026-12-22 the target was float but still held
//! those values. The showcase key `present_dither` ("0" off, "1" on) turns the
//! dither off for the high-frequency gates, so they read the scene.
//!
//! THE RULES THIS FILE CARRIES:
//! * Every scene pipeline is built for [`Renderer::scene_format`], never for
//!   the display format. `tests/scene_format_lint.rs` checks every builder
//!   call site and makes every other read of the display format justify
//!   itself with an inline `display-format:` note.
//! * The present bind group layout has ONE `create_bind_group` site,
//!   [`PresentPass::bind`], shared by init, resize and the off-screen view
//!   scratch (the v0.1029 lesson: a layout with several creation sites is
//!   one missed edit away from a world-entry panic). The lint counts it.
//! * An off-screen view (a camera screen, the hi-res screenshot) draws into a
//!   view-sized SCRATCH target and is presented into its display target by
//!   the same pass. The scratch follows `view_depth.rs`'s parked/active rule:
//!   kept for the camera screens (the same size again in 100 ms), dropped
//!   after a one-off screenshot (a 7680 x 4320 scratch must not linger).

/// The picture on a display that shows more than white.
#[path = "hdr_display.rs"]
pub mod hdr_display;

use super::hand_in::TakesWork;
use super::exposure::Seen;
use super::picture_look::Rows;
use super::Renderer;
use humanity_core::frame_costs;
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

/// The format the scene is drawn in: a blendable, filterable core format (so
/// `Limits::default()` is enough), 8 bytes a pixel, light up to 65,504.
pub const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// How many codes the present's write quantises to, which is what the
/// dither is scaled by: 255 for the 8-bit formats a surface picks, 1023 for
/// 10-bit, 0 (no dither) for a float output, which does not quantise.
pub fn dither_levels(output: wgpu::TextureFormat) -> f32 {
    use wgpu::TextureFormat as F;
    match output {
        F::Rgba8Unorm | F::Rgba8UnormSrgb | F::Bgra8Unorm | F::Bgra8UnormSrgb => 255.0,
        F::Rgb10a2Unorm => 1023.0,
        _ => 0.0,
    }
}

/// The present pass's uniform (binding 1). See present.wgsl for the lanes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, PartialEq)]
pub(super) struct PresentParams {
    /// x: dither levels (0 = off). y: 1 when the output encodes sRGB. z: the glow's share. w: what tells how
    /// dark a pixel is (renderer/eye_night.rs), 0: no colour fades.
    pub(super) flags: [f32; 4],
    /// The eye's white (renderer/eye_white.rs), a row each for red, green and blue; w: the same of the colour of things in
    /// the dark (eye_night.rs).
    pub(super) white: [[f32; 4]; 3],
    /// What it lights (`Shown::page`).
    pub(super) page: [f32; 4],
    /// What it makes of a thing much brighter than the rest, and of colours in the dark (`Seen::own`).
    pub(super) own: [f32; 4],
    /// And of one much darker (`Seen::dark`).
    pub(super) dark: [f32; 4],
}

/// A colour target the scene is drawn into, with its own present bind group
/// (made once, with the texture, so presenting it costs no allocation).
pub struct SceneTarget {
    pub(super) texture: wgpu::Texture,
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    /// The glow's pictures (renderer/bloom.rs), while this target has one.
    bloom: Option<super::bloom::BloomChain>,
}

impl SceneTarget {
    /// A `width` x `height` target, bound for `present`. COPY_SRC for
    /// readbacks and COPY_DST for the tests' upload; neither changes how the
    /// target renders.
    pub fn new(device: &wgpu::Device, present: &PresentPass, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Scene Target"),
            size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SCENE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = present.bind(device, &view, None);
        Self { texture, view, bind_group, bloom: None }
    }

    /// Give this target its glow's pictures, or take them away.
    pub(super) fn set_bloom(&mut self, device: &wgpu::Device, present: &PresentPass, chain: Option<super::bloom::BloomChain>) {
        self.bind_group = present.bind(device, &self.view, chain.as_ref().map(|c| c.view()));
        self.bloom = chain;
    }

    pub(super) fn bloom(&self) -> Option<&super::bloom::BloomChain> {
        self.bloom.as_ref()
    }

    pub fn size(&self) -> (u32, u32) {
        (self.texture.width(), self.texture.height())
    }

    /// The view the scene passes render into. A clone is an `Arc` bump.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }
}

/// The full-screen pass that shows a [`SceneTarget`]'s light on a display target.
pub struct PresentPass {
    shader: wgpu::ShaderModule,
    bind_group_layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    params: wgpu::Buffer,
    output_format: wgpu::TextureFormat,
    /// The one dither (increment 4). On by default; the showcase key
    /// `present_dither` turns it off for the high-frequency gates.
    dither: bool,
    /// The share of each pixel's light the glow spreads (renderer/bloom.rs), 0 while it is off.
    bloom_share: f32,
    /// How the eye being shown to sees (renderer/exposure.rs).
    seen: Seen,
    /// What a target with no glow binds in its place: one black pixel.
    no_bloom: wgpu::TextureView,
    bloom_sampler: wgpu::Sampler,
    /// The Sun's glare (2026-10-21, renderer/sun_glare.rs): its uniform
    /// (`GlareParams`, zero = no glare) and the 1x1 share of the disc the
    /// view can see, written by the sun-visibility taps.
    glare: wgpu::Buffer,
    _sun_vis_texture: wgpu::Texture,
    sun_vis_view: wgpu::TextureView,
    /// The look of the picture being shown (renderer/picture_look.rs).
    look: wgpu::Buffer,
    /// The window's picture on an HDR display (hdr_display.rs), nothing on any other.
    hdr: hdr_display::HdrDisplay,
}

impl PresentPass {
    /// Build the pass for display targets in `output_format` (the swapchain's
    /// format: camera screens and hi-res capture targets use it too). The
    /// dither starts on.
    pub fn new(device: &wgpu::Device, output_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Present Shader"),
            source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(&super::sun_glare::with_glare(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/present.wgsl")))).into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Present BGL"),
            entries: &[
                // The scene target, read with textureLoad (no sampler).
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<PresentParams>() as u64),
                    },
                    count: None,
                },
                // The Sun's glare uniform (present.wgsl `GlareParams`).
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<super::sun_glare::GlareParams>() as u64),
                    },
                    count: None,
                },
                // The 1x1 share of the Sun's disc the view can see.
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                // The glow, half the scene's size, and its sampler (bloom.rs).
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                // The look of the picture (picture_look.rs).
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<Rows>() as u64),
                    },
                    count: None,
                },
            ],
        });
        let glare = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Present Glare"),
            contents: bytemuck::bytes_of(&super::sun_glare::GlareParams::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let sun_vis_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Sun Visible Share"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: super::sun_glare::SUN_VIS_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let sun_vis_view = sun_vis_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let no_bloom = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("No Bloom"),
                size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: SCENE_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let bloom_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Present Bloom Sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let look = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Present Look"),
            contents: bytemuck::bytes_of(&Rows::NONE),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let flags = present_flags(output_format, true, 0.0, &Seen::PLAIN);
        let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Present Params"),
            contents: bytemuck::bytes_of(&flags),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Present Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Present Pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: output_format,
                    // Replace, all four channels: the capture writes an RGBA
                    // PNG, so alpha is written too, as 1.
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            shader,
            bind_group_layout,
            pipeline,
            params,
            output_format,
            dither: true,
            bloom_share: 0.0,
            seen: Seen::PLAIN,
            no_bloom,
            bloom_sampler,
            glare,
            _sun_vis_texture: sun_vis_texture,
            sun_vis_view,
            look,
            hdr: Default::default(),
        }
    }

    /// The Sun's glare uniform (renderer/sun_glare.rs writes it per view).
    pub(super) fn glare_buffer(&self) -> &wgpu::Buffer {
        &self.glare
    }

    /// The 1x1 target the sun-visibility taps write the visible share into.
    pub(super) fn sun_vis_view(&self) -> &wgpu::TextureView {
        &self.sun_vis_view
    }

    /// The display format this pass writes.
    pub fn output_format(&self) -> wgpu::TextureFormat {
        self.output_format
    }

    /// Whether the one dither is on.
    pub fn dither(&self) -> bool {
        self.dither
    }

    /// Turn the dither on or off (the showcase key `present_dither`).
    pub fn set_dither(&mut self, queue: &impl TakesWork, on: bool) {
        self.dither = on;
        self.send_params(queue);
    }

    /// The look of the next picture shown (renderer/picture_look.rs `show_look`).
    pub(super) fn set_look(&self, queue: &impl TakesWork, rows: &Rows) {
        queue.write_buffer(&self.look, 0, bytemuck::bytes_of(rows));
    }

    /// The share of each pixel's light the glow spreads (renderer/bloom.rs).
    pub(super) fn set_bloom_share(&mut self, queue: &impl TakesWork, share: f32) {
        self.bloom_share = share;
        self.send_params(queue);
    }

    /// Show the next picture to an eye that sees like this (`exposure::Eyes::sees`).
    pub(super) fn set_seen(&mut self, queue: &impl TakesWork, seen: Seen) {
        if self.seen != seen {
            self.seen = seen;
            self.send_params(queue);
        }
    }

    fn send_params(&self, queue: &impl TakesWork) {
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&present_flags(self.output_format, self.dither, self.bloom_share, &self.seen)));
    }

    /// THE ONE `create_bind_group` site for the present layout. Every scene
    /// target (the window's, rebuilt on resize, and each view scratch) gets
    /// its bind group here, through `SceneTarget::new` and `set_bloom`.
    fn bind(&self, device: &wgpu::Device, scene_view: &wgpu::TextureView, glow: Option<&wgpu::TextureView>) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Present Bind Group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(scene_view) },
                wgpu::BindGroupEntry { binding: 1, resource: self.params.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: self.glare.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&self.sun_vis_view) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(glow.unwrap_or(&self.no_bloom)) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&self.bloom_sampler) },
                wgpu::BindGroupEntry { binding: 6, resource: self.look.as_entire_binding() },
            ],
        })
    }

    /// Encode the showing of `scene` on `output`, which must be in
    /// `output_format` and the same size as `scene`.
    pub fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &SceneTarget,
        output: &wgpu::TextureView,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Present Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output, depth_slice: None,
                resolve_target: None,
                // Every pixel is overwritten, so the old contents never matter.
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes,
            occlusion_query_set: None, multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &scene.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The present uniform for an output format, the dither switch, the glow's share and the eye.
pub(super) fn present_flags(output: wgpu::TextureFormat, dither: bool, bloom_share: f32, seen: &Seen) -> PresentParams {
    let levels = if dither { dither_levels(output) } else { 0.0 };
    let srgb = if output.is_srgb() { 1.0 } else { 0.0 };
    PresentParams { flags: [levels, srgb, bloom_share, seen.night[3]], white: [0, 1, 2].map(|i| seen.white.to.row(i).extend(seen.night[i]).to_array()), page: seen.white.page, own: seen.own, dark: seen.dark }
}

/// The off-screen views' scratch target and whether a view is being drawn.
/// Exactly one view is in flight at a time (`render_view_onto` is not
/// re-entrant), so one spare is the whole cache; two camera screens of
/// different sizes alternate re-creating it, the same trade `ViewDepth` made.
#[derive(Default)]
pub(super) struct ViewScene {
    pub(super) spare: Option<SceneTarget>,
    /// A view is drawing into `spare`; `end_view_scene` presents it.
    in_flight: bool,
}

impl Renderer {
    /// The format every scene pipeline is built for and the scene target is
    /// allocated in.
    pub fn scene_format(&self) -> wgpu::TextureFormat {
        SCENE_FORMAT
    }

    /// Whether the one dither is on (showcase `present_dither`).
    pub fn present_dither(&self) -> bool {
        self.present.dither()
    }

    /// Turn the one dither on or off (showcase `present_dither`).
    pub fn set_present_dither(&mut self, on: bool) {
        self.present.set_dither(&self.queue, on);
    }

    /// The view this frame's scene passes draw into.
    pub fn scene_view(&self) -> wgpu::TextureView {
        self.scene.view().clone()
    }

    /// Show the finished scene on `display` (the swapchain view), timed as
    /// `gpu.present` / `cpu.present`. Call after the last scene pass and
    /// before egui.
    pub fn present_scene(&mut self, display: &wgpu::TextureView) {
        self.present.set_seen(&self.queue, self.eyes.sees());
        let (gpu_id, cpu_id) = crate::renderer::gpu_costs::SceneView::Main.present_ids();
        let _cost = frame_costs::stage(cpu_id);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Present Encoder"),
        });
        // The Sun's glare, step 2: what the scene pass drew over the disc
        // (renderer/sun_glare.rs). Then the present adds the glare, and it is
        // reset for the next view.
        self.encode_sun_vis_scene(&mut encoder);
        self.encode_bloom(&mut encoder, &self.scene);
        self.show_look(true);
        self.present.encode(&mut encoder, &self.scene, display, self.pass_timer(gpu_id));
        self.encode_hdr_world(&mut encoder);
        self.queue.hand_in(encoder);
        self.end_sun_glare();
    }

    /// Rebuild the window's scene target at a new size (`resize`).
    pub(super) fn resize_scene_target(&mut self, width: u32, height: u32) {
        self.scene = SceneTarget::new(&self.device, &self.present, width, height);
        self.fit_scene_bloom();
    }

    /// Start an off-screen view: returns the view its scene passes draw
    /// into, a `width` x `height` scratch (reused when the parked one fits).
    /// Pair with [`end_view_scene`](Self::end_view_scene). A second `begin`
    /// before the `end` is refused (logged) and gets the scratch already in
    /// flight, so it can never be swapped out from under its passes.
    pub fn begin_view_scene(&mut self, width: u32, height: u32) -> wgpu::TextureView {
        let size = (width.max(1), height.max(1));
        if self.view_scene.in_flight {
            log::warn!("begin_view_scene called while a view is already in flight; drawing into that one");
        } else if self.view_scene.spare.as_ref().is_none_or(|s| s.size() != size) {
            self.view_scene.spare = Some(SceneTarget::new(&self.device, &self.present, size.0, size.1));
        }
        self.view_scene.in_flight = true;
        self.view_scene.spare.as_ref().expect("made above, or in flight").view().clone()
    }

    /// Finish an off-screen view: present its scratch into `display` (timed
    /// under `who`'s present ids), then keep the scratch parked (`retain`,
    /// the camera screens) or drop it (the one-off screenshot).
    pub fn end_view_scene(&mut self, display: &wgpu::TextureView, who: crate::renderer::gpu_costs::SceneView, retain: bool) {
        if std::mem::take(&mut self.view_scene.in_flight) {
            // A screenshot shows the glow the window shows. A camera screen and the Maps view do
            // not: the window's own glow falls on the one, and the other is a page.
            if !retain {
                self.fit_view_bloom();
            }
            self.present.set_seen(&self.queue, self.eyes.sees());
            if let Some(scratch) = self.view_scene.spare.as_ref() {
                let (gpu_id, cpu_id) = who.present_ids();
                let _cost = frame_costs::stage(cpu_id);
                let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("View Present Encoder"),
                });
                // The Sun's glare, step 2, for this view (see present_scene).
                self.encode_sun_vis_scene(&mut encoder);
                let own_eye = self.eyes.viewing().filter(|e| self.encode_meter(&mut encoder, scratch, e));
                self.encode_bloom(&mut encoder, scratch);
                // A screenshot has the look the window has; a screen inside the world is seen through it already.
                self.show_look(!retain);
                self.present.encode(&mut encoder, scratch, display, self.pass_timer(gpu_id));
                if let Some(eye) = own_eye {
                    eye.ask(&encoder);
                }
                self.queue.hand_in(encoder);
            }
        }
        self.end_sun_glare();
        if !retain {
            self.view_scene.spare = None;
        }
    }

    /// Drop a parked view scratch now (Maps increment 1: the Maps page keeps
    /// its view's scratch while open and gives it back when it closes). A
    /// view in flight keeps its scratch.
    pub fn release_view_scratch(&mut self) {
        if !self.view_scene.in_flight {
            self.view_scene.spare = None;
        }
    }

    /// Whether an off-screen view (a camera screen, the hi-res screenshot) is being drawn: its
    /// passes write no motion that anything reads, and take no jitter but a mirror's (renderer/taa.rs).
    pub(super) fn offscreen_view_active(&self) -> bool {
        // A mirror's reflection (renderer/mirror.rs) is an off-screen view too: its own textures.
        self.view_scene.in_flight || self.mirror_view_active()
    }

    /// Bytes held by the scene targets (the window's and a parked view
    /// scratch), for the Performance page's render-target slice.
    pub(super) fn scene_target_bytes(&self) -> u64 {
        crate::renderer::gpu_costs::texture_bytes(&self.scene.texture)
            + self.view_scene.spare.as_ref().map_or(0, |s| crate::renderer::gpu_costs::texture_bytes(&s.texture))
    }
}

#[cfg(test)]
#[path = "scene_target_tests.rs"]
mod tests;
