//! The breadcrumb's path (docs/design/navigation-redesign.md section 2, rung 1, 2026-11-30): the H
//! (Home), the parent page and the page on screen, worked out from `data/gui/navigation.json` and
//! nothing else. A page's parent is the category it sits under in that file, so there is no second
//! table saying where a page belongs: moving a page in the file moves its breadcrumb.
//!
//! - Home (the category the file's `breadcrumb.home` names, the Humanity page) shows the H alone.
//! - A category's own page: H, then the page.
//! - A page in a category's row: H, the category, the page; under Home's own category the parent
//!   IS Home, so H and the page.
//! - A page outside the rows with words of its own (Relay Control, the Menu page): H, then the page.
//!
//! A pure function of the menu and the page, so its rules are tested on their own (menu_tests.rs:
//! every page's path starts at Home, ends at the page, and never names a page twice).

use crate::gui::navigation::{Menu, NavButton};
use crate::gui::GuiPage;

/// What a level of the path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The H: a button to Home, or the page on screen when that is Home.
    Home,
    /// The category the page sits under: a button to its page.
    Parent,
    /// The page on screen: not a button, named as the current page for screen readers.
    Current,
}

/// One level of the path: its role and the page it names (with its words, hint and icon).
#[derive(Debug, Clone, PartialEq)]
pub struct Crumb {
    pub role: Role,
    pub button: NavButton,
}

/// The path to `page` (with the Dev page's open part `dev_section`), Home first. Empty only for a
/// menu that could not be read at all (no categories).
pub fn crumbs(menu: &Menu, page: GuiPage, dev_section: &str) -> Vec<Crumb> {
    // A page the menus leave out (Developer mode off) has its path all the same.
    let menu = menu.whole();
    let home_id = &menu.file.breadcrumb.home;
    let Some((hi, home)) = menu.desktop.iter().enumerate().find(|(_, c)| &c.id == home_id).or_else(|| menu.desktop.iter().enumerate().next()) else {
        return Vec::new();
    };
    let crumb = |role, b: &NavButton| Crumb { role, button: b.clone() };
    let mut out = vec![crumb(Role::Home, &home.button)];
    match menu.place_of(page, dev_section) {
        Some((ci, None)) if ci == hi => {}
        Some((ci, None)) => out.push(crumb(Role::Current, &menu.desktop[ci].button)),
        Some((ci, Some(ii))) => {
            let cat = &menu.desktop[ci];
            if ci != hi {
                out.push(crumb(Role::Parent, &cat.button));
            }
            out.push(crumb(Role::Current, &cat.items[ii]));
        }
        None => {
            if let Some(b) = menu.outside.iter().find(|b| b.page == page) {
                out.push(crumb(Role::Current, b));
            }
        }
    }
    out
}

/// The whole path in words, levels joined by `sep` with a space either side ("Humanity · Apps ·
/// Notes"): the Menu page's header says it, and the current level's screen-reader name carries it.
pub fn path_words(path: &[Crumb], sep: &str) -> String {
    path.iter().map(|c| humanity_core::i18n::t_dyn(&c.button.label)).collect::<Vec<_>>().join(&format!(" {sep} "))
}
