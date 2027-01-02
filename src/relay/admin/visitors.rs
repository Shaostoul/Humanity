//! What a moderator does about a visitor they meet in the shared world (2027-01-01, src/relay/visitors.rs): `members.visitor_mute`,
//! `members.visitor_send_out`, `members.visitor_keep_out`. All of them by the code this server gives the moderator for them, which
//! their game knows when it sees them, since a visitor may have no name here or hide it. None of them touches somebody who is verified: that takes an admin (`members.game_ban`). The log says what was
//! done, never to whom.

use std::sync::Arc;

use super::{members, Caller, Inputs, Ran, Refusal};
use crate::relay::relay::RelayState;
use crate::relay::visitors;

fn who(inputs: &Inputs) -> Result<String, Refusal> {
    inputs.text("who").ok_or_else(|| Refusal::bad("Whom? Press the button on their card in the world."))
}

/// `members.visitor_mute`
pub async fn mute(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let name = visitors::name_to_mute(&state, &caller.key, &who(&inputs)?).await.map_err(Refusal::bad)?;
    members::moderate_by_name(state, caller, name, "/mute").await
}

/// `members.visitor_send_out`
pub async fn send_out(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let minutes = visitors::send_out(&state, &caller.key, &who(&inputs)?).await.map_err(Refusal::bad)?;
    Ok(Ran::said(format!("They are out of the shared world, and may come back in {minutes} minutes.")).logged_as("Sent a visitor out of the shared world."))
}

/// `members.visitor_keep_out`
pub async fn keep_out(state: Arc<RelayState>, caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    visitors::keep_out(&state, &caller.key, &who(&inputs)?).await.map_err(Refusal::bad)?;
    Ok(Ran::said("They are out of the shared world and can't come back. An admin can undo it in Server Settings, under Muted and banned.").logged_as("Kept a visitor out of the shared world."))
}
