//! The attacks a server runs (alien invasions rung 5a): what a restart leaves, when one comes, and the owner's
//! drill. That everybody sees the same is src/engine/attack_events_tests.rs.

use super::*;
use crate::relay::flood::key_id;
use crate::relay::handlers::game_interest::Each;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::gameplay_rules::CUSTOM;
use humanity_systems::attacks::{Ask, Outcome, Schedule, Stage};

/// The shipped ship, with attacks on: they are off unless a server's owner turns them on.
fn ship() -> ShipAttacks {
    let mut s = ShipAttacks::new(&humanity_core::storage::data_dir(), shipped());
    s.level = Level::Few;
    s
}

fn someone(n: u64) -> Here {
    Here { key: format!("key{n}").into(), who: n, eye: in_the_mall((20.0, 40.0)) + Vec3::Y * EYE_HEIGHT_M, away: false }
}

/// The rules of a server that is in Combat.
fn combat() -> GameplayRules {
    GameplayRules { levels: [(harm::SETTING.to_string(), "combat".to_string())].into(), ..Default::default() }
}

/// A RESTART ENDS ONE UNDER WAY as if they had left: a door they had forced is broken and the crew mend it, and the
/// crew who were hurt still are. A drill leaves nothing.
/// RED 2026-12-23 with it carried on as it was saved: the drill was still there, "stage: Inside".
#[test]
fn a_restart_ends_one_under_way() {
    let db = Storage::open_temp("ship_attacks");
    for (ask, broken) in [(Ask::Drill, 0), (Ask::Start, 1)] {
        let mut s = ship();
        let here = [someone(1), someone(2)];
        s.step(&here, STEP_S);
        s.with(|a| a.ask = Some(ask));
        s.step(&here, STEP_S);
        // To the approach, the door and in.
        for _ in 0..3 {
            s.with(|a| a.ask = Some(Ask::Next));
            s.step(&here, STEP_S);
        }
        let hurt = s.with(|a| {
            assert_eq!(a.now.as_ref().map(|n| (n.stage, n.forced)), Some((Stage::Inside, true)), "{ask:?}");
            a.hurt.len()
        });
        assert!(hurt > 0, "whoever was at the door");
        s.save_to_db(&db).expect("it is saved");

        let mut after = ship();
        after.restore_from_db(&db);
        after.with(|a| {
            assert!(a.now.is_none() && a.people.is_empty(), "{ask:?}: {:?}", a.now);
            assert_eq!((a.broken.len(), a.hurt.len()), (broken, hurt * broken), "{ask:?}");
            assert_eq!(a.last, (broken == 1).then_some(Outcome::Stopped));
        });
        assert_eq!(after.welcome()["told"]["now"], Value::Null);
        // The crew mend it, though nobody is on.
        assert_eq!(after.idle(), broken == 0);
        for _ in 0..40 {
            after.step(&[], 100.0);
        }
        assert!(after.idle(), "{ask:?}: the door is never mended: {:?}", after.with(|a| a.clone()));
    }
}

/// Feet on ring 2, town `town`, street `street`.
fn on_hold_street(town: u8, street: u16) -> Vec3 {
    let ship = shipped();
    let homes = humanity_ship::at_home::Homes::of(ship);
    let maps = humanity_systems::combat::hold_live::Maps::of(ship, &homes);
    humanity_systems::combat::hold_live::feet_on(&maps, town, street).expect("a ring 2 street")
}

/// A RING 2 STREET CHANGES HOLD AS PEOPLE STAND THERE, on the server step.
///
/// RED 2027-01-02 with hold_street always 0: standing never raised the street.
#[test]
fn a_ring_2_street_changes_hold_as_people_stand_there() {
    let mut s = ship();
    let start = s.hold_street(1, 5);
    let feet = on_hold_street(1, 5);
    let here: Vec<Here> = (1..=4).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }).collect();
    for _ in 0..3 {
        s.step(&here, 3600.0);
    }
    assert!(s.hold_street(1, 5) > start, "standing raised town 1 street 5 from {start} to {}", s.hold_street(1, 5));
    assert_eq!(s.hold_street(1, 6), start, "the next street, nobody on it");
}

/// HOLD IS SAVED WITH THE SHIP AND READ BACK AFTER A RESTART.
///
/// RED 2027-01-02 with restore leaving hold at the start.
#[test]
fn hold_is_saved_and_read_back_with_the_ship() {
    let db = Storage::open_temp("ship_hold");
    let mut s = ship();
    let feet = on_hold_street(1, 5);
    let here: Vec<Here> = (1..=4).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }).collect();
    for _ in 0..3 {
        s.step(&here, 3600.0);
    }
    let raised = s.hold_street(1, 5);
    assert!(raised > 0.0, "the street was raised before the save");
    s.save_to_db(&db).expect("saved");
    let mut after = ship();
    after.restore_from_db(&db);
    assert!((after.hold_street(1, 5) - raised).abs() < 1e-9, "restart kept hold {raised}, got {}", after.hold_street(1, 5));
}

/// THE SERVER SENDS HOLD with how the attack stands.
///
/// RED 2027-01-02 with welcome carrying no hold.
#[test]
fn the_server_sends_hold() {
    let s = ship();
    let hold = &s.welcome()["hold"];
    assert!(hold["streets"].is_array(), "welcome carries hold: {}", s.welcome());
}

/// RING 1 STAYS HELD: people and aliens on ring 1 do not move any ring 2 street.
///
/// RED 2027-01-02: the old test looked at town 1 street 5 only, so it could stay green. This one compares every street.
#[test]
fn people_on_ring_1_do_not_change_ring_2_hold() {
    let mut s = ship();
    let before = s.hold_all();
    let mall = someone(1).eye - Vec3::Y * EYE_HEIGHT_M;
    s.put_alien(mall);
    let here = [someone(1), someone(2)];
    for _ in 0..3 {
        s.step(&here, 3600.0);
    }
    assert_eq!(s.hold_all(), before, "ring 1 standing left every ring 2 street as it started");
}

/// ONCE A STREET HAS BEEN RAISED, THE SERVER RESTS AGAIN when nobody is on.
///
/// RED 2027-01-02 with idle() asking going_back: "nobody on: idle at once, even while the street goes back".
#[test]
fn idle_after_a_street_is_raised_and_again_at_the_floor() {
    let mut s = ship();
    let feet = on_hold_street(1, 5);
    let here: Vec<Here> = (1..=4).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }).collect();
    for _ in 0..3 {
        s.step(&here, 3600.0);
    }
    assert!(s.hold_street(1, 5) > 0.0, "the street was raised");
    s.step(&[], 0.1);
    assert!(s.idle(), "nobody on: idle at once, even while the street goes back");
    for _ in 0..40 {
        s.step(&[], 3600.0);
    }
    let floor = humanity_systems::combat::hold::Hold::load(&humanity_core::storage::data_dir()).unwrap().floor;
    assert!((s.hold_street(1, 5) - floor).abs() < 1e-6, "empty hours brought it to the floor, got {}", s.hold_street(1, 5));
    assert!(s.idle(), "at the floor, still idle");
}

/// SOMEBODY WHO IS DOWN DOES NOT HOLD A STREET.
///
/// RED 2027-01-02 with step_hold asking only away: street went from 0.0 to 1.0 while four were down.
#[test]
fn people_who_are_down_do_not_hold_a_street() {
    let mut s = ship();
    let start = s.hold_street(1, 5);
    let feet = on_hold_street(1, 5);
    let here: Vec<Here> = (1..=4).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }).collect();
    s.step(&here, 0.1);
    for n in 1..=4 {
        s.down(&format!("key{n}"), true);
    }
    for _ in 0..3 {
        s.step(&here, 3600.0);
    }
    assert_eq!(s.hold_street(1, 5), start, "four people down did not raise the street");
}

/// DURING A WARNING, HOLD DOES NOT SEND AN OLDER TIME LEFT.
///
/// RED 2027-01-02 with words sending self.sent as told when only hold moved: "told left 600 is older than now 554.31116".
#[test]
fn hold_does_not_send_an_older_warning_clock() {
    let mut s = ship();
    let mall = [someone(1), someone(2)];
    s.step(&mall, STEP_S);
    s.with(|a| a.ask = Some(Ask::Start));
    s.step(&mall, STEP_S);
    let left = s.with(|a| a.now.as_ref().map(|n| n.left_s));
    assert!(left.is_some(), "a warning is under way");
    s.with(|a| a.now.as_mut().unwrap().left_s = 600.0);
    let feet = on_hold_street(1, 5);
    let mut here = mall.to_vec();
    here.extend((3..=6).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }));
    let mut hold_msgs = 0;
    for _ in 0..1000 {
        for w in s.step(&here, 0.1) {
            if w.message.get("hold").is_some() {
                hold_msgs += 1;
            }
            if let Some(told) = w.message.get("told") {
                if let Some(said) = told.get("now").and_then(|n| n.get("left_s")).and_then(|v| v.as_f64()) {
                    let now = s.with(|a| a.now.as_ref().map(|n| n.left_s)).unwrap_or(0.0);
                    assert!(said <= now as f64 + 0.05, "told left {said} is older than now {now}");
                }
            }
        }
    }
    assert!(hold_msgs > 0, "hold went out at least once while the warning ran");
}

/// FOUR PEOPLE ON A STREET FOR A MINUTE MAKE AT MOST ONE OR TWO HOLD MESSAGES.
///
/// RED 2027-01-02 with every street sent every second: "a minute sent hold 60 times".
#[test]
fn a_minute_on_a_street_sends_hold_once_or_twice() {
    let mut s = ship();
    let feet = on_hold_street(1, 5);
    let here: Vec<Here> = (1..=4).map(|n| Here { eye: feet + Vec3::Y * EYE_HEIGHT_M + Vec3::Z * (n as f32), ..someone(n) }).collect();
    let mut hold_msgs = 0;
    for _ in 0..60 {
        hold_msgs += s.step(&here, 1.0).iter().filter(|w| w.message.get("hold").is_some()).count();
    }
    assert!(hold_msgs <= 2, "a minute sent hold {hold_msgs} times");
}

/// Feet on ring 2, past the first ring's aft end, `dx` metres apart along x. Ring 1 is where the mall stands, and there
/// nobody is hurt by a person (combat-on-two-rings.md section 2).
fn on_ring_2(dx: f32) -> [Vec3; 2] {
    let floor = shipped().floor.expect("the ring's floor");
    let at = Vec3::new((floor.ends_x[1] + 20.0) as f32, 0.0, 0.0);
    [at, at + Vec3::X * dx]
}

/// A PERSON'S BLOW ON ANOTHER, with no attack under way: it lands in the open, and through a door that stands open because
/// somebody is at it, and not through the wall beside the door; and in Peaceful it takes nothing. On ring 1 it takes nothing
/// even in Combat. Whoever is near hears of it once, and whoever struck does not.
///
/// RED 2026-12-23 with each of: the server tells nobody; every wall is open; nobody opens the doors.
/// RED 2027-01-01 with the mall still hurting in Combat: ring 1 is nobody hurt by a person.
#[test]
fn a_person_strikes_another_where_no_wall_is_between() {
    use humanity_systems::attacks::WAYS_FILE;
    let way = Ways::from_ron(&std::fs::read(humanity_core::storage::data_dir().join(WAYS_FILE)).unwrap()).unwrap().get("mall_goods_door").unwrap().clone();
    // Either side of the wall the goods door is in, 1.4 m apart: `along` metres from the middle of the door.
    let sides = |along: f32| [way.outside, way.inside].map(|(x, z)| in_the_mall((x, z + along)));
    for (rules, hurts) in [(combat(), false), (GameplayRules::default(), false)] {
        let mut s = ship();
        s.play_by(&rules);
        let stand = |s: &mut ShipAttacks, at: [Vec3; 2], seconds: f32| {
            let mut words = Vec::new();
            for _ in 0..(seconds / STEP_S) as usize {
                let here: Vec<Here> = (1..).zip([at[0], at[1], at[0] + Vec3::X * 6.0]).map(|(n, p)| Here { eye: p + Vec3::Y * EYE_HEIGHT_M, ..someone(n) }).collect();
                words.extend(s.step(&here, STEP_S));
            }
            words
        };
        let ask = people_blows::Strike { whom: 2, with: None };
        let open = [in_the_mall((50.0, 30.0)), in_the_mall((51.5, 30.0))];
        stand(&mut s, open, 12.0);
        s.strike_person("key1", &ask).unwrap();
        let words: Vec<Word> = stand(&mut s, open, 1.0).into_iter().filter(|w| w.message["type"] == "game_struck").collect();
        let mut to: Vec<&str> = words.iter().map(|w| w.to.as_deref().unwrap()).collect();
        to.sort();
        assert_eq!(to, ["key2", "key3"]);
        for w in &words {
            assert_eq!((&w.message["blows"][0]["on"], &w.message["blows"][0]["by"], &w.message["blows"][0]["hurts"]), (&json!(2), &json!(1), &json!(hurts)), "{:?}", w.message);
        }
        stand(&mut s, sides(6.0), 2.0);
        assert_eq!(s.strike_person("key1", &ask), Err(No::Walled), "through the wall beside the door");
        stand(&mut s, sides(0.0), 2.0);
        assert_eq!(s.strike_person("key1", &ask), Ok(()), "through the door they both stand at");
        // The dead strike nobody, and are not struck.
        stand(&mut s, open, 1.0);
        s.down("key2", true);
        stand(&mut s, open, 1.0);
        assert_eq!((s.strike_person("key1", &ask), s.strike_person("key2", &people_blows::Strike { whom: 1, with: None })), (Err(No::Nobody), Err(No::Nobody)));
    }
    // Ring 2, Combat: the same blow takes something.
    let mut s = ship();
    s.play_by(&combat());
    assert_eq!(strikes(&mut s, on_ring_2(1.2), false, 11.0), Ok(true), "ring 2, Combat");
}

/// Two people where `at` says for `seconds`, the second of them `away` or not; then the first strikes the second: does it hurt?
fn strikes(s: &mut ShipAttacks, at: [Vec3; 2], away: bool, seconds: f32) -> Result<bool, No> {
    for _ in 0..(seconds / STEP_S).round() as usize {
        let here: Vec<Here> = (1..).zip(at).map(|(n, p)| Here { eye: p + Vec3::Y * EYE_HEIGHT_M, away: away && n == 2, ..someone(n) }).collect();
        s.step(&here, STEP_S);
    }
    s.strike_person("key1", &people_blows::Strike { whom: 2, with: None })?;
    Ok(s.struck.pop().expect("it landed").hurts)
}

/// A HOME IS A SAFE PLACE on the ship as it is: in somebody's garden and in the room at the foot of their lift a blow takes
/// nothing. On ring 1 the mall takes nothing either; on ring 2 a blow in the open does.
///
/// RED 2026-12-23 with each of: nobody looks where the homes are; the server never says which it is.
/// RED 2027-01-01 with a home on ring 2 still hurt.
#[test]
fn a_blow_at_somebodys_home_takes_nothing() {
    let mut s = ship();
    s.play_by(&combat());
    let home = shipped().plots.iter().find(|p| p.id == "r0-32-0").unwrap();
    let (low, _) = home.aabb();
    let pod = shipped().pod.as_ref().unwrap().under(home).origin_vec();
    let beside = |at: Vec3| [at, at + Vec3::X * 1.2];
    assert_eq!(strikes(&mut s, beside(in_the_mall((50.0, 30.0))), false, 11.0), Ok(false), "ring 1, the mall");
    assert_eq!(strikes(&mut s, on_ring_2(1.2), false, 11.0), Ok(true), "ring 2");
    assert_eq!(strikes(&mut s, beside(low + Vec3::new(3.0, 0.0, 3.0)), false, 11.0), Ok(false));
    // All over the pod's floor, where its walls are not between the two.
    let there: Vec<_> = (0..12).map(|i| strikes(&mut s, beside(pod + Vec3::new(1.5 + 3.0 * (i % 3) as f32, 0.0, 2.0 + 3.0 * (i / 3) as f32)), false, 11.0)).collect();
    assert!(there.contains(&Ok(false)) && !there.contains(&Ok(true)), "{there:?}");
}

/// SOMEBODY WHOSE LINE DROPS is out of it: no blow lands on the body that stands there, and nothing takes anything from them for
/// ten seconds after they are back. What their game had said of their being dead it says again; until then they are not.
///
/// RED 2026-12-23 with each of: whoever is away is struck; dead until they say otherwise.
#[test]
fn whoever_comes_back_is_safe_for_a_while() {
    let mut s = ship();
    s.play_by(&combat());
    let at = on_ring_2(1.2);
    assert_eq!(strikes(&mut s, at, false, 11.0), Ok(true));
    s.down("key2", true);
    assert_eq!(strikes(&mut s, at, false, 1.0), Err(No::Nobody), "dead");
    assert_eq!(strikes(&mut s, at, true, 20.0), Err(No::Nobody), "away");
    assert_eq!(strikes(&mut s, at, false, 1.0), Ok(false), "just back");
    assert_eq!(strikes(&mut s, at, false, 10.0), Ok(true));
}

/// Whose line has dropped is read from those the server holds a place for.
///
/// RED 2026-12-23 with nobody is ever away.
#[test]
fn a_place_that_is_held_is_somebody_away() {
    let mut world = GameWorld::new();
    for key in ["ada", "ben"] {
        world.spawn_player(key, [0.0, 2.0, 0.0]);
    }
    let mut keys = HashMap::new();
    let mut here = everybody(&world, &HashMap::from([("ben".to_string(), ())]), &mut keys);
    here.sort_by(|a, b| a.key.cmp(&b.key));
    assert_eq!(here.iter().map(|h| (&*h.key, h.away)).collect::<Vec<_>>(), [("ada", false), ("ben", true)]);

    // A key is copied once, and let go with whoever has it.
    let ben = here[1].who;
    let again = everybody(&world, &HashMap::<String, ()>::new(), &mut keys);
    assert!(again.iter().all(|h| here.iter().any(|b| Arc::ptr_eq(&h.key, &b.key))), "a key was copied again");
    world.entities.remove(&ben);
    let left = everybody(&world, &HashMap::<String, ()>::new(), &mut keys);
    assert_eq!((left.len(), keys.len(), keys.contains_key(&ben)), (1, 1, false), "the key of somebody who left is kept");
}

/// NONE COMES BY ITSELF while fewer people are on than the file as shipped says, two, and its clock does not run;
/// with two the first is a drill. With `enough_on` at 0 none ever does.
/// RED 2026-12-23 with nobody counted: "one came by itself where none should".
#[test]
fn none_comes_until_enough_people_are_on() {
    let mut s = ship();
    s.level = Level::Normal;
    let play = |s: &mut ShipAttacks, here: &[Here], hours: usize| {
        for _ in 0..hours * 60 {
            s.step(here, 60.0);
            if s.with(|a| a.now.is_some()) {
                return true;
            }
        }
        false
    };
    let all: Vec<Here> = (1..=9).map(someone).collect();
    let shipped = s.data.get::<Schedule>(attacks::SCHEDULE_KEY).unwrap().clone();
    assert_eq!(shipped.enough_on, 2);
    s.data.insert(attacks::SCHEDULE_KEY, Schedule { enough_on: 0, ..shipped.clone() });
    assert!(!play(&mut s, &all, 60), "one came by itself where none should");

    s.data.insert(attacks::SCHEDULE_KEY, shipped);
    assert!(!play(&mut s, &all[..1], 60), "one came for one person");
    assert_eq!(s.with(|a| a.played_s), 0.0);
    assert!(play(&mut s, &all[..2], 60), "none came for two");
    assert!(s.with(|a| a.now.as_ref().is_some_and(|n| n.drill)), "the first is a drill");
}

/// What `key` finds of theirs in one message of the relay's queue, in order.
fn own(each: &Each, key: &str) -> Vec<Value> {
    let game = |text: &str| -> Value {
        let frame: Value = serde_json::from_str(text).unwrap();
        serde_json::from_str(frame["message"].as_str().unwrap().strip_prefix("__game__:").unwrap()).unwrap()
    };
    each.for_key(&key_id(key)).iter().map(|frame| game(frame.to_text().unwrap())).collect()
}

/// A WAVE IN A FULL WORLD TAKES ONE PLACE IN THE RELAY'S QUEUE (2026-12-23), though each of 300 people has a word of
/// their own beside the one for everybody, and each is sent theirs in the order they were said. Every socket reads that
/// queue, and past 256 messages it skips what it missed: a chat line, a private message.
///
/// RED 2026-12-23 with a message a word: "the wave is not one message".
#[tokio::test]
async fn a_wave_in_a_full_world_takes_one_place_in_the_queue() {
    let state = RelayState::new(Storage::open_temp("attack_wave"));
    let here: Vec<Here> = (0..300).map(someone).collect();
    let mut words = vec![Word { to: None, message: json!({ "type": "game_attack", "told": 1 }) }];
    words.extend(here.iter().map(|h| Word { to: Some(h.key.clone()), message: json!({ "type": "game_attack", "you": h.who }) }));
    let mut rx = state.broadcast_tx.subscribe();
    tell(&state, &here, words);
    let Ok(RelayMessage::GameEach(each)) = rx.try_recv() else { panic!("the wave is not one message") };
    assert!(rx.try_recv().is_err(), "and nothing more");
    for h in &here {
        assert_eq!(own(&each, &h.key), [json!({ "type": "game_attack", "told": 1 }), json!({ "type": "game_attack", "you": h.who })], "{}", h.key);
    }
    assert!(own(&each, "only_chatting").is_empty());
}

/// The next word `key` is sent that says the attack is in `stage` (null: there is none).
async fn next(rx: &mut tokio::sync::broadcast::Receiver<RelayMessage>, key: &str, stage: Value) -> Value {
    loop {
        let m = tokio::time::timeout(std::time::Duration::from_secs(10), rx.recv()).await.expect("told in time").expect("open");
        let RelayMessage::GameEach(each) = m else { continue };
        let says = |v: &Value| v["type"] == "game_attack" && !v["told"].is_null() && v["told"]["now"]["stage"] == stage;
        if let Some(v) = own(&each, key).into_iter().find(says) {
            return v;
        }
    }
}

/// THE OWNER HOLDS A DRILL and ends it, and starts a real one, by the registry's own actions, over a real relay: everybody
/// in its shared world is told, and somebody who joins half way is welcomed with it. It is refused in words with nobody
/// on, and a real one where the rules have drills only.
/// RED 2026-12-23 with nobody asked whether anybody is on: "A drill was called for everybody in the shared world", which was empty.
#[tokio::test]
async fn an_owner_holds_a_drill() {
    use crate::relay::admin::{attacks as actions, Caller, Inputs};
    let state = Arc::new(RelayState::new(Storage::open_temp("attack_drill")));
    let who = || Caller { key: "op".into(), role: "admin".into() };
    let rules = |level: &str| {
        let mut settings = state.db.get_server_settings().unwrap_or_default();
        settings.gameplay_rules = GameplayRules { preset: CUSTOM.into(), levels: [("attacks".to_string(), level.to_string())].into() };
        state.db.set_server_settings(&settings, "op").expect("the rules are set");
    };
    rules("few");
    assert!(actions::drill(state.clone(), who(), Inputs::default()).await.is_err(), "before the world runs");
    let running = tokio::spawn(run(state.clone()));
    while state.attacks.lock().await.is_none() {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    let no = actions::drill(state.clone(), who(), Inputs::default()).await.expect_err("nobody is on");
    assert!(no.message.contains("Nobody"), "{}", no.message);

    state.game_world.write().await.spawn_player("ada", [0.0, 1.0, 0.0]);
    let mut rx = state.broadcast_tx.subscribe();
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    actions::drill(state.clone(), who(), Inputs::default()).await.expect("held");
    let told = next(&mut rx, "ada", json!("warning")).await;
    assert!(told["told"]["now"]["drill"] == true && told["news"][0]["warned"]["drill"] == true, "{told}");
    assert_eq!(welcome_field(&state).await["told"]["now"]["stage"], "warning");
    assert!(actions::status(state.clone(), who(), Inputs::default()).await.unwrap().message.contains("A drill is under way"));
    assert!(actions::drill(state.clone(), who(), Inputs::default()).await.is_err(), "one at a time");
    actions::stop(state.clone(), who(), Inputs::default()).await.expect("ended");
    next(&mut rx, "ada", Value::Null).await;
    assert!(actions::stop(state.clone(), who(), Inputs::default()).await.is_err(), "nothing is under way");

    rules("drills");
    let no = actions::start(state.clone(), who(), Inputs::default()).await.expect_err("drills only");
    assert!(no.message.contains("drills only"), "{}", no.message);
    rules("few");
    actions::start(state.clone(), who(), Inputs::default()).await.expect("started");
    let told = next(&mut rx, "ada", json!("warning")).await;
    assert_eq!(told["told"]["now"]["drill"], false, "{told}");
    running.abort();
}
