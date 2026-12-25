//! HumanityOS's own tools, the Apps page's green part (2026-10-19; the operator: "Green could be
//! humanityOS tools"): the app's own pages a person uses (Maps, Tasks, Crafting, the Library...),
//! each a tile that opens its page here.
//!
//! The list is DATA, data/gui/humanityos_tools.json (Infinite-of-X: a new tool is a new entry
//! there, never code): each entry's name, its page (the id gui/dispatch.rs gives it) and one plain
//! line. THE GAME ITSELF is one of them and stands first (2026-12-24; the operator: "Let's add Project
//! Universe as the game into the HOS apps section. At the top of the list so it's always easy to
//! find."): its page is the 3D world, so its button is Play (apps/own_game.rs draws its details).
//! Dev-only pages (Testing, Dev, the planet tuner) are left out of it. Loaded once at
//! startup (lib.rs); an entry whose page id is not a page shows no Open, and the test below keeps
//! the shipped file free of such entries.

use serde::Deserialize;

use crate::gui::widgets::icons;
use crate::gui::GuiPage;

/// The data file, under the data folder.
pub const FILE: [&str; 2] = ["gui", "humanityos_tools.json"];

/// One of HumanityOS's own tools.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OwnTool {
    pub name: String,
    /// Its page's id (gui/dispatch.rs `page_id`: "maps", "tasks"...).
    pub page: String,
    /// One plain line about it.
    pub line: String,
    /// Stands above the others, whatever the order.
    #[serde(default)]
    pub first: bool,
    /// A file of data/gui/icons/ (its name alone), in place of its page's icon.
    #[serde(default)]
    pub icon: Option<String>,
    /// A file of data/gui/pictures/, shown large in its details and as its tile.
    #[serde(default)]
    pub picture: Option<String>,
    /// The pages that get a button of their own in its details, by id.
    #[serde(default)]
    pub pages: Vec<String>,
}

impl OwnTool {
    /// The page it opens, when its id is one.
    pub fn gui_page(&self) -> Option<GuiPage> {
        crate::gui::dispatch::page_from_id(&self.page)
    }

    /// Whether it is the game: what it opens is the 3D world, not a page.
    pub fn is_the_game(&self) -> bool {
        self.gui_page() == Some(GuiPage::None)
    }

    /// Its icon: its own, else its page's in the menu.
    pub fn mark(&self) -> Option<icons::Icon> {
        self.icon.as_deref().and_then(icons::named).or_else(|| self.gui_page().and_then(icons::nav_icon))
    }

    /// Where its picture is; none for a name that would leave the pictures' folder.
    pub fn picture_path(&self) -> Option<std::path::PathBuf> {
        let name = self.picture.as_deref().filter(|n| !n.is_empty() && !n.contains(['/', '\\', ':']) && *n != "..")?;
        Some(humanity_core::storage::data_dir().join("gui").join("pictures").join(name))
    }
}

#[derive(Deserialize)]
struct ToolsFile {
    tools: Vec<OwnTool>,
}

/// The tools in a file's text, in its order.
pub fn parse(text: &str) -> Result<Vec<OwnTool>, String> {
    serde_json::from_str::<ToolsFile>(text).map(|f| f.tools).map_err(|e| e.to_string())
}

/// The tools from the data folder `data_dir`; none (and a line in the log) when the file is not
/// there or does not read, so a missing file never stops the app.
pub fn load(data_dir: &std::path::Path) -> Vec<OwnTool> {
    let path = FILE.iter().fold(data_dir.to_path_buf(), |p, part| p.join(part));
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse(&humanity_core::data_words::text("gui/humanityos_tools.json", t))) {
        Ok(tools) => tools,
        Err(e) => {
            eprintln!("[apps] HumanityOS's own tools were not read from {}: {e}", path.display());
            Vec::new()
        }
    }
}

/// The shipped list (tests and snapshots).
#[cfg(test)]
pub(crate) fn shipped() -> Vec<OwnTool> {
    load(std::path::Path::new("data"))
}

/// The order they are shown in: those whose name or line holds every word of `search` (letters'
/// case ignored), by name, after the ones that stand first.
pub fn order_of(tools: &[OwnTool], search: &str) -> Vec<usize> {
    let words: Vec<String> = search.split_whitespace().map(str::to_lowercase).collect();
    let mut out: Vec<usize> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            let text = format!("{}\n{}", t.name, t.line).to_lowercase();
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .map(|(i, _)| i)
        .collect();
    out.sort_by_cached_key(|&i| (!tools[i].first, tools[i].name.to_lowercase(), i));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE SHIPPED LIST OPENS REAL PAGES, NONE OF THEM DEV-ONLY: every entry of
    /// data/gui/humanityos_tools.json names a page the app draws (not the Apps page itself, not
    /// Testing or the Dev tab's developer tools), has a name and a line, and is listed once; the ones
    /// the operator named are there. One of them is the game: the 3D world, first of all, with an icon
    /// and a picture that are there and pages that open.
    ///
    /// Seen red 2026-10-19 with "maps" written "map" in the file: "Maps opens a page" failed (no
    /// page has the id "map").
    #[test]
    fn the_shipped_list_opens_real_pages() {
        let tools = shipped();
        assert!(tools.len() >= 10, "the list is there: {}", tools.len());
        let mut seen = std::collections::HashSet::new();
        for t in &tools {
            let page = t.gui_page();
            assert!(page.is_some(), "{} opens a page (its id {:?})", t.name, t.page);
            let page = page.unwrap();
            assert!(t.is_the_game() || !crate::gui::dispatch::ENGINE_BOUND_PAGES.contains(&page), "{} is a page", t.name);
            assert!(![GuiPage::Apps, GuiPage::Testing, GuiPage::Dev, GuiPage::Settings].contains(&page), "{} is not this page or a dev or settings page", t.name);
            assert!(!t.name.trim().is_empty() && !t.line.trim().is_empty(), "{} has a name and a line", t.page);
            assert!(seen.insert(t.page.clone()), "{} is listed once", t.page);
        }
        for name in ["Maps", "Tasks", "Library", "Studio", "Watch", "Files", "Avatar"] {
            assert!(tools.iter().any(|t| t.name == name), "{name} is listed");
        }
        let game: Vec<&OwnTool> = tools.iter().filter(|t| t.is_the_game()).collect();
        assert_eq!(game.len(), 1, "one of them is the game");
        assert_eq!((game[0].name.as_str(), game[0].first), (humanity_core::i18n::t("base.game_title"), true));
        assert!(game[0].icon.as_deref().and_then(icons::named).is_some(), "its icon is a file of data/gui/icons/");
        assert!(game[0].picture_path().is_some_and(|p| p.is_file()), "its picture is there: {:?}", game[0].picture_path());
        assert!(game[0].pages.len() >= 3 && game[0].pages.iter().all(|p| crate::gui::dispatch::page_from_id(p).is_some()), "{:?}", game[0].pages);
        for id in &game[0].pages {
            assert!(humanity_core::i18n::has(&format!("nav.{id}")) && humanity_core::i18n::has(&format!("nav.{id}_hint")), "{id}: its button has its words and its hint");
        }
    }

    /// THE SEARCH AND THE ORDER: the game, then the others by name, and only those whose name or line
    /// holds every word typed.
    ///
    /// Seen red 2026-10-19 with the line left out of the search (`t.name` alone): "by its line"
    /// got []; and 2026-12-25 with `first` left out of the order: "the game is on top", left "Avatar".
    #[test]
    fn the_search_and_the_order() {
        let tools = shipped();
        let names = |s: &str| order_of(&tools, s).into_iter().map(|i| tools[i].name.clone()).collect::<Vec<_>>();
        let all = names("");
        assert_eq!(all[0], "Project Universe", "the game is on top");
        assert!(all[1..].windows(2).all(|w| w[0].to_lowercase() <= w[1].to_lowercase()), "the others by name: {all:?}");
        assert_eq!(names("universe"), vec!["Project Universe"]);
        assert_eq!(names("THIS COMPUTER"), vec!["Studio"], "by its line");
        assert_eq!(names("maps"), vec!["Maps"]);
    }

    /// A PICTURE'S NAME STAYS IN ITS FOLDER, whatever a mod writes there. Seen red 2026-12-25 with only
    /// ".." refused: "../a.jpg" gave data/gui/pictures/../a.jpg.
    #[test]
    fn a_pictures_name_stays_in_its_folder() {
        let of = |name: &str| OwnTool { name: String::new(), page: String::new(), line: String::new(), first: false, icon: None, picture: Some(name.into()), pages: Vec::new() }.picture_path();
        assert!(of("ship.jpg").is_some_and(|p| p.ends_with("gui/pictures/ship.jpg")));
        for bad in ["", "..", "../a.jpg", "a/b.jpg", "a\\b.jpg", "C:a.jpg"] {
            assert_eq!(of(bad), None, "{bad:?}");
        }
    }

    /// The names in the first "Dev-only pages (...)" of `text`, "the" taken off each.
    fn left_out_in(text: &str) -> Vec<String> {
        let start = text.find("Dev-only pages (").expect("it says which pages are left out") + "Dev-only pages (".len();
        let end = start + text[start..].find(')').unwrap();
        text[start..end].split(&[','][..]).flat_map(|s| s.split(" and ")).map(|s| s.trim().trim_start_matches("the ").to_string()).filter(|s| !s.is_empty()).collect()
    }

    /// WHAT THE LIST SAYS IT LEAVES OUT, IT LEAVES OUT (2026-10-20). The data file's `_comment` and
    /// this module's own words name the dev-only pages that are not listed; a page they name may
    /// not be in the list. Both still named Files after Files was added to it (the review of
    /// 2026-10-20 found them).
    ///
    /// Seen red 2026-10-20 against both as they were: "data/gui/humanityos_tools.json's _comment
    /// says Files is left out, and it is listed".
    #[test]
    fn what_the_list_says_it_leaves_out_it_leaves_out() {
        let tools = shipped();
        let listed = |name: &str| tools.iter().any(|t| t.name.eq_ignore_ascii_case(name) || t.page.eq_ignore_ascii_case(name));
        let text = std::fs::read_to_string(std::path::Path::new("data").join(FILE[0]).join(FILE[1])).unwrap();
        let comment = serde_json::from_str::<serde_json::Value>(&text).unwrap()["_comment"].as_str().unwrap_or("").to_string();
        for (whose, words) in [("data/gui/humanityos_tools.json's _comment", comment.as_str()), ("src/gui/pages/apps/own_tools.rs's own words", include_str!("own_tools.rs"))] {
            let left_out = left_out_in(words);
            assert!(!left_out.is_empty(), "{whose} names the pages it leaves out");
            for name in &left_out {
                assert!(!listed(name), "{whose} says {name} is left out, and it is listed");
            }
        }
    }
}
