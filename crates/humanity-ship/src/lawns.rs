//! LAWNS: THE GRASS AND THE FLOWERS THAT GROW ON A GROUND (2026-12-24; docs/design/home-grid.md section 13.7).
//!
//! WHY. A lawn was a flat sheet in two browns and a green. The operator: "We're living our entire lives on here
//! so we want it to be fun lively beautiful and morale boosting. Hence all the plants and art and animals."
//!
//! HOW. What grows on a ground is a row of data/ship/lawns.ron, named by the ground's look (data/ship/looks.ron):
//! its blades, a row for each distance they are drawn to, the flowers among them, and what is planted there: a border's
//! perennials, in groups of a kind, the low ones in front. A flower or a plant is named by its row of `crops` in
//! data/plants_visual.ron, which says what it is made of. The blades stand in PATCHES, squares of
//! `PATCH_M` and, farther off, of more (`Blades::patch_m`): a patch is one mesh for each distance and variant, made
//! once (`Lawn::patch`) and laid many times over the ground, each time turned, stretched to its place and coloured as
//! the ground is there (src/engine/lawns.rs). In a lawn that grows in clumps there are thinner patches and thicker ones
//! (`FULL`), laid where the Earth's fields put its clumps.
//! A patch stands one high and is stretched to its height, so a vertex's own height says how far up its blade it
//! is: the shader darkens it toward the foot and bends it in the wind by that.
//!
//! A blade is seen from one side only, the side it leans away from, and each faces its own way: a blade with two
//! sides costs twice as much and shows half of itself to anyone.

use std::path::Path;

use glam::Vec3;
use humanity_core::vertex::Vertex;
use serde::{Deserialize, Serialize};

use crate::det_math::{cos, exp, sin};
use crate::home_fence::{Chance, Mesh};

/// The file, under data/.
pub const LAWNS_FILE: &str = "ship/lawns.ron";
/// A patch's side close by, metres.
pub const PATCH_M: f32 = 0.5;
/// How many different patches there are of each distance.
pub const VARIANTS: u32 = 3;
/// And one more, for the edge of a ground: on two of its sides (low x and low z) no blade leans out over it, so that none comes
/// through a fence or lies on a path. The engine turns it so that they lie along the edge.
pub const AT_THE_EDGE: u32 = VARIANTS;
/// How full a patch may be where a lawn grows in clumps: times as many blades as its row says.
pub const FULL: [f32; 5] = [0.3, 0.65, 1.0, 1.4, 1.9];
/// The thinnest patch (`FULL`'s first) is the short turf between the clumps, half as high as the rest (src/engine/lawns.rs), and has
/// this many times the blades that its fullness says: with fewer and nothing else it was a flat sheet with a few long hairs.
pub const TURF: f32 = 3.0;
/// How much lighter than the ground's colour a row's blades are where it does not say (`Blades::light`).
const LIGHTER: f32 = 1.38;
/// Which of `FULL` is a lawn's own thickness.
pub const EVEN: usize = 2;
/// The most pieces a blade may have.
const MOST_PIECES: u32 = 8;
/// How light the foot of a blade is beside its tip: the shader's `LAWN_FOOT` (90-fragment-main.wgsl).
pub const FOOT: f32 = 0.35;
/// The bit of a vertex's packed colour by which the shader knows living leaf, which light shines through
/// (humanity-terrain's `PlantOrgan::Leaf`).
const LEAF: f32 = 524_288.0;
/// How far a blade's two edges turn to their own sides, sideways for each unit forward (35 degrees): a flat blade then shines
/// as a hollow one does.
const HOLLOW: f32 = 0.7;

/// The file (`LAWNS_FILE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lawns {
    pub lawns: Vec<Lawn>,
    /// Nearer the eye than this (to its foot) a flower or a plant is drawn at its finest, metres: its leaves and petals of many small pieces.
    pub close_to_m: f32,
    /// How far from the eye a flower among the blades is drawn whole, plain, and as a dot of its colour, metres.
    pub flowers_to_m: (f32, f32, f32),
    /// The same of what is planted.
    pub plants_to_m: (f32, f32, f32),
    /// Who comes to what flowers; left out, nobody does.
    #[serde(default)]
    pub visitors: Option<Visitors>,
    /// How the flowers and the plants give way as you walk through them; left out, they stand as they are.
    #[serde(default)]
    pub brush: Option<Brush>,
}

/// THE BUTTERFLIES AND THE BEES AT THE FLOWERS, by day (src/engine/small_life.rs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visitors {
    /// From which hour of the ship's day to which.
    pub hours: (f32, f32),
    /// How near you a flower is whose visitor is drawn, metres.
    pub to_m: f32,
    /// How many of the flowers there have one: of those in a lawn, and of those planted in a bed. Shares, 0 to 1.
    pub in_a_lawn: f32,
    pub in_a_bed: f32,
    /// The most in a frame, the nearest first.
    pub most: usize,
    pub kinds: Vec<Visitor>,
}

/// One kind of them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visitor {
    pub name: String,
    pub is: Flier,
    /// A butterfly across its open wings, a bee from head to tail, millimetres.
    pub size_mm: f32,
    /// Red, green and blue, 0 to 255: a butterfly's wings, their edges and the spot on each; a bee's fore part, its band and
    /// its tail.
    pub colours: [(u8, u8, u8); 3],
    /// How many of the visitors are its, beside the other kinds.
    #[serde(default = "one")]
    pub share: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flier {
    Butterfly,
    Bee,
}

impl Visitors {
    fn wrong(&self) -> Option<String> {
        let own = [pair("hours", self.hours, 0.0, 24.0), within("to_m", self.to_m, 1.0, 60.0), within("in_a_lawn", self.in_a_lawn, 0.0, 1.0), within("in_a_bed", self.in_a_bed, 0.0, 1.0)];
        let most = (self.most > 200).then(|| format!("most must be 200 at most, not {}", self.most));
        let kinds = self.kinds.iter().flat_map(|k| [within(&format!("{}'s size_mm", k.name), k.size_mm, 3.0, 300.0), within(&format!("{}'s share", k.name), k.share, 0.0, 100.0)]);
        own.into_iter().chain([most]).chain(kinds).flatten().next()
    }
}

/// What grows on one ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lawn {
    /// The ground: a row of data/ship/looks.ron.
    pub look: String,
    /// Its shortest blades and its tallest, centimetres.
    #[serde(default = "a_hand")]
    pub tall_cm: (f32, f32),
    /// How far a blade's tip falls over, at most: a share of its height.
    #[serde(default)]
    pub lean: f32,
    /// Whether a mower goes over it: its blades are cut off, and so as wide at the top as below. Left out, they end in a point.
    #[serde(default)]
    pub cut: bool,
    /// What a blade's colour is multiplied by, each blade dealt one. (1, 1, 1) is the ground's own.
    #[serde(default)]
    pub tints: Vec<(f32, f32, f32)>,
    /// The dead part of a blade; left out, none is.
    #[serde(default)]
    pub dry: Option<Dry>,
    /// How uneven it stands: 0 as thick everywhere, 1 in clumps as a meadow on Earth.
    #[serde(default)]
    pub clumps: f32,
    /// The mower's stripes; left out, there are none.
    #[serde(default)]
    pub stripes: Option<Stripes>,
    /// The grass that has come into ear; left out, none has.
    #[serde(default)]
    pub ears: Option<Ears>,
    /// Its blades, a row for each distance, nearest first; none where only plants stand.
    #[serde(default)]
    pub blades: Vec<Blades>,
    /// What flowers among them.
    #[serde(default)]
    pub flowers: Vec<Growing>,
    /// What is planted there.
    #[serde(default)]
    pub planted: Option<Planted>,
}

fn a_hand() -> (f32, f32) {
    (5.0, 10.0)
}

/// A mower goes up and down: strips along the ship's axis in which the blades lie away from you and towards you by turns, one lighter than
/// the next. As far as the patches are no wider than a strip.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stripes {
    pub wide_m: f32,
    /// How much lighter the one is than the lawn, and the other darker: a share.
    pub light: f32,
}

/// Grass that has come into ear: thin stalks that stand over the rest, each with its seed head.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ears {
    /// How many to a square metre, close by; as many fewer farther off as there are fewer blades.
    pub per_m2: u32,
    /// How long a seed head is and how wide, centimetres.
    pub long_cm: f32,
    pub wide_cm: f32,
    /// What the ground's colour is multiplied by in one, each dealt one of these.
    pub tints: Vec<(f32, f32, f32)>,
}

/// WHAT IS PLANTED IN A BED: groups of one kind each, as a gardener plants them, in places `apart_cm` from each other. Which kind a
/// group is goes by how deep in the bed it stands, so the low ones are in front and the tall ones at the back
/// (`gardens::GroundArea::back` says where the back is).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planted {
    pub apart_cm: f32,
    /// How wide a group is, metres.
    pub group_m: f32,
    /// Which of the `kinds` covers the soil in the places that a group leaves open (`Kind::fill`); left out, they are bare.
    #[serde(default)]
    pub under: Option<String>,
    /// How far a plant's leaves may hang over the bed's open edges, onto a path or a lawn, centimetres.
    #[serde(default)]
    pub over_cm: f32,
    pub kinds: Vec<Kind>,
}

/// One kind of plant in a bed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    /// A row of `crops` in data/plants_visual.ron.
    pub plant: String,
    /// Where it stands, from the front edge, 0, to the back, 1.
    pub depth: (f32, f32),
    /// How many of the groups there are its, beside the other kinds.
    #[serde(default = "one")]
    pub share: f32,
    /// How many of its group's places have one: 1 all, less the wider the plant is.
    #[serde(default = "one")]
    pub fill: f32,
    /// How large each is beside its row's size, from the smallest to the largest.
    #[serde(default = "about_as_large")]
    pub size: (f32, f32),
}

fn one() -> f32 {
    1.0
}

fn about_as_large() -> (f32, f32) {
    (0.88, 1.1)
}

impl Planted {
    /// The kind that covers the soil between the others.
    pub fn below(&self) -> Option<&Kind> {
        self.under.as_ref().and_then(|name| self.kinds.iter().find(|k| k.plant == *name))
    }

    /// Which kind stands `depth` deep in the bed in a group whose own number, 0 to 1, is `dealt`.
    pub fn kind(&self, depth: f32, dealt: f32) -> Option<&Kind> {
        let here = || self.kinds.iter().filter(|k| (k.depth.0..=k.depth.1).contains(&depth));
        let mut left = dealt.clamp(0.0, 0.999_999) * here().map(|k| k.share).sum::<f32>();
        here().find(|k| {
            left -= k.share;
            left < 0.0
        })
    }
}

/// How much of a blade is dead, and its colour.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dry {
    /// What the ground's colour is multiplied by there.
    pub tint: (f32, f32, f32),
    /// From how much of a blade to how much, each blade dealt its own; below 0 is none.
    pub share: (f32, f32),
}

/// How many blades are made of a row's, and how wide: what Settings > Graphics say of the grass (src/engine/lawns.rs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Making {
    /// Times as many as the row says.
    pub blades: f32,
    /// Times as wide.
    pub wide: f32,
    /// Whether those of more than one piece bend; else each is one triangle.
    pub bent: bool,
}

/// The blades drawn up to a distance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blades {
    pub to_m: f32,
    /// How many to a square metre, with the grass settings as shipped.
    pub per_m2: u32,
    /// How wide a blade is at its foot, millimetres.
    pub wide_mm: f32,
    /// Of how many pieces it is, one over the other: a single triangle, or bowed.
    pub pieces: u32,
    /// How dark the ground between them is, 0 black to 1 as it is; left out, the ground's own shows.
    #[serde(default)]
    pub between: Option<f32>,
    /// How much lighter its blades are than the ground's colour (src/engine/lawns.rs multiplies by it and by `Lawn::lightest`),
    /// since a blade's foot is darker (`LAWN_FOOT` in the shader), each is a little darker than its tint (`Lawn::patch`) and it is
    /// dark between them: worked out so that a lawn is about as light near as far.
    #[serde(default = "lighter")]
    pub light: f32,
}

fn lighter() -> f32 {
    LIGHTER
}

/// How what grows gives way to somebody who walks through it (src/engine/brushed.rs).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brush {
    /// How far from the middle of your legs a plant moves, metres.
    pub reach_m: f32,
    /// How far over it goes right beside them, degrees.
    pub over_deg: f32,
    /// Half of the way back it has after this long, seconds; it swings past and stands still after about six times that.
    pub back_s: f32,
}

impl Brush {
    fn wrong(&self) -> Option<String> {
        [within("reach_m", self.reach_m, 0.05, 2.0), within("over_deg", self.over_deg, 0.0, 80.0), within("back_s", self.back_s, 0.02, 2.0)].into_iter().flatten().next()
    }
}

/// A flower that grows in a lawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growing {
    /// A row of `crops` in data/plants_visual.ron.
    pub flower: String,
    /// How many to a square metre, on average.
    pub per_m2: f32,
    /// And how many more within a metre of the lawn's edge.
    #[serde(default)]
    pub at_edge: f32,
    /// How wide the drifts are that it grows in, metres.
    pub drift_m: f32,
    /// How large each is beside its row's size, from the smallest to the largest.
    #[serde(default = "about_as_large")]
    pub size: (f32, f32),
}

impl Lawns {
    /// Parse the file's text and check that all of it can be drawn.
    pub fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        for (n, lawn) in l.lawns.iter().enumerate() {
            if l.lawns[..n].iter().any(|o| o.look == lawn.look) {
                return Err(format!("two lawns grow on {}", lawn.look));
            }
            if let Some(wrong) = lawn.wrong() {
                return Err(format!("the lawn on {}: {wrong}", lawn.look));
            }
        }
        for (what, to) in [("flowers_to_m", l.flowers_to_m), ("plants_to_m", l.plants_to_m)] {
            if !(0.0 < l.close_to_m && l.close_to_m < to.0) {
                return Err(format!("close_to_m must be over 0 and under the first of {what}, not {}", l.close_to_m));
            }
            if !(0.0 < to.0 && to.0 < to.1 && to.1 < to.2 && to.2 <= FAR_M) {
                return Err(format!("{what} must go from near to far, {FAR_M} m at most, not {to:?}"));
            }
        }
        if let Some(wrong) = l.visitors.as_ref().and_then(Visitors::wrong) {
            return Err(format!("visitors: {wrong}"));
        }
        if let Some(wrong) = l.brush.as_ref().and_then(Brush::wrong) {
            return Err(format!("brush: {wrong}"));
        }
        Ok(l)
    }

    /// The file from `data_dir`; one this version cannot read is the copy built into the exe, and the log and
    /// the screen say so.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, LAWNS_FILE, Self::parse)
    }

    /// Which lawn grows on the look `look`.
    pub fn on(&self, look: &str) -> Option<usize> {
        self.lawns.iter().position(|l| l.look == look)
    }

    /// Every flower and plant that grows in them, each once, by its row of `crops` in data/plants_visual.ron.
    pub fn plants(&self) -> std::collections::BTreeSet<&str> {
        let flowers = self.lawns.iter().flat_map(|l| &l.flowers).map(|g| g.flower.as_str());
        let planted = self.lawns.iter().filter_map(|l| l.planted.as_ref()).flat_map(|p| &p.kinds).map(|k| k.plant.as_str());
        flowers.chain(planted).collect()
    }
}

/// The farthest anything of a lawn may be drawn, metres: as far as Settings > Graphics' Grass: draw distance goes.
const FAR_M: f32 = 250.0;
/// The most blades a square metre may have.
const MOST_BLADES: u32 = 12_000;

/// Said when `v` is not from `lo` to `hi`.
fn within(what: &str, v: f32, lo: f32, hi: f32) -> Option<String> {
    (!(lo..=hi).contains(&v)).then(|| format!("{what} must be {lo} to {hi}, not {v}"))
}

/// The same of a pair that goes from less to more.
fn pair(what: &str, v: (f32, f32), lo: f32, hi: f32) -> Option<String> {
    let backwards = (v.0 > v.1).then(|| format!("{what} must go from less to more, not {v:?}"));
    backwards.or_else(|| within(what, v.0, lo, hi)).or_else(|| within(what, v.1, lo, hi))
}

impl Blades {
    /// The side of its patches, metres: twice as wide each time they are about twice as far off, so that a frame has
    /// about as many places however far the grass goes.
    pub fn patch_m(&self) -> f32 {
        match self.to_m {
            to if to <= 12.0 => PATCH_M,
            to if to <= 30.0 => PATCH_M * 2.0,
            to if to <= 70.0 => PATCH_M * 4.0,
            _ => PATCH_M * 8.0,
        }
    }
}

impl Lawn {
    fn wrong(&self) -> Option<String> {
        if self.blades.is_empty() != self.tints.is_empty() {
            return Some("its blades need a tint, and its tints a row of blades".into());
        }
        if self.blades.is_empty() && self.planted.is_none() {
            return Some("it needs blades or something planted".into());
        }
        if self.blades.windows(2).any(|w| w[0].to_m >= w[1].to_m) {
            return Some("its blades must go from the nearest to the farthest".into());
        }
        let own = [pair("tall_cm", self.tall_cm, 1.0, 200.0), within("lean", self.lean, 0.0, 1.0)];
        let all_tints = self.tints.iter().chain(self.dry.iter().map(|d| &d.tint));
        let tints = all_tints.flat_map(|&(r, g, b)| [r, g, b].map(|v| within("a tint", v, 0.05, 3.0)));
        let uneven = [within("clumps", self.clumps, 0.0, 1.0), self.dry.and_then(|d| pair("dry's share", d.share, -1.0, 1.0))];
        let blades = self.blades.iter().flat_map(|b| {
            [
                within("to_m", b.to_m, 0.5, FAR_M),
                within("per_m2", b.per_m2 as f32, 0.0, MOST_BLADES as f32),
                within("wide_mm", b.wide_mm, 0.5, 300.0),
                within("pieces", b.pieces as f32, 1.0, MOST_PIECES as f32),
                within("between", b.between.unwrap_or(1.0), 0.0, 1.0),
                within("light", b.light, 0.2, 3.0),
            ]
        });
        let flowers = self.flowers.iter().flat_map(|g| {
            [within("per_m2", g.per_m2, 0.0, 200.0), within("at_edge", g.at_edge, 0.0, 200.0), within("drift_m", g.drift_m, 0.5, 500.0), pair("a flower's size", g.size, 0.2, 2.5)]
        });
        let stripes = self.stripes.iter().flat_map(|s| [within("the stripes' wide_m", s.wide_m, 0.2, 10.0), within("the stripes' light", s.light, 0.0, 0.5)]);
        let ears = self.ears.iter().flat_map(|e| {
            let none = e.tints.is_empty().then(|| "the ears need a tint".to_string());
            [none, within("the ears' per_m2", e.per_m2 as f32, 0.0, 2000.0), within("the ears' long_cm", e.long_cm, 0.5, 60.0), within("the ears' wide_cm", e.wide_cm, 0.05, 10.0)]
        });
        let planted = self.planted.iter().flat_map(|p| {
            let kinds = p.kinds.iter().flat_map(|k| [pair("a plant's depth", k.depth, 0.0, 1.0), within("a plant's share", k.share, 0.0, 100.0), within("a plant's fill", k.fill, 0.0, 1.0), pair("a plant's size", k.size, 0.2, 2.5)]);
            // Wherever one stands there is a kind for it.
            let bare = (0..=20).map(|n| n as f32 * 0.05).find(|d| p.kind(*d, 0.5).is_none()).map(|d| format!("nothing is planted {d:.2} deep in it"));
            let under = p.under.as_ref().filter(|_| p.below().is_none()).map(|name| format!("under, {name}, is none of its kinds"));
            [within("apart_cm", p.apart_cm, 10.0, 300.0), within("group_m", p.group_m, 0.2, 30.0)].into_iter().chain(kinds).chain([bare, under]).collect::<Vec<_>>()
        });
        own.into_iter().chain(uneven).chain(tints).chain(blades).chain(flowers).chain(stripes).chain(ears).chain(planted).flatten().next()
    }

    /// Its tallest blade, metres.
    pub fn tall_m(&self) -> f32 {
        self.tall_cm.1 * 0.01
    }

    /// How far from the eye each of its rows is drawn while grass is drawn to `far_m`, metres, nearest first.
    pub fn reaches(&self, far_m: f32) -> Vec<(usize, f32)> {
        // The first row that goes as far is the last.
        let last = self.blades.iter().position(|b| b.to_m >= far_m).unwrap_or(self.blades.len());
        self.blades.iter().take(last + 1).enumerate().map(|(row, b)| (row, b.to_m.min(far_m))).collect()
    }

    /// Which of `FULL` its row `row` is made in. Farther off a patch is wider than a clump, and all are alike.
    pub fn fulls(&self, row: usize) -> std::ops::Range<usize> {
        if self.clumps > 0.0 && self.blades[row].patch_m() <= PATCH_M {
            0..FULL.len()
        } else {
            EVEN..EVEN + 1
        }
    }

    /// How many blades a patch of its row `row` has, `full` of `FULL`.
    pub fn count(&self, row: usize, full: usize, how: &Making) -> usize {
        let of = &self.blades[row];
        let turf = if full == 0 { TURF } else { 1.0 };
        (of.per_m2 as f32 * of.patch_m() * of.patch_m() * FULL[full] * turf * how.blades).round() as usize
    }

    /// The lightest colour a blade of it may have, as a share of the ground's: what its patches' own colours are a
    /// share of.
    pub fn lightest(&self) -> f32 {
        let dry = self.dry.map_or((1.0, 0.0), |d| (d.tint.0.max(d.tint.1).max(d.tint.2), d.share.1.max(0.0)));
        let ears = self.ears.iter().flat_map(|e| &e.tints);
        let most = self.tints.iter().chain(ears).flat_map(|t| [t.0, t.1, t.2]).fold(1.0, f32::max);
        most.max(most + (dry.0 - most) * dry.1)
    }

    /// How dark the ground between the blades of its row `row` is: there, at the next row and at the one before, which the shader
    /// goes over from and to. The ground's own, 1, past the last that has a dark of its own.
    fn darks(&self, row: usize) -> Option<[f32; 3]> {
        let of = |row: usize| self.blades.get(row).and_then(|b| b.between);
        let own = of(row)?;
        Some([own, of(row + 1).unwrap_or(1.0), row.checked_sub(1).map_or(own, |before| of(before).unwrap_or(1.0))])
    }

    /// Of how many pieces a blade of its row `row` is made, and how wide, metres. One that would bend and does not is wider, so that
    /// there is as much leaf.
    fn blade(&self, row: usize, how: &Making) -> (u32, f32) {
        let of = &self.blades[row];
        let pieces = if how.bent { of.pieces } else { 1 };
        (pieces, of.wide_mm * 0.001 * how.wide * Blade::leaf(of.pieces, self.cut) / Blade::leaf(pieces, self.cut))
    }

    /// HOW LIGHT ITS ROW `row` IS FROM ABOVE, its blades in their light and the dark between them together, as a share of its ground's
    /// colour: for an eye whose way there goes `up` metres up for each metre of it (1 straight over it), where the tallest blades are
    /// `tall_m` high. To somebody standing on a lawn the blades hide the ground, and `light` and `between` are made for that; from a
    /// roof it is mostly the ground that is seen, and every row has its own dark there, so each was a ring round the eye in squares
    /// (BUG-NEW-31). Blades stand where they stand by chance, so what one leaves to see behind it is as light through a leafy tree.
    pub fn from_above(&self, row: usize, tall_m: f32, up: f32, how: &Making) -> f32 {
        /// Four of the ways they lean, each for the one beside it: the cosines of the middles of the four quarters of a half turn.
        const WAYS: [f32; 4] = [0.923_88, 0.382_68, -0.382_68, -0.923_88];
        const SLICES: u32 = 4;
        let (of, up) = (&self.blades[row], up.clamp(0.05, 1.0));
        let (pieces, wide) = self.blade(row, how);
        let blades = self.count(row, EVEN, how) as f32 / (of.patch_m() * of.patch_m());
        // The blade of middling height, leaning half as far as one may.
        let high = (self.tall_cm.0 / self.tall_cm.1 + 1.0) * 0.5;
        let (stands, leans) = (high * tall_m, self.lean * high * self.tall_m() * 0.5);
        let level = (1.0 - up * up).sqrt();
        // How much leaf lies before a square metre of ground of a piece as wide as a blade that goes `high` of its height up and `over` of its
        // way over: its bent tip lies flat to somebody above it, and its foot hardly shows.
        let leaf = |high: f32, over: f32| {
            let shows = WAYS.iter().map(|way| (leans * over * up + stands * high * way * level).abs()).sum::<f32>() / WAYS.len() as f32;
            blades * wide * shows / up
        };
        let tint = self.tints.iter().map(|t| 0.2126 * t.0 + 0.7152 * t.1 + 0.0722 * t.2).sum::<f32>() / self.tints.len().max(1) as f32;
        let (mut seen, mut left) = (0.0, 1.0);
        // From the tips down, each slice before what is under it.
        for (k, n) in (0..pieces).rev().flat_map(|k| (0..SLICES).rev().map(move |n| (k, n))) {
            let (foot, tip) = (Blade::at(k, pieces, self.cut), Blade::at(k + 1, pieces, self.cut));
            let t = (n as f32 + 0.5) / SLICES as f32;
            let (at, width) = (foot.0 + (tip.0 - foot.0) * t, foot.2 + (tip.2 - foot.2) * t);
            let past = exp(-leaf(tip.0 - foot.0, tip.1 - foot.1) * width / SLICES as f32);
            // A blade's own light is 0.8 to 1 (`patch`), and how dark it is below goes by the height of the tallest.
            seen += left * (1.0 - past) * of.light * 0.9 * tint * (FOOT + (1.0 - FOOT) * at * high);
            left *= past;
        }
        seen + left * of.between.unwrap_or(1.0)
    }

    /// How many ears a patch of its row `row` has, `full` of `FULL`: none where its blades are wider than a stalk would show.
    pub fn ears(&self, row: usize, full: usize, how: &Making) -> usize {
        let (Some(e), Some(of), Some(first)) = (&self.ears, self.blades.get(row), self.blades.first()) else { return 0 };
        if full == 0 || of.patch_m() > PATCH_M {
            return 0;
        }
        let fewer = (of.per_m2 as f32 / first.per_m2.max(1) as f32).sqrt();
        (e.per_m2 as f32 * of.patch_m() * of.patch_m() * FULL[full] * fewer * how.blades.min(1.0)).round() as usize
    }

    /// Patch `variant` of its row `row` of blades, `full` of `FULL`, middle at the origin and one high. Its colours are
    /// shares of `lightest`, and the dark between the blades of `Blades::light` besides, so that it is as dark as it says.
    pub fn patch(&self, row: usize, full: usize, variant: u32, how: &Making) -> Mesh {
        let of = &self.blades[row];
        let side = of.patch_m();
        let mut out: Mesh = (Vec::new(), Vec::new());
        let most = self.lightest();
        if let Some(darks) = self.darks(row) {
            ground(&mut out, side, darks.map(|d| d / (of.light * most)));
        }
        let count = self.count(row, full, how);
        let (pieces, wide) = self.blade(row, how);
        // Its own dice: the look's name, the row and the variant, mixed (FNV-1a).
        let name = format!("{}/{row}/{variant}", self.look);
        let mut chance = Chance(name.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)));
        let blotches = Blotches::new(side, &mut chance);
        for n in 0..count {
            // An even spread with no rows in it: each blade steps on by the plastic number's two shares
            // (M. Roberts' R2 sequence), and a little to a side.
            let step = |by: f32, c: &mut Chance| ((n as f32 + 0.5) * by + c.next() * 0.02).fract() - 0.5;
            let mut root = Vec3::new(step(0.754_877_7, &mut chance), 0.0, step(0.569_840_3, &mut chance)) * side;
            let low = self.tall_cm.0 / self.tall_cm.1;
            let high = low + (1.0 - low) * chance.next();
            let mut way = chance.next() * std::f32::consts::TAU;
            let over = self.lean * high * self.tall_m() * chance.next();
            if variant == AT_THE_EDGE {
                // Its foot whole on its own side too, as far as a blade that wide can be.
                let least = (wide - side).min(0.0) * 0.5;
                root = root.max(Vec3::new(least, 0.0, least));
                way = held_in(root, way, over, side * 0.5);
            }
            let mut tint = Vec3::from(self.tints[(chance.next() * self.tints.len() as f32) as usize % self.tints.len()]);
            if let Some(d) = self.dry {
                let dead = d.share.0 + (d.share.1 - d.share.0) * chance.next();
                tint = tint.lerp(d.tint.into(), dead.max(0.0));
            }
            // Each a little lighter or darker than its tint.
            let light = (0.8 + 0.2 * chance.next()) / most * blotches.at(root);
            let blade = Blade { root, way, high, over, wide, pieces, cut: self.cut, uv: packed((tint * light).to_array(), true) };
            blade.stand(&mut out, self.tall_m());
        }
        for _ in 0..self.ears(row, full, how) {
            let Some(e) = &self.ears else { break };
            let root = Vec3::new(chance.next() - 0.5, 0.0, chance.next() - 0.5) * side;
            // Over the most of its blades.
            let high = 0.82 + 0.18 * chance.next();
            let mut way = chance.next() * std::f32::consts::TAU;
            let over = self.lean * 0.6 * high * self.tall_m() * chance.next();
            if variant == AT_THE_EDGE {
                way = held_in(root, way, over, side * 0.5);
            }
            let tint = Vec3::from(e.tints[(chance.next() * e.tints.len() as f32) as usize % e.tints.len()]);
            let uv = |light: f32| packed((tint * light / most).to_array(), true);
            // Wider the farther off, as the blades are.
            let wider = of.wide_mm / self.blades[0].wide_mm;
            let stalk = Ear { root, way, high, over, long: (e.long_cm * 0.01 / self.tall_m()).min(0.6), wide: e.wide_cm * 0.01 * (0.7 + 0.6 * chance.next()) * wider.min(2.0), uv: (uv(0.7), uv(0.85 + 0.15 * chance.next())) };
            stalk.stand(&mut out);
        }
        out
    }
}

/// The lighter and darker places in a patch wider than a metre. Such a patch has one colour of its ground's (src/engine/lawns.rs), so without
/// them a lawn is one flat green from where they begin. They come to nothing over the whole of it, so that no patch is a lighter square
/// than the next, and run over its sides: these are all alike and the same from either end, so that any two patches meet, however they are
/// turned, and no line shows between them.
struct Blotches {
    side: f32,
    /// How light it is at each crossing of a grid `GRID` wide, -1 to 1.
    grid: [[f32; Self::GRID + 1]; Self::GRID + 1],
}

impl Blotches {
    const GRID: usize = 5;
    /// How light each side is from one corner to the other: the same from either end.
    const ALONG: [f32; Self::GRID + 1] = [0.45, -0.6, 0.3, 0.3, -0.6, 0.45];
    /// How much lighter or darker a place is at the most.
    const MOST: f32 = 0.24;

    /// Those of a patch `side` wide, by its own dice: none where it is no wider than a metre.
    fn new(side: f32, chance: &mut Chance) -> Self {
        let mut grid = [[0.0; Self::GRID + 1]; Self::GRID + 1];
        if side > 1.0 {
            grid[1..Self::GRID].iter_mut().flat_map(|row| &mut row[1..Self::GRID]).for_each(|v| *v = chance.next() * 2.0 - 1.0);
            for (k, v) in Self::ALONG.into_iter().enumerate() {
                (grid[0][k], grid[Self::GRID][k], grid[k][0], grid[k][Self::GRID]) = (v, v, v, v);
            }
            // A crossing on a side belongs half to this patch, one in a corner by a quarter.
            let share = |i: usize| if i % Self::GRID == 0 { 0.5 } else { 1.0 };
            let all: f32 = grid.iter().enumerate().flat_map(|(i, row)| row.iter().enumerate().map(move |(k, v)| v * share(i) * share(k))).sum();
            let mean = all / (Self::GRID - 1).pow(2) as f32;
            grid[1..Self::GRID].iter_mut().flat_map(|row| &mut row[1..Self::GRID]).for_each(|v| *v -= mean);
        }
        Blotches { side, grid }
    }

    /// By how much a blade with its foot at `root` is lighter: 1 for none.
    fn at(&self, root: Vec3) -> f32 {
        let on = |v: f32| {
            let v = ((v / self.side + 0.5) * Self::GRID as f32).clamp(0.0, Self::GRID as f32 - 1e-3);
            let t = v.fract();
            (v as usize, t * t * (3.0 - 2.0 * t))
        };
        let ((i, s), (k, t)) = (on(root.x), on(root.z));
        let along = |i: usize| self.grid[i][k] + (self.grid[i][k + 1] - self.grid[i][k]) * t;
        1.0 + Self::MOST * (along(i) + (along(i + 1) - along(i)) * s)
    }
}

/// The way a blade leans whose foot is at `root` and whose tip goes `over` metres `way`, turned back where it would lean out over the low
/// sides of a patch `half` as wide each way from its middle (`AT_THE_EDGE`).
fn held_in(root: Vec3, way: f32, over: f32, half: f32) -> f32 {
    let mut way = way;
    if root.x + cos(way) * over < -half {
        way = std::f32::consts::PI - way;
    }
    if root.z + sin(way) * over < -half {
        way = -way;
    }
    way
}

/// A stalk of grass in ear: as a blade it leans one way; its seed head hangs over at the top.
struct Ear {
    root: Vec3,
    way: f32,
    high: f32,
    over: f32,
    /// How much of the patch's height the seed head is, and how wide it is, metres.
    long: f32,
    wide: f32,
    /// The stalk's colour and the head's.
    uv: ([f32; 2], [f32; 2]),
}

impl Ear {
    /// The stalk one thin triangle, the head two kites across each other: five triangles.
    fn stand(&self, (vs, is): &mut Mesh) {
        let leans = Vec3::new(cos(self.way), 0.0, sin(self.way));
        let at = |up: f32| self.root + leans * (self.over * up * up) + Vec3::Y * (self.high * up);
        let neck = 1.0 - self.long / self.high;
        let mut face = |corners: &[Vec3], faces: Vec3, uv: [f32; 2]| {
            let first = vs.len() as u32;
            // The way it looks: what it is lit by comes from that in the vertex stage, as a blade's does.
            let normal = faces.to_array();
            vs.extend(corners.iter().map(|p| Vertex { position: p.to_array(), normal, uv }));
            is.extend((1..corners.len() as u32 - 1).flat_map(|k| [first, first + k, first + k + 1]));
        };
        let across = Vec3::Y.cross(-leans);
        face(&[at(0.0) - across * 0.0016, at(0.0) + across * 0.0016, at(neck + 0.1 * self.long)], -leans, self.uv.0);
        let half = self.wide * 0.5;
        let widest = at(neck + (1.0 - neck) * 0.4);
        for faces in [-leans, across] {
            let across = Vec3::Y.cross(faces);
            face(&[at(neck), widest + across * half, at(1.0), widest - across * half], faces, self.uv.1);
        }
    }
}

/// One blade of a patch: where its foot is, the way it leans, how high it is (a share of the patch's height),
/// how far over its tip is and how wide it is, metres.
struct Blade {
    root: Vec3,
    way: f32,
    high: f32,
    over: f32,
    wide: f32,
    pieces: u32,
    cut: bool,
    uv: [f32; 2],
}

impl Blade {
    /// At the end of piece `k` of `pieces`, 0 its foot: how far up it is, how far over, and how wide, each a share of what it is on the
    /// whole. It bows over more and more; half the pieces are 0.55 of its height, where it has 0.8 of its width, and one that is cut off all
    /// of it.
    fn at(k: u32, pieces: u32, cut: bool) -> (f32, f32, f32) {
        let t = k as f32 / pieces as f32;
        let up = t + 0.2 * t * (1.0 - t);
        let wide = match (cut, pieces) {
            // One triangle that is cut off stands on a point, so that it is widest where it is lightest.
            (true, 1) => t,
            (true, _) => 0.7 + 1.3 * t - 1.4 * t * t,
            (false, _) => (1.0 - t) * (1.0 + 1.2 * t),
        };
        (up, up * up, wide)
    }

    /// How much leaf it is, as a share of its height times its width.
    fn leaf(pieces: u32, cut: bool) -> f32 {
        let at = |k: u32| Self::at(k, pieces, cut);
        (0..pieces).map(|k| (at(k + 1).0 - at(k).0) * (at(k).2 + at(k + 1).2) * 0.5).sum()
    }

    fn stand(&self, (vs, is): &mut Mesh, tall_m: f32) {
        let leans = Vec3::new(cos(self.way), 0.0, sin(self.way));
        // It is seen from the side it leans away from, where its upper face is.
        let faces = -leans;
        let across = Vec3::Y.cross(faces) * (self.wide * 0.5);
        let last = self.pieces;
        // Its middle at the end of a piece, and how wide it is there.
        let at = |k: u32| {
            let (up, over, wide) = Self::at(k, last, self.cut);
            (self.root + leans * (self.over * over) + Vec3::Y * (self.high * up), wide)
        };
        let stretch = Vec3::new(1.0, tall_m, 1.0);
        // The corners where one piece ends and the next begins, to its left and its right, or one where it is a point; and the faces up to
        // there from those before.
        let mut before: Option<(u32, u32)> = None;
        for k in 0..=last {
            let (p, wide) = at(k);
            // Each looks the way its own face does: square to how the blade runs there, so more upward the more it lies over. What it is lit
            // by comes from that in the vertex stage (renderer/leaf_depth.rs `tell_blades`).
            let runs = (at((k + 1).min(last)).0 - at(k.saturating_sub(1)).0) * stretch;
            let mut put = |side: f32| {
                let turned = if side == 0.0 { 0.0 } else { HOLLOW.copysign(side) };
                let n = across.cross(runs).normalize_or(faces) + across.normalize_or_zero() * turned;
                vs.push(Vertex { position: (p + across * side).to_array(), normal: (n * stretch).normalize().to_array(), uv: self.uv });
                vs.len() as u32 - 1
            };
            let left = put(-wide);
            let here = (left, if wide > 0.0 { put(wide) } else { left });
            if let Some((l, r)) = before {
                if l == r {
                    is.extend([l, here.1, left]);
                } else {
                    is.extend([l, r, here.1]);
                    if here.1 != left {
                        is.extend([left, l, here.1]);
                    }
                }
            }
            before = Some(here);
        }
    }
}

/// The dark between the blades of a patch `side` metres wide, on the ground under them: three darks, one in each colour
/// (`Lawn::darks`).
fn ground((vs, is): &mut Mesh, side: f32, darks: [f32; 3]) {
    let first = vs.len() as u32;
    let h = side * 0.5;
    let uv = packed(darks, false);
    vs.extend([(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, z)| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv }));
    is.extend([0, 2, 1, 0, 3, 2].map(|k| first + k));
}

/// A colour, linear and 0 to 1, as the vertices of living things carry it (`planet_surface::pack_color_to_uv`,
/// which this crate does not know of): red and green in one whole number, blue beside it.
fn packed(c: [f32; 3], leaf: bool) -> [f32; 2] {
    let whole = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round();
    [whole(c[0]) * 256.0 + whole(c[1]) + if leaf { LEAF } else { 0.0 }, c[2].clamp(0.0, 1.0)]
}

#[cfg(test)]
#[path = "lawns_tests.rs"]
mod tests;
