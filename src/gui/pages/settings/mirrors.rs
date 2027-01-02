//! Settings > Graphics > Light and sky > Mirror reflections (2026-11-21, renderer/mirror.rs,
//! docs/design/mirrors.md): the levels from data/gui/mirror_levels.json, each with how sharp it
//! draws a mirror and the most video memory it can take, worked out from its own numbers; the
//! measured time and memory (the graphics_hint's cost line: gpu.mirror_scene, gpu.mirror_transparent,
//! cpu.mirror_scene, vram.mirror); and what the mirrors are doing this frame. The operator,
//! 2026-11-10: "I want to make sure when people change graphics settings they know what they're
//! actually changing."

use super::levels::{self, Level};
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use egui::RichText;
use humanity_core::i18n::{t, t_dyn, tf};

fn muted(ui: &mut egui::Ui, theme: &Theme, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(theme.text_muted()).size(theme.font_size_small));
}

/// Draws the Mirror reflections control.
pub(super) fn draw_mirror_reflections(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::mb_words;
    use crate::renderer::mirror as rm;
    let says = |level: &rm::MirrorLevel| {
        if level.scale <= 0.0 {
            return t("graphics.mirror_reflections_level_off").to_string();
        }
        tf(
            "graphics.mirror_reflections_level",
            &[("share", &format!("{:.0}", level.scale * 100.0)), ("side", &level.max_side.to_string()), ("memory", &mb_words(level.most_bytes()))],
        )
    };
    let all: Vec<Level> = rm::levels().iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.mirror_reflections_choice.{}", l.id)), says(l))).collect();
    let now = rm::level(&state.prefs.settings.mirror_reflections);
    let more = |ui: &mut egui::Ui| {
        // What the mirrors drew on the last frame (the engine publishes it, engine/mirrors.rs).
        if now.scale > 0.0 {
            muted(ui, theme, match rm::published_now() {
                Some((w, h)) => tf("graphics.mirror_reflections_now", &[("size", &format!("{w} x {h}")), ("memory", &mb_words(rm::reflection_bytes((w, h))))]),
                None => t("graphics.mirror_reflections_idle").to_string(),
            });
        }
    };
    let (name, tip) = (t("graphics.mirror_reflections"), "graphics.mirror_reflections_level_hint");
    if let Some(v) = levels::row(ui, theme, hint, "mirror_reflections", name, tip, &all, &now.id, more) {
        state.prefs.settings.mirror_reflections = v;
        state.prefs.settings_dirty = true;
    }
}
