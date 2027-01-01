//! Find and Directions aboard on the Map page (Maps increment 4; search.rs and directions.rs). Each was seen
//! red first; what broke it and what it said is in its comment.

use super::*;
use crate::gui::pages::maps::camera::tests::feed_at;
use crate::gui::pages::maps::directions::*;
use crate::gui::pages::maps::route_line::route_runs;
use egui::Pos2;
use humanity_core::i18n::tf;
use humanity_ship::crowd_nav::mesh::Footprint;
use humanity_ship::finds::FindKind;
use humanity_ship::route::{By, Goal, Rides, Ways, WALK_MPS};
use humanity_ship::room_types::RoomBounds;
use humanity_ship::ship_structure::HomeDesign;

/// A way that rides a lift and no tram.
const BY_LIFT: Rides = Rides { lift: true, tram: false };

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The household the shipped start furnishes, the ship's machines merged in.
fn household() -> humanity_ship::machines::MachineHome {
    humanity_systems::grow_machines::load_home(&data().join("machines/home_cell.ron")).expect("home_cell.ron loads")
}

/// The shipped ship at r0-32-0, its rooms, its machines' and your household's footprints and what can be
/// found aboard.
fn shipped() -> (ShipStructure, Vec<RoomBounds>, Vec<Footprint>, Vec<Find>) {
    found_on(ShipStructure::load_and_assemble_shipped(&data(), Some("r0-32-0")).expect("the shipped ship assembles at r0-32-0"))
}

fn found_on(ship: ShipStructure) -> (ShipStructure, Vec<RoomBounds>, Vec<Footprint>, Vec<Find>) {
    let rooms = humanity_ship::room_types::RoomTypeRegistry::load(&data()).room_bounds(&ship.generate_meshes().room_info);
    let (things, prints) = finds::things_of(&household(), &ship);
    let hangars = finds::hangars(&data()).expect("the plan has hangars");
    let list = finds::finds(&FindInputs { ship: &ship, rooms: &rooms, things: &things, hangars: &hangars, cargo_hall: ship.lowest.as_ref().and_then(|l| humanity_ship::ways::cargo::entrance(&data(), l)) });
    (ship, rooms, prints, list)
}

/// Your front door on r0-32-0, on its floor.
fn front_door(ship: &ShipStructure) -> Vec3 {
    let plot = ship.home_plot().unwrap();
    let at = ShipStructure::plot_spawn(plot, &HomeDesign::built_in(&plot.kind).unwrap());
    Vec3::new(at.x, plot.origin.1, at.z)
}

fn by_id<'a>(list: &'a [Find], id: &str) -> &'a Find {
    list.iter().find(|f| f.id == id).unwrap_or_else(|| panic!("no find {id}"))
}

/// DIRECTIONS WALK FROM YOUR FRONT DOOR TO THE COMMONS, AND SAY WHY WHEN THERE IS NO WALK: from
/// your front door the Commons is a walk whose legs start in your home and end in the Commons,
/// read with its minutes on foot; a hangar has no way down to it yet ("below"); outside the ship no
/// way starts ("not on a floor aboard"); and inside the Commons you are already there ("arrived"), but not
/// in the street before its open side, half a metre from its edge (2026-12-23: Guide me ended there, 0.7 m
/// short, in the headless walk's `guided_to_the_commons`).
///
/// Seen red 2026-12-20 with both "you are there" checks taken out: "left: Walk { line:
/// [Vec3(-205.0, 0.0, 27.5)], length_m: 0.0, legs: [] }, right: Not("maps.find.arrived")".
/// And with `directions` leaving its points in the kept ways (no `rewind`): "a request leaves the
/// kept ways as it found them: left: (61, 151), right: (60, 150)".
/// And 2026-12-23 with a short way counted as "you are there" for a whole place too: "in the street before
/// it: Not("maps.find.arrived")". And with a verge between the Commons and Street 15, so that nothing joined them: "in the
/// street before it: Walk { ... length_m: 67.599625, ... legs: ["Street 15, 27 m", "Main Street, 39 m", "The Commons, 2 m"] }".
#[test]
fn directions_walk_from_your_front_door_and_say_why_when_there_is_none() {
    let (ship, _, prints, list) = shipped();
    let door = front_door(&ship);
    let commons = by_id(&list, "zone:commons");
    let (mut ways, _) = Ways::build(&ship, &prints, &[]);
    let before = (ways.nodes.len(), ways.edges.len());
    let first = directions(&ship, &mut ways, door, None, commons);
    assert_eq!((ways.nodes.len(), ways.edges.len()), before, "a request leaves the kept ways as it found them");
    assert_eq!(directions(&ship, &mut ways, door, None, commons), first, "the same walk again over the kept ways");
    match first {
        MapDirections::Walk { line, length_m, time_s, rides, legs, next } => {
            assert_eq!(next, Some(1), "after your home comes the street: {legs:?}");
            assert!(line.len() >= 3 && length_m > 50.0, "a walk of {length_m} m in {} points", line.len());
            assert!(legs.first().is_some_and(|l| l.starts_with(t("maps.find.your_home"))), "it starts in your home: {legs:?}");
            assert!(legs.last().is_some_and(|l| l.starts_with(&commons.name)), "it ends in the Commons: {legs:?}");
            assert!(rides.none() && line.iter().all(|(_, level)| *level == 0), "all of it on the ground");
            assert!(walk_words(length_m, time_s, rides).contains("min"), "{}", walk_words(length_m, time_s, rides));
        }
        other => panic!("no walk to the Commons: {other:?}"),
    }
    let hangar = list.iter().find(|f| f.kind == FindKind::Hangar).expect("the ship has a hangar");
    assert_eq!(directions(&ship, &mut ways, door, None, hangar), MapDirections::Not("maps.find.below"));
    let outside = Vec3::new(door.x, door.y + 500.0, door.z);
    assert_eq!(directions(&ship, &mut ways, outside, None, commons), MapDirections::Not("maps.find.not_on_deck"));
    assert_eq!(directions(&ship, &mut ways, commons.at, None, commons), MapDirections::Not("maps.find.arrived"));
    let edge = ways.places[ways.place_index("zone:commons").expect("a place")].max.x;
    let beside = |x: f32| Vec3::new(edge + x, commons.at.y, commons.at.z);
    assert_eq!(directions(&ship, &mut ways, beside(-0.5), None, commons), MapDirections::Not("maps.find.arrived"), "a step in from the street");
    let before_it = directions(&ship, &mut ways, beside(0.5), None, commons);
    assert!(matches!(before_it, MapDirections::Walk { length_m, .. } if length_m < 2.0), "in the street before it: {before_it:?}");
}

/// DIRECTIONS RIDE YOUR LIFT DOWN TO YOUR POD AND SAY SO: from your front door to the pod's workbench
/// the way reads as three legs in plain words, across your home, "Lift down to Your home pod, 18 s",
/// across the pod; its total says "by lift"; its line starts on the ground level and ends on the
/// level below. Back up from the pod to the Commons, the lift goes up to your home. Standing in the
/// pod, your pod is where you are.
///
/// Seen red 2026-12-22 with rung 1's rule kept, that no walk starts in a pod: "no way up from the pod".
#[test]
fn directions_ride_your_lift_down_to_your_pod_and_say_so() {
    let (ship, _, prints, list) = shipped();
    let (mut ways, _) = Ways::build(&ship, &prints, &[]);
    let bench = list.iter().find(|f| f.name.starts_with("Workbench") && f.goal.as_ref().is_some_and(|g| g.0 == "zone:pod-r0-32-0")).expect("your pod's workbench is found");
    let MapDirections::Walk { line, length_m, time_s, rides, legs, next: Some(1) } = directions(&ship, &mut ways, front_door(&ship), None, bench) else { panic!("no way to the workbench") };
    let (home, pod) = (t("maps.find.your_home"), t("maps.find.your_pod"));
    let down = tf("maps.find.lift_down", &[("place", &pod), ("seconds", &18)]);
    assert!(legs.len() == 3 && legs[0].starts_with(home) && legs[1] == down && legs[2].starts_with(pod), "home, the lift, the pod: {legs:?}");
    assert!(rides == BY_LIFT && walk_words(length_m, time_s, rides).contains("by lift"), "{}", walk_words(length_m, time_s, rides));
    assert_eq!((line.first().map(|p| p.1), line.last().map(|p| p.1)), (Some(0), Some(-2)), "from the ground to the lowest level");
    let commons = by_id(&list, "zone:commons");
    let MapDirections::Walk { legs, .. } = directions(&ship, &mut ways, bench.at, None, commons) else { panic!("no way up from the pod") };
    assert_eq!(legs[1], tf("maps.find.lift_up", &[("place", &home), ("seconds", &18)]), "{legs:?}");
    assert_eq!(directions(&ship, &mut ways, bench.at, None, by_id(&list, "pod:r0-32-0")), MapDirections::Not("maps.find.arrived"));
}

/// THE WAY IS DRAWN FULL ON THE LEVEL SHOWN AND FAINT ON THE OTHERS, WITH NO GAP: a line along the
/// ground, down a shaft and along the level below, with the ground shown, is one full run and one
/// faint one that starts where the full one ends; with the level below shown it is the other way
/// about; with the whole ship shown it is one full run.
///
/// Seen red 2026-12-22 with a stretch full when only its far end is on the level shown: with the level
/// below shown, the shaft drawn full, "left: [(false, [(0, 0), (5, 0)]), (true, [(5, 0), (5, -18), ...".
#[test]
fn the_way_is_drawn_full_on_the_level_shown_and_faint_on_the_others() {
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let line = [(p(0.0, 0.0), 0), (p(5.0, 0.0), 0), (p(5.0, -18.0), -1), (p(9.0, -18.0), -1)];
    let ground = route_runs(&line, Some(0));
    assert_eq!(ground, [(true, vec![p(0.0, 0.0), p(5.0, 0.0)]), (false, vec![p(5.0, 0.0), p(5.0, -18.0), p(9.0, -18.0)])]);
    let below = route_runs(&line, Some(-1));
    assert_eq!(below, [(false, vec![p(0.0, 0.0), p(5.0, 0.0), p(5.0, -18.0)]), (true, vec![p(5.0, -18.0), p(9.0, -18.0)])]);
    assert_eq!(route_runs(&line, None), [(true, line.iter().map(|l| l.0).collect::<Vec<_>>())]);
}

/// MOVING ONE OF YOUR MACHINES MAKES THE LIST AND THE WAYS AGAIN: the list and the ways are kept
/// while the ship and every machine in it stand as they are, and a freezer moved half a metre in the
/// build editor is found where it now stands, though the ship's hash has not changed.
///
/// Seen red 2026-12-22 with the list kept by the ship alone: "the freezer is found where it now stands,
/// 0 m from where it was".
#[test]
fn moving_one_of_your_machines_makes_the_list_and_the_ways_again() {
    let (ship, rooms, _, _) = shipped();
    let mut state = crate::gui::GuiState::default();
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    state.homes.home_machines = Some(household());
    let freezer = |state: &GuiState| state.tools.maps.find.list.iter().find(|f| f.name.starts_with("Freezer") || f.name.starts_with("Chest freezer")).map(|f| f.at).expect("your freezer is found");
    refresh_list(&mut state);
    refresh_ways(&mut state);
    let (before, ways_before) = (freezer(&state), state.tools.maps.find.ways_of.clone());
    let row = state.homes.home_machines.as_mut().unwrap().instances.iter_mut().find(|i| i.machine == "freezer").expect("the household has a freezer");
    row.offset.2 += 0.5;
    refresh_list(&mut state);
    refresh_ways(&mut state);
    let moved = freezer(&state).distance(before);
    assert!(moved > 0.1, "the freezer is found where it now stands, {moved} m from where it was");
    assert_ne!(state.tools.maps.find.ways_of, ways_before, "the ways go round it where it now stands");
}

/// BUG-627: A WALL BUILT AT HOME IS GONE ROUND BY THE NEXT WAY: with a wall 3 m long built across the way
/// out of your home to the Commons, the next way there is longer, round its end. The ways were kept by
/// the ship's hash, which is the shared ship file's and says nothing of your home.
///
/// Seen red 2026-12-22 with `ship_rev` not looked at: "the way goes round the new wall: 346.38803 m,
/// 346.38803 m before it was built".
#[test]
fn bug_627_a_wall_built_at_home_is_gone_round_by_the_next_way() {
    let (ship, rooms, _, list) = shipped();
    let door = front_door(&ship);
    let commons = by_id(&list, "zone:commons").clone();
    let mut state = crate::gui::GuiState::default();
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    state.homes.home_machines = Some(household());
    let way = |state: &mut GuiState| {
        refresh_ways(state);
        match directions(state.build.ship_structure.as_ref().unwrap(), state.tools.maps.find.ways.as_mut().unwrap(), door, None, &commons) {
            MapDirections::Walk { line, length_m, .. } => (line, length_m),
            other => panic!("no way to the Commons: {other:?}"),
        }
    };
    let (line, before) = way(&mut state);
    let ship = state.build.ship_structure.as_mut().unwrap();
    let plot = ship.home_plot().unwrap().clone();
    let home = ship.zones.iter_mut().find(|z| z.id == "home").expect("your home is aboard");
    // Across the middle of the longest stretch of the way inside your home.
    let inside = |p: &Vec3| p.x >= plot.origin.0 && p.x <= plot.origin.0 + home.body.width && p.z >= plot.origin.2 && p.z <= plot.origin.2 + home.body.depth;
    let (a, b) = line.windows(2).map(|w| (w[0].0, w[1].0)).filter(|(a, b)| inside(a) && inside(b)).max_by(|p, q| p.0.distance(p.1).total_cmp(&q.0.distance(q.1))).expect("the way starts at home");
    let (mid, along) = ((a + b) * 0.5 - home.origin_vec(), (b - a).normalize());
    let mut wall = home.body.walls[0].clone();
    (wall.a, wall.b) = ((mid.x - along.z * 1.5, mid.z + along.x * 1.5), (mid.x + along.z * 1.5, mid.z - along.x * 1.5));
    (wall.base, wall.height) = (0.0, 3.0);
    wall.openings.clear();
    home.body.walls.push(wall);
    state.build.ship_rev += 1; // what the game does with the walls it sets (home_meshes::set_walls)
    let (_, after) = way(&mut state);
    assert!(after > before + 0.1, "the way goes round the new wall: {after} m, {before} m before it was built");
}

/// DISTANCES AND MINUTES READ PLAINLY: metres to a whole metre under a kilometre, kilometres to one
/// place over it; a way of a minute or less says so, a longer one its minutes rounded up; one with a
/// lift in it says "by lift".
///
/// Seen red 2026-12-20 with kilometres as `format!("{:.1}", m / 1000.0)`: "left: "1.2 km", right:
/// "1.3 km"" (a half to even).
#[test]
fn distances_and_minutes_read_plainly() {
    assert_eq!(distance_words(42.4), "42 m");
    assert_eq!(distance_words(1250.0), "1.3 km");
    assert_eq!(distance_words(1150.0), "1.2 km", "a half up, though 1.15 is a hair under it in floating point");
    let walk = |m: f32| walk_words(m, m / WALK_MPS, Rides::default());
    assert_eq!(walk(60.0), "60 m, under a minute on foot");
    assert_eq!(walk(250.0), "250 m, about 3 min on foot");
    assert_eq!(walk_words(30.0, 40.0, BY_LIFT), "30 m on foot and by lift, under a minute");
    assert_eq!(walk_words(100.0, 90.0, BY_LIFT), "100 m on foot and by lift, about 2 min");
    assert_eq!(walk_words(17.0, 470.0, Rides { lift: false, tram: true }), "17 m on foot, the rest by tram, about 8 min", "no lift is named where none is ridden");
    assert_eq!(walk_words(223.0, 520.0, Rides { lift: true, tram: true }), "223 m on foot, the rest by lift and tram, about 9 min");
}

/// CHOOSING A FIND FLIES THE MAP TO IT, SHOWS ITS LEVEL AND DRAWS THE WAY: with you standing at
/// your front door, typing "commons" lists the Commons first; choosing it starts a flight to the
/// point aboard (`MapAnchor::Aboard`, which the scene finds where the ship carries it), shows the
/// ground level, and works out a walk; Clear takes it all away.
///
/// Seen red 2026-12-20 with `choose` flying to you: "the map flies to the Commons: left: Some(You),
/// right: Some(Aboard(DVec3(-205.0, 0.0, 27.5)))".
#[test]
fn choosing_a_find_flies_the_map_to_it_shows_its_level_and_draws_the_way() {
    let (ship, rooms, _, _) = shipped();
    let door = front_door(&ship);
    let mut state = crate::gui::GuiState::default();
    let mut me = feed_at(3600.0, DVec3::ZERO);
    me.you_ship_m = DVec3::new(door.x as f64, door.y as f64 + 1.6, door.z as f64);
    me.level = Some(0);
    state.tools.maps.sim_time_seconds = me.sky_seconds;
    state.tools.maps.camera.open_on_me(Some(&me));
    state.tools.maps.me = Some(me.clone());
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    assert!(shown(&state.tools.maps), "Find shows aboard");
    state.tools.maps.find.query = "commons".into();
    search(&mut state);
    let first = state.tools.maps.find.results.first().cloned().expect("'commons' finds something");
    assert_eq!((first.id.as_str(), first.kind), ("zone:commons", FindKind::Place));
    choose(&mut state, first.clone());
    let maps = &state.tools.maps;
    let to = maps.camera.fly.as_ref().map(|f| f.to.clone());
    let at = DVec3::new(first.at.x as f64, first.at.y as f64, first.at.z as f64);
    assert_eq!(to, Some(MapAnchor::Aboard(at)), "the map flies to the Commons");
    let scene = MapScene::new(Some(&me), maps.sim_time_seconds, maps.live);
    assert_eq!(scene.anchor_m(&MapAnchor::Aboard(at)), Some(me.ship_to_world(at)), "where the ship carries it");
    assert_eq!(maps.level_pick, Some(0), "the ground level shown");
    assert!(matches!(maps.find.directions, Some(MapDirections::Walk { .. })), "a walk: {:?}", maps.find.directions);
    clear(&mut state.tools.maps);
    let f = &state.tools.maps.find;
    assert!(f.query.is_empty() && f.results.is_empty() && f.chosen.is_none() && f.directions.is_none());
}

/// GUIDE ME LEADS INTO THE WORLD TO THE FIND CHOSEN, AND ONE BUTTON STOPS IT: on the Directions card,
/// "Guide me" makes the find what the game guides you to and leaves the page for the world; back on
/// the page the same card's button stops it, and nothing guides you. What a crew member guides you to is
/// named above the card, with its own way to stop.
///
/// Seen red 2026-12-22 with `guide_me` setting no guide: "led to the Commons: None".
#[test]
fn guide_me_leads_into_the_world_and_one_button_stops_it() {
    use crate::gui::GuiPage;
    let (ship, rooms, _, _) = shipped();
    let door = front_door(&ship);
    let mut state = crate::gui::GuiState::default();
    let mut me = feed_at(3600.0, DVec3::ZERO);
    me.you_ship_m = DVec3::new(door.x as f64, door.y as f64 + 1.7, door.z as f64);
    me.level = Some(0);
    state.tools.maps.me = Some(me);
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    state.shell.active_page = GuiPage::Maps;
    state.tools.maps.find.query = "commons".into();
    search(&mut state);
    let commons = state.tools.maps.find.results[0].clone();
    choose(&mut state, commons.clone());

    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0));
    let frame = |state: &mut GuiState, events: Vec<egui::Event>| {
        ctx.run_pass(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ctx| {
            ctx.root_ui(|ui| draw_panel(ui, &theme, state, screen, Rect::NOTHING));
        })
    };
    let click = |state: &mut GuiState, words: &str| {
        let out = frame(state, Vec::new());
        let pos = crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is drawn")).rect.center();
        let modifiers = egui::Modifiers::default();
        frame(state, vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers }]);
        }
    };
    click(&mut state, t("maps.find.guide"));
    assert!(state.world.guide.as_ref().is_some_and(|g| g.is_find(&commons) && g.label == commons.name), "led to the Commons: {:?}", state.world.guide);
    assert_eq!(state.shell.active_page, GuiPage::None, "and into the world");

    state.shell.active_page = GuiPage::Maps;
    click(&mut state, t("talk.guide_clear"));
    assert_eq!(state.world.guide, None, "stopped");

    state.world.guide = Some(Guide::to(GuideTo::Place("mess_hall".into()), "the mess hall".into()));
    let out = frame(&mut state, Vec::new());
    let named = tf("talk.guide_on", &[("place", &"the mess hall")]);
    assert!(crate::gui::screen_surface::find_text_in_shapes(&out.shapes, &named).is_some(), "what a crew member leads to is named here");
    click(&mut state, t("talk.guide_clear"));
    assert_eq!(state.world.guide, None, "and stopped here");
}

/// THE CARD HOLDS ALL OF WHAT IT SAYS, on a wide map and on a narrow one: the list of what was found, and
/// the way to each (on foot, by lift, and where no way goes), its last line and "Guide me" and Clear among
/// them.
///
/// Seen red 2026-12-22 with the card 165 points tall whatever is in it: "what "commons" finds, on a map
/// 1400 wide", five results of two lines each below its foot ("Mushroom rack  ·  Machine, The Commons" at
/// 326 to 370 points down, the card ending at 203).
#[test]
fn every_line_and_button_of_the_find_box_is_inside_it() {
    let (ship, rooms, _, _) = shipped();
    let door = front_door(&ship);
    let mut state = crate::gui::GuiState::default();
    let mut me = feed_at(3600.0, DVec3::ZERO);
    me.you_ship_m = DVec3::new(door.x as f64, door.y as f64 + 1.7, door.z as f64);
    me.level = Some(0);
    state.tools.maps.me = Some(me);
    state.build.ship_structure = Some(ship);
    state.world.room_bounds = rooms;
    state.homes.home_machines = Some(household());
    let theme = crate::gui::theme::load_theme();
    for width in [1400.0, 697.0, 420.0] {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        theme.apply_to_egui(&ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 900.0));
        let whole = |state: &mut GuiState, what: &str| {
            let out = ctx.run_pass(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| {
                ctx.root_ui(|ui| draw_panel(ui, &theme, state, screen, Rect::NOTHING));
            });
            assert_eq!(floating_card::not_whole(&ctx, &out, CARD), Vec::<String>::new(), "{what}, on a map {width} wide");
        };
        for query in ["commons", "workbench", "hangar"] {
            state.tools.maps.find.query = query.into();
            search(&mut state);
            whole(&mut state, &format!("what {query:?} finds"));
            let first = state.tools.maps.find.results.first().cloned().unwrap_or_else(|| panic!("{query:?} finds nothing"));
            choose(&mut state, first);
            whole(&mut state, &format!("the way to {query:?}"));
            state.world.guide = Some(Guide::to(GuideTo::Place("mess_hall".into()), "the mess hall".into()));
            whole(&mut state, &format!("the way to {query:?}, led elsewhere"));
            state.world.guide = None;
            clear(&mut state.tools.maps);
        }
    }
}

/// WHAT THE WEBSITE'S FIND AND DIRECTIONS READ (web/shared/ship-find.js): every find aboard, the
/// ways built with a node at every find a way reaches (so a walk can start from any of them: the
/// web cannot know where you stand), and the app's own answers for the website's test to match
/// (scripts/tests/ship-find-web.test.js), their legs in words: from your front door to the shared
/// places, a neighbour's home, a machine, a room of your home and your pod's workbench, and from the
/// pod back up to the Commons; and what a few searches list.
fn web_ship_find() -> serde_json::Value {
    use std::collections::HashMap;
    let (ship, _, prints, list) = found_on(humanity_ship::ring_plots::web_ship(&data()).expect("the website's part of the ship").0);
    let r2 = |v: f32| ((v as f64) * 100.0).round() / 100.0;
    let r1 = |v: f32| ((v as f64) * 10.0).round() / 10.0;
    let with_goal: Vec<&Find> = list.iter().filter(|f| f.goal.is_some()).collect();
    let points: Vec<(String, Vec3)> = with_goal.iter().map(|f| f.goal.clone().unwrap()).collect();
    let (ways, nodes) = Ways::build(&ship, &prints, &points);
    let node_of: HashMap<&str, usize> = with_goal.iter().zip(&nodes).filter_map(|(f, n)| n.map(|n| (f.id.as_str(), n))).collect();
    let finds_json: Vec<serde_json::Value> = list
        .iter()
        .map(|f| {
            serde_json::json!({
                "id": f.id, "kind": f.kind, "name": f.name, "also": f.also, "place": f.place,
                "at": [r2(f.at.x), r2(f.at.y), r2(f.at.z)], "node": node_of.get(f.id.as_str()), "whole_place": f.whole_place,
            })
        })
        .collect();
    let levels = humanity_ship::levels::ship_levels(&ship);
    // The lowest floor's walks, which the app works out, are edges there.
    let (lowest, walks) = ways.lowest_edges();
    let places: Vec<serde_json::Value> = ways
        .places
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let floors: Vec<serde_json::Value> = p
                .floors
                .iter()
                .map(|f| {
                    let level = humanity_ship::levels::level_at(&levels, f.y + ON_FLOOR_M).map_or(0, |i| levels[i].ordinal);
                    let mut floor = serde_json::json!({ "level": level, "words": finds::level_words(&levels, f.y) });
                    // Its nodes join one another straight, which no edge says (`Ways::edges`).
                    if f.open && lowest != Some(i) {
                        floor["open"] = true.into();
                    }
                    floor
                })
                .collect();
            serde_json::json!({ "id": p.id, "words": finds::place_words(&ship, &p.id), "floors": floors })
        })
        .collect();
    let nodes_json: Vec<serde_json::Value> = ways.nodes.iter().map(|n| serde_json::json!([r2(n.at.x), r2(n.at.y), r2(n.at.z), n.place, n.floor])).collect();
    let edges: Vec<serde_json::Value> = ways
        .edges
        .iter()
        .chain(&walks)
        .map(|e| {
            let line: Vec<f64> = e.line.iter().flat_map(|p| [r1(p.x), r1(p.z)]).collect();
            // The shapes ship-find.js reads (its BY): the seconds only where they are not the walk's.
            let by = match e.by {
                By::Across => 0,
                By::Door => 1,
                By::Lift => 2,
                By::Stairs => 3,
                By::Ladder => 4,
                By::Tram => 5,
            };
            let mut row = vec![serde_json::json!(e.a), serde_json::json!(e.b), serde_json::json!(r2(e.length_m)), serde_json::json!(by), serde_json::json!(line)];
            if matches!(e.by, By::Lift | By::Ladder | By::Tram) {
                row.push(serde_json::json!(r2(e.time_s)));
            }
            serde_json::Value::Array(row)
        })
        .collect();
    // The app's answers, by the rule `directions` uses.
    let mut targets: Vec<&str> = vec!["zone:commons", "zone:town-centre", "zone:commons-2", "zone:hub-green", "home:r0-38-0", "hall:cargo"];
    let commons_thing = list.iter().find(|f| f.kind == FindKind::Thing && f.goal.as_ref().is_some_and(|g| g.0 == "zone:commons")).expect("the Commons holds a machine");
    let home_room = list.iter().find(|f| f.kind == FindKind::Room && f.goal.as_ref().is_some_and(|g| g.0 == "plot:r0-32-0")).expect("your home has a named room");
    let bench = list.iter().find(|f| f.name.starts_with("Workbench") && f.goal.as_ref().is_some_and(|g| g.0 == "zone:pod-r0-32-0")).expect("your pod has a workbench");
    targets.extend([commons_thing.id.as_str(), home_room.id.as_str(), bench.id.as_str()]);
    let mut pairs: Vec<(&str, &str)> = targets.into_iter().map(|to| ("home:r0-32-0", to)).collect();
    pairs.push((bench.id.as_str(), "zone:commons"));
    let routes: Vec<serde_json::Value> = pairs
        .iter()
        .map(|(from, id)| {
            let f = by_id(&list, id);
            let n = node_of[id];
            let goal = if f.whole_place { Goal::Place(ways.nodes[n].place) } else { Goal::Node(n) };
            let r = ways.route(node_of[from], goal).unwrap_or_else(|| panic!("a way reaches {id} from {from}"));
            let mut at = ways.nodes[node_of[from]].place;
            let legs: Vec<String> = r
                .legs
                .iter()
                .map(|l| {
                    let words = leg_words(&ship, &ways, &levels, l, at);
                    at = l.place;
                    words
                })
                .collect();
            serde_json::json!({ "from": from, "to": id, "length_m": r2(r.length_m), "time_s": r2(r.time_s), "legs": legs, "words": walk_words(r.length_m, r.time_s, r.rides()) })
        })
        .collect();
    let near = by_id(&list, "home:r0-32-0").at;
    let queries = ["commons".to_string(), zone_words_lower("street-16"), FindKind::Hangar.word().to_lowercase(), FindKind::Store.word().to_lowercase(), "mushroom".to_string(), "freezer".to_string()];
    let searches: Vec<serde_json::Value> = queries
        .iter()
        .map(|q| serde_json::json!({ "query": q, "near": "home:r0-32-0", "ids": finds::search(&list, q, Some(near), MOST_RESULTS).iter().map(|f| f.id.clone()).collect::<Vec<_>>() }))
        .collect();
    serde_json::json!({
        "_generated": "By the app (src/gui/pages/maps/search_tests.rs, `the_web_ship_plan_finds_are_current`) from the ship generated from data/ship/, data/homes/, data/machines/ship.ron, your household's data/machines/home_cell.ron and data/rooms.ron. Do not edit by hand: run HUMANITY_WRITE_SHIP_PLAN=1 node scripts/lib-tests.js the_web_ship_plan to write it and ship_plan.json again after a change to the ship or the household.",
        "ship": ship.id,
        "walk_mps": WALK_MPS,
        "most_results": MOST_RESULTS,
        "home": "home:r0-32-0",
        "finds": finds_json,
        "places": places,
        "nodes": nodes_json,
        "edges": edges,
        "checks": { "routes": routes, "searches": searches },
    })
}

/// A street's words in lower case, as a person might type them.
fn zone_words_lower(id: &str) -> String {
    humanity_ship::room_types::zone_words(id, "").to_lowercase()
}

/// THE WEB'S FIND IS THE APP'S: data/maps/ship_find.json is what the app makes of the shipped ship
/// today (`web_ship_find`). Fails when the ship, its machines or its rooms changed and the file was
/// not written again (`HUMANITY_WRITE_SHIP_PLAN=1` writes it).
///
/// Seen red 2026-12-20 before the file was written: "data/maps/ship_find.json is not the app's finds
/// on the shipped ship (missing); write it again with HUMANITY_WRITE_SHIP_PLAN=1".
#[test]
fn the_web_ship_plan_finds_are_current() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/maps/ship_find.json");
    let want = serde_json::to_string(&web_ship_find()).expect("the finds serialise") + "\n";
    if std::env::var("HUMANITY_WRITE_SHIP_PLAN").as_deref() == Ok("1") {
        std::fs::write(&path, &want).expect("write data/maps/ship_find.json");
    }
    let have = std::fs::read_to_string(&path).map(|t| t.replace("\r\n", "\n"));
    let why = match &have {
        Ok(t) if *t == want => return,
        Ok(_) => "stale",
        Err(_) => "missing",
    };
    panic!("data/maps/ship_find.json is not the app's finds on the shipped ship ({why}); write it again with HUMANITY_WRITE_SHIP_PLAN=1");
}

/// The Find panel never stands on the layers' buttons: narrower beside them where they reach far to the
/// left (the operator's screen with the text at 200%, his numbers), under them where even that is too
/// narrow (BUG-762).
///
/// Seen red 2026-12-25 with the panel placed by the map's width alone: "buttons from 550.5: the panel is at [362.0 243.0], 194 wide".
#[test]
fn the_find_box_stands_clear_of_the_layers_buttons() {
    let canvas = Rect::from_min_size(Pos2::new(354.0, 205.0), Vec2::new(600.0, 467.0));
    for left in [900.0, 550.5, 480.0] {
        let bar = Rect::from_min_max(Pos2::new(left, 243.0), Pos2::new(946.0, 265.0));
        let (at, width) = place(canvas, bar);
        let clear = at.x + width <= bar.left() || at.y >= bar.bottom();
        assert!(clear && width >= 180.0, "buttons from {left}: the panel is at {at:?}, {width} wide");
    }
}
