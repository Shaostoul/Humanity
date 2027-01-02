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
//! blades before they are lit only while nothing drops a pixel. At the edge of its ground a patch is one whose blades
//! lean over no edge (`AT_THE_EDGE`), and a mown lawn's are lighter and darker by the mower's stripes.
//!
//! THE FLOWERS, AND WHAT IS PLANTED IN A BED (`Planted`), are dealt the same way, by cells of their own, each plant a copy of one of
//! three variants of its kind at one of four distances (`Plant`), and each changes and goes at a distance of its own. By day some of
//! the flowers have a butterfly or a bee (small_life.rs), and those at your legs lean away (brushed.rs). Nothing grows where a raised bed stands (`Block`). What is outside the view,
//! and every lawn while you are under the floor, is left out.
//!
//! THE BUDGET, stated before it was built (2026-12-25), at the 2.3 ns a triangle that the
//! planet's grass was measured at (docs/design/frame-cost-arc.md), in the middle of a lawn that goes on past the reach
//! all round: with the settings as shipped, 530,000 triangles in view at most, 1.2 ms a frame; at Ultra (80 m) 900,000,
//! 2.1 ms; with three times the ground cover besides, the most the settings allow at that distance, 2,600,000, 6 ms. (330,000,
//! 640,000 and 1,750,000 until the mown lawn's blades were made closer and thinner that afternoon, and 50,000 fewer until its
//! daisies and clover had real petals and leaves.) A planted border, 800,000 for 8 by 8 m of it: 1.8 ms; a flower bed as large, 740,000:
//! 1.7 ms, a third of them the petals within two steps of you, whose edges are their real ones.
//! Its patches and flowers at most 8,000 places of 48 bytes a frame, chosen in under 0.3 ms of processor time; 22 MB of
//! meshes at the most, 16 of them the plants. Nothing of it is simulated, saved or sent. {"lawns":"0"} (ipc.rs) leaves it out, to measure it,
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
use std::sync::Mutex;

use glam::{Quat, Vec3};
use humanity_core::cores;
use humanity_core::vertex::Vertex;
use humanity_ship::gardens::{Mound, FADE_SHARE};
use humanity_ship::lawns::{Kind, Lawn, Lawns, Making, Planted, Stripes, Visitors, AT_THE_EDGE, EVEN, FULL, PATCH_M, VARIANTS};
use humanity_ship::ship_looks::{Look, ShipLooks};
use humanity_terrain::grass::{
    grass_clump_gain, grass_detail_for, grass_height_field, grass_layer_on, GRASS_BLADES_PER_TILLER, GRASS_COVER_MAX, GRASS_COVER_MIN, GRASS_FIELD_RAD,
    GRASS_FILLER_HEIGHT_HI, GRASS_FILLER_HEIGHT_LO, GRASS_MID_M, GRASS_SEGMENTS_MAX,
};
use humanity_terrain::crop_mesh::{build_crop, CropLook, Detail, Growing, OPEN_GROUND};
use humanity_terrain::plant_mesh::{PlantMeshBuilder, PlantVisualRegistry, PLANT_RIGID_FLAG};

use crate::engine::brushed::Brushed;
use crate::engine::petals::{self, Blossom};
use crate::engine::plot_gardens::levels_in;
use crate::engine::small_life::{self, Visit};
use crate::engine::state::EngineState;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::lattice_noise::{lattice_hash, value_noise};
use crate::renderer::leaf_depth;
use crate::renderer::leaves::{Inside, Leaves};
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

/// How wide the planet's high stands and low ones are, metres (`grass_height_field`), and how dry a lawn is on the whole, where a patch is too
/// wide to be as dry as its own stand.
const STANDS_M: f32 = 9.6;
const DRY: f32 = 0.02;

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

    /// Its colour round (`x`, `z`), ship metres, for a patch of blades `over` metres wide: `ship_look`'s sum for Mottle and Lawn
    /// (90-fragment-main.wgsl), its patches a metre wide and wider, as far as such a patch may have a colour of its own (`told`).
    fn at(&self, x: f32, z: f32, over: f32) -> Vec3 {
        let (mut n, mut amp, mut wide) = (0.0, 0.5, self.size_m);
        for _ in 0..5 {
            if wide < 1.0 {
                break;
            }
            // The shader wraps the pattern at the texture coordinates' 3,000 m (`ship_noise`).
            let wrap = |v: f32| v.rem_euclid(humanity_ship::ship_gen::shell::UV_WRAP_M as f32) / wide;
            n += (value_noise(wrap(x), wrap(z)) - 0.5) * amp * told(wide, over);
            amp *= 0.5;
            wide *= 0.5;
        }
        self.first.lerp(self.second, (0.3 + n * 1.6 * (0.5 + self.variation)).clamp(0.0, 1.0))
    }
}

/// How much a patch of blades `over` metres wide shows of what changes from place to place in `wide` metres, 0 to 1. A patch has one
/// colour: to a metre wide nobody sees that, and of four metres each was a square of its own green (BUG-NEW-30). So the wider it is, the larger
/// a thing has to be to show in it: nothing under three patches, all of it from twelve on.
fn told(wide: f32, over: f32) -> f32 {
    let wider = (over - 1.0).clamp(0.0, 1.0);
    1.0 - wider * (1.0 - ((wide / over - 3.0) / 9.0).clamp(0.0, 1.0))
}

/// From how high over a lawn its rows are made alike in light, and from where wholly, metres (`evened`): over a person's own
/// eyes, and on a roof.
const OVER_IT_M: (f32, f32) = (2.5, 9.0);

/// What makes a patch as light from above as the ground itself is, whatever its row (BUG-NEW-31): 1 for somebody standing on the
/// lawn, for whom the rows' own light is made. `drawn` are the rows that share its place, each with its fade (`levels_in`), `tall_m`
/// how high it stands there, the eye `high_m` over it and `away` from it.
fn evened(of: &Lawn, drawn: &[Option<(usize, f32)>; 2], tall_m: f32, (high_m, away): (f32, f32), how: &Making) -> f32 {
    let t = ((high_m - OVER_IT_M.0) / (OVER_IT_M.1 - OVER_IT_M.0)).clamp(0.0, 1.0);
    if t <= 0.0 {
        return 1.0;
    }
    // What is there of each while one gives way to the other, and the ground's own where nothing follows.
    let (mut light, mut there) = (0.0, 0.0);
    for &(row, fade) in drawn.iter().flatten() {
        let share = if fade > 0.0 { fade } else { 1.0 + fade };
        light += share * of.from_above(row, tall_m, high_m / away.max(0.1), how);
        there += share;
    }
    light += (1.0_f32 - there).max(0.0);
    1.0 + t * t * (3.0 - 2.0 * t) * (1.0 / light.max(0.3) - 1.0)
}

/// What the next row's patches are to one that will give way to them: how wide they are, and how soon, 0 to 1: from 0.6 of the
/// way to where they begin. Until then it has gone over to showing what they can show, so that nothing ends at a line.
type Soon = Option<(f32, f32)>;

fn soon(reaches: &[(usize, f32)], nth: usize, away: f32, of: &Lawn) -> Soon {
    let (reach, &(next, _)) = (reaches[nth].1, reaches.get(nth + 1)?);
    Some((of.blades[next].patch_m(), ((away / reach - 0.6) / (1.0 - FADE_SHARE - 0.6)).clamp(0.0, 1.0)))
}

/// A ground something grows on: which row of the file, and from where to where, ship metres.
#[derive(Debug, Clone, PartialEq)]
struct Area {
    lawn: usize,
    lo: Vec3,
    hi: Vec3,
    ground: Ground,
    /// The way from its front edge to its back, where it is planted: one of the four ways along the axes.
    back: Vec3,
    /// Where the same lawn goes on past its low x, low z, high x and high z side: from where to where along that side, in
    /// ship metres. A floor laid round a bed is several areas and one lawn, and shows no edge where two of them meet.
    goes_on: [Vec<(f32, f32)>; 4],
    /// A round bed's middle, and how it is heaped: then `lo` and `hi` are the corners of the square round it.
    heap: Option<(Vec3, Mound)>,
}

/// A round bed heaped on a lawn (`humanity_ship::gardens::Mound`), as `plot_gardens::ground_meshes` tells of it: its look, and where its
/// middle lies on the ground, ship metres.
pub(crate) struct Heap {
    pub look: String,
    pub at: Vec3,
    pub mound: Mound,
}

impl Area {
    /// The ground of `quad`, a face `plot_gardens::lay_face` laid: its first two corners are its front edge.
    fn of(lawn: usize, ground: Ground, quad: &[Vertex]) -> Self {
        let at = |n: usize| Vec3::from(quad[n].position);
        Area { lawn, lo: at(0).min(at(2)), hi: at(0).max(at(2)), ground, back: (at(3) - at(0)).normalize_or(Vec3::Z), goes_on: Default::default(), heap: None }
    }

    /// The ground of a round bed.
    fn heaped(lawn: usize, ground: Ground, heap: &Heap) -> Self {
        let round = Vec3::new(heap.mound.r, 0.0, heap.mound.r);
        Area { lawn, lo: heap.at - round, hi: heap.at + round, ground, back: Vec3::Z, goes_on: Default::default(), heap: Some((heap.at, heap.mound)) }
    }

    /// How high over it its soil stands at `at`, None beside a round bed.
    fn rise(&self, at: Vec3) -> Option<f32> {
        self.heap.map_or(Some(0.0), |(middle, mound)| {
            let off = Vec3::new(at.x - middle.x, 0.0, at.z - middle.z).length();
            (off <= mound.r).then(|| mound.height(off).max(0.0))
        })
    }

    /// `at`, moved so that a plant there, which reaches `reach` metres to its sides, hangs no farther than `over` beyond an edge of the bed
    /// that lies open, and how far that was. At its back, where a wall, a fence or a hedge stands, it keeps off by all it reaches: those
    /// nearer than a third more than that close up into the farther quarter, so that no line of them runs along the wall and the rest of the bed
    /// stays as it was. Until 2026-12-27 their
    /// flowers came out on its other side. Where more of the same bed lies behind, it may lean over into it.
    fn held_in(&self, at: Vec3, reach: f32, over: f32) -> (Vec3, f32) {
        /// Half of a garden wall, metres: a bed runs to the middle of it.
        const HALF_A_WALL_M: f32 = 0.03;
        let by = (reach - over).max(0.0);
        if let Some((middle, mound)) = self.heap {
            let off = Vec3::new(at.x - middle.x, 0.0, at.z - middle.z);
            let to = at - off * (1.0 - ((mound.r - by).max(0.0) / off.length().max(1.0e-3)).min(1.0));
            return (to, to.distance(at));
        }
        let mut away = self.to_edges(at);
        // In a narrow bed as far as its middle.
        let half = (self.hi - self.lo) * 0.5;
        let half = |side: usize| if side % 2 == 0 { half.x } else { half.z };
        let back = [Vec3::NEG_X, Vec3::NEG_Z, Vec3::X, Vec3::Z].iter().position(|way| way.dot(self.back) > 0.5);
        let off_the_wall = back.map_or(0.0, |side| {
            let behind = std::mem::replace(&mut away[side], f32::INFINITY);
            ((reach + HALF_A_WALL_M).min(half(side)) - behind * 0.75).max(0.0)
        });
        let push = |side: usize| (by.min(half(side)) - away[side]).max(0.0);
        let open = Vec3::new(push(0) - push(2), 0.0, push(1) - push(3));
        (at + open - self.back * off_the_wall, open.length())
    }

    /// Where each of `areas` goes on in another of them (`goes_on`).
    fn joined(areas: &mut [Area]) {
        for n in 0..areas.len() {
            let own = &areas[n];
            let beside = areas.iter().enumerate().filter(|(k, a)| *k != n && a.lawn == own.lawn && (a.lo.y - own.lo.y).abs() < 0.05);
            let mut on: [Vec<(f32, f32)>; 4] = Default::default();
            for (_, a) in beside {
                let along_z = (a.lo.z.max(own.lo.z), a.hi.z.min(own.hi.z));
                let along_x = (a.lo.x.max(own.lo.x), a.hi.x.min(own.hi.x));
                let sides = [(a.hi.x - own.lo.x, along_z), (a.hi.z - own.lo.z, along_x), (a.lo.x - own.hi.x, along_z), (a.lo.z - own.hi.z, along_x)];
                for (side, (gap, along)) in sides.into_iter().enumerate() {
                    if gap.abs() < 0.02 && along.1 - along.0 > 0.05 {
                        on[side].push(along);
                    }
                }
            }
            areas[n].goes_on = on;
        }
    }

    /// How far `at` is from each of its edges: low x, low z, high x, high z. Without end where the lawn goes on beyond there.
    fn to_edges(&self, at: Vec3) -> [f32; 4] {
        let away = [at.x - self.lo.x, at.z - self.lo.z, self.hi.x - at.x, self.hi.z - at.z];
        std::array::from_fn(|side| {
            let along = if side % 2 == 0 { at.z } else { at.x };
            if self.goes_on[side].iter().any(|(from, to)| (*from..=*to).contains(&along)) {
                f32::INFINITY
            } else {
                away[side]
            }
        })
    }

    /// How deep in it `at` stands: 0 at its front edge, 1 at its back; of a round bed, which has its edge all round, 1 in its middle.
    fn depth(&self, at: Vec3) -> f32 {
        if let Some((middle, mound)) = self.heap {
            return (1.0 - Vec3::new(at.x - middle.x, 0.0, at.z - middle.z).length() / mound.r).clamp(0.0, 1.0);
        }
        let front = if self.back.x + self.back.z > 0.0 { self.lo } else { self.hi };
        ((at - front).dot(self.back) / (self.hi - self.lo).dot(self.back.abs()).max(0.01)).clamp(0.0, 1.0)
    }
}

/// A plant or a flower as it is drawn: each of its variants at each of the distances of `DETAILS`, one high (`one_high`), and how high that is.
struct Plant {
    /// What it was made from.
    recipe: CropLook,
    looks: Vec<[(PlantMesh, f32); DETAILS.len()]>,
    /// Where the highest point of each variant is over its foot, across: a flower's head. None for a plant without flowers.
    heads: Option<Vec<(f32, f32)>>,
    /// How far it reaches to the side of its foot, metres.
    wide_m: f32,
}

type PlantMesh = (Vec<Vertex>, Vec<u32>);

/// What a plant is built as at each of its distances, nearest first (`Lawns::close_to_m` and `Lawns::plants_to_m`).
const DETAILS: [Detail; 4] = [Detail::Close, Detail::Whole, Detail::Plain, Detail::Coarse];

impl Plant {
    /// `inside`: how the shade inside a plant is worked out, told to its corners (renderer/leaf_depth.rs).
    fn grown(look: &CropLook, inside: &Inside) -> Self {
        let one = |variant: u32, detail: Detail| {
            let mut b = PlantMeshBuilder::new();
            build_crop(&mut b, look, Growing { t: 1.0, wilt: 0.0, detail, soil: OPEN_GROUND }, u64::from(variant));
            // Worked out at its own height, and told once it is one high: a corner's direction is rounded each time it is told.
            let open = leaf_depth::openness(&b.vertices, &b.indices, inside);
            let ((mut vs, is), tall) = one_high(b.vertices, b.indices);
            for (v, open) in vs.iter_mut().zip(open) {
                v.tell_plant(open, v.leaf_spot());
            }
            ((vs, is), tall)
        };
        let looks: Vec<_> = (0..VARIANTS).map(|v| DETAILS.map(|d| one(v, d))).collect();
        let head = |l: &[(PlantMesh, f32); DETAILS.len()]| {
            let top = l[0].0 .0.iter().max_by(|a, b| a.position[1].total_cmp(&b.position[1]));
            top.map_or((0.0, 0.0), |v| (v.position[0], v.position[2]))
        };
        let heads = (!look.flowers.is_empty()).then(|| looks.iter().map(head).collect());
        let corners = looks.iter().flatten().flat_map(|l| &l.0 .0);
        let wide_m = corners.map(|v| Vec3::new(v.position[0], 0.0, v.position[2]).length()).fold(0.0, f32::max);
        Plant { recipe: look.clone(), looks, heads, wide_m }
    }

    /// Its tallest, metres.
    fn tall_m(&self) -> f32 {
        self.looks.iter().flatten().map(|l| l.1).fold(0.0, f32::max)
    }
}

/// A mesh made one high, as everything that grows in a lawn is (`lawn_sway` and `fs_grass` go by a vertex's own height), and how high it
/// was: a copy is stretched to that again. Its normals go by the inverse of the stretch, as the vertex stage has it.
fn one_high(mut vs: Vec<Vertex>, is: Vec<u32>) -> (PlantMesh, f32) {
    let tall = vs.iter().map(|v| v.position[1]).fold(0.01, f32::max);
    for v in &mut vs {
        v.position[1] = (v.position[1] / tall).max(0.0);
        v.turn_to((v.direction() * Vec3::new(1.0, tall, 1.0)).normalize_or(Vec3::Y));
    }
    ((vs, is), tall)
}

/// The file, the grounds it grows on and the plants in them, worked out on any thread (`plot_gardens::work_out`).
pub(crate) struct Lay {
    lawns: Lawns,
    areas: Vec<Area>,
    /// Every plant the file names, by its row of `crops` in data/plants_visual.ron.
    plants: BTreeMap<String, Plant>,
}

impl Lay {
    /// Whether every mesh `other` draws with is one of this one's: the same rows of the same file, and plants of the same recipes. On
    /// which grounds it grows is not asked, since no mesh depends on that.
    fn same_meshes(&self, other: &Lay) -> bool {
        self.lawns == other.lawns && self.plants.iter().map(|(id, p)| (id, &p.recipe)).eq(other.plants.iter().map(|(id, p)| (id, &p.recipe)))
    }
}

/// The file of what each plant is made of, under data/.
const PLANTS_FILE: &str = "plants_visual.ron";

/// What grows on `ground`, each look's quads as they are drawn (`plot_gardens::ground_meshes`: four corners an area,
/// its low one first and its high one third), and on the round beds `heaps` tells of, whose own faces slope and are none of those. None,
/// and the log says why, when the file or the looks do not read.
pub(crate) fn growing(ground: &BTreeMap<String, (Vec<Vertex>, Vec<u32>)>, heaps: &[Heap], looks: Option<&ShipLooks>, data_dir: &Path) -> Option<Lay> {
    let lawns = Lawns::load(data_dir).map_err(|e| log::warn!("lawns: nothing grows: {e}")).ok()?;
    let looks = looks?;
    let level = |q: &&[Vertex]| q.iter().all(|v| v.position[1] == q[0].position[1]);
    let areas = ground.iter().filter_map(|(look, (quads, _))| Some((lawns.on(look)?, Ground::of(looks.of(look)), quads)));
    let mut areas: Vec<Area> = areas.flat_map(|(lawn, ground, quads)| quads.chunks_exact(4).filter(level).map(move |q| Area::of(lawn, ground, q))).collect();
    Area::joined(&mut areas);
    areas.extend(heaps.iter().filter_map(|h| Some(Area::heaped(lawns.on(&h.look)?, Ground::of(looks.of(&h.look)), h))));
    let made_of = |t: &str| PlantVisualRegistry::from_ron(t).map_err(|e| e.to_string());
    let made_of = humanity_core::embedded_data::load_text_or_embedded(data_dir, PLANTS_FILE, made_of).map_err(|e| log::warn!("lawns: no flower grows: {e}")).unwrap_or_default();
    let inside = Leaves::read().inside;
    let grown = |id: &str| match made_of.crop(id) {
        Some(look) => Some((id.to_string(), Plant::grown(look, &inside))),
        None => {
            log::warn!("lawns: {id} is no row of crops in {PLANTS_FILE}, so none grows");
            None
        }
    };
    let plants = lawns.plants().into_iter().filter_map(grown).collect();
    Some(Lay { lawns, areas, plants })
}

/// Take what `growing` told in place of what grew before.
pub(crate) fn lay(what: Option<Lay>) {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        // Another home comes near at every few steps along a street, and what grows is laid again with it: then the meshes stay, or
        // every blade would be gone until they are made anew.
        let kept = matches!((&g.lay, &what), (Some(was), Some(is)) if was.same_meshes(is));
        g.lay = what;
        if !kept {
            g.count += 1;
        }
    });
}

/// One mesh: a patch of a lawn's row of blades, or a plant at one of its three distances. In this order the nearer
/// of a kind are drawn before the farther, and what stands over the blades before them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// `kind` counts through `Visitors::kinds`.
    Visitor { kind: usize },
    /// A petal in the air, and those that lie under a tree in flower.
    Falling,
    Petals { variant: u32 },
    /// `plant` counts through `Lay::plants`.
    Plant { row: usize, plant: usize, variant: u32 },
    Patch { lawn: usize, row: usize, full: usize, variant: u32 },
}

/// What is kept from frame to frame.
/// reuse: site: the patches' and flowers' meshes: made again when data/ship/lawns.ron or a plant's recipe changed
/// (`Lay::same_meshes`) or the grass settings did, and every frame with the switch off.
#[derive(Default)]
struct Grown {
    lay: Option<Lay>,
    /// How often it was laid with other meshes than before.
    count: u64,
    /// The count when the meshes were made.
    made_at: u64,
    /// Each mesh's slot, and how its blades were made. One made for other settings is drawn until its new one is.
    meshes: BTreeMap<Part, (usize, Making)>,
    /// The slots of the meshes put out of use, taken again before new ones are asked for.
    spare: Vec<usize>,
    material: Option<usize>,
    /// The butterflies' and the bees': the garden plants' own, held still.
    still: Option<usize>,
    /// The ship's hour, and the seconds the wind goes by.
    now: (f32, f64),
    /// The trees in flower near the eye, and the beds, told afresh each frame (`under`).
    blossoms: Vec<Blossom>,
    blocks: Vec<Block>,
    /// Where you walked just now.
    brushed: Brushed,
    /// What the settings say; None before the first frame.
    grass: Option<Grass>,
    off: bool,
    /// How many places, triangles and draws the last frame had.
    last: (usize, usize, usize),
}

thread_local! {
    static GROWN: RefCell<Grown> = RefCell::new(Grown::default());
}

/// The materials that draw what grows here, those there are so far.
pub(crate) fn materials() -> impl Iterator<Item = usize> {
    GROWN.with(|g| [g.borrow().material, g.borrow().still]).into_iter().flatten()
}

/// What stands on the lawns near the eye this frame: the trees in flower, whose petals lie in the grass, and the beds.
pub(crate) fn under(blossoms: Vec<Blossom>, blocks: Vec<Block>) {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.blossoms = blossoms;
        g.blocks = blocks;
    });
}

/// A raised bed on a lawn, a box from its foot up: no blade and no flower of the lawn grows there. A meadow's blades and flowers are
/// higher than a bed, and until 2026-12-25 they stood in its soil among what is sown in it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Block {
    /// The middle of its foot, ship metres, and how it is turned there.
    pub at: Vec3,
    pub turn: Quat,
    /// How wide, high and deep it is, metres.
    pub size: Vec3,
}

/// How far from the eye a bed is asked after, metres: past here no flower stands, and a patch of blades is wider than a bed.
pub(crate) const BLOCKS_TO_M: f32 = 32.0;

impl Block {
    /// Whether the spot `at` of a ground lies under it, or nearer than `by` metres to its side.
    pub fn covers(&self, at: Vec3, by: f32) -> bool {
        let from = self.turn.inverse() * (at - self.at);
        from.x.abs() < self.size.x * 0.5 + by && from.z.abs() < self.size.z * 0.5 + by && from.y.abs() < 0.5
    }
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
    let clock = state.anim_clock_pin.map_or_else(|| state.start_time.elapsed().as_secs_f64(), f64::from);
    let now = (humanity_systems::time::ship_hour(&state.data_store), clock);
    let feet = crate::engine::creature_ground::player_feet(state);
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.now = now;
        g.step(feet);
        g.make(&mut gpu!(state).renderer, grass);
    });
}

/// This frame's grass and flowers into the copies `placed` and `draws` (`plot_copies::place`): the `eye` and whether
/// a sphere is in view, in render space, and how what stands where on the ring is put there
/// (`HomeFrame::standing_at`).
pub(crate) fn place(eye: Vec3, stands: Stands, in_view: InView, renderer: &Renderer, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
    GROWN.with(|g| {
        let mut g = g.borrow_mut();
        g.last = (0, 0, 0);
        let (Some(blades), Some(still)) = (g.material, g.still) else { return };
        for (part, group) in g.groups(eye, stands, in_view) {
            // One still to be made is not there yet (`make`).
            let Some(&(mesh, _)) = g.meshes.get(&part) else { continue };
            let first = placed.len() as u32;
            placed.extend_from_slice(&group);
            let material = if matches!(part, Part::Patch { .. } | Part::Plant { .. }) { blades } else { still };
            draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through: false });
            let each = renderer.meshes.get(mesh).map_or(0, |m| m.index_count as usize / 3);
            g.last = (g.last.0 + group.len(), g.last.1 + each * group.len(), g.last.2 + 1);
        }
    });
}

/// The turn and the step to render space of what stands at a place in ship metres (`stones::Stands`).
type Stands<'a> = &'a (dyn Fn(Vec3) -> (Quat, Vec3) + Sync);
/// Whether any of a ball can be seen, in render space.
type InView<'a> = &'a (dyn Fn(Vec3, f32) -> bool + Sync);

impl Lay {
    /// Every mesh that what grows here is drawn with.
    fn parts(&self) -> Vec<Part> {
        let used: std::collections::BTreeSet<usize> = self.areas.iter().map(|a| a.lawn).collect();
        let mut out = std::collections::BTreeSet::new();
        for lawn in used {
            let of = &self.lawns.lawns[lawn];
            for row in 0..of.blades.len() {
                out.extend(of.fulls(row).flat_map(|full| (0..=AT_THE_EDGE).map(move |variant| Part::Patch { lawn, row, full, variant })));
            }
            let named = of.flowers.iter().map(|g| &g.flower).chain(of.planted.iter().flat_map(|p| &p.kinds).map(|k| &k.plant));
            for plant in named.filter_map(|id| self.plant(id)) {
                out.extend((0..DETAILS.len()).flat_map(|row| (0..VARIANTS).map(move |variant| Part::Plant { row, plant, variant })));
            }
        }
        out.extend((0..self.lawns.visitors.as_ref().map_or(0, |v| v.kinds.len())).map(|kind| Part::Visitor { kind }));
        out.extend((0..petals::PATCHES).map(|variant| Part::Petals { variant }).chain([Part::Falling]));
        out.into_iter().collect()
    }

    /// What the grounds of `of` have in common, its blades drawn out to `far_m`.
    fn sort<'a>(&'a self, of: &'a Lawn, far_m: f32) -> Sort<'a> {
        let reaches = of.reaches(far_m);
        let blooms: Vec<Bloom> = of.flowers.iter().enumerate().filter_map(|(n, g)| Some(Bloom { n: n as i32, plant: self.plant(&g.flower)?, grows: g })).collect();
        let farthest = [reaches.last().map_or(0.0, |r| r.1), if blooms.is_empty() { 0.0 } else { self.lawns.flowers_to_m.2 }, if of.planted.is_some() { self.lawns.plants_to_m.2 } else { 0.0 }];
        let tallest = blooms.iter().filter_map(|b| Some(self.nth(b.plant)?.tall_m() * b.grows.size.1)).fold(of.tall_m(), f32::max);
        Sort { reaches, blooms, farthest: farthest.into_iter().fold(0.0, f32::max), tallest }
    }

    /// Which of `plants` is `id`.
    fn plant(&self, id: &str) -> Option<usize> {
        self.plants.keys().position(|k| k == id)
    }

    /// The `n`th of them.
    fn nth(&self, n: usize) -> Option<&Plant> {
        self.plants.values().nth(n)
    }

    fn mesh(&self, part: Part, how: &Making) -> (Vec<Vertex>, Vec<u32>) {
        match part {
            Part::Visitor { kind } => self.lawns.visitors.as_ref().map(|v| small_life::mesh(&v.kinds[kind])).unwrap_or_default(),
            Part::Falling => petals::one(),
            Part::Petals { variant } => petals::patch(variant),
            Part::Patch { lawn, row, full, variant } => self.lawns.lawns[lawn].patch(row, full, variant, how),
            Part::Plant { row, plant, variant } => self.nth(plant).map(|p| p.looks[variant as usize][row].0.clone()).unwrap_or_default(),
        }
    }
}

impl Grown {
    /// Your feet are at `feet` now, ship metres.
    fn step(&mut self, feet: Vec3) {
        if let Some(brush) = self.lay.as_ref().and_then(|l| l.lawns.brush) {
            self.brushed.step(&brush, feet, self.now.1);
        }
    }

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
                    leaf_depth::tell_blades(&mut vs);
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
                self.still = Some(renderer.add_material_full([1.0; 4], 0.0, 0.9, 20.0, PLANT_RIGID_FLAG));
            }
        }
        self.lay = Some(lay);
    }

    /// What grows round the eye at `from` (render space) and can be seen, by what draws it.
    fn groups(&self, from: Vec3, stands: Stands, in_view: InView) -> BTreeMap<Part, Vec<CopyInstance>> {
        self.groups_between(if cores::off(8) { 1 } else { cores::hands() }, CELLS_A_PIECE, from, stands, in_view)
    }

    /// The same between `hands` threads (humanity_core::cores), each ground's walks cut into pieces of about `cells` cells. It was
    /// 5 to 9 ms of every picture on the main thread alone (2027-01-01). What the pieces find is put together in the order one thread
    /// finds it, so the list is the same to the byte, however many there are and wherever they are cut (lawns_tests.rs).
    fn groups_between(&self, hands: usize, cells: usize, from: Vec3, stands: Stands, in_view: InView) -> BTreeMap<Part, Vec<CopyInstance>> {
        let mut out: BTreeMap<Part, Vec<CopyInstance>> = BTreeMap::new();
        let Some(lay) = self.lay.as_ref().filter(|_| !self.off) else { return out };
        let Some(grass) = self.grass.filter(Grass::on) else { return out };
        let comes = lay.lawns.visitors.as_ref().filter(|v| (v.hours.0..v.hours.1).contains(&self.now.0));
        // What the grounds of one lawn have in common, once for each lawn: asked again for every ground of the ship, near or far, it was
        // 3 ms of every picture (2027-01-01).
        let lawns: Vec<Sort> = lay.lawns.lawns.iter().map(|of| lay.sort(of, grass.far_m)).collect();
        let heaped: Vec<&Area> = lay.areas.iter().filter(|a| a.heap.is_some()).collect();
        let grounds: Vec<Near> = lay.areas.iter().filter_map(|area| self.near(area, &lawns[area.lawn], &heaped, (from, stands, in_view))).collect();
        // Every piece of every walk, in the order one thread takes them: a ground's bed, its flowers, each row of its blades.
        let mut pieces: Vec<(Walks, (usize, usize))> = Vec::new();
        for (n, g) in grounds.iter().enumerate() {
            let of = &lay.lawns.lawns[g.area.lawn];
            let bed = of.planted.as_ref().map(|p| (Grows::Bed, p.apart_cm * 0.01, lay.lawns.plants_to_m.2));
            let flowers = (!g.of.blooms.is_empty()).then_some((Grows::Flowers, PATCH_M, lay.lawns.flowers_to_m.2));
            let rows = g.of.reaches.iter().enumerate().map(|(nth, &(row, reach))| (Grows::Blades(nth), of.blades[row].patch_m(), reach));
            for (grows, side, reach) in bed.into_iter().chain(flowers).chain(rows) {
                let some = g.walk.about(side, reach).div_ceil(cells.max(1));
                pieces.extend((0..some).map(|k| (Walks::Ground(n, grows), (k, some))));
            }
        }
        pieces.extend((0..self.blossoms.len()).map(|n| (Walks::Tree(n), (0, 1))));
        let found: Vec<Mutex<Found>> = pieces.iter().map(|_| Mutex::default()).collect();
        cores::share(pieces.len(), hands, &|i| {
            let mut f = Found::default();
            match pieces[i] {
                (Walks::Ground(n, grows), part) => self.walked(lay, &grounds[n], grows, part, comes, &mut f),
                (Walks::Tree(n), _) => self.petals(lay, &self.blossoms[n], from, stands, in_view, &mut f.groups),
            }
            *found[i].lock().unwrap_or_else(|e| e.into_inner()) = f;
        });
        // Those of the flowers near the eye that have a visitor: how far off, who, and what puts one there.
        let mut visits: Vec<(f32, usize, Vec<CopyInstance>)> = Vec::new();
        for f in found {
            let mut f = f.into_inner().unwrap_or_else(|e| e.into_inner());
            visits.append(&mut f.visits);
            for (part, mut group) in f.groups {
                out.entry(part).or_default().append(&mut group);
            }
        }
        visits.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, kind, copies) in visits.into_iter().take(comes.map_or(0, |v| v.most)) {
            out.entry(Part::Visitor { kind }).or_default().extend(copies);
        }
        let how = grass.making();
        keep_to(&mut out, grass.most_blades(), from, &|part| match part {
            Part::Patch { lawn, row, full, .. } => lay.lawns.lawns[lawn].count(row, full, &how),
            _ => 0,
        });
        out
    }

    /// The ground `area` with all its walks share; None when all of it is farther off than anything on it is drawn.
    fn near<'a>(&'a self, area: &'a Area, of: &'a Sort<'a>, heaped: &[&Area], (from, stands, in_view): (Vec3, Stands<'a>, InView<'a>)) -> Option<Near<'a>> {
        let walk = Walk::on(area, of.tallest, from, stands, in_view, of.farthest)?;
        let on_it = |b: &&Block| {
            let round = b.size.length() * 0.5;
            b.at.cmpge(area.lo - round).all() && b.at.cmple(area.hi + round).all()
        };
        let blocks: Vec<&Block> = self.blocks.iter().filter(on_it).collect();
        // And the round beds heaped on it.
        let beside = |a: &&&Area| a.lawn != area.lawn && a.lo.cmple(area.hi + 0.1).all() && a.hi.cmpge(area.lo - 0.1).all();
        let heaps: Vec<(Vec3, f32)> = heaped.iter().filter(beside).filter_map(|a| a.heap.map(|(at, m)| (at, m.r))).collect();
        Some(Near { area, of, walk, blocks, heaps })
    }

    /// One piece of one walk over the ground `g`: `part` is which, of how many.
    fn walked(&self, lay: &Lay, g: &Near, grows: Grows, part: (usize, usize), comes: Option<&Visitors>, found: &mut Found) {
        let Near { area, of: Sort { reaches, blooms, .. }, walk, blocks, heaps } = g;
        let (flowers_m, plants_m) = (lay.lawns.flowers_to_m, lay.lawns.plants_to_m);
        let of = &lay.lawns.lawns[area.lawn];
        let Found { groups: out, visits } = found;
        // Stood as high as its variant is, somewhere in the closing band of each distance the next one's (`levels_in`).
        let stand = |plant: usize, (variant, copy, dice): (u32, Copied, f32), away: f32, to_m: (f32, f32, f32)| -> Option<(Part, Copied)> {
            let row = [lay.lawns.close_to_m, to_m.0, to_m.1, to_m.2].into_iter().position(|m| away <= m * (1.0 - FADE_SHARE * dice))?;
            let tall = lay.nth(plant)?.looks[variant as usize][row].1;
            let stretch = copy.stretch * Vec3::new(1.0, tall, 1.0);
            let leans = lay.lawns.brush.and_then(|b| self.brushed.leans(&b, copy.at, stretch.y));
            Some((Part::Plant { row, plant, variant }, Copied { stretch, turn: leans.map_or(copy.turn, |q| q * copy.turn), ..copy }))
        };
        // Whether the plant `copy` has a visitor, so many of them do, and then where it is.
        let mut visited = |plant: usize, (variant, copy): (u32, &Copied), away: f32, share: f32, put: Put| {
            let (Some(v), Some(heads)) = (comes.filter(|v| away < v.to_m), lay.nth(plant).and_then(|p| p.heads.as_ref())) else { return };
            let head = heads[variant as usize];
            let visit = Visit { foot: copy.at, head: copy.at + copy.turn * (Vec3::new(head.0, 1.0, head.1) * copy.stretch), lo: area.lo, hi: area.hi };
            let Some(kind) = Some(&v.kinds).filter(|_| visit.own(10) < share).and_then(|k| visit.who(k)) else { return };
            let is = v.kinds[kind].is;
            let pose = visit.now(is, self.now.1);
            let copies = small_life::turns(is, &pose).into_iter().map(|turn| put(Copied { at: pose.at, turn, stretch: Vec3::ONE, tint: Vec3::ONE }, 0.0));
            visits.push((away, kind, copies.collect()));
        };
        let (in_a_lawn, in_a_bed) = comes.map_or((0.0, 0.0), |v| (v.in_a_lawn, v.in_a_bed));
        let covered = |at: Vec3, by: f32| blocks.iter().any(|b| b.covers(at, by));
        let in_a_heap = |at: Vec3, by: f32| heaps.iter().any(|(middle, r)| Vec3::new(at.x - middle.x, 0.0, at.z - middle.z).length() < r + by);
        match grows {
            Grows::Bed => {
                let Some(p) = &of.planted else { return };
                let kinds: Vec<Option<usize>> = p.kinds.iter().map(|k| lay.plant(&k.plant)).collect();
                let wide = |kind: usize| kinds[kind].and_then(|n| lay.nth(n)).map_or(0.0, |p| p.wide_m);
                let tall = kinds.iter().flatten().filter_map(|n| Some(lay.nth(*n)?.tall_m() * 1.3)).fold(0.0, f32::max);
                let walk = Walk { tall_m: tall, ..*walk };
                walk.over(p.apart_cm * 0.01, (0.0, plants_m.2), part, &mut |cell, away, put| {
                    let stood = cell.planted(area, p, &wide).and_then(|(kind, one)| Some((kinds[kind]?, one.0, stand(kinds[kind]?, one, away, plants_m)?)));
                    if let Some((plant, variant, (part, copy))) = stood {
                        visited(plant, (variant, &copy), away, in_a_bed, put);
                        // Those right beside you and behind you are the dearest, and a cell is looked for as high as the tallest kind.
                        if lay.nth(plant).is_some_and(|p| walk.sees(&copy, p.wide_m, put)) {
                            out.entry(part).or_default().push(put(copy, 0.0));
                        }
                    }
                });
            }
            Grows::Flowers => walk.over(PATCH_M, (0.0, flowers_m.2), part, &mut |cell, away, put| {
                for b in blooms {
                    let free = cell.flowers(area, b).into_iter().filter(|one| !covered(one.1.at, 0.04) && !in_a_heap(one.1.at, -0.03));
                    for (variant, (part, copy)) in free.filter_map(|one| Some((one.0, stand(b.plant, one, away, flowers_m)?))) {
                        visited(b.plant, (variant, &copy), away, in_a_lawn, put);
                        out.entry(part).or_default().push(put(copy, 0.0));
                    }
                }
            }),
            Grows::Blades(nth) => {
                let (row, reach) = reaches[nth];
                let Some(how) = self.grass.map(|g| g.making()) else { return };
                let wide = of.blades[row].patch_m();
                // From where the row before it begins to give way.
                let near = nth.checked_sub(1).map_or(0.0, |n| reaches[n].1);
                walk.over(wide, (near * (1.0 - FADE_SHARE), reach), part, &mut |cell, away, put| {
                    // A narrow patch whose middle a bed covers, or nearly: the gardener keeps the blades round one short of its boards.
                    // Of a round bed's only one that lies in it whole: the others' blades close over its edge.
                    if wide <= PATCH_M && covered(cell.at, 0.1) || in_a_heap(cell.at, wide * -0.72) {
                        return;
                    }
                    let drawn = levels_in(away, reaches);
                    if let Some((_, fade)) = drawn.into_iter().flatten().find(|(r, _)| *r == row) {
                        let (full, variant, mut copy) = cell.patch(area, of, row, soon(reaches, nth, away, of));
                        copy.tint *= evened(of, &drawn, copy.stretch.y, (cell.eye_m, away), &how);
                        out.entry(Part::Patch { lawn: area.lawn, row, full, variant }).or_default().push(put(copy, fade));
                    }
                });
            }
        }
    }
}

impl Grown {
    /// The petals of `tree`: on each ground that something grows on, over the tips of what is mown there, and in the air.
    fn petals(&self, lay: &Lay, tree: &Blossom, from: Vec3, stands: Stands, in_view: InView, out: &mut BTreeMap<Part, Vec<CopyInstance>>) {
        let (turn, off) = stands(tree.foot);
        let middle = turn * (tree.foot + Vec3::Y * tree.tall * 0.4) + off;
        if (middle - from).length() > petals::TO_M + tree.reach || !in_view(middle, tree.reach + tree.tall * 0.4) {
            return;
        }
        let round = Vec3::new(tree.reach, 0.0, tree.reach);
        for area in &lay.areas {
            let (lo, hi) = (area.lo.max(tree.foot - round), area.hi.min(tree.foot + round));
            if lo.x + 0.05 > hi.x || lo.z + 0.05 > hi.z || (area.hi.y - tree.foot.y).abs() > 0.6 {
                continue;
            }
            let of = &lay.lawns.lawns[area.lawn];
            let over = if of.blades.is_empty() { 0.01 } else { of.tall_cm.0 * 0.009 };
            let part = Area { lo: Vec3::new(lo.x, area.lo.y, lo.z), hi: Vec3::new(hi.x, area.hi.y, hi.z), ..area.clone() };
            let Some(walk) = Walk::on(&part, 0.3, from, stands, in_view, petals::TO_M) else { continue };
            walk.over(PATCH_M, (0.0, petals::TO_M), (0, 1), &mut |cell, away, put| {
                let flat = Vec3::new(cell.at.x - tree.foot.x, 0.0, cell.at.z - tree.foot.z).length();
                if cell.dice(31) >= tree.thick(flat) {
                    return;
                }
                let fade = levels_in(away, &[((), petals::TO_M)]).into_iter().flatten().next().map_or(0.0, |l| l.1);
                let turn = Quat::from_rotation_y((cell.dice(32) * 4.0).floor() * std::f32::consts::FRAC_PI_2);
                let variant = ((cell.dice(33) * petals::PATCHES as f32) as u32).min(petals::PATCHES - 1);
                let Some(rise) = area.rise(cell.at) else { return };
                let copy = Copied { at: cell.at + Vec3::Y * (over + rise), turn, stretch: Vec3::ONE, tint: tree.colour };
                out.entry(Part::Petals { variant }).or_default().push(put(copy, fade));
            });
        }
        let falling = (0..petals::FALLING).map(|n| tree.falling(n, self.now.1));
        out.entry(Part::Falling).or_default().extend(falling.map(|(at, lies)| CopyInstance::new(turn * at + off, turn * lies, tree.colour.to_array(), 0.0)));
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

/// One of a ground's walks: the plants of a bed, the flowers of a lawn, or the nth of its rows of blades that are drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Grows {
    Bed,
    Flowers,
    Blades(usize),
}

/// What a piece of the listing goes over: a walk on the nth ground near the eye, or the petals of the nth tree in flower.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Walks {
    Ground(usize, Grows),
    Tree(usize),
}

/// How many cells of a ground one piece has, about: a tenth of a millisecond's work, so that a small lawn is not cut up.
const CELLS_A_PIECE: usize = 1500;

/// What a piece found: the copies by what draws them, and the visitors of its flowers: how far off, who, and what puts one there.
#[derive(Default)]
struct Found {
    groups: BTreeMap<Part, Vec<CopyInstance>>,
    visits: Vec<(f32, usize, Vec<CopyInstance>)>,
}

/// What all the grounds of a lawn have in common.
struct Sort<'a> {
    /// Its rows of blades that are drawn, and how far each.
    reaches: Vec<(usize, f32)>,
    blooms: Vec<Bloom<'a>>,
    /// How far anything on it is drawn, and how high the tallest of it stands, metres.
    farthest: f32,
    tallest: f32,
}

/// A ground near the eye, and what all its walks share.
struct Near<'a> {
    area: &'a Area,
    of: &'a Sort<'a>,
    walk: Walk<'a>,
    /// The raised beds on it, and the round ones: where, and how far round.
    blocks: Vec<&'a Block>,
    heaps: Vec<(Vec3, f32)>,
}

/// The cells of a ground that are looked at in a frame.
#[derive(Clone, Copy)]
struct Walk<'a> {
    area: &'a Area,
    tall_m: f32,
    /// The eye, in render space.
    from: Vec3,
    /// And in ship metres, as if the floor's plate at the ground's middle went on flat to it: near enough to tell which
    /// rows of cells can be reached.
    eye: Vec3,
    stands: Stands<'a>,
    in_view: InView<'a>,
}

impl<'a> Walk<'a> {
    /// Over the ground `area`; None when all of it is farther off than `farthest` metres.
    fn on(area: &'a Area, tall_m: f32, from: Vec3, stands: Stands<'a>, in_view: InView<'a>, farthest: f32) -> Option<Self> {
        let (turn, off) = stands((area.lo + area.hi) * 0.5);
        let eye = turn.inverse() * (from - off);
        let nearest = Vec3::new(eye.x.clamp(area.lo.x, area.hi.x), eye.y, eye.z.clamp(area.lo.z, area.hi.z));
        ((nearest - eye).length() <= farthest + 1.0).then_some(Walk { area, tall_m, from, eye, stands, in_view })
    }

    /// Whether any of a plant can be seen that stands at `copy`, as high as its stretch and reaching `wide` to each side at its own size.
    fn sees(&self, copy: &Copied, wide: f32, put: Put) -> bool {
        /// How far the wind moves its tip, metres.
        const SWAY: f32 = 0.1;
        let half = copy.stretch.y * 0.5;
        let [x, y, z, _] = put(Copied { at: copy.at + Vec3::Y * half, ..*copy }, 0.0).pos_fade;
        (self.in_view)(Vec3::new(x, y, z), Vec3::new(wide * copy.stretch.x, half, 0.0).length() + SWAY)
    }

    /// About how many cells `over` goes through, in view or not: 0 when it has none.
    fn about(&self, side: f32, reach: f32) -> usize {
        let along = |lo: f32, hi: f32, eye: f32| {
            let (n, wide) = cells(lo, hi, side);
            between(eye - lo, reach + 1.0, wide, n).len()
        };
        along(self.area.lo.x, self.area.hi.x, self.eye.x) * along(self.area.lo.z, self.area.hi.z, self.eye.z)
    }

    /// Each cell in view, about `side` metres wide, whose middle is `reach` from the eye (from how near to how far,
    /// metres), with how far it is and what puts a copy there.
    /// Of its rows only those of `part`: which part of how many, together all of them once, in order.
    fn over(&self, side: f32, reach: (f32, f32), part: (usize, usize), each: &mut dyn FnMut(&Cell, f32, Put)) {
        let area = self.area;
        let (nx, wide) = cells(area.lo.x, area.hi.x, side);
        let (nz, deep) = cells(area.lo.z, area.hi.z, side);
        let rows = between(self.eye.z - area.lo.z, reach.1 + 1.0, deep, nz);
        let cut = |k: usize| rows.start + rows.len() * k / part.1;
        for iz in cut(part.0)..cut(part.0 + 1) {
            let z = area.lo.z + deep * (iz as f32 + 0.5);
            // The eye as if the plate here went on flat to it.
            let (turn, off) = (self.stands)(Vec3::new((area.lo.x + area.hi.x) * 0.5, area.lo.y, z));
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
                    let cell = Cell { at: Vec3::new(area.lo.x + wide * (ix as f32 + 0.5), area.hi.y + LIFT_M, z), size: (wide, deep), eye_m: eye.y - area.hi.y };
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
    plant: usize,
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
    /// How high over it the eye is, metres.
    eye_m: f32,
}

impl Cell {
    /// Its own dice, by its place on the ship: the `n`th number, 0 to 1.
    fn dice(&self, n: i32) -> f32 {
        let (x, z) = ((self.at.x * 4.0).floor() as i32, (self.at.z * 4.0).floor() as i32);
        lattice_hash(x.wrapping_add(n.wrapping_mul(7919)), z.wrapping_add(n.wrapping_mul(104_729)))
    }

    /// Which patch of the row `row` of `of` fills it, how full and which variant, and how it lies, the next row's patches as `soon` as that.
    fn patch(&self, area: &Area, of: &Lawn, row: usize, soon: Soon) -> (usize, u32, Copied) {
        let side = of.blades[row].patch_m();
        // At the edge of its ground the patch that leans over neither of two of its sides (`AT_THE_EDGE`), turned so that they lie there.
        let at_edge = self.at_the_edge(area);
        let quarters = if at_edge.contains(&true) { held_at(at_edge) } else { (self.dice(0) * 4.0) as i32 };
        let (wide, deep) = (self.size.0 / side, self.size.1 / side);
        // The planet's clumps, and its stubble in the thin places between them.
        let (lat, lon) = (field(self.at.z), field(self.at.x));
        let thick = 1.0 + of.clumps * (grass_clump_gain(lat, lon) - 1.0);
        let full = of.fulls(row).min_by(|a, b| (FULL[*a] - thick).abs().total_cmp(&(FULL[*b] - thick).abs())).unwrap_or(EVEN);
        let stubble = if full == 0 { (GRASS_FILLER_HEIGHT_LO + GRASS_FILLER_HEIGHT_HI) * 0.5 } else { 1.0 };
        // Its high stands and low ones; a low one is a dry one, by the planet's sum (`grass_senescence`).
        let stand = grass_height_field(lat, lon);
        let tall = of.tall_m() * stand / HIGHEST * stubble;
        let (next, soon) = soon.unwrap_or((side, 0.0));
        let over = self.size.0.max(self.size.1);
        let over = over + (next - over).max(0.0) * soon;
        let own = told(STANDS_M, over);
        let dry = of.dry.map_or(Vec3::ONE, |d| Vec3::ONE.lerp(d.tint.into(), DRY * (1.0 - own) + ((1.0 - stand) * 0.8).max(0.0) * own));
        let stretch = if quarters % 2 == 0 { Vec3::new(wide, tall, deep) } else { Vec3::new(deep, tall, wide) };
        // The mower's stripes, along x, where a patch is no wider than one; they come to nothing before one that is.
        let fades = |s: &Stripes| if next > s.wide_m * 1.1 { 1.0 - soon } else { 1.0 };
        let mown = of.stripes.filter(|s| self.size.1 <= s.wide_m * 1.1).map_or(0.0, |s| fades(&s) * if (self.at.z / s.wide_m).floor() as i64 % 2 == 0 { s.light } else { -s.light });
        let dealt = 1.0 + 0.12 * (self.dice(1) - 0.5) / over.max(1.0);
        let tint = area.ground.at(self.at.x, self.at.z, over) * dry * (of.blades[row].light * of.lightest() * (1.0 + mown) * dealt);
        let turn = Quat::from_rotation_y(quarters as f32 * std::f32::consts::FRAC_PI_2);
        let variant = if at_edge.contains(&true) { AT_THE_EDGE } else { ((self.dice(2) * VARIANTS as f32) as u32).min(VARIANTS - 1) };
        (full, variant, Copied { at: self.at, turn, stretch, tint })
    }

    /// At which of its ground's edges it lies: low x, low z, high x, high z.
    fn at_the_edge(&self, area: &Area) -> [bool; 4] {
        let away = area.to_edges(self.at);
        [away[0] < self.size.0 * 0.6, away[1] < self.size.1 * 0.6, away[2] < self.size.0 * 0.6, away[3] < self.size.1 * 0.6]
    }

    /// What is planted in it (`Planted`): which kind, and which variant of it, where, with a number of its own from 0 to 1. `wide` tells
    /// how far a plant of each kind reaches to its sides.
    fn planted(&self, area: &Area, p: &Planted, wide: &dyn Fn(usize) -> f32) -> Option<(usize, (u32, Copied, f32))> {
        let off = |n: i32| (self.dice(n) - 0.5) * 0.7;
        let at = self.at + Vec3::new(off(11) * self.size.0, 0.0, off(12) * self.size.1);
        area.rise(at)?;
        // Its group is the nearest one's whose middle is dealt on a wider grid.
        let (gx, gz) = ((at.x / p.group_m).floor() as i32, (at.z / p.group_m).floor() as i32);
        let middle = |x: i32, z: i32| Vec3::new((x as f32 + 0.2 + 0.6 * lattice_hash(x, z)) * p.group_m, at.y, (z as f32 + 0.2 + 0.6 * lattice_hash(x + 5003, z)) * p.group_m);
        let around = (-1..=1).flat_map(|i| (-1..=1).map(move |k| (gx + i, gz + k)));
        let group = around.min_by(|a, b| middle(a.0, a.1).distance_squared(at).total_cmp(&middle(b.0, b.1).distance_squared(at)))?;
        // How deep in the bed, a little otherwise from plant to plant, so that no line runs along it; and as its group's middle is,
        // which keeps the group of one kind, as far as that is no more than an eighth of the bed from the plant's own place.
        let own = (area.depth(at) + (self.dice(13) - 0.5) * 0.12).clamp(0.0, 1.0);
        let deep = area.depth(middle(group.0, group.1)).clamp((own - 0.12).max(0.0), (own + 0.12).min(1.0));
        let kind = p.kind(deep, lattice_hash(group.0, group.1 + 7001))?;
        let kind = if self.dice(14) < kind.fill { kind } else { p.below()? };
        let nth = |kind: &Kind| p.kinds.iter().position(|k| std::ptr::eq(k, kind));
        let size = |kind: &Kind| kind.size.0 + (kind.size.1 - kind.size.0) * self.dice(15);
        // It hangs no farther over its bed's edge than its row allows, and through no wall behind it: a step to the side for one a little too wide for its place, and one
        // much too wide leaves it to what covers the soil.
        let held = |kind: &Kind| Some(area.held_in(at, wide(nth(kind)?) * size(kind), p.over_cm * 0.01));
        let kind = if held(kind)?.1 > p.apart_cm * 0.005 { p.below().unwrap_or(kind) } else { kind };
        let (at, which, size) = (held(kind)?.0, nth(kind)?, size(kind));
        let at = at + Vec3::Y * area.rise(at)?;
        let turn = Quat::from_rotation_y(self.dice(16) * std::f32::consts::TAU);
        let variant = ((self.dice(17) * VARIANTS as f32) as u32).min(VARIANTS - 1);
        Some((which, (variant, Copied { at, turn, stretch: Vec3::splat(size), tint: Vec3::splat(0.9 + 0.1 * self.dice(18)) }, self.dice(19))))
    }

    /// The flowers of one kind that stand in it, each its variant and with a number of its own from 0 to 1.
    fn flowers(&self, area: &Area, b: &Bloom) -> Vec<(u32, Copied, f32)> {
        let (g, own) = (b.grows, b.n * 80);
        // Where its drifts are: none on half of the ground, and as much more on the rest. Its own place in the noise.
        let lies = value_noise(self.at.x / g.drift_m + b.n as f32 * 37.3 + 13.7, self.at.z / g.drift_m + b.n as f32 * 91.7 + 5.1);
        let drift = ((lies - 0.42) * 8.0).clamp(0.0, 4.5);
        let edge = area.to_edges(self.at).into_iter().fold(f32::INFINITY, f32::min);
        let more = if edge < 1.0 { g.at_edge * drift.clamp(0.3, 2.0) } else { 0.0 };
        let count = (g.per_m2 * drift + more) * self.size.0 * self.size.1;
        let count = ((count + self.dice(own + 3)) as usize).min(MOST_FLOWERS);
        (0..count as i32)
            .map(|k| {
                let dice = |n: i32| self.dice(own + 4 + k * 5 + n);
                let at = self.at + Vec3::new((dice(0) - 0.5) * self.size.0, 0.0, (dice(1) - 0.5) * self.size.1);
                let turn = Quat::from_rotation_y(dice(3) * std::f32::consts::TAU) * Quat::from_rotation_x((dice(4) - 0.5) * 0.4);
                let variant = (((dice(4) * 97.0).fract() * VARIANTS as f32) as u32).min(VARIANTS - 1);
                (variant, Copied { at, turn, stretch: Vec3::splat(b.grows.size.0 + (b.grows.size.1 - b.grows.size.0) * dice(2)), tint: Vec3::splat(0.86 + 0.14 * dice(2)) }, dice(3))
            })
            .collect()
    }
}

/// How many quarter turns bring the two sides of an `AT_THE_EDGE` patch over which no blade leans, low x and low z, to the edges a cell lies
/// at (`Cell::at_the_edge`): to as many of them as two can be.
fn held_at(edges: [bool; 4]) -> i32 {
    // Turned once, its low x is at high z and its low z at low x; and so on round.
    const HOLDS: [[usize; 2]; 4] = [[0, 1], [3, 0], [2, 3], [1, 2]];
    (0..4).max_by_key(|q| (HOLDS[*q as usize].iter().filter(|e| edges[**e]).count(), -q)).unwrap_or(0)
}

#[cfg(test)]
#[path = "lawns_tests.rs"]
mod tests;
