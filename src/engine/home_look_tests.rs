//! Looking round a copy of a home: what stands there, that nothing of it is kept, and that you come back to your own.

use super::*;
use crate::config::{stands_the_default_home, PlayMode};
use crate::engine::save_slot::{slot_ready, wanted};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_ship::ship_structure::ShipStructure;
use humanity_systems::persistence::live_save::{set_active_home, ActiveHome};

fn data() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// Your own home on a server, left for the example home.
pub(crate) fn looking() -> GuiState {
    let mut gui = GuiState::default();
    let starts = Starts::load(&data());
    let own = SaveSlot::Server { server: "https://a.example".into(), identity: "ab".repeat(32) };
    gui.player.save_slot = own.clone();
    gui.player.launcher_last_world = "server:here".into();
    let save = fresh_save(&data(), &starts, "homestead", "", "https://a.example", &Look { name: "Ada".into(), ..Default::default() });
    let back = Back { slot: own, save, at: glam::Vec3::new(1.0, 2.0, 3.0), pairing: "server:here".into(), solo: false };
    gui.homes.look.now = Some(Looking { copy: example(&data()).expect("the example can be shown"), theirs: false, n: 1, back });
    gui.world_people.copresence_solo = true;
    gui
}

/// THE EXAMPLE HOME IS WHOLE, AND THE VISITOR BRINGS NOTHING BUT THEIR LOOK: its house and machines stand, everything that
/// grows in it grows, every door is open, and the visitor's hands and errands are empty.
#[test]
fn the_example_home_stands_whole_and_the_visitor_brings_only_their_look() {
    let gui = looking();
    let slot = gui.homes.look.slot().expect("a copy is looked round");
    let look = Look { name: "Ada".into(), ..Default::default() };
    let (save, path) = held(&gui, Path::new("saves"), &data(), &slot, &look).expect("the copy's world");
    let home = save.home.as_ref().expect("the copy's home");
    assert!(home.design.body.has_a_house() && !home.machines.instances.is_empty() && !save.crops.is_empty(), "an empty home");
    assert!(home.design.body.walls.iter().flat_map(|w| &w.openings).all(|o| !o.is_locked()), "a door is locked");
    // Every bed and every tower of the example is planted (data/homes/example.ron): no place of any is left bare.
    let household = humanity_ship::machines::home_ron_path(&data(), "homestead", "");
    let food = humanity_systems::grow_machines::GrowFoodModel::load(&data()).expect("the plants load");
    let placed = humanity_systems::grow_machines::load_home(&household).expect("the household").all_instances();
    let bare = |id: &str, places: usize| save.crops.iter().filter(|c| c.tower_id.as_deref() == Some(id)).count() != places;
    let bare: Vec<&String> = placed.iter().filter(|m| m.zone.starts_with("home") && bare(&m.id, food.places(&m.machine).len())).map(|m| &m.id).collect();
    assert!(bare.is_empty(), "nothing grows, or not everywhere, in {bare:?}");
    assert!(save.inventory.is_empty() && save.placed_items.as_ref().is_some_and(|p| p.is_empty()), "things came along");
    assert!(save.quests.as_ref().is_some_and(|q| q.active_quests.is_empty()), "an errand came along");
    assert_eq!((save.character_name.as_str(), save.server.as_str()), ("Ada", ""));
    assert!(!path.exists());
    // And its house goes on the ship.
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship");
    let plot = ship.default_plot_of_kind(&home.design.kind).expect("a plot for it");
    ship.assemble(home.design.clone(), &plot).expect("the example goes on a plot");
}

/// EVERY HOME OF THE HOME PLANS PAGE CAN BE WALKED THROUGH (data/homes/plans.json): its own house, the garden its picture
/// shows, and all the things and all the crops of the first one.
#[test]
fn every_home_of_the_plans_page_can_be_walked_through() {
    let plans = crate::gui::pages::home_plans::load(&data()).plans;
    let first = example(&data()).expect("the example");
    let things = |c: &HomeCopy| c.machines.instances.len() + c.machines.arrays.iter().map(|a| (a.rows * a.cols) as usize).sum::<usize>();
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship");
    for p in &plans {
        let copy = plan(&data(), &p.design).unwrap_or_else(|e| panic!("{}: {e}", p.design));
        assert_eq!(copy.name, i18n::t_dyn(&p.name));
        assert_eq!((things(&copy), copy.crops.len()), (things(&first), first.crops.len()), "{}: all of it came along", p.design);
        assert_eq!(copy.design.body.finishes.get(GARDEN_CHOICE), Some(&p.garden), "{}", p.design);
        let plot = ship.default_plot_of_kind(&copy.design.kind).expect("a plot for it");
        let stands = ship.clone().assemble(copy.design, &plot).unwrap_or_else(|e| panic!("{}: {e}", p.design));
        let gardens = crate::engine::plot_gardens::plot_plans(&stands, &data());
        assert!(gardens.get(&plot).is_some_and(|g| g.iter().any(|(id, _)| *id == p.garden)), "{}: its garden is {:?}", p.design, gardens.get(&plot));
    }
    assert!(plan(&data(), "no_such_house").is_err());
}

/// NOTHING DONE IN A COPY IS WRITTEN: with a copy live, a save writes no file.
///
/// The same call with your own home live does write one, so the check can fail.
///
/// RED 2026-12-25 with a copy of a home says it is saved.
#[test]
fn a_copy_looked_round_is_never_written() {
    let dir = std::env::temp_dir().join(format!("hos_home_look_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut world = hecs::World::new();
    crate::save_load::spawn_player_of_start(&mut world, Starts::load(&data()).default_start());
    let store = DataStore::new();
    let mut written = |slot: SaveSlot| {
        let path = slot_path(&dir, &slot);
        set_active_home(ActiveHome { slot, path: path.clone(), ..ActiveHome::offline() });
        // Nor does the game hear that it was: what waits for a save (engine/giving.rs) waits on.
        let said = crate::save_load::save_active_home(&mut world, &[], &store, true, None);
        assert_eq!(said, path.exists(), "it says what it did");
        said
    };
    assert!(!written(SaveSlot::Shown { n: 7 }), "a copy was written to disk");
    assert!(written(SaveSlot::Offline), "your own home was not");
    set_active_home(ActiveHome::offline());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A COPY STANDS BY ITSELF beside the town centre: no other home round it, near or far, the parks and shared places all there;
/// back in your own world the others stand again.
#[test]
fn a_copy_stands_by_itself_on_the_ring() {
    use humanity_ship::ring_plots::shared_cell_plot;
    let mut ship = ShipStructure::load_and_assemble_shipped(&data(), None).expect("the ship");
    let standing = |s: &ShipStructure| {
        let (shared, homes): (Vec<_>, Vec<_>) = s.standing_neighbours().into_iter().map(|p| p.id.clone()).partition(|id| shared_cell_plot(id).is_some());
        (shared, homes)
    };
    let was = standing(&ship);
    assert!(!was.0.is_empty() && !was.1.is_empty());
    homes_round(&mut ship, &SaveSlot::Shown { n: 1 }, &data());
    assert_eq!(standing(&ship), (was.0.clone(), Vec::new()));
    // The next home is built on this same ship (save_slot::build_home).
    homes_round(&mut ship, &SaveSlot::Offline, &data());
    assert_eq!(standing(&ship), was);

    let mut gui = looking();
    assert!(by_itself(&gui));
    leave(&mut gui, true);
    assert!(!by_itself(&gui));
}

/// WHILE YOU LOOK, the copy goes before the world picked, the shared world is not joined, and nothing built there is the
/// home everyone starts with, in the Dev mode too. Back again, your own world is the one you left, as you left it.
#[test]
fn a_copy_goes_before_your_own_world_until_you_go_back() {
    let mut gui = looking();
    let own = gui.player.save_slot.clone();
    gui.prefs.settings.play_mode = PlayMode::Dev;
    gui.prefs.settings.dev_own_home = false;
    assert!(stands_the_default_home(&gui));
    let shown = SaveSlot::Shown { n: 1 };
    assert_eq!(wanted(&gui), shown);
    gui.player.save_slot = shown.clone(); // the copy stands
    assert!(!slot_ready(&gui), "the shared world would be joined from a copy");
    assert!(!stands_the_default_home(&gui) && !crate::config::authors_data_files(&gui), "building in a copy would write the shared home");

    leave(&mut gui, false);
    assert_eq!(wanted(&gui), shown, "it ended by itself");
    leave(&mut gui, true);
    assert!(gui.homes.look.slot().is_none() && !gui.world_people.copresence_solo, "you left the shared world for good");
    let (save, _) = held(&gui, Path::new("saves"), &data(), &own, &Look::default()).expect("the world you left");
    assert_eq!((save.server.as_str(), save.character_name.as_str()), ("https://a.example", "Ada"));
    assert!(held(&gui, Path::new("saves"), &data(), &SaveSlot::Offline, &Look::default()).is_none(), "another world is read from disk");

    // Another world picked while looking: out of the copy into that one, never back into the first.
    let mut gui = looking();
    gui.player.launcher_last_world = "home:Mine".into();
    leave(&mut gui, false);
    assert!(gui.homes.look.now.is_none() && gui.homes.look.returning.is_none() && gui.world_people.copresence_solo);
}

/// BACK TO WHERE YOU STOOD: the engine with no window and the frame's own walk. A person walks across their garden and opens the
/// example; back again they stand where they had walked to, not where their body last appeared (walking moves the eye and leaves
/// the body's own place behind, BUG-664). The copy's house itself is not built here: that needs a graphics card.
#[test]
fn going_back_stands_you_where_you_had_walked_to() {
    use crate::engine::creature_ground::player_eye;
    use humanity_core::ecs::components::{Controllable, Transform};
    let mut s = crate::engine::sim_verbs::Session::boot(&data()).expect("the homestead entered with no GPU");
    let say = |s: &mut crate::engine::sim_verbs::Session, verbs: &str| {
        let (r, _) = s.handle(&format!("{{\"do\":\"verbs\",\"verbs\":{verbs}}}"));
        assert_eq!(r["ok"], true, "{r}");
    };
    let apart = |a: glam::Vec3, b: glam::Vec3| glam::Vec2::new(a.x - b.x, a.z - b.z).length();

    let appeared = glam::Vec3::new(31.5, 1.7, 28.0);
    say(&mut s, r#"{"walk":"1","cam":"31.5,1.7,28.0,0,0"}"#);
    say(&mut s, r#"{"hold":"forward","hold_s":"1.0"}"#);
    s.step_for(1.5);
    let stood = player_eye(&s.state);
    assert!(apart(stood, appeared) > 1.0, "the test means nothing unless they walked: from {appeared} to {stood}");
    let body = s.state.game_world.world.query::<(&Transform, &Controllable)>().iter().next().map(|(t, _)| t.position).expect("a player");
    assert!(apart(body, appeared) < 0.1, "nor unless the body's own place stayed behind: {body}");

    open(&mut s.state, example(&data()).unwrap(), false).expect("the example opens");
    // Somewhere else in the copy.
    say(&mut s, r#"{"cam":"30.4,1.7,37.0,0,0"}"#);
    s.step_for(0.1);
    assert!(apart(player_eye(&s.state), stood) > 5.0);

    leave(&mut s.state.gui_state, true);
    let own = s.state.gui_state.player.save_slot.clone();
    settled(&mut s.state, &own);
    s.step_for(0.5);
    let back = player_eye(&s.state);
    assert!(apart(back, stood) < 0.3 && (back.y - stood.y).abs() < 0.3, "back at {back}, having stood at {stood}");
    assert!(s.state.gui_state.homes.look.returning.is_none(), "once");
    s.finish();
}

/// POSTING A COPY SENDS NOTHING BY ITSELF: its file is written with nothing of yours in it, every screen in the home is dark
/// for a while before the picture is taken, and then the Files page's own form opens with the two, the picture as the cover
/// and #showcase ticked, waiting for you.
#[test]
fn a_copy_to_post_waits_in_the_form_with_a_picture_of_dark_screens() {
    crate::config::keep_saves_off_disk();
    let mut gui = looking();
    let waiting = crate::net::file_clean::posted_homes_dir();
    assert!(!gui.homes.look.screens_dark() && picture_due(&mut gui.homes.look).is_none(), "nobody asked for a picture");
    post(&mut gui).expect("your own copy can be posted");
    let mut frames = 0;
    let picture = loop {
        assert!(gui.homes.look.screens_dark(), "a screen is lit in the picture");
        frames += 1;
        if let Some(path) = picture_due(&mut gui.homes.look) {
            break path;
        }
        assert!(frames < 1_000, "the picture is never taken");
    };
    assert!(frames >= 30, "taken after {frames} frames: what the screens showed is still in it");
    assert!(gui.homes.look.screens_dark() && picture_due(&mut gui.homes.look).is_none(), "one picture, and dark until it is written");

    let home = gui.homes.look.post.as_ref().unwrap().home.clone();
    // It waits beside the person's messages, never in the game's data folder, which can be committed with the source.
    assert_eq!(waiting.parent(), humanity_core::storage::messages_dir().parent());
    assert!(home.starts_with(&waiting) && picture.starts_with(&waiting), "{home:?} {picture:?}");
    let written = std::fs::read(&home).expect("the copy's file");
    assert_eq!(HomeCopy::read(&written).expect("it is a home").to_bytes(), written);
    // What the file is called is seen by whoever downloads it: no moment, no name.
    assert_eq!(home.file_name().unwrap().to_str().unwrap(), "Home.home");

    std::fs::write(&picture, b"a picture").unwrap();
    assert!(!pictured(&mut gui, Path::new("another.png"), &Ok(())), "a picture taken with F12 is not the card's");
    assert!(pictured(&mut gui, &picture, &Ok(())));
    assert!(!gui.homes.look.screens_dark());
    assert_eq!(gui.shell.active_page, crate::gui::GuiPage::Files);
    let form = gui.tools.files.form.as_ref().expect("the form is open");
    assert_eq!((form.file().0, form.title.as_str()), ("Home.home", "A home to walk through"), "the card says more than a file's name");
    let roles: Vec<_> = form.more.iter().map(|m| (m.name.as_str(), m.role)).collect();
    assert_eq!(roles, [("Home.png", crate::gui::pages::files::api_items::FileRole::Cover)]);
    assert!(form.post_on && form.post_to == "showcase" && !form.sending);

    // No picture is no reason to stop; and a home somebody else posted is not yours to post.
    post(&mut gui).unwrap();
    while picture_due(&mut gui.homes.look).is_none() {}
    let picture = gui.homes.look.post.as_ref().unwrap().picture.clone();
    assert!(pictured(&mut gui, &picture, &Err("the disk is full".into())));
    assert!(gui.tools.files.form.as_ref().is_some_and(|f| f.more.is_empty()));
    gui.homes.look.now.as_mut().unwrap().theirs = true;
    assert!(post(&mut gui).is_err() && gui.homes.look.post.is_none());
    // Under the protected setup nobody posts their home: no file is written, and no picture is taken.
    gui.homes.look.now.as_mut().unwrap().theirs = false;
    gui.chat.protected.setup.on = true;
    let files = || std::fs::read_dir(&waiting).unwrap().count();
    let before = files();
    assert!(post(&mut gui).is_err() && gui.homes.look.post.is_none() && files() == before);
    gui.chat.protected.setup.on = false;
    // Going back puts the lights on again.
    gui.homes.look.now.as_mut().unwrap().theirs = false;
    post(&mut gui).unwrap();
    leave(&mut gui, true);
    assert!(!gui.homes.look.screens_dark());
}

/// A POSTED HOME WAITS FOR THE WORLD IT GOES INTO, and one that does not come says so without waiting.
#[test]
fn a_posted_home_opens_when_it_is_here_and_the_world_stands() {
    let coming = || {
        let (send, from) = std::sync::mpsc::channel();
        (send, HomeLook { coming: Some(crate::gui::home_look::Coming { from, here: None }), ..Default::default() })
    };
    let (send, mut look) = coming();
    assert!(arrived(&mut look, true).is_none() && look.coming.is_some(), "it is not here yet");
    send.send(example(&data()).map(|c| c.called("The blue house"))).unwrap();
    assert!(arrived(&mut look, false).is_none() && look.coming.is_some(), "the world does not stand yet");
    assert_eq!(arrived(&mut look, true).expect("both are there").expect("a home").name, "The blue house");
    assert!(look.coming.is_none() && arrived(&mut look, true).is_none(), "it opens once");

    let (send, mut look) = coming();
    send.send(Err("no line".into())).unwrap();
    assert_eq!(arrived(&mut look, false).and_then(Result::err).as_deref(), Some("no line"));
    let (send, mut look) = coming();
    drop(send);
    assert!(arrived(&mut look, false).is_some_and(|c| c.is_err()), "its thread is gone and nothing will come");
}

/// THE ROOMS CLOSED TO VISITORS ARE SAVED WITH THE HOME, and come back with it: the whole save, and one of the character alone.
#[test]
fn the_rooms_closed_to_visitors_are_there_again_after_a_restart() {
    let dir = std::env::temp_dir().join(format!("humanity_closed_rooms_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("home.json");
    let chosen: std::collections::BTreeMap<String, bool> = [("room-wet".to_string(), false), ("room-command".to_string(), true)].into();
    let restarted = |progress: bool| {
        let mut world = hecs::World::new();
        crate::save_load::spawn_player_of_start(&mut world, Starts::load(&data()).default_start());
        let (mut data_store, mut gui) = (DataStore::new(), GuiState::default());
        let save = humanity_systems::persistence::load_world(&path).expect("the save");
        crate::save_load::put_save_on_world(&mut world, &mut data_store, &mut gui, &data(), &save, progress);
        assert_eq!(crate::save_load::closed_to_visitors(&data_store), Some(&gui.homes.closed_to_visitors), "the page and the save hold the same");
        gui.homes.closed_to_visitors
    };
    let mut world = hecs::World::new();
    crate::save_load::spawn_player_of_start(&mut world, Starts::load(&data()).default_start());
    let mut store = DataStore::new();
    crate::save_load::put_closed_to_visitors(&mut store, chosen.clone());
    crate::save_load::save_home_at(&path, &world, &[], &store, true, None);
    assert_eq!((restarted(true), restarted(false)), (chosen.clone(), chosen.clone()));
    // The character alone, saved over it with one more room closed; and a game that never heard of the list keeps the file's.
    let more = chosen.into_iter().chain([("room-cool".to_string(), true)]).collect::<std::collections::BTreeMap<_, _>>();
    crate::save_load::put_closed_to_visitors(&mut store, more.clone());
    crate::save_load::save_home_at(&path, &world, &[], &store, false, None);
    crate::save_load::save_home_at(&path, &world, &[], &DataStore::new(), true, None);
    assert_eq!(restarted(true), more);
    let _ = std::fs::remove_dir_all(&dir);
}

/// THE COPY DOES NOT SAY WHERE THE HOME IS: the same house on two plots of the ship, one across the ring from the other,
/// makes the same copy to the byte, and neither plot's name is in it.
#[test]
fn the_same_home_on_two_plots_makes_the_same_copy() {
    let ship = ShipStructure::load_ship_file(&data()).expect("the ship");
    let design = HomeDesign::built_in("homestead").expect("the homestead");
    let kind = design.kind.clone();
    let homes: Vec<&str> = ship.plots.iter().filter(|p| p.kind == kind).map(|p| p.id.as_str()).collect();
    let (here, there) = (homes[0].to_string(), homes[homes.len() / 2].to_string());
    let starts = Starts::load(&data());
    let start = starts.default_start();
    let path = humanity_ship::machines::home_ron_path(&data(), &start.id, &start.households[0].id);
    let machines = humanity_systems::grow_machines::load_home(&path).expect("the household");
    let copy = |plot: &str| {
        let ship = ship.clone().assemble(design.clone(), plot).expect("it goes on the plot");
        let home = crate::engine::own_home::capture(Some(&ship), Some(&machines)).expect("a home stands there");
        String::from_utf8(HomeCopy::of("", &start.id, &home, &[]).expect("a copy").to_bytes()).unwrap()
    };
    let (one, two) = (copy(&here), copy(&there));
    assert_eq!(one, two, "the copy tells {here} from {there}");
    assert!(!one.contains(&here) && !one.contains(&there));
}
