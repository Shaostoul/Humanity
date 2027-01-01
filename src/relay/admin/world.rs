//! The registry's action on the shared world's clock: `world.day` sets its day (handlers/world_date.rs says what moves with it).

use std::sync::Arc;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::world_date;
use crate::relay::relay::RelayState;

/// `world.day`
pub async fn day(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let day = inputs.number("day").and_then(|d| u32::try_from(d).ok()).filter(|d| *d > 0).ok_or_else(|| Refusal::bad("Say which day it is from now on, from 1."))?;
    let was = world_date::set(&state, day).await.map_err(Refusal::failed)?;
    let words = if was == day { format!("It is day {day} in the shared world already.") } else { format!("It was day {was} in the shared world, and is day {day} now.") };
    Ok(Ran::said(&words).logged_as(&words))
}
