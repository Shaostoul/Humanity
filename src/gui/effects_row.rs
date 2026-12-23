//! The effects row's panel and its card on the Dev page (2026-12-22, docs/design/visual-effects.md
//! section 3a; the row itself is engine/effects_row.rs).
//!
//! The use key at a stand opens the panel. Its controls change that effect while it runs, on its
//! three stands and everywhere else in the game it plays; Save writes the change into
//! `data/particles.ron`, notes and all, and Put back throws it away. Walking still works with the
//! panel open, and leaving the stand closes it.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use super::theme::Theme;
use super::widgets::{self, with_hint, Button, Hint};
use super::GuiState;
use crate::renderer::particles::EmitterDef;

/// The stand whose panel is open.
pub struct OpenStand {
    pub effect: String,
    /// Which of the rows.
    pub row: usize,
    /// "Fire, as it is".
    pub name: String,
    /// The effect as it is now: the panel's controls write it, and the engine puts it on screen.
    pub def: EmitterDef,
    /// The effect as the file has it, which the sliders' ranges are measured from.
    pub file: EmitterDef,
    /// Its stands show it smaller or thinner than the game does.
    pub shown_smaller: bool,
    /// It differs from the file.
    pub changed: bool,
    pub gpu_ms: Option<f32>,
    pub cpu_ms: f32,
    /// How many of its particles are in the air on this stand.
    pub alive: usize,
    /// What Save or Put back did.
    pub note: String,
}

/// What the panel or the Dev page asks of the engine.
#[derive(Clone, Debug, PartialEq)]
pub enum RowAsk {
    Save(String),
    PutBack(String),
    GoThere,
}

/// The row, as the interface keeps it. Whether it is there at all is a setting, `settings.effects_row`.
#[derive(Default)]
pub struct EffectsRowState {
    pub stopped: bool,
    /// There is a street outside the player's own plot for it to stand on.
    pub here: bool,
    /// The crosshair's line at a stand in reach.
    pub prompt: String,
    pub open: Option<OpenStand>,
    pub asks: Vec<RowAsk>,
    /// How many effects there are, and what all their stands cost a frame.
    pub effects: usize,
    pub total_cpu_ms: f32,
    pub total_gpu_ms: Option<f32>,
}

/// A number slider's top: four times what the file has, and never less than `least`, so every
/// effect's slider has room both ways whatever its size.
fn top(file: f32, least: f32) -> f32 {
    (file * 4.0).max(least)
}

/// Change `pair` (the least and the most of a range) by its most, keeping the two in proportion.
fn stretch(lo: &mut f32, hi: &mut f32, to: f32) {
    *lo = if *hi > 1.0e-6 { *lo * to / *hi } else { to };
    *hi = to;
}

/// The controls of one effect.
fn controls(ui: &mut egui::Ui, theme: &Theme, d: &mut EmitterDef, file: &EmitterDef) {
    let row = |ui: &mut egui::Ui, label: &'static str, hint: &'static str, v: &mut f32, lo: f32, hi: f32| {
        with_hint(ui, hint, |ui| widgets::labeled_slider_entry(ui, theme, t(label), v, lo..=hi, hi * 10.0, (hi - lo) / 400.0))
    };
    if d.burst > 0 {
        let mut n = d.burst as f32;
        if row(ui, "effects_row.amount", "effects_row.amount_burst_hint", &mut n, 0.0, top(file.burst as f32, 40.0)) {
            d.burst = n.round().max(1.0) as usize;
            d.max_particles = d.max_particles.max(d.burst);
        }
    } else if row(ui, "effects_row.amount", "effects_row.amount_hint", &mut d.spawn_rate, 0.0, top(file.spawn_rate, 40.0)) {
        // Room for as many as that rate keeps in the air, or more of them would never show.
        d.max_particles = d.max_particles.max((d.spawn_rate * d.lifetime_max).ceil() as usize);
    }
    row(ui, "effects_row.size_start", "effects_row.size_start_hint", &mut d.size_start, 0.0, top(file.size_start.max(file.size_end), 0.05));
    row(ui, "effects_row.size_end", "effects_row.size_end_hint", &mut d.size_end, 0.0, top(file.size_start.max(file.size_end), 0.05));
    let mut speed = d.speed_max;
    if row(ui, "effects_row.speed", "effects_row.speed_hint", &mut speed, 0.0, top(file.speed_max, 1.0)) {
        stretch(&mut d.speed_min, &mut d.speed_max, speed);
    }
    let mut life = d.lifetime_max;
    if row(ui, "effects_row.life", "effects_row.life_hint", &mut life, 0.05, top(file.lifetime_max, 1.0)) {
        stretch(&mut d.lifetime_min, &mut d.lifetime_max, life);
    }
    row(ui, "effects_row.spread", "effects_row.spread_hint", &mut d.spread_angle_deg, 0.0, 180.0);
    signed(ui, theme, "effects_row.rise", "effects_row.rise_hint", &mut d.gravity.y, 12.0);
    signed(ui, theme, "effects_row.wind", "effects_row.wind_hint", &mut d.gravity.x, 6.0);
    row(ui, "effects_row.light", "effects_row.light_hint", &mut d.emissive, 0.0, 12.0);
    color(ui, theme, "effects_row.color_start", "effects_row.color_start_hint", &mut d.color_start);
    color(ui, theme, "effects_row.color_end", "effects_row.color_end_hint", &mut d.color_end);
    with_hint(ui, "effects_row.additive_hint", |ui| widgets::toggle(ui, theme, t("effects_row.additive"), &mut d.blend_additive));
}

/// A slider that goes both ways from nothing.
fn signed(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, v: &mut f32, most: f32) {
    with_hint(ui, hint, |ui| widgets::labeled_slider_entry(ui, theme, t(label), v, -most..=most, most * 4.0, most / 200.0));
}

fn color(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, c: &mut [f32; 4]) {
    widgets::settings_row(ui, theme, t(label), |ui| {
        // A copy, taken only when the person changed it: the button's round trip through its own
        // colour space moves the numbers a little by itself (the Planet Tuner met this first).
        let mut edited = *c;
        if ui.color_edit_button_rgba_unmultiplied(&mut edited).hint(hint).changed() {
            *c = edited;
        }
    });
}

/// Thousandths of a second, to the hundredth, and "under 0.01" below that: a sign must not claim an
/// effect costs nothing, nor change every second for a difference nobody can use.
pub(crate) fn ms_words(ms: f32) -> String {
    if ms < 0.01 { t("effects_row.under").to_string() } else { format!("{ms:.2}") }
}

/// "0.03 ms on the graphics card, 0.01 ms on the processor".
fn cost_words(gpu_ms: Option<f32>, cpu_ms: f32) -> String {
    let cpu = ms_words(cpu_ms);
    match gpu_ms {
        Some(gpu) => tf("effects_row.cost", &[("gpu", &ms_words(gpu)), ("cpu", &cpu)]),
        None => tf("effects_row.cost_cpu", &[("cpu", &cpu)]),
    }
}

/// The open stand's panel, over the world.
pub fn draw_panel(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let row = &mut state.world_dev.effects_row;
    let Some(o) = &mut row.open else { return };
    let (mut close, mut ask) = (false, None);
    let small = |text: String| RichText::new(text).size(theme.font_size_small).color(theme.text_muted());
    crate::gui::layers::area(ctx, egui::Id::unique("effects_row_panel"), crate::gui::layers::Layer::PageFloat)
        .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-12.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(380.0_f32.min(ctx.content_rect().width() - 48.0));
                ui.label(RichText::new(&o.name).size(theme.font_size_heading).strong().color(theme.accent()));
                ui.label(small(tf("effects_row.in_the_air", &[("n", &o.alive)])));
                ui.label(small(cost_words(o.gpu_ms, o.cpu_ms)));
                if o.shown_smaller {
                    ui.label(small(t("effects_row.shown_smaller").to_string()));
                }
                ui.add_space(theme.spacing_xs);
                let room = (ctx.content_rect().height() - 260.0).max(160.0);
                // Its full height at once (`min_scrolled_height`): left to the space under its own top, a
                // panel anchored by its middle grows for several frames, and its buttons with it.
                egui::ScrollArea::vertical().id_salt("effects_row_controls").max_height(room).min_scrolled_height(room).show(ui, |ui| controls(ui, theme, &mut o.def, &o.file));
                ui.add_space(theme.spacing_xs);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(o.changed, |ui| {
                        if Button::primary(t("effects_row.save")).hint("effects_row.save_hint").show(ui, theme) {
                            ask = Some(RowAsk::Save(o.effect.clone()));
                        }
                        if Button::secondary(t("effects_row.put_back")).hint("effects_row.put_back_hint").show(ui, theme) {
                            ask = Some(RowAsk::PutBack(o.effect.clone()));
                        }
                    });
                    stop_button(ui, theme, &mut row.stopped);
                    if Button::secondary(t("common.close")).hint("effects_row.close_hint").show(ui, theme) {
                        close = true;
                    }
                });
                if !o.note.is_empty() {
                    ui.label(small(o.note.clone()));
                }
            });
        });
    row.asks.extend(ask);
    if close {
        row.open = None;
    }
}

/// Stop them all, or start them again.
fn stop_button(ui: &mut egui::Ui, theme: &Theme, stopped: &mut bool) {
    let (words, hint) = if *stopped { ("effects_row.start_all", "effects_row.start_all_hint") } else { ("effects_row.stop_all", "effects_row.stop_all_hint") };
    if Button::secondary(t(words)).hint(hint).show(ui, theme) {
        *stopped = !*stopped;
    }
}

/// The Dev page's card: show the row, stop it, go to it, and what it costs.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (row, prefs) = (&mut state.world_dev.effects_row, &mut state.prefs);
    let mut go = false;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("effects_row.title")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("effects_row.desc")).size(theme.font_size_small).color(theme.text_muted()));
        if with_hint(ui, "effects_row.show_hint", |ui| widgets::toggle(ui, theme, t("effects_row.show"), &mut prefs.settings.effects_row)) {
            prefs.settings_dirty = true;
        }
        if !prefs.settings.effects_row {
            return;
        }
        if !row.here {
            ui.label(RichText::new(t("effects_row.not_here")).size(theme.font_size_small).color(theme.text_muted()));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("effects_row.go")).hint("effects_row.go_hint").show(ui, theme) {
                row.asks.push(RowAsk::GoThere);
                go = true;
            }
            stop_button(ui, theme, &mut row.stopped);
        });
        if row.effects > 0 {
            let words = tf("effects_row.totals", &[("n", &row.effects), ("cost", &cost_words(row.total_gpu_ms, row.total_cpu_ms))]);
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
        }
    });
    if go {
        state.enter_world();
    }
}

#[cfg(test)]
#[path = "effects_row_tests.rs"]
mod tests;
