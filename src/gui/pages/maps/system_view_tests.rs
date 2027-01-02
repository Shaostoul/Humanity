//! What stands over the Solar System view (docs/design/page-walk-2027-01.md).

use crate::gui::pages::maps::home_needle::tests::Page;
use crate::gui::pages::maps::overlays;
use humanity_core::i18n::t;

/// Where `word` stands, once the page has settled.
fn at(page: &mut Page, word: &str) -> Option<egui::Rect> {
    page.frame(Vec::new());
    page.frame(Vec::new()).into_iter().find(|(w, _)| w == word).map(|(_, r)| r)
}

/// THE MAP OPENS QUIET (2027-01-01: sixteen buttons, a list of sky events and an empty column stood over it, and a newcomer did not
/// know what to press): the date with one button, no list, no column. Each comes when it is asked for, and goes again.
#[test]
fn the_map_opens_quiet_and_gives_each_part_when_asked() {
    let mut page = Page::new();
    let (change, reverse, coming, back) = (t("maps.time.change"), t("maps.time.reverse"), t("maps.sky.upcoming"), t("maps.time.live"));
    for word in [reverse, coming, back, t("maps.detail.select"), t("maps.detail.physical")] {
        assert_eq!(at(&mut page, word), None, "{word:?} stands there unasked");
    }
    let button = at(&mut page, change).expect("the button for the time").center();
    page.press(button);
    assert!(at(&mut page, reverse).is_some() && at(&mut page, back).is_some(), "one press brings the time's buttons");
    let button = at(&mut page, change).expect("it stays").center();
    page.press(button);
    assert_eq!(at(&mut page, reverse), None, "another puts them away");
    page.state.tools.maps.live = false;
    assert!(at(&mut page, back).is_some(), "off the game's clock, the way back stands there without a press");
    let sky = overlays::layers().iter().find(|l| l.id == "sky_events").expect("the sky events' switch");
    let button = at(&mut page, &sky.label).expect("its button").center();
    page.press(button);
    assert!(at(&mut page, coming).is_some(), "what comes in the sky");
    page.state.tools.maps.selected_body = Some("mars".into());
    assert!(at(&mut page, t("maps.detail.physical")).is_some(), "the details of what is chosen");
}
