//! The attacks a server runs (alien invasions rung 5a): what a restart leaves, when one comes, and the owner's
//! drill. That everybody sees the same is src/engine/attack_events_tests.rs.

use super::*;
use crate::relay::flood::key_id;
use crate::relay::handlers::game_interest::Each;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::gameplay_rules::CUSTOM;
use humanity_systems::attacks::{Ask, Outcome, Schedule, Stage};

fn ship() -> ShipAttacks {
    ShipAttacks::new(&humanity_core::storage::data_dir(), shipped())
}

fn someone(n: u64) -> Here {
    Here { key: format!("key{n}"), who: n, eye: in_the_mall((20.0, 40.0)) + Vec3::Y * EYE_HEIGHT_M }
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

    let rules = |level: &str| {
        let mut settings = state.db.get_server_settings().unwrap_or_default();
        settings.gameplay_rules = GameplayRules { preset: CUSTOM.into(), levels: [("attacks".to_string(), level.to_string())].into() };
        state.db.set_server_settings(&settings, "op").expect("the rules are set");
    };
    rules("drills");
    let no = actions::start(state.clone(), who(), Inputs::default()).await.expect_err("drills only");
    assert!(no.message.contains("drills only"), "{}", no.message);
    rules("few");
    actions::start(state.clone(), who(), Inputs::default()).await.expect("started");
    let told = next(&mut rx, "ada", json!("warning")).await;
    assert_eq!(told["told"]["now"]["drill"], false, "{told}");
    running.abort();
}
