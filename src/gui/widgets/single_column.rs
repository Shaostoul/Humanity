//! A SINGLE-COLUMN PAGE (2026-12-23). The operator, of Mission in a window 1280 wide, its words hard
//! against the left menu and a wide empty strip on their right: "Can we center the block here? I imagine
//! this'll make a lot of the other pages look better too. I guess we'd call this a single column page?"
//!
//! THE RULE. A page that is one column of reading or settings (Mission, Rules, Laws, Donate, Bugs...)
//! draws itself through [`scroll`]: one column, never wider than the theme's `column_width` (Theme >
//! Buttons and sizes > Page column width), standing in the middle of the page's own room, which is what the corner
//! menus leave it and not the window. All of the page is in it: its title, its badge, the line over it.
//! What belongs to the menu (the tab row) is drawn by the menu and stays where it is. On a window
//! narrower than the column it takes all the room there is, so nothing scrolls sideways.
//!
//! No page sets a width or a margin of its own for this. Which pages are single-column, and why the
//! others are not: docs/PAGES.md, "Single-column pages". The website's twin is `.hos-page.column`
//! (web/shared/theme.css), which reads the same number.
//!
//! NO JUMP when the page grows longer than the window: egui's scroll bar floats over the page's right
//! margin and takes no room, so the middle stays where it was
//! (`a_long_page_and_a_short_one_have_their_column_in_one_place`).

use egui::{scroll_area::ScrollAreaOutput, Rect, ScrollArea, Ui, UiBuilder};

use crate::gui::theme::Theme;

/// A single-column page's whole body: it scrolls when it is longer than the window (a finger's flick
/// keeps it going, widgets/fling.rs, unless `reduce_motion`), and `add` draws in the column. `salt` names
/// the page. The page draws its own panel round this (`widgets::page_frame`).
pub fn scroll<R>(ui: &mut Ui, theme: &Theme, salt: &str, reduce_motion: bool, add: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
    let area = ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]);
    super::fling::vertical(ui, salt, reduce_motion, area, |ui| column(ui, theme, add))
}

/// `add` in the column, in the middle of the room `ui` has left. An explicit rectangle, because a width
/// set on a centred `Ui` is only a wish: separators and grids went on taking the whole window with it
/// (the operator, 2026-05-16, twice, of Server settings).
fn column<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = ui.available_rect_before_wrap();
    let width = theme.column_width.min(room.width());
    let left = room.left() + (room.width() - width) * 0.5;
    let at = Rect::from_min_max(egui::pos2(left, room.top()), egui::pos2(left + width, room.bottom()));
    let builder = UiBuilder::new().max_rect(at).layout(egui::Layout::top_down(egui::Align::Min));
    ui.scope_builder(builder, |ui| {
        ui.set_width(width);
        add(ui)
    })
    .inner
}

#[cfg(test)]
#[path = "single_column_tests.rs"]
mod tests;
