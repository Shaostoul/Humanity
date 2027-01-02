//! Settings > Graphics > Light and sky > Surface reflections (2026-12-22, renderer/reflect.rs,
//! renderer/room_capture.rs, docs/design/renderer-roadmap.md section 4): the levels from
//! data/gui/reflection_levels.json, each with what shows in a glossy thing and the video memory its rooms'
//! pictures take, worked out from its own numbers; the measured time and memory (the graphics_hint's cost
//! line); and how many rooms have a picture this frame.

use super::levels::{self, Level};
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};

fn muted(ui: &mut egui::Ui, theme: &Theme, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(theme.text_muted()).size(theme.font_size_small));
}

/// Draws the Surface reflections control.
pub(super) fn draw_surface_reflections(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::mb_words;
    use crate::renderer::{reflect, room_capture};
    let says = |level: &reflect::ReflectionLevel| {
        if !level.on {
            t("graphics.surface_reflections_level_off").to_string()
        } else if level.rooms == 0 {
            t("graphics.surface_reflections_level_bare").to_string()
        } else {
            tf(
                "graphics.surface_reflections_level",
                &[("rooms", &level.rooms.to_string()), ("side", &level.side.to_string()), ("memory", &mb_words(room_capture::bytes(level.side, level.rooms)))],
            )
        }
    };
    let all: Vec<Level> =
        reflect::levels().iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.surface_reflections_choice.{}", l.id)), says(l))).collect();
    let now = state.prefs.settings.surface_reflections.clone();
    let more = |ui: &mut egui::Ui| {
        // What the last frame in the world had (renderer/reflect.rs publishes it).
        if reflect::level(&now).rooms > 0 {
            muted(ui, theme, tf("graphics.surface_reflections_now", &[("rooms", &reflect::rooms_now().to_string())]));
        }
    };
    let (name, tip) = (t("graphics.surface_reflections"), "graphics.surface_reflections_level_hint");
    if let Some(v) = levels::row(ui, theme, hint, "surface_reflections", name, tip, &all, &now, more) {
        state.prefs.settings.surface_reflections = v;
        state.prefs.settings_dirty = true;
    }
}
