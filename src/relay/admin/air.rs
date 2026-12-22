//! The registry's actions on the shared world's air (2026-12-22, docs/design/ship-life-support.md
//! 12.11): `air.list` (what has failed on each ring), `air.fail` (start a drill: one thing fails on one
//! ring now) and `air.mend` (end it). Both apps draw them under "Every admin action", and an AI can
//! list and run them.

use std::sync::Arc;

use serde_json::json;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::ship_air_events::{announce, kinds};
use crate::relay::relay::RelayState;
use humanity_systems::ship_air::{world_ship_rings, AirEvent};

/// What a panel draws: each event, its ring as a person counts it from the bow.
fn view(events: &[AirEvent], day: f64) -> serde_json::Value {
    let rows: Vec<_> = events
        .iter()
        .map(|e| json!({ "kind": e.kind, "ring": e.ring + 1, "began_days_ago": day - e.began, "mended_days_ago": e.mended.map(|m| day - m) }))
        .collect();
    json!({ "failures": rows })
}

/// `air.list`
pub async fn list(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let world = state.game_world.read().await;
    let now: Vec<String> = world.air_events.iter().filter(|e| e.mended.is_none()).map(|e| format!("{} on ring {}", e.kind, e.ring + 1)).collect();
    let said = if now.is_empty() { "Nothing has failed in the ship's air.".to_string() } else { format!("Failed now: {}.", now.join(", ")) };
    Ok(Ran::said(said).with_data(view(&world.air_events, world.air_day())))
}

/// `air.fail` (`fails`) and `air.mend`: one kind of failure, on one ring, begins or ends now.
pub async fn change(state: Arc<RelayState>, _caller: Caller, inputs: Inputs, fails: bool) -> Result<Ran, Refusal> {
    let kind = inputs.text("kind").unwrap_or_default();
    let known = kinds();
    if !known.iter().any(|k| k.id == kind) {
        let ids: Vec<&str> = known.iter().map(|k| k.id.as_str()).collect();
        return Err(Refusal::bad(format!("What can fail here: {}.", ids.join(", "))));
    }
    let (_, rings) = world_ship_rings(&humanity_core::storage::data_dir()).map_err(Refusal::failed)?;
    let Some(ring) = inputs.number("ring").filter(|r| (1..=rings as i64).contains(r)) else {
        return Err(Refusal::bad(format!("The ship has {rings} rings, counted from 1 at the bow.")));
    };
    let mut world = state.game_world.write().await;
    let at = (ring - 1) as usize;
    let changed = if fails { world.air_fail(&kind, at) } else { world.air_mend(&kind, at) };
    if !changed {
        return Err(Refusal::bad(if fails {
            format!("{kind} has already failed on ring {ring}, or too much has failed at once.")
        } else {
            format!("{kind} has not failed on ring {ring}.")
        }));
    }
    announce(&state, &world.air_events);
    let said = format!("{kind} on ring {ring}: {}.", if fails { "failed" } else { "mended" });
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&world.air_events, world.air_day())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::admin::{check_inputs, find};
    use crate::relay::relay::RelayMessage;
    use crate::relay::storage::Storage;

    /// The drills an owner can pick are exactly the failures data/ship/air.ron describes. Seen red
    /// 2026-12-22 with "flock_lost" left out of data/admin/actions.json.
    #[test]
    fn the_drills_offered_are_the_failures_in_the_data() {
        let ids: Vec<String> = kinds().into_iter().map(|k| k.id).collect();
        assert!(!ids.is_empty());
        for action in ["air.fail", "air.mend"] {
            let def = find(action).expect("listed");
            let kind = def.inputs.iter().find(|i| i.name == "kind").expect("it asks what");
            assert_eq!(kind.choices, ids, "{action}");
        }
    }

    /// A drill the whole way: it begins at the shared clock's day and every game is told; the same one
    /// again, a kind nobody knows and a ring the ship has not are refused in words and tell nobody;
    /// mended, every game is told again. Seen red 2026-12-22 with nobody told: "left: []".
    #[tokio::test]
    async fn a_drill_begins_ends_and_reaches_every_game() {
        let state = Arc::new(RelayState::new(Storage::open_temp("air_drill")));
        state.game_world.write().await.game_time = 86_400.0 * 3.5;
        let mut rx = state.broadcast_tx.subscribe();
        let mut told = || {
            let mut out = Vec::new();
            while let Ok(m) = rx.try_recv() {
                if let RelayMessage::System { message } = m {
                    if let Some(v) = message.strip_prefix("__game__:").and_then(|p| serde_json::from_str::<serde_json::Value>(p).ok()) {
                        if v["type"] == "game_ship_air" {
                            out.push(v["events"].clone());
                        }
                    }
                }
            }
            out
        };
        let ask = |kind: &str, ring: i64| Inputs(json!({ "kind": kind, "ring": ring }).as_object().unwrap().clone());
        let who = || Caller { key: "op".into(), role: "admin".into() };
        let ran = change(state.clone(), who(), ask("lamps_out", 1), true).await.expect("the drill begins");
        assert_eq!(ran.message, "lamps_out on ring 1: failed.");
        assert_eq!(told(), vec![json!([{ "kind": "lamps_out", "ring": 0, "began": 3.5, "mended": null }])]);
        for (kind, ring, why) in [("lamps_out", 1, "already failed"), ("gravity", 1, "What can fail here"), ("lamps_out", 3, "2 rings"), ("lamps_out", 0, "2 rings")] {
            let no = change(state.clone(), who(), ask(kind, ring), true).await.expect_err("refused");
            assert!(no.message.contains(why), "{kind} on {ring}: {}", no.message);
        }
        assert!(told().is_empty(), "a refused drill told the games something");
        assert!(list(state.clone(), who(), Inputs::default()).await.unwrap().message.contains("lamps_out on ring 1"));
        state.game_world.write().await.game_time = 86_400.0 * 4.5;
        change(state.clone(), who(), ask("lamps_out", 1), false).await.expect("the drill ends");
        assert_eq!(told()[0][0]["mended"], 4.5);
        assert!(change(state.clone(), who(), ask("lamps_out", 1), false).await.is_err(), "it is mended already");
        assert!(check_inputs(find("air.fail").unwrap(), &json!({ "kind": "gravity", "ring": 1 })).is_err(), "only a kind on the list is taken");
    }
}
