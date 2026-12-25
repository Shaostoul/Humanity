// Child of pages/mission.rs (#[path]): the Mission page drawn and clicked headlessly, with the
// server's numbers given rather than asked for. No network: the server address is a closed port on
// this computer, so Refresh's new question fails at once and nothing leaves the machine.

use super::*;
use crate::gui::pages::test_clicks::Kit;

/// Numbers as a server answers them (GET /api/civilization), every one different.
fn answer() -> GuiCivStats {
    GuiCivStats::from_relay_json(&serde_json::json!({
        "population": {"total_members": 1234, "online_now": 17, "new_this_week": 3},
        "infrastructure": {"channels": 12, "voice_channels": 2, "projects": 7, "total_messages": 98765, "messages_today": 41},
        "economy": {"active_listings": 5, "total_reviews": 4},
        "resources": {"total_tasks": 20, "tasks_completed": 15, "tasks_in_progress": 3, "tasks_open": 2},
        "social": {"total_dms": 6},
        "activity": {"most_active_channel": "welcome", "peak_online": 31}
    }))
}

/// A page with the numbers already in, and a server that cannot be reached from here.
fn ready() -> GuiState {
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into();
    state.governance.civ_stats = Some(answer());
    state.governance.civ_stats_loaded = true;
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    state
}

/// The tiles say what the answer says, in the website's order; the activity lines too.
///
/// Seen red 2026-12-17 with `activity` writing "#general" when the server named no channel: "no
/// busiest channel: a dash, never a made-up name", left: "#general".
#[test]
fn the_numbers_are_the_answers() {
    let s = answer();
    let tiles = tiles(&s);
    let shown: Vec<(&str, &str, &str)> = tiles.iter().map(|(l, v, tr, _)| (*l, v.as_str(), tr.as_str())).collect();
    assert_eq!(shown[0], (t("civilization.members"), "1234", tf("civilization.new_this_week", &[("n", &3)]).as_str()));
    assert_eq!(shown[2], (t("civilization.messages"), "98765", tf("civilization.new_today", &[("n", &41)]).as_str()));
    assert_eq!(shown[3].1, tf("civilization.channels_value", &[("n", &12), ("voice", &2)]));
    assert_eq!(shown[6].1, tf("civilization.tasks_done_value", &[("done", &15), ("total", &20)]));
    assert!((tiles[6].3 - 0.75).abs() < 1e-6, "tasks done fills three quarters of its bar");
    assert_eq!(tiles.len(), 7, "seven tiles (Follows went: the server keeps no follow graph; Trades completed went with the game's money)");
    let act = activity(&s);
    assert_eq!(act[0], (t("civilization.most_active_channel"), "#welcome".to_string()));
    assert_eq!(act[1].1, "31");
    let none = activity(&GuiCivStats::default());
    assert_eq!(none[0].1, "-", "no busiest channel: a dash, never a made-up name");
}

/// The page shows its words and the server's numbers; each control does what it says: the essay
/// and the Accord open in the Library, Start here's buttons open their pages, Refresh asks again.
///
/// Seen red 2026-12-17 with the essay link pressing the Accord: "on Humanity's Mission", left:
/// Some("humanity-accord").
#[test]
fn the_mission_shows_and_every_control_does_what_it_says() {
    let mut kit = Kit::new(draw);
    kit.size = egui::vec2(1400.0, 9000.0);
    let mut state = ready();
    assert!(kit.drawn(&mut state, t("mission.title")) && kit.drawn(&mut state, t("humanity.mission")), "the hero");
    // The reason in one line, and the maker's promise, all of it and signed (operator 2026-12-23).
    for key in ["mission.why_exists_lead", "mission.promise", "mission.promise_1", "mission.promise_2", "mission.promise_3", "mission.promise_signed"] {
        assert!(kit.drawn(&mut state, t(key)), "his own words show {key}");
    }
    assert!(kit.drawn(&mut state, t("mission.where_we_stand")), "Where we stand");
    assert!(kit.drawn(&mut state, "1234") && kit.drawn(&mut state, "98765"), "the server's numbers");
    assert!(kit.drawn(&mut state, "#welcome"), "the busiest channel");

    kit.click(&mut state, t("mission.essay"));
    assert_eq!(state.shell.active_page, GuiPage::Library, "the essay link opens the Library");
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some(ESSAY), "on Humanity's Mission");

    kit.click(&mut state, t("mission.see_laws"));
    assert_eq!(state.shell.active_page, GuiPage::Laws, "See the laws opens Laws");
    kit.click(&mut state, t("mission.get_oriented"));
    assert_eq!((state.shell.active_page, state.shell.avatar_focus), (GuiPage::Avatar, Some("quests")), "Get oriented opens Avatar at its Quests");

    // The Accord's button is inside the What it protects fold, closed until opened.
    assert!(!kit.drawn(&mut state, t("mission.read_accord")), "the fold starts closed");
    kit.click(&mut state, t("mission.protects"));
    kit.click(&mut state, t("mission.read_accord"));
    assert_eq!(state.shell.active_page, GuiPage::Library, "the Accord opens in the Library");
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some(ACCORD), "on the Humanity Accord");

    assert!(state.governance.civ_stats_rx.is_none());
    kit.click(&mut state, t("common.refresh"));
    assert!(state.governance.civ_stats_rx.is_some(), "Refresh asks the server again");
}

/// Before an answer the page says it is asking; with no answer, that the server was not reached.
///
/// Seen red 2026-12-17 with the page saying it is asking whether or not a question is out: "not
/// reached".
#[test]
fn without_numbers_the_page_says_why() {
    let kit = Kit::new(draw);
    let mut state = ready();
    state.governance.civ_stats = None;
    let (_tx, rx) = std::sync::mpsc::channel();
    state.governance.civ_stats_rx = Some(rx);
    assert!(kit.drawn(&mut state, t("civilization.loading")), "asking");
    state.governance.civ_stats_rx = None;
    assert!(kit.drawn(&mut state, t("civilization.unreachable")), "not reached");
}
