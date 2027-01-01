//! THE HOME'S VIEW, BUILT FOR THE PAGES (companion play rung 1, 2026-11-28;
//! docs/design/companion-play.md section 11): `GuiState.homes.home_view`, which the Your home page draws
//! and the Play hub's Your home card summarises, built from the world running on this computer by
//! `humanity_systems::home_view::build`, the same builder a server runs for a phone in rung 6.
//!
//! WHEN. Only on a frame that draws one of its readers: the Your home page or the Play hub, on the
//! main screen or on a wall screen framed last tick (`screens::page_drawn`, as the skill rows and
//! the Garden data are built, engine/skills_mirror.rs and engine/garden_mirror.rs). And then at most
//! once a second ([`REBUILD_S`]): the home's numbers that move by themselves (the sun on the panels,
//! the air's step, a tank filling) move every second at most anyone could see, and a view of a
//! home is a glance, not a gauge (section 5: the panel's own deltas are seconds apart).
//!
//! THE VERSION. There is no one "home version" to compare before building: each system keeps its
//! own change numbers (the farm's `versions`, the machines' day record), and the power and the air
//! change every second on their own, so a key over them would move every second anyway. So the view
//! is REBUILT ON A SCHEDULE (the reuse rule's allowed form) and its `version` is given by what it
//! shows (`HomeView::next_version`): the same number while a person would see nothing changed, the
//! next when something did. Rung 6 sends deltas by that number.
//!
//! THE REUSE SWITCH (CLAUDE.md, the no-caches rule): with the Dev page's "Turn off all reuse"
//! (`HUMANITY_NO_REUSE=1`) the view is built on every frame that draws a reader, never kept for a
//! second.
//!
//! BROUGHT TO NOW FIRST. Every grow area is settled within `LOOK_FRESH_S` of now before the view
//! reads it (farm-clock rung 2: "What reads the farm brings it up to now first"), inside the
//! settle's own home-storage window (`stock_piles::settle_farm`), because a settle's feeder draws
//! fertilizer from home storage.

use std::cell::RefCell;
use std::time::Instant;

use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::home_view::{self, HomeIdent, HomeView, Rules};

use crate::engine::state::EngineState;
use crate::gui::{GuiPage, GuiState};

/// The least time between two builds while a reader shows, real seconds (reuse on).
pub(crate) const REBUILD_S: f32 = 1.0;

/// When the view was last built (the main thread's `KEPT`).
#[derive(Default)]
/// reuse: site: the home's view (`GuiState.homes.home_view`): rebuilt at most once a second while Your
/// home or the Play hub shows; with the switch off, on every frame either is drawn.
pub(crate) struct Kept {
    built_at: Option<Instant>,
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::new(Kept::default());
}

/// A page that reads the view, Your home or the Game page (what waits for you at home), is drawn this frame, on the main screen (`main`) or on
/// a wall screen framed last tick (`framed`). (Avatar read it too, for its home section, until
/// 2026-12-20, when that section went: top-menu-and-game-pages.md section 10.)
pub(crate) fn read_this_frame(main: GuiPage, framed: &[GuiPage]) -> bool {
    [GuiPage::YourHome, GuiPage::Game].into_iter().any(|p| crate::engine::screens::page_drawn(main, framed, p))
}

/// Is the view built this frame? Only while a reader shows, and then with reuse on once
/// [`REBUILD_S`] has passed since the last build (`since_s`, None: never built), with it off every
/// frame. Pure, so the tests drive both arms without the process-wide switch.
pub(crate) fn due(reuse: bool, shown: bool, since_s: Option<f32>) -> bool {
    shown && (!reuse || since_s.is_none_or(|s| s >= REBUILD_S))
}

/// Build the view on its parts (no `EngineState`, so the headless sim builds it the same way):
/// the farm brought to now in its home-storage window, the view built, then what only the host
/// knows filled in (which home this is, which rules run), and its version given against the one
/// shown before.
pub(crate) fn rebuild(world: &mut hecs::World, data: &mut DataStore, gui: &mut GuiState) {
    crate::engine::stock_piles::settle_farm(world, data, &mut gui.build.placed_items, &mut gui.homes.home_stock, humanity_systems::farming::clock::LOOK_FRESH_S);
    let now = humanity_systems::time::elapsed_now(data);
    let mut view = home_view::build(world, data, now);
    // On this computer the home runs by the full rules once its person has entered the world this
    // session, and is held still until then (BUG-253, gui/world_entry.rs); the away rules are the
    // host's of rung 3b.
    view.rules = if gui.world.world_running { Rules::Full } else { Rules::Held };
    let active = humanity_systems::persistence::live_save::active_home();
    let plot = gui.build.ship_structure.as_ref().and_then(|s| s.home_plot()).map(|p| p.id.clone()).unwrap_or_default();
    view.home = HomeIdent { start: active.start, household: active.household, plot };
    view.version = HomeView::next_version(gui.homes.home_view.as_ref(), &view);
    gui.homes.home_view = Some(view);
    // The grow areas' tiles, a tile per planted place, for the page's grow machine cards (the
    // dashboard, rung D1): built beside the view from the same world at the same instant, kept
    // apart from it because the view is the small summary a phone is sent whole (home_view::tiles).
    gui.homes.home_tiles = home_view::tiles::build(world, data, now);
}

/// Once a frame, before the pages are drawn (engine/frame_ui_run.rs): build the view when a reader
/// shows and its time has come.
pub(crate) fn build_for_this_frame(state: &mut EngineState) {
    let shown = read_this_frame(state.gui_state.shell.active_page, &state.screens.framed_pages);
    let since = KEPT.with(|k| k.borrow().built_at.map(|t| t.elapsed().as_secs_f32()));
    if !due(humanity_core::reuse::enabled(), shown, since) {
        return;
    }
    KEPT.with(|k| k.borrow_mut().built_at = Some(Instant::now()));
    rebuild(&mut state.game_world.world, &mut state.data_store, &mut state.gui_state);
}

// pub(crate): the page's tests and snapshots build their view from the same homestead.
#[cfg(test)]
#[path = "home_view_tests.rs"]
pub(crate) mod tests;
