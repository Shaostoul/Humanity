//! The Garden panel's value types: a growing crop for its card, the pests
//! and diseases in each grow area and the air it grows in, and the garden
//! settings and requests carried between the panel and the farming system
//! (pests, soil pH, pollination, humidity, weeds).
//!
//! Moved VERBATIM out of `gui/state_types.rs` (2026-09-26) when the garden
//! rungs pushed that file past its line budget in tests/file_size_ratchet.rs.
//! Re-exported by `state_types` (`pub use garden::*`), so every
//! `crate::gui::GuiCrop` spelling resolves exactly as before.

/// The pests in one grow area, for the Garden panel (2026-09-26,
/// systems::farming::pests): each pest with its level and its controls in
/// the IPM order (gentlest first), and the releases still working there.
#[derive(Debug, Clone, Default)]
pub struct GuiAreaPests {
    /// The grow area's id (a crop's `tower_id`; "" for hand-planted crops).
    pub area: String,
    /// (pest name, level 0..1, controls as (id, name, note)).
    pub pests: Vec<(String, f32, Vec<(String, String, String)>)>,
    /// (release name, garden days left).
    pub releases: Vec<(String, f32)>,
}

/// The Garden panel's pests and soil pH, and what the player just chose.
#[derive(Debug, Clone, Default)]
pub struct GardenPests {
    pub areas: Vec<GuiAreaPests>,
    /// (area, control id), carried to the farming system next frame.
    pub pending: Option<(String, String)>,
    // The levels of garden pests, soil pH, pollination, picking and ship life support live in
    // `SettingsState::gameplay` since 2026-11-12 (data/gameplay/levels.json; engine::garden_levels
    // publishes them): only the panel's rows and requests are here.
    /// Soil pH (farming::soil_ph): the amendments as (id, label), and the one the
    /// player chose as (area, amendment id), carried next frame.
    pub ph_amendments: Vec<(String, String)>,
    pub ph_pending: Option<(String, String)>,
    /// Pollination (2026-09-26, farming::pollination): each
    /// indoor area's pollination line (flowers waiting for a pollinator, and
    /// the bumblebee hives that reach it with their colonies, 2026-09-27),
    /// and what the player just chose: hand-pollinate an area, or introduce
    /// a colony in a hive.
    pub pollinate_areas: Vec<humanity_systems::farming::pollination::AreaRow>,
    pub pollinate_pending: Option<humanity_systems::farming::pollination::Request>,
    /// Picking over a season (2026-09-26, farming::picking): the crop the player chose to clear
    /// from its plot.
    pub clear_pending: Option<u64>,
    /// The air each grow area grows in (2026-09-26, farming::humidity): (area
    /// tag, its line for the panel, how humid: 0 fine, 1 above the fans'
    /// setpoint, 2 at the damp diseases' line). The line names the grow room
    /// and what its exhaust fans are doing.
    pub air: Vec<(String, String, u8)>,
    /// The home's own air and its loops (2026-09-26, ship life support,
    /// farming::humidity::GuiView::home): a few lines for the top of the
    /// Garden panel, each with how it stands (0 fine, 1 a machine cannot keep
    /// up or has no power, 2 past a limit).
    pub home_air: Vec<(String, u8)>,
    /// Weeds (2026-09-26, farming::weeds): a row per soil area with its cover,
    /// mulch and seed bank and the Hoe / Mulch buttons, and the control the
    /// player just chose as (area, control id), carried next frame.
    pub weeds: Vec<humanity_systems::farming::weeds::WeedAreaRow>,
    pub weed_pending: Option<(String, String)>,
    /// Row covers (2026-09-27, farming::pests::cover_rows): a row per soil
    /// area saying whether a cover is on, with its Row cover / Take off
    /// button. The button goes through `pending`, like the pest controls.
    pub covers: Vec<humanity_systems::farming::pests::CoverRow>,
    /// Each crop's wait and water in plain words (2026-10-12, first-hour
    /// audit F11, farming::outlook): its card's "Ripe in" and "Water" rows
    /// and the line under its slot tile. Keyed by the crop's entity bits
    /// (`GuiCrop::entity_bits`), filled beside `crops` by lib.rs's crop
    /// bridge from `farming::outlook::OutlookView`; a crop with no entry
    /// shows neither row. Hashed with the small fast hasher (2026-10-31): the Garden page reads
    /// every crop's entry every frame to key its tiles' sizes (gui/widgets/offscreen.rs).
    pub outlook: std::collections::HashMap<u64, humanity_systems::farming::outlook::CropOutlook, crate::gui::widgets::offscreen::KeyBuild>,
}

/// A growing crop for GUI display (synced from the ECS each frame).
#[cfg(feature = "native")]
#[derive(Debug, Clone, Default)]
pub struct GuiCrop {
    /// hecs entity bits — used to target water/harvest commands.
    pub entity_bits: u64,
    pub name: String,
    pub stage: String,
    /// Growth progress 0..1 (by stage index).
    pub progress: f32,
    pub water: f32,
    pub health: f32,
    /// Average health over the growing season, 0..1 (2026-09-26): what sets
    /// the yield (farming::season_health). Current health recovers fast.
    pub season_health: f32,
    pub mature: bool,
    pub dead: bool,
    /// The tower this crop belongs to (its config id), if planted via a tower.
    pub tower_id: Option<String>,
    /// Which slot of the tower this crop occupies (0-based), for the slot view.
    pub tower_slot: Option<u32>,
    /// Plants in this crop's unit: 1 in a tower cup, as many as fit at the
    /// crop's spacing in a bed plot (farming::units, 2026-09-26).
    pub plants: u32,
    /// Plant-def reference data (from plants.csv) for the crop card: grams of
    /// N, P2O5 and K2O each kg of harvest carries out of the soil (the crop's
    /// cited removal columns, else its index read against the anchor;
    /// farming::soil::removal_per_kg), the UNIT's daily water need (L, per
    /// plant x plants), and the tolerated temperature window (Celsius). 0 when
    /// the species is unknown.
    pub n: f32,
    pub p: f32,
    pub k: f32,
    pub water_per_day: f32,
    pub temp_min: f32,
    pub temp_max: f32,
    /// What is lighting it now (farming::lighting::light_word).
    pub light: String,
    /// Its "Season" card row: a field crop out of its season, and the date it grows again
    /// (farming::season_word); "" = in season, or indoors, where the season changes nothing.
    pub season: String,
    /// How much light it needs a day (farming::lighting::light_need_word).
    pub light_need: String,
    /// Grams of N, P2O5 and K2O the crop's unit holds, and what its season
    /// needs (2026-09-26, farming::soil).
    pub soil: [f32; 3],
    pub need: [f32; 3],
    /// The scarcest nutrient, when the crop is short of one.
    pub short_of: Option<String>,
    /// Its unit's pH (None: pH off or not modelled), its plants.csv window,
    /// the health cap pH sets, and whether a tower holds it (farming::soil_ph).
    pub ph: Option<f32>,
    pub ph_window: [f32; 2],
    pub ph_cap: f32,
    pub ph_held: bool,
    /// Its "Pollination" card row (farming::pollination::GuiView); "" = none.
    pub pollination: String,
    /// Its "Picking" card row (farming::picking::GuiView, 2026-09-26): how a
    /// crop picked over a season stands (empty for a crop harvested once),
    /// and for a ripe plant between picks when its next pick comes, which
    /// its slot tile shows instead of "ripe" (2026-09-27,
    /// `picking::stage_word`).
    pub picking: humanity_systems::farming::picking::PickRow,
    /// Its "Humidity" card row: the air it grows in against its plants.csv
    /// window, and the cap outside it (farming::humidity::GuiView); "" = none.
    pub humidity: String,
    /// Its "Weeds" card row when weeds are capping it: the cover, where it is
    /// in its critical period, the health held to (farming::weeds::GuiView).
    pub weeds: String,
    /// The layout key of its slot tile on the Garden page (2026-10-31, docs/design/
    /// sim-frame-cost.md, "The Garden views by area"): worked out when the row is built
    /// (`pages::inventory::crop_tile_key`: the word under its square and the line under its
    /// bar), so the page reads a number for each tile every frame instead of hashing its words.
    /// 0: not worked out (a row made by hand, in a test or a snapshot), and the page works it
    /// out itself.
    pub tile_key: u64,
    /// Its "Basket" card row (2026-11-21, farming/basket.rs): what the player's harvest basket
    /// keeps toward the next whole item of this crop's produce ("112 g of 300 g kept toward the
    /// next radish"); "" = nothing kept. Worked out apart from the kept rows, like the light and the
    /// air: the basket is the player's, shared by every area growing that produce.
    pub kept: String,
}
