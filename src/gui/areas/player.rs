//! Characters, the Play picker, saves, skills and quests: one area of `GuiState`, the game's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.player.<field>`. The area's fields, as the design's sort names them: Characters, the Play picker, saves, skills and quests.

#[allow(unused_imports)]
use crate::gui::*;

pub struct PlayerArea {
    /// Ship homes increment 6 (engine/save_slot.rs): which save is live (your own home, or one server's), and
    /// the connected server's last `game_home` answer (where you live there, and what is free).
    pub save_slot: humanity_systems::persistence::SaveSlot,
    /// Creative mode: resource-consuming actions (planting seeds, fertilizing,
    /// crafting) skip the inventory requirement and consumption. OFF = survival
    /// (consume normally). Bridged to the DataStore "creative_mode" slot each
    /// frame so the farming + crafting + vehicle systems read it.
    ///
    /// OWNED by the play mode since task #50 (see `crate::config::PlayMode`):
    /// Normal FORCES it off every frame (the lib.rs bridge enforces survival);
    /// picking Creative/Dev presets it on, after which the Avatar page's
    /// toggle remains a live fine-tune inside those modes (testing real
    /// consumption while in Dev is legitimate). The default follows the
    /// default play mode (Normal since 2026-10-04: off);
    /// AppConfig::apply_to_gui_state re-presets it from the persisted mode at
    /// startup.
    pub creative_mode: bool,
    /// Every skill with the player's level and XP, for the Skills section and the Workshop page:
    /// built from PlayerSkills only on a frame that draws one of them (engine/skills_mirror.rs).
    pub skills: Vec<GuiSkill>,
    /// Practice quality in words (skills rung 2): the rules, the HUD's teacher lines, a guide read.
    pub practice: crate::gui::state_types::PracticeGui,
    /// Player quests (active + completed), synced from the ECS QuestTracker each
    /// frame for the profile Quests panel.
    pub quests: Vec<GuiQuest>,
    /// Acceptable-but-unaccepted quests (v0.747.x, rung 4). Before this, quests
    /// with no `after` were unreachable authored content.
    pub quests_available: Vec<GuiAvailableQuest>,
    /// Guides and how-tos opened this frame ("library:<file>", "how_to:<id>"), for Learn steps.
    pub quest_learned: Vec<String>,
    /// What the player did since the quests were last told, for Do steps (`quests::ACTS`).
    pub quest_acts: Vec<&'static str>,
    /// The quest step the way was last shown for (engine/quest_hooks.rs `show_the_way`).
    pub quest_way_shown: Option<(String, usize)>,
    /// The quest whose chain window is open (a click on its card on Avatar's Quests section), and its
    /// chain, which the quest mirror builds only while that window is open on Avatar's Quests section,
    /// the main screen's or a wall screen's (`engine::screens::page_drawn`;
    /// `systems::quests::chain`, 2026-10-30): everything in Dev, what the player has reached
    /// otherwise.
    pub quest_chain_open: Option<String>,
    pub quest_chain: Option<humanity_systems::quests::chain::ChainView>,
    /// The avatar appearance being edited (the live preview source). Synced to the ECS
    /// player Appearance on confirm so it persists in the save.
    pub appearance: humanity_core::ecs::components::Appearance,
    /// reuse: a request: set when the appearance edits change; the main loop rebuilds the avatar.
    pub appearance_dirty: bool,
    /// The characters' bodies and animation as the pages see them (body choices and sliders, the
    /// player's height, Show skeletons, Feet on the world): `gui/characters.rs`.
    pub characters: characters::CharactersGui,
    /// The equipped cosmetic outfit being edited in the wardrobe (synced to the ECS player
    /// on confirm). slot id -> cosmetic id.
    pub outfit: humanity_core::ecs::components::Outfit,
    /// reuse: a request: set when the outfit changes; the main loop rebuilds the avatar.
    pub outfit_dirty: bool,
    /// Cosmetic catalog mirror for the wardrobe UI: (id, name, slot).
    pub cosmetics_list: Vec<(String, String, String)>,
    /// The GAME character's name being edited in the showroom (v0.448). DECOUPLED from the
    /// chat profile name (`profile_name` / `user_name`): a character is a local save, not
    /// your network identity. Synced to the player's ECS Name + saved on confirm.
    pub character_name: String,
    /// Local saves as (character, home) rows, rescanned each time the picker
    /// opens. Each save is a self-custodial home plus the character in it.
    pub launcher_homes: Vec<LauncherHome>,
    /// False until the picker has scanned the saves directory this opening.
    /// Reset to false every time the picker is opened so the rows are fresh
    /// (a save made in-session shows up).
    pub launcher_homes_loaded: bool,
    /// WHO: the save name the selected character lives in ("" = the "+ New
    /// character" row). A character IS its save until the character/world file
    /// split, so its home's name is the only stable id it has today.
    pub launcher_who: String,
    /// WHERE: which kind of world the picker has selected.
    pub launcher_where_kind: LauncherWhere,
    /// WHERE, home half: the selected save name ("" = a fresh homestead).
    pub launcher_selected_world: String,
    /// WHERE, server half: the selected server's id (or the virtual row id for
    /// the connection you are live on), so the card can describe it.
    pub launcher_selected_server: Option<String>,
    /// The WHO of the last successful Enter, persisted to
    /// `AppConfig.default_character`. Play replays it with `launcher_last_world`.
    pub launcher_last_character: String,
    /// The WHERE of the last successful Enter, persisted to
    /// `AppConfig.last_world` as "home:<save name>" or "server:<id>". Empty
    /// means no pairing yet, so Play opens the picker instead of entering.
    pub launcher_last_world: String,
    /// What you wear and hold, kept under names (pages/avatar/gear.rs), persisted to `AppConfig.saved_sets`.
    pub saved_sets: Vec<humanity_systems::saved_sets::SavedSet>,
    /// A save the picker asked to load; lib.rs applies it to the live player
    /// after the world loads, then clears this.
    pub launcher_pending_load: Option<String>,
    /// One-shot signal (v0.476): Play wants the picker (the showroom in mode
    /// 0). Distinguishes "Play -> show the picker" from "Esc -> plain
    /// first-person". lib.rs only opens the showroom when this is set, then
    /// clears it -- so Esc to FPS never surfaces the picker.
    pub launcher_open_select: bool,
    /// The picker opens on somebody new: the Game page's "Make it" on the world not made yet.
    pub launcher_new_character: bool,
    /// The picture of you on Avatar (pages/avatar/picture.rs shows it, engine/portrait.rs makes it).
    pub portrait: crate::gui::pages::avatar::picture::Portrait,
}

impl Default for PlayerArea {
    fn default() -> Self {
        Self {
            save_slot: Default::default(),
            creative_mode: crate::config::PlayMode::default().allows(crate::config::Capability::FreeResources),
            skills: Vec::new(),
            practice: Default::default(),
            quests: Vec::new(),
            quests_available: Vec::new(),
            quest_learned: Vec::new(),
            quest_acts: Vec::new(),
            quest_way_shown: None,
            quest_chain_open: None,
            quest_chain: None,
            appearance: humanity_core::ecs::components::Appearance::default(),
            appearance_dirty: false,
            characters: Default::default(),
            outfit: humanity_core::ecs::components::Outfit::default(),
            outfit_dirty: false,
            cosmetics_list: Vec::new(),
            character_name: "Wanderer".to_string(),
            launcher_homes: Vec::new(),
            launcher_homes_loaded: false,
            launcher_who: String::new(),
            launcher_where_kind: LauncherWhere::Home,
            launcher_selected_world: String::new(),
            launcher_selected_server: None,
            launcher_last_character: String::new(),
            launcher_last_world: String::new(),
            saved_sets: Vec::new(),
            launcher_pending_load: None,
            launcher_open_select: false,
            launcher_new_character: false,
            portrait: Default::default(),
        }
    }
}
