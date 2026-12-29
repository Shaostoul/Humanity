//! The flood hall's panel (2026-12-24, docs/design/water-effects.md, section 6; the hall itself is engine/flood_hall.rs): how much
//! things weigh in it, a pipe that bursts, a drain that opens, and what of its water is simplified.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use super::theme::Theme;
use super::widgets::{self, with_hint, Button};
use crate::gui::effects_row::ms_words;

/// The hall, as the interface keeps it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloodPanel {
    /// The hall stands on the street.
    pub stands: bool,
    pub open: bool,
    /// How much things are to weigh in it, 0 to 1 of what they do on Earth; the ring takes a while to get there.
    pub weight: f32,
    /// How much they do now.
    pub now: f32,
    pub pipe: bool,
    pub drain: bool,
    /// Another number: the water is put back as it began.
    pub again: u32,
    /// It stops and starts by itself, as its file says.
    pub by_itself: bool,
    /// What working its water out costs a frame.
    pub gpu_ms: Option<f32>,
    /// What is simplified, in words with this water's own numbers.
    pub simplified: String,
}

impl FloodPanel {
    /// As it is at first: floating with the ring at rest, or (Reduce motion) lying still under its full weight.
    pub fn begin(&mut self, still: bool) {
        *self = Self {
            open: self.open,
            weight: if still { 1.0 } else { 0.0 },
            by_itself: !still,
            again: self.again.wrapping_add(1),
            simplified: std::mem::take(&mut self.simplified),
            ..Default::default()
        };
    }
}

/// The panel, over the world.
pub fn draw_panel(ctx: &egui::Context, theme: &Theme, p: &mut FloodPanel, still: bool) {
    let small = |text: &str| RichText::new(text).size(theme.font_size_small).color(theme.text_muted());
    crate::gui::layers::area(ctx, egui::Id::unique("flood_hall_panel"), crate::gui::layers::Layer::PageFloat).anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-12.0, 0.0)).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            ui.set_width(380.0_f32.min(ctx.content_rect().width() - 48.0));
            ui.label(RichText::new(t("flood_hall.title")).size(theme.font_size_heading).strong().color(theme.accent()));
            ui.label(small(t("flood_hall.desc")));
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(tf("flood_hall.now", &[("percent", &((p.now * 100.0).round() as i32))])).size(theme.font_size_body).color(theme.text_primary()));
            // Whatever a person changes here, it no longer goes by itself.
            let mut mine = with_hint(ui, "flood_hall.weight_hint", |ui| widgets::labeled_slider_entry(ui, theme, t("flood_hall.weight"), &mut p.weight, 0.0..=1.0, 1.0, 0.01));
            ui.horizontal_wrapped(|ui| {
                let spins = p.weight > 0.0;
                let (words, hint) = if spins { ("flood_hall.stop", "flood_hall.stop_hint") } else { ("flood_hall.start", "flood_hall.start_hint") };
                if Button::primary(t(words)).hint(hint).show(ui, theme) {
                    (p.weight, mine) = (if spins { 0.0 } else { 1.0 }, true);
                }
                for (open, shut_it, open_it) in [
                    (&mut p.pipe, ("flood_hall.pipe_shut", "flood_hall.pipe_shut_hint"), ("flood_hall.pipe", "flood_hall.pipe_hint")),
                    (&mut p.drain, ("flood_hall.drain_shut", "flood_hall.drain_shut_hint"), ("flood_hall.drain", "flood_hall.drain_hint")),
                ] {
                    let (words, hint) = if *open { shut_it } else { open_it };
                    if Button::secondary(t(words)).hint(hint).show(ui, theme) {
                        *open = !*open;
                    }
                }
                if Button::secondary(t("flood_hall.again")).hint("flood_hall.again_hint").show(ui, theme) {
                    p.begin(still);
                    mine = true;
                }
            });
            if mine {
                p.by_itself = false;
            }
            with_hint(ui, "flood_hall.by_itself_hint", |ui| widgets::toggle(ui, theme, t("flood_hall.by_itself"), &mut p.by_itself));
            ui.add_space(theme.spacing_xs);
            ui.label(small(&p.simplified));
            ui.label(small(&p.gpu_ms.map_or_else(|| t("effects_row.cost_unknown").to_string(), |ms| tf("flood_hall.cost", &[("ms", &ms_words(ms))]))));
            ui.add_space(theme.spacing_xs);
            if Button::secondary(t("common.close")).hint("flood_hall.close_hint").show(ui, theme) {
                p.open = false;
            }
        });
    });
}

#[cfg(test)]
#[path = "flood_hall_tests.rs"]
mod tests;
