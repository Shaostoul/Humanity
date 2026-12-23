//! Tests of the card where a person picks how their house looks (home_outside.rs).

use super::*;
use crate::gui::pages::test_clicks::Kit;
use humanity_ship::ship_structure::ShipStructure;

fn page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_card(ui, theme, state)));
}

fn at_home() -> GuiState {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut state = GuiState::default();
    state.build.ship_structure = Some(ShipStructure::load_and_assemble_shipped(&data, Some("p1")).expect("the shipped ship assembles on p1"));
    state
}

fn picks(state: &GuiState) -> Vec<(String, String)> {
    own_home(state).expect("a homestead has a house").finishes.clone().into_iter().collect()
}

/// A PICK IS WORN AND KEPT: a click on a name sets the home's own finish and marks the home changed, which
/// draws the world again and saves it; "As it was built" takes that one pick back, and the button under
/// them takes back all; what is picked is said in words.
#[test]
fn a_click_on_a_name_finishes_the_house_and_marks_it_changed() {
    let kit = Kit::new(page);
    let mut state = at_home();
    assert!(picks(&state).is_empty(), "a home starts as it was built");
    kit.click(&mut state, "Brick");
    assert_eq!(picks(&state), vec![("walls".to_string(), "brick_slips".to_string())]);
    assert!(std::mem::take(&mut state.build.construction_structure_dirty), "the world is drawn again and the home saved");
    assert!(kit.drawn(&mut state, "Walls: Brick"), "what is picked is said");
    kit.click(&mut state, "Teal");
    kit.click(&mut state, "Solar tiles, two slopes");
    assert_eq!(picks(&state).len(), 3);
    state.build.construction_structure_dirty = false;
    kit.click(&mut state, t("home_outside.reset"));
    assert!(picks(&state).is_empty() && state.build.construction_structure_dirty, "all of it taken back");
}

/// THE DRAWING SHOWS WHAT IS PICKED: brick walls make the picture redder where the walls are, a roof makes
/// the house taller in it, and there is no card for a home with no house.
#[test]
fn the_drawing_shows_the_house_as_picked() {
    let state = at_home();
    let f = Finishing::load(&humanity_core::storage::data_dir(), "", std::iter::empty()).expect("the finishes read");
    let drawn = |finishes: &[(&str, &str)]| {
        let body = HomeStructure { finishes: finishes.iter().map(|(c, p)| (c.to_string(), p.to_string())).collect(), ..own_home(&state).unwrap().clone() };
        let house = body.house_facets(&f);
        let top = house.iter().flat_map(|x| x.corners).map(|p| p.y).fold(0.0, f32::max);
        (picture(&house, TURN, 400, 300), top, house.len())
    };
    let (plain, low, n) = drawn(&[]);
    assert!(n > 50 && n < 20_000, "{n} faces");
    let house = plain.pixels().iter().filter(|c| c.a() > 0).count();
    assert!(house > 400 * 300 / 6, "the house fills the picture: {house} dots");
    let (brick, _, _) = drawn(&[("walls", "brick_slips")]);
    let red = |p: &ColorImage| p.pixels().iter().filter(|c| c.r() as i32 > c.g() as i32 + 30).count();
    assert!(red(&brick) > red(&plain) + 2000, "brick walls: {} red dots, {} before", red(&brick), red(&plain));
    let (_, high, _) = drawn(&[("roof", "shingles")]);
    assert!(high > low + 1.5, "a pitched roof stands over the flat one: {high} m, {low} m");

    let mut cabin = at_home();
    let ship = cabin.build.ship_structure.as_mut().unwrap();
    let home = ship.home_zone_index();
    ship.zones[home].body.walls.clear();
    ship.zones[home].body.floors.clear();
    let kit = Kit::new(page);
    assert!(!kit.shows(&mut cabin, t("home_outside.title")), "no house, no card");
}
