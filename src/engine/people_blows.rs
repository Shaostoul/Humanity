//! PEOPLE'S BLOWS ON EACH OTHER, INTO THE GAME (2026-12-23; docs/design/game-modes.md, section 7, rung M3). A server judges
//! them (`humanity_systems::people_blows`, src/relay/handlers/attacks.rs) and says in a `game_struck` whom each hit, what it
//! was worth and whether it takes anything. Here one on this person takes health and leaves its wound, if it does; one on
//! somebody else is seen on their body and heard. `engine::net_route` routes the messages here, and
//! engine/attack_events.rs sends this person's own.
//!
//! WHAT ALWAYS HOLDS
//!   - One that takes nothing shows this person nothing, whatever the server says of it: nobody is pestered by it.
//!   - Nor does one of somebody they have blocked do anything to them, or show on anybody.

use humanity_core::ecs::components::{Controllable, Health, Name, OtherPerson, Transform, EYE_HEIGHT_M};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::attacks::Who;
use humanity_systems::combat::damage::{DamageEvent, With};
use humanity_systems::harm::Harm;
use humanity_systems::hit_feel::{self, Hit, What};
use humanity_systems::people_blows::{Blow, Strike};
use serde_json::{json, Value};
use std::sync::Mutex;

use crate::engine::state::EngineState;
use crate::net::sync::RemotePlayer;

/// The most one blow can be worth, in whole people's health.
const MOST: f32 = 10.0;

/// A `game_struck`: taken while in the shared world. True when the message was one.
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value, in_shared_world: bool) -> bool {
    if v.get("type").and_then(|t| t.as_str()) != Some("game_struck") {
        return false;
    }
    if in_shared_world {
        match serde_json::from_value::<Vec<Blow>>(v["blows"].clone()) {
            Ok(blows) => take(&state.game_world.world, &state.data_store, state.net_sync.local_player().map(Who::from), &blows, |e| hidden(state, e)),
            Err(e) => log::warn!("People's blows: the server's word could not be read: {e}"),
        }
    }
    true
}

/// Is `e` somebody who is not drawn, because this person has blocked them?
pub(crate) fn hidden(state: &EngineState, e: hecs::Entity) -> bool {
    state.game_world.world.get::<&RemotePlayer>(e).is_ok_and(|r| crate::engine::block::hides_player(&state.gui_state, &r))
}

/// `blows` as they are for whoever has the number `me`.
pub(crate) fn take(world: &hecs::World, data: &DataStore, me: Option<Who>, blows: &[Blow], hidden: impl Fn(hecs::Entity) -> bool) {
    let find = |who: Who| world.query::<(hecs::Entity, &OtherPerson)>().iter().find(|(_, p)| p.0 == who).map(|(e, _)| e);
    let feet = |e: hecs::Entity| world.get::<&Transform>(e).ok().map(|t| t.position - glam::Vec3::Y * EYE_HEIGHT_M as f32);
    for b in blows.iter().filter(|b| (0.0..=MOST).contains(&b.share)) {
        let by = find(b.by);
        if by.is_some_and(&hidden) {
            continue;
        }
        if Some(b.on) == me {
            if !b.hurts || Harm::from_store(data) != Harm::Combat {
                continue;
            }
            let Some((body, whole)) = world.query::<(hecs::Entity, &Controllable, &Health)>().iter().next().map(|(e, _, h)| (e, h.max)) else { continue };
            let event = DamageEvent {
                damage_type: b.kind,
                amount: b.share * whole,
                source_name: by.and_then(|e| world.get::<&Name>(e).ok().map(|n| n.0.clone())),
                source_is_player: true,
                by: by.map(|e| e.to_bits().into()),
                // With what, nobody has said.
                with: b.cuts.then(|| With::Item(String::new())),
            };
            if let Some(Ok(mut all)) = data.get::<Mutex<Vec<(u64, DamageEvent)>>>("damage_events").map(|m| m.lock()) {
                all.push((body.to_bits().into(), event));
            }
        } else if let Some(struck) = find(b.on).filter(|e| !hidden(*e)) {
            let at = feet(struck).unwrap_or_default();
            hit_feel::push(data, Hit { from: by.and_then(feet), share: b.share.min(1.0), struck: Some(struck), by, ..Hit::new(What::Others, at) });
        }
    }
}

/// That this person struck another, for the server.
pub(crate) fn strike_message(s: &Strike) -> Value {
    json!({ "type": "game_strike_person", "whom": s.whom, "with": s.with })
}

#[cfg(test)]
#[path = "people_blows_tests.rs"]
mod tests;
