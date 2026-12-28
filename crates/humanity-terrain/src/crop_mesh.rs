//! A BED'S CROP, GROWN FROM ITS PARTS (2026-12-25).
//!
//! WHY: the crops of the home gardens' beds were drawn with a pack of low-polygon stage models, or with one of
//! a few general forms (`plant_mesh::build_plant`). Close by, a head of lettuce was a grey lump a metre across,
//! and a carrot's root stuck out of the side of its bed. A crop named in `crops` of data/plants_visual.ron is
//! built here instead, out of what it is made of: stems, runners along the ground, leaves (each a curved blade,
//! or leaflets along a stalk), flowers, fruit. All of it is numbers in that file, in metres and degrees, so a
//! new crop is an entry there and no code.
//!
//! WHAT IT COSTS: a leaf of one colour shares its corners between its faces, so a lettuce of 21 leaves is
//! about 1,400 corners where its model had 2,928. `plot_vertex_budget` caps a plot as before, and a garden
//! farther off is built plain (`Detail::Plain`): fewer and broader leaves, fewer faces. What stands in a border or a lawn
//! (src/engine/lawns.rs) is drawn many times over and to a longer way off, there coarse (`Detail::Coarse`): a leaf in four, each a
//! kite, and a flower a dot of its colour.
//!
//! A FLOWER near you has its petals one by one, each a small curved blade with an outline, a colour at its foot and another at its
//! tip; round a middle with a light top and a darker foot. Some may still be shut or half open (`shut`), and those along a stem
//! are the smaller the higher (`sizes`), as a hollyhock's are. A farther one has kites for petals.
//!
//! ITS LEAVES AND PETALS HAVE A SHAPE (2026-12-25): `shape` names a row of `leaf_shapes` in the same file, a leaf from a few numbers
//! (leaf_shape.rs), and the blade is built along its outline: of up to twelve pieces right before your eyes (`Detail::Close`), so that
//! it bows where it folded, and farther off of as many as it takes that no corner of it shows from where you stand (`smooth`). Each corner says where on its shape it lies (`LeafSpot`), by which the
//! light that comes through it finds the ribs.
//!
//! HOW IT GROWS: `t` is the growth from 0 to 1. Lengths go by its square root, as `build_plant`'s do, fast at
//! first; leaves come one after another; flowers and fruit from the growth their entry says, fruit swelling
//! and turning ripe until 1. A plant that wilts hangs its leaves and browns.
//!
//! COLOURS are linear, one a face, packed as the other plants' are (`PlantMeshBuilder`). The shader puts the
//! veins on a leaf by itself (organ `Leaf`); a green stem is `Plain`, as `Stem` is drawn with bark.

use crate::det_math::{cos, sin, sin_cos};
use crate::plant_mesh::{ring_basis, wilted, Organ, PlantMeshBuilder, Rng};
use crate::leaf_shape::{Shaped, MOST_PIECES};
use glam::Vec3;
use humanity_core::vertex::LeafSpot;
use serde::Deserialize;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

type Colour = [f32; 3];

/// Close by (`Detail::Close`) a blade has a piece for every so many metres of its length and its width together, but no more than
/// this many: a leaf, one of its leaflets, a petal.
const A_PIECE_M: f32 = 0.016;
const LEAF_CLOSE: usize = 12;
const LEAFLET_CLOSE: usize = 6;
const PETAL_CLOSE: usize = 9;
/// How far from your eyes a plant is no longer built close, and how far off plain, metres (data/ship/lawns.ron `close_to_m` and
/// `plants_to_m`; plain from 3.4 in a border and from 6 in a bed).
const WHOLE_FROM_M: f32 = 2.4;
const PLAIN_FROM_M: f32 = 5.0;
/// A corner that stands out by less than this share of the way to your eyes does not show: a dot of a screen of 1,440 rows.
const SHOWS: f32 = 0.001;
/// How far a ruffled edge goes round from one of a leaf's pieces to the next, radians.
const WAVE: f32 = 2.4;

/// A spike of flowers half as thick as this, metres, has fewer rings a few steps off.
const SPIKE_M: f32 = 0.008;

/// The angle from one leaf to the next round a stem, radians: the golden angle, which most plants keep.
const GOLDEN: f32 = 2.399_963;

/// What a crop is made of, full grown. An entry of `crops` in data/plants_visual.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CropLook {
    /// Its upright stems. Left out: its leaves come from the ground.
    #[serde(default)]
    pub stem: Option<StemLook>,
    /// Its stems along the ground.
    #[serde(default)]
    pub runner: Option<RunnerLook>,
    /// The stick it is tied to: how tall and how thick across its half, metres.
    #[serde(default)]
    pub stake: Option<(f32, f32)>,
    #[serde(default)]
    pub leaves: Vec<LeafLook>,
    #[serde(default)]
    pub flowers: Vec<FlowerLook>,
    #[serde(default)]
    pub fruit: Vec<FruitLook>,
    /// A corn's tassel: thin branches at the top of its first stem.
    #[serde(default)]
    pub tassel: Option<TasselLook>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StemLook {
    pub count: u32,
    pub height: f32,
    /// Across its half at the foot, metres; it thins to a third of it.
    pub radius: f32,
    /// How far from upright, degrees; several stems lean apart.
    pub lean: f32,
    pub colour: Colour,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RunnerLook {
    pub count: u32,
    pub length: f32,
    pub radius: f32,
    /// How far each turns along its way, degrees, to either side.
    pub curl: f32,
    pub colour: Colour,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LeafLook {
    pub on: LeafAt,
    pub count: u32,
    /// From where it leaves the plant to its tip, stalk included, metres.
    pub length: f32,
    /// The widest place of a blade, as a share of the length.
    pub width: f32,
    /// Its shape, a row of `leaf_shapes`: its outline, its ribs and how thick it is.
    #[serde(default)]
    pub shape: Option<String>,
    /// That row, found when the file was read (`CropLook::take_shapes`).
    #[serde(skip)]
    pub shaped: Option<Arc<Shaped>>,
    /// Of a blade without a shape: how wide it is at even steps from its foot to its tip, as shares of its widest place.
    #[serde(default)]
    pub outline: Vec<f32>,
    /// Of how many pieces a blade is built, a few steps from you.
    pub steps: u32,
    /// How steeply the first leaf and the last leave the plant, degrees above level.
    pub rise: (f32, f32),
    /// How far a blade bows down on its way, degrees.
    pub bend: f32,
    /// How far each half of a blade is folded up from the middle, degrees; below 0 it hangs.
    #[serde(default)]
    pub cup: f32,
    /// How high its edge is ruffled, as a share of its width.
    #[serde(default)]
    pub ruffle: f32,
    /// How much narrower every other piece is, a toothed or lobed edge, 0 to 1.
    #[serde(default)]
    pub notch: f32,
    /// How often the wind has split the blade from its edge to its rib, 0 whole to 1 in ribbons, each hanging its own way: a
    /// banana's. The rib then shows, as thick as the stalk.
    #[serde(default)]
    pub torn: f32,
    /// How long each leaf is beside the others, from the first to the last. Left out: all alike.
    #[serde(default)]
    pub sizes: Vec<f32>,
    /// Its bare stalk.
    #[serde(default)]
    pub stalk: Option<StalkLook>,
    /// Pairs of small blades along the stalk and one at its end, instead of one blade.
    #[serde(default)]
    pub leaflets: Option<LeafletsLook>,
    /// Its colour at its foot and at its tip. One colour alone costs half as many corners.
    pub colour: (Colour, Colour),
    /// The colour the innermost leaves turn towards.
    #[serde(default)]
    pub heart: Option<Colour>,
}

/// Where a leaf comes from.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum LeafAt {
    /// From the ground, this far from the middle at the outside, metres.
    Crown(f32),
    /// Along the stems, from this share of their height to that one. `opposite`: to one side and the other in
    /// turn, as a corn's, not round about.
    Stem { from: f32, to: f32, #[serde(default)] opposite: bool },
    /// Along the runners.
    Runner,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StalkLook {
    /// The share of the leaf's length that is stalk.
    pub share: f32,
    pub radius: f32,
    /// How far it bows down on its way, and how far the blade nods at its end, degrees.
    #[serde(default)]
    pub bend: f32,
    #[serde(default)]
    pub nod: f32,
    pub colour: Colour,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LeafletsLook {
    pub pairs: u32,
    /// One leaflet's length as a share of the leaf's.
    pub length: f32,
    /// How large the pairs are beside each other, from the first to the last. Left out: all alike.
    #[serde(default)]
    pub sizes: Vec<f32>,
    /// How far from the stalk's own way they stand, degrees.
    pub splay: f32,
    /// How large the one at the end is beside them.
    pub end: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FlowerLook {
    pub on: FlowerAt,
    pub count: u32,
    /// The growth they open at, and the growth they are over by (above 1: they stay).
    pub from: f32,
    pub to: f32,
    pub petals: u32,
    /// Rows of petals; the second lies between the first's.
    #[serde(default = "one_row")]
    pub rows: u32,
    /// Across, metres.
    pub size: f32,
    /// Half a petal's width as a share of its length.
    pub petal_width: f32,
    /// How far the petals stand up: 0 flat, 1 half upright, below 0 hanging.
    pub open: f32,
    /// How much more its innermost row stands up than its outermost, counted as `open` is. A double rose's close over its middle, 2.5;
    /// left out, 0.5.
    #[serde(default = "a_little")]
    pub inner: f32,
    /// Its petals' shape, a row of `leaf_shapes`.
    #[serde(default)]
    pub shape: Option<String>,
    #[serde(skip)]
    pub shaped: Option<Arc<Shaped>>,
    /// Of a petal without a shape: how wide it is at even steps from its foot to its tip, as shares of its widest place. Left out: an
    /// egg's.
    #[serde(default = "egg")]
    pub petal: Vec<f32>,
    /// How far a petal's two halves fold up round its middle, degrees: a tulip's broad ones close a cup so. Left out, 7.
    #[serde(default = "slightly")]
    pub cup: f32,
    /// How far a petal bows back on its way out, degrees.
    #[serde(default = "curls")]
    pub curl: f32,
    /// Its petals' colour, at their foot where they have another at their tip (`tip`).
    pub colour: Colour,
    #[serde(default)]
    pub tip: Option<Colour>,
    /// Other colours that it comes in, foot and tip: a plant has its flowers in one of them or in its own.
    #[serde(default)]
    pub others: Vec<(Colour, Colour)>,
    /// How large each is beside the others, from the first to the last. Left out: all alike.
    #[serde(default)]
    pub sizes: Vec<f32>,
    /// Which share of them is still shut, and as many again half open: along a stem the last, elsewhere any.
    #[serde(default)]
    pub shut: f32,
    /// Its middle: how wide and how high, as shares of the flower's size, and its colour.
    pub eye: (f32, f32),
    pub eye_colour: Colour,
    /// The colour of the middle's top. Left out: as its foot.
    #[serde(default)]
    pub eye_top: Option<Colour>,
    /// Its middle is a ball and its petals stand all over it: an allium's head, a clover's.
    #[serde(default)]
    pub ball: bool,
}

fn one_row() -> u32 {
    1
}

fn slightly() -> f32 {
    7.0
}

fn a_little() -> f32 {
    0.5
}

fn egg() -> Vec<f32> {
    vec![0.45, 0.95, 0.9, 0.15]
}

fn curls() -> f32 {
    16.0
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum FlowerAt {
    /// On stalks of their own from the ground, this far out and this high, metres.
    Crown { reach: f32, height: f32 },
    /// Beside the stems, between these shares of their height, this far out.
    Stem { from: f32, to: f32, reach: f32 },
    /// On stalks this high along the runners.
    Runner(f32),
    /// At the top of the stems, nodding this many degrees from upright.
    Top(f32),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FruitLook {
    pub on: FruitAt,
    pub count: u32,
    /// The growth it shows at; it swells and ripens from there to 1.
    pub from: f32,
    /// Its size when ripe, metres.
    pub length: f32,
    pub across: f32,
    /// How thick it is at even steps along its length, as shares of `across`.
    pub outline: Vec<f32>,
    pub sides: u32,
    /// How deep the furrows are between its ribs, as a share of its thickness.
    #[serde(default)]
    pub ribs: f32,
    /// How unevenly they ripen, 0 all together.
    #[serde(default)]
    pub uneven: f32,
    /// Its colour at both ends, green and ripe.
    pub unripe: (Colour, Colour),
    pub ripe: (Colour, Colour),
    /// Every other side in this colour: a watermelon's stripes.
    #[serde(default)]
    pub stripe: Option<Colour>,
    /// The bit of stem, or the silk, at its far end.
    #[serde(default)]
    pub stub: Option<Colour>,
    /// The leaves on top of it: how many, how long (metres), how wide as a share of that, and their colour.
    #[serde(default)]
    pub plume: Option<(u32, f32, f32, Colour)>,
    /// The small flowers it is made of, where it is a spike of them.
    #[serde(default)]
    pub florets: Option<FloretsLook>,
}

/// The small flowers of a lavender's spike, or the spikelets of a grass's plume: a few steps from you each is there, a kite, all round the
/// spike's middle; farther off they are the one body they make together.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FloretsLook {
    /// How many there are on one spike.
    pub count: u32,
    /// How long one is where the spike is thickest, metres, and how wide as a share of that.
    pub length: f32,
    pub width: f32,
    /// How far the lowest and the topmost point up along the spike, degrees: at 0 one stands straight out from it.
    pub rise: (f32, f32),
    /// How thick the middle is that they stand on, at its foot, as a share of one's length.
    pub middle: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum FruitAt {
    /// Upright in the ground, its lower end this far over it (below 0: under it): a carrot's shoulder.
    Ground(f32),
    /// Upright on a stalk of its own this high: a pineapple.
    Stalk { height: f32, radius: f32, colour: Colour },
    /// Out of the plant's middle, this many degrees above level: a courgette.
    Crown(f32),
    /// On thin stalks that arch this high and come down this far out: strawberries.
    Around { reach: f32, height: f32, colour: Colour },
    /// On the ground beside the runners; `lying` on its side or upright.
    Runner { lying: bool },
    /// Standing out from the stem, this many degrees above level: an ear of corn.
    Stem { from: f32, to: f32, rise: f32 },
    /// Hanging from the stems, this far out and this far down, in bunches of so many.
    Hanging { from: f32, to: f32, reach: f32, drop: f32, bunch: u32 },
    /// At the top of the stems.
    Top,
    /// One bunch on a stalk that comes out of the top of the stem, bows over and hangs down this far: so many hands of `count`
    /// fruits each, turned up from it, the last the smallest, and a bud at its end. The stalk's colour and the bud's. A banana's,
    /// each fruit of one colour (the first of `unripe` and `ripe`).
    Bunch { hands: u32, drop: f32, colour: Colour, bud: Colour },
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TasselLook {
    pub from: f32,
    pub count: u32,
    pub length: f32,
    pub colour: Colour,
}

/// How one plant is to be built.
#[derive(Debug, Clone, Copy)]
pub struct Growing {
    /// Growth, 0 to 1.
    pub t: f32,
    /// 0 healthy, 1 dead.
    pub wilt: f32,
    pub detail: Detail,
    /// How far the soil goes from the plant's foot: (least x, least z) and (most x, most z), metres. What lies
    /// on the ground stays on it.
    pub soil: ([f32; 2], [f32; 2]),
}

impl CropLook {
    /// Gives its leaves and petals the shapes they name. Returns the names that are no shape.
    pub fn take_shapes(&mut self, shapes: &HashMap<String, Arc<Shaped>>) -> Vec<String> {
        let leaves = self.leaves.iter_mut().map(|l| (&l.shape, &mut l.shaped));
        let mut unknown = Vec::new();
        for (name, shaped) in leaves.chain(self.flowers.iter_mut().map(|f| (&f.shape, &mut f.shaped))) {
            *shaped = name.as_ref().and_then(|n| shapes.get(n).cloned());
            unknown.extend(name.iter().filter(|_| shaped.is_none()).cloned());
        }
        unknown
    }

    /// Whether it is built finer still right before your eyes (`Detail::Close`): it has leaves or petals of a shape.
    pub fn finer_close_by(&self) -> bool {
        self.leaves.iter().any(|l| l.shaped.is_some() && l.torn == 0.0) || self.flowers.iter().any(|f| f.shaped.is_some() && !f.ball)
    }
}

/// How much of a plant is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    /// All of it, its leaves and petals of many small pieces: right before your eyes.
    Close,
    /// All of it.
    Whole,
    /// Farther off: fewer and broader leaves.
    Plain,
    /// Farther still: a leaf in four, and no stalk thinner than a pixel.
    Coarse,
}

/// Soil on every side.
pub const OPEN_GROUND: ([f32; 2], [f32; 2]) = ([-1.0e3; 2], [1.0e3; 2]);

/// Builds one plant of `look` with its foot at the origin. The same `seed` gives the same plant.
pub fn build_crop(b: &mut PlantMeshBuilder, look: &CropLook, growing: Growing, seed: u64) {
    let t = growing.t.clamp(0.02, 1.0);
    b.next_plant(growing.wilt);
    let mut p = Plant { b, rng: Rng::new(seed), t, g: t.sqrt(), wilt: growing.wilt.clamp(0.0, 1.0), fine: matches!(growing.detail, Detail::Close | Detail::Whole), close: growing.detail == Detail::Close, coarse: growing.detail == Detail::Coarse, own: seed as usize, soil: growing.soil, turn: 0.0, stems: Vec::new(), runners: Vec::new() };
    p.turn = p.rng.range(0.0, TAU);
    if let Some((height, radius)) = look.stake {
        p.b.set_organ(Organ::Stem);
        p.rod(&[Vec3::ZERO, Vec3::Y * height], &[radius, radius * 0.9], 5, [0.33, 0.22, 0.12]);
    }
    if let Some(stem) = &look.stem {
        p.grow_stems(stem);
    }
    if let Some(runner) = &look.runner {
        p.grow_runners(runner);
    }
    for leaves in &look.leaves {
        p.grow_leaves(leaves);
    }
    for fruit in look.fruit.iter().filter(|f| t >= f.from) {
        p.grow_fruit(fruit);
    }
    for flowers in look.flowers.iter().filter(|f| t >= f.from && t <= f.to) {
        p.grow_flowers(flowers);
    }
    if let Some(tassel) = look.tassel.as_ref().filter(|x| t >= x.from) {
        p.grow_tassel(tassel);
    }
    p.b.set_organ(Organ::Stem);
}

/// A stem or a runner as it grew: its bends, and the way it leans.
struct Stalk {
    points: Vec<Vec3>,
    towards: f32,
}

impl Stalk {
    /// The place at `share` of its length.
    fn at(&self, share: f32) -> Vec3 {
        let x = share.clamp(0.0, 1.0) * (self.points.len() - 1) as f32;
        let i = (x as usize).min(self.points.len() - 2);
        self.points[i].lerp(self.points[i + 1], x - i as f32)
    }
    fn tip(&self) -> Vec3 {
        self.points[self.points.len() - 1]
    }
    /// The way its last piece points.
    fn end_way(&self) -> Vec3 {
        (self.tip() - self.points[self.points.len() - 2]).normalize_or(Vec3::Y)
    }
}

/// One blade as it is to be built.
struct Blade<'a> {
    length: f32,
    width: f32,
    shape: Option<&'a Shaped>,
    outline: &'a [f32],
    steps: usize,
    bend: f32,
    cup: f32,
    ruffle: f32,
    /// How far its ruffle goes round from its foot to its tip, radians.
    waves: f32,
    notch: f32,
    torn: f32,
    /// A rib to be seen, half as thick as this, metres, and its colour.
    rib: Option<(f32, Colour)>,
    colour: (Colour, Colour),
}

impl Blade<'_> {
    /// Where along its middle its row `i` is.
    fn row_at(&self, i: usize) -> f32 {
        self.shape.map_or(i as f32 / self.steps as f32, |s| s.outline.rows(self.steps)[i])
    }

    /// Where on its shape a corner lies, `out` to its left edge (-1) or its right (1).
    fn spot(&self, t: f32, out: f32) -> LeafSpot {
        self.shape.map_or(LeafSpot::default(), |s| {
            let (along, across) = s.outline.spot(t, out, self.steps);
            LeafSpot { kind: s.kind, along, across }
        })
    }
}

/// One flower as it is to be built: where, the way it looks, how wide it is, its petals' colour at their foot and their tip, and its
/// stalk's green.
struct Bloom {
    at: Vec3,
    axis: Vec3,
    size: f32,
    colour: (Colour, Colour),
    green: Colour,
}

/// The value at `share` along a list of values at even steps.
fn along(list: &[f32], share: f32) -> f32 {
    match list {
        [] => 1.0,
        [only] => *only,
        _ => {
            let x = share.clamp(0.0, 1.0) * (list.len() - 1) as f32;
            let i = (x as usize).min(list.len() - 2);
            list[i] + (list[i + 1] - list[i]) * (x - i as f32)
        }
    }
}

/// How many pieces a blade `size` metres along and across together has close by.
fn pieces(size: f32, least: usize, most: usize) -> usize {
    ((size / A_PIECE_M).ceil() as usize).min(most).max(least)
}

/// How many pieces a blade so `long` and `wide`, metres, which bows by `bend` radians on its way, needs to look round from `from`
/// metres on: a bow of so much, cut into n straight pieces, stands off them by the n-th part of itself twice over.
fn smooth(long: f32, wide: f32, bend: f32, from: f32) -> usize {
    ((wide * 0.5).max(long * bend.abs() * 0.125) / (from * SHOWS)).sqrt().ceil() as usize
}

fn level(angle: f32) -> Vec3 {
    let (s, c) = sin_cos(angle);
    Vec3::new(c, 0.0, s)
}

/// The way `rise` radians above level towards `angle`.
fn way(angle: f32, rise: f32) -> Vec3 {
    let (s, c) = sin_cos(rise);
    level(angle) * c + Vec3::Y * s
}

fn mix(a: Colour, b: Colour, share: f32) -> Colour {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

/// A flower smaller than this across is a dot on a plain plant, metres: four pixels wide from where one stands.
const DOTTED_M: f32 = 0.03;
/// A stem or stalk thinner than this, half across, is left out of a coarse plant, metres.
const THIN_M: f32 = 0.006;

/// How far over the soil lies what lies on it, metres.
const ON_IT_M: f32 = 0.004;

struct Plant<'a> {
    b: &'a mut PlantMeshBuilder,
    rng: Rng,
    t: f32,
    /// How long everything is at this growth beside full grown.
    g: f32,
    wilt: f32,
    /// `Detail::Whole` or `Detail::Close`; `Detail::Close`; and `Detail::Coarse`.
    fine: bool,
    close: bool,
    coarse: bool,
    /// Which plant of its kind it is, for what a kind has several of (`FlowerLook::others`).
    own: usize,
    soil: ([f32; 2], [f32; 2]),
    /// Which way the first leaf points.
    turn: f32,
    stems: Vec<Stalk>,
    runners: Vec<Stalk>,
}

impl Plant<'_> {
    /// A value between `-by` and `by`.
    fn off(&mut self, by: f32) -> f32 {
        self.rng.range(-by, by)
    }

    /// How light this part is beside the others of its kind: no two are quite alike.
    fn shade(&mut self) -> f32 {
        self.rng.range(0.86, 1.12)
    }

    fn tint(&self, colour: Colour, shade: f32) -> Colour {
        wilted(colour.map(|c| (c * shade).min(1.0)), self.wilt)
    }

    /// `from` on the ground, moved to where a thing of this half width lies wholly on the soil.
    fn on_soil(&self, from: Vec3, half: f32) -> Vec3 {
        let hold = |v: f32, lo: f32, hi: f32| if hi - lo <= 2.0 * half { (lo + hi) * 0.5 } else { v.clamp(lo + half, hi - half) };
        let (lo, hi) = self.soil;
        Vec3::new(hold(from.x, lo[0], hi[0]), from.y, hold(from.z, lo[1], hi[1]))
    }

    /// What would go into the soil lies on it; past the edge of a bed it hangs.
    fn rest(&self, at: Vec3) -> Vec3 {
        if self.lies(at) { Vec3::new(at.x, ON_IT_M, at.z) } else { at }
    }

    /// Whether `at` is on the soil, or under it.
    fn lies(&self, at: Vec3) -> bool {
        at.y <= ON_IT_M && self.on_soil(at, 0.0) == at
    }

    /// A thin round rod through `points`, its corners shared from piece to piece.
    fn rod(&mut self, points: &[Vec3], radii: &[f32], sides: u32, colour: Colour) {
        let sides = sides.max(3);
        let first = (points[1] - points[0]).normalize_or(Vec3::Y);
        let mut side = Vec3::from(ring_basis(first.to_array()).0);
        let base = self.b.vertices.len() as u32;
        for (i, (p, r)) in points.iter().zip(radii).enumerate() {
            let before = if i > 0 { points[i] - points[i - 1] } else { Vec3::ZERO };
            let after = if i + 1 < points.len() { points[i + 1] - points[i] } else { Vec3::ZERO };
            let axis = (before.normalize_or_zero() + after.normalize_or_zero()).normalize_or(first);
            // Carried along from the ring before, so that the rod is not wrung.
            side = (side - axis * side.dot(axis)).normalize_or(side);
            let up = side.cross(axis);
            for k in 0..sides {
                let (s, c) = sin_cos(k as f32 / sides as f32 * TAU);
                let out = side * c + up * s;
                self.b.corner((*p + out * *r).to_array(), out.to_array(), colour);
            }
        }
        for ring in 0..points.len() as u32 - 1 {
            for k in 0..sides {
                let (a, c) = (base + ring * sides + k, base + ring * sides + (k + 1) % sides);
                self.b.face(a, a + sides, c + sides);
                self.b.face(a, c + sides, c);
            }
        }
    }

    fn grow_stems(&mut self, look: &StemLook) {
        const PIECES: usize = 5;
        for i in 0..look.count.max(1) {
            let towards = self.turn + i as f32 * GOLDEN;
            let share = if look.count > 1 { self.rng.range(0.5, 1.2) } else { self.rng.range(0.0, 1.2) };
            let lean = (look.lean * share).to_radians() + self.wilt * 0.3;
            let height = look.height * self.g * self.rng.range(0.88, 1.08);
            // A clump's stems stand all over its foot, the outer ones leaning farthest.
            let out = if look.count > 1 { ((i as f32 + 0.5) / look.count as f32).sqrt() } else { 1.0 };
            let lean = lean * (0.4 + 0.8 * out).min(1.0);
            let mut points = vec![level(towards) * (0.011 * look.count.saturating_sub(1).min(6) as f32 * out)];
            for j in 0..PIECES {
                let rise = FRAC_PI_2 - lean * (0.6 + 0.8 * j as f32 / PIECES as f32) + self.off(0.03);
                let step = way(towards + self.off(0.12), rise) * (height / PIECES as f32);
                points.push(points[j] + step);
            }
            let radii: Vec<f32> = (0..=PIECES).map(|j| look.radius * self.g * (1.0 - 0.65 * j as f32 / PIECES as f32)).collect();
            let colour = self.shade();
            let colour = self.tint(look.colour, colour);
            self.b.set_organ(Organ::Plain);
            // One as thick as an arm is round.
            let round: u32 = if look.radius < 0.003 { 3 } else if look.radius < 0.03 { 5 } else { 10 };
            let (sides, every) = if self.fine { (round, 1) } else { (round.div_ceil(2).max(3), PIECES) };
            let (p, r): (Vec<Vec3>, Vec<f32>) = points.iter().copied().zip(radii).step_by(every).unzip();
            // As far off as a coarse plant stands, a thin stem is no pixel wide.
            if !self.coarse || look.radius >= THIN_M {
                self.rod(&p, &r, sides, colour);
            }
            self.stems.push(Stalk { points, towards });
        }
    }

    fn grow_runners(&mut self, look: &RunnerLook) {
        const PIECES: usize = 8;
        /// What a leaf's stalk or a fruit beside a runner needs to its side.
        const EDGE_M: f32 = 0.05;
        for i in 0..look.count.max(1) {
            let mut towards = self.turn + i as f32 / look.count.max(1) as f32 * TAU + self.off(0.2);
            let mut turning = look.curl.to_radians() / PIECES as f32 * if self.rng.range(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let step = look.length * self.g / PIECES as f32;
            let mut points = vec![Vec3::Y * 0.02];
            for j in 0..PIECES {
                towards += turning + self.off(0.15);
                let lift = Vec3::Y * self.rng.range(0.015, 0.03);
                // At the edge of the soil it turns back, the way it was already turning.
                let from = Vec3::new(points[j].x, 0.0, points[j].z);
                let mut next = from + level(towards) * step;
                for _ in 0..9 {
                    if self.on_soil(next, EDGE_M).distance_squared(next) < 1.0e-8 {
                        break;
                    }
                    towards += 0.4 * turning.signum();
                    next = from + level(towards) * step;
                }
                if self.on_soil(next, EDGE_M) != next {
                    next = self.on_soil(next, EDGE_M);
                    turning = -turning;
                }
                points.push(next + lift);
            }
            let radii: Vec<f32> = (0..=PIECES).map(|j| look.radius * (1.0 - 0.5 * j as f32 / PIECES as f32)).collect();
            let shade = self.shade();
            let colour = self.tint(look.colour, shade);
            self.b.set_organ(Organ::Plain);
            self.rod(&points, &radii, if self.fine { 4 } else { 3 }, colour);
            self.runners.push(Stalk { points, towards });
        }
    }

    fn grow_leaves(&mut self, look: &LeafLook) {
        // Leaves come one after another, so a young plant has fewer.
        let share = if matches!(look.on, LeafAt::Crown(_)) { 0.35 + 0.65 * self.t } else { 0.35 + 0.65 * self.g };
        let mut count = ((look.count as f32 * share).round() as usize).max(2);
        // Farther off: fewer and broader, so that as much of the ground is green.
        let mut broad = 1.0;
        if !self.fine && count > 6 {
            let kept = if self.coarse { count.div_ceil(4).max(4) } else { (count * 3).div_ceil(5) };
            broad = count as f32 / kept as f32;
            count = kept;
        }
        for i in 0..count {
            let order = i as f32 / (count - 1) as f32;
            // The place along the stems or runners, spread evenly over them; one stem's between another's, or a clump's leaves stand in rings.
            // (Not by the golden ratio, as the stems' ways go round by it: then the leaves climb round the clump as a stair.)
            let place = |stalks: &[Stalk], n: usize| ((n / stalks.len()) as f32 + (0.5 + (n % stalks.len()) as f32 * 0.754_878).fract()) / count.div_ceil(stalks.len()) as f32;
            let (foot, towards) = match &look.on {
                LeafAt::Stem { from, to, opposite } if !self.stems.is_empty() => {
                    let (s, share) = (&self.stems[i % self.stems.len()], place(&self.stems, i));
                    let (foot, turn) = (s.at(from + (to - from) * share), s.towards);
                    // Counted up its own stem: over all of them, thirteen stems' leaves came out on nearly one side each.
                    let nth = i / self.stems.len();
                    (foot, if *opposite { turn + (nth % 2) as f32 * TAU * 0.5 + self.off(0.18) } else { turn + nth as f32 * GOLDEN })
                }
                LeafAt::Runner if !self.runners.is_empty() => {
                    let s = &self.runners[i % self.runners.len()];
                    (s.at(place(&self.runners, i)), self.rng.range(0.0, TAU))
                }
                LeafAt::Crown(ring) => {
                    let towards = self.turn + i as f32 * GOLDEN + self.off(0.15);
                    (level(towards) * (ring * (1.0 - order * 0.7)), towards)
                }
                // A leaf along a stem the crop does not have.
                LeafAt::Stem { .. } | LeafAt::Runner => continue,
            };
            let rise = look.rise.0 + (look.rise.1 - look.rise.0) * order + self.off(7.0) - self.wilt * 45.0;
            let length = look.length * self.g * along(&look.sizes, order) * self.rng.range(0.86, 1.14);
            let shade = self.shade();
            let towards_heart = |c: Colour| look.heart.map_or(c, |h| mix(c, h, order * order * 0.8));
            let foot_colour = self.tint(towards_heart(look.colour.0), shade);
            let tip_colour = self.tint(towards_heart(look.colour.1), shade);
            self.leaf(look, foot, towards, rise.to_radians(), length, broad, (foot_colour, tip_colour));
        }
    }

    /// One leaf from `foot`: its stalk, then its blade, or its leaflets.
    #[allow(clippy::too_many_arguments)]
    fn leaf(&mut self, look: &LeafLook, foot: Vec3, towards: f32, mut rise: f32, length: f32, broad: f32, colour: (Colour, Colour)) {
        let mut foot = foot;
        let mut blade_length = length;
        let mut nod = 0.0;
        let stalk_colour = look.stalk.as_ref().map_or(colour.0, |s| s.colour);
        let shade = self.shade();
        let stalk_colour = self.tint(stalk_colour, shade);
        let radius = look.stalk.as_ref().map_or(0.002, |s| s.radius) * self.g.sqrt();
        if let Some(stalk) = &look.stalk {
            let half = stalk.share * length * 0.5;
            let bend = stalk.bend.to_radians() + self.wilt * 0.5;
            let knee = self.rest(foot + way(towards, rise) * half);
            rise -= bend;
            let end = self.rest(knee + way(towards, rise) * half);
            self.b.set_organ(Organ::Plain);
            if self.fine {
                self.rod(&[foot, knee, end], &[radius, radius * 0.85, radius * 0.6], 3, stalk_colour);
            } else if !self.coarse || radius >= THIN_M {
                self.rod(&[foot, end], &[radius, radius * 0.6], 3, stalk_colour);
            }
            foot = end;
            blade_length = length - 2.0 * half;
            nod = stalk.nod.to_radians();
        }
        // A coarse leaf is a kite, no broader than it is long.
        let broad = if self.coarse { broad.min(1.0 / look.width.max(0.1)).min(2.2) } else { broad };
        // It has as many pieces as show from where it is seen so built, and no fewer than its entry says; one that is torn keeps those
        // it is torn between, and the smallest, of one, is a kite.
        let own = look.steps.max(1) as usize;
        let (long, bend, most) = look.leaflets.as_ref().map_or((blade_length, look.bend.to_radians(), LEAF_CLOSE), |set| (length * set.length, 0.35, LEAFLET_CLOSE));
        let shaped = look.shaped.is_some() && look.torn == 0.0;
        let needs = |from: f32| if shaped && own > 1 { smooth(long, look.width * length, bend, from).min(most) } else { 1 };
        let whole = needs(WHOLE_FROM_M).max(own);
        let steps = if self.coarse {
            1
        } else if self.close && shaped {
            pieces(long + look.width * length, whole, most)
        } else if self.fine {
            whole
        } else {
            // Plainer than the whole one in any case; and two pieces are no rounder than a kite.
            let plain = needs(PLAIN_FROM_M).min(whole - 1);
            own.div_ceil(2).max(if plain > 2 { plain } else { 1 })
        }
        .min(MOST_PIECES);
        let waves = look.steps as f32 * WAVE;
        let shape = look.shaped.as_deref();
        // No two alike: each a little slimmer or broader, and bowed less or more.
        let (slim, bow) = if shape.is_some() { (self.rng.range(0.88, 1.12), self.rng.range(0.75, 1.25)) } else { (1.0, 1.0) };
        let mut blade = Blade { length: blade_length, width: look.width * length * broad * slim, shape, outline: &look.outline, steps, bend: look.bend.to_radians() * bow, cup: look.cup.to_radians(), ruffle: look.ruffle, waves, notch: look.notch, torn: 0.0, rib: None, colour };
        if self.fine && look.torn > 0.0 {
            (blade.torn, blade.rib) = (look.torn, Some((radius * 0.6, stalk_colour)));
        }
        let Some(set) = &look.leaflets else {
            if self.coarse {
                // It points to where it would have come to.
                rise -= blade.bend * 0.4;
            }
            self.blade(foot, towards, rise - nod, &blade);
            return;
        };
        if self.coarse {
            // One kite where its leaflets are, as wide as they reach.
            let reach = 2.0 * set.length * length * sin(set.splay.to_radians()).max(0.4);
            (blade.width, blade.shape) = (reach.min(blade_length * 0.8), None);
            blade.outline = &[];
            self.blade(foot, towards, rise - nod - look.bend.to_radians() * 0.4, &blade);
            return;
        }
        // Farther off, half as many pairs, each half as large again.
        let (pairs, large) = if self.fine { (set.pairs.max(1), 1.0) } else { (set.pairs.div_ceil(2).max(1), if set.pairs > 1 { 1.4 } else { 1.0 }) };
        let (one, width) = (set.length * length * large, look.width * length * large * slim);
        let step = blade_length * (1.0 - 0.5 * set.length) / pairs as f32;
        blade.bend = 0.35;
        let mut stalk = vec![foot];
        for i in 0..pairs {
            let share = (i as f32 + 0.5) / pairs as f32;
            let size = along(&set.sizes, share);
            let here = rise - look.bend.to_radians() * share;
            let at = stalk[i as usize];
            (blade.length, blade.width) = (one * size, width * size);
            for side in [-1.0, 1.0] {
                let turned = towards + side * set.splay.to_radians() + self.off(0.15);
                let tilt = here - nod * 0.6 + self.off(0.1);
                self.blade(at, turned, tilt, &blade);
            }
            stalk.push(self.rest(at + way(towards, here) * step));
        }
        let radii: Vec<f32> = (0..stalk.len()).map(|i| radius * (0.6 - 0.25 * i as f32 / pairs as f32)).collect();
        self.b.set_organ(Organ::Plain);
        self.rod(&stalk, &radii, 3, stalk_colour);
        (blade.length, blade.width) = (one * set.end, width * set.end);
        self.blade(stalk[stalk.len() - 1], towards, rise - look.bend.to_radians() - nod * 0.6, &blade);
    }

    /// A blade from `foot`, starting `rise` radians above level towards `towards` and bowing down on its way: a
    /// middle and two edges, seen from both sides.
    fn blade(&mut self, foot: Vec3, towards: f32, rise: f32, k: &Blade) {
        self.b.next_leaf();
        let across = level(towards).cross(Vec3::Y);
        // The same for a plant however finely it is built.
        let ruffled = if k.ruffle > 0.0 { self.rng.range(0.0, TAU) } else { 0.0 };
        if k.steps == 1 {
            // The smallest leaflets: four corners a side.
            let ahead = way(towards, if self.lies(foot) { rise.max(0.0) } else { rise });
            let at = k.shape.map_or(0.45, |s| s.outline.widest());
            let spots = [k.spot(0.0, 0.0), k.spot(at, 1.0), k.spot(1.0, 0.0), k.spot(at, -1.0)];
            self.kite(foot, ahead, across, (k.length, k.width, k.cup), at, k.colour.1, spots);
            return;
        }
        // [left edge, middle, right edge] at each step, and the way the blade faces there.
        let mut rows: Vec<([Vec3; 3], [Vec3; 3])> = Vec::with_capacity(k.steps + 1);
        let mut middle = foot;
        for i in 0..=k.steps {
            let u = k.row_at(i);
            // Bent little at its foot and more and more towards its tip, until it hangs. Where it has come down on the soil it
            // goes on along it.
            middle = self.rest(middle);
            let lowest = if self.lies(middle) { 0.0 } else { -1.5 };
            let tilt = |u: f32| (rise - k.bend * u * u.sqrt()).max(lowest);
            let ahead = way(towards, tilt(u));
            let up = across.cross(ahead);
            let notch = if i % 2 == 1 { 1.0 - k.notch } else { 1.0 };
            let wide = k.shape.map_or_else(|| along(k.outline, u), |s| s.outline.wide(u, k.steps));
            let back = k.shape.map_or(0.0, |s| s.outline.back(u)) * k.length;
            let half = wide * k.width * 0.5 * notch;
            let edge = |side: f32, phase: f32| {
                // Where it is narrow its edges lie flat, or the two would part at its tip.
                let ruffle = k.ruffle * k.width * sin(ruffled + u * k.waves + phase) * (u * 3.0).min(wide * 2.0).min(1.0);
                middle + across * (side * half * cos(k.cup)) + up * (half * sin(k.cup) + ruffle) - ahead * back
            };
            rows.push(([edge(-1.0, 1.7), middle, edge(1.0, 0.0)].map(|p| self.rest(p)), [up; 3]));
            if i < k.steps {
                // On to the next row in short steps, so that a blade of few pieces comes to the same places as one of many.
                let on = k.row_at(i + 1) - u;
                let short = (on * 12.0).ceil().max(1.0) as usize;
                for j in 0..short {
                    middle += way(towards, tilt(u + on * (j as f32 + 0.5) / short as f32)) * (k.length * on / short as f32);
                }
            }
        }
        // An edge faces square to the way across to it and the way along it.
        for i in 0..rows.len() {
            let (before, after) = (rows[i.saturating_sub(1)].0, rows[(i + 1).min(k.steps)].0);
            let ([left, middle, right], [up, ..]) = rows[i];
            let facing = |edge: Vec3, side: f32, run: Vec3| {
                let n = ((edge - middle) * side).cross(run).normalize_or(up);
                // Beside the stalk of a heart the edge runs back the way it came out: there it faces as the middle does.
                if (edge - middle).length_squared() > 1.0e-10 && (k.shape.is_none() || n.dot(up) > 0.35) { n } else { up }
            };
            let (l, r) = (facing(left, -1.0, after[0] - before[0]), facing(right, 1.0, after[2] - before[2]));
            rows[i].1 = [l, (l + r).normalize_or(up), r];
        }
        if let Some((thick, colour)) = k.rib {
            // Under the blade, as a rib is: its upper side is the blade's middle.
            let ribs: Vec<Vec3> = rows.iter().map(|(p, up)| p[1] - up[1] * (thick * 0.6)).collect();
            let radii: Vec<f32> = (0..=k.steps).map(|i| thick * (1.0 - 0.85 * i as f32 / k.steps as f32)).collect();
            self.b.set_organ(Organ::Plain);
            self.rod(&ribs, &radii, 4, colour);
            self.b.set_organ(Organ::Leaf);
        }
        if k.torn > 0.0 {
            self.ribbons(&rows, k);
            return;
        }
        let one_colour = k.colour.0 == k.colour.1;
        for front in [true, false] {
            let turn = if front { 1.0 } else { -1.0 };
            let row = |b: &mut PlantMeshBuilder, i: usize, colour: Colour| -> [u32; 3] {
                std::array::from_fn(|c| b.leaf_corner(rows[i].0[c].to_array(), (rows[i].1[c] * turn).to_array(), colour, k.spot(k.row_at(i), c as f32 - 1.0)))
            };
            let mut shared = None;
            for i in 0..k.steps {
                // Corners are of one colour, so a piece of another colour has its own.
                let colour = mix(k.colour.0, k.colour.1, (k.row_at(i) + k.row_at(i + 1)) * 0.5);
                let near = shared.take().unwrap_or_else(|| row(self.b, i, colour));
                let far = row(self.b, i + 1, colour);
                self.piece(near, far, front);
                if one_colour {
                    shared = Some(far);
                }
            }
        }
    }

    /// A torn blade (`LeafLook::torn`) between its `rows`: from one tear to the next its pieces hang together, each ribbon
    /// swung down about the rib its own way, with a gap at the edge where it is torn.
    fn ribbons(&mut self, rows: &[([Vec3; 3], [Vec3; 3])], k: &Blade) {
        /// How far a ribbon may swing down, radians, and how wide a tear is at the edge, as a share of one piece.
        const SWING: f32 = 1.0;
        const GAP: f32 = 0.35;
        for (edge, side) in [(0, -1.0f32), (2, 1.0)] {
            let mut swing = self.rng.range(0.0, 0.25);
            let mut near_gap = 0.0;
            for i in 0..k.steps {
                let torn = i + 1 < k.steps && self.rng.range(0.0, 1.0) < k.torn;
                let far_gap = if torn { GAP * self.rng.range(0.3, 1.0) } else { 0.0 };
                let (a, b) = (&rows[i], &rows[i + 1]);
                let (s, c) = sin_cos(swing);
                let swung = |row: &([Vec3; 3], [Vec3; 3])| {
                    let out = row.0[edge] - row.0[1];
                    row.0[1] + out * c - row.1[1] * (out.length() * s)
                };
                let (ea, eb) = (swung(a), swung(b));
                let corners = [a.0[1], ea.lerp(eb, near_gap), eb.lerp(ea, far_gap), b.0[1]].map(|p| self.rest(p));
                let square = (corners[2] - corners[0]).cross(corners[3] - corners[1]) * side;
                let up = square.normalize_or(a.1[1]);
                let colour = mix(k.colour.0, k.colour.1, (i as f32 + 0.5) / k.steps as f32);
                let spots = [(i, 0.0), (i, side), (i + 1, side), (i + 1, 0.0)].map(|(i, out)| k.spot(k.row_at(i), out));
                for turn in [1.0, -1.0f32] {
                    let q: [u32; 4] = std::array::from_fn(|c| self.b.leaf_corner(corners[c].to_array(), (up * turn).to_array(), colour, spots[c]));
                    for f in [[0, 1, 2], [0, 2, 3]] {
                        // The left half goes round the other way.
                        if side * turn > 0.0 {
                            self.b.face(q[f[0]], q[f[1]], q[f[2]]);
                        } else {
                            self.b.face(q[f[0]], q[f[2]], q[f[1]]);
                        }
                    }
                }
                near_gap = far_gap;
                if torn {
                    swing = self.rng.range(0.0, SWING) * k.torn.sqrt();
                }
            }
        }
    }

    /// The four faces between two rows of a blade.
    fn piece(&mut self, near: [u32; 3], far: [u32; 3], front: bool) {
        for f in [[near[1], near[2], far[2]], [near[1], far[2], far[1]], [near[1], far[1], far[0]], [near[1], far[0], near[0]]] {
            if front {
                self.b.face(f[0], f[1], f[2]);
            } else {
                self.b.face(f[0], f[2], f[1]);
            }
        }
    }

    /// A body turned about `axis` from `foot`: `thick` is half its width at even steps along `length`.
    /// `closed`: whether its near end is, as an end in the ground need not be.
    #[allow(clippy::too_many_arguments)]
    fn turned(&mut self, foot: Vec3, axis: Vec3, length: f32, thick: &[f32], sides: u32, ribs: f32, colour: (Colour, Colour), stripe: Option<Colour>, closed: bool) {
        let sides = sides.max(3);
        let pieces = thick.len() - 1;
        let axis = axis.normalize_or(Vec3::Y);
        let (side, up) = ring_basis(axis.to_array());
        let (side, up) = (Vec3::from(side), Vec3::from(up));
        let out = |k: u32| {
            let (s, c) = sin_cos(k as f32 / sides as f32 * TAU);
            side * c + up * s
        };
        let step = length / pieces as f32;
        let place = |i: usize, k: u32| foot + axis * (step * i as f32) + out(k) * (thick[i] * if k % 2 == 1 { 1.0 - ribs } else { 1.0 });
        let facing = |i: usize, k: u32| {
            let (a, b) = (i.saturating_sub(1), (i + 1).min(pieces));
            (out(k) - axis * ((thick[b] - thick[a]) / (step * (b - a) as f32))).normalize_or(axis)
        };
        let one_colour = colour.0 == colour.1 && stripe.is_none();
        let ring = |b: &mut PlantMeshBuilder, i: usize, c: Colour| -> Vec<u32> { (0..sides).map(|k| b.corner(place(i, k).to_array(), facing(i, k).to_array(), c)).collect() };
        let mut near = if one_colour { ring(self.b, 0, colour.0) } else { Vec::new() };
        for i in 0..pieces {
            let c = mix(colour.0, colour.1, (i as f32 + 0.5) / pieces as f32);
            if let Some(stripe) = stripe {
                for k in 0..sides {
                    let c = if k % 2 == 1 { stripe } else { c };
                    let q = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)].map(|(i, k)| self.b.corner(place(i, k).to_array(), facing(i, k).to_array(), c));
                    self.b.face(q[0], q[1], q[2]);
                    self.b.face(q[0], q[2], q[3]);
                }
                continue;
            }
            if !one_colour {
                near = ring(self.b, i, c);
            }
            let far = ring(self.b, i + 1, c);
            for k in 0..sides as usize {
                let next = (k + 1) % sides as usize;
                self.b.face(near[k], far[k], far[next]);
                self.b.face(near[k], far[next], near[next]);
            }
            near = far;
        }
        // Its ends, where it does not run to a point.
        for (i, way, c, on) in [(0, -axis, colour.0, closed), (pieces, axis, colour.1, true)] {
            if !on || thick[i] < 0.002 {
                continue;
            }
            let middle = self.b.corner((foot + axis * (step * i as f32)).to_array(), way.to_array(), c);
            let rim: Vec<u32> = (0..sides).map(|k| self.b.corner(place(i, k).to_array(), way.to_array(), c)).collect();
            for k in 0..sides as usize {
                let next = (k + 1) % sides as usize;
                if i == 0 {
                    self.b.face(middle, rim[k], rim[next]);
                } else {
                    self.b.face(middle, rim[next], rim[k]);
                }
            }
        }
    }

    /// A bunch in hands on one hanging stalk (`FruitAt::Bunch`).
    fn grow_bunch(&mut self, look: &FruitLook, ripe: f32, hands: u32, drop: f32, colour: Colour, bud: Colour) {
        let Some((top, towards)) = self.stems.first().map(|s| (s.tip(), s.towards)) else { return };
        let size = 0.45 + 0.55 * ripe;
        let out = level(towards);
        let reach = drop * 0.6 * size;
        let bow = top + out * reach - Vec3::Y * (reach * 0.35);
        let end = bow + out * (reach * 0.12) - Vec3::Y * (drop * size);
        let thick = look.across * 0.5;
        let (stalk, purple) = (self.tint(colour, 1.0), self.tint(bud, 1.0));
        self.b.set_organ(Organ::Plain);
        self.rod(&[top - Vec3::Y * 0.05, top + out * (reach * 0.5) + Vec3::Y * (reach * 0.2), bow, end], &[thick * 1.1, thick, thick * 0.9, thick * 0.5], 5, stalk);
        // Farther off, a third of the fruits, each broader, straight from its foot to its tip.
        let (count, broad, pieces) = if self.fine { (look.count, 1.0, look.outline.len() - 1) } else { (look.count.div_ceil(3), 1.7, 2) };
        for h in 0..hands {
            let order = (h as f32 + 0.5) / hands as f32;
            let at = bow.lerp(end, order * 0.8);
            let towards = towards + h as f32 * GOLDEN;
            let own = size * (1.0 - 0.35 * order);
            // The first hands ripen first.
            let ripe = (ripe - order * look.uneven).clamp(0.0, 1.0);
            for i in 0..count {
                // A fan of two thirds of the way round, every other fruit in the row above.
                let fan = (i as f32 + 0.5) / count as f32 - 0.5;
                let row = (i % 2) as f32;
                let round = towards + fan * 0.66 * TAU;
                let step = look.length * own * self.rng.range(0.9, 1.1) / pieces as f32;
                let mut points = vec![at + level(round) * (thick * 0.8) + Vec3::Y * (row * thick * 1.2)];
                for k in 0..pieces {
                    // It grows out from the stalk and turns up towards the light.
                    let rise = 0.1 + 0.3 * row + 1.2 * (k as f32 + 0.5) / pieces as f32;
                    points.push(points[k] + way(round, rise) * step);
                }
                let radii: Vec<f32> = (0..=pieces).map(|k| along(&look.outline, k as f32 / pieces as f32) * thick * own * broad).collect();
                let shade = self.shade();
                let colour = self.tint(mix(look.unripe.0, look.ripe.0, ripe), shade);
                self.b.set_organ(Organ::Fruit);
                self.rod(&points, &radii, if self.fine { look.sides } else { 3 }, colour);
            }
        }
        self.b.set_organ(Organ::Plain);
        let bud = drop * 0.36;
        self.turned(end + Vec3::Y * 0.01, -Vec3::Y + out * 0.15, bud, &[thick * 0.6, bud * 0.26, bud * 0.22, 0.001], if self.fine { 7 } else { 4 }, 0.0, (purple, purple), None, true);
    }

    fn grow_fruit(&mut self, look: &FruitLook) {
        let ripe = ((self.t - look.from) / (1.0 - look.from).max(0.05)).clamp(0.0, 1.0);
        if let FruitAt::Bunch { hands, drop, colour, bud } = &look.on {
            self.grow_bunch(look, ripe, *hands, *drop, *colour, *bud);
            return;
        }
        let sides = if self.coarse { 3 } else if self.fine { look.sides } else { look.sides.div_ceil(2).max(4) };
        for i in 0..look.count {
            let size = (0.45 + 0.55 * ripe) * self.rng.range(0.85, 1.15);
            let (length, thick) = (look.length * size, look.across * 0.5 * size);
            let round = self.turn + i as f32 * GOLDEN;
            // Spread evenly along the stems it may be on.
            let spread = |from: f32, to: f32| from + (to - from) * if look.count > 1 { i as f32 / (look.count - 1) as f32 } else { 0.5 };
            let mut bunch = 1;
            let (foot, axis) = match &look.on {
                FruitAt::Ground(lift) => (Vec3::Y * *lift, Vec3::new(self.off(0.06), 1.0, self.off(0.06))),
                FruitAt::Stalk { height, radius, colour } => {
                    let foot = Vec3::Y * (height * self.g);
                    let shade = self.shade();
                    let colour = self.tint(*colour, shade);
                    self.b.set_organ(Organ::Plain);
                    self.rod(&[Vec3::ZERO, foot], &[*radius, radius * 0.85], 5, colour);
                    (foot, Vec3::new(self.off(0.05), 1.0, self.off(0.05)))
                }
                FruitAt::Crown(rise) => (level(round) * 0.04 + Vec3::Y * thick, way(round, rise.to_radians())),
                FruitAt::Around { reach, height, colour } => {
                    let reach = reach * self.g * self.rng.range(0.75, 1.25);
                    let arch = level(round) * (reach * 0.6) + Vec3::Y * (height * self.g);
                    let foot = level(round) * reach + Vec3::Y * (length * self.rng.range(1.0, 1.4));
                    let shade = self.shade();
                    let colour = self.tint(*colour, shade);
                    self.b.set_organ(Organ::Plain);
                    self.rod(&[Vec3::ZERO, arch, foot], &[0.0018, 0.0015, 0.0012], 3, colour);
                    (foot, level(round) * self.rng.range(0.0, 0.9) - Vec3::Y)
                }
                FruitAt::Runner { lying } if !self.runners.is_empty() => {
                    let share = self.rng.range(0.5, 0.85);
                    let s = &self.runners[i as usize % self.runners.len()];
                    let (beside, along) = (s.at(share), level(s.towards));
                    let beside = beside + Vec3::new(self.off(0.05), 0.0, self.off(0.05));
                    if *lying {
                        let middle = self.on_soil(Vec3::new(beside.x, thick * 0.92, beside.z), length * 0.5);
                        (middle - along * (length * 0.5), along)
                    } else {
                        let middle = self.on_soil(Vec3::new(beside.x, -0.01, beside.z), thick);
                        (middle, Vec3::new(self.off(0.12), 1.0, self.off(0.12)))
                    }
                }
                FruitAt::Stem { from, to, rise } if !self.stems.is_empty() => {
                    let s = &self.stems[i as usize % self.stems.len()];
                    let round = s.towards + i as f32 * GOLDEN;
                    (s.at(spread(*from, *to)) + level(round) * 0.008, way(round, rise.to_radians()))
                }
                FruitAt::Hanging { from, to, reach, drop, bunch: many } if !self.stems.is_empty() => {
                    let s = &self.stems[i as usize % self.stems.len()];
                    let node = s.at(spread(*from, *to));
                    let end = node + level(s.towards + i as f32 * GOLDEN) * *reach - Vec3::Y * *drop;
                    let shade = self.shade();
                    let colour = self.tint([0.12, 0.2, 0.06], shade);
                    self.b.set_organ(Organ::Plain);
                    self.rod(&[node, end], &[0.002, 0.0015], 3, colour);
                    bunch = (*many).max(1);
                    (end, -Vec3::Y)
                }
                FruitAt::Top if !self.stems.is_empty() => {
                    let s = &self.stems[i as usize % self.stems.len()];
                    (s.tip(), s.end_way())
                }
                // On a stem the crop does not have.
                _ => continue,
            };
            for one in 0..bunch {
                // Those of a bunch hang close round its stalk, each below the last.
                let foot = if bunch > 1 {
                    let round = self.rng.range(0.0, TAU);
                    foot + level(round) * (thick * 0.9) + Vec3::Y * (thick * 0.9 - one as f32 * thick * 1.1)
                } else {
                    foot
                };
                let ripe = (ripe + self.rng.range(-0.65, 0.35) * look.uneven).clamp(0.0, 1.0);
                let colour = (self.tint(mix(look.unripe.0, look.ripe.0, ripe), 1.0), self.tint(mix(look.unripe.1, look.ripe.1, ripe), 1.0));
                let stripe = look.stripe.map(|c| self.tint(c, 1.0));
                let widths: Vec<f32> = if self.coarse {
                    [0.0, 0.5, 1.0].map(|s| along(&look.outline, s) * thick).to_vec()
                } else if !self.fine && thick < SPIKE_M && look.outline.len() > 4 {
                    // A lavender's whorls are not seen from a few steps off: about as thick as they are on the whole.
                    let around = |s: f32| [s - 0.15, s, s + 0.15].map(|s| along(&look.outline, s)).into_iter().fold(0.0, f32::max) * 0.85;
                    [along(&look.outline, 0.0), around(0.35), around(0.7), along(&look.outline, 1.0)].map(|w| w * thick).to_vec()
                } else {
                    look.outline.iter().map(|w| w * thick).collect()
                };
                if let Some(florets) = &look.florets {
                    // Drawn or not, so that the next spike is as large either way.
                    let own = self.rng.range(0.0, TAU);
                    if self.fine {
                        self.grow_florets(foot, axis.normalize_or(Vec3::Y), length, size, &look.outline, florets, colour, own);
                        continue;
                    }
                }
                let in_the_ground = matches!(look.on, FruitAt::Ground(_));
                self.b.set_organ(Organ::Fruit);
                self.turned(foot, axis, length, &widths, sides, look.ribs, colour, stripe, !in_the_ground);
                let axis = axis.normalize_or(Vec3::Y);
                let end = foot + axis * length;
                if let Some(stub) = look.stub.filter(|_| !self.coarse) {
                    let stub = self.tint(stub, 1.0);
                    self.b.set_organ(Organ::Plain);
                    self.rod(&[end - axis * (length * 0.05), end + axis * (length * 0.15) + Vec3::new(0.02, 0.0, 0.01) * size], &[thick * 0.12, thick * 0.09], 4, stub);
                }
                if let Some((count, long, wide, colour)) = look.plume.filter(|_| !self.coarse) {
                    let outline = [1.0, 0.8, 0.45, 0.05];
                    for leaf in 0..count {
                        let colour = self.tint(colour, 1.0);
                        let blade = Blade { length: long * size, width: long * wide, shape: None, outline: &outline, steps: if self.fine { 3 } else { 1 }, bend: 0.44, cup: 0.4, ruffle: 0.0, waves: 0.0, notch: 0.0, torn: 0.0, rib: None, colour: (colour, colour) };
                        let rise = (35.0 + 50.0 * leaf as f32 / count as f32).to_radians();
                        self.blade(end - axis * (length * 0.04), leaf as f32 * GOLDEN, rise, &blade);
                    }
                }
            }
        }
    }

    /// A spike's flowers one by one on their thin middle, from `foot` along `axis` as long as `length`: each a golden angle on from the last, so
    /// that they stand on all its sides, and as long as `outline` has the spike wide there. `own` is the way of the first, radians, and what no
    /// two spikes have alike.
    #[allow(clippy::too_many_arguments)]
    fn grow_florets(&mut self, foot: Vec3, axis: Vec3, length: f32, size: f32, outline: &[f32], look: &FloretsLook, colour: (Colour, Colour), own: f32) {
        /// How far each half of one is folded up, radians.
        const CUP: f32 = 0.42;
        /// How far each is turned about its own length, degrees, one to the left and the next to the right: lying flat they showed you their
        /// edges, and a spike in flower looked bare.
        const ROLL: f32 = 48.0;
        self.b.set_organ(Organ::Plain);
        let middle = mix(colour.0, colour.1, 0.3).map(|c| c * 0.55);
        let thick = (look.length * look.middle).max(0.001) * size;
        self.rod(&[foot, foot + axis * length], &[thick, thick * 0.4], 3, middle);
        let (side, up) = ring_basis(axis.to_array());
        let (side, up) = (Vec3::from(side), Vec3::from(up));
        let mut rng = Rng::new(u64::from(own.to_bits()));
        self.b.set_organ(Organ::Leaf);
        for n in 0..look.count {
            let share = (n as f32 + 0.5) / look.count as f32;
            let (s, c) = sin_cos(own + n as f32 * GOLDEN);
            let out = side * c + up * s;
            let (s, c) = sin_cos((look.rise.0 + (look.rise.1 - look.rise.0) * share + rng.range(-9.0, 9.0)).to_radians());
            let long = look.length * size * along(outline, share) * rng.range(0.82, 1.18);
            let shade = rng.range(0.78, 1.25);
            let colour = mix(colour.0, colour.1, share).map(|c| (c * shade).min(1.0));
            let (ahead, across) = (out * c + axis * s, out.cross(axis));
            let (s, c) = sin_cos((if n % 2 == 0 { ROLL } else { -ROLL } + rng.range(-18.0, 18.0)).to_radians());
            self.kite(foot + axis * (length * share), ahead, across * c + across.cross(ahead) * s, (long, long * look.width, CUP), 0.45, colour, [LeafSpot::default(); 4]);
        }
    }

    /// The smallest blade, four corners a side: from `foot` the way `ahead`, `across` square to it; how long and how wide it is and how far
    /// each half is folded up, radians; widest `at` this share of its length. `spots`: where its foot, its right corner, its tip and its left
    /// one are on its shape.
    #[allow(clippy::too_many_arguments)]
    fn kite(&mut self, foot: Vec3, ahead: Vec3, across: Vec3, (long, wide, cup): (f32, f32, f32), at: f32, colour: Colour, spots: [LeafSpot; 4]) {
        let up = across.cross(ahead);
        let widest = foot + ahead * (long * at) + up * (wide * 0.5 * sin(cup));
        let half = across * (wide * 0.5 * cos(cup));
        let corners = [foot, widest + half, foot + ahead * long, widest - half];
        for (normal, faces) in [(up, [[0, 1, 2], [0, 2, 3]]), (-up, [[0, 2, 1], [0, 3, 2]])] {
            let c: [u32; 4] = std::array::from_fn(|n| self.b.leaf_corner(corners[n].to_array(), normal.to_array(), colour, spots[n]));
            for f in faces {
                self.b.face(c[f[0]], c[f[1]], c[f[2]]);
            }
        }
    }

    fn grow_flowers(&mut self, look: &FlowerLook) {
        // One of the colours it comes in, for all of this plant.
        let own = (look.colour, look.tip.unwrap_or(look.colour));
        let colour = match self.own % (look.others.len() + 1) {
            0 => own,
            n => look.others[n - 1],
        };
        // Coarse, one in three where there are many, each as large as those it stands for.
        let (every, large) = if self.coarse && look.count > 6 { (3, 1.6) } else { (1, 1.0) };
        for i in (0..look.count).step_by(every) {
            let round = self.turn + i as f32 * GOLDEN + self.off(0.3);
            let spread = |from: f32, to: f32| from + (to - from) * if look.count > 1 { i as f32 / (look.count - 1) as f32 } else { 0.5 };
            let green = self.shade();
            let green = self.tint([0.12, 0.2, 0.06], green);
            // Where its stalk comes from, where it opens, and the way it looks.
            let (from, at, axis) = match &look.on {
                FlowerAt::Crown { reach, height } => {
                    let at = level(round) * (reach * self.rng.range(0.6, 1.4)) + Vec3::Y * (height * self.g * self.rng.range(0.85, 1.15));
                    (Vec3::ZERO, at, level(round) * 0.5 + Vec3::Y)
                }
                FlowerAt::Stem { from, to, reach } if !self.stems.is_empty() => {
                    let s = &self.stems[i as usize % self.stems.len()];
                    let node = s.at(spread(*from, *to));
                    (node, node + level(round) * *reach + Vec3::Y * (reach * 0.4), level(round) + Vec3::Y * 0.5)
                }
                FlowerAt::Runner(height) if !self.runners.is_empty() => {
                    let share = self.rng.range(0.25, 0.85);
                    let node = self.runners[i as usize % self.runners.len()].at(share);
                    (node, node + Vec3::new(self.off(0.04), height * self.rng.range(0.8, 1.2), self.off(0.04)), Vec3::new(self.off(0.4), 1.0, self.off(0.4)))
                }
                FlowerAt::Top(nod) if !self.stems.is_empty() => {
                    let s = &self.stems[i as usize % self.stems.len()];
                    let axis = if *nod > 0.0 { way(s.towards, FRAC_PI_2 - nod.to_radians()) } else { s.end_way() };
                    (s.tip(), s.tip() + axis * 0.01, axis)
                }
                // On a stem the crop does not have.
                _ => continue,
            };
            self.b.set_organ(Organ::Plain);
            if from.distance_squared(at) > 0.0004 && !self.coarse {
                self.rod(&[from, at], &[0.0018, 0.0013], 3, green);
            }
            let order = if look.count > 1 { i as f32 / (look.count - 1) as f32 } else { 0.5 };
            // How far from the last ones to open.
            let late = if matches!(look.on, FlowerAt::Stem { .. }) { 1.0 - order } else { self.rng.range(0.0, 1.0) };
            let size = look.size * along(&look.sizes, order) * self.rng.range(0.9, 1.1) * large;
            let bloom = Bloom { at, axis: axis.normalize_or(Vec3::Y), size, colour: (self.tint(colour.0, 1.0), self.tint(colour.1, 1.0)), green };
            if self.coarse {
                self.dot(&bloom);
            } else if late < look.shut {
                self.bud(&bloom);
            } else if !self.fine && size < DOTTED_M {
                self.dot(&bloom);
            } else {
                self.flower(look, &bloom, late < look.shut * 2.0);
            }
        }
    }

    /// A flower as a dot of its petals' colour: a point over its widest, four faces.
    fn dot(&mut self, k: &Bloom) {
        self.b.set_organ(Organ::Leaf);
        let (side, up) = ring_basis(k.axis.to_array());
        let (side, up) = (Vec3::from(side) * (k.size * 0.5), Vec3::from(up) * (k.size * 0.5));
        let colour = mix(k.colour.0, k.colour.1, 0.6);
        let top = k.at + k.axis * (k.size * 0.3);
        let rim = [side, up, -side, -up];
        for n in 0..4 {
            let (a, b) = (rim[n], rim[(n + 1) % 4]);
            let normal = (k.axis + (a + b) * (0.5 / k.size)).normalize_or(k.axis);
            let c = [k.at + a, k.at + b, top].map(|p| self.b.corner(p.to_array(), normal.to_array(), colour));
            if a.cross(b).dot(k.axis) > 0.0 {
                self.b.face(c[0], c[1], c[2]);
            } else {
                self.b.face(c[0], c[2], c[1]);
            }
        }
    }

    /// One still shut: a green cup, and the petals' colour out of its top.
    fn bud(&mut self, k: &Bloom) {
        let (long, thick) = (k.size * 0.45, k.size * 0.13);
        let sides = if self.fine { 5 } else { 3 };
        self.b.set_organ(Organ::Plain);
        self.turned(k.at - k.axis * (long * 0.1), k.axis, long * 0.6, &[thick * 0.4, thick, thick * 0.95], sides, 0.0, (k.green, k.green), None, false);
        self.b.set_organ(Organ::Leaf);
        self.turned(k.at + k.axis * (long * 0.5), k.axis, long * 0.5, &[thick * 0.85, thick * 0.6, 0.001], sides, 0.0, (k.colour.1, k.colour.1), None, false);
    }

    /// An open one, or one still `half` open.
    fn flower(&mut self, look: &FlowerLook, k: &Bloom, half: bool) {
        /// Smaller than this across, a petal is too narrow to have an outline, metres.
        const OUTLINED_M: f32 = 0.028;
        /// Built this far over the ground, so that nothing of it lies on the soil (`rest`), and then put in its place.
        const HIGH: Vec3 = Vec3::new(0.0, 10.0, 0.0);
        let size = if half { k.size * 0.8 } else { k.size };
        let outlined = self.fine && size >= OUTLINED_M;
        let first = self.b.vertices.len();
        let (rows, petals) = if self.fine { (look.rows, look.petals) } else { (1, look.petals.min(8)) };
        let kite = [0.45, 1.0, 0.1];
        if look.ball {
            self.ball(look, k, size, HIGH);
        }
        for row in 0..if look.ball { 0 } else { rows } {
            // The rows inside are shorter and stand up more.
            let inner = row as f32 / rows.max(1) as f32;
            let long = size * 0.5 * (1.0 - 0.45 * inner);
            let rise = if half { 1.15 } else { crate::det_math::atan2(look.open + look.inner * inner, 1.0) };
            for n in 0..petals {
                let towards = (n as f32 + 0.5 * row as f32) / petals as f32 * TAU + if outlined { self.off(0.06) } else { 0.0 };
                // Its foot is under the middle, or a ring of gaps would show round it.
                let foot = HIGH + level(towards) * (long * 0.12).min(look.eye.0 * size * 0.8);
                let wide = look.petal_width * 2.0 * long * look.petals as f32 / petals as f32;
                let shade = if outlined { self.rng.range(0.93, 1.05) } else { 1.0 };
                let light = |c: Colour| c.map(|v| (v * shade).min(1.0));
                let mut petal = Blade { length: long * 0.92, width: wide, shape: look.shaped.as_deref(), outline: &kite, steps: 1, bend: 0.0, cup: look.cup.to_radians(), ruffle: 0.0, waves: 0.0, notch: 0.0, torn: 0.0, rib: None, colour: (k.colour.0, mix(k.colour.0, k.colour.1, 0.6)) };
                let tilt = rise + if outlined { self.off(0.08) } else { 0.0 };
                if outlined {
                    // One that is of another colour at its tip has more pieces, each being of one.
                    let least = if look.tip.is_some() { 4 } else { 3 };
                    let steps = if look.shaped.is_none() { look.petal.len().saturating_sub(1).max(2) } else {
                        let whole = smooth(long, wide, look.curl.to_radians(), WHOLE_FROM_M).clamp(2, PETAL_CLOSE);
                        if self.close { pieces(long + wide, least.max(whole), PETAL_CLOSE) } else { whole }
                    };
                    // The innermost of a double flower bow in over its heart instead of back, and are deeper in colour.
                    (petal.outline, petal.steps, petal.bend) = (&look.petal, steps, look.curl.to_radians() * (1.0 - 0.9 * inner * look.inner));
                    petal.colour = (light(k.colour.0), light(mix(k.colour.1, k.colour.0, (0.35 * inner * look.inner).min(1.0))));
                }
                self.blade(foot, towards, tilt, &petal);
            }
        }
        let (wide, high) = (look.eye.0 * size, look.eye.1 * size);
        let foot = self.tint(look.eye_colour, 1.0);
        let top = self.tint(look.eye_top.unwrap_or(look.eye_colour), 1.0);
        self.b.set_organ(Organ::Plain);
        let dome: &[f32] = match (look.ball, outlined) {
            (true, _) => &[0.25, 0.87, 1.0, 0.87, 0.04],
            (false, true) => &[0.8, 1.0, 0.8, 0.04],
            (false, false) => &[1.0, 0.9, 0.05],
        };
        let dome: Vec<f32> = dome.iter().map(|w| w * wide).collect();
        let sides = if !self.fine { 4 } else if wide > 0.03 { 10 } else { 6 };
        self.turned(HIGH - Vec3::Y * (size * 0.02), Vec3::Y, high, &dome, sides, 0.0, (foot, top), None, false);
        // To where it grows, looking the way it looks.
        let turn = glam::Quat::from_rotation_arc(Vec3::Y, k.axis);
        for v in &mut self.b.vertices[first..] {
            v.position = (k.at + turn * (Vec3::from(v.position) - HIGH)).to_array();
            v.turn_to(turn * v.direction());
        }
    }

    /// The petals all over a ball, one row round about after the other as the seeds of a sunflower lie: each from its own place on the
    /// ball, half laid down on it, so that the edge is rough and the ball shows between.
    fn ball(&mut self, look: &FlowerLook, k: &Bloom, size: f32, middle: Vec3) {
        /// How far under the ball's own middle they begin, as a share of its half: the stem comes in below.
        const FROM: f32 = -0.75;
        let (round, high) = (look.eye.0 * size, look.eye.1 * size);
        let all = look.rows * look.petals;
        let (count, broad) = if self.fine { (all, 1.0) } else { (all.div_ceil(4), 2.0) };
        let outline = [0.5, 1.0, 0.1];
        for n in 0..count {
            let up = FROM + (1.0 - FROM) * (n as f32 + 0.5) / count as f32;
            let out = level(n as f32 * GOLDEN) * (1.0 - up * up).max(0.0).sqrt() + Vec3::Y * up;
            let long = size * 0.5 - round * 0.7;
            let shade = self.rng.range(0.85, 1.08);
            let light = |c: Colour| c.map(|v| (v * shade).min(1.0));
            let petal = Blade { length: long, width: look.petal_width * 2.0 * long * broad, shape: look.shaped.as_deref(), outline: &outline, steps: 1, bend: 0.0, cup: 0.1, ruffle: 0.0, waves: 0.0, notch: 0.0, torn: 0.0, rib: None, colour: (light(k.colour.0), light(k.colour.1)) };
            let first = self.b.vertices.len();
            self.blade(middle, n as f32 * 1.7, crate::det_math::atan2(look.open, 1.0), &petal);
            let turn = glam::Quat::from_rotation_arc(Vec3::Y, out);
            let at = middle + Vec3::Y * (high * 0.5) + out * Vec3::new(round, high * 0.5, round) * 0.92;
            for v in &mut self.b.vertices[first..] {
                v.position = (at + turn * (Vec3::from(v.position) - middle)).to_array();
                v.turn_to(turn * v.direction());
            }
        }
    }

    fn grow_tassel(&mut self, look: &TasselLook) {
        let Some(top) = self.stems.first().map(Stalk::tip) else { return };
        self.b.set_organ(Organ::Plain);
        for i in 0..look.count {
            let rise = if i == 0 { 85.0 } else { self.rng.range(35.0, 65.0) };
            let end = top + way(i as f32 * GOLDEN, f32::to_radians(rise)) * (look.length * self.rng.range(0.8, 1.2));
            let shade = self.shade();
            let colour = self.tint(look.colour, shade);
            self.rod(&[top, end], &[0.004, 0.0015], 3, colour);
        }
    }
}

#[cfg(test)]
#[path = "crop_mesh_tests.rs"]
mod tests;
