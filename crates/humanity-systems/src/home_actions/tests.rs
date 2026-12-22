//! The one judge on small homes made here (the walk-up card's and the page's presses through the
//! engine are engine/home_acts.rs's tests). Each test was seen red first; the red is in its comment.

use super::*;
use humanity_core::ecs::components::{AsteroidBody, AutoRefine, MachineInstanceId, MachineType, PowerConsumer, SpaceHeater, Thermostat};

const RECIPES: &str = "id,name,category,inputs,outputs,craft_time_sec,station_required,skill_required,skill_level,description
smelt_iron,Smelt Iron,smelting,iron_ore_0:2|coal_0:1,iron_beads_g:5000,10,smelter_0,metallurgy,1,x
smelt_copper,Smelt Copper,smelting,copper_ore_0:2|coal_0:1,copper_beads_g:2800,10,smelter_0,metallurgy,1,x
grind_flour,Grind Flour,refining,wheat_0:2,flour_0:1,10,grain_mill_0,,0,x
";

/// A home with a smelter (automated, on the grid), a heater with a thermostat, a solar panel (no
/// switch) and an asteroid, the recipes and the drone's channels.
fn home() -> (hecs::World, DataStore) {
    let mut world = hecs::World::new();
    world.spawn((
        AutoRefine { recipe_id: "smelt_iron".into(), keep: Some(20) },
        AutoDefault("smelt_iron".into()),
        PowerConsumer { draw_watts: 2000.0, priority: 3, enabled: true },
        MachineInstanceId("smelter_1".into()),
        MachineType("smelter".into()),
    ));
    world.spawn((
        SpaceHeater { heat_w: 1500.0, watts: 1500.0, setpoint_c: 24.0 },
        Thermostat { min_c: 10.0, max_c: 30.0 },
        PowerConsumer { draw_watts: 1500.0, priority: 4, enabled: true },
        MachineInstanceId("heater_1".into()),
        MachineType("heater".into()),
    ));
    world.spawn((
        humanity_core::ecs::components::PowerGenerator { output_watts: 300.0, fuel_per_second: 0.0, active: true },
        MachineInstanceId("solar_1".into()),
        MachineType("solar_panel".into()),
    ));
    world.spawn((AsteroidBody { id: "a3".into(), name: "A-3".into(), classification: "M".into(), ores: vec![("iron_ore_0".into(), 50.0)], position: [10.0, 0.0, 0.0] },));
    let mut data = DataStore::new();
    data.insert("recipe_registry", RecipeRegistry::from_csv(RECIPES.as_bytes()).unwrap());
    data.insert("commission_drone", Mutex::new(Option::<Order>::None));
    data.insert("auto_mine_order", Mutex::new(Option::<Order>::None));
    (world, data)
}

fn press(id: &str, seen_v: Option<u64>, act: Act) -> Action {
    Action { id: id.into(), seen_v, act }
}

fn device(name: &str) -> Sender {
    Sender { key: THIS_COMPUTER.into(), device: name.into(), admin: false }
}

fn recipe_of(world: &hecs::World, id: &str) -> (String, Option<u32>) {
    let a = world.get::<&AutoRefine>(machine(world, id).unwrap()).unwrap();
    (a.recipe_id.clone(), a.keep)
}

fn makes(recipe: &str, keep: Option<u32>) -> Act {
    Act::Makes { machines: Machines::Ids(vec!["smelter_1".into()]), recipe: recipe.into(), keep }
}

/// THE SAME ACTION FROM THE CARD AND FROM THE PAGE (the plan's first proof): the walk-up card's press
/// (on the machine itself, no view version) and the page's (on view 1) leave the same machine, the
/// same settings and the same answer, and a recipe of another station is refused with the same reason
/// from both. Seen red 2026-11-29 with the fresh rule treating a press with no version as stale
/// (`seen_v.unwrap_or(0)`): the card's press was "Refused { Stale }" where the page's was done.
#[test]
fn the_same_action_from_the_card_and_the_page_leaves_the_same_state_and_the_same_refusal() {
    // Each surface on a home of its own, where the phone had changed the smelter's keep at view 1:
    // the card presses on the machine itself (no version), the page on view 2 (it saw that change).
    let run = |seen_v: Option<u64>| {
        let (mut world, data) = home();
        let mut host = Host::default();
        host.version = 1;
        let other = act(&mut host, &mut world, &data, &device("phone"), &press("p0", Some(1), makes("smelt_iron", Some(5))), 0);
        assert_eq!(other, Answer::Done { changed: true });
        let me = Sender::this_computer();
        let done = act(&mut host, &mut world, &data, &me, &press("m1", seen_v, makes("smelt_copper", Some(12))), 10);
        let refused = act(&mut host, &mut world, &data, &me, &press("m2", seen_v, makes("grind_flour", None)), 20);
        (done, refused, recipe_of(&world, "smelter_1"), host.settings())
    };
    let card = run(None);
    let page = run(Some(2));
    assert_eq!(card.0, Answer::Done { changed: true }, "the card's press");
    assert_eq!(card, page, "the card and the page leave the same state and the same answers");
    assert_eq!(card.1, Answer::Refused { reason: Reason::NotItsRecipe { recipe: "grind_flour".into() } });
    assert_eq!(card.2, ("smelt_copper".to_string(), Some(12)));
}

/// A STALE PRESS IS REFUSED ONCE (section 4.6): the desk turned the heater off after the phone's view
/// 3 was built; the phone, pressing "on" on view 3, is refused with what it is now and when; pressing
/// again (a new press, the same old view) applies it, and so does a press on a newer view. Seen red
/// 2026-11-29 with `told` never written: the second press was refused again ("Refused { Stale }").
#[test]
fn a_stale_seen_v_is_refused_once() {
    let (mut world, data) = home();
    let mut host = Host::default();
    host.version = 3;
    let heater = || Machines::Ids(vec!["heater_1".into()]);
    let off = Act::Power { machines: heater(), on: false };
    assert_eq!(act(&mut host, &mut world, &data, &device("desk"), &press("d1", None, off.clone()), 0), Answer::Done { changed: true });
    let on = Act::Power { machines: heater(), on: true };
    let first = act(&mut host, &mut world, &data, &device("phone"), &press("p1", Some(3), on.clone()), 10);
    assert_eq!(first, Answer::Refused { reason: Reason::Stale { now: off.clone(), at: 0.0 } }, "the first stale press");
    assert!(world.get::<&SwitchedOff>(machine(&world, "heater_1").unwrap()).is_ok(), "still off");
    let again = act(&mut host, &mut world, &data, &device("phone"), &press("p2", Some(3), on.clone()), 20);
    assert_eq!(again, Answer::Done { changed: true }, "pressed again, on the same old view");
    assert!(world.get::<&SwitchedOff>(machine(&world, "heater_1").unwrap()).is_err(), "now on");
    // The desk turns it off again at view 4; the phone, on view 5 (it saw that), is not stale.
    host.version = 4;
    act(&mut host, &mut world, &data, &device("desk"), &press("d2", None, off), 30);
    assert_eq!(act(&mut host, &mut world, &data, &device("phone"), &press("p3", Some(5), on), 40), Answer::Done { changed: true }, "a press on a newer view");
}

/// A TARGET ALREADY TRUE IS A NO-OP, NEVER A REFUSAL (section 4.6), even on a stale view: the heater
/// is on and the smelter keeps 20, so "on" and "makes iron, keeps 20" are done and change nothing, and
/// after another device set the setpoint to 20, a stale press of 20 is done too. Seen red 2026-11-29
/// with the fresh rule checked before "already true": the stale press of 20 was refused.
#[test]
fn a_target_already_true_is_a_no_op() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let heater = || Machines::Ids(vec!["heater_1".into()]);
    let unchanged = Answer::Done { changed: false };
    assert_eq!(act(&mut host, &mut world, &data, &device("desk"), &press("a", Some(0), Act::Power { machines: heater(), on: true }), 0), unchanged);
    assert_eq!(act(&mut host, &mut world, &data, &device("desk"), &press("b", Some(0), makes("smelt_iron", Some(20))), 0), unchanged);
    assert!(host.settings().is_empty(), "a no-op records no setting: {:?}", host.settings());
    let set20 = Act::Setpoint { machines: heater(), celsius: 20.0 };
    assert_eq!(act(&mut host, &mut world, &data, &device("desk"), &press("c", None, set20.clone()), 0), Answer::Done { changed: true });
    assert_eq!(act(&mut host, &mut world, &data, &device("phone"), &press("d", Some(0), set20), 0), unchanged, "stale, but already true");
    let mine = Act::KeepMining { order: None };
    assert_eq!(act(&mut host, &mut world, &data, &device("desk"), &press("e", None, mine), 0), unchanged, "no standing order, none asked");
}

/// WHO: only the home's owner acts on it, and a server's admin who is not the owner is refused in
/// words that say admins do not act on homes (the operator, 2026-11-28). Seen red 2026-11-29 with the
/// admin flag ignored: "Refused { NotYours }".
#[test]
fn only_the_owner_acts_and_admins_do_not() {
    let (mut world, data) = home();
    let mut host = Host::new("owner_key");
    let a = press("x", None, makes("smelt_copper", None));
    let stranger = Sender { key: "someone".into(), device: "d".into(), admin: false };
    let admin = Sender { key: "admin_key".into(), device: "d".into(), admin: true };
    assert_eq!(act(&mut host, &mut world, &data, &stranger, &a, 0), Answer::Refused { reason: Reason::NotYours });
    assert_eq!(act(&mut host, &mut world, &data, &admin, &press("y", None, makes("smelt_copper", None)), 0), Answer::Refused { reason: Reason::AdminsDoNotAct });
    assert_eq!(recipe_of(&world, "smelter_1").0, "smelt_iron", "nothing changed");
    let owner = Sender { key: "owner_key".into(), device: "d".into(), admin: true };
    assert_eq!(act(&mut host, &mut world, &data, &owner, &press("z", None, makes("smelt_copper", None)), 0), Answer::Done { changed: true }, "an admin who owns the home acts on it as its owner");
}

/// WHAT: a machine that is not here, a control it does not take (the solar panel has no switch, the
/// smelter no thermostat), a setpoint out of its range, a keep of nothing, an unknown asteroid and a
/// manifest past the hold are each refused with their own reason. Seen red 2026-11-29 with the solar
/// panel given a switch (`takes_switch` true for any generator): it was "Done".
#[test]
fn what_a_machine_does_not_take_is_refused() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let me = Sender::this_computer();
    let mut n = 0u32;
    let mut try_act = |act_: Act| {
        n += 1;
        act(&mut host, &mut world, &data, &me, &press(&format!("w{n}"), None, act_), u64::from(n) * 2_000)
    };
    let refused = |r: Reason| Answer::Refused { reason: r };
    assert_eq!(try_act(Act::Power { machines: Machines::Ids(vec!["nope".into()]), on: false }), refused(Reason::NoSuchMachine { machine: "nope".into() }));
    assert_eq!(try_act(Act::Power { machines: Machines::Every("solar_panel".into()), on: false }), refused(Reason::NoSuchControl { machine: "solar_panel".into() }));
    assert_eq!(try_act(Act::Setpoint { machines: Machines::Every("smelter".into()), celsius: 20.0 }), refused(Reason::NoSuchControl { machine: "smelter".into() }));
    assert_eq!(try_act(Act::Setpoint { machines: Machines::Every("heater".into()), celsius: 35.0 }), refused(Reason::SetpointOutOfRange { min: 10.0, max: 30.0 }));
    assert_eq!(try_act(makes("smelt_copper", Some(0))), refused(Reason::KeepOutOfRange { item: "copper_beads_g".into(), max: max_keep("copper_beads_g") }));
    let trip = |target: &str, units: u32| Act::DroneTrip { target: target.into(), manifest: vec![("iron_ore_0".into(), units)], keep: false };
    assert_eq!(try_act(trip("b9", 5)), refused(Reason::NoSuchAsteroid { target: "b9".into() }));
    assert_eq!(try_act(trip("a3", crate::mining::DRONE_CAPACITY + 1)), refused(Reason::BadShape));
    assert_eq!(try_act(trip("a3", 5)), Answer::Done { changed: true }, "a trip the hold carries");
}

/// THE DRONE: a trip sets the commission and, with Keep mining, the standing order; the same trip
/// again is done and unchanged; a different trip while the drone is out is refused as busy; and Keep
/// mining off clears the order. Seen red 2026-11-29 with the busy check left out: the second trip was
/// "Done { changed: true }" while the drone flew the first.
#[test]
fn the_drone_takes_one_trip_and_keeps_mining_it() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let me = Sender::this_computer();
    let order: Order = ("a3".into(), vec![("iron_ore_0".into(), 5)]);
    let trip = Act::DroneTrip { target: order.0.clone(), manifest: order.1.clone(), keep: true };
    assert_eq!(act(&mut host, &mut world, &data, &me, &press("t1", None, trip.clone()), 0), Answer::Done { changed: true });
    assert_eq!(commission(&data), Some(order.clone()));
    assert_eq!(crate::mining::standing_order(&data), Some(order.clone()));
    assert_eq!(act(&mut host, &mut world, &data, &me, &press("t2", None, trip), 0), Answer::Done { changed: false }, "the same trip again");
    // It takes off (the drone system's next tick).
    *data.get::<Mutex<Option<Order>>>("commission_drone").unwrap().lock().unwrap() = None;
    world.spawn((Drone { home: 0, target: "a3".into(), manifest: order.1.clone(), phase: humanity_core::ecs::components::DronePhase::Outbound, phase_time: 0.0, cargo: Vec::new(), home_pos: [0.0; 3], target_pos: [10.0, 0.0, 0.0] },));
    let other = Act::DroneTrip { target: "a3".into(), manifest: vec![("iron_ore_0".into(), 2)], keep: false };
    assert_eq!(act(&mut host, &mut world, &data, &me, &press("t3", None, other), 0), Answer::Refused { reason: Reason::DroneBusy { target: "a3".into() } });
    assert_eq!(act(&mut host, &mut world, &data, &me, &press("t4", None, Act::KeepMining { order: None }), 0), Answer::Done { changed: true });
    assert_eq!(crate::mining::standing_order(&data), None, "Keep mining off");
}

/// A RESEND IS ANSWERED, NOT APPLIED AGAIN (section 4.3), and THE BUCKET (section 5): the same id is
/// answered with its first answer even after the machine changed again; ten presses go at once, the
/// eleventh is refused for pace and is judged again (not answered from memory) a second later. Seen
/// red 2026-11-29 with the refusal for pace kept for resends: the resend a second later was still
/// "RateLimited".
#[test]
fn a_resend_gets_its_first_answer_and_the_bucket_meters_a_flood() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let me = Sender::this_computer();
    let a = press("same", None, makes("smelt_copper", None));
    assert_eq!(act(&mut host, &mut world, &data, &me, &a, 0), Answer::Done { changed: true });
    act(&mut host, &mut world, &data, &me, &press("other", None, makes("smelt_iron", None)), 0);
    assert_eq!(act(&mut host, &mut world, &data, &me, &a, 0), Answer::Done { changed: true }, "the first answer");
    assert_eq!(recipe_of(&world, "smelter_1").0, "smelt_iron", "and the resend was not applied again");
    let mut host = Host::default();
    let heater = || Machines::Ids(vec!["heater_1".into()]);
    for i in 0..10u32 {
        let c = 10.0 + i as f32;
        assert_eq!(act(&mut host, &mut world, &data, &me, &press(&format!("f{i}"), None, Act::Setpoint { machines: heater(), celsius: c }), 0), Answer::Done { changed: true }, "press {i}");
    }
    let flood = press("f10", None, Act::Setpoint { machines: heater(), celsius: 25.0 });
    assert_eq!(act(&mut host, &mut world, &data, &me, &flood, 0), Answer::Refused { reason: Reason::RateLimited });
    assert_eq!(act(&mut host, &mut world, &data, &me, &flood, 1_000), Answer::Done { changed: true }, "a second later the same press goes");
}

/// THE PERSON'S SETTINGS COME BACK ON A MACHINE RESPAWNED AS ITS DATA MADE IT: a reload spawns the home
/// from its layout, each machine on its data's recipe, and since the review of 2026-11-29 (BUG-433)
/// this record is the only one that brings a pick back (`machine_levels` no longer carries the
/// recipe). Settings saved, restored into a new host and enforced on a fresh world bring back the
/// recipe, the switch and the setpoint. Seen red 2026-11-29 with `enforce` doing nothing: "the smelter
/// after the reload", left ("smelt_iron", Some(20)).
#[test]
fn the_settings_come_back_on_a_respawned_home() {
    let (mut world, mut data) = home();
    register(&mut data);
    let me = Sender::this_computer();
    for (id, a) in [
        ("s1", makes("smelt_copper", Some(7))),
        ("s2", Act::Power { machines: Machines::Every("smelter".into()), on: false }),
        ("s3", Act::Setpoint { machines: Machines::Every("heater".into()), celsius: 18.0 }),
    ] {
        assert_eq!(act_here(&mut world, &data, &me, &press(id, None, a), 0, None), Answer::Done { changed: true });
    }
    let saved = settings_for_save(&data);
    let json = serde_json::to_string(&saved).unwrap();
    let back: Vec<MachineSetting> = serde_json::from_str(&json).unwrap();
    // The reload: a fresh world spawned from the data, a fresh host given the save's settings.
    let (mut world, mut data) = home();
    register(&mut data);
    restore_settings(&data, &back);
    enforce(&mut world, &data);
    assert_eq!(recipe_of(&world, "smelter_1"), ("smelt_copper".to_string(), Some(7)), "the smelter after the reload");
    assert!(world.get::<&SwitchedOff>(machine(&world, "smelter_1").unwrap()).is_ok(), "still switched off");
    assert_eq!(world.get::<&SpaceHeater>(machine(&world, "heater_1").unwrap()).unwrap().setpoint_c, 18.0);
}

/// The view's switches: one fold per type with a switch or a thermostat (the solar panel has
/// neither), how many are on, and the heaters' setpoint and range. Seen red 2026-11-29 with every
/// generator given a switch: "the solar panel has no switch", left ["heater", "smelter",
/// "solar_panel"].
#[test]
fn the_switch_folds_count_what_is_on() {
    let (mut world, data) = home();
    let mut host = Host::default();
    act(&mut host, &mut world, &data, &Sender::this_computer(), &press("o", None, Act::Power { machines: Machines::Every("smelter".into()), on: false }), 0);
    let folds = switch_folds(&world);
    let kinds: Vec<&str> = folds.iter().map(|f| f.machine.as_str()).collect();
    assert_eq!(kinds, vec!["heater", "smelter"], "the solar panel has no switch");
    assert_eq!((folds[0].count, folds[0].on, folds[0].setpoint), (1, Some(1), Some((24.0, 10.0, 30.0))));
    assert_eq!((folds[1].count, folds[1].on), (1, Some(0)), "smelter on {:?}", folds[1].on);
}

// ── The review of 2026-11-29 ────────────────────────────────────────────────────────────────

/// A STRANGER'S FLOOD IS METERED AND KEEPS NOTHING (the review, defect 1): a key that does not own
/// the home sending fifty presses at once, each with a fresh id, gets ten answers ("not yours") and
/// forty refusals for pace, and the host keeps none of their answers, so a stranger can neither fill
/// its memory nor make it do more work than the bucket allows. (As first built the bucket was reached
/// only after Who and What, so every one of these was answered and kept.) Seen red 2026-11-29 with the
/// presses left unmetered: "metered", left 0.
#[test]
fn a_strangers_flood_is_metered_and_keeps_nothing() {
    let (mut world, data) = home();
    let mut host = Host::new("owner_key");
    let stranger = Sender { key: "stranger".into(), device: "d".into(), admin: false };
    let paced = (0..50)
        .map(|i| act(&mut host, &mut world, &data, &stranger, &press(&format!("s{i}"), None, makes("smelt_copper", None)), 0))
        .filter(|a| *a == Answer::Refused { reason: Reason::RateLimited })
        .count();
    assert_eq!(paced, 40, "metered");
    assert!(host.answers.is_empty() && host.answer_order.is_empty(), "a stranger's answers are kept: {}", host.answers.len());
    assert_eq!(recipe_of(&world, "smelter_1").0, "smelt_iron", "and nothing changed");
}

/// A MALFORMED PRESS IS REFUSED BEFORE ANYTHING IS COUNTED OR KEPT (the review, defect 1): an id of a
/// kilobyte, an empty one and a key past its cap are refused as bad shape, the host keeps nothing of
/// them and they take no token, so the owner's next ten presses all go. (As first built the id's
/// length was checked only after Who, and the whole id kept with its answer.) Seen red 2026-11-29 with
/// the shape check taken out: the kilobyte id was applied, left Done { changed: true }.
#[test]
fn a_malformed_press_is_refused_before_anything_is_kept_or_counted() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let me = Sender::this_computer();
    let bad = Answer::Refused { reason: Reason::BadShape };
    assert_eq!(act(&mut host, &mut world, &data, &me, &press(&"x".repeat(1024), None, makes("smelt_copper", None)), 0), bad);
    assert_eq!(act(&mut host, &mut world, &data, &me, &press("", None, makes("smelt_copper", None)), 0), bad);
    let long_key = Sender { key: "k".repeat(MAX_KEY_LEN + 1), device: "d".into(), admin: false };
    assert_eq!(act(&mut host, &mut world, &data, &long_key, &press("a", None, makes("smelt_copper", None)), 0), bad);
    assert_eq!(host.answers.len(), 0, "nothing kept");
    assert!(host.buckets.is_empty(), "no token taken");
    for i in 0..10 {
        let c = 10.0 + i as f32;
        let a = Act::Setpoint { machines: Machines::Ids(vec!["heater_1".into()]), celsius: c };
        assert_eq!(act(&mut host, &mut world, &data, &me, &press(&format!("p{i}"), None, a), 0), Answer::Done { changed: true }, "press {i}");
    }
}

/// THE OWNER'S KEPT ANSWERS ARE BOUNDED (the review, defect 1): a refused press of the owner's is
/// metered like any other, so twenty at once keep ten answers, not twenty; ten minutes later they are
/// gone; and however many are kept, never more than `MAX_ANSWERS`. (As first built a press refused at
/// What was kept before the bucket was reached.) Seen red 2026-11-29 with the presses left unmetered:
/// "ten kept", left 20.
#[test]
fn the_owners_kept_answers_are_bounded() {
    let (mut world, data) = home();
    let mut host = Host::default();
    let me = Sender::this_computer();
    for i in 0..20 {
        act(&mut host, &mut world, &data, &me, &press(&format!("r{i}"), None, makes("grind_flour", None)), 0);
    }
    assert_eq!(host.answers.len(), 10, "ten kept");
    act(&mut host, &mut world, &data, &me, &press("later", None, makes("grind_flour", None)), ANSWER_KEEP_MS + 1);
    assert_eq!(host.answers.len(), 1, "the old ones expired");
    for i in 0..MAX_ANSWERS + 5 {
        host.keep(&format!("k{i}"), ANSWER_KEEP_MS + 2, Answer::Done { changed: false });
    }
    assert_eq!((host.answers.len(), host.answer_order.len()), (MAX_ANSWERS, MAX_ANSWERS), "capped");
}

/// THE SHIP'S MACHINES ARE NOT THE HOME'S (the review, defect 2): the ship's own machines are merged
/// into every household's layout and marked `ShipMachine`. In the family homestead the Commons' CO2
/// fan is a `tent_co2_fan` like the household's six, so "every tent CO2 fan off" switched it off too,
/// and the walk-up card standing at it offered Turn off. Now the folds count only the home's, a
/// switch for the type leaves the ship's alone, naming it is refused as not this home's, it takes no
/// controls (so the card offers none) and a setting naming it is never put back. Seen red 2026-11-29
/// with the ship's machines counted as the home's: "the home's fans only", left Some(2).
#[test]
fn the_ships_machines_are_not_the_homes() {
    let (mut world, mut data) = home();
    register(&mut data);
    let fan = |world: &mut hecs::World, id: &str| {
        world.spawn((PowerConsumer { draw_watts: 40.0, priority: 4, enabled: true }, MachineInstanceId(id.into()), MachineType("tent_co2_fan".into())))
    };
    fan(&mut world, "tent_co2_fan_0");
    let commons = fan(&mut world, "mushfan_c1");
    world.insert_one(commons, ShipMachine).unwrap();
    let folds = switch_folds(&world);
    let fans = folds.iter().find(|f| f.machine == "tent_co2_fan").map(|f| f.count);
    assert_eq!(fans, Some(1), "the home's fans only");
    assert!(!controls_of(&world, commons).any(), "the card at the Commons' fan offers nothing");
    let me = Sender::this_computer();
    let every = Act::Power { machines: Machines::Every("tent_co2_fan".into()), on: false };
    assert_eq!(act_here(&mut world, &data, &me, &press("a", None, every), 0, None), Answer::Done { changed: true });
    assert!(world.get::<&SwitchedOff>(commons).is_err(), "the Commons' fan is still on");
    let named = Act::Power { machines: Machines::Ids(vec!["mushfan_c1".into()]), on: false };
    let refused = Answer::Refused { reason: Reason::NotInThisHome { machine: "tent_co2_fan".into() } };
    assert_eq!(act_here(&mut world, &data, &me, &press("b", None, named), 0, None), refused);
    // A save made before this, naming the ship's fan: never put back.
    restore_settings(&data, &[MachineSetting { machine: "mushfan_c1".into(), off: true, ..Default::default() }]);
    enforce(&mut world, &data);
    assert!(world.get::<&SwitchedOff>(commons).is_err(), "a setting naming the ship's fan is not put back");
}

/// THE STATION IS THE MACHINE TYPE'S, NOT ITS CURRENT RECIPE'S (the review, defect 3, BUG-433): the
/// judge took a machine's own station from the recipe it runs now, so a smelter whose recipe had been
/// written as `grind_flour` by another path (an older save's `machine_levels`) became a mill: the
/// judge refused it its own iron and let it grind. The station comes from the machine's data
/// (`AutoDefault`) now, for the judge and for `enforce` alike. Seen red 2026-11-29 with the station
/// taken from the current recipe: "its own iron", left Refused { NotItsRecipe { recipe: "smelt_iron" } }.
#[test]
fn the_station_is_the_machine_types_not_its_current_recipe() {
    let (mut world, mut data) = home();
    register(&mut data);
    let smelter = machine(&world, "smelter_1").unwrap();
    world.get::<&mut AutoRefine>(smelter).unwrap().recipe_id = "grind_flour".into();
    let me = Sender::this_computer();
    assert_eq!(act_here(&mut world, &data, &me, &press("a", None, makes("smelt_iron", Some(20))), 0, None), Answer::Done { changed: true }, "its own iron");
    let flour = Answer::Refused { reason: Reason::NotItsRecipe { recipe: "grind_flour".into() } };
    assert_eq!(act_here(&mut world, &data, &me, &press("b", None, makes("grind_flour", None)), 0, None), flour, "never flour");
    restore_settings(&data, &[MachineSetting { machine: "smelter_1".into(), makes: Some(("grind_flour".into(), None)), ..Default::default() }]);
    enforce(&mut world, &data);
    assert_eq!(recipe_of(&world, "smelter_1").0, "smelt_iron", "a setting of another station is not put back");
    let listed: Vec<String> = recipes_for(&world, &data, smelter).into_iter().map(|(id, _)| id).collect();
    assert_eq!(listed, vec!["smelt_copper".to_string(), "smelt_iron".to_string()], "the card lists its own station's");
}

/// A REMOVED MACHINE'S SETTINGS GO WITH IT (the review, defect 4): a new machine of the same type is
/// given the lowest free id, so a smelter switched off and removed would switch off the next smelter
/// built. The engine forgets the removed machine's settings where it despawns it
/// (engine/home_meshes.rs `sync_machine_entities`). Seen red 2026-11-29 with `forget` doing nothing:
/// "the new smelter starts on".
#[test]
fn a_removed_machines_settings_go_with_it() {
    let (mut world, mut data) = home();
    register(&mut data);
    let me = Sender::this_computer();
    act_here(&mut world, &data, &me, &press("a", None, Act::Power { machines: Machines::Ids(vec!["smelter_1".into()]), on: false }), 0, None);
    let old = machine(&world, "smelter_1").unwrap();
    world.despawn(old).unwrap();
    forget(&data, &["smelter_1".to_string()]);
    let new = world.spawn((
        AutoRefine { recipe_id: "smelt_iron".into(), keep: Some(20) },
        AutoDefault("smelt_iron".into()),
        PowerConsumer { draw_watts: 2000.0, priority: 3, enabled: true },
        MachineInstanceId("smelter_1".into()),
        MachineType("smelter".into()),
    ));
    enforce(&mut world, &data);
    assert!(world.get::<&SwitchedOff>(new).is_err(), "the new smelter starts on");
    assert!(settings_for_save(&data).is_empty());
}

/// ENFORCE PUTS BACK ONLY WHAT A PRESS COULD SET (the review, defect 5): it shares the judge's checks,
/// so a save's keep of 0 (which rests a machine for ever), a keep past `max_keep` and a setpoint out
/// of its range are not put back. Seen red 2026-11-29 with enforce's own looser check: "a keep of 0
/// is not put back", left ("smelt_iron", Some(0)).
#[test]
fn enforce_puts_back_only_what_a_press_could_set() {
    let (mut world, mut data) = home();
    register(&mut data);
    for keep in [0, max_keep("iron_beads_g") + 1] {
        restore_settings(&data, &[MachineSetting { machine: "smelter_1".into(), makes: Some(("smelt_iron".into(), Some(keep))), ..Default::default() }]);
        enforce(&mut world, &data);
        assert_eq!(recipe_of(&world, "smelter_1"), ("smelt_iron".to_string(), Some(20)), "a keep of {keep} is not put back");
    }
    restore_settings(&data, &[MachineSetting { machine: "heater_1".into(), celsius: Some(45.0), ..Default::default() }]);
    enforce(&mut world, &data);
    assert_eq!(world.get::<&SpaceHeater>(machine(&world, "heater_1").unwrap()).unwrap().setpoint_c, 24.0, "nor a setpoint past its range");
}
