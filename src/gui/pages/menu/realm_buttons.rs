//! A CORNER'S PAGES AS BUTTONS, AND WHAT ITS CORNER OPENS (docs/design/navigation-redesign.md 13.22,
//! 2026-12-21, which replaces 13.18's "a realm holding few pages"). The operator: "Let's add all the
//! buttons for the four corners menus to their respective spot. Instead of clicking on life and going
//! to a submenu, just go to the life page with its data and what not. Life could be a combination of
//! things, including profile."
//!
//! - **A corner opens its realm's own page** ([`opens`], [`own_page`]): the file's `page` for the
//!   realm (data/gui/navigation.json: Life's Profile, System's Settings, Game's own page, Society's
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
//!   Each has its name under its icon (13.36, 2026-12-28, the operator: "Like profile button icon with profile text
//!   below it", "Yes, make it normal"), a long one on two rows or a little smaller ([`word_under`]), unless "How buttons
//!   show" says otherwise.
//!   Where the pointer rests or the keyboard lands, what it does opens beside it as one line, its name first where it is not on it
//!   (widgets/hint.rs `hint_at`). The page on screen is marked in the realm's colour and said
//!   "selected" to a screen reader. Each button comes with its page: the realm counts the pages this
//!   app has, so a page not built yet has none.
//! - **Room for the names** ([`named`]): on a lower window the buttons stand less tall, down to [`named_least`], then the
//!   columns' slanted ends get shorter; where not even that leaves room, all four columns show their icons alone.
//! - **The icons alone, as tall as the window lets them be, then More** ([`columns`]): the two columns on a side of the
//!   window share its height, every icon [`ROW_USUAL`] tall (with the names up to the file's `realms.icon_height`, [`named_most`])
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
/// How tall a button stands where there is room. With each name under its icon it grows from here to the file's `icon_height`
/// in a window wide enough for it (`ROW_SHARE` of its width), its icon and its name as much larger ([`larger`], 13.40).
pub const ROW_USUAL: f32 = 44.0;
const ROW_SHARE: f32 = 0.03;
/// The least a column's slanted end is long with the names under the icons, and the least an icon is tall over its name.
pub const SLANT_LEAST: f32 = 12.0;
/// A slanted end with the names under the icons, at most; and the room between a corner's bar and its first button, of a
/// button's height, so the pages stand as clear of their corner as of each other (13.40).
pub const SLANT_NAMED: f32 = 24.0;
const AIR: f32 = 1.0 / 7.0;
pub const UNDER_ICON: f32 = 15.0;
/// From here up a name under an icon is written in the theme's small size, under it a size less; and with the icons alone
/// the question mark has its word (13.34).
const UNDER_FULL: f32 = 40.0;
const UNDER_LOW: f32 = 11.0 / 12.0;
/// Beside a name under its icon, at each side; the line it stands on, of its size; and the free room over and under both.
const UNDER_PAD: f32 = 5.0;
const UNDER_LINE: f32 = 1.1;
const UNDER_FREE: f32 = 2.0;
/// In a button with a frame and less free room than `UNDER_TIGHT`: how much smaller its icon is, and how much higher its
/// word ends, to stand clear of the frame.
const UNDER_FRAMED: [f32; 2] = [4.0, 3.0];
const UNDER_TIGHT: f32 = 7.0;
/// More's words and hint (en.json): the Menu's own word, and what More opens.
const MORE_WORDS: &str = "nav.more";
const MORE_HINT: &str = "realm.more_hint";
/// The word under the question mark: what it is for (13.34).
const HELP_WORDS: &str = "menu.help";

/// How the corners' buttons show this frame (prefs.rs `display`), kept in egui's memory
/// for the layout's callers, which have no `GuiState`: set each frame before the corners are drawn
/// (escape_menu.rs `draw_nav_bar`), so it is the choice itself, never an old copy of it.
const DISPLAY_KEY: &str = "nav_corner_display";

/// Say how the corners' buttons show ([`DISPLAY_KEY`]).
pub fn set_display(ctx: &egui::Context, mode: NavDisplayMode) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(DISPLAY_KEY), mode));
}

/// How the corners' buttons show ([`set_display`]), else their default.
pub fn display(ctx: &egui::Context) -> NavDisplayMode {
    ctx.data(|d| d.get_temp(Id::unique(DISPLAY_KEY))).unwrap_or_default()
}

/// How the four columns' buttons show, all alike, this pass (corners.rs `layout`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Show {
    /// Their icons alone.
    #[default]
    Icons,
    /// Each with its name under it.
    Under,
    /// Their names alone.
    Words,
}

/// One side of the window for [`named`]: how many buttons its columns hold, how many columns that is, and the height
/// they share, their slanted ends included.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    pub buttons: usize,
    pub columns: f32,
    pub room: f32,
}

/// The columns with each name under its icon ([`named`]), alike on both sides: how tall every button stands, how long the
/// slanted ends are, and the room between a corner's bar and its first button ([`AIR`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Named {
    pub row: f32,
    pub slant: f32,
    pub air: f32,
}

/// How tall a button may stand with its name under its icon in a window `wide`, the file's height `file` ([`ROW_USUAL`]).
pub fn named_most(wide: f32, file: f32) -> f32 {
    (wide * ROW_SHARE).floor().max(ROW_USUAL).min(file)
}

/// How much larger than usual a button `row` tall has its icon and its name ([`ROW_USUAL`]).
pub fn larger(row: f32) -> f32 {
    (row / ROW_USUAL).max(1.0)
}

/// The columns with each name under its icon: the buttons `most` tall and the ends `slant` long where they fit; on a lower
/// window the buttons less tall, without the room before the first from [`UNDER_FULL`] down, as low as `least`, then the ends
/// shorter, down to [`SLANT_LEAST`]. None where not even that leaves room for every button.
pub fn named(sides: &[Side], slant: f32, least: f32, most: f32) -> Option<Named> {
    let held = || sides.iter().filter(|s| s.buttons > 0);
    let end = held().map(|s| ((s.room - s.buttons as f32 * least) / s.columns).floor()).fold(slant, f32::min);
    if end < SLANT_LEAST.min(slant) {
        return None;
    }
    let row = |air: f32, most: f32| held().map(|s| ((s.room - s.columns * end) / (s.buttons as f32 + s.columns * air)).floor()).fold(most, f32::min);
    let clear = row(AIR, most);
    Some(if clear >= UNDER_FULL.max(least) {
        Named { row: clear, slant: end, air: (clear * AIR).floor() }
    } else {
        Named { row: row(0.0, most.min((UNDER_FULL - 1.0).max(least))), slant: end, air: 0.0 }
    })
}

/// The least a button stands tall with its name under its icon, in the theme's own text sizes: 29 as shipped.
pub fn named_least(theme: &Theme) -> f32 {
    (UNDER_ICON + theme.font_size_small * UNDER_LOW * UNDER_LINE + UNDER_FREE).round().max(ROW_LEAST)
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
    pages(r).into_iter().find(|b| b.id == r.page).or_else(|| r.corner_page())
}

/// Whether `r`'s corner is the chat button (the file's `chat_corner`, 13.38): only while its pages stand
/// in a column, its own page among them; with the slanted words its corner opens them.
pub fn is_chat(menu: &Menu, r: &NavRealm) -> bool {
    r.chat_corner && in_column(menu, r).is_some()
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

/// The width `r`'s column asks for with each name under its icon, its buttons `row` tall: its longest name's.
pub fn under_width(ctx: &egui::Context, theme: &Theme, r: &NavRealm, slots: &[Slot], row: f32) -> f32 {
    let all = pages(r);
    let font = FontId::proportional(under_size(theme, row));
    let wide = |s: &Slot| {
        let words = match s {
            Slot::Page(i) => all.get(*i).map_or("", |b| t_dyn(&b.label)),
            Slot::More => t(MORE_WORDS),
            Slot::Names => t(HELP_WORDS),
        };
        ctx.fonts_mut(|f| f.layout_no_wrap(words.to_string(), font.clone(), egui::Color32::PLACEHOLDER)).size().x
    };
    (slots.iter().map(wide).fold(0.0, f32::max) + 2.0 * UNDER_PAD).ceil()
}

/// The size of a name under its icon in a button `row` tall.
fn under_size(theme: &Theme, row: f32) -> f32 {
    theme.font_size_small * if row >= UNDER_FULL { larger(row) } else { UNDER_LOW }
}

/// The width `r`'s column asks for with its names alone: its widest button's.
pub fn names_width(ctx: &egui::Context, theme: &Theme, r: &NavRealm, slots: &[Slot]) -> f32 {
    let (all, more, every) = (pages(r), more_button(), names_button());
    slots
        .iter()
        .map(|s| match s {
            Slot::Page(i) => all.get(*i).map_or(0.0, |b| button_width(ctx, theme, b, true, false)),
            Slot::More => button_width(ctx, theme, &more, true, false),
            Slot::Names => button_width(ctx, theme, &every, true, false),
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
/// names and icons as `show` says; `here`: the page on screen's button, marked. What was pressed, if
/// anything. Made in order, so Tab goes along them from the corner.
#[allow(clippy::too_many_arguments)]
///
/// `call`: the colour the question mark calls with (13.34), the menu's channeling colour as it reads on its part of the
/// column (corners.rs `lit_word`): its ink at rest and a ring round it.
#[allow(clippy::too_many_arguments)]
pub fn column(ui: &mut egui::Ui, theme: &Theme, r: &NavRealm, spots: &[(Slot, Rect)], rect: Rect, show: Show, here: Option<&str>, call: egui::Color32) -> Option<Pressed> {
    let shades = corners::shades(theme, r);
    let font = FontId::proportional(theme.font_size_body);
    let (all, more, every) = (pages(r), more_button(), names_button());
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
        // The question mark says what it is for under it, with the icons alone too where there is room (13.34).
        let under = match slot {
            Slot::Names if show == Show::Under || show == Show::Icons && at.height() >= UNDER_FULL => Some(t(HELP_WORDS)),
            _ if show == Show::Under => Some(t_dyn(&b.label)),
            _ => None,
        };
        let words = show == Show::Words;
        if paint_button(ui, theme, b, id, *at, icon.filter(|_| !words), words, under, marked, ground, &font, Some(side)).clicked() {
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

/// One button in `rect`: its icon (`icon`, its painter; None with the names alone), its name after it (`name`) or the word
/// `under` it, its hint, which says its name first where neither does; marked in the
/// realm's colour when it is the page on screen (`here`; `ground` says how). Its screen-reader name is its words either
/// way. `side`: the column it stands in, beside which its hint opens; None for one in a strip.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, id: Id, rect: Rect, icon: Option<Icon>, name: bool, under: Option<&str>, here: bool, ground: Ground, font: &FontId, side: Option<Beside>) -> Response {
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, id, Sense::click()), true, Some(here), words);
    let resp = if name || under == Some(words) { resp } else { resp.called(words) };
    let resp = match side.map(|s| s.spot(rect)) {
        Some((at, pivot)) => resp.hint_at(at, pivot, &b.hint),
        None => resp.hint_dyn(&b.hint),
    };
    face(ui.painter(), theme, rect, &resp, icon, name.then_some((words, font)), under, here, ground, side.is_some_and(|s| s.right));
    resp
}

/// How a button in a column or a strip looks in `rect`: its icon, its name after it (with its font) or the word `below` it,
/// `marked` when it is the one on screen (or open), as its `ground` says, lit under the pointer and ringed
/// while it holds the keyboard. From the right end leftward where `right` (a column at the window's
/// right side: the icon and the mark at the window's edge). The language button and its list look so
/// too (language_button.rs).
#[allow(clippy::too_many_arguments)]
pub(super) fn face(p: &Painter, theme: &Theme, rect: Rect, resp: &Response, icon: Option<Icon>, name: Option<(&str, &FontId)>, below: Option<&str>, marked: bool, ground: Ground, right: bool) {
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
    let word = below.filter(|_| icon.is_some()).map(|w| word_under(p, theme, rect, w, matches!(ground, Ground::Calling(..)), ink));
    let size = word.as_ref().map_or(theme.nav_icon_size, |w| w.icon);
    // Alone it stands in the middle; with its name, at the end the button starts from.
    let ix = match (name.is_some(), right) {
        (false, _) => rect.center().x - size * 0.5,
        (true, false) => rect.left() + PAD,
        (true, true) => rect.right() - PAD - size,
    };
    let pictured = icon.is_some();
    let top = rect.center().y - 0.5 * (size + word.as_ref().map_or(0.0, |w| w.tall));
    if let Some(icon) = icon {
        icon.paint_as(p, Rect::from_min_size(egui::pos2(ix, top), Vec2::splat(size)), ink, marked);
    }
    if let Some(w) = word {
        p.galley(egui::pos2(rect.center().x, top + size), w.words, ink);
    }
    if let Some((words, font)) = name {
        let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
        let after = if pictured { size + 2.0 * PAD } else { PAD };
        let x = if right { rect.right() - after - g.size().x } else { rect.left() + after };
        p.galley(egui::pos2(x, rect.center().y - g.size().y * 0.5), g, ink);
    }
}

/// A word under a button's icon ([`word_under`]): the icon's size, the word laid out around its middle, and the height
/// kept for it.
struct Under {
    icon: f32,
    words: std::sync::Arc<egui::Galley>,
    tall: f32,
}

/// `words` to stand under the icon in `rect` (13.36), whole: one of several words too long for the button on two rows where
/// it is tall enough for them; else, and a single long word, on one row as much smaller as the width asks; never cut. The
/// icon has the height the words leave it, up to the theme's own size, as much larger as the button is. `framed`: the button has a frame inside its edge.
fn word_under(p: &Painter, theme: &Theme, rect: Rect, words: &str, framed: bool, ink: egui::Color32) -> Under {
    let font = under_size(theme, rect.height());
    let (line, room) = (font * UNDER_LINE, rect.width() - 2.0 * UNDER_PAD);
    let laid = |words: &str, font: f32| {
        let format = egui::TextFormat { line_height: Some(line), ..egui::TextFormat::simple(FontId::proportional(font), ink) };
        let mut job = egui::text::LayoutJob::single_section(words.to_string(), format);
        job.halign = egui::Align::Center;
        p.layout_job(job)
    };
    let fits = |words: &str| {
        let g = laid(words, font);
        if g.size().x > room { laid(words, font * room / g.size().x) } else { g }
    };
    let two = laid(words, font).size().x > room && rect.height() >= UNDER_ICON + 2.0 * line + UNDER_FREE;
    let split = two.then(|| two_rows(words, |w| laid(w, font).size().x)).flatten();
    let (words, tall) = split.map_or_else(|| (fits(words), line), |s| (fits(&s), 2.0 * line));
    let tight = framed && rect.height() - tall < theme.nav_icon_size + UNDER_TIGHT;
    let [less, up] = if tight { UNDER_FRAMED } else { [0.0; 2] };
    Under { icon: (rect.height() - tall - UNDER_FREE - less).min((theme.nav_icon_size * larger(rect.height())).round()), words, tall: tall + up }
}

/// `words` broken in two between words where the longer row is the shortest (`wide`, how wide words are); None for one word.
fn two_rows(words: &str, wide: impl Fn(&str) -> f32) -> Option<String> {
    let broken = words.match_indices(' ').map(|(i, _)| (words[..i].trim(), words[i..].trim())).filter(|(a, b)| !a.is_empty() && !b.is_empty());
    let longer = |(a, b): &(&str, &str)| wide(a).max(wide(b));
    broken.min_by(|a, b| longer(a).total_cmp(&longer(b))).map(|(a, b)| format!("{a}\n{b}"))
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
