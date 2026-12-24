//! PUTTING A THING DOWN IN THE SHARED WORLD, AND PICKING ONE UP (2026-12-23; docs/design/game-modes.md, section 7.6, rung
//! G1). The operator, that day: "let's make sure people can still give each other stuff freely."
//!
//! A game says that somebody puts a thing down, or reaches for one. The server looks whether they are there, keeps the thing
//! (storage/lying.rs) and tells everybody. What a person carries is still kept by their own game, so a changed one could put
//! down what it never had, as it can in a trade; the server holds it to things that there are, no more of them than fill one
//! slot, and so many a day.
//!
//! ```text
//! game -> server   game_put_down {id, home, goods, at}     game_pick_up {id, home}     game_moves_request {home}
//!                  game_moves_had {home, ids}               those that brought something, once the game has saved it
//! server -> game   game_moves {home, moves: [{id, way, goods, had}]}     to the one it is about
//!                  game_lying {things, gone}                         to everybody who is in the shared world
//!                  game_giving_refused {id, why}                     to the one who asked
//! ```
//!
//! A put-down that is taken and a pick-up that worked are both answered with `game_moves`, the same words a game gets when it
//! asks for its list: so an answer that is lost is not a case of its own.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use glam::{Vec2, Vec3};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_systems::giving::{self, Goods, Lying, Rules};
use serde::Deserialize;
use serde_json::{json, Value};

use super::game_interest::send_to;
use crate::relay::relay::RelayState;
use crate::relay::storage::lying::{Gone, Moved, Now, PutDown};

/// How often what lies about too long is brought home, seconds.
const TIDIED_EVERY_S: u64 = 10;
/// How much further than its game somebody may reach: where a server knows them to be is a moment old, metres.
const SLACK_M: f32 = 1.5;
/// How far over a thing on the floor somebody's eyes can be, and how far under it, metres.
const OVER_M: std::ops::RangeInclusive<f32> = -1.0..=3.0;

static RULES: LazyLock<Rules> = LazyLock::new(|| {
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
fn reaches(eye: Vec3, at: [f32; 3]) -> bool {
    let d = eye - Vec3::from_array(at);
    Vec2::new(d.x, d.z).length() <= RULES.reach_m as f32 + SLACK_M && OVER_M.contains(&d.y)
}

/// The clocks, and where the eyes of `key` are if they are in the shared world.
async fn there(state: &RelayState, key: &str) -> (Now, Option<Vec3>) {
    let world = state.game_world.read().await;
    let eye = world.entities.values().find(|e| e.entity_type == "player" && e.owner.as_deref() == Some(key)).map(|e| Vec3::from_array(e.position));
    (Now { real_s: (crate::relay::storage::now_millis() / 1000) as i64, world_s: world.game_time }, eye)
}

/// The four messages. Whoever sends one is signed in as `key`.
pub async fn handle(state: &Arc<RelayState>, key: &str, kind: &str, raw: &Value) {
    let refused = match kind {
        "game_put_down" => put_down(state, key, raw).await,
        "game_pick_up" => pick_up(state, key, raw).await,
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
                    Ok(moves) => tell_moves(state, key, home, &moves),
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
    if !is_id(&asked.id) || !is_id(&asked.home) || !asked.goods.are_real(super::trade_offers::items()) || !asked.at.iter().all(|v| v.is_finite()) {
        return Err("not_a_thing");
    }
    if !super::msg_handlers::perception_rate_allows(state, key, "put_down") {
        return Err("too_soon");
    }
    let (now, eye) = there(state, key).await;
    let AskedDown { id, home, goods, at } = asked;
    // One that was put down before its answer was lost is answered wherever they are now.
    let lies = match state.db.was_put_down(key, &id) {
        Ok(true) => PutDown::Already,
        Ok(false) if !eye.is_some_and(|eye| reaches(eye, at)) => return Err("too_far"),
        Ok(false) => {
            let by = super::task_notice::name_of(state, key).await;
            let thing = Lying { id: id.clone(), goods: goods.clone(), at, by, by_key: key.to_string() };
            state.db.put_down(&home, thing, now, &RULES, &is_food).map_err(not_kept)?
        }
        Err(e) => return Err(not_kept(e)),
    };
    match lies {
        PutDown::TooMany => return Err("too_many"),
        PutDown::Already => {}
        PutDown::Lies(thing, over) => tell_all(state, &[thing], &over).await,
    }
    tell_moves(state, key, &home, &[Moved { id, way: giving::Way::Down, goods, had: false }]);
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
    let (now, eye) = there(state, key).await;
    let lying = state.db.lying(&asked.id).map_err(not_kept)?.ok_or("gone")?;
    if !eye.is_some_and(|eye| reaches(eye, lying.at)) {
        return Err("too_far");
    }
    let gone = state.db.pick_up(key, &asked.home, &asked.id, now, &is_food).map_err(not_kept)?.ok_or("gone")?;
    tell_all(state, &[], &[gone]).await;
    Ok(())
}

fn not_kept(e: rusqlite::Error) -> &'static str {
    tracing::warn!("Things put down: not kept: {e}");
    "not_kept"
}

/// Tell `key` what is on their own list: `moves`, of the save whose home is `home`.
fn tell_moves(state: &RelayState, key: &str, home: &str, moves: &[Moved]) {
    let moves: Vec<Value> = moves.iter().map(|m| json!({ "id": m.id, "way": m.way, "goods": m.goods, "had": m.had })).collect();
    send_to(state, HashSet::from([key.to_string()]), &json!({ "type": "game_moves", "home": home, "moves": moves }));
}

/// Tell everybody in the shared world what lies there now and what has gone, and whoever has that now that they do. Who is
/// there is asked after it was kept: somebody who came in meanwhile has it in their welcome, or hears it now.
async fn tell_all(state: &RelayState, things: &[Lying], gone: &[Gone]) {
    let all = state.game_world.read().await.entities.values().filter(|e| e.entity_type == "player").filter_map(|e| e.owner.clone()).collect();
    let ids: Vec<&str> = gone.iter().map(|g| g.id.as_str()).collect();
    send_to(state, all, &json!({ "type": "game_lying", "things": things, "gone": ids }));
    for g in gone {
        tell_moves(state, &g.to, &g.home, std::slice::from_ref(&g.line));
    }
}

/// Everything that lies there, for the welcome of somebody who joins.
pub fn welcome_field(state: &RelayState) -> Value {
    json!(state.db.all_lying().unwrap_or_default())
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
    let (now, _) = there(state, "").await;
    match state.db.tidy_up(now, &RULES, &is_food) {
        Ok(gone) if gone.is_empty() => {}
        Ok(gone) => tell_all(state, &[], &gone).await,
        Err(e) => tracing::warn!("Things put down: not brought home: {e}"),
    }
}

#[cfg(test)]
#[path = "lying_tests.rs"]
mod tests;
