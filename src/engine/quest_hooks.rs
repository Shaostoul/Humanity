//! The quests' per-frame glue (2026-10-04, the opening): what the quest
//! system cannot see from the ECS, handed to it once a frame. lib.rs calls
//! `frame` beside the other GUI-to-system bridges.
//!
//! 1. Views that came on screen. A `View` step ("check your vitals") is done
//!    by opening the view, which only the interface knows about: a page marks
//!    each view it draws (`GuiState::on_screen`), and here each one that was
//!    not on screen the frame before becomes one quest event. Once per
//!    opening, not once per frame, so a progress counter does not grow for as
//!    long as the page stays open.
//!    Guides and how-tos opened (2026-11-20, E3): the Library page and the
//!    How-to page note each one the player opens (`GuiState.player.quest_learned`,
//!    `HowToState::opened`), and here each becomes one `learn_<page>` event.
//!    Both run in `report`, on the sim's step (`frame_sim::bridges_slice`), so
//!    the headless soak's routine counts a view or a reading the way a
//!    player's click does.
//! 2. The player's own front door, for the opening's last step: the doorstep
//!    of whichever plot the home stands on, read off the ship the game runs
//!    (`systems::quests::publish_front_door`). A guest's home is put away and
//!    has no door aboard, so nothing is published then.
//! 3. The way to where a step sends you (2026-12-27, `show_the_way`), for a quest that says so
//!    (`QuestDef::shows_way`): the guide a crew member's "Show me the way" starts, once a step.

use crate::engine::state::EngineState;

/// Once per frame: publish the front door, and the ship's places once the ship has changed (the views and guides are
/// `report`'s, on the step).
/// reuse: site: the quests' places aboard.
pub(crate) fn frame(state: &mut EngineState) {
    use humanity_systems::quests::{publish_front_door, publish_ship_places, publish_ship_spots, SHIP_PLACES_KEY};
    let build = &state.gui_state.build;
    let ship = build.ship_structure.as_ref();
    publish_front_door(&mut state.data_store, build.ship_zones());
    let now = ship.map(|_| build.ship_rev);
    // A data store made anew (another world) has none yet.
    let there = state.data_store.contains(SHIP_PLACES_KEY) == ship.is_some();
    if !(there && humanity_core::reuse::keeps(state.quest_places, now, humanity_core::reuse::enabled())) {
        publish_ship_places(&mut state.data_store, ship);
        publish_ship_spots(&mut state.data_store, &state.data_dir, ship);
        state.quest_places = Some(now);
    }
    let step = way_step(state);
    show_the_way(&mut state.gui_state, step);
}

/// The step the HUD's quest is on, and the place it sends the player to by its id and label, when that quest shows the way.
fn way_step(state: &EngineState) -> Option<((String, usize), Option<(String, String)>)> {
    use humanity_systems::quests::{DestinationList, QuestRegistry};
    let gui = &state.gui_state;
    let quest = crate::gui::pages::hud::hud_quest(&gui.player.quests).filter(|_| gui.world.world_running)?;
    let def = state.data_store.get::<QuestRegistry>("quest_registry")?.get(&quest.id).filter(|d| d.shows_way)?;
    let to = def.steps.get(quest.step_index)?.goes_to();
    let known = state.data_store.get::<DestinationList>("quest_destinations");
    let place = to.and_then(|id| known?.destinations.iter().find(|d| d.id == id)).map(|d| (d.id.clone(), d.label.clone()));
    Some(((quest.id.clone(), quest.step_index), place))
}

/// Start the guide to where a step sends the player, once for each step (a guide they stop stays stopped), and never
/// in place of one they chose. With the line switched off (`settings.quest_way`) none starts, and the one this step began goes; one
/// they asked for stays.
pub(crate) fn show_the_way(gui: &mut crate::gui::GuiState, step: Option<((String, usize), Option<(String, String)>)>) {
    use crate::gui::{Guide, GuideTo};
    let Some((key, place)) = step else { return };
    if !gui.prefs.settings.quest_way {
        let began = gui.player.quest_way_shown.take().is_some();
        if began && place.is_some_and(|(id, _)| gui.world.guide.as_ref().is_some_and(|g| g.to == GuideTo::Place(id))) {
            gui.world.guide = None;
        }
        return;
    }
    if gui.player.quest_way_shown.as_ref() == Some(&key) {
        return;
    }
    gui.player.quest_way_shown = Some(key);
    if gui.world.guide.is_none() {
        gui.world.guide = place.map(|(id, label)| Guide::to(GuideTo::Place(id), label));
    }
}

/// Once a step (`frame_sim::bridges_slice`, the windowed frame's and the soak's): the views that
/// came on screen and the guides and how-tos opened, as quest events.
pub(crate) fn report(gui: &mut crate::gui::GuiState, data: &humanity_core::hot_reload::data_store::DataStore) {
    use humanity_systems::quests::{do_event_key, learn_event_key, push_quest_event, view_event_key};
    for view in views_that_came_on_screen(gui) {
        push_quest_event(data, view_event_key(view));
    }
    for page in learned(gui) {
        push_quest_event(data, learn_event_key(&page));
    }
    for act in std::mem::take(&mut gui.player.quest_acts) {
        push_quest_event(data, do_event_key(act));
    }
}

/// The guides and how-tos opened since this was last asked, as Learn pages: "library:<file
/// stem>" (the Library's slug is the file's stem with hyphens, `library_slug_of_file`) and
/// "how_to:<id>". Pure on the GuiState.
pub(crate) fn learned(gui: &mut crate::gui::GuiState) -> Vec<String> {
    let mut pages: Vec<String> = std::mem::take(&mut gui.player.quest_learned);
    pages.extend(std::mem::take(&mut gui.tools.how_to.opened).into_iter().map(|id| format!("how_to:{id}")));
    pages
}

/// The views the interface drew since this was last asked that it had not
/// drawn the time before, and the bookkeeping for the next frame: what is on
/// screen now becomes "the frame before", and the list starts empty for the
/// pages to fill again. Pure on the GuiState, so it is tested without a
/// window.
pub(crate) fn views_that_came_on_screen(gui: &mut crate::gui::GuiState) -> Vec<&'static str> {
    let now = std::mem::take(&mut gui.world.views_on_screen);
    let fresh: Vec<&'static str> = now.iter().copied().filter(|v| !gui.world.prev_views_on_screen.contains(v)).collect();
    gui.world.prev_views_on_screen = now;
    fresh
}

/// Draw pages that the player did not open without their views counting:
/// the in-world wall screens draw the real pages against the shared GuiState
/// (engine::screens `frame_surfaces`), so the Entry's inventory wall
/// marked the vitals on screen whenever it was in front of the player, and
/// "check your vitals: press I" would be done by waking up facing it. What
/// was marked before `draw` stays; what `draw` marks is dropped.
pub(crate) fn off_the_record<R>(gui: &mut crate::gui::GuiState, draw: impl FnOnce(&mut crate::gui::GuiState) -> R) -> R {
    let opened = std::mem::take(&mut gui.world.views_on_screen);
    // A wall's Library opening its own document is not the player opening a guide (E3).
    let learned = std::mem::take(&mut gui.player.quest_learned);
    let out = draw(gui);
    gui.world.views_on_screen = opened;
    gui.player.quest_learned = learned;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A VIEW COUNTS ONCE PER OPENING. The Avatar page marks the vitals
    /// as on screen every frame it shows them; the quest event goes out on
    /// the first of those frames only, and again only after the view was
    /// closed and opened again.
    ///
    /// Red, run with every view on screen reported each frame: "still open:
    /// not again".
    #[test]
    fn a_view_is_reported_once_each_time_it_comes_on_screen() {
        let mut gui = crate::gui::GuiState::default();
        assert!(views_that_came_on_screen(&mut gui).is_empty(), "nothing drawn, nothing reported");
        gui.on_screen("vitals");
        gui.on_screen("vitals");
        assert_eq!(views_that_came_on_screen(&mut gui), vec!["vitals"], "opened: reported once");
        gui.on_screen("vitals");
        assert!(views_that_came_on_screen(&mut gui).is_empty(), "still open: not again");
        assert!(views_that_came_on_screen(&mut gui).is_empty(), "closed: nothing");
        gui.on_screen("vitals");
        assert_eq!(views_that_came_on_screen(&mut gui), vec!["vitals"], "opened again: reported again");
    }

    /// A WALL SCREEN'S PAGE IS NOT ONE THE PLAYER OPENED (2026-10-04). The
    /// Entry's inventory wall draws the real Avatar page, Status
    /// section and all, whenever it is in front of the player; drawn off the
    /// record, the vitals it shows do not finish "check your vitals: press I".
    /// The wall screens' frame goes through it (read from its source, so the
    /// helper cannot pass while the screens stop calling it).
    ///
    /// Red, run with what the wall drew kept on the record: "the wall's
    /// Avatar page does not count as opening it" (left: ["vitals", "map"],
    /// right: ["map"]).
    #[test]
    fn a_page_on_a_wall_screen_does_not_count_as_opened() {
        let mut gui = crate::gui::GuiState::default();
        gui.on_screen("map");
        off_the_record(&mut gui, |gui| gui.on_screen("vitals"));
        assert_eq!(views_that_came_on_screen(&mut gui), vec!["map"], "the wall's Avatar page does not count as opening it");
        let screens = include_str!("screens.rs");
        assert!(
            screens.contains("crate::engine::quest_hooks::off_the_record(gui_state, |gui_state| {"),
            "engine::screens draws the wall screens' pages off the record"
        );
    }
}
