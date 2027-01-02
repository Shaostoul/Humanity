//! Tests of knocking, the engine's half (home_door.rs), on the shipped ship.
use super::*;

const MINE: &str = "r0-30-0";
const ANNS: &str = "r0-32-0";

/// A spot of plot `id` at eye height whose distance from the house there is as `wanted`, and the way to look from it towards the house.
fn spot(ship: &ShipStructure, id: &str, wanted: std::ops::Range<f32>) -> (Vec3, Vec3) {
    let p = ship.plots.iter().find(|p| p.id == id).expect("a plot of the ship");
    let off = |at: Vec3| humanity_ship::neighbours::off_house(ship, id, (at.x, at.z)).expect("it stands");
    let on_it = (4..(p.size.0 * 2.0) as i32 - 3).flat_map(|x| (4..(p.size.2 * 2.0) as i32 - 3).map(move |z| Vec3::new(x as f32 * 0.5, 1.7, z as f32 * 0.5)));
    let mut ways = on_it.map(|at| at + Vec3::from(p.origin)).filter(|at| wanted.contains(&off(*at))).flat_map(|at| [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z].map(|way| (at, way)));
    // Towards it, and with nothing of it behind.
    let squarely = |(at, way): &(Vec3, Vec3)| wanted.start == 0.0 || wanted.start > REACH_M || (off(*at + *way * REACH_M) == 0.0 && off(*at - *way * REACH_M) > REACH_M);
    ways.find(squarely).expect("such a spot")
}

/// WHERE A KNOCK IS OFFERED: at the gate of a home that is not mine and not open to me, from the street, looking in, and before its
/// house in the garden, which is everybody's to walk through; never in the house, far off in the garden, with my back to it, from across
/// the street, or at a park. For homes on both sides of a street.
#[test]
fn a_knock_is_offered_at_the_gate_of_a_shut_home_only() {
    let ship = ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some(MINE)).expect("the shipped ship");
    let mut me = Household { my_plot: Some(MINE.into()), ..Default::default() };
    // The gate, and the way in from the street.
    let gate = |id: &str| {
        let p = ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("the ship has {id}"));
        let walk = ship.plot_door_tube(p, None).expect("its front walk");
        let middle = Vec3::new(p.origin.0 + p.size.0 / 2.0, p.origin.1, p.origin.2 + p.size.2 / 2.0);
        let inward = (walk.end_from - walk.end_to).normalize();
        assert!(inward.dot(middle - walk.end_from) > 0.0, "{id}: from the street to the home");
        (walk.end_from, inward)
    };
    let eye = Vec3::Y * 1.7;
    for id in [ANNS, "r0-31-0", "r0-33-0"] {
        let (at, inward) = gate(id);
        let (before, side) = (at - inward * 1.5 + eye, Vec3::new(-inward.z, 0.0, inward.x));
        assert_eq!(gate_before(&ship, &me, before, inward), Some(id.to_string()));
        assert_eq!(gate_before(&ship, &me, before, (inward - Vec3::Y * 0.6).normalize()), Some(id.to_string()), "looking down at the gate");
        for (from, looks, why) in [(before, -inward, "with my back to it"), (before, side, "along the street"), (at - inward * 3.5 + eye, inward, "from the middle of the street"), (before + side * 4.0, inward, "farther along its fence")] {
            assert_eq!(gate_before(&ship, &me, from, looks), None, "{id}: {why}");
        }
        // In its garden, where the homes that stand are those round me there.
        let mut there = ship.clone();
        there.around = Some((at.x, at.z));
        let (before, to_it) = spot(&there, id, 0.5..1.5);
        assert_eq!(gate_before(&there, &me, before, to_it), Some(id.to_string()), "{id}: before the house");
        assert_eq!(gate_before(&there, &me, before, -to_it), None, "{id}: before the house with my back to it");
        for (wanted, why) in [(0.0..0.01, "in the house"), (4.0..99.0, "far off in the garden")] {
            let (from, looks) = spot(&there, id, wanted);
            assert_eq!(gate_before(&there, &me, from, looks), None, "{id}: {why}");
        }
    }
    let (at, inward) = gate(MINE);
    assert_eq!(gate_before(&ship, &me, at - inward + eye, inward), None, "my own");
    let (at, inward) = gate(ANNS);
    me.walkable.insert(ANNS.into());
    assert_eq!(gate_before(&ship, &me, at - inward + eye, inward), None, "open to me");
    let mut parks = ship.plots.iter().filter(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_some());
    let (at, inward) = gate(&parks.next().expect("a park").id);
    assert_eq!(gate_before(&ship, &me, at - inward + eye, inward), None, "a park");
}

/// A KNOCK IS KEPT FROM ME, with nothing said to whoever knocked, when I blocked them, when I switched knocks off, and
/// under the protected setup.
#[test]
fn a_knock_i_do_not_want_to_hear_is_not_heard() {
    crate::config::keep_saves_off_disk();
    let now = Instant::now();
    let bo = json!({ "type": KNOCK, "by": { "who": "b0b0", "name": "Bo" } });
    let at_door = |gs: &GuiState| gs.homes.door.at_mine().map(|(a, _)| (a.who.who.clone(), a.who.called().to_string()));
    // One at a time: a debug build's stack does not hold two of the app's whole state.
    let mut gs = Box::new(GuiState::default());
    assert!(heard(&mut gs, &bo, now));
    assert_eq!(at_door(&gs), Some(("b0b0".into(), "Bo".into())));
    assert!(!heard(&mut gs, &json!({ "type": KNOCK }), now), "from nobody");
    gs.homes.door = Default::default();
    assert!(heard(&mut gs, &json!({ "type": KNOCK, "by": { "who": "c0de" } }), now));
    assert_eq!(at_door(&gs), Some(("c0de".into(), "Somebody".into())), "who does not say who they are");
    gs.homes.door = Default::default();

    let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[66; 32]).expect("a seed"), "me", "knock");
    assert!(list.block("b0b0", "Bo", 1));
    list.remove_file_for_test();
    let mut list = Some(list);
    let said = |gs: &GuiState| (gs.shell.pending_toasts.len(), gs.shell.pending_notices.len());
    let before = said(&gs);
    for why in ["knocks are off", "the protected setup", "I blocked him"] {
        gs.prefs.settings.hear_knocks = why != "knocks are off";
        gs.chat.protected.setup.on = why == "the protected setup";
        gs.chat.block_list = if why == "I blocked him" { list.take() } else { None };
        assert!(!heard(&mut gs, &bo, now) && at_door(&gs).is_none(), "{why}");
        assert_eq!(said(&gs), before, "{why}");
    }
    // With none of them in the way he is heard again.
    gs.chat.block_list = None;
    assert!(heard(&mut gs, &bo, now));
}

/// THE DOOR I KNOCKED AT OPENS for an hour, and no other does, whatever the server says of it.
#[test]
fn a_door_opens_to_me_only_where_i_knocked() {
    let mut gs = GuiState::default();
    let opens = |plot: &str| json!({ "type": LET_IN, "plot": plot, "for_s": 3600.0 });
    assert!(!opened(&mut gs, &opens(ANNS), 1000), "I knocked nowhere");
    gs.homes.door.knock(ANNS.into(), Instant::now());
    assert!(!opened(&mut gs, &opens("r0-28-0"), 1000), "not there");
    assert!(gs.homes.household.let_in_until.is_empty() && gs.shell.pending_toasts.is_empty());
    assert!(opened(&mut gs, &opens(ANNS), 1000));
    assert_eq!(gs.homes.household.let_in_until, [(ANNS.to_string(), 4600)].into_iter().collect());
    assert_eq!(gs.shell.pending_toasts.len(), 1);
}

/// The app's state with my home on `MINE`, held here and standing in `ship`.
fn at_home(ship: &ShipStructure) -> Box<GuiState> {
    let mut gs = Box::new(GuiState::default());
    gs.build.ship_structure = Some(ship.clone());
    gs.homes.household.my_plot = Some(MINE.into());
    let held = humanity_ship::starts::HeldHome { id: MINE.into(), kind: "homestead".into(), start: "homestead".into(), number: None };
    gs.homes.home_answer = Some(humanity_ship::starts::HomeAnswer { plot: Some(held), ..Default::default() });
    gs
}

/// THE SERVER HEARS WHERE MY HOUSE STANDS, once and again when I build on, and only for the home that is mine and stands here: looking round
/// another's as a copy, or with no home, nothing is said.
#[test]
fn the_server_hears_where_my_house_stands() {
    let ship = ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some(MINE)).expect("the shipped ship");
    let mut gs = at_home(&ship);
    let (ws, sent) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(ws);
    let heard = || sent.try_iter().map(|m| serde_json::from_str::<Value>(&m).expect("JSON")).filter(|m| m["type"] == HOUSE).collect::<Vec<_>>();
    say_where_my_house_stands(&mut gs);
    say_where_my_house_stands(&mut gs);
    let first = heard();
    assert_eq!(first.len(), 1, "{first:?}");
    let home = ship.zones.iter().find(|z| z.id == humanity_ship::ship_structure::HOME_ZONE_ID).expect("my home");
    assert_eq!(first[0]["boxes"], json!(Indoors::of(&home.body).boxes()));
    assert!(first[0]["boxes"].as_array().is_some_and(|b| !b.is_empty()));

    // The ship is made again with the same home, and then with its walls taken down.
    gs.build.ship_rev += 1;
    say_where_my_house_stands(&mut gs);
    assert!(heard().is_empty(), "the same house");
    let mine = gs.build.ship_structure.as_mut().unwrap().zones.iter_mut().find(|z| z.id == humanity_ship::ship_structure::HOME_ZONE_ID).unwrap();
    mine.body.walls.clear();
    gs.build.ship_rev += 1;
    say_where_my_house_stands(&mut gs);
    assert_eq!(heard().len(), 1, "another house");

    // Moved with everything as it was: the server forgot it with the old plot.
    gs.homes.household.my_plot = Some(ANNS.into());
    gs.homes.home_answer.as_mut().unwrap().plot.as_mut().unwrap().id = ANNS.into();
    say_where_my_house_stands(&mut gs);
    assert_eq!(heard().len(), 1, "on another plot");

    gs.homes.home_answer = None;
    gs.build.ship_rev += 1;
    say_where_my_house_stands(&mut gs);
    assert!(heard().is_empty() && gs.homes.door.house.is_none(), "no home of mine here");
}

/// WHO IS IN MY HOME, for the count of visitors and for showing out whoever I blocked: not who stands in another home, nor who walks
/// through my garden.
#[test]
fn who_is_in_my_home_is_seen_there_only() {
    let ship = ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some(MINE)).expect("the shipped ship");
    let plot = ship.plots.iter().find(|p| p.id == MINE).expect("my plot");
    let house = Indoors::of(&ship.zones.iter().find(|z| z.id == humanity_ship::ship_structure::HOME_ZONE_ID).expect("my home").body);
    let on_it = || (4..(plot.size.0 * 2.0) as i32 - 3).flat_map(|x| (4..(plot.size.2 * 2.0) as i32 - 3).map(move |z| (x as f32 * 0.5, z as f32 * 0.5)));
    let at = |(x, z): (f32, f32)| Vec3::from(plot.origin) + Vec3::new(x, 1.7, z);
    let home = at(on_it().find(|s| house.holds_well(s.0, s.1, 1.5)).expect("a room"));
    let lawn = at(on_it().find(|s| house.off(s.0, s.1) > 2.0).expect("a garden"));
    let (next, _) = spot(&ship, ANNS, 0.0..0.01);
    let mut world = hecs::World::new();
    let mut stands = |id: u32, key: &str, at: Vec3| {
        world.spawn((RemotePlayer {
            player_id: id,
            person: Person { who: key.into(), ..Default::default() },
            look: None,
            is: None,
            last_position: at,
            target_position: at,
            last_rotation: glam::Quat::IDENTITY,
            target_rotation: glam::Quat::IDENTITY,
            velocity: Vec3::ZERO,
            interpolation_t: 1.0,
            last_update_time: 0.0,
            posture: Default::default(),
            doing: Default::default(),
        },));
    };
    stands(1, "bo", home);
    stands(2, "cy", next);
    stands(3, "dee", home);
    stands(4, "eve", lawn);
    let mut gs = at_home(&ship);
    say_where_my_house_stands(&mut gs);
    let mut there: Vec<String> = in_my_home(&world, &gs).into_iter().map(|p| p.who).collect();
    there.sort();
    assert_eq!(there, ["bo", "dee"]);
    gs.homes.household.my_plot = None;
    assert!(in_my_home(&world, &gs).is_empty(), "a guest has no home here");
}

/// A visitor's knock is not passed on, so the crosshair names no key at a closed home and there is no gate to press at: until
/// 2027-01-01 they read "You knocked." and then that it is not for visitors.
#[test]
fn a_visitor_is_offered_no_knock() {
    let plot = || Some("r0-18-0".to_string());
    assert_eq!(at_the_gate(plot(), false, "E"), (plot(), tf("home_door.knock", &[("key", &"E")])));
    assert_eq!(at_the_gate(plot(), true, "E"), (None, t("home_door.visitors_cannot").to_string()));
    assert_eq!(at_the_gate(None, true, "E"), (None, String::new()));
}
