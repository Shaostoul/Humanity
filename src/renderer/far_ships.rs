//! THE SHIPS OUT THERE, more than 100,000 of them (docs/design/ship-generator.md section 12).
//!
//! WHAT IS KEPT WHERE. The graphics card keeps a few bytes a ship: what it is (`Look`, 16 bytes, the end of the ship's
//! 32-byte record, written once) and where it was and how it moved when the processor last worked it out (24 bytes, a slice
//! of the ships a frame: src/engine/far_ships.rs). No ship costs the processor a draw.
//!
//! WHAT A FRAME DOES. A compute pass (`choose` in assets/shaders/far_ships.wgsl) looks at every ship, drops what is out of
//! the picture, works out how much light the rest send to the eye and lists them for one indirect draw, the way the tree
//! cards are chosen (tree_card_cull.rs). Then the spots are drawn over the sky and the planets, before the scene, so our own
//! hull and roof cover them. A spot is four by four pixels whose shares of the light always add up to one (a cubic
//! B-spline), so it glides instead of twinkling, with or without anti-aliasing over time.
//!
//! A SHIP OF A FEW PIXELS AND MORE goes on a second list and is drawn as its shape: one quad, the same for all, on which
//! each pixel looks along its line of sight for the ship's rings, disc, spine, mast and sail, built from the record's
//! numbers. Such ray-cast quads are the published way to draw round things small and many (Sigg and others, "GPU-Based
//! Ray-Casting of Quadratic Surfaces", 2006). Triangles of a ship four pixels wide would flicker; this does not.
//!
//! THE NEAREST FEW are the ship generator's own plan of them, a mesh each of a few ten thousand triangles that the engine
//! has made in the background (`FarShips::set_near`). It comes in under the shape, in the same colours, and then the shape
//! goes. Round every ship that is close by small craft fly, a spot each, worked out from the clock alone.
//!
//! THE LIGHT is in real units: the star's light on the ship's hull, ends and sail, dimmed by the planet's shadow, its own
//! day seen in at an open end, and its lamps by night. A spot's is the shape's, added up in closed form, so a ship changes
//! from one to the other with nothing to see (`light_of` and `trace` in the shader). The processor adds the same light up for
//! all of them, and it falls on our own ship (`sums::LightRound`, `Renderer::fleet_light`).
//!
//! WHERE IN THE FRAME. Out in space: after the planets, against their depth, so a planet hides what is behind it and a ship
//! before it shows. Under a planet's air: with the stars, before the planet's pass, so the air and the clouds lie over it.

use bytemuck::{Pod, Zeroable};

use super::far_cup::{self, Cup, CROWNS};
use super::Renderer;

pub const FAR_SHIPS_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/far_ships.wgsl"));

/// How many slices the ships are cut into; each frame the processor works one of them out anew.
pub const SLICES: usize = 128;
/// How many moments of a day the light aboard is given for.
pub const HOURS: usize = 64;
/// How many flowers there is room for, by the colours of their crowns.
pub const SAILS: usize = 16;
/// How many sizes of ring there are (`humanity_ship::fleet::MOST_TIERS`).
pub const TIERS: usize = 4;
/// Where the tiers, the leaves' sums and the paints start in the tables.
pub const TIERS_AT: usize = HOURS + SAILS * CROWNS;
pub const CUP_AT: usize = TIERS_AT + TIERS;
pub const PAINTS_AT: usize = CUP_AT + far_cup::ROWS;

/// How many ships at most are drawn from their own plan.
pub const NEAR: usize = 6;
/// Only the first so many ships, the nearest, have craft about.
pub const CRAFT_SHIPS: usize = 4096;

/// A corner of a ship's own plan: metres in the ship's axes (x toward the bow, 0 in the middle of its rings), the way out
/// of the face in 127ths, and what the face is, which of a pair of rings turns it and the pair's tier
/// (humanity_ship::ship_gen::outside).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Corner {
    pub at: [f32; 3],
    pub out: [i8; 4],
    pub what: [u8; 4],
}

/// What a ship is: the last 12 bytes of its record (its pairs of rings, their length, disc and material, then parts, facing,
/// clock and paint, then sail, state and path) and the low half of its seed.
pub type Look = [u32; 4];
/// Where a ship was when it was last worked out, and what that changes by for each radian our own ship goes round: metres.
pub type Place = [f32; 6];

/// The rings turn by a clock that starts over after this many seconds, in which each turns a whole number of times.
pub const TURNS_S: f64 = 4096.0;

/// What the shader's `Frame` holds; its comments say what each is.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct FarFrame {
    pub to_clip: [[f32; 4]; 4],
    pub sun: [f32; 4],
    pub planet: [f32; 4],
    pub eye: [f32; 4],
    pub rules: [f32; 4],
    pub more: [f32; 4],
    pub lamps: [f32; 4],
    pub inside: [f32; 4],
    pub train: [f32; 4],
    pub core: [f32; 4],
    pub craft: [f32; 4],
    pub aside: [f32; 4],
    pub near: [[f32; 4]; NEAR],
    pub slices: [[f32; 4]; SLICES],
}

/// What does not change from frame to frame: the light aboard through a day (w = how far the lamps are up), the
/// colours of the leaves' crowns, the tiers of ring (the floor's radius, then one ring's length at each step, metres), the
/// leaves' sums and the hulls' paint, in the order the shader reads them.
pub fn tables(hours: &[[f32; 4]; HOURS], sails: &[[[f32; 3]; CROWNS]], tiers: &[[f32; 4]], cup: &Cup, paints: &[[f32; 3]]) -> Vec<[f32; 4]> {
    let color = |c: &[f32; 3]| [c[0], c[1], c[2], 0.0];
    let mut all = hours.to_vec();
    all.extend((0..SAILS).flat_map(|i| sails.get(i).map_or([[0.0; 4]; CROWNS], |crowns| crowns.each_ref().map(color))));
    all.extend((0..TIERS).map(|i| tiers.get(i).copied().unwrap_or([0.0; 4])));
    all.extend(&cup.rows);
    all.extend(paints.iter().map(color));
    all
}

/// How many ships a slice holds, the last one fewer.
pub fn slice_len(ships: usize) -> usize {
    ships.div_ceil(SLICES).max(1)
}

/// The lists' indirect draws to start with, none of anything yet: the points, the shapes and the craft, four corners each,
/// and the leaves' `corners`, the first half of them for looking into a flower and the second for looking at it from outside.
fn none_yet(corners: u32) -> [u32; 22] {
    let half = corners / 2;
    [4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, half, 0, 0, 0, 0, half, 0, half, 0, 0]
}
/// Where the leaves' two start, bytes.
const LEAVES_DRAWS: [u64; 2] = [48, 68];
const POINT_BYTES: u64 = 20;
const SHAPE_BYTES: u64 = 8;

struct Buffers {
    ships: u32,
    frame: wgpu::Buffer,
    places: wgpu::Buffer,
    draws: wgpu::Buffer,
    points: wgpu::Buffer,
    shapes: wgpu::Buffer,
    crafts: wgpu::Buffer,
    flowers: wgpu::Buffer,
    /// One flower's leaves, for all ships.
    leaf_corners: wgpu::Buffer,
    leaf_indices: wgpu::Buffer,
    leaf_count: u32,
    /// What the shader reads, and what `choose` writes.
    read: wgpu::BindGroup,
    lists: wgpu::BindGroup,
    bytes: u64,
}

/// The passes' pipelines and the ships' buffers. Nothing is made until ships are asked for.
#[derive(Default)]
pub struct FarShips {
    kit: Option<Kit>,
    ships: Option<Buffers>,
    near: [Option<NearMesh>; NEAR],
}

/// One ship's own plan.
struct NearMesh {
    ship: u32,
    corners: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

struct Kit {
    read_layout: wgpu::BindGroupLayout,
    lists_layout: wgpu::BindGroupLayout,
    choose: wgpu::ComputePipeline,
    /// The points and the shapes against the planets' depth, and with none.
    by_depth: [wgpu::RenderPipeline; 2],
    behind_air: [wgpu::RenderPipeline; 2],
    /// The nearest ships' own plans: how deep they are, then their light where they are the first thing there.
    near: [wgpu::RenderPipeline; 2],
    /// The leaves on the far side of their ship, seen from inside their flower, and those on this side.
    leaves: [wgpu::RenderPipeline; 2],
}

/// A spot is light on light (`One`), and a shape also hides what is behind it (`OneMinusSrcAlpha`). The picture's alpha says how
/// much of a pixel is something other than sky, which is what an eye gets used to (exposure_meter.wgsl): a ship wide enough
/// for a shape is something, as the Earth is, and a spot is sky, as a star is, so its shader's alpha is 0. Until the second
/// look (2026-12-26) no ship was, and the eye stayed open for the dark round them and saw them in night colours.
fn over_the_sky(format: wgpu::TextureFormat, dst_factor: wgpu::BlendFactor) -> wgpu::ColorTargetState {
    let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor, operation: wgpu::BlendOperation::Add };
    wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: over, alpha: over }), write_mask: wgpu::ColorWrites::COLOR }
}

impl Kit {
    fn new(device: &wgpu::Device, scene_format: wgpu::TextureFormat) -> Self {
        use wgpu::BufferBindingType as B;
        use wgpu::ShaderStages as At;
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let read = B::Storage { read_only: true };
        let read_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("far_ships_read"),
            entries: &[
                entry(0, At::COMPUTE | At::VERTEX_FRAGMENT, B::Uniform),
                entry(1, At::COMPUTE | At::VERTEX_FRAGMENT, read),
                entry(2, At::COMPUTE | At::VERTEX_FRAGMENT, read),
                entry(3, At::COMPUTE | At::VERTEX_FRAGMENT, read),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: At::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: At::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let write = B::Storage { read_only: false };
        let lists_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("far_ships_lists"),
            entries: &[entry(0, At::COMPUTE, write), entry(1, At::COMPUTE, write), entry(2, At::COMPUTE, write), entry(3, At::COMPUTE, write), entry(4, At::COMPUTE, write)],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("far_ships"),
            source: wgpu::ShaderSource::Wgsl(super::tone_curve::with_curve(FAR_SHIPS_WGSL).into()),
        });
        let over = |label, groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: groups, immediate_size: 0 });
        let choose = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("far_ships_choose"),
            layout: Some(&over("far_ships_choose_layout", &[Some(&read_layout), Some(&lists_layout)])),
            module: &shader,
            entry_point: Some("choose"),
            compilation_options: Default::default(),
            cache: None,
        });
        let draw_layout = over("far_ships_draw_layout", &[Some(&read_layout)]);
        let target = |dst_factor| Some(over_the_sky(scene_format, dst_factor));
        let point_numbers = wgpu::vertex_attr_array![0 => Float32x3, 1 => Uint32x2];
        let shape_numbers = wgpu::vertex_attr_array![0 => Uint32x2];
        let lists = [
            (["far_ships_points", "vs_point", "fs_point"], POINT_BYTES, &point_numbers[..], target(wgpu::BlendFactor::One)),
            (["far_ships_shapes", "vs_shape", "fs_shape"], SHAPE_BYTES, &shape_numbers[..], target(wgpu::BlendFactor::OneMinusSrcAlpha)),
        ];
        let pipelines = |depth_stencil: Option<wgpu::DepthStencilState>| {
            lists.each_ref().map(|([label, vs, fs], bytes, attributes, target)| device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(*label),
                layout: Some(&draw_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(*vs),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: *bytes,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: *attributes,
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(*fs), targets: std::slice::from_ref(target), compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, cull_mode: None, ..Default::default() },
                depth_stencil: depth_stencil.clone(),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            }))
        };
        // Reverse-Z, as everything in the scene: a nearer thing is deeper. Neither hides what is drawn
        // after it by depth: the scene that follows clears that.
        let depth = wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        };
        let (by_depth, behind_air) = (pipelines(Some(depth.clone())), pipelines(None));
        let corner = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Uint8x4];
        let near = [("far_ships_near_depth", "fs_near_depth"), ("far_ships_near", "fs_near")].map(|(label, fs)| {
            let first = fs == "fs_near_depth";
            let target = if first {
                Some(wgpu::ColorTargetState { format: scene_format, blend: None, write_mask: wgpu::ColorWrites::empty() })
            } else {
                target(wgpu::BlendFactor::OneMinusSrcAlpha)
            };
            let compare = if first { wgpu::CompareFunction::GreaterEqual } else { wgpu::CompareFunction::Equal };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&draw_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_near"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Corner>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &corner,
                    })],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some(fs), targets: &[target], compilation_options: Default::default() }),
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState { depth_write_enabled: Some(first), depth_compare: Some(compare), ..depth.clone() }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        });
        // Film hides only part of what is behind it, so it is drawn from the far side to the near: first the leaves one sees from
        // inside, which also hide the ships past them; the ship itself; then those one sees from outside.
        let which = wgpu::vertex_attr_array![3 => Uint32x2];
        let leaves = [("far_ships_leaves_inside", wgpu::Face::Front, true), ("far_ships_leaves_outside", wgpu::Face::Back, false)].map(|(label, unseen, hides)| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&draw_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_leaf"),
                    buffers: &[
                        Some(wgpu::VertexBufferLayout {
                            array_stride: std::mem::size_of::<Corner>() as u64,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &corner,
                        }),
                        Some(wgpu::VertexBufferLayout { array_stride: SHAPE_BYTES, step_mode: wgpu::VertexStepMode::Instance, attributes: &which }),
                    ],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_leaf"),
                    targets: &[target(wgpu::BlendFactor::OneMinusSrcAlpha)],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: Some(unseen), ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState { depth_write_enabled: Some(hides), ..depth.clone() }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        });
        Kit { read_layout, lists_layout, choose, by_depth, behind_air, near, leaves }
    }
}

impl FarShips {
    /// These ships from now on, wherever they were before, their leaves as in `cup`, each of the nearest with up to `crafts`
    /// craft about.
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene_format: wgpu::TextureFormat, looks: &[Look], tables: &[[f32; 4]], cup: &Cup, crafts: u32) {
        self.clear();
        if looks.is_empty() {
            return;
        }
        use wgpu::BufferUsages as U;
        let kit = self.kit.get_or_insert_with(|| Kit::new(device, scene_format));
        let mut bytes = 0;
        let mut buffer = |label, size: u64, usage| {
            bytes += size;
            device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
        };
        let n = looks.len() as u64;
        let frame = buffer("far_ships_frame", std::mem::size_of::<FarFrame>() as u64, U::UNIFORM | U::COPY_DST);
        let look = buffer("far_ships_looks", n * 16, U::STORAGE | U::COPY_DST);
        let places = buffer("far_ships_places", n * 24, U::STORAGE | U::COPY_DST);
        let table = buffer("far_ships_tables", std::mem::size_of_val(tables) as u64, U::STORAGE | U::COPY_DST);
        // Room for all there can ever be: a spot a ship and one a craft on either side of its ship, a shape a ship and its leaves.
        let all_craft = n.min(CRAFT_SHIPS as u64) * u64::from(crafts);
        let draws = buffer("far_ships_draws", std::mem::size_of_val(&none_yet(0)) as u64, U::STORAGE | U::INDIRECT | U::COPY_DST | U::COPY_SRC);
        let points = buffer("far_ships_points", (n + all_craft) * POINT_BYTES, U::STORAGE | U::VERTEX | U::COPY_SRC);
        let shapes = buffer("far_ships_shapes", n * SHAPE_BYTES, U::STORAGE | U::VERTEX | U::COPY_SRC);
        let crafts = buffer("far_ships_crafts", all_craft.max(1) * POINT_BYTES, U::STORAGE | U::VERTEX | U::COPY_SRC);
        let flowers = buffer("far_ships_flowers", n * SHAPE_BYTES, U::STORAGE | U::VERTEX);
        let leaf_corners = buffer("far_ships_leaf_corners", std::mem::size_of_val(cup.corners.as_slice()) as u64, U::VERTEX | U::COPY_DST);
        let leaf_indices = buffer("far_ships_leaf_indices", std::mem::size_of_val(cup.indices.as_slice()) as u64, U::INDEX | U::COPY_DST);
        queue.write_buffer(&leaf_corners, 0, bytemuck::cast_slice(&cup.corners));
        queue.write_buffer(&leaf_indices, 0, bytemuck::cast_slice(&cup.indices));
        let (side, ways) = (far_cup::SIDE as u32, far_cup::WAYS as u32);
        let size = wgpu::Extent3d { width: 2 * side, height: side, depth_or_array_layers: ways };
        let pictures = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("far_ships_leaves_seen"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            pictures.as_image_copy(),
            bytemuck::cast_slice(&cup.pictures),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(2 * side * 4), rows_per_image: Some(side) },
            size,
        );
        bytes += std::mem::size_of_val(cup.pictures.as_slice()) as u64;
        let smooth_way = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("far_ships_leaves_seen"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        queue.write_buffer(&look, 0, bytemuck::cast_slice(looks));
        queue.write_buffer(&table, 0, bytemuck::cast_slice(tables));
        let read = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("far_ships_read"),
            layout: &kit.read_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: look.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: places.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: table.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&pictures.create_view(&Default::default())) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&smooth_way) },
            ],
        });
        let lists = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("far_ships_lists"),
            layout: &kit.lists_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: draws.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: points.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: shapes.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: crafts.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: flowers.as_entire_binding() },
            ],
        });
        self.ships = Some(Buffers { ships: looks.len() as u32, frame, places, draws, points, shapes, crafts, flowers, leaf_corners, leaf_indices, leaf_count: cup.indices.len() as u32, read, lists, bytes });
    }

    /// Ship `ship`'s own plan in place `slot` of the nearest, or nothing there any more. It is drawn as far as the frame's
    /// `near` says.
    pub fn set_near(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, slot: usize, plan: Option<(u32, &[Corner], &[u32])>) {
        self.near[slot] = plan.filter(|(_, _, indices)| !indices.is_empty()).map(|(ship, corners, indices)| {
            let filled = |label, bytes: &[u8], usage| {
                let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes.len() as u64, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
                queue.write_buffer(&b, 0, bytes);
                b
            };
            NearMesh {
                ship,
                corners: filled("far_ships_near_corners", bytemuck::cast_slice(corners), wgpu::BufferUsages::VERTEX),
                indices: filled("far_ships_near_indices", bytemuck::cast_slice(indices), wgpu::BufferUsages::INDEX),
                count: indices.len() as u32,
            }
        });
    }

    /// Ship `first` and those after it as the processor just worked them out.
    pub fn place(&self, queue: &wgpu::Queue, first: usize, places: &[Place]) {
        if let Some(b) = &self.ships {
            queue.write_buffer(&b.places, first as u64 * 24, bytemuck::cast_slice(places));
        }
    }

    pub fn vram_bytes(&self) -> u64 {
        self.ships.as_ref().map_or(0, |b| b.bytes) + self.near.iter().flatten().map(|m| m.corners.size() + m.indices.size()).sum::<u64>()
    }

    /// Choose what this eye sees of them.
    fn choose<'t>(&self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, frame: &FarFrame, timer: Option<wgpu::ComputePassTimestampWrites<'t>>) {
        let (Some(kit), Some(b)) = (&self.kit, &self.ships) else { return };
        queue.write_buffer(&b.frame, 0, bytemuck::bytes_of(frame));
        queue.write_buffer(&b.draws, 0, bytemuck::cast_slice(&none_yet(b.leaf_count)));
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("Far Ships Choose"), timestamp_writes: timer });
        pass.set_pipeline(&kit.choose);
        pass.set_bind_group(0, &b.read, &[]);
        pass.set_bind_group(1, &b.lists, &[]);
        pass.dispatch_workgroups(b.ships.div_ceil(64), 1, 1);
    }

    /// First the spots; the leaves on the far side of their ships; the nearest ships' own plans, whose depth hides what is
    /// behind them; the shapes over those; the leaves on this side; and the craft that fly before a ship. From under a planet's
    /// air no ship is near.
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, frame: &FarFrame, behind_air: bool) {
        let (Some(kit), Some(b)) = (&self.kit, &self.ships) else { return };
        pass.set_bind_group(0, &b.read, &[]);
        let [spots, shapes] = if behind_air { &kit.behind_air } else { &kit.by_depth };
        let listed = |pass: &mut wgpu::RenderPass<'_>, pipeline: &wgpu::RenderPipeline, list: &wgpu::Buffer, draw: u64| {
            pass.set_pipeline(pipeline);
            pass.set_vertex_buffer(0, list.slice(..));
            pass.draw_indirect(&b.draws, draw);
        };
        let leaves = |pass: &mut wgpu::RenderPass<'_>, side: usize| {
            pass.set_pipeline(&kit.leaves[side]);
            pass.set_vertex_buffer(0, b.leaf_corners.slice(..));
            pass.set_vertex_buffer(1, b.flowers.slice(..));
            pass.set_index_buffer(b.leaf_indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed_indirect(&b.draws, LEAVES_DRAWS[side]);
        };
        listed(pass, spots, &b.points, 0);
        if !behind_air {
            leaves(pass, 0);
            for pipeline in &kit.near {
                pass.set_pipeline(pipeline);
                for (mesh, there) in self.near.iter().zip(&frame.near) {
                    let Some(m) = mesh.as_ref().filter(|m| there[0] == m.ship as f32 + 1.0 && there[1] > 0.0) else { continue };
                    pass.set_vertex_buffer(0, m.corners.slice(..));
                    pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(0..m.count, 0, m.ship..m.ship + 1);
                }
            }
        }
        listed(pass, shapes, &b.shapes, 16);
        if !behind_air {
            leaves(pass, 1);
        }
        listed(pass, spots, &b.crafts, 32);
    }

    /// No ships out there any more.
    pub fn clear(&mut self) {
        self.ships = None;
        self.near = Default::default();
    }
}

impl Renderer {
    /// The ships out there from now on ([`FarShips::set`]).
    pub fn set_far_ships(&mut self, looks: &[Look], tables: &[[f32; 4]], cup: &Cup, crafts: u32) {
        let format = self.scene_format();
        self.far_ships.set(&self.device, &self.queue, format, looks, tables, cup, crafts);
    }

    /// One of the nearest from its own plan ([`FarShips::set_near`]).
    pub fn set_near_ship(&mut self, slot: usize, plan: Option<(u32, &[Corner], &[u32])>) {
        self.far_ships.set_near(&self.device, &self.queue, slot, plan);
    }

    /// A slice of them as just worked out ([`FarShips::place`]).
    pub fn place_far_ships(&self, first: usize, places: &[Place]) {
        self.far_ships.place(&self.queue, first, places);
    }

    /// Draw the ships out there into `view`, as the module's words say: `behind_air` right after the stars, else right after
    /// the planets, whose depth is still there.
    pub fn render_far_ships_onto(&self, frame: &FarFrame, behind_air: bool, view: &wgpu::TextureView) {
        if self.far_ships.ships.is_none() {
            return;
        }
        let _cost = humanity_core::frame_costs::stage("cpu.far_ships");
        let [x, y] = self.shift_ndc();
        let frame = &FarFrame { aside: [x, y, frame.aside[2], 0.0], ..*frame };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Far Ships Encoder") });
        self.far_ships.choose(&self.queue, &mut encoder, frame, self.compute_pass_timer("gpu.far_ships_choose"));
        {
            let depth = wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Far Ships Pass"),
                timestamp_writes: self.pass_timer("gpu.far_ships"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: (!behind_air).then_some(depth),
                ..Default::default()
            });
            self.far_ships.draw(&mut pass, frame, behind_air);
        }
        self.queue.submit([encoder.finish()]);
    }
}

#[path = "far_ships_sums.rs"]
pub mod sums;
#[cfg(all(test, feature = "native"))]
#[path = "far_ships_twin.rs"]
pub(crate) mod twin;
#[cfg(all(test, feature = "native"))]
#[path = "far_ships_tests.rs"]
pub(crate) mod tests;
