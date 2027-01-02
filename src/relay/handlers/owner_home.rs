//! THE SERVER OWNER'S OWN HOME, BEFORE HOMES ARE OPEN TO PEOPLE (the operator, 2026-12-31: "I don't technically have a home in the MMO
//! so I can't visit my home."). Until then it took six steps: their own public key, a home's number, Hold in Server Settings, and back
//! to the map of homes to move in. Now one button where they look for their home (the app's Characters and Your home, the website's
//! Where you live) does both halves: the home is held for them, so it is theirs however long they stay away and through a
//! start over (homes_away.rs), and they live in it. It is a free one that is held for nobody and not kept aside, the
//! nearest to the first town hall, or the one they had held for themselves already. Everybody else's homes stay closed.
//!
//! They can give it back: the hold goes with it, and what they built there is packed and stands again on their next home here.
//!
//! Only the owner is offered either (`HomeAnswer::own_home`, `owner`), and it is always their own home: nobody can be given or
//! rid of one this way. Asked by anybody else, or with nothing to take or give back, the answer is the one to "where do I live?".

use serde_json::{json, Map};

use humanity_ship::home_cells::PlotKey;

use crate::relay::handlers::game_state::GameWorld;
use crate::relay::handlers::homes_away::{held_for, kept_back, HeldFor, Rules};
use crate::relay::handlers::shared_build;
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;
use crate::relay::storage::{plot_owner_id, Storage};

/// The home the button gives the person with `key`, by its plot's id. None for anybody but this server's owner, while they have one,
/// and once homes are open: then they pick one as everybody does.
pub fn offered(world: &GameWorld, db: &Storage, rules: &Rules, key: &str) -> Option<String> {
    if rules.open || !db.is_owner(key) || db.held_by(&world.ship_plots.ship_id, &plot_owner_id(key)).ok()?.is_some_and(|plot| world.ship_plots.plot(&plot).is_some()) {
        return None;
    }
    if let Some(held) = held_for(world, db, rules, key) {
        return Some(held);
    }
    let (back, lived_in) = (kept_back(world, rules), db.held_plots(&world.ship_plots.ship_id).ok()?);
    let homes = world.plot_ids_of_kind(&world.starts.default_start().plot_kind);
    homes.into_iter().find(|id| !back.contains_key(*id) && !lived_in.contains(*id)).map(str::to_string)
}

/// The person with `key` takes the home they are offered: held for them from now on, and theirs. Whether they did.
pub fn take(state: &RelayState, world: &mut GameWorld, key: &str) -> Result<bool, String> {
    let (db, rules, me) = (&state.db, Rules::load(&state.db), plot_owner_id(key));
    let Some(plot) = offered(world, db, &rules, key) else { return Ok(false) };
    // One held for them that nobody can live in yet stays promised to them: then this one is theirs without being held.
    if !rules.held.iter().any(|h| h.owner() == me) {
        let mut held = rules.held;
        held.push(HeldFor { home: plot.clone(), person: key.to_string() });
        keep(db, held)?;
    }
    let all: Vec<&str> = world.ship_plots.plots.iter().map(|p| p.id.as_str()).collect();
    let taken = db.claim_plot(&world.ship_plots.ship_id, &me, &all, &[plot.as_str()]).map_err(|e| e.to_string())?;
    world.lived_in.read_again();
    // Never whose beside which (increment 6 plan 3.11).
    tracing::info!("Game: this server's owner took a home before homes are open");
    Ok(taken.is_some())
}

/// The person with `key`, this server's owner, gives the home they live in back: it is held for them no more, anybody can be given it, and
/// what stood on it is packed for them. Whether they did.
pub fn give_back(state: &RelayState, world: &mut GameWorld, key: &str) -> Result<bool, String> {
    let (db, ship, me) = (&state.db, world.ship_plots.ship_id.clone(), plot_owner_id(key));
    if !db.is_owner(key) {
        return Ok(false);
    }
    let Some(plot) = db.held_by(&ship, &me).map_err(|e| e.to_string())? else { return Ok(false) };
    let rules = Rules::load(db);
    let this = PlotKey::named(&plot);
    let mut held = rules.held.clone();
    held.retain(|h| h.owner() != me || this.is_none() || world.ship_plots.home_named(&h.home).map(|(_, _, at)| at) != this);
    if held != rules.held {
        keep(db, held)?;
    }
    let frame = shared_build::plot_frame_id(&plot);
    let packed = db.give_home_back(&ship, &plot, &frame, &me).map_err(|e| e.to_string())?;
    shared_build::forget_frame(state, world, &frame);
    if let Some(entity) = world.find_player_entity(key) {
        world.moves_on_house_gone(entity);
        world.set_home_plot(entity, None);
    }
    world.lived_in.read_again();
    tracing::info!("Game: this server's owner gave a home back, {packed} piece(s) packed for their next one");
    Ok(true)
}

fn keep(db: &Storage, held: Vec<HeldFor>) -> Result<(), String> {
    Rules::change(db, &Map::from_iter([("held".to_string(), json!(held))])).map(|_| ())
}

#[cfg(test)]
#[path = "owner_home_tests.rs"]
mod tests;
