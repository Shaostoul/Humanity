//! PUTTING A THING DOWN IN THE SHARED WORLD, PICKING ONE UP, AND HOLDING ONE OUT TO SOMEBODY (2026-12-23;
//! docs/design/game-modes.md, section 7.6, rungs G1 and G2). The operator, that day: "let's make sure people can still give each other stuff freely."
//!
//! A game says that somebody puts a thing down, or reaches for one. The server looks whether they are there, keeps the thing
//! (storage/lying.rs) and tells everybody. What a person carries is still kept by their own game, so a changed one could put
//! down what it never had; the server holds it to things that there are, no more of them than fill one slot, and so many a day.
//!
//! ```text
//! game -> server   game_put_down {id, home, goods, at}     game_pick_up {id, home}     game_moves_request {home}
//!                  game_moves_had {home, ids}               those that brought something, once the game has saved it
//!   held out       game_put_down {.., to}                   game_offer_off {id}         either of the two calls it off
//! server -> game   game_moves {home, moves: [{id, way, goods, had}], all}     to the one it is about; `all`: the whole list
//!                  game_lying {things, gone}                         to everybody who is in the shared world
//!                  game_offer {thing}                                to the one it is held out to
//!                  game_offer {held, id}                             to the one who holds it out: `held` is `id` here
//!                  game_offer {over, taken}                          to both
//!                  game_giving_refused {id, why}                     to the one who asked
//! ```
//!
//! A put-down that is taken and a pick-up that worked are both answered with `game_moves`, the same words a game gets when it
//! asks for its list: so an answer that is lost is not a case of its own.
//!
//! Whose a thing was, and to whom it is held out, a game is told and says by the code this server gives it for them (names_shown.rs).
//!
//! WHO MAY BE OFFERED SOMETHING: whoever stands near, and lets the giver hold things out to them (handlers/reach.rs; friends, until they
//! choose something else). Putting it down for them asks nobody.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use glam::{Vec2, Vec3};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_systems::giving::{self, Goods, Rules};
use serde::Deserialize;
use serde_json::{json, Value};

use super::game_interest::send_to;
use super::game_state::GameWorld;
use super::names_shown::{tell_things, things_told};
use super::reach;
use crate::relay::relay::RelayState;
use crate::relay::storage::lying::{Gone, Laid, Moved, Now, PutDown};

/// How often what lies about too long is brought home, seconds.
const TIDIED_EVERY_S: u64 = 10;
/// How much further than its game somebody may reach: where a server knows them to be is a moment old, metres.
const SLACK_M: f32 = 1.5;
/// How much higher or lower than somebody one can stand and hold something out to them, metres.
const SAME_FLOOR_M: f32 = 1.5;
/// How far over a thing on the floor somebody's eyes can be, and how far under it, metres.
const OVER_M: std::ops::RangeInclusive<f32> = -1.0..=3.0;

pub(super) static RULES: LazyLock<Rules> = LazyLock::new(|| {
    load_data_or_embedded(&humanity_core::storage::data_dir(), giving::FILE, Rules::from_ron).unwrap_or_else(|e| {
        tracing::error!("Things put down: data/{} does not read, so the shipped numbers hold: {e}", giving::FILE);
        Rules::default()
    })
});

/// The most lines a game says at once that it has saved.
const MOST_HAD: usize = 5000;

/// Is `item` food, which goes on aging where it lies?
fn is_food(item: &str) -> bool {
    humanity_systems::food::consume_kinds().contains_key(item)
}

#[derive(Deserialize)]
struct AskedDown {
    id: String,
    home: String,
    goods: Goods,
    at: [f32; 3],
    /// Whom it is held out to: the code of theirs.
    to: Option<String>,
}

#[derive(Deserialize)]
struct AskedUp {
    id: String,
    home: String,
}

#[derive(Deserialize)]
struct Had {
    home: String,
    ids: Vec<String>,
}

/// Is `s` an id a game or this server makes?
fn is_id(s: &str) -> bool {
    (1..=giving::MOST_ID).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Can somebody whose eyes are at `eye` reach what lies at `at`?
pub(super) fn reaches(eye: Vec3, at: [f32; 3]) -> bool {
    let d = eye - Vec3::from_array(at);
    Vec2::new(d.x, d.z).length() <= RULES.reach_m as f32 + SLACK_M && OVER_M.contains(&d.y)
}

/// The clocks, and where the eyes of each of `keys` are if they are in the shared world.
pub(super) async fn there<const N: usize>(state: &RelayState, keys: [&str; N]) -> (Now, [Option<Vec3>; N]) {
    let world = state.game_world.read().await;
    let eyes = keys.map(|key| world.entities.values().find(|e| e.entity_type == "player" && e.owner.as_deref() == Some(key)).map(|e| Vec3::from_array(e.position)));
    (Now { real_s: (crate::relay::storage::now_millis() / 1000) as i64, world_s: world.game_time }, eyes)
}

/// Whom `key` means by `code`, if they can hold something out to them.
async fn offered_to(state: &RelayState, key: &str, code: &str) -> Result<String, &'static str> {
    let world = state.game_world.read().await;
    let eyes = |id: u64| Vec3::from_array(world.entities[&id].position);
    let near = |a: Vec3, b: Vec3| Vec2::new(a.x - b.x, a.z - b.z).length() <= RULES.reach_m as f32 + SLACK_M && (a.y - b.y).abs() <= SAME_FLOOR_M;
    let (me, (them, to)) = world.find_player_entity(key).zip(world.person_meant(key, code).map(|w| (w.id, w.key.clone()))).ok_or("too_far")?;
    if me == them || !near(eyes(me), eyes(them)) {
        return Err("too_far");
    }
    if reach::allowed(state, &to, key, reach::Kind::Give, world.crowd.names.now().pass(key, &to)) { Ok(to) } else { Err("not_from_you") }
}

/// The six messages. Whoever sends one is signed in as `key`.
pub async fn handle(state: &Arc<RelayState>, key: &str, kind: &str, raw: &Value) {
    let refused = match kind {
        "game_put_down" => put_down(state, key, raw).await,
        "game_pick_up" => pick_up(state, key, raw).await,
        "game_lend_back" => {
            super::lending::let_go(state, key, raw).await;
            Ok(())
        }
        "game_offer_off" => {
            call_off(state, key, raw["id"].as_str().unwrap_or_default()).await;
            Ok(())
        }
        // One that comes too soon after another is left out: the lines are on the list when their game asks for it next.
        "game_moves_had" => {
            if let (Ok(had), true) = (serde_json::from_value::<Had>(raw.clone()), super::msg_handlers::perception_rate_allows(state, key, "moves_had")) {
                if let Err(e) = state.db.moves_had(key, &had.home, &had.ids[..had.ids.len().min(MOST_HAD)]) {
                    tracing::warn!("Things put down: what a game has saved was not written down: {e}");
                }
            }
            Ok(())
        }
        _ => {
            if let (Some(home), true) = (raw["home"].as_str(), super::msg_handlers::perception_rate_allows(state, key, "moves")) {
                match state.db.moves_of(key, home) {
                    Ok(moves) => tell_moves(state, key, home, &moves, true),
                    Err(e) => tracing::warn!("Things put down: a list was not read: {e}"),
                }
            }
            Ok(())
        }
    };
    if let Err(why) = refused {
        send_to(state, HashSet::from([key.to_string()]), &json!({ "type": "game_giving_refused", "id": raw["id"], "why": why }));
    }
}

async fn put_down(state: &Arc<RelayState>, key: &str, raw: &Value) -> Result<(), &'static str> {
    let asked: AskedDown = serde_json::from_value(raw.clone()).map_err(|_| "not_a_thing")?;
    if !is_id(&asked.id) || !is_id(&asked.home) || !asked.goods.are_real(&state.game_world.read().await.fleet_ledger.items) || !asked.at.iter().all(|v| v.is_finite()) {
        return Err("not_a_thing");
    }
    if !super::msg_handlers::perception_rate_allows(state, key, "put_down") {
        return Err("too_soon");
    }
    let AskedDown { id, home, goods, at, to } = asked;
    let (now, [eye]) = there(state, [key]).await;
    // One that was put down before its answer was lost is answered wherever they are now.
    if !state.db.was_put_down(key, &id).map_err(not_kept)? {
        let to = match &to {
            Some(code) => Some(offered_to(state, key, code).await?),
            None if !eye.is_some_and(|eye| reaches(eye, at)) => return Err("too_far"),
            None => None,
        };
        let by = super::task_notice::name_of(state, key).await;
        let thing = Laid { id: id.clone(), goods: goods.clone(), at, by, by_key: key.to_string(), lent: false };
        match (state.db.put_down(&home, thing, to.as_deref(), now, &RULES, &is_food).map_err(not_kept)?, to) {
            (PutDown::TooMany, _) => return Err("too_many"),
            (PutDown::HandsFull, _) => return Err("hands_full"),
            (PutDown::Already, _) => {}
            (PutDown::Lies(thing, over), None) => tell_all(state, &[thing], &over).await,
            (PutDown::Lies(thing, _), Some(to)) => {
                send_to(state, HashSet::from([key.to_string()]), &json!({ "type": "game_offer", "held": id, "id": thing.id }));
                let told = things_told(state, &*state.game_world.read().await, &[thing])(&to);
                send_to(state, HashSet::from([to]), &json!({ "type": "game_offer", "thing": told[0] }));
            }
        }
    }
    tell_moves(state, key, &home, &[Moved { id, way: giving::Way::Down, goods, had: false }], false);
    Ok(())
}

async fn pick_up(state: &Arc<RelayState>, key: &str, raw: &Value) -> Result<(), &'static str> {
    let asked: AskedUp = serde_json::from_value(raw.clone()).map_err(|_| "gone")?;
    if !is_id(&asked.home) {
        return Err("gone");
    }
    if !super::msg_handlers::perception_rate_allows(state, key, "pick_up") {
        return Err("too_soon");
    }
    let (now, [eye]) = there(state, [key]).await;
    if let Some(done) = super::lending::borrow(state, key, &asked.id, eye).await {
        return done;
    }
    let (lying, held_out) = state.db.lying(&asked.id).map_err(not_kept)?.ok_or("gone")?;
    // Whoever it is held out to was near when it was, a minute ago at the most.
    if !eye.is_some_and(|eye| held_out || reaches(eye, lying.at)) {
        return Err("too_far");
    }
    if !held_out && lying.by_key != key && is_shut_to(state, key, eye, lying.at).await {
        return Err("shut");
    }
    let gone = state.db.pick_up(key, &asked.home, &asked.id, now, &is_food).map_err(not_kept)?.ok_or("gone")?;
    tell_all(state, &[], &[gone]).await;
    Ok(())
}

/// Does `at` lie in a home that is shut to `key` (home_doors.rs)? What lies there is for whoever may come in, and nobody
/// reaches it over the fence or through the wall.
async fn is_shut_to(state: &RelayState, key: &str, eye: Option<Vec3>, at: [f32; 3]) -> bool {
    let world = state.game_world.read().await;
    let Some((player, _)) = world.entities.iter().find(|(_, e)| e.entity_type == "player" && e.owner.as_deref() == Some(key)) else { return true };
    // As high as the eyes of somebody who stands there: the floor itself is the edge of the home's box.
    let at = Vec3::from_array(at) + Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32;
    let inside = eye.is_some_and(|eye| world.ground().at_home_of(eye, at));
    world.shut_home(*player, at, inside, super::move_check::relay_now_s()).is_some()
}

/// `key` is one of the two between whom something is held out, and it goes back to the one who does.
async fn call_off(state: &Arc<RelayState>, key: &str, id: &str) {
    if !super::msg_handlers::perception_rate_allows(state, key, "offer_off") {
        return;
    }
    let (now, _) = there(state, []).await;
    match state.db.call_off(key, id, now, &is_food) {
        Ok(gone) => tell_all(state, &[], gone.as_slice()).await,
        Err(e) => tracing::warn!("Things put down: one that was held out did not go back: {e}"),
    }
}

fn not_kept(e: rusqlite::Error) -> &'static str {
    tracing::warn!("Things put down: not kept: {e}");
    "not_kept"
}

/// Tell `key` what is on their own list: `moves`, of the save whose home is `home`, and whether that is `all` of it.
fn tell_moves(state: &RelayState, key: &str, home: &str, moves: &[Moved], all: bool) {
    let moves: Vec<Value> = moves.iter().map(|m| json!({ "id": m.id, "way": m.way, "goods": m.goods, "had": m.had })).collect();
    send_to(state, HashSet::from([key.to_string()]), &json!({ "type": "game_moves", "home": home, "moves": moves, "all": all }));
}

/// Tell everybody in the shared world what lies there now and what has gone, and whoever has that now that they do. Of one that was
/// held out only the two hear. Who is there is asked after it was kept: somebody who came in meanwhile has it in their welcome, or
/// hears it now.
async fn tell_all(state: &RelayState, things: &[Laid], gone: &[Gone]) {
    let ids: Vec<String> = gone.iter().filter(|g| g.between.is_none()).map(|g| g.id.clone()).collect();
    tell_things(state, &*state.game_world.read().await, things, &ids);
    for g in gone {
        if let Some(two) = &g.between {
            send_to(state, HashSet::from(two.clone()), &json!({ "type": "game_offer", "over": g.id, "taken": g.line.way == giving::Way::Up }));
        }
        tell_moves(state, &g.to, &g.home, std::slice::from_ref(&g.line), false);
    }
}

/// Everything that lies there.
pub fn all(state: &RelayState) -> Vec<Laid> {
    let mut all = state.db.all_lying().unwrap_or_default();
    all.extend(super::lending::lying(state));
    all
}

/// The same for the welcome of `key`, who joins.
pub fn welcome_field(state: &RelayState, world: &GameWorld, key: &str) -> Value {
    json!(things_told(state, world, &all(state))(key))
}

/// Bring home what has lain about too long, for as long as the server runs.
pub async fn run(state: Arc<RelayState>) {
    let mut every = tokio::time::interval(std::time::Duration::from_secs(TIDIED_EVERY_S));
    loop {
        every.tick().await;
        tidy_up(&state).await;
    }
}

async fn tidy_up(state: &Arc<RelayState>) {
    let (now, _) = there(state, []).await;
    match state.db.tidy_up(now, &RULES, &is_food) {
        Ok(gone) if gone.is_empty() => {}
        Ok(gone) => tell_all(state, &[], &gone).await,
        Err(e) => tracing::warn!("Things put down: not brought home: {e}"),
    }
}

#[cfg(test)]
#[path = "lying_tests.rs"]
mod tests;
