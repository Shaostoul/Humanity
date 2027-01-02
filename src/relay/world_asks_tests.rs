//! Tests of asking to be let into the shared world (world_asks.rs).
use super::*;
use crate::relay::admin::{world_line as actions, Caller, Inputs};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::signed_request::{next_test_timestamp, request_preimage};
use crate::relay::storage::Storage;
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
use tokio::sync::broadcast::Receiver;

/// A server whose shared world is for verified people only, and Olive, who runs it.
fn locked(tag: &str) -> (Arc<RelayState>, String) {
    let state = Arc::new(RelayState::new(Storage::open_temp(tag)));
    lock(&state, true);
    let olive = key_of(1);
    state.db.register_name("Olive", &olive).unwrap();
    assert!(state.db.claim_owner(&olive, 0).unwrap());
    (state, olive)
}

fn lock(state: &RelayState, on: bool) {
    let rule = [("who".to_string(), json!(if on { "verified" } else { "everybody" }))].into_iter().collect();
    state.line().rules = world_line::Rules::change(&state.db, &rule).unwrap();
}

/// Anybody can read before they download the app who may enter the shared world; where there is none, nothing is said about it.
#[tokio::test]
async fn the_server_says_to_anybody_who_may_enter_its_world() {
    let (mut state, _) = locked("asks_in_told");
    let told = |s: &Arc<RelayState>| { let s = s.clone(); async move { crate::relay::api::get_server_info(State(s)).await.0.world_for } };
    assert_eq!(told(&state).await, Some(world_line::Who::Verified));
    lock(&state, false);
    assert_eq!(told(&state).await, Some(world_line::Who::Everybody));
    Arc::get_mut(&mut state).expect("nobody else holds it").features.set(crate::relay::features::Feature::Game, false);
    assert_eq!(told(&state).await, None, "no shared world here");
}

fn keys(seed: u8) -> DilithiumKeypair {
    DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32]))
}

fn key_of(seed: u8) -> String {
    hex::encode(keys(seed).public_key())
}

/// `seed` asks, having found the server on `found`, signed for `signed`: the answer, or why not. All from one address.
async fn asks_signed(state: &Arc<RelayState>, seed: u8, found: &str, signed: &str) -> Result<Value, u16> {
    let at = next_test_timestamp();
    let words = request_preimage(crate::relay::audience::TEST_AUDIENCE, &format!("{PURPOSE}\n{signed}"), at);
    let body = json!({ "key": key_of(seed), "timestamp": at, "sig": hex::encode(keys(seed).sign(words.as_bytes())), "found": found });
    ask_in(State(state.clone()), Default::default(), Json(serde_json::from_value(body).unwrap())).await.map(|j| j.0).map_err(|(code, _)| code.as_u16())
}

async fn asks(state: &Arc<RelayState>, seed: u8, found: &str) -> Result<Value, u16> {
    asks_signed(state, seed, found, found).await
}

/// What `key` was sent since: the shared world's words for them, and how many others.
fn heard(rx: &mut Receiver<RelayMessage>, key: &str) -> (Vec<Value>, usize) {
    let mine: Vec<String> = std::iter::from_fn(|| rx.try_recv().ok()).filter_map(|m| match m {
        RelayMessage::Private { to, message } if to == key => Some(message),
        _ => None,
    }).collect();
    let game: Vec<Value> = mine.iter().filter_map(|m| m.strip_prefix("__game__:")).map(|m| serde_json::from_str(m).unwrap()).collect();
    (game.clone(), mine.len() - game.len())
}

fn admin(key: &str) -> Caller {
    Caller { key: key.into(), role: "admin".into() }
}

fn who(v: &Value) -> Inputs {
    Inputs(json!({ "who": v["who"] }).as_object().unwrap().clone())
}

/// SOMEBODY ASKS, THE OWNER READS WHO AND WHERE FROM, AND LETS THEM IN: they are told at once, may come in, and are on the list no more. The
/// owner is told of the first one alone; the list says the rest, whoever waits longest first.
#[tokio::test]
async fn somebody_asks_and_is_let_in() {
    let (state, olive) = locked("asks_let_in");
    let (mia, ben) = (key_of(2), key_of(3));
    state.db.register_name("Mia", &mia).unwrap();
    state.db.register_name("Ben", &ben).unwrap();
    let mut rx = state.broadcast_tx.subscribe();
    assert_eq!(world_line::locked_out(&state, &mia).unwrap().json()["asked"], false);

    let told = asks(&state, 2, "  X,\n@humanity ").await.expect("she may ask");
    assert_eq!((told["verified_only"].clone(), told["asked"].clone(), told["owner"].clone(), told["days"].clone()), (json!(true), json!(true), json!("Olive"), json!(30)));
    assert_eq!(asks(&state, 3, "Reddit").await.expect("he too")["asked"], true);
    assert_eq!(heard(&mut rx, &olive).1, 1, "the owner is told once");
    assert_eq!(asks(&state, 2, "X, @humanity, last week").await.expect("she says it better")["asked"], true);

    let view = actions::status(state.clone(), admin(&olive), Inputs(Default::default())).await.unwrap().data["asks"].clone();
    let rows: Vec<_> = view["first"].as_array().unwrap().iter().map(|a| (a["name"].as_str().unwrap(), a["found"].as_str().unwrap())).collect();
    assert_eq!((view["of"].as_u64(), rows.len()), (Some(2), 2));
    assert!(rows.contains(&("Mia", "X, @humanity, last week")) && rows.contains(&("Ben", "Reddit")), "{rows:?}");
    assert!(!view.to_string().contains(&mia), "a whole key where a name does");

    let hers = view["first"].as_array().unwrap().iter().find(|a| a["name"] == "Mia").unwrap().clone();
    let ran = actions::let_in(state.clone(), admin(&olive), who(&hers)).await.expect("let in");
    assert_eq!((ran.data["asks"]["of"].as_u64(), ran.log.as_deref()), (Some(1), Some("Marked a member verified.")), "the log names nobody");
    assert_eq!(heard(&mut rx, &mia).0, [json!({ "type": "game_line", "let_in": true })]);
    assert!(world_line::locked_out(&state, &mia).is_none(), "she may come in");
    assert!(actions::let_in(state.clone(), admin(&olive), who(&hers)).await.is_err(), "she is not on the list any more");
    assert_eq!(asks(&state, 2, "X").await, Ok(json!({ "let_in": true })), "somebody who may come in does not ask");

    let his = ran.data["asks"]["first"][0].clone();
    assert_eq!(actions::ask_away(state.clone(), admin(&olive), who(&his)).await.unwrap().data["asks"]["of"], 0);
    assert!(heard(&mut rx, &ben).0.is_empty(), "he is not told");
    assert!(world_line::locked_out(&state, &ben).is_some(), "and not let in");
}

/// EVERY DOOR TO THE BADGE LETS THEM IN: the chat command, the button on their profile, a role; and so does opening the world to everybody.
#[tokio::test]
async fn whoever_gets_the_badge_any_way_is_told() {
    let (state, olive) = locked("asks_doors");
    for (seed, name) in [(2u8, "Ann"), (3, "Ben"), (4, "Cat"), (5, "Dan")] {
        state.db.register_name(name, &key_of(seed)).unwrap();
        assert_eq!(asks(&state, seed, "YouTube").await.expect(name)["asked"], true);
    }
    let mut rx = state.broadcast_tx.subscribe();
    let let_in = vec![json!({ "type": "game_line", "let_in": true })];
    use crate::relay::handlers::{msg_handlers, role_commands};
    role_commands::name_command(&state, &olive, "/verify", "Ann").await;
    assert_eq!(heard(&mut rx, &key_of(2)).0, let_in, "/verify");
    msg_handlers::handle_mod_action(&state, &olive, "verify", &key_of(3), "Ben").await;
    assert_eq!(heard(&mut rx, &key_of(3)).0, let_in, "the button on his profile");
    role_commands::set_user_role(&state, &olive, &key_of(4), "mod").await;
    assert_eq!(heard(&mut rx, &key_of(4)).0, let_in, "a role above it");
    let open = Inputs(json!({ "who": "everybody" }).as_object().unwrap().clone());
    actions::set(state.clone(), admin(&olive), open).await.expect("open to everybody");
    assert_eq!(heard(&mut rx, &key_of(5)).0, let_in, "the world is open");
    assert_eq!(state.db.who_asks_in(10).unwrap().0, 0);
}

/// WHO GETS NO PLACE ON THE LIST: words that are not the ones signed for, none or too many, somebody without a name here, a banned person, more
/// than one address may send in a day, and anybody once it is full. Whoever is on it already may still say it anew.
#[tokio::test]
async fn what_the_list_does_not_take() {
    let (state, olive) = locked("asks_refused");
    for (seed, name) in [(2u8, "Ann"), (3, "Ben"), (4, "Cat")] {
        state.db.register_name(name, &key_of(seed)).unwrap();
    }
    assert!(asks_signed(&state, 2, "Reddit", "X").await.is_err(), "other words than she signed");
    assert_eq!(asks(&state, 2, " \n ").await, Err(400));
    assert_eq!(asks(&state, 2, &"x".repeat(MOST_CHARS + 1)).await, Err(400));
    assert_eq!(asks(&state, 9, "Reddit").await, Err(409), "no name here");
    state.db.ban_user(&key_of(4), "Cat").unwrap();
    assert_eq!(asks(&state, 4, "Reddit").await, Err(403), "banned");
    assert_eq!(state.db.who_asks_in(10).unwrap().0, 0, "one of them is on the list");

    state.line().rules.asks_kept = 1;
    assert_eq!(asks(&state, 2, &"é".repeat(MOST_CHARS)).await.expect("as long as it may be")["asked"], true);
    // (One address may send as many a day as fit on the list: a second, and hers anew, need more.)
    state.line().rules.asks_an_address_a_day = 1;
    assert_eq!(asks(&state, 3, "Reddit").await, Err(429), "one address sent as many as it may");
    assert!(state.db.ask_in(&key_of(2), "X", 5, 1).unwrap(), "hers anew, though it is full");
    assert!(!state.db.ask_in(&key_of(3), "X", 5, 1).unwrap(), "it is full");

    // Banned while on it, and too old: gone.
    state.db.ban_user(&key_of(2), "Ann").unwrap();
    assert_eq!(state.db.who_asks_in(10).unwrap().0, 0, "a banned person is still on the list");
    let day = crate::relay::storage::now_millis() as i64 / 1000 / 86_400;
    for (key, ago) in [(key_of(3), 31), (olive, 29)] {
        assert!(state.db.ask_in(&key, "X", (day - ago) * 86_400, 10).unwrap());
    }
    let dir = humanity_core::test_temp::dir("asks_old");
    state.db.run_expiry_sweeps_in(crate::relay::storage::files::Folders { uploads: &dir, members: &dir, resume: &dir, waiting: &dir });
    let left = state.db.who_asks_in(10).unwrap().1;
    assert_eq!(left.iter().map(|a| (day * 86_400 - a.at) / 86_400).collect::<Vec<_>>(), [29]);
}

/// THE WORLD IS LOCKED WHILE PEOPLE WAIT IN LINE: whoever has no badge hears it the next time their app asks, and not only when it would be
/// their turn; whoever has one keeps their place.
#[tokio::test]
async fn whoever_waits_without_the_badge_hears_of_the_lock() {
    use super::super::flood::Tier;
    use super::super::world_line::{Answer, WorldLine};
    use std::time::Instant;
    let now = Instant::now();
    let rules = world_line::Rules { who: world_line::Who::Everybody, people: 1, ..world_line::Rules::from_file() };
    let mut line = WorldLine::new(rules, now);
    assert_eq!(line.enter("first", "a", Tier::New, now), Answer::In);
    let mut ticket = |key: &str, tier: Tier| match line.ask(key, key, tier, now) {
        Answer::Wait { ticket, .. } => ticket,
        other => panic!("{key}: {other:?}"),
    };
    let (new, badge) = (ticket("new", Tier::New), ticket("badge", Tier::Verified));
    line.rules.who = world_line::Who::Verified;
    assert!(matches!(line.ask_again(&new, now), Some(Answer::VerifiedOnly { .. })), "still in a line for a world that is shut to them");
    assert_eq!(line.ask_again(&new, now), None, "and their place is gone");
    assert!(matches!(line.ask_again(&badge, now), Some(Answer::Wait { .. })), "a verified person lost their place");
}
