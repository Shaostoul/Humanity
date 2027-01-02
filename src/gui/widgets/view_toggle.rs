//! Table or cards: one list, two ways to see it (operator, 2026-10-30, of the Home page's
//! animals: "we could add a multiview list to it. Like an excel spreadsheet for compact detail and
//! tiles/cards for each animal in a more visually friendly style").
//!
//! [`show`] draws the toggle: two joined segments, each a small painted picture (rows for the
//! table, four tiles for the cards: shapes, never font glyphs, so they cannot draw as boxes) and
//! its word, the chosen one filled in the accent. [`remembered`] keeps the choice for a list by
//! its id while the app runs, the way a section's open or closed state is kept. Any list can use
//! it: the page draws its table (`widgets::data_table`) or its cards (`widgets::cards::Grid`) by
//! the answer.
//!
//! The words and hints are keys (`common.view_table`, `common.view_cards` and their `_hint`s).
//! The website's twin is `web/shared/view-toggle.js` with `.view-toggle` in
//! `web/shared/list-views.css`.

use egui::{Color32, Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use serde::{Deserialize, Serialize};

use super::hint::Hint;
use humanity_core::i18n::t;
use crate::gui::theme::Theme;

/// How a list is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListView {
    /// A card each, easy on the eye.
    #[default]
    Cards,
    /// A row each, its facts in columns, to compare at a glance.
    Table,
}

impl ListView {
    /// Both, in the order the toggle draws them.
    pub const ALL: [ListView; 2] = [ListView::Table, ListView::Cards];

    /// Its word on the toggle.
    pub fn word(self) -> &'static str {
        match self {
            ListView::Table => t("common.view_table"),
            ListView::Cards => t("common.view_cards"),
        }
    }

    /// The key of its hover hint.
    pub fn hint_key(self) -> &'static str {
        match self {
            ListView::Table => "common.view_table_hint",
            ListView::Cards => "common.view_cards_hint",
        }
    }
}

/// The small picture a segment draws before its word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// Three rows under a header line, with a column line: a spreadsheet.
    Table,
    /// Three rows, each with a small square at its start: a detailed list.
    List,
    /// Four tiles.
    Cards,
    /// No picture: the word alone (a span of time, "1 hour", has no picture that says it better).
    None,
}

/// One segment of [`show_choices`]: its word and the key of its hover hint, and its picture.
#[derive(Debug, Clone, Copy)]
pub struct Choice<'a> {
    pub word: &'a str,
    pub hint: &'a str,
    pub picture: Picture,
}

/// The toggle. `view` is changed when the other segment is clicked; returns whether it was.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, view: &mut ListView) -> bool {
    let choices = ListView::ALL.map(|v| Choice {
        word: v.word(),
        hint: v.hint_key(),
        picture: match v {
            ListView::Table => Picture::Table,
            ListView::Cards => Picture::Cards,
        },
    });
    let mut chosen = ListView::ALL.iter().position(|v| v == view).unwrap_or(0);
    let changed = show_choices(ui, theme, id_salt, &choices, &mut chosen);
    if changed {
        *view = ListView::ALL[chosen];
    }
    changed
}

/// Which row each segment stands in, and how far from its left: as many to a row as `room` holds, at least one.
fn in_rows(widths: &[f32], room: f32) -> Vec<(usize, f32)> {
    let (mut row, mut x) = (0, 0.0);
    widths
        .iter()
        .map(|w| {
            if x > 0.0 && x + w > room + 0.5 {
                (row, x) = (row + 1, 0.0);
            }
            let at = (row, x);
            x += w;
            at
        })
        .collect()
}

/// How much of `rect` the light lies under, 0 to 1. None of one in another row: two rects that do not meet have an "intersection" whose
/// width can still be a whole segment's, which drew the first word of a phone's second row in the light's dark ink (2027-01-01).
fn covered(rect: Rect, lit: Rect) -> f32 {
    let both = rect.intersect(lit);
    if both.is_positive() { (both.area() / rect.area().max(1.0)).clamp(0.0, 1.0) } else { 0.0 }
}

/// The same joined segments for any number of ways to see a list (the Library's things: cards, a
/// detailed list and a spreadsheet, 2026-12-08). `chosen` is the index of the segment lit, changed
/// when another is clicked; returns whether it was. What one row has no room for goes on the next (a phone).
pub fn show_choices(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, choices: &[Choice], chosen: &mut usize) -> bool {
    let base = Id::unique(("hos_view_toggle", id_salt));
    let size = theme.font_size_small;
    let pad = Vec2::new(theme.spacing_sm, theme.spacing_xs);
    let icon = size;
    // Measure every segment first, so the outline can be drawn round them all. Laid out in the
    // placeholder colour so each is painted in its segment's ink (an explicit colour here would
    // win over the ink: the chosen word drew grey on the accent).
    let galleys: Vec<_> = choices
        .iter()
        .map(|v| ui.painter().layout_no_wrap(v.word.to_string(), egui::FontId::proportional(size), Color32::PLACEHOLDER))
        .collect();
    let icon_room = |p: Picture| if p == Picture::None { 0.0 } else { icon + theme.spacing_xs };
    // A finger's size on a phone (widgets::touch), each segment and the row's height.
    let least = super::touch::min(ui);
    let widths: Vec<f32> = galleys.iter().zip(choices).map(|(g, v)| (pad.x * 2.0 + icon_room(v.picture) + g.size().x).max(least.x)).collect();
    let height = (size + pad.y * 2.0).max(theme.compact_button_height).max(least.y);
    // In a row that wraps, the toggle goes on a line of its own before it is broken.
    let room = if ui.layout().main_wrap() { ui.max_rect().width() } else { ui.available_width() };
    let places = in_rows(&widths, room);
    let rows = places.last().map_or(1, |p| p.0 + 1);
    let row_wide = |r: usize| places.iter().zip(&widths).filter(|(p, _)| p.0 == r).map(|(p, w)| p.1 + w).fold(0.0, f32::max);
    let step = height + theme.spacing_xs;
    let all = Vec2::new((0..rows).map(row_wide).fold(0.0, f32::max), step * rows as f32 - theme.spacing_xs);
    let (outer, _) = ui.allocate_exact_size(all, Sense::hover());
    let row_rect = |r: usize| Rect::from_min_size(outer.min + Vec2::new(0.0, r as f32 * step), Vec2::new(row_wide(r), height));
    let radius = theme.pill_radius.min(height / 2.0).round().clamp(0.0, 255.0) as u8;
    let painter = ui.painter().clone();
    for r in 0..rows {
        painter.rect_filled(row_rect(r), egui::CornerRadius::same(radius), theme.bg_secondary());
    }
    // The light under the chosen segment, which glides to another that is pressed (widgets/lively.rs).
    let (at, wide) = (places.get(*chosen).copied().unwrap_or_default(), widths.get(*chosen).copied().unwrap_or_default());
    let glides = |what: &str, to: f32| super::lively::toward(ui.ctx(), theme, base.with(what), to, 0.22);
    let lit = Rect::from_min_size(outer.min + Vec2::new(glides("from", at.1), glides("down", at.0 as f32 * step)), Vec2::new(glides("wide", wide), height));
    let mut changed = false;
    let hovered = painter.add(egui::Shape::Noop);
    super::lively::glow(&painter, lit, egui::CornerRadius::same(radius), theme.accent(), 8.0, 0.30);
    painter.rect_filled(lit, egui::CornerRadius::same(radius), theme.accent());
    for (k, v) in choices.iter().enumerate() {
        let (row, x) = places[k];
        let rect = Rect::from_min_size(outer.min + Vec2::new(x, row as f32 * step), Vec2::new(widths[k], height));
        let resp = ui.interact(rect, base.with(k), Sense::click());
        let resp = resp.hint_dyn(v.hint);
        let on = *chosen == k;
        // The first segment of a row rounds its left end, the last its right; any between are square.
        let left = if x == 0.0 { radius } else { 0 };
        let right = if places.get(k + 1).is_none_or(|next| next.0 != row) { radius } else { 0 };
        let corners = egui::CornerRadius { nw: left, sw: left, ne: right, se: right };
        if !on && resp.hovered() {
            painter.set(hovered, egui::Shape::rect_filled(rect, corners, theme.hover_over(theme.bg_secondary())));
        }
        // The words take the light's ink as it comes over them.
        let under = covered(rect, lit);
        let ink = if resp.hovered() { theme.text_primary() } else { theme.text_secondary() }.lerp_to_gamma(theme.text_on_accent(), under);
        let icon_rect = Rect::from_min_size(Pos2::new(rect.left() + pad.x, rect.center().y - icon / 2.0), Vec2::splat(icon));
        paint_icon(&painter, v.picture, icon_rect, ink);
        let text_pos = Pos2::new(rect.left() + pad.x + icon_room(v.picture), rect.center().y - galleys[k].size().y / 2.0);
        painter.galley(text_pos, galleys[k].clone(), ink);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, v.word));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && !on {
            *chosen = k;
            changed = true;
        }
    }
    for r in 0..rows {
        painter.rect_stroke(row_rect(r), egui::CornerRadius::same(radius), Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
    }
    changed
}

/// The toggle with its choice kept by `id_salt` while the app runs (`default` until one is
/// picked). Returns the view to draw.
pub fn remembered(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt + Copy, default: ListView) -> ListView {
    let id = memory_id(id_salt);
    let mut view = ui.data(|d| d.get_temp::<ListView>(id)).unwrap_or(default);
    if show(ui, theme, id_salt, &mut view) {
        ui.data_mut(|d| d.insert_temp(id, view));
    }
    view
}

/// Set the view kept by `id_salt` (a snapshot shows a list as a table).
pub fn set_remembered(ctx: &egui::Context, id_salt: impl egui::AsIdSalt, view: ListView) {
    ctx.data_mut(|d| d.insert_temp(memory_id(id_salt), view));
}

fn memory_id(id_salt: impl egui::AsIdSalt) -> Id {
    Id::unique(("hos_view_toggle_view", id_salt))
}

/// The view's small picture in `rect`: three rows under a header line for the table, three rows
/// each led by a small square for the list, four tiles for the cards.
fn paint_icon(painter: &egui::Painter, picture: Picture, rect: Rect, ink: Color32) {
    let r = rect.shrink(rect.width() * 0.08);
    match picture {
        Picture::List => {
            let stroke = Stroke::new(1.0_f32, ink);
            let s = (r.height() / 4.0).max(1.0);
            for k in 0..3 {
                let y = r.top() + r.height() * (k as f32 + 0.5) / 3.0;
                painter.rect_filled(Rect::from_center_size(Pos2::new(r.left() + s / 2.0, y), Vec2::splat(s)), egui::CornerRadius::same(1), ink);
                painter.hline((r.left() + s * 1.8)..=r.right(), y, stroke);
            }
        }
        Picture::Table => {
            let stroke = Stroke::new(1.0_f32, ink);
            painter.rect_stroke(r, egui::CornerRadius::same(1), stroke, egui::StrokeKind::Inside);
            for k in 1..4 {
                let y = r.top() + r.height() * k as f32 / 4.0;
                painter.hline(r.x_range(), y, stroke);
            }
            painter.vline(r.left() + r.width() * 0.38, r.y_range(), stroke);
        }
        Picture::Cards => {
            let gap = (r.width() * 0.14).max(1.0);
            let s = (r.width() - gap) / 2.0;
            for (i, j) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let tile = Rect::from_min_size(Pos2::new(r.left() + i * (s + gap), r.top() + j * (s + gap)), Vec2::splat(s));
                painter.rect_filled(tile, egui::CornerRadius::same(1), ink);
            }
        }
        Picture::None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As many to a row as there is room for, and one that is wider than the room stands alone.
    ///
    /// Seen red 2027-01-01 with a row that is never full: "(0, 110.0)" for "(1, 0.0)".
    #[test]
    fn the_segments_go_on_another_row_when_one_is_full() {
        assert_eq!(in_rows(&[50.0, 60.0, 70.0], 180.0), [(0, 0.0), (0, 50.0), (0, 110.0)]);
        assert_eq!(in_rows(&[50.0, 60.0, 70.0], 179.0), [(0, 0.0), (0, 50.0), (1, 0.0)]);
        assert_eq!(in_rows(&[200.0, 60.0], 100.0), [(0, 0.0), (1, 0.0)]);
        assert!(in_rows(&[], 100.0).is_empty());
    }

    /// A word takes the light's ink only where the light is: not in the row below it.
    ///
    /// Seen red 2027-01-01 with a segment lit whole as soon as the light touches it: 1.0 for 0.5.
    #[test]
    fn the_light_covers_only_what_it_lies_under() {
        let at = |x: f32, y: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::new(50.0, 20.0));
        assert_eq!(covered(at(0.0, 0.0), at(0.0, 0.0)), 1.0);
        assert_eq!(covered(at(0.0, 0.0), at(25.0, 0.0)), 0.5);
        assert_eq!(covered(at(0.0, 24.0), at(0.0, 0.0)), 0.0, "the row below");
        assert_eq!(covered(at(50.0, 0.0), at(0.0, 0.0)), 0.0, "the one beside it");
    }

    /// THE TOGGLE WORKS, not only shows (the "shows != works" trap, docs/design/ui-system.md): a
    /// synthetic click on the Table segment, in separate frames as egui needs, turns the cards into
    /// a table and the remembered view says so; a click on the segment already chosen changes
    /// nothing.
    #[test]
    fn a_click_on_table_shows_the_table() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        let mut rect = Rect::NOTHING;
        let mut seen = ListView::Cards;
        let frame = |events: Vec<egui::Event>, rect: &mut Rect, seen: &mut ListView| {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                    // Away from the top-left corner: the first frame a hint shows, egui measures its
                    // tooltip at the screen's origin, and a toggle drawn there was under it (the
                    // press then went to the tooltip; seen 2026-10-30, a test artifact, not the app's).
                    ui.add_space(150.0);
                    let top = ui.cursor().min;
                    *seen = remembered(ui, &theme, "test_list", ListView::Cards);
                    *rect = Rect::from_min_size(top, Vec2::new(20.0, 20.0));
                }));
            });
        };
        frame(Vec::new(), &mut rect, &mut seen);
        frame(Vec::new(), &mut rect, &mut seen);
        assert_eq!(seen, ListView::Cards, "cards until a click");
        // The Table segment is first: a point just inside its left end.
        let at = rect.left_center() + Vec2::new(8.0, 0.0);
        let m = egui::Modifiers::default();
        frame(vec![egui::Event::PointerMoved(at)], &mut rect, &mut seen);
        frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }], &mut rect, &mut seen);
        frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }], &mut rect, &mut seen);
        frame(Vec::new(), &mut rect, &mut seen);
        assert_eq!(seen, ListView::Table, "a click on Table shows the table");
        // Again on the same segment: still the table.
        frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: m }], &mut rect, &mut seen);
        frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: m }], &mut rect, &mut seen);
        frame(Vec::new(), &mut rect, &mut seen);
        assert_eq!(seen, ListView::Table);
    }
}
