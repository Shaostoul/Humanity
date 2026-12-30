//! `data/ship/outside_look.ron`: the colors of the leaves and the armor by day, and what they glow in on the dark side.

use std::f64::consts::TAU;

use serde::{Deserialize, Serialize};

use super::Checked;
use crate::det_math;

/// Red, green, blue, 0 to 1.
pub type Color = (f32, f32, f32);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutsideLook {
    pub wears: Wears,
    pub natural: Natural,
    /// One row for each crown.
    pub leaves: Vec<LeafLook>,
    pub film_lets_through: f32,
    pub cells_let_through: f32,
    pub straight_on: f32,
    pub keeps_white: f32,
    pub wing: Wing,
    pub armor: ArmorLook,
    pub hull: HullLook,
    pub glow: Glow,
    pub waves: Waves,
    pub stripes: Stripes,
    pub numbers: Numbers,
}

/// Which look each part of the outside has.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wears {
    pub petals: PetalsWear,
    pub hull: HullWear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PetalsWear {
    /// Bare clear film, solar cells and carbon (assets/shaders/leaf_film.wgsl).
    Natural,
    /// A wing of clear color over engraved gold (assets/shaders/leaf_wing.wgsl).
    Butterfly,
}

/// The drums, the still rings, their posts and the armor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HullWear {
    /// Bare steel and aluminum (assets/shaders/ship_metal.wgsl).
    Natural,
    Painted,
}

/// What each part is made of, with nothing laid on it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Natural {
    pub film: BareFilm,
    pub metal: BareMetal,
    pub armor: BareArmor,
}

/// The girders on the inside of a petal of armor, its hinge and the rams that shut it, metres. The shader draws the girders
/// (`vs_frame` in assets/shaders/ship_outside.wgsl), `LeavesAndArmor::bars` lays out the rest.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BareArmor {
    pub ribs_m: f64,
    pub beams_m: f64,
    pub deep_m: f64,
    /// Every third rib and the middle beam.
    pub main_deep_m: f64,
    /// From the hinge to the first rib, where the rams are fastened.
    pub begins_m: f64,
    /// From the middle of the number's sign to its edge.
    pub sign_m: f64,
    pub brackets: Brackets,
    pub rams: Rams,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brackets {
    /// How far up the plate.
    pub reach_m: f64,
    /// Half as wide at the axle and at the end.
    pub half_m: (f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rams {
    /// Where they stand, as a share of the way from the foot's middle to its corners.
    pub beside: f64,
    /// From the axle to where a ram is hinged to the still ring, at most.
    pub arm_m: f64,
    /// How far that is turned past the shut petal, degrees.
    pub before_deg: f64,
    pub housing_m: f64,
    pub rod_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BareFilm {
    /// What one layer lets through.
    pub film: Color,
    pub cells: Color,
    /// What it throws back to all sides.
    pub film_back: Color,
    pub cells_back: Color,
    /// The tint of its mirror, and how much of the light that mirror sends back straight on.
    pub film_mirror: Color,
    pub cells_mirror: Color,
    pub mirrors: f32,
    /// How much of what goes through is thrown to all sides on the way.
    pub haze: f32,
    pub carbon: Color,
    pub aluminum: Color,
    pub ribs: Ribs,
    pub hem_m: f32,
    pub folds: Folds,
    pub lights: Color,
    pub number_lights: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ribs {
    pub every_m: f32,
    /// Its radius.
    pub tube_m: f32,
    pub tape_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folds {
    pub across_m: (f32, f32, f32),
    /// How many times as long as it is wide a fold is.
    pub longer: f32,
    pub steep: (f32, f32, f32),
    pub billows: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BareMetal {
    pub steel: Color,
    pub aluminum: Color,
    /// Along the rolling lines and across them.
    pub rough: (f32, f32),
    pub plates_m: (f32, f32),
    pub blocks_m: (f32, f32),
    pub differs: f32,
    pub warps: f32,
    pub welds: Welds,
    pub block_welds: Welds,
    pub lights: Color,
    pub hull_lights: HullLights,
}

/// What shines on a drum's bare hull at night: work lamps in its frames, and the windows of the repair crews' walk.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullLights {
    pub lamps_every_m: f32,
    /// From a lamp's middle to its edge.
    pub lamp_m: f32,
    /// How far from a lamp the light on the steel fades.
    pub pool_m: f32,
    /// A window's width and height.
    pub windows_m: (f32, f32),
    pub windows_every_m: f32,
    /// The share of the windows that is lit.
    pub lit: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Welds {
    /// Half a seam's width.
    pub seam_m: f32,
    /// How far from it the steel has the colors heat leaves.
    pub colors_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafLook {
    /// The crown's id in flower.ron.
    pub id: String,
    pub glows: Color,
    /// Its clear colors, from the shaft over the middle to the dark margin.
    pub colors: (Color, Color, Color),
    /// How much more of the edge's color its tip has than its foot; under 0 it has less, and more of the shaft's.
    pub tips: f32,
    /// The row of lights in the margin, and the ring round the number.
    pub lights: Color,
    pub number: LeafNumber,
}

/// Where a leaf's number stands, in a round window.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafNumber {
    /// How far along the blade the window's middle is, 0 to 1.
    pub at: f32,
    /// The window's radius as a share of the leaf's width.
    pub window: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorLook {
    pub foot: Color,
    pub point: Color,
    pub rim: Color,
    pub glows: Color,
    pub veins: u32,
}

/// What a drum's hull wears.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullLook {
    pub paint: Color,
    pub paint_too: Color,
    pub frame: Color,
    pub band: Color,
    pub gold: Color,
    pub glows: Color,
    pub stripes: HullStripes,
    pub block_numbers: BlockNumbers,
    pub panels: Panels,
    pub names: Names,
    pub seams: Seams,
}

/// Along a drum's two ends and a still ring's two edges, where one turns past the other.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullStripes {
    pub wide_m: f32,
    pub pair_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockNumbers {
    /// 0: there are none.
    pub wide_m: f32,
    pub tall_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panels {
    pub along: u32,
    /// From one strip with the name to the next.
    pub around: u32,
    pub gap_m: f32,
    /// How tall their numbers are; 0: they have none.
    pub number_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    /// 0: the hull does not wear it.
    pub times: u32,
    pub tall_m: f64,
    pub strip_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seams {
    pub apart_m: f32,
    pub wide_m: f32,
    pub share: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glow {
    pub night_cd_m2: f32,
    pub day_cd_m2: f32,
    pub half_m: f32,
    pub clear_m: f32,
    /// The leaves' backs in a planet's shadow, as a share of the side toward the bow.
    pub behind: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waves {
    pub every_s: f64,
    pub long_m: f64,
    pub least: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stripes {
    pub moves: MovingStripes,
    pub still: StillStripes,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovingStripes {
    pub colors: (Color, Color),
    pub wide_m: f32,
    pub pair_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StillStripes {
    pub colors: (Color, Color),
    pub pairs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    pub color: Color,
    /// Which way round the ship is up, for the lamps of her two sides.
    pub up_deg: f64,
    pub on_leaf: OnLeaf,
    pub on_petal: Number,
}

/// What makes every leaf a butterfly's wing of clear color over engraved gold (assets/shaders/leaf_wing.wgsl). Metres, so that every
/// leaf is laid of pieces of the same size.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wing {
    pub gold: Color,
    pub panes: Panes,
    pub wire_m: f32,
    pub margin: Margin,
    pub grooves: Grooves,
    /// How much clear color lies over the ground at least, and how much more in the middle of a pane: the more, the deeper the color.
    pub depth: (f32, f32),
    /// How much light the gold has from the ship's side where the star is behind it, as a share of the star's.
    pub gold_from_ship: f32,
    pub near: Near,
}

/// What one sees from near by only: scales as on a butterfly's wing, rivets, and engraving in the gold.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Near {
    pub scale_m: f32,
    /// From one ridge of a scale to the next.
    pub ridge_m: f32,
    pub rivet_every_m: f32,
    pub rivet_round_m: f32,
    /// From one engraved line of the gold to the next.
    pub engraved_m: f32,
    /// How much the scales' color turns as one moves past them, 0 to 1.
    pub shimmer: f32,
}

/// The panes of color between the golden wires.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panes {
    /// How wide one is where it is as far from the point they fan out from as the blade is long.
    pub fan_m: f32,
    pub long_m: f32,
    /// How far behind the blade's foot that point is, in lengths of the blade.
    pub fan_from: f32,
}

/// The dark margin and its lights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Margin {
    /// Where it begins, as a share of the way from the shaft to the edge.
    pub from: f32,
    pub light_every_m: f32,
    pub light_round_m: f32,
}

/// The engraving of the ground under the color, which catches the star.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grooves {
    pub every_m: f32,
    /// How steep their sides are, 0 to 1.
    pub steep: f32,
    /// How far the ground of one pane leans against the next, 0 to 1.
    pub leans: f32,
}

/// The number itself.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnLeaf {
    pub color: Color,
    /// How tall, as a share of its window's radius.
    pub tall: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Number {
    pub tall_m: f32,
    /// How far along the leaf its middle stands, 0 to 1.
    pub at: f32,
}

impl OutsideLook {
    /// How much of the star's light a crown's leaves throw to all sides on the other side of them, for red, green and blue. `cells`: the
    /// share of them that carries solar cells.
    pub fn thrown(&self, crown: usize, cells: f32) -> [f32; 3] {
        match self.wears.petals {
            // About a quarter of a leaf is cells.
            PetalsWear::Butterfly => self.from_afar(crown).map(|c| c * (0.75 * self.film_lets_through + 0.25 * self.cells_let_through) * (1.0 - self.straight_on)),
            PetalsWear::Natural => {
                let b = &self.natural.film;
                // A tenth is carbon and lets nothing through.
                [(b.film.0, b.cells.0), (b.film.1, b.cells.1), (b.film.2, b.cells.2)].map(|(film, brown)| (film + (brown - film) * cells) * b.haze * 0.9)
            }
        }
    }

    /// How much of what comes through a leaf goes straight on.
    pub fn goes_straight_on(&self) -> f32 {
        match self.wears.petals {
            PetalsWear::Butterfly => self.straight_on,
            PetalsWear::Natural => 1.0 - self.natural.film.haze,
        }
    }

    /// A crown's leaves, as a butterfly's wings, as the eye mixes them from far away: about a seventh is gold, and a fifth the dark margin.
    pub fn from_afar(&self, crown: usize) -> [f32; 3] {
        let (l, g) = (&self.leaves[crown], self.wing.gold);
        let (a, b, c) = l.colors;
        [(a.0, b.0, c.0, g.0), (a.1, b.1, c.1, g.1), (a.2, b.2, c.2, g.2)].map(|(a, b, c, g)| 0.66 * (0.35 * a + 0.4 * b + 0.25 * c) + 0.14 * g)
    }

    /// How bright the glow is `along` metres from a foot at second `t`, from `waves.least` to 1. `own`: any number, so that no two
    /// leaves beat together.
    pub fn wave(&self, along: f64, own: f64, t: f64) -> f64 {
        let w = &self.waves;
        let beat = 0.5 + 0.5 * det_math::sin(TAU * (along / w.long_m - t / w.every_s) + own * 2.4);
        w.least + (1.0 - w.least) * det_math::powf(beat.max(0.0), 1.6)
    }

    /// How bright the glow is, candela a square metre, where `lit` (0 to 1) of the star's light falls.
    pub fn glow_cd_m2(&self, lit: f32) -> f32 {
        self.glow.night_cd_m2 + (self.glow.day_cd_m2 - self.glow.night_cd_m2) * lit.clamp(0.0, 1.0)
    }
}

/// Waves faster than this would come near what can make people ill (three flashes a second), seconds.
const NEVER_FASTER_S: f64 = 1.0;

impl Natural {
    fn check(&self) -> Result<(), String> {
        let (f, m) = (&self.film, &self.metal);
        let colors = [f.film, f.cells, f.film_back, f.cells_back, f.film_mirror, f.cells_mirror, f.carbon, f.aluminum, f.lights, f.number_lights, m.steel, m.aluminum, m.lights];
        let shares = [f.mirrors, f.haze, f.folds.steep.0, f.folds.steep.1, f.folds.steep.2, f.folds.billows, m.differs, m.warps];
        if colors.iter().any(|c| [c.0, c.1, c.2].iter().any(|v| !(0.0..=1.0).contains(v))) || !shares.iter().all(|v| (0.0..=1.0).contains(v)) {
            return Err("every color and share of the natural look must be 0 to 1".into());
        }
        let across = f.folds.across_m;
        let sizes = [f.ribs.tube_m, f.hem_m, across.0, across.1, across.2, m.plates_m.0, m.plates_m.1, m.blocks_m.0, m.blocks_m.1];
        if sizes.iter().any(|v| !(*v >= 0.1)) || !(f.ribs.every_m > 4.0 * f.ribs.tape_m) || !(f.ribs.tape_m >= 2.0 * f.ribs.tube_m) || !(f.folds.longer >= 1.0) {
            return Err("the natural look's tubes, tapes, folds, plates and blocks must be 10 cm or more, a rib's tape as wide as its tube, and the ribs four tapes apart or more".into());
        }
        let seams = [m.welds.seam_m, m.welds.colors_m, m.block_welds.seam_m, m.block_welds.colors_m];
        if seams.iter().any(|v| !(*v > 0.0)) || ![m.rough.0, m.rough.1].iter().all(|v| (0.02..=1.0).contains(v)) {
            return Err("the natural look's welds must be wider than nothing, and its steel 0.02 to 1 rough".into());
        }
        let a = &self.armor;
        // The shader draws 28 ribs and 9 beams.
        if !(a.ribs_m >= 90.0) || !(a.beams_m >= 100.0) || !(a.deep_m > 0.0) || !(a.main_deep_m >= a.deep_m) || !(a.begins_m >= 0.0) || !(a.sign_m > 0.0) {
            return Err("the armor's ribs must be 90 m apart or more, its beams 100, and its girders and its sign larger than nothing".into());
        }
        let (b, r) = (&a.brackets, &a.rams);
        if [b.reach_m, b.half_m.0, b.half_m.1, r.arm_m, r.housing_m, r.rod_m].iter().any(|v| !(*v > 0.0)) || !(r.rod_m < r.housing_m) || !(0.0..=1.0).contains(&r.beside) || !(5.0..=60.0).contains(&r.before_deg) {
            return Err("the armor's brackets and rams must be larger than nothing, a rod thinner than its housing, beside 0 to 1 and before_deg 5 to 60".into());
        }
        let h = &m.hull_lights;
        if !(h.lamp_m > 0.0) || !(h.pool_m > 0.0) || !(h.lamps_every_m > 4.0 * h.pool_m) || !(h.windows_m.0 > 0.0) || !(h.windows_m.1 > 0.0) || !(h.windows_every_m > h.windows_m.0) || !(0.0..=1.0).contains(&h.lit) {
            return Err("the hull's lamps must stand four pools apart or more, its windows farther apart than one is wide, and their lit share be 0 to 1".into());
        }
        Ok(())
    }
}

impl Checked for OutsideLook {
    fn check(&self) -> Result<(), String> {
        if self.leaves.is_empty() {
            return Err("leaves must not be empty".into());
        }
        let (a, s, h, w, n) = (&self.armor, &self.stripes, &self.hull, &self.wing, &self.numbers.on_leaf);
        let few = [h.paint, h.paint_too, h.frame, h.band, h.gold, h.glows, w.gold, n.color, a.foot, a.point, a.rim, a.glows, s.moves.colors.0, s.moves.colors.1, s.still.colors.0, s.still.colors.1, self.numbers.color];
        if self.leaves.iter().flat_map(|l| [&l.colors.0, &l.colors.1, &l.colors.2, &l.lights, &l.glows]).chain(&few).any(|c| [c.0, c.1, c.2].iter().any(|v| !(0.0..=1.0).contains(v))) {
            return Err("every color must be 0 to 1".into());
        }
        self.natural.check()?;
        if ![self.film_lets_through, self.cells_let_through, self.straight_on, self.keeps_white].iter().all(|v| (0.0..=1.0).contains(v)) || !(0.0..=1.0).contains(&self.waves.least) {
            return Err("what the film and the cells let through and the waves' least must be 0 to 1".into());
        }
        if !(self.waves.every_s >= NEVER_FASTER_S) || !(self.waves.long_m > 0.0) {
            return Err(format!("the waves must be {NEVER_FASTER_S} second apart or more: faster light can make people ill"));
        }
        if !(self.glow.night_cd_m2 >= 0.0 && self.glow.day_cd_m2 >= 0.0 && (0.0..=1.0).contains(&self.glow.behind)) || !(s.moves.pair_m > 0.0) || s.still.pairs == 0 {
            return Err("the glow must be 0 or more, and the stripes longer than nothing".into());
        }
        if [w.panes.fan_m, w.panes.long_m, w.wire_m, w.margin.light_every_m, w.margin.light_round_m, w.grooves.every_m].iter().any(|v| !(*v >= 1.0)) || !(w.panes.fan_from > 0.0) {
            return Err("the wing's panes, wires, lights and grooves must be a metre or more, and its panes fan out from behind its foot".into());
        }
        let near = &w.near;
        if [near.scale_m, near.ridge_m, near.rivet_every_m, near.rivet_round_m, near.engraved_m].iter().any(|v| !(*v >= 0.05)) || !(2.0 * near.rivet_round_m < near.rivet_every_m) {
            return Err("the wing's scales, ridges, rivets and engraved lines must be 5 cm or more, and its rivets farther apart than they are wide".into());
        }
        if self.leaves.iter().any(|l| !(-1.0..=1.0).contains(&l.tips)) {
            return Err("a leaf's tips must be -1 to 1".into());
        }
        if ![w.margin.from, w.grooves.steep, w.grooves.leans, w.gold_from_ship, w.near.shimmer].iter().all(|v| (0.0..=1.0).contains(v)) || ![w.depth.0, w.depth.1].iter().all(|v| (0.0..=3.0).contains(v)) {
            return Err("the wing's margin, grooves, gold_from_ship and shimmer must be 0 to 1, and its depth 0 to 3".into());
        }
        if self.leaves.iter().any(|l| !(0.0..=1.0).contains(&l.number.at) || !(l.number.window > 0.0 && l.number.window <= 0.5)) || !(n.tall > 0.0 && n.tall <= 1.2) {
            return Err("a leaf's number must stand 0 to 1 along it, in a window up to half its width, 0 to 1.2 of that tall".into());
        }
        if h.names.times > 16 || !(1..=20).contains(&h.panels.along) || !(1..=20).contains(&h.panels.around) {
            return Err("the hull needs 16 names round it at most, and 1 to 20 panels along and around".into());
        }
        if !(h.stripes.wide_m > 0.0 && h.stripes.pair_m > 0.0 && h.block_numbers.wide_m >= 0.0 && h.block_numbers.tall_m > 0.0 && h.panels.number_m >= 0.0 && h.names.tall_m > 0.0 && h.names.strip_m > 0.0 && h.seams.apart_m >= 50.0) {
            return Err("the hull's stripes, names and strips must be larger than nothing, its bands and numbers not smaller, and its seams 50 m apart or more".into());
        }
        Ok(())
    }
}
