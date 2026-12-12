//! The Cheats page (2026-12-11, docs/design/cheats.md): every cheat in one place.
//!
//! The operator, on the top menu's new order: "Let's add a dedicated cheats button between dev and
//! settings. That way we can trim some of the stuff from dev that's mostly just cheats. Like
//! teleportation, immortality, no clipping, spawning items, whatever."
//!
//! WHAT IT HOLDS. The cheats switch (`Theme::cheats_enabled`, its one control: it was Settings >
//! Animations > Developer cheats until this page came) and the play mode the cheats need, with a
//! button to where the mode is chosen (Settings > Gameplay).
//!
//! THE GATE. A cheat works while the play mode grants it AND the switch is on
//! (`GuiState::dev_cheats_active`). While it does not, the page still shows every control in its
//! place, greyed, opening to say why (`widgets::unavailable`): never hidden silently.
//!
//! The switch saves itself: the page asks for the theme file to be written at the frame's end
//! (`GuiState::pending_theme_save`, engine/frame_tail.rs), never from inside the page, so a test
//! that clicks it never writes the data folder.

use egui::{RichText, ScrollArea};
use humanity_core::i18n::{t, tf};

use crate::config::{Capability, PlayMode};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;

/// A play mode's name, in words.
pub fn mode_words(mode: PlayMode) -> &'static str {
    match mode {
        PlayMode::Normal => t("play_mode.normal"),
        PlayMode::Creative => t("play_mode.creative"),
        PlayMode::Dev => t("play_mode.dev"),
    }
}

/// Why the cheats cannot be used right now, in words, or `None` when they can: the play mode
/// first (the real blocker on a game not in Dev), then the switch.
pub fn unavailable_reason(state: &GuiState, theme: &Theme) -> Option<String> {
    if !state.settings.play_mode.allows(Capability::DevTools) {
        return Some(tf("cheats.need_dev_mode", &[("mode", &mode_words(state.settings.play_mode))]));
    }
    if !theme.cheats_enabled {
        return Some(t("cheats.switched_off").to_string());
    }
    None
}

pub fn draw(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState) {
    // The switch is edited on a copy and written back after the panel, so the panel can read the
    // theme for its looks while the switch changes.
    let mut on = theme.cheats_enabled;
    {
        let theme: &Theme = theme;
        ctx.root_ui(|root| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.spacing_md))
                .show(root, |ui| {
                    // A finger's flick keeps the page going (widgets/fling.rs).
                    let reduce = state.settings.reduce_motion;
                    widgets::fling::vertical(ui, "cheats_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                        ui.label(RichText::new(t("cheats.title")).size(theme.font_size_title).color(theme.text_primary()));
                        ui.label(RichText::new(t("cheats.intro")).size(theme.font_size_small).color(theme.text_muted()));
                        ui.add_space(theme.spacing_sm);
                        draw_switch_card(ui, theme, &mut on);
                        ui.add_space(theme.spacing_sm);
                        draw_mode_card(ui, theme, state);
                    });
                });
        });
    }
    if on != theme.cheats_enabled {
        theme.cheats_enabled = on;
        state.pending_theme_save = true;
        ctx.request_repaint();
    }
}

/// The cheats switch, and whether the cheats are on now.
fn draw_switch_card(ui: &mut egui::Ui, theme: &Theme, on: &mut bool) {
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("cheats.switch_heading")).size(theme.font_size_body).strong().color(theme.text_primary()));
        with_hint(ui, "cheats.switch_hint", |ui| widgets::toggle(ui, theme, t("cheats.switch"), on));
    });
}

/// The play mode this game plays in, what the cheats need of it, and the way to change it.
fn draw_mode_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("cheats.mode_heading")).size(theme.font_size_body).strong().color(theme.text_primary()));
        let mode = state.settings.play_mode;
        ui.label(RichText::new(tf("cheats.mode_now", &[("mode", &mode_words(mode))])).size(theme.font_size_body).color(theme.text_secondary()));
        ui.label(RichText::new(t("cheats.mode_explained")).size(theme.font_size_small).color(theme.text_muted()));
        if widgets::Button::secondary(t("cheats.change_mode")).hint("cheats.change_mode_hint").show(ui, theme) {
            state.go_to(crate::gui::history::Place::settings(crate::gui::SettingsCategory::Gameplay), crate::gui::How::From);
        }
        match unavailable_reason(state, theme) {
            Some(why) => ui.label(RichText::new(why).size(theme.font_size_small).color(theme.warning())),
            None => ui.label(RichText::new(t("cheats.ready")).size(theme.font_size_small).color(theme.success())),
        };
    });
}
