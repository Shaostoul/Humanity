//! THE GRAPHICS SETTINGS PEOPLE ASK FOR (2027-01-01, docs/design/settings-page.md, section 7): how bright, the shadows,
//! the grass, the water, how far one sees and how smooth the edges are, beside a picture of the world with a line to drag:
//! as it is at the left, another choice at the right. The picture is of the one the pointer was on last. They stand here
//! and not in the groups below, so a setting is in one place.

use egui::{Align, Layout, RichText, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};
use serde_json::{json, Value};

use super::graphics::{draw_anti_aliasing, draw_clear_water, draw_local_shadows, graphics_hint};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, setting_preview};
use crate::gui::{GuiState, HintDisplay};

/// The rows and the picture stand beside each other from this width on, in points.
const BESIDE: f32 = 900.0;

/// The everyday settings the picture beside them can show ([`other`]).
pub(super) const PICTURED: [&str; 5] = ["local_shadows", "grass_density", "clear_water", "render_distance", "anti_aliasing"];

pub(super) fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    widgets::named_rows::heading(ui, theme, t("graphics.everyday"));
    ui.add_space(theme.spacing_sm);
    let room = ui.available_width();
    if room < BESIDE {
        rows(ui, theme, state, hint);
        ui.add_space(theme.spacing_md);
        picture(ui, theme, state);
        return;
    }
    ui.horizontal_top(|ui| {
        let wide = (room * 0.58).round();
        ui.allocate_ui_with_layout(Vec2::new(wide, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(wide);
            rows(ui, theme, state, hint);
        });
        ui.add_space(theme.spacing_md);
        ui.vertical(|ui| picture(ui, theme, state));
    });
}

fn rows(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    // How bright (2026-12-22, renderer/exposure.rs).
    let stops = crate::renderer::exposure::MAX_STOPS;
    if widgets::labeled_slider(ui, theme, t("graphics.brightness_stops"), &mut state.prefs.settings.brightness_stops, -stops..=stops) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "brightness_stops");
    looked_at(ui, state, "local_shadows", |ui, state| draw_local_shadows(ui, theme, state, hint));
    looked_at(ui, state, "grass_density", |ui, state| {
        // Exactly 0 can be typed in its box, which is none at all.
        if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_density"), &mut state.prefs.settings.grass_density, humanity_terrain::grass::GRASS_COVER_MIN..=humanity_terrain::grass::GRASS_COVER_MAX, humanity_terrain::grass::GRASS_COVER_MAX, 0.02) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "grass_density");
    });
    looked_at(ui, state, "clear_water", |ui, state| draw_clear_water(ui, theme, state, hint));
    looked_at(ui, state, "render_distance", |ui, state| {
        if widgets::labeled_slider(ui, theme, t("graphics.render_distance"), &mut state.prefs.settings.render_distance, 50.0..=2000.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "render_distance");
    });
    looked_at(ui, state, "anti_aliasing", |ui, state| draw_anti_aliasing(ui, theme, state, hint));
}

/// A setting's line; while the pointer is on it the picture is of it.
fn looked_at(ui: &mut Ui, state: &mut GuiState, id: &'static str, draw: impl FnOnce(&mut Ui, &mut GuiState)) {
    let line = ui.scope(|ui| draw(ui, state)).response.rect;
    if ui.rect_contains_pointer(line) {
        state.prefs.settings.looked_at = id;
    }
}

/// What the picture shows at its right: the setting's name, the other choice, and what each side is called.
fn other(state: &GuiState) -> (&'static str, &'static str, Value, String, String) {
    let s = &state.prefs.settings;
    let level = |id: &str, now: &str, other: &str| {
        let name = |l: &str| t_dyn(&format!("graphics.{id}_choice.{l}")).to_string();
        (json!(other), name(now), name(other))
    };
    let off_or = |id: &str, now: &str, most: &str| level(id, now, if now == "off" { most } else { "off" });
    let (id, (value, now, other)) = match s.looked_at {
        "grass_density" => {
            let (words, other) = (|v: f32| format!("{v:.1}"), if s.grass_density > 0.0 { 0.0_f32 } else { 1.0 });
            ("grass_density", (json!(other), words(s.grass_density), words(other)))
        }
        "clear_water" => ("clear_water", off_or("clear_water", &s.clear_water, "full")),
        "render_distance" => {
            let (words, other) = (|v: f32| format!("{v:.0} m"), if s.render_distance > 400.0 { 150.0_f32 } else { 1500.0 });
            ("render_distance", (json!(other), words(s.render_distance), words(other)))
        }
        "anti_aliasing" => ("anti_aliasing", off_or("anti_aliasing", &s.anti_aliasing, "temporal")),
        _ => ("local_shadows", off_or("local_shadows", &s.local_shadows, "full")),
    };
    (id, t_dyn(&format!("graphics.{id}")), value, now, other)
}

fn picture(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let (id, name, value, now, other) = other(state);
    ui.label(RichText::new(name).color(theme.text_primary()).strong());
    let now = tf("graphics.everyday_now", &[("level", &now)]);
    let wide = ui.available_width();
    setting_preview::show(ui, theme, state, wide, &setting_preview::Ask { change: &[(id, value)], now: &now, other: &other });
}
