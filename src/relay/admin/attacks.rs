//! The registry's actions on attacks in the shared world (2026-12-23, docs/design/alien-invasions.md
//! section 10, rung 5): `attack.status` (how things stand), `attack.drill` (hold a drill now, a fire drill or one of an attack,
//! for everybody there: docs/design/drills.md), `attack.start` (a real one, now) and `attack.stop` (end what is under way). Both apps draw
//! them under "Every admin action", and an AI can list and run them.

use std::sync::Arc;

use humanity_systems::attacks::{Ask, Attacks, Practice};
use serde_json::json;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::attacks::ShipAttacks;
use crate::relay::relay::RelayState;

/// How things stand, in words.
fn said(a: &Attacks) -> String {
    let now = a.now.as_ref().map(|n| format!("{} under way at {}: {:?}, {} seconds left of that.", match n.practice() { Some(Practice::Fire) => "A fire drill is", Some(Practice::Attack) => "A drill is", None => "An attack is" }, n.way, n.stage, n.left_s.max(0.0).round()));
    let broken = a.broken.iter().map(|b| format!("The door {} is broken; the crew will have mended it in {} minutes.", b.way, (b.mended_in_s / 60.0).ceil()));
    let hurt = (!a.hurt.is_empty()).then(|| format!("{} of the crew are hurt.", a.hurt.len()));
    now.or_else(|| Some("Nothing is attacking the ship.".to_string())).into_iter().chain(broken).chain(hurt).collect::<Vec<_>>().join(" ")
}

/// Do `f` with the attacks of this server's ship.
async fn with<R>(state: &RelayState, f: impl FnOnce(&mut ShipAttacks) -> Result<R, Refusal>) -> Result<R, Refusal> {
    match state.attacks.lock().await.as_mut() {
        Some(ship) => f(ship),
        None => Err(Refusal::bad("This server runs no shared world.")),
    }
}

/// `attack.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    with(&state, |ship| Ok(ship.with(|a| Ran::said(said(a)).with_data(json!({ "now": a.now, "broken": a.broken, "hurt": a.hurt }))))).await
}

/// Call one now for everybody in the shared world, if it can come.
async fn begin(state: &RelayState, practice: Option<Practice>, said: &'static str) -> Result<Ran, Refusal> {
    let rules = state.db.get_server_settings().unwrap_or_default().gameplay_rules;
    with(state, |ship| {
        ship.play_by(&rules);
        ship.may_begin(practice).map_err(Refusal::bad)?;
        ship.with(|a| a.ask = Some(practice.map_or(Ask::Start, |kind| Ask::Drill(Some(kind)))));
        Ok(Ran::said(said).logged_as(said))
    })
    .await
}

/// `attack.drill`
pub async fn drill(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let kind = inputs.text("kind").as_deref().and_then(Practice::from_id).ok_or_else(|| Refusal::bad("Which drill: fire or attack?"))?;
    begin(&state, Some(kind), if kind == Practice::Fire { "A fire drill was called for everybody in the shared world." } else { "A drill of an attack was called for everybody in the shared world." }).await
}

/// `attack.start`
pub async fn start(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    begin(&state, None, "An attack on the ship was started. Its warning sounds now.").await
}

/// `attack.stop`
pub async fn stop(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    with(&state, |ship| {
        if !ship.with(|a| a.now.is_some()) {
            return Err(Refusal::bad("Nothing is under way."));
        }
        ship.with(|a| a.ask = Some(Ask::Stop));
        let said = "What was under way in the shared world was ended.";
        Ok(Ran::said(said).logged_as(said))
    })
    .await
}
