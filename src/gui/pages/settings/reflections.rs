//! Settings > Graphics > Light and sky > Surface reflections (2026-12-22, renderer/reflect.rs,
//! renderer/room_capture.rs, docs/design/renderer-roadmap.md section 4): the levels from
//! data/gui/reflection_levels.json, each with what shows in a glossy thing and the video memory its rooms'
//! pictures take, worked out from its own numbers; the measured time and memory (the graphics_hint's cost
//! line); and how many rooms have a picture this frame.

use super::graphics::graphics_hint;
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};

fn muted(ui: &mut egui::Ui, theme: &Theme, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(theme.text_muted()).size(theme.font_size_small));
}

/// Draws the Surface reflections control.
pub(super) fn draw_surface_reflections(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    use crate::renderer::bounced_light_detail::mb_words;
    use crate::renderer::{reflect, room_capture};
    ui.label(RichText::new(t("graphics.surface_reflections")).color(theme.text_secondary()).strong());
    crate::gui::widgets::fitted_grid("surface_reflection_levels", 2, ui).show(ui, |ui| {
        for level in reflect::levels() {
            let sel = state.prefs.settings.surface_reflections == level.id;
            let name = t_dyn(&format!("graphics.surface_reflections_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.surface_reflections_level_hint").clicked() && !sel {
                state.prefs.settings.surface_reflections = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            let words = if !level.on {
                t("graphics.surface_reflections_level_off").to_string()
            } else if level.rooms == 0 {
                t("graphics.surface_reflections_level_bare").to_string()
            } else {
                tf(
                    "graphics.surface_reflections_level",
                    &[("rooms", &level.rooms.to_string()), ("side", &level.side.to_string()), ("memory", &mb_words(room_capture::bytes(level.side, level.rooms)))],
                )
            };
            muted(ui, theme, words);
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "surface_reflections");
    // What the last frame in the world had (renderer/reflect.rs publishes it).
    if reflect::level(&state.prefs.settings.surface_reflections).rooms > 0 {
        muted(ui, theme, tf("graphics.surface_reflections_now", &[("rooms", &reflect::rooms_now().to_string())]));
    }
}
