//! The registry's actions for the month's traffic (2026-12-23, traffic.rs): `traffic.status` and `traffic.set`. Both
//! apps' panels run these, and an AI can. A number left out of a save keeps what it has.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;

/// What an owner sets here; the rest is in data/server/traffic.ron. `used_gb` is no rule: it puts the count where the
/// host says it is.
pub const NUMBERS: [&str; 3] = ["allowance_gb", "begins_on", "used_gb"];
pub const SWITCHES: [&str; 1] = ["count_incoming"];

/// `traffic.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let now = state.traffic.status();
    Ok(Ran::said(said(&now)).with_data(now))
}

/// `traffic.set`: any of them.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut changes: Map<String, Value> = Map::new();
    for name in NUMBERS.into_iter().filter(|name| *name != "used_gb") {
        if let Some(n) = inputs.number(name) {
            changes.insert(name.into(), json!(n.max(0)));
        }
    }
    for name in SWITCHES {
        if let Some(on) = inputs.flag(name) {
            changes.insert(name.into(), json!(on));
        }
    }
    let used = inputs.number("used_gb").map(|n| n.clamp(0, i64::from(u32::MAX)) as u32);
    state.traffic.change(&state.db, &changes, used).map_err(Refusal::failed)?;
    state.line().allowed = state.traffic.allowed();
    let now = state.traffic.status();
    let said = said(&now);
    Ok(Ran::said(said.clone()).logged_as(said).with_data(now))
}

fn said(now: &Value) -> String {
    let rules = &now["rules"];
    let counts = if rules["count_incoming"] == true { "sent and received" } else { "sent" };
    match rules["allowance_gb"].as_u64().unwrap_or(0) {
        0 => format!("Traffic this month: {} GB {counts}, no limit. The next month begins on {}.", now["used_gb"], now["ends"].as_str().unwrap_or("")),
        limit => format!("Traffic this month: {} of {limit} GB {counts}. The next month begins on {}.", now["used_gb"], now["ends"].as_str().unwrap_or("")),
    }
}
