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
//! - **The keyboard**: Tab goes from the corner along its column, away from the corner, then on to the
//!   band on the section's end (they are made right after their corner).
//!
//! The website does the same with the same file (web/shared/shell.js `navColumn`, `navColumns`,
//! `navLayoutCorners`).
//!
//! COST: counting each corner's buttons once a pass (corners.rs `layout`; their words measured only
//! where the names are chosen to show), and the buttons themselves on frames the app draws anyway.

use egui::{CornerRadius, FontId, Id, Painter, Rect, Response, Sense, Stroke, Vec2};
use humanity_core::i18n::{t, t_dyn};

use super::corners;
use crate::gui::navigation::{LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::{RealmShades, Theme};
use crate::gui::widgets::hint::Hint;
use crate::gui::widgets::icons::Icon;
use crate::gui::{GuiPage, NavDisplayMode};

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

/// A place in a corner's column: one of its pages (by its place in [`pages`]), More, or the question mark that shows
/// every button's name at once (13.33; widgets/hint/every.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Page(usize),
    More,
    Names,
}

/// What a corner's column holds: its pages, and where the realm holds the Menu's chapters (System) More and the
/// question mark, always last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holds {
    pub pages: usize,
    pub chapters: bool,
}

impl Holds {
    /// How many buttons that is.
    pub fn count(self) -> usize {
        self.pages + 2 * usize::from(self.chapters)
    }

    /// Its buttons with `shown` of its pages, from the corner on: More where not every page shows too, and the
    /// question mark after System's.
    pub fn slots(self, shown: usize) -> Vec<Slot> {
        let more = self.chapters || shown < self.pages;
        (0..shown.min(self.pages)).map(Slot::Page).chain(more.then_some(Slot::More)).chain(self.chapters.then_some(Slot::Names)).collect()
    }
}

/// What `r`'s column holds: nothing with the slanted words, or for a realm of one page.
pub fn holds(menu: &Menu, r: &NavRealm) -> Holds {
    in_column(menu, r).map_or(Holds::default(), |p| Holds { pages: p.len(), chapters: holds_chapters(menu, r) })
}

/// How tall every button of one side's two columns stands (the top corner's and the bottom one's), and
/// how many pages each shows, in `room` points of the window's height: `most` where they fit, less as the window asks, a whole number; at [`ROW_LEAST`], where they still do not, each column has
/// its share by its count of buttons, one with room to spare leaving it to the other, and its last place
/// is More (in System's, the last but one).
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
    let shown = |c: Holds, n: usize| if n >= c.count() { c.pages } else { n.saturating_sub(1 + usize::from(c.chapters)) };
    (ROW_LEAST, [shown(top, share[0]), shown(bottom, share[1])])
}

/// The width `r`'s column asks for with its names showing ([`display`]): its widest button's.
pub fn names_width(ctx: &egui::Context, theme: &Theme, r: &NavRealm, slots: &[Slot]) -> f32 {
    let (all, more, every, icon) = (pages(r), more_button(), names_button(), display(ctx).show_icon());
    slots
        .iter()
        .map(|s| match s {
            Slot::Page(i) => all.get(*i).map_or(0.0, |b| button_width(ctx, theme, b, true, icon)),
            Slot::More => button_width(ctx, theme, &more, true, icon),
            Slot::Names => button_width(ctx, theme, &every, true, icon),
        })
        .fold(0.0, f32::max)
}

/// More's button: the Menu's word and three lines, opening the realm's table of contents.
fn more_button() -> NavButton {
    NavButton { id: String::new(), label: MORE_WORDS.into(), hint: MORE_HINT.into(), icon: String::new(), page: GuiPage::Menu, section: None, parts: Vec::new() }
}

/// The question mark's button: every button's name at once.
fn names_button() -> NavButton {
    NavButton { id: String::new(), label: "nav.show_names".into(), hint: "nav.show_names_hint".into(), icon: "question".into(), page: GuiPage::Menu, section: None, parts: Vec::new() }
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
    /// The question mark: every button's name, shown or taken away.
    Names,
}

/// The realm's buttons where `spots` puts them in its column `rect` (corners.rs `layout`), with their
/// names or the `icons` alone; `here`: the page on screen's button, marked. What was pressed, if
/// anything. Made in order, so Tab goes along them from the corner.
#[allow(clippy::too_many_arguments)]
///
/// `call`: the colour the question mark calls with (13.34), the menu's channeling colour as it reads on its part of the
/// column (corners.rs `lit_word`): its ink at rest and a ring round it.
#[allow(clippy::too_many_arguments)]
pub fn column(ui: &mut egui::Ui, theme: &Theme, r: &NavRealm, spots: &[(Slot, Rect)], rect: Rect, icons: bool, here: Option<&str>, call: egui::Color32) -> Option<Pressed> {
    let shades = corners::shades(theme, r);
    let font = FontId::proportional(theme.font_size_body);
    let (all, more, every) = (pages(r), more_button(), names_button());
    let pictures = icons || display(ui.ctx()).show_icon();
    let side = Beside { column: rect, right: !r.corner.left() };
    let mut pressed = None;
    for (slot, at) in spots {
        let (b, id, icon): (&NavButton, Id, Option<Icon>) = match slot {
            Slot::Page(i) => match all.get(*i) {
                Some(b) => (b, button_id(&b.id), crate::gui::widgets::icons::named(&b.icon)),
                None => continue,
            },
            Slot::More => (&more, more_id(&r.id), Some(Icon::from(super::bar::paint_lines as crate::gui::widgets::icons::Painter))),
            Slot::Names => (&every, names_id(), crate::gui::widgets::icons::named(&every.icon)),
        };
        let marked = match slot {
            Slot::Page(_) => here == Some(b.id.as_str()),
            Slot::More => false,
            Slot::Names => crate::gui::widgets::hint::every::on(ui.ctx()),
        };
        let ground = if *slot == Slot::Names { Ground::Calling(shades, call) } else { Ground::Corner(shades) };
        if paint_button(ui, theme, b, id, *at, icon.filter(|_| pictures), !icons, marked, ground, &font, Some(side)).clicked() {
            pressed = Some(match slot {
                Slot::More => Pressed::More,
                Slot::Names => Pressed::Names,
                Slot::Page(_) => Pressed::Page(b.clone()),
            });
        }
    }
    pressed
}

/// The column a button stands in, for what opens beside it: the column's rect, and whether it runs
/// along the window's right side, so what is beside it is on its left.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beside {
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

/// What a button stands on, which says how it looks and how the page on screen is marked.
#[derive(Clone, Copy)]
pub(crate) enum Ground {
    /// The page (a strip, a list): the mark is this colour's tint and a bar of it.
    Page(egui::Color32),
    /// A corner's column, its deep shade (13.26): the mark is the corner's own colour and a bar of its
    /// bright one, and what is written keeps to the corner's ink, in a light theme too.
    Corner(RealmShades),
    /// A corner's column, for a button that calls for the eye (the question mark, 13.34): as [`Ground::Corner`], with this
    /// colour for its ink at rest and for a ring round it whenever the pointer and the keyboard are elsewhere.
    Calling(RealmShades, egui::Color32),
}

/// A page's button in a corner's column, by egui id.
pub(crate) fn button_id(page: &str) -> Id {
    Id::unique((BUTTON_ID, "page", page))
}

/// A realm's More button, by egui id.
pub(crate) fn more_id(realm: &str) -> Id {
    Id::unique((BUTTON_ID, "more", realm))
}

/// The question mark, by egui id.
pub(crate) fn names_id() -> Id {
    Id::unique((BUTTON_ID, "names"))
}

/// One button in `rect`: its icon (`icon`, its painter; None with the names alone), its name (`name`), its hint; marked in the
/// realm's colour when it is the page on screen (`here`; `ground` says how). Its screen-reader name is its words either
/// way. `side`: the column it stands in, beside which its hint opens; None for one in a strip.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, id: Id, rect: Rect, icon: Option<Icon>, name: bool, here: bool, ground: Ground, font: &FontId, side: Option<Beside>) -> Response {
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, id, Sense::click()), true, Some(here), words);
    let resp = if name { resp } else { resp.called(words) };
    let resp = match side.map(|s| s.spot(rect)) {
        Some((at, pivot)) => resp.hint_at(at, pivot, &b.hint),
        None => resp.hint_dyn(&b.hint),
    };
    face(ui.painter(), theme, rect, &resp, icon, name.then_some((words, font)), here, ground, side.is_some_and(|s| s.right));
    resp
}

/// How a button in a column or a strip looks in `rect`: its icon, its name after it (with its font),
/// `marked` when it is the one on screen (or open), as its `ground` says, lit under the pointer and ringed
/// while it holds the keyboard. From the right end leftward where `right` (a column at the window's
/// right side: the icon and the mark at the window's edge). The language button and its list look so
/// too (language_button.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn face(p: &Painter, theme: &Theme, rect: Rect, resp: &Response, icon: Option<Icon>, name: Option<(&str, &FontId)>, marked: bool, ground: Ground, right: bool) {
    let under = resp.hovered() || resp.has_focus();
    // The mark's fill and its bar at the window's edge; the fill under the pointer; the ink on either,
    // and at rest.
    let (fill, bar, lit, ink, quiet) = match ground {
        Ground::Page(colour) => (em::tint(colour, 40), colour, theme.hover_fill(), theme.text_strong(), theme.text_secondary()),
        Ground::Corner(s) | Ground::Calling(s, _) => {
            let quiet = if let Ground::Calling(_, call) = ground { call } else { theme.realm_quiet_on(s.column()) };
            (s.middle, s.bright, s.under(), theme.realm_ink_on(if marked { s.middle } else { s.under() }), quiet)
        }
    };
    if marked {
        p.rect_filled(rect, CornerRadius::same(5), fill);
        let at = if right { rect.with_min_x(rect.right() - 4.0) } else { rect.with_max_x(rect.left() + 4.0) };
        p.rect_filled(at, CornerRadius::same(2), bar);
    } else if under {
        p.rect_filled(rect, CornerRadius::same(5), lit);
    }
    if under {
        // The keyboard's ring, else the pointer's outline.
        let edge = match (ground, resp.has_focus()) {
            (Ground::Page(_), true) => Stroke::new(2.0, theme.border_focus()),
            (Ground::Page(_), false) => theme.hover_stroke(),
            (Ground::Corner(s) | Ground::Calling(s, _), true) => theme.focus_stroke_on(if marked { s.middle } else { s.under() }),
            (Ground::Corner(s) | Ground::Calling(s, _), false) => theme.hover_stroke_on(if marked { s.middle } else { s.under() }),
        };
        p.rect_stroke(rect, CornerRadius::same(5), edge, egui::StrokeKind::Inside);
    } else if let Ground::Calling(_, call) = ground {
        p.rect_stroke(rect, CornerRadius::same(5), Stroke::new(2.0, call), egui::StrokeKind::Inside);
    }
    let ink = if marked || under { ink } else { quiet };
    let size = theme.nav_icon_size;
    // Alone it stands in the middle; with its name, at the end the button starts from.
    let ix = match (name.is_some(), right) {
        (false, _) => rect.center().x - size * 0.5,
        (true, false) => rect.left() + PAD,
        (true, true) => rect.right() - PAD - size,
    };
    let pictured = icon.is_some();
    // The word under a button that calls for the eye, its icon alone and room for both (13.34).
    let word = matches!(ground, Ground::Calling(..)).then(|| word_under(p, theme, rect, size, ink)).flatten().filter(|_| pictured && name.is_none());
    let top = rect.center().y - 0.5 * (size + word.as_ref().map_or(0.0, |g| g.size().y));
    if let Some(icon) = icon {
        icon.paint_as(p, Rect::from_min_size(egui::pos2(ix, top), Vec2::splat(size)), ink, marked);
    }
    if let Some(g) = word {
        p.galley(egui::pos2(rect.center().x - 0.5 * g.size().x, top + size), g, ink);
    }
    if let Some((words, font)) = name {
        let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
        let after = if pictured { size + 2.0 * PAD } else { PAD };
        let x = if right { rect.right() - after - g.size().x } else { rect.left() + after };
        p.galley(egui::pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
    }
}

/// What the question mark is for, small, to stand under its icon (`size`) in `rect` (13.34, the operator, 2026-12-28: "Maybe
/// we should also include text below it? Like "help"?"), a long word of another language smaller still; None where the button
/// is too low for both, its name and hint beside it then as ever.
fn word_under(p: &Painter, theme: &Theme, rect: Rect, size: f32, ink: egui::Color32) -> Option<std::sync::Arc<egui::Galley>> {
    let word = |font: f32| p.layout_no_wrap(t("menu.help").to_string(), FontId::proportional(font), ink);
    let g = word(theme.font_size_small);
    let room = rect.width() - 6.0;
    let g = if g.size().x > room { word(theme.font_size_small * room / g.size().x) } else { g };
    (size + g.size().y + 4.0 <= rect.height()).then_some(g)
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
