//! Settings, controls, sound and the data both programs read: one area of `GuiState`, shared by both programs (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.prefs.<field>`. The area's fields, as the design's sort names them: Settings, controls, sound and the data registries both programs read.

#[allow(unused_imports)]
use crate::gui::*;

pub struct PrefsArea {
    pub settings: SettingsState,
    /// The item registry (data/items.csv) the Inventory card reads names, categories and
    /// descriptions from. Set by every load and reload of the registries (engine/registry_reload.rs
    /// `mirror`, 2026-12-11; the card parsed items.csv itself until then).
    pub item_registry: humanity_systems::inventory::ItemRegistry,
    /// What is worn and held, and what it does (data/equipment.csv), set with the item registry.
    pub equipment: humanity_systems::equipment::EquipmentRegistry,
    /// Each plant's name by its id (data/plants.csv), set with the item registry.
    pub plant_names: std::collections::HashMap<String, String>,
    pub keymaps: Vec<crate::gui::pages::keymap::KeymapContext>,
    /// Third-party attributions from data/credits.ron, loaded once at startup.
    /// Several are licence obligations - see crates/humanity-core/src/credits.rs.
    pub credits: humanity_core::credits::Credits,
    pub audio_input_device: String,
    pub audio_output_device: String,
    pub audio_input_devices: Vec<String>,
    pub audio_output_devices: Vec<String>,
    pub audio_devices_loaded: bool,
    /// The keymap (Settings > Controls): data/keybinds.toml's defaults with the person's own
    /// keybinds.toml over them (2026-12-08, src/config/keybinds_file.rs); the key handler resolves
    /// every key event through it.
    pub keybinds: humanity_core::input::bindings::Keybinds,
    /// reuse: a request: a change to `keybinds` the person's own key file has not had yet. The frame's tail
    /// writes the file (`config::keybinds_file::save_if_changed`); config.json is never touched for a key.
    pub keybinds_dirty: bool,
    /// Runtime: what is wrong with a key file the game refused (its name and each problem's words),
    /// shown on Settings > Controls until the file reads. Empty when both files read.
    pub keybind_file_problems: Vec<(String, Vec<String>)>,
    /// Runtime: where the person's key file was kept whole (`keybinds.kept-<n>.toml`) when the
    /// Controls page wrote over it while it did not read (BUG-479, `keybinds_file::save_if_changed`).
    /// Settings > Controls says so, with the path, for the rest of the session.
    pub keybind_file_kept: Option<std::path::PathBuf>,
    /// Runtime: Some((action, secondary_slot)) while the Controls page (or Settings > Sound's push
    /// key) waits for the next key press to become that bind. The Back key cancels, Delete clears
    /// the slot. Not persisted.
    pub keybind_capture: Option<(humanity_core::input::bindings::GameAction, bool)>,
    /// Runtime: while a capture is armed, the modifier key pressed on its own (Left Ctrl, ...): a
    /// key pressed while it is held makes a chord, letting it go binds the modifier itself.
    pub keybind_capture_modifier: Option<String>,
    /// Runtime: a bind attempt hit a key another action already holds. The
    /// Controls page shows a confirm (move the key or keep it). Fields:
    /// (action being bound, secondary slot, key name, current holder).
    /// Not persisted.
    pub keybind_conflict:
        Option<(humanity_core::input::bindings::GameAction, bool, String, humanity_core::input::bindings::GameAction)>,
    /// Runtime: one-line status under the bind grid (a key the operating system keeps, and why).
    /// Empty = nothing to say. Not persisted.
    pub keybind_status: String,
    /// reuse: a request: settings were changed this frame (signals lib.rs to apply them).
    pub settings_dirty: bool,
    /// What config.json held as this program last knew it (base-service rung 1 piece 1b, 2026-12-15):
    /// a save sends the base service only what changed since (config.rs `SettingsKnown`).
    pub settings_known: crate::config::SettingsKnown,
    /// The theme file (data/gui/theme.ron) is to be written at the frame's end: the Cheats page's
    /// switch (`Theme::cheats_enabled`, 2026-12-11) saves itself, never from inside a page.
    pub pending_theme_save: bool,
    /// The Theme page: the part on screen, the icon search and the icon chosen. Not saved.
    pub theme_page: crate::gui::pages::theme_page::ThemePage,
    /// Equipment slots for the Avatar page (`data/inventory/equipment_slots.json`).
    pub equipment_slots: Vec<(String, String)>,
    /// Bug-report severity labels (`data/bugs/taxonomy.json`).
    pub bug_severities: Vec<String>,
    /// Bug-report category labels (`data/bugs/taxonomy.json`).
    pub bug_categories: Vec<String>,
    /// Crafting category filters (`data/crafting/categories.json`).
    pub crafting_category_groups: Vec<CraftCategoryGroup>,
    /// Marketplace category vocabulary (`data/market/categories.json`).
    pub market_categories: Vec<MarketCategory>,
}

impl Default for PrefsArea {
    fn default() -> Self {
        Self {
            settings: SettingsState::default(),
            item_registry: Default::default(),
            equipment: Default::default(),
            plant_names: Default::default(),
            credits: humanity_core::credits::Credits::default(),
            audio_input_device: String::new(),
            audio_output_device: String::new(),
            audio_input_devices: Vec::new(),
            audio_output_devices: Vec::new(),
            audio_devices_loaded: false,
            keybinds: humanity_core::input::bindings::Keybinds::default(),
            keybinds_dirty: false,
            keybind_file_problems: Vec::new(),
            keybind_file_kept: None,
            keybind_capture: None,
            keybind_capture_modifier: None,
            keybind_conflict: None,
            keybind_status: String::new(),
            keymaps: Vec::new(),
            settings_dirty: false,
            settings_known: Default::default(),
            pending_theme_save: false,
            theme_page: Default::default(),
            equipment_slots: Vec::new(),
            bug_severities: Vec::new(),
            bug_categories: Vec::new(),
            crafting_category_groups: Vec::new(),
            market_categories: Vec::new(),
        }
    }
}
