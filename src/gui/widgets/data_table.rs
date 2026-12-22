//! A compact table, spreadsheet-like (operator, 2026-10-30: "Like an excel spreadsheet for compact
//! detail"): a heading row, then one striped row per thing, every column the same width from row to
//! row. The columns share the width there is by their weights, none narrower than its minimum; when
//! even the minimums do not fit, the table scrolls sideways rather than squeezing a column to
//! nothing. A cell's words are cut to one line ("...") and shown whole on hover by the page's cell
//! closure ([`text_cell`] does both). [`show_with_details`] is the same table with rows that open:
//! pressing one shows its details right under it.
//!
//! The other half of `widgets::view_toggle` (the cards being `widgets::cards::Grid`). Every colour
//! and size from the theme. The website's twin is `.data-table` in `web/shared/list-views.css`.

use egui::{Color32, RichText, Stroke, Ui, Vec2};

use super::cover_tile::fixed_cell;
use super::hint::Hint;
use crate::gui::theme::Theme;

/// One column: its heading, its share of spare width, and the narrowest it may be.
#[derive(Debug, Clone, Copy)]
pub struct Column<'a> {
    pub title: &'a str,
    pub weight: f32,
    pub min: f32,
}

impl<'a> Column<'a> {
    pub fn new(title: &'a str, weight: f32, min: f32) -> Self {
        Self { title, weight, min }
    }
}

/// The columns' widths in `width`: each its minimum, then the spare width shared by weight. When
/// the minimums alone are wider than `width`, the minimums (the table then scrolls).
pub fn widths(width: f32, columns: &[Column]) -> Vec<f32> {
    let mins: f32 = columns.iter().map(|c| c.min).sum();
    let spare = (width - mins).max(0.0);
    let weights: f32 = columns.iter().map(|c| c.weight.max(0.0)).sum();
    columns
        .iter()
        .map(|c| c.min + if weights > 0.0 { spare * c.weight.max(0.0) / weights } else { 0.0 })
        .map(|w| w.floor())
        .collect()
}

/// The table: `columns` heads, `rows` rows, `cell(ui, row, column)` drawing each cell (a
/// left-to-right Ui, centred on the row's line, clipped to the cell). `id_salt` keeps its
/// sideways scroll apart from another table's.
pub fn show(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, columns: &[Column], rows: usize, mut cell: impl FnMut(&mut Ui, usize, usize)) {
    draw(ui, theme, id_salt, columns, rows, &mut cell, None);
}

/// The rows of a table that open ([`show_with_details`]).
pub struct Opening<'a> {
    /// The row whose details show, if one is open.
    pub open: Option<usize>,
    /// A row's name: its first cell's words, after the mark that it opens, and what a screen reader
    /// calls it.
    pub name: &'a dyn Fn(usize) -> String,
    /// The key of the hint on that name.
    pub hint: &'static str,
    /// Draws a row's details, under it, in a panel the table's width edged in the accent.
    pub detail: &'a mut dyn FnMut(&mut Ui, usize),
}

/// The table with rows that open: the first column is each row's name (`cell` draws the others,
/// from column 1), the whole row can be pressed, and the open one's details stand right under it.
/// Returns the row pressed; the caller opens it, or closes it when it was open. The table's twin of
/// `cards::Grid::show_with_details`, and the website's `.data-table tr.row-opens`.
pub fn show_with_details(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, columns: &[Column], rows: usize, opening: Opening, mut cell: impl FnMut(&mut Ui, usize, usize)) -> Option<usize> {
    draw(ui, theme, id_salt, columns, rows, &mut cell, Some(opening))
}

fn draw(ui: &mut Ui, theme: &Theme, id_salt: impl egui::AsIdSalt, columns: &[Column], rows: usize, cell: &mut dyn FnMut(&mut Ui, usize, usize), mut opening: Option<Opening>) -> Option<usize> {
    let row_id = ui.scope_id().with(("hos_data_table_row", &id_salt));
    let mut pressed = None;
    let room = ui.available_width();
    let ws = widths(room, columns);
    let total: f32 = ws.iter().sum();
    let pad = theme.spacing_sm;
    let mut row_h = (theme.font_size_body + theme.spacing_md).max(theme.row_height);
    if opening.is_some() {
        // A row that is pressed is a finger's size on a phone.
        row_h = row_h.max(super::touch::min(ui).y);
    }
    let mut head_h = theme.font_size_small + theme.spacing_md;
    if let (true, Some(c), Some(w)) = (opening.is_some(), columns.first(), ws.first()) {
        // What the rows are is said whole: a narrow table's first heading takes a second line.
        let words = ui.fonts_mut(|f| f.layout(c.title.to_string(), egui::FontId::proportional(theme.font_size_body), theme.text_primary(), (w - pad).max(1.0)).size().y);
        head_h = head_h.max(words + theme.spacing_xs);
    }
    let mut body = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // The heading row and the line under it.
        ui.horizontal(|ui| {
            for (k, (c, w)) in columns.iter().zip(&ws).enumerate() {
                // In a table that opens, the first heading says what the rows are.
                let (size, color) = if k == 0 && opening.is_some() { (theme.font_size_body, theme.text_primary()) } else { (theme.font_size_small, theme.text_secondary()) };
                fixed_cell(ui, *w, head_h, |ui| {
                    ui.add_space(pad);
                    let label = egui::Label::new(RichText::new(c.title).size(size).strong().color(color));
                    ui.add(if k == 0 && opening.is_some() { label.wrap() } else { label.truncate() });
                });
            }
        });
        let y = ui.cursor().min.y;
        ui.painter().hline(ui.cursor().min.x..=ui.cursor().min.x + total, y, Stroke::new(1.0_f32, theme.border()));
        ui.add_space(theme.spacing_xs);
        let saved_y = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        for r in 0..rows {
            let is_open = opening.as_ref().is_some_and(|o| o.open == Some(r));
            // The row's own press, under its cells: a cell with a button of its own keeps it.
            let row = opening.as_ref().map(|o| {
                let rect = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(total, row_h));
                let resp = ui.interact(rect, row_id.with(r), egui::Sense::click()); // hint-exempt: the hint is on the row's name, below
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_open, (o.name)(r)));
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    pressed = Some(r);
                }
                // The hint opens from the name, not from anywhere on the row, so reading a row's
                // numbers does not cover the row under it.
                let name = egui::Rect::from_min_size(rect.min, Vec2::new(ws.first().copied().unwrap_or(total), row_h));
                if resp.has_focus() || ui.rect_contains_pointer(name) {
                    let mut on_name = resp.clone();
                    on_name.rect = name;
                    on_name.interact_rect = name;
                    on_name.hint(o.hint);
                }
                resp
            });
            super::shelf::list_row(ui, theme, r, total, row_h, is_open, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (k, w) in ws.iter().enumerate() {
                    fixed_cell(ui, *w, row_h, |ui| {
                        ui.add_space(pad);
                        match &opening {
                            Some(o) if k == 0 => opening_name(ui, theme, &(o.name)(r), is_open),
                            _ => cell(ui, r, k),
                        }
                    });
                }
            });
            // Over the row's own fill, or a striped row would hide it.
            if let Some(resp) = &row {
                super::focus_ring(ui, theme, resp);
            }
            if let Some(o) = opening.as_mut().filter(|_| is_open) {
                egui::Frame::NONE
                    .fill(theme.bg_card())
                    .stroke(Stroke::new(1.0_f32, theme.accent()))
                    .corner_radius(egui::CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8))
                    .inner_margin(theme.card_padding)
                    .show(ui, |ui| {
                        let inner = (total - 2.0 * theme.card_padding - 2.0).max(1.0);
                        ui.set_min_width(inner);
                        ui.set_max_width(inner);
                        ui.spacing_mut().item_spacing.y = saved_y;
                        (o.detail)(ui, r);
                    });
                ui.add_space(theme.spacing_xs);
            }
        }
        ui.spacing_mut().item_spacing.y = saved_y;
    };
    if total > room + 0.5 {
        egui::ScrollArea::horizontal().id_salt(("hos_data_table", id_salt)).auto_shrink([false, true]).show(ui, |ui| body(ui));
    } else {
        body(ui);
    }
    pressed
}

/// The name of a row that opens: a triangle, pointing right while closed and down while open, then
/// the words.
fn opening_name(ui: &mut Ui, theme: &Theme, name: &str, open: bool) {
    let size = theme.font_size_small;
    let (mark, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if open {
        super::icons::paint_triangle_down(ui.painter(), mark, theme.accent());
    } else {
        super::icons::paint_triangle_right(ui.painter(), mark, theme.accent());
    }
    ui.add_space(theme.spacing_xs);
    row_words(ui, theme, name, theme.text_primary(), true);
}

/// A cell's words in a row that opens, never taking the press from it (text that can be selected
/// would): on as many lines as the row has height for, which on a phone, where a row is a finger's
/// size, is two; in a one-line row cut with "..." and whole on hover when they do not fit.
pub fn row_words(ui: &mut Ui, theme: &Theme, text: &str, color: Color32, strong: bool) {
    let mut rich = RichText::new(text).size(theme.font_size_small).color(color);
    if strong {
        rich = rich.strong();
    }
    let line = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_small)));
    let label = egui::Label::new(rich).selectable(false);
    ui.add(if ui.available_height() >= 2.0 * line { label.wrap() } else { label.truncate() });
}

/// A cell's words on one line, cut with "..." when they do not fit, whole on hover when cut.
pub fn text_cell(ui: &mut Ui, theme: &Theme, text: &str, color: Color32, strong: bool) {
    let mut rich = RichText::new(text).size(theme.font_size_small).color(color);
    if strong {
        rich = rich.strong();
    }
    let resp = ui.add(egui::Label::new(rich).truncate());
    if resp.rect.width() + 0.5 < ui.fonts_mut(|f| f.layout_no_wrap(text.to_string(), egui::FontId::proportional(theme.font_size_small), color).size().x) {
        resp.on_hover_ui(|ui| {
            ui.set_max_width(theme.modal_width.max(320.0));
            ui.label(RichText::new(text).size(theme.font_size_small).color(theme.text_primary()));
        });
    }
}

/// A small dot in `color` before a cell's words (a row's state at a glance).
pub fn dot(ui: &mut Ui, theme: &Theme, color: Color32) {
    let d = theme.status_dot_size.max(6.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(d + theme.spacing_xs, d), egui::Sense::hover());
    ui.painter().circle_filled(egui::pos2(rect.left() + d / 2.0, rect.center().y), d / 2.0, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE COLUMNS SHARE THE WIDTH BY WEIGHT, none under its minimum: 600 points over minimums of
    /// 100 + 100 + 200 leaves 200, shared 1 : 3 : 0; with too little room each column keeps its
    /// minimum (and the table scrolls).
    #[test]
    fn columns_share_the_width() {
        let cols = [Column::new("a", 1.0, 100.0), Column::new("b", 3.0, 100.0), Column::new("c", 0.0, 200.0)];
        assert_eq!(widths(600.0, &cols), vec![150.0, 250.0, 200.0]);
        assert_eq!(widths(300.0, &cols), vec![100.0, 100.0, 200.0], "the minimums, and a sideways scroll");
    }

    /// PRESSING A ROW ANYWHERE opens it: a press on its last cell's words gives that row back, its
    /// details then stand under it (and only its), and a press on the heading row gives none.
    #[test]
    fn a_row_that_opens_is_pressed_anywhere_and_shows_its_details_under_it() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let open = std::cell::Cell::new(None::<usize>);
        let pressed = std::cell::Cell::new(None::<usize>);
        let cells = std::cell::RefCell::new(Vec::<(usize, egui::Rect)>::new());
        let detail_at = std::cell::Cell::new(None::<(usize, f32)>);
        let frame = |events: Vec<egui::Event>| {
            cells.borrow_mut().clear();
            detail_at.set(None);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0))),
                events,
                ..Default::default()
            };
            let _ = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        let cols = [Column::new("Metal", 1.0, 100.0), Column::new("Price", 1.0, 100.0)];
                        let mut detail = |ui: &mut Ui, r: usize| detail_at.set(Some((r, ui.cursor().min.y)));
                        let opening = Opening { open: open.get(), name: &|r| format!("Row {r}"), hint: "colony.market_hint", detail: &mut detail };
                        let got = show_with_details(ui, &theme, "test", &cols, 3, opening, |ui, r, _| {
                            row_words(ui, &theme, "$1 a kilogram", theme.text_primary(), false);
                            cells.borrow_mut().push((r, ui.min_rect()));
                        });
                        if got.is_some() {
                            pressed.set(got);
                        }
                    });
                });
            });
        };
        let press = |at: egui::Pos2| {
            pressed.set(None);
            frame(vec![egui::Event::PointerMoved(at)]);
            for down in [true, false] {
                frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() }]);
            }
            pressed.get()
        };
        frame(vec![]);
        let at = |r: usize| cells.borrow().iter().find(|(n, _)| *n == r).expect("the row's cell was drawn").1;
        let row1 = at(1);
        assert_eq!(press(row1.center()), Some(1), "a press on the price opens the row");
        assert_eq!(press(egui::pos2(row1.center().x, 2.0 * at(0).center().y - row1.center().y)), None, "the heading row opens nothing");
        let before = at(2).top();
        open.set(Some(1));
        frame(vec![]);
        let (r, y) = detail_at.get().expect("the open row's details are drawn");
        assert_eq!(r, 1, "the open row's, no other's");
        assert!(y > at(1).bottom() - 1.0, "under its row");
        assert!(at(2).top() > before, "the row under it moves down");
    }
}
