//! The server's own round of the homes (docs/design/who-may-come-in.md, section 4), every [`ROUND_S`]:
//! - WHOEVER IS WHERE THEY MAY NO LONGER BE is stood on the street. The gate is asked about every step (move_check.rs
//!   `judge`), but a game may send none: it has a page open, or somebody changed it to keep still.
//! - WHAT OPENED OR SHUT TO EVERYBODY since the last round is told to everybody in one message, so however many doors
//!   open and shut, nobody's line fills with them. Whoever was shown out of one that opened hears that it stays shut
//!   to them.
//! - The times at which people last asked for something are forgotten once they matter no more.

use super::game_interest::send_to;
use super::move_check::relay_now_s;
use super::msg_handlers::forget_old_asks;
use crate::relay::crowd::ground::Ground;
use crate::relay::crowd::walker::Walker;
use crate::relay::relay::RelayState;
use humanity_ship::starts::{OPEN_HOMES, SHOW_OUT};
use std::collections::HashSet;
use std::sync::Arc;

/// How often, seconds: how long somebody waits at the most to hear that a home opened to everybody.
pub const ROUND_S: f32 = 2.0;

/// `who`, if the home they stand in is shut to them, stands on the street outside it, and their game is told.
pub(super) fn stand_outside(state: &RelayState, ground: &Ground, who: &Walker) {
    if let Some(c) = who.stands_outside(&state.game_world.crowd, ground) {
        send_to(state, HashSet::from([who.key.clone()]), &c);
    }
}

pub async fn round(state: &Arc<RelayState>) {
    forget_old_asks(state);
    // The rest without the world: nobody else waits while everybody's door is asked for.
    let (ground, everybody) = {
        let world = state.game_world.read().await;
        (world.ground(), world.walkers.values().cloned().collect::<Vec<_>>())
    };
    let news = ground.home_doors.change().opened_and_shut();
    if let Some((open, shut)) = news {
        let to = everybody.iter().map(|w| w.key.clone()).collect();
        send_to(state, to, &serde_json::json!({ "type": OPEN_HOMES, "open": open, "shut": shut }));
    }
    let still_out = ground.home_doors.change().shown_out_of_open_homes(relay_now_s());
    for (guest, plot) in still_out {
        send_to(state, HashSet::from([guest]), &serde_json::json!({ "type": SHOW_OUT, "plot": plot, "out": true }));
    }
    for who in everybody {
        let at = who.now().at;
        ground.reread_let_in(who.id, at, &state.db);
        stand_outside(state, &ground, &who);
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
