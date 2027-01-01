//! Tests of knocking, the engine's half (home_door.rs), on the shipped ship.
use super::*;

const MINE: &str = "r0-30-0";
const ANNS: &str = "r0-32-0";

/// WHERE A KNOCK IS OFFERED: at the door of a house that is not mine and not open to me, standing in its garden and looking at the
/// door; never at my own, with my back to it, from farther off, or at the garden's edge, which everybody walks over.
#[test]
fn a_knock_is_offered_at_the_door_of_a_shut_house_only() {
    let mut ship = ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some(MINE)).expect("the shipped ship");
    let mut me = Household { my_plot: Some(MINE.into()), ..Default::default() };
    let drawn = |ship: &ShipStructure| humanity_ship::door_panels::ship_panel_placements(ship).into_iter().map(|p| (p, 0.0)).collect::<Vec<_>>();
    // Before the front door of every house design, 2 m out in the garden, at an eye's height.
    let spot = |ship: &ShipStructure, id: &str, x: f32, z: f32| {
        let p = ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("the ship has {id}"));
        p.home_to_ship(Vec3::new(x, 1.7, z))
    };
    let doors = drawn(&ship);
    let mut seen = 0;
    for id in ship.standing_plots().iter().filter(|p| p.kind == "homestead" && p.id != MINE).map(|p| p.id.clone()).collect::<Vec<_>>() {
        let (before, door) = (spot(&ship, &id, 31.5, 32.0), spot(&ship, &id, 31.5, 34.05));
        let inward = (door - before).normalize();
        assert_eq!(door_before(&ship, &me, &doors, before, inward).as_ref(), Some(&id));
        assert_eq!(door_before(&ship, &me, &doors, before, (inward - Vec3::Y * 0.6).normalize()).as_ref(), Some(&id), "looking down at the step");
        let (farther, edge) = (before - inward * 1.5, spot(&ship, &id, -1.5, 31.0));
        for (from, looks, why) in [(before, -inward, "with my back to it"), (farther, inward, "from farther off"), (edge, spot(&ship, &id, 3.0, 31.0) - edge, "at the garden's edge")] {
            assert_eq!(door_before(&ship, &me, &doors, from, looks), None, "{id}: {why}");
        }
        seen += 1;
    }
    assert!(seen >= 6, "{seen} homes stand round mine");
    let mine = (spot(&ship, MINE, 31.5, 32.0), spot(&ship, MINE, 31.5, 34.05));
    assert_eq!(door_before(&ship, &me, &doors, mine.0, mine.1 - mine.0), None, "my own");
    // Let in, the door opens to me and there is nothing to knock at.
    let anns = (spot(&ship, ANNS, 31.5, 32.0), spot(&ship, ANNS, 31.5, 34.05));
    assert!(door_before(&ship, &me, &doors, anns.0, anns.1 - anns.0).is_some(), "Ann's home stands beside mine");
    me.walkable.insert(ANNS.into());
    ship.open.plots.insert(ANNS.into());
    assert_eq!(door_before(&ship, &me, &drawn(&ship), anns.0, anns.1 - anns.0), None, "open to me");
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

/// WHO IS IN MY HOME, for the count of visitors and for showing out whoever I blocked: not who stands in another home.
#[test]
fn who_is_in_my_home_is_seen_there_only() {
    let ship = ShipStructure::load_and_assemble_shipped(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data")), Some(MINE)).expect("the shipped ship");
    let garden = |id: &str| {
        let p = ship.plots.iter().find(|p| p.id == id).expect("a plot of the ship");
        Vec3::new(p.origin.0 + p.size.0 / 2.0, p.origin.1 + 1.7, p.origin.2 + p.size.2 / 2.0)
    };
    let (home, next) = (garden(MINE), garden(ANNS));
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
    let mut gs = GuiState::default();
    gs.build.ship_structure = Some(ship.clone());
    gs.homes.household.my_plot = Some(MINE.into());
    let mut there: Vec<String> = in_my_home(&world, &gs).into_iter().map(|p| p.who).collect();
    there.sort();
    assert_eq!(there, ["bo", "dee"]);
    gs.homes.household.my_plot = None;
    assert!(in_my_home(&world, &gs).is_empty(), "a guest has no home here");
}
