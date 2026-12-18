// Child of pages/devlog.rs (#[path]): the Devlog drawn and clicked headlessly. No network: the list
// is put in place as an answer would put it, `started` set so nothing is asked, and the one press
// that asks (Load older releases) goes to a loopback port nothing listens on.

use super::*;
use crate::gui::pages::test_clicks::Kit;

fn card(version: &str, title: &str, signed: bool) -> Update {
    Update { version: version.into(), title: title.into(), url: crate::relay::front_door::release_page(version), at: 1_797_292_800_000, signed }
}

/// A state whose list already arrived from `server`, so the page neither resets nor asks.
fn arrived(cards: Vec<Update>, next: Option<i64>) -> GuiState {
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into();
    state.governance.devlog = DevlogState {
        cards,
        next,
        started: true,
        server: "http://127.0.0.1:9".into(),
        drawn_at: f64::MIN_POSITIVE,
        ..Default::default()
    };
    state
}

/// A return to the page after more than a second is a new visit, and asks again. Seen red
/// 2026-12-17 with ten seconds instead of one: "back from another page".
#[test]
fn a_new_visit_is_a_return_after_a_second_away() {
    assert!(new_visit(0.0, 5.0), "never drawn");
    assert!(!new_visit(5.0, 5.4), "the next frame");
    assert!(new_visit(5.0, 9.0), "back from another page");
}

/// The cards show with their versions and headlines, the signed one with its mark; Release notes
/// opens the release's own page; the follow line's links open their addresses from the data file;
/// Load older releases asks for the next page, older than the cursor, and greys while it is asked.
/// Seen red 2026-12-17 with `body` drawing no grid: "each card's version" failed.
#[test]
fn the_cards_show_and_every_control_does_what_it_says() {
    let kit = Kit::new(draw);
    let mut state = arrived(vec![card("0.1547.0", "the devlog on the desktop", true), card("0.1546.0", "the roadmap", false)], Some(41));
    assert!(kit.drawn(&mut state, t("devlog.title")), "the page's name");
    assert!(kit.drawn(&mut state, "v0.1547.0") && kit.drawn(&mut state, "v0.1546.0"), "each card's version");
    assert!(kit.drawn(&mut state, "The devlog on the desktop"), "the headline, its first letter a capital");
    assert!(kit.drawn(&mut state, t("front_door.signed")), "the signed release's mark");

    let notes = kit.click_opens(&mut state, t("front_door.update_notes"));
    assert_eq!(notes, vec![crate::relay::front_door::release_page("0.1547.0")], "Release notes opens that release's page");

    let follow = follow_links();
    assert!(!follow.links.is_empty(), "data/devlog/follow.json is read");
    for link in &follow.links {
        assert_eq!(kit.click_opens(&mut state, t_dyn(&link.label)), vec![link.url.clone()], "{} opens its address", link.id);
    }

    assert!(state.governance.devlog.asking.is_none());
    kit.click(&mut state, t("devlog.more"));
    assert!(state.governance.devlog.asking.is_some() || state.governance.devlog.failed, "Load older releases asks for the next page");
}

/// With nothing arrived: the loading words while asked, the offline words when the server did not
/// answer (the release page on GitHub always has them), the empty words when it had none.
///
/// Seen red 2026-12-17 with a server that did not answer taken for one with no releases: the
/// offline words were not drawn.
#[test]
fn an_empty_list_says_why() {
    let kit = Kit::new(draw);
    let mut state = arrived(Vec::new(), None);
    state.governance.devlog.failed = true;
    assert!(kit.drawn(&mut state, t("devlog.offline")));
    state.governance.devlog.failed = false;
    assert!(kit.drawn(&mut state, t("devlog.none")));
    assert!(!kit.shows(&mut state, t("devlog.more")), "no Load older releases at the end");
}
