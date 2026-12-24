//! THE WIP BADGE (docs/design/navigation-redesign.md 13.11, 2026-12-14): with the four corners, the
//! unfinished-software warning (gui/bottom_strip.rs) stands as a yellow band on the slanted end of
//! the top-right corner's section (System's), the letters WIP on it, instead of the strip along the
//! bottom. The operator, 2026-12-14: "Then we can move the WIP notice to the settings button. Have
//! the text just be WIP and the background/border yellow. Have it like an extended yellow sliver on
//! the left side of the system button. That way we can get rid of the big yellow bar but, still have
//! the WIP logo always present. Hovering/clicking on it could bring up a popup with the exact warning
//! and a button leading to the library page with full information about the meaning of being WIP."
//!
//! - **Its letters lie along the slant** (13.13, the operator: "Can we also rotate the wip text 45
//!   degrees so it looks in line with its spot?"), and the band is just wide enough across for them.
//! - **Resting the pointer on it** shows the warning's own sentence as its hint (`wip.badge_hint`:
//!   the strip's `wip.line` without its glossary mark, which a hover tip cannot be rested on, and
//!   that a press opens the rest); so does reaching it with Tab.
//! - **Pressing it** opens the warning under it: what WIP stands for, the sentence with the
//!   glossary's card on "warranty", the version, and What this means, which opens the Library's page
//!   on it (bottom_strip.rs `open_details`, the strip's own). Escape, a click outside it, or the
//!   badge again closes it.
//! - **It shows whenever the strip would** (`bottom_strip::wip_shown`: every version before 1.0),
//!   and a mute does not hide it: a mute gives back the room the strip takes, and the badge takes
//!   none of the page's. The title screen keeps the whole strip (bottom_strip.rs `draw_at`).
//!
//! WHAT IS DATA: its words are `wip.badge`, `wip.badge_heading`, `wip.label` (its screen-reader
//! name) and the strip's own; its colour is the theme's `warning`, its letters the light or dark text
//! colour, whichever stands out more on it (corners.rs `ink_on`).
//!
//! COST: one filled band, one word (turned) whose layout egui keeps between frames and one click area, on
//! frames the app draws anyway; the open warning is one small Area while it is open.

use std::sync::Arc;

use egui::{Align2, Color32, FontId, Id, Pos2, Rect, RichText, Sense, Shape, Stroke};
use humanity_core::i18n::{t, tf};

use super::corners;
use crate::gui::bottom_strip;
use crate::gui::layers::{self, Layer};
use crate::gui::navigation::Corner;
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint::Hint};
use crate::gui::{GuiState, VERSION};

/// The badge's click area, by egui id.
const BADGE_ID: &str = "nav_wip_badge";
/// The warning open under it, by egui id.
const POPUP_ID: &str = "nav_wip_popup";
/// Whether the warning is open, kept in the context's memory between frames.
const OPEN_ID: &str = "nav_wip_open";
/// Beside the letters, inside the band.
const PAD: f32 = 4.0;
/// The open warning's width in points, never more than the window's less [`EDGE`] each side.
const POPUP_WIDTH: f32 = 420.0;
/// Between the open warning and the window's edges, and the bar under it.
const EDGE: f32 = 4.0;

/// Whether the badge shows: on every version before 1.0, as the strip does. Whether the corners are
/// on is the caller's to know: only their top bar draws it (bar.rs).
pub fn shown() -> bool {
    bottom_strip::wip_shown(VERSION)
}

/// The letters, laid out in the bar's words' font (painted in the ink [`paint`] picks), smaller where
/// their length and height together are more than `room` (a longer word in another language, along a
/// slant only the bar's height tall).
fn letters(ctx: &egui::Context, theme: &Theme, room: f32) -> Arc<egui::Galley> {
    let lay = |size: f32| ctx.fonts_mut(|f| f.layout_no_wrap(t("wip.badge").to_string(), FontId::proportional(size), Color32::PLACEHOLDER));
    let g = lay(theme.font_size_body);
    let long = g.size().x + g.size().y;
    if long > room && room > 0.0 { lay(theme.font_size_body * room / long) } else { g }
}

/// The band's width along the bar's edges (13.13: its letters lie along the slant): across the band,
/// square to the slant, the letters' height and [`PAD`] each side, which along the bar is that times
/// the square root of two.
pub fn width(ctx: &egui::Context, theme: &Theme) -> f32 {
    std::f32::consts::SQRT_2 * (letters(ctx, theme, f32::INFINITY).size().y + 2.0 * PAD)
}

/// The angle of the band's slant, read left to right (13.13: its letters lie along it): down to the
/// right, 45 degrees, on the top-right corner's band.
pub fn slant(band: &[Pos2; 4]) -> f32 {
    let v = band[3] - band[0];
    let v = if v.x < 0.0 { -v } else { v };
    v.y.atan2(v.x)
}

/// The badge's band: [`width`] wide along the outside of the top-right corner's `section` (bar.rs
/// gets it from corners.rs `paint_sections`).
pub fn band(ctx: &egui::Context, theme: &Theme, section: &[Pos2; 4]) -> [Pos2; 4] {
    corners::sliver(section, Corner::TopRight, width(ctx, theme))
}

/// Whether the warning is open under the badge.
pub fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(OPEN_ID))).unwrap_or(false)
}

/// Open the warning under the badge, for a snapshot (ui_snapshots.rs `snapshot_corners_wip`).
#[cfg(test)]
pub(crate) fn open_for_snapshot(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), true));
}

/// Draw the badge on `band` (corners.rs `sliver`, on the top-right corner's section) in the top
/// bar's `ui`, and the warning under it while it is open.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, band: &[Pos2; 4]) {
    let ctx = ui.ctx().clone();
    let was_open = is_open(&ctx);
    // Its click area: the band's middle (corners.rs `band_rect`).
    let rect = corners::band_rect(band);
    let resp = em::named(ui.interact(rect, Id::unique(BADGE_ID), Sense::click()), true, Some(was_open), t("wip.label"));
    // Its hint is the warning's sentence itself; while the warning is open under it, the hint would
    // only say it again over it.
    let (at, pivot) = corners::hint_spot(&ctx, theme, rect);
    let resp = if was_open { resp } else { resp.called(t("wip.label")).known_as(t("wip.badge")).hint_at(at, pivot, theme.tint(theme.warning(), theme.warning()), "wip.badge_hint") };
    paint(ui.painter(), theme, band, rect, resp.hovered() || was_open, resp.has_focus());
    let mut open = was_open;
    if resp.clicked() {
        open = !open;
    }
    // The click that opened it is on the badge, so it does not count as one outside it.
    if open && !popup(&ctx, theme, state, rect, !was_open) {
        open = false;
    }
    ctx.data_mut(|d| d.insert_temp(Id::unique(OPEN_ID), open));
}

/// The band: yellow, edged yellow (white under the pointer and while the warning is open), its
/// letters in the ink that stands out on it (dark: white cannot be read on yellow), and the
/// keyboard's ring while it holds the keyboard.
fn paint(p: &egui::Painter, theme: &Theme, band: &[Pos2; 4], rect: Rect, strong: bool, focused: bool) {
    let fill = theme.warning();
    p.add(corners::band_shape(theme, band, fill, strong));
    if focused {
        p.add(Shape::closed_line(band.to_vec(), theme.focus_stroke_on(fill)));
    }
    let ink = corners::ink_on(fill, theme.text_strong(), theme.text_on_accent());
    // Along the slant, in its middle: a word L long and H tall turned 45 degrees stands (L + H) / sqrt 2
    // tall, which the bar's height, less PAD above and below, holds.
    let g = letters(p.ctx(), theme, std::f32::consts::SQRT_2 * (rect.height() - 2.0 * PAD));
    let text = egui::epaint::TextShape::new(rect.center() - g.size() * 0.5, g, ink).with_angle_and_anchor(slant(band), Align2::CENTER_CENTER);
    p.add(text);
}

/// The warning, open under the badge `anchor`. False when it should close: Escape, a click outside
/// it and the badge, or What this means pressed (the Library opens on the warning's page).
fn popup(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, anchor: Rect, just_opened: bool) -> bool {
    let mut more = false;
    let width = POPUP_WIDTH.min(ctx.content_rect().width() - 2.0 * EDGE);
    // The primary row's drop-down (layer 9, gui/layers.rs), as the help panel is: under the
    // badge's right end, so it stays on the window.
    let area = layers::area(ctx, Id::unique(POPUP_ID), Layer::PrimaryDrop)
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(Pos2::new(anchor.right(), anchor.bottom() + EDGE))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(theme.bg_card()).stroke(Stroke::new(crate::gui::theme::LINE, theme.warning())).show(ui, |ui| {
                ui.set_width(width);
                ui.label(RichText::new(t("wip.badge_heading")).size(theme.font_size_body).color(theme.warning()).strong());
                ui.add_space(theme.spacing_xs);
                ui.horizontal(|ui| bottom_strip::warning_words(ui, theme, theme.font_size_body));
                ui.add_space(theme.spacing_sm);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf("wip.version", &[("version", &VERSION)])).size(theme.font_size_small).color(theme.text_muted()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        more = widgets::Button::secondary(t("wip.more")).hint("wip.more_hint").show(ui, theme);
                    });
                });
            });
        });
    if more {
        bottom_strip::open_details(ctx, state);
        return false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return false;
    }
    if !just_opened && ctx.input(|i| i.pointer.any_click()) {
        let at = ctx.input(|i| i.pointer.interact_pos());
        if at.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p)) {
            return false;
        }
    }
    true
}
