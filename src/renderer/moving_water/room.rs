//! A ROOM WITH WATER IN IT, worked out as it happens (2026-12-24, docs/design/water-effects.md, section 6; the numbers are in
//! `data/water/flood.ron`): it hangs in lumps without weight, falls and sloshes as the room begins to turn, and settles.
//!
//! The steps are assets/shaders/moving_water/51-room-steps.wgsl, and 52 and 53 draw it, in the same passes as thrown water
//! (draw.rs). Here are the file, how the ring's turning is felt in the room, and the buffers.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::Deserialize;

use crate::renderer::hand_in::TakesWork;

use super::bound;
use super::pool::buffer_entry;

pub(super) const ROOM: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/50-room.wgsl"));
pub(super) const STEPS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/51-room-steps.wgsl"));
pub(super) const SHOWN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/52-room-shown.wgsl"));
pub(super) const SEEN: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/53-room-seen.wgsl"));
pub(super) const ROOM_LOOK: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/54-room-look.wgsl"));

/// The file, under the data folder.
pub const FILE: &str = "water/flood.ron";
/// The most steps in one frame: on a slower computer the water runs slower, and does not fall behind for ever.
const MOST_STEPS: usize = 3;
/// How hard real water's skin pulls together over its density, m3/s2 (72.8 mN/m at 20 degrees).
const SKIN: f32 = 7.28e-5;
/// The most cells a room has: a finer one is worked out coarser.
const MOST_CELLS: f32 = 600_000.0;
/// The shader's array.
const BOXES: usize = 8;

/// Across, up, along.
type Three = (f32, f32, f32);

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lump {
    pub at: Three,
    pub across: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pipe {
    pub at: Three,
    pub way: Three,
    pub wide_m: f32,
    pub speed_m_s: f32,
}

/// For so many seconds things weigh so much, 0 to 1 of what they do on Earth.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub for_s: f32,
    pub weight: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drain {
    /// Across, along.
    pub at: (f32, f32),
    pub wide_m: f32,
}

/// `data/water/flood.ron`. Metres from the room's lowest corner, y up, z the way the ring turns.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Def {
    pub size: Three,
    pub cell_m: f32,
    pub bits: f32,
    pub most: u32,
    pub steps_a_second: f32,
    pub rounds: u32,
    pub rests_after_s: f32,
    pub lumps: Vec<Lump>,
    pub skin: f32,
    pub lively: f32,
    pub white: f32,
    pub spin_up_s: f32,
    pub floor_radius_m: f32,
    pub pipe: Pipe,
    pub drain: Drain,
    /// What the ring does by itself, over and over.
    pub by_itself: Vec<Turn>,
}

impl Def {
    /// How much things are to weigh after `goes_s` by itself.
    pub fn weighs_by_itself(&self, goes_s: f64) -> f32 {
        let mut into = goes_s % self.by_itself.iter().map(|t| f64::from(t.for_s)).sum::<f64>();
        let now = self.by_itself.iter().find(|t| {
            into -= f64::from(t.for_s);
            into < 0.0
        });
        now.or(self.by_itself.last()).map_or(0.0, |t| t.weight)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let d: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let within = |what: &str, v: f32, lo: f32, hi: f32| if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{what} is {lo} to {hi}, not {v}")) };
        for v in [d.size.0, d.size.1, d.size.2] {
            within("size", v, 0.5, 20.0)?;
        }
        within("cell_m", d.cell_m, 0.03, 0.3)?;
        within("bits", d.bits, 2.0, 16.0)?;
        within("most", d.most as f32, 1000.0, 1_000_000.0)?;
        within("steps_a_second", d.steps_a_second, 20.0, 240.0)?;
        within("rounds", d.rounds as f32, 1.0, 200.0)?;
        within("rests_after_s", d.rests_after_s, 0.0, 3600.0)?;
        within("skin", d.skin, 0.0, 200.0)?;
        within("lively", d.lively, 0.0, 1.0)?;
        within("white", d.white, 0.0, 1000.0)?;
        within("spin_up_s", d.spin_up_s, 1.0, 600.0)?;
        within("floor_radius_m", d.floor_radius_m, 10.0, 1.0e6)?;
        within("the pipe's wide_m", d.pipe.wide_m, 0.01, 1.0)?;
        within("the pipe's speed_m_s", d.pipe.speed_m_s, 0.1, 25.0)?;
        within("the drain's wide_m", d.drain.wide_m, 0.0, 5.0)?;
        if Vec3::from(d.pipe.way).length() < 1.0e-3 {
            return Err("the pipe's way points somewhere: not (0, 0, 0)".into());
        }
        if d.by_itself.is_empty() || d.by_itself.iter().any(|t| !(1.0..=3600.0).contains(&t.for_s) || !(0.0..=1.0).contains(&t.weight)) {
            return Err("by_itself has at least one turn, each for 1 to 3600 seconds and with a weight of 0 to 1".into());
        }
        let inside = |p: Three| p.0 >= 0.0 && p.1 >= 0.0 && p.2 >= 0.0 && p.0 <= d.size.0 && p.1 <= d.size.1 && p.2 <= d.size.2;
        if !inside(d.pipe.at) || !inside((d.drain.at.0, 0.0, d.drain.at.1)) || d.lumps.iter().any(|l| !inside(l.at) || l.across <= 0.0) {
            return Err("the pipe, the drain and every lump are inside the room, and a lump is more than nothing across".into());
        }
        Ok(d)
    }

    pub fn size(&self) -> Vec3 {
        Vec3::from(self.size)
    }
}

/// How the room turns, and what is open in it, this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// The line it turns about, one long, in the room's axes: level, and across it on a ring.
    pub axis: Vec3,
    /// How far over the floor that line is, metres.
    pub radius_m: f32,
    /// How fast it turns, radians a second, and how that grows a second.
    pub turns: f32,
    pub grows: f32,
    pub pipe: bool,
    pub drain: bool,
    /// Another number: the water is put back as it began.
    pub again: u32,
    /// It begins lying still on the floor instead of hanging in lumps (Reduce motion).
    pub lies: bool,
}

impl Now {
    /// What pulls on something at rest in the room's lowest corner, m/s2: outward, and backward while the turning grows.
    pub fn pull(&self) -> Vec3 {
        let (w, grows, from) = (self.axis * self.turns, self.axis * self.grows, Vec3::NEG_Y * self.radius_m);
        -w.cross(w.cross(from)) - grows.cross(from)
    }

    /// How fast a ring this far across turns for its floor to pull `g` m/s2.
    pub fn turning_for(g: f32, radius_m: f32) -> f32 {
        (g.max(0.0) / radius_m).sqrt()
    }
}

/// The grid of a room: how many cells each way, and how wide they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    pub n: [u32; 3],
    pub cell_m: f32,
}

impl Grid {
    /// `wider`: how many times as wide as the file says (Settings > Graphics > Effects). The room is made up to whole cells.
    pub(super) fn of(d: &Def, wider: f32) -> Self {
        let s = d.size();
        let least = (s.element_product() / MOST_CELLS).cbrt();
        // As many whole cells along it as come nearest.
        let cell_m = s.z / (s.z / (d.cell_m * wider.max(0.1)).max(least)).round().max(4.0);
        Self { n: (s / cell_m).round().max(Vec3::splat(4.0)).as_uvec3().to_array(), cell_m }
    }
    fn all(&self) -> u64 {
        self.n.iter().map(|n| u64::from(*n) + 1).product()
    }
    pub(super) fn size(&self) -> Vec3 {
        Vec3::from(self.n.map(|n| n as f32)) * self.cell_m
    }
}

/// 50-room.wgsl `Room`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Row {
    cells: [u32; 4],
    step: [f32; 4],
    pull: [f32; 4],
    turn: [f32; 4],
    grows: [f32; 4],
    pipe_at: [f32; 4],
    pipe_goes: [f32; 4],
    drain: [f32; 4],
    show: [f32; 4],
    more: [u32; 4],
    boxes: [[i32; 4]; 2 * BOXES],
}

/// 50-room.wgsl `Drop`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct Drop {
    // (Its fourth: 1 while it is there. And below, how white it is.)
    pub at: [f32; 4],
    pub goes: [f32; 4],
}

/// The steps' pipelines and what draws the room, one for all rooms.
pub(super) struct Kit {
    steps_layout: wgpu::BindGroupLayout,
    full_in_layout: wgpu::BindGroupLayout,
    full_out_layout: wgpu::BindGroupLayout,
    calls_layout: wgpu::BindGroupLayout,
    pipe: wgpu::ComputePipeline,
    give: wgpu::ComputePipeline,
    faces: wgpu::ComputePipeline,
    full: wgpu::ComputePipeline,
    sides: wgpu::ComputePipeline,
    count: wgpu::ComputePipeline,
    red: wgpu::ComputePipeline,
    black: wgpu::ComputePipeline,
    apply: wgpu::ComputePipeline,
    go: wgpu::ComputePipeline,
    shown_layout: wgpu::BindGroupLayout,
    pub shown: wgpu::ComputePipeline,
    /// Group 1 of the two draws that look for the surface, and group 2 of the look.
    pub seen_layout: wgpu::BindGroupLayout,
    smooth: wgpu::Sampler,
}

fn volume_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D3, multisampled: false },
        count: None,
    }
}
fn smooth_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None }
}

impl Kit {
    pub(super) fn new(device: &wgpu::Device, water: &str) -> Self {
        use wgpu::{BufferBindingType as B, ShaderStages as S};
        let both = B::Storage { read_only: false };
        let steps_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_room"),
            entries: &[
                buffer_entry(0, S::COMPUTE, B::Uniform),
                buffer_entry(1, S::COMPUTE, both),
                buffer_entry(2, S::COMPUTE, both),
                buffer_entry(3, S::COMPUTE, both),
                buffer_entry(4, S::COMPUTE, both),
                buffer_entry(5, S::COMPUTE, both),
                buffer_entry(6, S::COMPUTE, both),
                buffer_entry(7, S::COMPUTE, both),
            ],
        });
        let full_in_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("water_room_full"), entries: &[volume_entry(1, S::COMPUTE), smooth_entry(2, S::COMPUTE)] });
        let full_out_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_room_full_out"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: S::COMPUTE,
                ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: wgpu::TextureFormat::Rgba16Float, view_dimension: wgpu::TextureViewDimension::D3 },
                count: None,
            }],
        });
        let calls_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("water_room_calls"), entries: &[buffer_entry(0, S::COMPUTE, both)] });
        let pipes = |groups: &[Option<&wgpu::BindGroupLayout>]| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("water_room"), bind_group_layouts: groups, immediate_size: 0 });
        let module = |label, source: String| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source: wgpu::ShaderSource::Wgsl(source.into()) });
        let step = |layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(entry), layout: Some(layout), module, entry_point: Some(entry), compilation_options: Default::default(), cache: None })
        };
        let steps = module("water_room", format!("{ROOM}\n{STEPS}"));
        let (looks, fills, counts) = (pipes(&[Some(&steps_layout), Some(&full_in_layout)]), pipes(&[Some(&steps_layout), Some(&full_out_layout)]), pipes(&[Some(&steps_layout), Some(&full_in_layout), Some(&calls_layout)]));
        let shown_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_room_shown"),
            entries: &[
                buffer_entry(0, S::COMPUTE, B::Uniform),
                buffer_entry(1, S::COMPUTE, B::Uniform),
                buffer_entry(2, S::COMPUTE, B::Storage { read_only: true }),
                buffer_entry(3, S::COMPUTE, both),
                buffer_entry(4, S::COMPUTE, both),
                buffer_entry(5, S::COMPUTE, both),
                volume_entry(6, S::COMPUTE),
                smooth_entry(7, S::COMPUTE),
            ],
        });
        let shown = step(&pipes(&[Some(&shown_layout)]), &module("water_room_shown", format!("{water}\n{ROOM}\n{SHOWN}")), "cs_shown");
        let seen_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_room_seen"),
            entries: &[buffer_entry(1, S::FRAGMENT, B::Uniform), volume_entry(2, S::FRAGMENT), smooth_entry(3, S::FRAGMENT)],
        });
        let edge = wgpu::AddressMode::ClampToEdge;
        Self {
            pipe: step(&looks, &steps, "cs_pipe"),
            give: step(&looks, &steps, "cs_give"),
            faces: step(&looks, &steps, "cs_faces"),
            full: step(&fills, &steps, "cs_full"),
            sides: step(&looks, &steps, "cs_sides"),
            count: step(&counts, &steps, "cs_count"),
            red: step(&looks, &steps, "cs_red"),
            black: step(&looks, &steps, "cs_black"),
            apply: step(&looks, &steps, "cs_apply"),
            go: step(&looks, &steps, "cs_go"),
            shown,
            smooth: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("water_room"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                address_mode_u: edge,
                address_mode_v: edge,
                address_mode_w: edge,
                ..Default::default()
            }),
            steps_layout,
            full_in_layout,
            full_out_layout,
            calls_layout,
            shown_layout,
            seen_layout,
        }
    }
}

/// How large a bit is, metres: `bits` of them fill a cell.
pub(crate) fn ball_m(cell_m: f32, bits: f32) -> f32 {
    cell_m * (3.0 / (4.0 * std::f32::consts::PI * bits)).cbrt()
}

/// The water as it begins: hanging in its lumps, or lying on the floor.
fn begins(d: &Def, grid: &Grid, lies: bool) -> Vec<Drop> {
    let s = grid.size();
    let many: f32 = d.lumps.iter().map(|l| l.across.powi(3) * std::f32::consts::PI / 6.0).sum();
    let deep = many / (s.x * s.z);
    let within = |p: Vec3| if lies { p.y < deep } else { d.lumps.iter().any(|l| p.distance(l.at.into()) < 0.5 * l.across) };
    // Spread evenly and yet in no rows (Roberts 2018: steps of one over the powers of 1.2207).
    let all = (s.element_product() / grid.cell_m.powi(3) * d.bits) as u32;
    let step = [0.819_172_5_f64, 0.671_043_6, 0.549_700_5];
    (0..all)
        .map(|i| Vec3::from(step.map(|a| ((0.5 + a * f64::from(i + 1)) % 1.0) as f32)) * s)
        .filter(|p| within(*p))
        .take(d.most as usize)
        .map(|p| Drop { at: p.extend(1.0).to_array(), goes: [0.0; 4] })
        .collect()
}

/// One room as it is.
pub(super) struct Room {
    pub grid: Grid,
    /// A block for each step of a frame, as they are written before any of them runs.
    rows: [wgpu::Buffer; MOST_STEPS],
    /// Where each bit is and how fast it goes; and how many are not in use, then which. For the tests to read, too.
    pub drops: wgpu::Buffer,
    pub spare: wgpu::Buffer,
    sums: wgpu::Buffer,
    press: wgpu::Buffer,
    wet: wgpu::Buffer,
    calls: wgpu::Buffer,
    groups: [wgpu::BindGroup; MOST_STEPS],
    full_in: wgpu::BindGroup,
    full_out: wgpu::BindGroup,
    calls_out: wgpu::BindGroup,
    full: wgpu::TextureView,
    bytes: u64,
    began: (u32, bool),
    owed: f32,
    /// What the room did when it last changed, and for how many seconds it has done just that.
    same: (Now, f32),
    /// Bits the pipe owes, and how many steps there have been.
    due: f32,
    n: u32,
}

impl Room {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, kit: &Kit, d: &Def, wider: f32, now: &Now) -> Self {
        use wgpu::BufferUsages as U;
        let grid = Grid::of(d, wider);
        let (cells, most) = (grid.all(), u64::from(d.most));
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        let kept = U::STORAGE | U::COPY_DST | U::COPY_SRC;
        let rows = std::array::from_fn(|_| buffer("water_room_row", size_of::<Row>() as u64, U::UNIFORM | U::COPY_DST));
        let drops = buffer("water_room_drops", most * size_of::<Drop>() as u64, kept);
        let sums = buffer("water_room_sums", cells * 32, kept);
        let (faces, before) = (buffer("water_room_faces", cells * 16, U::STORAGE), buffer("water_room_before", cells * 16, U::STORAGE));
        let press = buffer("water_room_press", cells * 8, kept);
        let wet = buffer("water_room_wet", 8 + cells * 4, kept);
        let spare = buffer("water_room_spare", 4 + most * 4, kept);
        let calls = buffer("water_room_calls", 32, U::STORAGE | U::INDIRECT);
        let full = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("water_room_full"),
                size: wgpu::Extent3d { width: grid.n[0], height: grid.n[1], depth_or_array_layers: grid.n[2] },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D3,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let groups = std::array::from_fn(|i: usize| {
            let row: &wgpu::Buffer = &rows[i];
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("water_room"),
                layout: &kit.steps_layout,
                entries: &[
                    bound(0, row.as_entire_binding()),
                    bound(1, drops.as_entire_binding()),
                    bound(2, sums.as_entire_binding()),
                    bound(3, faces.as_entire_binding()),
                    bound(4, before.as_entire_binding()),
                    bound(5, press.as_entire_binding()),
                    bound(6, wet.as_entire_binding()),
                    bound(7, spare.as_entire_binding()),
                ],
            })
        });
        let full_in = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_room_full"),
            layout: &kit.full_in_layout,
            entries: &[bound(1, wgpu::BindingResource::TextureView(&full)), bound(2, wgpu::BindingResource::Sampler(&kit.smooth))],
        });
        let full_out = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("water_room_full_out"), layout: &kit.full_out_layout, entries: &[bound(0, wgpu::BindingResource::TextureView(&full))] });
        let calls_out = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("water_room_calls"), layout: &kit.calls_layout, entries: &[bound(0, calls.as_entire_binding())] });
        let bytes = most * (32 + 4) + cells * (32 + 16 + 16 + 8 + 4 + 8);
        let mut out = Self {
            full_in,
            full_out,
            calls_out,
            grid,
            rows,
            drops,
            spare,
            sums,
            press,
            wet,
            calls,
            groups,
            full,
            bytes,
            began: (now.again, now.lies),
            owed: 0.0,
            same: (*now, 0.0),
            due: 0.0,
            n: 0,
        };
        out.begin(queue, d, now);
        out
    }

    /// Put the water back as it began.
    fn begin(&mut self, queue: &impl TakesWork, d: &Def, now: &Now) {
        let mut bits = begins(d, &self.grid, now.lies);
        let first = bits.len() as u32;
        // Those that come out of the pipe: the last of the list first.
        let spare: Vec<u32> = std::iter::once(d.most - first).chain((first..d.most).rev()).collect();
        bits.resize(d.most as usize, Drop::zeroed());
        queue.write_buffer(&self.drops, 0, bytemuck::cast_slice(&bits));
        queue.write_buffer(&self.spare, 0, bytemuck::cast_slice(&spare));
        self.began = (now.again, now.lies);
        // One step at once, so that there is something to look at.
        (self.owed, self.due) = (1.0 / d.steps_a_second, 0.0);
    }

    fn row(&self, d: &Def, now: &Now, dt: f32, comes: u32) -> Row {
        let h = self.grid.cell_m;
        let (w, grows) = (now.axis * now.turns, now.axis * now.grows);
        let way = Vec3::from(d.pipe.way).normalize_or(Vec3::NEG_Y);
        Row {
            cells: [self.grid.n[0], self.grid.n[1], self.grid.n[2], d.most],
            step: [h, dt, d.lively, d.bits],
            pull: now.pull().extend(SKIN * d.skin).to_array(),
            turn: w.extend(1.75).to_array(),
            grows: grows.extend(0.12).to_array(),
            pipe_at: Vec3::from(d.pipe.at).extend(d.pipe.wide_m).to_array(),
            pipe_goes: way.extend(d.pipe.speed_m_s).to_array(),
            drain: [d.drain.at.0, d.drain.at.1, d.drain.wide_m, f32::from(u8::from(now.drain))],
            show: [ball_m(h, d.bits), d.white, 8.0, 5.0],
            more: [comes, self.n.wrapping_mul(100_003), 0, 0],
            boxes: [[0; 4]; 2 * BOXES],
        }
    }

    /// Take it on by `dt`. False when no step was due.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step<'t>(&mut self, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, kit: &Kit, d: &Def, now: &Now, dt: f32, timer: &dyn Fn() -> Option<wgpu::ComputePassTimestampWrites<'t>>) -> bool {
        if self.began != (now.again, now.lies) {
            self.begin(queue, d, now);
            encoder.clear_buffer(&self.press, 0, None);
        }
        // Water that has weight, with nothing coming, going or turning otherwise, lies still after a while: it stays as it is, and costs nothing.
        self.same = if self.same.0 == *now { (*now, self.same.1 + dt) } else { (*now, 0.0) };
        if self.same.1 > d.rests_after_s + 1.0e9 && !now.pipe && !now.drain && now.pull().length() > 0.5 {
            return false;
        }
        let one = 1.0 / d.steps_a_second;
        self.owed += dt;
        let n = ((self.owed / one + 1.0e-3) as usize).min(MOST_STEPS);
        self.owed = (self.owed - n as f32 * one).clamp(0.0, one);
        if n == 0 {
            return false;
        }
        let comes = if now.pipe { std::f32::consts::PI * 0.25 * d.pipe.wide_m.powi(2) * d.pipe.speed_m_s * one * d.bits / self.grid.cell_m.powi(3) } else { 0.0 };
        let mut groups = [0; MOST_STEPS];
        for (i, g) in groups.iter_mut().enumerate().take(n) {
            self.due = if now.pipe { self.due + comes } else { 0.0 };
            let bits = self.due as u32;
            self.due -= bits as f32;
            self.n = self.n.wrapping_add(1);
            *g = bits.div_ceil(64);
            queue.write_buffer(&self.rows[i], 0, bytemuck::bytes_of(&self.row(d, now, one, bits)));
        }
        for (i, from_pipe) in groups.iter().enumerate().take(n) {
            encoder.clear_buffer(&self.sums, 0, None);
            encoder.clear_buffer(&self.wet, 0, Some(8));
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("water_room"), timestamp_writes: timer() });
            let (bits, cells) = (d.most.div_ceil(64), (self.grid.all() as u32).div_ceil(64));
            pass.set_bind_group(0, &self.groups[i], &[]);
            pass.set_bind_group(1, &self.full_in, &[]);
            let mut run = |p: &wgpu::ComputePipeline, groups: u32| {
                pass.set_pipeline(p);
                pass.dispatch_workgroups(groups, 1, 1);
            };
            if *from_pipe > 0 {
                run(&kit.pipe, *from_pipe);
            }
            run(&kit.give, bits);
            run(&kit.faces, cells);
            pass.set_bind_group(1, &self.full_out, &[]);
            pass.set_pipeline(&kit.full);
            pass.dispatch_workgroups(self.grid.n[0].div_ceil(4), self.grid.n[1].div_ceil(4), self.grid.n[2].div_ceil(4));
            pass.set_bind_group(1, &self.full_in, &[]);
            pass.set_pipeline(&kit.sides);
            pass.dispatch_workgroups(cells, 1, 1);
            pass.set_bind_group(2, &self.calls_out, &[]);
            pass.set_pipeline(&kit.count);
            pass.dispatch_workgroups(1, 1, 1);
            for _ in 0..d.rounds {
                for (p, at) in [(&kit.red, 0), (&kit.black, 16)] {
                    pass.set_pipeline(p);
                    pass.dispatch_workgroups_indirect(&self.calls, at);
                }
            }
            for (p, groups) in [(&kit.apply, cells), (&kit.go, bits)] {
                pass.set_pipeline(p);
                pass.dispatch_workgroups(groups, 1, 1);
            }
        }
        true
    }

    /// What of its bits is drawn one by one: into `skin`, `lone` and `told` (draw.rs `Bits`).
    pub(super) fn show(&self, device: &wgpu::Device, pass: &mut wgpu::ComputePass<'_>, kit: &Kit, d: &Def, water: &wgpu::Buffer, [skin, lone, told]: [&wgpu::Buffer; 3]) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_room_shown"),
            layout: &kit.shown_layout,
            entries: &[
                bound(0, water.as_entire_binding()),
                bound(1, self.rows[0].as_entire_binding()),
                bound(2, self.drops.as_entire_binding()),
                bound(3, skin.as_entire_binding()),
                bound(4, lone.as_entire_binding()),
                bound(5, told.as_entire_binding()),
                bound(6, wgpu::BindingResource::TextureView(&self.full)),
                bound(7, wgpu::BindingResource::Sampler(&kit.smooth)),
            ],
        });
        pass.set_pipeline(&kit.shown);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(d.most.div_ceil(64), 1, 1);
    }

    /// Group 1 of the two draws that look for its surface, and group 2 of the look.
    pub(super) fn seen(&self, device: &wgpu::Device, kit: &Kit) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water_room_seen"),
            layout: &kit.seen_layout,
            entries: &[
                bound(1, self.rows[0].as_entire_binding()),
                bound(2, wgpu::BindingResource::TextureView(&self.full)),
                bound(3, wgpu::BindingResource::Sampler(&kit.smooth)),
            ],
        })
    }

    pub(super) fn vram_bytes(&self) -> u64 {
        self.bytes
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "room_tests.rs"]
mod tests;
