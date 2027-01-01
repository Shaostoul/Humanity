//! The top menu as data (docs/design/navigation.md, section 13; rung 1, 2026-11-03; rung 2, the
//! desktop's two rows, the same day).
//!
//! `data/gui/navigation.json` holds the design's categories (eight, Stuff the ninth since 2026-12-10,
//! Cheats the tenth since 2026-12-11, in the operator's order of that day) and every page placed in them,
//! what a person can reach that the design's rows leave out (`outside`, each with its reason), the
//! desktop's timings (the second row's preview), and what the website's
//! single row shows until rung 5 draws its two rows (`today_row`). Both apps draw from it: the
//! desktop's two rows through [`menu`] (pages/escape_menu.rs), the website's row through
//! scripts/gen-navigation.js, which writes the website's part into web/shared/shell.js. The file's
//! own `_comment` says what each field means.
//!
//! THE DESKTOP'S ROWS ([`Menu::desktop`]): each category, its own page its primary button, and
//! under it the items that have a desktop page, in the file's order. An item the desktop has no
//! page for yet (a page the design adds, `new`, or one the website alone has) is not drawn: a row
//! shows only pages that exist, and never under another page's name.
//!
//! THE FOUR CORNERS ([`Menu::realms`], docs/design/navigation-redesign.md 13.8, rung 1,
//! 2026-12-14): the file's `realms`, the operator's Life, System, Play and Society, each with its
//! corner, colour token and groups of the file's own entries by id; resolved here into the desktop's
//! buttons ([`NavRealm`]), and [`Menu::realm_of`] says which realm the page on screen belongs to.
//! Every category and item is in exactly one group ([`check_realms`]). pages/menu/corners.rs draws them.
//!
//! READ once, when the menu is first drawn, and again when the file is saved ([`reload`], from
//! engine/hot_reload_gates.rs): never each frame, and nothing else is kept. A file this version
//! cannot read is refused WHOLE, naming the entry and what is wrong with it ([`parse`]): a word
//! key that is not in data/i18n/en.json, a page that is not a page, a part a page does not have,
//! an id or a page in two places, a category with no page or no desktop picture, a timing out of
//! its range, a field it does not know. At start the copy built into the exe is then used (with
//! the log line every built-in copy writes); on a save while the app runs, the menu keeps what it
//! had. The tests (navigation_tests.rs) hold both copies to the rules, so the built-in one always
//! reads.
//!
//! COST: [`menu`] is a read lock and a reference count each frame; the rows' ids were turned into
//! pages when the file was read.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::{Arc, RwLock};

use egui::Color32;
use serde::Deserialize;

use crate::gui::theme::{RealmShades, Theme};
use crate::gui::GuiPage;

mod developer;
pub use developer::show_developer;

/// The file, under the data folder.
pub const FILE: &str = "gui/navigation.json";

/// The world's character picker, as an entry's `section` on the page `none` (the world).
pub const PICKER: &str = "picker";

/// One of the design's categories: a page of its own, with its other pages (`items`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub id: String,
    /// Its words, a key in data/i18n/en.json.
    pub label: String,
    /// Its hint, a key in data/i18n/en.json.
    pub hint: String,
    /// A name in web/shared/icons.js (`humanity`: the brand H); the desktop draws its own picture
    /// of each name (widgets/icons.rs `named`).
    pub icon: String,
    /// A theme token by name ([`colour_of`]).
    pub colour: String,
    /// The desktop page (a `dispatch::page_id`). Every category has one: its primary button.
    #[serde(default)]
    pub page: Option<String>,
    /// The part of that page it opens.
    #[serde(default)]
    pub section: Option<String>,
    /// The website address, or none.
    #[serde(default)]
    pub web: Option<String>,
    /// No website page, by nature (Cheats, 2026-12-11: the game runs on the desktop). The website's
    /// Menu page lists it dimmed with "In the desktop app", opening /download.
    #[serde(default)]
    pub desktop_only: bool,
    /// Its own page is the developer's: listed in Developer mode only (navigation/developer.rs).
    #[serde(default)]
    pub developer: bool,
    /// Its other pages; none is fine (Cheats has no row).
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default, rename = "_note")]
    pub note: Option<String>,
}

/// A page in a category's row.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub icon: String,
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub web: Option<String>,
    /// No website page, by nature (the website will show it dimmed, opening /download).
    #[serde(default)]
    pub desktop_only: bool,
    /// No desktop page, by nature.
    #[serde(default)]
    pub web_only: bool,
    /// A page the design adds and has not built yet.
    #[serde(default)]
    pub new: bool,
    /// The developer's page: listed in Developer mode only (navigation/developer.rs).
    #[serde(default)]
    pub developer: bool,
    #[serde(default, rename = "_note")]
    pub note: Option<String>,
}

/// Something a person can reach that the design's rows leave out, and why.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub web: Option<String>,
    pub why: String,
}

/// The desktop's timings, in milliseconds (section 4.1 of the design).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timings {
    /// How long the pointer rests on another category's button before the second row previews it.
    pub preview_rest_ms: u32,
    /// How long the preview stays after the pointer leaves both rows.
    pub preview_leave_ms: u32,
}

impl Default for Timings {
    /// The design's numbers, for a menu that could not be read at all.
    fn default() -> Self {
        Timings { preview_rest_ms: 200, preview_leave_ms: 300 }
    }
}

/// The sizes of everything the top bar's panel offers to press (pages/menu/size_button.rs, 13.32), in
/// percent, the smallest first.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sizes {
    pub offered: Vec<f32>,
}

/// The one-row top bar's breadcrumb (docs/design/navigation-redesign.md section 2, rung 1): which
/// category's page the H opens, and the characters offered between the levels.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breadcrumb {
    /// The id of the category whose page is Home (the H).
    pub home: String,
    /// The separator a person who chose none sees, by id.
    pub default_separator: String,
    pub separators: Vec<Separator>,
}

/// One character the breadcrumb can show between its levels.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Separator {
    pub id: String,
    /// The character itself (one or two), drawn in the bar's text font.
    pub text: String,
    /// Its name's key in data/i18n/en.json, for the choice.
    pub label: String,
    /// What choosing it changes, a key in data/i18n/en.json.
    pub hint: String,
}

/// The Menu page's chapters after the categories (section 4), and how many chapters the title
/// screen's table of contents sets side by side.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MenuChapters {
    /// The most chapters the title screen's table of contents sets side by side on a wide screen
    /// (pages/title.rs `draw_hub`: as many as the width holds, up to this; a phone has one).
    #[serde(default = "default_title_columns")]
    pub title_columns: usize,
    pub chapters_after: Vec<Chapter>,
}

fn default_title_columns() -> usize {
    4
}

impl Default for MenuChapters {
    /// For a menu that could not be read at all: no chapters after the categories, four columns.
    fn default() -> Self {
        MenuChapters { title_columns: default_title_columns(), chapters_after: Vec::new() }
    }
}

/// One chapter of the Menu page that is not a category: what it draws is its `kind`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chapter {
    pub id: String,
    pub kind: ChapterKind,
    pub label: String,
    pub hint: String,
    /// With the four corners, the realm whose table of contents this chapter closes (13.19,
    /// 2026-12-18: the corners have no Menu button, so Help and How buttons show close System's).
    /// None: only on the Menu page that lists every page.
    #[serde(default)]
    pub realm: Option<String>,
}

/// What a chapter of the Menu draws (pages/menu/mod.rs). A kind this version does not know is refused
/// with the rest of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChapterKind {
    /// The guidance for the page the Menu was opened over, and the keys on a computer.
    Help,
    /// How buttons show, the breadcrumb's separator and, on a computer, which top bar.
    BarChoices,
}

/// A group of the website's single row: its CSS class and its entries' ids.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebGroup {
    pub class: String,
    pub items: Vec<String>,
}

/// What the website's single row shows until rung 5.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TodayRow {
    pub web: Vec<WebGroup>,
    /// An entry's id to the older key the website lights its tab by, where the two differ.
    #[serde(default)]
    pub web_active: BTreeMap<String, String>,
    /// An entry's id to the words (a key) the website's tab still shows, where they differ.
    #[serde(default)]
    pub web_label: BTreeMap<String, String>,
}

/// THE FOUR CORNERS (docs/design/navigation-redesign.md 13.7 and 13.8, rung 1, 2026-12-14): the
/// operator's Life, System, Play and Society, each in a corner of a computer's window, and every
/// page sorted into their groups.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Realms {
    /// How a corner's word is set (question 1 of 13.9).
    #[serde(default)]
    pub label_style: LabelStyle,
    /// How tall each page's icon with its name stands at most in its corner's column, in points (13.40): 44 in a window
    /// about 1,300 wide, this much on a large screen, its icon and name as much larger; the icons alone at most 44 (13.25). On
    /// a lower window less, down to [`ICON_LEAST`], then More for the rest (pages/menu/realm_buttons.rs `named`, `columns`).
    #[serde(default = "icon_height")]
    pub icon_height: f32,
    /// The widest a corner's column stands with each page's name under its icon (13.36), in points: as wide as its longest
    /// name asks up to this, and a longer name is drawn smaller.
    #[serde(default = "names_width")]
    pub names_width: f32,
    /// The narrowest window whose columns have the names, in points: a narrower one needs the room for its pages.
    #[serde(default = "names_from")]
    pub names_from: f32,
    /// In the operator's order (Life, System, Play, Society): the order screen readers meet them.
    #[serde(default)]
    pub list: Vec<Realm>,
}

/// [`Realms::icon_height`] where the file says nothing: a finger's.
fn icon_height() -> f32 {
    60.0
}

/// [`Realms::names_width`] where the file says nothing.
fn names_width() -> f32 {
    84.0
}

/// [`Realms::names_from`] where the file says nothing.
fn names_from() -> f32 {
    1000.0
}

/// The least and the most [`Realms::names_width`] may be.
const NAMES_WIDTH: std::ops::RangeInclusive<f32> = 48.0..=200.0;

/// The least a page's icon stands in its corner's column, and the most the file may ask for.
pub const ICON_LEAST: f32 = 28.0;
const ICON_MOST: f32 = 96.0;

/// How a corner's word is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelStyle {
    /// The icon in the very corner of a triangle the bar's height, the word beside it in the bar.
    #[default]
    Level,
    /// The operator's drawing: the word at 45 degrees on a larger triangle (the theme's
    /// `realm_corner_size`), which reaches over the corner of the page.
    Diagonal,
}

/// A corner of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Corner; 4] = [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight];
    /// At the top of the window.
    pub fn top(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::TopRight)
    }
    /// At the left of the window.
    pub fn left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }
}

/// One realm as written: its words, icon, colour token, corner and groups.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Realm {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub icon: String,
    /// A theme token by name ([`realm_shades_of`]).
    pub colour: String,
    pub corner: Corner,
    /// The page its corner opens (13.22, the operator, 2026-12-21: "Instead of clicking on life and
    /// going to a submenu, just go to the life page with its data and what not"): the id of one of
    /// its own entries.
    pub page: String,
    /// The corner's hint, saying so; `hint` is its table of contents' (a phone's Menu, the slanted
    /// words' corners).
    pub corner_hint: String,
    /// Its corner is the chat button instead (13.38; realm_buttons.rs `is_chat`).
    #[serde(default)]
    pub chat_corner: bool,
    /// What its table of contents opens with: ids of `outside` entries, each shown where it exists (the title
    /// screen in the app, the front page on the website; 13.39), and its own `page` where the corner is that
    /// page's one button (the Game page, 2026-12-31).
    #[serde(default)]
    pub first: Vec<String>,
    pub groups: Vec<Group>,
}

/// One group of a realm: its words and the entries in it, by id.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: String,
    pub label: String,
    pub items: Vec<GroupItem>,
}

/// An entry of a group: the id of one of the file's entries, or that id with the words its page has
/// where the entry's own name its category in the two rows (the own-life category: its button says
/// Life, its page is Home plans). The second form goes when the two rows go (13.8, rung 2).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum GroupItem {
    Id(String),
    Named(NamedItem),
}

/// [`GroupItem::Named`]: an entry's id with the words its page goes by here, and the other pages
/// FOLDED INTO IT (`parts`, 13.23, the operator, 2026-12-21, asked whether the corners' 45 buttons
/// could become 27: "Fold them all"). A realm shows one button for the lot, with these words; tabs
/// in the top bar (pages/menu/parts_strip.rs; 13.28) go between them, this entry's page
/// first, by its own name, then the parts in this order. No page is lost: a part is a page of its own
/// still, in one place in the realms.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedItem {
    pub id: String,
    pub label: String,
    pub hint: String,
    /// The button's icon, where it is not the entry's own.
    #[serde(default)]
    pub icon: Option<String>,
    /// The entries folded into this one, by id.
    #[serde(default)]
    pub parts: Vec<String>,
}

impl GroupItem {
    /// The entry's id.
    pub fn id(&self) -> &str {
        match self {
            GroupItem::Id(id) => id,
            GroupItem::Named(n) => &n.id,
        }
    }
    /// The ids of the entries folded into it ([`NamedItem::parts`]).
    pub fn parts(&self) -> &[String] {
        match self {
            GroupItem::Id(_) => &[],
            GroupItem::Named(n) => &n.parts,
        }
    }
}

/// `data/gui/navigation.json`, as written.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    #[serde(default, rename = "_comment")]
    pub comment: serde_json::Value,
    pub categories: Vec<Category>,
    #[serde(default)]
    pub outside: Vec<Outside>,
    pub timings: Timings,
    pub sizes: Sizes,
    #[serde(default)]
    pub breadcrumb: Breadcrumb,
    #[serde(default)]
    pub menu: MenuChapters,
    #[serde(default)]
    pub realms: Realms,
    pub today_row: TodayRow,
}

/// Where an entry sits in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Category,
    Item,
    Outside,
}

/// Any entry of the file, by reference: what the rules (and the tests) ask of every one.
#[derive(Debug, Clone, Copy)]
pub struct Place<'a> {
    pub kind: Kind,
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub hint: Option<&'a str>,
    pub page: Option<&'a str>,
    pub section: Option<&'a str>,
    pub web: Option<&'a str>,
    pub desktop_only: bool,
    pub web_only: bool,
    pub new: bool,
}

impl File {
    /// Every entry: each category, then its items, then what is outside the rows.
    pub fn places(&self) -> Vec<Place<'_>> {
        let mut out = Vec::new();
        for c in &self.categories {
            out.push(Place {
                kind: Kind::Category,
                id: &c.id,
                label: Some(&c.label),
                hint: Some(&c.hint),
                page: c.page.as_deref(),
                section: c.section.as_deref(),
                web: c.web.as_deref(),
                desktop_only: c.desktop_only,
                web_only: false,
                new: false,
            });
            for i in &c.items {
                out.push(Place {
                    kind: Kind::Item,
                    id: &i.id,
                    label: Some(&i.label),
                    hint: Some(&i.hint),
                    page: i.page.as_deref(),
                    section: i.section.as_deref(),
                    web: i.web.as_deref(),
                    desktop_only: i.desktop_only,
                    web_only: i.web_only,
                    new: i.new,
                });
            }
        }
        for o in &self.outside {
            out.push(Place {
                kind: Kind::Outside,
                id: &o.id,
                label: o.label.as_deref(),
                hint: o.hint.as_deref(),
                page: o.page.as_deref(),
                section: o.section.as_deref(),
                web: o.web.as_deref(),
                desktop_only: false,
                web_only: false,
                new: false,
            });
        }
        out
    }
}

/// One button of the desktop's rows, its entry resolved: a category's own (its primary button) or
/// one of its items.
#[derive(Debug, Clone, PartialEq)]
pub struct NavButton {
    pub id: String,
    /// Its words' key in data/i18n/en.json.
    pub label: String,
    /// Its hint's key in data/i18n/en.json.
    pub hint: String,
    /// Its icon's name (widgets/icons.rs `named` draws the desktop's picture of it).
    pub icon: String,
    pub page: GuiPage,
    /// The part of the page it opens: one of the Dev page's parts, or the world's `picker`.
    pub section: Option<String>,
    /// A realm's button holding pages folded into one (13.23, [`NamedItem::parts`]): each page the
    /// desktop has, by its own name, the button's own first; what the tabs of those pages show
    /// (pages/menu/parts_strip.rs). Empty for a button that is one page.
    pub parts: Vec<NavButton>,
}

impl NavButton {
    /// This button, or the part folded into it, that opens this page and part of it exactly.
    fn opens(&self, page: GuiPage, section: Option<&str>) -> bool {
        let one = |b: &NavButton| b.page == page && !b.picker() && b.section.as_deref() == section;
        one(self) || self.parts.iter().any(one)
    }
    /// The character picker rather than the world itself (Characters).
    pub fn picker(&self) -> bool {
        self.page == GuiPage::None && self.section.as_deref() == Some(PICKER)
    }
}

/// A category as the desktop draws it: its primary button, and the row under it.
#[derive(Debug, Clone, PartialEq)]
pub struct NavCategory {
    pub id: String,
    /// A theme token by name ([`colour_of`]).
    pub colour: String,
    /// Its own page.
    pub button: NavButton,
    /// Its other pages the desktop has, in the file's order.
    pub items: Vec<NavButton>,
}

/// A realm as the desktop draws it (the four corners): its words, icon, colour token and corner, and
/// its groups holding the pages the desktop has.
#[derive(Debug, Clone, PartialEq)]
pub struct NavRealm {
    pub id: String,
    /// Its words' key in data/i18n/en.json.
    pub label: String,
    /// Its hint's key in data/i18n/en.json.
    pub hint: String,
    /// Its icon's name (widgets/icons.rs `named`).
    pub icon: String,
    /// A theme token by name ([`realm_shades_of`]).
    pub colour: String,
    pub corner: Corner,
    /// The id of the page its corner opens, one of its own (13.22; realm_buttons.rs `own_page`).
    pub page: String,
    /// The corner's hint's key in data/i18n/en.json.
    pub corner_hint: String,
    /// Its corner is the chat button instead (13.38; realm_buttons.rs `is_chat`).
    pub chat_corner: bool,
    /// What its table of contents opens with, before its groups, never in its column (13.39).
    pub first: Vec<NavButton>,
    /// Its groups in the file's order, each with the pages the desktop has (a group with none is
    /// left out); drawn A to Z in the language shown in its table of contents (pages/menu/corners.rs
    /// `sorted`), and in the file's order as buttons after its corner (realm_buttons.rs `pages`).
    pub groups: Vec<NavGroup>,
}

impl NavRealm {
    /// Its own page where no group holds it: the corner is its one button, and its table of contents opens with it
    /// (the Game page, 2026-12-31). None where its page is a button in its column too (Life's Profile).
    pub fn corner_page(&self) -> Option<&NavButton> {
        self.first.iter().find(|b| b.id == self.page)
    }
}

/// One group of a realm as the desktop draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct NavGroup {
    pub id: String,
    /// Its words' key in data/i18n/en.json.
    pub label: String,
    pub items: Vec<NavButton>,
}

/// The menu, read: the file, and the desktop's two rows resolved from it.
#[derive(Debug, Clone, Default)]
pub struct Menu {
    pub file: File,
    pub desktop: Vec<NavCategory>,
    /// The pages outside the rows that have words of their own (Relay Control, the Menu page), as
    /// buttons: the breadcrumb names them.
    pub outside: Vec<NavButton>,
    /// The four corners' realms, in the file's order (the operator's).
    pub realms: Vec<NavRealm>,
    /// With Developer mode off, the menu this one leaves pages out of; None in the whole menu itself.
    pub whole: Option<Arc<Menu>>,
}

impl Menu {
    /// The menu with every page in it, whatever Developer mode says: where a page on screen belongs is
    /// asked of this one, since a page the menus leave out can still be open.
    pub fn whole(&self) -> &Menu {
        self.whole.as_deref().unwrap_or(self)
    }

    /// Where the page on screen sits in the rows: its category, and the item when it is not the
    /// category's own page. `dev_section` is the Dev page's open part (`GuiState.shell.active_dev_section`):
    /// the Dev page's parts are items of the Dev row, and any other part is the Dev page itself.
    /// None for a page the rows leave out (the title screen, Relay Control from the chat's sidebar).
    pub fn place_of(&self, page: GuiPage, dev_section: &str) -> Option<(usize, Option<usize>)> {
        let section = (page == GuiPage::Dev).then_some(dev_section);
        for (ci, c) in self.desktop.iter().enumerate() {
            if let Some(ii) = c.items.iter().position(|b| b.page == page && b.section.as_deref() == section && !b.picker()) {
                return Some((ci, Some(ii)));
            }
        }
        self.desktop.iter().position(|c| c.button.page == page).map(|ci| (ci, None))
    }

    /// The realm the page on screen belongs to (its corner is lit and its colour lines the top bar).
    /// `dev_section` as for [`Menu::place_of`]: a Dev part listed in a group is that part's realm,
    /// any other part the Dev page's. None for a page in no realm (the title screen, the Menu page).
    pub fn realm_of(&self, page: GuiPage, dev_section: &str) -> Option<usize> {
        self.realm_button(page, dev_section).map(|(ri, _)| ri)
    }

    /// The realm and the button of the page on screen ([`Menu::realm_of`]): the button that names the
    /// page and its part exactly, itself or among the pages folded into it (13.23), else the one that
    /// names the whole page (the Dev page for a part no group lists). The world's character picker is
    /// never the page on screen.
    pub fn realm_button(&self, page: GuiPage, dev_section: &str) -> Option<(usize, &NavButton)> {
        let section = (page == GuiPage::Dev).then_some(dev_section);
        let find = |part: Option<&str>| {
            self.whole().realms.iter().enumerate().find_map(|(ri, r)| {
                r.groups.iter().flat_map(|g| g.items.iter()).find(|b| b.opens(page, part)).map(|b| (ri, b))
            })
        };
        // The realm's own page where its corner is its one button (the file's `first`): the Game page.
        let corner = || self.whole().realms.iter().enumerate().find_map(|(ri, r)| r.corner_page().filter(|b| b.opens(page, None)).map(|b| (ri, b)));
        find(section).or_else(|| find(None)).or_else(corner)
    }

    /// The realm with this id.
    pub fn realm_index(&self, id: &str) -> Option<usize> {
        self.realms.iter().position(|r| r.id == id)
    }

    /// The Boot page's choices (Settings > Account; operator 2026-12-11, "Yes, open Title"): the
    /// title screen first, its default, then every page of the rows in the file's order, each page
    /// once (the Dev page's parts are the Dev page) and never the world. Read from this file so a
    /// page added to the rows is a choice by itself (infinite-of-x), named by its own words.
    pub fn boot_pages(&self) -> Vec<&NavButton> {
        let title = self.outside.iter().filter(|b| b.page == GuiPage::Title);
        let rows = self.desktop.iter().flat_map(|c| std::iter::once(&c.button).chain(c.items.iter()));
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for b in title.chain(rows) {
            if b.page == GuiPage::None || seen.contains(&b.page) {
                continue;
            }
            seen.push(b.page);
            out.push(b);
        }
        out
    }
}

/// The theme tokens a menu category may name (data/gui/theme.ron): one per category. A name not
/// here is refused when the file is read, so a typo is an error rather than a grey button.
pub fn colour_of(name: &str) -> Option<fn(&Theme) -> Color32> {
    Some(match name {
        "nav_cat_humanity" => Theme::nav_cat_humanity,
        "nav_cat_play" => Theme::nav_cat_play,
        "nav_cat_chat" => Theme::nav_cat_chat,
        "nav_cat_own_life" => Theme::nav_cat_own_life,
        "nav_cat_stuff" => Theme::nav_cat_stuff,
        "nav_cat_apps" => Theme::nav_cat_apps,
        "nav_cat_library" => Theme::nav_cat_library,
        "nav_cat_dev" => Theme::nav_cat_dev,
        "nav_cat_cheats" => Theme::nav_cat_cheats,
        "nav_cat_settings" => Theme::nav_cat_settings,
        _ => return None,
    })
}

/// The theme tokens a realm may name (data/gui/theme.ron): one per realm, each with its brighter and
/// its deeper shade beside it. A name not here is refused
/// when the file is read, so a typo is an error rather than a grey corner.
pub fn realm_shades_of(name: &str) -> Option<fn(&Theme) -> RealmShades> {
    Some(match name {
        "realm_life" => Theme::realm_life,
        "realm_system" => Theme::realm_system,
        "realm_play" => Theme::realm_play,
        "realm_society" => Theme::realm_society,
        _ => return None,
    })
}

/// The file's text, read and checked; refused whole (naming the entry and what is wrong) when any
/// of it breaks a rule, so the menu is never half a file.
pub fn parse(text: &str) -> Result<Menu, String> {
    let file: File = serde_json::from_str(text).map_err(|e| e.to_string())?;
    check(&file)?;
    check_breadcrumb_and_chapters(&file)?;
    check_realms(&file)?;
    developer::check(&file)?;
    let desktop = desktop_rows(&file)?;
    let mut realms = desktop_realms(&file)?;
    let mut outside = Vec::new();
    for o in &file.outside {
        let (Some(page), Some(label), Some(hint)) = (o.page.as_deref(), o.label.as_deref(), o.hint.as_deref()) else { continue };
        let Some(page) = crate::gui::dispatch::page_from_id(page) else { continue };
        let icon = o.icon.clone().unwrap_or_default();
        outside.push(NavButton { id: o.id.clone(), label: label.to_string(), hint: hint.to_string(), icon, page, section: o.section.clone(), parts: Vec::new() });
    }
    let rows: Vec<&NavButton> = desktop.iter().flat_map(|c| std::iter::once(&c.button).chain(&c.items)).collect();
    for (r, written) in realms.iter_mut().zip(&file.realms.list) {
        r.first = written.first.iter().filter_map(|id| outside.iter().chain(rows.iter().copied()).find(|b| &b.id == id).cloned()).collect();
    }
    Ok(Menu { file, desktop, outside, realms, whole: None })
}

/// The four corners' rules (13.8): each realm's id once and a corner of its own, its words keys, its
/// colour a realm token, its icon one the desktop draws; each group's id once in its realm, its words
/// a key, never empty; each item an entry of this file, and every category and every item of the
/// file in exactly one group (none lost, none twice), an `outside` entry in one at most. A file
/// with no realms at all passes (the corners then have nothing to draw); the shipped one has four.
fn check_realms(file: &File) -> Result<(), String> {
    let r = &file.realms;
    if r.list.is_empty() {
        return Ok(());
    }
    if !(ICON_LEAST..=ICON_MOST).contains(&r.icon_height) {
        return Err(format!("realms: `icon_height` is {ICON_LEAST} to {ICON_MOST} (how tall a page's icon stands in its corner's column)"));
    }
    if !NAMES_WIDTH.contains(&r.names_width) {
        return Err(format!("realms: `names_width` is {} to {} (how wide a column with names under its icons may be)", NAMES_WIDTH.start(), NAMES_WIDTH.end()));
    }
    if !(0.0..=8000.0).contains(&r.names_from) {
        return Err("realms: `names_from` is 0 to 8000 (the narrowest window with names under its icons)".into());
    }
    let places = file.places();
    let kinds: BTreeMap<&str, Kind> = places.iter().map(|p| (p.id, p.kind)).collect();
    let mut ids: HashSet<&str> = HashSet::new();
    let mut corners: HashSet<Corner> = HashSet::new();
    let mut placed: BTreeMap<&str, String> = BTreeMap::new();
    for realm in &r.list {
        let who = format!("realms: the realm `{}`", realm.id);
        if !is_id(&realm.id) || !ids.insert(&realm.id) {
            return Err(format!("{who}: an id is lower-case letters, digits and _, once in the list"));
        }
        if !corners.insert(realm.corner) {
            return Err(format!("{who}: its corner is another realm's already (each corner holds one)"));
        }
        for key in [&realm.label, &realm.hint, &realm.corner_hint] {
            if !humanity_core::i18n::has(key) {
                return Err(format!("{who}: `{key}` is not a key in data/i18n/en.json"));
            }
        }
        // The page its corner opens is one of its own, and one the desktop has.
        if !realm.first.contains(&realm.page) && !realm.groups.iter().any(|g| g.items.iter().any(|i| i.id() == realm.page)) {
            return Err(format!("{who}: its page `{}` is in none of its groups, and not in `first`", realm.page));
        }
        if !places.iter().any(|p| p.id == realm.page && p.page.is_some()) {
            return Err(format!("{who}: its page `{}` is no desktop page", realm.page));
        }
        for id in &realm.first {
            let Some(p) = places.iter().find(|p| p.id == id && p.label.is_some() && p.hint.is_some() && (p.page.is_some() || p.web.is_some())) else {
                return Err(format!("{who}: `first` names `{id}`, which is no entry of this file with words and a page"));
            };
            // A page of the rows stands here only as the page its corner opens: the corner is its button.
            if p.kind != Kind::Outside {
                if id != &realm.page {
                    return Err(format!("{who}: `first` names `{id}`, a page of the rows its corner does not open (it goes in a group)"));
                }
                if let Some(place) = placed.insert(p.id, format!("{}/first", realm.id)) {
                    return Err(format!("{who}: `{id}` is in {place} already (a page sits in one place)"));
                }
            }
        }
        if realm_shades_of(&realm.colour).is_none() {
            return Err(format!("{who}: `{}` is not a theme token a realm may name", realm.colour));
        }
        if crate::gui::widgets::icons::named(&realm.icon).is_none() {
            return Err(format!("{who}: its icon `{}` has no desktop picture (src/gui/widgets/icons.rs `named`)", realm.icon));
        }
        let mut groups: HashSet<&str> = HashSet::new();
        for g in &realm.groups {
            let who = format!("{who}, group `{}`", g.id);
            if !is_id(&g.id) || !groups.insert(&g.id) {
                return Err(format!("{who}: an id is lower-case letters, digits and _, once in its realm"));
            }
            if !humanity_core::i18n::has(&g.label) {
                return Err(format!("{who}: `{}` is not a key in data/i18n/en.json", g.label));
            }
            if g.items.is_empty() {
                return Err(format!("{who} holds nothing"));
            }
            for item in &g.items {
                let id = item.id();
                if !kinds.contains_key(id) {
                    return Err(format!("{who}: `{id}` is no entry of this file"));
                }
                if let GroupItem::Named(n) = item {
                    for key in [&n.label, &n.hint] {
                        if !humanity_core::i18n::has(key) {
                            return Err(format!("{who}: `{id}`'s words `{key}` are not a key in data/i18n/en.json"));
                        }
                    }
                }
                if let GroupItem::Named(NamedItem { icon: Some(icon), .. }) = item {
                    if crate::gui::widgets::icons::named(icon).is_none() {
                        return Err(format!("{who}: `{id}`'s icon `{icon}` has no desktop picture (src/gui/widgets/icons.rs `named`)"));
                    }
                }
                // The entry and each folded into it (13.23), each in one place.
                for id in std::iter::once(id).chain(item.parts().iter().map(String::as_str)) {
                    if !kinds.contains_key(id) {
                        return Err(format!("{who}: the part `{id}` is no entry of this file"));
                    }
                    if let Some(first) = placed.insert(id, format!("{}/{}", realm.id, g.id)) {
                        return Err(format!("{who}: `{id}` is in {first} already (a page sits in one place)"));
                    }
                }
            }
        }
    }
    for p in &places {
        if p.kind != Kind::Outside && !placed.contains_key(p.id) {
            return Err(format!("realms: the entry `{}` is in no realm's group (every category and item is in one)", p.id));
        }
    }
    Ok(())
}

/// The realms with their items turned into the desktop's buttons (the file is checked first): an
/// entry with no desktop page is left out, and so is a group left with nothing.
fn desktop_realms(file: &File) -> Result<Vec<NavRealm>, String> {
    let places = file.places();
    let icons: BTreeMap<&str, &str> = file
        .categories
        .iter()
        .flat_map(|c| std::iter::once((c.id.as_str(), c.icon.as_str())).chain(c.items.iter().map(|i| (i.id.as_str(), i.icon.as_str()))))
        .chain(file.outside.iter().map(|o| (o.id.as_str(), o.icon.as_deref().unwrap_or(""))))
        .collect();
    let mut out = Vec::new();
    for realm in &file.realms.list {
        let mut groups = Vec::new();
        for g in &realm.groups {
            let mut items = Vec::new();
            for item in &g.items {
                // The entry by its own words, then each folded into it (13.23): the pages the desktop has.
                let mut held = Vec::new();
                for id in std::iter::once(item.id()).chain(item.parts().iter().map(String::as_str)) {
                    let Some(p) = places.iter().find(|p| p.id == id) else { continue };
                    let (Some(page), Some(label), Some(hint)) = (p.page, p.label, p.hint) else { continue };
                    let Some(page) = crate::gui::dispatch::page_from_id(page) else {
                        return Err(format!("realms: `{}`: `{page}` is not a desktop page", p.id));
                    };
                    let icon = icons.get(p.id).copied().unwrap_or("").to_string();
                    held.push(NavButton { id: p.id.to_string(), label: label.to_string(), hint: hint.to_string(), icon, page, section: p.section.map(str::to_string), parts: Vec::new() });
                }
                // Its button opens the first of them, under the item's own words where it gives some.
                let Some(mut b) = held.first().cloned() else { continue };
                if let GroupItem::Named(n) = item {
                    (b.label, b.hint) = (n.label.clone(), n.hint.clone());
                    if let Some(icon) = &n.icon {
                        b.icon = icon.clone();
                    }
                }
                if held.len() > 1 {
                    b.parts = held;
                }
                items.push(b);
            }
            if !items.is_empty() {
                groups.push(NavGroup { id: g.id.clone(), label: g.label.clone(), items });
            }
        }
        out.push(NavRealm {
            id: realm.id.clone(),
            label: realm.label.clone(),
            hint: realm.hint.clone(),
            icon: realm.icon.clone(),
            colour: realm.colour.clone(),
            corner: realm.corner,
            page: realm.page.clone(),
            corner_hint: realm.corner_hint.clone(),
            chat_corner: realm.chat_corner,
            first: Vec::new(),
            groups,
        });
    }
    Ok(out)
}

/// The breadcrumb's and the Menu page's own rules (rung 1 of docs/design/navigation-redesign.md):
/// Home is a category; each separator has an id, one or two characters and words that are keys;
/// the default is one of them; each chapter after the categories has an id no category has and
/// words that are keys.
fn check_breadcrumb_and_chapters(file: &File) -> Result<(), String> {
    let (least, most) = (crate::gui::font_size::MIN_PERCENT, crate::gui::font_size::MAX_PERCENT);
    let offered = &file.sizes.offered;
    if offered.is_empty() || offered.len() > 6 || !offered.windows(2).all(|w| w[0] < w[1]) || offered.iter().any(|s| !(least..=most).contains(s)) {
        return Err(format!("sizes: one to six, the smallest first, each from {least} to {most}: {offered:?}"));
    }
    let b = &file.breadcrumb;
    if !file.categories.iter().any(|c| c.id == b.home) {
        return Err(format!("breadcrumb: its home `{}` is not a category", b.home));
    }
    let mut ids: HashSet<&str> = HashSet::new();
    for s in &b.separators {
        let who = format!("breadcrumb: the separator `{}`", s.id);
        if !is_id(&s.id) || !ids.insert(&s.id) {
            return Err(format!("{who}: an id is lower-case letters, digits and _, once in the list"));
        }
        let n = s.text.chars().count();
        if n == 0 || n > 2 || s.text.trim().is_empty() {
            return Err(format!("{who}: its text is one or two characters that show"));
        }
        for key in [&s.label, &s.hint] {
            if !humanity_core::i18n::has(key) {
                return Err(format!("{who}: `{key}` is not a key in data/i18n/en.json"));
            }
        }
    }
    if !b.separators.iter().any(|s| s.id == b.default_separator) {
        return Err(format!("breadcrumb: the default separator `{}` is not in its list", b.default_separator));
    }
    let mut chapters: HashSet<&str> = file.categories.iter().map(|c| c.id.as_str()).collect();
    for c in &file.menu.chapters_after {
        let who = format!("menu: the chapter `{}`", c.id);
        if !is_id(&c.id) || !chapters.insert(&c.id) {
            return Err(format!("{who}: an id is lower-case letters, digits and _, and no category's or other chapter's"));
        }
        for key in [&c.label, &c.hint] {
            if !humanity_core::i18n::has(key) {
                return Err(format!("{who}: `{key}` is not a key in data/i18n/en.json"));
            }
        }
        if let Some(r) = &c.realm {
            if !file.realms.list.iter().any(|x| &x.id == r) {
                return Err(format!("{who}: realm `{r}` is no realm"));
            }
        }
    }
    Ok(())
}

/// An id: lower-case letters, digits and `_`.
fn is_id(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The parts of a desktop page an entry may open: the world's picker and the Dev page's parts.
/// Every other page is opened whole.
fn page_has_part(page: &str, section: &str) -> bool {
    match page {
        "none" => section == PICKER,
        "dev" => crate::gui::pages::dev_tab::SECTIONS.iter().any(|(id, _)| *id == section),
        _ => false,
    }
}

/// The rules every entry, and the rows, keep.
fn check(file: &File) -> Result<(), String> {
    let places = file.places();
    let mut ids: HashSet<&str> = HashSet::new();
    // Each desktop place (a page, or a part of one) and each website address in one entry only.
    let mut desktop_places: HashSet<(&str, &str)> = HashSet::new();
    let mut web_places: HashSet<&str> = HashSet::new();
    for p in &places {
        let who = format!("the entry `{}`", p.id);
        if !is_id(p.id) {
            return Err(format!("{who}: an id is lower-case letters, digits and _"));
        }
        if !ids.insert(p.id) {
            return Err(format!("{who} is in the file twice"));
        }
        if p.label.is_some() != p.hint.is_some() {
            return Err(format!("{who}: an entry with words has a hint too, and one without has neither"));
        }
        for (what, key) in [("label", p.label), ("hint", p.hint)] {
            if let Some(key) = key {
                if !humanity_core::i18n::has(key) {
                    return Err(format!("{who}: its {what} `{key}` is not a key in data/i18n/en.json"));
                }
            }
        }
        // A row shows only pages that exist (rung 2): a page not built yet never stands in under
        // another page's name ("The nav button label is the page's name").
        if p.new {
            if let Some(page) = p.page {
                return Err(format!("{who} is a page not built yet (`new`), so it opens no desktop page: `{page}` is another page, which would show under its name"));
            }
        }
        match p.page {
            Some(page) => {
                if crate::gui::dispatch::page_from_id(page).is_none() {
                    return Err(format!("{who}: `{page}` is not a desktop page (src/gui/dispatch.rs page_id)"));
                }
                if let Some(s) = p.section {
                    if !page_has_part(page, s) {
                        return Err(format!("{who}: the desktop page `{page}` has no part `{s}` the menu can open"));
                    }
                }
                if !desktop_places.insert((page, p.section.unwrap_or(""))) {
                    let part = p.section.map(|s| format!(", part `{s}`,")).unwrap_or_default();
                    return Err(format!("{who}: the desktop page `{page}`{part} is another entry's already"));
                }
            }
            None if p.section.is_some() => return Err(format!("{who}: a section is a part of a page, and it has no page")),
            None => {}
        }
        if let Some(web) = p.web {
            if !web.starts_with('/') {
                return Err(format!("{who}: the website address `{web}` does not start with /"));
            }
            if !web_places.insert(web) {
                return Err(format!("{who}: the website address `{web}` is another entry's already"));
            }
        }
        if p.desktop_only && p.web_only {
            return Err(format!("{who} cannot be on the desktop only and on the website only"));
        }
        if p.desktop_only && p.web.is_some() {
            return Err(format!("{who} is on the desktop only, so it has no website address"));
        }
        if p.web_only && p.page.is_some() {
            return Err(format!("{who} is on the website only, so it has no desktop page"));
        }
        if p.page.is_none() && p.web.is_none() && !p.new {
            return Err(format!("{who} opens nothing on either app (a page not built yet says `new`)"));
        }
    }
    for o in &file.outside {
        if o.why.trim().is_empty() {
            return Err(format!("the entry `{}` is outside the rows and does not say why", o.id));
        }
    }
    for c in &file.categories {
        if colour_of(&c.colour).is_none() {
            return Err(format!("the category `{}`: `{}` is not a theme token the menu knows", c.id, c.colour));
        }
        // A primary button always opens a page: the row under it is that page's category.
        if c.page.is_none() || c.section.is_some() {
            return Err(format!("the category `{}` opens no whole desktop page: its primary button would open nothing", c.id));
        }
        if crate::gui::widgets::icons::named(&c.icon).is_none() {
            return Err(format!("the category `{}`: its icon `{}` has no desktop picture (src/gui/widgets/icons.rs `named`)", c.id, c.icon));
        }
    }
    let t = file.timings;
    for (what, ms, range) in [
        ("preview_rest_ms", t.preview_rest_ms, 50..=2000),
        ("preview_leave_ms", t.preview_leave_ms, 0..=5000),
    ] {
        if !range.contains(&ms) {
            return Err(format!("timings: `{what}` is {ms} ms, outside {} to {} ms", range.start(), range.end()));
        }
    }
    let by_id: BTreeMap<&str, &Place> = places.iter().map(|p| (p.id, p)).collect();
    let mut shown_web: HashSet<&str> = HashSet::new();
    for g in &file.today_row.web {
        if g.class.trim().is_empty() {
            return Err("today's website row has a group with no class".to_string());
        }
        for id in &g.items {
            let Some(p) = by_id.get(id.as_str()) else {
                return Err(format!("today's website row names `{id}`, which is no entry"));
            };
            if p.web.is_none() || p.label.is_none() {
                return Err(format!("today's website row names `{id}`, which has no website address or no words"));
            }
            if !shown_web.insert(id) {
                return Err(format!("today's website row shows `{id}` twice"));
            }
        }
    }
    for (id, key) in &file.today_row.web_active {
        if !shown_web.contains(id.as_str()) || key.trim().is_empty() {
            return Err(format!("today's website row: web_active names `{id}`, which is not in that row (or has no key)"));
        }
    }
    for (id, key) in &file.today_row.web_label {
        if !shown_web.contains(id.as_str()) || !humanity_core::i18n::has(key) {
            return Err(format!("today's website row: web_label names `{id}`, which is not in that row, or `{key}`, which is not a key in data/i18n/en.json"));
        }
    }
    Ok(())
}

/// The desktop's two rows with their ids turned into pages (the file is checked first).
fn desktop_rows(file: &File) -> Result<Vec<NavCategory>, String> {
    let button = |id: &str, label: &str, hint: &str, icon: &str, page: Option<&str>, section: Option<&str>| -> Result<Option<NavButton>, String> {
        let Some(page) = page else { return Ok(None) };
        let page = crate::gui::dispatch::page_from_id(page).ok_or_else(|| format!("`{id}`: `{page}` is not a desktop page"))?;
        Ok(Some(NavButton { id: id.to_string(), label: label.to_string(), hint: hint.to_string(), icon: icon.to_string(), page, section: section.map(str::to_string), parts: Vec::new() }))
    };
    let mut out = Vec::new();
    for c in &file.categories {
        let own = button(&c.id, &c.label, &c.hint, &c.icon, c.page.as_deref(), None)?.ok_or_else(|| format!("the category `{}` has no desktop page", c.id))?;
        let mut items = Vec::new();
        for i in &c.items {
            if let Some(b) = button(&i.id, &i.label, &i.hint, &i.icon, i.page.as_deref(), i.section.as_deref())? {
                items.push(b);
            }
        }
        out.push(NavCategory { id: c.id.clone(), colour: c.colour.clone(), button: own, items });
    }
    Ok(out)
}

/// The menu read, whole and as Developer mode off lists it, shared by every frame until [`reload`]
/// replaces both.
static MENU: RwLock<Option<[Arc<Menu>; 2]>> = RwLock::new(None);

/// A menu just read, with its shorter one beside it.
fn both(menu: Menu) -> [Arc<Menu>; 2] {
    let whole = Arc::new(menu);
    let short = Arc::new(developer::without(&whole));
    [whole, short]
}

// A test's own menu, on its own thread (realm_buttons.rs `play_holding`): a realm shaped as the
// test needs, whatever the shipped file holds today, without touching the process's menu the other
// tests read at the same time.
#[cfg(test)]
thread_local! {
    static MENU_HERE: std::cell::RefCell<Option<Arc<Menu>>> = const { std::cell::RefCell::new(None) };
}

/// Use `m` in place of the menu on this thread (None: the process's again).
#[cfg(test)]
pub(crate) fn set_menu_here(m: Option<Arc<Menu>>) {
    MENU_HERE.with(|c| *c.borrow_mut() = m);
}

/// The menu: read from the data folder the first time it is asked for, then the same until the
/// file is saved again ([`reload`]). With Developer mode off, without the developer's pages
/// ([`show_developer`]).
pub fn menu() -> Arc<Menu> {
    #[cfg(test)]
    if let Some(m) = MENU_HERE.with(|c| c.borrow().clone()) {
        return m;
    }
    let listed = |[whole, short]: &[Arc<Menu>; 2]| if developer::shown() { whole.clone() } else { short.clone() };
    if let Some(m) = MENU.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return listed(m);
    }
    let mut slot = MENU.write().unwrap_or_else(|e| e.into_inner());
    listed(slot.get_or_insert_with(|| both(load(&humanity_core::storage::data_dir()))))
}

/// The menu from the data folder `data_dir`: its copy when this version can read all of it,
/// otherwise the copy built into the exe (the log says why). Empty only when neither reads, which
/// the tests rule out for the exe's copy.
pub fn load(data_dir: &Path) -> Menu {
    humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, parse).unwrap_or_else(|e| {
        log::error!("{e}: the top menu has no buttons this run");
        Menu::default()
    })
}

/// Read the file again, after it was saved while the app runs (engine/hot_reload_gates.rs). A copy
/// this version cannot read is refused, loudly in the log, and the menu keeps what it had.
pub fn reload(data_dir: &Path) {
    let path = data_dir.join(FILE);
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| parse(&text)) {
        Ok(m) => {
            *MENU.write().unwrap_or_else(|e| e.into_inner()) = Some(both(m));
            log::info!("data/{FILE} was saved: the top menu was read again");
        }
        Err(e) => log::error!("data/{FILE} was saved but cannot be read ({e}): the top menu keeps what it had"),
    }
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod tests;
