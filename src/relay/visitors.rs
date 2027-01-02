//! VISITORS IN THE SHARED WORLD (operator, 2027-01-01: "What if we allow unverified people in? No one can claim a home at the
//! moment but, they can all get in to test server load."; docs/design/flood-defense.md section 15). Where the owner set
//! `who: "visitors"` (world_line.rs), whoever is not verified comes in as a visitor: they walk, look, ride, wave and see
//! everybody, and change nothing that belongs to anybody.
//!
//! ONE LIST decides it, [`MAY`]: the messages about the world that are taken from a visitor. Everything else is refused before
//! its handler runs, so a new kind of message is not for visitors until it is named here. Whoever waits for an answer gets the
//! refusal their game knows (a wall comes back to the backpack, a thing stays in the hand), so nothing is lost by trying.
//!
//! - Nobody learns more of anybody than before. Others see that somebody is a visitor (`visitor` beside their look), and may
//!   switch visitors off for themselves (the app, src/engine/visitors.rs).
//! - A visitor goes by the name they chose on this server, never by one their game made up, and by none that is an address of
//!   the web: nothing they bring into the world can be read as a link.
//! - Any moderator can send a visitor out, or keep them out ([`send_out`], [`keep_out`]; admin/visitors.rs).
//! - Verified in the meantime, they are no visitor any more within ten seconds, where they stand ([`looked_at`]).
//!
//! Tested over real connections: features/tests/visitors.rs.

use std::sync::Arc;
use std::time::{Duration, Instant};

use humanity_core::build_permission::Why;
use humanity_protocol::chat_access::ReadLevel;
use humanity_ship::starts::HomeRefusal;
use serde_json::{json, Value};

use super::chat_access::rank_of;
use super::handlers::{home_plots, shared_build};
use super::relay::RelayState;
use super::world_line::{tell, Answer, Who};

/// The messages about the world that are taken from a visitor: coming and going, walking and looking about, and what only reads.
/// A permit is looked at too: whoever lives there may let a visitor into their home. And whoever is attacked may defend themselves, but not
/// with the ship's guns (`game_attack_aim`).
pub const MAY: [&str; 23] = [
    "game_join", "game_leave", "game_here", "game_view_again", "game_position_update", "game_look", "game_perceive", "game_interact", "game_query_inventory",
    "game_query_entity", "game_pieces_request", "game_permit_check", "game_home_request", "game_friends_homes", "game_transport_list", "game_map_suns_request",
    "game_moves_request", "game_moves_had", "game_fleet_ledger_request", "game_fleet_gives_request", "game_fleet_totals_request", "game_attack_down",
    "game_attack_strike",
];

/// What a game sends by itself: refused without a word.
const BY_ITSELF: [&str; 3] = ["game_fleet_power", "game_fleet_give_adjust", "game_attack_aim"];

/// Whether `key` is a visitor here: visitors may come in, and nobody verified them. A database that does not answer makes them one.
pub fn is_one(state: &RelayState, key: &str) -> bool {
    state.line().rules.who == Who::Visitors && !ReadLevel::Verified.admits(rank_of(&state.db, key))
}

/// What of a message in [`MAY`] is not a visitor's all the same: a place on the list for a home, and a meal from the ship's stores.
fn takes_something(kind: &str, raw: &Value) -> bool {
    match kind {
        "game_transport_list" => raw["join"] == true,
        "game_interact" => raw["action"] == "take_meal",
        _ => false,
    }
}

/// The gate for every message about the world: true when it is not for visitors and `key` is one, who is told so.
pub async fn refuses(state: &Arc<RelayState>, key: &str, kind: &str, raw: &Value) -> bool {
    if !kind.starts_with("game_") || (MAY.contains(&kind) && !takes_something(kind, raw)) || !is_one(state, key) {
        return false;
    }
    match kind {
        "game_build" | "game_unbuild" => shared_build::refuse_all(state, key, kind, raw, Why::Visitor),
        "game_put_down" | "game_pick_up" => tell(state, key, json!({ "type": "game_giving_refused", "id": raw["id"], "why": "visitor" })),
        "game_fleet_give" => tell(state, key, json!({ "type": "game_fleet_give_result", "give_id": raw["give_id"], "item_id": raw["item_id"], "success": false, "error": "visitor" })),
        "game_interact" => tell(state, key, json!({ "type": "game_interact_result", "entity_id": raw["entity_id"], "action": raw["action"], "success": false, "error": "visitor" })),
        "game_transport_list" | "game_choose_home" | "game_move_home" | "game_take_bunk" | "game_home_guests" | "game_own_home" | "game_give_home_back" => {
            home_plots::refuse_home(state, key, HomeRefusal::Visitor).await;
        }
        _ if BY_ITSELF.contains(&kind) => {}
        _ => tell(state, key, json!({ "type": "game_visitor", "no": kind })),
    }
    true
}

/// What the welcome says to a visitor; null to everybody else. It is the lock's own answer: who runs this server, and whether they
/// asked to be verified.
pub fn welcome_field(state: &RelayState, key: &str) -> Value {
    if is_one(state, key) { super::world_line::unverified(state, key).unwrap_or(Value::Null) } else { Value::Null }
}

/// The name a visitor goes by in the world: the one this server knows them by, unless it reads like an address of the web.
pub async fn name_of(state: &RelayState, key: &str) -> String {
    let known = super::handlers::names::in_the_game(state, key, "").await;
    if known.contains(['.', ':', '/']) { "Anonymous".to_string() } else { known }
}

/// A moderator sent them out a moment ago, and they are not verified: how long until they may come back.
pub fn sent_out(state: &RelayState, key: &str) -> Option<Answer> {
    let minutes = state.line().sent_out(key, Instant::now())?;
    (!ReadLevel::Verified.admits(rank_of(&state.db, key))).then_some(Answer::SentOut { minutes })
}

/// Somebody in the world, looked at once in ten seconds: a visitor who was verified is one no more, and somebody who lost the badge
/// is one from now on. Whoever sees them hears of it.
pub async fn looked_at(state: &Arc<RelayState>, key: &str) {
    let visitor = is_one(state, key);
    if !state.line().visits(key, visitor) {
        return;
    }
    let mut world = state.game_world.write().await;
    let Some(id) = world.find_player_entity(key) else { return };
    if let Some(parts) = world.entities.get_mut(&id).and_then(|e| e.components.as_object_mut()) {
        mark(parts, visitor);
    }
    world.shown_now(id);
    world.crowd.tell(id, &json!({ "type": "game_visitor", "player_id": id, "visitor": visitor }));
    drop(world);
    tell(state, key, json!({ "type": "game_visitor", "you": welcome_field(state, key) }));
}

/// `visitor` stands beside somebody's look for everybody who sees them, or is not there at all.
pub fn mark(parts: &mut serde_json::Map<String, Value>, visitor: bool) {
    parts.remove("visitor");
    if visitor {
        parts.insert("visitor".into(), json!(true));
    }
}

/// The visitor in the world whom this server names `who` to `by` (handlers/names_shown.rs: a code of their own for each person, so
/// somebody who hides their name can be meant too); why not, in words.
async fn visitor_by(state: &RelayState, by: &str, who: &str) -> Result<String, &'static str> {
    let there = state.game_world.read().await.person_meant(by, who).ok_or("They are not in the shared world any more.")?;
    if !is_one(state, &there.key) {
        return Err("They live here: a visitor is somebody nobody verified. An admin can keep anybody else out of the game in Server Settings, under Members.");
    }
    Ok(there.key.clone())
}

/// A visitor leaves the world now, and may come back after `Rules::sent_out_minutes`. The answer is how many.
pub async fn send_out(state: &Arc<RelayState>, by: &str, who: &str) -> Result<u64, &'static str> {
    let key = visitor_by(state, by, who).await?;
    let minutes = u64::from(state.line().rules.sent_out_minutes);
    state.line().send_out(&key, Instant::now() + Duration::from_secs(minutes * 60));
    super::handlers::msg_handlers::despawn_player_now(state, &key).await;
    super::world_line::tell_answer(state, &key, &Answer::SentOut { minutes });
    Ok(minutes)
}

/// A visitor leaves the world now and does not come back, until an admin lifts it: a game ban like any other (Server Settings, under
/// Muted and banned). Their chat is not touched.
pub async fn keep_out(state: &Arc<RelayState>, by: &str, who: &str) -> Result<(), &'static str> {
    use super::handlers::msg_handlers::{game_ban_refusal, keep_out_of_game};
    let key = visitor_by(state, by, who).await?;
    if let Some(why) = game_ban_refusal(state, by, &key) {
        return Err(why);
    }
    keep_out_of_game(state, by, &key, "").await
}

/// A visitor can't write here any more: the same as Mute anywhere. By their name, which is what a mute goes by; somebody without
/// one can't write anyway.
pub async fn name_to_mute(state: &RelayState, by: &str, who: &str) -> Result<String, &'static str> {
    let key = visitor_by(state, by, who).await?;
    state.db.current_name_for_key(&key).ok().flatten().ok_or("They have no name here, and nobody without one can write in the chat.")
}
