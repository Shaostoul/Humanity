// Child of pages/humanity.rs (#[path]): the Humanity page's cards read from the shipped
// data/humanity/cards.json, drawn and clicked headlessly.

use super::*;
use crate::gui::pages::test_clicks::Kit;

/// Every card's words are keys of en.json and it opens something real: a page of the app, or a
/// Library page that ships; its website address is a page the website has. And every page of the
/// Humanity row (data/gui/navigation.json) has its card, so a page added to the row is not missed.
///
/// Seen red 2026-12-17 with the Rules card taken out of data/humanity/cards.json: "the row's
/// "rules" has no card on the Humanity page".
#[test]
fn every_card_is_real_and_every_page_of_the_row_has_one() {
    let cards = cards();
    assert!(!cards.cards.is_empty(), "data/humanity/cards.json reads");
    let library = crate::gui::load_library(std::path::Path::new("data")).sections;
    for c in &cards.cards {
        for k in [&c.name, &c.desc, &c.hint] {
            assert_ne!(t_dyn(k), k.as_str(), "{}: {k} is not a key of data/i18n/en.json", c.id);
        }
        match opens(c) {
            Some(Opens::Page(_)) => {}
            Some(Opens::Library(slug)) => assert!(
                library.iter().flat_map(|s| s.categories.iter()).flat_map(|c| c.entries.iter()).any(|e| e.slug == slug),
                "{}: the Library ships no {slug:?}",
                c.id
            ),
            None => panic!("{} opens nothing", c.id),
        }
        let file = format!("web/pages/{}.html", c.web.trim_start_matches('/'));
        assert!(std::path::Path::new(&file).exists(), "{}: the website has no {}", c.id, c.web);
    }
    let nav: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("data/gui/navigation.json").expect("navigation.json")).expect("JSON");
    let row = nav["categories"].as_array().expect("categories").iter().find(|c| c["id"] == "humanity").expect("the Humanity row");
    for item in row["items"].as_array().expect("items") {
        let Some(page) = item["page"].as_str() else { continue };
        assert!(cards.cards.iter().any(|c| c.page.as_deref() == Some(page)), "the row's {page:?} has no card on the Humanity page");
    }
}

/// The page shows every card, and a press on a card opens its page (the Accord's, the Library).
///
/// Seen red 2026-12-17 with each card's press made before its words, whose selectable text then
/// took the press: "mission's card opens its page", left: Title (nothing opened).
#[test]
fn the_cards_show_and_each_opens_its_page() {
    let kit = Kit::new(draw);
    let mut state = GuiState::default();
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    assert!(kit.drawn(&mut state, t("humanity.title")) && kit.drawn(&mut state, t("humanity.mission")), "the header");
    for c in cards().cards.iter() {
        assert!(kit.drawn(&mut state, t_dyn(&c.desc)), "{}'s card", c.id);
        kit.click(&mut state, t_dyn(&c.name));
        match opens(c).expect("opens") {
            Opens::Page(p) => assert_eq!(state.shell.active_page, p, "{}'s card opens its page", c.id),
            Opens::Library(slug) => {
                assert_eq!(state.shell.active_page, GuiPage::Library, "{}'s card opens the Library", c.id);
                assert_eq!(crate::gui::pages::library::shown_doc(&state), Some(slug), "on its page");
            }
        }
    }
}
