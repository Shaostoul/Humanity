//! The Workshop (gui/pages/workshop.rs) as a player reaches it: the shipped homestead entered with no GPU, its machines
//! and the stations as the engine publishes them, and every recipe the game lists, what the printers, the rolling
//! mill, the refinery and the recycler work out included. The page's own tests use the recipes of recipes.csv alone.

use crate::gui::pages::workshop::{benches, tests::runs_out, Bench, Mood, Part};
use crate::gui::GuiState;
use std::collections::BTreeSet;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The page's state with the player at home. `tag` names the scratch saves folder, one per test.
pub(super) fn at_home(tag: &str) -> GuiState {
    let mut home = crate::engine::home_view::tests::homestead(tag, 5);
    let mut gui = crate::engine::home_view::tests::page_state(&mut home);
    let sim = &mut home.sim;
    let here = humanity_systems::construction::StationsWhere::Home;
    crate::engine::built_uses::publish_stations_at(&sim.game_world.world, &mut sim.data_store, &mut gui, here);
    crate::engine::registry_reload::mirror(&sim.data_store, &mut gui);
    gui.homes.makers = humanity_systems::home_view::machines(&sim.game_world.world, &sim.data_store);
    gui.prefs.crafting_category_groups = crate::gui::load_crafting_category_groups(&data_dir());
    gui.acting.craft_recipes = crate::gui::load_crafting_recipes(&data_dir());
    crate::gui::follow_recipes(&mut gui.acting.craft_recipes, &sim.data_store);
    gui
}

/// THE SAME BENCHES ON THE WEBSITE AS IN THE APP, in the same parts (data/recipes.json, which
/// scripts/gen-recipes-json.js writes), each named in words; and the ship's shared printer says what it is doing.
#[test]
fn the_app_and_the_website_have_the_same_benches() {
    let gui = at_home("workshop_benches");
    let book: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).expect("recipes.json ships")).expect("it reads");
    let shared: BTreeSet<&str> = book["shared"].as_array().expect("shared").iter().filter_map(|s| s.as_str()).collect();
    let web: BTreeSet<&str> = book["recipes"].as_array().expect("recipes").iter().filter_map(|r| r["station_id"].as_str()).collect();
    let ids = |b: &'_ [Bench]| b.iter().map(|b| b.station.clone()).collect::<BTreeSet<String>>();
    let (home, colony) = (benches(&gui, Part::Home), benches(&gui, Part::Colony));
    assert_eq!(ids(&home), web.difference(&shared).map(|s| s.to_string()).collect::<BTreeSet<String>>(), "Your workshop");
    assert_eq!(ids(&colony), shared.iter().map(|s| s.to_string()).collect::<BTreeSet<String>>(), "the colony's laboratory");
    for b in home.iter().chain(&colony) {
        assert!(b.name != b.station && !b.name.contains('_'), "{} has a name: {:?}", b.station, b.name);
    }
    assert!(gui.acting.craft_recipes.len() > 800, "every recipe of the game: {}", gui.acting.craft_recipes.len());
    let doing = colony[0].standing.as_ref().expect("the dock's printer reports");
    assert_ne!(doing.0, Mood::Plain, "{doing:?}");
}

/// Nothing runs off the window or into the next column with every recipe of the game listed and the one with the
/// longest name open, on a phone, half his TV and all of it.
#[test]
fn nothing_runs_out_with_every_recipe() {
    let mut gui = at_home("workshop_widths");
    let mut wrong = Vec::new();
    for part in [Part::Home, Part::Colony] {
        let stations = benches(&gui, part).into_iter().map(|b| b.station).collect::<BTreeSet<_>>();
        let of_part = |r: &crate::gui::GuiRecipe| !r.choice && stations.contains(crate::gui::pages::crafting::station_of(r));
        let longest = gui.acting.craft_recipes.iter().enumerate().filter(|(_, r)| of_part(r)).max_by_key(|(_, r)| r.name.len()).map(|(i, _)| i);
        gui.acting.workshop_part = part;
        for width in [412.0, 1280.0, 2560.0] {
            gui.acting.craft_selected = longest;
            wrong.extend(runs_out(&mut gui, width));
        }
    }
    assert!(wrong.is_empty(), "{} lines, the first of them: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}
