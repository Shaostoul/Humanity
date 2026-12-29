//! Two people who share a house (docs/design/joined-homes.md, section 5; rung 1).
//!
//! Whoever lives at `plot` gives somebody a household permit that says `live` ([`PermitMay::Live`]). Each keeps their
//! own home; the server keeps nothing of who lives with whom, and nobody else is told. What it does with such a permit:
//! - WAKING THERE ([`lives_there`], [`at_home_there`]): a join may name that home as the place to stand at (`wake`, with
//!   the permit). When the permit works they are stood where they asked in it, instead of at their own, and the gate
//!   (home_doors.rs) knows that they were let in.
//! - THEIR THINGS GO HOME (`game_things_home`): what they built at the giver's home, wherever that is by now, stands there
//!   no more. The server packs it for them and says what it was; their game puts what it was made of into their own
//!   home's storage and says so (`got`), and the rows go. Asked for with the permit, also one that ran out or was taken
//!   back: nobody can keep what is somebody else's. A game closed between the two finds those pieces standing on its own
//!   plot at the next join, as after a home that went (homes_away.rs `settle`), and nothing is lost.

use super::game_interest::send_to;
use super::game_state::{GameWorld, JoinHome};
use super::move_check::relay_now_s;
use super::msg_handlers::perception_rate_allows;
use super::shared_build::{judge_permit_check, plot_frame_id, things_gone, Asker};
use crate::relay::audience::{self, OwnNames};
use crate::relay::relay::RelayState;
use crate::relay::storage::{plot_owner_id, Storage};
use humanity_core::build_permission::{Permit, PermitMay};
use humanity_protocol::pq_crypto::{verify_plot_permit, PlotPermitError};
use humanity_ship::starts::THINGS_HOME;
use humanity_systems::construction::shared::MAX_PIECES_PER_FRAME;
use std::collections::HashSet;
use std::sync::Arc;

fn now_s() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Before a join is given a home: does the permit it brings let `key` live in the home it asks to stand in? Then
/// `join.lives_in` says so. Not after they were shown out of it.
pub fn lives_there(state: &Arc<RelayState>, world: &GameWorld, key: &str, join: &mut JoinHome) {
    lives_there_as(&state.db, world, key, join, audience::of(state));
}

fn lives_there_as(db: &Storage, world: &GameWorld, key: &str, join: &mut JoinHome, names: OwnNames) {
    join.lives_in = None;
    let Some((wake, permit)) = join.wake.as_ref().and_then(|w| Some((w, w.permit.as_ref()?))) else { return };
    if wake.place != permit.plot || permit.may < PermitMay::Live {
        return;
    }
    // They hold no home yet as far as this goes: a permit for one's own is no leave to be stood there by it.
    let who = Asker { key: key.into(), did: plot_owner_id(key), home_plot: None, ranks: Default::default(), names, peer: audience::presenter_peer() };
    let works = judge_permit_check(&world.pieces, db, &world.ship_plots.ship_id, &who, permit, now_s()).is_ok();
    let shown_out = world.home_doors.now().shown_out_of(key, relay_now_s()).contains(&permit.plot.as_str());
    if works && !shown_out {
        join.lives_in = Some(permit.plot.clone());
    }
}

/// Once they are in the world: the gate knows that `player` was let into the home they live in.
pub fn at_home_there(world: &mut GameWorld, player: u64, join: &JoinHome) {
    let permit = join.wake.as_ref().and_then(|w| w.permit.as_ref());
    if let Some(p) = permit.filter(|p| join.lives_in.as_ref() == Some(&p.plot)) {
        world.home_doors.change().lets_in(player, p, relay_now_s());
    }
}

/// Did `issuer` sign this permit to live there for `me`? Whether it still works is not asked: what is theirs is theirs.
fn was_given(p: &Permit, me: &str, names: &OwnNames) -> bool {
    let Some(aud) = names.admit_pass(&p.aud, audience::presenter_peer()) else { return false };
    let signed = verify_plot_permit(&p.issuer, &aud, &p.plot, me, p.may.as_str(), &p.serial, p.expiry, &p.sig, now_s());
    p.may >= PermitMay::Live && matches!(signed, Ok(()) | Err(PlotPermitError::Expired))
}

/// `game_things_home {permit}`: what I built at the home of whoever gave me this permit goes home with me; the answer lists
/// it (`pieces`, a `piece_id` and a `blueprint_id` each). `game_things_home {got}`: my game has put those away.
pub async fn things_home(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    if let Some(got) = raw.get("got").and_then(|v| v.as_array()) {
        // Counted apart from the asking: this one follows at once.
        if !perception_rate_allows(state, my_key, "things_got") {
            return;
        }
        let ids: Vec<u64> = got.iter().take(MAX_PIECES_PER_FRAME).filter_map(|v| v.as_u64()).collect();
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        if let Err(e) = state.db.forget_packed(&ship, &plot_owner_id(my_key), &ids) {
            tracing::warn!("Game: pieces somebody has put away could not be forgotten: {e}");
        }
        return;
    }
    if !perception_rate_allows(state, my_key, "things_home") {
        return;
    }
    let Some(permit) = raw.get("permit").and_then(|v| serde_json::from_value::<Permit>(v.clone()).ok()) else { return };
    let me = plot_owner_id(my_key);
    if !was_given(&permit, &me, &audience::of(state)) {
        return;
    }
    let mut world = state.game_world.write().await;
    let ship = world.ship_plots.ship_id.clone();
    let giver = plot_owner_id(&permit.issuer);
    // Wherever they live now: a home that moved took along what stood on it.
    let packed = state.db.held_by(&ship, &giver).and_then(|plot| state.db.pack_things_of(&ship, &me, &giver, plot.map(|p| plot_frame_id(&p)).as_deref()));
    let packed = match packed {
        Ok(p) => p,
        Err(e) => return tracing::warn!("Game: what somebody built at a home they shared could not be packed: {e}"),
    };
    things_gone(state, &mut world, my_key, &packed);
    let pieces: Vec<_> = packed.iter().map(|p| serde_json::json!({ "piece_id": p.piece_id, "blueprint_id": p.blueprint_id })).collect();
    if !pieces.is_empty() {
        // Never whose, nor where.
        tracing::info!("Game: {} piece(s) go home from a house that was shared", pieces.len());
    }
    send_to(state, HashSet::from([my_key.to_string()]), &serde_json::json!({ "type": THINGS_HOME, "plot": permit.plot, "pieces": pieces }));
}

#[cfg(test)]
#[path = "home_shared_tests.rs"]
mod tests;
