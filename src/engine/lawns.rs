//! THE GRASS AND THE FLOWERS ROUND THE EYE (2026-12-24; docs/design/home-grid.md section 13.7). What grows on
//! which ground is data/ship/lawns.ron, and its blades and flowers as meshes crates/humanity-ship/src/lawns.rs.
//!
//! WHERE IT GROWS: on every ground a garden's plan lays in a look that a lawn has a row for, in every plot and
//! shared place that stands (`plot_gardens::work_out` tells them, `lay` takes them).
//!
//! HOW IT IS DRAWN. A ground is cut into cells of about `PATCH_M`, and each cell near the eye is one copy of a
//! patch of blades (renderer/copies.rs), turned one of four ways and stretched to fill it, so that a lawn ends
//! where its ground does. Which patch, and how tall and how light, is dealt by the cell's own place on the ship,
//! so it is the same whenever and from wherever anyone looks, and nothing is kept for it. Each distance has its
//! own patches (`Lawn::blades`), one dissolving into the next as the gardens' plants do (`levels_in`) and the last
//! into the ground itself, whose pattern (`Pattern::Lawn`) has the same colours: a patch takes the ground's colour
//! at its middle (`Ground::at`, the shader's own sum). A cell's flowers are dealt the same way, each its own
//! copy. What is outside the view, and every lawn while you are under the floor, is left out.
//!
//! THE BUDGET, stated before it was built (2026-12-24) and not measured yet, at the 2.3 ns a triangle that the
//! planet's grass was measured at (docs/design/frame-cost-arc.md): in the middle of a lawn that goes on past the reach all round, 430,000
//! triangles in view at most, 1 ms a frame; its patches and flowers at most 8,000 places of 48 bytes a frame,
//! chosen in under 0.3 ms of processor time; 3 MB of meshes. Nothing of it is simulated, saved or sent.
//! {"lawns":"0"} (ipc.rs) leaves it out, to measure it, and so do Grass density or Grass detail at 0.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::lawns::{Lawns, PATCH_M, VARIANTS};
use humanity_ship::ship_looks::{Look, ShipLooks};

use crate::engine::plot_gardens::levels_in;
use crate::engine::state::EngineState;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::lattice_noise::{lattice_hash, value_noise};
use crate::renderer::mesh::Mesh;
use crate::renderer::Renderer;

/// The material type of blades of grass (23, `frame_sky_body`'s), and what in its fourth number says they stand in
/// patches (`is_lawn`, 00-bindings-vertex.wgsl).
const BLADES: (f32, f32) = (23.0, 1.0);
/// How far a patch stands over its ground, so that the dark between its blades is not in the ground, metres.
const LIFT_M: f32 = 0.004;
/// How many cells are looked at together, whether they are in view.
const TOGETHER: usize = 4;
/// How much lighter a blade is made than the ground's colour, since its foot is darker (`LAWN_FOOT` in the shader) and
/// its tint a share of the lightest (`Lawn::patch`): worked out so that a lawn is about as light near as far.
const LIGHTER: f32 = 1.8;
/// The most flowers of a kind in one cell.
const MOST_FLOWERS: usize = 16;

/// A ground's two colours, linear, and how its patches lie: a look's, as its shader reads them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ground {
    first: Vec3,
    second: Vec3,
    size_m: f32,
    variation: f32,
}

impl Ground {
    fn of(look: &Look) -> Self {
        let lin = |c: (u8, u8, u8)| Vec3::from([c.0, c.1, c.2].map(humanity_core::run_materials::srgb_to_linear));
        Ground { first: lin(look.colour), second: lin(look.second.unwrap_or(look.colour)), size_m: look.size_m.0.max(0.01) as f32, variation: look.variation }
    }

    /// Its colour round (`x`, `z`), ship metres: `ship_look`'s sum for Mottle and Lawn (90-fragment-main.wgsl), its
    /// patches a metre wide and wider.
    fn at(&self, x: f32, z: f32) -> Vec3 {
        let (mut n, mut amp, mut wide) = (0.0, 0.5, self.size_m);
        for _ in 0..5 {
            if wide < 1.0 {
                break;
            }
            // The shader wraps the pattern at the texture coordinates' 3,000 m (`ship_noise`).
            let wrap = |v: f32| v.rem_euclid(humanity_ship::ship_gen::shell::UV_WRAP_M as f32) / wide;
            n += (value_noise(wrap(x), wrap(z)) - 0.5) * amp;
            amp *= 0.5;
            wide *= 0.5;
        }
        self.first.lerp(self.second, (0.3 + n * 1.6 * (0.5 + self.variation)).clamp(0.0, 1.0))
    }
}

/// A ground something grows on: which row of the file, and from where to where, ship metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Area {
    lawn: usize,
    lo: Vec3,
    hi: Vec3,
    ground: Ground,
}

/// The file and the grounds it grows on, worked out on any thread (`plot_gardens::work_out`).
pub(crate) struct Lay {
    lawns: Lawns,
    areas: Vec<Area>,
}

/// What grows on `ground`, each look's quads as they are drawn (`plot_gardens::ground_meshes`: four corners an area,
/// its low one first and its high one third). None, and the log says why, when the file or the looks do not read.
pub(crate) fn growing(ground: &BTreeMap<String, (Vec<Vertex>, Vec<u32>)>, looks: Option<&ShipLooks>, data_dir: &Path) -> Option<Lay> {
    let lawns = Lawns::load(data_dir).map_err(|e| log::warn!("lawns: nothing grows: {e}")).ok()?;
    let looks = looks?;
    let areas = ground.iter().filter_map(|(look, (quads, _))| Some((lawns.on(look)?, Ground::of(looks.of(look)), quads)));
    let areas = areas.flat_map(|(lawn, ground, quads)| quads.chunks_exact(4).map(move |q| Area { lawn, lo: q[0].position.into(), hi: q[2].position.into(), ground })).collect();
    Some(Lay { lawns, areas })
}

/// Take what `growing` told in place of what grew before.
pub(crate) fn lay(what: Option<Lay>) {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.lay = what;
        g.count += 1;
    });
}

/// One mesh: a patch of a lawn's row of blades, or a flower at one of the two distances. In this order the nearer
/// of a kind are drawn before the farther.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Patch { lawn: usize, row: usize, variant: u32 },
    Flower { flower: usize, row: usize },
}

/// What is kept from frame to frame.
/// reuse: site: the patches' and flowers' meshes: made again when what grows is laid again (which an edit of its
/// file or of a garden does) or the grass settings change, and every frame with the switch off.
#[derive(Default)]
struct Grown {
    lay: Option<Lay>,
    /// How often it was laid.
    count: u64,
    /// The count and the share of the blades the meshes were made at.
    made_at: Option<(u64, u32)>,
    meshes: BTreeMap<Part, usize>,
    /// The slots of the meshes put out of use, taken again before new ones are asked for.
    spare: Vec<usize>,
    material: Option<usize>,
    share: f32,
    off: bool,
    /// How many places, triangles and draws the last frame had.
    last: (usize, usize, usize),
}

thread_local! {
    static GROWN: RefCell<Grown> = RefCell::new(Grown::default());
}

/// Leave the grass and the flowers out, or draw them again (the `lawns` pin). Says what the last frame drew.
pub(crate) fn set_off(off: bool) -> String {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.off = off;
        let (places, triangles, draws) = g.last;
        format!("the last frame had {places} patches and flowers, {triangles} triangles in {draws} draws")
    })
}

/// Make the meshes that are still wanted: one a frame, so that a new garden never holds a frame up.
pub(crate) fn prepare(state: &mut EngineState) {
    let set = &state.gui_state.prefs.settings;
    let share = (set.grass_density * set.grass_detail).clamp(0.0, 1.0);
    GROWN.with(|g| g.borrow_mut().make(&mut gpu!(state).renderer, share));
}

/// This frame's grass and flowers into the copies `placed` and `draws` (`plot_copies::place`): the `eye` and whether
/// a sphere is in view, in render space, and how what stands where on the ring is put there
/// (`HomeFrame::standing_at`).
pub(crate) fn place(eye: Vec3, stands: Stands, in_view: &dyn Fn(Vec3, f32) -> bool, renderer: &Renderer, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.last = (0, 0, 0);
        let Some(material) = g.material else { return };
        for (part, group) in g.groups(eye, stands, in_view) {
            // One still to be made is not there yet (`make`).
            let Some(&mesh) = g.meshes.get(&part) else { continue };
            let first = placed.len() as u32;
            placed.extend_from_slice(&group);
            draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through: false });
            let each = renderer.meshes.get(mesh).map_or(0, |m| m.index_count as usize / 3);
            g.last = (g.last.0 + group.len(), g.last.1 + each * group.len(), g.last.2 + 1);
        }
    });
}

/// The turn and the step to render space of what stands at `z` in ship metres (`stones::Stands`).
type Stands<'a> = &'a dyn Fn(f32) -> (Quat, Vec3);

impl Lay {
    /// Every mesh that what grows here is drawn with.
    fn parts(&self) -> Vec<Part> {
        let used: std::collections::BTreeSet<usize> = self.areas.iter().map(|a| a.lawn).collect();
        let mut out = std::collections::BTreeSet::new();
        for lawn in used {
            let of = &self.lawns.lawns[lawn];
            out.extend((0..of.blades.len()).flat_map(|row| (0..VARIANTS).map(move |variant| Part::Patch { lawn, row, variant })));
            out.extend(of.flowers.iter().filter_map(|g| self.lawns.flower(&g.flower)).flat_map(|flower| [0, 1].map(|row| Part::Flower { flower, row })));
        }
        out.into_iter().collect()
    }

    fn mesh(&self, part: Part, share: f32) -> (Vec<Vertex>, Vec<u32>) {
        match part {
            Part::Patch { lawn, row, variant } => self.lawns.lawns[lawn].patch(row, variant, share),
            Part::Flower { flower, row } => self.lawns.flowers[flower].mesh(row),
        }
    }
}

impl Grown {
    fn make(&mut self, renderer: &mut Renderer, share: f32) {
        self.share = share;
        let Some(lay) = self.lay.take() else { return };
        if !self.off && share > 0.0 {
            let (now, reuse) = (Some((self.count, share.to_bits())), humanity_core::reuse::enabled());
            if self.made_at != now || !reuse {
                self.spare.extend(std::mem::take(&mut self.meshes).into_values());
                self.made_at = now;
            }
            // With reuse off all of it is made in the frame that draws it.
            let wanted = lay.parts().into_iter().filter(|p| !self.meshes.contains_key(p)).take(if reuse { 1 } else { usize::MAX });
            for part in wanted.collect::<Vec<_>>() {
                let (vs, is) = lay.mesh(part, share);
                let mesh = Mesh::from_vertices(&renderer.device, &vs, &is);
                let slot = match self.spare.pop() {
                    Some(slot) => {
                        renderer.replace_mesh(slot, mesh);
                        slot
                    }
                    None => renderer.add_mesh(mesh),
                };
                self.meshes.insert(part, slot);
            }
            if self.material.is_none() {
                self.material = Some(renderer.add_material_full([1.0; 4], 0.0, 0.92, BLADES.0, BLADES.1));
            }
        }
        self.lay = Some(lay);
    }

    /// What to draw for an eye at `from` in render space, by what draws it.
    fn groups(&self, from: Vec3, stands: Stands, in_view: &dyn Fn(Vec3, f32) -> bool) -> BTreeMap<Part, Vec<CopyInstance>> {
        let mut out: BTreeMap<Part, Vec<CopyInstance>> = BTreeMap::new();
        let Some(lay) = self.lay.as_ref().filter(|_| !self.off && self.share > 0.0) else { return out };
        for area in &lay.areas {
            let of = &lay.lawns.lawns[area.lawn];
            let reaches: Vec<(usize, f32)> = of.blades.iter().enumerate().map(|(row, b)| (row, b.to_m)).collect();
            let blooms: Vec<Bloom> = of.flowers.iter().enumerate().filter_map(|(n, g)| Some(Bloom { n: n as i32, flower: lay.lawns.flower(&g.flower)?, grows: g })).collect();
            let reach = of.reach_m().max(if blooms.is_empty() { 0.0 } else { lay.lawns.flowers_to_m.1 });
            // The eye as if the floor's plate at the ground's middle went on flat to it, near enough to tell which
            // rows can be reached.
            let eye_at = |z: f32| {
                let (turn, off) = stands(z);
                (turn, off, turn.inverse() * (from - off))
            };
            let (_, _, eye) = eye_at((area.lo.z + area.hi.z) * 0.5);
            let (nx, wide) = cells(area.lo.x, area.hi.x);
            let (nz, deep) = cells(area.lo.z, area.hi.z);
            for iz in between(eye.z - area.lo.z, reach + 1.0, deep, nz) {
                let z = area.lo.z + deep * (iz as f32 + 0.5);
                let (turn, off, eye) = eye_at(z);
                let gone = reach * reach - (z - eye.z) * (z - eye.z);
                // Under the floor nothing of it is seen.
                if gone <= 0.0 || eye.y < area.lo.y - 0.5 {
                    continue;
                }
                let along = between(eye.x - area.lo.x, gone.sqrt(), wide, nx);
                for some in along.clone().step_by(TOGETHER) {
                    let some = some..(some + TOGETHER).min(along.end);
                    let x = area.lo.x + wide * (some.start + some.end) as f32 * 0.5;
                    let around = Vec3::new(wide * some.len() as f32, of.tall_m(), deep).length() * 0.5 + 0.35;
                    if !in_view(turn * Vec3::new(x, area.hi.y + of.tall_m() * 0.5, z) + off, around) {
                        continue;
                    }
                    for ix in some {
                        let cell = Cell { at: Vec3::new(area.lo.x + wide * (ix as f32 + 0.5), area.hi.y + LIFT_M, z), size: (wide, deep) };
                        let away = (cell.at - eye).length();
                        let mut put = |part: Part, copy: Copied, fade: f32| {
                            out.entry(part).or_default().push(CopyInstance::new(turn * copy.at + off, turn * copy.turn, copy.tint.to_array(), fade).stretched(copy.stretch));
                        };
                        let levels = levels_in(away, &reaches);
                        if levels.iter().any(Option::is_some) {
                            let (variant, copy) = cell.patch(area, of.tall_m());
                            for (row, fade) in levels.into_iter().flatten() {
                                put(Part::Patch { lawn: area.lawn, row, variant }, copy, fade);
                            }
                        }
                        let (petals_m, dots_m) = lay.lawns.flowers_to_m;
                        let levels = levels_in(away, &[(0, petals_m), (1, dots_m)]);
                        if levels.iter().any(Option::is_some) {
                            for b in &blooms {
                                for copy in cell.flowers(area, b, lay.lawns.flowers[b.flower].tall_cm) {
                                    for (row, fade) in levels.into_iter().flatten() {
                                        put(Part::Flower { flower: b.flower, row }, copy, fade);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    }
}

/// How many cells a ground from `lo` to `hi` is cut into one way, and how wide each is.
fn cells(lo: f32, hi: f32) -> (usize, f32) {
    let n = ((hi - lo) / PATCH_M).round().max(1.0);
    (n as usize, (hi - lo) / n)
}

/// Which of `n` cells `wide` each lie within `reach` of `at`, counted from the first one's edge.
fn between(at: f32, reach: f32, wide: f32, n: usize) -> std::ops::Range<usize> {
    let to = |v: f32| (v.max(0.0) as usize).min(n);
    to((at - reach) / wide)..to(((at + reach) / wide).ceil())
}

/// A flower of a lawn's, and which of them it is.
struct Bloom<'a> {
    n: i32,
    flower: usize,
    grows: &'a humanity_ship::lawns::Growing,
}

/// One copy, in ship metres.
#[derive(Clone, Copy)]
struct Copied {
    at: Vec3,
    turn: Quat,
    stretch: Vec3,
    tint: Vec3,
}

/// One cell of a ground: its middle, and how wide it is each way, ship metres.
struct Cell {
    at: Vec3,
    size: (f32, f32),
}

impl Cell {
    /// Its own dice, by its place on the ship: the `n`th number, 0 to 1.
    fn dice(&self, n: i32) -> f32 {
        let (x, z) = ((self.at.x * 4.0).floor() as i32, (self.at.z * 4.0).floor() as i32);
        lattice_hash(x.wrapping_add(n.wrapping_mul(7919)), z.wrapping_add(n.wrapping_mul(104_729)))
    }

    /// Which patch of blades fills it, and how.
    fn patch(&self, area: &Area, tall_m: f32) -> (u32, Copied) {
        let quarters = (self.dice(0) * 4.0) as i32;
        let (wide, deep) = (self.size.0 / PATCH_M, self.size.1 / PATCH_M);
        // Taller here and shorter there, in waves of two metres and a half.
        let tall = tall_m * (0.72 + 0.4 * value_noise(self.at.x / 2.5 + 311.0, self.at.z / 2.5 + 97.0));
        let stretch = if quarters % 2 == 0 { Vec3::new(wide, tall, deep) } else { Vec3::new(deep, tall, wide) };
        let tint = area.ground.at(self.at.x, self.at.z) * (LIGHTER * (0.94 + 0.12 * self.dice(1)));
        let turn = Quat::from_rotation_y(quarters as f32 * std::f32::consts::FRAC_PI_2);
        (((self.dice(2) * VARIANTS as f32) as u32).min(VARIANTS - 1), Copied { at: self.at, turn, stretch, tint })
    }

    /// The flowers of one kind that stand in it, `tall_cm` from the shortest to the tallest.
    fn flowers(&self, area: &Area, b: &Bloom, tall_cm: (f32, f32)) -> Vec<Copied> {
        let (g, own) = (b.grows, b.n * 80);
        // Where its drifts are: none on half of the ground, and as much more on the rest. Its own place in the noise.
        let lies = value_noise(self.at.x / g.drift_m + b.n as f32 * 37.3 + 13.7, self.at.z / g.drift_m + b.n as f32 * 91.7 + 5.1);
        let drift = ((lies - 0.42) * 8.0).clamp(0.0, 4.5);
        let edge = (self.at.x - area.lo.x).min(area.hi.x - self.at.x).min(self.at.z - area.lo.z).min(area.hi.z - self.at.z);
        let more = if edge < 1.0 { g.at_edge * drift.clamp(0.3, 2.0) } else { 0.0 };
        let count = (g.per_m2 * drift + more) * self.size.0 * self.size.1;
        let count = ((count + self.dice(own + 3)) as usize).min(MOST_FLOWERS);
        (0..count as i32)
            .map(|k| {
                let dice = |n: i32| self.dice(own + 4 + k * 5 + n);
                let at = self.at + Vec3::new((dice(0) - 0.5) * self.size.0, 0.0, (dice(1) - 0.5) * self.size.1);
                let tall = (tall_cm.0 + (tall_cm.1 - tall_cm.0) * dice(2)) * 0.01;
                let turn = Quat::from_rotation_y(dice(3) * std::f32::consts::TAU) * Quat::from_rotation_x((dice(4) - 0.5) * 0.6);
                Copied { at, turn, stretch: Vec3::new(1.0, tall, 1.0), tint: Vec3::splat(0.86 + 0.14 * dice(2)) }
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "lawns_tests.rs"]
mod tests;
