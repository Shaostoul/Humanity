//! The Theme page's Movement: what moves in the app and how fast, and the alert when you are hit.
//!
//! One switch for all of it, then each on its own. Reduce motion (docs/design/navigation-redesign.md,
//! 11.5) is the stronger one, for a person whom movement makes ill: it is in Settings too.

use humanity_core::i18n::t;

use super::rows::{size, Look};
use crate::gui::theme::{anim, attack, Theme};
use crate::gui::widgets::{self, with_hint, Button};
use crate::gui::GuiState;

/// Draw the part. True when a value was changed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &mut Theme, state: &mut GuiState) -> bool {
    let look = Look::of(theme);
    // The controls are drawn in a copy of the look, so each can hold one of the theme's own values open.
    let drawn = theme.clone();
    let mut changed = false;

    look.card(ui, t("theme_page.movement.master"), t("theme_page.movement.master_note"), |ui| {
        changed |= with_hint(ui, "theme_page.movement.enabled_hint", |ui| widgets::toggle(ui, &drawn, t("theme_page.movement.enabled"), &mut theme.animations_enabled));
        if with_hint(ui, "settings.reduce_motion_hint", |ui| widgets::toggle(ui, &drawn, t("settings.reduce_motion"), &mut state.prefs.settings.reduce_motion)) {
            state.prefs.settings_dirty = true;
        }
        look.note(ui, t("settings.reduce_motion_note"));
        // How far a hit moves the picture in the world (engine/hit_feel.rs). A person's own, not the look's.
        if with_hint(ui, "theme_page.controls.slider_hint", |ui| widgets::labeled_slider(ui, &drawn, t("theme_page.movement.camera_shake"), &mut state.prefs.settings.camera_shake, 0.0..=1.0)) {
            state.prefs.settings_dirty = true;
        }
        look.note(ui, t("theme_page.movement.camera_shake_note"));
    });

    look.card(ui, t("theme_page.movement.separator"), "", |ui| {
        changed |= style_picker(ui, &drawn, &mut theme.nav_separator_animation);
        changed |= with_hint(ui, "theme_page.controls.slider_hint", |ui| widgets::labeled_slider(ui, &drawn, t("theme_page.movement.speed"), &mut theme.nav_separator_animation_speed, size("nav_separator_animation_speed")));
        look.note(ui, t("theme_page.movement.separator_speed_note"));
    });

    look.card(ui, t("theme_page.movement.border"), "", |ui| {
        changed |= style_picker(ui, &drawn, &mut theme.nav_active_border_animation);
    });

    look.card(ui, t("theme_page.movement.attack"), t("theme_page.movement.attack_note"), |ui| {
        changed |= picker(ui, &drawn, &mut theme.attack_indicator_style, &[
            (attack::NONE, t("theme_page.movement.attack_none"), "theme_page.movement.attack_none_hint"),
            (attack::PULSE_RED, t("theme_page.movement.attack_pulse_red"), "theme_page.movement.attack_pulse_red_hint"),
            (attack::PULSE_YELLOW, t("theme_page.movement.attack_pulse_yellow"), "theme_page.movement.attack_pulse_yellow_hint"),
            (attack::FLASH_WHITE, t("theme_page.movement.attack_flash_white"), "theme_page.movement.attack_flash_white_hint"),
            (attack::BORDER_ONLY, t("theme_page.movement.attack_solid"), "theme_page.movement.attack_solid_hint"),
        ]);
        changed |= with_hint(ui, "theme_page.controls.slider_hint", |ui| widgets::labeled_slider(ui, &drawn, t("theme_page.movement.speed"), &mut theme.attack_indicator_speed, size("attack_indicator_speed")));
        look.note(ui, t("theme_page.movement.attack_speed_note"));
        changed |= with_hint(ui, "theme_page.controls.slider_hint", |ui| widgets::labeled_slider(ui, &drawn, t("theme_page.movement.attack_glow"), &mut theme.attack_glow_alpha, size("attack_glow_alpha")));
        look.note(ui, t("theme_page.movement.attack_glow_note"));
        changed |= with_hint(ui, "theme_page.controls.slider_hint", |ui| widgets::labeled_slider(ui, &drawn, t("theme_page.movement.attack_glow_depth"), &mut theme.attack_glow_depth, size("attack_glow_depth")));
        look.note(ui, t("theme_page.movement.attack_glow_depth_note"));
        // The same alert a hit raises, on the same clock (gui/attack_alert.rs, BUG-569).
        if Button::secondary(t("theme_page.movement.test_attack")).hint("theme_page.movement.test_attack_hint").show(ui, &drawn) {
            crate::gui::attack_alert::hit(&mut state.acting);
        }
    });
    changed
}

/// How a moving edge moves: off, still, through the colours, or in and out.
fn style_picker(ui: &mut egui::Ui, theme: &Theme, value: &mut u8) -> bool {
    picker(ui, theme, value, &[
        (anim::OFF, t("theme_page.movement.style_off"), "theme_page.movement.style_off_hint"),
        (anim::SOLID, t("theme_page.movement.style_solid"), "theme_page.movement.style_solid_hint"),
        (anim::RGB_CYCLE, t("theme_page.movement.style_rgb_cycle"), "theme_page.movement.style_rgb_cycle_hint"),
        (anim::PULSE, t("theme_page.movement.style_pulse"), "theme_page.movement.style_pulse_hint"),
    ])
}

/// A row of buttons, one for each choice (its value, its words, its hint's key); true when another was
/// chosen.
fn picker(ui: &mut egui::Ui, theme: &Theme, value: &mut u8, choices: &[(u8, &str, &'static str)]) -> bool {
    let before = *value;
    widgets::settings_row(ui, theme, t("theme_page.movement.style"), |ui| {
        for (code, words, hint) in choices {
            if Button::secondary(words).hint(hint).active(before == *code).show(ui, theme) {
                *value = *code;
            }
        }
    });
    *value != before
}
