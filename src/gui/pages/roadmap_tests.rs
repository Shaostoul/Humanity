// Child of pages/roadmap.rs (#[path]): the Roadmap drawn and clicked headlessly, from the
// data/roadmap.json that ships. No network: the newest three cards are put in place as an answer
// would put them, `started` set so nothing is asked.

use super::*;
use crate::gui::pages::test_clicks::Kit;

/// A state whose three update cards already arrived from the loopback server it names.
fn ready() -> GuiState {
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into();
    let card = |v: &str| update_card::Update { version: v.into(), title: format!("release {v}"), url: crate::relay::front_door::release_page(v), at: 1_797_292_800_000, signed: false };
    state.governance.roadmap.updates = DevlogState {
        cards: vec![card("0.3.0"), card("0.2.0"), card("0.1.0")],
        started: true,
        server: "http://127.0.0.1:9".into(),
        drawn_at: f64::MIN_POSITIVE,
        ..Default::default()
    };
    state
}

/// data/roadmap.json reads, and every status in it is one the filter offers. Seen red 2026-12-17
/// with "future" left out of STATUSES: `"future" is a status the filter knows`.
#[test]
fn the_shipped_roadmap_reads() {
    let map = roadmap().expect("data/roadmap.json reads");
    assert!(!map.themes.is_empty() && !map.now.is_empty(), "themes and the Right now queue");
    assert!(map.summary.total >= map.summary.done && map.summary.total > 0);
    for item in map.now.iter().chain(map.themes.iter().flat_map(|t| t.items.iter())) {
        assert!(STATUSES.contains(&item.status.as_str()), "{:?} is a status the filter knows (roadmap-to-json.js writes only these)", item.status);
    }
}

/// Seen red 2026-12-17 with Done letting every item through: `!passes("done", &item("next"))`
/// failed.
#[test]
fn the_filter_passes_only_its_status() {
    let item = |s: &str| Item { status: s.into(), ..Default::default() };
    assert!(passes("all", &item("future")));
    assert!(passes("done", &item("done")));
    assert!(!passes("done", &item("next")));
}

/// The page shows the file's themes, the Right now queue and Recently shipped; a filter hides the
/// items of other statuses and Recently shipped (under any but All and Done); a theme's header folds
/// it; Every update opens the Devlog. Seen red 2026-12-17 against the first draft, whose theme header
/// gave the row's own response a click under its selectable title: "the header folds its theme"
/// failed (the press selected the title's text instead).
#[test]
fn the_roadmap_shows_and_every_control_does_what_it_says() {
    let mut kit = Kit::new(draw);
    // Tall enough for every theme open and Recently shipped (about 200 lines in all): a line past
    // the window's foot is clipped away and could not be found.
    kit.size = egui::vec2(1400.0, 40_000.0);
    let mut state = ready();
    let map = roadmap().expect("data/roadmap.json reads");
    let first = &map.themes[0];
    assert!(kit.drawn(&mut state, t("roadmap.title")));
    assert!(kit.drawn(&mut state, &first.title), "the first theme");
    assert!(kit.drawn(&mut state, t("roadmap.now_title")), "Right now");
    assert!(kit.drawn(&mut state, t("roadmap.recent_title")), "Recently shipped under All");
    assert!(kit.drawn(&mut state, "v0.3.0"), "the newest update card");

    // Words that appear once in the whole file, so finding them on screen means this line.
    let all: Vec<&str> = map.now.iter().chain(map.recent.iter()).chain(map.themes.iter().flat_map(|t| t.items.iter())).map(|i| i.text.as_str()).collect();
    let once = |text: &str| all.iter().filter(|x| **x == text).count() == 1;
    let done = map.themes.iter().flat_map(|t| t.items.iter()).find(|i| i.status == "done" && once(&i.text)).expect("a done item").text.clone();
    assert!(kit.drawn(&mut state, &done));
    kit.click(&mut state, &status_word("next"));
    assert_eq!(state.governance.roadmap.filter, "next");
    assert!(!kit.drawn(&mut state, &done), "Next hides the done items");
    assert!(!kit.drawn(&mut state, t("roadmap.recent_title")), "and Recently shipped");
    kit.click(&mut state, t("roadmap.filter_all"));
    assert!(kit.drawn(&mut state, &done), "All shows them again");

    // Fold the first theme: its items go, its title stays.
    let item = first.items.iter().find(|i| once(&i.text)).expect("an item of the first theme").text.clone();
    assert!(kit.drawn(&mut state, &item));
    kit.click(&mut state, &first.title);
    assert!(state.governance.roadmap.folded.contains(&0), "the header folds its theme");
    assert!(kit.drawn(&mut state, &first.title) && !kit.drawn(&mut state, &item), "folded: the title, not the items");
    kit.click(&mut state, &first.title);
    assert!(kit.drawn(&mut state, &item), "and opens it again");

    kit.click(&mut state, t("roadmap.every_update"));
    assert_eq!(state.shell.active_page, crate::gui::GuiPage::Devlog, "Every update opens the Devlog");
}
