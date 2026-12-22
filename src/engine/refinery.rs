//! The refinery's engine half (docs/design/ore-to-parts.md rung 2, 2026-12-22): the Settings >
//! Gameplay > Machine speed level into the refinery's recipes, and those recipes into the Crafting
//! page's list. The rules live in systems::refining.

use crate::gui::GuiState;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::refining::{self, Pace};

/// The pace the level in play asks for (a server's in its shared world, else the person's own).
fn wanted(gui: &GuiState) -> Pace {
    let s = &gui.prefs.settings;
    Pace::from_level(s.level("making"), s.level_value("making")).unwrap_or(Pace::Realistic)
}

/// Once a step, before the systems tick, and where a world opens, before its time away: when the
/// level in play is not the one the refinery's recipes were made for (a changed setting, a server's
/// rules, a data reload, which reads them in at the real pace), make them again and list them again.
pub(crate) fn bridge_gui(gui: &mut GuiState, data: &mut DataStore) {
    let pace = wanted(gui);
    if refining::pace(data).is_none_or(|now| now == pace) {
        return;
    }
    refining::set_pace(data, pace);
    let ours = data.get::<refining::RockBook>(refining::BOOK_KEY).map(|b| b.recipe_ids()).unwrap_or_default();
    // The Crafting page holds the chosen recipe by its place in the list, so the ones before the
    // refinery's keep theirs (its rows are the list's last).
    let rows = &mut gui.acting.craft_recipes;
    rows.retain(|r| !ours.contains(&r.id));
    rows.extend(crate::gui::refinery_rows(data));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE LEVEL REACHES THE MACHINE AND THE PAGE. A new player's refinery takes everything out in one
    /// setting, sixty times faster than the real one; Realistic gives the real hours and the light
    /// metals their own setting; a data reload (which reads the recipes in at the real pace) goes back
    /// to the person's level on the next step.
    #[test]
    fn the_level_in_play_sets_the_refinery_and_its_rows() {
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (loaded, _) = crate::engine::registry_reload::load(&data_dir);
        let (mut data, mut gui) = (loaded.store, GuiState::default());
        gui.acting.craft_recipes = loaded.craft_recipes;
        let row = |gui: &GuiState, id: &str| gui.acting.craft_recipes.iter().find(|r| r.id == id).cloned();
        let real = row(&gui, "refine_stony").expect("the refinery's recipes are listed when the data loads");
        assert!(row(&gui, "refine_stony_light").is_some(), "at the real pace the light metals are a setting of their own");
        let all = gui.acting.craft_recipes.len();

        bridge_gui(&mut gui, &mut data);
        let quick = row(&gui, "refine_stony").expect("still listed");
        assert_eq!((real.craft_time_sec / quick.craft_time_sec).round(), 60.0, "a new player's is sixty times faster");
        assert!(quick.outputs.iter().any(|(id, _)| id == "aluminum_beads_g"), "and takes the light metals too: {:?}", quick.outputs);
        assert!(row(&gui, "refine_stony_light").is_none(), "in the one setting");
        assert!(row(&gui, "refine_rock").is_some_and(|r| r.choice), "the machine's own choice of rock is listed");

        gui.prefs.settings.set_level("making", "realistic");
        bridge_gui(&mut gui, &mut data);
        assert_eq!(gui.acting.craft_recipes.len(), all, "back at the real pace, nothing listed twice");
        assert_eq!(row(&gui, "refine_stony").map(|r| r.craft_time_sec), Some(real.craft_time_sec), "and the real hours are back");
    }
}
