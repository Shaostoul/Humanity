//! Tests of setting the shared world's day (world_date.rs).
use super::*;
use crate::relay::admin::{check_inputs, find, world, Caller, Inputs};
use crate::relay::storage::lying::{Laid, Now, PutDown};
use crate::relay::storage::Storage;
use humanity_systems::giving::{Goods, Rules};
use humanity_systems::ship_air::AirEvent;
use serde_json::json;

fn day_in(day: i64) -> Inputs {
    Inputs(json!({ "day": day }).as_object().unwrap().clone())
}

fn owner() -> Caller {
    Caller { key: "op".into(), role: "admin".into() }
}

/// EVERYTHING THE WORLD KEEPS A TIME FOR IS AS FAR OFF AS IT WAS, back to day 1 and on to a later one.
#[test]
fn what_was_to_come_is_as_far_off_as_before() {
    let mut w = GameWorld::new();
    w.game_time = 811.6 * DAY_S;
    let (id, eater) = w.entities.iter_mut().find(|(_, e)| e.components.get("next_meal_at").is_some()).expect("somebody of the crew eats");
    let id = *id;
    eater.components["next_meal_at"] = json!(811.6 * DAY_S + 3600.0);
    eater.last_update = 811.6 * DAY_S - 5.0;
    w.player_next_meal.insert("ann".into(), 811.6 * DAY_S + 60.0);
    w.fleet_power_last.insert("ann".into(), 811.6 * DAY_S - 60.0);
    w.air_events = vec![AirEvent { kind: "lamps_out".into(), ring: 0, began: 801.6, mended: Some(810.6) }];
    let off = |w: &GameWorld| {
        let (now, e) = (w.game_time, &w.entities[&id]);
        let (air, day) = (&w.air_events[0], w.air_day());
        [e.components["next_meal_at"].as_f64().unwrap() - now, e.last_update - now, w.player_next_meal["ann"] - now, w.fleet_power_last["ann"] - now, air.began - day, air.mended.unwrap() - day]
    };
    let before = off(&w);
    assert_eq!(w.day(), 812);
    for day in [1, 40, 812] {
        w.set_day(day);
        assert_eq!(w.day(), day);
        assert!((w.game_time.rem_euclid(DAY_S) - 0.6 * DAY_S).abs() < 1.0, "day {day}: the hour changed");
        let now = off(&w);
        assert!(before.iter().zip(&now).all(|(a, b)| (a - b).abs() < 1e-3), "day {day}: {before:?} became {now:?}");
    }
}

/// AN OWNER SETS IT FROM THE APP: every game hears the new clock, the server has it after a restart, food that lies about is no fresher
/// and no older, and a day that is none is refused.
#[tokio::test]
async fn an_owner_sets_the_day_and_every_game_hears_it() {
    let state = Arc::new(RelayState::new(Storage::open_temp("world_day")));
    state.game_world.write().await.game_time = 500.25 * DAY_S;
    let now = |world_s: f64| Now { real_s: 1_800_000_000, world_s };
    let bread = Goods { item: "bread".into(), qty: 1, age_s: 100.0, ..Default::default() };
    let bread = Laid { id: "1".into(), goods: bread, at: [0.0; 3], by: "Ann".into(), by_key: "ann".into(), lent: false };
    let PutDown::Lies(lies, _) = state.db.put_down("home", bread, None, now(500.25 * DAY_S - 7200.0), &Rules::default(), &|_| true).expect("put down") else { panic!("it does not lie there") };
    let mut rx = state.broadcast_tx.subscribe();

    let ran = world::day(state.clone(), owner(), day_in(1)).await.expect("set");
    assert_eq!(ran.message, "It was day 501 in the shared world, and is day 1 now.");
    let mut heard = None;
    while let Ok(m) = rx.try_recv() {
        if let RelayMessage::System { message } = m {
            heard = message.strip_prefix("__game__:").and_then(|p| serde_json::from_str::<serde_json::Value>(p).ok()).filter(|v| v["type"] == "game_time_sync").or(heard);
        }
    }
    assert_eq!(heard.expect("nobody heard the new clock")["game_time"].as_f64(), Some(0.25 * DAY_S));
    let got = state.db.pick_up("bo", "home-bo", &lies.id, now(0.25 * DAY_S), &|_| true).expect("picked up").expect("it lies there");
    assert!((got.line.goods.age_s - 7300.0).abs() < 1e-3, "the bread is {} s old", got.line.goods.age_s);

    let mut again = GameWorld::new();
    assert!(again.restore_from_db(&state.db), "nothing was kept");
    assert_eq!(again.day(), 1, "after a restart");

    let def = find("world.day").expect("listed");
    for (day, taken) in [(0, false), (-3, false), (1, true), (36_500, true), (36_501, false)] {
        assert_eq!(check_inputs(def, &json!({ "day": day })).is_ok(), taken, "day {day}");
    }
}
