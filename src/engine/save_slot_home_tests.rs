//! The swap and the home (ship homes increment 6, lane 2A): the home a save's start builds, and on
//! which plot; the join waiting for the server's own save; the look crossing at every entry; and a
//! home chosen on a server's card.

use super::*;
use crate::engine::home_plot::{add_join_fields, join_step, JoinGate, JoinStep};
use humanity_ship::starts::{HeldHome, HomeAnswer};

fn data_dir() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The DataStore a load reads, as the save half's tests build it.
fn data_store() -> humanity_core::hot_reload::data_store::DataStore {
    let mut data = humanity_core::hot_reload::data_store::DataStore::new();
    data.insert("auto_mine_order", std::sync::Mutex::new(Option::<String>::None));
    humanity_systems::crafting::register(&mut data);
    humanity_systems::livestock::register(&mut data);
    data
}

fn server(url: &str) -> SaveSlot {
    SaveSlot::Server { server: crate::gui::pages::chat::norm_server_url(url), identity: "ab".repeat(32) }
}

fn plot_of(ship: &ShipStructure) -> Option<String> {
    ship.home_plot().map(|p| p.id.clone())
}

/// A SERVER'S HOME IS THE SHIPPED DESIGN, NEVER THE DISK FILE (plan 3.7). Everyone on a server
/// draws your home there as the design shipped with the app (crates/humanity-ship/src/neighbours.rs), and an
/// offline Dev session can rewrite data/homes/homestead.ron; so outside the Dev mode a server's save
/// builds the shipped design whatever that file holds, while your own home builds the file's
/// (here with one wall more than the shipped one), and the Dev mode builds the file it authors.
///
/// Seen red 2026-10-12 with `design_of` reading `HomeDesign::load` for every save: "a server's home
/// was built from the disk file: 1 walls more than the shipped homestead".
///
/// The test's data folder holds the generated ship's files since 2026-12-18 (the seed ship's file
/// before).
#[test]
fn a_server_home_is_the_shipped_design_never_the_disk_file() {
    let repo = data_dir();
    let dir = humanity_core::test_temp::path("server_home_shipped_design");
    humanity_ship::ring_plots::copy_world_ship_files(&repo, &dir).expect("the world ship's files are copied");
    let shipped = HomeDesign::built_in("homestead").expect("the homestead is built in");
    let mut edited = shipped.clone();
    let mut wall = edited.body.walls.first().cloned().expect("the homestead has walls");
    wall.a = (10.0, 10.0);
    wall.b = (20.0, 10.0);
    edited.body.walls.push(wall);
    edited.save(&dir.join("homes").join("homestead.ron")).unwrap();
    let starts = Starts::load(&repo);
    let file = ShipStructure::load_ship_file(&dir).expect("the ship file loads");
    let walls = |ship: &ShipStructure| ship.home_design().expect("a home").body.walls.len();
    let shipped_walls = shipped.body.walls.len();

    let on_server = home_for(file.clone(), &dir, &starts, "homestead", "solo", None, None, false, &server("https://a.example"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        walls(&on_server),
        shipped_walls,
        "a server's home was built from the disk file: {} walls more than the shipped homestead",
        walls(&on_server) as i64 - shipped_walls as i64
    );
    let own_home = home_for(file.clone(), &dir, &starts, "homestead", "solo", None, None, false, &SaveSlot::Offline).unwrap();
    assert_eq!(walls(&own_home), shipped_walls + 1, "your own home is the design file's");
    let dev = home_for(file, &dir, &starts, "homestead", "solo", None, None, true, &server("https://a.example")).unwrap();
    assert_eq!(walls(&dev), shipped_walls + 1, "the Dev mode builds the file it authors, on a server too");
}

/// A SAVE OF ANOTHER KIND BUILDS THAT KIND ON ITS PLOT, AND A HOMESTEAD SAVE A HOMESTEAD (plan
/// 3.7): the plot is the one the save stands on when it is of the start's kind on this ship, else
/// the ship's first plot of that kind; the design is the start's; and the character's own design of
/// another kind is never put on it.
///
/// Seen red 2026-10-12 with `home_for` building every save as the default start (`start_row`
/// answering the default whatever was asked): "the cabin save's home: Some(\"r0-32-0\") a homestead".
///
/// The other kind was the Cabin on the seed ship's cabin plots c1 to c16 until they were deleted
/// on 2026-12-18; since, a second kind made for the test (`second_kind`) on the generated ship's
/// last four plots, its design read from a data folder of the test's own: a save of your own home,
/// because a server builds only a design built into the app, and the second kind is not (that rule
/// is `a_server_home_is_the_shipped_design_never_the_disk_file`'s).
#[test]
fn a_save_of_another_kind_builds_that_kind_on_its_plot_and_a_homestead_save_a_homestead() {
    let dir = second_kind::data_dir("builds_its_kind");
    let starts = second_kind::starts(&data_dir());
    let file = second_kind::ship(&dir, 4);
    let other = second_kind::KIND;
    let theirs: Vec<String> = file.plots.iter().filter(|p| p.kind == other).map(|p| p.id.clone()).collect();
    let first_homestead = file.default_plot_of_kind("homestead").expect("the ship has homestead plots");
    let (first, second) = (theirs[0].clone(), theirs[1].clone());
    let slot = SaveSlot::Offline;
    let at_second = place_on(Some(&file), &second);
    let build = |start: &str, place: Option<&ShipPlace>, own: Option<&SavedHome>| {
        home_for(file.clone(), &dir, &starts, start, "", place, own, false, &slot).unwrap_or_else(|e| panic!("{e}"))
    };
    let kind = |s: &ShipStructure| s.home_design().map(|d| d.kind).unwrap_or_default();

    let built = build(other, at_second.as_ref(), None);
    assert_eq!((plot_of(&built), kind(&built)), (Some(second.clone()), other.to_string()), "the {other} save's home: {:?} a {}", plot_of(&built), kind(&built));
    let no_place = build(other, None, None);
    assert_eq!(plot_of(&no_place), file.default_plot_of_kind(other), "a save with no place yet: the ship's first plot of its kind");
    assert!(theirs.contains(&plot_of(&no_place).unwrap_or_default()), "and that plot is of its kind");
    let homestead = build("homestead", None, None);
    assert_eq!((plot_of(&homestead), kind(&homestead).as_str()), (Some(first_homestead.clone()), "homestead"));
    // Another kind's place is no homestead's: the homestead save builds on its own kind's plot.
    let mismatched = build("homestead", at_second.as_ref(), None);
    assert_eq!(plot_of(&mismatched), Some(first_homestead), "a homestead was put on a {other} plot");
    // A place taken on another ship is not trusted.
    let elsewhere = ShipPlace { ship_id: file.id.clone(), ship_hash: "0123456789abcdef".into(), plot: second.clone() };
    assert_eq!(plot_of(&build(other, Some(&elsewhere), None)), file.default_plot_of_kind(other), "another ship's place was trusted");
    // Your own homestead design does not go on a plot of another kind: that kind's does.
    let own = SavedHome { design: HomeDesign::built_in("homestead").unwrap(), machines: Default::default() };
    assert_eq!(kind(&build(other, at_second.as_ref(), Some(&own))), other);
    let _ = first;
}

/// A SWITCH OF SERVER SWAPS THE SAVE BEFORE THE JOIN (plan 3.6). Playing server A's save, a
/// Cabin, the game switches to server B. Until B's own save is live, the join gate waits
/// (`slot_ready`): a join then would ask B for A's start. Once `follow` has taken up B's save (made
/// fresh, the default start), the join goes, naming B's save's start.
///
/// Seen red 2026-10-12 with `slot_ready` answering true whatever the live save: "joined server B
/// asking for server A's \"cabin\"".
///
/// Server A's save is of a second kind (`second_kind`) since the Cabin went with the seed ship on
/// 2026-12-18: a start other than B's fresh save's, so a join naming A's shows.
#[test]
fn switching_servers_swaps_saves_before_the_join() {
    let data_dir = data_dir();
    let starts = second_kind::starts(&data_dir);
    let saves = humanity_core::test_temp::dir("switching_servers");
    let mut data = data_store();
    let mut gui = GuiState::default();
    gui.profile.profile_public_key = "AB".repeat(32);
    gui.player.launcher_last_world = format!("server:{}", crate::gui::pages::game::servers::CONNECTED_SERVER_ID);
    gui.chat.connected_server_url = "https://a.example/".into();
    let mut world = hecs::World::new();
    crate::save_load::spawn_fresh_player(&mut world, &data_dir, "homestead");
    let look = Look::of_world(&world);
    let a = wanted(&gui);
    assert_eq!(a, server("https://a.example"));
    take_up_before_home(&mut world, &mut data, &mut gui, &saves, &data_dir, &starts, &a, Some(second_kind::KIND), None, &look).unwrap();
    assert!(slot_ready(&gui), "server A's own save is live");
    let ship = ShipStructure::load_and_assemble_shipped(&data_dir, None).unwrap();
    let gate = |gui: &GuiState| JoinGate {
        in_world: true,
        joined: false,
        identified: true,
        solo: false,
        aboard: true,
        refused_here: false,
        world_loaded: true,
        has_ship: true,
        slot_ready: slot_ready(gui),
        in_line: false,
        old_enough: true,
    };
    let join_start = || {
        let mut join = serde_json::json!({ "type": "game_join" });
        assert!(add_join_fields(&mut join, Some(&ship), &humanity_systems::persistence::live_save::active_home().start));
        join["start"].clone()
    };

    // The switch.
    gui.chat.connected_server_url = "https://b.example/".into();
    let b = wanted(&gui);
    assert_eq!(b, server("https://b.example"));
    if join_step(&gate(&gui)) == JoinStep::Join {
        panic!("joined server B asking for server A's {}", join_start());
    }
    // `follow`'s swap: B's save, made fresh.
    let taken = take_up_before_home(&mut world, &mut data, &mut gui, &saves, &data_dir, &starts, &b, None, None, &look).unwrap();
    assert!(taken.fresh);
    assert_eq!(join_step(&gate(&gui)), JoinStep::Join, "server B's own save is live, and the join goes");
    assert_eq!(join_start(), serde_json::json!("homestead"), "the join names server B's own save's start");
    // Your own home never joins a server's world.
    gui.player.launcher_last_world = "home:My Homestead".into();
    assert!(!slot_ready(&gui), "your own home's pairing joined a server's world");
}

/// THE LOOK CROSSES AT EVERY ENTRY (plan 3.6 step 4): a server's save kept from an earlier visit
/// carries the look the character had then; taking it up again puts on the look the character has
/// NOW (changed at home since), name and outfit too, and only the look: its things stay that
/// server's.
///
/// Seen red 2026-10-12 with `take_up_after_home` not putting `look` on: "the server's save brought
/// back its old look: \"Old\" at height 0.9".
///
/// The earlier visit's save is of a second kind (`second_kind`, with a kit of its own) since the
/// Cabin went with the seed ship on 2026-12-18.
#[test]
fn the_look_crosses_at_every_entry() {
    let data_dir = data_dir();
    let starts = second_kind::starts(&data_dir);
    let saves = humanity_core::test_temp::dir("look_crosses");
    let slot = server("https://a.example");
    // An earlier visit: the server's save with the look the character had then, and its own water.
    let mut then = Look { name: "Old".into(), ..Default::default() };
    then.appearance.height_scale = 0.9;
    let (mut old, path, _) = open_slot(&saves, &data_dir, &starts, &slot, Some(second_kind::KIND), None, &then).unwrap();
    // In their hand there, a hammer.
    old.outfit.put_on("grip_r", "hammer_0".into(), 40, 2);
    humanity_systems::persistence::save_world(&path, &old).unwrap();
    // Now, at home: a new name, a new height and a jacket.
    let mut world = hecs::World::new();
    let player = crate::save_load::spawn_fresh_player(&mut world, &data_dir, "homestead");
    world.get::<&mut humanity_core::ecs::components::Name>(player).unwrap().0 = "Ann".into();
    world.get::<&mut humanity_core::ecs::components::Appearance>(player).unwrap().height_scale = 1.2;
    {
        let mut worn = world.get::<&mut humanity_core::ecs::components::Outfit>(player).unwrap();
        worn.put_on("chest", "work_jacket".into(), 0, 0);
        worn.put_on("grip_r", "chef_knife_0".into(), 0, 0);
    }
    let now = Look::of_world(&world);
    let mut data = data_store();
    let mut gui = GuiState::default();
    let taken = take_up_before_home(&mut world, &mut data, &mut gui, &saves, &data_dir, &starts, &slot, None, None, &now).unwrap();
    assert!(!taken.fresh, "the earlier visit's save");
    take_up_after_home(&mut world, &data, &mut gui, &taken, &now);
    let name = world.get::<&humanity_core::ecs::components::Name>(player).unwrap().0.clone();
    let height = world.get::<&humanity_core::ecs::components::Appearance>(player).unwrap().height_scale;
    assert_eq!((name.as_str(), height), ("Ann", 1.2), "the server's save brought back its old look: {name:?} at height {height}");
    assert_eq!(
        world.get::<&humanity_core::ecs::components::Outfit>(player).unwrap().equipped.get("chest").map(String::as_str),
        Some("work_jacket")
    );
    let worn = world.get::<&humanity_core::ecs::components::Outfit>(player).unwrap();
    assert_eq!(worn.equipped.get("grip_r").map(String::as_str), Some("hammer_0"), "what they held there, and not what they hold at home");
    assert_eq!((worn.worn.get("grip_r"), &gui.player.outfit), (Some(&(40, 2)), &*worn));
    drop(worn);
    assert_eq!((gui.player.character_name.as_str(), gui.player.appearance.height_scale), ("Ann", 1.2), "the editing copies wear it too");
    // Only the look: the backpack is the server save's (its kit's water and rations), not your own home's.
    let cabin_kit: Vec<String> = starts.get(second_kind::KIND).unwrap().kit.iter().map(|(id, _)| id.clone()).collect();
    let carried: Vec<String> = world
        .get::<&humanity_systems::inventory::Inventory>(player)
        .unwrap()
        .slots
        .iter()
        .flatten()
        .map(|s| s.item_id.clone())
        .collect();
    assert!(carried.iter().all(|id| cabin_kit.contains(id)), "your own home's things came along: {carried:?}");
}

/// A HOME CHOSEN AS A GUEST JOINS AGAIN TO TAKE IT (plan 3.5, 3.7). The relay hands out a plot
/// only at a join, so a player standing in a server's world as a guest who chooses a home there
/// gets `chose: true` with the plot now held (a Cabin on c2 until 2026-12-18; a Homestead on r0-30-0
/// since, the generated ship's one kind): the answer becomes the choice for this
/// identity's save on that server (its start, the start's first household, the plot as a place on
/// this ship), and because that save is live and the game stands in the world as a guest, the game
/// steps out and joins again, so the next welcome gives the plot and builds the home there
/// (home_plot.rs `a_welcome_of_another_kind_builds_that_kinds_home_and_keeps_the_plot`). The other
/// cases: a save not live waits for its fresh save, or has the choice written into it; a live save
/// out of the world builds the home at once; a plain request's answer chooses nothing.
///
/// Seen red 2026-10-12 with `take_answer` ignoring `chose` (an answer only kept for the card): "a
/// home chosen as a guest was not taken: None".
#[test]
fn a_home_chosen_as_a_guest_joins_again_to_take_it() {
    let mut gui = GuiState::default();
    gui.profile.profile_public_key = "ab".repeat(32);
    gui.chat.connected_server_url = "https://a.example".into();
    gui.build.ship_structure = Some(ShipStructure::load_and_assemble_shipped(&data_dir(), None).unwrap());
    gui.player.save_slot = crate::gui::pages::where_you_live::server_slot(&gui).expect("an identity on a server");
    let answer = HomeAnswer {
        plot: Some(HeldHome { id: "r0-30-0".into(), kind: "homestead".into(), start: "homestead".into(), number: None }),
        chose: true,
        ..Default::default()
    };
    let taken = take_answer(&mut gui, answer.clone());
    let Some((slot, choice)) = taken else { panic!("a home chosen as a guest was not taken: {taken:?}") };
    assert_eq!(slot, gui.player.save_slot, "the choice is for this identity's save on this server");
    assert_eq!((choice.start.as_str(), choice.household.as_str()), ("homestead", "solo"));
    let ship = gui.build.ship_structure.as_ref().unwrap();
    assert_eq!(choice.place, Some(ShipPlace { ship_id: ship.id.clone(), ship_hash: ship.ship_hash(), plot: "r0-30-0".into() }));
    assert_eq!(gui.homes.home_answer.as_ref(), Some(&answer), "the answer is kept for the card and the probe");
    assert_eq!(after_choice(true, true, true, Some("guest")), AfterChoice::JoinAgain, "a guest stays a guest, its plot held for nobody");
    // The other cases.
    assert_eq!(after_choice(false, false, false, None), AfterChoice::Wait, "chosen from your own home: waits for that server's fresh save");
    assert_eq!(after_choice(false, true, false, None), AfterChoice::WriteInto);
    assert_eq!(after_choice(true, true, false, Some("guest")), AfterChoice::BuildNow, "out of the shared world: built at once");
    assert_eq!(after_choice(true, true, true, Some("stay")), AfterChoice::Stay);
    // A plain request's answer chooses nothing.
    let asked = HomeAnswer { chose: false, ..answer };
    assert!(take_answer(&mut gui, asked).is_none());
}

/// A HOME ASKED FOR AND REFUSED IS SAID IN THE WORLD. Somebody chooses a home in Characters and plays on at once; the server's no (to a
/// visitor, or with every home taken) stood only on the page they had left. Said once, and nothing is said of a refusal they asked for
/// nowhere.
/// Seen red 2027-01-02 with the answer only kept for the page: nothing was said.
#[test]
fn a_home_asked_for_and_refused_is_said_in_the_world() {
    let mut gui = GuiState::default();
    gui.profile.profile_public_key = "ab".repeat(32);
    gui.chat.connected_server_url = "https://a.example".into();
    gui.chat.ws_identified = true;
    let (client, _sent) = crate::net::ws_client::WsClient::recording();
    gui.chat.ws_client = Some(client);
    gui.world.world_running = true;
    let no = || HomeAnswer { refused: Some(humanity_ship::starts::HomeRefusal::Visitor), message: "A home is for verified people.".into(), ..Default::default() };
    drop(take_answer(&mut gui, no()));
    assert_eq!(gui.shell.pending_notices, Vec::<String>::new(), "nobody asked for a home");
    crate::gui::pages::where_you_live::choose_on_server(&gui, "homestead").expect("the server is asked");
    drop(take_answer(&mut gui, no()));
    assert_eq!(gui.shell.pending_notices, vec!["A home is for verified people.".to_string()]);
    drop(take_answer(&mut gui, no()));
    assert_eq!(gui.shell.pending_notices.len(), 1, "said twice");
}

/// OTHERS MAY COME IN THAN BEFORE, SAYS THE SERVER, and it has let go of the copy of my home that it showed them: the next one goes at
/// once, though two answers come in one frame and the second says what was so before the first.
/// Seen red 2026-12-25 with the new choice passed over: "looked at again at once".
#[test]
fn another_choice_of_who_may_come_in_sends_my_rooms_again() {
    use humanity_core::build_permission::HomeGuests;
    let mut gui = GuiState::default();
    let now = std::time::Instant::now();
    let says = |gui: &mut GuiState, who| drop(take_answer(gui, HomeAnswer { guests: Some(who), ..Default::default() }));
    says(&mut gui, HomeGuests::Everybody);
    gui.homes.open_rooms.not_yet(now);
    says(&mut gui, HomeGuests::Everybody);
    assert!(!gui.homes.open_rooms.due(now).0, "the same: it waits its minute");
    says(&mut gui, HomeGuests::Friends);
    says(&mut gui, HomeGuests::Everybody);
    assert!(gui.homes.open_rooms.due(now).0, "looked at again at once");
}

/// THE CHOICE WAITS FOR ITS FRESH SAVE, AND THAT SAVE STANDS ON THE PLOT CHOSEN (plan 3.6, the
/// rig's step 4 and 5): a home chosen on a server while your own home is live is kept for that
/// server's save, and the save then made is of that start, standing on the plot chosen, so the
/// home is built there before the join and the welcome only confirms it (a Stay). (A Cabin on c2
/// until 2026-12-18; since, a Homestead on r0-30-0, which is not the default plot r0-32-0, so a save built on
/// the default shows.)
#[test]
fn a_home_chosen_from_home_is_the_servers_fresh_save_on_its_plot() {
    let data_dir = data_dir();
    let saves = humanity_core::test_temp::dir("chosen_from_home");
    let slot = server("https://a.example");
    let file = ShipStructure::load_ship_file(&data_dir).unwrap();
    let choice = Choice { start: "homestead".into(), household: "solo".into(), place: place_on(Some(&file), "r0-30-0"), starts_on: None };
    assert_ne!(file.default_plot_of_kind("homestead").as_deref(), Some("r0-30-0"), "r0-30-0 is not the default plot");
    remember_choice(&slot, choice.clone());
    assert_eq!(choice_for(&slot), Some(choice.clone()));
    write_chosen(&saves, &data_dir, &slot, &choice, &Look::default()).unwrap();
    let save = humanity_systems::persistence::load_world(&humanity_systems::persistence::slot_path(&saves, &slot)).unwrap();
    assert_eq!((save.kind.as_str(), save.start.as_str(), save.household.as_str()), ("server", "homestead", "solo"));
    assert_eq!(save.ship_place, choice.place);
    let starts = Starts::load(&data_dir);
    let home = home_for(file, &data_dir, &starts, &save.start, &save.household, save.ship_place.as_ref(), None, false, &slot).unwrap();
    assert_eq!(plot_of(&home).as_deref(), Some("r0-30-0"), "the fresh save's home stands on the plot chosen");
    forget_choice(&slot);
    assert_eq!(choice_for(&slot), None);
}

/// A NEW WORLD BEGINS TODAY, or on the date written on the new-home row (one calendar per world,
/// docs/design/game-clock.md): the save says it in words a text editor can change, and its clock
/// reads that day in that season.
#[test]
fn a_new_home_begins_today_or_on_the_date_chosen() {
    let data_dir = data_dir();
    let starts = Starts::load(&data_dir);
    crate::gui::pages::calendar::set_today_for_tests(Some((2026, 12, 23)));
    let made = |name: &str, starts_on: Option<i64>| {
        let saves = humanity_core::test_temp::dir(name);
        let choice = Choice { start: "homestead".into(), household: "solo".into(), place: None, starts_on };
        write_chosen(&saves, &data_dir, &SaveSlot::Offline, &choice, &Look::default()).unwrap();
        open_slot(&saves, &data_dir, &starts, &SaveSlot::Offline, Some("homestead"), Some("solo"), &Look::default()).unwrap().0
    };
    let season = |save: &WorldSave| {
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert("game_time", std::sync::Mutex::new(humanity_systems::time::GameTime::default()));
        humanity_systems::time::request_restore(&data, save.clock());
        humanity_systems::time::now(&data).season
    };
    let today = made("begins_today", None);
    assert_eq!((today.starts_on.as_str(), season(&today)), ("2026-12-23", humanity_systems::time::Season::Winter));
    let june = made("begins_in_june", humanity_core::civil_date::day_of_text("2027-06-30"));
    assert_eq!((june.starts_on.as_str(), season(&june)), ("2027-06-30", humanity_systems::time::Season::Summer));
    crate::gui::pages::calendar::set_today_for_tests(None);
}

/// The boot's slot and the follow's agree: an erased account on that server is your own home's
/// until a sign-up there again, and a swap waits for the world, a restore and the editor.
#[test]
fn the_slot_rules_at_boot_and_in_the_frame() {
    assert_eq!(slot_for("server:x", "AB", "https://a.example", false), SaveSlot::Server { server: "https://a.example".into(), identity: "ab".into() });
    assert_eq!(slot_for("server:x", "ab", "https://a.example", true), SaveSlot::Offline, "an erased account's save stays live");
    assert_eq!(slot_for("", "ab", "", false), SaveSlot::Offline, "no server, no server save");
    assert!(may_swap(true, false, false));
    assert!(!may_swap(false, false, false) && !may_swap(true, true, false) && !may_swap(true, false, true));
    assert_eq!(boot_slot(None), SaveSlot::Offline, "a first run is your own home");
}

/// A NEWCOMER GOES IN AS THE PERSON THEY CHOSE (BUG-915): at the first Enter there is no save yet, and the one made then, the
/// character in the world and the screen's own copy all carry the name and the face from the Characters screen. Any other time a home
/// is made for whoever is in the world.
#[test]
fn a_first_home_is_made_for_the_person_chosen() {
    let data_dir = data_dir();
    let saves = humanity_core::test_temp::dir("first_home_person");
    let (mut data, mut gui, mut world) = (data_store(), GuiState::default(), hecs::World::new());
    crate::save_load::spawn_fresh_player(&mut world, &data_dir, "homestead");
    gui.player.character_name = " Astra ".into();
    gui.player.appearance.skin_tone = [0.11, 0.22, 0.33];
    let face = gui.player.appearance.clone();
    assert_eq!(Look::going_in(&gui, &world).name, Look::of_world(&world).name, "no Enter: whoever is in the world");
    gui.build.showroom_confirm = true;
    let look = Look::going_in(&gui, &world);
    let starts = Starts::load(&data_dir);
    let made = take_up_before_home(&mut world, &mut data, &mut gui, &saves, &data_dir, &starts, &SaveSlot::Offline, Some("homestead"), None, &look).unwrap();
    take_up_after_home(&mut world, &data, &mut gui, &made, &look);
    let there = Look::of_world(&world);
    assert!(made.fresh, "a first home");
    assert_eq!((made.save.character_name.as_str(), there.name.as_str(), gui.player.character_name.as_str()), ("Astra", "Astra", "Astra"));
    assert!(made.save.appearance == face && there.appearance == face && gui.player.appearance == face, "the face chosen was lost on the way in");
}
