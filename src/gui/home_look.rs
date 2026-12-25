//! Looking round a copy of a home, as the person sees it (the home showcase, docs/design/home-showcase.md): the card on the
//! Your home page that opens one, and what the game keeps of it (`GuiState.homes.look`). What a button asks for is done by
//! engine/home_look.rs.

use egui::RichText;
use glam::Vec3;
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::GameAction;
use humanity_systems::home_copy::HomeCopy;
use humanity_systems::persistence::{SaveSlot, WorldSave};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

/// What a button or the key asks of engine/home_look.rs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Look round a copy of your own home, made now.
    Mine,
    /// Look round the example home.
    Example,
    /// Go back to where you were.
    Back,
}

/// The copy looked round, and what was asked.
#[derive(Default)]
pub struct HomeLook {
    pub ask: Option<Ask>,
    /// The copy looked round now.
    pub now: Option<Looking>,
    /// Your own world on its way back, until it stands again.
    pub returning: Option<Back>,
}

/// A copy being looked round, and the way back.
pub struct Looking {
    pub copy: HomeCopy,
    /// Tells this look from the last one.
    pub n: u64,
    pub back: Back,
}

/// The world left behind, kept in memory.
pub struct Back {
    pub slot: SaveSlot,
    pub save: WorldSave,
    /// Where the player stood, ship metres.
    pub at: Vec3,
    /// The world picked on the Avatar page, and whether it was played alone.
    pub pairing: String,
    pub solo: bool,
}

impl HomeLook {
    /// The slot of the copy looked round now: it goes before the world picked on the Avatar page (engine/save_slot.rs `wanted`).
    pub fn slot(&self) -> Option<SaveSlot> {
        self.now.as_ref().map(|l| SaveSlot::Shown { n: l.n })
    }

    /// The HUD's two lines while a copy is looked round: whose, and the key back.
    pub fn hud_lines(&self, keys: &str) -> Option<(String, String)> {
        self.now.as_ref().map(|l| (tf("home_look.looking", &[("name", &l.copy.name)]), tf("home_look.key_back", &[("key", &keys)])))
    }
}

/// The card on the Your home page: a copy of your own home to walk through, or the example's.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let mut ask = None;
    // A home is walked through from inside the world, once it is there.
    let ready = state.world.world_entered && state.build.ship_structure.is_some();
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        if !widgets::section_disclosure(ui, theme, ("homes_sec", "show"), t("home_look.title"), None) { // i18n-exempt: a section id, never shown
            return;
        }
        if let Some(l) = &state.homes.look.now {
            ui.label(RichText::new(tf("home_look.looking", &[("name", &l.copy.name)])).size(theme.font_size_body).color(theme.text_primary()));
            widgets::body_hint(ui, theme, t("home_look.nothing_kept"));
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary(t("home_look.back")).hint("home_look.back_hint").show(ui, theme) {
                ask = Some(Ask::Back);
            }
            return;
        }
        widgets::body_hint(ui, theme, t("home_look.intro"));
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("home_look.mine")).hint("home_look.mine_hint").disabled(!ready).show(ui, theme) {
                ask = Some(Ask::Mine);
            }
            if widgets::Button::secondary(t("home_look.example")).hint("home_look.example_hint").disabled(!ready).show(ui, theme) {
                ask = Some(Ask::Example);
            }
        });
        if !ready {
            widgets::body_hint(ui, theme, t("home_look.play_first"));
        }
    });
    ui.add_space(theme.spacing_sm);
    if ask.is_some() {
        state.homes.look.ask = ask;
        state.enter_world();
    }
}

/// The key's words, for the HUD's line.
pub fn keys(state: &GuiState) -> String {
    state.prefs.keybinds.key_words(GameAction::GoBackHome)
}
