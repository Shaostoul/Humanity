//! The registry's actions for the line for the shared world (2026-12-23, world_line.rs): `line.status` (the numbers
//! in force, who is in and how many wait) and `line.set`. Both apps' panels run these, and an AI can. A number left
//! out of a save keeps what it has.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;
use crate::relay::world_line::Rules;

/// The numbers and the switches an owner sets here; the rest are in data/server/world_line.ron.
pub const NUMBERS: [&str; 7] = ["people", "address_share_percent", "friends_share_percent", "turn_seconds", "kept_minutes", "idle_minutes_in_line", "idle_minutes_always"];
pub const SWITCHES: [&str; 3] = ["verified_only", "staff_go_ahead", "members_go_ahead"];

/// `line.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let now = state.line().status();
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
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    let said = format!(
        "The shared world is open to {}. Its line: {} people at once, {}% of them from one address, {}% for friends brought ahead, a turn held {} seconds, a place kept {} minutes, asked after {} quiet minutes while others wait and {} otherwise (0: never); staff go ahead: {}, members: {}.",
        if rules.verified_only { "verified people only" } else { "everybody" },
        rules.people, rules.address_share_percent, rules.friends_share_percent, rules.turn_seconds, rules.kept_minutes, rules.idle_minutes_in_line, rules.idle_minutes_always, rules.staff_go_ahead, rules.members_go_ahead
    );
    let now = {
        let mut line = state.line();
        line.rules = rules;
        line.status()
    };
    Ok(Ran::said(said.clone()).logged_as(said).with_data(now))
}
