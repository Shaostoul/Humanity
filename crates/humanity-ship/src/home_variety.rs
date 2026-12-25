//! HOME VARIETY: every home of a kind its own, picked per plot (2026-12-20; docs/design/home-grid.md
//! section 13, "Homes: copies now, every home its own later").
//!
//! WHY. The operator, 2026-12-20: "For now we can just copy the first homestead design to others
//! but, we eventually want to have them all look different instead of the same cookie cutter." A
//! kind's RECIPE (`data/homes/variety/<kind>.ron`, one file a home kind) lists CHOICES, each a list
//! of OPTIONS with a weight, and every plot of that kind gets one option of each choice
//! (`plot_looks`). The first choice was the garden (home-grid.md 13.6, rung 3); the walls, the
//! roof, the fences and the tint came with rung 4 (2026-12-22); the hand and the glass follow.
//!
//! WHAT A PICK LOOKS LIKE. `data/homes/finishes.ron` (`Finishes`) says what each wall, roof, fence
//! and tint is: a row of data/ship/looks.ron, painted in the plot's tint or not, and for a roof its
//! shape. `plot_finish` turns a plot's picks into its finish, for everything that draws a home:
//! the neighbours near the player and the ship generator's far ones.
//!
//! MODEL HOMES, AND WHICH ONE A PLOT IS (2026-12-23, ship-generator.md section 11, F3). A kind has so many
//! model homes (`Recipe::models`), each with one option of every choice (`models`), and a plot is one of
//! them by its own name (`model_of`). So a plot looks the same whoever asks and however far off it is: the
//! picture of it on the ring's floor, the copy that stands there and the home itself are one model, and a
//! copy that becomes the home itself as you walk up changes nothing. Until then each plot near you was
//! dealt over the list of them, and the far ones apart from those.
//! - The options are dealt over the models by a fixed hash (`plot_looks`), each taking its weight's share
//!   of them (to the nearest model, the remainders going to the largest fractions).
//! - Two homes side by side, back to back or across the street are never the same model: the ring's cells
//!   are a chessboard, its black cells taking the even models and its white the odd.
//! - Every computer and every run deals the same (the hash is fixed, not Rust's own, which may change
//!   between compiler versions). Nothing is saved from it.
//!
//! WHO READS IT. The engine's garden drawing (src/engine/plot_gardens.rs), the neighbours' shells
//! (neighbours.rs), and the far homes' pictures and copies (src/engine/far_plots.rs). Read from disk
//! each time it is asked (no cache: CLAUDE.md, the no-caches rule); the engine asks when the plots change.

use std::collections::BTreeMap;
use std::path::Path;

use crate::fibonacci::TrimGroup;
use crate::home_cells::PlotKey;
use crate::home_fence::FenceShape;
use crate::window_flowers::FlowerRow;
use crate::home_structure::{HomeStructure, ShellCut, ShellPart};
use crate::ship_looks::ShipLooks;
use serde::{Deserialize, Serialize};

/// The recipes' folder, relative to the data dir: one `<kind>.ron` a home kind.
pub const VARIETY_DIR: &str = "homes/variety";

/// The choice whose pick is the plot's garden plan, a file of `gardens::GARDENS_DIR`.
pub const GARDEN_CHOICE: &str = "garden";

/// A home kind's recipe (`data/homes/variety/<kind>.ron`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// How many model homes the kind has. The far homes keep a picture of each.
    pub models: usize,
    pub choices: Vec<Choice>,
}

/// One choice of a recipe: its name and its options.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub choice: String,
    pub options: Vec<Pick>,
}

/// One option of a choice: what it picks and how often, against the choice's other options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub pick: String,
    pub weight: f32,
    /// The picks of earlier choices this option never goes with, each (choice, option): a steel roof
    /// on no cob house. A plot dealt both swaps this one with another plot.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unless: Vec<(String, String)>,
}

impl Pick {
    /// Whether this option may go to a plot that already has `look`'s picks.
    fn goes_with(&self, look: &PlotLook) -> bool {
        !self.unless.iter().any(|(choice, option)| look.pick(choice) == Some(option))
    }
}

/// One plot's picks: the option it was dealt of each choice, by choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlotLook {
    pub picks: BTreeMap<String, String>,
}

impl PlotLook {
    /// The option this plot was dealt of `choice`, if the recipe has that choice.
    pub fn pick(&self, choice: &str) -> Option<&str> {
        self.picks.get(choice).map(String::as_str)
    }
}

impl Recipe {
    /// Parse one recipe's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Home kind `kind`'s recipe from `data_dir`, None with no file (its kind's plots then all take
    /// their kind's defaults). One this version cannot read is the copy built into the exe, and the
    /// log and the screen say so (BUG-673).
    pub fn load(data_dir: &Path, kind: &str) -> Option<Self> {
        let rel = format!("{VARIETY_DIR}/{kind}.ron");
        if !data_dir.join(&rel).is_file() {
            return None;
        }
        humanity_core::embedded_data::load_text_or_embedded(data_dir, &rel, Self::parse).ok()
    }
}

/// A fixed 64-bit hash of `parts`: FNV-1a over their bytes with a zero byte between them, then
/// MurmurHash3's 64-bit finalizer so that ids differing in one letter ("p1", "p2") spread over the
/// whole range. Not a security hash; the same on every computer and every compiler.
pub fn seed_of(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            eat(0);
        }
        p.bytes().for_each(&mut eat);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    h
}

/// How many of `n` plots each option of `options` is dealt: its weight's share, rounded down, the
/// plots left over going one each to the largest remainders (the first option winning a tie). An
/// option of weight 0 or less, or not a number, is dealt none; with no positive weight, none is.
pub fn shares(options: &[Pick], n: usize) -> Vec<usize> {
    let w: Vec<f64> = options.iter().map(|o| if o.weight.is_finite() && o.weight > 0.0 { o.weight as f64 } else { 0.0 }).collect();
    let total: f64 = w.iter().sum();
    if total <= 0.0 {
        return vec![0; options.len()];
    }
    let exact: Vec<f64> = w.iter().map(|x| x / total * n as f64).collect();
    let mut out: Vec<usize> = exact.iter().map(|x| x.floor() as usize).collect();
    let mut order: Vec<usize> = (0..options.len()).filter(|&i| w[i] > 0.0).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = n.saturating_sub(out.iter().sum::<usize>());
    for i in order.into_iter().cycle() {
        if left == 0 {
            break;
        }
        out[i] += 1;
        left -= 1;
    }
    out
}

/// Every home of `plots` (their ids, on ship `ship_id`: the kind's models, `models`) with its picks: for each
/// choice of `recipe`, the homes in the order of `seed_of(ship id, home id, choice)` (ties by
/// id), dealt the options in turn by `shares`. A home dealt an option that never goes with one it
/// has already (`Pick::unless`) swaps it with the next one in that order that can take it and give
/// one back, so each option keeps its share. The same homes in any order give the same picks.
pub fn plot_looks(recipe: &Recipe, ship_id: &str, plots: &[&str]) -> BTreeMap<String, PlotLook> {
    let mut out: BTreeMap<String, PlotLook> = plots.iter().map(|p| (p.to_string(), PlotLook::default())).collect();
    let ids: Vec<String> = out.keys().cloned().collect();
    for choice in &recipe.choices {
        let mut order: Vec<(u64, &str)> = ids.iter().map(|p| (seed_of(&[ship_id, p, &choice.choice]), p.as_str())).collect();
        order.sort();
        let counts = shares(&choice.options, order.len());
        let mut dealt: Vec<&Pick> = choice.options.iter().zip(counts).flat_map(|(o, k)| std::iter::repeat_n(o, k)).collect();
        let n = dealt.len();
        for i in 0..n {
            let (mine, look) = (dealt[i], &out[order[i].1]);
            if mine.goes_with(look) {
                continue;
            }
            // The other plot's option must suit this one, and this one's the other.
            let other = (1..n).map(|k| (i + k) % n).find(|&j| dealt[j].goes_with(look) && mine.goes_with(&out[order[j].1]));
            if let Some(j) = other {
                dealt.swap(i, j);
            }
        }
        for ((_, plot), option) in order.iter().zip(dealt) {
            if let Some(look) = out.get_mut(*plot) {
                look.picks.insert(choice.choice.clone(), option.pick.clone());
            }
        }
    }
    out
}

/// The model homes of `recipe`'s kind on ship `ship_id`, in their order: each one's picks.
pub fn models(recipe: &Recipe, ship_id: &str) -> Vec<PlotLook> {
    let ids: Vec<String> = (0..recipe.models.max(1)).map(|n| format!("model-{n:02}")).collect();
    let mut dealt = plot_looks(recipe, ship_id, &ids.iter().map(String::as_str).collect::<Vec<_>>());
    ids.iter().filter_map(|id| dealt.remove(id)).collect()
}

/// Which of its kind's `models` homes the plot `plot` of ship `ship_id` is. A home's cell of the ring takes one of
/// its own colour's on the chessboard (`PlotKey`), so no two homes that touch are the same.
pub fn model_of(ship_id: &str, plot: &str, models: usize) -> usize {
    let (seed, all) = (seed_of(&[ship_id, plot, "model"]), models.max(1) as u64);
    let n = match PlotKey::of(plot) {
        Some(at) if all > 1 => {
            let white = (at.row as i64 + at.from_main_street()).rem_euclid(2) as u64;
            seed % ((all + 1 - white) / 2) * 2 + white
        }
        _ => seed % all,
    };
    n as usize
}

/// Each plot's picks on ship `ship_id`, `plots` its (id, kind) pairs: the model home it is (`model_of`). A plot
/// whose kind has no recipe is left out. The recipes are read from disk each time.
pub fn looks_of_plots<'a>(data_dir: &Path, ship_id: &str, plots: impl Iterator<Item = (&'a str, &'a str)>) -> BTreeMap<String, PlotLook> {
    let mut kinds: BTreeMap<&str, Vec<PlotLook>> = BTreeMap::new();
    plots
        .filter_map(|(id, kind)| {
            let of = kinds.entry(kind).or_insert_with(|| Recipe::load(data_dir, kind).map_or_else(Vec::new, |r| models(&r, ship_id)));
            Some((id.to_string(), of.get(model_of(ship_id, id, of.len()))?.clone()))
        })
        .collect()
}

/// The recipe's choice of house: a shipped design's id (`embedded_data::SHIPPED_HOMES`).
pub const DESIGN_CHOICE: &str = "design";

/// The house of a plot of `kind` dealt `look`: its id and the shipped design. The kind's default when
/// its recipe deals none, or one that is no shipped design of that kind.
pub fn design_of(kind: &str, look: Option<&PlotLook>) -> Option<(&'static str, &'static crate::ship_structure::HomeDesign)> {
    let dealt = look.and_then(|l| l.pick(DESIGN_CHOICE)).unwrap_or(kind);
    let id = crate::ship_structure::HomeDesign::built_in_of(kind).find(|id| *id == dealt).or_else(|| crate::ship_structure::HomeDesign::built_in_of(kind).next())?;
    Some((id, crate::ship_structure::HomeDesign::built_in_ref(id)?))
}

/// The house `body`, a home of `kind`, was made from (`design_of`): the one its own picks name
/// (`HomeStructure::finishes`), else the kind's first.
pub fn house_of(kind: &str, body: &HomeStructure) -> Option<(&'static str, &'static crate::ship_structure::HomeDesign)> {
    design_of(kind, Some(&PlotLook { picks: body.finishes.clone() }))
}

/// What each pick of the walls, roof, fence and tint choices is, relative to the data dir.
pub const FINISHES_FILE: &str = "homes/finishes.ron";

/// The recipe's choices a home's finish is made of.
pub const WALLS_CHOICE: &str = "walls";
pub const ROOF_CHOICE: &str = "roof";
pub const FENCE_CHOICE: &str = "fence";
pub const TINT_CHOICE: &str = "tint";
pub const FLOWERS_CHOICE: &str = "flowers";

/// How one part of a home is drawn: a row of data/ship/looks.ron and, when it is painted, the paint
/// that stands in for the row's own colour (sRGB, 0 to 255, as looks.ron writes them). The row's
/// pattern stays: painted boards still show their gaps.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Surface {
    pub look: String,
    pub paint: Option<[u8; 3]>,
}

/// A plot's finish (`plot_finish`): how the parts of its home are drawn (`home_structure::ShellPart`),
/// the shape of its roof, one of `Finishes::roof_shapes`, and the flowers at its windows. None for a part nobody picked: it is
/// drawn as the design is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlotFinish {
    pub walls: Option<Surface>,
    pub roof: Option<Surface>,
    pub fence: Option<Surface>,
    /// The fences inside the plot (`ShellPart::Screen`).
    pub screen: Option<Surface>,
    pub trim: Option<Surface>,
    pub roof_shape: Option<String>,
    /// What stands on the plot's edges when it is no boards, one of `Finishes::fence_shapes`.
    pub fence_shape: Option<String>,
    /// What grows at its windows and doors, one of `Finishes::flowers`.
    pub flowers: Option<String>,
}

impl PlotFinish {
    /// How the plot draws `part` of its home; None for what it draws as its design does.
    pub fn surface(&self, part: ShellPart) -> Option<&Surface> {
        match part {
            ShellPart::Fixed | ShellPart::Flowers => None,
            ShellPart::Walls => self.walls.as_ref(),
            ShellPart::Fence => self.fence.as_ref(),
            ShellPart::Screen => self.screen.as_ref(),
            ShellPart::Trim => self.trim.as_ref(),
            ShellPart::Roof => self.roof.as_ref(),
        }
    }
}

/// Everything a ship's homes are finished from: each plot's picks, what each pick is and the look
/// rows. What draws the homes reads it once each time it makes them.
pub struct Finishing {
    picks: BTreeMap<String, PlotLook>,
    finishes: Finishes,
    looks: ShipLooks,
}

impl Finishing {
    /// The finishing of ship `ship_id`'s `plots`, its (id, kind) pairs. None, said in the log, while
    /// one of its files does not read: every home is then drawn as its design is.
    pub fn load<'a>(data_dir: &Path, ship_id: &str, plots: impl Iterator<Item = (&'a str, &'a str)>) -> Option<Self> {
        Self::of_picks(data_dir, looks_of_plots(data_dir, ship_id, plots))
    }

    /// `load` of homes whose `picks` are known already, by whatever name each goes.
    pub fn of_picks(data_dir: &Path, picks: BTreeMap<String, PlotLook>) -> Option<Self> {
        let read = || Ok::<_, String>((Finishes::load(data_dir)?, ShipLooks::load(data_dir)?));
        match read() {
            Ok((finishes, looks)) => Some(Finishing { picks, finishes, looks }),
            Err(e) => {
                log::warn!("home variety: the homes are drawn unfinished: {e}");
                None
            }
        }
    }

    /// Plot `plot`'s finish (`plot_finish`).
    pub fn of(&self, plot: &str) -> Option<PlotFinish> {
        plot_finish(self.picks.get(plot)?, &self.finishes)
    }

    /// What plot `plot` is dealt of `choice`.
    pub fn pick(&self, plot: &str, choice: &str) -> Option<&str> {
        self.picks.get(plot)?.pick(choice)
    }

    /// The finish `body` names for itself (`HomeStructure::finishes`), None when it names none.
    pub fn of_design(&self, body: &HomeStructure) -> Option<PlotFinish> {
        plot_finish(&PlotLook { picks: body.finishes.clone() }, &self.finishes)
    }

    /// Everything over and round a design in its own finish that its walls are not: its roofs, the
    /// frames of its outside doors and windows, the flowers beside them, and the hedge or wall on its plot's edges, less
    /// the shell's `cuts` and where it is `walled` (`home_fence::Lines::taken`), each part in its look, in the design's metres. A part
    /// nobody picked is in its design's own colour (the gables' walls under a roof alone). With the
    /// walls (`HomeStructure::generate_meshes_open`) it is what a zone the player walks in wears.
    pub fn own_outside(&self, body: &HomeStructure, cuts: &[ShellCut], walled: &[crate::home_fence::Stretch]) -> Vec<TrimGroup> {
        let Some(finish) = self.of_design(body) else { return Vec::new() };
        let roofs = self.roof(&finish).map_or_else(Vec::new, |shape| body.bake_roof(shape));
        let frames = finish.trim.is_some().then(|| body.outside_frames()).unwrap_or_default();
        let fence = self.fence(&finish).map_or_else(Vec::new, |shape| body.bake_fence(shape, cuts, walled, true));
        let flowers = self.flowers(&finish).map_or_else(Vec::new, |row| body.bake_flowers(row, true));
        roofs.into_iter().chain(frames).chain(flowers).chain(fence).map(|g| TrimGroup { look: self.group_look(&finish, g.part, g.colour), verts: g.vertices, indices: g.indices }).collect()
    }

    /// The thick fences on `body`'s edges in `finish`, less its shell's `cuts` and where it is `walled`, in the design's metres
    /// (`HomeStructure::fence_runs`): none for a finish with boards there.
    pub fn fence_runs(&self, finish: &PlotFinish, body: &HomeStructure, cuts: &[ShellCut], walled: &[crate::home_fence::Stretch]) -> Vec<crate::home_fence::FenceRun> {
        let fence = self.fence(finish).zip(finish.fence.as_ref());
        fence.map_or_else(Vec::new, |(shape, s)| body.fence_runs(shape, &s.look, cuts, walled))
    }

    /// What each pick is (`FINISHES_FILE`).
    pub fn finishes(&self) -> &Finishes {
        &self.finishes
    }

    /// The colour `finish` draws `part` in as a whole, in linear light: its look's, its pattern evened
    /// out, or `own` for a part nobody picked.
    pub fn colour_of(&self, finish: &PlotFinish, part: ShellPart, own: [f32; 3]) -> [f32; 3] {
        let c = self.group_look(finish, part, own).rgba;
        [c[0], c[1], c[2]]
    }

    /// The colour `row` shows by itself, in `tint` when it is painted (else the first tint): what a page
    /// draws beside its name. In linear light.
    pub fn swatch(&self, row: &FinishRow, tint: Option<&str>) -> [f32; 3] {
        let paint = tint.and_then(|t| self.finishes.tint(t)).or_else(|| self.finishes.tints.first().map(|t| [t.colour.0, t.colour.1, t.colour.2]));
        let c = self.look(&Surface { look: row.look.clone(), paint: paint.filter(|_| row.painted) }).as_group().rgba;
        [c[0], c[1], c[2]]
    }

    /// The look `finish` draws `part` in, or the design's own colour for a part nobody picked.
    fn group_look(&self, finish: &PlotFinish, part: ShellPart, own: [f32; 3]) -> crate::room_finishes::TrimLook {
        match finish.surface(part) {
            Some(s) => self.look(s).as_group(),
            None => crate::room_finishes::TrimLook::plain(own),
        }
    }

    /// The house of the plot `id`, of `kind` (`design_of`).
    pub fn design(&self, id: &str, kind: &str) -> Option<(&'static str, &'static crate::ship_structure::HomeDesign)> {
        design_of(kind, self.picks.get(id))
    }

    /// The shape of a finish's roof.
    pub fn roof(&self, finish: &PlotFinish) -> Option<&RoofShape> {
        self.finishes.shape(finish.roof_shape.as_deref()?)
    }

    /// What stands on the edges of a plot of this finish in place of its design's boards, if anything.
    pub fn fence(&self, finish: &PlotFinish) -> Option<&FenceShape> {
        self.finishes.fence_shape(finish.fence_shape.as_deref()?)
    }

    /// What grows at the windows and doors of a house of this finish, if anything.
    pub fn flowers(&self, finish: &PlotFinish) -> Option<&FlowerRow> {
        self.finishes.flowers.iter().find(|r| Some(&r.id) == finish.flowers.as_ref()).filter(|r| !r.colours.is_empty())
    }

    /// The look `surface` is drawn in: its row, in its paint.
    pub fn look(&self, surface: &Surface) -> crate::ship_looks::Look {
        let row = self.looks.of(&surface.look);
        surface.paint.map_or_else(|| row.clone(), |p| row.painted(p))
    }
}

/// Counts the edits of the files a home is finished from (`FINISHES_FILE`, the recipes, looks.ron,
/// greenhouses.ron, stones.ron, lawns.ron)
/// since the game started: what draws the homes makes them again when it moves.
static EDITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The count (`EDITS`).
pub fn finish_edits() -> u64 {
    EDITS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether a save of `file` (a path under data/) changes how homes are finished; if so it is counted.
pub fn note_edit(file: &str) -> bool {
    let ours = [FINISHES_FILE, crate::ship_looks::LOOKS_FILE, crate::greenhouse::GREENHOUSES_FILE, crate::stones::STONES_FILE, crate::streets::STREETS_FILE, crate::lawns::LAWNS_FILE].contains(&file) || file.strip_prefix(VARIETY_DIR).is_some_and(|f| f.starts_with('/'));
    if ours {
        EDITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    ours
}

/// How a roof is built up over its house (home_exterior.rs draws each).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoofForm {
    /// Level, inside a raised edge.
    Flat,
    /// Two slopes meeting at a ridge along the middle.
    Gable,
    /// One slope, its low side the one toward the street.
    Shed,
    /// One curve from side to side.
    Barrel,
}

/// One roof shape: its name, its form, and how far it rises over the house's flat ceiling, metres (a
/// flat roof's raised edge; any other's highest line).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoofShape {
    pub id: String,
    pub form: RoofForm,
    pub rise_m: f32,
}

/// One finish a part can have: its name, which the recipe picks it by, and the look it is drawn in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishRow {
    pub id: String,
    /// What a person reads for it, where they pick it.
    pub name: String,
    /// A `material` of data/ship/looks.ron.
    pub look: String,
    /// Painted in the plot's tint.
    #[serde(default)]
    pub painted: bool,
    /// The tint the frames and the roof's edges are painted with this finish on the walls, in place of
    /// the plot's own: white frames on painted walls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim_tint: Option<String>,
    /// A roof's shape, one of `roof_shapes`; on a fence, what it is when it is no boards, one of
    /// `fence_shapes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    /// On a fence with a shape: the row of `fences` the fences inside the plot are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

/// One paint: its name and its colour, sRGB 0 to 255.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tint {
    pub id: String,
    /// What a person reads for it.
    pub name: String,
    pub colour: (u8, u8, u8),
}

/// The file (`FINISHES_FILE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finishes {
    pub walls: Vec<FinishRow>,
    pub roofs: Vec<FinishRow>,
    pub fences: Vec<FinishRow>,
    /// What the frames and the roof's edges are.
    pub trim: FinishRow,
    pub tints: Vec<Tint>,
    pub roof_shapes: Vec<RoofShape>,
    pub fence_shapes: Vec<FenceShape>,
    /// What grows in the boxes under the windows and the tubs beside the doors.
    pub flowers: Vec<FlowerRow>,
    /// The houses a person may move into, in words (`House`).
    pub houses: Vec<House>,
}

/// A house by the name a person knows it by: `id` is its design's (`embedded_data::SHIPPED_HOMES`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct House {
    pub id: String,
    pub name: String,
    pub about: String,
}

impl Finishes {
    /// Parse the file's text and check it holds together: no name twice in a list, every roof's
    /// shape and every tint a wall names there, and every roof standing clear of its ceiling.
    pub fn parse(text: &str) -> Result<Self, String> {
        let f: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        let twice = |ids: Vec<&str>| {
            let mut seen = std::collections::BTreeSet::new();
            ids.into_iter().find(|id| !seen.insert(*id)).map(str::to_string)
        };
        let ids = |rows: &'_ [FinishRow]| rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>();
        for (list, names) in [
            ("walls", ids(&f.walls)),
            ("roofs", ids(&f.roofs)),
            ("fences", ids(&f.fences)),
            ("tints", f.tints.iter().map(|t| t.id.clone()).collect()),
            ("houses", f.houses.iter().map(|h| h.id.clone()).collect()),
            ("roof_shapes", f.roof_shapes.iter().map(|s| s.id.clone()).collect()),
            ("fence_shapes", f.fence_shapes.iter().map(|s| s.id.clone()).collect()),
            ("flowers", f.flowers.iter().map(|r| r.id.clone()).collect()),
        ] {
            if names.is_empty() {
                return Err(format!("{list} is empty"));
            }
            if let Some(id) = twice(names.iter().map(String::as_str).collect()) {
                return Err(format!("{list} has two rows named {id}"));
            }
        }
        for r in &f.roofs {
            let shape = r.shape.as_ref().ok_or_else(|| format!("the roof {} names no shape", r.id))?;
            if f.shape(shape).is_none() {
                return Err(format!("the roof {} has the shape {shape}, which roof_shapes does not have", r.id));
            }
        }
        for r in f.fences.iter().filter(|r| r.shape.is_some() || r.within.is_some()) {
            let shape = r.shape.as_deref().unwrap_or_default();
            if f.fence_shape(shape).is_none() {
                return Err(format!("the fence {} has the shape {shape:?}, which fence_shapes does not have", r.id));
            }
            let within = r.within.as_deref().unwrap_or_default();
            if !f.fences.iter().any(|w| w.id == within && w.shape.is_none()) {
                return Err(format!("the fence {} has {within:?} within, which is no row of boards in fences", r.id));
            }
        }
        let (thin, thick) = crate::home_fence::THICK_M;
        if let Some(s) = f.fence_shapes.iter().find(|s| !(thin..=thick).contains(&s.thick_m)) {
            return Err(format!("the fence shape {} must be {thin} to {thick} m thick", s.id));
        }
        if let Some((id, wrong)) = f.fence_shapes.iter().find_map(|s| Some((&s.id, s.stones.as_ref()?.wrong()?))) {
            return Err(format!("the stones of the fence shape {id}: {wrong}"));
        }
        if let Some((id, wrong)) = f.fence_shapes.iter().find_map(|s| Some((&s.id, s.leaves.as_ref()?.wrong()?))) {
            return Err(format!("the leaves of the fence shape {id}: {wrong}"));
        }
        if let Some((id, wrong)) = f.flowers.iter().find_map(|r| Some((&r.id, r.wrong()?))) {
            return Err(format!("the flowers {id}: {wrong}"));
        }
        for r in &f.walls {
            if let Some(t) = r.trim_tint.as_ref().filter(|t| f.tint(t).is_none()) {
                return Err(format!("the walls {} have {t} frames, which tints does not have", r.id));
            }
        }
        if let Some(s) = f.roof_shapes.iter().find(|s| !(s.rise_m.is_finite() && s.rise_m > crate::home_exterior::COVER_M)) {
            return Err(format!("the roof shape {} must rise more than {} m", s.id, crate::home_exterior::COVER_M));
        }
        Ok(f)
    }

    /// The file from `data_dir`. One this version cannot read is the copy built into the exe, and the
    /// log and the screen say so (BUG-673).
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, FINISHES_FILE, Self::parse)
    }

    /// The roof shape named `id`.
    pub fn shape(&self, id: &str) -> Option<&RoofShape> {
        self.roof_shapes.iter().find(|s| s.id == id)
    }

    /// The fence shape named `id`.
    pub fn fence_shape(&self, id: &str) -> Option<&FenceShape> {
        self.fence_shapes.iter().find(|s| s.id == id)
    }

    /// The paint named `id`, sRGB.
    pub fn tint(&self, id: &str) -> Option<[u8; 3]> {
        self.tints.iter().find(|t| t.id == id).map(|t| [t.colour.0, t.colour.1, t.colour.2])
    }
}

/// The finish of a plot with picks `look`: None when it has none of a finish's choices (a park), so it
/// is drawn as its design is, as is each part whose choice is left out (a hall's design names a roof
/// and no fence). The first row of its list stands in for a pick the file does not have, which the
/// log says, so a home edited halfway still stands; the first tint paints painted walls whose paint
/// nobody picked.
pub fn plot_finish(look: &PlotLook, finishes: &Finishes) -> Option<PlotFinish> {
    fn row<'a>(rows: &'a [FinishRow], choice: &str, look: &PlotLook) -> Option<&'a FinishRow> {
        let id = look.pick(choice)?;
        rows.iter().find(|r| r.id == id).or_else(|| {
            log::warn!("home variety: the {choice} {id} is no row of {FINISHES_FILE}, so its first stands in");
            rows.first()
        })
    }
    if [WALLS_CHOICE, ROOF_CHOICE, FENCE_CHOICE, TINT_CHOICE, FLOWERS_CHOICE].iter().all(|c| look.pick(c).is_none()) {
        return None;
    }
    let walls = row(&finishes.walls, WALLS_CHOICE, look);
    let roof = row(&finishes.roofs, ROOF_CHOICE, look);
    let fence = row(&finishes.fences, FENCE_CHOICE, look);
    let tint = look.pick(TINT_CHOICE).and_then(|t| finishes.tint(t)).or_else(|| finishes.tints.first().map(|t| [t.colour.0, t.colour.1, t.colour.2]));
    let surface = |r: &FinishRow, paint: Option<[u8; 3]>| Surface { look: r.look.clone(), paint: paint.filter(|_| r.painted) };
    // The frames and the roof's edges, once a paint is picked or the walls bring their own.
    let own = walls.and_then(|w| w.trim_tint.as_ref()).and_then(|t| finishes.tint(t));
    let frames = own.or_else(|| tint.filter(|_| look.pick(TINT_CHOICE).is_some()));
    Some(PlotFinish {
        walls: walls.map(|r| surface(r, tint)),
        roof: roof.map(|r| surface(r, tint)),
        fence: fence.map(|r| surface(r, tint)),
        screen: fence.map(|r| surface(r.within.as_ref().and_then(|w| finishes.fences.iter().find(|b| &b.id == w)).unwrap_or(r), tint)),
        trim: frames.map(|_| surface(&finishes.trim, frames)),
        roof_shape: roof.and_then(|r| r.shape.clone()),
        fence_shape: fence.and_then(|r| r.shape.clone()),
        flowers: look.pick(FLOWERS_CHOICE).map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn recipe(weights: &[(&str, f32)]) -> Recipe {
        Recipe { models: 14, choices: vec![Choice { choice: "garden".into(), options: weights.iter().map(|(p, w)| Pick { pick: p.to_string(), weight: *w, unless: Vec::new() }).collect() }] }
    }

    /// EVERY COMPUTER DEALS THE SAME, AND EACH OPTION ITS SHARE (2026-12-20, home-grid.md 13.1).
    /// The hash is pinned (two values worked out by hand from FNV-1a and MurmurHash3's finalizer,
    /// so a change of either, or of the byte order, fails here); a ship of n plots, for every n from
    /// 1 to 40, deals each option its weight's share to the nearest plot, the shares adding to n; the
    /// same plots in reverse order are dealt the same; and twelve plots of the steel ship,
    /// under weights 2, 1, 1, are dealt six, three and three.
    ///
    /// Seen red 2026-12-21 with every plot dealt the first option: "2 plots: kitchen_garden dealt 2
    /// times, its share is 1".
    #[test]
    fn every_computer_deals_the_same_and_each_option_its_share() {
        assert_eq!(seed_of(&["a", "b"]), 0xab78_f5ec_a36d_0e2b, "the hash of (a, b) moved");
        assert_eq!(seed_of(&["steel_ship", "r0-32-0", "garden"]), 0xb2f7_8dd6_92e8_72a5, "the hash of (steel_ship, r0-32-0, garden) moved");
        let r = recipe(&[("kitchen_garden", 2.0), ("market_garden", 1.0), ("orchard", 1.0)]);
        for n in 1..=40usize {
            let ids: Vec<String> = (1..=n).map(|i| format!("p{i}")).collect();
            let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
            let looks = plot_looks(&r, "test_ship", &refs);
            assert_eq!(looks.len(), n);
            let count = |p: &str| looks.values().filter(|l| l.pick("garden") == Some(p)).count();
            let want = [n as f32 / 2.0, n as f32 / 4.0, n as f32 / 4.0];
            for (p, w) in ["kitchen_garden", "market_garden", "orchard"].iter().zip(want) {
                assert!((count(p) as f32 - w).abs() < 1.0, "{n} plots: {p} dealt {} times, its share is {w}", count(p));
            }
            let reversed: Vec<&str> = refs.iter().rev().copied().collect();
            assert_eq!(plot_looks(&r, "test_ship", &reversed), looks, "{n} plots in reverse are dealt otherwise");
        }
        let ids: Vec<String> = (1..=12).map(|i| format!("p{i}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let looks = plot_looks(&r, "steel_ship", &refs);
        let count = |p: &str| looks.values().filter(|l| l.pick("garden") == Some(p)).count();
        assert_eq!((count("kitchen_garden"), count("market_garden"), count("orchard")), (6, 3, 3));
        assert_eq!(shares(&recipe(&[("a", 0.0), ("b", f32::NAN), ("c", -1.0)]).choices[0].options, 5), vec![0, 0, 0]);
        assert_eq!(shares(&recipe(&[("a", 1.0), ("b", 0.0)]).choices[0].options, 3), vec![3, 0]);
    }

    /// THE SHIPPED RECIPES PICK WHAT EXISTS (2026-12-20). Every recipe in data/homes/variety/ parses,
    /// is named after a shipped design kind, and every option of its design choice is a shipped design of
    /// that kind, each of them picked, of its garden choice a garden plan that parses, of its walls, roof, fence, tint and flowers choices a row of data/homes/finishes.ron; what
    /// an option never goes with is an option of an earlier choice; a choice with no option of
    /// positive weight is an error.
    #[test]
    fn the_shipped_recipes_pick_what_exists() {
        let dir = data().join(VARIETY_DIR);
        let plans: Vec<String> = crate::gardens::GardenPlan::load_all(&data()).into_iter().map(|(id, _)| id).collect();
        let f = Finishes::load(&data()).expect("data/homes/finishes.ron");
        let rows = |kind: &str, choice: &str| -> Option<Vec<&str>> {
            Some(match choice {
                DESIGN_CHOICE => crate::ship_structure::HomeDesign::built_in_of(kind).collect(),
                WALLS_CHOICE => f.walls.iter().map(|r| r.id.as_str()).collect(),
                ROOF_CHOICE => f.roofs.iter().map(|r| r.id.as_str()).collect(),
                FENCE_CHOICE => f.fences.iter().map(|r| r.id.as_str()).collect(),
                TINT_CHOICE => f.tints.iter().map(|t| t.id.as_str()).collect(),
                FLOWERS_CHOICE => f.flowers.iter().map(|r| r.id.as_str()).collect(),
                GARDEN_CHOICE => plans.iter().map(String::as_str).collect(),
                _ => return None,
            })
        };
        let mut seen = 0;
        for e in std::fs::read_dir(&dir).expect("data/homes/variety exists").filter_map(Result::ok) {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "ron") {
                continue;
            }
            let kind = path.file_stem().unwrap().to_string_lossy().into_owned();
            let r = Recipe::parse(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|e| panic!("{kind}.ron: {e}"));
            assert!(crate::ship_structure::HomeDesign::built_in_ref(&kind).is_some(), "{kind}.ron names no shipped design");
            for (i, c) in r.choices.iter().enumerate() {
                assert!(c.options.iter().any(|o| o.weight > 0.0), "{kind}.ron's {} has no option to pick", c.choice);
                let there = rows(&kind, &c.choice).unwrap_or_else(|| panic!("{kind}.ron has the choice {}, which nothing reads", c.choice));
                for o in &c.options {
                    assert!(there.contains(&o.pick.as_str()), "{kind}.ron picks the {} {}, which its file does not have", c.choice, o.pick);
                    for (choice, option) in &o.unless {
                        let before = r.choices[..i].iter().find(|b| &b.choice == choice);
                        assert!(before.is_some_and(|b| b.options.iter().any(|x| &x.pick == option)), "{kind}.ron's {} never goes with {choice} {option}, which no earlier choice has", o.pick);
                    }
                }
            }
            let designs = r.choices.iter().find(|c| c.choice == DESIGN_CHOICE).map(|c| c.options.iter().map(|o| o.pick.as_str()).collect::<Vec<_>>());
            for id in crate::ship_structure::HomeDesign::built_in_of(&kind) {
                assert!(designs.as_ref().map_or(id == kind, |d| d.contains(&id)), "the design {id} is built in and {kind}.ron deals it to nobody");
            }
            seen += 1;
        }
        assert!(seen > 0, "no recipe in data/homes/variety/");
    }

    /// The steel ship's homes on `rows` rows and `cols` columns of a ring: each cell's picks by its place.
    fn ring(rows: u64, cols: u64) -> Vec<Vec<PlotLook>> {
        let ids: Vec<Vec<String>> = (0..rows).map(|row| (0..cols).map(|col| PlotKey::at(0, row, col, cols).to_string()).collect()).collect();
        let mut looks = looks_of_plots(&data(), "steel_ship", ids.iter().flatten().map(|id| (id.as_str(), "homestead")));
        ids.iter().map(|row| row.iter().map(|id| looks.remove(id).expect("every home is dealt a model")).collect()).collect()
    }

    /// A PLOT IS THE SAME HOME WHOEVER ASKS, AND NO TWO THAT TOUCH ARE ALIKE (2026-12-23, ship-generator.md
    /// section 11, F3). A plot asked for alone is the model it is among a thousand; no home stands beside,
    /// behind or across from its own model, the floor's two ends included (column 255 is next to column 0
    /// over Main Street); and over the ring every model is as common as any other, to a tenth.
    #[test]
    fn a_plot_is_one_model_and_no_two_that_touch_are_alike() {
        let n = Recipe::load(&data(), "homestead").expect("data/homes/variety/homestead.ron").models;
        let model = |row: u64, col: u64| model_of("steel_ship", &PlotKey::at(0, row, col, 256).to_string(), n);
        let mut each = vec![0u32; n];
        for row in 0..72 {
            for col in 0..256 {
                let mine = model(row, col);
                each[mine] += 1;
                assert_ne!(mine, model(row, (col + 1) % 256), "row {row}, columns {col} and the next");
                assert!(row == 71 || mine != model(row + 1, col), "rows {row} and the next, column {col}");
            }
        }
        let share = 72.0 * 256.0 / n as f32;
        assert!(each.iter().all(|&k| (k as f32 / share - 1.0).abs() < 0.1), "{each:?} homes of each model, {share:.0} apiece");
        let all = looks_of_plots(&data(), "steel_ship", [("r0-32-0", "homestead"), ("r0-33-0", "homestead"), ("park-r0-24-1", "park")].into_iter());
        let alone = looks_of_plots(&data(), "steel_ship", [("r0-32-0", "homestead")].into_iter());
        assert_eq!(all.get("r0-32-0"), alone.get("r0-32-0"));
        assert!(alone.contains_key("r0-32-0") && !all.contains_key("park-r0-24-1"), "a kind with no recipe is dealt nothing");
    }

    /// NO COB HOUSE UNDER STEEL, AND EVERY OPTION KEEPS ITS SHARE (2026-12-22, home-grid.md 13.1's
    /// `unless`). Over a ring of 1,000 homes no plot has two picks of which one never goes with the
    /// other, though each roof and each wall is still dealt as often as its weight says.
    ///
    /// Seen red 2026-12-22 with no swap: "28 homes have the roof steel_barrel with what it never goes with".
    #[test]
    fn what_never_goes_together_is_swapped_and_every_option_keeps_its_share() {
        let r = Recipe::load(&data(), "homestead").expect("data/homes/variety/homestead.ron");
        let ids: Vec<String> = (0..1000).map(|i| format!("p{i}")).collect();
        let homes: Vec<PlotLook> = plot_looks(&r, "test_ring", &ids.iter().map(String::as_str).collect::<Vec<_>>()).into_values().collect();
        for m in models(&r, "steel_ship") {
            let clash = |c: &Choice| c.options.iter().any(|o| m.pick(&c.choice) == Some(&o.pick) && !o.goes_with(&m));
            assert!(!r.choices.iter().any(clash), "a model home has two picks that never go together: {m:?}");
        }
        for c in &r.choices {
            for (o, want) in c.options.iter().zip(shares(&c.options, homes.len())) {
                let mine: Vec<&PlotLook> = homes.iter().filter(|l| l.pick(&c.choice) == Some(&o.pick)).collect();
                assert_eq!(mine.len(), want, "{} {} is dealt {} times", c.choice, o.pick, mine.len());
                let clash = mine.iter().filter(|l| !o.goes_with(l)).count();
                assert_eq!(clash, 0, "{clash} homes have the {} {} with what it never goes with", c.choice, o.pick);
            }
        }
    }

    /// NO NEIGHBOUR'S WALL OR FENCE READS AS BLACK IN THE SHADE (2026-12-23, home-grid.md 13.1; the
    /// operator asked why some houses are painted charcoal). Half of a house is shaded by the ring's
    /// frames, and there brick still shows as brick while charcoal does not. So of every paint a recipe
    /// deals to a painted wall or fence, as much light comes back as of the brick; and charcoal stays
    /// among the paints a person picks from.
    ///
    /// Seen red 2026-12-23 with the paints as they were dealt before: "darker than brick (11.9%) in
    /// ["barn_red on the walls painted_boards: 6.2%", "charcoal on the walls painted_boards: 4.5%", ...".
    #[test]
    fn no_neighbours_wall_or_fence_reads_as_black_in_the_shade() {
        let f = Finishes::load(&data()).expect("data/homes/finishes.ron");
        let light = |(r, g, b): (u8, u8, u8)| {
            let [r, g, b] = [r, g, b].map(crate::plot_bake::srgb_to_linear);
            crate::pipe_marking::relative_luminance([r, g, b, 1.0])
        };
        let brick = light(crate::ship_looks::ShipLooks::load(&data()).expect("data/ship/looks.ron").of("brick_slips").colour);
        let (mut seen, mut dark) = (0, Vec::new());
        for e in std::fs::read_dir(data().join(VARIETY_DIR)).expect("data/homes/variety exists").filter_map(Result::ok).filter(|e| e.path().extension().is_some_and(|x| x == "ron")) {
            let kind = e.path().file_stem().unwrap().to_string_lossy().into_owned();
            let r = Recipe::load(&data(), &kind).unwrap_or_else(|| panic!("{kind}.ron loads"));
            let dealt = |choice: &str| r.choices.iter().filter(|c| c.choice == choice).flat_map(|c| &c.options).filter(|o| o.weight > 0.0).collect::<Vec<_>>();
            for (choice, rows) in [(WALLS_CHOICE, &f.walls), (FENCE_CHOICE, &f.fences)] {
                for on in dealt(choice).into_iter().filter(|o| rows.iter().any(|r| r.id == o.pick && r.painted)) {
                    for paint in dealt(TINT_CHOICE).into_iter().filter(|p| !p.unless.iter().any(|(c, o)| c == choice && *o == on.pick)) {
                        let t = f.tints.iter().find(|t| t.id == paint.pick).expect("a paint of finishes.ron");
                        seen += 1;
                        if light(t.colour) < brick {
                            dark.push(format!("{} on the {choice} {}: {:.1}%", t.id, on.pick, light(t.colour) * 100.0));
                        }
                    }
                }
            }
        }
        assert!(seen > 0, "no recipe paints a wall");
        assert!(dark.is_empty(), "darker than brick ({:.1}%) in {:?}", brick * 100.0, dark);
        assert!(f.tint("charcoal").is_some(), "charcoal is still a paint to pick");
    }

    /// NEIGHBOURS DO NOT MATCH (the operator, 2026-12-22: "clone to all the other plots with a bit of
    /// variation so it's not all exactly the same"). Over 5,000 homes of the ring, fewer than one pair
    /// in 20 standing side by side or back to back share both their walls and their roof, and fewer
    /// than one in 200 their whole finish.
    ///
    /// Seen red 2026-12-22 with every house in the first walls: "1537 of 7800 pairs share walls and roof".
    #[test]
    fn homes_side_by_side_seldom_share_walls_and_roof() {
        let f = Finishes::load(&data()).expect("data/homes/finishes.ron");
        let homes = ring(20, 256);
        let finish = |s: usize, k: usize| plot_finish(&homes[s][k], &f).expect("every homestead is finished");
        let (mut pairs, mut walls_and_roof, mut whole) = (0, 0, 0);
        for s in 0..20 {
            for k in 0..256 {
                let a = finish(s, k);
                for (s2, k2) in [(s + 1, k), (s, (k + 1) % 256)] {
                    if s2 < 20 {
                        let b = finish(s2, k2);
                        pairs += 1;
                        walls_and_roof += usize::from(a.walls == b.walls && a.roof == b.roof && a.roof_shape == b.roof_shape);
                        whole += usize::from(a == b);
                    }
                }
            }
        }
        assert!(walls_and_roof * 20 < pairs, "{walls_and_roof} of {pairs} pairs share walls and roof");
        assert!(whole * 200 < pairs, "{whole} of {pairs} pairs are finished alike");
    }

    /// Every finish is drawn in a row of data/ship/looks.ron of its own, and a paint keeps the
    /// pattern: boards painted red still show their gaps, darker than the paint.
    ///
    /// Seen red 2026-12-22 with a paint that lost them: "the gaps between red boards are (0, 0, 0)".
    #[test]
    fn every_finish_has_its_look_and_a_paint_keeps_its_pattern() {
        let f = Finishes::load(&data()).expect("data/homes/finishes.ron");
        let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
        for r in f.walls.iter().chain(&f.roofs).chain(&f.fences).chain([&f.trim]) {
            assert!(looks.looks.iter().any(|l| l.material == r.look), "{} is drawn in {}, which looks.ron has no row for", r.id, r.look);
        }
        for (s, leaves) in f.fence_shapes.iter().filter_map(|s| Some((s, s.leaves.as_ref()?))) {
            assert!(looks.looks.iter().any(|l| l.material == leaves.inside), "the inside of the {} is {}, which looks.ron has no row for", s.id, leaves.inside);
        }
        let sorts = crate::stones::Stones::load(&data()).expect("data/homes/stones.ron");
        for (s, stones) in f.fence_shapes.iter().filter_map(|s| Some((s, s.stones.as_ref()?))) {
            assert!(looks.looks.iter().any(|l| l.material == stones.inside), "the joints of the {} are {}, which looks.ron has no row for", s.id, stones.inside);
            assert!(sorts.sort(&stones.of).is_some(), "the {} is laid of {}, which stones.ron does not have", s.id, stones.of);
        }
        let boards = looks.of("painted_boards");
        let red = boards.painted([124, 44, 36]);
        assert_eq!((red.colour, red.size_m, red.line_mm), ((124, 44, 36), boards.size_m, boards.line_mm));
        let gap = red.second.expect("painted boards have gaps");
        assert!(gap.0 < 124 && gap.0 > 60 && gap.1 < 44, "the gaps between red boards are {gap:?}");
        assert_eq!(red.as_group().params2, red.shader_params2());
    }

    /// NO ROOF ON THE RING IS A BARE SLAB (the operator, 2026-12-22, of the homes seen from outside: "They
    /// just kind of look like cement slabs for houses."): every solid slab open to the sky, in the
    /// shared places and in each kind of plot's design, is covered whole by the roof its design names,
    /// a row of the finishes file. The player's own home names none: it changes only when they pick. A roof people walk on
    /// (a room of its own stands on it: the town hall's garden, home-grid.md 11.11) wears what lies in that room instead,
    /// whose paths and beds fill it (`GardenPlan::floor`).
    ///
    /// Seen red 2026-12-22 with the mark taken off one slab: "mall: The market's roof is a bare slab", and
    /// with a roof misspelled: "mall: the roof steel_barell is no row of homes/finishes.ron".
    #[test]
    fn no_roof_on_the_ring_is_a_bare_slab() {
        let f = Finishing::load(&data(), "test", std::iter::empty()).expect("the finishes read");
        let ship = crate::ring_plots::world_ship(&data()).expect("the steel ship");
        let home = crate::ship_structure::HOME_ZONE_ID;
        let below = |id: &str| ship.zones.iter().any(|z| z.id == id && z.origin.1 < -0.5);
        let mut bodies: Vec<(String, &HomeStructure)> = ship.zones.iter().filter(|z| z.id != home && !below(&z.id)).map(|z| (z.id.clone(), &z.body)).collect();
        // And the design of every kind of shared cell the generator lays out, seen from outside the ring.
        let cells = crate::ring_plots::cell_designs(&crate::ship_gen::GenData::load(&data()).expect("the generator reads").rules);
        bodies.extend(cells.iter().flatten().flatten().filter_map(|c| Some((format!("a {}", c.kind), &crate::ship_structure::HomeDesign::built_in_ref(&c.kind)?.body))));
        let mut roofs = 0;
        for (id, body) in &bodies {
            let over = |s: &crate::home_structure::FloorSlab| body.floors.iter().any(|o| o.top > s.top + 1.0 && o.rect() == s.rect());
            let gardens = crate::gardens::GardenPlan::for_place(&data(), id);
            let walked = |s: &crate::home_structure::FloorSlab| {
                let (x0, z0, x1, z1) = s.rect();
                let on_it = body.zones.iter().filter(|z| (z.origin.1 - s.top).abs() < 0.01).filter(|z| gardens.iter().any(|(_, g)| g.floor.is_some() && z.id.starts_with(&g.zone)));
                let shared = |a: f32, b: f32, c: f32, d: f32| (b.min(d) - a.max(c)).max(0.0);
                let laid: f32 = on_it.map(|z| shared(x0, x1, z.origin.0, z.origin.0 + z.size.0) * shared(z0, z1, z.origin.2, z.origin.2 + z.size.2)).sum();
                laid > 0.99 * (x1 - x0) * (z1 - z0)
            };
            for s in body.floors.iter().filter(|s| !s.passes_light() && !over(s)) {
                roofs += 1;
                let name = s.label.clone().unwrap_or_default();
                assert!(s.roof_eaves.is_some(), "{id}: {name} is a bare slab");
                if walked(s) {
                    continue;
                }
                let pick = body.finishes.get(ROOF_CHOICE).unwrap_or_else(|| panic!("{id}: {name} names no roof"));
                assert!(f.finishes.roofs.iter().any(|r| &r.id == pick), "{id}: the roof {pick} is no row of {FINISHES_FILE}");
                assert!(body.finishes.get(TINT_CHOICE).is_none_or(|t| f.finishes.tint(t).is_some()), "{id}: its paint is no row of {FINISHES_FILE}");
            }
            // Its roofs as drawn, from above: the covering's faces over each slab add up to its area.
            let slate = f.of_design(body).and_then(|p| Some(f.look(p.roof.as_ref()?).as_group()));
            let drawn = f.own_outside(body, &[], &[]);
            for s in body.floors.iter().filter(|s| s.roof_eaves.is_some() && !walked(s)) {
                let (x0, z0, x1, z1) = s.rect();
                let mut area = 0.0;
                for g in drawn.iter().filter(|g| Some(&g.look) == slate.as_ref()) {
                    for t in g.indices.chunks_exact(3) {
                        let p = [0, 1, 2].map(|k| g.verts[t[k] as usize].position);
                        let clip = |q: [f32; 3]| (q[0].clamp(x0, x1), q[2].clamp(z0, z1));
                        let inside = p.iter().all(|q| q[0] > x0 - 0.5 && q[0] < x1 + 0.5 && q[2] > z0 - 0.5 && q[2] < z1 + 0.5);
                        let [a, b, c] = p.map(clip);
                        area += if inside { ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() * 0.5 } else { 0.0 };
                    }
                }
                let whole = (x1 - x0) * (z1 - z0);
                assert!(area > whole * 0.98, "{id}: {:?} is roofed over {area:.0} of its {whole:.0} m2", s.label);
            }
        }
        assert!(roofs >= 5, "the town hall's two roofs, the mall's two and a commons' hall, not {roofs}");
    }

    /// A HOME WEARS WHAT ITS PERSON PICKS (home-grid.md 13.6, rung 5). The shipped homestead with brick,
    /// shingles, wattle and sage picked: the outside of the house is brick and its rooms' side of the
    /// same walls is what it was, the hens' fence is wattle, the frames are sage, and the roof is on.
    /// One pick changes that part alone, and no pick changes nothing.
    ///
    /// Seen red 2026-12-22 with the picked roof left off: "a wattle fence, sage frames, a shingle roof:
    /// (1093.0842, 289.231, 463.25485, 458.43848, -0.0)", the last the shingles' m2.
    #[test]
    fn a_home_wears_what_its_person_picks() {
        let f = Finishing::load(&data(), "test", std::iter::empty()).expect("the finishes read");
        let design = crate::ship_structure::HomeDesign::built_in_ref("homestead").expect("the shipped homestead").body.clone();
        let area = |v: &[humanity_core::vertex::Vertex], i: &[u32]| -> f32 {
            i.chunks_exact(3)
                .map(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| glam::Vec3::from(v[t[k] as usize].position));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum()
        };
        let made = |picks: &[(&str, &str)]| {
            let body = HomeStructure { finishes: picks.iter().map(|(c, p)| (c.to_string(), p.to_string())).collect(), ..design.clone() };
            let m = body.generate_meshes_open(&[], &[], Some((&f, &[])));
            let walls: f32 = m.material_walls.iter().map(|(v, i, _)| area(v, i)).sum();
            let look = |row: &str, paint: Option<[u8; 3]>| {
                let l = f.look(&Surface { look: row.into(), paint }).as_group();
                m.trim.iter().filter(|g| g.look == l).map(|g| area(&g.verts, &g.indices)).sum::<f32>()
            };
            let sage = f.finishes.tint("sage");
            (walls, look("brick_slips", None), look("wattle", None), look("painted_timber", sage), look("timber_shingles", None))
        };
        let plain = made(&[]);
        assert!(plain.0 > 100.0 && (plain.1, plain.2, plain.3, plain.4) == (0.0, 0.0, 0.0, 0.0), "nothing picked, nothing changed: {plain:?}");
        let all = made(&[("walls", "brick_slips"), ("roof", "shingles"), ("fence", "wattle"), ("tint", "sage")]);
        // The house is 5 x 8 m and 3 m high: 78 m2 of outside, less its doors and windows, and the
        // greenhouses' low walls beside it.
        assert!(all.1 > 50.0, "the outside is brick: {:.0} m2", all.1);
        assert!(all.2 > 5.0 && all.3 > 1.0 && all.4 > 40.0, "a wattle fence, sage frames, a shingle roof: {all:?}");
        // Flowers at its windows change nothing of the house itself: its walls' areas are what they were.
        let flowers = made(&[("flowers", "geraniums")]);
        assert!((flowers.0 - plain.0).abs() < 0.1 && (flowers.1, flowers.2, flowers.4) == (0.0, 0.0, 0.0), "flowers alone: {flowers:?} of {plain:?}");
        let roof = made(&[("roof", "shingles")]);
        assert!((roof.0 - plain.0).abs() < 0.1 && roof.1 == 0.0 && roof.2 == 0.0 && roof.3 == 0.0 && roof.4 > 40.0, "a roof changes the roof alone: {roof:?}");
        let walls = made(&[("walls", "brick_slips")]);
        assert!((walls.0 + walls.1 - plain.0).abs() < walls.1 * 0.02 && walls.2 == 0.0, "every face is drawn once, inside or out: {walls:?} of {plain:?}");
        // The rooms' side of the house's walls is still there, in the design's own wood.
        let house: Vec<&crate::home_structure::InteriorWall> = design.walls.iter().filter(|w| w.part == ShellPart::Walls).collect();
        let wood = HomeStructure::material_color(house[0].exposed_material());
        let body = HomeStructure { finishes: [("walls".to_string(), "brick_slips".to_string())].into(), ..design.clone() };
        let m = body.generate_meshes_open(&[], &[], Some((&f, &[])));
        let inside: f32 = m.material_walls.iter().filter(|g| g.2 == wood).map(|(v, i, _)| area(v, i)).sum();
        assert!(inside > 40.0, "the rooms keep their walls: {inside:.0} m2");
    }

    /// A finishes file that does not hold together says what is wrong with it.
    ///
    /// Seen red 2026-12-22 with the names not checked: "two rows named boards" was read whole.
    #[test]
    fn a_finishes_file_that_does_not_hold_together_is_refused() {
        let text = std::fs::read_to_string(data().join(FINISHES_FILE)).unwrap();
        for (from, to, says) in [
            ("shape: Some(\"gable\")", "shape: Some(\"dome\")", "dome"),
            ("trim_tint: Some(\"bone\")", "trim_tint: Some(\"ivory\")", "ivory"),
            ("(id: \"wattle\"", "(id: \"boards\"", "two rows named boards"),
            ("rise_m: 0.3", "rise_m: 0.05", "must rise more"),
            ("head_cm: 8.0", "head_cm: 80.0", "1 to 15 cm wide"),
        ] {
            assert!(text.contains(from), "the file no longer has {from}");
            let e = Finishes::parse(&text.replacen(from, to, 1)).expect_err(says);
            assert!(e.contains(says), "{from} as {to} says: {e}");
        }
    }
}
