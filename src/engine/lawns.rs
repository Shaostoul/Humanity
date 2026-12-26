//! THE GRASS AND THE FLOWERS ROUND THE EYE (2026-12-24; docs/design/home-grid.md section 13.7). What grows on
//! which ground is data/ship/lawns.ron, and its blades and flowers as meshes crates/humanity-ship/src/lawns.rs.
//!
//! WHERE IT GROWS: on every ground a garden's plan lays in a look that a lawn has a row for, in every plot and
//! shared place that stands (`plot_gardens::work_out` tells them, `lay` takes them).
//!
//! THE EARTH'S GRASS, ABOARD (2026-12-25; the operator, of these lawns: "The Earth has grass"). How far the blades go,
//! how thick they stand, how finely each is made and how many a frame may have are the planet's four settings
//! (`Grass`), read as the planet's grass reads them. A meadow is the planet's meadow: as high, as much leaf to a square
//! metre, as dry (data/ship/lawns.ron), and its clumps, its thin places and its high and low stands lie where the
//! planet's own fields put them (humanity-terrain's grass_fields.rs, on the ship's metres). A mown lawn is the same
//! grass cut short. What is the lawns' own is the patches, and what they need: a tuft of the planet's is one place of
//! ninety triangles whatever its height, and a lawn cut to 6 cm would want eight hundred tufts to a square metre.
//!
//! HOW IT IS DRAWN. A ground is cut into cells of about a patch's side, a cut for each distance (`Blades::patch_m`), and
//! each cell near the eye is one copy of a patch of blades (renderer/copies.rs), turned one of four ways and stretched
//! to fill it, so that a lawn ends where its ground does. Which patch, and how tall and how light, is dealt by the
//! cell's own place on the ship, so it is the same whenever and from wherever anyone looks, and nothing is kept for
//! it. Each distance has its own patches (`Lawn::blades`), one giving way to the next as the gardens' plants do
//! (`levels_in`) and the last to the ground itself, whose pattern (`Pattern::Lawn`) has the same colours: a patch
//! takes the ground's colour at its middle (`Ground::at`, the shader's own sum). Its blades go down one by one
//! (`lawn_stands`, 00-bindings-vertex.wgsl), not pixel by pixel as a plant does, because a card can leave out hidden
//! blades before they are lit only while nothing drops a pixel. Flowers are dealt the same way, by
//! cells of half a metre, each its own copy, and each changes and goes at a distance of its own. What is outside the view, and every lawn while you are under the floor,
//! is left out.
//!
//! THE BUDGET, stated before it was built (2026-12-25), at the 2.3 ns a triangle that the
//! planet's grass was measured at (docs/design/frame-cost-arc.md), in the middle of a lawn that goes on past the reach
//! all round: with the settings as shipped, 480,000 triangles in view at most, 1.1 ms a frame; at Ultra (80 m) 870,000,
//! 2 ms; with three times the ground cover besides, the most the settings allow at that distance, 2,600,000, 6 ms. (330,000,
//! 640,000 and 1,750,000 until the mown lawn's blades were made closer and thinner that afternoon.)
//! Its patches and flowers at most 8,000 places of 48 bytes a frame, chosen in under 0.3 ms of processor time; 10 MB of
//! meshes at the most. Nothing of it is simulated, saved or sent. {"lawns":"0"} (ipc.rs) leaves it out, to measure it,
//! and so do Grass: ground cover or Grass: blade detail at 0.
//!
//! MEASURED the same day at Ultra's grass on an RTX 4070 at 2560 by 1387, in the Commons' meadow at noon: 10.2 ms at first,
//! far more than its triangles, because its tall blades, one before another, were each lit before the next was drawn over
//! them. 3.2 ms with a fragment entry of their own (`fs_grass`) and every blade drawn for its depth before the first is lit
//! (renderer/copies.rs), and the same picture. What is left is their light: with their colour alone the grass costs next to
//! nothing. Drawing each patch from the nearest on as well saved nothing more, so it is not done. A mown lawn of 68 m took
//! 2.0 ms before either, and has not been measured since.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::gardens::FADE_SHARE;
use humanity_ship::lawns::{Lawn, Lawns, Making, EVEN, FULL, PATCH_M, VARIANTS};
use humanity_ship::ship_looks::{Look, ShipLooks};
use humanity_terrain::grass::{
    grass_clump_gain, grass_detail_for, grass_height_field, grass_layer_on, GRASS_BLADES_PER_TILLER, GRASS_COVER_MAX, GRASS_COVER_MIN, GRASS_FIELD_RAD,
    GRASS_FILLER_HEIGHT_HI, GRASS_FILLER_HEIGHT_LO, GRASS_MID_M, GRASS_SEGMENTS_MAX,
};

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
/// How many meshes are made in a frame while some are still to be made, so that a new garden never holds one up: a
/// lawn's are all there after about thirty.
const A_FRAME: usize = 3;
/// How many cells are looked at together, whether they are in view, before each of those is.
const TOGETHER: usize = 4;
/// The most flowers of a kind in one cell.
const MOST_FLOWERS: usize = 16;
/// The highest the planet's stands are, as its height field says (`grass_height_field`: 0.85 to 1.15).
const HIGHEST: f32 = 1.15;

/// What Settings > Graphics say of the grass: the same four for the planet's and the ship's.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grass {
    /// Grass: draw distance, metres.
    far_m: f32,
    /// Grass: ground cover; 1 is a real lawn or meadow.
    cover: f32,
    /// Grass: blade detail.
    detail: f32,
    /// Grass: tuft cap.
    tufts: f32,
}

impl Grass {
    fn of(set: &crate::gui::SettingsState) -> Self {
        let far_m = set.grass_far_m.clamp(GRASS_MID_M + 1.0, crate::config::GRASS_FAR_MAX_M);
        let tufts = set.grass_harvest_cap.clamp(1000.0, crate::config::GRASS_HARVEST_CAP_MAX);
        Grass { far_m, cover: set.grass_density, detail: set.grass_detail, tufts }
    }

    /// Whether any is drawn: at 0 cover or 0 detail there is none, as on the planet.
    fn on(&self) -> bool {
        grass_layer_on(self.cover, self.detail)
    }

    /// How its blades are made. With less detail there are fewer and each is as much wider, so that the ground is as
    /// green, and the coarsest do not bend: the planet's own ladder (`grass_detail_for`).
    fn making(&self) -> Making {
        let detail = grass_detail_for(self.detail);
        let share = detail.blades as f32 / GRASS_BLADES_PER_TILLER as f32;
        Making { blades: self.cover.clamp(GRASS_COVER_MIN, GRASS_COVER_MAX) * share, wide: 1.0 / share, bent: detail.segments >= GRASS_SEGMENTS_MAX }
    }

    /// The most blades a frame may have: as many as its cap's tufts.
    fn most_blades(&self) -> usize {
        self.tufts as usize * grass_detail_for(self.detail).blades
    }
}

/// Ship metres as the planet's fields count the ground, radians (`GRASS_FIELD_RAD` is 8 m of it).
fn field(at: f32) -> f64 {
    f64::from(at) * GRASS_FIELD_RAD / 8.0
}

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
    Patch { lawn: usize, row: usize, full: usize, variant: u32 },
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
    /// The count when the meshes were made.
    made_at: u64,
    /// Each mesh's slot, and how its blades were made. One made for other settings is drawn until its new one is.
    meshes: BTreeMap<Part, (usize, Making)>,
    /// The slots of the meshes put out of use, taken again before new ones are asked for.
    spare: Vec<usize>,
    material: Option<usize>,
    /// What the settings say; None before the first frame.
    grass: Option<Grass>,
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

/// Make the meshes that are still wanted, a few a frame (`A_FRAME`).
pub(crate) fn prepare(state: &mut EngineState) {
    let grass = Grass::of(&state.gui_state.prefs.settings);
    GROWN.with(|g| g.borrow_mut().make(&mut gpu!(state).renderer, grass));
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
            let Some(&(mesh, _)) = g.meshes.get(&part) else { continue };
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
            for row in 0..of.blades.len() {
                out.extend(of.fulls(row).flat_map(|full| (0..VARIANTS).map(move |variant| Part::Patch { lawn, row, full, variant })));
            }
            out.extend(of.flowers.iter().filter_map(|g| self.lawns.flower(&g.flower)).flat_map(|flower| [0, 1].map(|row| Part::Flower { flower, row })));
        }
        out.into_iter().collect()
    }

    fn mesh(&self, part: Part, how: &Making) -> (Vec<Vertex>, Vec<u32>) {
        match part {
            Part::Patch { lawn, row, full, variant } => self.lawns.lawns[lawn].patch(row, full, variant, how),
            Part::Flower { flower, row } => self.lawns.flowers[flower].mesh(row),
        }
    }
}

impl Grown {
    fn make(&mut self, renderer: &mut Renderer, grass: Grass) {
        self.grass = Some(grass);
        let Some(lay) = self.lay.take() else { return };
        if !self.off && grass.on() {
            let (how, reuse) = (grass.making(), humanity_core::reuse::enabled());
            if self.made_at != self.count || !reuse {
                self.spare.extend(std::mem::take(&mut self.meshes).into_values().map(|(slot, _)| slot));
                self.made_at = self.count;
            }
            // With reuse off all of it is made in the frame that draws it.
            let wanted = lay.parts().into_iter().filter(|p| self.meshes.get(p).map_or(true, |m| m.1 != how)).take(if reuse { A_FRAME } else { usize::MAX });
            for part in wanted.collect::<Vec<_>>() {
                let (mut vs, is) = lay.mesh(part, &how);
                if matches!(part, Part::Patch { .. }) {
                    crate::renderer::leaf_depth::tell_blades(&mut vs);
                }
                let mesh = Mesh::from_vertices(&renderer.device, &vs, &is);
                let slot = match self.meshes.remove(&part).map(|m| m.0).or_else(|| self.spare.pop()) {
                    Some(slot) => {
                        renderer.replace_mesh(slot, mesh);
                        slot
                    }
                    None => renderer.add_mesh(mesh),
                };
                self.meshes.insert(part, (slot, how));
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
        let Some(lay) = self.lay.as_ref().filter(|_| !self.off) else { return out };
        let Some(grass) = self.grass.filter(Grass::on) else { return out };
        for area in &lay.areas {
            let of = &lay.lawns.lawns[area.lawn];
            let reaches = of.reaches(grass.far_m);
            let (petals_m, dots_m) = lay.lawns.flowers_to_m;
            let farthest = reaches.last().map_or(0.0, |r| r.1).max(if of.flowers.is_empty() { 0.0 } else { dots_m });
            let Some(walk) = Walk::on(area, of.tall_m(), from, stands, in_view, farthest) else { continue };
            let mut near = 0.0;
            for &(row, reach) in &reaches {
                // From where the row before it begins to give way.
                walk.over(of.blades[row].patch_m(), (near * (1.0 - FADE_SHARE), reach), &mut |cell, away, put| {
                    if let Some((_, fade)) = levels_in(away, &reaches).into_iter().flatten().find(|(r, _)| *r == row) {
                        let (full, variant, copy) = cell.patch(area, of, row);
                        out.entry(Part::Patch { lawn: area.lawn, row, full, variant }).or_default().push(put(copy, fade));
                    }
                });
                near = reach;
            }
            let blooms: Vec<Bloom> = of.flowers.iter().enumerate().filter_map(|(n, g)| Some(Bloom { n: n as i32, flower: lay.lawns.flower(&g.flower)?, grows: g })).collect();
            if blooms.is_empty() {
                continue;
            }
            walk.over(PATCH_M, (0.0, dots_m), &mut |cell, away, put| {
                for b in &blooms {
                    for (copy, dice) in cell.flowers(area, b, lay.lawns.flowers[b.flower].tall_cm) {
                        // It is a dot, and then gone, somewhere in the closing band of each (`levels_in`).
                        let to = |reach: f32| reach * (1.0 - FADE_SHARE * dice);
                        if away <= to(dots_m) {
                            let row = usize::from(away > to(petals_m));
                            out.entry(Part::Flower { flower: b.flower, row }).or_default().push(put(copy, 0.0));
                        }
                    }
                }
            });
        }
        let how = grass.making();
        keep_to(&mut out, grass.most_blades(), from, &|part| match part {
            Part::Patch { lawn, row, full, .. } => lay.lawns.lawns[lawn].count(row, full, &how),
            Part::Flower { .. } => 0,
        });
        out
    }
}

/// Keep to `most` blades, `blades(part)` of them in each copy of `part`: the nearest to `eye`, to the metre, as the
/// planet's harvest stops at its cap.
fn keep_to(out: &mut BTreeMap<Part, Vec<CopyInstance>>, most: usize, eye: Vec3, blades: &dyn Fn(Part) -> usize) {
    if out.iter().map(|(p, group)| blades(*p) * group.len()).sum::<usize>() <= most {
        return;
    }
    let away = |c: &CopyInstance| (Vec3::new(c.pos_fade[0], c.pos_fade[1], c.pos_fade[2]) - eye).length() as usize;
    let mut by_metre = BTreeMap::<usize, usize>::new();
    for (part, group) in out.iter() {
        for copy in group {
            *by_metre.entry(away(copy)).or_default() += blades(*part);
        }
    }
    let mut sum = 0;
    let past = by_metre.into_iter().find_map(|(metre, n)| {
        sum += n;
        (sum > most).then_some(metre)
    });
    for (_, group) in out.iter_mut().filter(|(p, _)| blades(**p) > 0) {
        group.retain(|c| past.map_or(true, |m| away(c) < m));
    }
    out.retain(|_, group| !group.is_empty());
}

/// Puts one copy, with its fade, where it stands in render space.
type Put<'a> = &'a dyn Fn(Copied, f32) -> CopyInstance;

/// The cells of a ground that are looked at in a frame.
struct Walk<'a> {
    area: &'a Area,
    tall_m: f32,
    /// The eye, in render space.
    from: Vec3,
    /// And in ship metres, as if the floor's plate at the ground's middle went on flat to it: near enough to tell which
    /// rows of cells can be reached.
    eye: Vec3,
    stands: Stands<'a>,
    in_view: &'a dyn Fn(Vec3, f32) -> bool,
}

impl<'a> Walk<'a> {
    /// Over the ground `area`; None when all of it is farther off than `farthest` metres.
    fn on(area: &'a Area, tall_m: f32, from: Vec3, stands: Stands<'a>, in_view: &'a dyn Fn(Vec3, f32) -> bool, farthest: f32) -> Option<Self> {
        let (turn, off) = stands((area.lo.z + area.hi.z) * 0.5);
        let eye = turn.inverse() * (from - off);
        let nearest = Vec3::new(eye.x.clamp(area.lo.x, area.hi.x), eye.y, eye.z.clamp(area.lo.z, area.hi.z));
        ((nearest - eye).length() <= farthest + 1.0).then_some(Walk { area, tall_m, from, eye, stands, in_view })
    }

    /// Each cell in view, about `side` metres wide, whose middle is `reach` from the eye (from how near to how far,
    /// metres), with how far it is and what puts a copy there.
    fn over(&self, side: f32, reach: (f32, f32), each: &mut dyn FnMut(&Cell, f32, Put)) {
        let area = self.area;
        let (nx, wide) = cells(area.lo.x, area.hi.x, side);
        let (nz, deep) = cells(area.lo.z, area.hi.z, side);
        for iz in between(self.eye.z - area.lo.z, reach.1 + 1.0, deep, nz) {
            let z = area.lo.z + deep * (iz as f32 + 0.5);
            // The eye as if the plate here went on flat to it.
            let (turn, off) = (self.stands)(z);
            let eye = turn.inverse() * (self.from - off);
            let gone = reach.1 * reach.1 - (z - eye.z) * (z - eye.z);
            // Under the floor nothing of it is seen.
            if gone <= 0.0 || eye.y < area.lo.y - 0.5 {
                continue;
            }
            let along = between(eye.x - area.lo.x, gone.sqrt(), wide, nx);
            for some in along.clone().step_by(TOGETHER) {
                let some = some..(some + TOGETHER).min(along.end);
                let x = area.lo.x + wide * (some.start + some.end) as f32 * 0.5;
                // Whether `n` cells round `x` can be seen, with what leans out of them.
                let seen = |x: f32, n: usize| {
                    let around = Vec3::new(wide * n as f32, self.tall_m, deep).length() * 0.5 + self.tall_m.max(0.2);
                    (self.in_view)(turn * Vec3::new(x, area.hi.y + self.tall_m * 0.5, z) + off, around)
                };
                if !seen(x, some.len()) {
                    continue;
                }
                for ix in some {
                    let cell = Cell { at: Vec3::new(area.lo.x + wide * (ix as f32 + 0.5), area.hi.y + LIFT_M, z), size: (wide, deep) };
                    let away = (cell.at - eye).length();
                    if away >= reach.0 && away <= reach.1 && seen(cell.at.x, 1) {
                        each(&cell, away, &|copy, fade| CopyInstance::new(turn * copy.at + off, turn * copy.turn, copy.tint.to_array(), fade).stretched(copy.stretch));
                    }
                }
            }
        }
    }
}

/// How many cells about `side` wide a ground from `lo` to `hi` is cut into one way, and how wide each is.
fn cells(lo: f32, hi: f32, side: f32) -> (usize, f32) {
    let n = ((hi - lo) / side).round().max(1.0);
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

    /// Which patch of the row `row` of `of` fills it, how full and which variant, and how it lies.
    fn patch(&self, area: &Area, of: &Lawn, row: usize) -> (usize, u32, Copied) {
        let side = of.blades[row].patch_m();
        let quarters = (self.dice(0) * 4.0) as i32;
        let (wide, deep) = (self.size.0 / side, self.size.1 / side);
        // The planet's clumps, and its stubble in the thin places between them.
        let (lat, lon) = (field(self.at.z), field(self.at.x));
        let thick = 1.0 + of.clumps * (grass_clump_gain(lat, lon) - 1.0);
        let full = of.fulls(row).min_by(|a, b| (FULL[*a] - thick).abs().total_cmp(&(FULL[*b] - thick).abs())).unwrap_or(EVEN);
        let stubble = if full == 0 { (GRASS_FILLER_HEIGHT_LO + GRASS_FILLER_HEIGHT_HI) * 0.5 } else { 1.0 };
        // Its high stands and low ones; a low one is a dry one, by the planet's sum (`grass_senescence`).
        let stand = grass_height_field(lat, lon);
        let tall = of.tall_m() * stand / HIGHEST * stubble;
        let dry = of.dry.map_or(Vec3::ONE, |d| Vec3::ONE.lerp(d.tint.into(), ((1.0 - stand) * 0.8).max(0.0)));
        let stretch = if quarters % 2 == 0 { Vec3::new(wide, tall, deep) } else { Vec3::new(deep, tall, wide) };
        let tint = area.ground.at(self.at.x, self.at.z) * dry * (of.blades[row].light * of.lightest() * (0.94 + 0.12 * self.dice(1)));
        let turn = Quat::from_rotation_y(quarters as f32 * std::f32::consts::FRAC_PI_2);
        (full, ((self.dice(2) * VARIANTS as f32) as u32).min(VARIANTS - 1), Copied { at: self.at, turn, stretch, tint })
    }

    /// The flowers of one kind that stand in it, `tall_cm` from the shortest to the tallest, each with a number of its own from
    /// 0 to 1.
    fn flowers(&self, area: &Area, b: &Bloom, tall_cm: (f32, f32)) -> Vec<(Copied, f32)> {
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
                (Copied { at, turn, stretch: Vec3::new(1.0, tall, 1.0), tint: Vec3::splat(0.86 + 0.14 * dice(2)) }, dice(3))
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "lawns_tests.rs"]
mod tests;
