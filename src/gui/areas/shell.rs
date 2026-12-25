//! Navigation, the page shell and help: one area of `GuiState`, shared by both programs (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.shell.<field>`. The area's fields, as the design's sort names them: Navigation, the page shell and help.

#[allow(unused_imports)]
use crate::gui::*;

pub struct ShellArea {
    /// The page on screen (`None`: the 3D world). Written only by the history (gui/history.rs:
    /// `go`, `go_to`, Back, Forward, the world's entry and exit), which `tests/page_change_lint.rs`
    /// holds.
    pub active_page: GuiPage,
    /// Back and Forward (navigation rung 4, docs/design/navigation.md section 10): the steps this
    /// session went through and where it is among them, in memory only. Each step remembers
    /// whether its page was opened FROM inside another, so Escape backs out of it to that page;
    /// operator 2026-05-08: "if I'm in nested pages like that esc needs to reliably take people
    /// back to the previous menu/page". The page Escape in the world brings back is its current
    /// step's.
    pub history: crate::gui::history::History,
    /// Which view the in-world chat panel shows (increment 1c): Channels /
    /// Dms / Groups / Options. Session-persistent -- Esc-close keeps it, so
    /// the panel reopens where you left off; see `IngameChatMode`.
    pub ingame_chat_mode: IngameChatMode,
    /// Show the passive bottom-left chat feed while playing (hud.rs). Toggled
    /// from the in-world panel's Options tab; persisted in AppConfig so the
    /// preference survives restarts (GUI-first configurability).
    pub hud_chat_feed_visible: bool,
    /// Max height (px) of the in-world chat panel's message list. Adjustable
    /// from the Options tab (slider); persisted in AppConfig.
    pub ingame_chat_panel_height: f32,
    /// Whether the user has completed first-run onboarding.
    pub onboarding_complete: bool,
    /// Current onboarding step (0 = welcome, 1 = server connect, 2 = identity, 3 = done; the
    /// language step, first of all, is `pages::title::language::STEP`, where a new state starts).
    pub onboarding_step: u8,
    /// Whether the first run's language step has preselected the device's language this run (it
    /// does so once, the first time it is drawn: `pages::title::language::preselect`).
    pub language_step_preselected: bool,
    /// Whether the first-run concept tour (Onboarding page) has been completed (v0.198.0): new users
    /// land on it after identity setup, and once they open the Chat from it (or skip it) this flips
    /// true; installs from before it default to true through the AppConfig migration.
    pub concept_tour_seen: bool,
    /// The controls hint (I, E, hold Alt, hold F1) was shown on the first entry into the world;
    /// it is shown once ever (AppConfig `controls_hint_shown`, gui/first_steps.rs).
    pub controls_hint_shown: bool,
    /// Where the person is in the first-five-minutes tour (AppConfig `first_minutes`).
    pub first_minutes: first_minutes::FirstMinutes,
    /// Default page to load after onboarding (Chat by default).
    pub default_page: GuiPage,
    /// The Dev page's open part, an id from `pages::dev_tab::SECTIONS` (the Dev row's items open
    /// them since navigation rung 2; the Humanity page has no parts since then).
    pub active_dev_section: String,
    /// How the top menu shows (2026-11-30, pages/menu/prefs.rs): button style, the breadcrumb's
    /// separator, which top bar, and the last room on each server. Saved in config.json.
    pub nav: crate::gui::pages::menu::prefs::NavPrefs,
    pub toasts: Vec<Toast>,
    /// Toasts queued from engine code that has no egui clock (v0.890, e.g.
    /// the F6 bookmark save in the raw input path). Drained by draw_toasts,
    /// which stamps them with the real egui time.
    pub pending_toasts: Vec<(String, ToastKind)>,
    /// Same queue for NOTICES: longer-lived Info toasts carrying something
    /// the player needs to read rather than a confirmation (the offline
    /// progression "while you were away" line). See `GuiState::notice`.
    pub pending_notices: Vec<String>,
    /// Whether a popup asking for a decision (the privacy choice, the passphrase at start, the
    /// death screen) was open on the last frame: set after each UI pass by engine/frame_ui_run.rs
    /// from gui/layers.rs `deciding`. The world's notices wait while one asks (BUG-316).
    pub decision_open: bool,
    /// Keymap reference (v0.465): true while F1 is held; shows the bindings for the current
    /// screen/mode. Loaded once from data/keymaps.ron.
    pub keymap_visible: bool,
    /// Help panel pinned OPEN by the top-right "?" button (v0.1212). F1 is a
    /// hold-to-glance; this is the sticky twin, so the panel renders when either
    /// `keymap_visible` (F1 down) or this is true. The button flips to "X" while
    /// set, and Esc clears it. Never persisted: help starts closed each run.
    pub help_panel_pinned: bool,
    /// Mirror of the OS cursor state (`EngineState::cursor_free`), written by
    /// lib.rs `reconcile_cursor` every time it derives the cursor from the
    /// flags, so GUI code can ask "can the operator actually click right
    /// now?" without touching winit. Added 2026-09-05 for the F10 sidebar's
    /// collapse tab (critic finding): under CursorGrabMode::Confined the
    /// INVISIBLE cursor still slides to the window edge on a sustained turn,
    /// so a click-sensing strip at x 0..22 would swallow the operator's next
    /// fire/interact click and pop the sidebar open mid-flight. The tab is
    /// therefore only drawn while this is true (F10 still expands it). Not
    /// authoritative: read-only for GUI code, only lib.rs writes it.
    pub cursor_free: bool,
    /// Request to quit the application.
    pub quit_requested: bool,
    /// Whether the slash commands help modal is visible.
    pub show_help_modal: bool,
    /// Whether the F12 debug console overlay is visible.
    pub debug_console_visible: bool,
    /// Ring buffer of timestamped debug log lines for the overlay.
    pub debug_log: Vec<String>,
    /// Preview opt-in: render the new two-tier nav (Reality / Sim / Tools /
    /// Settings + sub-pages) instead of the legacy single-row nav. Toggled
    /// from the [≡] / [▤] button in the nav itself. Not persisted yet so
    /// each launch starts on the legacy nav until operator picks a winner.
    pub nav_two_tier: bool,
    /// Active top-tier category id when nav_two_tier is on.
    /// One of: "reality", "sim", "tools", "settings".
    pub nav_top_category: String,
    /// Registry of help topics. Populated at startup from data/help/topics.json.
    pub help_registry: crate::gui::widgets::help_modal::HelpRegistry,
    /// The language the help topics and the Library's documents were read in (gui/texts.rs reads
    /// them again when the person chooses another).
    pub texts_language: &'static str,
    /// ID of the currently-open help topic, if any. Setting this opens the help modal.
    pub active_help_topic: Option<String>,
    /// The spec sheet open over the page (widgets/spec_sheet.rs); None when none is.
    pub spec_sheet: Option<crate::gui::widgets::spec_sheet::SpecSheet>,
    /// Map of "chain_id:step_id" -> done?. Persisted via
    /// `AppConfig::onboarding_quest_progress`, written the moment a step is
    /// ticked. (This comment claimed persistence from v0.415 until v0.1066
    /// while no such config field existed and every tick was discarded on
    /// exit; the field is real now.)
    pub onboarding_quest_progress: std::collections::HashMap<String, bool>,
    /// The Avatar page's section to open at (one of pages/avatar/layout.rs `SECTIONS`), set by
    /// `GuiState::go_avatar_at` and taken by the page's next frame: its column is the one shown when
    /// the columns go one at a time, and its column scrolls to it when they stand side by side.
    pub avatar_focus: Option<&'static str>,
    /// The Your home page's part to open at (a widget's id, or one of Your things' sections as
    /// "things/" and one of pages/your_home/layout.rs `THINGS`), set by `GuiState::go_your_home_at` and taken by the
    /// page's next frame, which scrolls there and outlines it a moment.
    pub your_home_focus: Option<&'static str>,
    /// The Colony page's card to open at (one of pages/colony.rs `KINDS`), set by `GuiState::go_colony_at` and
    /// taken the same way.
    pub colony_focus: Option<&'static str>,
}

impl Default for ShellArea {
    fn default() -> Self {
        Self {
            active_page: GuiPage::Title,
            history: Default::default(),
            ingame_chat_mode: IngameChatMode::Channels,
            hud_chat_feed_visible: true,
            ingame_chat_panel_height: 160.0,
            onboarding_complete: false,
            onboarding_step: crate::gui::pages::title::language::STEP,
            language_step_preselected: false,
            concept_tour_seen: false,
            controls_hint_shown: false,
            first_minutes: first_minutes::FirstMinutes::default(),
            default_page: GuiPage::Title,
            active_dev_section: crate::gui::pages::dev_tab::FIRST_SECTION.to_string(),
            nav: Default::default(),
            toasts: Vec::new(),
            pending_toasts: Vec::new(),
            pending_notices: Vec::new(),
            decision_open: false,
            keymap_visible: false,
            help_panel_pinned: false,
            cursor_free: false,
            quit_requested: false,
            show_help_modal: false,
            debug_console_visible: false,
            debug_log: Vec::new(),
            nav_two_tier: true,
            nav_top_category: "reality".to_string(),
            help_registry: crate::gui::widgets::help_modal::HelpRegistry::new(),
            texts_language: "en",
            active_help_topic: None,
            spec_sheet: None,
            onboarding_quest_progress: std::collections::HashMap::new(),
            avatar_focus: None,
            your_home_focus: None,
            colony_focus: None,
        }
    }
}
