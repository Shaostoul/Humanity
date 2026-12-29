// Child of engine/world_hold.rs (BUG-253). Headless: a home whose garden would announce (a tomato
// flowering in an indoor tower, nothing to pollinate it), its FarmingSystem in a SystemRunner,
// ticked frame by frame through the same `tick` and `take_notices` lib.rs calls, and the toasts
// drawn into an egui context with no window after each frame, as the game draws them.

use std::sync::Mutex;

use humanity_core::ecs::components::{CropInstance, CropPollination, Irrigator};
use humanity_core::ecs::systems::SystemRunner;
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::farming::fixtures::gardening::{make_store, set_garden_speed};
use humanity_systems::farming::FarmingSystem;

use super::{take_notices, tick};
use crate::gui::theme::{load_theme, Theme};
use crate::gui::{GuiPage, GuiState};

/// What the flowering notice says (farming/pollination.rs `flowering_notice`).
const POLLEN: &str = "indoors nothing carries their pollen";

/// A home whose garden would announce: the irrigation on (so nothing is about thirst), and a
/// tomato in flower in the indoor tower "ntower_3" with no hive, device or hand to pollinate it,
/// at 100x garden speed.
fn home() -> (hecs::World, DataStore, SystemRunner, hecs::Entity) {
    let mut data = make_store();
    set_garden_speed(&data, 100.0);
    humanity_systems::notices::register(&mut data);
    let mut world = hecs::World::new();
    world.spawn((Irrigator,));
    let tomato = world.spawn((CropInstance {
        crop_def_id: "tomato".to_string(),
        growth_stage: "flower".to_string(),
        planted_at: 0.0,
        water_level: 1.0,
        health: 100.0,
        tower_id: Some("ntower_3".to_string()),
        tower_slot: Some(0),
        health_seconds: 0.0,
        growing_seconds: 0.0,
    },));
    let mut runner = SystemRunner::new();
    runner.register(FarmingSystem::new());
    (world, data, runner, tomato)
}

/// The game's frame, its world part: the systems through `tick`, their notices through
/// `take_notices`, and the toasts drawn (which is where a notice becomes a toast).
struct Frames {
    ctx: egui::Context,
    theme: Theme,
    world: hecs::World,
    data: DataStore,
    runner: SystemRunner,
    tomato: hecs::Entity,
}

impl Frames {
    fn new() -> Self {
        let (world, data, runner, tomato) = home();
        let theme = load_theme();
        let ctx = crate::gui::headless::context();
        theme.apply_to_egui(&ctx);
        Self { ctx, theme, world, data, runner, tomato }
    }

    fn run(&mut self, gui: &mut GuiState, world_loaded: bool, n: usize) {
        for _ in 0..n {
            tick(&mut self.runner, &mut self.world, &self.data, gui, world_loaded, 1.0);
            take_notices(&self.data, gui);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2560.0, 1440.0))),
                ..Default::default()
            };
            let theme = &self.theme;
            let _ = self.ctx.run_pass(input, |ctx| crate::gui::widgets::draw_toasts(ctx, theme, gui));
        }
    }

    /// The garden days the tomato has spent in flower: the world's time, as the crop keeps it.
    fn flowering_days(&self) -> f64 {
        self.world.get::<&CropPollination>(self.tomato).map(|r| r.flowering_days).unwrap_or(0.0)
    }
}

fn toasts_saying(gui: &GuiState, words: &str) -> usize {
    gui.shell.toasts.iter().filter(|t| t.text.contains(words)).count()
}

/// NOTHING OF A WORLD RUNS OR SPEAKS BEFORE ENTER (BUG-253): the app open on a page with the home
/// loaded at startup, then Play's picker open over the loaded world, raise no toast and grow
/// nothing (the tomato spends no time in flower); Enter shows the garden's notice, once, and the
/// world's time runs from then.
///
/// Seen red 2026-11-06 with `tick` and `take_notices` as lib.rs ran the frame before (the systems
/// ticked by the frame's time whatever the person was doing, their notices pushed straight to the
/// toasts): "on the dashboard before Play, no garden toast: 1 shown".
#[test]
fn the_picker_open_over_a_home_whose_garden_would_announce_raises_no_toast_until_enter() {
    let mut f = Frames::new();
    let mut gui = GuiState::default();

    // The app open on its first page, the home put on the world at startup, no 3D world yet.
    gui.shell.active_page = GuiPage::Humanity;
    f.run(&mut gui, false, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 0, "on the dashboard before Play, no garden toast: {} shown", toasts_saying(&gui, POLLEN));
    assert!(!gui.world.world_running, "the world is held before the person enters it");

    // Play: the 3D world loads behind the picker (Who / Where), which is open over it.
    gui.shell.active_page = GuiPage::None;
    gui.build.showroom_active = true;
    gui.build.showroom_mode = 0;
    f.run(&mut gui, true, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 0, "with the picker open, no garden toast: {:?}", gui.shell.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
    assert!(gui.chat.held_world_notices.iter().any(|n| n.contains(POLLEN)), "the garden's notice waits for the world: {:?}", gui.chat.held_world_notices);
    assert_eq!(f.flowering_days(), 0.0, "no time passed for the garden before Enter");

    // The picker's Edit look is still the picker: held.
    gui.build.showroom_mode = 1;
    gui.build.showroom_return_to_picker = true;
    f.run(&mut gui, true, 5);
    assert_eq!(toasts_saying(&gui, POLLEN), 0, "in the picker's Edit look, no garden toast");
    gui.build.showroom_mode = 0;
    gui.build.showroom_return_to_picker = false;

    // Enter: the pairing committed, the picker closed (lib.rs's showroom_confirm).
    gui.build.showroom_active = false;
    f.run(&mut gui, true, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 1, "Enter shows the garden's notice once: {:?}", gui.shell.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
    assert!(gui.world.world_entered && gui.world.world_running, "the world runs once entered");
    assert!(gui.chat.held_world_notices.is_empty(), "nothing is left waiting");
    assert!(f.flowering_days() > 0.0, "the garden's time runs once the world is entered");

    // A page over the world after entering does not stop it (as it never has): Play.
    gui.shell.active_page = GuiPage::Avatar;
    let before = f.flowering_days();
    f.run(&mut gui, true, 5);
    assert!(f.flowering_days() > before, "a page over an entered world leaves it running");
}

/// A COPY OF A HOME SAYS NOTHING (2026-12-25, seen in the game: "15 of your beds and towers are flowering", of an example home's
/// garden): the garden that announces at home is silent while a copy is looked round, and holds nothing back to say afterwards.
#[test]
fn the_garden_of_a_copy_looked_round_says_nothing() {
    for (mut gui, says) in [(GuiState::default(), 1), (crate::engine::home_look::tests::looking(), 0)] {
        let mut f = Frames::new();
        gui.shell.active_page = GuiPage::None;
        f.run(&mut gui, true, 30);
        assert!(gui.world.world_running && f.flowering_days() > 0.0, "the garden grows in both");
        assert_eq!(toasts_saying(&gui, POLLEN), says, "{:?}", gui.shell.toasts.iter().map(|t| &t.text).collect::<Vec<_>>());
        assert!(gui.chat.held_world_notices.is_empty(), "{:?}", gui.chat.held_world_notices);
    }
}

/// A save put on the world while it is held (the picker's preview of another character) drops
/// what the world before it said while held, and its own "while you were away" waits for Enter
/// too: the person hears about the world they enter, not the one the picker showed first.
///
/// Seen red 2026-11-06 with `after_resume` pushing its notice straight to the toasts as before:
/// "the away notice waits for Enter: pending [\"While you were away ...\"]".
#[test]
fn a_load_while_held_drops_the_old_worlds_notices_and_its_own_waits() {
    let mut gui = GuiState::default();
    gui.shell.active_page = GuiPage::None;
    gui.build.showroom_active = true;
    assert!(!gui.note_world_frame(true), "the picker holds the world");
    gui.world_notice("The old world's beds are flowering.".to_string());
    let save = humanity_systems::persistence::WorldSave::new_offline("t", "homestead");
    let r = crate::save_load::Resumed { away_secs: 3600.0, crops_aged: 3, ..Default::default() };
    crate::save_load::after_resume(&mut gui, &save, &r);
    assert!(gui.shell.pending_notices.is_empty(), "the away notice waits for Enter: pending {:?}", gui.shell.pending_notices);
    assert!(!gui.chat.held_world_notices.iter().any(|n| n.contains("old world")), "the old world's line is dropped: {:?}", gui.chat.held_world_notices);
    assert!(gui.chat.held_world_notices.iter().any(|n| n.starts_with("While you were away")), "the load's own line waits: {:?}", gui.chat.held_world_notices);
    gui.build.showroom_active = false;
    assert!(gui.note_world_frame(true), "Enter runs the world");
    assert!(gui.shell.pending_notices.iter().any(|n| n.starts_with("While you were away")), "and shows what waited: {:?}", gui.shell.pending_notices);
}

/// A REPLY TO A PAGE'S PRESS IS SHOWN AT ONCE ON THE PICKER, WHILE THE WORLD'S OWN LINE WAITS
/// (BUG-258): the home of the test above, with a stove that has no power and a backpack with an egg
/// in it. On Play's picker, before Enter, the garden's flowering line is held (BUG-253's rule: the
/// world does not speak before Enter); the person presses Fry (a recipe at the stove) on a page, and
/// the crafting system's answer ("Fry: ... no power") is a toast on that very frame, the garden's
/// line still held, still not a toast. Enter then shows the garden's line once.
///
/// Seen red 2026-11-06 with the crafting system writing its refusal on the world's channel as
/// before (`crate::notices::world` in place of `reply` at crafting/mod.rs's unpowered station):
/// "the craft's answer is a toast at once, on the picker: toasts [], held [\"The tomato plants in
/// ntower 3 are flowering, ...\", \"Fry: the stove has no power\"]".
#[test]
fn on_the_picker_a_craft_at_an_unpowered_station_answers_at_once_while_the_garden_waits() {
    use humanity_core::ecs::components::{Controllable, MachineType, PowerConsumer, StationLoad};
    use humanity_systems::crafting::{CraftingSystem, RecipeRegistry};
    use humanity_systems::inventory::Inventory;
    let mut f = Frames::new();
    let recipes = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description\n\
                   fry,Fry,cooking,egg_0:1,fried_egg_0:1,2,stove_0,,0,test\n";
    f.data.insert("recipe_registry", RecipeRegistry::from_csv(recipes.as_bytes()).unwrap());
    f.data.insert("craft_request", Mutex::new(Option::<String>::None));
    f.data.insert("cheat_stock_materials", Mutex::new(false));
    f.runner.register(CraftingSystem::new());
    let mut pack = Inventory::new(16);
    pack.add_item("egg_0", 3, 12);
    f.world.spawn((pack, Controllable));
    f.world.spawn((MachineType("stove".into()), StationLoad { active_watts: 1200.0, idle_watts: 0.0 }, PowerConsumer { draw_watts: 0.0, priority: 2, enabled: false }));

    // Play's picker is open over the loaded world: the garden's line waits.
    let mut gui = GuiState::default();
    gui.shell.active_page = GuiPage::None;
    gui.build.showroom_active = true;
    gui.build.showroom_mode = 0;
    f.run(&mut gui, true, 10);
    assert!(gui.chat.held_world_notices.iter().any(|n| n.contains(POLLEN)), "the garden's line waits for Enter: {:?}", gui.chat.held_world_notices);

    // Fry, pressed on a page: one frame later its answer is a toast, and the garden still waits.
    *f.data.get::<Mutex<Option<String>>>("craft_request").unwrap().lock().unwrap() = Some("fry".into());
    f.run(&mut gui, true, 1);
    let toasts: Vec<&String> = gui.shell.toasts.iter().map(|t| &t.text).collect();
    assert!(
        toasts.iter().any(|t| t.starts_with("Fry:") && t.contains("no power")),
        "the craft's answer is a toast at once, on the picker: toasts {toasts:?}, held {:?}",
        gui.chat.held_world_notices
    );
    assert_eq!(toasts_saying(&gui, POLLEN), 0, "the garden's line is still not a toast: {toasts:?}");
    assert!(gui.chat.held_world_notices.iter().any(|n| n.contains(POLLEN)), "and still waits: {:?}", gui.chat.held_world_notices);
    assert!(!gui.chat.held_world_notices.iter().any(|n| n.starts_with("Fry:")), "the answer is not held: {:?}", gui.chat.held_world_notices);

    // Enter: the garden's line, once.
    gui.build.showroom_active = false;
    f.run(&mut gui, true, 5);
    assert_eq!(toasts_saying(&gui, POLLEN), 1, "Enter shows the garden's line once");
}

/// The shipped ship with the home put away, as it stands for a guest.
fn a_ship_without_my_home() -> humanity_ship::ship_structure::ShipStructure {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, None).expect("the ship loads");
    ship.put_home_away().expect("a home can be put away")
}

/// A GUEST HEARS NOTHING OF A HOME THEY DO NOT HAVE (operator, 2026-12-27: "Our main focus is getting the mmo test without home
/// claiming up and running"; a brand-new person on a server whose homes are closed was told "7 of your beds and towers are
/// flowering"). On the way in nobody knows yet whether a home of theirs stands aboard, so the garden's line waits for the server's
/// answer: to a guest it is never said, to somebody whose home stands there it is said once, and somebody who plays alone or
/// without a server waits for nobody.
#[test]
fn a_guest_hears_nothing_of_a_home_they_do_not_have() {
    // In the world, connected, the server's answer to the join not here yet.
    let entering = || {
        let mut gui = GuiState::default();
        gui.shell.active_page = GuiPage::None;
        gui.chat.ws_client = Some(crate::net::ws_client::WsClient::recording().0);
        gui
    };
    let said = |gui: &GuiState| gui.shell.toasts.iter().map(|t| t.text.clone()).collect::<Vec<_>>();

    // A guest: their home is put away with the welcome.
    let mut f = Frames::new();
    let mut gui = entering();
    f.run(&mut gui, true, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 0, "before the server's answer the garden waits: {:?}", said(&gui));
    assert!(gui.chat.held_world_notices.iter().any(|n| n.home && n.contains(POLLEN)), "it is held as the home's: {:?}", gui.chat.held_world_notices);
    gui.build.ship_structure = Some(a_ship_without_my_home());
    gui.homes.household.welcomed = true;
    f.run(&mut gui, true, 30);
    gui.home_notice("The feeder ran dry.".to_string());
    assert_eq!((toasts_saying(&gui, POLLEN), gui.chat.held_world_notices.len()), (0, 0), "a guest is told nothing: {:?}", said(&gui));
    assert!(!gui.shell.pending_notices.iter().any(|n| n.contains("feeder")), "not later either: {:?}", gui.shell.pending_notices);
    gui.world_notice("You were hit.".to_string());
    assert!(gui.shell.pending_notices.iter().any(|n| n.contains("hit")), "what the world itself says still reaches them");

    // A home of theirs aboard: the same line, once, when the server has answered.
    let mut f = Frames::new();
    let mut gui = entering();
    f.run(&mut gui, true, 30);
    gui.homes.household.welcomed = true;
    f.run(&mut gui, true, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 1, "at home it is said once: {:?}", said(&gui));

    // Alone by their own choice, with the connection there all the same.
    let mut f = Frames::new();
    let mut gui = entering();
    gui.world_people.copresence_solo = true;
    f.run(&mut gui, true, 30);
    assert_eq!(toasts_saying(&gui, POLLEN), 1, "playing alone waits for no server: {:?}", said(&gui));

    // A server that never answers: the wait has an end.
    let mut f = Frames::new();
    let mut gui = entering();
    f.run(&mut gui, true, 1);
    gui.world.home_asked_since = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(60));
    if gui.world.home_asked_since.is_some() {
        f.run(&mut gui, true, 30);
        assert_eq!(toasts_saying(&gui, POLLEN), 1, "a server that never answers does not silence the garden for good: {:?}", said(&gui));
    }
}

/// WHAT A GUEST READS OF A HOME (the same newcomer's screen): the power and battery lines in the corner go with the home, and
/// the Home page and Your home say they are a guest and why, not "In this world you live in a Homestead".
#[test]
fn a_guests_screen_and_home_page_do_not_speak_of_a_home() {
    let theme = load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    theme.apply_to_egui(&ctx);
    let mut gui = GuiState::default();
    gui.world.power_generation = 500.0;
    gui.world.power_consumption = 300.0;
    gui.world.power_battery_wh = 5_000.0;
    gui.world.power_battery_capacity_wh = 10_000.0;
    let hud = |ctx: &egui::Context, theme: &Theme, gui: &mut GuiState| crate::gui::pages::hud::draw(ctx, theme, gui, 0.0, glam::Mat4::IDENTITY, glam::Vec3::ZERO);
    let screens: [(&str, &dyn Fn(&egui::Context, &Theme, &mut GuiState)); 3] =
        [("the HUD", &hud), ("Home", &crate::gui::pages::homes::draw), ("Your home", &crate::gui::pages::your_home::draw)];
    // The screens that show `words`, each read on its second frame (egui's first is its sizing pass).
    let see = |gui: &mut GuiState, words: &str| {
        let mut on = Vec::new();
        for (name, draw) in screens {
            let mut shapes = Vec::new();
            for _ in 0..2 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2400.0))),
                    ..Default::default()
                };
                shapes = ctx.run_pass(input, |ctx| draw(ctx, &theme, gui)).shapes;
            }
            if crate::gui::screen_surface::find_text_in_shapes(&shapes, words).is_some() {
                on.push(name);
            }
        }
        on
    };
    for (words, on) in [("Power: gen 500W", "the HUD"), ("Battery: 50%", "the HUD"), ("you live in", "Home")] {
        assert_eq!(see(&mut gui, words), [on], "at home {words:?} is shown");
    }

    gui.build.ship_structure = Some(a_ship_without_my_home());
    gui.world_people.copresence_active = true;
    gui.homes.household.welcomed = true;
    gui.homes.household.not_open = true;
    for words in ["Power: gen", "Battery: 50%", "you live in", "none free"] {
        assert_eq!(see(&mut gui, words), Vec::<&str>::new(), "a guest is shown {words:?}");
    }
    assert_eq!(see(&mut gui, "homes on this server are not open yet"), ["Home", "Your home"], "both say why a guest has none");
}
