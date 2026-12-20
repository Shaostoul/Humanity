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
//! - `tests.rs`: the master plan's numbers, pinned.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub mod sizing;
mod parts;
pub mod shell;
#[cfg(test)]
mod tests;

pub use parts::PATH_DEPTH_M;
pub use sizing::{Figures, HullFigure, LocomotiveFigure, MassFigures, PowerFigures, RingGrid};

/// The orders' folder, under data/.
pub const ORDERS_DIR: &str = "ship/orders";
/// The rules' file, under data/.
pub const RULES_FILE: &str = "ship/gen_rules.ron";
/// The zone kinds' file, under data/.
pub const ZONE_KINDS_FILE: &str = "ship/zone_kinds.ron";
/// The space program, under data/: the locomotive's bow rows.
pub const SPACE_PROGRAM_FILE: &str = "ship/space_program.toml";

// ─────────────────────────────── The order ───────────────────────────────

/// How big a ring is: a radius, or the homes it must hold (the smallest radius, in the rules'
/// steps, whose grid holds them).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RingSize {
    Radius(f64),
    HomesPerRing(u64),
}

/// The roof of a band: vaults side by side round the ring, each spanning `blocks_per_vault` blocks
/// so that its valleys stand over the cross paths, its gutters `spring_m` above the grass on
/// columns, each vault rising `rise_m` more (master plan 3.21.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vaults {
    pub blocks_per_vault: u32,
    pub rise_m: f64,
    pub spring_m: f64,
}

/// What a band's roof is made of (written `Vaults(blocks_per_vault: 1, rise_m: 36.0, spring_m: 30.0)`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Roof {
    Vaults { blocks_per_vault: u32, rise_m: f64, spring_m: f64 },
}

/// The shape of a ring (the design's section 3).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RingShape {
    /// Flat end caps held like a wheel; the air reaches the axis.
    Drum,
    /// A ribbed glass roof close to the floor; the ring's ends open (master plan 3.21).
    Band { roof: Roof },
}

impl RingShape {
    /// The band's vaults, or None for a drum.
    pub fn vaults(&self) -> Option<Vaults> {
        match self {
            RingShape::Drum => None,
            RingShape::Band { roof: Roof::Vaults { blocks_per_vault, rise_m, spring_m } } => {
                Some(Vaults { blocks_per_vault: *blocks_per_vault, rise_m: *rise_m, spring_m: *spring_m })
            }
        }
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
}

/// What ends the train at its stern. One disc a train (master plan 1.18 and question 37, the
/// operator, 2026-12-20: "Also, let's only have one disc. That way one side of the ship is always
/// open with a place to see stars or the planet."): the bow stays open, the head `None`.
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
/// `Band(roof: Vaults(blocks_per_vault: 1, rise_m: 36.0, spring_m: 30.0))`.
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
    /// The home design a cell of this kind is drawn with where it stands beside the drawn homes
    /// (data/homes/shipped/<design>.ron, built into the exe so every computer and the relay make the
    /// same plots): a plot of the design's kind, which no start offers, so nobody claims it
    /// (crates/humanity-ship/src/ring_plots.rs). None leaves its cells the deck's soil.
    #[serde(default)]
    pub design: Option<String>,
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
    pub roof_rib_every_m: f64,
    pub roof_rib_width_m: f64,
    pub roof_rib_depth_m: f64,
    pub roof_panes_m: f64,
    pub gutter_width_m: f64,
    pub gutter_depth_m: f64,
    pub roof_column_every_m: f64,
    pub roof_column_width_m: f64,
    pub roof_t_m2_of_floor: f64,
}

/// Rail along the big rings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RailRules {
    pub from_radius_m: f64,
    pub every_m: f64,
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
    pub water_m: f64,
    /// Each disc's frame, tonnes a square metre of its face, in `frame_material`.
    pub frame_t_m2: f64,
    pub frame_material: String,
    pub skirt_m: f64,
    pub collar_m: f64,
    pub collar_past_floor_m: f64,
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

    /// Each disc's frame plate: as thick as `frame_t_m2` of `frame` (0 when the material is not in
    /// the rules' list).
    pub fn frame_m(&self, frame: Option<&HullMaterial>) -> f64 {
        match frame {
            Some(m) if m.density_kg_m3 > 0.0 => self.frame_t_m2.max(0.0) * 1e3 / m.density_kg_m3,
            _ => 0.0,
        }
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
    pub loads: Loads,
    pub hull_materials: Vec<HullMaterial>,
    pub structure: StructureRules,
    pub rail: RailRules,
    pub underside_lane_m: f64,
    pub power: PowerRules,
    pub air: AirRules,
    pub discs: DiscRules,
    pub locomotive: LocomotiveRules,
}

impl GenRules {
    /// Parse the rules' text.
    pub fn from_ron(text: &str) -> Result<GenRules, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// A hull material by id.
    pub fn material(&self, id: &str) -> Option<&HullMaterial> {
        self.hull_materials.iter().find(|m| m.id == id)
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
    /// `r_out` out from it, `width_m` across: stringers, cross paths, rail, spokes, spoke lifts.
    BarsAround { x0: f64, x1: f64, r_in: f64, r_out: f64, count: u64, width_m: f64 },
    /// Posts `width_m` square from `r_in` to `r_out`, `count_around` evenly round the axis (the
    /// first on the cut plane) and `count_along` along it, `pitch_m` apart, the first centred on
    /// `x0`: a band roof's columns.
    Posts { x0: f64, pitch_m: f64, count_along: u64, count_around: u64, width_m: f64, r_in: f64, r_out: f64 },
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
    /// A band's roof: `count` vaults round the axis, from `x0` to `x1`, each springing from gutters
    /// at radius `spring_r` and rising `rise_m` toward the axis across its `span_m` (the arc between
    /// gutters, measured at the floor).
    Vaults { x0: f64, x1: f64, spring_r: f64, rise_m: f64, span_m: f64, count: u64 },
    /// A band roof's ribs: `count` arches `width_m` along the axis and `depth_m` deep, `pitch_m`
    /// apart from `x0` (the first's fore face), each over every one of the roof's `vaults` vaults
    /// (springing at `spring_r`, rising `rise_m`) on the axis side of the glass, `gap_m` off it: the
    /// panes hang under their ribs (master plan 3.21.3).
    Arches { x0: f64, pitch_m: f64, count: u64, width_m: f64, depth_m: f64, gap_m: f64, spring_r: f64, rise_m: f64, vaults: u64 },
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

/// One ring of a plan: its id, where it stands along the axis, its radius and its hull's, which way
/// it spins (+1 or -1: a pair spins opposite ways), and its grid.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RingPlan {
    pub id: String,
    pub x0: f64,
    pub x1: f64,
    pub radius_m: f64,
    pub hull_radius_m: f64,
    pub spin: i8,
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
    /// The craft are to berth in the end caps, but a band has none.
    NoEndCapsToBerthIn,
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
        RingSize::Radius(r) => r,
        RingSize::HomesPerRing(n) => match sizing::radius_for_homes(rules, n) {
            Some(r) => r,
            None => {
                refusals.push(Refusal::NoRadiusHoldsHomes { homes: n, max_radius_m: rules.radius_max_m });
                rules.radius_max_m
            }
        },
    };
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
        let rules = GenRules::from_ron(&read(RULES_FILE)?).map_err(|e| format!("data/{RULES_FILE}: {e}"))?;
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
