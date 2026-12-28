//! The finished picture's look, and the line round what you can use (2026-12-22,
//! docs/design/visual-effects.md, blocks 6 and 7).
//!
//! A LOOK is a row of `data/looks.ron`: cartoon, sketch, big pixels, paint, night, heat. It changes the
//! picture after its brightness is set and before any menu is drawn on it, so words stay readable. All
//! looks are one shader (`effect_look.wgsl`) and a row is its numbers, so a new look is a text edit. With
//! none chosen nothing runs: the scene is presented straight to the screen.
//!
//! THE HEAT VIEW is a look too. What is warm is told by place and size ([`Warm`]): a person, an animal, a
//! fire, a machine that runs; the shader colours the scene near each one's middle line.
//!
//! THE LINE: the chosen things are drawn into a mask where they are seen, and the dots beside the mask
//! are drawn on the screen. Its colour is the theme's own accent.

use super::hand_in::TakesWork;
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

use super::camera::Camera;
use super::{RenderObject, Renderer};

/// The file, under the data folder.
pub const FILE: &str = "looks.ron";

/// One look: data/looks.ron says what each number does.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub lines: f32,
    pub line_px: f32,
    pub line_color: (f32, f32, f32),
    pub steps: f32,
    pub pixel_px: f32,
    pub paint_px: f32,
    pub hatch: f32,
    pub paper: (f32, f32, f32),
    pub saturation: f32,
    pub contrast: f32,
    pub bright: f32,
    pub tint: (f32, f32, f32),
    pub lift: f32,
    pub dark_tone: f32,
    pub wash: f32,
    pub grain: f32,
    pub vignette: f32,
    pub scan: f32,
    pub heat: f32,
    pub streaks: f32,
    /// A colour laid over the whole picture, and how much of it: 1 hides the picture.
    pub veil: f32,
    pub veil_color: (f32, f32, f32),
}

impl Default for Look {
    /// The picture as it is.
    fn default() -> Self {
        Self {
            lines: 0.0,
            line_px: 1.0,
            line_color: (0.0, 0.0, 0.0),
            steps: 0.0,
            pixel_px: 0.0,
            paint_px: 0.0,
            hatch: 0.0,
            paper: (1.0, 1.0, 1.0),
            saturation: 1.0,
            contrast: 1.0,
            bright: 1.0,
            tint: (1.0, 1.0, 1.0),
            lift: 0.0,
            dark_tone: 0.0,
            wash: 0.0,
            grain: 0.0,
            vignette: 0.0,
            scan: 0.0,
            heat: 0.0,
            streaks: 0.0,
            veil: 0.0,
            veil_color: (1.0, 1.0, 1.0),
        }
    }
}

/// A look as the shader is told it (effect_look.wgsl's `Look`, the same order).
pub type Numbers = [f32; 32];

impl Look {
    pub fn numbers(&self) -> Numbers {
        let (l, p, t, v) = (self.line_color, self.paper, self.tint, self.veil_color);
        [
            self.lines, self.line_px, self.steps, self.pixel_px, self.paint_px, self.hatch, self.saturation, self.contrast, l.0, l.1, l.2, self.bright, p.0, p.1, p.2, self.lift, t.0, t.1, t.2,
            self.grain, self.vignette, self.scan, self.heat, self.streaks, v.0, v.1, v.2, self.veil, self.dark_tone, self.wash, 0.0, 0.0,
        ]
    }
}

/// The line round what you can use.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    pub width_px: f32,
    pub strength: f32,
}

/// The whole file.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Looks {
    pub outline: Outline,
    /// The ones a person can choose.
    pub looks: BTreeMap<String, Look>,
    /// The ones an effect puts on the picture for a moment (its `Look` layer).
    pub moments: BTreeMap<String, Look>,
}

impl Default for Looks {
    fn default() -> Self {
        Self { outline: Outline { width_px: 2.5, strength: 0.9 }, looks: BTreeMap::new(), moments: BTreeMap::new() }
    }
}

impl Looks {
    fn parse(text: &str) -> Result<Self, String> {
        let l: Looks = humanity_core::data_parse::parse_ron(text.as_bytes())?;
        let bad = |v: &[f32]| v.iter().any(|n| !(0.0..=64.0).contains(n));
        if bad(&[l.outline.width_px, l.outline.strength]) {
            return Err("the outline's numbers must be 0 to 64".into());
        }
        match l.looks.iter().chain(&l.moments).find(|(_, look)| bad(&look.numbers())) {
            Some((name, _)) => Err(format!("{name:?} has a number that is not 0 to 64")),
            None => Ok(l),
        }
    }

    /// Whether there is one of that name.
    pub fn has(&self, name: &str) -> bool {
        self.moments.contains_key(name) || self.looks.contains_key(name)
    }

    /// How much brighter it can make the picture, for the flash guard; a name there is none of changes nothing.
    pub fn loud(&self, name: &str) -> f32 {
        let l = self.moments.get(name).or_else(|| self.looks.get(name));
        // What `dark_tone` adds is most at a quarter of white: 0.106 of it.
        l.map_or(1.0, |l| l.bright * l.tint.0.max(l.tint.1).max(l.tint.2) * l.contrast + l.lift + l.veil * l.veil_color.0.max(l.veil_color.1).max(l.veil_color.2) + l.dark_tone * 0.11)
    }

    /// The numbers of a frame: the chosen look, and `much` of the way to a moment's. None when that is
    /// the picture as it is. `still` (Reduce motion) takes out what pulls the picture about.
    pub fn now(&self, chosen: &str, moment: Option<(&str, f32)>, still: bool) -> Option<Numbers> {
        let plain = Look::default().numbers();
        let mut now = self.looks.get(chosen).map_or(plain, Look::numbers);
        if let Some((to, much)) = moment.and_then(|(name, much)| Some((self.moments.get(name).or_else(|| self.looks.get(name))?.numbers(), much))) {
            now.iter_mut().zip(to).for_each(|(n, to)| *n += (to - *n) * much.clamp(0.0, 1.0));
        }
        if still {
            now[STREAKS] = 0.0;
        }
        (now != plain).then_some(now)
    }
}

/// Where in [`Numbers`] these are.
const STREAKS: usize = 23;
pub const HEAT: usize = 22;

static LOOKS: RwLock<Option<Arc<Looks>>> = RwLock::new(None);

/// Read the file again (it was saved). One that does not read changes nothing, and the log says why.
pub fn reload(data_dir: &std::path::Path) {
    let read = humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Looks::parse);
    let mut now = LOOKS.write().unwrap_or_else(|e| e.into_inner());
    match read {
        Ok(l) => *now = Some(Arc::new(l)),
        Err(e) => {
            log::error!("data/{FILE} is not used: {e}");
            now.get_or_insert_with(Arc::default);
        }
    }
}

/// Everything in the file.
pub fn all() -> Arc<Looks> {
    if let Some(l) = LOOKS.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return l.clone();
    }
    reload(&humanity_core::storage::data_dir());
    LOOKS.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

/// The most warm things the heat view shows at a time, the nearest first.
pub const MOST_WARM: usize = 64;

/// Something warm, in render space (effect_look.wgsl's `Warm`, the same order).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Warm {
    pub foot: [f32; 3],
    /// How far from its middle line it is warm, metres.
    pub reach_m: f32,
    pub top: [f32; 3],
    /// How warm: a person is 0.75, a fire 1.
    pub warmth: f32,
}

/// What the shader is told of a look.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Told {
    look: Numbers,
    how: [f32; 4],
    depth: [f32; 4],
    back: [f32; 16],
}

/// What the line's shaders are told.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineTold {
    view_proj: [f32; 16],
    color: [f32; 4],
    how: [f32; 4],
}

/// The rows of a thing's place, turn and size.
type Rows = [[f32; 4]; 3];

/// One picture that is written and then read in the same frame. reuse: not a reuse: it is written anew
/// each frame it is read; only its memory is kept while the size holds.
struct Picture {
    size: (u32, u32),
    view: wgpu::TextureView,
}

impl Picture {
    fn new(device: &wgpu::Device, label: &str, size: (u32, u32), format: wgpu::TextureFormat) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Self { size, view: texture.create_view(&Default::default()) }
    }
}

const MASK: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// The pipelines, made the first time a look or a line is wanted.
pub struct LookPass {
    look: wgpu::RenderPipeline,
    look_layout: wgpu::BindGroupLayout,
    mask: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    mask_layout: wgpu::BindGroupLayout,
    line_layout: wgpu::BindGroupLayout,
    told: wgpu::Buffer,
    warm: wgpu::Buffer,
    line_told: wgpu::Buffer,
    things: wgpu::Buffer,
    smooth_edge: wgpu::Sampler,
    /// The screen's format, which the scene is presented in and the look drawn in.
    format: wgpu::TextureFormat,
    /// The finished picture, before its look.
    picture: Option<Picture>,
    /// Where the chosen things are.
    masked: Option<Picture>,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None }
}

fn uniform<T>(times: usize) -> wgpu::BindingType {
    wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new((std::mem::size_of::<T>() * times) as u64) }
}

fn texture(sample_type: wgpu::TextureSampleType) -> wgpu::BindingType {
    wgpu::BindingType::Texture { sample_type, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }
}

fn buffer(device: &wgpu::Device, label: &str, size: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

impl LookPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let filtered = texture(wgpu::TextureSampleType::Float { filterable: true });
        let look_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Look"),
            entries: &[
                entry(0, uniform::<Told>(1)),
                entry(1, filtered),
                entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
                entry(3, texture(wgpu::TextureSampleType::Depth)),
                entry(4, uniform::<Warm>(MOST_WARM)),
            ],
        });
        let mask_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Outline mask"), entries: &[entry(0, uniform::<LineTold>(1))] });
        let line_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("Outline"), entries: &[entry(0, uniform::<LineTold>(1)), entry(1, filtered)] });
        let module = |label: &str, text: &'static str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(text.into()) });
        let look_shader = module("Look", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_look.wgsl")));
        let line_shader = module("Outline", include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/effect_outline.wgsl")));
        let pipeline = |label: &str, group: &wgpu::BindGroupLayout, module: &wgpu::ShaderModule, (vs, fs): (&str, &str), buffers: &[Option<wgpu::VertexBufferLayout<'_>>], format, blend, depth_stencil| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(group)], immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let corner = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<humanity_core::vertex::Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3] };
        let rows = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Rows>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4] };
        // The scene's own depth holds the thing already, drawn a hair aside by the anti-aliasing: a
        // little nearer (depth is 1 up close), it is in front of itself and still behind a wall. Never by more
        // than `clamp`, 5 mm at a metre and 5 cm at three: a side seen nearly edge on has no end to its slope, and
        // came through a wall two metres in front of it (seen red 2026-12-23, `the_line_is_round_what_is_seen`).
        let depth = wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: wgpu::DepthBiasState { constant: 20_000, slope_scale: 4.0, clamp: 0.0005 },
        };
        Self {
            look: pipeline("Look", &look_layout, &look_shader, ("vs_whole", "fs_look"), &[], format, None, None),
            mask: pipeline("Outline mask", &mask_layout, &line_shader, ("vs_mask", "fs_mask"), &[Some(corner), Some(rows)], MASK, None, Some(depth)),
            line: pipeline("Outline", &line_layout, &line_shader, ("vs_whole", "fs_line"), &[], format, Some(wgpu::BlendState::ALPHA_BLENDING), None),
            look_layout,
            mask_layout,
            line_layout,
            told: buffer(device, "Look", std::mem::size_of::<Told>(), wgpu::BufferUsages::UNIFORM),
            warm: buffer(device, "Warm things", std::mem::size_of::<Warm>() * MOST_WARM, wgpu::BufferUsages::UNIFORM),
            line_told: buffer(device, "Outline", std::mem::size_of::<LineTold>(), wgpu::BufferUsages::UNIFORM),
            things: buffer(device, "Outlined things", std::mem::size_of::<Rows>() * 16, wgpu::BufferUsages::VERTEX),
            smooth_edge: device.create_sampler(&wgpu::SamplerDescriptor { label: Some("Look"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
            format,
            picture: None,
            masked: None,
        }
    }

    /// The picture the scene is presented into, to be read by the look.
    pub fn picture(&mut self, device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
        if self.picture.as_ref().is_none_or(|p| p.size != size) {
            self.picture = Some(Picture::new(device, "Picture before its look", size, self.format));
        }
        self.picture.as_ref().map(|p| p.view.clone()).expect("made above")
    }

    /// Draw `picture` in its look onto `screen`; `clock` is what moves in it goes by.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, (view_proj, projection): (Mat4, Mat4), look: Numbers, clock: f32, warm: &[Warm], depth: &wgpu::TextureView, screen: &wgpu::TextureView, timing: Option<wgpu::RenderPassTimestampWrites<'_>>) {
        let Some(p) = &self.picture else { return };
        let warm = &warm[..warm.len().min(MOST_WARM)];
        let told = Told {
            look,
            how: [0.0, clock, warm.len() as f32, f32::from(u8::from(self.format.is_srgb()))],
            depth: [projection.z_axis.z, projection.w_axis.z, 0.0, 0.0],
            back: view_proj.inverse().to_cols_array(),
        };
        queue.write_buffer(&self.told, 0, bytemuck::bytes_of(&told));
        if !warm.is_empty() {
            queue.write_buffer(&self.warm, 0, bytemuck::cast_slice(warm));
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Look"),
            layout: &self.look_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.told.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&p.view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.smooth_edge) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(depth) },
                wgpu::BindGroupEntry { binding: 4, resource: self.warm.as_entire_binding() },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("Look"), color_attachments: &[onto(screen, wgpu::LoadOp::Clear(wgpu::Color::BLACK))], timestamp_writes: timing, ..Default::default() });
        pass.set_pipeline(&self.look);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Draw the line round `things` onto `screen`. `color` is as the theme writes it (0 to 1 a part).
    #[allow(clippy::too_many_arguments)]
    pub fn outline(&mut self, device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, view_proj: Mat4, things: &[(&super::mesh::Mesh, Mat4)], style: Outline, color: [f32; 3], size: (u32, u32), depth: &wgpu::TextureView, (screen, found): (&wgpu::TextureView, wgpu::LoadOp<wgpu::Color>), timing: [Option<wgpu::RenderPassTimestampWrites<'_>>; 2]) {
        if things.is_empty() {
            return;
        }
        let light = |c: f32| if !self.format.is_srgb() { c } else if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
        let told = LineTold { view_proj: view_proj.to_cols_array(), color: [light(color[0]), light(color[1]), light(color[2]), style.strength.min(1.0)], how: [style.width_px.max(1.0), 0.0, 0.0, 0.0] };
        queue.write_buffer(&self.line_told, 0, bytemuck::bytes_of(&told));
        let rows: Vec<Rows> = things.iter().map(|(_, m)| [m.row(0).to_array(), m.row(1).to_array(), m.row(2).to_array()]).collect();
        let bytes: &[u8] = bytemuck::cast_slice(&rows);
        if bytes.len() as u64 > self.things.size() {
            self.things = buffer(device, "Outlined things", bytes.len().next_power_of_two(), wgpu::BufferUsages::VERTEX);
        }
        queue.write_buffer(&self.things, 0, bytes);
        if self.masked.as_ref().is_none_or(|p| p.size != size) {
            self.masked = Some(Picture::new(device, "Outline mask", size, MASK));
        }
        let Some(mask) = &self.masked else { return };
        let mask_group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("Outline mask"), layout: &self.mask_layout, entries: &[wgpu::BindGroupEntry { binding: 0, resource: self.line_told.as_entire_binding() }] });
        let line_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Outline"),
            layout: &self.line_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.line_told.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&mask.view) },
            ],
        });
        let [first, second] = timing;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Outline mask"),
                color_attachments: &[onto(&mask.view, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT))],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: depth, depth_ops: None, stencil_ops: None }),
                timestamp_writes: first,
                ..Default::default()
            });
            pass.set_pipeline(&self.mask);
            pass.set_bind_group(0, &mask_group, &[]);
            pass.set_vertex_buffer(1, self.things.slice(..));
            for (i, (mesh, _)) in things.iter().enumerate() {
                pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(mesh.indices(), mesh.base_vertex, i as u32..i as u32 + 1);
            }
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("Outline"), color_attachments: &[onto(screen, found)], timestamp_writes: second, ..Default::default() });
        pass.set_pipeline(&self.line);
        pass.set_bind_group(0, &line_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn onto(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
}

/// Something to draw the line round, in render space.
pub enum Outlined {
    Thing(RenderObject),
    /// Every drawn thing whose middle is this near a place, and which is no bigger than that: a person,
    /// an animal, a car, each many pieces.
    Near { at: Vec3, reach_m: f32 },
}

/// What the engine says of this frame's picture.
#[derive(Default)]
pub struct Finish {
    /// None is the picture as it is.
    pub look: Option<Numbers>,
    /// What moves in a look goes by this; held still by Reduce motion.
    pub clock: f32,
    pub warm: Vec<Warm>,
    pub outlined: Vec<Outlined>,
    /// The line's colour, as the theme writes it.
    pub outline: [f32; 3],
}

impl Renderer {
    /// The things of `drawn`, this frame's scene, that `what` means, each with its place.
    fn outlined<'a>(&'a self, what: &[Outlined], drawn: &[RenderObject]) -> Vec<(&'a super::mesh::Mesh, Mat4)> {
        let place = |o: &RenderObject| Mat4::from_scale_rotation_translation(o.scale, o.rotation, o.position);
        let mut out = Vec::new();
        for w in what {
            match w {
                Outlined::Thing(o) => out.extend(self.meshes.get(o.mesh).map(|m| (m, place(o)))),
                Outlined::Near { at, reach_m } => out.extend(drawn.iter().filter_map(|o| {
                    // Its own place first: cheap, and nearly everything is farther than this.
                    if o.position.distance_squared(*at) > (reach_m * 4.0).powi(2) {
                        return None;
                    }
                    let mesh = self.meshes.get(o.mesh)?;
                    let [x, y, z, radius] = mesh.bounds;
                    let (middle, radius) = (place(o).transform_point3(Vec3::new(x, y, z)), radius * o.scale.abs().max_element());
                    ((0.0..=reach_m * 1.1).contains(&radius) && middle.distance(*at) <= *reach_m).then(|| (mesh, place(o)))
                })),
            }
        }
        out
    }

    /// Present the finished scene on `screen` in this frame's look, with the line round what can be used.
    /// With neither it is `present_scene` and nothing more. `drawn` is what the scene was drawn from.
    pub fn finish_scene(&mut self, camera: &Camera, finish: &Finish, drawn: &[RenderObject], screen: &wgpu::TextureView) {
        let style = all().outline;
        let lined = style.strength > 0.0 && !finish.outlined.is_empty();
        let look = finish.look;
        if look.is_none() && !lined {
            return self.present_scene(screen);
        }
        let size = self.surface_size();
        // display-format: the look and the line are drawn on the screen itself, after the present.
        let format = self.present.output_format();
        let mut pass = self.look_pass.take().unwrap_or_else(|| LookPass::new(&self.device, format));
        match look {
            Some(_) => {
                let picture = pass.picture(&self.device, size);
                self.present_scene(&picture);
                self.show_ordinary();
            }
            None => self.present_scene(screen),
        }
        let _cost = humanity_core::frame_costs::stage("cpu.look");
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Look") });
        let (view_proj, projection) = (camera.view_projection_matrix(), camera.projection_matrix());
        if let Some(look) = look {
            pass.draw(&self.device, &self.queue, &mut encoder, (view_proj, projection), look, finish.clock, &finish.warm, &self.depth_view, screen, self.pass_timer("gpu.look"));
        }
        if lined {
            let things = self.outlined(&finish.outlined, drawn);
            // Its timers are claimed only when it is drawn: a pair no pass writes reads as an old number.
            if !things.is_empty() {
                // On an HDR display the line goes with the menus, over the ordinary picture and the display's own.
                let (over, found) = self.menus_view(screen);
                pass.outline(&self.device, &self.queue, &mut encoder, view_proj, &things, style, finish.outline, size, &self.depth_view, (&over, found), [self.pass_timer("gpu.outline"), self.pass_timer("gpu.outline")]);
            }
        }
        self.queue.hand_in(encoder);
        self.look_pass = Some(pass);
    }
}

/// A warm thing standing on `foot`, `tall` metres high.
pub fn standing(foot: Vec3, up: Vec3, tall: f32, reach_m: f32, warmth: f32) -> Warm {
    Warm { foot: (foot + up * reach_m.min(tall * 0.5)).to_array(), reach_m, top: (foot + up * (tall - reach_m).max(tall * 0.5)).to_array(), warmth }
}

#[cfg(test)]
#[path = "effect_looks_tests.rs"]
mod tests;
