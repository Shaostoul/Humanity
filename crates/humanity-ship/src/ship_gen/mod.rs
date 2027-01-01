//! The SHIP GENERATOR: every size of colony ship from one short order (docs/design/ship-generator.md).
//!
//! An ORDER (`data/ship/orders/<id>.ron`: homes per ring, how many rings, the ring's shape, where
//! the shield goes, the hull's material, the head) goes in with the RULES
//! (`data/ship/gen_rules.ron`: the grid, the stack under the grass, the loads, the materials, the
//! structure's spacing) and a PLAN comes out: every ring, hull, rib, cell, path, lift, hub and
//! radiator as a named part with a ZONE KIND (`data/ship/zone_kinds.ron`, whose colours the zone
//! view paints), plus the plan's FIGURES (homes, size, spin, the hull's wall or why its material
//! was refused, mass, power, heat, spin-up; section 5 of the design).
//!
//! Grids are rules, not lists: "cells on this ring, on this grid" is one part whether the ring
//! holds 496 homes or 500,000, so a plan of the 1,000,000 module has as many parts as one of the
//! sector car and generating either takes well under a millisecond (the design's budget, section
//! 8: under 10 ms). The triangles are made only where a camera looks, from the plan, never stored.
//!
//! No caches across runs (CLAUDE.md's no-caches rule): every load generates the plan again from its
//! order, and nothing here keeps one. Plain data and arithmetic, no GPU: the server compiles it too.
//! Every transcendental call goes through `crate::det_math` (the same bits on every computer).
//!
//! Where things are:
//! - `mod.rs` (this file): the order, the rules, the zone kinds, the plan's shapes, the loaders,
//!   and `generate`.
//! - `sizing.rs`: the arithmetic ported from the sizing research's scripts (the grid, the radius
//!   search, spin, the hull wall, the air, the shield, spin-up, power, the locomotive).
//! - `parts.rs`: the parts every ring, hub and head is made of.
//! - `mast.rs`: the mast on the bow end of a spine: its mirror, its pole and its observatory.
//! - `fittings.rs`: what stands on the disc's back, a list in data.
//! - `tests.rs`: the master plan's numbers, pinned.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub mod fittings;
pub mod mast;
pub mod sizing;
mod parts;
/// Where a ring's deck stands open over a shaft (a lift's, a public stair's).
pub mod shafts;
pub mod shell;
#[cfg(test)]
mod tests;

pub use parts::{LEVEL_M, PATH_DEPTH_M};
pub use sizing::{CellKind, Figures, HullFigure, LocomotiveFigure, MassFigures, PowerFigures, RingGrid, WaysRound};

/// The orders' folder, under data/.
pub const ORDERS_DIR: &str = "ship/orders";
/// The rules' file, under data/.
pub const RULES_FILE: &str = "ship/gen_rules.ron";
/// The ring's herds and the rows of grass they have (docs/design/ship-animals.md section 8).
pub const SECTIONS_FILE: &str = "ship/animal_sections.ron";
/// The zone kinds' file, under data/.
pub const ZONE_KINDS_FILE: &str = "ship/zone_kinds.ron";
/// The space program, under data/: the locomotive's bow rows.
pub const SPACE_PROGRAM_FILE: &str = "ship/space_program.toml";

// ─────────────────────────────── The order ───────────────────────────────

/// How big a ring is: a radius, a radius and how many pairs of rows of homes stand along it, or the homes it must hold (the
/// smallest radius, in the rules' steps, whose grid holds them). A ring told no row pairs has as many as spin steadily, and none
/// has more (`sizing::ring_length`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RingSize {
    Radius(f64),
    RadiusAndRows { radius_m: f64, row_pairs: u64 },
    HomesPerRing(u64),
}

impl RingSize {
    /// The most row pairs the order wants on a ring; None for as many as fit.
    pub fn row_pairs(self) -> Option<u64> {
        match self {
            RingSize::RadiusAndRows { row_pairs, .. } => Some(row_pairs),
            _ => None,
        }
    }
}

/// The roof of a band: vaults side by side, running the way `runs` says, their gutters `spring_m`
/// above the grass on columns, each vault rising `rise_m` more (master plan 3.21.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vaults {
    pub runs: VaultsRun,
    pub rise_m: f64,
    pub spring_m: f64,
}

/// Which way a band roof's vaults run. Both ways are built from the same members (round ribs every
/// 2 m, a deep arch over each pair of columns, gutters along the valleys, columns under them), so the
/// two can be generated and compared by eye (master plan 1.21, question 40; the operator,
/// 2026-12-20: "I guess we can see how it looks this way.").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum VaultsRun {
    /// Each vault runs along the axis, its arch spanning `blocks_per_vault` blocks round the ring,
    /// its valleys over the cross paths and the columns on them (master plan 3.21.3).
    Along { blocks_per_vault: u32 },
    /// Each vault runs round the ring, its arch spanning along the axis between valleys over every
    /// `streets_per_vault`th street, the columns in those streets (master plan 1.21): the ribs then
    /// run toward the ring's open ends instead of across the view of them.
    Round { streets_per_vault: u32 },
}

/// What faces the open bow above the grass: the fore edge wall of the train's first ring (written
/// `front: Glazed`; master plan 1.19 and 1.21, question 40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Front {
    /// A steel edge wall, as every other end of a ring has.
    Steel,
    /// Glazed like the roof, with a promenade along it: from a ring, the only view of whatever the
    /// open bow faces (a planet, a star). The operator, 2026-12-20: "I definitely want to keep
    /// this. Great idea."
    Glazed,
}

/// What a band's roof is made of (written
/// `Vaults(runs: Round(streets_per_vault: 3), rise_m: 36.0, spring_m: 30.0)`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Roof {
    Vaults { runs: VaultsRun, rise_m: f64, spring_m: f64 },
}

/// The shape of a ring (the design's section 3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RingShape {
    /// Flat end caps held like a wheel; the air reaches the axis.
    Drum,
    /// A ribbed glass roof close to the floor; the ring's ends open (master plan 3.21).
    Band { roof: Roof, front: Front },
}

impl RingShape {
    /// The band's vaults, or None for a drum.
    pub fn vaults(&self) -> Option<Vaults> {
        match self {
            RingShape::Drum => None,
            RingShape::Band { roof: Roof::Vaults { runs, rise_m, spring_m }, .. } => Some(Vaults { runs: *runs, rise_m: *rise_m, spring_m: *spring_m }),
        }
    }

    /// Whether the first ring's front wall is glazed.
    pub fn glazed_front(&self) -> bool {
        matches!(self, RingShape::Band { front: Front::Glazed, .. })
    }
}

/// Where the water shield goes (the master plan's question 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shield {
    /// On each spinning ring (Kalpana One's way; question 18's recommendation).
    OnRing,
    /// On a still shell round each pair (the Stanford torus's way).
    StillShell,
    /// None on the rings: their floors, soil and what stands on them shield the homes (master plan
    /// 1.11, question 31: "Yes, bare rings"). The hull carries no water, and since 1.16 nothing else
    /// on the train does either: the disc at the stern is a dry frame (`Tail::Disc`).
    Bare,
}

/// Where a locomotive's private craft are parked (master plan 3.19.3 and 3.20.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Parking {
    InLocomotive,
    /// In the rings' end caps (a band has none, so a band's order with this is refused).
    InEndCaps,
}

/// What leads the train.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Head {
    None,
    /// The colony locomotive: everything that does not spin, on decks in a cylinder this wide.
    Locomotive { diameter_m: f64, parking: Parking },
    /// A still mast on the end of the spine, with the mirror for the crops' light and an observatory
    /// on its tip (master plan 1.26; the rules' `mast`). The bow stays open round it.
    Mast,
}

/// What ends the train at its stern. One disc a train (master plan 1.18 and question 37, the
/// operator, 2026-12-20: "Also, let's only have one disc. That way one side of the ship is always
/// open with a place to see stars or the planet."): the bow stays open, the head `None` or a `Mast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tail {
    None,
    /// A still disc past the last ring, its steel frame (master plan 3.22.5 and 1.18; the rules'
    /// `discs`): where the train's yard, docks, drive, jump core, hub and still homes go, drawn as
    /// its frame alone until the disc's own design (docs/design/ship-generator.md, rung 5). Dry since
    /// 1.16, as the rules ship; given water by the rules, its outer face is that water, with a skirt
    /// of it from the disc over the last ring and a collar of it over each gap between two rings.
    Disc,
}

/// One ORDER: a size of ship, as `data/ship/orders/<id>.ron` writes it (each file's header says what
/// each field means).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub name_key: String,
    pub size: RingSize,
    pub rings_per_car: u32,
    pub cars: u32,
    pub shape: RingShape,
    pub gravity_g: f64,
    pub shield: Shield,
    pub hull_material: String,
    pub head: Head,
    pub tail: Tail,
}

impl Order {
    /// Parse one order file's text.
    pub fn from_ron(text: &str) -> Result<Order, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// The order file's text `text` with this order's fields written into it, the way the order
    /// panel saves (GUI-first, and the same file stays Notepad's): each `field: value,` line is
    /// rewritten in place, so the file's comments stay where they are. Err when a field's line is
    /// not found on a line of its own (a file laid out by hand some other way): the panel then
    /// says so instead of rewriting the file without its comments.
    pub fn written_into(&self, text: &str) -> Result<String, String> {
        let fields: [(&str, String); 10] = [
            ("name_key", one_line(&self.name_key)?),
            ("size", one_line(&self.size)?),
            ("rings_per_car", one_line(&self.rings_per_car)?),
            ("cars", one_line(&self.cars)?),
            ("shape", one_line(&self.shape)?),
            ("gravity_g", one_line(&self.gravity_g)?),
            ("shield", one_line(&self.shield)?),
            ("hull_material", one_line(&self.hull_material)?),
            ("head", one_line(&self.head)?),
            ("tail", one_line(&self.tail)?),
        ];
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        for (field, v) in fields {
            let prefix = format!("{field}:");
            let Some(line) = lines.iter_mut().find(|l| l.trim_start().starts_with(&prefix)) else {
                return Err(format!("no line of its own holds `{field}:`"));
            };
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            *line = format!("{indent}{field}: {v},");
        }
        let mut out = lines.join("\n");
        out.push('\n');
        // What was written must read back as this order, or nothing is saved.
        match Order::from_ron(&out) {
            Ok(o) if &o == self => Ok(out),
            Ok(_) => Err("the rewritten file reads back as a different order".to_string()),
            Err(e) => Err(format!("the rewritten file does not read: {e}")),
        }
    }
}

/// RON for one field's value on one line, as an order file writes it: `Radius(250.0)`,
/// `Band(roof: Vaults(runs: Round(streets_per_vault: 3), rise_m: 36.0, spring_m: 30.0), front: Glazed)`.
fn one_line<T: Serialize>(v: &T) -> Result<String, String> {
    let s = ron::to_string(v).map_err(|e| e.to_string())?;
    // ron's compact form writes `a:1,b:2`; space it the way the files are written. It also writes
    // a variant named like Option's (`None`, `Some`) as a raw identifier, `r#None`; the files
    // write it plain, which ron reads as the variant all the same (`written_into` reads back what
    // it writes, and refuses to save otherwise).
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);
    let mut in_string = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts_word = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if !in_string && c == 'r' && chars.get(i + 1) == Some(&'#') && starts_word {
            i += 2;
            continue;
        }
        out.push(c);
        match c {
            '"' => in_string = !in_string,
            ':' | ',' if !in_string => out.push(' '),
            _ => {}
        }
        i += 1;
    }
    Ok(out)
}

// ─────────────────────────────── The rules ───────────────────────────────

/// The home grid (home-grid.md section 8), as gen_rules.ron writes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridRules {
    pub cell_around_m: f64,
    pub cell_along_m: f64,
    pub block_cells: u32,
    pub path_min_m: f64,
    pub shared_fraction: f64,
    pub house_height_m: f64,
    pub core_around_m: f64,
    pub core_along_m: f64,
}

/// A kind of shared cell and the zone kind it paints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedCell {
    pub id: String,
    pub zone: String,
    pub weight: u32,
    /// This kind's cells stand over the tram's stops first (`RingGrid::stop_cells`); what is left of
    /// its share is spread evenly with the others. One kind at most: the public stairs.
    #[serde(default)]
    pub at_tram_stops: bool,
    /// The home design a cell of this kind is drawn with where it stands beside the drawn homes
    /// (data/homes/shipped/<design>.ron, built into the exe so every computer and the relay make the
    /// same plots): a plot of the design's kind, which no start offers, so nobody claims it
    /// (crates/humanity-ship/src/ring_plots.rs). None: `GenRules::bare_design`.
    #[serde(default)]
    pub design: Option<String>,
}

/// A ring's town centres (home-grid.md section 11; eight, the operator, 2026-12-23): as many as stand evenly round it, each in the first
/// column past a cross path, and a place on the same row pair in each that has it. Their cells hold no home (`CellKind::Centre`). Read
/// from data/ship/shared_places.ron, whose places crates/humanity-ship/src/ring_plots.rs stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownCentres {
    /// The smallest ring that has them, metres in radius.
    pub from_radius_m: f64,
    /// How many: a ring whose cross paths this does not divide takes the largest number under it that does.
    pub round_a_ring: u64,
    /// How wide the cross path beside each centre is, metres: a town's street, with room for more than the others have. The other paths
    /// share what is left, and none is under the rules' `path_min_m` for it.
    #[serde(default)]
    pub path_m: f64,
    /// The cells of each of a centre's places, in the file's order.
    #[serde(skip)]
    pub places: Vec<CentrePlace>,
}

/// Where one place of a town centre stands, and in which centres.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct CentrePlace {
    /// Its row pair, counted from the pair nearest halfway along the ring.
    pub pair: i64,
    /// The centres that have it, by number: 1 is Main Street's, then on round the ring (`RingGrid::centre_columns`). None: every one.
    #[serde(default)]
    pub centres: Vec<u64>,
}

impl TownCentres {
    /// How many stand round a ring this wide with `blocks` cross paths, as far from one another: none on a small one.
    pub fn round(&self, radius_m: f64, blocks: u64) -> u64 {
        if radius_m < self.from_radius_m {
            return 0;
        }
        (1..=self.round_a_ring).rev().find(|n| blocks % n == 0).unwrap_or(0)
    }
}

impl CentrePlace {
    /// Whether the `k`th centre round the ring has it, from 0, Main Street's.
    pub fn stands_in(&self, k: usize) -> bool {
        self.centres.is_empty() || self.centres.contains(&(k as u64 + 1))
    }
}

impl TownCentres {
    /// The cells the file's places take, whatever else it says of each. Err for a place that names a centre no ring has, or leaves out
    /// Main Street's: a file that names a place by its id means that one.
    pub fn from_ron(text: &str) -> Result<TownCentres, String> {
        #[derive(Deserialize)]
        struct File {
            centres: TownCentres,
            places: Vec<CentrePlace>,
        }
        let file: File = ron::from_str(text).map_err(|e| e.to_string())?;
        let most = file.centres.round_a_ring;
        for (n, p) in file.places.iter().enumerate() {
            if !p.stands_in(0) || p.centres.iter().any(|c| !(1..=most).contains(c)) {
                return Err(format!("place {} names the centres {:?}: 1, Main Street's, has every place, and there are {most}", n + 1, p.centres));
            }
        }
        Ok(TownCentres { places: file.places, ..file.centres })
    }
}

/// Whole pairs of a ring's rows given to grass for its herds: the ground half of a section of
/// data/ship/animal_sections.ron (its herds are crates/humanity-systems/src/ship_herds.rs's).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GrassSection {
    pub id: String,
    /// The smallest ring that has it, metres in radius: on a small one a herd is back on a block too soon.
    pub from_radius_m: f64,
    pub row_pairs: u64,
    /// The shared cells (`SharedCell::id`) that stay in it.
    pub keeps: Vec<String>,
}

impl GrassSection {
    /// The ground of every section in the file's text, whatever else each of them says. A kept cell the rules do not
    /// have is refused.
    pub fn from_ron(text: &str, shared: &[SharedCell]) -> Result<Vec<GrassSection>, String> {
        #[derive(Deserialize)]
        struct File {
            sections: Vec<GrassSection>,
        }
        let file: File = ron::from_str(text).map_err(|e| e.to_string())?;
        Self::check(&file.sections, shared)?;
        Ok(file.sections)
    }

    /// Whether the ring has every kind of cell the sections keep.
    pub fn check(sections: &[GrassSection], shared: &[SharedCell]) -> Result<(), String> {
        for s in sections {
            if let Some(k) = s.keeps.iter().find(|k| !shared.iter().any(|c| c.id == **k)) {
                return Err(format!("section '{}' keeps '{k}', which the ring has no cells of", s.id));
            }
        }
        Ok(())
    }
}

/// A row of cells right round a ring that holds no homes, kept for something that runs along it. Until that is there it is
/// meadow, without herds or a fence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptRow {
    pub id: String,
    /// The smallest ring that has it, metres in radius.
    pub from_radius_m: f64,
    pub row: RowAt,
    /// The shared cells (`SharedCell::id`) that may stand on it. With none the spread passes the row over; another kind dealt to it
    /// stands in the row behind.
    pub keeps: Vec<String>,
}

/// Which row, however many the ring has.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RowAt {
    /// Counted from the ring's fore end: 0 is the first.
    Fore(u64),
    /// Counted from the fore row of the middle pair, where the town squares stand: 1 is the aft row of the same pair.
    Middle(i64),
}

/// The stack under the grass (home-grid.md section 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackRules {
    pub deck_m: f64,
    pub underside_m: f64,
    pub floor_zone_m: f64,
    /// Each hangar's length along the axis, under a pair of facing homes (master plan 1.12).
    pub hangar_m: f64,
}

impl StackRules {
    /// From the grass to the hull's inner face.
    pub fn total_m(&self) -> f64 {
        self.deck_m + self.underside_m + self.floor_zone_m
    }
}

/// A hub's size from a ring radius up (the rules' `hubs`, the first whose `from_radius_m` the ring
/// reaches, read from the end).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HubStep {
    pub from_radius_m: f64,
    pub across_m: f64,
    pub length_m: f64,
}

/// The still tube down the axis of a train that ends in a disc (master plan 1.19 and 1.26;
/// gen_rules.ron's `spine`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpineRules {
    /// A ring narrower than this has none.
    pub from_radius_m: f64,
    /// Its skin, out from the axis.
    pub radius_m: f64,
    pub wall_m: f64,
    pub material: String,
}

/// The loads on the hull wall.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loads {
    pub air_kpa: f64,
    pub floor_t_m2: f64,
    pub shield_t_m2: f64,
    pub shield_water_m: f64,
    pub still_shell_gap_m: f64,
}

/// One hull material: its working stress and density, with the finding it comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HullMaterial {
    pub id: String,
    pub name_key: String,
    pub working_mpa: f64,
    pub density_kg_m3: f64,
    pub source: String,
}

/// The support structure's spacing and the members' sizes (judgement until the solver sizes them).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructureRules {
    pub rib_width_m: f64,
    pub stringer_width_m: f64,
    pub stringer_depth_m: f64,
    pub spoke_every_m: f64,
    pub spoke_width_m: f64,
    pub spoke_lift_every_m: f64,
    pub spoke_lift_width_m: f64,
    /// A band roof's ribs: round bars this far apart along the axis, which is also each pane's
    /// width (the panes span bar to bar, master plan 3.21.3, question 39).
    pub roof_rib_every_m: f64,
    /// Each rib's diameter, metres (a round bar in tension: `sizing::roof_rib_mpa` checks it holds).
    pub roof_rib_diameter_m: f64,
    /// How far the ribs stand off the glass, toward the axis.
    pub roof_panes_m: f64,
    /// The pressure panes in each pane's stack, each able to hold the air alone.
    pub roof_pressure_panes: u32,
    /// Each pressure pane's thickness over the width it spans.
    pub roof_pane_thickness_of_span: f64,
    /// The debris and scratch panes together, metres of glass.
    pub roof_other_panes_m: f64,
    pub glass_density_kg_m3: f64,
    /// The ribs' and deep arches' steel: a `hull_materials` id.
    pub roof_steel: String,
    pub gutter_width_m: f64,
    pub gutter_depth_m: f64,
    pub roof_column_every_m: f64,
    pub roof_column_width_m: f64,
    /// Where the vaults run round the ring, spans round every cell of a street, metres from the
    /// cell's start, that no column stands in: each home's car berth and its gate's walk. The columns
    /// stand evenly round, as near `roof_column_every_m` apart as leaves every span clear
    /// (`sizing::round_columns`).
    pub roof_column_clear_m: Vec<(f64, f64)>,
    /// The deep arches over each pair of columns (every `roof_column_every_m`), which hold the roof
    /// up without its air: a steel box this wide along the axis and deep, its walls this thick.
    pub roof_arch_width_m: f64,
    pub roof_arch_depth_m: f64,
    pub roof_arch_wall_m: f64,
    /// How far a glazed front wall (`Front::Glazed`) bows out at its middle, over its height: its
    /// upright bars bend with the air's push, so it stretches them as it does the roof's ribs, and
    /// they stay slim (`sizing::front_wall` sizes them).
    pub front_bow_of_height: f64,
}

/// The tram's lines along the big rings, under the floor (home-grid.md section 12.6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TramRules {
    /// Rings this wide and wider have them.
    pub from_radius_m: f64,
    /// A line under every this many cross paths, the lowest's (Main Street's) first; 0 for none.
    /// On a ring whose blocks this does not divide, the largest number under it that does, so the
    /// lines stay evenly round (`RingGrid::tram_lines`).
    pub every_cross_paths: u64,
    /// Each line stops under the ring's middle row pair and the next aft, and every this many pairs
    /// outward from those two; 0 for no stops.
    pub stop_every_pairs: u64,
    /// A line's width, both tracks.
    pub width_m: f64,
}

/// The underside's other ways on the rings with trams (home-grid.md sections 12.5 to 12.9). The
/// data's comments say where each number comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndersideWays {
    /// The fire walls along both edges of every hangar hall.
    pub fire_wall_m: f64,
    /// The strip of the middle hall the round tram line takes.
    pub round_line_m: f64,
    /// The road along the edge of every hall, both its lanes, and its speed limit.
    pub hall_road_m: f64,
    pub hall_road_kmh: f64,
    /// A lane under a cross path without a tram, the footway beside it, and its speed limit.
    pub axis_lane_m: f64,
    pub axis_footway_m: f64,
    pub axis_lane_kmh: f64,
    /// The shafts up the edge wall to the lifts to the axis.
    pub edge_lift_m: f64,
}

/// Power and heat per sector ring.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerRules {
    pub per_homes: f64,
    pub near_star_all_on_mw: f64,
    pub near_star_average_mw: f64,
    pub food_under_lamps_mw: f64,
    pub radiator_m2_per_kw: f64,
}

/// The air in a spinning drum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirRules {
    pub gas_constant_j_kg_k: f64,
    pub temperature_k: f64,
    pub floor_density_kg_m3: f64,
    pub slices: u32,
}

/// A still disc (an order's `Tail::Disc`, at the stern), and any water the rules give it with its
/// skirt and the collars (master plan 3.22.5, 1.16 and 1.18; gen_rules.ron's header).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscRules {
    pub gap_m: f64,
    pub past_floor_m: f64,
    /// How deep the disc is, its two plates and the frame and halls between them.
    pub deep_m: f64,
    pub water_m: f64,
    /// Each disc's frame, tonnes a square metre of its face, in `frame_material`.
    pub frame_t_m2: f64,
    pub frame_material: String,
    pub skirt_m: f64,
    pub collar_m: f64,
    pub collar_past_floor_m: f64,
    /// What stands on its back, the side away from the rings.
    pub back: Vec<fittings::Fitting>,
}

impl DiscRules {
    /// The discs' water, tonnes a square metre, at the shield's density (`loads`).
    pub fn water_t_m2(&self, loads: &Loads) -> f64 {
        if loads.shield_water_m > 0.0 {
            self.water_m * loads.shield_t_m2 / loads.shield_water_m
        } else {
            0.0
        }
    }

    /// What the things on a disc `disc_r` in radius weigh, tonnes.
    pub fn back_t(&self, disc_r: f64) -> f64 {
        self.back.iter().filter(|f| f.shape(0.0, disc_r).is_some()).map(|f| f.each_t * f.count as f64).sum()
    }

    /// Err when the disc cannot be made.
    pub fn check(&self) -> Result<(), String> {
        if !(self.deep_m > 0.0) {
            return Err(format!("discs.deep_m: {} m", self.deep_m));
        }
        self.back.iter().try_for_each(fittings::Fitting::check)
    }
}

/// The locomotive's decks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocomotiveRules {
    pub deck_spacing_m: f64,
    pub usable: f64,
    pub coupler_gap_m: f64,
    /// The space program's row that is the craft's parking.
    pub parking_row: String,
}

/// Every number the generator's rules use: `data/ship/gen_rules.ron` (its header says where each
/// comes from).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenRules {
    pub gravity_m_s2: f64,
    pub grid: GridRules,
    pub shared_cells: Vec<SharedCell>,
    pub stack: StackRules,
    pub length_over_radius: f64,
    pub radius_step_m: f64,
    pub radius_max_m: f64,
    pub bearing_gap_m: f64,
    pub hubs: Vec<HubStep>,
    pub bearing_radius_m: f64,
    pub spine: SpineRules,
    pub mast: mast::MastRules,
    pub loads: Loads,
    pub hull_materials: Vec<HullMaterial>,
    pub structure: StructureRules,
    pub trams: TramRules,
    pub underside_ways: UndersideWays,
    pub power: PowerRules,
    pub air: AirRules,
    pub discs: DiscRules,
    pub locomotive: LocomotiveRules,
    /// The home design a cell among the drawn homes has with nothing built on it yet: a kept row's, or a shared one's whose kind
    /// names none (`SharedCell::design`). Without one nobody can walk there.
    #[serde(default)]
    pub bare_design: Option<String>,
    /// The rows without homes.
    pub kept_rows: Vec<KeptRow>,
    /// The rows that are grass for the herds, from the disc's end: data/ship/animal_sections.ron's, which `GenData::load`
    /// reads.
    #[serde(skip)]
    pub sections: Vec<GrassSection>,
    /// The ring's town centres, data/ship/shared_places.ron's, which `GenData::load` reads.
    #[serde(skip)]
    pub centres: TownCentres,
}

impl GenRules {
    /// Parse the rules' text; a roof steel the file does not list is refused.
    pub fn from_ron(text: &str) -> Result<GenRules, String> {
        let rules: GenRules = ron::from_str(text).map_err(|e| e.to_string())?;
        if rules.material(&rules.structure.roof_steel).is_none() {
            return Err(format!("structure.roof_steel \"{}\" is not one of hull_materials", rules.structure.roof_steel));
        }
        let spine = &rules.spine;
        if rules.material(&spine.material).is_none() {
            return Err(format!("spine.material \"{}\" is not one of hull_materials", spine.material));
        }
        if !(spine.wall_m > 0.0 && spine.radius_m > spine.wall_m) {
            return Err(format!("spine: a wall of {} m does not fit in a radius of {} m", spine.wall_m, spine.radius_m));
        }
        rules.mast.check()?;
        rules.discs.check()?;
        for row in &rules.kept_rows {
            if let Some(k) = row.keeps.iter().find(|k| !rules.shared_cells.iter().any(|c| c.id == **k)) {
                return Err(format!("kept row '{}' keeps '{k}', which the ring has no cells of", row.id));
            }
        }
        Ok(rules)
    }

    /// A hull material by id.
    pub fn material(&self, id: &str) -> Option<&HullMaterial> {
        self.hull_materials.iter().find(|m| m.id == id)
    }

    /// The spine of a train of rings this wide: one that ends in a disc has it, unless its rings
    /// are too narrow.
    pub fn spine_for(&self, order: &Order, radius_m: f64) -> Option<&SpineRules> {
        (order.tail == Tail::Disc && radius_m >= self.spine.from_radius_m).then_some(&self.spine)
    }

    /// How far out from the axis such a train's bearings run, round its spine if it has one.
    pub fn bearing_for(&self, order: &Order, radius_m: f64) -> f64 {
        self.spine_for(order, radius_m).map_or(0.0, |s| s.radius_m) + self.bearing_radius_m
    }

    /// The hub for a ring of this radius (the last step it reaches).
    pub fn hub_for(&self, radius_m: f64) -> HubStep {
        self.hubs
            .iter()
            .rev()
            .find(|h| radius_m >= h.from_radius_m)
            .or(self.hubs.first())
            .cloned()
            .unwrap_or(HubStep { from_radius_m: 0.0, across_m: 60.0, length_m: 40.0 })
    }
}

// ─────────────────────────────── Zone kinds ───────────────────────────────

/// One zone kind: its id, its name and what it covers by i18n key, and its colour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneKind {
    pub id: String,
    pub name_key: String,
    pub covers_key: String,
    pub color: (u8, u8, u8),
}

/// Every zone kind: `data/ship/zone_kinds.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneKinds {
    pub kinds: Vec<ZoneKind>,
}

impl ZoneKinds {
    /// Parse the zone kinds' text.
    pub fn from_ron(text: &str) -> Result<ZoneKinds, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// A kind by id.
    pub fn get(&self, id: &str) -> Option<&ZoneKind> {
        self.kinds.iter().find(|k| k.id == id)
    }
}

// ─────────────────────────────── The space program's bow ───────────────────────────────

/// How a bow row is counted (the space program's `per`: "ship" once, "unit" per so many people).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BowPer {
    Ship,
    Unit,
}

/// One bow row of the space program, as the locomotive counts it.
#[derive(Debug, Clone, PartialEq)]
pub struct BowRow {
    pub id: String,
    pub per: BowPer,
    pub unit_m2: f64,
    pub people_per_unit: f64,
    pub min_units: f64,
    pub spare_units: f64,
    /// The area is the room alone: the program's circulation and structure allowances are added.
    pub net: bool,
}

/// The space program's bow rows and its allowances.
#[derive(Debug, Clone, PartialEq)]
pub struct BowProgram {
    pub rows: Vec<BowRow>,
    pub indoor_circulation: f64,
    pub structure_allowance: f64,
}

#[derive(Deserialize)]
struct SpaceFile {
    defaults: SpaceDefaults,
    space: Vec<SpaceRow>,
}

#[derive(Deserialize)]
struct SpaceDefaults {
    indoor_circulation: f64,
    structure_allowance: f64,
}

#[derive(Deserialize)]
struct SpaceRow {
    id: String,
    zone: String,
    per: String,
    #[serde(default)]
    unit_m2: f64,
    #[serde(default)]
    people_per_unit: f64,
    #[serde(default)]
    min_units: f64,
    #[serde(default)]
    spare_units: f64,
    #[serde(default)]
    net: bool,
}

impl BowProgram {
    /// The bow rows of the space program's text (data/ship/space_program.toml, zone "bow"). A bow row
    /// counted any way but per ship or per unit is refused: the locomotive would not know how many
    /// to build.
    pub fn from_toml(text: &str) -> Result<BowProgram, String> {
        let file: SpaceFile = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut rows = Vec::new();
        for r in file.space.into_iter().filter(|r| r.zone == "bow") {
            let per = match r.per.as_str() {
                "ship" => BowPer::Ship,
                "unit" => BowPer::Unit,
                other => return Err(format!("bow row {} is counted per \"{other}\"; the locomotive counts per ship or per unit", r.id)),
            };
            rows.push(BowRow {
                id: r.id,
                per,
                unit_m2: r.unit_m2,
                people_per_unit: r.people_per_unit,
                min_units: r.min_units,
                spare_units: r.spare_units,
                net: r.net,
            });
        }
        Ok(BowProgram {
            rows,
            indoor_circulation: file.defaults.indoor_circulation,
            structure_allowance: file.defaults.structure_allowance,
        })
    }
}

// ─────────────────────────────── The plan ───────────────────────────────

/// A part's shape, in the ship's own frame: `x` metres along the spin axis from the fore end of
/// the whole ship (its head included), `r` metres out from the axis. Every shape is a rule about
/// the axis, so the 2-D side view cuts it along the axis and the 3D rungs revolve or repeat it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Shape {
    /// A solid of revolution from `x0` to `x1` along the axis and `r_in` to `r_out` from it: a
    /// shell, a disc, a solid hub (r_in 0).
    Ring { x0: f64, x1: f64, r_in: f64, r_out: f64 },
    /// `count` thin rings `width_m` wide, `pitch_m` apart along the axis from `x0` (the first's
    /// fore face): hoop ribs, round paths.
    RingsAlong { x0: f64, pitch_m: f64, count: u64, width_m: f64, r_in: f64, r_out: f64 },
    /// `count` bars spaced evenly round the axis, each running `x0` to `x1` along it and `r_in` to
    /// `r_out` out from it, `width_m` across: stringers, cross paths, tram lines, spokes, spoke lifts.
    BarsAround { x0: f64, x1: f64, r_in: f64, r_out: f64, count: u64, width_m: f64 },
    /// Bars under some of a ring's `of` cross paths, `paths` counted round from the lowest (0), each
    /// `x0` to `x1` along the axis: the underside's lanes, between the tram's lines.
    UnderPaths { x0: f64, x1: f64, r_in: f64, r_out: f64, width_m: f64, of: u64, paths: Vec<u64> },
    /// Posts `width_m` square from `r_in` to `r_out`, `count_around` evenly round the axis (the
    /// first `phase` radians round from the cut plane, the way the floor's cells are counted) and
    /// `count_along` along it, `pitch_m` apart, the first centred on `x0`: a band roof's columns.
    Posts { x0: f64, pitch_m: f64, count_along: u64, count_around: u64, phase: f64, width_m: f64, r_in: f64, r_out: f64 },
    /// The floor's cells on ring `ring`'s grid (`RingPlan::grid`), from the grass up to the house's
    /// top; the homes and the shared cells are told apart by `RingGrid::cell_kind`.
    Cells { ring: usize, r_in: f64, r_out: f64 },
    /// One column at every cell's core, on ring `ring`'s grid, from `r_in` to `r_out`: a home's
    /// lift, stair and trunk in one column (home-grid.md section 4).
    CellCores { ring: usize, r_in: f64, r_out: f64 },
    /// The underside of ring `ring`, from `r_in` to `r_out`, in bands along the axis
    /// (`RingGrid::underside_bands`): with `hangars`, a hangar `hangar_m` long under each pair of
    /// facing homes; without, the strips between them (master plan 1.12).
    Underside { ring: usize, hangar_m: f64, hangars: bool, r_in: f64, r_out: f64 },
    /// A band's roof from `x0` to `x1` along the axis: vaults springing from gutters at radius
    /// `spring_r` and each rising `rise_m` toward the axis at its middle, meeting where `layout`
    /// says (which also says which way they run).
    Vaults { x0: f64, x1: f64, spring_r: f64, rise_m: f64, layout: VaultLayout },
    /// The first ring's glass front wall (`Front::Glazed`): panes from `r_in` to `r_out` out from
    /// the axis all the way round, meeting the ring at `x` top and bottom and bowed `bow_m` toward
    /// the bow (-x) at their middle, a circular arch.
    FrontGlass { x: f64, r_in: f64, r_out: f64, bow_m: f64 },
    /// A cone's skin, `wall_m` thick, from `r0` out at `x0` to `r1` out at `x1`.
    Cone { x0: f64, x1: f64, r0: f64, r1: f64, wall_m: f64 },
    /// A flat plate `thick_m` thick leaning 45 degrees over the axis, its middle at `x` (mast.rs): seen
    /// along the axis a ring from `r_in` to `r_out`. Its face looks halfway between aft and `film`,
    /// radians round from straight down.
    Leaning { x: f64, r_in: f64, r_out: f64, thick_m: f64, film: f64 },
    /// `count` struts `width_m` square lying in such a plate, evenly round from `r_in` to `r_out` out.
    Struts { x: f64, r_in: f64, r_out: f64, count: u64, width_m: f64, thick_m: f64, film: f64 },
    /// `count` of one thing on the disc's back, whose plate is at `x` (or where they stand off it): their middles
    /// `out_m` from the axis, evenly round from `turned` of a step past straight down (fittings.rs).
    Fittings { x: f64, form: fittings::Form, count: u64, out_m: f64, turned: f64, beside_m: f64 },
    /// Part of a ball round `x` on the axis: from `from` to `to` radians round it from dead ahead.
    Ball { x: f64, radius_m: f64, from: f64, to: f64 },
    /// Round bars `width_m` across along the edges of a ball of triangles (`mast::ball_edges`), their
    /// middles `radius_m` from `x`, as far as `to` radians round from dead ahead.
    BallBars { x: f64, radius_m: f64, to: f64, cuts: u64, width_m: f64 },
    /// Its bars: `count` round bars `width_m` across, upright, one every `pitch_m` round at `r_out`
    /// (the grass) from straight down, each following the glass `gap_m` outside it.
    FrontBars { x: f64, r_in: f64, r_out: f64, bow_m: f64, pitch_m: f64, count: u64, width_m: f64, gap_m: f64 },
    /// A band roof's ribs or deep arches: `count` arches `width_m` across and `depth_m` deep,
    /// `pitch_m` apart from `first_m` (the first's near side), each arching over every vault of a
    /// roof laid out as `layout` (springing at `spring_r`, rising `rise_m`) on the axis side of
    /// the glass, `gap_m` off it: the panes hang under their ribs (master plan 3.21.3). Where the
    /// vaults run along the axis the arches stand along it, `first_m` and `pitch_m` in metres
    /// along; where they run round the ring the arches stand round it, in metres round at
    /// `spring_r` from straight down. `round`: a round bar `width_m` across (the ribs, in tension
    /// while the air is in), else a box (the deep arches).
    Arches { first_m: f64, pitch_m: f64, count: u64, width_m: f64, depth_m: f64, round: bool, gap_m: f64, spring_r: f64, rise_m: f64, layout: VaultLayout },
}

/// Where a band roof's vaults meet (its valleys), and so which way they run (`VaultsRun`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum VaultLayout {
    /// Running along the axis: `count` vaults evenly round, the first valley straight down (over
    /// the first cross path), each arch spanning round between two gutters.
    Along { count: u64 },
    /// Running round the ring: arches spanning along the axis from `x0` to `x1` (the edge walls'
    /// inner faces, where the end vaults spring from the walls' tops), meeting in `count` valleys
    /// between them, the first at `first_m` and the rest `pitch_m` apart.
    Round { x0: f64, x1: f64, first_m: f64, pitch_m: f64, count: u64 },
}

impl VaultLayout {
    /// Where vaults that run round the ring spring along the axis: both edge walls and every
    /// valley between, in order (None for vaults that run along it).
    pub fn springs_along(&self) -> Option<Vec<f64>> {
        match *self {
            VaultLayout::Along { .. } => None,
            VaultLayout::Round { x0, x1, first_m, pitch_m, count } => {
                let mut at = Vec::with_capacity(count as usize + 2);
                at.push(x0);
                at.extend((0..count).map(|k| first_m + k as f64 * pitch_m));
                at.push(x1);
                Some(at)
            }
        }
    }

    /// The widest vault's span, metres: round the ring at the gutters' radius `spring_r` where the
    /// vaults run along the axis; along it where they run round (an end vault, from its edge wall
    /// to the first valley, can be a little wider than the rest).
    pub fn widest_span_m(&self, spring_r: f64) -> f64 {
        match *self {
            VaultLayout::Along { count } => std::f64::consts::TAU * spring_r / count.max(1) as f64,
            VaultLayout::Round { .. } => self.springs_along().unwrap_or_default().windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max),
        }
    }

    /// How far in from its gutters the roof's glass stands at `theta` round (0 straight down) and
    /// `x` along the axis, for vaults springing at radius `spring_r` and rising `rise_m` at their
    /// middles, each a circular arch across its own span.
    pub fn height(&self, spring_r: f64, rise_m: f64, theta: f64, x: f64) -> f64 {
        match *self {
            VaultLayout::Along { count } => {
                let span = std::f64::consts::TAU * spring_r / count.max(1) as f64;
                let f = theta.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * count.max(1) as f64;
                arch_height((f - f.floor() - 0.5) * span, span, rise_m)
            }
            VaultLayout::Round { .. } => {
                let at = self.springs_along().unwrap_or_default();
                match at.windows(2).find(|w| x <= w[1]).or(at.windows(2).last()) {
                    Some(w) => arch_height(x - (w[0] + w[1]) / 2.0, w[1] - w[0], rise_m),
                    None => 0.0,
                }
            }
        }
    }
}

/// How far a circular arch `span_m` wide, rising `rise_m` at its middle, stands above its
/// springing line `w` metres from its middle (0 at and past its ends).
pub fn arch_height(w: f64, span_m: f64, rise_m: f64) -> f64 {
    let rho = sizing::vault_radius(span_m, rise_m);
    (((rho * rho - w * w).max(0.0)).sqrt() - (rho - rise_m)).max(0.0)
}

/// A role written in a data file, as a part holds it. Each name is kept once for as long as the program runs: there
/// are only as many as the files name.
fn role_named(name: &str) -> &'static str {
    static NAMES: std::sync::Mutex<std::collections::BTreeSet<&'static str>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = names.get(name) {
        return known;
    }
    let kept: &'static str = Box::leak(name.to_string().into_boxed_str());
    names.insert(kept);
    kept
}

/// One part of a plan: a stable id ("car0.ring1.hull"), its ROLE (what it is: `ship_gen.parts.<role>`
/// in en.json names it when picked), its zone kind, and its shape.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Part {
    pub id: String,
    pub role: &'static str,
    pub kind: String,
    pub shape: Shape,
}

/// One ring of a plan: its id, where it stands along the axis, its radius and its hull's, its spin and its grid.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RingPlan {
    pub id: String,
    pub x0: f64,
    pub x1: f64,
    pub radius_m: f64,
    pub hull_radius_m: f64,
    /// How fast it turns about the axis, radians a second: over 0 when the floor under you moves the way its columns are
    /// counted from Main Street (z growing, aboard), under 0 the other way. A pair turns opposite ways, the first ring over 0.
    pub spin_rad_s: f64,
    pub grid: RingGrid,
}

/// Why an order, or part of one, cannot be built as written. The words are the Maps page's, by key,
/// with these numbers filled in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Refusal {
    /// The order names a hull material the rules do not list.
    UnknownMaterial { id: String },
    /// The material cannot carry its own spinning weight at the hull's radius: its own stress
    /// reaches its working stress. It holds only itself up to `widest_m`.
    HullCannotHoldItself { material: String, own_mpa: f64, working_mpa: f64, widest_m: f64 },
    /// No radius up to the rules' widest holds the order's homes on the grid.
    NoRadiusHoldsHomes { homes: u64, max_radius_m: f64 },
    /// The order asks for more pairs of rows than a ring of this radius holds and still spins steadily; it is made with `fit`.
    TooManyRowPairs { asked: u64, fit: u64 },
    /// The craft are to berth in the end caps, but a band has none.
    NoEndCapsToBerthIn,
    /// The mast stands on the spine, and this ship has none: one needs a disc at the stern and rings
    /// at least `from_radius_m` in radius.
    MastNeedsASpine { from_radius_m: f64 },
    /// A band roof's round ribs are too thin for the air's pull: `mpa` in each, over the roof
    /// steel's `working_mpa`; they need to be `needs_m` across (`sizing::roof_rib_stress`).
    RoofRibsTooThin { diameter_m: f64, mpa: f64, working_mpa: f64, needs_m: f64 },
}

/// A PLAN: what `generate` makes of one order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ShipPlan {
    /// The order's id (its file name without `.ron`).
    pub order_id: String,
    pub name_key: String,
    pub shape: RingShape,
    pub rings: Vec<RingPlan>,
    pub parts: Vec<Part>,
    pub figures: Figures,
    /// Why some of the order cannot be built: shown on screen, never silently swapped.
    pub refusals: Vec<Refusal>,
}

impl ShipPlan {
    /// Which of the ship's rings a part belongs to (its id is the ring's, a dot and its own).
    pub fn ring_of(&self, part_id: &str) -> Option<usize> {
        self.rings.iter().position(|r| part_id.strip_prefix(r.id.as_str()).is_some_and(|rest| rest.starts_with('.')))
    }

    /// Every part's extent along the axis and out from it: (x0, x1, r_max).
    pub fn extent(&self) -> (f64, f64, f64) {
        let mut x0 = f64::MAX;
        let mut x1 = f64::MIN;
        let mut r = 0.0f64;
        for p in &self.parts {
            let (a, b, rr) = parts::shape_extent(&p.shape, &self.rings);
            x0 = x0.min(a);
            x1 = x1.max(b);
            r = r.max(rr);
        }
        if x0 > x1 {
            (0.0, 0.0, 0.0)
        } else {
            (x0, x1, r)
        }
    }
}

// ─────────────────────────────── Generating ───────────────────────────────

/// Make the plan of one order under the rules (`bow`: the space program's bow rows, for the
/// locomotive). Never fails: what cannot be built as written is a `Refusal` on the plan, and the
/// parts that can be are still there, so the lineup can show the ship with the reason beside it.
pub fn generate(order_id: &str, order: &Order, rules: &GenRules, bow: &BowProgram) -> ShipPlan {
    let mut refusals = Vec::new();
    let radius = match order.size {
        RingSize::Radius(r) | RingSize::RadiusAndRows { radius_m: r, .. } => r,
        RingSize::HomesPerRing(n) => match sizing::radius_for_homes(rules, n) {
            Some(r) => r,
            None => {
                refusals.push(Refusal::NoRadiusHoldsHomes { homes: n, max_radius_m: rules.radius_max_m });
                rules.radius_max_m
            }
        },
    };
    let fit = sizing::row_pairs_that_fit(rules, radius).max(1);
    if let Some(asked) = order.size.row_pairs().filter(|n| *n > fit) {
        refusals.push(Refusal::TooManyRowPairs { asked, fit });
    }
    let figures = sizing::figures(order, rules, bow, radius, &mut refusals);
    let (rings, parts) = parts::build(order, rules, &figures, radius);
    let mut plan = ShipPlan {
        order_id: order_id.to_string(),
        name_key: order.name_key.clone(),
        shape: order.shape,
        rings,
        parts,
        figures,
        refusals,
    };
    // The length and width, measured from the parts as laid out: the head's length counts in the
    // first and not the second (the design's table reports a size "without its head").
    let (x0, x1, r_max) = plan.extent();
    let first_car = plan
        .parts
        .iter()
        .filter(|p| !p.id.starts_with("head."))
        .map(|p| parts::shape_extent(&p.shape, &plan.rings).0)
        .fold(f64::MAX, f64::min);
    // The spine's weight, its tube and the plate that closes its fore end, from its parts too.
    if let Some(density) = rules.material(&rules.spine.material).map(|m| m.density_kg_m3) {
        plan.figures.mass.spine_t = plan
            .parts
            .iter()
            .filter(|p| p.id.starts_with("spine."))
            .map(|p| match p.shape {
                Shape::Ring { x0, x1, r_in, r_out } => std::f64::consts::PI * (r_out * r_out - r_in * r_in) * (x1 - x0) * density / 1e3,
                _ => 0.0,
            })
            .sum();
    }
    plan.figures.ship_length_m = x1 - x0;
    plan.figures.length_without_head_m = if first_car < f64::MAX { x1 - first_car } else { 0.0 };
    plan.figures.width_m = 2.0 * r_max;
    plan
}

// ─────────────────────────────── Loading ───────────────────────────────

/// Everything the generator reads, loaded once: the rules, the zone kinds, the space program's bow,
/// and every order (sorted by file name; the lineup sorts by size).
#[derive(Debug, Clone)]
pub struct GenData {
    pub rules: GenRules,
    pub kinds: ZoneKinds,
    pub bow: BowProgram,
    pub orders: Vec<(String, Order)>,
}

impl GenData {
    /// Load it all from `data_dir`. Err names the first file that would not load and why; an order
    /// file that does not parse is an error too (the lineup says so rather than hiding the size).
    pub fn load(data_dir: &Path) -> Result<GenData, String> {
        let read = |rel: &str| -> Result<String, String> {
            std::fs::read_to_string(data_dir.join(rel)).map_err(|e| format!("data/{rel}: {e}"))
        };
        let mut rules = GenRules::from_ron(&read(RULES_FILE)?).map_err(|e| format!("data/{RULES_FILE}: {e}"))?;
        rules.sections = GrassSection::from_ron(&read(SECTIONS_FILE)?, &rules.shared_cells).map_err(|e| format!("data/{SECTIONS_FILE}: {e}"))?;
        let places = crate::ring_plots::SHARED_PLACES_FILE;
        rules.centres = TownCentres::from_ron(&read(places)?).map_err(|e| format!("data/{places}: {e}"))?;
        let kinds = ZoneKinds::from_ron(&read(ZONE_KINDS_FILE)?).map_err(|e| format!("data/{ZONE_KINDS_FILE}: {e}"))?;
        let bow = BowProgram::from_toml(&read(SPACE_PROGRAM_FILE)?).map_err(|e| format!("data/{SPACE_PROGRAM_FILE}: {e}"))?;
        let orders = load_orders(data_dir)?;
        Ok(GenData { rules, kinds, bow, orders })
    }

    /// Every order's plan, smallest ship first (by homes, then by id).
    pub fn plans(&self) -> Vec<ShipPlan> {
        let mut plans: Vec<ShipPlan> = self
            .orders
            .iter()
            .map(|(id, o)| generate(id, o, &self.rules, &self.bow))
            .collect();
        plans.sort_by(|a, b| a.figures.homes.cmp(&b.figures.homes).then_with(|| a.order_id.cmp(&b.order_id)));
        plans
    }
}

/// The path of one order's file.
pub fn order_path(data_dir: &Path, id: &str) -> std::path::PathBuf {
    data_dir.join(ORDERS_DIR).join(format!("{id}.ron"))
}

/// Every order under data/ship/orders/, by id, sorted by id. An order id is its file name without
/// `.ron`: letters, digits, - and _.
pub fn load_orders(data_dir: &Path) -> Result<Vec<(String, Order)>, String> {
    let dir = data_dir.join(ORDERS_DIR);
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("data/{ORDERS_DIR}: {e}"))?;
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("ron") {
            continue;
        }
        let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(format!("data/{ORDERS_DIR}/{id}.ron: an order's file name is letters, digits, - and _"));
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("data/{ORDERS_DIR}/{id}.ron: {e}"))?;
        let order = Order::from_ron(&text).map_err(|e| format!("data/{ORDERS_DIR}/{id}.ron: {e}"))?;
        out.push((id, order));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}
