//! The registry's actions for the homes on this server's ship (2026-12-24, handlers/homes_away.rs `Rules`): whether they
//! are open, whether the map of them is shown, and how long one is kept. `homes.status` and `homes.set`. Both apps' panels run these, and an AI can.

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

/// `homes.set`'s yes-or-no inputs.
pub const SWITCHES: [&str; 2] = ["open", "map"];

/// `homes.set`: what is left out keeps what it has.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut changes = Map::new();
    if let Some(days) = inputs.number("away_days") {
        changes.insert("away_days".into(), json!(days.max(0)));
    }
    for name in SWITCHES {
        if let Some(on) = inputs.flag(name) {
            changes.insert(name.into(), json!(on));
        }
    }
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    // The map is told anew at the next look, not a minute later.
    state.game_world.write().await.lived_in.read_again();
    Ok(Ran::said(said(&rules)).logged_as(said(&rules)).with_data(json!({ "rules": rules })))
}

fn said(rules: &Rules) -> String {
    let open = if rules.open { "Homes are open: people can choose one." } else { "Homes are not open yet: nobody is given one, and whoever has one keeps it." };
    let map = if rules.map { "The map of homes is shown." } else { "The map of homes is hidden." };
    let kept = match rules.away_days {
        0 => "Every home is kept for good, however long its holder stays away.".to_string(),
        days => format!("Once the ship is full, a home whose holder has been away more than {days} days goes to somebody who asks."),
    };
    format!("{open} {map} {kept}")
}
