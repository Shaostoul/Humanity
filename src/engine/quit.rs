//! Leaving the app: what is written before it closes (first-hour audit 2026-10-04,
//! docs/design/first-hour-audit-2026-10-04.md, Blocker 5).
//!
//! A running game has more than one way out: the window's close button, the title screen
//! hub's Quit button and the updater's "Restart to Apply" (both of those last two set
//! `GuiState.shell.quit_requested`, src/gui/pages/title.rs and settings.rs), and the GPU
//! running out of memory. Only the close button saved. The others exited at once, so up to
//! two minutes of play since the periodic save were lost (`save_load::periodic_save_due`,
//! every 120 s), with any build edits since the editor's last autosave. Every way out of
//! the frame loop now runs `save_before_exit` first, and the test below reads the loop
//! (src/lib.rs) to keep it that way: a quit cannot be driven in a unit test.

use crate::engine::state::EngineState;

/// Save what the session changed, the way the window's close button always has: the build edits
/// not yet written (v0.791: quitting without the editor's Save button used to drop every wall,
/// light, strip and corridor edit since the last click; in the Dev mode they go to the data
/// files, in Normal and Creative into the character's own home, engine/own_home.rs), then the
/// active home (inventory, skills, crops, builds, the clock and the character's own home; only
/// the character while "Start every session from the default home" is on,
/// `save_load::save_active_home`). The edits first, so the save carries them, and a paid
/// machine removed in the last frame gives its item back before either.
pub(crate) fn save_before_exit(state: &mut EngineState) {
    save_game(state);
    // The Media page's "Play here" copies (members-only videos among them) do not outlive the run,
    // and neither do the part files of downloads and private-file Saves the exit cut off (round 3
    // of docs/design/files-showcase.md: nothing is left under a final name, or as a hidden part).
    crate::gui::pages::files::open::forget_temp_files(&mut state.gui_state);
    // A settings change saved off the frame in the last frames reaches the disk before the exit
    // (config.rs `save_order`).
    crate::config::flush_saves();
}

/// Whether there is a world of yours to save: one you have been in, or one with a save already. Going in makes the first
/// save (the picker's Enter). Until then the two-minute save and the one on the way out made it for anybody who only read
/// pages, and the Game page then said "Continue, last played just now" to somebody who had never played, and no longer
/// let them choose what kind of home to start in (2027-01-01).
pub(crate) fn made_here(state: &EngineState) -> bool {
    state.gui_state.world.world_entered || humanity_systems::persistence::live_save::active_home_path().exists()
}

/// The game's half of [`save_before_exit`]: a paid machine removed in the last frame gives its item
/// back, the build edits not yet written are, and the active home is saved.
pub(crate) fn save_game(state: &mut EngineState) {
    crate::engine::own_home::refund_removed_machines(state);
    crate::engine::editor::autosave_ship_structure(state, true);
    if !made_here(state) {
        return;
    }
    crate::engine::own_home::refresh_own_home(&mut state.gui_state);
    crate::save_load::save_active_home(
        &mut state.game_world.world,
        &state.gui_state.build.placed_items,
        &state.data_store,
        !state.gui_state.prefs.settings.fresh_world_each_launch,
        state.gui_state.world.own_home.as_ref(),
    );
}

#[cfg(test)]
mod tests {
    /// NOBODY'S FIRST SAVE IS MADE BY READING PAGES (2027-01-01): the way out of the app, with the world never entered and no
    /// save there, writes none; gone in, it does, and so it does with a save already there.
    #[test]
    fn a_world_nobody_went_into_is_not_saved() {
        use humanity_systems::persistence::live_save::{active_home_path, set_active_home, ActiveHome};
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut s = crate::engine::sim_verbs::Session::boot(&data).expect("the homestead entered with no GPU");
        let folder = std::env::temp_dir().join(format!("humanityos-first-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        set_active_home(ActiveHome { path: folder.join("offline_home.json"), ..ActiveHome::offline() });
        s.state.gui_state.world.world_entered = false;
        super::save_game(&mut s.state);
        assert!(!active_home_path().exists(), "only pages were read, and a save was made");
        s.state.gui_state.world.world_entered = true;
        super::save_game(&mut s.state);
        assert!(active_home_path().exists(), "somebody was in it, and it was not saved");
        s.state.gui_state.world.world_entered = false;
        assert!(super::made_here(&s.state), "a save that is there is kept up to date");
        set_active_home(ActiveHome::offline());
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// The call every way out of the frame loop makes before it exits.
    const SAVE: &str = "crate::engine::quit::save_before_exit(state)";

    /// Every `event_loop.exit()` in the frame loop (src/lib.rs) has the save in the few lines
    /// before it. Read from the source because a quit cannot be driven in a unit test (the
    /// pattern of gui/connections.rs `only_the_chat_pages_connect_signs_up_again`).
    ///
    /// Seen red 2026-10-04 on 8e400d7ed (the close button saving inline, the hub's Quit, the
    /// updater's restart and the GPU's out of memory not at all): "the game exits without
    /// saving at src/lib.rs:2152 (`event_loop.exit();`, after `autosave_ship_structure(state,
    /// true);`), src/lib.rs:15639 (`event_loop.exit();`, after `if
    /// state.gui_state.quit_requested {`), src/lib.rs:16377 (`event_loop.exit();`, after
    /// `log::error!("Out of GPU memory");`)".
    #[test]
    fn every_way_out_of_the_game_saves_first() {
        let lib = humanity_terrain::planet_chunks::frame_loop_source();
        let lines: Vec<&str> = lib.lines().collect();
        let mut exits = 0;
        let mut unsaved = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if !line.contains("event_loop.exit()") {
                continue;
            }
            exits += 1;
            let before = &lines[i.saturating_sub(6)..i];
            if !before.iter().any(|l| l.contains(SAVE)) {
                unsaved.push(format!("src/lib.rs:{} (`{}`, after `{}`)", i + 1, line.trim(), lines[i.saturating_sub(1)].trim()));
            }
        }
        // The close button, the quit request (the hub's Quit and the updater's restart), the
        // GPU's out of memory, and the tray's Quit while the window is hidden in the tray
        // (notifications rung 2, part 2, `about_to_wait`): fewer means the scan stopped matching,
        // not that they went.
        assert!(exits >= 4, "found only {exits} `event_loop.exit()` in src/lib.rs: the scan broke");
        assert!(unsaved.is_empty(), "the game exits without saving at {}", unsaved.join(", "));
        // And the quit request is still answered in the frame loop at all.
        assert!(lib.contains("state.gui_state.shell.quit_requested"), "nothing in the frame loop answers the hub's Quit any more");
    }
}
