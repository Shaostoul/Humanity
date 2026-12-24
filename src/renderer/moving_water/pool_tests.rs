//! The pool's steps, run on the graphics card and held against what is known of water: the numbers a sheet of paper gives.
//!
//! Seen red (2026-12-24): the pull to level left out of `speed_on` ("a dam's water ran 0.00 m/s"), a cell that gives more
//! than it has ("the water grew by 3.1 %"), and the kernel without its sum taken off ("still water moved").

use super::*;
use crate::renderer::test_gpu::{self, Ask, Gpu};

const G: f32 = 9.80665;

fn plain() -> Ways {
    Ways { pull: G, ripples_last_s: 1.0e6, drag: 0.0, foam_lasts_s: 1.5 }
}

/// A grid of `nx` x `nz` cells of 2.5 cm, the bottom as `f` says, the still water at `level`.
fn grid(nx: u32, nz: u32, level: f32, f: impl Fn(f32, f32) -> f32) -> Grid {
    let d = 0.025;
    let bottom = (0..nz).flat_map(|k| (0..nx).map(move |i| (i, k))).map(|(i, k)| f((i as f32 + 0.5) * d, (k as f32 + 0.5) * d)).collect();
    Grid { nx, nz, cell_m: d, corner: (0.0, 0.0), level, bottom }
}

struct Bench {
    gpu: Gpu,
    steps: Steps,
}

impl Bench {
    fn open(name: &'static str) -> Option<Self> {
        let gpu = test_gpu::open(Ask::new(name))?;
        let steps = Steps::new(&gpu.device);
        Some(Self { gpu, steps })
    }
    fn pool(&self, g: Grid) -> Pool {
        Pool::new(&self.gpu.device, &self.gpu.queue, &self.steps, g)
    }
    /// `seconds` of it, a sixtieth at a time.
    fn run(&self, pool: &mut Pool, seconds: f32, presses: &[Press], w: Ways) {
        for _ in 0..(seconds * 60.0).round() as u32 {
            let mut enc = self.gpu.device.create_command_encoder(&Default::default());
            pool.step(&self.gpu.queue, &mut enc, &self.steps, 1.0 / 60.0, presses, w, None);
            self.gpu.queue.submit([enc.finish()]);
        }
    }
    /// Every cell: how deep, how fast along x and z, foam.
    fn read(&self, pool: &Pool) -> Vec<[f32; 4]> {
        let size = pool.cells.size();
        let to = self.gpu.device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        enc.copy_buffer_to_buffer(&pool.cells, 0, &to, 0, size);
        self.gpu.queue.submit([enc.finish()]);
        to.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the pool is read back"));
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
        let out = bytemuck::cast_slice(&to.slice(..).get_mapped_range().expect("mapped")).to_vec();
        out
    }
}

fn volume(cells: &[[f32; 4]]) -> f64 {
    cells.iter().map(|c| f64::from(c[0])).sum()
}

#[test]
fn still_water_over_a_rough_bottom_stays_still() {
    let Some(b) = Bench::open("still water") else { return };
    let rough = |x: f32, z: f32| (0.2 * (x * 3.0).sin() * (z * 4.0).sin() + 0.1 * (x * 17.0).sin()).max(0.0);
    let mut p = b.pool(grid(80, 80, 0.15, rough));
    let before = volume(&b.read(&p));
    b.run(&mut p, 2.0, &[], plain());
    let after = b.read(&p);
    let fastest = after.iter().map(|c| c[1].abs().max(c[2].abs())).fold(0.0, f32::max);
    assert!(fastest < 1.0e-3, "still water moved, at {fastest} m/s");
    let grew = volume(&after) / before - 1.0;
    assert!(grew.abs() < 1.0e-3, "the water grew by {:.1} %", grew * 100.0);
}

#[test]
fn a_dam_breaks_as_ritter_worked_it_out() {
    let Some(b) = Bench::open("a dam") else { return };
    // Water 0.3 m deep behind x = 5 m, a dry floor before it (Ritter 1892: 4/9 of the depth stands at the dam from then on).
    // The still level is under the floor, so nothing is filled up.
    let mut p = b.pool(grid(400, 8, -1.0, |_, _| 0.0));
    let cells: Vec<[f32; 4]> = (0..400 * 8).map(|i| [if i % 400 < 200 { 0.3 } else { 0.0 }, 0.0, 0.0, 0.0]).collect();
    b.gpu.queue.write_buffer(&p.cells, 0, bytemuck::cast_slice(&cells));
    b.run(&mut p, 0.8, &[], plain());
    let after = b.read(&p);
    let front = (0..400).rev().find(|&i| after[4 * 400 + i][0] > 0.001).unwrap_or(0);
    let ran = (front as f32 - 199.0) * 0.025 / 0.8;
    assert!((1.7..3.5).contains(&ran), "a dam's water ran {ran:.2} m/s");
    let there = after[4 * 400 + 200][0];
    assert!((there - 0.3 * 4.0 / 9.0).abs() < 0.012, "{there} m stand at the dam, not 0.133");
    let grew = volume(&after) / volume(&cells) - 1.0;
    assert!(grew.abs() < 1.0e-3, "the water grew by {:.1} %", grew * 100.0);
}

#[test]
fn a_pool_sloshes_at_its_own_pace() {
    let Some(b) = Bench::open("a slosh") else { return };
    // 2.5 m long and 0.37 m deep: to and fro in 2 L / sqrt(g h) = 2.625 s.
    let mut p = b.pool(grid(100, 8, 0.37, |_, _| 0.0));
    let cells: Vec<[f32; 4]> = (0..100 * 8).map(|i| [0.37 + 0.01 * (std::f32::consts::PI * ((i % 100) as f32 + 0.5) / 100.0).cos(), 0.0, 0.0, 0.0]).collect();
    b.gpu.queue.write_buffer(&p.cells, 0, bytemuck::cast_slice(&cells));
    // Half a turn: what stood high at one end stands high at the other.
    b.run(&mut p, 2.625 / 2.0, &[], plain());
    let after = b.read(&p);
    let ends = [after[4 * 100 + 2][0] - 0.37, after[4 * 100 + 97][0] - 0.37];
    assert!(ends[0] < -0.007 && ends[1] > 0.007, "after half a turn its ends stand at {ends:?} m");
}

#[test]
fn a_blast_from_above_lays_the_bottom_bare_and_the_water_comes_back() {
    let Some(b) = Bench::open("a blast") else { return };
    let mut p = b.pool(grid(120, 120, 0.3, |_, _| 0.0));
    let before = volume(&b.read(&p));
    let blast = Press { x: 1.5, z: 1.5, wide_m: 0.5, head_m: 0.6, foam: 0.0 };
    b.run(&mut p, 2.5, &[blast], plain());
    let held = b.read(&p);
    let middle = held[60 * 120 + 60][0];
    assert!(middle < 0.01, "{middle} m of water stand under the blast");
    let rim = held[60 * 120 + 5][0];
    assert!(rim > 0.33, "{rim} m stand at the side: the water that went has to be somewhere");
    b.run(&mut p, 20.0, &[], Ways { drag: 0.02, ..plain() });
    let after = b.read(&p);
    assert!((after[60 * 120 + 60][0] - 0.3).abs() < 0.05, "it did not come back: {} m", after[60 * 120 + 60][0]);
    assert!((volume(&after) / before - 1.0).abs() < 0.02);
}

#[test]
fn the_grid_is_cut_from_the_outline() {
    // An L: the corner it lacks is wall.
    let p = PoolDef { outline: vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)], bottom_m: 0.05, level_m: 0.4 };
    let g = Grid::of(&p, 0.1);
    assert_eq!((g.nx, g.nz), (24, 24));
    let at = |x: f32, z: f32| g.bottom[((x - g.corner.0) / g.cell_m) as usize + ((z - g.corner.1) / g.cell_m) as usize * g.nx as usize];
    assert_eq!([at(0.5, 0.5), at(1.5, 0.5), at(0.5, 1.5)], [0.05; 3]);
    assert!(at(1.5, 1.5) > 1.0 && at(-0.15, 0.5) > 1.0 && at(2.15, 0.5) > 1.0);
    // A lake of a pool gets wider cells, not more memory.
    let big = PoolDef { outline: vec![(-90.0, -90.0), (90.0, -90.0), (90.0, 90.0), (-90.0, 90.0)], bottom_m: 0.0, level_m: 1.0 };
    let g = Grid::of(&big, 0.02);
    assert!(g.nx * g.nz < 270_000 && g.bottom.len() == (g.nx * g.nz) as usize);
}

#[test]
fn ripples_run_as_deep_water_lets_them() {
    let k = kernel();
    let of = |x: i32, z: i32| {
        let n = x.unsigned_abs() as usize + 7 * z.unsigned_abs() as usize;
        k[n / 4][n % 4]
    };
    // What the sum makes of a wave this many cells long, over what it should: the square of its speed.
    let pull = |cells: f32| {
        let along = std::f32::consts::TAU / cells;
        let mut sum = 0.0;
        for z in -6..=6 {
            for x in -6..=6 {
                sum += of(x, z) * (along * x as f32).cos();
            }
        }
        (sum / along).sqrt()
    };
    for cells in [3.0, 4.0, 6.0, 8.0] {
        assert!((0.85..1.12).contains(&pull(cells)), "a wave of {cells} cells runs at {:.2} of its speed", pull(cells));
    }
    let level: f32 = (-6..=6).flat_map(|z| (-6..=6).map(move |x| of(x, z))).sum();
    assert!(level.abs() < 1.0e-5, "still water is pulled at by {level}");
}
