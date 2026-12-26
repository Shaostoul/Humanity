//! Tiles that are each one button, in rows as wide as the room (2026-12-25, docs/design/server-settings-page.md
//! 2.3.2). Two kinds, and a grid may hold either: with a number, the picture over it and what it counts under it
//! ("12 people here now", a bar for a part of a whole); without one, a job: the picture at the left, its name
//! and a line about it at the right.
//!
//! All tiles of a grid are as tall as the tallest, so the rows are even whatever the words and their size. A
//! tile says its whole text to a screen reader, and no colour says anything alone: the words do.

use std::sync::Arc;

use egui::{Color32, FontId, Galley, Id, Rect, Sense, Stroke, Ui, Vec2};

use super::icons;
use crate::gui::theme::Theme;

/// One tile.
#[derive(Debug, Clone)]
pub struct Tile {
    /// A file in data/gui/icons.
    pub icon: String,
    /// The picture's colour, the bar's, and the edge's over a tile with a number.
    pub ink: Color32,
    /// Its number, drawn large. None: a job.
    pub big: Option<String>,
    pub name: String,
    /// A quieter line under it. Empty: none.
    pub more: String,
    /// How full, 0 to 1, as a bar at its foot.
    pub full: Option<f32>,
    /// Its hover words: what a press does.
    pub tip: String,
}

impl Tile {
    /// All it says, for a screen reader.
    fn said(&self) -> String {
        [self.big.as_deref().unwrap_or_default(), &self.name, &self.more].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

/// A tile's words, laid out for its width.
struct Laid {
    big: Option<Arc<Galley>>,
    name: Arc<Galley>,
    more: Option<Arc<Galley>>,
}

/// How many tiles stand beside each other in `room`, each `least` wide or wider, and how wide that makes them.
fn across(room: f32, least: f32, gap: f32, tiles: usize) -> (usize, f32) {
    let n = (((room + gap) / (least + gap)).floor().max(1.0) as usize).min(tiles.max(1));
    (n, ((room - gap * (n as f32 - 1.0)) / n as f32).floor().max(0.0))
}

/// Draw the tiles, each `least` wide or wider. The one pressed comes back.
pub fn grid(ui: &mut Ui, theme: &Theme, salt: &'static str, least: f32, tiles: &[Tile]) -> Option<usize> {
    let (gap, pad) = (theme.spacing_md, theme.spacing_md);
    let room = ui.available_width();
    let (n, width) = across(room, least, gap, tiles.len());
    let icon = theme.font_size_title;
    let bar = theme.spacing_xs + 2.0;
    let laid: Vec<Laid> = tiles
        .iter()
        .map(|t| {
            let words = (width - 2.0 * pad - if t.big.is_some() { 0.0 } else { icon + theme.spacing_md }).max(0.0);
            let lay = |text: &str, size: f32, ink: Color32| ui.painter().layout(text.to_string(), FontId::proportional(size), ink, words);
            Laid {
                big: t.big.as_ref().map(|b| lay(b, theme.font_size_title, theme.text_strong())),
                name: lay(&t.name, theme.font_size_body, theme.text_primary()),
                more: (!t.more.is_empty()).then(|| lay(&t.more, theme.font_size_small, theme.text_secondary())),
            }
        })
        .collect();
    let height = |t: &Tile, l: &Laid| {
        let words = l.name.size().y + l.more.as_ref().map_or(0.0, |m| theme.spacing_xs + m.size().y);
        let inside = match &l.big {
            Some(big) => icon + theme.spacing_xs + big.size().y + words + if t.full.is_some() { theme.spacing_sm + bar } else { 0.0 },
            None => words.max(icon),
        };
        (2.0 * pad + inside).max(super::touch::min(ui).y)
    };
    let tall = tiles.iter().zip(&laid).map(|(t, l)| height(t, l)).fold(0.0, f32::max).ceil();
    let radius = egui::CornerRadius::same(theme.border_radius as u8);
    let mut pressed = None;
    for (row, chunk) in tiles.chunks(n).enumerate() {
        let (_, line) = ui.allocate_space(Vec2::new(room, tall));
        for (i, tile) in chunk.iter().enumerate() {
            let at = row * n + i;
            let l = &laid[at];
            let rect = Rect::from_min_size(line.min + Vec2::new(i as f32 * (width + gap), 0.0), Vec2::new(width, tall));
            let resp = ui.interact(rect, Id::unique((salt, at)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tile.said()));
            let lit = resp.hovered() || resp.has_focus();
            let ground = if tile.big.is_some() { theme.list_row_bg() } else { theme.list_row_alt_bg() };
            let fill = if lit { ground.lerp_to_gamma(theme.info(), 0.15) } else { ground };
            let edge = Stroke::new(1.0_f32, if lit { theme.accent() } else { theme.border() });
            ui.painter().rect(rect, radius, fill, edge, egui::StrokeKind::Inside);
            let paint_icon = |place: Rect| {
                if let Some(picture) = icons::named(&tile.icon) {
                    picture.paint(ui.painter(), place, tile.ink);
                }
            };
            let words = |mut at: egui::Pos2| {
                if let Some(big) = &l.big {
                    ui.painter().galley(at, big.clone(), theme.text_strong());
                    at.y += big.size().y;
                }
                ui.painter().galley(at, l.name.clone(), theme.text_primary());
                at.y += l.name.size().y + theme.spacing_xs;
                if let Some(more) = &l.more {
                    ui.painter().galley(at, more.clone(), theme.text_secondary());
                }
            };
            let inner = rect.shrink(pad);
            if tile.big.is_some() {
                let top = Rect::from_min_size(rect.min, Vec2::new(rect.width(), theme.spacing_xs));
                ui.painter().rect_filled(top, egui::CornerRadius { sw: 0, se: 0, ..radius }, tile.ink);
                paint_icon(Rect::from_min_size(inner.min, Vec2::splat(icon)));
                words(inner.min + Vec2::new(0.0, icon + theme.spacing_xs));
                if let Some(full) = tile.full {
                    let whole = Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - bar), inner.max);
                    ui.painter().rect_filled(whole, bar / 2.0, theme.list_row_alt_bg());
                    let part = Rect::from_min_size(whole.min, Vec2::new((whole.width() * full.clamp(0.0, 1.0)).max(bar), bar));
                    ui.painter().rect_filled(part, bar / 2.0, tile.ink);
                }
            } else {
                paint_icon(Rect::from_center_size(egui::pos2(inner.left() + icon / 2.0, inner.center().y), Vec2::splat(icon)));
                let high = l.name.size().y + l.more.as_ref().map_or(0.0, |m| theme.spacing_xs + m.size().y);
                words(egui::pos2(inner.left() + icon + theme.spacing_md, inner.center().y - high / 2.0));
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                pressed = Some(at);
            }
            if !tile.tip.is_empty() {
                resp.on_hover_text(&tile.tip);
            }
        }
        ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    }
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tiles fill the room, are never narrower than asked while two would fit, and one alone may be: a phone.
    #[test]
    fn the_tiles_fill_the_room() {
        assert_eq!(across(1000.0, 200.0, 10.0, 9), (4, 242.0));
        assert_eq!(across(1000.0, 200.0, 10.0, 3), (3, 326.0), "no empty places");
        assert_eq!(across(150.0, 200.0, 10.0, 5), (1, 150.0));
        assert_eq!(across(1000.0, 200.0, 10.0, 0).0, 1);
    }
}
