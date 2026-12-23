//! A CORNER'S PAGES AS BUTTONS, AND WHAT ITS CORNER OPENS (docs/design/navigation-redesign.md 13.22,
//! 2026-12-21, which replaces 13.18's "a realm holding few pages"). The operator: "Let's add all the
//! buttons for the four corners menus to their respective spot. Instead of clicking on life and going
//! to a submenu, just go to the life page with its data and what not. Life could be a combination of
//! things, including profile."
//!
//! - **A corner opens its realm's own page** ([`opens`], [`own_page`]): the file's `page` for the
//!   realm (data/gui/navigation.json: Life's Profile, System's Settings, Play's Avatar, Society's
//!   Humanity), one of its own pages. With the slanted words (the file's `realms.label_style`
//!   "diagonal"), whose triangle leaves no room in the bar for buttons, it opens the realm's table of
//!   contents (the Menu page holding the realm), or its one page at once (2026-12-19: a table of
//!   contents of one would be a step for nothing).
//! - **Every page of a realm is an icon in a column from its corner** ([`in_column`], [`column`];
//!   13.25, 2026-12-22, the operator: "Icons go vertical from their corner icon with its label. Icons
//!   can be by themselves, mouse over shows horizontal text then description continue right. Easier on
//!   the eyes."), with the words level: down the window's side from the top corners, up it from the
//!   bottom ones, the first page nearest the corner, in the file's order, the realm's own (2026-12-20,
//!   the operator's for Play's: "Avatar · Home · Colony · Market"; the table of contents keeps A to Z).
//!   Where the pointer rests or the keyboard lands, its name and what it does open beside it as one line
//!   (widgets/hint.rs `hint_at`). The page on screen is marked in the realm's colour and said
//!   "selected" to a screen reader. Each button comes with its page: the realm counts the pages this
//!   app has, so a page not built yet has none.
//! - **As tall as the window lets them be, then More** ([`columns`]): the two columns on a side of the
//!   window share its height, every icon as tall as the file's `realms.icon_height` (44 as shipped)
//!   where they fit, less on a lower window, down to [`ROW_LEAST`]; where even that is too tall, the last place in each column is More, which opens
//!   the realm's table of contents. A realm whose table of contents ends in the Menu's chapters
//!   (System's: Help and How buttons show, 13.19) always ends in More ([`holds_chapters`]).
//! - **The language button** is the first in System's column (language_button.rs), next to its corner.
//! - **The keyboard**: Tab goes from the corner along its column, away from the corner, then on to the
//!   band on the section's end (they are made right after their corner).
//!
//! The website does the same with the same file (web/shared/shell.js `navColumn`, `navColumns`,
//! `navLayoutCorners`).
//!
//! COST: counting each corner's buttons once a pass (corners.rs `layout`; their words measured only
//! where the names are chosen to show), and the buttons themselves on frames the app draws anyway.

use egui::{CornerRadius, FontId, Id, Painter, Rect, Response, Sense, Stroke, Vec2};
use humanity_core::i18n::t_dyn;

use super::corners;
use crate::gui::navigation::{LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, GuiState, NavDisplayMode};

/// A page's button's egui id, with the page's.
const BUTTON_ID: &str = "nav_realm_buttons";
/// Inside a button: before its icon, between its icon and its name, after its name.
const PAD: f32 = 10.0;
/// The least an icon's button stands tall in a column before More takes the last places ([`columns`]).
pub const ROW_LEAST: f32 = crate::gui::navigation::ICON_LEAST;
/// More's words and hint (en.json): the Menu's own word, and what More opens.
const MORE_WORDS: &str = "nav.more";
const MORE_HINT: &str = "realm.more_hint";

/// How the corners' buttons show this frame (prefs.rs `corner_display`, 13.23), kept in egui's memory
/// for the layout's callers, which have no `GuiState`: set each frame before the corners are drawn
/// (escape_menu.rs `draw_nav_bar`), so it is the choice itself, never an old copy of it.
const DISPLAY_KEY: &str = "nav_corner_display";

/// Say how the corners' buttons show ([`DISPLAY_KEY`]).
pub fn set_display(ctx: &egui::Context, mode: NavDisplayMode) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(DISPLAY_KEY), mode));
}

/// How the corners' buttons show ([`set_display`]), else their default.
pub fn display(ctx: &egui::Context) -> NavDisplayMode {
    ctx.data(|d| d.get_temp(Id::unique(DISPLAY_KEY))).unwrap_or(super::prefs::corner_display(None))
}

/// What a press on a realm's corner does.
#[derive(Debug, PartialEq)]
pub enum Opens<'a> {
    /// Its table of contents: the Menu page holding the realm (with the slanted words, a realm holding
    /// more than one page, or none at all).
    Contents,
    /// A page at once: the realm's own page ([`own_page`]), or its one page.
    Page(&'a NavButton),
}

/// The realm's pages in the file's order, its groups' one after another (2026-12-20: the operator's
/// order for Play's, "Avatar · Home · Colony · Market", is no alphabet's).
pub fn pages(r: &NavRealm) -> Vec<&NavButton> {
    r.groups.iter().flat_map(|g| g.items.iter()).collect()
}

/// A realm whose table of contents ends in the Menu's chapters (Help, How buttons show: 13.19): its
/// buttons end in More, which opens it.
pub fn holds_chapters(menu: &Menu, r: &NavRealm) -> bool {
    menu.file.menu.chapters_after.iter().any(|c| c.realm.as_deref() == Some(r.id.as_str()))
}

/// The realm's own page (the file's `page`, 13.22), with the words level, where this app has it.
pub fn own_page<'a>(menu: &Menu, r: &'a NavRealm) -> Option<&'a NavButton> {
    if menu.file.realms.label_style != LabelStyle::Level {
        return None;
    }
    pages(r).into_iter().find(|b| b.id == r.page)
}

/// The hint of `r`'s corner (and of its heading on the title screen), by key: what a press opens,
/// its own page (`corner_hint`) or its table of contents (`hint`).
pub fn hint<'a>(menu: &Menu, r: &'a NavRealm) -> &'a str {
    if own_page(menu, r).is_some() {
        &r.corner_hint
    } else {
        &r.hint
    }
}

/// What a press on `r`'s corner does: its own page (13.22); else its one page at once; else its table
/// of contents.
pub fn opens<'a>(menu: &Menu, r: &'a NavRealm) -> Opens<'a> {
    if let Some(b) = own_page(menu, r) {
        return Opens::Page(b);
    }
    let all = pages(r);
    match all.len() {
        // Nothing to choose between: its one page (a table of contents of one would be a step for nothing).
        1 if !holds_chapters(menu, r) => Opens::Page(all[0]),
        _ => Opens::Contents,
    }
}

/// `r`'s pages when they stand as buttons in a column from its corner ([`column`]): every one of
/// them, with the words level and two pages or more. None with the slanted words (the corner opens its
/// table of contents), or for a realm holding one page (its corner opens it) or none.
pub fn in_column<'a>(menu: &Menu, r: &'a NavRealm) -> Option<Vec<&'a NavButton>> {
    if menu.file.realms.label_style != LabelStyle::Level {
        return None;
    }
    let all = pages(r);
    (all.len() >= 2).then_some(all)
}

/// A place in a corner's column: the language button, one of its pages (by its place in [`pages`]),
/// or More.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Language,
    Page(usize),
    More,
}

/// What a corner's column holds: the language button first (System's), its pages, and More always
/// last where the realm holds the Menu's chapters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holds {
    pub language: bool,
    pub pages: usize,
    pub chapters: bool,
}

impl Holds {
    /// How many buttons that is.
    pub fn count(self) -> usize {
        usize::from(self.language) + self.pages + usize::from(self.chapters)
    }

    /// Its buttons with `shown` of its pages, from the corner on: More where not every page shows too.
    pub fn slots(self, shown: usize) -> Vec<Slot> {
        let more = self.chapters || shown < self.pages;
        let language = self.language.then_some(Slot::Language);
        language.into_iter().chain((0..shown.min(self.pages)).map(Slot::Page)).chain(more.then_some(Slot::More)).collect()
    }
}

/// What `r`'s column holds: with the slanted words, or for a realm of one page, the language button
/// alone where it is System's.
pub fn holds(menu: &Menu, r: &NavRealm) -> Holds {
    let language = r.corner == crate::gui::navigation::Corner::TopRight;
    match in_column(menu, r) {
        Some(p) => Holds { language, pages: p.len(), chapters: holds_chapters(menu, r) },
        None => Holds { language, ..Holds::default() },
    }
}

/// How tall every button of one side's two columns stands (the top corner's and the bottom one's), and
/// how many pages each shows, in `room` points of the window's height: `most` where they fit, less as the window asks, a whole number; at [`ROW_LEAST`], where they still do not, each column has
/// its share by its count of buttons, one with room to spare leaving it to the other, and its last place
/// is More.
pub fn columns(top: Holds, bottom: Holds, room: f32, most: f32) -> (f32, [usize; 2]) {
    let both = [top, bottom];
    let all = top.count() + bottom.count();
    if all == 0 {
        return (most, [0, 0]);
    }
    let row = (room / all as f32).floor().min(most);
    if row >= ROW_LEAST {
        return (row, both.map(|c| c.pages));
    }
    let fit = (room / ROW_LEAST).floor().max(0.0) as usize;
    let a = ((fit as f32 * top.count() as f32 / all as f32).round() as usize).min(top.count());
    let b = (fit - a.min(fit)).min(bottom.count());
    let share = [(fit - b).min(top.count()), b];
    let shown = |c: Holds, n: usize| if n >= c.count() { c.pages } else { n.saturating_sub(1 + usize::from(c.language)) };
    (ROW_LEAST, [shown(top, share[0]), shown(bottom, share[1])])
}

/// The width `r`'s column asks for with its names showing ([`display`]): its widest button's.
pub fn names_width(ctx: &egui::Context, theme: &Theme, r: &NavRealm, slots: &[Slot]) -> f32 {
    let (all, more, icon) = (pages(r), more_button(), display(ctx).show_icon());
    slots
        .iter()
        .map(|s| match s {
            Slot::Language => words_width(ctx, theme, t_dyn(super::language_button::NAME), icon),
            Slot::Page(i) => all.get(*i).map_or(0.0, |b| button_width(ctx, theme, b, true, icon)),
            Slot::More => button_width(ctx, theme, &more, true, icon),
        })
        .fold(0.0, f32::max)
}

/// More's button: the Menu's word and three lines, opening the realm's table of contents.
fn more_button() -> NavButton {
    NavButton { id: String::new(), label: MORE_WORDS.into(), hint: MORE_HINT.into(), icon: String::new(), page: GuiPage::Menu, section: None, parts: Vec::new() }
}

/// An icon alone: [`PAD`] before it and after.
pub(super) fn icon_width(theme: &Theme) -> f32 {
    PAD + theme.nav_icon_size + PAD
}

/// One button: [`PAD`] before its icon (`icon`, always there without the name), between it and its
/// name (`name`), and after.
pub(super) fn button_width(ctx: &egui::Context, theme: &Theme, b: &NavButton, name: bool, icon: bool) -> f32 {
    if !name {
        return icon_width(theme);
    }
    words_width(ctx, theme, t_dyn(&b.label), icon)
}

/// A button showing `words`, its icon before them (`icon`).
fn words_width(ctx: &egui::Context, theme: &Theme, words: &str, icon: bool) -> f32 {
    let icon = if icon { PAD + theme.nav_icon_size } else { 0.0 };
    let words = ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), FontId::proportional(theme.font_size_body), egui::Color32::PLACEHOLDER)).size().x;
    icon + PAD + words + PAD
}

/// What a press in a corner's column chose.
#[derive(Debug, PartialEq)]
pub enum Pressed {
    /// A page, as a row of the Menu opens it.
    Page(NavButton),
    /// More: the realm's table of contents.
    More,
}

/// The realm's buttons where `spots` puts them in its column `rect` (corners.rs `layout`), with their
/// names or the `icons` alone; `here`: the page on screen's button, marked. What was pressed, if
/// anything. Made in order, so Tab goes along them from the corner.
#[allow(clippy::too_many_arguments)]
pub fn column(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, r: &NavRealm, spots: &[(Slot, Rect)], rect: Rect, icons: bool, here: Option<&str>) -> Option<Pressed> {
    let colour = corners::colour(theme, r);
    let font = FontId::proportional(theme.font_size_body);
    let (all, more) = (pages(r), more_button());
    let pictures = icons || display(ui.ctx()).show_icon();
    let side = Beside { column: rect, right: !r.corner.left() };
    let mut pressed = None;
    for (slot, at) in spots {
        let (b, id, icon): (&NavButton, Id, Option<IconFn>) = match slot {
            Slot::Language => {
                super::language_button::draw(ui, theme, state, *at, super::language_button::At::Column(side, !icons, pictures));
                continue;
            }
            Slot::Page(i) => match all.get(*i) {
                Some(b) => (b, button_id(&b.id), crate::gui::widgets::icons::named(&b.icon)),
                None => continue,
            },
            Slot::More => (&more, more_id(&r.id), Some(super::bar::paint_lines)),
        };
        let marked = matches!(slot, Slot::Page(_)) && here == Some(b.id.as_str());
        if paint_button(ui, theme, b, id, *at, icon.filter(|_| pictures), !icons, marked, colour, &font, Some(side)).clicked() {
            pressed = Some(match slot {
                Slot::More => Pressed::More,
                _ => Pressed::Page(b.clone()),
            });
        }
    }
    pressed
}

/// The column a button stands in, for what opens beside it: the column's rect, and whether it runs
/// along the window's right side, so what is beside it is on its left.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beside {
    pub column: Rect,
    pub right: bool,
}

impl Beside {
    /// Where the hint of the button at `rect` opens: from the column's inner side, level with it.
    pub(super) fn spot(self, rect: Rect) -> (egui::Pos2, egui::Align2) {
        let y = rect.center().y;
        if self.right {
            (egui::pos2(self.column.left(), y), egui::Align2::RIGHT_CENTER)
        } else {
            (egui::pos2(self.column.right(), y), egui::Align2::LEFT_CENTER)
        }
    }
}

/// A painter of an icon in a rect, in an ink.
pub(super) type IconFn = fn(&Painter, Rect, egui::Color32);

/// A page's button in a corner's column, by egui id.
pub(crate) fn button_id(page: &str) -> Id {
    Id::unique((BUTTON_ID, "page", page))
}

/// A realm's More button, by egui id.
pub(crate) fn more_id(realm: &str) -> Id {
    Id::unique((BUTTON_ID, "more", realm))
}

/// One button in `rect`: its icon (`icon`, its painter; None with the names alone), its name (`name`), its hint; marked in the
/// realm's `colour` when it is the page on screen (`here`). Its screen-reader name is its words either
/// way. `side`: the column it stands in, beside which its hint opens; None for one in a strip.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, id: Id, rect: Rect, icon: Option<IconFn>, name: bool, here: bool, colour: egui::Color32, font: &FontId, side: Option<Beside>) -> Response {
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, id, Sense::click()), true, Some(here), words);
    let resp = if name { resp } else { resp.called(words) };
    let resp = match side.map(|s| s.spot(rect)) {
        Some((at, pivot)) => resp.hint_at(at, pivot, &b.hint),
        None => resp.hint_dyn(&b.hint),
    };
    face(ui.painter(), theme, rect, &resp, icon, name.then_some((words, font)), here.then_some(colour), side.is_some_and(|s| s.right));
    resp
}

/// How a button in a column or a strip looks in `rect`: its icon, its name after it (with its font),
/// marked in `mark`'s colour when it is the one on screen (or open), lit under the pointer and ringed
/// while it holds the keyboard. From the right end leftward where `right` (a column at the window's
/// right side: the icon and the mark at the window's edge). The language button and its list look so
/// too (language_button.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn face(p: &Painter, theme: &Theme, rect: Rect, resp: &Response, icon: Option<IconFn>, name: Option<(&str, &FontId)>, mark: Option<egui::Color32>, right: bool) {
    let under = resp.hovered() || resp.has_focus();
    if let Some(colour) = mark {
        p.rect_filled(rect, CornerRadius::same(5), em::tint(colour, 40));
        let bar = if right { rect.with_min_x(rect.right() - 4.0) } else { rect.with_max_x(rect.left() + 4.0) };
        p.rect_filled(bar, CornerRadius::same(2), colour);
    } else if under {
        p.rect_filled(rect, CornerRadius::same(5), theme.hover_fill());
    }
    if resp.has_focus() {
        p.rect_stroke(rect, CornerRadius::same(5), Stroke::new(2.0, theme.border_focus()), egui::StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_stroke(rect, CornerRadius::same(5), theme.hover_stroke(), egui::StrokeKind::Inside);
    }
    let ink = if mark.is_some() || under { theme.text_strong() } else { theme.text_secondary() };
    let size = theme.nav_icon_size;
    // Alone it stands in the middle; with its name, at the end the button starts from.
    let ix = match (name.is_some(), right) {
        (false, _) => rect.center().x - size * 0.5,
        (true, false) => rect.left() + PAD,
        (true, true) => rect.right() - PAD - size,
    };
    if let Some(paint) = icon {
        paint(p, Rect::from_min_size(egui::pos2(ix, rect.center().y - size * 0.5), Vec2::splat(size)), ink);
    }
    if let Some((words, font)) = name {
        let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
        let after = if icon.is_some() { size + 2.0 * PAD } else { PAD };
        let x = if right { rect.right() - after - g.size().x } else { rect.left() + after };
        p.galley(egui::pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
    }
}

/// The shipped menu with the bottom-left corner's realm (Play) holding exactly `n` pages, for a test
/// or a snapshot of a corner holding a given number (navigation.rs `set_menu_here` puts it on the
/// thread): its own pages first, A to Z, then Life's to make up the number, moved out of Life. Its own
/// page stays its own where it is among them, else the first it holds becomes it.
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
    if !held.iter().any(|b| b.id == m.realms[play].page) {
        m.realms[play].page = held.first().map(|b| b.id.clone()).unwrap_or_default();
    }
    if !m.realms[life].groups.iter().flat_map(|g| g.items.iter()).any(|b| b.id == m.realms[life].page) {
        m.realms[life].page = m.realms[life].groups.iter().flat_map(|g| g.items.iter()).next().map(|b| b.id.clone()).unwrap_or_default();
    }
    let label = m.realms[play].groups.first().map(|g| g.label.clone()).unwrap_or_default();
    m.realms[play].groups = vec![NavGroup { id: "held".into(), label, items: held }];
    m
}
