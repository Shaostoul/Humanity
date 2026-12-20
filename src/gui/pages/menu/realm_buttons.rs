//! A CORNER'S PAGES AS BUTTONS (docs/design/navigation-redesign.md 13.18, 2026-12-18). The operator,
//! looking at Play's table of contents: "I'm trying to think of how we could possibly remove this
//! directory page and instead maybe just have two to four buttons on the play button. ... The Play
//! directory feels excessive if we can get this down to 1-3 pages."
//!
//! - **A realm holding few pages shows them straight away, in its section** (2026-12-20, the
//!   operator on Play's corner: "The play button is weird. Let's have that green section just have
//!   all the buttons to pages there"): with the words level (the shipped `realms.label_style`), its
//!   pages stand as buttons in its corner's section beside its triangle, in place of its word
//!   ([`in_section`], [`row`]; corners.rs `corner_with_pages`), and the triangle is the realm's
//!   mark, not a button. With the slanted words, whose triangle reaches over the page, a press on
//!   the corner opens them as a list beside it instead, over the bottom bar for Play's and Society's,
//!   under the top bar for Life's and System's ([`show`]). Either way the realm's table of contents
//!   (the Menu page holding the realm) is not a step on the way. "Few" is the file's `realms.buttons_up_to` (data/gui/navigation.json, 4 as shipped), so
//!   Life, Society and System keep their tables of contents until they shrink too, and a realm turns
//!   into buttons by itself when pages leave it (the realm counts the pages this app has: a page not
//!   built yet is not one).
//! - **One page opens at once**: a corner with nothing to choose between goes straight there, whatever
//!   `buttons_up_to` says (2026-12-19, the orchestrator for the operator, who wants everything on the
//!   Avatar page: a realm holding exactly one page opens it, with no list and no single button).
//! - **The buttons** read A to Z in the language shown (ui-system.md principle 7), with no group
//!   headings (two to four need none): each its icon and its name (in the list, as "How buttons
//!   show" says; in the section, both, the names given up for the icons alone on a window too narrow
//!   for them, [`row_look`]), a finger tall (in the section, the bar's height), its plain-language
//!   hint where the pointer rests or the keyboard lands; the page on screen marked in the realm's
//!   colour, and said "selected" to a screen reader. The list is edged in the realm's colour, and its
//!   corner stays lit while it is open.
//! - **Closing**: a press on a button opens its page and closes the list; so does Escape (the frame's
//!   Escape closes the nearest popup first, engine/frame_keys.rs), a press outside it, or the corner
//!   again.
//! - **The keyboard**: the corner opened from the keyboard puts the keyboard on the first button, and
//!   Tab goes on through the rest (they are made right after their corner).
//!
//! The website does the same with the same number (web/shared/shell.js "A corner's pages as
//! buttons", `NAV_REALM_BUTTONS_UP_TO` written by scripts/gen-navigation.js).
//!
//! COST: nothing while closed but counting a realm's pages when its corner is drawn (four realms, a
//! handful of pages each, no allocation past the list it sorts); open, one small popup of two to four
//! rows, on frames the app draws anyway.

use egui::{Align, CornerRadius, FontId, Id, Layout, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Sense, SetOpenCommand, Stroke, Vec2};
use humanity_core::i18n::t_dyn;

use super::corners;
use crate::gui::navigation::{Corner, LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::NavDisplayMode;

/// The open list's egui id, with its realm's.
const POPUP_ID: &str = "nav_realm_buttons";
/// Inside a button: before its icon, between its icon and its name, after its name.
const PAD: f32 = 10.0;

/// What a press on a realm's corner does.
#[derive(Debug, PartialEq)]
pub enum Opens<'a> {
    /// Its table of contents: the Menu page holding the realm (more pages than `buttons_up_to`, or
    /// none at all).
    Contents,
    /// Its one page, at once.
    Page(&'a NavButton),
    /// Its pages as buttons beside the corner, A to Z.
    Buttons(Vec<&'a NavButton>),
}

/// The realm's pages A to Z in the language shown, its groups set aside.
pub fn pages(r: &NavRealm) -> Vec<&NavButton> {
    let mut all: Vec<&NavButton> = r.groups.iter().flat_map(|g| g.items.iter()).collect();
    all.sort_by_cached_key(|b| t_dyn(&b.label).to_lowercase());
    all
}

/// What a press on `r`'s corner does, from how many pages it holds and the file's `buttons_up_to`:
/// one page opens at once whatever the number.
pub fn opens<'a>(menu: &Menu, r: &'a NavRealm) -> Opens<'a> {
    let up_to = up_to_here().unwrap_or(menu.file.realms.buttons_up_to);
    let all = pages(r);
    // A realm whose table of contents ends in the Menu's chapters (Help, How buttons show: 13.19) keeps it.
    if menu.file.menu.chapters_after.iter().any(|c| c.realm.as_deref() == Some(r.id.as_str())) {
        return Opens::Contents;
    }
    match all.len() {
        0 => Opens::Contents,
        // Nothing to choose between: its one page, whatever the number (a list of one, or a table of
        // contents of one, would be a step for nothing).
        1 => Opens::Page(all[0]),
        n if n > up_to => Opens::Contents,
        _ => Opens::Buttons(all),
    }
}

/// `r`'s pages when they stand as buttons in its section beside its corner ([`row`]): a realm that
/// shows its pages as buttons ([`opens`]) with the words level. None with the slanted words, whose
/// corner opens them as a list ([`show`]), and for a realm that opens otherwise.
pub fn in_section<'a>(menu: &Menu, r: &'a NavRealm) -> Option<Vec<&'a NavButton>> {
    if menu.file.realms.label_style != LabelStyle::Level {
        return None;
    }
    match opens(menu, r) {
        Opens::Buttons(pages) => Some(pages),
        _ => None,
    }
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

/// The realm's pages as a row of buttons in `rect` (in its section, the bar's height), A to Z from
/// left to right, each [`row_button_width`] wide; `here`: the page on screen's button, marked. The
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

/// The open list's egui id for the realm `id`.
pub fn popup_id(id: &str) -> Id {
    Id::unique((POPUP_ID, id))
}

/// A page's button in an open list, by egui id.
pub(crate) fn button_id(page: &str) -> Id {
    Id::unique((POPUP_ID, "page", page))
}

/// Whether `r`'s list is open.
pub fn is_open(ctx: &egui::Context, r: &NavRealm) -> bool {
    Popup::is_id_open(ctx, popup_id(&r.id))
}

/// The realm's pages as buttons beside its corner, while open. `stop`: the corner's keyboard stop;
/// `cell`: the corner's whole cell, which the list stands against; `pressed`: the corner was pressed
/// this frame (it opens or closes the list); `here`: the page on screen's button, marked. The page
/// chosen, if one was (the list closes then).
#[allow(clippy::too_many_arguments)]
pub fn show(stop: &Response, cell: Rect, theme: &Theme, r: &NavRealm, pages: &[&NavButton], here: Option<&str>, mode: NavDisplayMode, pressed: bool) -> Option<NavButton> {
    let ctx = stop.ctx.clone();
    let id = popup_id(&r.id);
    // egui gives a control the keyboard only from the keyboard (a click does not), so a corner
    // holding it when pressed was pressed with Enter or Space: the keyboard goes on into the list.
    let keys = pressed && stop.has_focus();
    // Away from the window's edge the corner stands on, along the edge it shares with the bar.
    let align = match r.corner {
        Corner::TopLeft => RectAlign::BOTTOM_START,
        Corner::TopRight => RectAlign::BOTTOM_END,
        Corner::BottomLeft => RectAlign::TOP_START,
        Corner::BottomRight => RectAlign::TOP_END,
    };
    let colour = corners::colour(theme, r);
    let frame = egui::Frame::popup(&ctx.global_style()).fill(theme.bg_card()).stroke(Stroke::new(theme.border_width, colour));
    let mut chosen: Option<NavButton> = None;
    Popup::from_response(stop)
        .id(id)
        .anchor(cell)
        .open_memory(pressed.then_some(SetOpenCommand::Toggle))
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .align(align)
        .layout(Layout::top_down_justified(Align::LEFT))
        .frame(frame)
        .accessible_name(t_dyn(&r.label))
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let font = FontId::proportional(theme.font_size_body);
            let icon = if mode.show_icon() { theme.nav_icon_size } else { 0.0 };
            let widest = pages.iter().map(|b| ui.painter().layout_no_wrap(t_dyn(&b.label).to_string(), font.clone(), theme.text_strong()).size().x).fold(0.0_f32, f32::max);
            let gap = if icon > 0.0 { PAD } else { 0.0 };
            let width = (PAD + icon + gap + widest + PAD).max(cell.width());
            for (k, b) in pages.iter().enumerate() {
                let resp = button(ui, theme, b, width, icon, here == Some(b.id.as_str()), colour, &font);
                if keys && k == 0 {
                    resp.request_focus();
                }
                if resp.clicked() {
                    chosen = Some((*b).clone());
                }
            }
        });
    if chosen.is_some() {
        Popup::close_id(&ctx, id);
    }
    chosen
}

/// One page's button in the open list, `width` wide and a finger tall ([`paint_button`]).
#[allow(clippy::too_many_arguments)]
fn button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, width: f32, icon: f32, here: bool, colour: egui::Color32, font: &FontId) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, theme.touch_target), Sense::hover());
    paint_button(ui, theme, b, rect, icon, true, here, colour, font)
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

// A test's own threshold, on its own thread (the shipped file's Play holds more pages than 4 until
// the Play pages are cut down, so the tests set their own number to see the buttons).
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
    use crate::gui::navigation::NavGroup;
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
