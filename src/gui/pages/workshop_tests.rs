// The Workshop (pages/workshop.rs): each bench in one part, a bench narrowing the recipes, the layout file, and
// nothing running off a window of any width. Headless frames, read from the shapes they draw, with the recipes of
// recipes.csv; with every recipe the game lists, in a real home: engine/crossing_tests/workshop.rs.

use super::*;
use crate::gui::pages::test_clicks::Kit;
use crate::gui::ui_snapshots::demo_state;

fn shipped() -> Layout {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/workshop.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the layout ships")).expect("it reads")
}

fn recipe(state: &GuiState, id: &str) -> usize {
    state.acting.craft_recipes.iter().position(|r| r.id == id).unwrap_or_else(|| panic!("the recipe {id} ships"))
}

/// The shipped layout names the page's three columns, and shows all three on his TV and a 1280 window, the recipes
/// and what is being made on a phone held sideways, and one at a time on a phone held upright. A layout the page
/// cannot draw is refused.
#[test]
fn the_layout_file_gives_the_columns_a_window_has_room_for() {
    let good = shipped();
    assert!(good.usable(), "the shipped layout can be drawn");
    let at = |w: f32| good.beside(w).iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(at(2560.0), COLUMNS, "his TV");
    assert_eq!(at(1280.0), COLUMNS, "half his TV, or a wall screen");
    assert_eq!(at(915.0), ["recipes", "making"], "a phone held sideways: the bench is picked over the recipes");
    assert!(at(412.0).is_empty(), "a phone held upright: one at a time");
    let broken = |change: fn(&mut Layout)| {
        let mut l = good.clone();
        change(&mut l);
        l.usable()
    };
    assert!(!broken(|l| l.columns[0].id = "bench".into()), "a column the page does not know");
    assert!(!broken(|l| l.columns[0].id = "recipes".into()), "a column twice");
    assert!(!broken(|l| drop(l.columns.pop())), "a column missing");
    assert!(!broken(|l| l.columns[1].least = 40.0), "a column too narrow to read");
    assert!(!broken(|l| l.columns[2].title = "no words".into()), "a heading with no words");
}

/// Every recipe's bench is in one part and only one: the machines the ship shares in the colony's laboratory, and
/// making by hand and everything a home has in Your workshop. Each says how many recipes it has, by hand first.
#[test]
fn every_bench_is_in_one_part() {
    let state = demo_state();
    let (home, colony) = (benches(&state, Part::Home), benches(&state, Part::Colony));
    let mut all: Vec<&str> = home.iter().chain(&colony).map(|b| b.station.as_str()).collect();
    all.sort_unstable();
    let mut want: Vec<&str> = state.acting.craft_recipes.iter().map(crafting::station_of).collect();
    want.sort_unstable();
    want.dedup();
    assert_eq!(all, want, "each bench a recipe names, once");
    assert_eq!(colony.iter().map(|b| b.station.as_str()).collect::<Vec<_>>(), ["dock_printer_0"], "the ship's shared machines");
    assert_eq!(home[0].station, crafting::BY_HAND, "by hand is first");
    for b in home.iter().chain(&colony) {
        let count = state.acting.craft_recipes.iter().filter(|r| crafting::station_of(r) == b.station && crafting::listed(&state, r, true)).count();
        assert_eq!(b.recipes, count, "{} says how many recipes it shows", b.station);
        assert!(b.station == "recycler_0" || count > 0, "{} has something to show", b.station);
    }
}

/// EACH BENCH HAS ITS DRAWING, the recycler too, whose recipes are made once a world is there; and a phone opens on them, not on a
/// thousand recipes.
#[test]
fn each_bench_has_its_drawing_and_a_phone_opens_on_them() {
    let mut state = demo_state();
    for part in [Part::Home, Part::Colony] {
        for station in benches(&state, part).iter().map(|b| Some(b.station.as_str())).chain([Some("recycler_0"), None]) {
            let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/pictures").join(format!("{}.svg", drawing_of(station)));
            assert!(file.is_file(), "{station:?}: {file:?}");
        }
    }
    let mut kit = Kit::new(draw);
    kit.size.x = 412.0;
    assert!(kit.drawn(&mut state, t("workshop.all")) && !kit.drawn(&mut state, "Carve Fishing Rod"), "the benches first");
}

/// Pressing a bench shows only its recipes and closes a recipe made elsewhere; a recipe of its own stays open.
#[test]
fn a_bench_shows_only_its_recipes() {
    let kit = Kit::new(draw);
    let mut state = demo_state();
    state.acting.craft_selected = Some(recipe(&state, "craft_fishing_rod"));
    assert!(kit.drawn(&mut state, "Carve Fishing Rod") && kit.drawn(&mut state, "Craft Wrench"), "every bench's recipes at first");
    let forge = names::station(&state, "forge_0");
    kit.click(&mut state, &forge);
    assert_eq!(state.acting.craft_bench.as_deref(), Some("forge_0"));
    assert_eq!(state.acting.craft_selected, None, "the rod is carved at the workbench, so its card closes");
    assert!(kit.drawn(&mut state, "Craft Wrench") && !kit.drawn(&mut state, "Carve Fishing Rod"), "the forge's recipes alone");
    kit.click(&mut state, "Craft Wrench");
    assert_eq!(state.acting.craft_selected, Some(recipe(&state, "craft_wrench")), "a recipe pressed opens");
    kit.click(&mut state, t("workshop.all"));
    assert_eq!((state.acting.craft_bench.as_deref(), state.acting.craft_selected), (None, Some(recipe(&state, "craft_wrench"))), "every bench again, the wrench still open");
}

/// Whole vehicles are the laboratory's: nowhere in Your workshop, and there with nothing else.
#[test]
fn whole_vehicles_are_made_in_the_laboratory() {
    let kit = Kit::new(draw);
    let mut state = demo_state();
    let pod = state.acting.craft_recipes[recipe(&state, "build_spacecraft_pod")].name.clone();
    assert!(!kit.drawn(&mut state, &pod), "no home prints a spacecraft");
    kit.click(&mut state, t("workshop.part_colony"));
    assert_eq!(state.acting.workshop_part, Part::Colony);
    assert!(kit.drawn(&mut state, &pod), "the dock's printer does");
    assert!(!kit.drawn(&mut state, "Craft Wrench"), "and a wrench is forged at home");
    assert!(kit.drawn(&mut state, t("workshop.projects")), "it says which of it is not built yet");
}

/// With no world open the page says so, and claims nothing of any bench; in a home it says which the home has.
#[test]
fn a_bench_is_called_ready_only_where_it_is() {
    let kit = Kit::new(draw);
    let mut state = demo_state();
    state.homes.home_machines = None;
    state.homes.makers.clear();
    assert!(kit.drawn(&mut state, t("workshop.no_world")), "no world is open");
    assert!(!kit.drawn(&mut state, t("workshop.ready")), "and no bench is called ready");
    state.homes.home_machines = humanity_systems::grow_machines::load_home(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines/home.ron"));
    state.world.stations_where = StationsWhere::Home;
    state.world.stations_here = ["workbench".to_string(), "forge".to_string()].into();
    state.world.unpowered_station_types = ["forge".to_string()].into();
    let said = |state: &GuiState, id: &str| benches(state, Part::Home).into_iter().find(|b| b.station == id).and_then(|b| b.standing).expect("in a world a bench has a standing");
    assert_eq!(said(&state, "workbench_0"), (Mood::Good, "Ready".to_string()));
    assert_eq!(said(&state, "forge_0"), (Mood::Bad, "No power".to_string()));
    assert_eq!(said(&state, "loom_0"), (Mood::Plain, "Not in your home".to_string()));
    assert!(kit.drawn(&mut state, "Ready") && !kit.drawn(&mut state, t("workshop.no_world")), "the page says it too");
    assert_eq!(benches(&state, Part::Colony)[0].standing, None, "the ship's printer is never called missing from a home");
}

/// WHAT ONLY A MACHINE MAKES COUNTS HOME STORAGE ALONE: a machine never touches the backpack, so a pod's titanium
/// carried there is short, and the card says why; the same in home storage is enough, wherever the player stands.
#[test]
fn a_machines_materials_are_counted_in_home_storage_alone() {
    let kit = Kit::new(draw);
    let mut state = demo_state();
    let pod = recipe(&state, "build_spacecraft_pod");
    state.acting.craft_recipes[pod].by_machine = true;
    state.acting.craft_recipes[pod].inputs.truncate(1);
    let (id, need) = state.acting.craft_recipes[pod].inputs[0].clone();
    state.acting.workshop_part = Part::Colony;
    state.acting.craft_selected = Some(pod);
    state.homes.home_storage_here = false;
    state.homes.home_stock.remove(&id);
    state.world.inventory_items.push(Some(crate::gui::GuiItemSlot { item_id: id.clone(), name: id.clone(), quantity: need, ..Default::default() }));
    assert!(kit.shows(&mut state, t("crafting.held_storage")) && kit.drawn(&mut state, t("crafting.storage_only")), "all of it carried, and the machine has none");
    state.homes.home_stock.insert(id, need);
    assert!(!kit.shows(&mut state, t("crafting.held_storage")), "all of it in home storage is enough");
}

/// What runs off a window `width` points wide, or into the column beside it: each column in turn where one shows at a
/// time.
pub(crate) fn runs_out(state: &mut GuiState, width: f32) -> Vec<String> {
    let mut wrong = Vec::new();
    let mut kit = Kit::new(draw);
    kit.size = egui::vec2(width, 9000.0);
    let part = state.acting.workshop_part;
    let panes = if shipped().beside(width).is_empty() { COLUMNS.len() } else { 1 };
    for pane in 0..panes {
        kit.settled(state);
        one_pane::show_pane(&kit.ctx, PAGE, pane);
        let out = kit.settled(state);
        let mut drawn = 0;
        for s in &out.shapes {
            let egui::Shape::Text(text) = &s.shape else { continue };
            let at = text.galley.rect.translate(text.pos.to_vec2());
            drawn += usize::from(!text.galley.text().trim().is_empty());
            if at.right() > s.clip_rect.right().min(width) + 0.5 {
                wrong.push(format!("{width} wide, {part:?}, column {pane}: {:?} ends at {:.0}, its room at {:.0}", text.galley.text(), at.right(), s.clip_rect.right()));
            }
        }
        assert!(drawn > 8, "{width} wide, {part:?}, column {pane}: only {drawn} texts");
    }
    wrong
}

/// NOTHING RUNS OFF THE WINDOW, or into the column beside it, at any width from a phone at twice its text size to his
/// TV, with the longest recipe open.
#[test]
fn nothing_runs_out_of_its_column() {
    let mut wrong = Vec::new();
    for width in [320.0, 360.0, 412.0, 600.0, 915.0, 1024.0, 1280.0, 1920.0, 2560.0] {
        for (part, id) in [(Part::Home, "can_chili"), (Part::Colony, "build_spacecraft_pod")] {
            let mut state = demo_state();
            state.acting.workshop_part = part;
            state.acting.craft_selected = Some(recipe(&state, id));
            wrong.extend(runs_out(&mut state, width));
        }
    }
    assert!(wrong.is_empty(), "{} lines, the first of them: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}
