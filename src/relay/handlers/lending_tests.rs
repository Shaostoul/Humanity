//! Tests of what is lent while its owner is down (lending.rs): who hears what, and when a loan is over.

use super::super::attacks::{self, ShipAttacks};
use super::super::lying;
use super::*;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::gameplay_rules::GameplayRules;
use crate::relay::storage::Storage;
use humanity_core::test_clock::ManualClock;

const FLOOR: f32 = -18.0;

/// A server with Ada and Ben two metres apart and Cyn four from Ada; `combat` says whether people can be hurt there.
struct Server {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
    rx: tokio::sync::broadcast::Receiver<RelayMessage>,
}

impl Server {
    async fn new(tag: &str, combat: bool) -> Server {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("lending_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok());
        for (key, x) in [("ada", 0.0), ("ben", 2.0), ("cyn", 4.0)] {
            state.game_world.write().await.spawn_player(key, [x, FLOOR + 1.7, 0.0]);
        }
        let mut ship = ShipAttacks::new(&humanity_core::storage::data_dir(), attacks::shipped());
        let mode = if combat { "combat" } else { "peaceful" };
        ship.play_by(&GameplayRules { levels: [(humanity_systems::harm::SETTING.to_string(), mode.to_string())].into(), ..Default::default() });
        *state.attacks.lock().await = Some(ship);
        let rx = state.broadcast_tx.subscribe();
        Server { state, clock, rx }
    }

    async fn says(&mut self, key: &str, raw: Value) -> Vec<(Vec<String>, Value)> {
        self.clock.advance(std::time::Duration::from_millis(250));
        match raw["type"].as_str().unwrap() {
            "game_attack_down" => attacks::handle(&self.state, key, "game_attack_down", &raw).await,
            kind => lying::handle(&self.state, key, kind, &raw).await,
        }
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

    /// `key` goes down with a hammer in the right hand and a shield in the left: the ids they lie there under.
    async fn falls(&mut self, key: &str, x: f32) -> Vec<String> {
        let told = self.says(key, down(x)).await;
        told.iter().flat_map(|(_, m)| m["things"].as_array().cloned().unwrap_or_default()).map(|t| t["id"].as_str().unwrap().to_string()).collect()
    }

    /// The loans are looked at, after `s` seconds and with an attack under way or not.
    async fn later(&mut self, s: i64, fight: bool, here: &[&str]) -> Vec<(Vec<String>, Value)> {
        let now = lent(&self.state).things.iter().filter_map(|t| t.with.as_ref()).map(|w| w.since_s).max().unwrap_or(0) + s;
        let b = lent(&self.state).look(now, fight, |key| here.contains(&key), 600);
        tell(&self.state, b).await;
        self.told()
    }
}

const ALL: [&str; 3] = ["ada", "ben", "cyn"];

fn held(hand: &str, item: &str, at: [f32; 3]) -> Value {
    json!({ "hand": hand, "goods": { "item": item, "qty": 1, "wear": 40, "quality": 2, "age_s": 0.0 }, "at": at })
}

fn down(x: f32) -> Value {
    json!({ "type": "game_attack_down", "down": true, "hands": [held("grip_r", "hammer_0", [x, FLOOR, 0.0]), held("grip_l", "shield_round_0", [x, FLOOR, 0.4])] })
}

fn up() -> Value {
    json!({ "type": "game_attack_down", "down": false, "hands": null })
}

fn reach(id: &str) -> Value {
    json!({ "type": "game_pick_up", "id": id, "home": "h" })
}

fn back(id: &str, x: f32) -> Value {
    json!({ "type": "game_lend_back", "id": id, "at": [x, FLOOR, 0.0] })
}

/// Who is told what kind of word about a loan, in short.
fn words(told: &[(Vec<String>, Value)]) -> Vec<(String, &'static str)> {
    let kind = |m: &Value| ["borrowed", "lent", "over"].into_iter().find(|k| !m[*k].is_null());
    let mut all: Vec<_> = told.iter().filter(|(_, m)| m["type"] == "game_loan").map(|(to, m)| (to.join("+"), kind(m).unwrap())).collect();
    all.sort();
    all
}

fn pairs(all: &[(&str, &'static str)]) -> Vec<(String, &'static str)> {
    all.iter().map(|(who, what)| (who.to_string(), *what)).collect()
}

/// ADA GOES DOWN AND BEN BORROWS HER HAMMER: everybody hears what lies there, whoever joins now is told too, he gets it as it is, and she
/// hears who has it. When the attack is over it is hers again, and both hear so. Up again before that, only what nobody has is gone.
///
/// RED 2026-12-23 with each of: whoever joins sees nothing lie there; the owner hears nothing; two have it; up again, and it
/// still lies there; up again, and it is snatched back; the fight ends and they keep it; it is over while they fight.
#[tokio::test]
async fn what_a_downed_person_held_is_lent_until_the_fight_is_over() {
    let mut s = Server::new("lent", true).await;
    let ids = s.falls("ada", 0.5).await;
    assert_eq!(ids.len(), 2);
    let there = lying(&s.state);
    assert_eq!(there.iter().map(|t| (t.goods.item.as_str(), t.goods.wear, t.goods.quality, t.by_key.as_str(), t.lent)).collect::<Vec<_>>(), [("hammer_0", 40, 2, "ada", true), ("shield_round_0", 40, 2, "ada", true)]);
    assert_eq!(lying::welcome_field(&s.state).as_array().unwrap().len(), 2);

    let told = s.says("ben", reach(&ids[0])).await;
    assert_eq!((told[0].0.len(), &told[0].1["gone"]), (3, &json!([ids[0]])));
    assert_eq!(words(&told), pairs(&[("ada", "lent"), ("ben", "borrowed")]));
    assert_eq!(told[1].1["borrowed"]["goods"]["item"], "hammer_0");
    assert_eq!((&told[2].1["lent"]["hand"], &told[2].1["lent"]["id"]), (&json!("grip_r"), &json!(ids[0])));
    assert_eq!(s.says("cyn", reach(&ids[0])).await[0].1["why"], "gone", "one has it");

    // She is up again: the shield is hers, and he keeps the hammer while they fight.
    let told = s.says("ada", up()).await;
    assert_eq!((told.len(), &told[0].1["gone"]), (1, &json!([ids[1]])));
    assert!(s.later(5000, true, &ALL).await.is_empty());
    assert_eq!(words(&s.later(5001, false, &ALL).await), pairs(&[("ada", "over"), ("ben", "over")]));
    assert!(lent(&s.state).is_empty());
}

/// WITH NO ATTACK ON, A LOAN HAS ITS TIME, `lend_minutes`. One whose borrower has left is over at once, and one whose owner has left is not.
///
/// RED 2026-12-23 with each of: a loan has no end; whoever left still has it.
#[tokio::test]
async fn a_loan_with_no_attack_on_has_its_time() {
    let mut s = Server::new("time", true).await;
    let ids = s.falls("ada", 0.5).await;
    s.says("ben", reach(&ids[0])).await;
    s.says("cyn", reach(&ids[1])).await;
    assert!(s.later(599, false, &ALL).await.is_empty());
    assert_eq!(words(&s.later(599, false, &["ada", "cyn"]).await), pairs(&[("ada", "over"), ("ben", "over")]));
    assert!(s.later(599, false, &["cyn"]).await.is_empty());
    assert_eq!(words(&s.later(600, false, &["cyn"]).await), pairs(&[("ada", "over"), ("cyn", "over")]));
}

/// LET GO OF, IT LIES THERE FOR THE NEXT ONE while its owner is down, and is theirs again otherwise. Whoever goes down has nothing
/// borrowed any more.
///
/// RED 2026-12-23 with each of: let go of, nobody else can have it; anybody lets go of it; it lies where it lay; the dead hold
/// on to it; the dead borrow.
#[tokio::test]
async fn what_is_let_go_of_can_be_borrowed_again() {
    let mut s = Server::new("next", true).await;
    let ids = s.falls("ada", 0.5).await;
    s.says("ben", reach(&ids[0])).await;
    assert!(s.says("cyn", back(&ids[0], 3.0)).await.is_empty(), "it is not Cyn who has it");
    let told = s.says("ben", back(&ids[0], 3.0)).await;
    assert_eq!((&told[0].1["things"][0]["id"], &told[0].1["things"][0]["at"][0]), (&json!(ids[0]), &json!(3.0)));
    assert_eq!(words(&told), pairs(&[("ada", "over"), ("ben", "over")]));
    assert_eq!(words(&s.says("cyn", reach(&ids[0])).await), pairs(&[("ada", "lent"), ("cyn", "borrowed")]));

    // Cyn goes down too: hers can be borrowed, and Ada's is over.
    let told = s.says("cyn", down(4.0)).await;
    assert_eq!(words(&told), pairs(&[("ada", "over"), ("cyn", "over")]));
    assert_eq!(told[0].1["things"].as_array().unwrap().len(), 2);
    assert_eq!(s.says("cyn", reach(&ids[1])).await[0].1["why"], "gone", "whoever is down borrows nothing");

    // Ada is up, and what is let go of now is hers.
    s.says("ben", reach(&ids[1])).await;
    s.says("ada", up()).await;
    let told = s.says("ben", back(&ids[1], 3.0)).await;
    assert_eq!((told.len(), words(&told)), (2, pairs(&[("ada", "over"), ("ben", "over")])));
}

/// WHAT CANNOT BE BORROWED: anything on a server where nobody can be hurt; what is out of reach; and more than two hands hold. And
/// what a game says of the hands is looked at: real things, one in each hand, and near.
///
/// RED 2026-12-23 with each of: in peaceful too; out of any reach; more than two hands; made-up things lie there; out of a
/// third hand; told twice, it lies there twice; what cannot be in the hand fills it.
#[tokio::test]
async fn what_cannot_be_borrowed() {
    let mut s = Server::new("peaceful", false).await;
    assert!(s.falls("ada", 0.5).await.is_empty() && lying(&s.state).is_empty(), "nobody is hurt in Peaceful");

    let mut s = Server::new("not", true).await;
    let odd = [held("grip_r", "no_such_thing", [0.5, FLOOR, 0.0]), held("grip_l", "shield_round_0", [40.0, FLOOR, 0.0]), held("back", "shield_round_0", [0.5, FLOOR, 0.0]), held("grip_l", "shield_round_0", [0.5, FLOOR, 0.0]), held("grip_l", "shield_round_0", [0.5, FLOOR, 0.0])];
    let told = s.says("ada", json!({ "type": "game_attack_down", "down": true, "hands": odd })).await;
    let things = told[0].1["things"].as_array().unwrap();
    assert!(things.len() == 1 && things[0]["at"][0] == 0.5, "the shield beside her and nothing else: {told:?}");
    let hers = s.falls("ada", 0.5).await;
    assert_eq!(lying(&s.state).len(), 2, "told twice, they lie there once");
    let cyns = s.falls("cyn", 3.0).await;
    s.says("cyn", up()).await;
    assert_eq!(s.says("ben", reach(&cyns[0])).await[0].1["why"], "gone");
    let far = s.falls("cyn", 4.0 + 1.4).await;
    assert_eq!(s.says("ada", up()).await[0].1["gone"], json!(hers));
    assert_eq!(s.says("ada", reach(&far[0])).await[0].1["why"], "too_far");
    let hers = s.falls("ada", 0.5).await;
    s.says("ben", reach(&hers[0])).await;
    s.says("ben", reach(&hers[1])).await;
    s.says("ada", up()).await;
    let more = s.falls("ada", 1.0).await;
    assert_eq!(s.says("ben", reach(&more[0])).await[0].1["why"], "gone", "two hands hold two things");
}

/// WHOEVER COMES IN is told of their loans and nothing of anybody else's, and is up: what of theirs nobody has is no longer there.
///
/// RED 2026-12-23 with each of: everybody hears of every loan; whoever comes in is down still; nobody hears that they are up.
#[tokio::test]
async fn a_welcome_tells_of_ones_own_loans() {
    let mut s = Server::new("welcome", true).await;
    let ids = s.falls("ada", 0.5).await;
    s.says("ben", reach(&ids[0])).await;
    let v = welcome_field(&s.state, "ben");
    assert_eq!((&v["borrowed"][0]["id"], &v["lent"]), (&json!(ids[0]), &json!([])));
    assert_eq!(welcome_field(&s.state, "cyn"), json!({ "borrowed": [], "lent": [] }));
    assert_eq!(lying(&s.state).len(), 1);
    let v = welcome_field(&s.state, "ada");
    assert_eq!((&v["borrowed"], &v["lent"][0]["id"], &v["lent"][0]["hand"]), (&json!([]), &json!(ids[0]), &json!("grip_r")));
    assert!(lying(&s.state).is_empty());
    tokio::task::yield_now().await;
    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        if let Some((to, m)) = s.told().first() {
            assert_eq!((to.len(), &m["gone"]), (3, &json!([ids[1]])));
            return;
        }
    }
    panic!("nobody heard that it is gone");
}
