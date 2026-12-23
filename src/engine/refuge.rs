//! THE REFUGE AT THE FOOT OF THE HOME'S LIFT, WHERE THE GAME MEETS IT (2026-12-22; docs/design/ship-life-support.md
//! 13.9): who is in it, how far its door stands open, what E does at that door, and what its gauge, its canisters and
//! its bottle show. Its air is `humanity_systems::sealing::refuge`'s.
//!
//! E at the door is its valve's too: while the air on one side pushes on the door it turns the valve, and once the two
//! sides are even it moves the door.

use glam::Vec3;
use humanity_core::ecs::components::Transform;
use humanity_core::i18n::{t, tf};
use humanity_ship::ship_space::{in_box, Refuge};
use humanity_systems::sealing::refuge::{self, Hand};

use crate::engine::frame_sim::BodyPlace;
use crate::engine::state::EngineState;

/// How near the player has to be for its gauge and its stores to be read, metres.
const NEAR_M: f32 = 8.0;

/// Tell the ship's air where the refuge is and who is in it: this player, and everyone else their game shows there.
pub(crate) fn who_is_in(world: &hecs::World, data: &humanity_core::hot_reload::data_store::DataStore, place: &BodyPlace<'_>) {
    let room = place.air.as_ref().and_then(|a| a.refuge);
    let eye = place.view.aboard.then_some(place.view.camera_pos);
    let people = room.map_or(0, |r| {
        let others = world.query::<(&Transform, &crate::net::sync::RemotePlayer)>().iter().filter(|(t, _)| in_box(&r.room, t.position)).count();
        others as u32 + u32::from(eye.is_some_and(|e| in_box(&r.room, e)))
    });
    refuge::here(data, room, people, eye.map(|e| e.as_dvec3()));
}

/// Is that door the refuge's?
fn is_its_door(r: &Refuge, center: Vec3) -> bool {
    (center - r.door).length_squared() < 0.01
}

/// Its door as it stands this frame, told to the air (`doors::tick`).
pub(crate) fn door_stands(state: &EngineState) {
    let Some(r) = state.ship_air.refuge else { return };
    if let Some((_, open)) = state.door_panels.iter().find(|(p, _)| is_its_door(&r, p.center)) {
        // A leaf as good as shut is shut: it eases the last of the way.
        refuge::door_stands(&state.data_store, if *open <= 0.02 { 0.0 } else { f64::from(*open) });
    }
}

/// What E does at door `i`. None when it is another door, or the refuge has no air of its own (no ship under it).
fn hand_at(state: &EngineState, i: usize) -> Option<(Hand, Refuge)> {
    let r = state.ship_air.refuge?;
    if !is_its_door(&r, state.door_panels.get(i)?.0.center) {
        return None;
    }
    let open = state.door_manual_open.get(i).copied().unwrap_or(false);
    Some((refuge::hand(&state.data_store, in_box(&r.room, state.camera.position), open)?, r))
}

/// What the air pushes on a door of `m2` with, at `kpa` more on one side than on the other: its weight here.
fn push(kpa: f64, m2: f64) -> String {
    let kg = kpa.abs() * 1000.0 * m2 / 9.80665;
    if kg >= 1000.0 {
        format!("{:.1} t", kg / 1000.0)
    } else {
        format!("{kg:.0} kg")
    }
}

/// The crosshair's words at door `i`; None where a door's own do.
pub(crate) fn prompt(state: &EngineState, i: usize) -> Option<String> {
    let (hand, r) = hand_at(state, i)?;
    let push = push(refuge::reading(&state.data_store)?.more_inside_kpa(), r.door_m2);
    match hand {
        Hand::OpenDoor | Hand::ShutDoor => None,
        Hand::OpenValve => Some(tf("refuge.open_valve", &[("push", &push)])),
        Hand::ShutValve => Some(tf("refuge.shut_valve", &[("push", &push)])),
        Hand::LetAirOut => Some(t("refuge.let_air_out").to_string()),
    }
}

/// E at door `i`: true when it turned the valve, so the door stays as it is.
pub(crate) fn press(state: &EngineState, i: usize) -> bool {
    let hand = hand_at(state, i).map(|h| h.0);
    match hand {
        Some(Hand::OpenValve | Hand::LetAirOut) => refuge::turn_valve(&state.data_store, true),
        // The valve goes shut before the door opens, or the next to shut the door would sit in a room with a leak.
        Some(Hand::ShutValve | Hand::OpenDoor) => refuge::turn_valve(&state.data_store, false),
        Some(Hand::ShutDoor) | None => {}
    }
    matches!(hand, Some(Hand::OpenValve | Hand::LetAirOut | Hand::ShutValve))
}

/// The figures on its gauge, its canisters and its bottle, while the player is near enough to read them.
pub(crate) fn cards(state: &mut EngineState) {
    let Some(r) = state.ship_air.refuge.filter(|r| (r.door - state.camera.position).length() < NEAR_M) else { return };
    let Some(now) = refuge::reading(&state.data_store) else { return };
    let Some(home) = state.gui_state.homes.home_machines.as_ref() else { return };
    let (o2_day, co2_day) = state
        .data_store
        .get::<humanity_systems::ship_air::ShipAirModel>(humanity_systems::ship_air::MODEL_KEY)
        .map_or((1.0, 1.0), |m| m.breath_kg_day());
    let near = (r.room.0 - Vec3::splat(0.6), r.room.1 + Vec3::splat(0.6));
    for label in state.gui_state.build.machine_labels.iter_mut().filter(|l| in_box(&near, l.pos)) {
        let Some(kind) = home.instances.iter().find(|i| i.id == label.machine_id).map(|i| i.machine.as_str()) else { continue };
        let Some((value, good)) = figure(kind, &now, (o2_day, co2_day), refuge::numbers(&state.data_store).door_opens_under_kpa) else { continue };
        if let Some(row) = label.stats.iter_mut().find(|s| s.kind == "air") {
            (row.value, row.status) = (value, if good { "ok" } else { "low" }.to_string());
        }
    }
}

/// What a card of `kind` says, and whether that is good news.
fn figure(kind: &str, now: &refuge::Reading, (o2_day, co2_day): (f64, f64), even_kpa: f64) -> Option<(String, bool)> {
    let stock = |key: &'static str, kg: f64, a_day: f64| (tf(key, &[("kg", &format!("{kg:.1}")), ("days", &format!("{:.0}", kg / a_day))]), kg / a_day >= 1.0);
    Some(match kind {
        "pressure_valve" => {
            let more = now.more_inside_kpa();
            let key = if more.abs() <= even_kpa {
                "refuge.gauge_even"
            } else if more > 0.0 {
                "refuge.gauge_inside"
            } else {
                "refuge.gauge_outside"
            };
            let gauge = tf(key, &[("kpa", &format!("{:.1}", more.abs()))]);
            (if now.valve_open { tf("refuge.gauge_valve_open", &[("gauge", &gauge)]) } else { gauge }, more.abs() <= even_kpa)
        }
        "co2_canisters" => stock("refuge.canisters", now.canisters_kg, co2_day),
        "oxygen_bottle" => stock("refuge.bottle", now.bottle_kg, o2_day),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "refuge_tests.rs"]
mod tests;
