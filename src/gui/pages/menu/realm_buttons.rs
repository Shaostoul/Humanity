//! A CORNER'S PAGES AS BUTTONS (docs/design/navigation-redesign.md 13.18, 2026-12-18). The operator,
//! looking at Play's table of contents: "I'm trying to think of how we could possibly remove this
//! directory page and instead maybe just have two to four buttons on the play button. ... The Play
//! directory feels excessive if we can get this down to 1-3 pages."
//!
//! - **A realm holding few pages has them as buttons in its section, after its corner** (2026-12-20,
//!   the operator on Play's corner: "Let's have that green section just have all the buttons to
//!   pages there", and that evening: "Life is still a button that takes me to a list of other
//!   buttons. Play should probably still be a button, like life, system, and society"): with the
//!   words level (the shipped `realms.label_style`), its corner stays a button with its word, exactly
//!   as Life's, opening its table of contents (the Menu page holding the realm), and its pages stand
//!   as buttons after the word in its corner's section ([`in_section`], [`row`]; corners.rs
//!   `corner`). With the slanted words, whose triangle reaches over the page with no room in the bar
//!   for a row, the corner opens the table of contents alone (the list it opened beside itself went
//!   with the second of those words). "Few" is the file's `realms.buttons_up_to`
//!   (data/gui/navigation.json, 4 as shipped), so Life, Society and System show no row until they
//!   shrink too, and a realm gains its row by itself when pages leave it (the realm counts the pages
//!   this app has: a page not built yet is not one, so a page's button comes with the page).
//! - **One page opens at once**: a corner with nothing to choose between goes straight there, whatever
//!   `buttons_up_to` says, and shows no row (2026-12-19, the orchestrator for the operator, who wants
//!   everything on the Avatar page: a realm holding exactly one page opens it, with no table of
//!   contents and no single button).
//! - **The buttons** stand in the file's order, the realm's own (2026-12-20, the operator's order for
//!   Play's: "Avatar · Home · Colony · Market", you, your home, your colony, then the market; the
//!   table of contents keeps A to Z), with no group headings (two to four need none): each its icon
//!   and its name (the names given up for the icons alone on a window too narrow for them,
//!   [`row_look`]), the bar's height, its plain-language hint where the pointer rests or the keyboard
//!   lands; the page on screen marked in the realm's colour, and said "selected" to a screen reader.
//! - **The keyboard**: Tab goes from the corner along its buttons in the file's order, then on to the
//!   band on the section's end (they are made right after their corner).
//!
//! The website does the same with the same number (web/shared/shell.js "A realm's pages in its
//! section", `NAV_REALM_BUTTONS_UP_TO` written by scripts/gen-navigation.js).
//!
//! COST: counting a realm's pages when its corner is drawn (four realms, a handful of pages each, no
//! allocation past the list it gathers), and two to four buttons on frames the app draws anyway.

use egui::{CornerRadius, FontId, Id, Rect, Response, Sense, Stroke, Vec2};
use humanity_core::i18n::t_dyn;

use super::corners;
use crate::gui::navigation::{LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;

/// A page's button's egui id, with the page's.
const BUTTON_ID: &str = "nav_realm_buttons";
/// Inside a button: before its icon, between its icon and its name, after its name.
const PAD: f32 = 10.0;

/// What a press on a realm's corner does.
#[derive(Debug, PartialEq)]
pub enum Opens<'a> {
    /// Its table of contents: the Menu page holding the realm (every realm holding more than one page,
    /// or none at all).
    Contents,
    /// Its one page, at once.
    Page(&'a NavButton),
}

/// The realm's pages in the file's order, its groups' one after another (2026-12-20: the operator's
/// order for Play's, "Avatar · Home · Colony · Market", is no alphabet's).
pub fn pages(r: &NavRealm) -> Vec<&NavButton> {
    r.groups.iter().flat_map(|g| g.items.iter()).collect()
}

/// A realm whose table of contents ends in the Menu's chapters (Help, How buttons show: 13.19): it
/// keeps its table of contents however few pages it holds, and shows no row.
fn holds_chapters(menu: &Menu, r: &NavRealm) -> bool {
    menu.file.menu.chapters_after.iter().any(|c| c.realm.as_deref() == Some(r.id.as_str()))
}

/// What a press on `r`'s corner does: its one page at once (whatever the file's `buttons_up_to`
/// says), else its table of contents, as Life's.
pub fn opens<'a>(menu: &Menu, r: &'a NavRealm) -> Opens<'a> {
    let all = pages(r);
    match all.len() {
        // Nothing to choose between: its one page (a table of contents of one would be a step for nothing).
        1 if !holds_chapters(menu, r) => Opens::Page(all[0]),
        _ => Opens::Contents,
    }
}

/// `r`'s pages when they stand as buttons in its section after its corner ([`row`]): two up to the
/// file's `buttons_up_to`, with the words level. None with the slanted words (no room in the bar), for
/// a realm holding one page (its corner opens it) or more than the number, and for a realm holding
/// the Menu's chapters.
pub fn in_section<'a>(menu: &Menu, r: &'a NavRealm) -> Option<Vec<&'a NavButton>> {
    if menu.file.realms.label_style != LabelStyle::Level || holds_chapters(menu, r) {
        return None;
    }
    let up_to = up_to_here().unwrap_or(menu.file.realms.buttons_up_to);
    let all = pages(r);
    (all.len() >= 2 && all.len() <= up_to).then_some(all)
}

/// What each button in a section's row shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowLook {
    /// Its page's icon.
    pub icon: bool,
    /// Its page's name.
    pub name: bool,
}

/// Both, the names given up for the icons alone where a row with them would be wider than `room`
/// (a narrow window: the names stay in each button's hint and its screen-reader name).
pub fn row_look(ctx: &egui::Context, theme: &Theme, pages: &[&NavButton], room: f32) -> RowLook {
    let both = RowLook { icon: true, name: true };
    if row_width(ctx, theme, pages, both) <= room {
        both
    } else {
        RowLook { icon: true, name: false }
    }
}

/// One page's button in a row: [`PAD`] before its icon, between it and its name, and after.
fn row_button_width(ctx: &egui::Context, theme: &Theme, b: &NavButton, look: RowLook) -> f32 {
    let icon = if look.icon { theme.nav_icon_size } else { 0.0 };
    let name = if look.name {
        ctx.fonts_mut(|f| f.layout_no_wrap(t_dyn(&b.label).to_string(), FontId::proportional(theme.font_size_body), egui::Color32::PLACEHOLDER)).size().x
    } else {
        0.0
    };
    let gap = if icon > 0.0 && name > 0.0 { PAD } else { 0.0 };
    PAD + icon + gap + name + PAD
}

/// The width of `pages` as a row of buttons.
pub fn row_width(ctx: &egui::Context, theme: &Theme, pages: &[&NavButton], look: RowLook) -> f32 {
    pages.iter().map(|b| row_button_width(ctx, theme, b, look)).sum()
}

/// The realm's pages as a row of buttons in `rect` (in its section after its corner, the bar's
/// height), in the file's order from left to right, each [`row_button_width`] wide; `here`: the page on screen's button, marked. The
/// page chosen, if one was. Made in order, so Tab goes along the row.
pub fn row(ui: &mut egui::Ui, theme: &Theme, r: &NavRealm, pages: &[&NavButton], rect: Rect, here: Option<&str>, look: RowLook) -> Option<NavButton> {
    let colour = corners::colour(theme, r);
    let font = FontId::proportional(theme.font_size_body);
    let icon = if look.icon { theme.nav_icon_size } else { 0.0 };
    let mut x = rect.left();
    let mut chosen = None;
    for b in pages {
        let w = row_button_width(ui.ctx(), theme, b, look);
        let at = Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(w, rect.height()));
        if paint_button(ui, theme, b, at, icon, look.name, here == Some(b.id.as_str()), colour, &font).clicked() {
            chosen = Some((*b).clone());
        }
        x += w;
    }
    chosen
}

/// A page's button in a section's row, by egui id.
pub(crate) fn button_id(page: &str) -> Id {
    Id::unique((BUTTON_ID, "page", page))
}

/// One page's button in `rect`: its icon (`icon` points, none at 0), its name (`name`), its hint;
/// marked in the realm's `colour` when it is the page on screen. Its screen-reader name is the
/// page's name either way.
#[allow(clippy::too_many_arguments)]
fn paint_button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, rect: Rect, icon: f32, name: bool, here: bool, colour: egui::Color32, font: &FontId) -> Response {
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, button_id(&b.id), Sense::click()), true, Some(here), words).hint_dyn(&b.hint);
    let p = ui.painter();
    let under = resp.hovered() || resp.has_focus();
    if here {
        p.rect_filled(rect, CornerRadius::same(5), em::tint(colour, 40));
        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height())), CornerRadius::same(2), colour);
    } else if under {
        p.rect_filled(rect, CornerRadius::same(5), theme.hover_fill());
    }
    if resp.has_focus() {
        p.rect_stroke(rect, CornerRadius::same(5), Stroke::new(2.0, theme.border_focus()), egui::StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_stroke(rect, CornerRadius::same(5), theme.hover_stroke(), egui::StrokeKind::Inside);
    }
    let ink = if here || under { theme.text_strong() } else { theme.text_secondary() };
    let mut x = rect.left() + PAD;
    if icon > 0.0 {
        let ir = Rect::from_min_size(egui::pos2(x, rect.center().y - icon * 0.5), Vec2::splat(icon));
        if let Some(paint) = crate::gui::widgets::icons::named(&b.icon) {
            paint(p, ir, ink);
        }
        x += icon + PAD;
    }
    if name {
        let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
        p.galley(egui::pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
    }
    resp
}

// A test's own threshold, on its own thread, so a test sees the buttons (or none) whatever the file's
// number and however many pages Play's lane leaves in Play.
#[cfg(test)]
thread_local! {
    static UP_TO_HERE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Use `n` in place of the file's `buttons_up_to` on this thread (None: the file's again).
#[cfg(test)]
pub(crate) fn set_up_to_here(n: Option<usize>) {
    UP_TO_HERE.with(|c| c.set(n));
}

#[cfg(test)]
fn up_to_here() -> Option<usize> {
    UP_TO_HERE.with(|c| c.get())
}

/// The shipped menu with the bottom-left corner's realm (Play) holding exactly `n` pages, for a test
/// or a snapshot of a corner holding several (navigation.rs `set_menu_here` puts it on the thread):
/// its own pages first, A to Z, then Life's to make up the number, moved out of Life. Play's lane
/// folds its pages into the Avatar page (one page, which opens at once), and Life keeps many real
/// pages, so a test written against this does not hang on how many Play holds today.
#[cfg(test)]
pub(crate) fn play_holding(n: usize) -> Menu {
    use crate::gui::navigation::{Corner, NavGroup};
    let mut m = (*crate::gui::navigation::menu()).clone();
    let play = m.realms.iter().position(|r| r.corner == Corner::BottomLeft).expect("a realm in the bottom left");
    let life = m.realms.iter().position(|r| r.corner == Corner::TopLeft).expect("a realm in the top left");
    let real = |r: &NavRealm| -> Vec<NavButton> {
        corners::sorted(r).into_iter().flat_map(|(_, items)| items).filter(|b| b.page != crate::gui::GuiPage::None).cloned().collect()
    };
    let mut held: Vec<NavButton> = real(&m.realms[play]).into_iter().take(n).collect();
    let lent: Vec<NavButton> = real(&m.realms[life]).into_iter().take(n - held.len()).collect();
    for g in &mut m.realms[life].groups {
        g.items.retain(|b| !lent.iter().any(|x| x.id == b.id));
    }
    held.extend(lent);
    assert_eq!(held.len(), n, "Play and Life hold {n} pages between them");
    let label = m.realms[play].groups.first().map(|g| g.label.clone()).unwrap_or_default();
    m.realms[play].groups = vec![NavGroup { id: "held".into(), label, items: held }];
    m
}

#[cfg(not(test))]
fn up_to_here() -> Option<usize> {
    None
}
