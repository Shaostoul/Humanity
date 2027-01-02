//! Every `data/` file the GUI reads, and the shapes it reads them into.
//!
//! One job, one input, one failure mode: each function here takes the resolved
//! data directory, parses one file, and returns an empty or default value if
//! anything goes wrong, because a missing data file must never stop the app
//! booting. The structs interleaved with them are the outputs of those parses
//! and nothing else, which is why they travel with the loaders rather than with
//! the rest of the GUI's value types.
//!
//! This is also where the infinite-of-x rule is actually enforced: a tower
//! config, a grow medium, a library section, a way to send a tip and a market
//! category are all rows in a file rather than arms of a match, and adding one
//! is an edit to `data/`, not to Rust. Several of these files are read by the
//! WEB client too (the external catalog, the library manifest, the websites
//! database), which is what keeps the two clients from drifting into different
//! products; `tests/page_parity_lint.rs` checks exactly that and now looks in
//! this file for the native half.
//!
//! Extracted VERBATIM from `src/gui/mod.rs` (file-size ratchet), which stood at
//! 7,915 lines against a 7,050 budget. First of two clusters out in that pass.
//! Nothing here changed shape at all: no signature, no visibility, not one
//! attribute. The module is declared UNGATED because its contents are mixed:
//! about half carry `#[cfg(feature = "native")]` and half do not, and each item
//! keeps exactly the attributes it had, so both feature sets see what they saw.
//!
//! WHAT STAYED BEHIND, and why: `default_water_clarity`, `default_precip_density`
//! and `default_fog_density` sat in the middle of this run as serde `default = "..."`
//! targets for `SettingsState`, so they stayed beside it. Only `SettingsState::default()`
//! calls them now, and on 2026-12-08 they moved with it into `gui/settings_state.rs`.
//!
//! Takes `use super::*` the way the chat page's children do, so the GUI value
//! types these loaders fill in (`CatalogEntry`, `GuiRecipe`, the
//! studio types) arrive without a single one of them being widened.

use super::*;
use humanity_systems::inventory::placed::PlacedItem;

/// Load the external catalog from `data/external/catalog.json`: free software
/// (`kind == "software"`) and real-world help services (`kind == "service"`), in
/// one flat list tagged with its category and kind. The web Tools page reads the
/// same file, which is what keeps the two clients in step.
/// `data_dir` is the root data directory (e.g. from AssetManager). The copy built into the exe
/// when the file is absent or this version cannot read it.
#[cfg(feature = "native")]
pub fn load_external_catalog(data_dir: &std::path::Path) -> Vec<CatalogEntry> {
    // The shape (categories, each with its id, kind and file types, holding entries) is read in
    // software/catalog.rs, with each entry's detection, Steam and winget fields.
    let parse = |text: &str| crate::software::catalog::parse(text).map_err(|e| e.to_string());
    humanity_core::embedded_data::load_text_or_embedded(data_dir, "external/catalog.json", parse).unwrap_or_default()
}

// ─── Infinite-of-X data loaders (v0.123.0) ─────────────────────────────────
//
// One small JSON file per page taxonomy. All loaders share the same shape:
// graceful fallback to an empty Vec on missing/malformed input so the GUI still
// boots — pages render an empty filter row instead of crashing. The empty-vec
// path is also what the page sees during the brief window before lib.rs wires
// the loaders into GuiState at startup.

// v0.415.0: ResourceEntry / ResourceCategory / load_resource_categories removed
// with the Resources page (retired into the Library). v0.1063: those external
// links left the Library too and now live in data/external/catalog.json,
// rendered by the Tools page.

/// A streaming-studio scene preset.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct StudioScenePreset {
    pub name: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub source_visibility: Vec<bool>,
}

/// A streaming-studio source preset. Kinds: `camera|screen|microphone|chat_overlay|image|text|timer`.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct StudioSourcePreset {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub device: u32,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub visible: bool,
    #[serde(default)]
    pub position: (f32, f32),
    #[serde(default)]
    pub size: (f32, f32),
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub z_order: u32,
}
#[cfg(feature = "native")]
fn one() -> f32 { 1.0 }

/// Convert a deserialised preset into the runtime [`StudioSource`].
/// Unknown `kind` values fall back to `Camera(0)` — the most benign default.
#[cfg(feature = "native")]
pub fn studio_source_from_preset(p: &StudioSourcePreset) -> StudioSource {
    let source_type = match p.kind.as_str() {
        "camera" => StudioSourceType::Camera(p.device),
        "screen" => StudioSourceType::Screen(p.device),
        "microphone" => StudioSourceType::Microphone(p.device),
        "chat_overlay" => StudioSourceType::ChatOverlay,
        "image" => StudioSourceType::Image(p.text.clone()),
        "text" => StudioSourceType::Text(p.text.clone()),
        "timer" => StudioSourceType::Timer,
        _ => StudioSourceType::Camera(p.device),
    };
    StudioSource {
        name: p.name.clone(),
        source_type,
        visible: p.visible,
        position: p.position,
        size: p.size,
        opacity: p.opacity,
        z_order: p.z_order,
    }
}

/// Convert a deserialised preset into the runtime [`StudioScene`].
#[cfg(feature = "native")]
pub fn studio_scene_from_preset(p: &StudioScenePreset) -> StudioScene {
    StudioScene {
        name: p.name.clone(),
        is_default: p.is_default,
        source_visibility: p.source_visibility.clone(),
    }
}

/// Read a JSON file under `data/` and deserialise into `T`. Logs and returns
/// `None` when nothing loads so callers can fall back gracefully. Disk-first,
/// embedded fallback (v0.744) — zero-file installs keep their data-driven UI,
/// and a data folder copy this version cannot read gives the embedded one
/// (BUG-163).
#[cfg(feature = "native")]
fn read_data_json<T: serde::de::DeserializeOwned>(
    data_dir: &std::path::Path,
    relative: &str,
) -> Option<T> {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, relative, humanity_core::data_parse::parse_json::<T>)
        .map_err(|e| log::warn!("{e}"))
        .ok()
}

/// Load equipment slot definitions from `data/inventory/equipment_slots.json`.
#[cfg(feature = "native")]
pub fn load_equipment_slots(data_dir: &std::path::Path) -> Vec<(String, String)> {
    #[derive(serde::Deserialize)]
    struct Slot { id: String, label: String }
    #[derive(serde::Deserialize)]
    struct File { slots: Vec<Slot> }
    read_data_json::<File>(data_dir, "inventory/equipment_slots.json")
        .map(|f| f.slots.into_iter().map(|s| (s.id, s.label)).collect())
        .unwrap_or_default()
}

/// A node in the uniform entity/place/container model — the operator's "mark
/// Earth as my container" idea, generalised: ONE recursive shape spans the whole
/// scale. Top-level entries are ENTITIES (you, your home, a vehicle); each is a
/// container holding rooms / sub-containers / items, any depth. A planet, a
/// building, a backpack, and a toothbrush are all just a `Place` with children —
/// the same nesting top to bottom.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct Place {
    /// Stable id (optional — items can omit it). Used by future in-app editing
    /// and `location` references.
    #[serde(default)]
    pub id: String,
    pub label: String,
    /// person | vehicle | building | property | floor | room | container |
    /// backpack | pack | duffel | bag | pouch | planet | region | locale | item
    /// | … — free-form so the DATA leads, not code (drives the node colour too).
    #[serde(default)]
    pub kind: String,
    /// Soft location reference (a label or another node's id) — e.g. a vehicle
    /// "@ Home". Shown as detail, NOT a hard tree edge, so an entity can sit at
    /// the top level yet still say where it is without deep nesting.
    #[serde(default)]
    pub location: Option<String>,
    /// This stands where the person lives: its header names the place they chose on How-to or Laws
    /// (`prefs.settings.place`), and no place at all until they choose one. The starting data once
    /// gave every new player's home a real town and a map point (BUG-870).
    #[serde(default)]
    pub where_you_live: bool,
    /// Leaf items held DIRECTLY in this container, by item id (resolved against
    /// items.csv for the name/details). The nested-container inventory renders these
    /// as tiles; sub-containers go in `children`. A pocket might hold `["pen_0"]`
    /// plus a `keychain` child container. Empty for pure location/spine nodes (the
    /// live backpack injects its items at the node marked `kind: "backpack"`).
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub children: Vec<Place>,
    /// For a `kind: "item"` leaf: the items.csv id it is (so it has a real
    /// volume and can go into the backpack), with `label` as its display
    /// name. Absent = the label is the key (a free-text item). 2026-09-26.
    #[serde(default)]
    pub item: Option<String>,
    /// For a `kind: "item"` leaf: how many (default 1).
    #[serde(default)]
    pub qty: Option<u32>,
    /// A top-level place addressed by its `id` instead of its position in
    /// the list (2026-09-27): a built chest, whose position shifts as other
    /// things are built. See `place_path`.
    #[serde(default)]
    pub keyed: bool,
}

/// Load the seeded entities from `data/places/seed.json` — top-level entries
/// (You, your home, a vehicle, …), each a container with its own contents and an
/// optional `location`. Empty vec if absent (callers fall back to a flat view).
pub fn load_places(data_dir: &std::path::Path) -> Vec<Place> {
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(default)]
        entities: Vec<Place>,
    }
    read_data_json::<File>(data_dir, "places/seed.json")
        .map(|f| f.entities)
        .unwrap_or_default()
}

/// Flatten the places spine into the organize-layer item pool: every leaf `kind:"item"`
/// child and id-based `items` entry becomes a [`PlacedItem`] tagged with its container's
/// PATH (the same scheme the inventory renderer walks). The live backpack is excluded.
pub fn flatten_placed_items(places: &[Place]) -> Vec<PlacedItem> {
    fn walk(place: &Place, path: &str, out: &mut Vec<PlacedItem>) {
        for (j, child) in place.children.iter().enumerate() {
            if child.kind == "item" {
                out.push(PlacedItem {
                    key: child.item.clone().unwrap_or_else(|| child.label.clone()),
                    name: child.label.clone(),
                    qty: child.qty.unwrap_or(1).max(1),
                    container: path.to_string(),
                    ..Default::default()
                });
            } else {
                walk(child, &format!("{path}/{j}"), out);
            }
        }
        for id in &place.items {
            out.push(PlacedItem { key: id.clone(), name: id.clone(), qty: 1, container: path.to_string(), ..Default::default() });
        }
    }
    let mut out = Vec::new();
    for (i, p) in places.iter().enumerate() {
        walk(p, &super::place_path(i, p), &mut out);
    }
    out
}

/// Collect (path, label) for every CONTAINER in the places spine (not leaf items, and
/// not the live-only backpack), for the "Move to..." transfer menu. Path matches the
/// inventory renderer's scheme.
pub fn collect_containers(places: &[Place]) -> Vec<(String, String)> {
    fn walk(place: &Place, path: &str, out: &mut Vec<(String, String)>) {
        if place.kind != "backpack" {
            out.push((path.to_string(), place.label.clone()));
        }
        for (j, child) in place.children.iter().enumerate() {
            if child.kind != "item" {
                walk(child, &format!("{path}/{j}"), out);
            }
        }
    }
    let mut out = Vec::new();
    for (i, p) in places.iter().enumerate() {
        walk(p, &super::place_path(i, p), &mut out);
    }
    out
}

// ── Homestead Design (the "homes" feature, offline-first; v0.379) ──
// The Fibonacci homestead blueprint (data/blueprints/fibonacci_homestead.ron),
// surfaced read-only as a browsable Design: rooms carry their materials (the bill
// of materials / parts list), power, and water needs, so the Home page can total
// the demand + parts and show how self-sufficient the build is. More designs can
// drop in as data later. See pages/homes.rs + docs/design/homes-as-profiles.md.

/// A whole homestead blueprint (one "Design").
#[derive(Debug, Clone, serde::Deserialize)]
pub struct HomesteadDesign {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub rooms: Vec<DesignRoom>,
    #[serde(default)]
    pub tiers: Vec<DesignTier>,
    #[serde(default)]
    pub build_order: Vec<String>,
    #[serde(default)]
    pub scaling_notes: String,
}

/// One room in a homestead Design, with its build requirements.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DesignRoom {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: Size3,
    #[serde(default)]
    pub fibonacci_index: u32,
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub requirements: RoomRequirements,
    #[serde(default)]
    pub environment_notes: String,
}

/// Room dimensions in metres.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Size3 {
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub z: f32,
}

/// What a room needs to build + run: a bill of materials, plus power + water draw.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct RoomRequirements {
    /// (item_id, quantity) pairs — the proto bill-of-materials.
    #[serde(default)]
    pub materials: Vec<(String, u32)>,
    #[serde(default)]
    pub power_watts: u32,
    #[serde(default)]
    pub water_liters_per_day: u32,
}

/// A construction tier (core / residential / industrial / exterior).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DesignTier {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub wall_thickness_cm: u32,
    #[serde(default)]
    pub radiation_shielding: bool,
}

/// Load the Fibonacci homestead blueprint, the built-in copy when the data
/// folder's is missing or this version cannot read it (BUG-163). None only when
/// neither loads (the Home page then shows an empty state).
pub fn load_homestead_design(data_dir: &std::path::Path) -> Option<HomesteadDesign> {
    let rel = "blueprints/fibonacci_homestead.ron";
    humanity_core::embedded_data::load_data_or_embedded(data_dir, rel, humanity_core::data_parse::parse_ron::<HomesteadDesign>)
        .map_err(|e| log::warn!("{e}"))
        .ok()
}

// ── Aeroponic tower configs (the homestead food loop; v0.382) ──
// Two curated 50-slot vertical aeroponic towers (nutrition + apothecary), loaded
// from data/towers/aeroponic_configs.ron. Each planting references an existing
// plant id in plants.csv. Browsed on the Home page; the 3D placeholder + planting
// integration come later. See docs/design/self-sufficiency.md.

/// One aeroponic tower configuration (a curated 50-slot plant set).
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TowerConfig {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// Make / model / version, shown in the tower's title row (operator 2026-06-08:
    /// "aeroponic tower make model version"). Data-driven so the community can brand
    /// their own designs; empty strings just hide that part of the title.
    #[serde(default)]
    pub make: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub purpose: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub covers: Vec<String>,
    #[serde(default)]
    pub gaps: Vec<String>,
    #[serde(default)]
    pub gaps_note: String,
    #[serde(default)]
    pub disclaimer: String,
    #[serde(default)]
    pub slots: u32,
    /// 3D geometry for the placeholder (and the eventual real design; operator
    /// 2026-06-07: design + plant amount should be dynamic + scale infinitely). The
    /// column DIAMETER + HEIGHT in metres, and how many times the plant HELIX wraps
    /// the column: low helix_turns = coarse / spread out, high = fine / dense, like
    /// thread pitch on a bolt. A wide diameter + fine helix packs more plants.
    #[serde(default = "default_diameter_m")]
    pub diameter_m: f32,
    #[serde(default = "default_height_m")]
    pub height_m: f32,
    #[serde(default = "default_helix_turns")]
    pub helix_turns: f32,
    /// How wide a net cup is, metres, and how much the reservoir at the foot holds, litres: the
    /// column is drawn from them (engine/grow_tower.rs, 2026-12-22).
    #[serde(default = "default_cup_m")]
    pub cup_m: f32,
    #[serde(default = "default_reservoir_l")]
    pub reservoir_l: f32,
    #[serde(default)]
    pub plantings: Vec<TowerPlanting>,
    /// Real-world parts to BUILD this tower (the game->real bridge / north star:
    /// every in-game system maps to a real buildable thing). Optional starting
    /// bill of materials; refine the parts, quantities, and sources for your build.
    #[serde(default)]
    pub parts: Vec<TowerPart>,
}

fn default_diameter_m() -> f32 {
    0.4
}
fn default_height_m() -> f32 {
    2.0
}
fn default_helix_turns() -> f32 {
    4.0
}
fn default_cup_m() -> f32 {
    0.076
}
fn default_reservoir_l() -> f32 {
    60.0
}

/// One plant assigned to N slots of a tower, with its role + a nutrition/medicinal note.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TowerPlanting {
    #[serde(default)]
    pub plant: String,
    #[serde(default)]
    pub slots: u32,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub note: String,
}

/// One real-world component needed to BUILD a tower (the game->real bridge).
/// `source` is how you would obtain it: "buy" / "3d_print" / "diy" / "trade" /
/// "scavenge". A starting list; refine for your build.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TowerPart {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub qty: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub note: String,
}

/// A garden grow AREA kind + how many the homestead has, its per-unit food output,
/// and footprint. Loaded from the garden room of `data/machines/home.ron` and shown
/// in the Inventory Garden overview + per-medium edit modal.
#[derive(Debug, Clone, Default)]
pub struct GardenArea {
    pub label: String,
    pub machine_id: String,
    pub count: u32,
    /// The food line: the computed figure (`systems::grow_machines`), or the
    /// typed estimate of a machine the model cannot compute.
    pub food: String,
    /// Footprint (w, h, d) in meters from the machine catalog.
    pub size: (f32, f32, f32),
}

/// Count every growing machine in `data/machines/home.ron` (a machine a grow medium
/// matches, the same test the engine publishes plots by), grouped by type, with its
/// catalog label / food line / footprint. The food line is the one every card shows
/// (`MachineHome::stats_for`). Resolved via `data_dir` so it works regardless of the
/// process CWD. Empty if the file is absent. `machines_path` is the household's machine file
/// (`persistence::live_save::active_home_machines_path`, which the caller resolves: the live save is the
/// engine's, since the crate split's rung 0).
pub fn load_garden_areas(machines_path: &std::path::Path, data_dir: &std::path::Path) -> Vec<GardenArea> {
    let path = machines_path;
    let Some(home) = humanity_systems::grow_machines::load_home(path) else {
        return Vec::new();
    };
    garden_areas_of(&home, data_dir)
}

/// `load_garden_areas` for a layout already in hand: the character's own home, applied after
/// their save at startup (engine/own_home.rs `adopt_saved_home`, 2026-10-04).
pub fn garden_areas_of(home: &humanity_ship::machines::MachineHome, data_dir: &std::path::Path) -> Vec<GardenArea> {
    let media = humanity_systems::grow_machines::load_grow_media(data_dir);
    let is_grow = |machine: &str| home.catalog.contains_key(machine) && media.iter().any(|m| m.matches(machine));
    // v0.538: count EVERY grow machine, not just those in a literal "garden" room. The HomeStructure
    // home's rooms are flood-fill ids (home/room_1/...) that never equal "garden", so the old
    // room-name filter silently emptied the garden inventory. The is_grow catalog predicate is the
    // real signal; room membership is not.
    let mut counts: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for inst in &home.instances {
        if is_grow(&inst.machine) {
            *counts.entry(inst.machine.clone()).or_insert(0) += 1;
        }
    }
    for arr in &home.arrays {
        if is_grow(&arr.machine) {
            *counts.entry(arr.machine.clone()).or_insert(0) += arr.rows * arr.cols;
        }
    }
    let mut out: Vec<GardenArea> = counts
        .into_iter()
        .map(|(machine, count)| {
            let def = home.catalog.get(&machine);
            let label = def.map(|d| d.label.clone()).unwrap_or_else(|| machine.clone());
            let food = home.stats_for(&machine).into_iter().find(|s| s.kind == "food").map(|s| s.value).unwrap_or_default();
            let size = def.map(|d| d.size).unwrap_or((0.0, 0.0, 0.0));
            GardenArea { label, machine_id: machine, count, food, size }
        })
        .collect();
    // Most-numerous first, then by name, so the overview reads stably frame to frame.
    out.sort_by(|a, b| b.count.cmp(&a.count).then(a.label.cmp(&b.label)));
    out
}

// The grow-media registry (data/garden/grow_media.ron): its types and loader live with the food
// model in `humanity_systems::grow_machines`, which needs them under every feature set, and are
// named there (the GUI's re-export of them went with the crate split's rung 2: one name per thing).

/// Load the aeroponic tower configs (data/towers/aeroponic_configs.ron). Empty on
/// absence/parse error.
pub fn load_tower_configs(data_dir: &std::path::Path) -> Vec<TowerConfig> {
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(default)]
        towers: Vec<TowerConfig>,
    }
    // The built-in copy when the data folder's is missing or this version
    // cannot read it (BUG-163).
    match humanity_core::embedded_data::load_data_or_embedded(data_dir, "towers/aeroponic_configs.ron", humanity_core::data_parse::parse_ron::<File>) {
        Ok(f) => f.towers,
        Err(e) => {
            log::warn!("{e}");
            Vec::new()
        }
    }
}

/// Whether the plants in one tower can share a single reservoir + air — the
/// operator's "make sure they grow together". Aeroponics shares one nutrient
/// reservoir and one air volume (NOT soil), so soil companion/adverse rules
/// relax and the real constraint becomes a COMMON temperature / humidity
/// window every plant tolerates. Each of those axes is the intersection of
/// the per-plant windows (from plants.csv): `Some((lo, hi))` means all plants
/// overlap and can share it; `None` means no shared window (a conflict), and
/// `conflicts` names the binding extremes to reconsider.
///
/// pH is NOT intersected (2026-09-27). The plants.csv pH windows are SOIL
/// ranges, and a tower's solution is tested and dosed to one setpoint where
/// its dissolved nutrients stay available, the rule the farming model already
/// follows (`data/garden/soil_ph.ron`, the aeroponic medium's `held_ph`;
/// `farming::soil_ph`). Intersecting soil windows flagged towers the garden
/// grows without complaint (a blueberry's 4.5 to 5.5 against an asparagus's
/// 6.5 to 7.5), so the check now shows the pH the solution is held at.
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
pub struct TowerCompat {
    /// Distinct species considered (those found in the plant registry).
    pub species: usize,
    /// The pH the tower's nutrient solution is held at (the grow medium's
    /// `held_ph` in soil_ph.ron), or `None` when the data names none.
    pub held_ph: Option<f32>,
    /// Shared °C temperature window and 0..1 humidity window. `None` on an
    /// axis = the plants have no common window there.
    pub temp: Option<(f32, f32)>,
    pub humidity: Option<(f32, f32)>,
    /// One note per conflicting axis, naming the two binding plants, e.g.
    /// "Temp: Rosemary (warm) vs Lettuce (cool) have no overlap".
    pub conflicts: Vec<String>,
    /// Total daily water draw across EVERY slot (L/day) — feeds the homestead's
    /// self-sufficiency water loop. 0 if no plant water data.
    pub water_per_day_total: f32,
    /// Harvest window: soonest and latest species maturity in days (0 if unknown).
    pub first_harvest_days: f32,
    pub full_harvest_days: f32,
}

/// Intersect one window axis across a tower's plants. Degenerate windows
/// (`hi <= lo`, i.e. an unset 0..0 column) are skipped so missing data can't
/// fake a conflict. Returns the shared window if all valid windows overlap,
/// else `None` plus a note naming the warmest-floor and coolest-ceiling plants.
#[cfg(feature = "native")]
fn intersect_axis(windows: &[(String, (f32, f32))], label: &str) -> (Option<(f32, f32)>, Option<String>) {
    use humanity_core::i18n::tf;
    let valid: Vec<&(String, (f32, f32))> =
        windows.iter().filter(|(_, (lo, hi))| hi > lo).collect();
    if valid.is_empty() {
        return (None, None);
    }
    let lo = valid.iter().map(|(_, (l, _))| *l).fold(f32::MIN, f32::max);
    let hi = valid.iter().map(|(_, (_, h))| *h).fold(f32::MAX, f32::min);
    if lo <= hi {
        return (Some((lo, hi)), None);
    }
    // Conflict: the plant with the highest floor vs the one with the lowest ceiling.
    let warm = valid
        .iter()
        .max_by(|a, b| a.1 .0.partial_cmp(&b.1 .0).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap();
    let cool = valid
        .iter()
        .min_by(|a, b| a.1 .1.partial_cmp(&b.1 .1).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap();
    (
        None,
        Some(tf("common.label_value", &[("label", &label), ("value", &tf("home.tower_no_overlap", &[("warm", &warm.0), ("cool", &cool.0)]))])),
    )
}

/// Compute a tower's shared-reservoir compatibility from the plant registry.
/// Plants not found in the registry are skipped (so a partial registry still
/// gives a useful answer for the plants it knows). `held_ph` is the pH the
/// tower's solution is held at, passed through for the check to show.
#[cfg(feature = "native")]
pub fn compute_tower_compat(
    tower: &TowerConfig,
    reg: &humanity_systems::farming::PlantRegistry,
    held_ph: Option<f32>,
) -> TowerCompat {
    // Distinct plant ids (a max-variety tower is mostly distinct already).
    let mut ids: Vec<String> = Vec::new();
    for p in &tower.plantings {
        if !ids.contains(&p.plant) {
            ids.push(p.plant.clone());
        }
    }
    // (name, temp window, humidity window) for each known species.
    let mut temp_w = Vec::new();
    let mut hum_w = Vec::new();
    let mut species = 0usize;
    for id in &ids {
        if let Some(d) = reg.get(id) {
            species += 1;
            temp_w.push((d.name.clone(), (d.temp_min_c, d.temp_max_c)));
            hum_w.push((d.name.clone(), (d.humidity_min, d.humidity_max)));
        }
    }
    let (temp, temp_c) = intersect_axis(&temp_w, humanity_core::i18n::t("home.temp"));
    let (humidity, hum_c) = intersect_axis(&hum_w, humanity_core::i18n::t("your_home.humidity"));
    let conflicts: Vec<String> = [temp_c, hum_c].into_iter().flatten().collect();
    // Total daily water draw across ALL slots (not distinct species), and the
    // harvest window across the distinct species.
    let mut water_per_day_total = 0.0f32;
    for p in &tower.plantings {
        if let Some(d) = reg.get(&p.plant) {
            water_per_day_total += d.water_per_day * p.slots.max(1) as f32;
        }
    }
    let growth: Vec<f32> = ids
        .iter()
        .filter_map(|id| reg.get(id))
        .map(|d| d.growth_days)
        .filter(|g| *g > 0.0)
        .collect();
    let (first_harvest_days, full_harvest_days) = if growth.is_empty() {
        (0.0, 0.0)
    } else {
        (
            growth.iter().cloned().fold(f32::MAX, f32::min),
            growth.iter().cloned().fold(0.0_f32, f32::max),
        )
    };
    TowerCompat {
        species,
        held_ph,
        temp,
        humidity,
        conflicts,
        water_per_day_total,
        first_harvest_days,
        full_harvest_days,
    }
}

#[cfg(all(test, feature = "native"))]
mod tower_compat_tests {
    use super::*;
    use humanity_systems::farming::PlantRegistry;

    fn reg_from(csv: &[u8]) -> PlantRegistry {
        PlantRegistry::from_csv(csv).expect("parse")
    }

    fn tower_of(ids: &[&str]) -> TowerConfig {
        let mut t = TowerConfig {
            id: "t".into(),
            name: "T".into(),
            make: String::new(),
            model: String::new(),
            version: String::new(),
            purpose: String::new(),
            description: String::new(),
            covers: vec![],
            gaps: vec![],
            gaps_note: String::new(),
            disclaimer: String::new(),
            slots: 50,
            diameter_m: 0.4,
            height_m: 2.0,
            helix_turns: 4.0,
            cup_m: 0.076,
            reservoir_l: 60.0,
            plantings: vec![],
            parts: vec![],
        };
        for id in ids {
            t.plantings.push(TowerPlanting {
                plant: (*id).into(),
                slots: 1,
                role: String::new(),
                note: String::new(),
            });
        }
        t
    }

    #[test]
    fn compatible_plants_share_a_window() {
        // Two plants with overlapping pH/temp/humidity windows → one shared window,
        // no conflicts.
        let csv = b"id,name,growth_days,water_liters_per_day,ph_min,ph_max,temp_min_c,temp_max_c,humidity_min,humidity_max\n\
                    lettuce,Lettuce,45,0.5,6.0,7.0,10,22,0.5,0.8\n\
                    spinach,Spinach,40,0.6,6.2,7.2,8,24,0.5,0.9\n";
        let c = compute_tower_compat(&tower_of(&["lettuce", "spinach"]), &reg_from(csv), Some(6.0));
        assert_eq!(c.species, 2);
        assert_eq!(c.held_ph, Some(6.0), "the solution's setpoint is passed through");
        assert_eq!(c.temp, Some((10.0, 22.0)));
        assert!(c.conflicts.is_empty(), "no conflict expected, got {:?}", c.conflicts);
        // Water draw sums per slot; the harvest window spans soonest..latest.
        assert!((c.water_per_day_total - 1.1).abs() < 1e-6, "water {}", c.water_per_day_total);
        assert!((c.first_harvest_days - 40.0).abs() < 1e-6, "first {}", c.first_harvest_days);
        assert!((c.full_harvest_days - 45.0).abs() < 1e-6, "full {}", c.full_harvest_days);
    }

    #[test]
    fn non_overlapping_temp_is_flagged() {
        // A warm herb and a cool green that can't share an air temperature.
        let csv = b"id,name,ph_min,ph_max,temp_min_c,temp_max_c,humidity_min,humidity_max\n\
                    rosemary,Rosemary,6.0,7.0,20,30,0.3,0.6\n\
                    lettuce,Lettuce,6.0,7.0,8,18,0.5,0.8\n";
        let c = compute_tower_compat(&tower_of(&["rosemary", "lettuce"]), &reg_from(csv), Some(6.0));
        assert!(c.temp.is_none(), "temp should conflict");
        assert_eq!(c.conflicts.len(), 1);
        assert!(c.conflicts[0].contains("Temp"), "note: {}", c.conflicts[0]);
    }

    /// Soil pH windows that do not overlap are not a tower conflict: the
    /// solution is held at one pH by the grower, and the plants.csv windows
    /// are soil ranges (soil_ph.ron, the aeroponic medium's held_ph). The
    /// check before 2026-09-27 intersected these two windows (6.5 above 5.5)
    /// and so reported a pH conflict for them.
    #[test]
    fn disjoint_soil_ph_windows_are_not_a_tower_conflict() {
        let csv = b"id,name,ph_min,ph_max,temp_min_c,temp_max_c,humidity_min,humidity_max\n\
                    blueberry,Blueberry,4.5,5.5,10,25,0.5,0.8\n\
                    asparagus,Asparagus,6.5,7.5,10,25,0.5,0.8\n";
        let c = compute_tower_compat(&tower_of(&["blueberry", "asparagus"]), &reg_from(csv), Some(6.0));
        assert!(c.conflicts.is_empty(), "no conflict expected, got {:?}", c.conflicts);
        assert_eq!(c.held_ph, Some(6.0));
    }
}

/// One entry in the Library: a document to read. (The `Link` kind that used to
/// share this type went to the Tools page with the rest of the external
/// catalog in v0.1063, so every Library entry is now a document.)
pub struct LibraryEntry {
    pub title: String,
    /// Deep-link slug, derived from the shipped filename exactly the way
    /// `web/pages/library-app.js` derives it (basename minus .md, underscores
    /// to hyphens, lowercased). Having it here is what lets a `/library#slug`
    /// cross-reference resolve to a document in the native client too, so one
    /// link form works in both.
    pub slug: String,
    /// Raw markdown body, read from `data/library/<file>` at startup.
    pub body: String,
    /// Tag ids that cross-cut the categories (`data/library/tags.json` defines
    /// them, `catalog.json` assigns them). A category is the one shelf a doc
    /// sits on; these are every other way someone might look for it.
    pub tags: Vec<String>,
    /// What someone who needs it would type (catalog.json `search`), lines apart by `;`.
    pub search: String,
}

/// A Library document's slug from its file's name in data/library/, exactly the way
/// `web/pages/library-app.js` derives it: the name without `.md`, underscores to hyphens,
/// lowercased ("04-CONTRIBUTING.md" is "04-contributing"). The one place it is worked out, so the
/// Library and the Files page's "Open in the Library" (pages/files/app_folder.rs) agree.
pub fn library_slug_of_file(file: &str) -> String {
    file.trim_end_matches(".md").trim_end_matches(".MD").replace('_', "-").to_lowercase()
}

/// One tag in the Library's vocabulary.
pub struct LibraryTag {
    pub id: String,
    pub label: String,
}

/// A named group of related tags (an axis: reality, domain, kind, audience).
/// Rendered as one row of filter chips per group.
pub struct LibraryTagGroup {
    pub label: String,
    pub tags: Vec<LibraryTag>,
}

/// A named category of entries within a section.
pub struct LibraryCategory {
    pub name: String,
    /// Its card on the Library's front: a drawing of data/gui/pictures/, without .svg (catalog.json). Empty: none.
    pub picture: String,
    pub entries: Vec<LibraryEntry>,
}

/// A top-level Library section (e.g. "HumanityOS", "Tools and Websites") that
/// groups nested categories.
pub struct LibrarySection {
    pub name: String,
    pub categories: Vec<LibraryCategory>,
}

/// Everything the Library page needs from disk: the document tree plus the tag
/// vocabulary the filter chips render.
pub struct LibraryData {
    pub sections: Vec<LibrarySection>,
    pub tag_groups: Vec<LibraryTagGroup>,
    /// The slug of the document the Library opens on when nothing asked for one (catalog.json
    /// `default`, carried into index.json; 2026-12-20). None in a manifest without one.
    pub default_doc: Option<String>,
}

/// One teachable topic from `data/curriculum/syllabus.json`.
///
/// The syllabus is the Library's DENOMINATOR: it names every subject a person
/// needs, so "how complete is this" has an answer. Until v0.1311 the only way to
/// read it was `just curriculum`, a command line, which the handbook's
/// GUI-first rule says is not good enough for anything a user might want to see.
pub struct CurriculumTopic {
    pub id: String,
    pub subject: String,
    pub title: String,
    pub summary: String,
    /// absent / stub / sourced / verified. Only `verified` is teaching-grade.
    pub status: String,
    /// Library slugs that teach this, in the `/library#slug` grammar.
    pub reading: Vec<String>,
    pub skills: Vec<String>,
    /// Simulation data files behind it, which is what separates a book from a
    /// simulation.
    pub data: Vec<String>,
    pub sources: Vec<String>,
    /// none / caution / serious / lethal.
    pub hazard: String,
    /// True when the correct answer changes with where you are standing, which
    /// is 46% of the syllabus and the reason locales exist.
    pub locale_dependent: bool,
}

/// A subject: a group of topics, in teaching order.
pub struct CurriculumSubject {
    pub id: String,
    pub title: String,
    pub order: i64,
}

/// The syllabus as the Library renders it.
pub struct CurriculumData {
    pub subjects: Vec<CurriculumSubject>,
    pub topics: Vec<CurriculumTopic>,
}

impl CurriculumData {
    pub fn is_empty(&self) -> bool {
        self.topics.is_empty()
    }
    /// Topics that name `slug` as their reading, so a document can show what it
    /// teaches rather than leaving the connection implicit.
    pub fn topics_for_slug(&self, slug: &str) -> Vec<&CurriculumTopic> {
        self.topics.iter().filter(|t| t.reading.iter().any(|r| r == slug)).collect()
    }
}

/// Load `data/curriculum/syllabus.json`. Empty on error, so a missing or
/// malformed syllabus hides the Library's Curriculum view rather than breaking the page.
#[cfg(feature = "native")]
pub fn load_curriculum(data_dir: &std::path::Path) -> CurriculumData {
    #[derive(serde::Deserialize)]
    struct SubjectDef {
        id: String,
        title: String,
        #[serde(default)]
        order: i64,
    }
    #[derive(serde::Deserialize)]
    struct TopicDef {
        id: String,
        subject: String,
        title: String,
        #[serde(default)]
        summary: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        reading: Vec<String>,
        #[serde(default)]
        skills: Vec<String>,
        #[serde(default)]
        data: Vec<String>,
        #[serde(default)]
        sources: Vec<String>,
        #[serde(default)]
        hazard: String,
        #[serde(default)]
        locale_dependent: bool,
    }
    #[derive(serde::Deserialize)]
    struct Syllabus {
        #[serde(default)]
        subjects: Vec<SubjectDef>,
        #[serde(default)]
        topics: Vec<TopicDef>,
    }
    let Some(s) = read_data_json::<Syllabus>(data_dir, "curriculum/syllabus.json") else {
        return CurriculumData { subjects: Vec::new(), topics: Vec::new() };
    };
    let mut subjects: Vec<CurriculumSubject> = s
        .subjects
        .into_iter()
        .map(|x| CurriculumSubject { id: x.id, title: x.title, order: x.order })
        .collect();
    subjects.sort_by_key(|x| x.order);
    CurriculumData {
        subjects,
        topics: s
            .topics
            .into_iter()
            .map(|t| CurriculumTopic {
                id: t.id,
                subject: t.subject,
                title: t.title,
                summary: t.summary,
                status: if t.status.is_empty() { "absent".to_string() } else { t.status },
                reading: t.reading,
                skills: t.skills,
                data: t.data,
                sources: t.sources,
                hazard: if t.hazard.is_empty() { "none".to_string() } else { t.hazard },
                locale_dependent: t.locale_dependent,
            })
            .collect(),
    }
}

/// Load the in-app Library from `data/library/index.json` plus the markdown
/// files it lists: the Accord + companion docs, and the tag vocabulary that
/// cross-cuts them. Documents only (the external links moved to the Tools page
/// in v0.1063). Empty on error, so the page falls back to a "nothing loaded"
/// note. The manifest is generated by `scripts/build-library.js` from
/// `data/library/catalog.json`; never hand-edit index.json.
#[cfg(feature = "native")]
pub fn load_library(data_dir: &std::path::Path) -> LibraryData {
    let mut sections = Vec::new();
    let mut tag_groups = Vec::new();
    let mut default_doc = None;

    // HumanityOS: the Accord + its companion docs.
    {
        #[derive(serde::Deserialize)]
        struct DocEntry {
            title: String,
            file: String,
            #[serde(default)]
            tags: Vec<String>,
            #[serde(default)]
            search: String,
        }
        #[derive(serde::Deserialize)]
        struct DocCat {
            name: String,
            /// Which top-level section this category belongs to; without one it falls into the first.
            #[serde(default)]
            section: Option<String>,
            #[serde(default)]
            picture: String,
            #[serde(default)]
            docs: Vec<DocEntry>,
        }
        #[derive(serde::Deserialize)]
        struct TagDef {
            id: String,
            label: String,
        }
        #[derive(serde::Deserialize)]
        struct TagGroupDef {
            label: String,
            #[serde(default)]
            tags: Vec<TagDef>,
        }
        #[derive(serde::Deserialize)]
        struct Manifest {
            #[serde(default)]
            categories: Vec<DocCat>,
            /// Section order, so both clients group identically.
            #[serde(default)]
            sections: Vec<String>,
            #[serde(default)]
            tags: Vec<TagGroupDef>,
            /// The document the Library opens on (catalog.json `default`).
            #[serde(default)]
            default: Option<String>,
        }
        if let Some(m) = read_data_json::<Manifest>(data_dir, "library/index.json") {
            let dir = data_dir.join("library");
            default_doc = m.default.clone();
            let section_order = m.sections.clone();
            // (section name, category) pairs, so the grouping below can honour
            // the manifest's declared section order rather than inventing one.
            let cats: Vec<(Option<String>, LibraryCategory)> = m
                .categories
                .into_iter()
                .map(|c| (c.section.clone(), LibraryCategory {
                    name: c.name,
                    picture: c.picture,
                    entries: c
                        .docs
                        .into_iter()
                        .filter_map(|d| {
                            std::fs::read_to_string(dir.join(&d.file))
                                .ok()
                                // Its translated sections, where someone made them.
                                .map(|body| humanity_core::i18n_texts::markdown(&format!("library/{}", d.file), body))
                                .map(|body| LibraryEntry {
                                    slug: library_slug_of_file(&d.file),
                                    title: d.title,
                                    body,
                                    tags: d.tags,
                                    search: d.search,
                                })
                        })
                        .collect(),
                }))
                .filter(|(_, c)| !c.entries.is_empty())
                .collect();

            // Three tiers: section > category > document. Until v0.1308 this
            // hardcoded ONE section called "HumanityOS" and hung all seventeen
            // categories off it, so the rail was a flat seventeen-item scroll.
            // A manifest with no sections still works: everything falls into a
            // single unnamed group, exactly as before.
            if !cats.is_empty() {
                let mut order: Vec<String> = section_order;
                for (sec, _) in cats.iter() {
                    if let Some(name) = sec {
                        if !order.iter().any(|o| o == name) {
                            order.push(name.clone());
                        }
                    }
                }
                if order.is_empty() {
                    sections.push(LibrarySection {
                        name: "HumanityOS".to_string(),
                        categories: cats.into_iter().map(|(_, c)| c).collect(),
                    });
                } else {
                    let mut remaining = cats;
                    for name in order {
                        let (mine, rest): (Vec<_>, Vec<_>) = remaining
                            .into_iter()
                            .partition(|(sec, _)| sec.as_deref() == Some(name.as_str()));
                        remaining = rest;
                        if !mine.is_empty() {
                            sections.push(LibrarySection {
                                name,
                                categories: mine.into_iter().map(|(_, c)| c).collect(),
                            });
                        }
                    }
                    // Anything the manifest forgot to place still ships, rather
                    // than silently vanishing from the Library.
                    if !remaining.is_empty() {
                        sections.push(LibrarySection {
                            name: "Other".to_string(),
                            categories: remaining.into_iter().map(|(_, c)| c).collect(),
                        });
                    }
                }
            }
            tag_groups = m
                .tags
                .into_iter()
                .map(|g| LibraryTagGroup {
                    label: g.label,
                    tags: g.tags.into_iter().map(|t| LibraryTag { id: t.id, label: t.label }).collect(),
                })
                .filter(|g| !g.tags.is_empty())
                .collect();
        }
    }

    // NOTE (v0.1063): the external links that used to load here from
    // data/resources/catalog.json moved to data/external/catalog.json and are
    // rendered by the Tools page. Library is documents-only now, so the two
    // pages split by what you DO with them: Library is what you read, Tools is
    // what you go use. See docs/PAGES.md.

    LibraryData { sections, tag_groups, default_doc }
}

/// Load `(severities, categories)` for the bug reporter from `data/bugs/taxonomy.json`.
#[cfg(feature = "native")]
pub fn load_bug_taxonomy(data_dir: &std::path::Path) -> (Vec<String>, Vec<String>) {
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(default)] severities: Vec<String>,
        #[serde(default)] categories: Vec<String>,
    }
    read_data_json::<File>(data_dir, "bugs/taxonomy.json")
        .map(|f| (f.severities, f.categories))
        .unwrap_or_default()
}

/// Load crafting recipes from `data/recipes.csv` into the Workshop page's recipe
/// browser (`GuiState.craft_recipes`).
#[cfg(feature = "native")]
pub fn load_crafting_recipes(data_dir: &std::path::Path) -> Vec<GuiRecipe> {
    // Mirrors the runtime RecipeRegistry load (Wiring-1) but builds the GUI-facing
    // GuiRecipe rows the Workshop page browses. Reuses the shared CSV loader (skips
    // # comments) + Recipe::parse_ingredients for the pipe-separated
    // item:qty inputs/outputs. Before this the page's craft_recipes Vec was never
    // populated, so the Workshop page always showed "No recipes match your filter"
    // even after the recipe registry loaded into the runtime.
    #[derive(serde::Deserialize)]
    struct Row {
        id: String,
        name: String,
        #[serde(default)]
        category: String,
        #[serde(default)]
        inputs: String,
        #[serde(default)]
        outputs: String,
        #[serde(default)]
        craft_time_sec: f32,
        #[serde(default)]
        station_required: String,
        #[serde(default)]
        skill_required: String,
        #[serde(default)]
        skill_level: u32,
        #[serde(default)]
        description: String,
    }
    // By the rule the runtime registry loads by (BUG-163), so the browser lists
    // what the game crafts: the data folder's file when this version can read
    // all of it, else the copy built into the exe (it read the disk alone, so a
    // data folder without recipes.csv listed none).
    let rows: Vec<Row> =
        match humanity_core::embedded_data::load_data_or_embedded(data_dir, "recipes.csv", humanity_core::data_parse::parse_csv::<Row>) {
            Ok(rows) => rows,
            Err(e) => {
                log::warn!("{e}; the Workshop page lists no recipes");
                return Vec::new();
            }
        };
    let tool_rules = humanity_systems::crafting::tools::load(data_dir);
    // Which outputs are durable (graded when made by hand, 2026-09-26), and
    // each item's litres (where a result goes, BUG-147).
    #[derive(serde::Deserialize)]
    struct Dur {
        id: String,
        #[serde(default)]
        durability: u32,
        #[serde(default)]
        volume_l: f32,
    }
    let items: Vec<Dur> =
        humanity_core::embedded_data::load_data_or_embedded(data_dir, "items.csv", humanity_core::data_parse::parse_csv::<Dur>)
            .unwrap_or_default();
    let durable: std::collections::HashSet<&str> = items.iter().filter(|d| d.durability > 0).map(|d| d.id.as_str()).collect();
    let litres: std::collections::HashMap<&str, f32> = items.iter().map(|d| (d.id.as_str(), d.volume_l)).collect();
    let kits = humanity_core::embedded_data::load_data_or_embedded(
        data_dir,
        "vehicles/kits.ron",
        humanity_systems::vehicles::VehicleKitRegistry::from_ron,
    )
    .ok();
    let rolls = |id: &str| kits.as_ref().is_some_and(|k| k.get_vehicle(id).is_some());
    rows.into_iter()
        .map(|r| {
            let (outputs, parts) = humanity_systems::crafting::Recipe::parse_outputs(&r.outputs);
            let tools = tool_rules.tools_for(&r.id, r.station_required.trim(), &r.category, &outputs);
            GuiRecipe {
            graded: outputs.iter().any(|(o, _)| durable.contains(o.as_str())),
            output_volume_l: outputs
                .iter()
                .filter(|(o, _)| !rolls(o))
                .map(|(o, q)| litres.get(o.as_str()).copied().unwrap_or(0.0) * *q as f32)
                .sum(),
            rolls_out: outputs.iter().any(|(o, _)| rolls(o)),
            tools_at_home: tool_rules.kept_at_home(&tools),
            tools,
            id: r.id,
            name: r.name,
            category: r.category,
            inputs: humanity_systems::crafting::Recipe::parse_ingredients(&r.inputs),
            outputs,
            parts,
            notes: Vec::new(),
            product: humanity_systems::crafting::Recipe::first_of(&r.outputs),
            choice: false,
            by_machine: false,
            craft_time_sec: r.craft_time_sec,
            station_required: r.station_required,
            skill_required: {
                let s = r.skill_required.trim();
                if s.is_empty() {
                    None
                } else {
                    Some(s.to_string())
                }
            },
            skill_level: r.skill_level,
            description: r.description,
            find: String::new(),
            }
        })
        .collect()
}

/// The Workshop page's rows as the store's recipes are now: recipes.csv's keep their places and say what the game
/// does with them (what the pace has them ask for, `RecipeRegistry::ask_for`; what a machine has taken on,
/// `PrintBook::take_on`), and what the machines' tables work out comes after them; each with the lines its card shows.
#[cfg(feature = "native")]
pub fn follow_recipes(rows: &mut Vec<GuiRecipe>, data: &humanity_core::hot_reload::data_store::DataStore) {
    use humanity_systems::{crafting::losses, feedstock::{self, Forms}};
    let Some(recipes) = data.get::<humanity_systems::crafting::RecipeRegistry>("recipe_registry") else { return };
    let worked_out: std::collections::HashSet<&String> = recipes.worked_out.iter().collect();
    rows.retain(|r| recipes.recipes.contains_key(&r.id) && !worked_out.contains(&r.id));
    for row in rows.iter_mut() {
        let now = &recipes.recipes[&row.id];
        row.inputs.clone_from(&now.inputs);
        row.by_machine = now.by_machine;
        row.craft_time_sec = now.craft_time;
        row.skill_required.clone_from(&now.skill_required);
        row.graded &= !now.by_machine;
    }
    rows.extend(worked_out_rows(data));
    let losses = data.get::<losses::Losses>(losses::KEY);
    let smith = data.get::<Forms>(feedstock::BOOK_KEY).zip(data.get::<humanity_systems::inventory::ItemRegistry>("item_registry"));
    for row in rows.iter_mut() {
        let bar = smith.and_then(|(forms, items)| forms.shaped_first(&recipes.recipes[&row.id], items)).map(|form| format!("crafting.first.{form}"));
        // A form a mod adds has no words of its own, and the card then says nothing.
        if let Some((_, items)) = smith {
            row.find = find_words(row, items);
        }
        row.notes = bar.into_iter().filter(|key| humanity_core::i18n::has(key)).chain(losses.map_or_else(Vec::new, |l| l.of(&row.id))).collect();
    }
}

/// The recipes the refinery's, the workbench's, the printers', the rolling mill's and the recycler's tables work
/// out (`RecipeRegistry::worked_out`), as rows. The choice between rocks a refinery is set to carries its
/// first rock's products, so its keep target has something to count.
#[cfg(feature = "native")]
fn worked_out_rows(data: &humanity_core::hot_reload::data_store::DataStore) -> Vec<GuiRecipe> {
    let Some(recipes) = data.get::<humanity_systems::crafting::RecipeRegistry>("recipe_registry") else { return Vec::new() };
    let items = data.get::<humanity_systems::inventory::ItemRegistry>("item_registry");
    let litres = |id: &str| items.and_then(|r| r.items.get(id)).map_or(0.0, |d| d.volume_l);
    recipes
        .worked_out
        .iter()
        .filter_map(|id| recipes.recipes.get(id))
        .map(|r| {
            let made = recipes.choices(&r.id).first().copied();
            let outputs = made.map_or_else(Vec::new, |c| c.outputs.clone());
            GuiRecipe {
                id: r.id.clone(),
                name: r.name.clone(),
                category: r.category.clone(),
                inputs: r.inputs.clone(),
                output_volume_l: outputs.iter().map(|(o, q)| litres(o) * *q as f32).sum(),
                outputs,
                parts: r.parts.clone(),
                notes: Vec::new(),
                product: made.and_then(|c| c.product()).unwrap_or("").to_string(),
                choice: !r.one_of.is_empty() || r.to_order(),
                by_machine: r.by_machine,
                craft_time_sec: r.craft_time,
                station_required: r.required_station.clone().unwrap_or_default(),
                skill_required: r.skill_required.clone(),
                skill_level: r.skill_level,
                description: r.description.clone(),
                tools: Vec::new(),
                tools_at_home: Vec::new(),
                graded: !r.by_machine && r.outputs.iter().any(|(o, _)| items.is_some_and(|i| i.durability_for(o) > 0)),
                rolls_out: false,
                find: String::new(),
            }
        })
        .collect()
}

/// What a search finds `row` by, in the reader's language (the website's page looks through the same).
#[cfg(feature = "native")]
fn find_words(row: &GuiRecipe, items: &humanity_systems::inventory::ItemRegistry) -> String {
    use crate::gui::names;
    let mut words = vec![row.name.clone(), names::kind(&row.category), names::item(items, &row.station_required)];
    let skill = row.skill_required.as_ref().map(|s| format!("skills.{s}.name")).filter(|key| humanity_core::i18n::has(key));
    words.extend(skill.map(|key| humanity_core::i18n::t_dyn(&key).to_string()));
    words.extend(items.items.get(&row.product).into_iter().flat_map(|i| [names::kind(&i.category), names::kind(&i.subcategory)]));
    words.extend(row.inputs.iter().chain(&row.outputs).map(|(id, _)| id).chain(row.parts.iter().map(|(id, _)| id)).map(|id| names::item(items, id)));
    words.join("\n").to_lowercase()
}

/// Load the hierarchical crafting category tree from `data/crafting/categories.json`
/// (top-level groups -> leaf categories). The Workshop page renders these as
/// collapsible groups; leaf categories are matched case-insensitively against
/// `recipe.category`. Fully data-driven (infinite-of-X) — add groups/categories
/// freely; for very large categories, split a recipe's category into finer values
/// and group them here.
#[cfg(feature = "native")]
pub fn load_crafting_category_groups(data_dir: &std::path::Path) -> Vec<CraftCategoryGroup> {
    #[derive(serde::Deserialize)]
    struct File { groups: Vec<CraftCategoryGroup> }
    read_data_json::<File>(data_dir, "crafting/categories.json")
        .map(|f| f.groups)
        .unwrap_or_default()
}

/// One group in the hierarchical crafting-category tree: a collapsible group name
/// plus its leaf categories.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct CraftCategoryGroup {
    pub name: String,
    pub categories: Vec<String>,
}

#[cfg(all(test, feature = "native"))]
mod crafting_recipes_load_tests {
    use super::*;

    #[test]
    fn load_crafting_recipes_populates_from_real_data() {
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let recipes = load_crafting_recipes(&data_dir);
        assert!(
            recipes.len() > 50,
            "Workshop page should load the real recipes.csv (got {})",
            recipes.len()
        );
        let smelt = recipes
            .iter()
            .find(|r| r.id == "smelt_iron")
            .expect("smelt_iron present in the browser");
        assert!(!smelt.inputs.is_empty(), "smelt_iron has inputs");
        assert!(!smelt.outputs.is_empty(), "smelt_iron has outputs");
    }

    /// BUG-163: the browser lists by the rule the game's recipe registry loads by, so a data
    /// folder without recipes.csv lists the recipes built into the game, as the game crafts
    /// them, rather than none.
    ///
    /// Seen red with the old read (the data folder alone):
    ///   the built-in recipes are listed: 0 found
    #[test]
    fn a_data_folder_without_recipes_lists_the_built_in_ones() {
        let dir = humanity_core::test_temp::dir("craft_list");
        let recipes = load_crafting_recipes(&dir);
        assert!(
            recipes.iter().any(|r| r.id == "smelt_iron"),
            "the built-in recipes are listed: {} found",
            recipes.len()
        );
    }
}

/// One entry of the federation-shared market vocabulary
/// (`data/market/categories.json`). `id` is the wire value offerings carry
/// (lowercase snake_case, validated server-side at ingest); `label` is the
/// file's English name, which a classified listing carries as its category;
/// `shown` is that name in the person's language, what the pages display;
/// `desc` seeds tooltips and empty states.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct MarketCategory {
    pub id: String,
    pub label: String,
    #[serde(skip)]
    pub shown: String,
    #[serde(default)]
    pub desc: String,
}

/// Load the marketplace category vocabulary from `data/market/categories.json`.
#[cfg(feature = "native")]
pub fn load_market_categories(data_dir: &std::path::Path) -> Vec<MarketCategory> {
    #[derive(serde::Deserialize)]
    struct File { categories: Vec<MarketCategory> }
    const FILE: &str = "market/categories.json";
    let mut categories = read_data_json::<File>(data_dir, FILE).map(|f| f.categories).unwrap_or_default();
    // The names a listing carries stay the file's own, whatever language the page is in.
    let english = humanity_core::embedded_data::read_data_or_embedded(data_dir, FILE)
        .and_then(|text| humanity_core::data_parse::parse_json::<File>(text.as_bytes()).ok())
        .map(|f| f.categories)
        .unwrap_or_default();
    for c in &mut categories {
        c.shown = c.label.clone();
        if let Some(e) = english.iter().find(|e| e.id == c.id) {
            c.label = e.label.clone();
        }
    }
    categories
}

/// Load streaming-studio scene presets from `data/studio/scenes.json`.
#[cfg(feature = "native")]
pub fn load_studio_scenes(data_dir: &std::path::Path) -> Vec<StudioScenePreset> {
    #[derive(serde::Deserialize)]
    struct File { scenes: Vec<StudioScenePreset> }
    read_data_json::<File>(data_dir, "studio/scenes.json")
        .map(|f| f.scenes)
        .unwrap_or_default()
}

/// Load streaming-studio source presets from `data/studio/sources.json`.
#[cfg(feature = "native")]
pub fn load_studio_sources(data_dir: &std::path::Path) -> Vec<StudioSourcePreset> {
    #[derive(serde::Deserialize)]
    struct File { sources: Vec<StudioSourcePreset> }
    read_data_json::<File>(data_dir, "studio/sources.json")
        .map(|f| f.sources)
        .unwrap_or_default()
}

/// Picker options for the Broadcasting Studio page (platforms, resolutions, etc.).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct StudioStreamingConfig {
    #[serde(default)] pub platforms: Vec<String>,
    #[serde(default)] pub resolutions: Vec<String>,
    #[serde(default)] pub fps: Vec<u32>,
    #[serde(default)] pub chat_positions: Vec<String>,
}

/// Load streaming pickers from `data/studio/streaming_config.json`.
#[cfg(feature = "native")]
pub fn load_studio_streaming_config(data_dir: &std::path::Path) -> StudioStreamingConfig {
    read_data_json::<StudioStreamingConfig>(data_dir, "studio/streaming_config.json")
        .unwrap_or_default()
}

/// One Q&A entry on the Donate page FAQ.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateFaqEntry {
    pub question: String,
    pub answer: String,
}

/// Load donate-page FAQ entries from `data/donate/faq.json`.
#[cfg(feature = "native")]
pub fn load_donate_faq(data_dir: &std::path::Path) -> Vec<DonateFaqEntry> {
    #[derive(serde::Deserialize)]
    struct File { entries: Vec<DonateFaqEntry> }
    read_data_json::<File>(data_dir, "donate/faq.json")
        .map(|f| f.entries)
        .unwrap_or_default()
}

/// One more direct link for tips (GitHub Sponsors, PayPal, Cash App;
/// Patreon is a route, see `DonateRoute`). These go to the maintainer
/// and are not tax-deductible. Data-driven
/// from `data/donate/methods.json` so adding a method needs no code change; the
/// same file is read by the web donate page.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateMethod {
    pub network: String,
    #[serde(default)] pub label: String,
    pub value: String,
    /// "url" (external link) or "address". Deserialized from the JSON `type` key.
    #[serde(rename = "type", default)] pub kind: String,
    #[serde(default)] pub abbrev: String,
    /// Badge color as "#rrggbb"; parsed to a Color32 at render time.
    #[serde(default)] pub color: String,
}

/// Load the direct ways to send a tip from `data/donate/methods.json`.
#[cfg(feature = "native")]
pub fn load_donate_methods(data_dir: &std::path::Path) -> Vec<DonateMethod> {
    #[derive(serde::Deserialize)]
    struct File { methods: Vec<DonateMethod> }
    read_data_json::<File>(data_dir, "donate/methods.json")
        .map(|f| f.methods)
        .unwrap_or_default()
}

/// One charity the maintainer personally endorses on the donate page. These are
/// INDEPENDENT nonprofits (not HumanityOS, not the maintainer): a gift goes to
/// that organization directly. Data-driven from `data/donate/charities.json`,
/// shared with the web donate page.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateCharity {
    pub name: String,
    #[serde(default)] pub mission: String,
    #[serde(default)] pub url: String,
    /// Deductibility / relationship disclosure shown under the card.
    #[serde(default)] pub note: String,
    #[serde(default)] pub abbrev: String,
    #[serde(default)] pub color: String,
}

/// Load endorsed charities from `data/donate/charities.json`.
#[cfg(feature = "native")]
pub fn load_donate_charities(data_dir: &std::path::Path) -> Vec<DonateCharity> {
    #[derive(serde::Deserialize)]
    struct File { charities: Vec<DonateCharity> }
    read_data_json::<File>(data_dir, "donate/charities.json")
        .map(|f| f.charities)
        .unwrap_or_default()
}

/// One of the ways to give shown first on the Donate page: today the
/// maintainer on Patreon (not tax-deductible), as the operator set it on 2026-10-04. `goes_to` is the one plain sentence saying
/// where the money goes and whether it is tax-deductible; it must agree with
/// `tax_deductible` (checked by a test in pages/donate.rs). Shared with the web
/// donate page through `data/donate/routes.json`.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DonateRoute {
    pub name: String,
    #[serde(default)] pub kind: String,
    #[serde(default)] pub about: String,
    pub url: String,
    #[serde(default)] pub button: String,
    pub goes_to: String,
    pub tax_deductible: bool,
    #[serde(default)] pub note: String,
    #[serde(default)] pub abbrev: String,
    #[serde(default)] pub color: String,
}

/// Load the giving routes from `data/donate/routes.json`.
#[cfg(feature = "native")]
pub fn load_donate_routes(data_dir: &std::path::Path) -> Vec<DonateRoute> {
    #[derive(serde::Deserialize)]
    struct File { routes: Vec<DonateRoute> }
    read_data_json::<File>(data_dir, "donate/routes.json")
        .map(|f| f.routes)
        .unwrap_or_default()
}

/// One QA test task surfaced on the Testing page.
#[cfg(feature = "native")]
#[derive(Debug, Clone, serde::Deserialize)]
pub struct QaTestTask {
    pub id: String,
    #[serde(default)] pub version: String,
    pub feature: String,
    pub what_to_test: String,
    pub expected: String,
    #[serde(default)] pub category: String,
    #[serde(default)] pub note: Option<String>,
}

/// Load QA test tasks from `data/testing/qa_tasks.json`.
#[cfg(feature = "native")]
pub fn load_qa_test_tasks(data_dir: &std::path::Path) -> Vec<QaTestTask> {
    #[derive(serde::Deserialize)]
    struct File { tasks: Vec<QaTestTask> }
    read_data_json::<File>(data_dir, "testing/qa_tasks.json")
        .map(|f| f.tasks)
        .unwrap_or_default()
}

/// The websites database types live with the reader (`web_reader::sites`);
/// re-exported so pages keep the `crate::gui::WebSite` spelling the other
/// data-driven types use.
#[cfg(feature = "native")]
pub use crate::web_reader::sites::{host_of, WebSite, WebSiteAffiliate, WebSiteCategory, WebSiteEmbed, WebSites};
/// Load the websites database from `data/web/sites.json`.
#[cfg(feature = "native")]
pub fn load_web_sites(data_dir: &std::path::Path) -> WebSites {
    read_data_json::<WebSites>(data_dir, "web/sites.json").unwrap_or_default()
}

/// Load the readability hints from `data/web/readability.json` (which
/// classes and ids mark screen-only chrome on cooperating sites).
#[cfg(feature = "native")]
pub fn load_web_read_rules(data_dir: &std::path::Path) -> crate::web_reader::ReadRules {
    read_data_json::<crate::web_reader::ReadRules>(data_dir, "web/readability.json").unwrap_or_default()
}

// v0.415.0: OnboardingConcept / OnboardingCorePage + their loaders removed with
// the standalone onboarding page (the website's went 2026-12-22, into Tasks). The
// JSON files stay, read by nothing (gui/mod.rs says why).

// v0.197.0: AiUsageFilters and load_ai_usage_filters removed (AI Usage
// page deleted along with its data/ai_usage/filters.json loader).

/// Load default task project names from `data/tasks/default_projects.json`.
/// These seed the task board for brand-new identities; existing users keep
/// their own list.
#[cfg(feature = "native")]
pub fn load_default_task_projects(data_dir: &std::path::Path) -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct File { projects: Vec<String> }
    read_data_json::<File>(data_dir, "tasks/default_projects.json")
        .map(|f| f.projects)
        .unwrap_or_default()
}

/// Load the starting per-skill XP profile applied to brand-new identities,
/// from `data/skills/default_profile.json`. The skill catalog itself lives in
/// `data/skills/skills.csv`; this file is just the initial XP weights.
#[cfg(feature = "native")]
pub fn load_default_player_skills(data_dir: &std::path::Path) -> Vec<(String, f32)> {
    #[derive(serde::Deserialize)]
    struct Skill { name: String, xp: f32 }
    #[derive(serde::Deserialize)]
    struct File { skills: Vec<Skill> }
    read_data_json::<File>(data_dir, "skills/default_profile.json")
        .map(|f| f.skills.into_iter().map(|s| (s.name, s.xp)).collect())
        .unwrap_or_default()
}
