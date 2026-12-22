//! THE STRIP ACROSS A PAGE OTHER PAGES ARE FOLDED INTO (docs/design/navigation-redesign.md 13.23,
//! 2026-12-21). The operator, asked whether the four corners' 45 buttons could become 27 by folding
//! the pages that belong together: "Fold them all". A folded page has one button in its corner; on any
//! of its pages this strip stands under the top bar, the whole width, with a button for each: its icon
//! and name (where the names do not fit, the icons alone; on a phone, where nothing can rest on an icon
//! to read its hint, the names stay and the strip slides sideways, the page on screen in view), its hint, the one on screen marked in the
//! realm's colour and said "selected" to a screen reader. So nothing that was a page is lost, and the
//! page itself stays as it was.
//!
//! WHICH PAGES: the menu file's `parts` (data/gui/navigation.json, gui/navigation.rs `NamedItem`), so
//! what folds into what is changed in Notepad; nothing here names a page.
//!
//! WHERE: only where the realms are how the pages are reached (the four corners, or a phone showing
//! the realms, 13.21): the two rows still list every page in their second row. Only on the page on
//! screen: a screen in the world showing one of these pages (gui/screen_surface.rs) has none, as its
//! buttons would move the person's own window.
//!
//! COST: a handful of words egui keeps laid out, on frames the app draws anyway. Colours are theme
//! tokens. The website's twin is web/shared/shell.js `navPartsStrip`.

use egui::{FontId, Frame, Id, Rect, Vec2};

use super::{corners, realm_buttons as rb};
use crate::gui::navigation::{self, Menu, NavButton};
use crate::gui::theme::Theme;
use crate::gui::{GuiPage, GuiState};

/// The strip's panel id: what egui stacks under the top bar, and what the tests look for.
pub(crate) const STRIP_ID: &str = "nav_parts_strip";

/// The pages folded together with `page` (and its Dev part), and its realm's place in the menu; None
/// for a page that stands alone.
pub(crate) fn parts_of<'a>(menu: &'a Menu, page: GuiPage, dev_section: &str) -> Option<(usize, &'a [NavButton])> {
    let (ri, b) = menu.realm_button(page, dev_section)?;
    (b.parts.len() > 1).then_some((ri, b.parts.as_slice()))
}

/// Which of `parts` is on screen: the one opening this page and its part exactly, else the page's
/// own (the Dev page on a part no entry names).
pub(crate) fn here<'a>(parts: &'a [NavButton], page: GuiPage, dev_section: &str) -> Option<&'a NavButton> {
    let section = (page == GuiPage::Dev).then_some(dev_section);
    let find = |s: Option<&str>| parts.iter().find(|b| b.page == page && b.section.as_deref() == s);
    find(section).or_else(|| find(None))
}

/// A part's button, by egui id.
pub(crate) fn part_id(id: &str) -> Id {
    Id::unique((STRIP_ID, id))
}

/// Draw the strip for `page` where it has one, and open the part pressed (a step beside the page, as
/// a corner's button is).
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: GuiPage) {
    if page != state.shell.active_page || !corners::realms(state) {
        return;
    }
    let menu = navigation::menu();
    let section = state.shell.active_dev_section.clone();
    let Some((ri, parts)) = parts_of(&menu, page, &section) else { return };
    let marked = here(parts, page, &section).map(|b| b.id.as_str());
    let colour = corners::colour(theme, &menu.realms[ri]);
    let font = FontId::proportional(theme.font_size_body);
    let phone = humanity_core::platform::device::phone();
    let h = if phone { theme.touch_target } else { corners::row_height(ctx, theme) };
    let mut pressed: Option<NavButton> = None;
    ctx.root_ui(|root| {
        egui::Panel::top(STRIP_ID).exact_size(h).frame(Frame::NONE.fill(theme.bg_secondary())).resizable(false).show(root, |ui| {
            let room = ui.max_rect();
            let widths = |names: bool| -> Vec<f32> { parts.iter().map(|b| rb::button_width(ctx, theme, b, names, true)).collect() };
            let named = widths(true);
            let all: f32 = named.iter().sum();
            let slides = phone && all > room.width();
            let names = slides || all <= room.width();
            // The icons alone share the width when even they would not fit (a very narrow window).
            let w = if names { named } else { widths(false) };
            let squeeze = if slides { 1.0 } else { (room.width() / w.iter().sum::<f32>().max(1.0)).min(1.0) };
            let mut row = |ui: &mut egui::Ui, left: f32| {
                let mut x = left;
                for (b, w) in parts.iter().zip(&w) {
                    let rect = Rect::from_min_size(egui::pos2(x, room.top()), Vec2::new(w * squeeze, h));
                    let icon = crate::gui::widgets::icons::named(&b.icon);
                    let here = marked == Some(b.id.as_str());
                    let resp = rb::paint_button(ui, theme, b, part_id(&b.id), rect, icon, names, here, colour, &font, None);
                    // Sliding: the page on screen is in view as it opens (at once: egui's own slide took a
                    // third of a second, so the strip opened on the wrong end first), and a button the
                    // keyboard reaches does.
                    let shown = Id::unique((STRIP_ID, "shown"));
                    let new = here && ctx.data(|d| d.get_temp::<String>(shown)).as_deref() != marked;
                    if slides && (new || resp.gained_focus()) {
                        ui.scroll_to_rect_animation(rect, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
                    }
                    if new {
                        ctx.data_mut(|d| d.insert_temp(shown, b.id.clone()));
                    }
                    if resp.clicked() {
                        pressed = Some(b.clone());
                    }
                    x += w * squeeze;
                }
            };
            if slides {
                let area = egui::ScrollArea::horizontal().id_salt(STRIP_ID).auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
                area.show(ui, |ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(all, h), egui::Sense::hover());
                    row(ui, r.left());
                });
            } else {
                row(ui, room.left());
            }
        })
    });
    if let Some(b) = pressed.filter(|b| marked != Some(b.id.as_str())) {
        super::choose(state, &b);
    }
}

#[cfg(test)]
#[path = "parts_strip_tests.rs"]
mod tests;
