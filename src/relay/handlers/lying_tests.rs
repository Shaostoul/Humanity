//! Tests of putting things down and picking them up in the shared world (lying.rs): the three messages, and who hears what.

use super::*;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::Storage;
use humanity_core::test_clock::ManualClock;

/// A server with Ada and Ben two metres apart, and Cyn thirty from both.
struct Server {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
    rx: tokio::sync::broadcast::Receiver<RelayMessage>,
}

const FLOOR: f32 = -18.0;

impl Server {
    async fn new(tag: &str) -> Server {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("lying_h_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok());
        for (key, x) in [("ada", 0.0), ("ben", 2.0), ("cyn", 30.0)] {
            state.game_world.write().await.spawn_player(key, [x, FLOOR + 1.7, 0.0]);
        }
        let rx = state.broadcast_tx.subscribe();
        Server { state, clock, rx }
    }

    /// `key` sends this, and what is sent for it: who hears each, in the order of their names, and the message.
    async fn says(&mut self, key: &str, raw: Value) -> Vec<(Vec<String>, Value)> {
        self.clock.advance(std::time::Duration::from_millis(250));
        handle(&self.state, key, raw["type"].as_str().unwrap(), &raw).await;
        self.told()
    }

    fn told(&mut self) -> Vec<(Vec<String>, Value)> {
        let mut out = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            if let RelayMessage::GameTo { to, message } = m {
                let mut to: Vec<String> = to.iter().cloned().collect();
                to.sort();
                out.push((to, serde_json::from_str(message.strip_prefix("__game__:").unwrap()).unwrap()));
            }
        }
        out
    }

    /// Ada puts a rope down at `x`: the id it lies there under.
    async fn put(&mut self, id: &str, x: f32) -> String {
        let told = self.says("ada", down(id, x)).await;
        told[0].1["things"][0]["id"].as_str().unwrap_or_else(|| panic!("{told:?}")).to_string()
    }
}

fn down(id: &str, x: f32) -> Value {
    json!({ "type": "game_put_down", "id": id, "home": "h-ada", "goods": { "item": "rope_0", "qty": 2, "wear": 0, "quality": 0, "age_s": 0.0 }, "at": [x, FLOOR, 0.0] })
}

fn up(id: &str, home: &str) -> Value {
    json!({ "type": "game_pick_up", "id": id, "home": home })
}

fn why(told: &[(Vec<String>, Value)]) -> (&str, &str) {
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].1["type"], "game_giving_refused", "{told:?}");
    (told[0].0[0].as_str(), told[0].1["why"].as_str().unwrap())
}

/// ONE PUTS IT DOWN AND ANOTHER PICKS IT UP: everybody there is told that it lies there and that it has gone, and only the
/// two of them what is on their own lists.
///
/// RED 2026-12-23 with each of: the giver is not told; nobody sees that it is gone; everybody hears who has it; its list is not
/// sent.
/// Red again 2026-12-23 with nobody sees that it is gone.
#[tokio::test]
async fn one_puts_it_down_and_another_picks_it_up() {
    let mut s = Server::new("both").await;
    let all = vec!["ada".to_string(), "ben".into(), "cyn".into()];
    let told = s.says("ada", down("d1", 0.5)).await;
    let id = told[0].1["things"][0]["id"].as_str().unwrap().to_string();
    assert_eq!((&told[0].0, &told[0].1["type"], &told[0].1["things"][0]["by_key"], &told[0].1["things"][0]["goods"]["qty"]), (&all, &json!("game_lying"), &json!("ada"), &json!(2)));
    assert_eq!((told[1].0.as_slice(), &told[1].1["home"], &told[1].1["moves"][0]["id"], &told[1].1["moves"][0]["way"]), (&["ada".to_string()][..], &json!("h-ada"), &json!("d1"), &json!("down")));
    assert_eq!(told.len(), 2);
    assert_eq!(welcome_field(&s.state)[0]["id"], json!(id));

    // The answer was lost, and the game says it again, from far away by now.
    let mut far = down("d1", 0.5);
    far["at"] = json!([500.0, FLOOR, 0.0]);
    let told = s.says("ada", far).await;
    assert_eq!((told.len(), &told[0].1["type"], &told[0].1["moves"][0]["id"]), (1, &json!("game_moves"), &json!("d1")));

    let told = s.says("ben", up(&id, "h-ben")).await;
    assert_eq!((&told[0].0, &told[0].1["gone"], &told[0].1["things"]), (&all, &json!([id]), &json!([])));
    assert_eq!((told[1].0.as_slice(), &told[1].1["home"], &told[1].1["moves"][0]["way"], &told[1].1["moves"][0]["goods"]["item"]), (&["ben".to_string()][..], &json!("h-ben"), &json!("up"), &json!("rope_0")));
    assert_eq!((told.len(), welcome_field(&s.state)), (2, json!([])));
    // Ben's game asks for his list, and gets the same.
    let told = s.says("ben", json!({ "type": "game_moves_request", "home": "h-ben" })).await;
    assert_eq!((told.len(), &told[0].1["moves"][0]["way"], told[0].1["moves"].as_array().unwrap().len()), (1, &json!("up"), 1));
    // It has saved it, and says so.
    let line = &told[0].1["moves"][0];
    assert_eq!(line["had"], json!(false));
    assert!(s.says("ben", json!({ "type": "game_moves_had", "home": "h-ben", "ids": [line["id"]] })).await.is_empty());
    let told = s.says("ben", json!({ "type": "game_moves_request", "home": "h-ben" })).await;
    assert_eq!(told[0].1["moves"][0]["had"], json!(true));
}

/// WHAT IS REFUSED, AND WHY: something that is no thing, one that is out of reach, one that has gone, and more than one at
/// a time. Nothing lies there for it and nobody else hears of it.
///
/// RED 2026-12-23 with each of: anything is a thing; from anywhere; through the floor; as fast as they like.
#[tokio::test]
async fn what_is_refused_says_why() {
    let mut s = Server::new("refused").await;
    let with = |field: &str, v: Value| { let mut m = down("d1", 0.5); m[field] = v; m };
    let goods = |item: &str, qty: u32| json!({ "item": item, "qty": qty });
    for m in [with("goods", goods("no_such_thing", 1)), with("goods", goods("rope_0", 100_000)), with("id", json!("")), with("id", json!("a b")), with("home", json!("x".repeat(41))), with("at", json!([0.0, null, 0.0]))] {
        assert_eq!(why(&s.says("ada", m.clone()).await), ("ada", "not_a_thing"), "{m}");
    }
    assert_eq!(why(&s.says("ada", down("d1", 4.6)).await), ("ada", "too_far"));
    assert_eq!(why(&s.says("ada", with("at", json!([0.5, FLOOR + 6.0, 0.0]))).await), ("ada", "too_far"), "on another floor");
    assert_eq!(why(&s.says("dan", down("d1", 0.5)).await), ("dan", "too_far"), "who is not there");
    assert_eq!(welcome_field(&s.state), json!([]));

    let id = s.put("d1", 0.5).await;
    assert_eq!(why(&s.says("cyn", up(&id, "h-cyn")).await), ("cyn", "too_far"));
    assert_eq!(why(&s.says("ben", up("d1", "h-ben")).await), ("ben", "gone"), "that is Ada's own word for it");
    // Two at once.
    s.clock.advance(std::time::Duration::from_secs(1));
    handle(&s.state, "ada", "game_put_down", &down("d2", 0.5)).await;
    handle(&s.state, "ada", "game_put_down", &down("d3", 0.5)).await;
    assert_eq!(why(&s.told()[2..]), ("ada", "too_soon"));
    s.says("ben", up(&id, "h-ben")).await;
    assert_eq!(why(&s.says("ada", up(&id, "h-ada")).await), ("ada", "gone"));
}

/// Ada holds a rope out to `to`, with the pass `cert` from them.
fn out(id: &str, to: &str, cert: &str) -> Value {
    let mut m = down(id, 0.5);
    (m["to"], m["friend_cert"]) = (json!(to), json!(cert));
    m
}

/// HELD OUT TO SOMEBODY, ONLY THE TWO HEAR OF IT: she that it is there, he what it is; and when he has it, that it is over. He
/// takes it from wherever he is by then. Not taken, it is back with her.
///
/// RED 2026-12-23 with each of: everybody hears of it; the other hears nothing; one of them hears that it is over; it is always
/// taken; only from near.
#[tokio::test]
async fn one_holds_it_out_and_the_other_takes_it() {
    let mut s = Server::new("out").await;
    s.state.db.set_reach_settings("ben", &[("give", "anyone")]).unwrap();
    let (ada, ben, two) = (vec!["ada".to_string()], vec!["ben".to_string()], vec!["ada".to_string(), "ben".into()]);
    for (n, taken) in [(0, true), (1, false), (2, false)] {
        let told = s.says("ada", out(&format!("d{n}"), "ben", "")).await;
        let id = told[0].1["id"].as_str().unwrap_or_else(|| panic!("{told:?}")).to_string();
        assert_eq!((&told[0].0, &told[0].1["type"], &told[0].1["held"]), (&ada, &json!("game_offer"), &json!(format!("d{n}"))));
        assert_eq!((&told[1].0, &told[1].1["type"], &told[1].1["thing"]["id"], &told[1].1["thing"]["by_key"], &told[1].1["thing"]["goods"]["qty"]), (&ben, &json!("game_offer"), &json!(id), &json!("ada"), &json!(2)));
        assert_eq!((told.len(), &told[2].0, &told[2].1["moves"][0]["way"]), (3, &ada, &json!("down")));
        assert_eq!(welcome_field(&s.state), json!([]), "it lies nowhere");
        assert_eq!(why(&s.says("ada", out("more", "ben", "")).await), ("ada", "hands_full"));
        assert_eq!(why(&s.says("cyn", up(&id, "h-cyn")).await), ("cyn", "gone"));
        assert!(s.says("cyn", json!({ "type": "game_offer_off", "id": id })).await.is_empty());
        let told = match n {
            0 => {
                for e in s.state.game_world.write().await.entities.values_mut().filter(|e| e.owner.as_deref() == Some("ben")) {
                    e.position[0] = 40.0;
                }
                let told = s.says("ben", up(&id, "h-ben")).await;
                for e in s.state.game_world.write().await.entities.values_mut().filter(|e| e.owner.as_deref() == Some("ben")) {
                    e.position[0] = 2.0;
                }
                told
            }
            1 => s.says("ben", json!({ "type": "game_offer_off", "id": id })).await,
            _ => {
                s.state.db.with_conn(|c| c.execute("UPDATE lying_things SET since_s = since_s - ?1", [RULES.offer_s as i64 + 1])).unwrap();
                tidy_up(&s.state).await;
                s.told()
            }
        };
        assert_eq!((&told[0].0, &told[0].1["over"], &told[0].1["taken"]), (&two, &json!(id), &json!(taken)), "{told:?}");
        let (whose, way) = if taken { (&ben, "up") } else { (&ada, "back") };
        assert_eq!((told.len(), &told[1].0, &told[1].1["moves"][0]["way"]), (2, whose, &json!(way)));
    }
}

/// TO WHOM ONE CAN HOLD SOMETHING OUT: whoever is there and near, on the same floor, and takes things from them, which is their
/// friends until they choose. Nobody is told of a try.
///
/// RED 2026-12-23 with each of: a stranger holds things out; across the hall; through the ceiling; to oneself.
#[tokio::test]
async fn to_whom_one_can_hold_something_out() {
    let mut s = Server::new("whom").await;
    assert_eq!(why(&s.says("ada", out("d1", "ben", "")).await), ("ada", "not_from_you"), "he has given her no pass");
    s.state.db.set_reach_settings("ben", &[("give", "anyone")]).unwrap();
    s.state.db.set_reach_settings("cyn", &[("give", "anyone")]).unwrap();
    for to in ["cyn", "ada", "dan", ""] {
        assert_eq!(why(&s.says("ada", out("d1", to, "")).await), ("ada", "too_far"), "{to:?}");
    }
    let up_to = |y: f32| (FLOOR + 1.7 + y, y);
    for (y, by) in [up_to(4.0), up_to(1.0)] {
        for e in s.state.game_world.write().await.entities.values_mut().filter(|e| e.owner.as_deref() == Some("ben")) {
            e.position[1] = y;
        }
        let told = s.says("ada", out("d1", "ben", "")).await;
        assert_eq!(told[0].1["why"] == "too_far", by > 2.0, "{told:?}");
    }
}

/// TWO WHO REACH FOR IT AT ONCE: one has it, and the other is told that it has gone.
///
/// RED 2026-12-23 with both have it.
#[tokio::test(flavor = "multi_thread")]
async fn two_who_reach_at_once() {
    let mut s = Server::new("at_once").await;
    for i in 0..20 {
        let id = s.put(&format!("d{i}"), 1.0).await;
        s.clock.advance(std::time::Duration::from_secs(1));
        let reach = |key: &'static str| {
            let (state, m) = (s.state.clone(), up(&id, &format!("h-{key}")));
            tokio::spawn(async move { handle(&state, key, "game_pick_up", &m).await })
        };
        let (a, b) = (reach("ada"), reach("ben"));
        a.await.unwrap();
        b.await.unwrap();
        let told = s.told();
        let count = |kind: &str| told.iter().filter(|(_, m)| m["type"] == kind).count();
        assert_eq!((count("game_lying"), count("game_moves"), count("game_giving_refused")), (1, 1, 1), "{told:?}");
    }
    let up = |key: &str| s.state.db.moves_of(key, &format!("h-{key}")).unwrap().iter().filter(|m| m.way == giving::Way::Up).count();
    assert_eq!(up("ada") + up("ben"), 20);
}

/// WHAT NOBODY TAKES GOES HOME by itself: everybody hears that it is gone, and whoever put it down that it is home.
///
/// RED 2026-12-23 with never tidied.
/// Red again 2026-12-23 with never tidied.
#[tokio::test]
async fn what_nobody_takes_goes_home_by_itself() {
    let mut s = Server::new("home").await;
    let id = s.put("d1", 0.5).await;
    tidy_up(&s.state).await;
    assert!(s.told().is_empty(), "not yet");
    let late = RULES.lies_s() as i64 + 1;
    s.state.db.with_conn(|c| c.execute("UPDATE lying_things SET since_s = since_s - ?1", [late])).unwrap();
    tidy_up(&s.state).await;
    let told = s.told();
    assert_eq!((told.len(), &told[0].1["gone"], told[1].0.as_slice(), &told[1].1["moves"][0]["way"]), (2, &json!([id]), &["ada".to_string()][..], &json!("home")));
}

/// WHAT LIES IN A HOME IS FOR WHOEVER MAY COME IN (2026-12-25): a stranger at the wall does not get it, although it is in their
/// reach. Whoever put it down does, a guest does, and what lies on the street is anybody's.
///
/// RED 2026-12-25 with each of: over the fence; not even their own; every home is shut; the street is shut too.
#[tokio::test]
async fn what_lies_in_a_shut_home_is_for_whoever_may_come_in() {
    let mut s = Server::new("shut").await;
    let home = "r0-32-0";
    let (at, street) = {
        let mut w = s.state.game_world.write().await;
        let p = w.ship_plots.plot(home).expect("the ship has it").clone();
        let mid = Vec3::from(p.origin) + Vec3::new(p.size.0 * 0.5, 0.0, p.size.2 * 0.5);
        let street = Vec3::from(w.ground().outside_of(home, mid)) - Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32;
        for key in ["ada", "ben"] {
            w.despawn_player(key);
        }
        w.spawn_player("ada", (mid + Vec3::Y * 1.7).to_array());
        w.spawn_player("ben", (mid + Vec3::new(1.0, 1.7, 0.0)).to_array());
        (mid, street)
    };
    let put = |id: &str, at: Vec3| {
        let mut raw = down(id, 0.0);
        raw["at"] = json!(at.to_array());
        raw
    };
    let lies = |told: &[(Vec<String>, Value)]| told[0].1["things"][0]["id"].as_str().unwrap_or_else(|| panic!("{told:?}")).to_string();

    // Ben has none of his own there and was never let in: beside it, and it is not for him.
    let first = lies(&s.says("ada", put("d1", at)).await);
    assert_eq!(why(&s.says("ben", up(&first, "h-ben")).await), ("ben", "shut"));
    // It is Ada's own, who does not live there either.
    let told = s.says("ada", up(&first, "h-ada")).await;
    assert_eq!(told[0].1["gone"], json!([first]), "{told:?}");
    // The home is open to everybody now.
    let second = lies(&s.says("ada", put("d2", at)).await);
    s.state.game_world.write().await.home_doors.change().open_to_everybody([home.to_string()].into(), super::super::move_check::relay_now_s());
    let told = s.says("ben", up(&second, "h-ben")).await;
    assert_eq!(told[0].1["gone"], json!([second]), "{told:?}");
    // It is shut again, and what lies on the street outside it is anybody's.
    s.state.game_world.write().await.home_doors.change().open_to_everybody(Default::default(), super::super::move_check::relay_now_s() - 3600.0);
    {
        let mut w = s.state.game_world.write().await;
        for key in ["ada", "ben"] {
            w.despawn_player(key);
            w.spawn_player(key, (street + Vec3::Y * 1.7).to_array());
        }
    }
    let third = lies(&s.says("ada", put("d3", street)).await);
    let told = s.says("ben", up(&third, "h-ben")).await;
    assert_eq!(told[0].1["gone"], json!([third]), "{told:?}");
}
