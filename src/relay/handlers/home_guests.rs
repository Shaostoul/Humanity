//! A home whose door is open to friends or to everybody (docs/design/who-may-come-in.md, rung 2). Its person
//! chooses in Your home (home_plots.rs, `game_home_guests`), and the server keeps the choice beside the home
//! (storage/home_guests.rs). Here is what follows from it for everybody else in the shared world; the rule at the
//! gate itself is home_doors.rs.
//!
//! - EVERYBODY: each game is told which homes stand open, by their plots and never by whose they are: all of them
//!   in its welcome, and what opened or shut as `game_open_homes {open, shut}`, a moment later (home_watch.rs). Somebody who
//!   moves house with their door open to everybody is seen to: one home shuts as another opens.
//! - FRIENDS: nobody is told that a home is open to friends, not even that it is one of those. A friend's game
//!   shows the friendship passes it holds (`game_friends_homes {passes: [{key, pass}]}`: whose it is, and the pass
//!   that person gave this one), and hears where those friends' homes stand that let friends in, by the serial
//!   number of the pass: no answer has a person beside a plot. A friend whose home is shut, who has none, or
//!   whose pass is not good here is simply not in it. No list of friends is kept: only, while they are in the world,
//!   into which homes somebody was let.

use super::game_interest::send_to;
use super::game_state::GameWorld;
use super::move_check::relay_now_s;
use super::msg_handlers::ask_allowed;
use crate::relay::relay::RelayState;
use crate::relay::storage::plot_owner_id;
use humanity_protocol::pq_crypto::FriendPass;
use humanity_ship::starts::{FRIENDS_ASK_EVERY_MS, FRIENDS_HOMES, PASSES_AT_ONCE, SHOW_OUT};
use std::collections::HashSet;
use std::sync::Arc;

/// A home opened, shut, moved, or went to somebody else, or may have: its gate goes by that at once. Homes
/// open to everybody are read anew, whichever way they changed; `owner` (`plot_owner_id`) is whose friends' leave
/// to come in is looked at again. Called with the world's write lock held, as every change of a home is.
pub fn doors_changed(state: &RelayState, world: &mut GameWorld, owner: Option<&str>) {
    let ship = world.ship_plots.ship_id.clone();
    match state.db.open_homes(&ship) {
        Ok(mut open) => {
            open.retain(|p| world.ship_plots.plot(p).is_some());
            world.home_doors.change().open_to_everybody(open, relay_now_s());
        }
        // As it was: read again at the next change and at the next join.
        Err(e) => tracing::warn!("Game: could not read which homes are open: {e}"),
    }
    super::home_houses::houses_changed(state, world);
    let Some(owner) = owner else { return };
    match state.db.held_by(&ship, owner) {
        Ok(plot) => {
            let left_out = world.home_doors.change().owner_lives_at(owner, plot.as_deref());
            for (guest, left) in left_out {
                send_to(state, HashSet::from([guest]), &serde_json::json!({ "type": SHOW_OUT, "plot": left, "out": false }));
            }
        }
        Err(e) => tracing::warn!("Game: could not read where somebody lives now: {e}"),
    }
    let plot = match state.db.open_home_of(&ship, owner) {
        Ok(home) => home.map(|(plot, _)| plot),
        Err(e) => return tracing::warn!("Game: could not read who may come into a home: {e}"),
    };
    let now_s = relay_now_s();
    let moved = world.home_doors.change().friend_moved(owner, plot.as_deref(), now_s, |giver, serial| !state.db.friend_cert_withdrawn(giver, serial));
    for (player, serial) in moved {
        let Some(e) = world.entities.get(&player) else { continue };
        let Some(key) = e.owner.clone() else { continue };
        // Nor is a friend whom they showed out told where they went.
        let to: Vec<_> = plot.iter().filter(|p| !world.home_doors.now().shown_out_of(&key, now_s).contains(&p.as_str())).map(|p| (serial.clone(), p.clone())).collect();
        send_to(state, HashSet::from([key]), &friends_answer(&[serial.clone()], to.into_iter()));
    }
}

/// `asked`: the passes this is about, by their serial numbers; `homes`: those of them that open a door, and where.
fn friends_answer(asked: &[String], homes: impl Iterator<Item = (String, String)>) -> serde_json::Value {
    let homes: Vec<_> = homes.map(|(serial, plot)| serde_json::json!({ "serial": serial, "plot": plot })).collect();
    serde_json::json!({ "type": FRIENDS_HOMES, "asked": asked, "homes": homes })
}

/// `game_friends_homes`: which of my friends' homes may I come into, and which of the people round me are they (names_shown.rs
/// `passes_shown`)? Each pass is checked as every other use of it is
/// (friend_passes.rs `friend_pass`), and before anything is looked up about its giver's home: a stranger who shows a pass
/// that is not good must not learn from how long the answer took that a home is open to friends. Too soon after the last
/// ask, or not in the shared world: no answer, and the game asks again.
pub async fn friends_homes(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if !ask_allowed(state, my_key, "friends_homes", FRIENDS_ASK_EVERY_MS) {
        return;
    }
    let ship = state.game_world.read().await.ship_plots.ship_id.clone();
    let open = |key: &str| state.db.open_home_of(&ship, &plot_owner_id(key)).ok().flatten().map(|(plot, _)| plot);
    let (mut asked, mut good) = (Vec::new(), Vec::new());
    for p in raw.get("passes").and_then(|v| v.as_array()).into_iter().flatten().take(PASSES_AT_ONCE) {
        let text = |k: &str| p.get(k).and_then(|v| v.as_str());
        let (Some(key), Some(pass)) = (text("key"), text("pass")) else { continue };
        let Ok((said, _)) = humanity_protocol::pq_crypto::parse_friend_cert(pass) else { continue };
        if let Some(pass) = super::friend_passes::friend_pass(state, key, my_key, Some(pass)) {
            good.push((key.to_string(), pass));
        }
        asked.push(said.serial);
    }
    let world = state.game_world.read().await;
    let Some(player) = world.find_player_entity(my_key) else { return };
    super::names_shown::passes_shown(state, &world, my_key, &good);
    let (mut homes, now_s) = (Vec::new(), relay_now_s());
    for (key, FriendPass { serial, .. }) in good {
        // Under the lock, as they are now: a home that shut meanwhile lets nobody in.
        let Some(plot) = open(&key).filter(|p| world.ship_plots.plot(p).is_some()) else { continue };
        world.home_doors.change().lets_friend_in(player, &plot, &key, &serial, now_s);
        if !world.home_doors.now().shown_out_of(my_key, now_s).contains(&plot.as_str()) {
            homes.push((serial, plot));
        }
    }
    send_to(state, HashSet::from([my_key.to_string()]), &friends_answer(&asked, homes.into_iter()));
}

#[cfg(test)]
#[path = "home_guests_tests.rs"]
mod tests;
