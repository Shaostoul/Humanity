//! The registry's actions for the line for the shared world (2026-12-23, world_line.rs): `line.status` (the numbers
//! in force, who is in and how many wait, and who asks to be let in) and `line.set`. Both apps' panels run these, and an AI can. A
//! number left out of a save keeps what it has. And what becomes of somebody who asks to be let in (2026-12-31, world_asks.rs):
//! `line.let_in` marks them verified, `line.ask_away` takes them off the list. The log says what was done, never to whom.

use std::sync::Arc;

use humanity_core::storage::data_dir;
use serde_json::{json, Map, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::flood::key_id;
use crate::relay::handlers::role_commands;
use crate::relay::relay::RelayState;
use crate::relay::released_ship::Released;
use crate::relay::storage::Asks;
use crate::relay::world_asks;
use crate::relay::world_line::Rules;

/// The numbers and the switches an owner sets here; the rest are in data/server/world_line.ron.
pub const NUMBERS: [&str; 10] = ["people", "visitors_share_percent", "sent_out_minutes", "address_share_percent", "friends_share_percent", "turn_seconds", "kept_minutes", "app_minutes", "idle_minutes_in_line", "idle_minutes_always"];
pub const SWITCHES: [&str; 2] = ["staff_go_ahead", "members_go_ahead"];

/// What the panel shows: the line, who asks to be let in, and the release whose game cannot come in here, if that is so.
async fn view(state: &RelayState) -> Value {
    let ours = state.game_world.read().await.ship_plots.ship_hash.clone();
    let mut now = state.line().status();
    now["asks"] = world_asks::list(state);
    now["other_ship"] = json!(Released::load(&data_dir()).and_then(|r| r.shut_out(&ours, env!("CARGO_PKG_VERSION"))));
    now
}

/// Who of those who ask `who` is, as the list names them.
fn asked_by(state: &RelayState, inputs: &Inputs) -> Result<Asks, Refusal> {
    let who = inputs.text("who").unwrap_or_default().to_lowercase();
    let (_, all) = state.db.who_asks_in(state.line().rules.asks_kept as usize).map_err(|e| Refusal::failed(e.to_string()))?;
    all.into_iter().find(|a| hex::encode(key_id(&a.key)) == who).ok_or_else(|| Refusal::bad("They are not on the list any more."))
}

/// `line.let_in`: they are verified from now on, and told that they may come in.
pub async fn let_in(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let ask = asked_by(&state, &inputs)?;
    let name = state.db.current_name_for_key(&ask.key).ok().flatten().ok_or_else(|| Refusal::bad("They have no name here any more, and the badge goes to a name."))?;
    let (words, changed) = role_commands::name_command_in(&state, &caller.key, "/verify", &name);
    if !changed {
        return Err(Refusal::bad(words).logged_as("A change that did not apply."));
    }
    role_commands::role_given(&state, &name).await;
    Ok(Ran::said(words).logged_as("Marked a member verified.").with_data(view(&state).await))
}

/// `line.ask_away`: off the list. They may ask again.
pub async fn ask_away(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let ask = asked_by(&state, &inputs)?;
    state.db.asks_in_no_more(&ask.key).map_err(|e| Refusal::failed(e.to_string()))?;
    Ok(Ran::said("They are off the list. They are not told, and may ask again.").logged_as("Took somebody off the list of who asks to be let in.").with_data(view(&state).await))
}

/// `line.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let now = view(&state).await;
    Ok(Ran::said(format!("{} in the shared world, {} waiting in line.", now["in_world"], now["waiting"])).with_data(now))
}

/// `line.set`: any of them.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut changes: Map<String, Value> = Map::new();
    for name in NUMBERS {
        if let Some(n) = inputs.number(name) {
            changes.insert(name.into(), json!(n.max(0)));
        }
    }
    for name in SWITCHES {
        if let Some(on) = inputs.flag(name) {
            changes.insert(name.into(), json!(on));
        }
    }
    if let Some(who) = inputs.text("who") {
        changes.insert("who".into(), json!(who));
    }
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    let said = format!(
        "The shared world is open to {}. Its line: {} people at once, {}% of them from one address, {}% for friends brought ahead, a turn held {} seconds, a place kept {} minutes ({} while the app downloads), asked after {} quiet minutes while others wait and {} otherwise (0: never); staff go ahead: {}, members: {}.",
        rules.who.words(),
        rules.people, rules.address_share_percent, rules.friends_share_percent, rules.turn_seconds, rules.kept_minutes, rules.app_minutes, rules.idle_minutes_in_line, rules.idle_minutes_always, rules.staff_go_ahead, rules.members_go_ahead
    );
    let most = rules.asks_kept as usize;
    state.line().rules = rules;
    // The world may be open to everybody now: whoever asked to be let in is told.
    for ask in state.db.who_asks_in(most).unwrap_or_default().1 {
        world_asks::perhaps_let_in(&state, &ask.key);
    }
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&state).await))
}
