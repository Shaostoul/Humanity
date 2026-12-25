//! The Settings > Gameplay > Machine speed level into what the refinery, the printers, the rolling mill and
//! the recycler make (docs/design/ore-to-parts.md rungs 2 to 4, 2026-12-22) and what a smith's recipes ask
//! for, and all of it into the Workshop page's list. The rules live in systems::refining, printing, feedstock
//! and recycling.

use crate::gui::GuiState;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::refining::{self, Pace, SlagKept};

/// The pace the level in play asks for (a server's in its shared world, else the person's own).
fn wanted(gui: &GuiState) -> Pace {
    let s = &gui.prefs.settings;
    Pace::from_level(s.level("making"), s.level_value("making")).unwrap_or(Pace::Realistic)
}

/// Once a step, before the systems tick, and where a world opens, before its time away: when the
/// level in play is not the one the machines' recipes were worked out for (a changed setting, a
/// server's rules, a data reload, which reads them in at the real pace), work them out and list them
/// again. And how much slag the home keeps (`refining::SlagKept`), from the person's own setting.
pub(crate) fn bridge_gui(gui: &mut GuiState, data: &mut DataStore) {
    let s = &gui.prefs.settings;
    let slag = SlagKept::from_level(s.level("slag"), s.level_value("slag")).unwrap_or(SlagKept::All);
    if data.get::<SlagKept>(refining::SLAG_KEY) != Some(&slag) {
        data.insert(refining::SLAG_KEY, slag);
    }
    let pace = wanted(gui);
    if refining::pace(data).is_none_or(|now| now == pace) {
        return;
    }
    refining::set_pace(data, pace);
    // The Workshop page holds the chosen recipe by its place in the list, so the ones before the
    // worked-out rows keep theirs.
    crate::gui::follow_recipes(&mut gui.acting.craft_recipes, data);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE LEVEL REACHES THE MACHINE AND THE PAGE. A new player's refinery takes everything out in one
    /// setting, sixty times faster than the real one; Realistic gives the real hours and the light
    /// metals their own setting; a data reload (which reads the recipes in at the real pace) goes back
    /// to the person's level on the next step.
    #[test]
    fn the_level_in_play_sets_the_machines_and_their_rows() {
        let data_dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (loaded, _) = crate::engine::registry_reload::load(&data_dir);
        let (mut data, mut gui) = (loaded.store, GuiState::default());
        gui.acting.craft_recipes = loaded.craft_recipes;
        let row = |gui: &GuiState, id: &str| gui.acting.craft_recipes.iter().find(|r| r.id == id).cloned();
        let real = row(&gui, "refine_stony").expect("the refinery's recipes are listed when the data loads");
        assert!(row(&gui, "refine_stony_light").is_some(), "at the real pace the light metals are a setting of their own");
        let all = gui.acting.craft_recipes.len();
        let crowbar = |gui: &GuiState| row(gui, "craft_crowbar").expect("a crowbar is forged").inputs[0].0.clone();
        assert_eq!(crowbar(&gui), "steel_rod_g", "at the real pace a smith works rod");

        bridge_gui(&mut gui, &mut data);
        let quick = row(&gui, "refine_stony").expect("still listed");
        assert_eq!((real.craft_time_sec / quick.craft_time_sec).round(), 60.0, "a new player's is sixty times faster");
        assert!(quick.outputs.iter().any(|(id, _)| id == "aluminum_beads_g"), "and takes the light metals too: {:?}", quick.outputs);
        assert!(row(&gui, "refine_stony_light").is_none(), "in the one setting");
        assert_eq!(crowbar(&gui), "steel_beads_g", "any form of steel is steel");
        assert!(row(&gui, "refine_rock").is_some_and(|r| r.choice), "the machine's own choice of rock is listed");
        let hammer = row(&gui, "print_hammer_0").expect("a hammer is listed as a print");
        assert!(hammer.by_machine && !hammer.choice, "for a machine's list, and on the page");
        assert!(row(&gui, "metal_prints").is_some_and(|r| r.choice), "the printer's own list is nothing to choose there");

        // How much slag the home keeps comes with it: the level's own kilograms, then all of it.
        let kept = |data: &DataStore| data.get::<SlagKept>(refining::SLAG_KEY).copied();
        assert_eq!(kept(&data), Some(SlagKept::Pooled { keep_g: 500_000 }), "a new player's home keeps half a tonne");
        gui.prefs.settings.set_level("slag", "kept");
        bridge_gui(&mut gui, &mut data);
        assert_eq!(kept(&data), Some(SlagKept::All));

        gui.prefs.settings.set_level("making", "realistic");
        bridge_gui(&mut gui, &mut data);
        assert_eq!(gui.acting.craft_recipes.len(), all, "back at the real pace, nothing listed twice");
        assert_eq!(row(&gui, "refine_stony").map(|r| r.craft_time_sec), Some(real.craft_time_sec), "and the real hours are back");
    }
}
