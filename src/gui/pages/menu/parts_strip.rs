//! THE PAGES FOLDED TOGETHER, SIDE BY SIDE (docs/design/navigation-redesign.md 13.23, 2026-12-21; in the
//! top bar since 13.28, 2026-12-23). The operator, asked whether the four corners' 45 buttons could become
//! 27 by folding the pages that belong together: "Fold them all". A folded page has one button in its
//! corner; on any of its pages there is a button for each: its icon and name, its hint, the one on screen
//! marked in the realm's colour and said "selected" to a screen reader. So nothing that was a page is lost,
//! and the page itself stays as it was.
//!
//! IN THE TOP BAR ([`draw_in_bar`]), with the four corners: slanted tabs right of Back and Forward. The
//! operator, 2026-12-23: "Let's move the other pages to the top to the right of the back/forward arrows.
//! Make sure to put a diagnol border between those. Then that top bar can be for sub pages of pages. Like
//! how you have profile and wallet." They lean as the clock does, a line of the realm's colour on the slant
//! before the first, between each two and after the last; the grounds go on where Forward's left off, each a
//! step darker than the one before (13.29, the operator, 2026-12-23: "We should have this fade with red like
//! the yellow of the top right corner"), and the open one has a bright foot and the full ink. Where the names do not fit before the bell, the icons alone.
//!
//! ACROSS THE PAGE'S TOP ([`draw`]), the strip they all stood in until then: on a phone, whose bar has no
//! room for them (the names stay and the strip slides sideways, the page on screen in view, for nothing can
//! rest on an icon there to read its hint), and in a window too narrow for the icons.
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

use egui::{FontId, Frame, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Vec2};
use humanity_core::i18n::t_dyn;

use super::{corners, realm_buttons as rb};
use crate::gui::navigation::{self, Menu, NavButton};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::{RealmShades, Theme};
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState};

/// The strip's panel id: what egui stacks under the top bar, and what the tests look for.
pub(crate) const STRIP_ID: &str = "nav_parts_strip";

/// Where [`draw_in_bar`] keeps the shape of the tabs it drew, with the pass.
const IN_BAR_KEY: &str = "nav_parts_in_bar";
/// How tall the bright foot of the open page's tab is.
const FOOT: f32 = 4.0;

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

/// The tabs' whole shape while they stand in the top bar this pass: the tint keeps off it (corners.rs
/// `frame_shapes`), and the strip is not drawn too.
pub(crate) fn in_bar(ctx: &egui::Context) -> Option<[Pos2; 4]> {
    in_bar_at(ctx, ctx.cumulative_pass_nr())
}

/// Their shape in pass `pass`; after a pass has ended, for a test, that is the one before the count.
pub(super) fn in_bar_at(ctx: &egui::Context, pass: u64) -> Option<[Pos2; 4]> {
    ctx.data(|d| d.get_temp::<(u64, [Pos2; 4])>(Id::unique(IN_BAR_KEY))).filter(|(at, _)| *at == pass).map(|(_, s)| s)
}

/// The width of the line on each slant, along the bar: the sections' own edge, square to the slant.
fn line_width(theme: &Theme) -> f32 {
    theme.nav_active_border_width * std::f32::consts::SQRT_2
}

/// Each tab's shape from `left` (where the first's slant meets the bar's foot), the points in the order of
/// corners.rs `sliver`'s, and whether they show their names: with them where they end before `right` at the
/// window's edge, else the icons alone; None where those do not fit either.
fn tabs(ctx: &egui::Context, theme: &Theme, parts: &[NavButton], left: f32, right: f32) -> Option<(bool, Vec<[Pos2; 4]>)> {
    let (top, h) = (ctx.content_rect().top(), corners::row_height(ctx, theme));
    // What stands level in a slanted tab loses its own height to the slant at its two ends.
    let tall = ctx.fonts_mut(|f| f.row_height(&FontId::proportional(theme.font_size_body))).max(theme.nav_icon_size);
    [true, false].into_iter().find_map(|names| {
        let mut x = left;
        let spots: Vec<[Pos2; 4]> = parts
            .iter()
            .map(|b| {
                let (from, w) = (x, line_width(theme) + rb::button_width(ctx, theme, b, names, true) + tall);
                x += w;
                [Pos2::new(from + h, top), Pos2::new(x + h, top), Pos2::new(x, top + h), Pos2::new(from, top + h)]
            })
            .collect();
        (x + line_width(theme) + h <= right).then_some((names, spots))
    })
}

/// Draw the pages folded together with the one on screen as tabs in the top bar's `ui` (bar.rs, after Back
/// and Forward), from `left` (where Forward's slant meets the bar's foot) to `right`, and open the one pressed. Where they end at the window's
/// edge; None on a page that stands alone, or where not even their icons fit ([`draw`] has them then).
pub(super) fn draw_in_bar(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, left: f32, right: f32) -> Option<f32> {
    let ctx = ui.ctx().clone();
    let menu = navigation::menu();
    let (page, section) = (state.shell.active_page, state.shell.active_dev_section.clone());
    let (ri, parts) = parts_of(&menu, page, &section)?;
    let (names, spots) = tabs(&ctx, theme, parts, left, right)?;
    let marked = here(parts, page, &section).map(|b| b.id.as_str());
    let shades = corners::shades(theme, &menu.realms[ri]);
    // The lines are the ground of the whole run, seen between the tabs that lie on it.
    let past = Vec2::new(line_width(theme), 0.0);
    let (first, last) = (spots.first()?, spots.last()?);
    let whole = [first[0], last[1] + past, last[2] + past, first[3]];
    ui.painter().add(Shape::convex_polygon(whole.to_vec(), shades.middle, Stroke::NONE));
    let mut pressed: Option<&NavButton> = None;
    for (k, (b, spot)) in parts.iter().zip(&spots).enumerate() {
        let ground = shades.faded(RealmShades::tab(k, parts.len()));
        if tab(ui, theme, b, spot, names, marked == Some(b.id.as_str()), shades, ground).clicked() {
            pressed = Some(b);
        }
    }
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique(IN_BAR_KEY), (pass, whole)));
    if let Some(b) = pressed.filter(|b| marked != Some(b.id.as_str())) {
        super::choose(state, b);
    }
    Some(whole[1].x)
}

/// One tab in `spot`, a line's width in from its left slant and from the bar's foot: its `ground` (lit under
/// the pointer), the open one's bright foot, its icon and its name. The ink is one for them all, the one
/// that reads on Forward's band, the lightest the tabs come near.
#[allow(clippy::too_many_arguments)]
fn tab(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, spot: &[Pos2; 4], names: bool, here: bool, s: RealmShades, ground: egui::Color32) -> Response {
    let rect = corners::band_rect(spot);
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, part_id(&b.id), Sense::click()), true, Some(here), words);
    let resp = if names { resp } else { resp.called(words) };
    let (at, pivot) = corners::hint_spot(ui.ctx(), theme, rect);
    let resp = resp.pictured(&b.icon);
    let under = resp.hovered() || resp.has_focus();
    let lightest = s.faded(RealmShades::FORWARD);
    let (ground, ink) = match (here, under) {
        (true, _) => (ground, theme.realm_ink_on(lightest)),
        (false, true) => (s.under(), theme.realm_ink_on(s.under())),
        (false, false) => (ground, theme.realm_quiet_on(lightest)),
    };
    let resp = resp.hint_at(at, pivot, theme.tint(ground, s.middle), &b.hint);
    let (line, edge) = (Vec2::new(line_width(theme), 0.0), theme.nav_active_border_width);
    // Up the 45-degree slant as far as over.
    let up = |by: f32| Vec2::new(by, -by);
    let shape = [spot[0] + line, spot[1], spot[2] + up(edge), spot[3] + line + up(edge)];
    let p = ui.painter();
    p.add(corners::band_shape(theme, &shape, ground, under));
    if here {
        let (l, r) = (spot[3] + line, spot[2]);
        p.add(Shape::convex_polygon(vec![l + up(FOOT), r + up(FOOT), r, l], s.bright, Stroke::NONE));
    }
    if resp.has_focus() {
        p.add(Shape::closed_line(shape.to_vec(), theme.focus_stroke_on(ground)));
    }
    let name = names.then(|| p.layout_no_wrap(words.to_string(), FontId::proportional(theme.font_size_body), ink));
    // Its middle, past the line on its left.
    let middle = rect.center() + line / 2.0;
    let size = theme.nav_icon_size;
    let gap = theme.spacing_sm;
    let wide = size + name.as_ref().map_or(0.0, |g| gap + g.size().x);
    let left = middle.x - wide / 2.0;
    if let Some(icon) = crate::gui::widgets::icons::named(&b.icon) {
        icon.paint_as(p, Rect::from_min_size(Pos2::new(left, middle.y - size / 2.0), Vec2::splat(size)), ink, here);
    }
    if let Some(g) = name {
        p.galley(Pos2::new(left + size + gap, middle.y - g.size().y / 2.0), g, ink);
    }
    resp
}

/// Draw the strip for `page` where it has one and the top bar does not hold it ([`in_bar`]), and open the part pressed (a step beside the page, as
/// a corner's button is).
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, page: GuiPage) {
    if page != state.shell.active_page || !corners::realms(state) || in_bar(ctx).is_some() {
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
                    let resp = rb::paint_button(ui, theme, b, part_id(&b.id), rect, icon, names, here, rb::Ground::Page(colour), &font, None);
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
