//! The registry's flood defense actions (2026-11-27, docs/design/flood-defense.md, section 7):
//! `flood.status` (the settings and what the server sees now), `flood.attack` (the switch),
//! `flood.limits` (the shared numbers) and `flood.allowance` (one tier's allowance). Both apps'
//! Flood defense panels run these, and an AI can list and run them. A number left out of a save
//! keeps the value in force; every save goes through `FloodSettings::in_range`.

use std::sync::Arc;
use std::time::Instant;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::flood::{Allowance, AttackSwitch, FloodSettings, Tier};
use crate::relay::relay::RelayState;

fn status(state: &RelayState) -> serde_json::Value {
    let mut data = state.flood.status(state.max_connections, Instant::now());
    // The new-accounts-an-hour table (handlers/sign_ups.rs, BUG-434): how many addresses it holds
    // of how many, and how many it dropped to make room since the start (each a sign that someone
    // is making accounts from many addresses).
    let table = state.new_identity_per_ip.lock().unwrap_or_else(|e| e.into_inner());
    data["new_accounts"] = serde_json::json!({
        "tracked": table.tracked(),
        "cap": crate::relay::handlers::sign_ups::NEW_ID_TABLE_CAP,
        "evicted": table.evicted(),
    });
    data
}

/// A whole number input as a u32 (the registry checked its range already), or None when left out.
fn num(inputs: &Inputs, name: &str) -> Option<u32> {
    inputs.number(name).map(|n| n.clamp(0, i64::from(u32::MAX)) as u32)
}

fn save(state: &RelayState, s: &FloodSettings, said: String) -> Result<Ran, Refusal> {
    state.flood.save(&state.db, s).map_err(Refusal::failed)?;
    Ok(Ran::said(said.clone()).logged_as(said).with_data(status(state)))
}

/// `flood.status`
pub async fn show(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let data = status(&state);
    let on = data["attack"]["on"].as_bool().unwrap_or(false);
    Ok(Ran::said(if on { "The server is defending itself: newcomers are asked for the puzzle." } else { "No attack seen: only an address past its allowance is asked for the puzzle." }).with_data(data))
}

/// `flood.attack`: auto, on or off.
pub async fn attack(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let Some(switch) = inputs.text("switch").as_deref().and_then(AttackSwitch::from_key) else {
        return Err(Refusal::bad("The switch is auto, on or off."));
    };
    let mut s = state.flood.settings();
    s.attack = switch;
    let said = match switch {
        AttackSwitch::Auto => "The attack state now turns on and off by itself.",
        AttackSwitch::On => "The attack state is held on: newcomers are asked for the puzzle.",
        AttackSwitch::Off => "The attack state is held off.",
    };
    save(&state, &s, said.to_string())
}

/// `flood.limits`: the numbers every tier shares.
pub async fn limits(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let mut s = state.flood.settings();
    if let Some(n) = num(&inputs, "reserved_percent") { s.reserved_percent = n; }
    if let Some(n) = num(&inputs, "opening_per_address") { s.opening_per_address = n; }
    if let Some(n) = num(&inputs, "sign_ins_per_minute_per_address") { s.sign_ins_per_minute_per_address = n; }
    if let Some(n) = num(&inputs, "known_after_days") { s.known_after_days = n; }
    if let Some(n) = num(&inputs, "attack_sign_ins_per_minute") { s.attack_sign_ins_per_minute = n; }
    if let Some(n) = num(&inputs, "puzzle_bits") { s.puzzle_bits = n.min(255) as u8; }
    if let Some(n) = num(&inputs, "puzzle_max_bits") { s.puzzle_max_bits = n.min(255) as u8; }
    if let Some(n) = num(&inputs, "new_accounts_per_hour") { s.new_accounts_per_hour = n; }
    if let Some(n) = num(&inputs, "new_accounts_most_per_hour") { s.new_accounts_most_per_hour = n; }
    let s = s.in_range();
    let said = format!(
        "Flood defense: {}% kept for known members, {} sockets opening per address, {} sign-ins a minute per address, known after {} days, attack at {} newcomer sign-ins a minute, puzzle {} to {} bits, {} new accounts an hour per address and {} with the puzzle.",
        s.reserved_percent, s.opening_per_address, s.sign_ins_per_minute_per_address, s.known_after_days, s.attack_sign_ins_per_minute, s.puzzle_bits, s.puzzle_max_bits, s.new_accounts_per_hour, s.new_accounts_most_per_hour
    );
    save(&state, &s, said)
}

/// `flood.allowance`: one tier's sign-ins a minute and messages a minute.
pub async fn allowance(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    // The owner's allowance is no limit, always: no admin can throttle the owner (review of
    // 2026-11-28, finding 5).
    let Some(tier) = inputs.text("tier").as_deref().and_then(Tier::from_key).filter(|t| Tier::SETTABLE.contains(t)) else {
        return Err(Refusal::bad("The tier is new, member, verified, mod or admin (the owner's allowance is always no limit)."));
    };
    let mut s = state.flood.settings();
    let now = s.allowances.of(tier);
    let a = Allowance {
        sign_ins_per_minute: num(&inputs, "sign_ins_per_minute").unwrap_or(now.sign_ins_per_minute),
        messages_per_minute: num(&inputs, "messages_per_minute").unwrap_or(now.messages_per_minute),
    };
    let _ = s.allowances.set(tier, a);
    let s = s.in_range();
    let a = s.allowances.of(tier);
    let words = |n: u32| if n == 0 { "no limit".to_string() } else { n.to_string() };
    let said = format!("Tier {}: {} sign-ins a minute, {} messages a minute.", tier.key(), words(a.sign_ins_per_minute), words(a.messages_per_minute));
    save(&state, &s, said)
}

#[cfg(test)]
mod tests {
    /// The admin view shows the new-accounts table (BUG-434): its size, its limit and the addresses
    /// it dropped to make room, so a full table is seen rather than guessed at.
    ///
    /// Seen red 2026-11-29 with the table left out of `status`: "the new-accounts table in the admin
    /// view / left: Null".
    #[test]
    fn the_status_shows_the_new_accounts_table() {
        let state = crate::relay::relay::RelayState::new(crate::relay::storage::Storage::open_temp("flood_status_new_accounts"));
        crate::relay::handlers::sign_ups::new_account(&state, "203.0.113.7", "a_new_key", false);
        let shown = super::status(&state)["new_accounts"].clone();
        assert_eq!(shown, serde_json::json!({ "tracked": 1, "cap": 50_000, "evicted": 0 }), "the new-accounts table in the admin view");
    }
}
