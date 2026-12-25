//! The registry's actions for the homes of people who stay away and the homes held for somebody (2026-12-24, handlers/homes_away.rs):
//! `homes.status`, `homes.set` and `homes.hold`. Both apps' panels run these, and an AI can.

use std::sync::Arc;

use humanity_ship::home_cells::plain_address;
use serde_json::{json, Map, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::homes_away::{HeldFor, Rules};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;

/// `homes.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let rules = Rules::load(&state.db);
    Ok(Ran::said(said(&rules)).with_data(view(&state, &rules).await))
}

/// `homes.set`: a number left out keeps what it has.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut changes = Map::new();
    if let Some(days) = inputs.number("away_days") {
        changes.insert("away_days".into(), json!(days.max(0)));
    }
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    Ok(Ran::said(said(&rules)).logged_as(said(&rules)).with_data(view(&state, &rules).await))
}

/// `homes.hold`: a home of the ship is held for one person, or, with nobody named, for nobody any more. One home for one person: the
/// one held for them before is let go. The admin log names the home and never the person.
pub async fn hold(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let home = inputs.text("home").unwrap_or_default().trim().to_string();
    let person = match inputs.text("person").unwrap_or_default().trim() {
        "" => None,
        who => Some(person_named(&state, who)?),
    };
    let mut world = state.game_world.write().await;
    let ship = &world.ship_plots;
    // One this ship does not have can still be let go.
    let plot = ship.home_named(&home).map(|p| p.id.clone());
    let mut held = Rules::load(&state.db).held;
    held.retain(|h| if plot.is_some() { ship.home_named(&h.home).map(|p| &p.id) != plot.as_ref() } else { h.home != home });
    let Some(person) = person else {
        let rules = keep(&state, held)?;
        world.lived_in.read_again();
        drop(world);
        let words = format!("Home {home} is held for nobody.");
        return Ok(Ran::said(&words).logged_as(&words).with_data(view(&state, &rules).await));
    };
    let Some(plot) = plot else {
        return Err(Refusal::bad(format!("This ship has no home \"{home}\". Give its number on the list of homes, 1 for the nearest to the first town hall, or its address, such as 2 Street 18.")));
    };
    let new = HeldFor { home, person };
    let owner = new.owner();
    held.retain(|h| h.owner() != owner);
    held.push(new);
    let rules = keep(&state, held)?;
    world.lived_in.read_again();
    let ship = world.ship_plots.ship_id.clone();
    let failed = |e: rusqlite::Error| Refusal::failed(e.to_string());
    let (lives_there, theirs) = (state.db.plot_holder(&ship, &plot).map_err(failed)?, state.db.held_by(&ship, &owner).map_err(failed)?);
    let address = world.ship_plots.number(&plot).map_or_else(|| plain_address(&plot), |n| format!("Home {n}, {}", plain_address(&plot)));
    drop(world);
    let mut words = format!("{address} is held for them.");
    if lives_there.is_some_and(|l| l != owner) {
        words.push_str(" Somebody else lives there now, and keeps it until they move.");
    }
    if theirs.is_some_and(|t| t != plot) {
        words.push_str(" They have another home here: they can move to this one on the map of homes.");
    }
    Ok(Ran::said(words).logged_as(format!("{address} is held for somebody.")).with_data(view(&state, &rules).await))
}

fn keep(state: &RelayState, held: Vec<HeldFor>) -> Result<Rules, Refusal> {
    Rules::change(&state.db, &Map::from_iter([("held".to_string(), json!(held))])).map_err(Refusal::failed)
}

/// The person an admin names: by the name they have here, or by their key or `did:hum:` id as it is.
fn person_named(state: &RelayState, who: &str) -> Result<String, Refusal> {
    if who.starts_with("did:hum:") || (who.len() > 64 && who.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Ok(who.to_string());
    }
    let keys = state.db.keys_for_name(who).map_err(|e| Refusal::failed(e.to_string()))?;
    match keys.as_slice() {
        [key] => Ok(key.clone()),
        [] => Err(Refusal::bad(format!("Nobody on this server is called {who}. Give their name here, or their public key."))),
        _ => Err(Refusal::bad(format!("{who} has {} keys here, one for each device. Give the public key they play with.", keys.len()))),
    }
}

/// What the panels draw: the rules, and each held home by its number, with its address (null when this ship has no such home) and whose it is, by the
/// name they have here or the start of their key.
async fn view(state: &RelayState, rules: &Rules) -> Value {
    let world = state.game_world.read().await;
    let rows = rules.held.iter().map(|h| {
        let name = state.db.current_name_for_key(&h.person).ok().flatten();
        let person = name.unwrap_or_else(|| h.person.chars().take(20).collect::<String>() + "...");
        let plot = world.ship_plots.home_named(&h.home).map(|p| p.id.as_str());
        let home = plot.and_then(|p| world.ship_plots.number(p)).map_or_else(|| h.home.clone(), |n| n.to_string());
        json!({ "home": home, "address": plot.map(plain_address), "person": person })
    });
    json!({ "rules": { "away_days": rules.away_days }, "held": rows.collect::<Vec<_>>() })
}

fn said(rules: &Rules) -> String {
    match rules.away_days {
        0 => "Every home is kept for good, however long its holder stays away.".into(),
        days => format!("Once the ship is full, a home whose holder has been away more than {days} days goes to somebody who asks."),
    }
}
