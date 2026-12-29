//! Showing somebody out of a home (docs/design/who-may-come-in.md, section 6).
//!
//! `game_in_my_home`: whoever lives there hears who is in it now. `game_show_out {who, out}`: they show one of them out.
//! That one stands on the street at once, and for a day no permit, pass, open door or knock lets them in. They are told that they
//! were shown out, and neither why nor by whom. It is kept in the server's memory only (home_doors.rs), so that no
//! list of who does not like whom is ever written down, and `out: false` ends it sooner.

use super::game_interest::send_to;
use super::home_knocks::home_of;
use super::move_check::relay_now_s;
use super::home_watch::stand_outside;
use super::msg_handlers::perception_rate_allows;
use crate::relay::handlers::game_state::GameWorld;
use crate::relay::relay::RelayState;
use crate::relay::storage::plot_owner_id;
use glam::Vec3;
use humanity_ship::starts::{IN_MY_HOME, SHOW_OUT};
use std::collections::HashSet;
use std::sync::Arc;

/// Everybody in the home on `plot` but `me`, as far as I may know who they are (names_shown.rs), the first to come into the world first.
fn people_in(world: &GameWorld, plot: &str, me: &str) -> serde_json::Value {
    let ground = world.ground();
    let mut there: Vec<_> = world.entities.iter().filter(|(_, e)| e.entity_type == "player" && e.owner.as_deref().is_some_and(|k| k != me)).collect();
    there.retain(|(_, e)| ground.beside_home(Vec3::from(e.position), plot, 0.0));
    there.sort_by_key(|(id, _)| **id);
    let people: Vec<_> = there.iter().filter_map(|(_, e)| e.owner.as_deref()).map(|key| world.person_told(me, key)).collect();
    serde_json::json!({ "type": IN_MY_HOME, "people": people })
}

pub async fn in_my_home(state: &Arc<RelayState>, my_key: &str) {
    if !perception_rate_allows(state, my_key, "in_my_home") {
        return;
    }
    let world = state.game_world.read().await;
    let Some(plot) = home_of(&world, my_key) else { return };
    send_to(state, HashSet::from([my_key.to_string()]), &people_in(&world, plot, my_key));
}

pub async fn show_out(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !perception_rate_allows(state, my_key, "show_out") {
        return;
    }
    let (Some(who), Some(out)) = (raw.get("who").and_then(|v| v.as_str()), raw.get("out").and_then(|v| v.as_bool())) else { return };
    let world = state.game_world.read().await;
    let Some(plot) = home_of(&world, my_key).map(str::to_string) else { return };
    let owner = plot_owner_id(my_key);
    let told = serde_json::json!({ "type": SHOW_OUT, "plot": plot, "out": out });
    if !out {
        let meant = |key: &String| world.crowd.names.now().code(my_key, key) == who;
        let Some(who) = world.home_doors.now().shown_out_by(&owner).into_iter().find(meant) else { return };
        if world.home_doors.change().may_come_again(&who, &owner) {
            send_to(state, HashSet::from([who]), &told);
        }
        return;
    }
    let Some(guest) = world.person_meant(my_key, who).filter(|w| w.key != my_key) else { return };
    world.home_doors.change().show_out(&guest.key, &owner, &plot, relay_now_s());
    send_to(state, HashSet::from([guest.key.clone()]), &told);
    // At once, not at their next step or the server's next round.
    stand_outside(state, &world.ground(), &guest);
    drop(world);
    let world = state.game_world.read().await;
    send_to(state, HashSet::from([my_key.to_string()]), &people_in(&world, &plot, my_key));
}
