//! The Workshop (gui/pages/workshop.rs) as a player reaches it: the shipped homestead entered with no GPU, its machines
//! and the stations as the engine publishes them, and every recipe the game lists, what the printers, the rolling
//! mill, the refinery and the recycler work out included. The page's own tests use the recipes of recipes.csv alone.

use crate::gui::pages::test_clicks::Kit;
use crate::gui::pages::workshop::{benches, draw, tests::runs_out, Bench, Mood, Part};
use crate::gui::GuiState;
use humanity_core::i18n::t;
use std::collections::BTreeSet;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The page's state with the player at home. `tag` names the scratch saves folder, one per test.
pub(super) fn at_home(tag: &str) -> GuiState {
    home_and_page(tag).1
}

fn home_and_page(tag: &str) -> (crate::engine::sim_home::Homestead, GuiState) {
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
    (home, gui)
}

/// EVERY RECIPE SAYS WHAT THE GAME DOES WITH IT: who makes it, where, how long it takes and the skill it asks for are
/// the game's own. So a vehicle, which the dock's printer builds alone, has no Craft button and asks for no skill
/// (BUG-746), and before any world is open its card says whose machine makes it.
#[test]
fn every_recipe_says_what_the_game_does_with_it() {
    let (home, mut gui) = home_and_page("workshop_recipes");
    let registry = home.sim.data_store.get::<humanity_systems::crafting::RecipeRegistry>("recipe_registry").expect("the recipes load");
    let mut wrong = Vec::new();
    for r in &gui.acting.craft_recipes {
        let now = &registry.recipes[&r.id];
        let page = (r.by_machine, r.station_required.as_str(), r.craft_time_sec, r.skill_required.as_deref(), &r.inputs);
        let game = (now.by_machine, now.required_station.as_deref().unwrap_or(""), now.craft_time, now.skill_required.as_deref(), &now.inputs);
        if page != game {
            wrong.push(format!("{}: the page says {page:?}, the game {game:?}", r.id));
        }
    }
    assert!(wrong.is_empty(), "{} of {} recipes: {:#?}", wrong.len(), gui.acting.craft_recipes.len(), &wrong[..wrong.len().min(8)]);

    let kit = Kit::new(draw);
    gui.acting.workshop_part = Part::Colony;
    gui.acting.craft_selected = gui.acting.craft_recipes.iter().position(|r| r.id == "build_spacecraft_pod");
    assert!(kit.drawn(&mut gui, t("crafting.on_machine")) && !kit.drawn(&mut gui, t("crafting.craft")), "it goes on the printer's list and nowhere else");
    gui.homes.makers.clear();
    assert!(kit.drawn(&mut gui, t("crafting.by_shared_machine")), "with no world open");
}

/// THE SAME BENCHES ON THE WEBSITE AS IN THE APP, in the same parts (data/recipes.json, which
/// scripts/gen-recipes-json.js writes), each named in words; and the ship's shared printer says what it is doing. The
/// recycler is the app's alone: it lists what a person has to take apart, and the website knows of nobody's things.
#[test]
fn the_app_and_the_website_have_the_same_benches() {
    let gui = at_home("workshop_benches");
    let book: serde_json::Value = serde_json::from_slice(&std::fs::read(data_dir().join("recipes.json")).expect("recipes.json ships")).expect("it reads");
    let shared: BTreeSet<&str> = book["shared"].as_array().expect("shared").iter().filter_map(|s| s.as_str()).collect();
    let web: BTreeSet<&str> = book["recipes"].as_array().expect("recipes").iter().filter_map(|r| r["station_id"].as_str()).collect();
    let ids = |b: &'_ [Bench]| b.iter().map(|b| b.station.clone()).collect::<BTreeSet<String>>();
    let (home, colony) = (benches(&gui, Part::Home), benches(&gui, Part::Colony));
    let theirs = web.difference(&shared).copied().chain(["recycler_0"]);
    assert_eq!(ids(&home), theirs.map(str::to_string).collect::<BTreeSet<String>>(), "Your workshop");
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
