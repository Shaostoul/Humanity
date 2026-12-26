//! THE POOL on the graphics card (2026-12-24, docs/design/water-effects.md, section 2): the grid it stands on, cut from
//! its outline, and the steps assets/shaders/moving_water/10-pool.wgsl takes over it. What moves it are presses
//! (fountain.rs `Press`): a jet that lands, somebody who wades, a blast from above.

use bytemuck::{Pod, Zeroable};

use crate::renderer::hand_in::TakesWork;

use super::bound;
use super::fountain::{PoolDef, Press};

pub(super) const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/moving_water/10-pool.wgsl"));

/// How far round a cell the ripples' sum reaches, cells (the shader's loops).
const REACH: usize = 6;
/// Seconds a step of the ripples; the bulk takes two of that or more.
const RIPPLE_S: f32 = 1.0 / 120.0;
/// The most ripple steps a frame: a frame slower than a fifteenth of a second is not made up for.
const MOST_STEPS: u32 = 8;
/// The most presses a frame.
pub(super) const PRESSES: usize = 128;
/// The most cells one pool has: a grid coarser than asked for is made when it would have more.
pub(super) const MOST_CELLS: f32 = 262_144.0;
/// How one pool's cells lie: `x`, `z` of their corner from the fountain's foot, how wide one is, and the bottom's
/// height in each, row after row along x.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Grid {
    pub nx: u32,
    pub nz: u32,
    pub cell_m: f32,
    pub corner: (f32, f32),
    pub level: f32,
    pub bottom: Vec<f32>,
}

/// Whether the point lies in the outline (a ray to one side crosses it an odd number of times).
pub(super) fn inside(outline: &[(f32, f32)], x: f32, z: f32) -> bool {
    let mut odd = false;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a.1 > z) != (b.1 > z) && x < (b.0 - a.0) * (z - a.1) / (b.1 - a.1) + a.0 {
            odd = !odd;
        }
    }
    odd
}

impl Grid {
    /// Outside the outline the ground stands this far over the water, metres.
    pub(super) const WALL_M: f32 = 1.0;

    /// The cells for a pool, two of them more than it on every side: the water's skin runs on into the wall.
    pub(super) fn of(p: &PoolDef, cell_m: f32) -> Option<Self> {
        if let Some(f) = &p.found {
            return f.ground.grid(p.level_m, cell_m);
        }
        let span = |f: fn(&(f32, f32)) -> f32| p.outline.iter().map(f).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let ((x0, x1), (z0, z1)) = (span(|c| c.0), span(|c| c.1));
        let d = cell_m.max(((x1 - x0) * (z1 - z0) / MOST_CELLS).sqrt()).max(0.005);
        let cells = |l: f32| (l / d).ceil() as u32 + 4;
        let (nx, nz) = (cells(x1 - x0), cells(z1 - z0));
        // The pool in the middle of its cells.
        let corner = (0.5 * (x0 + x1 - nx as f32 * d), 0.5 * (z0 + z1 - nz as f32 * d));
        let at = |i: u32, k: u32| (corner.0 + (i as f32 + 0.5) * d, corner.1 + (k as f32 + 0.5) * d);
        let bottom = (0..nz).flat_map(|k| (0..nx).map(move |i| (i, k))).map(|(i, k)| {
            let (x, z) = at(i, k);
            if inside(&p.outline, x, z) { p.bottom_m } else { p.level_m + Self::WALL_M }
        });
        Some(Self { nx, nz, cell_m: d, corner, level: p.level_m, bottom: bottom.collect() })
    }

    /// How deep the still water is at the deepest.
    fn deepest(&self) -> f32 {
        self.level - self.bottom.iter().copied().fold(self.level, f32::min)
    }
}

/// The numbers the ripples' sum takes: how hard the height of a cell this far along x and z pulls on one. Waves of every
/// length then run as fast as they do on deep water, the long ones ahead (w^2 = g |k|); no wave shorter than two cells,
/// and a level surface pulls on nothing.
fn kernel() -> [[f32; 4]; 13] {
    use std::f64::consts::PI;
    const N: i32 = 128;
    let side = REACH + 1;
    let mut k = vec![0.0f64; side * side];
    for z in 0..side {
        for x in 0..side {
            let mut sum = 0.0;
            for b in -N / 2..N / 2 {
                for a in -N / 2..N / 2 {
                    let (kx, kz) = (2.0 * PI * f64::from(a) / f64::from(N), 2.0 * PI * f64::from(b) / f64::from(N));
                    let long = kx.hypot(kz);
                    sum += long * (-0.35 * (long / PI).powi(4)).exp() * (kx * x as f64).cos() * (kz * z as f64).cos();
                }
            }
            let r = (x as f64).hypot(z as f64) / side as f64;
            k[x + z * side] = if r < 1.0 { sum / f64::from(N * N) * (1.0 - r * r).sqrt() } else { 0.0 };
        }
    }
    let level: f64 = (0..side * side)
        .map(|i| k[i] * if i % side == 0 { 1.0 } else { 2.0 } * if i / side == 0 { 1.0 } else { 2.0 })
        .sum();
    k[0] -= level;
    // Cut short, the sum pulls a little weakly: this brings waves of 5 to 20 cm to their speed.
    let mut out = [[0.0; 4]; 13];
    for (i, v) in k.iter().enumerate() {
        out[i / 4][i % 4] = (v * 1.2) as f32;
    }
    out
}

/// 10-pool.wgsl `Step`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Step {
    grid: [f32; 4],
    ways: [f32; 4],
    more: [f32; 4],
    kernel: [[f32; 4]; 13],
}

/// 10-pool.wgsl `Press`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PressRow {
    at: [f32; 4],
    more: [f32; 4],
}

/// How the water runs, of `Look`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ways {
    /// The pull there, m/s2.
    pub pull: f32,
    pub ripples_last_s: f32,
    pub drag: f32,
    pub foam_lasts_s: f32,
}

/// The five steps' pipelines, one for all pools.
pub(super) struct Steps {
    layout: wgpu::BindGroupLayout,
    press: wgpu::ComputePipeline,
    speeds: wgpu::ComputePipeline,
    depths: wgpu::ComputePipeline,
    ripples: wgpu::ComputePipeline,
    show: wgpu::ComputePipeline,
}

pub(super) const SHOWN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub(super) fn buffer_entry(binding: u32, visibility: wgpu::ShaderStages, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None }, count: None }
}

impl Steps {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        use wgpu::{BufferBindingType as B, ShaderStages as S};
        let store = |binding, read_only| buffer_entry(binding, S::COMPUTE, B::Storage { read_only });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water_pool"),
            entries: &[
                buffer_entry(0, S::COMPUTE, B::Uniform),
                store(1, false),
                store(2, false),
                store(3, false),
                store(4, false),
                store(5, false),
                store(6, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 7,
                    visibility: S::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: SHOWN, view_dimension: wgpu::TextureViewDimension::D2 },
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("water_pool"), source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
        let whole = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("water_pool"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let step = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&whole),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Self { press: step("cs_press"), speeds: step("cs_speeds"), depths: step("cs_depths"), ripples: step("cs_ripples"), show: step("cs_show"), layout }
    }
}

/// One pool as it is.
pub(super) struct Pool {
    pub grid: Grid,
    kernel: [[f32; 4]; 13],
    step: wgpu::Buffer,
    presses: wgpu::Buffer,
    /// How deep and how fast each cell is (`now`), for the tests to read.
    #[cfg(all(test, feature = "native"))]
    pub cells: wgpu::Buffer,
    groups: [wgpu::BindGroup; 2],
    shown: wgpu::TextureView,
    /// Which of the two ripple buffers holds the present.
    side: usize,
    /// Time that no step has covered yet, seconds, and what pressed meanwhile: weight and foam, each times how long.
    owed: f32,
    waiting: Vec<Press>,
    /// Seconds for which it still drains or fills quickly: its level was changed just now.
    hurry: f32,
}

impl Pool {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue, steps: &Steps, grid: Grid) -> Self {
        use wgpu::BufferUsages as U;
        let n = u64::from(grid.nx) * u64::from(grid.nz);
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage: usage | U::COPY_DST, mapped_at_creation: false });
        let (now, next) = (buffer("water_pool_now", n * 16, U::STORAGE | U::COPY_SRC), buffer("water_pool_next", n * 16, U::STORAGE));
        let ripples = [buffer("water_pool_ripples", n * 8, U::STORAGE | U::COPY_SRC), buffer("water_pool_ripples", n * 8, U::STORAGE)];
        let pressed = buffer("water_pool_pressed", n * 16, U::STORAGE);
        let presses = buffer("water_pool_presses", (PRESSES * size_of::<PressRow>()) as u64, U::STORAGE);
        let step = buffer("water_pool_step", size_of::<Step>() as u64, U::UNIFORM);
        // Still water, up to its level everywhere.
        let still: Vec<[f32; 4]> = grid.bottom.iter().map(|b| [(grid.level - b).max(0.0), 0.0, 0.0, 0.0]).collect();
        queue.write_buffer(&now, 0, bytemuck::cast_slice(&still));
        queue.write_buffer(&next, 0, bytemuck::cast_slice(&still));
        queue.write_buffer(&pressed, 0, bytemuck::cast_slice(&grid.bottom.iter().map(|b| [0.0, 0.0, *b, 0.0]).collect::<Vec<[f32; 4]>>()));
        let shown = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("water_pool_shown"),
                size: wgpu::Extent3d { width: grid.nx, height: grid.nz, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: SHOWN,
                usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let group = |a: usize| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("water_pool"),
                layout: &steps.layout,
                entries: &[
                    bound(0, step.as_entire_binding()),
                    bound(1, now.as_entire_binding()),
                    bound(2, next.as_entire_binding()),
                    bound(3, ripples[a].as_entire_binding()),
                    bound(4, ripples[1 - a].as_entire_binding()),
                    bound(5, pressed.as_entire_binding()),
                    bound(6, presses.as_entire_binding()),
                    bound(7, wgpu::BindingResource::TextureView(&shown)),
                ],
            })
        };
        Self {
            kernel: kernel(),
            groups: [group(0), group(1)],
            grid,
            step,
            presses,
            #[cfg(all(test, feature = "native"))]
            cells: now,
            shown,
            side: 0,
            owed: 0.0,
            waiting: Vec::new(),
            hurry: 0.0,
        }
    }

    /// Its cells as they are to be now. True: these are those, and it drains or fills to the level they say; else it has to
    /// be made anew.
    pub(super) fn take(&mut self, grid: &Grid) -> bool {
        if self.grid.nx != grid.nx || self.grid.corner != grid.corner || self.grid.cell_m != grid.cell_m || self.grid.bottom != grid.bottom {
            return false;
        }
        if self.grid.level != grid.level {
            (self.grid.level, self.hurry) = (grid.level, HURRY_S);
        }
        true
    }

    /// The picture of it: how high over the still water, the ripples on that, the foam, how deep.
    pub(super) fn shown(&self) -> &wgpu::TextureView {
        &self.shown
    }

    pub(super) fn vram_bytes(&self) -> u64 {
        u64::from(self.grid.nx) * u64::from(self.grid.nz) * (4 * 16 + 8)
    }

    /// How many steps of the ripples, and how many of the bulk in each, `dt` seconds take; what is left over is owed.
    fn plan(&mut self, dt: f32, pull: f32) -> (u32, u32) {
        self.owed += dt;
        let n = ((self.owed / RIPPLE_S) as u32).min(MOST_STEPS);
        self.owed = (self.owed - n as f32 * RIPPLE_S).min(RIPPLE_S);
        // Nothing may cross more than half a cell in one step: the wave of the deepest water, and what a splash adds.
        let fastest = (pull * self.grid.deepest()).sqrt() + 1.5;
        (n, ((fastest * RIPPLE_S / (0.5 * self.grid.cell_m)).ceil() as u32).clamp(2, 12))
    }

    /// Take it on by `dt`, with what presses on it meanwhile (each a weight for all that time).
    pub(super) fn step(&mut self, queue: &impl TakesWork, encoder: &mut wgpu::CommandEncoder, steps: &Steps, dt: f32, presses: &[Press], w: Ways, timer: Option<wgpu::ComputePassTimestampWrites<'_>>) {
        let (n, bulk) = self.plan(dt, w.pull);
        let back = if self.hurry > 0.0 { LEVEL_QUICK } else { LEVEL_BACK };
        self.hurry -= dt;
        let g = &self.grid;
        let d = g.cell_m;
        // The steps cover another stretch of time than the frame did, or none: the blow is the same.
        self.waiting.extend(presses.iter().map(|p| Press { head_m: p.head_m * dt, foam: p.foam * dt, ..*p }));
        let share = 1.0 / (n.max(1) as f32 * RIPPLE_S);
        let near = |p: &&Press| (-1.0..g.nx as f32 * d + 1.0).contains(&(p.x - g.corner.0)) && (-1.0..g.nz as f32 * d + 1.0).contains(&(p.z - g.corner.1));
        let pressing = if n > 0 { std::mem::take(&mut self.waiting) } else { Vec::new() };
        let rows: Vec<PressRow> = pressing
            .iter()
            .filter(near)
            .take(PRESSES)
            .map(|p| PressRow { at: [(p.x - g.corner.0) / d, (p.z - g.corner.1) / d, p.wide_m / d, p.head_m * share], more: [p.foam * share, 0.0, 0.0, 0.0] })
            .collect();
        queue.write_buffer(&self.presses, 0, bytemuck::cast_slice(&rows));
        let step = Step {
            grid: [g.nx as f32, g.nz as f32, d, RIPPLE_S / bulk as f32],
            ways: [2.0 / w.ripples_last_s, w.drag, g.level, rows.len() as f32],
            more: [RIPPLE_S, 1.0 / w.foam_lasts_s, back, w.pull],
            kernel: self.kernel,
        };
        queue.write_buffer(&self.step, 0, bytemuck::bytes_of(&step));
        let (x, z) = (g.nx.div_ceil(8), g.nz.div_ceil(8));
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("water_pool"), timestamp_writes: timer });
        let mut run = |p: &wgpu::ComputePipeline, side: usize| {
            pass.set_pipeline(p);
            pass.set_bind_group(0, &self.groups[side], &[]);
            pass.dispatch_workgroups(x, z, 1);
        };
        if n > 0 {
            run(&steps.press, self.side);
        }
        for _ in 0..n {
            for _ in 0..bulk {
                run(&steps.speeds, self.side);
                run(&steps.depths, self.side);
            }
            run(&steps.ripples, self.side);
            self.side = 1 - self.side;
        }
        run(&steps.show, self.side);
    }
}

/// How fast a pool comes back to its level, a second: over some seconds, so that no wave is ironed out.
const LEVEL_BACK: f32 = 0.25;
/// And while somebody changes its level, for how long after, seconds.
const LEVEL_QUICK: f32 = 4.0;
const HURRY_S: f32 = 1.5;

#[cfg(all(test, feature = "native"))]
#[path = "pool_tests.rs"]
mod tests;
