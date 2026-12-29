//! THE 3D WORLD GETTING READY, IN PLAY'S CORNER (docs/design/navigation-redesign.md 13.37, 2026-12-29): with the four
//! corners, a band after the door's along the bottom of the window, in Play's colour, while Play waits for the world
//! (engine/world_prep.rs). The operator, 2026-12-29, of the card that stood in the middle of the page: "Can we make this
//! preparing 3D world gui in the center of the screen part of the green menu at the bottom left?"
//!
//! - **What it says**: that the world is getting ready, how far along it is, the step under way in words, and the button that
//!   stays on the pages. Resting on it says what happens when it is done.
//! - **It covers nothing**: the bar's middle is free, so the page behind stays whole and can be used meanwhile.
//! - **Its button stands still**: the band is as wide as the longest step's words need, from the first step to the last.
//! - **A narrow window, or large text**: the title goes first (the step's line says enough), then the line is cut with an
//!   ellipsis, whole when you rest on it. The button and the bar always show.
//!
//! Where the corners do not show (the one bar, a phone's), engine/world_prep.rs draws its card instead.

use egui::{Color32, FontId, Id, Pos2, Rect, Sense};
use humanity_core::i18n::t;

use super::corners;
use crate::gui::layers::{self, Layer};
use crate::gui::navigation::Corner;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;

/// The band, by egui id.
pub const BAND_ID: &str = "nav_preparing";

/// What the band shows: the line of the step under way, every line it may come to show (the widest sets its room), and
/// how much is done, 0 to 1.
pub struct Preparing<'a> {
    pub line: &'a str,
    pub lines: &'a [String],
    pub done: f32,
}

/// Draw the band. Whether "Stay on the pages" was pressed; None where the corners' bars are not drawn this pass.
pub fn draw(ctx: &egui::Context, theme: &Theme, p: &Preparing) -> Option<bool> {
    let font = FontId::proportional(theme.font_size_body);
    let wide = |s: &str| ctx.fonts_mut(|f| f.layout_no_wrap(s.to_string(), font.clone(), Color32::PLACEHOLDER).size().x);
    let (title, stay) = (t("world_prep.title"), t("world_prep.cancel"));
    let gap = theme.spacing_sm;
    let bar = theme.spacing_md * 8.0;
    let button = wide(&stay) + 2.0 * ctx.global_style().spacing.button_padding.x;
    let line = p.lines.iter().map(|l| wide(l)).fold(wide(p.line), f32::max).ceil() + 1.0;
    // The slants at both ends take the bar's height between them.
    let full = corners::row_height(ctx, theme) + wide(&title) + bar + line + button + 5.0 * gap;
    let band = corners::after_door(ctx, theme, full)?;
    let titled = band[1].x - band[0].x >= full - 0.5;
    let shades = corners::shades_at(theme, Corner::BottomLeft);
    let ink = theme.realm_ink_on(shades.deep);
    // Clear of both slants: from where the first one ends to where the second begins.
    let inner = Rect::from_min_max(Pos2::new(band[0].x + gap, band[3].y), Pos2::new((band[2].x - gap).max(band[0].x + gap), band[0].y));
    let whole = corners::band_rect(&band);
    let mut pressed = false;
    layers::area(ctx, Id::unique(BAND_ID), Layer::PageFloat).fixed_pos(whole.min).constrain(false).show(ctx, |ui| {
        let (at, pivot) = corners::hint_spot(ui.ctx(), theme, whole);
        ui.allocate_rect(whole, Sense::hover()).hint_at(at, pivot, "world_prep.note");
        ui.painter().add(corners::band_shape(theme, &band, shades.deep, false));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            pressed = ui.button(egui::RichText::new(stay).font(font.clone())).hint("world_prep.cancel_hint").clicked();
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                if titled {
                    ui.label(egui::RichText::new(title).font(font.clone()).color(ink).strong());
                }
                ui.add(egui::ProgressBar::new(p.done).desired_width(bar).fill(shades.bright).animate(true));
                ui.add(egui::Label::new(egui::RichText::new(p.line).font(font.clone()).color(ink)).truncate());
            });
        });
    });
    Some(pressed)
}
