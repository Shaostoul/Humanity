//! Somebody new in a world of their own (engine/newcomer.rs): who that is, and that the spot and the hour they are given come from
//! the shipped files. The spot itself: crates/humanity-ship/src/arrivals_tests.rs; the first tasks walked from it:
//! engine/crossing_tests/quests_opening.rs.

use super::*;
use crate::config::PlayMode;
use crate::gui::GuiState;
use humanity_systems::persistence::SaveSlot;
use humanity_systems::quests::QuestTracker;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A new character of the start everybody gets, in the Normal play mode, in their own world.
fn made() -> (GuiState, hecs::World, hecs::Entity) {
    let mut world = hecs::World::new();
    let starts = humanity_ship::starts::Starts::load(&data_dir()).expect("the starts");
    let player = crate::save_load::spawn_player_of_start(&mut world, starts.default_start());
    let mut gui = GuiState::default();
    gui.prefs.settings.play_mode = PlayMode::Normal;
    gui.prefs.settings.fresh_world_each_launch = false;
    gui.player.save_slot = SaveSlot::Offline;
    (gui, world, player)
}

/// They begin on the square until they have done the first task, and then at home like everybody else. On a server the welcome says
/// where they stand; a home looked round, the default home's own switch and the Dev mode on that home are all about a home.
#[test]
fn who_has_done_nothing_yet_is_new() {
    let (mut gui, world, player) = made();
    assert!(is_new(&gui, &world), "a character only just made");

    gui.player.save_slot = SaveSlot::Server { server: "https://example.invalid".into(), identity: "00".into() };
    assert!(!is_new(&gui, &world), "on a server");
    gui.player.save_slot = SaveSlot::Offline;

    gui.prefs.settings.fresh_world_each_launch = true;
    assert!(!is_new(&gui, &world), "every session from the default home");
    gui.prefs.settings.fresh_world_each_launch = false;

    gui.prefs.settings.play_mode = PlayMode::Dev;
    gui.prefs.settings.dev_own_home = false;
    assert!(!is_new(&gui, &world), "Dev, on the home everyone starts with");
    gui.prefs.settings.play_mode = PlayMode::Normal;

    world.get::<&mut QuestTracker>(player).unwrap().active_quests[0].current_step = 1;
    assert!(!is_new(&gui, &world), "the first task is done");
    *world.get::<&mut QuestTracker>(player).unwrap() = QuestTracker::default();
    assert!(!is_new(&gui, &world), "a character with no quests at all is no newcomer: they gave theirs up");
}

/// Whoever takes up a world goes through here: the world just made, a save taken up, and a change of world.
#[test]
fn every_way_into_a_world_asks_whether_they_are_new() {
    let src = |rel: &str| std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(rel)).expect(rel);
    let asks = |rel: &str| src(rel).matches("crate::engine::newcomer::arrive(state);").count();
    assert_eq!((asks("src/engine/frame_load_screens.rs"), asks("src/engine/save_slot.rs")), (1, 2));
}
