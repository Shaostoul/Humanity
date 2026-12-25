//! The registry's actions for the homes of people who stay away (2026-12-24, handlers/homes_away.rs): `homes.status`
//! and `homes.set`. Both apps' panels run these, and an AI can.

use std::sync::Arc;

use serde_json::{json, Map};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::homes_away::Rules;
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;

/// `homes.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let rules = Rules::load(&state.db);
    Ok(Ran::said(said(&rules)).with_data(json!({ "rules": rules })))
}

/// `homes.set`: a number left out keeps what it has.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut changes = Map::new();
    if let Some(days) = inputs.number("away_days") {
        changes.insert("away_days".into(), json!(days.max(0)));
    }
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    Ok(Ran::said(said(&rules)).logged_as(said(&rules)).with_data(json!({ "rules": rules })))
}

fn said(rules: &Rules) -> String {
    match rules.away_days {
        0 => "Every home is kept for good, however long its holder stays away.".into(),
        days => format!("Once the ship is full, a home whose holder has been away more than {days} days goes to somebody who asks."),
    }
}
