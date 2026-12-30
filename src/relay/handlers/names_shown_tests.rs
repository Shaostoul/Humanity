//! Tests of who is told whose name in the shared world (names_shown.rs).

use super::super::friend_passes::{handle_cert_revoke, test_pass};
use super::super::game_interest::components_told;
use super::super::home_guests::friends_homes;
use super::super::{lying, reach};
use super::*;
use crate::relay::crowd::tests::{beat, Eyes};
use crate::relay::relay::RelayMessage;
use crate::relay::storage::Storage;
use humanity_core::test_clock::ManualClock;
use humanity_core::text::prefix;
use humanity_protocol::did::WhoIs;
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
use humanity_ship::starts::FRIENDS_ASK_EVERY_MS;
use std::sync::Arc;
use tokio::sync::broadcast::Receiver;

fn game(text: &str) -> Value {
    serde_json::from_str(text.strip_prefix("__game__:").unwrap()).unwrap()
}

/// What each of `people` (in the order of the alphabet) was sent about the world since the last look: who heard a word, and the word.
/// Whose a thing is, which each is told in their own way, is left out.
pub(in crate::relay::handlers) fn heard(rx: &mut Receiver<RelayMessage>, people: &[&str]) -> Vec<(Vec<String>, Value)> {
    let mut all = Vec::new();
    while let Ok(m) = rx.try_recv() {
        match m {
            RelayMessage::GameTo { to, message } => {
                let mut to: Vec<String> = to.iter().cloned().collect();
                to.sort();
                all.push((to, game(&message)));
            }
            RelayMessage::GameEach(each) => {
                let mut said: Vec<(Vec<String>, Value)> = Vec::new();
                for key in people {
                    for frame in each.for_key(&key_id(key)) {
                        let frame: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
                        let mut word = game(frame["message"].as_str().unwrap());
                        for thing in word.get_mut("things").and_then(Value::as_array_mut).into_iter().flatten().filter_map(Value::as_object_mut) {
                            thing.retain(|own, _| !matches!(own.as_str(), "by" | "mine"));
                        }
                        match said.iter_mut().find(|(_, w)| *w == word) {
                            Some((to, _)) => to.push(key.to_string()),
                            None => said.push((vec![key.to_string()], word)),
                        }
                    }
                }
                all.extend(said);
            }
            _ => {}
        }
    }
    all
}

/// A server with Ann, Bo and Cy beside each other in the world, each in view of the others.
struct Server {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
    rx: Receiver<RelayMessage>,
    seeds: HashMap<String, Vec<u8>>,
    /// What the beats tell each of them.
    eyes: Vec<(String, Eyes)>,
}

const PEOPLE: [(u8, &str); 3] = [(1, "Ann"), (2, "Bo"), (3, "Cy")];

impl Server {
    async fn new(tag: &str) -> (Server, [String; 3]) {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("names_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok());
        let mut seeds = HashMap::new();
        let keys = PEOPLE.map(|(n, _)| {
            let seed = vec![n; 32];
            let key = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key());
            seeds.insert(key.clone(), seed);
            key
        });
        let eyes = {
            let mut w = state.game_world.write().await;
            let at = w.default_spawn_position();
            for (key, (_, name)) in keys.iter().zip(PEOPLE) {
                let id = w.spawn_player(key, at);
                let she = &mut w.entities.get_mut(&id).unwrap().components;
                (she["name"], she["is"]) = (json!(name), json!(WhoIs::of(key)));
                w.crowd.names.change().shows(key, audience(&state, key, Kind::Name));
            }
            keys.iter().map(|key| (key.clone(), Eyes::of(&w, w.find_player_entity(key).unwrap()))).collect()
        };
        let rx = state.broadcast_tx.subscribe();
        let mut s = Server { state, clock, rx, seeds, eyes };
        s.sent().await;
        (s, keys)
    }

    /// Every word about the world that was sent since the last look, by whom it was sent to.
    async fn sent(&mut self) -> Vec<(String, Value)> {
        let mut all = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            match m {
                RelayMessage::GameTo { to, message } => all.extend(to.iter().map(|key| (key.clone(), game(&message)))),
                RelayMessage::GameEach(each) => {
                    for key in self.seeds.keys() {
                        for frame in each.for_key(&key_id(key)) {
                            let frame: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
                            all.push((key.clone(), game(frame["message"].as_str().unwrap())));
                        }
                    }
                }
                _ => {}
            }
        }
        beat(&*self.state.game_world.read().await);
        for (key, eyes) in &mut self.eyes {
            all.extend(eyes.heard().into_iter().map(|m| (key.clone(), m)));
        }
        all
    }

    /// What `key` was sent of the kind `what` since the last look; the rest is forgotten.
    async fn told(&mut self, key: &str, what: &str) -> Vec<Value> {
        self.sent().await.into_iter().filter(|(to, m)| to == key && m["type"] == what).map(|(_, m)| m).collect()
    }

    /// `giver` gives `to` a pass, and `to`'s game shows it: its serial number.
    async fn befriends(&mut self, giver: &str, to: &str) -> String {
        let (pass, serial) = test_pass(&self.state, &self.seeds[giver], giver, to);
        self.clock.advance(std::time::Duration::from_millis(FRIENDS_ASK_EVERY_MS));
        friends_homes(&self.state, to, &json!({ "passes": [{ "key": giver, "pass": pass }] })).await;
        serial
    }

    async fn says(&mut self, key: &str, mut raw: Value) {
        self.clock.advance(std::time::Duration::from_millis(250));
        let kind = raw["type"].take();
        lying::handle(&self.state, key, kind.as_str().unwrap(), &raw).await;
    }

    async fn chooses(&self, key: &str, whom: &str) {
        reach::handle_reach_set(&self.state, key, &json!({ "settings": { "name": whom } })).await;
    }

    async fn code(&self, viewer: &str, person: &str) -> String {
        self.state.game_world.read().await.crowd.names.now().code(viewer, person)
    }
}

fn rope() -> Value {
    json!({ "type": "game_put_down", "id": "d1", "home": "h", "goods": { "item": "rope_0", "qty": 1, "wear": 0, "quality": 0, "age_s": 0.0 } })
}

/// WHOEVER MAY NOT KNOW IT IS SENT NEITHER THE NAME NOR THE KEY, in nothing: not in the welcome, nor when somebody comes into view,
/// nor with what they put down. They are told a code. The friend who shows Ann's pass is told who she is at once, by the same code, and once she
/// has taken the pass back, no more.
///
/// RED 2026-12-25 with each of: the key goes to everybody; everybody is a friend; what lies there says whose it is; what is taken back is
/// taken back the next time.
#[tokio::test]
async fn a_stranger_is_told_neither_name_nor_key() {
    let (mut s, [ann, bo, cy]) = Server::new("stranger").await;
    let mut put = rope();
    {
        let w = s.state.game_world.read().await;
        let at = w.entities[&w.find_player_entity(&ann).unwrap()].position;
        put["at"] = json!([at[0], at[1] - 1.7, at[2]]);
    }
    s.says(&ann, put).await;
    let hers = |m: &Value| m.to_string().contains("Ann") || m.to_string().contains(prefix(&ann, 8));
    let sent = s.sent().await;
    assert_eq!(sent.iter().filter(|(to, m)| *to != ann && m["type"] == "game_lying" && !hers(m)).count(), 2, "Bo and Cy see it lie there: {sent:?}");
    assert!(sent.iter().any(|(to, m)| *to == ann && m["things"][0]["mine"] == true && hers(m)), "and she that it is hers: {sent:?}");
    {
        let w = s.state.game_world.read().await;
        let me = w.find_player_entity(&bo).unwrap();
        let welcome: Vec<Value> = w.snapshot_for(me, &w.movers_to_welcome(me)).into_iter().map(|e| e.components).chain([lying::welcome_field(&s.state, &w, &bo)]).collect();
        assert!(!welcome.iter().any(hers), "{welcome:?}");
        let her = &w.entities[&w.find_player_entity(&ann).unwrap()];
        assert_eq!(components_told(&w, &bo, her), json!({ "who": w.crowd.names.now().code(&bo, &ann) }));
    }

    let serial = s.befriends(&ann, &bo).await;
    let code = s.code(&bo, &ann).await;
    let sent = s.sent().await;
    let to_bo = |what: &str| sent.iter().find(|(to, m)| *to == bo && m["type"] == what).unwrap_or_else(|| panic!("{what}: {sent:?}")).1.clone();
    let she = to_bo("game_in_view")["entity"]["components"].clone();
    assert_eq!(she, json!({ "who": code, "name": "Ann", "is": WhoIs::of(&ann) }), "her short id, never the whole key");
    let thing = to_bo("game_lying")["things"][0].clone();
    assert_eq!((&thing["by"], &thing["mine"]), (&json!({ "who": code, "name": prefix(&ann, 8), "key": ann }), &json!(false)));
    assert!(sent.iter().all(|(to, _)| *to == bo), "nobody else hears of it: {sent:?}");
    // Cy has one too, and keeps it.
    s.befriends(&ann, &cy).await;
    s.sent().await;

    let pass = s.state.game_world.read().await.crowd.names.now().pass(&bo, &ann).unwrap().clone();
    handle_cert_revoke(&s.state, &ann, &json!({ "serial": serial })).await;
    let sent = s.sent().await;
    assert!(sent.iter().all(|(to, m)| *to == bo && !hers(m)) && sent.len() == 2, "{sent:?}");
    let she = sent.iter().find(|(_, m)| m["type"] == "game_in_view").unwrap_or_else(|| panic!("{sent:?}"));
    assert_eq!(she.1["entity"]["components"], json!({ "who": code }), "still the same person");
    // He showed it a moment before she took it back, and it is looked at a moment after.
    let w = s.state.game_world.read().await;
    passes_shown(&s.state, &w, &bo, &[(ann.clone(), pass)]);
    assert!(!w.crowd.names.now().told(&bo, &ann), "a pass that was taken back meanwhile");
}

/// SHE CHOOSES WHO SEES HER NAME, and what she chooses holds at once for whoever has her in view. Nobody hears of a choice that changes
/// nothing, nor she of her own.
///
/// RED 2026-12-25 with each of: the choice holds from the next time; a name is for "chosen" and "groups" too; what he showed is kept.
#[tokio::test]
async fn she_chooses_who_sees_her_name() {
    let (mut s, [ann, bo, cy]) = Server::new("chooses").await;
    s.befriends(&ann, &bo).await;
    s.sent().await;
    for (whom, friend, stranger) in [("anyone", true, true), ("nobody", false, false), ("friends", true, false)] {
        s.chooses(&ann, whom).await;
        let sent = s.sent().await;
        for (key, sees) in [(&bo, friend), (&cy, stranger)] {
            let told: Vec<&Value> = sent.iter().filter(|(to, m)| to == key && m["type"] == "game_in_view").map(|(_, m)| &m["entity"]["components"]).collect();
            assert!(matches!(told[..], [c] if (c["name"] == "Ann") == sees && (c["is"] == json!(WhoIs::of(&ann))) == sees && !c["who"].is_null()), "{whom}: {told:?}");
        }
        assert_eq!(sent.len(), 2, "{sent:?}");
        s.chooses(&ann, whom).await;
        assert!(s.sent().await.is_empty(), "{whom} again");
    }
    for other in ["chosen", "groups"] {
        s.chooses(&ann, other).await;
        assert!(s.sent().await.is_empty(), "a name is not for {other}");
    }
    s.state.game_world.write().await.despawn_player(&bo);
    let id = {
        let mut w = s.state.game_world.write().await;
        let at = w.default_spawn_position();
        w.spawn_player(&bo, at)
    };
    let w = s.state.game_world.read().await;
    let names = w.crowd.names.now();
    assert!(!names.told(&bo, &ann), "what he showed is forgotten when he leaves");
    assert!(!names.told(&ann, &bo) && names.told(&bo, &bo), "of whom nothing is known nobody is told, but themselves");
    assert!(w.snapshot_for(id, &[]).iter().any(|e| e.components.get("inventory").is_some()), "and he has his own state whole");
}

/// A FRIEND HOLDS SOMETHING OUT by the code alone: the server knows whom Ann means and that Bo gave her a pass, which her game showed.
///
/// RED 2026-12-25 with a key is a code.
#[tokio::test]
async fn a_friend_holds_something_out_by_the_code() {
    let (mut s, [ann, bo, _]) = Server::new("offer").await;
    let mut out = rope();
    (out["to"], out["at"]) = (json!(s.code(&ann, &bo).await), json!([0.0, 0.0, 0.0]));
    s.says(&ann, out.clone()).await;
    assert_eq!(s.told(&ann, "game_giving_refused").await[0]["why"], "not_from_you");
    s.befriends(&bo, &ann).await;
    s.sent().await;
    s.says(&ann, out.clone()).await;
    let sent = s.sent().await;
    let offer = sent.iter().find(|(to, m)| *to == bo && m["type"] == "game_offer").unwrap_or_else(|| panic!("{sent:?}"));
    assert_eq!(offer.1["thing"]["by"], json!({ "who": s.code(&bo, &ann).await }), "she has not shown him her name");
    (out["id"], out["to"]) = (json!("d2"), json!(bo));
    s.says(&ann, out).await;
    assert_eq!(s.told(&ann, "game_giving_refused").await[0]["why"], "too_far", "a key is no code");
}

/// A CODE IS THE SAME AFTER THE SERVER STARTED AGAIN, another one for everybody else and on every other server, and says nothing without
/// the server's secret. Whose it is the server finds also when they have left, if they are a member.
///
/// RED 2026-12-25 with each of: one code for everybody; a start makes new codes; who has left is not found.
#[tokio::test]
async fn a_code_stays_and_is_ones_own() {
    let (s, [ann, bo, cy]) = Server::new("codes").await;
    let code = s.code(&bo, &ann).await;
    assert!(code.len() == CODE_LEN && code.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_eq!(Names::new(s.state.db.names_secret()).code(&bo, &ann), code);
    assert_ne!(Names::default().code(&bo, &ann), code);
    for (viewer, person) in [(&cy, &ann), (&ann, &bo), (&bo, &cy), (&bo, &bo)] {
        assert_ne!(s.code(viewer, person).await, code);
    }
    assert_eq!(whose(&s.state, &bo, &code).await.as_ref(), Some(&ann));
    assert_eq!(whose(&s.state, &cy, &code).await, None, "not for anybody else");
    s.state.game_world.write().await.despawn_player(&ann);
    assert_eq!(whose(&s.state, &bo, &code).await, None);
    s.state.db.join_server(&ann, "Ann").unwrap();
    assert_eq!(whose(&s.state, &bo, &code).await.as_ref(), Some(&ann), "a member who has left");
    assert_eq!(whose(&s.state, &bo, &ann).await, None, "nor is a key a code");
}
