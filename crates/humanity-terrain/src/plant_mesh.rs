//! Procedural plant mesh generation (v0.862, 2026-07-16).
//!
//! Operator ask: "It would be cool if the data we provide for the plant some
//! how generates the 3D model" - so this module turns a small set of numbers
//! in `data/plants_visual.ron` into a full plant mesh, parameterized by a
//! continuous growth value `t` (0 = just planted, 1 = mature) plus a `wilt`
//! value (0 = healthy, 1 = dying). No 3D model files anywhere: stems are
//! generalized cylinders, leaves are folded diamond fans, flowers are petal
//! fans, fruits are low-poly spheres/cones - all math.
//!
//! COLOR: the PBR vertex format has no color channel, so we use the SAME
//! trick as planet surfaces (material type 12): every face is flat-shaded
//! and its RGB is packed into the UV channel by `pack_color_to_uv`. All
//! three corners of a face carry the identical UV so interpolation cannot
//! corrupt the packed integer. One merged mesh per tower therefore carries
//! every plant in every color in a single draw call (MAX_OBJECTS safety).
//!
//! DETERMINISM: every plant takes a `seed`; the tiny xorshift RNG below
//! gives it stable per-plant variation (lean, leaf jitter) so 50 slots do
//! not look cloned, and the same slot always regrows the same character.
//!
//! Archetypes (the `form` field), for the crops with no look of their own (`generic_visual`), a few cereals,
//! and a tree in a tower's net cup:
//!   rosette   - dandelion (leafy crown, berries)
//!   herb      - amaranth (upright stem, plume head)
//!   tree      - apple / orange / lemon (trunk, branch whorls, crown fruit)
//! Unknown forms fall back to `rosette` so a new species always renders. The crops of the beds are built from
//! their parts instead (`crop_mesh`, 2026-12-25), which took the place of the forms vine, bulb and bromeliad.
//!
//! WHY IT LIVES IN TERRAIN (the crate split's rung 0, 2026-10-31,
//! docs/design/crate-split.md): it was `renderer::plant_mesh`, but every line of it is plain
//! geometry (`Vec<Vertex>`, no GPU), and the planet's own ground cover is built with it
//! (`terrain::grass_mesh`'s tillers), so terrain reached up into the renderer for its mesh
//! builder. Here, under both, the renderer's trees and card bake and the engine's crops and
//! fungi build with it as before, and terrain stays beneath the renderer.

use humanity_core::vertex::{LeafSpot, Vertex};
use crate::crop_mesh::CropLook;
use crate::leaf_shape::{LeafShape, Outline, Shaped};
use crate::planet_surface::pack_color_to_uv;
use crate::tree_registry::RoundCrown;
use crate::tree_wood::Wood;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

// ── Data definitions (deserialized from data/plants_visual.ron) ──────────

#[derive(Debug, Clone, Deserialize)]
pub struct PlantVisualDef {
    /// Archetype selector: rosette | herb | tree.
    pub form: String,
    /// Mature plant height in metres (leaf-tip to base for rosettes).
    pub height_m: f32,
    /// Mature spread (leaf span diameter) in metres.
    pub spread_m: f32,
    /// Stem/trunk radius in metres at the base, at maturity.
    pub stem_radius: f32,
    pub stem_color: [f32; 3],
    /// Leaf count at maturity (rosette leaves, or leaves per branch level).
    pub leaf_count: u32,
    pub leaf_color: [f32; 3],
    /// Leaf droop below horizontal, degrees (wilt adds more).
    pub leaf_droop_deg: f32,
    /// Petal count; 0 = never flowers visibly.
    pub petal_count: u32,
    pub flower_color: [f32; 3],
    pub flower_center_color: [f32; 3],
    /// Growth fraction where flowers appear / where fruit replaces them.
    pub flower_at: f32,
    pub fruit_at: f32,
    /// Fruit shape: "sphere" | "none".
    pub fruit_kind: String,
    /// Fruit diameter in metres at full ripeness.
    pub fruit_size: f32,
    pub fruit_count: u32,
    pub fruit_color_unripe: [f32; 3],
    pub fruit_color_ripe: [f32; 3],
    /// A tree with a full crown (2026-12-25): standing in the ground it is grown branch by branch like the
    /// planet's trees and hung with leaves, flowers and fruit (`renderer/tree_garden.rs`), instead of by its
    /// `form` or a stage model.
    #[serde(default)]
    pub crown: Option<Crown>,
    /// One of the planet's own trees, by its `id` in data/vegetation/trees.ron (2026-12-25): standing in the ground it is
    /// that species, its branches, its bark, its leaves and its flowers, grown to `height_m`; the rest of this recipe is for
    /// where a plant does not stand in the ground (a tower's net cup).
    #[serde(default)]
    pub planet_tree: Option<String>,
    /// Such a tree pruned so that people walk under it: how much of its height is bare trunk, 0 to 1 (`TreeDef::pruned`).
    #[serde(default)]
    pub pruned: Option<f32>,
    /// Such a tree's single leaves.
    #[serde(default)]
    pub planet_leaf: Option<TreeLeaf>,
    /// Such a tree with a round, closed crown, `spread_m` wide from its bare trunk to its top.
    #[serde(default)]
    pub round_crown: Option<RoundCrown>,
}

impl PlantVisualDef {
    /// Whether it is built finer still right before your eyes: a tree whose leaves have a shape.
    pub fn finer_close_by(&self) -> bool {
        self.crown.as_ref().is_some_and(|c| c.shaped.is_some()) || self.planet_leaf.as_ref().is_some_and(|l| l.shaped.is_some())
    }
}

/// The single leaves of one of the planet's trees: they hang between the pictures of its twigs, and are what you see of it from close by
/// (`renderer/tree_garden.rs`). As long as the planet's builder makes them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TreeLeaf {
    /// Its shape, a row of `leaf_shapes`; of a leaf cut into lobes, each lobe's.
    pub shape: String,
    /// That row, as `Crown::shaped`.
    #[serde(skip)]
    pub shaped: Option<Arc<Shaped>>,
    /// Its width as a share of its length; a lobe's as a share of the lobe's.
    pub width: f32,
    /// The lobes a leaf is cut into from its stalk, as a Japanese maple's is: how many, how far the outermost turn from the middle one,
    /// degrees, and by what share they are shorter.
    #[serde(default)]
    pub lobes: Option<(u32, f32, f32)>,
    /// The flowers it has near you, if its kind has any.
    #[serde(default)]
    pub flowers: TreeFlowers,
}

/// The flowers of one of the planet's trees near you, in place of each blade its builder has for them. They are most of what a cherry in
/// flower costs, so a lighter tree is one with fewer and wider ones.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct TreeFlowers {
    /// How many stand where the builder has one blade: three are as much blossom as that was.
    pub each: u32,
    /// How wide one is, metres; the pictures of its twigs have them as wide as data/vegetation/trees.ron says.
    pub across_m: f32,
    /// Whether it has its stamens, a third of its triangles.
    pub stamens: bool,
}

impl Default for TreeFlowers {
    fn default() -> Self {
        TreeFlowers { each: 3, across_m: 0.035, stamens: true }
    }
}

/// What a full crown is made of, at its full height; a younger tree has less of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Crown {
    /// One leaf's length in metres, and its width as a share of that.
    pub leaf: (f32, f32),
    /// Its shape: a row of `leaf_shapes`, as a crop's leaves have one.
    pub shape: String,
    /// That row, once the file is read (`PlantVisualRegistry::from_ron`). None for a name the list does not have: its leaves are
    /// triangles then.
    #[serde(skip)]
    pub shaped: Option<Arc<Shaped>>,
    /// How many leaves are drawn, each of 8 triangles (`tree_garden::PIECES`).
    pub leaves: u32,
    /// The share of its twigs in flower while it flowers (`flower_at` to `fruit_at`), 0 to 1.
    #[serde(default)]
    pub blossom: f32,
    /// How many fruits hang in it once it bears (`fruit_at`).
    #[serde(default)]
    pub fruit: u32,
    /// How wide one of its flowers is, metres.
    #[serde(default = "a_blossom_m")]
    pub flower_m: f32,
    /// How large its leaves are while it flowers, of their full size: an apple flowers as they unfold, an evergreen among full-grown ones.
    #[serde(default = "full_grown")]
    pub leaf_in_flower: f32,
    /// How its trunk, its limbs and its shoots grow (`tree_wood`).
    pub wood: Wood,
}

/// An apple's or a cherry's.
fn a_blossom_m() -> f32 {
    0.035
}

fn full_grown() -> f32 {
    1.0
}

/// Generic visual for crops without a hand-authored recipe (v0.903): a
/// medium leafy rosette/herb, deterministically varied by the crop id (FNV
/// hash) so a mixed bed reads as different species, not clones. Guarantees
/// every crop renders SOMETHING green at every growth stage; authored
/// entries in data/plants_visual.ron always take precedence.
pub fn generic_visual(def_id: &str) -> PlantVisualDef {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in def_id.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x1_0000_0001_b3);
    }
    let f = |shift: u32, span: f32| ((h >> shift) & 0xff) as f32 / 255.0 * span;
    PlantVisualDef {
        form: if h & 1 == 0 { "rosette".into() } else { "herb".into() },
        height_m: 0.22 + f(8, 0.4),
        spread_m: 0.26 + f(16, 0.28),
        stem_radius: 0.007,
        stem_color: [0.32, 0.45, 0.22],
        leaf_count: 7 + ((h >> 24) & 7) as u32,
        leaf_color: [0.14 + f(32, 0.09), 0.38 + f(40, 0.14), 0.14 + f(48, 0.05)],
        leaf_droop_deg: 14.0 + f(52, 14.0),
        petal_count: 0,
        flower_color: [0.92, 0.92, 0.86],
        flower_center_color: [0.9, 0.8, 0.3],
        flower_at: 0.6,
        fruit_at: 0.85,
        fruit_kind: "none".into(),
        fruit_size: 0.02,
        fruit_count: 0,
        fruit_color_unripe: [0.5, 0.6, 0.3],
        fruit_color_ripe: [0.7, 0.45, 0.2],
        crown: None,
        planet_tree: None,
        planet_leaf: None, round_crown: None,
        pruned: None,
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct PlantVisualRegistry {
    pub plants: HashMap<String, PlantVisualDef>,
    /// The crops drawn from their parts (2026-12-25, `crop_mesh`): plant id -> its stems, leaves, flowers and
    /// fruit. One listed here is drawn so wherever it grows, never from a recipe of `plants` or a stage model.
    #[serde(default)]
    pub crops: HashMap<String, CropLook>,
    /// The shapes of leaves and petals, by name (2026-12-25, `leaf_shape`): a crop's leaves and petals name one. A corner says which it is
    /// of by its place in this list, from 1.
    #[serde(default)]
    pub leaf_shapes: BTreeMap<String, LeafShape>,
    /// Which growth-stage model set draws a species in beds and fields
    /// (2026-09-26): plant id -> model set name, where the set is the four
    /// folders `assets/models/plants/<set>_1` to `<set>_4`. A species not
    /// listed here uses the set named after its own id (tomato draws
    /// `tomato_1..4`), the convention the stage models shipped with; this
    /// map is for sets whose name matches no plant id (bushberries, palmtree,
    /// ...) and for species that fairly share another's model. Data, not
    /// code, so a new model pack or a new species is a line in
    /// `data/plants_visual.ron`, not a rebuild.
    #[serde(default)]
    pub stage_models: HashMap<String, String>,
    /// The most plants one garden plot is drawn with (2026-09-26). A bed,
    /// tray or field plot draws every plant it holds up to this many, and
    /// above it this many clumps, each as wide as the plants it stands for
    /// (`engine::plant_layout::plot_plants`). The reason for the number is
    /// beside it in the file. 0, or absent, draws one plant per plot.
    #[serde(default)]
    pub plot_visual_cap: u32,
    /// The most vertices one garden plot is drawn with (2026-09-26): the
    /// plant cap is lowered further for a heavy model, so a plot never costs
    /// more geometry than this (`engine::plant_layout::plot_draw_cap`). 0, or
    /// absent, leaves only the plant cap.
    #[serde(default)]
    pub plot_vertex_budget: u32,
    /// Mushroom crops (2026-09-27): plant id -> how its substrate and the
    /// mushrooms on it are drawn. A species listed here is drawn by
    /// `engine::fungus_mesh`, never from a plant recipe or a stage model:
    /// what a fruiting room shows is the block or the bed the crop grows
    /// from, and from the pinning stage on, its fruit.
    #[serde(default)]
    pub fungi: HashMap<String, FungusVisualDef>,
    /// Plants that glow after dark (2026-12-24, docs/design/surface-marks.md, "Glowing grass"): plant id, or the
    /// grass beside the ship's streets, -> its light.
    #[serde(default)]
    pub glows: HashMap<String, PlantGlow>,
    /// The kinds of leaf and petal that glow after dark (2026-12-26, `leaf_light`).
    #[serde(default)]
    pub leaf_lights: Option<crate::leaf_light::LeafLights>,
}

/// How a plant glows after dark: a row of `glows` in data/plants_visual.ron, whose numbers are explained there.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantGlow {
    pub nits: f32,
    pub step: f32,
    pub step_m: f32,
    pub rises_s: f32,
    pub halves_s: f32,
}

impl PlantGlow {
    /// What is wrong with it. The slowest a step may rise and fade is held here: that is what keeps it a swell.
    pub fn check(&self) -> Result<(), String> {
        let within = |name: &str, v: f32, lo: f32, hi: f32| {
            if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{name} is {v}: between {lo} and {hi}")) }
        };
        within("nits", self.nits, 0.0, 50.0)?;
        within("step", self.step, 1.0, 20.0)?;
        within("step_m", self.step_m, 0.05, 2.0)?;
        within("rises_s", self.rises_s, 0.3, 10.0)?;
        within("halves_s", self.halves_s, 0.8, 8.0)
    }

    /// How much a step lights the plants under it, 0 to 1: `down_s` seconds after the foot came down, and `up_s` after it
    /// lifted (none while it stands there).
    pub fn stepped(&self, down_s: f64, up_s: Option<f64>) -> f32 {
        let t = (down_s as f32 / self.rises_s).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t) * up_s.map_or(1.0, |s| crate::det_math::exp(-std::f32::consts::LN_2 * s.max(0.0) as f32 / self.halves_s))
    }
}

// ── Fungi (data/plants_visual.ron, `fungi`, 2026-09-27) ─────────────────

/// The emissive slot (`params.w`) of a RIGID plant material (2026-09-27). A
/// type-20 mesh drawn with it does not sway in the wind (the wind class block
/// in `assets/shaders/pbr/00-bindings-vertex.wgsl`): mushroom blocks, beds and
/// the mushrooms on them stand in the still air of a fruiting tent, and a
/// block sliding back and forth on its shelf reads as broken. The type-20
/// fragment branch zeroes emissive, so the slot carries nothing else.
pub const PLANT_RIGID_FLAG: f32 = -1.0;

/// How a mushroom crop is drawn: the unit of substrate its "plant" is (one
/// fruiting block, or one square foot of cased bed: data/garden/yields.ron,
/// MUSHROOMS) and the fruit bodies that grow from it. The numbers and their
/// sources are beside each entry in data/plants_visual.ron.
#[derive(Debug, Clone, Deserialize)]
pub struct FungusVisualDef {
    pub substrate: FungusSubstrate,
    pub fruit: FungusFruit,
}

/// The unit of substrate one "plant" of a mushroom crop is.
#[derive(Debug, Clone, Deserialize)]
pub enum FungusSubstrate {
    /// A fruiting block: colonised substrate in a filter-patch grow bag, one
    /// per plant, set on its shelf where `engine::plant_layout` puts plants.
    Block {
        /// Width (x, along the shelf), height (y) and depth (z), metres.
        size_m: [f32; 3],
        /// How far the surface rises and sinks around its mean, metres.
        lump_m: f32,
        /// The substrate when it is spawned, and the mycelium once it has
        /// grown through it (linear RGB).
        substrate_color: [f32; 3],
        mycelium_color: [f32; 3],
        /// Growth (0 to 1) by which the mycelium has grown through.
        colonised_at: f32,
        /// The coat a block grows before it fruits (a shiitake block browns
        /// like bark), complete at `coat_at`. None: the block stays white.
        #[serde(default)]
        coat_color: Option<[f32; 3]>,
        #[serde(default)]
        coat_at: f32,
        /// The bag's film seen over the substrate, and its filter patch.
        bag_color: [f32; 3],
        filter_patch_color: [f32; 3],
        /// Growth at which the grower takes the bag off (a shiitake block
        /// fruits bare). Above 1 it stays on.
        bag_off_at: f32,
        /// Where the bag is cut, once the block is colonised, for the fruit
        /// to come through.
        cut: BagCut,
    },
    /// A tray of compost under a layer of casing, laid across its shelf: the
    /// units are square feet of it, and the bed is as large as the units its
    /// plot holds.
    Bed {
        /// The side of one unit, metres (a square foot).
        unit_side_m: f32,
        compost_depth_m: f32,
        casing_depth_m: f32,
        compost_color: [f32; 3],
        mycelium_color: [f32; 3],
        casing_color: [f32; 3],
        tray_color: [f32; 3],
        /// Growth by which the spawn has run through the compost, and at
        /// which the casing goes on.
        colonised_at: f32,
        cased_at: f32,
    },
}

/// Where a fruiting block's bag is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum BagCut {
    /// An X in the bag's front face (+z, toward the shelf's front edge).
    FrontX,
    /// An X in the top of the bag.
    TopX,
    /// No cut: the fruit grows on the bare block once the bag is off.
    Removed,
}

/// The mushrooms a unit of substrate carries.
#[derive(Debug, Clone, Deserialize)]
pub struct FungusFruit {
    pub habit: FruitHabit,
    /// Growth at which the first pins show; they are full grown at 1.
    pub pin_at: f32,
    /// Mushrooms one unit carries in a flush at harvest.
    pub per_unit: u32,
    /// Cap diameter at harvest, metres: the smallest and the largest.
    pub cap_diameter_m: [f32; 2],
    /// A pin's cap, and a cap at harvest (linear RGB).
    pub cap_young_color: [f32; 3],
    pub cap_color: [f32; 3],
    pub gill_color: [f32; 3],
    pub stipe_color: [f32; 3],
    /// The stipe (stem) at harvest, metres.
    pub stipe_length_m: f32,
    pub stipe_diameter_m: f32,
    /// The cap's surface: true for a moist or smooth one (the plant
    /// shading's glossy fruit skin), false for a dry, matte one (its grained
    /// stem shading).
    #[serde(default)]
    pub cap_sheen: bool,
}

/// How a species' mushrooms grow from their substrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum FruitHabit {
    /// Overlapping fan-shaped caps on short side stems, bursting in one
    /// cluster from where the bag is cut (oyster).
    ShelfCluster,
    /// Single umbrella caps on central stems, standing out of the bare
    /// block's top and sides (shiitake).
    Scattered,
    /// Round caps on short thick stems, coming up through the casing
    /// (button).
    Buttons,
}

impl PlantVisualRegistry {
    /// Load from the given RON text (the caller decides file vs embedded).
    pub fn from_ron(text: &str) -> Result<Self, ron::error::SpannedError> {
        let mut all: Self = ron::from_str(text)?;
        let shapes = all.leaf_shapes.iter().take(254).enumerate();
        let shapes: HashMap<String, Arc<Shaped>> = shapes.map(|(n, (name, s))| (name.clone(), Arc::new(Shaped { kind: n as u8 + 1, outline: Outline::of(s) }))).collect();
        for (id, crop) in &mut all.crops {
            for name in crop.take_shapes(&shapes) {
                log::warn!("plants_visual.ron: {id} has leaves of the shape {name}, and leaf_shapes has none of that name");
            }
        }
        for (id, crown) in all.plants.iter_mut().filter_map(|(id, p)| Some((id, p.crown.as_mut()?))) {
            crown.shaped = shapes.get(&crown.shape).cloned();
            if crown.shaped.is_none() {
                log::warn!("plants_visual.ron: {id}'s crown has leaves of the shape {}, and leaf_shapes has none of that name", crown.shape);
            }
        }
        for (id, leaf) in all.plants.iter_mut().filter_map(|(id, p)| Some((id, p.planet_leaf.as_mut()?))) {
            leaf.shaped = shapes.get(&leaf.shape).cloned();
            if leaf.shaped.is_none() {
                log::warn!("plants_visual.ron: {id} has leaves of the shape {}, and leaf_shapes has none of that name", leaf.shape);
            }
        }
        Ok(all)
    }
    pub fn get(&self, id: &str) -> Option<&PlantVisualDef> {
        self.plants.get(id)
    }
    /// How a plant glows, when it does and its row can be drawn.
    pub fn glow(&self, id: &str) -> Result<Option<PlantGlow>, String> {
        self.glows.get(id).map(|g| g.check().map(|()| *g).map_err(|e| format!("{id}: {e}"))).transpose()
    }
    /// The parts a crop is drawn from, when `id` has any (2026-12-25).
    pub fn crop(&self, id: &str) -> Option<&CropLook> {
        self.crops.get(id)
    }
    /// How a mushroom crop is drawn, when `id` is one (2026-09-27).
    pub fn fungus(&self, id: &str) -> Option<&FungusVisualDef> {
        self.fungi.get(id)
    }
    /// The stage-model set name for a species: its `stage_models` entry, or
    /// else its own id lowercased (the folder naming convention). Whether
    /// the set's folders actually exist is the loader's business; a species
    /// with no model falls back to its procedural recipe there.
    pub fn stage_model_for(&self, plant_id: &str) -> String {
        self.stage_models
            .get(plant_id)
            .cloned()
            .unwrap_or_else(|| plant_id.to_lowercase())
    }
}

// ── Tiny deterministic RNG (xorshift64*) ─────────────────────────────────

pub(crate) struct Rng(u64);
impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15).max(1))
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    /// Uniform in [lo, hi).
    pub(crate) fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() >> 40) as f32 / ((1u64 << 24) as f32) * (hi - lo)
    }
}

// ── Mesh assembly ─────────────────────────────────────────────────────────

/// Organ tag ridden into spare bits of the packed UV (v0.1063) so the shader
/// can tell a leaf blade from a stem from a fruit skin and shade each one
/// differently up close.
///
/// Bits 0..18 of `uv.x` are already spoken for by
/// `terrain::planet_surface::pack_color_to_uv*`: 0..7 green, 8..15 red,
/// 16 water, 17 tree card, 18 grass card. Bits 19..23 are free below f32's
/// 2^24 exact-integer ceiling, and this takes three of them. Keep these in sync
/// with the type-20 decode in `assets/shaders/pbr/90-fragment-main.wgsl`.
const ORGAN_BIT_LEAF: f32 = 524_288.0; // bit 19: leaf / petal blade
const ORGAN_BIT_FRUIT: f32 = 1_048_576.0; // bit 20: fruit skin
const ORGAN_BIT_PLAIN: f32 = 2_097_152.0; // bit 21: plain matte tissue, not bark
/// A leaf's or a petal's own number, 0 to 7, by which the pattern of its glow is shifted (2026-12-26, 88-leaf-light.wgsl), in bits 16 to 18: what
/// those mean above is the land's alone (type 12), which no plant is drawn as.
const LEAF_NUMBER: f32 = 65_536.0;
/// Bits 22 and 23: how badly its plant is, 0 well to 3 dying.
const LEAF_ILL: f32 = 4_194_304.0;

/// `uv.x` of a corner of the `nth` leaf of its plant.
pub fn nth_leaf(uv_x: f32, nth: usize) -> f32 {
    uv_x + (nth * 5 % 8) as f32 * LEAF_NUMBER
}

/// Which organ the builder is currently emitting faces for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Organ {
    /// Stems, branches, roots. No extra bit; the shader draws BARK on it
    /// (vertical fissures tens of centimetres across), so only woody tissue
    /// belongs here.
    Stem,
    Leaf,
    Fruit,
    /// Matte tissue that is not bark (2026-09-27): a dry mushroom cap and its
    /// stem, a block's bare substrate, a bed's compost and casing, a paper
    /// filter patch. The bark branch used to take these, and its fissure
    /// cells, tens of centimetres wide, put a whole 5 cm cap inside or
    /// outside one crack, so single caps drew at 0.4 of their colour.
    Plain,
}

impl Organ {
    fn bit(self) -> f32 {
        match self {
            Organ::Stem => 0.0,
            Organ::Leaf => ORGAN_BIT_LEAF,
            Organ::Fruit => ORGAN_BIT_FRUIT,
            Organ::Plain => ORGAN_BIT_PLAIN,
        }
    }
}

/// Accumulates flat-shaded triangles with packed per-face color.
pub struct PlantMeshBuilder {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Where its patches lie in `indices`, once it is cut into them (`cut_into_patches`) and if it is wide and heavy.
    pub patches: Vec<crate::patches::Patch>,
    /// Set by each organ primitive before it emits; `tri` bakes it into the UV.
    organ: Organ,
    /// How many leaves came before this one, and how badly the plant is, 0 to 3.
    leaves: usize,
    ill: f32,
}

impl PlantMeshBuilder {
    pub fn new() -> Self {
        PlantMeshBuilder { vertices: Vec::new(), indices: Vec::new(), patches: Vec::new(), organ: Organ::Stem, leaves: 0, ill: 0.0 }
    }

    /// Nothing more is added: a wide, heavy mesh is put in order patch by patch (`patches::cut`).
    pub fn cut_into_patches(&mut self) {
        self.patches = crate::patches::cut(&self.vertices, &mut self.indices);
    }

    /// Tag the faces emitted from here on as belonging to `o`.
    ///
    /// The organ primitives below (`leaf`, `petal`, `fruit_sphere`) set this
    /// themselves, but SIBLING MODULES that build their own geometry out of the
    /// raw `tri` / `tri2` / `tube` primitives could not, because `organ` is
    /// private. That was a silent correctness hole, not a convenience gap:
    /// `tree_mesh::blade` drew every foliage face on every procedural tree
    /// species through `tri2`, so the whole canopy shipped tagged `Organ::Stem`
    /// and the shader shaded it as BARK (v0.1080 and earlier). Anything that
    /// emits leaf tissue must now say so through here, and must reset to
    /// `Organ::Stem` afterwards the same way the primitives below do.
    pub fn set_organ(&mut self, o: Organ) {
        self.organ = o;
    }

    /// The next leaf or petal: its faces have a number of their own (`nth_leaf`).
    pub fn next_leaf(&mut self) {
        self.leaves += 1;
        self.organ = Organ::Leaf;
    }

    /// The next plant, and how far it has wilted, 0 to 1: its leaves are told, and glow by it.
    pub fn next_plant(&mut self, wilt: f32) {
        self.leaves = 0;
        self.ill = (wilt.clamp(0.0, 1.0) * 3.0).round();
    }

    /// The colour of a face and what it is a face of.
    fn told(&self, color: [f32; 3]) -> [f32; 2] {
        let [x, blue] = pack_color_to_uv(color, false);
        let x = x + self.organ.bit();
        [if matches!(self.organ, Organ::Leaf) { nth_leaf(x, self.leaves) + self.ill * LEAF_ILL } else { x }, blue]
    }

    /// Push one flat-shaded triangle. The face normal is computed from the
    /// winding; the packed color rides identically on all three corners
    /// (material type 12 contract - see module docs).
    pub fn tri(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], color: [f32; 3]) {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let mut n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        n = [n[0] / len, n[1] / len, n[2] / len];
        let uv = self.told(color);
        let base = self.vertices.len() as u32;
        for p in [a, b, c] {
            self.vertices.push(Vertex { position: p, normal: n, uv });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// One corner by itself, for a face that shares it with the next one (`face`; `crop_mesh`). A face's three
    /// corners must be of one colour and one organ: the packed colour is a whole number, and one between two
    /// others is none of the three.
    pub fn corner(&mut self, p: [f32; 3], normal: [f32; 3], color: [f32; 3]) -> u32 {
        let uv = self.told(color);
        self.vertices.push(Vertex { position: p, normal, uv });
        self.vertices.len() as u32 - 1
    }

    /// A corner of a leaf or a petal that has a shape (`leaf_shape`), and where on it that corner lies.
    pub fn leaf_corner(&mut self, p: [f32; 3], normal: [f32; 3], color: [f32; 3], spot: LeafSpot) -> u32 {
        let i = self.corner(p, normal, color);
        if spot.kind > 0 {
            self.vertices[i as usize] = self.vertices[i as usize].on_leaf(spot);
        }
        i
    }

    /// The face between three corners, counter-clockwise from the side it is seen from.
    pub fn face(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// Double-sided triangle (leaves/petals must be visible from both sides
    /// because the opaque pipeline back-culls).
    pub fn tri2(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], color: [f32; 3]) {
        self.tri(a, b, c, color);
        self.tri(a, c, b, color);
    }

    /// Tapered tube from `from` to `to` with `sides` around (a stem segment).
    /// Push one triangle with EXPLICIT per-vertex normals.
    ///
    /// Same packed-colour contract as `tri` (all three corners carry the
    /// identical UV, so the integer survives interpolation), but the caller
    /// supplies smooth normals instead of the flat face normal. Vertices are
    /// already unshared because the colour transport demands it, so a smooth
    /// normal costs nothing extra - it is pure shading gain. This is what
    /// stops a 4-sided branch from reading as four hard facets, which was the
    /// single loudest "low-poly" tell on the procedural trees (v0.1067).
    pub fn tri_smooth(
        &mut self,
        p: [[f32; 3]; 3],
        n: [[f32; 3]; 3],
        color: [f32; 3],
    ) {
        let uv = self.told(color);
        let base = self.vertices.len() as u32;
        for i in 0..3 {
            self.vertices.push(Vertex { position: p[i], normal: norm(n[i]), uv });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// Push one triangle with EXPLICIT per-vertex normals AND explicit UVs.
    ///
    /// The cluster-card transport (material type 21, v0.1088) is the one thing
    /// in this builder that does NOT ride the packed-colour channel: a card
    /// samples a baked sprite, so `uv` has to survive interpolation as a REAL
    /// texture coordinate. Colour therefore comes from the sprite, and the
    /// spare integer part of `uv.x` carries the card's baked ambient-occlusion
    /// code instead of a packed RGB (see `tree_mesh::encode_card_uv`).
    ///
    /// Normals are explicit for the same reason `tri_smooth` exists: a cluster
    /// card is lit as a rounded tuft, not as the flat quad it geometrically is,
    /// so every corner carries its own spherified normal.
    pub fn card_tri(&mut self, p: [[f32; 3]; 3], n: [[f32; 3]; 3], uv: [[f32; 2]; 3]) {
        let base = self.vertices.len() as u32;
        for i in 0..3 {
            self.vertices.push(Vertex { position: p[i], normal: norm(n[i]), uv: uv[i] });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    pub fn tube(&mut self, from: [f32; 3], to: [f32; 3], r0: f32, r1: f32, sides: u32, color: [f32; 3]) {
        let axis = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let alen = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt().max(1e-6);
        let ax = [axis[0] / alen, axis[1] / alen, axis[2] / alen];
        let (side, up) = ring_basis(ax);
        let n = sides.max(3);
        for i in 0..n {
            let a0 = (i as f32) / (n as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32) / (n as f32) * std::f32::consts::TAU;
            let p = |ang: f32, at: [f32; 3], r: f32| {
                [
                    at[0] + (side[0] * crate::det_math::cos(ang) + up[0] * crate::det_math::sin(ang)) * r,
                    at[1] + (side[1] * crate::det_math::cos(ang) + up[1] * crate::det_math::sin(ang)) * r,
                    at[2] + (side[2] * crate::det_math::cos(ang) + up[2] * crate::det_math::sin(ang)) * r,
                ]
            };
            let (b0, b1) = (p(a0, from, r0), p(a1, from, r0));
            let (t0, t1) = (p(a0, to, r1), p(a1, to, r1));
            // Smooth normals around the circumference (v0.1067). The surface
            // normal of a truncated cone is the radial direction tilted back
            // along the axis by the taper slope, so a fat trunk tapering to a
            // twig still lights correctly rather than like a cylinder.
            let slope = (r0 - r1) / alen;
            let rad = |ang: f32| {
                norm([
                    side[0] * crate::det_math::cos(ang) + up[0] * crate::det_math::sin(ang) + ax[0] * slope,
                    side[1] * crate::det_math::cos(ang) + up[1] * crate::det_math::sin(ang) + ax[1] * slope,
                    side[2] * crate::det_math::cos(ang) + up[2] * crate::det_math::sin(ang) + ax[2] * slope,
                ])
            };
            let (n0, n1) = (rad(a0), rad(a1));
            self.tri_smooth([b0, t0, t1], [n0, n0, n1], color);
            self.tri_smooth([b0, t1, b1], [n0, n1, n1], color);
        }
    }

    /// A leaf blade: 3 tapered segments along a bowing midrib with a V-fold
    /// cross-section (edges sit below the raised midrib), ending in a point.
    /// Reads as an actual leaf at close range instead of a diamond shard
    /// (operator close-up feedback, 2026-07-16). 16 double-sided triangles.
    /// `dir` is the midrib direction (unit-ish), `length`/`width` in metres,
    /// `fold` 0..1 controls how sharply the blade folds along the midrib.
    pub fn leaf(&mut self, base: [f32; 3], dir: [f32; 3], length: f32, width: f32, fold: f32, color: [f32; 3]) {
        self.organ = Organ::Leaf;
        let d = norm(dir);
        let side = norm(cross(d, [0.0, 1.0, 0.0]));
        let bow = length * 0.14; // tip bows down (gravity)
        let lift = (fold * length * 0.09).max(0.001); // midrib rides above the edges
        // Midrib station at fraction f (bow grows quadratically toward the tip).
        let st = |f: f32| {
            [
                base[0] + d[0] * length * f,
                base[1] + d[1] * length * f - bow * f * f + lift * (1.0 - (2.0 * f - 1.0).abs()),
                base[2] + d[2] * length * f,
            ]
        };
        // Edge point at station f offset s (+1 right / -1 left), width w.
        let edge = |m: [f32; 3], s: f32, w: f32| {
            [m[0] + side[0] * s * w, m[1] - lift, m[2] + side[2] * s * w]
        };
        let (m1, m2, tip) = (st(0.30), st(0.65), st(1.0));
        let (w1, w2) = (width * 0.5, width * 0.34);
        let (l1, r1) = (edge(m1, -1.0, w1), edge(m1, 1.0, w1));
        let (l2, r2) = (edge(m2, -1.0, w2), edge(m2, 1.0, w2));
        // Base wedge
        self.tri2(base, l1, m1, color);
        self.tri2(base, m1, r1, color);
        // Mid band
        self.tri2(l1, l2, m2, color);
        self.tri2(l1, m2, m1, color);
        self.tri2(r1, m1, m2, color);
        self.tri2(r1, m2, r2, color);
        // Tip taper
        self.tri2(l2, tip, m2, color);
        self.tri2(r2, m2, tip, color);
        self.organ = Organ::Stem;
    }

    /// A small flat petal: single diamond, kept intentionally simple (flowers
    /// are tiny; the old full leaf() as a petal is what made blossoms read as
    /// giant pinwheels). 2 double-sided triangles.
    fn petal(&mut self, base: [f32; 3], dir: [f32; 3], length: f32, width: f32, color: [f32; 3]) {
        self.organ = Organ::Leaf; // a petal is a blade too: same thin-tissue shading
        let d = norm(dir);
        let side = norm(cross(d, [0.0, 1.0, 0.0]));
        let mid = lerp3(base, [base[0] + d[0] * length, base[1] + d[1] * length, base[2] + d[2] * length], 0.55);
        let tip = [base[0] + d[0] * length, base[1] + d[1] * length, base[2] + d[2] * length];
        let l = [mid[0] - side[0] * width * 0.5, mid[1], mid[2] - side[2] * width * 0.5];
        let r = [mid[0] + side[0] * width * 0.5, mid[1], mid[2] + side[2] * width * 0.5];
        self.tri2(l, tip, base, color);
        self.tri2(r, base, tip, color);
        self.organ = Organ::Stem;
    }

    /// Low-poly fruit sphere (octahedron subdivided once = 32 faces).
    pub fn fruit_sphere(&mut self, center: [f32; 3], r: f32, squash: f32, color: [f32; 3]) {
        self.organ = Organ::Fruit;
        let ico = octa_sub1();
        for f in ico.chunks(3) {
            let p = |v: [f32; 3]| [center[0] + v[0] * r, center[1] + v[1] * r * squash, center[2] + v[2] * r];
            self.tri(p(f[0]), p(f[1]), p(f[2]), color);
        }
        self.organ = Organ::Stem;
    }

    /// Downward-pointing cone (strawberry): rim circle at top, apex below.
    fn fruit_cone(&mut self, top: [f32; 3], r: f32, len: f32, sides: u32, color: [f32; 3]) {
        self.organ = Organ::Fruit;
        let apex = [top[0], top[1] - len, top[2]];
        let n = sides.max(4);
        for i in 0..n {
            let a0 = (i as f32) / (n as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32) / (n as f32) * std::f32::consts::TAU;
            let p0 = [top[0] + crate::det_math::cos(a0) * r, top[1], top[2] + crate::det_math::sin(a0) * r];
            let p1 = [top[0] + crate::det_math::cos(a1) * r, top[1], top[2] + crate::det_math::sin(a1) * r];
            // The rim runs p0 -> p1 clockwise seen from above, so the side
            // goes p0, p1, apex and the cap p0, top, p1 to be counter-
            // clockwise from outside (found with BUG-128, 2026-10-03: they
            // were p0, apex, p1 and p0, p1, top, both facing in, and `tri`
            // takes the normal from this order, so they were lit from inside).
            self.tri(p0, p1, apex, color);
            // top cap
            self.tri(p0, top, p1, color);
        }
        self.organ = Organ::Stem;
    }
}

/// THE perpendicular frame every ring in the plant/tree generator is built in.
///
/// Extracted from `tube` in v0.1098 so that exactly one definition exists.
/// `tree_mesh`'s bark tubes, the branch-collar skin and the back-poke CI gate
/// all have to agree on WHERE a ring's vertices are, down to the vertex: the
/// collar shares its outer edge with the limb's first ring, and a gate that
/// re-derived the frame slightly differently would either miss a real poke or
/// invent a fake one. One function, four callers, no chance of drift.
pub fn ring_basis(ax: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let helper = if ax[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let side = norm(cross(ax, helper));
    (side, cross(side, ax))
}

/// The OUTWARD RADIAL UNIT at angle `ang` in the frame `ring_basis` returns.
///
/// Split out in v0.1100 because a ring is no longer always a circle: a branch
/// base carries a DIRECTIONAL flare, so its radius is a function of this
/// direction, and the tube, the collar skin and the CI gates all have to feed
/// that function the identical vector or they draw three different ellipses.
/// Passing `ang + PI/2` gives the ring TANGENT (`dm/da`), which is what the
/// flared surface normal needs.
pub fn ring_dir(side: [f32; 3], up: [f32; 3], ang: f32) -> [f32; 3] {
    [
        side[0] * crate::det_math::cos(ang) + up[0] * crate::det_math::sin(ang),
        side[1] * crate::det_math::cos(ang) + up[1] * crate::det_math::sin(ang),
        side[2] * crate::det_math::cos(ang) + up[2] * crate::det_math::sin(ang),
    ]
}

/// The vertex at angle `ang` on a ring of radius `r` centred at `at`, in the
/// frame `ring_basis` returns. Same expression `tube` inlines.
pub fn ring_point(at: [f32; 3], side: [f32; 3], up: [f32; 3], ang: f32, r: f32) -> [f32; 3] {
    [
        at[0] + (side[0] * crate::det_math::cos(ang) + up[0] * crate::det_math::sin(ang)) * r,
        at[1] + (side[1] * crate::det_math::cos(ang) + up[1] * crate::det_math::sin(ang)) * r,
        at[2] + (side[2] * crate::det_math::cos(ang) + up[2] * crate::det_math::sin(ang)) * r,
    ]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Octahedron subdivided once, on the unit sphere (32 faces). Cheap and
/// round enough for berry/apple-scale fruit.
fn octa_sub1() -> Vec<[f32; 3]> {
    let top = [0.0f32, 1.0, 0.0];
    let bot = [0.0f32, -1.0, 0.0];
    let eq = [
        [1.0f32, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
    ];
    let mut out: Vec<[f32; 3]> = Vec::with_capacity(32 * 3);
    let mid = |a: [f32; 3], b: [f32; 3]| norm([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]);
    let mut emit = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
        let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
        out.extend_from_slice(&[a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca]);
    };
    // Each face counter-clockwise seen from outside, the side the opaque
    // pipeline draws (and `tri` takes the normal from this order too). The
    // equator runs +X -> +Z -> -X -> -Z, which turns clockwise seen from
    // above, so an upper face goes top, e1, e0 and a lower one bot, e0, e1.
    // (Found with BUG-128, 2026-10-03: these were the other way round, so
    // every fruit sphere was inside out, culled from outside and lit from
    // within. `emit` keeps a face's order in each of its four children.)
    for i in 0..4 {
        let (e0, e1) = (eq[i], eq[(i + 1) % 4]);
        emit(top, e1, e0);
        emit(bot, e0, e1);
    }
    out
}

// ── The generator ─────────────────────────────────────────────────────────

/// Wilt/senescence color shift: pull toward a dry brown as wilt rises.
pub fn wilted(c: [f32; 3], wilt: f32) -> [f32; 3] {
    lerp3(c, [0.45, 0.33, 0.15], wilt * 0.8)
}

/// Per-leaf brightness jitter so 50 plants of one species do not read as
/// clones (value-only: hue stays true to the species).
fn jit(rng: &mut Rng, c: [f32; 3]) -> [f32; 3] {
    let k = rng.range(0.88, 1.10);
    [(c[0] * k).min(1.0), (c[1] * k).min(1.0), (c[2] * k).min(1.0)]
}

/// Build one plant at `base` (its soil/net-cup point) straight into the
/// builder. `t` = growth 0..1, `wilt` = 0..1 (health inverse), `seed` gives
/// stable per-plant variation. Geometry is world-scale metres.
pub fn build_plant(
    b: &mut PlantMeshBuilder,
    def: &PlantVisualDef,
    base: [f32; 3],
    out_dir: [f32; 3],
    t: f32,
    wilt: f32,
    seed: u64,
) {
    let t = t.clamp(0.02, 1.0);
    let wilt = wilt.clamp(0.0, 1.0);
    b.next_plant(wilt);
    let mut rng = Rng::new(seed);
    let leaf_c = wilted(def.leaf_color, wilt);
    let stem_c = wilted(def.stem_color, wilt);
    // Growth eases in fast then slows (plants bulk up early).
    let g = t.sqrt();
    let height = def.height_m * g;
    let spread = def.spread_m * g;
    let droop = (def.leaf_droop_deg + wilt * 45.0).to_radians();

    match def.form.as_str() {
        // ── Upright single stem with leaf whorls and a seed-plume top ──
        "herb" => {
            let lean = rng.range(-0.06, 0.06);
            let top = [base[0] + lean + out_dir[0] * 0.05, base[1] + height, base[2] + out_dir[2] * 0.05];
            b.tube(base, top, def.stem_radius * g, def.stem_radius * 0.4 * g, 5, stem_c);
            let leaves = ((def.leaf_count as f32) * g).ceil() as u32;
            for i in 0..leaves {
                let frac = (i as f32 + 1.0) / (leaves as f32 + 1.0);
                let at = lerp3(base, top, frac);
                let ang = i as f32 * 2.39996 + rng.range(-0.2, 0.2); // golden angle
                let dir = [crate::det_math::cos(ang), -crate::det_math::sin(droop), crate::det_math::sin(ang)];
                b.leaf(at, dir, spread * 0.4 * (1.0 - frac * 0.5), spread * 0.16, 0.8, jit(&mut rng, leaf_c));
            }
            // Amaranth-style plume once flowering: a warm cone of color up top.
            if t >= def.flower_at && def.petal_count > 0 {
                let plume_h = height * 0.25;
                b.tube(top, [top[0], top[1] + plume_h, top[2]], def.stem_radius * 2.5 * g, 0.004, 5, wilted(def.flower_color, wilt));
            }
        }
        // ── Tree: trunk, 2 branch whorls, leaf crown, hanging fruit ──
        "tree" => {
            let trunk_top = [base[0], base[1] + height * 0.45, base[2]];
            b.tube(base, trunk_top, def.stem_radius * g, def.stem_radius * 0.6 * g, 6, stem_c);
            let branches = 5u32;
            for i in 0..branches {
                let ang = i as f32 / branches as f32 * std::f32::consts::TAU + rng.range(-0.2, 0.2);
                let tip = [
                    trunk_top[0] + crate::det_math::cos(ang) * spread * 0.5,
                    trunk_top[1] + height * 0.35 - crate::det_math::sin(droop) * 0.2,
                    trunk_top[2] + crate::det_math::sin(ang) * spread * 0.5,
                ];
                b.tube(trunk_top, tip, def.stem_radius * 0.5 * g, 0.01 * g, 4, stem_c);
                // Leaf tufts along the branch tip.
                for k in 0..(def.leaf_count.max(2) / 2) {
                    let f = (k as f32 + 1.0) / ((def.leaf_count.max(2) / 2) as f32 + 1.0);
                    let at = lerp3(trunk_top, tip, f);
                    let la = rng.range(0.0, std::f32::consts::TAU);
                    b.leaf(at, [crate::det_math::cos(la), 0.2 - crate::det_math::sin(droop), crate::det_math::sin(la)], spread * 0.2, spread * 0.1, 0.5, jit(&mut rng, leaf_c));
                }
                if t >= def.fruit_at && def.fruit_kind != "none" && i < def.fruit_count {
                    let ripeness = ((t - def.fruit_at) / (1.0 - def.fruit_at).max(0.05)).clamp(0.0, 1.0);
                    let fc = lerp3(def.fruit_color_unripe, def.fruit_color_ripe, ripeness);
                    let fs = def.fruit_size * 0.5 * (0.4 + 0.6 * ripeness);
                    // Fruit hangs from a short pedicel off the branch tip
                    // (was a sphere floating under the branch).
                    let stem_end = [tip[0], tip[1] - def.fruit_size * 0.45, tip[2]];
                    b.tube(tip, stem_end, 0.0025, 0.002, 3, stem_c);
                    b.fruit_sphere([stem_end[0], stem_end[1] - fs * 0.8, stem_end[2]], fs, 1.0, fc);
                }
            }
        }
        // ── Rosette (default): arcing petioles
        //    ending in TRIFOLIATE leaflet clusters, small true-scale blossoms,
        //    and berries hanging on drooping stalks with green calyxes. ──
        _ => {
            // Crown nub: the tiny green heart everything attaches to, so no
            // part of the plant ever reads as floating.
            b.fruit_sphere([base[0], base[1] + 0.008, base[2]], 0.012 + 0.01 * g, 0.7, stem_c);
            let leaves = ((def.leaf_count as f32) * (0.3 + 0.7 * g)).ceil().max(2.0) as u32;
            for i in 0..leaves {
                let ang = i as f32 * 2.39996 + rng.range(-0.15, 0.15); // golden angle spiral
                let up = (0.75 - crate::det_math::sin(droop)).max(-0.25);
                let dir = norm([crate::det_math::cos(ang), up, crate::det_math::sin(ang)]);
                let llen = spread * 0.5 * rng.range(0.85, 1.1);
                // Petiole arcs: rises steeply from the crown, then flattens
                // outward - two segments so the arc is visible.
                let knee = [
                    base[0] + dir[0] * llen * 0.22,
                    base[1] + (dir[1] * llen * 0.30).max(0.01),
                    base[2] + dir[2] * llen * 0.22,
                ];
                let pet_end = [
                    base[0] + dir[0] * llen * 0.55,
                    knee[1] + llen * 0.06 - crate::det_math::sin(droop) * llen * 0.15,
                    base[2] + dir[2] * llen * 0.55,
                ];
                let pr = 0.0035 * (1.0 + g);
                b.tube(base, knee, pr, pr * 0.85, 3, stem_c);
                b.tube(knee, pet_end, pr * 0.85, pr * 0.6, 3, stem_c);
                // Trifoliate cluster: center leaflet along the petiole line,
                // two side leaflets splayed ~40 degrees, all slightly tilted
                // up toward the light like a real strawberry leaf.
                let blade = llen * 0.42;
                let lc = jit(&mut rng, leaf_c);
                let flat = norm([dir[0], 0.12 - crate::det_math::sin(droop) * 0.5, dir[2]]);
                b.leaf(pet_end, flat, blade, blade * 0.6, 0.6, lc);
                for s in [-1.0f32, 1.0] {
                    let ra = 0.7 * s; // ~40 deg splay
                    let (sa, ca) = (crate::det_math::sin(ra), crate::det_math::cos(ra));
                    let rot = [
                        flat[0] * ca - flat[2] * sa,
                        flat[1] * 0.9,
                        flat[0] * sa + flat[2] * ca,
                    ];
                    b.leaf(pet_end, norm(rot), blade * 0.85, blade * 0.5, 0.6, jit(&mut rng, leaf_c));
                }
            }
            // Blossoms: small true-scale flowers (a strawberry bloom is ~2 cm)
            // on short stalks leaning out of the crown. They linger a little
            // into fruiting, as real everbearers carry both at once.
            let flowering = t >= def.flower_at && t < (def.fruit_at + 0.2).min(1.01) && def.petal_count > 0;
            if flowering {
                for _ in 0..2u32 {
                    let ang = rng.range(0.0, std::f32::consts::TAU);
                    let lean = [crate::det_math::cos(ang) * 0.35, 1.0, crate::det_math::sin(ang) * 0.35];
                    let ftop = [
                        base[0] + lean[0] * height * 0.55,
                        base[1] + height * 0.62,
                        base[2] + lean[2] * height * 0.55,
                    ];
                    b.tube(base, ftop, 0.0025, 0.0018, 3, stem_c);
                    let psz = 0.022 + def.fruit_size * 0.25; // petal length, metres
                    for p in 0..def.petal_count.min(6) {
                        let pa = p as f32 / def.petal_count.min(6) as f32 * std::f32::consts::TAU;
                        b.petal(ftop, norm([crate::det_math::cos(pa), 0.18, crate::det_math::sin(pa)]), psz, psz * 0.7, wilted(def.flower_color, wilt));
                    }
                    // Flower center: a tiny upward cone reads as the yellow eye
                    // without a whole sphere's triangle count.
                    b.fruit_cone([ftop[0], ftop[1] + 0.004, ftop[2]], psz * 0.22, 0.006, 4, def.flower_center_color);
                }
            }
            // Fruit: berries HANG below the canopy on arcing stalks (real
            // strawberries droop to the ground / out of the net cup), each
            // capped with a small green calyx so it connects visually.
            if t >= def.fruit_at && def.fruit_kind != "none" {
                let ripeness = ((t - def.fruit_at) / (1.0 - def.fruit_at).max(0.05)).clamp(0.0, 1.0);
                let n = def.fruit_count.max(1);
                for i in 0..n {
                    // Per-berry ripeness spread: the cluster ripens unevenly.
                    let rp = (ripeness + rng.range(-0.35, 0.15)).clamp(0.0, 1.0);
                    let fc = lerp3(def.fruit_color_unripe, def.fruit_color_ripe, rp);
                    let ang = i as f32 / n as f32 * std::f32::consts::TAU + rng.range(-0.3, 0.3);
                    let crown = [base[0], base[1] + height * 0.30, base[2]];
                    let elbow = [
                        base[0] + crate::det_math::cos(ang) * spread * 0.30,
                        base[1] + height * 0.22,
                        base[2] + crate::det_math::sin(ang) * spread * 0.30,
                    ];
                    let hang = [
                        base[0] + crate::det_math::cos(ang) * spread * 0.38,
                        base[1] - 0.015 - 0.02 * rp,
                        base[2] + crate::det_math::sin(ang) * spread * 0.38,
                    ];
                    b.tube(crown, elbow, 0.0028, 0.0022, 3, stem_c);
                    b.tube(elbow, hang, 0.0022, 0.0016, 3, stem_c);
                    let fs = def.fruit_size * (0.45 + 0.55 * rp);
                    b.fruit_sphere([hang[0], hang[1] - fs * 0.4, hang[2]], fs * 0.5, 1.0, fc);
                    // Calyx: three tiny green sepals draped over the berry top.
                    for s in 0..3u32 {
                        let sa = s as f32 / 3.0 * std::f32::consts::TAU;
                        b.petal(
                            [hang[0], hang[1] + 0.002, hang[2]],
                            norm([crate::det_math::cos(sa), -0.25, crate::det_math::sin(sa)]),
                            fs * 0.5,
                            fs * 0.3,
                            wilted([0.30, 0.55, 0.25], wilt),
                        );
                    }
                }
            }
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn berry_plant() -> PlantVisualDef {
        PlantVisualDef {
            form: "rosette".into(),
            height_m: 0.22,
            spread_m: 0.35,
            stem_radius: 0.006,
            stem_color: [0.35, 0.5, 0.25],
            leaf_count: 8,
            leaf_color: [0.16, 0.45, 0.18],
            leaf_droop_deg: 15.0,
            petal_count: 5,
            flower_color: [0.95, 0.95, 0.9],
            flower_center_color: [0.95, 0.8, 0.2],
            flower_at: 0.55,
            fruit_at: 0.75,
            fruit_kind: "sphere".into(),
            fruit_size: 0.035,
            fruit_count: 4,
            fruit_color_unripe: [0.55, 0.7, 0.4],
            fruit_color_ripe: [0.85, 0.12, 0.15],
            crown: None,
            planet_tree: None,
            planet_leaf: None, round_crown: None,
            pruned: None,
        }
    }

    #[test]
    fn builds_nonempty_indexed_geometry_at_every_growth_stage() {
        for &t in &[0.05f32, 0.3, 0.6, 0.8, 1.0] {
            let mut b = PlantMeshBuilder::new();
            build_plant(&mut b, &berry_plant(), [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], t, 0.0, 42);
            assert!(!b.vertices.is_empty(), "t={t}: no vertices");
            assert_eq!(b.indices.len() % 3, 0);
            let max = *b.indices.iter().max().unwrap() as usize;
            assert!(max < b.vertices.len(), "t={t}: index out of bounds");
        }
    }

    /// FRUIT FACES OUT (found with BUG-128, 2026-10-03). The opaque pipeline
    /// draws counter-clockwise triangles and culls the rest, and `tri` takes
    /// each face's normal FROM its winding, so a primitive wound inside out
    /// is both culled from outside and lit as if seen from inside; a check of
    /// winding against the written normals cannot see that. So this checks
    /// against the shape: both fruit primitives are convex, and every face
    /// must point away from a point inside it.
    ///
    /// Red check, run 2026-10-03: with `octa_sub1` emitting `(top, e0, e1)`
    /// and `(bot, e1, e0)`, and `fruit_cone` emitting `(p0, apex, p1)` and
    /// the cap `(p0, p1, top)`, as they shipped, this FAILS with "fruit
    /// sphere: face 0 faces in" (and the cone the same, alone).
    #[test]
    fn fruit_spheres_and_cones_face_out() {
        use glam::Vec3;
        let check = |name: &str, b: &PlantMeshBuilder, inside: Vec3| {
            assert!(!b.indices.is_empty(), "{name}: no triangles");
            for (k, t) in b.indices.chunks(3).enumerate() {
                let p = |i: u32| Vec3::from(b.vertices[i as usize].position);
                let (a, bb, c) = (p(t[0]), p(t[1]), p(t[2]));
                let n = (bb - a).cross(c - a);
                assert!(n.dot((a + bb + c) / 3.0 - inside) > 0.0, "{name}: face {k} faces in");
            }
        };
        // A squashed (tall) fruit.
        let mut s = PlantMeshBuilder::new();
        s.fruit_sphere([0.3, 1.1, -0.2], 0.04, 1.35, [0.8, 0.1, 0.1]);
        check("fruit sphere", &s, Vec3::new(0.3, 1.1, -0.2));
        // A cone: rim at 0.5 m, apex 35 mm below; the axis a quarter
        // of the way down is inside it.
        let mut c = PlantMeshBuilder::new();
        c.fruit_cone([0.0, 0.5, 0.0], 0.015, 0.035, 6, [0.8, 0.1, 0.1]);
        check("fruit cone", &c, Vec3::new(0.0, 0.5 - 0.035 * 0.25, 0.0));
    }

    #[test]
    fn growth_monotonically_adds_geometry() {
        let counts: Vec<usize> = [0.1f32, 0.5, 1.0]
            .iter()
            .map(|&t| {
                let mut b = PlantMeshBuilder::new();
                build_plant(&mut b, &berry_plant(), [0.0; 3], [1.0, 0.0, 0.0], t, 0.0, 7);
                b.indices.len()
            })
            .collect();
        assert!(counts[0] <= counts[1] && counts[1] <= counts[2], "{counts:?}");
    }

    #[test]
    fn same_seed_is_deterministic_and_seeds_differ() {
        let gen = |seed: u64| {
            let mut b = PlantMeshBuilder::new();
            build_plant(&mut b, &berry_plant(), [0.0; 3], [1.0, 0.0, 0.0], 0.9, 0.0, seed);
            b.vertices.iter().map(|v| v.position).collect::<Vec<_>>()
        };
        assert_eq!(gen(5), gen(5));
        assert_ne!(gen(5), gen(6));
    }

    #[test]
    fn packed_face_colors_survive_the_type12_roundtrip() {
        let mut b = PlantMeshBuilder::new();
        build_plant(&mut b, &berry_plant(), [0.0; 3], [1.0, 0.0, 0.0], 1.0, 0.0, 1);
        // Every face's 3 corners must share one UV (the flat-shading contract).
        for f in b.indices.chunks(3) {
            let uv0 = b.vertices[f[0] as usize].uv;
            assert_eq!(uv0, b.vertices[f[1] as usize].uv);
            assert_eq!(uv0, b.vertices[f[2] as usize].uv);
            let (c, water) = crate::planet_surface::unpack_uv_to_color(uv0);
            assert!(!water);
            assert!(c.iter().all(|&x| (0.0..=1.0).contains(&x)));
        }
    }

    /// The organ tag (v0.1063) rides in spare UV bits 19/20. It must reach the
    /// shader for every organ kind AND must not disturb the color the same
    /// integer carries in bits 0..15, or plants lose their albedo entirely.
    #[test]
    fn organ_bits_ride_along_without_disturbing_the_color() {
        let mut b = PlantMeshBuilder::new();
        build_plant(&mut b, &berry_plant(), [0.0; 3], [1.0, 0.0, 0.0], 1.0, 0.0, 1);
        let (mut leaves, mut fruits, mut stems) = (0, 0, 0);
        for f in b.indices.chunks(3) {
            let uv = b.vertices[f[0] as usize].uv;
            let packed = uv[0].round().max(0.0) as u32;
            let is_leaf = packed & 0x8_0000 != 0;
            let is_fruit = packed & 0x10_0000 != 0;
            assert!(!(is_leaf && is_fruit), "a face cannot be both leaf and fruit");
            if is_leaf {
                leaves += 1;
            } else if is_fruit {
                fruits += 1;
            } else {
                stems += 1;
            }
            // The color must still decode cleanly with the extra bits set.
            let (c, water) = crate::planet_surface::unpack_uv_to_color(uv);
            assert!(!water, "no plant face is water");
            assert!(c.iter().all(|&x| (0.0..=1.0).contains(&x)), "color survived: {c:?}");
        }
        // A ripe one has all three: leaflets, berries, and stems.
        assert!(leaves > 0, "tagged no leaf faces");
        assert!(fruits > 0, "tagged no fruit faces");
        assert!(stems > 0, "tagged no stem faces");
    }

    /// The Plain organ (2026-09-27, bit 21) reaches the packed UV on its own,
    /// never alongside the leaf or fruit bit, and the color the same integer
    /// carries still decodes.
    #[test]
    fn plain_organ_bit_rides_alone_and_keeps_the_color() {
        let mut b = PlantMeshBuilder::new();
        b.set_organ(Organ::Plain);
        b.tube([0.0; 3], [0.0, 0.1, 0.0], 0.02, 0.02, 6, [0.8, 0.7, 0.6]);
        assert!(!b.indices.is_empty());
        for f in b.indices.chunks(3) {
            let uv = b.vertices[f[0] as usize].uv;
            let packed = uv[0].round().max(0.0) as u32;
            assert_eq!(packed & 0x38_0000, 0x20_0000, "only the plain bit is set");
            let (c, water) = crate::planet_surface::unpack_uv_to_color(uv);
            assert!(!water);
            assert!((c[0] - 0.8).abs() < 0.01 && (c[1] - 0.7).abs() < 0.01, "color survived: {c:?}");
        }
    }

    #[test]
    fn registry_parses_the_shipped_ron() {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron"),
        )
        .expect("data/plants_visual.ron exists");
        let reg = PlantVisualRegistry::from_ron(&text).expect("plants_visual.ron parses");
        for id in [
            "amaranth", "apple", "orange", "lemon", "dandelion",
        ] {
            assert!(reg.get(id).is_some() || reg.crop(id).is_some(), "missing visual def for {id}");
        }
        // The grass beside the ship's streets glows, and a step on it never flashes: numbers that would are
        // refused.
        let g = reg.glow("street_grass").expect("its row can be drawn").expect("it is there");
        for (bad, says) in [(PlantGlow { rises_s: 0.05, ..g }, "rises_s"), (PlantGlow { halves_s: 0.1, ..g }, "halves_s"), (PlantGlow { nits: f32::NAN, ..g }, "nits")] {
            assert!(bad.check().unwrap_err().contains(says));
        }
        // Without a cap a wheat plot would draw its hundreds of plants one
        // by one; the shipped file must set one (2026-09-26).
        assert!(reg.plot_visual_cap > 0, "plants_visual.ron sets no plot_visual_cap");
        assert!(reg.plot_vertex_budget > 0, "plants_visual.ron sets no plot_vertex_budget");
    }

    /// A species' stage-model set is its `stage_models` entry, else its own
    /// id lowercased, and a file with no `stage_models` section still parses
    /// (2026-09-26).
    #[test]
    fn stage_model_for_uses_the_mapping_then_the_plant_id() {
        let reg = PlantVisualRegistry::from_ron(
            r#"(plants: {}, stage_models: { "coconut": "palmtree" })"#,
        )
        .expect("a stage_models section parses");
        assert_eq!(reg.stage_model_for("coconut"), "palmtree", "a mapped species uses its set");
        assert_eq!(reg.stage_model_for("Tomato"), "tomato", "an unmapped one uses its own id");
        let bare = PlantVisualRegistry::from_ron("(plants: {})").expect("no stage_models parses");
        assert_eq!(bare.stage_model_for("coconut"), "coconut");
    }

}
