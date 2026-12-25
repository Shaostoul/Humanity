//! Knocking at a home (docs/design/who-may-come-in.md, section 3).
//!
//! `game_knock {plot}`: somebody at the edge of a home knocks. The person who lives there, when they are in the world, is
//! told who (`game_knock {by}`, as far as they may know it, names_shown.rs); their own game drops a knock from somebody they blocked. THE ONE WHO KNOCKED IS TOLD
//! NOTHING, whatever comes of it: nobody home, somebody who does not want to be disturbed, a knock too soon after the
//! last one, having been shown out today (home_show_out.rs) and an empty house all look the same from the street. Their game says "Nobody answers" by its own
//! clock.
//!
//! `game_let_in {by}`, the code of whoever knocked: the person who lives there opens. Whoever knocked may come in for an hour, and hears that,
//! with the home's plot, which they stand at (`game_let_in {plot, for_s}`). It is kept only in memory
//! (home_doors.rs), and ends when the visitor leaves the world.

use super::game_interest::send_to;
use super::move_check::relay_now_s;
use super::msg_handlers::perception_rate_allows;
use crate::relay::handlers::game_state::GameWorld;
use crate::relay::relay::RelayState;
use glam::Vec3;
use humanity_ship::starts::{KNOCK, LET_IN, LET_IN_FOR_S};
use std::collections::HashSet;
use std::sync::Arc;

/// How far from the home's ground somebody can be and still knock, metres: its gate is at the edge, a verge
/// away from the street, and the place the server has is a little behind.
const AT_DOOR_M: f32 = 4.0;

/// The home of the person in the world with `key`, by its plot.
pub(super) fn home_of<'a>(world: &'a GameWorld, key: &str) -> Option<&'a str> {
    let me = world.find_player_entity(key)?;
    world.entities.get(&me)?.components.pointer("/home_plot/id")?.as_str()
}

/// The key of whoever lives at `plot`, when they are in the world.
fn person_at(world: &GameWorld, plot: &str) -> Option<String> {
    let theirs = world.entities.values().find(|e| e.entity_type == "player" && e.components.pointer("/home_plot/id").and_then(|v| v.as_str()) == Some(plot))?;
    theirs.owner.clone()
}

pub async fn knock(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !perception_rate_allows(state, my_key, "knock") {
        return;
    }
    let Some(plot) = raw.get("plot").and_then(|v| v.as_str()) else { return };
    let world = state.game_world.read().await;
    let Some(me) = world.find_player_entity(my_key) else { return };
    let at = Vec3::from(world.entities[&me].position);
    let now = relay_now_s();
    if !world.ground().beside_home(at, plot, AT_DOOR_M) || !world.home_doors.change().knock(me, plot, now) || world.home_doors.now().shown_out_of(my_key, now).contains(&plot) {
        return;
    }
    if let Some(person) = person_at(&world, plot).filter(|p| p != my_key) {
        let said = serde_json::json!({ "type": KNOCK, "by": world.person_told(&person, my_key) });
        send_to(state, HashSet::from([person]), &said);
    }
}

pub async fn let_in(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !perception_rate_allows(state, my_key, "let_in") {
        return;
    }
    let Some(by) = raw.get("by").and_then(|v| v.as_str()) else { return };
    let world = state.game_world.read().await;
    let (Some(plot), Some(visitor)) = (home_of(&world, my_key).map(str::to_string), world.person_meant(my_key, by)) else { return };
    if world.home_doors.change().opens_after_knock(visitor.id, &plot, my_key, relay_now_s()) {
        send_to(state, HashSet::from([visitor.key.clone()]), &serde_json::json!({ "type": LET_IN, "plot": plot, "for_s": LET_IN_FOR_S }));
    }
}
