//! The registry's actions on the shared world's air (2026-12-22, docs/design/ship-life-support.md
//! 12.11 and 13.9): `air.list` (what has failed on each ring, and the holes), `air.fail` (one thing
//! fails on one ring now) and `air.mend` (it is mended), `air.hole` (a hole in a hall or strip) and
//! `air.patch`. All of them really change the air; a drill only pretends to (docs/design/drills.md).
//! Both apps draw them under "Every admin action", and an AI can list and run them.

use std::sync::Arc;

use serde_json::json;

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::ship_air_events::{announce, kinds};
use crate::relay::relay::RelayState;
use crate::relay::handlers::game_state::GameWorld;
use humanity_systems::harm::Harm;
use humanity_systems::sealing::{Cause, Hull, Maker, NoHole};
use humanity_systems::ship_air::world_ship_rings;

/// What a panel draws: each event, its ring as a person counts it from the bow, and each hole.
fn view(world: &GameWorld) -> serde_json::Value {
    let day = world.air_day();
    let rows: Vec<_> = world
        .air_events
        .iter()
        .map(|e| json!({ "kind": e.kind, "ring": e.ring + 1, "began_days_ago": day - e.began, "mended_days_ago": e.mended.map(|m| day - m) }))
        .collect();
    let holes: Vec<_> = world
        .air_holes
        .iter()
        .map(|h| json!({ "hole": h.id, "part": h.part, "m2": h.m2, "began_days_ago": day - h.began, "patched_days_ago": h.mended.map(|m| day - m) }))
        .collect();
    json!({ "failures": rows, "holes": holes })
}

/// `air.list`
pub async fn list(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let world = state.game_world.read().await;
    let mut now: Vec<String> = world.air_events.iter().filter(|e| e.mended.is_none()).map(|e| format!("{} on ring {}", e.kind, e.ring + 1)).collect();
    now.extend(world.air_holes.iter().filter(|h| h.mended.is_none()).map(|h| format!("hole {} in {}, {} m2", h.id, h.part, h.m2)));
    let said = if now.is_empty() { "Nothing has failed in the ship's air.".to_string() } else { format!("Failed now: {}.", now.join(", ")) };
    Ok(Ran::said(said).with_data(view(&world)))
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
    announce(&state, &world);
    let said = format!("{kind} on ring {ring}: {}.", if fails { "failed" } else { "mended" });
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&world)))
}

/// `air.hole`: a square hole `wide` metres across in one hall or strip of one ring, now.
pub async fn hole(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    // In Peaceful no hole lets any air out (humanity_systems::harm).
    if state.db.get_server_settings().unwrap_or_default().gameplay_rules.harm() == Harm::Peaceful {
        return Err(Refusal::bad("This server is Peaceful, and in Peaceful the ship never loses its air. Choose Combat in Gameplay rules first."));
    }
    let ship = Hull::of_ship(&humanity_core::storage::data_dir()).map_err(Refusal::failed)?;
    let count = |name: &str| inputs.number(name).unwrap_or_default();
    let part = format!("{}-{}-{}", inputs.text("kind").unwrap_or_default(), count("ring"), count("number"));
    let wide: f64 = inputs.text("wide").and_then(|w| w.parse().ok()).unwrap_or(0.0);
    let mut world = state.game_world.write().await;
    let id = world.air_hole(&ship, &part, wide * wide, (Cause::Accident, Maker::Nobody)).map_err(|why| {
        Refusal::bad(match why {
            NoHole::TooMany => "The ship has had too many holes these two years to keep count of another.".to_string(),
            NoHole::NoSize => "Say how wide the hole is.".to_string(),
            NoHole::NoSuchPart | NoHole::OurOwn => format!("The ship has no {part}. Rings and halls are counted from 1 at the bow."),
        })
    })?;
    announce(&state, &world);
    let said = format!("Hole {id} in {part}: {wide} m across.");
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&world)))
}

/// `air.patch`: a plate over one hole, now.
pub async fn patch(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let id = inputs.number("hole").and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
    let mut world = state.game_world.write().await;
    if !world.air_patch(id) {
        return Err(Refusal::bad(format!("There is no open hole {id}. \"What has failed\" lists them.")));
    }
    announce(&state, &world);
    let said = format!("Hole {id}: patched.");
    Ok(Ran::said(said.clone()).logged_as(said).with_data(view(&world)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::admin::{check_inputs, find};
    use crate::relay::relay::RelayMessage;
    use crate::relay::storage::Storage;

    /// What an owner can make fail is exactly the failures data/ship/air.ron describes. Seen red
    /// 2026-12-22 with "flock_lost" left out of data/admin/actions.json.
    #[test]
    fn the_failures_offered_are_the_ones_in_the_data() {
        let ids: Vec<String> = kinds().into_iter().map(|k| k.id).collect();
        assert!(!ids.is_empty());
        for action in ["air.fail", "air.mend"] {
            let def = find(action).expect("listed");
            let kind = def.inputs.iter().find(|i| i.name == "kind").expect("it asks what");
            assert_eq!(kind.choices, ids, "{action}");
        }
    }

    /// A failure the whole way: it begins at the shared clock's day and every game is told; the same one
    /// again, a kind nobody knows and a ring the ship has not are refused in words and tell nobody;
    /// mended, every game is told again. Seen red 2026-12-22 with nobody told: "left: []".
    #[tokio::test]
    async fn a_failure_begins_is_mended_and_reaches_every_game() {
        let state = Arc::new(RelayState::new(Storage::open_temp("air_fails")));
        state.game_world.write().await.game_time = 86_400.0 * 3.5;
        let mut rx = state.broadcast_tx.subscribe();
        let mut told = || {
            let mut out = Vec::new();
            while let Ok(m) = rx.try_recv() {
                if let RelayMessage::System { message } = m {
                    if let Some(v) = message.strip_prefix("__game__:").and_then(|p| serde_json::from_str::<serde_json::Value>(p).ok()) {
                        if v["type"] == "game_ship_air" {
                            out.push(v["ship_air"]["events"].clone());
                        }
                    }
                }
            }
            out
        };
        let ask = |kind: &str, ring: i64| Inputs(json!({ "kind": kind, "ring": ring }).as_object().unwrap().clone());
        let who = || Caller { key: "op".into(), role: "admin".into() };
        let ran = change(state.clone(), who(), ask("lamps_out", 1), true).await.expect("it fails");
        assert_eq!(ran.message, "lamps_out on ring 1: failed.");
        assert_eq!(told(), vec![json!([{ "kind": "lamps_out", "ring": 0, "began": 3.5, "mended": null }])]);
        for (kind, ring, why) in [("lamps_out", 1, "already failed"), ("gravity", 1, "What can fail here"), ("lamps_out", 3, "2 rings"), ("lamps_out", 0, "2 rings")] {
            let no = change(state.clone(), who(), ask(kind, ring), true).await.expect_err("refused");
            assert!(no.message.contains(why), "{kind} on {ring}: {}", no.message);
        }
        assert!(told().is_empty(), "a refused failure told the games something");
        assert!(list(state.clone(), who(), Inputs::default()).await.unwrap().message.contains("lamps_out on ring 1"));
        state.game_world.write().await.game_time = 86_400.0 * 4.5;
        change(state.clone(), who(), ask("lamps_out", 1), false).await.expect("it is mended");
        assert_eq!(told()[0][0]["mended"], 4.5);
        assert!(change(state.clone(), who(), ask("lamps_out", 1), false).await.is_err(), "it is mended already");
        assert!(check_inputs(find("air.fail").unwrap(), &json!({ "kind": "gravity", "ring": 1 })).is_err(), "only a kind on the list is taken");
    }

    /// A hole the whole way: made, told to every game, listed by its number, patched and told again; one in a hall
    /// the ship has not got is refused in words. Every kind of part offered is one the ship has. Seen red 2026-12-22
    /// with the hole made and nobody told: "the games heard nothing".
    #[tokio::test]
    async fn a_hole_is_made_listed_and_patched() {
        let state = Arc::new(RelayState::new(Storage::open_temp("air_hole")));
        // Only in Combat (handlers/gameplay_rules.rs has a Peaceful one).
        let mut settings = state.db.get_server_settings().unwrap_or_default();
        settings.gameplay_rules.levels.insert("harm".into(), "combat".into());
        state.db.set_server_settings(&settings, "op").expect("set");
        state.game_world.write().await.game_time = 86_400.0 * 3.5;
        let mut rx = state.broadcast_tx.subscribe();
        let mut told = || {
            let mut last = None;
            while let Ok(m) = rx.try_recv() {
                if let RelayMessage::System { message } = m {
                    last = message.strip_prefix("__game__:").and_then(|p| serde_json::from_str::<serde_json::Value>(p).ok()).filter(|v| v["type"] == "game_ship_air").or(last);
                }
            }
            last.map(|v| v["ship_air"]["holes"].clone())
        };
        let who = || Caller { key: "op".into(), role: "admin".into() };
        let ask = |v: serde_json::Value| Inputs(v.as_object().unwrap().clone());
        let def = find("air.hole").expect("listed");
        for kind in &def.inputs.iter().find(|i| i.name == "kind").expect("it asks where").choices {
            let ran = hole(state.clone(), who(), ask(json!({ "kind": kind, "ring": 1, "number": 3, "wide": "4" }))).await.expect("a hole");
            assert!(ran.message.ends_with(&format!("in {kind}-1-3: 4 m across.")), "{}", ran.message);
        }
        let holes = told().expect("the games heard nothing");
        assert_eq!((&holes[0]["part"], &holes[0]["m2"], &holes[0]["began"], &holes[0]["mended"]), (&json!("hall-1-3"), &json!(16.0), &json!(3.5), &json!(null)));
        let no = hole(state.clone(), who(), ask(json!({ "kind": "hall", "ring": 9, "number": 3, "wide": "1" }))).await.expect_err("refused");
        assert!(no.message.contains("no hall-9-3") && told().is_none(), "{}", no.message);
        let id = holes[0]["id"].as_i64().unwrap();
        assert!(list(state.clone(), who(), Inputs::default()).await.unwrap().message.contains(&format!("hole {id} in hall-1-3, 16 m2")));
        patch(state.clone(), who(), ask(json!({ "hole": id }))).await.expect("patched");
        assert_eq!(told().expect("the games heard nothing")[0]["mended"], json!(3.5));
        assert!(patch(state.clone(), who(), ask(json!({ "hole": id }))).await.is_err(), "patched twice");
    }
}
