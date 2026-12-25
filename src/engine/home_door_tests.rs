//! Tests of knocking, the engine's half (home_door.rs), on the shipped ship.
use super::*;

const MINE: &str = "r0-30-0";
const ANNS: &str = "r0-32-0";

/// WHERE A KNOCK IS OFFERED: at the gate of a home that is not mine and not open to me, from the street, looking in; never from
/// inside, with my back to it, from across the street, or at a park. For homes on both sides of a street.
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
        for (from, looks, why) in [(before, -inward, "with my back to it"), (before, side, "along the street"), (at + inward * 1.0 + eye, inward, "inside"), (at - inward * 3.5 + eye, inward, "from the middle of the street"), (before + side * 4.0, inward, "farther along its fence")] {
            assert_eq!(gate_before(&ship, &me, from, looks), None, "{id}: {why}");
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
    let bo = json!({ "type": KNOCK, "by": "b0b0", "name": "Bo" });
    let at_door = |gs: &GuiState| gs.homes.door.at_mine().map(|(a, _)| (a.key.clone(), a.name.clone()));
    let mut gs = GuiState::default();
    assert!(heard(&mut gs, &bo, now));
    assert_eq!(at_door(&gs), Some(("b0b0".into(), "Bo".into())));
    assert!(!heard(&mut gs, &json!({ "type": KNOCK }), now), "from nobody");

    let mut off = GuiState::default();
    off.prefs.settings.hear_knocks = false;
    let mut protected = GuiState::default();
    protected.chat.protected.setup.on = true;
    let mut blocked = GuiState::default();
    let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[66; 32]).expect("a seed"), "me", "knock");
    assert!(list.block("b0b0", 1));
    list.remove_file_for_test();
    blocked.chat.block_list = Some(list);
    for (mut gs, why) in [(off, "knocks are off"), (protected, "the protected setup"), (blocked, "I blocked him")] {
        assert!(!heard(&mut gs, &bo, now) && at_door(&gs).is_none(), "{why}");
        assert!(gs.shell.pending_toasts.is_empty() && gs.shell.pending_notices.is_empty());
    }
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

/// SOMEBODY I BLOCKED IS SHOWN OUT OF MY HOME when I see them there: not on the street, not in another home, and nobody else.
#[test]
fn somebody_i_blocked_is_found_in_my_home_only() {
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
            name: "Somebody".into(),
            look: None,
            key: Some(key.into()),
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
    stands(1, "bad1", home);
    stands(2, "bad2", next);
    stands(3, "good", home);
    let mut gs = GuiState::default();
    gs.build.ship_structure = Some(ship.clone());
    gs.homes.household.my_plot = Some(MINE.into());
    assert!(blocked_in_my_home(&world, &gs).is_empty(), "nobody is blocked");
    let mut list = crate::net::block_list::BlockList::in_temp(&crate::net::keys::IdentityKeys::from_seed(&[67; 32]).expect("a seed"), "me", "home");
    assert!(list.block("bad1", 1) && list.block("bad2", 1));
    list.remove_file_for_test();
    gs.chat.block_list = Some(list);
    assert_eq!(blocked_in_my_home(&world, &gs), ["bad1"]);
    gs.homes.household.my_plot = None;
    assert!(blocked_in_my_home(&world, &gs).is_empty(), "a guest has no home here");
}
