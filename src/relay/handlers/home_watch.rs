//! The server's own round of the homes (docs/design/who-may-come-in.md, section 4), every [`ROUND_S`]:
//! - WHOEVER IS WHERE THEY MAY NO LONGER BE is stood on the street. The gate is asked about every step (move_check.rs
//!   `judge_move`), but a game may send none: it has a page open, or somebody changed it to keep still.
//! - WHAT OPENED OR SHUT TO EVERYBODY since the last round is told to everybody in one message, so however many doors
//!   open and shut, nobody's line fills with them. Whoever was shown out of one that opened hears that it stays shut
//!   to them.
//! - The times at which people last asked for something are forgotten once they matter no more.

use super::game_interest::send_to;
use super::game_state::GameWorld;
use super::move_check::relay_now_s;
use super::msg_handlers::{forget_old_asks, tell_where};
use crate::relay::relay::RelayState;
use glam::Vec3;
use humanity_core::move_row::MoveRow;
use humanity_ship::starts::{OPEN_HOMES, SHOW_OUT};
use std::collections::HashSet;
use std::sync::Arc;

/// How often, seconds: how long somebody waits at the most to hear that a home opened to everybody.
pub const ROUND_S: f32 = 2.0;

/// `player`, if the home they stand in is shut to them, stands on the street outside it, and their game is told.
pub(super) fn stand_outside(state: &Arc<RelayState>, world: &mut GameWorld, player: u64) {
    let Some(e) = world.entities.get(&player) else { return };
    let (at, rotation, key) = (e.position, e.rotation, e.owner.clone());
    if world.shut_home(player, Vec3::from(at), true, relay_now_s()).is_none() {
        return;
    }
    let (_, correction) = world.judge_move(player, at, &serde_json::json!({}));
    if let (Some(c), Some(key)) = (correction, key) {
        send_to(state, HashSet::from([key]), &c);
    }
    let position = world.entities[&player].position;
    tell_where(state, world, MoveRow { player_id: player, position, rotation, velocity: [0.0; 3], timestamp: 0.0, stance: Default::default(), doing: Default::default() });
}

pub async fn round(state: &Arc<RelayState>) {
    forget_old_asks(state);
    let mut world = state.game_world.write().await;
    if let Some((open, shut)) = world.home_doors.opened_and_shut() {
        let to = world.entities.values().filter(|e| e.entity_type == "player").filter_map(|e| e.owner.clone()).collect();
        send_to(state, to, &serde_json::json!({ "type": OPEN_HOMES, "open": open, "shut": shut }));
    }
    for (guest, plot) in world.home_doors.shown_out_of_open_homes(relay_now_s()) {
        send_to(state, HashSet::from([guest]), &serde_json::json!({ "type": SHOW_OUT, "plot": plot, "out": true }));
    }
    let players: Vec<_> = world.entities.iter().filter(|(_, e)| e.entity_type == "player").map(|(id, e)| (*id, e.position)).collect();
    for (player, at) in players {
        world.reread_let_in(player, at, &state.db);
        stand_outside(state, &mut world, player);
    }
}

/// Go round for as long as the relay runs.
pub fn start(state: Arc<RelayState>) {
    tokio::spawn(async move {
        let mut every = tokio::time::interval(std::time::Duration::from_secs_f32(ROUND_S));
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            every.tick().await;
            round(&state).await;
        }
    });
}
