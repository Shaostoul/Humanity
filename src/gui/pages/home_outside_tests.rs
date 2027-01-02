//! Tests of the card where a person picks how their house looks (home_outside.rs).

use super::*;
use crate::gui::pages::test_clicks::Kit;
use humanity_ship::ship_structure::ShipStructure;

fn page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_card(ui, theme, state)));
}

fn at_home() -> GuiState {
    at_home_on("r0-32-0")
}

fn at_home_on(plot: &str) -> GuiState {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let mut state = GuiState::default();
    state.build.ship_structure = Some(ShipStructure::load_and_assemble_shipped(&data, Some(plot)).expect("the shipped ship assembles"));
    state
}

/// What the home on the plot wears that its house was not built with.
fn picks(state: &GuiState) -> Vec<(String, String)> {
    let body = own_home(state).expect("a homestead has a house");
    let built = &house_of("homestead", body).expect("a shipped house").1.body.finishes;
    body.finishes.clone().into_iter().filter(|(c, p)| built.get(c) != Some(p)).collect()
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
    kit.click(&mut state, "Geraniums");
    assert!(kit.drawn(&mut state, "Flowers: Geraniums"));
    kit.click(&mut state, "Woven hazel (wattle)");
    assert_eq!(picks(&state).len(), 5);
    state.build.construction_structure_dirty = false;
    kit.click(&mut state, t("home_outside.reset"));
    assert!(picks(&state).is_empty() && state.build.construction_structure_dirty, "all of it taken back");
    // Its fences are of boards as it was built, so that is what comes back.
    assert!(kit.drawn(&mut state, "Fence: Timber boards") && !kit.shows(&mut state, t("home_outside.reset")));
}

/// WHOEVER WANTS A FENCE PUTS ONE UP (the operator, 2026-12-31): the garden is open until they click, the fence is saved with the
/// home, and both the other button and "Put it all back" take it away.
#[test]
fn a_fence_goes_up_round_the_garden_and_comes_down_again() {
    let kit = Kit::new(page);
    let mut state = at_home();
    let fenced = |state: &GuiState| own_home(state).expect("a house").is_fenced();
    assert!(!fenced(&state) && kit.drawn(&mut state, "Round your garden: Open"));
    for back in ["home_outside.garden_open", "home_outside.reset"] {
        kit.click(&mut state, t("home_outside.garden_fence"));
        assert!(fenced(&state) && std::mem::take(&mut state.build.construction_structure_dirty), "the fence stands and the home is saved");
        assert!(kit.drawn(&mut state, "Round your garden: With a fence"));
        kit.click(&mut state, t(back));
        assert!(!fenced(&state) && std::mem::take(&mut state.build.construction_structure_dirty), "{back} takes it away");
    }
}

/// ANOTHER HOUSE IS LOOKED AT BEFORE IT IS MOVED INTO: a click on its name draws it and says what it is and
/// changes nothing; the button asks the game for the move (engine/moving_house.rs). A person who changed
/// their house's walls is told beforehand that those stay behind, and one who did not is not. The home a
/// person moved into is the one the list says they live in, and "Put it all back" leaves them in it.
#[test]
fn a_house_is_looked_at_first_and_moved_into_with_the_button() {
    let kit = Kit::new(page);
    let mut state = at_home();
    assert!(kit.drawn(&mut state, "House: The homestead"));
    assert!(!kit.shows(&mut state, t("home_outside.move_in")), "they live in it");
    kit.click(&mut state, "The tower house");
    assert!(kit.drawn(&mut state, "House: The tower house"));
    assert!(!kit.shows(&mut state, t("home_outside.own_work")), "they changed nothing");
    assert!(state.homes.move_into.is_none() && !state.build.construction_structure_dirty, "looking changes nothing");
    fn walls(state: &mut GuiState) -> &mut HomeStructure {
        let ship = state.build.ship_structure.as_mut().unwrap();
        let home = ship.home_zone_index();
        &mut ship.zones[home].body
    }
    walls(&mut state).walls[0].b.0 += 0.5;
    assert!(kit.drawn(&mut state, t("home_outside.own_work")), "a wall of theirs stays behind");
    kit.click(&mut state, t("home_outside.move_in"));
    assert_eq!(state.homes.move_into.as_deref(), Some("homestead_tower"));

    let mut state = at_home();
    let body = walls(&mut state);
    *body = HomeDesign::built_in_ref("homestead_tower").unwrap().body.clone();
    body.finishes = [(DESIGN_CHOICE, "homestead_tower"), (ROOF_CHOICE, "shingles")].map(|(c, p)| (c.to_string(), p.to_string())).into();
    assert!(kit.drawn(&mut state, "House: The tower house"));
    kit.click(&mut state, t("home_outside.reset"));
    assert_eq!(picks(&state), vec![(DESIGN_CHOICE.to_string(), "homestead_tower".to_string())]);
    assert!(!kit.shows(&mut state, t("home_outside.reset")), "nothing is left to put back");
}

/// IN THE DEV MODE THE CARD PICKS WHICH OF TWO HOMES STANDS ON THE PLOT (2026-12-23). While it is the one
/// everyone starts with, each of the five houses is drawn at a click, no pick and no move is offered, nothing is
/// marked changed (so nothing is saved, in a shared file or anywhere), and one sentence says why. The person's own
/// home is theirs to change, in Dev too. Outside Dev there is nothing to pick between.
///
/// Seen red 2026-12-23 with Dev always standing the shared home: "their own home is theirs to change".
#[test]
fn in_the_dev_mode_the_card_picks_which_home_stands_and_only_shows_the_shared_one() {
    let kit = Kit::new(page);
    let mut state = at_home();
    let (shared, own) = (t("home_outside.on_plot_shared"), t("home_outside.on_plot_own"));
    assert!(!kit.shows(&mut state, shared) && !kit.shows(&mut state, own), "one home outside Dev");
    state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
    let offers = [t("home_outside.move_in"), t("home_outside.as_built"), "Brick", "Teal", "Solar tiles, two slopes"];
    for house in ["The barn house", "The courtyard house", "The long house", "The tower house"] {
        kit.click(&mut state, house);
        assert!(kit.drawn(&mut state, &format!("House: {house}")), "{house} is shown");
        for offer in offers {
            assert!(!kit.shows(&mut state, offer), "{offer} is offered in the Dev mode");
        }
    }
    assert!(picks(&state).is_empty() && state.homes.move_into.is_none() && !state.build.construction_structure_dirty, "looking changes nothing");
    assert!(kit.drawn(&mut state, t("home_outside.look_only")), "it says why");

    kit.click(&mut state, shared);
    assert!(state.homes.dev_home.is_none(), "it stands there already");
    kit.click(&mut state, own);
    assert_eq!(state.homes.dev_home.take(), Some(true));
    state.prefs.settings.dev_own_home = true;
    kit.click(&mut state, "The tower house");
    assert!(offers.iter().all(|o| kit.shows(&mut state, o)), "their own home is theirs to change");
    kit.click(&mut state, shared);
    assert_eq!(state.homes.dev_home, Some(false));
    assert!(picks(&state).is_empty() && !state.build.construction_structure_dirty);
}

/// THE ROOM SHARED WITH THE HOME BEHIND is built with one button and taken down with the other (engine/shared_room.rs does it). Neither is
/// there while another house is looked at, or for the home everyone starts with, in the Dev mode. In another house the card says which
/// house can have the room, and at a home with no other behind it that there is none to share one with.
#[test]
fn the_room_shared_with_the_home_behind_is_built_and_taken_down_with_a_button() {
    let kit = Kit::new(page);
    let mut state = at_home();
    let (build, down) = (t("home_outside.shared_build"), t("home_outside.shared_take_down"));
    assert_eq!(shared_room(&state), Some(Ok(false)));
    assert!(!kit.shows(&mut state, down), "there is none to take down");
    kit.click(&mut state, build);
    assert_eq!(state.homes.shared_room.take(), Some(true));
    assert!(!state.build.construction_structure_dirty, "the page itself changes nothing");
    kit.click(&mut state, "The barn house");
    assert!(!kit.shows(&mut state, build), "the barn house is only looked at");
    kit.click(&mut state, "The homestead");
    assert!(kit.shows(&mut state, build));
    state.prefs.settings.play_mode = crate::config::PlayMode::Dev;
    assert!(!kit.shows(&mut state, build), "nothing is built onto everyone's home");
    state.prefs.settings.play_mode = Default::default();

    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let rooms = humanity_ship::joined::Joined::load(&data).expect("data/homes/joined.ron");
    let ship = state.build.ship_structure.take().unwrap();
    let mut design = ship.home_design().unwrap();
    humanity_ship::joined::build(&mut design, &mut Default::default(), rooms.room_for(2).unwrap()).unwrap();
    state.build.ship_structure = Some(ship.ship_file().assemble(design, "r0-32-0").unwrap());
    assert_eq!(shared_room(&state), Some(Ok(true)));
    assert!(!kit.shows(&mut state, build), "it stands");
    kit.click(&mut state, down);
    assert_eq!(state.homes.shared_room, Some(false));

    let mut state = at_home();
    let ship = state.build.ship_structure.as_mut().unwrap();
    let home = ship.home_zone_index();
    ship.zones[home].body = HomeDesign::built_in_ref("homestead_tower").unwrap().body.clone();
    ship.zones[home].body.finishes = [(DESIGN_CHOICE.to_string(), "homestead_tower".to_string())].into();
    let Some(Err(why)) = shared_room(&state) else { panic!("the tower house has no room to share") };
    assert!(why.contains("The homestead"), "{why}");
    assert!(kit.shows(&mut state, &why) && !kit.shows(&mut state, build));

    let mut state = at_home_on("r0-11-1");
    assert_eq!(shared_room(&state), Some(Err(t("home_outside.shared_nobody_behind").to_string())), "no home lies behind this one");
    assert!(!kit.shows(&mut state, build));
}

/// A WIDE SCREEN'S DRAWING IS NO WIDER THAN THE GRAPHICS CARD TAKES (BUG-NEW): on a television the card's half is 1,260
/// points wide, 2,520 dots at two a point, and a headless screen takes 2,048.
#[test]
fn a_wide_screens_drawing_stays_inside_what_the_graphics_card_takes() {
    let mut kit = Kit::new(page);
    kit.size = egui::vec2(2700.0, 1440.0);
    assert!(kit.shows(&mut at_home(), t("home_outside.title")));
    let dots = with_kept(|k| k.picture.as_ref().map(|p| (p.0 .1, p.0 .2))).expect("the house is drawn");
    assert!(dots.0 <= 2048 && dots.0 > 1900, "{dots:?}");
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
