//! A grid of small square tiles, one per place of something (2026-12-18, Your home's dashboard,
//! rung D3; docs/design/companion-play.md, "The dashboard").
//!
//! WHY. The operator, 2026-12-18: "each tower could be a widget with tower specs and 10 tiles
//! representing the 10 slots on that line. A 2D hydro wall with 10 by 10 a set of tiles for
//! columns/rows of the garden. Each tile could have data next to it about the thing it represents."
//! A tower's fifty cups, a bed's plots and a rack's shelves are places: a tile each shows at a glance
//! which hold what, how far along each is and which need a hand, where fifty lines of words could not.
//!
//! WHAT A TILE SHOWS: its picture in the middle (an emoji, drawn as the pack's picture when the pack
//! is installed: `emoji::inline::text`); a fill rising from its bottom for how far along it is (a
//! crop's growth); its edge in its state's colour (the caller's, from theme tokens: ripe, thirsty,
//! dead). An empty place is a plain outline with nothing in it. The colour is never the only sign:
//! the hover card says the state in words (the caller draws it).
//!
//! LAYOUT: `columns` across when the data says how its places stand (a hydro wall's 10, a rack's
//! shelves one above another: 1) and they fit, else as many as fit the width; rows follow. Each tile is
//! `size` points square, never under a finger's size on a phone (`touch::min`).
//!
//! WHAT IT RETURNS: the tile clicked this frame (the caller pins its data), and draws the caller's
//! hover card over the tile under the pointer. Colours come from the caller and the theme only.

use egui::{Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::gui::theme::Theme;

/// One tile: its picture (an emoji or a short mark; "" for none), how far along it is (0 to 1), the
/// fill's colour, its edge's colour, whether the place is empty, and its name for a screen reader.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile<'a> {
    pub icon: &'a str,
    pub fill: f32,
    pub fill_colour: Color32,
    pub edge: Color32,
    pub empty: bool,
    pub name: String,
}

/// How many tiles stand across a row: `columns` when given and they fit `width` (a narrower window,
/// a phone's finger-sized tiles, wraps them: nothing is drawn past the side), else as many
/// `size`-point tiles with `gap` between them as fit; never more than there are tiles, never 0.
pub fn across(width: f32, size: f32, gap: f32, columns: Option<u32>, count: usize) -> usize {
    let fit = (((width + gap) / (size + gap)).floor() as usize).max(1);
    let n = columns.map_or(fit, |c| (c as usize).max(1).min(fit));
    n.min(count.max(1))
}

/// The tile size used: `size`, at least a finger's on a phone.
pub fn tile_size(ui: &Ui, size: f32) -> f32 {
    size.max(crate::gui::widgets::touch::min(ui).x)
}

/// Draw `tiles` as a grid of `size`-point squares (`columns` across, or as many as fit), the one
/// whose index is `selected` outlined in the accent. `hover(ui, i)` draws tile `i`'s card while the
/// pointer is over it. Returns the tile clicked this frame. `id_salt` must be unique on the page.
pub fn show(
    ui: &mut Ui,
    theme: &Theme,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    tiles: &[Tile],
    size: f32,
    columns: Option<u32>,
    selected: Option<usize>,
    mut hover: impl FnMut(&mut Ui, usize),
) -> Option<usize> {
    if tiles.is_empty() {
        return None;
    }
    let size = tile_size(ui, size);
    let gap = (theme.spacing_xs * 0.75).max(2.0);
    let n = across(ui.available_width(), size, gap, columns, tiles.len());
    let rows = tiles.len().div_ceil(n);
    let total = Vec2::new(n as f32 * size + (n - 1) as f32 * gap, rows as f32 * size + (rows - 1) as f32 * gap);
    let (area, _) = ui.allocate_exact_size(total, Sense::hover());
    let base = egui::Id::unique(("tile_grid", id_salt));
    let mut clicked = None;
    let radius = CornerRadius::same((size * 0.18).round().clamp(0.0, 255.0) as u8);
    for (i, tile) in tiles.iter().enumerate() {
        let (row, col) = (i / n, i % n);
        let min = area.min + Vec2::new(col as f32 * (size + gap), row as f32 * (size + gap));
        let rect = Rect::from_min_size(min, Vec2::splat(size));
        // A stable id per tile, so a press and its release are the same tile's (ui-system.md,
        // "Give a clickable region a STABLE Id").
        let resp = ui.interact(rect, base.with(i), Sense::click()); // hint-exempt: a tile's hover card is its explanation, its own data in words (the caller's `hover`)
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &tile.name));
        if ui.is_rect_visible(rect) {
            paint(ui, theme, rect, radius, tile, selected == Some(i), resp.hovered());
        }
        if resp.hovered() {
            resp.clone().on_hover_ui(|ui| hover(ui, i));
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// One tile's picture: its ground, its fill from the bottom, its edge, its icon.
fn paint(ui: &Ui, theme: &Theme, rect: Rect, radius: CornerRadius, tile: &Tile, selected: bool, hovered: bool) {
    let painter = ui.painter();
    let ground = if hovered { theme.hover_over(theme.bg_tertiary()) } else { theme.bg_tertiary() };
    if tile.empty {
        // An empty place: a plain outline, so the eye counts the room left without reading.
        painter.rect(rect, radius, Color32::TRANSPARENT, Stroke::new(1.0, theme.border()), StrokeKind::Inside);
    } else {
        painter.rect_filled(rect, radius, ground);
        let f = tile.fill.clamp(0.0, 1.0);
        if f > 0.0 {
            let filled = Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - rect.height() * f), rect.max);
            painter.with_clip_rect(filled).rect_filled(rect, radius, tile.fill_colour);
        }
        let edge = (rect.width() * 0.07).clamp(1.5, 3.0);
        painter.rect(rect, radius, Color32::TRANSPARENT, Stroke::new(edge, tile.edge), StrokeKind::Inside);
        if !tile.icon.is_empty() {
            let font = FontId::proportional(rect.height() * 0.56);
            crate::gui::widgets::emoji::inline::text(painter, rect.center(), Align2::CENTER_CENTER, tile.icon, font, theme.text_primary());
        }
    }
    if selected {
        painter.rect(rect.expand(2.0), radius, Color32::TRANSPARENT, Stroke::new(2.0, theme.accent()), StrokeKind::Outside);
    }
    if hovered {
        painter.rect(rect, radius, Color32::TRANSPARENT, theme.hover_stroke(), StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The data decides the rows: a hydro wall's 10 across stays 10 on any width, a rack's 1 stands
    /// its shelves one above another, and without a word from the data the tiles fill the width.
    #[test]
    fn the_columns_come_from_the_data_or_the_width() {
        assert_eq!(across(2000.0, 30.0, 4.0, Some(10), 100), 10, "a hydro wall's columns");
        assert_eq!(across(200.0, 30.0, 4.0, Some(10), 100), 6, "too narrow for the data's 10: as many as fit, (200 + 4) / 34");
        assert_eq!(across(412.0, 44.0, 3.0, Some(10), 50), 8, "a phone's finger-sized tiles wrap a tower's ring");
        assert_eq!(across(2000.0, 30.0, 4.0, Some(1), 6), 1, "a rack's shelves one above another");
        assert_eq!(across(340.0, 30.0, 4.0, None, 50), 10, "as many as fit: (340 + 4) / 34");
        assert_eq!(across(2000.0, 30.0, 4.0, None, 2), 2, "never more across than there are tiles");
        assert_eq!(across(10.0, 30.0, 4.0, None, 5), 1, "at least one");
    }
}
