//! VISITORS, over real connections (src/relay/visitors.rs; docs/design/flood-defense.md section 15): what somebody nobody verified may do in
//! the shared world, and each thing they may not.

use super::*;
use crate::relay::visitors::{self, MAY};
use crate::relay::world_line::Answer;
use serde_json::json;

/// A server where visitors may come in, with Olive who owns it, Vera who is verified and Mia whom nobody checked, all in the world.
struct Visit {
    state: std::sync::Arc<crate::relay::relay::RelayState>,
    _olive: TestSocket,
    vera: TestSocket,
    mia: TestSocket,
    /// What the relay welcomed Mia with.
    welcome: Value,
    keys: [String; 3],
}

async fn visit(tag: &str, seed: u8) -> Visit {
    let (state, port) = spawn_relay(&format!("visitors_{tag}"), Features::default()).await;
    open_to(&state, "visitors");
    let (mut olive, o) = bind_socket(&state, port, [seed; 32], Some("Olive"), 1).await;
    let (mut vera, v) = bind_socket(&state, port, [seed + 1; 32], Some("Vera"), 1).await;
    let (mut mia, m) = bind_socket(&state, port, [seed + 2; 32], Some("Mia"), 1).await;
    assert!(state.db.claim_owner(&o, 0).unwrap());
    state.db.set_role(&v, "verified").unwrap();
    for (sock, name) in [(&mut olive, "Olive"), (&mut vera, "Vera")] {
        let (welcome, seen) = game_reply_after_join(sock, name, json!({}), "game_welcome").await;
        let welcome = welcome.unwrap_or_else(|| panic!("{name} is not in: {seen:?}"));
        assert!(welcome["visitor"].is_null(), "{name} lives here: {}", welcome["visitor"]);
    }
    let (welcome, seen) = game_reply_after_join(&mut mia, "Mia", json!({}), "game_welcome").await;
    let welcome = welcome.unwrap_or_else(|| panic!("a visitor was not let in: {seen:?}"));
    Visit { state, _olive: olive, vera, mia, welcome, keys: [o, v, m] }
}

impl Visit {
    /// What this server calls somebody to Olive, who sees them.
    async fn id(&self, who: usize) -> String {
        self.state.game_world.read().await.crowd.names.now().code(&self.keys[0], &self.keys[who])
    }

    async fn is_in(&self, who: usize) -> bool {
        self.state.game_world.read().await.find_player_entity(&self.keys[who]).is_some()
    }

    /// How many lines every table of the database has.
    fn lines(&self) -> std::collections::BTreeMap<String, i64> {
        self.state.db.with_conn(|c| {
            let mut tables = c.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").unwrap();
            let names: Vec<String> = tables.query_map([], |r| r.get(0)).unwrap().map(|n| n.unwrap()).collect();
            names.into_iter().map(|t| { let n = c.query_row(&format!("SELECT count(*) FROM \"{t}\""), [], |r| r.get(0)).unwrap(); (t, n) }).collect()
        })
    }
}

/// Every kind of message about the world this relay takes, as its own source lists them (relay.rs).
fn every_kind() -> std::collections::BTreeSet<&'static str> {
    let kinds: std::collections::BTreeSet<&str> = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/src/relay/relay.rs")).split('"').filter(|w| w.starts_with("game_") && w.chars().all(|c| c.is_ascii_lowercase() || c == '_')).collect();
    assert!(kinds.len() > 40 && kinds.contains("game_build"), "the kinds are read from relay.rs: {kinds:?}");
    kinds
}

/// A whole message of `kind`, as a game sends it that means it.
fn whole(kind: &str) -> Value {
    let goods = json!({ "item": "rope_0", "qty": 2, "wear": 0, "quality": 0, "age_s": 0.0 });
    let mut m = match kind {
        "game_build" => build_msg(7, "zone:commons", "wood_wall", [1.0, 0.0, 1.0], 0),
        "game_unbuild" => unbuild_msg(7, 1),
        "game_put_down" => json!({ "id": "d7", "home": "h-mia", "goods": goods, "at": [0.0, 0.0, 0.0], "turn": 0.0 }),
        "game_pick_up" => json!({ "id": "d7", "home": "h-mia" }),
        "game_fleet_give" => json!({ "give_id": "g7", "home": "h-mia", "item_id": "rope_0", "quantity": 1, "entity_id": 1 }),
        "game_choose_home" => json!({ "start": "homestead" }),
        "game_move_home" => json!({ "plot": "r0-30-0" }),
        "game_transport_list" => json!({ "join": true }),
        _ => json!({}),
    };
    m["type"] = json!(kind);
    m
}

/// A VISITOR CHANGES NOTHING THAT BELONGS TO ANYBODY: every message the relay takes about the world that is not in the list of what a visitor
/// may do is refused, in the words their game knows, and no table of the database has a line more or less. The list is read from the
/// relay's own source, so a new kind of message fails here until it is refused or named as allowed.
#[tokio::test]
async fn a_visitor_changes_nothing_that_belongs_to_anybody() {
    let mut v = visit("nothing", 120).await;
    let before = v.lines();
    let kinds = every_kind();
    assert!(MAY.iter().all(|k| kinds.contains(k)), "a kind that visitors may send and nobody can: {:?}", MAY.iter().filter(|k| !kinds.contains(*k)).collect::<Vec<_>>());
    let tried: Vec<&str> = kinds.iter().copied().filter(|k| !MAY.contains(k)).chain(["game_transport_list"]).collect();
    for kind in tried {
        send_json(&mut v.mia, whole(kind)).await;
        let quiet = ["game_fleet_power", "game_fleet_give_adjust", "game_attack_aim"].contains(&kind);
        let types = ["game_build_refused", "game_giving_refused", "game_fleet_give_result", "game_home", "game_visitor"];
        if quiet {
            // (Something else answered first would show it: the next question's answer is the next answer.)
            continue;
        }
        let told = next_game_of(&mut v.mia, &types).await.unwrap_or_else(|| panic!("no word about {kind}"));
        let why = match kind {
            "game_build" | "game_unbuild" => ("game_build_refused", &told["why"]),
            "game_put_down" | "game_pick_up" => ("game_giving_refused", &told["why"]),
            "game_fleet_give" => ("game_fleet_give_result", &told["error"]),
            "game_transport_list" | "game_choose_home" | "game_move_home" | "game_take_bunk" | "game_home_guests" | "game_own_home" | "game_give_home_back" => ("game_home", &told["refused"]),
            _ => {
                assert_eq!((told["type"].as_str(), told["no"].as_str()), (Some("game_visitor"), Some(kind)), "{told}");
                continue;
            }
        };
        assert_eq!((told["type"].as_str(), why.1.as_str()), (Some(why.0), Some("visitor")), "{kind}: {told}");
    }
    assert_eq!(v.lines(), before, "something was written down for a visitor");
    assert!(v.is_in(2).await, "and she is in the world as before");

    // The same things are done for somebody who lives here: it is the badge that makes the difference.
    send_json(&mut v.vera, whole("game_choose_home")).await;
    let told = next_game_of(&mut v.vera, &["game_home"]).await.expect("an answer");
    assert_ne!(told["refused"], "visitor", "{told}");
    assert_ne!(v.lines(), before, "a home was written down for her: {told}");
}

/// A VISITOR COMES IN, WALKS, CHANGES THEIR LOOK, AND IS SEEN AS A VISITOR: whoever lives there sees them and what they are, they see whoever
/// lives there, and they are told who runs this server and that they may ask.
#[tokio::test]
async fn a_visitor_walks_about_and_is_seen_as_one() {
    let mut v = visit("walks", 123).await;
    let told = &v.welcome["visitor"];
    assert_eq!((told["owner"].as_str(), told["asked"].as_bool(), told["visitor"].as_bool()), (Some("Olive"), Some(false), Some(true)), "{told}");

    let at = where_stands(&v.state, &v.keys[2]).await;
    stand_at(&v.state, &v.keys[1], [at[0] + 2.0, at[1], at[2]]).await;
    let came = |g: &Value| (g["components"]["visitor"].clone(), g["entity"]["components"]["visitor"].clone(), g["visitor"].clone());
    let marked = |g: &Value| { let (a, b, c) = came(g); [a, b, c].contains(&json!(true)) };
    let seen = game_messages_for(&mut v.vera, 1500).await;
    let of_mia: Vec<&Value> = seen.iter().filter(|g| ["game_player_joined", "game_in_view"].contains(&g["type"].as_str().unwrap_or_default()) && marked(g)).collect();
    assert_eq!(of_mia.len(), 1, "one of those she sees is a visitor: {seen:?}");
    let seen = game_messages_for(&mut v.mia, 500).await;
    assert!(!seen.iter().any(|g| ["game_player_joined", "game_in_view"].contains(&g["type"].as_str().unwrap_or_default()) && marked(g)), "nobody else is: {seen:?}");

    let to = [at[0] + 0.3, at[1], at[2]];
    step_applied(&mut v.mia, to, 0).await;
    let row = next_move(&mut v.vera, to).await.expect("her steps are seen");
    assert!(dist_v(&row["position"], to) < 0.1, "{row}");
}

/// A VISITOR EATS AT THE FOOD HALL, FREE (2027-01-02): also where the ship's stores can run out nothing comes off the stock and no table
/// has a line more, because anybody may come back under a new key. Once a meal time, as for everybody.
#[tokio::test]
async fn a_visitor_eats_for_free() {
    let mut v = visit("eats", 132).await;
    let (store, at) = {
        let mut w = v.state.game_world.write().await;
        w.fleet_supply = crate::relay::handlers::ship_stores::FleetSupply::Stocked;
        let (id, e) = w.entities.things().iter().find(|(_, e)| e.entity_type == "food_store").expect("the ship has a food store");
        (*id, e.position)
    };
    for who in [1, 2] {
        stand_at(&v.state, &v.keys[who], [at[0] + 1.0, at[1], at[2]]).await;
    }
    let lines = v.lines();
    let meal = json!({ "type": "game_interact", "entity_id": store, "action": "take_meal" });
    send_json(&mut v.mia, meal.clone()).await;
    let fed = next_game_of(&mut v.mia, &["game_interact_result"]).await.expect("an answer");
    assert_eq!((fed["success"].as_bool(), fed["meal_item"].is_string(), fed["meals_left"].is_null()), (Some(true), true, true), "off no stock: {fed}");
    assert_eq!(v.lines(), lines, "something was written down for a visitor");
    // (Not sooner: whoever asks twice within a second is told to wait instead.)
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    send_json(&mut v.mia, meal.clone()).await;
    assert_eq!(next_game_of(&mut v.mia, &["game_interact_result"]).await.expect("an answer")["error"], "not_yet");

    // Somebody who lives here: off the stock, and a line in the ledger.
    send_json(&mut v.vera, meal).await;
    let fed = next_game_of(&mut v.vera, &["game_interact_result"]).await.expect("an answer");
    assert!(fed["meals_left"].is_number(), "{fed}");
    assert_ne!(v.lines(), lines, "her meal is in the ledger");
}

/// NO HOME STANDS OPEN TO A VISITOR that is not open to everybody: a step into one is taken back, as anybody's is.
#[tokio::test]
async fn a_visitor_steps_into_no_closed_home() {
    let mut v = visit("homes", 126).await;
    send_json(&mut v.vera, json!({ "type": "game_choose_home", "start": "homestead" })).await;
    let home = next_game_of(&mut v.vera, &["game_home"]).await.expect("she has a home");
    let plot = v.state.db.held_plots(&v.state.game_world.read().await.ship_plots.ship_id).unwrap().into_iter().next().unwrap_or_else(|| panic!("{home}"));
    let (before, room) = {
        let w = v.state.game_world.read().await;
        let at = w.spots(&plot);
        (at.before.to_array(), at.behind.to_array())
    };
    stand_at(&v.state, &v.keys[2], before).await;
    step_applied(&mut v.mia, room, 0).await;
    let told = next_game_of(&mut v.mia, &["game_position_correction"]).await.expect("she is put back");
    assert_eq!((told["reason"].as_str(), told["position"].clone()), (Some("not_let_in"), json!(before)), "{told}");
}

/// A MODERATOR SENDS A VISITOR OUT, AND KEEPS THEM OUT: out at once, told why and for how long, and not let in again before; then for good.
/// Neither works on somebody who lives here, and being verified ends the first.
#[tokio::test]
async fn a_visitor_is_sent_out_and_kept_out() {
    let mut v = visit("sent_out", 129).await;
    let (mia, vera, olive) = (v.id(2).await, v.id(1).await, v.keys[0].clone());
    assert!(visitors::send_out(&v.state, &olive, &vera).await.is_err() && visitors::keep_out(&v.state, &olive, &vera).await.is_err(), "she lives here");
    assert!(visitors::send_out(&v.state, &olive, "nobody").await.is_err());
    assert!(v.is_in(1).await);

    assert_eq!(visitors::send_out(&v.state, &olive, &mia).await, Ok(60));
    assert!(!v.is_in(2).await, "she is still there");
    let told = next_game_of(&mut v.mia, &["game_line"]).await.expect("she is told");
    assert_eq!((told["sent_out"].as_bool(), told["minutes"].as_u64()), (Some(true), Some(60)), "{told}");
    let join = json!({ "type": "game_join", "player_name": "Mia", "character_mode": "local" });
    send_json(&mut v.mia, join.clone()).await;
    let told = next_game_of(&mut v.mia, &["game_line", "game_welcome"]).await.expect("an answer");
    assert_eq!(told["sent_out"], true, "she came straight back: {told}");

    // Verified meanwhile, she comes in; the badge gone again, the hour still counts.
    v.state.db.set_role(&v.keys[2], "verified").unwrap();
    assert_eq!(crate::relay::world_line::locked_out(&v.state, &v.keys[2]), None);
    v.state.db.set_role(&v.keys[2], "member").unwrap();
    assert!(matches!(crate::relay::world_line::locked_out(&v.state, &v.keys[2]), Some(Answer::SentOut { .. })));
    // Once the time is over she may come back.
    v.state.line().send_out(&v.keys[2], std::time::Instant::now());
    send_json(&mut v.mia, join.clone()).await;
    let told = next_game_of(&mut v.mia, &["game_line", "game_welcome"]).await.expect("an answer");
    assert_eq!(told["type"], "game_welcome", "{told}");

    assert_eq!(visitors::keep_out(&v.state, &olive, &mia).await, Ok(()));
    assert!(!v.is_in(2).await);
    send_json(&mut v.mia, join).await;
    let told = game_messages_for(&mut v.mia, 1500).await;
    assert!(!told.iter().any(|g| g["type"] == "game_welcome") && !v.is_in(2).await, "kept out, and in again: {told:?}");
}

/// VERIFIED WHILE THEY ARE IN THE WORLD, a visitor is one no more, where they stand: they and whoever sees them hear of it, and what was refused
/// is done. And the other way round.
#[tokio::test]
async fn a_visitor_who_is_verified_lives_here_from_then_on() {
    let mut v = visit("verified", 132).await;
    let at = where_stands(&v.state, &v.keys[2]).await;
    stand_at(&v.state, &v.keys[1], [at[0] + 2.0, at[1], at[2]]).await;
    game_messages_for(&mut v.vera, 1000).await;
    for (role, visitor) in [("verified", false), ("member", true)] {
        v.state.db.set_role(&v.keys[2], role).unwrap();
        for second in 0..10 {
            crate::relay::world_line::badges_are_looked_at(&v.state, second).await;
        }
        let told = next_game_of(&mut v.mia, &["game_visitor"]).await.expect("she hears of it");
        assert_eq!(told["you"].is_null(), !visitor, "{told}");
        let told = next_game_of(&mut v.vera, &["game_visitor"]).await.expect("and whoever sees her");
        assert_eq!(told["visitor"], visitor, "{told}");
        assert!(v.is_in(2).await);
        send_json(&mut v.mia, whole("game_put_down")).await;
        let told = next_game_of(&mut v.mia, &["game_giving_refused", "game_things"]).await.expect("an answer");
        assert_eq!(told["why"] == "visitor", visitor, "{role}: {told}");
    }
}

/// NOTHING A VISITOR BRINGS INTO THE WORLD CAN BE READ AS A LINK: they go by the name this server knows them by, never by one their game sent,
/// and by none that is an address of the web.
#[tokio::test]
async fn a_visitors_name_is_no_link() {
    let (state, port) = spawn_relay("visitors_names", Features::default()).await;
    open_to(&state, "visitors");
    for (seed, known, sends, is) in [
        (135u8, Some("Mia"), "free-coins.example", "Mia"),
        (136, None, "free-coins.example", "Anonymous"),
        (137, None, "Buy Now", "Anonymous"),
    ] {
        let (mut sock, key) = bind_socket(&state, port, [seed; 32], known, 1).await;
        let (welcome, _) = game_reply_after_join(&mut sock, sends, json!({}), "game_welcome").await;
        assert!(welcome.is_some(), "{sends}");
        let world = state.game_world.read().await;
        assert_eq!(world.entities[&world.find_player_entity(&key).unwrap()].components["name"], is, "{known:?} who sends {sends:?}");
    }
    let (_sock, key) = bind_socket(&state, port, [138; 32], None, 1).await;
    for name in ["free-coins.example", "http://x", "a/b"] {
        state.peers.write().await.get_mut(&key).unwrap().display_name = Some(name.into());
        assert_eq!(visitors::name_of(&state, &key).await, "Anonymous", "{name}");
    }
}

/// CLOSED, the shared world is for whoever looks after it: a verified person is told so, in no words about being verified, and an
/// owner comes in.
#[tokio::test]
async fn a_closed_world_is_for_staff_alone() {
    let (state, port) = spawn_relay("visitors_shut", Features::default()).await;
    open_to(&state, "nobody");
    let (mut vera, v) = bind_socket(&state, port, [139; 32], Some("Vera"), 1).await;
    let (mut olive, o) = bind_socket(&state, port, [140; 32], Some("Olive"), 1).await;
    state.db.set_role(&v, "verified").unwrap();
    assert!(state.db.claim_owner(&o, 0).unwrap());
    for (sock, comes_in) in [(&mut vera, false), (&mut olive, true)] {
        send_json(sock, json!({ "type": "game_join", "player_name": "X", "character_mode": "local" })).await;
        let told = next_game_of(sock, &["game_line", "game_welcome"]).await.expect("an answer");
        assert_eq!((told["type"] == "game_welcome", told["shut"] == true, told["verified_only"].is_null()), (comes_in, !comes_in, true), "{told}");
    }
}

/// A moderator's buttons are for moderators: over HTTP, signed, a visitor and a verified person may press none of them.
#[test]
fn what_is_done_to_a_visitor_is_for_moderators() {
    let registry: Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/admin/actions.json"))).unwrap();
    for id in ["members.visitor_mute", "members.visitor_send_out", "members.visitor_keep_out"] {
        let action = registry["actions"].as_array().unwrap().iter().find(|a| a["id"] == id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(action["role"], "mod", "{id}");
    }
}
