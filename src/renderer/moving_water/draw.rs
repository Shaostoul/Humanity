//! THE PASSES OF MOVING WATER (2026-12-24, docs/design/water-effects.md, section 3). In a frame, for each fountain in sight:
//!
//! 1. the bits of the stored pieces that are in the air get their places (20-fly.wgsl, compute);
//! 2. the skin they make: how far off, how thick, and evened out (30-skin.wgsl);
//! 3. a copy of the picture, and the pool drawn over it, which bends and mirrors what is in it (40-look.wgsl);
//! 4. a copy of that, and the skin drawn over it, and the lone drops.
//!
//! A room with water in it (room.rs) is drawn the same way: its bits stand for the thrown ones, and its surface is looked for
//! into the same skin (53-room-seen.wgsl), and it has a look of its own (54-room-look.wgsl).
//!
//! With no water in the air, 3 is all. Every pass keeps to the part of the picture the fountain can reach.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

use crate::renderer::hand_in::TakesWork;

use super::flight::Fall;
use super::fountain::{Look, Playing};
use super::bound;
use super::pool::{buffer_entry, Pool, Steps, SHOWN};
use super::room::{self, Room};
use crate::renderer::scene_copy::SceneCopy;
use crate::renderer::taa;

pub(super) const WATER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/00-water.wgsl"));
pub(super) const FLY: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/20-fly.wgsl"));
/// How falling water comes apart, which FLY uses.
pub(super) const APART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/21-apart.wgsl"));
pub(super) const SKIN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/30-skin.wgsl"));
const LOOK: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/40-look.wgsl"));
const PLACE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/41-place.wgsl"));

/// The most pieces in the air at once, and lamps that light one fountain (the shaders' arrays).
pub(super) const PIECES: usize = 256;
pub(super) const LAMPS: usize = 8;
/// Room for the bits in the air: of the skin, and lone drops.
const SKINS: u32 = 320_000;
const DROPS: u32 = 200_000;
const BIT_BYTES: u64 = 32;
/// How far off, how thick and how white: the pictures the skin is worked out in.
const FAR: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const MUCH: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The look's source: `surface` and all it needs of the water. The game's place takes its light from the surface shader.
pub(super) fn look_source(surface: &str, place: Option<&str>) -> String {
    format!("{surface}\n{WATER}\n{LOOK}\n{}", place.unwrap_or(PLACE))
}

/// 00-water.wgsl `Water`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct WaterRow {
    into: [[f32; 4]; 4],
    fall: [f32; 4],
    grid: [f32; 4],
    corner: [f32; 4],
    eye: [f32; 4],
    ahead: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    depth: [f32; 4],
    look: [f32; 4],
    more: [f32; 4],
    count: [u32; 4],
    lamps: [[[f32; 4]; 2]; LAMPS],
}

/// 20-fly.wgsl `Piece`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PieceRow {
    at: [f32; 4],
    leaves: [f32; 4],
    turn: [f32; 4],
    size: [f32; 4],
    look: [f32; 4],
    bits: [u32; 4],
}

/// A lamp near the water: where in the scene, how far it reaches, its light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lamp {
    pub at: Vec3,
    pub reach_m: f32,
    pub light: [f32; 3],
}

/// The eye the picture is drawn for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Eye {
    pub at: Vec3,
    /// A dot of the picture (-1 to 1 each way) is seen along `ahead + right * x + up * y`.
    pub ahead: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    /// How far this frame's picture is moved for the anti-aliasing.
    pub moved: [f32; 2],
    /// Metres ahead = `far[1]` / (depth + `far[0]`).
    pub far: [f32; 2],
    pub size: (u32, u32),
}

impl Eye {
    pub(super) fn new(at: Vec3, view: Mat4, proj: Mat4, moved: [f32; 2], size: (u32, u32)) -> Self {
        let axis = |i: usize| view.row(i).truncate();
        Self { at, ahead: -axis(2), right: axis(0) / proj.x_axis.x, up: axis(1) / proj.y_axis.y, moved, far: [proj.z_axis.z, proj.w_axis.z], size }
    }

    /// How many dots a metre is, one metre off.
    pub(super) fn dots(&self) -> f32 {
        0.5 * self.size.1 as f32 / self.up.length()
    }

    /// The part of the picture (x, y, wide, high) a box is in, None when it is out of sight. The whole of it when a part
    /// of the box is behind the eye.
    pub(super) fn sees(&self, into: Mat4, lo: Vec3, hi: Vec3) -> Option<[u32; 4]> {
        let (mut from, mut to, mut behind) = ([f32::MAX; 2], [f32::MIN; 2], 0);
        for i in 0..8 {
            let pick = |b: u32, l: f32, h: f32| if i & b == 0 { l } else { h };
            let d = into.transform_point3(Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z))) - self.at;
            let z = d.dot(self.ahead);
            if z < 0.05 {
                behind += 1;
                continue;
            }
            let s = [d.dot(self.right) / (z * self.right.length_squared()), -d.dot(self.up) / (z * self.up.length_squared())];
            for k in 0..2 {
                from[k] = from[k].min(s[k]);
                to[k] = to[k].max(s[k]);
            }
        }
        let (w, h) = self.size;
        if behind == 8 {
            return None;
        }
        if behind > 0 {
            return Some([0, 0, w, h]);
        }
        // Some dots more: the smoothing and the bending look a little aside.
        let dot = |v: f32, n: u32, by: f32| ((v * 0.5 + 0.5) * n as f32 + by).clamp(0.0, n as f32) as u32;
        let (x0, x1, y0, y1) = (dot(from[0], w, -8.0), dot(to[0], w, 9.0), dot(from[1], h, -8.0), dot(to[1], h, 9.0));
        (x1 > x0 && y1 > y0).then_some([x0, y0, x1 - x0, y1 - y0])
    }
}

/// Everything that is made once and is the same for every fountain.
pub(super) struct Kit {
    pub steps: Steps,
    fly_layout: wgpu::BindGroupLayout,
    fly: wgpu::ComputePipeline,
    ball_layout: wgpu::BindGroupLayout,
    even_layout: wgpu::BindGroupLayout,
    near: wgpu::RenderPipeline,
    much: wgpu::RenderPipeline,
    across: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    look_layout: wgpu::BindGroupLayout,
    pool: wgpu::RenderPipeline,
    skin: wgpu::RenderPipeline,
    drops: wgpu::RenderPipeline,
    smooth: wgpu::Sampler,
    /// A picture of nothing, where there is no pool.
    blank: wgpu::TextureView,
}

/// What the look is drawn into and what it reads of the surface shader.
pub(super) struct Into<'a> {
    pub scene_format: wgpu::TextureFormat,
    pub depth_format: wgpu::TextureFormat,
    /// Group 0 of the surface shader, and `light_layout` in the place of its group 3.
    pub camera: &'a wgpu::BindGroupLayout,
    pub textures: &'a wgpu::BindGroupLayout,
}

/// Group 3 as the look has it (2026-12-26): of the surface shader's sixteen things only what the light here reads. A shader may read
/// sixteen pictures, those two groups hold fifteen of them, and the look has three of its own: with all of group 3 it was refused, and
/// no fountain had any water. (`the_look_fits_beside_the_games_own_groups` in tests.rs makes it as the game does.)
pub(in crate::renderer) fn light_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    use wgpu::{BindingType as T, SamplerBindingType as Sm, ShaderStages as S};
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: S::FRAGMENT, ty, count: None };
    // (Under its field's name, which is how bind_group_entry_lint finds what the group is held to.)
    let water_light_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("water_light"),
        entries: &[
            // The picture the water bends, and the Sun's shadow with its rows.
            picture_entry(0, S::FRAGMENT, true),
            entry(1, T::Sampler(Sm::Filtering)),
            entry(6, T::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
            entry(7, T::Sampler(Sm::Comparison)),
            buffer_entry(8, S::FRAGMENT, wgpu::BufferBindingType::Uniform),
            // The sky all round.
            picture_entry(13, S::FRAGMENT, true),
            picture_entry(20, S::FRAGMENT, true),
            picture_entry(21, S::FRAGMENT, true),
            picture_entry(22, S::FRAGMENT, true),
            picture_entry(23, S::FRAGMENT, true),
            picture_entry(24, S::FRAGMENT, true),
            picture_entry(25, S::FRAGMENT, true),
            picture_entry(26, S::FRAGMENT, true),
            picture_entry(27, S::FRAGMENT, true),
        ],
    });
    water_light_layout
}

fn picture_entry(binding: u32, visibility: wgpu::ShaderStages, filterable: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
        count: None,
    }
}

fn picture(device: &wgpu::Device, label: &str, size: (u32, u32), format: wgpu::TextureFormat) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

/// A pipeline of the water's: `strip` for the corners of a square, else a triangle over everything. `depth`: its format, and
/// whether it is written.
#[allow(clippy::too_many_arguments)]
fn pipe(device: &wgpu::Device, label: &str, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, vs: &str, fs: &str, strip: bool, targets: &[Option<wgpu::ColorTargetState>], depth: Option<(wgpu::TextureFormat, bool)>) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState { module, entry_point: Some(vs), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState { module, entry_point: Some(fs), targets, compilation_options: Default::default() }),
        primitive: wgpu::PrimitiveState { topology: if strip { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList }, ..Default::default() },
        // The nearest has the greatest depth here, as in the scene.
        depth_stencil: depth.map(|(format, writes)| wgpu::DepthStencilState {
            format,
            depth_write_enabled: Some(writes),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn plain(format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> Option<wgpu::ColorTargetState> {
    Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })
}

/// What is drawn is added to what is there.
fn adds() -> Option<wgpu::BlendState> {
    let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
    Some(wgpu::BlendState { color: one, alpha: one })
}

/// What a room with water in it needs besides, made when the first one comes near.
pub(super) struct RoomKit {
    pub steps: room::Kit,
    near: wgpu::RenderPipeline,
    much: wgpu::RenderPipeline,
    skin: wgpu::RenderPipeline,
}

/// Of `Kit`, what `RoomKit` is made with: group 0 of what makes the skin, and group 1 of the look.
#[derive(Clone)]
pub(super) struct Shared {
    balls: wgpu::BindGroupLayout,
    look: wgpu::BindGroupLayout,
}

/// The look's source with a room's on top.
pub(super) fn room_look_source(look: &str) -> String {
    format!("{look}\n{}\n{}", room::ROOM, room::ROOM_LOOK)
}

impl RoomKit {
    /// Slow, as `Kit::new` is, and made with the same `look` and `into`.
    pub(super) fn new(device: &wgpu::Device, look: &str, into: &Into<'_>, shared: &Shared) -> Self {
        let steps = room::Kit::new(device, WATER);
        let source = format!("{WATER}\n{}\n{SKIN}\n{}", room::ROOM, room::SEEN);
        let module = |label, source: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let pipes = |label, groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
        let layout = pipes("water_room_seen", &[Some(&shared.balls), Some(&steps.seen_layout)]);
        let looks = pipes("water_room_look", &[Some(into.camera), Some(&shared.look), Some(&steps.seen_layout), Some(into.textures)]);
        let (module, look) = (module("water_room_seen", source), module("water_room_look", room_look_source(look)));
        let scene = taa::scene_targets(into.scene_format, wgpu::BlendState::REPLACE, true);
        Self {
            skin: pipe(device, "water_room_look", &looks, &look, "vs_whole", "fs_skin_room", false, &scene, Some((into.depth_format, true))),
            near: pipe(device, "water_room_near", &layout, &module, "vs_all", "fs_room_near", false, &[plain(FAR, None)], Some((DEPTH, true))),
            much: pipe(device, "water_room_much", &layout, &module, "vs_all", "fs_room_much", false, &[plain(MUCH, adds())], None),
            steps,
        }
    }
}

impl Kit {
    pub(super) fn shared(&self) -> Shared {
        Shared { balls: self.ball_layout.clone(), look: self.look_layout.clone() }
    }

    /// Slow (some seconds): on a thread of its own. `look`: `look_source`.
    pub(super) fn new(device: &wgpu::Device, look: String, into: &Into<'_>) -> Self {
        use wgpu::{BufferBindingType as B, ShaderStages as S};
        let module = |label, source: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let layout = |label, groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
        let store = |read_only| B::Storage { read_only };

        let fly_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_thrown"),
            entries: &[
                buffer_entry(0, S::COMPUTE, B::Uniform),
                buffer_entry(1, S::COMPUTE, B::Uniform),
                buffer_entry(2, S::COMPUTE, store(true)),
                buffer_entry(3, S::COMPUTE, store(false)),
                buffer_entry(4, S::COMPUTE, store(false)),
                buffer_entry(5, S::COMPUTE, store(false)),
                picture_entry(6, S::COMPUTE, true),
            ],
        });
        let fly = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("water_thrown"),
            layout: Some(&layout("water_thrown", &[Some(&fly_layout)])),
            module: &module("water_thrown", format!("{WATER}\n{APART}\n{FLY}")),
            entry_point: Some("cs_fly"),
            compilation_options: Default::default(),
            cache: None,
        });

        let ball_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_skin"),
            entries: &[buffer_entry(0, S::VERTEX_FRAGMENT, B::Uniform), buffer_entry(1, S::VERTEX, store(true)), picture_entry(2, S::FRAGMENT, false)],
        });
        let even_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("water_skin_even"), entries: &[picture_entry(0, S::FRAGMENT, false)] });
        let look_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_look"),
            entries: &[
                buffer_entry(1, S::VERTEX_FRAGMENT, B::Uniform),
                picture_entry(2, S::FRAGMENT, false),
                picture_entry(3, S::FRAGMENT, true),
                picture_entry(4, S::VERTEX_FRAGMENT, true),
                wgpu::BindGroupLayoutEntry { binding: 5, visibility: S::VERTEX_FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                buffer_entry(6, S::VERTEX, store(true)),
            ],
        });
        let (balls, look) = (module("water_skin", format!("{WATER}\n{SKIN}")), module("water_look", look));
        let ball_pipes = layout("water_skin", &[Some(&ball_layout)]);
        let even_pipes = layout("water_skin_even", &[Some(&ball_layout), Some(&even_layout)]);
        let look_pipes = layout("water_look", &[Some(into.camera), Some(&look_layout), None, Some(into.textures)]);
        let pipe = |label, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, vs: &str, fs: &str, strip, targets: &[Option<wgpu::ColorTargetState>], depth| pipe(device, label, layout, module, vs, fs, strip, targets, depth);
        let scene = |blend, writes| taa::scene_targets(into.scene_format, blend, writes);
        let near = pipe("water_skin_near", &ball_pipes, &balls, "vs_ball", "fs_near", true, &[plain(FAR, None)], Some((DEPTH, true)));
        let much = pipe("water_skin_much", &ball_pipes, &balls, "vs_ball", "fs_much", true, &[plain(MUCH, adds())], None);
        let across = pipe("water_skin_across", &even_pipes, &balls, "vs_all", "fs_across", false, &[plain(FAR, None)], None);
        let down = pipe("water_skin_down", &even_pipes, &balls, "vs_all", "fs_down", false, &[plain(FAR, None)], None);
        let whole = wgpu::BlendState::REPLACE;
        let pool = pipe("water_look_pool", &look_pipes, &look, "vs_pool", "fs_pool", false, &scene(whole, true), Some((into.depth_format, true)));
        let skin = pipe("water_look_skin", &look_pipes, &look, "vs_whole", "fs_skin", false, &scene(whole, true), Some((into.depth_format, true)));
        let drops = pipe("water_look_drops", &look_pipes, &look, "vs_drop", "fs_drop", true, &scene(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING, false), Some((into.depth_format, false)));
        Self {
            steps: Steps::new(device),
            fly,
            near,
            much,
            across,
            down,
            pool,
            skin,
            drops,
            smooth: device.create_sampler(&wgpu::SamplerDescriptor { label: Some("water"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() }),
            blank: picture(device, "water_blank", (1, 1), SHOWN),
            fly_layout,
            ball_layout,
            even_layout,
            look_layout,
        }
    }
}

/// The bits of every stored piece on the graphics card, and room for those in the air.
pub(super) struct Bits {
    stored: wgpu::Buffer,
    skin: wgpu::Buffer,
    drop: wgpu::Buffer,
    told: wgpu::Buffer,
}

impl Bits {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, bits: &[u8]) -> Self {
        use wgpu::BufferUsages as U;
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        let stored = buffer("water_pieces", (bits.len() as u64).max(28), U::STORAGE | U::COPY_DST);
        queue.write_buffer(&stored, 0, bits);
        Self {
            stored,
            skin: buffer("water_skin_bits", u64::from(SKINS) * BIT_BYTES, U::STORAGE),
            drop: buffer("water_drops", u64::from(DROPS) * BIT_BYTES, U::STORAGE),
            told: buffer("water_told", 32, U::STORAGE | U::INDIRECT | U::COPY_DST | U::COPY_SRC),
        }
    }

    pub(super) fn vram_bytes(&self) -> u64 {
        self.stored.size() + self.skin.size() + self.drop.size()
    }

    /// How many bits of the skin and how many drops the last step put in the air, for the tests to read.
    #[cfg(all(test, feature = "native"))]
    pub(super) fn told(&self) -> &wgpu::Buffer {
        &self.told
    }
}

/// The pictures the skin is worked out in, as large as the scene.
pub(super) struct Pictures {
    size: (u32, u32),
    far: [wgpu::TextureView; 2],
    much: wgpu::TextureView,
    depth: wgpu::TextureView,
}

impl Pictures {
    pub(super) fn new(device: &wgpu::Device, size: (u32, u32)) -> Self {
        let far = || picture(device, "water_skin_far", size, FAR);
        Self { size, far: [far(), far()], much: picture(device, "water_skin_much", (size.0.div_ceil(2), size.1.div_ceil(2)), MUCH), depth: picture(device, "water_skin_depth", size, DEPTH) }
    }
    pub(super) fn size(&self) -> (u32, u32) {
        self.size
    }
    pub(super) fn vram_bytes(&self) -> u64 {
        u64::from(self.size.0) * u64::from(self.size.1) * (4 + 4 + 4 + 2)
    }
}

/// One fountain's own two blocks.
pub(super) struct Blocks {
    water: wgpu::Buffer,
    pieces: wgpu::Buffer,
}

impl Blocks {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let buffer = |label, size: usize| {
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: size as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
        };
        Self { water: buffer("water", size_of::<WaterRow>()), pieces: buffer("water_playing", PIECES * size_of::<PieceRow>()) }
    }
}

/// A room with water in it, instead of pieces that play.
pub(super) struct RoomShot<'a> {
    pub kit: &'a RoomKit,
    pub room: &'a Room,
    pub def: &'a room::Def,
}

/// One fountain as it is now.
pub(super) struct Shot<'a> {
    pub blocks: &'a Blocks,
    /// Where it stands, and how things fall there.
    pub into: Mat4,
    pub fall: Fall,
    pub pool: Option<&'a Pool>,
    /// How high the pool's rim stands over its still water.
    pub rim_m: f32,
    pub playing: &'a [Playing],
    pub room: Option<RoomShot<'a>>,
    pub clock: f64,
    /// Which part of the bits is shown.
    pub share: f32,
    pub lamps: Vec<Lamp>,
    pub look: &'a Look,
    pub dt: f32,
    /// The part of the picture it is in, and the thrown water's part of it.
    pub part: [u32; 4],
}

/// What a frame is drawn into.
pub(super) struct Onto<'a> {
    pub eye: Eye,
    pub scene: &'a wgpu::TextureView,
    /// The motion, the near shade's and the surfaces' targets (`taa::scene_targets`).
    pub beside: [&'a wgpu::TextureView; 3],
    pub depth: &'a wgpu::TextureView,
    /// Metres ahead of the eye, of all that is drawn.
    pub far: &'a wgpu::TextureView,
    /// The surface shader's group 0, and its group 3 with a picture in the slot of a material's own colour.
    pub camera: &'a wgpu::BindGroup,
    pub textures: &'a dyn Fn(&wgpu::TextureView) -> wgpu::BindGroup,
    pub timer: &'a dyn Fn(&'static str) -> Option<wgpu::RenderPassTimestampWrites<'a>>,
    pub fly_timer: Option<wgpu::ComputePassTimestampWrites<'a>>,
}

/// The pieces' rows, and how many groups of 64 bits they make.
fn rows(s: &Shot<'_>) -> (Vec<PieceRow>, u32) {
    let mut groups = 0;
    let falls = s.look.now();
    let rows = s
        .playing
        .iter()
        .take(PIECES)
        .map(|p| {
            // The bits lie in an order drawn by chance: the first of them are the whole splash, coarser.
            let shown = ((p.piece.count as f32 * s.share).ceil() as u32).clamp(1, p.piece.count);
            let row = PieceRow {
                at: p.at.extend((s.clock - p.born) as f32).to_array(),
                leaves: p.leaves.extend(p.leaves.length()).to_array(),
                turn: p.turn.to_array(),
                size: [p.big, p.quick, s.share.powf(-0.4), p.piece.lasts_s],
                look: [p.white, s.look.air, falls.skins, falls.skin_m],
                bits: [p.piece.first, shown, groups, p.own()],
            };
            groups += shown.div_ceil(64);
            row
        })
        .collect();
    (rows, groups.min(65_535))
}

fn water_row(s: &Shot<'_>, eye: &Eye, pieces: usize) -> WaterRow {
    let g = s.pool.map(|p| &p.grid);
    let l = s.look;
    let ball = s.playing.iter().map(|p| p.piece.ball_m * p.big).fold(0.0, f32::max).max(0.001) * 1.6 * s.share.powf(-0.4);
    let ball = s.room.as_ref().map_or(ball, |r| 0.5 * r.room.grid.cell_m);
    let mut lamps = [[[0.0; 4]; 2]; LAMPS];
    for (row, l) in lamps.iter_mut().zip(&s.lamps) {
        *row = [l.at.extend(l.reach_m.max(0.01)).to_array(), [l.light[0], l.light[1], l.light[2], 0.0]];
    }
    WaterRow {
        into: s.into.to_cols_array_2d(),
        fall: s.fall.turn.extend(s.fall.pull).to_array(),
        grid: g.map_or([0.0, 0.0, 1.0, 0.0], |g| [g.nx as f32, g.nz as f32, g.cell_m, g.level]),
        corner: g.map_or([0.0; 4], |g| [g.corner.0, g.corner.1, 1.0 / g.nx as f32, 1.0 / g.nz as f32]),
        eye: eye.at.extend(0.0).to_array(),
        ahead: eye.ahead.extend(0.0).to_array(),
        right: eye.right.extend(eye.moved[0]).to_array(),
        up: eye.up.extend(eye.moved[1]).to_array(),
        depth: [eye.far[0], eye.far[1], eye.dots(), s.dt],
        look: [l.now().shutter_s, l.skin_near, s.rim_m, l.net],
        more: [1.0, l.rough, ball, l.lump],
        count: [pieces as u32, s.lamps.len().min(LAMPS) as u32, SKINS, DROPS],
        lamps,
    }
}

/// Draw one fountain. Writes its blocks, so each is handed in (renderer/hand_in.rs) before the next.
pub(super) fn draw(device: &wgpu::Device, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, kit: &Kit, bits: &Bits, pictures: &Pictures, copy: &SceneCopy, s: &Shot<'_>, on: Onto<'_>) {
    use wgpu::{BindingResource as R, LoadOp, StoreOp};
    let (pieces, groups) = rows(s);
    queue.write_buffer(&s.blocks.water, 0, bytemuck::bytes_of(&water_row(s, &on.eye, pieces.len())));
    let onto = |view, load| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: StoreOp::Store } });
    let pool = s.pool.map_or(&kit.blank, |p| p.shown());
    let [x, y, w, h] = s.part;
    let thrown = !pieces.is_empty() || s.room.is_some();
    let none = LoadOp::Clear(wgpu::Color::TRANSPARENT);
    let room = s.room.as_ref().map(|r| (r.kit, r.room.seen(device, &r.kit.steps)));
    if thrown {
        queue.write_buffer(&s.blocks.pieces, 0, bytemuck::cast_slice(&pieces));
        queue.write_buffer(&bits.told, 0, bytemuck::cast_slice(&[4u32, 0, 0, 0, 4, 0, 0, 0]));
        let fly = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_thrown"),
            layout: &kit.fly_layout,
            entries: &[
                bound(0, s.blocks.water.as_entire_binding()),
                bound(1, s.blocks.pieces.as_entire_binding()),
                bound(2, bits.stored.as_entire_binding()),
                bound(3, bits.skin.as_entire_binding()),
                bound(4, bits.drop.as_entire_binding()),
                bound(5, bits.told.as_entire_binding()),
                bound(6, R::TextureView(pool)),
            ],
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("water_thrown"), timestamp_writes: on.fly_timer });
            if let Some(r) = &s.room {
                r.room.show(device, &mut pass, &r.kit.steps, r.def, &s.blocks.water, [&bits.skin, &bits.drop, &bits.told]);
            } else {
                pass.set_pipeline(&kit.fly);
                pass.set_bind_group(0, &fly, &[]);
                pass.dispatch_workgroups(groups, 1, 1);
            }
        }
        let balls = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_skin"),
            layout: &kit.ball_layout,
            entries: &[bound(0, s.blocks.water.as_entire_binding()), bound(1, bits.skin.as_entire_binding()), bound(2, R::TextureView(on.far))],
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("water_skin_near"),
                timestamp_writes: (on.timer)("gpu.water_skin"),
                color_attachments: &[onto(&pictures.far[0], none)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &pictures.depth,
                    depth_ops: Some(wgpu::Operations { load: LoadOp::Clear(0.0), store: StoreOp::Discard }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_scissor_rect(x, y, w, h);
            pass.set_bind_group(0, &balls, &[]);
            if let Some((r, seen)) = &room {
                pass.set_pipeline(&r.near);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(0..3, 0..1);
            }
            pass.set_pipeline(&kit.near);
            pass.draw_indirect(&bits.told, 0);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("water_skin_much"),
                timestamp_writes: (on.timer)("gpu.water_skin"),
                color_attachments: &[onto(&pictures.much, none)],
                ..Default::default()
            });
            pass.set_scissor_rect(x / 2, y / 2, (w / 2).max(1), (h / 2).max(1));
            pass.set_bind_group(0, &balls, &[]);
            if let Some((r, seen)) = &room {
                pass.set_pipeline(&r.much);
                pass.set_bind_group(1, seen, &[]);
                pass.draw(0..3, 0..1);
            }
            pass.set_pipeline(&kit.much);
            pass.draw_indirect(&bits.told, 0);
        }
        // Across from the first picture to the second, then down and back.
        for (pipeline, from) in [(&kit.across, 0), (&kit.down, 1)] {
            let even = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("water_skin_even"), layout: &kit.even_layout, entries: &[bound(0, R::TextureView(&pictures.far[from]))] });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("water_skin_even"),
                timestamp_writes: (on.timer)("gpu.water_skin"),
                color_attachments: &[onto(&pictures.far[1 - from], none)],
                ..Default::default()
            });
            pass.set_scissor_rect(x, y, w, h);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &balls, &[]);
            pass.set_bind_group(1, &even, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    let Some(seen) = copy.view() else { return };
    let textures = (on.textures)(seen);
    // With nothing thrown the skin's pictures are those of the last time, so there is a blank one instead.
    let (far, much) = if thrown { (&pictures.far[0], &pictures.much) } else { (&kit.blank, &kit.blank) };
    let look = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("water_look"),
        layout: &kit.look_layout,
        entries: &[
            bound(1, s.blocks.water.as_entire_binding()),
            bound(2, R::TextureView(far)),
            bound(3, R::TextureView(much)),
            bound(4, R::TextureView(pool)),
            bound(5, R::Sampler(&kit.smooth)),
            bound(6, bits.drop.as_entire_binding()),
        ],
    });
    let mut over = |label: &str, draws: &dyn Fn(&mut wgpu::RenderPass<'_>)| {
        copy.take(device, encoder, on.scene, on.far, Some(s.part), (on.timer)("gpu.water_copy"));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            timestamp_writes: (on.timer)("gpu.water_look"),
            color_attachments: &[onto(on.scene, LoadOp::Load), onto(on.beside[0], LoadOp::Load), onto(on.beside[1], LoadOp::Load), onto(on.beside[2], LoadOp::Load)],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: on.depth,
                depth_ops: Some(wgpu::Operations { load: LoadOp::Load, store: StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_scissor_rect(x, y, w, h);
        pass.set_bind_group(0, on.camera, &[]);
        pass.set_bind_group(1, &look, &[]);
        pass.set_bind_group(3, &textures, &[]);
        draws(&mut pass);
    };
    if let Some(p) = s.pool {
        over("water_look_pool", &|pass| {
            pass.set_pipeline(&kit.pool);
            pass.draw(0..6 * p.grid.nx * p.grid.nz, 0..1);
        });
    }
    if thrown {
        over("water_look_thrown", &|pass| {
            if let Some((r, seen)) = &room {
                pass.set_pipeline(&r.skin);
                pass.set_bind_group(2, seen, &[]);
            } else {
                pass.set_pipeline(&kit.skin);
            }
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&kit.drops);
            pass.draw_indirect(&bits.told, 16);
        });
    }
}
