//! DEVELOPER MODE'S SHORTER MENU (docs/design/navigation-redesign.md 13.31, 2026-12-25). Settings >
//! Basics > Developer mode says that turning it off shortens the menu. The two rows' Dev category once
//! kept that promise; the menus drawn since (the one row, the Menu page, the four corners, the title
//! screen) never asked, so the switch changed nothing there (BUG-764).
//!
//! Every reader takes its pages from [`super::menu`], so the switch is asked there and nowhere else:
//! with it off, `menu()` is the same menu without the entries the file marks `developer`. They are left
//! out of the lists, never taken away: a page opened by its address, by a link or as the page the app
//! starts on opens as before, and keeps its path, its corner and its tabs ([`Menu::whole`]).

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;

use super::{File, Menu};

// The app draws on one thread; a test's switch is its own.
thread_local! {
    static SHOWN: Cell<bool> = const { Cell::new(true) };
}

/// Whether the menus list the developer's pages: the theme file's `nav_dev_visible`, told once a frame
/// before anything is drawn (engine/frame_ui_run.rs).
pub fn show_developer(on: bool) {
    SHOWN.set(on);
}

pub(super) fn shown() -> bool {
    SHOWN.get()
}

/// The ids the file marks `developer`.
fn marked(file: &File) -> HashSet<&str> {
    let own = file.categories.iter().filter(|c| c.developer).map(|c| c.id.as_str());
    own.chain(file.categories.iter().flat_map(|c| &c.items).filter(|i| i.developer).map(|i| i.id.as_str())).collect()
}

/// The menu without the developer's pages: no button of theirs, no group and no category left empty. A
/// category whose own page is one of them shows the first of the pages it keeps in its place (Bugs in
/// Dev's: people report problems there).
pub(super) fn without(whole: &Arc<Menu>) -> Menu {
    let gone = marked(&whole.file);
    let mut m = (**whole).clone();
    m.desktop.retain_mut(|c| {
        c.items.retain(|b| !gone.contains(b.id.as_str()));
        if !gone.contains(c.button.id.as_str()) {
            return true;
        }
        if c.items.is_empty() {
            return false;
        }
        c.button = c.items.remove(0);
        true
    });
    for r in &mut m.realms {
        for g in &mut r.groups {
            g.items.retain_mut(|b| {
                b.parts.retain(|p| !gone.contains(p.id.as_str()));
                if b.parts.len() < 2 {
                    b.parts.clear();
                }
                !gone.contains(b.id.as_str())
            });
        }
        r.groups.retain(|g| !g.items.is_empty());
    }
    m.whole = Some(whole.clone());
    m
}

/// The mark's rules: the H's category and each corner's own page stay whatever the switch says, and a
/// page that stays is never folded into one that goes (it would be in no list).
pub(super) fn check(file: &File) -> Result<(), String> {
    let gone = marked(file);
    if gone.contains(file.breadcrumb.home.as_str()) {
        return Err(format!("breadcrumb: its home `{}` is a developer's page, which Developer mode off leaves out", file.breadcrumb.home));
    }
    let places = file.places();
    for r in &file.realms.list {
        if gone.contains(r.page.as_str()) {
            return Err(format!("realms: the realm `{}`: its page `{}` is a developer's, which Developer mode off leaves out", r.id, r.page));
        }
        for item in r.groups.iter().flat_map(|g| &g.items).filter(|i| gone.contains(i.id())) {
            if let Some(kept) = item.parts().iter().find(|id| !gone.contains(id.as_str()) && places.iter().any(|p| p.id == id.as_str() && p.page.is_some())) {
                return Err(format!("realms: `{kept}` is folded into `{}`, a developer's page, and is none itself: Developer mode off would lose it", item.id()));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::navigation::{menu, parse, NavButton, FILE};
    use crate::gui::GuiPage;

    /// The switch back on when a test ends, however it ends.
    struct Off;
    impl Off {
        fn now() -> Off {
            show_developer(false);
            Off
        }
    }
    impl Drop for Off {
        fn drop(&mut self) {
            show_developer(true);
        }
    }

    fn text() -> String {
        std::fs::read_to_string(std::path::Path::new("data").join(FILE)).expect("data/gui/navigation.json is there")
    }

    /// Every button of the two rows, and every button and folded page of the corners.
    fn buttons(m: &Menu) -> (Vec<&NavButton>, Vec<&NavButton>) {
        let rows = m.desktop.iter().flat_map(|c| std::iter::once(&c.button).chain(&c.items)).collect();
        let corners = m.realms.iter().flat_map(|r| &r.groups).flat_map(|g| &g.items).flat_map(|b| std::iter::once(b).chain(&b.parts)).collect();
        (rows, corners)
    }

    /// DEVELOPER MODE OFF SHORTENS THE MENU: no page of the Dev page and no Testing in the rows or the
    /// corners, Bugs and Cheats where people look for them, nothing else gone, and no group, category or
    /// corner left empty. On, it is the file's whole menu.
    ///
    /// Seen red 2026-12-25 with the switch not asked: "the rows list no developer's page", left
    /// `["dev", "testing", "performance", "planet_tuner", "claude", "journal", "ai"]`, right `[]`.
    #[test]
    fn developer_mode_off_leaves_out_the_developers_pages_and_nothing_else() {
        let whole = menu();
        let developers = |b: &NavButton| b.page == GuiPage::Dev || b.page == GuiPage::Testing;
        let (rows, corners) = buttons(&whole);
        assert!(rows.iter().any(|b| developers(b)) && corners.iter().any(|b| developers(b)), "on, they are listed");
        let _off = Off::now();
        let short = menu();
        for (what, on, off) in [("the rows", rows, buttons(&short).0), ("the corners", corners, buttons(&short).1)] {
            let ids = |l: &[&NavButton]| l.iter().filter(|b| !developers(b)).map(|b| b.id.clone()).collect::<Vec<_>>();
            assert_eq!(off.iter().filter(|b| developers(b)).map(|b| &b.id).collect::<Vec<_>>(), Vec::<&String>::new(), "{what} list no developer's page");
            assert_eq!(ids(&off), ids(&on), "{what} keep every other page");
            for page in [GuiPage::BugReport, GuiPage::Cheats] {
                assert!(off.iter().any(|b| b.page == page), "{what} keep {page:?}");
            }
        }
        assert!(short.realms.iter().all(|r| !r.groups.is_empty() && r.groups.iter().all(|g| !g.items.is_empty())), "no empty group");
        let bugs = short.desktop.iter().find(|c| c.id == "dev").expect("the category that holds Bugs");
        assert_eq!((bugs.button.page, bugs.items.len()), (GuiPage::BugReport, 0), "Bugs in Dev's place");
    }

    /// A DEVELOPER'S PAGE OPENS ALL THE SAME: opened by its address with the switch off, it has its
    /// corner, its tabs and its path.
    ///
    /// Seen red 2026-12-25 with `whole` answering the short menu: "the Dev page is in a corner" (it was in none).
    #[test]
    fn a_developers_page_keeps_its_corner_its_tabs_and_its_path() {
        let ask = |m: &Menu| {
            let (corner, b) = m.realm_button(GuiPage::Dev, "claude").expect("the Dev page is in a corner");
            let path = crate::gui::pages::menu::crumbs::crumbs(m, GuiPage::Dev, "claude");
            (corner, b.parts.len(), path.iter().map(|c| c.button.id.clone()).collect::<Vec<_>>())
        };
        let on = ask(&menu());
        assert!(on.1 > 1 && on.2.contains(&"claude".to_string()), "{on:?}");
        let _off = Off::now();
        assert_eq!(ask(&menu()), on);
    }

    /// A file that would lose a page or a corner's own with the switch off is refused, by name.
    ///
    /// Seen red 2026-12-25 with the rules not asked: "Testing would be in no list: Menu { ... }", the file taken.
    #[test]
    fn a_mark_that_would_lose_a_page_is_refused() {
        let testing = "\"id\": \"testing\", \"developer\": true,";
        let settings = "\"id\": \"settings\", \"label\": \"nav.settings\""; // the page, not its group in the corner
        assert!(text().contains(testing) && text().contains(settings), "the entries this test changes are written so");
        let lost = parse(&text().replace(testing, "\"id\": \"testing\",")).expect_err("Testing would be in no list");
        assert!(lost.contains("`testing` is folded into `dev`"), "{lost}");
        let bare = parse(&text().replace(settings, "\"id\": \"settings\", \"developer\": true, \"label\": \"nav.settings\"")).expect_err("System's corner would open nothing");
        assert!(bare.contains("`system`") && bare.contains("`settings`"), "{bare}");
    }
}
