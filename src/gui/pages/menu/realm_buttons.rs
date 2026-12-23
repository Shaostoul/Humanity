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
//! - **Every page of a realm is a button in its section, after its corner** ([`in_section`],
//!   [`rows`]; corners.rs `corner`), with the words level: in the file's order, the realm's own
//!   (2026-12-20, the operator's for Play's: "Avatar · Home · Colony · Market"; the table of contents
//!   keeps A to Z), each its icon and its name, its plain-language hint where the pointer rests or the
//!   keyboard lands, the page on screen marked in the realm's colour and said "selected" to a screen
//!   reader. Each button comes with its page: the realm counts the pages this app has, so a page not
//!   built yet has none.
//! - **Rows, then icons, then More** ([`looks`], [`block`], [`share`]; the file's `realms.rows_up_to`,
//!   2 as shipped): the names in the fewest rows up to that number, the first rows the fuller; where
//!   the names would need more, the icons alone in the fewest rows; where even those would, every row
//!   full of icons, the last place More, which opens the realm's table of contents. A realm whose table
//!   of contents ends in the Menu's chapters (System's: Help and How buttons show, 13.19) always ends in
//!   More ([`holds_chapters`]). A bar's two corners share its width ([`share`]).
//! - **The keyboard**: Tab goes from the corner along its buttons, row by row in the file's order, then
//!   on to the band on the section's end (they are made right after their corner).
//!
//! The website does the same with the same file (web/shared/shell.js `navCornerLooks`,
//! `navCornerBlock`, `navShareBar`, `navLayoutCorners`; `NAV_REALM_ROWS_UP_TO` written by
//! scripts/gen-navigation.js).
//!
//! COST: measuring each corner's buttons once a pass (corners.rs `layout`: four realms, about fifty
//! words egui keeps laid out between frames), and the buttons themselves on frames the app draws
//! anyway.

use egui::{CornerRadius, FontId, Id, Painter, Rect, Response, Sense, Stroke, Vec2};
use humanity_core::i18n::t_dyn;

use super::corners;
use crate::gui::navigation::{LabelStyle, Menu, NavButton, NavRealm};
use crate::gui::pages::escape_menu as em;
use crate::gui::theme::Theme;
use crate::gui::widgets::hint::Hint;
use crate::gui::{GuiPage, NavDisplayMode};

/// A page's button's egui id, with the page's.
const BUTTON_ID: &str = "nav_realm_buttons";
/// Inside a button: before its icon, between its icon and its name, after its name.
const PAD: f32 = 10.0;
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

/// `r`'s pages when they stand as buttons in its section after its corner ([`rows`]): every one of
/// them, with the words level and two pages or more. None with the slanted words (no room in the bar),
/// or for a realm holding one page (its corner opens it) or none.
pub fn in_section<'a>(menu: &Menu, r: &'a NavRealm) -> Option<Vec<&'a NavButton>> {
    if menu.file.realms.label_style != LabelStyle::Level {
        return None;
    }
    let all = pages(r);
    (all.len() >= 2).then_some(all)
}

/// A place in a corner's rows: one of its pages (by its place in [`pages`]), or More.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Page(usize),
    More,
}

/// How a corner's buttons stand: with their names or the icons alone, its rows top to bottom (each
/// the bar's height), and the widest row's width.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub icons: bool,
    pub rows: Vec<Vec<Slot>>,
    pub width: f32,
}

/// What the arithmetic needs of a corner's buttons ([`widths`]): each page's button's width with its
/// name and with its icon alone, More's both, and whether More always ends them.
#[derive(Clone, Debug, PartialEq)]
pub struct Widths {
    pub name: Vec<f32>,
    pub icon: Vec<f32>,
    pub more_name: f32,
    pub more_icon: f32,
    pub chapters: bool,
    /// Whether the names may show at all: not with the icons alone chosen ([`display`]).
    pub names: bool,
}

/// Every way the corner's buttons can stand without More taking pages' places, the best first: the
/// names in 1 row, ..., in `up` rows (none with the icons alone chosen, [`Widths::names`]), then the
/// icons alone in 1 row, ..., in `up` rows. A look's rank
/// is its place in the list. Each row holds the same count but the last (`ceil(n / rows)`), so the
/// first rows are the fuller; More, where the realm holds the chapters, is the last button.
pub fn looks(c: &Widths, up: usize) -> Vec<Block> {
    let n = c.name.len();
    let up = up.max(1);
    let mut out = Vec::with_capacity(2 * up);
    for &icons in if c.names { &[false, true][..] } else { &[true][..] } {
        let (widths, more) = if icons { (&c.icon, c.more_icon) } else { (&c.name, c.more_name) };
        let count = n + usize::from(c.chapters);
        for k in 1..=up {
            let per = count.div_ceil(k).max(1);
            let mut rows = Vec::new();
            let mut width: f32 = 0.0;
            let mut start = 0;
            while start < count {
                let row: Vec<Slot> = (start..(start + per).min(count)).map(|i| if i < n { Slot::Page(i) } else { Slot::More }).collect();
                let w: f32 = row.iter().map(|s| if let Slot::Page(i) = s { widths[*i] } else { more }).sum();
                width = width.max(w);
                rows.push(row);
                start += per;
            }
            if rows.is_empty() {
                rows.push(Vec::new());
            }
            out.push(Block { icons, rows, width });
        }
    }
    out
}

/// How a corner's buttons stand in `room` (13.22): the best of [`looks`] that fits; where even the
/// icons alone would need more than `up` rows, every row as full of icons as fits, the last place
/// More (a realm's table of contents holds the rest).
pub fn block(c: &Widths, room: f32, up: usize) -> Block {
    if let Some(b) = looks(c, up).into_iter().find(|b| b.width <= room) {
        return b;
    }
    let up = up.max(1);
    let one = c.icon.iter().copied().fold(c.more_icon.max(1.0), f32::max);
    let per = ((room / one).floor() as usize).max(1);
    let shown = (per * up).saturating_sub(1).min(c.name.len());
    let order: Vec<Slot> = (0..shown).map(Slot::Page).chain(std::iter::once(Slot::More)).collect();
    let rows = order.chunks(per).map(<[Slot]>::to_vec).collect();
    Block { icons: true, rows, width: per as f32 * one }
}

/// A bar's two corners sharing its `free` width (13.22): the best pair of looks ([`pair`]) that
/// leaves `clock` of it (the clock's band between the top two; 0 in the bottom bar), else the best
/// that fits without it, the clock giving way (clock.rs `fits`); where no pair fits at all, each its
/// share by its count of buttons, then the other's remainder. A bar holding one corner gives it all.
pub fn share(a: Option<&Widths>, b: Option<&Widths>, free: f32, clock: f32, up: usize) -> (Option<Block>, Option<Block>) {
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        (a, b) => {
            let alone = |c: &Widths| looks(c, up).into_iter().find(|l| l.width <= free - clock).unwrap_or_else(|| block(c, free, up));
            return (a.map(alone), b.map(alone));
        }
    };
    if let Some((x, y)) = pair(a, b, free - clock, up).or_else(|| pair(a, b, free, up)) {
        return (Some(x), Some(y));
    }
    let count = |c: &Widths| (c.name.len() + usize::from(c.chapters)) as f32;
    let first = block(a, free * count(a) / (count(a) + count(b)).max(1.0), up);
    let second = block(b, free - first.width, up);
    (Some(block(a, free - second.width, up)), Some(second))
}

/// Of every pair of [`looks`] that fits in `free` together, the one whose ranks add up least, then
/// the lower bar, then the one whose worse look is better; None where no pair fits.
fn pair(a: &Widths, b: &Widths, free: f32, up: usize) -> Option<(Block, Block)> {
    let (la, lb) = (looks(a, up), looks(b, up));
    let mut best: Option<((usize, usize, usize), usize, usize)> = None;
    for (i, x) in la.iter().enumerate() {
        for (j, y) in lb.iter().enumerate() {
            if x.width + y.width > free {
                continue;
            }
            let key = (i + j, x.rows.len().max(y.rows.len()), i.max(j));
            if best.as_ref().is_none_or(|(k, _, _)| key < *k) {
                best = Some((key, i, j));
            }
        }
    }
    best.map(|(_, i, j)| (la[i].clone(), lb[j].clone()))
}

/// The widths [`share`] needs of `r`'s `pages` as buttons ([`button_width`]).
pub fn widths(ctx: &egui::Context, theme: &Theme, menu: &Menu, r: &NavRealm, pages: &[&NavButton]) -> Widths {
    let more = more_button();
    let mode = display(ctx);
    Widths {
        names: mode.show_label(),
        name: pages.iter().map(|b| button_width(ctx, theme, b, true, mode.show_icon())).collect(),
        icon: pages.iter().map(|b| button_width(ctx, theme, b, false, true)).collect(),
        more_name: button_width(ctx, theme, &more, true, mode.show_icon()),
        more_icon: button_width(ctx, theme, &more, false, true),
        chapters: holds_chapters(menu, r),
    }
}

/// More's button: the Menu's word and three lines, opening the realm's table of contents.
fn more_button() -> NavButton {
    NavButton { id: String::new(), label: MORE_WORDS.into(), hint: MORE_HINT.into(), icon: String::new(), page: GuiPage::Menu, section: None, parts: Vec::new() }
}

/// One button: [`PAD`] before its icon (`icon`, always there without the name), between it and its
/// name (`name`), and after.
pub(super) fn button_width(ctx: &egui::Context, theme: &Theme, b: &NavButton, name: bool, icon: bool) -> f32 {
    if !name {
        return PAD + theme.nav_icon_size + PAD;
    }
    let icon = if icon { PAD + theme.nav_icon_size } else { 0.0 };
    let words = ctx.fonts_mut(|f| f.layout_no_wrap(t_dyn(&b.label).to_string(), FontId::proportional(theme.font_size_body), egui::Color32::PLACEHOLDER)).size().x;
    icon + PAD + words + PAD
}

/// What a press in a corner's rows chose.
#[derive(Debug, PartialEq)]
pub enum Pressed {
    /// A page, as a row of the Menu opens it.
    Page(NavButton),
    /// More: the realm's table of contents.
    More,
}

/// The realm's buttons in `rect` (in its section after its corner): `block`'s rows top to bottom,
/// each `row_h` tall, a left-hand corner's from the rect's left, a right-hand one's ending at its
/// right (the corner stands at the window's edge); `here`: the page on screen's button, marked;
/// `below`: the line a top corner's hints open under, so a first row's hint never covers the rows
/// beneath it. What was pressed, if anything. Made in order, so Tab goes along each row and on to the next.
#[allow(clippy::too_many_arguments)]
pub fn rows(ui: &mut egui::Ui, theme: &Theme, r: &NavRealm, pages: &[&NavButton], block: &Block, rect: Rect, row_h: f32, here: Option<&str>, below: Option<f32>) -> Option<Pressed> {
    let colour = corners::colour(theme, r);
    let font = FontId::proportional(theme.font_size_body);
    let more = more_button();
    let icons = block.icons || display(ui.ctx()).show_icon();
    let mut pressed = None;
    for (k, row) in block.rows.iter().enumerate() {
        let buttons: Vec<(&NavButton, Slot)> = row.iter().filter_map(|s| match s {
            Slot::Page(i) => pages.get(*i).map(|b| (*b, *s)),
            Slot::More => Some((&more, *s)),
        }).collect();
        let w: Vec<f32> = buttons.iter().map(|(b, _)| button_width(ui.ctx(), theme, b, !block.icons, icons)).collect();
        let total: f32 = w.iter().sum();
        let mut x = if r.corner.left() { rect.left() } else { rect.right() - total };
        let top = rect.top() + k as f32 * row_h;
        for ((b, slot), w) in buttons.into_iter().zip(w) {
            let at = Rect::from_min_size(egui::pos2(x, top), Vec2::new(w, row_h));
            let (id, icon): (Id, Option<IconFn>) = match slot {
                Slot::Page(_) => (button_id(&b.id), crate::gui::widgets::icons::named(&b.icon)),
                Slot::More => (more_id(&r.id), Some(super::bar::paint_lines)),
            };
            let icon = icon.filter(|_| icons);
            let marked = matches!(slot, Slot::Page(_)) && here == Some(b.id.as_str());
            if paint_button(ui, theme, b, id, at, icon, !block.icons, marked, colour, &font, below).clicked() {
                pressed = Some(match slot {
                    Slot::Page(_) => Pressed::Page(b.clone()),
                    Slot::More => Pressed::More,
                });
            }
            x += w;
        }
    }
    pressed
}

/// A painter of an icon in a rect, in an ink.
pub(super) type IconFn = fn(&Painter, Rect, egui::Color32);

/// A page's button in a section's rows, by egui id.
pub(crate) fn button_id(page: &str) -> Id {
    Id::unique((BUTTON_ID, "page", page))
}

/// A realm's More button, by egui id.
pub(crate) fn more_id(realm: &str) -> Id {
    Id::unique((BUTTON_ID, "more", realm))
}

/// One button in `rect`: its icon (`icon`, its painter; None with the names alone), its name (`name`), its hint; marked in the
/// realm's `colour` when it is the page on screen (`here`). Its screen-reader name is its words either
/// way.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_button(ui: &mut egui::Ui, theme: &Theme, b: &NavButton, id: Id, rect: Rect, icon: Option<IconFn>, name: bool, here: bool, colour: egui::Color32, font: &FontId, below: Option<f32>) -> Response {
    let words = t_dyn(&b.label);
    let resp = em::named(ui.interact(rect, id, Sense::click()), true, Some(here), words);
    let resp = if name { resp } else { resp.called(words) };
    let resp = match below {
        Some(y) => resp.hint_dyn_below(y, &b.hint),
        None => resp.hint_dyn(&b.hint),
    };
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
    let size = theme.nav_icon_size;
    let ir = Rect::from_min_size(egui::pos2(rect.left() + PAD, rect.center().y - size * 0.5), Vec2::splat(size));
    let mut left = rect.left() + PAD;
    if let Some(paint) = icon {
        paint(p, ir, ink);
        left = ir.right() + PAD;
    }
    if name {
        let g = p.layout_no_wrap(words.to_string(), font.clone(), ink);
        p.galley(egui::pos2(left, rect.center().y - g.size().y * 0.5), g, ink);
    }
    resp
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
