//! The Construction page's words for the kinds it shows (2026-12-15, moved out of construction.rs
//! when its words were keyed, to keep it under its file-size budget): wall sides and kinds, openings,
//! lock states, light kinds, utilities, line kinds and the object browser's groups, each by key from
//! data/i18n/en.json. A kind the code does not know shows as written.

use humanity_core::i18n::t;
use humanity_ship::fibonacci::WallKind;

use crate::gui::EditorOpeningKind;

/// A room's side by its wall index (0 north, 1 south, 2 west, 3 east), by key.
pub(super) fn wall_side_word(i: usize) -> &'static str {
    match i {
        0 => t("construction.page.side_north"),
        1 => t("construction.page.side_south"),
        2 => t("construction.page.side_west"),
        _ => t("construction.page.side_east"),
    }
}

/// A whole-wall kind's words, by key. (`WallKind::label` in humanity-ship keeps the English that
/// logs and tools read; what a person reads comes from here.)
pub(super) fn wall_kind_word(k: WallKind) -> &'static str {
    match k {
        WallKind::Auto => t("construction.page.wall_kind_auto"),
        WallKind::Solid => t("construction.page.wall_kind_solid"),
        WallKind::Door => t("construction.page.wall_kind_door"),
        WallKind::Window => t("construction.page.wall_kind_window"),
        WallKind::Open => t("construction.page.wall_kind_open"),
        WallKind::Mirror => t("construction.page.wall_kind_mirror"),
    }
}

/// A placed opening's kind (the room editor's openings), by key.
pub(super) fn editor_opening_word(k: EditorOpeningKind) -> &'static str {
    match k {
        EditorOpeningKind::Door => t("construction.page.kind_door"),
        EditorOpeningKind::Window => t("construction.page.kind_window"),
        EditorOpeningKind::Airlock => t("construction.page.kind_airlock"),
    }
}

/// A door lock's state, by key (was its Debug name).
pub(super) fn lock_state_word(s: humanity_ship::lock_types::LockState) -> &'static str {
    use humanity_ship::lock_types::LockState;
    match s {
        LockState::Locked => t("construction.page.lock_locked"),
        LockState::Unlocked => t("construction.page.lock_unlocked"),
        LockState::Broken => t("construction.page.lock_broken"),
    }
}

/// A light type's kind, by key (was its Debug name).
pub(super) fn light_kind_word(k: crate::renderer::light::LightKind) -> &'static str {
    use crate::renderer::light::LightKind;
    match k {
        LightKind::Point => t("construction.page.light_kind_point"),
        LightKind::Spot => t("construction.page.light_kind_spot"),
        LightKind::Bar => t("construction.page.light_kind_bar"),
        LightKind::Emissive => t("construction.page.light_kind_emissive"),
    }
}

/// A utility's words by its id (`Utility::id`, also a connection's `kind`), by key. An id no utility
/// has (a hand-edited home.ron) shows as written. Matching the enum makes a new utility a compile
/// error here until it has its words.
pub(super) fn utility_word(id: &str) -> &str {
    use humanity_core::utilities::Utility;
    match Utility::ALL.into_iter().find(|u| u.id() == id) {
        Some(Utility::Electricity) => t("construction.page.utility_power"),
        Some(Utility::Water) => t("construction.page.utility_water"),
        Some(Utility::HotWater) => t("construction.page.utility_hot_water"),
        Some(Utility::Air) => t("construction.page.utility_air"),
        Some(Utility::Data) => t("construction.page.utility_data"),
        Some(Utility::Fuel) => t("construction.page.utility_fuel"),
        Some(Utility::Nutrient) => t("construction.page.utility_nutrient"),
        Some(Utility::Waste) => t("construction.page.utility_waste"),
        Some(Utility::Beads) => t("construction.page.utility_beads"),
        None => id,
    }
}

/// The words for a utility line's kind id: the kinds the wire and pipe tools below offer, by key.
/// Any other kind a data file names shows as its id.
pub(super) fn kind_word(kind: &str) -> &str {
    match kind {
        "water" => t("construction.page.kind_water"),
        "power" => t("construction.page.kind_power"),
        "data" => t("construction.page.kind_data"),
        "greywater" => t("construction.page.kind_greywater"),
        "gas" => t("construction.page.kind_gas"),
        "beads" => t("construction.page.kind_beads"),
        other => other,
    }
}

/// The object browser's groups, by their row tag, in the order it lists them. The tags are code
/// (the multi-select keys and the locked and hidden sets hold them); `object_group_word` gives
/// each one's words.
pub(super) const OBJECT_GROUPS: [&str; 9] = ["Wall", "Floor", "Struct", "Machine", "Light", "Pool", "Spout", "Road", "Pipe"];

/// The words for an object-browser group by its row tag; an unknown tag shows as itself.
pub(super) fn object_group_word(tag: &str) -> &str {
    match tag {
        "Wall" => t("construction.page.group_walls"),
        "Floor" => t("construction.page.group_floors"),
        "Struct" => t("construction.page.group_structures"),
        "Machine" => t("construction.page.group_machines"),
        "Light" => t("construction.page.group_lights"),
        "Pool" => t("construction.water.group_pools"),
        "Spout" => t("construction.water.group_spouts"),
        "Road" => t("construction.page.group_road_nodes"),
        "Pipe" => t("construction.page.group_pipe_nodes"),
        other => other,
    }
}
