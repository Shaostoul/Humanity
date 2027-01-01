//! Knocking at a home, the engine's half (docs/design/who-may-come-in.md, section 3): the door before the player, the E
//! press there, and the messages. What the two people read is gui/home_door.rs; the server's half is
//! src/relay/handlers/home_knocks.rs.

use std::time::{Duration, Instant};

use glam::{Vec2, Vec3};
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_core::person::Person;
use humanity_ship::door_panels::PanelPlacement;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::starts::{IN_MY_HOME, KNOCK, LET_IN, SHOW_OUT};
use serde_json::{json, Value};

use crate::engine::household::now_s;
use crate::engine::state::EngineState;
use crate::gui::{GuiState, ToastKind};
use crate::net::household::Household;
use crate::net::sync::RemotePlayer;

/// How near its door somebody stands to knock, metres.
const REACH_M: f32 = 3.0;
/// And how squarely they look at it: the cosine of 60 degrees.
const FACING: f32 = 0.5;
/// The door before the player is looked for this often: there may be 16,600 to look through.
const LOOK_EVERY: Duration = Duration::from_millis(250);
/// Who is in my home is looked for this often.
const HOME_EVERY: Duration = Duration::from_secs(2);

/// The home at whose door somebody stands (`at`, ship metres) and looks (`looks`), when it is shut to them: its plot. `doors` are
/// those the game draws (`EngineState::door_panels`), each of which says itself whether it is somebody else's. The garden is for
/// everybody to walk through (2026-12-31), so nobody knocks at its edge.
fn door_before(ship: &ShipStructure, household: &Household, doors: &[(PanelPlacement, f32)], at: Vec3, looks: Vec3) -> Option<String> {
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let way = |p: &PanelPlacement| {
        let d = p.center - humanity_core::round_the_ring::counted_near(at, p.center, ship.floor.map(|f| f.round_m() as f32));
        (flat(d).length(), flat(d).normalize_or_zero(), d.y)
    };
    let shut = doors.iter().map(|(p, _)| p).filter(|p| p.others_only && !p.is_window).map(|p| (way(p), p));
    let near = shut.filter(|((far, to, up), _)| *far < REACH_M && up.abs() < REACH_M && flat(looks).normalize_or_zero().dot(*to) > FACING);
    let (_, door) = near.min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0))?;
    let far = |p: &humanity_ship::ship_structure::Plot| ship.off_plot(p, (door.center.x, door.center.z));
    let near = ship.plots.iter().map(|p| (far(p), p)).filter(|(d, _)| *d < REACH_M * REACH_M);
    let (_, plot) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let shared = humanity_ship::ring_plots::shared_cell_plot(&plot.id).is_some();
    (!shared && household.my_plot.as_ref() != Some(&plot.id) && !household.walkable.contains(&plot.id)).then(|| plot.id.clone())
}

/// Once a frame: the prompt at a door, "Nobody answers", and what was said on the card.
pub(crate) fn frame(state: &mut EngineState) {
    if !state.gui_state.homes.household.welcomed {
        state.gui_state.homes.door.left();
        return;
    }
    let now = Instant::now();
    after(&mut state.gui_state, now);
    if state.gui_state.homes.door.home_looked.is_none_or(|at| now.duration_since(at) >= HOME_EVERY) {
        state.gui_state.homes.door.home_looked = Some(now);
        let (blocked, guests): (Vec<_>, Vec<_>) = in_my_home(&state.game_world.world, &state.gui_state).into_iter().partition(|p| crate::engine::block::is_blocked_person(&state.gui_state, p));
        for p in blocked {
            let _ = crate::engine::household::show_out(&state.gui_state, &p.who, true);
        }
        state.gui_state.homes.door.visited.extend(guests.into_iter().map(|p| p.who));
    }
    // Whatever the use key does first, the crosshair says first (engine/frame_keys.rs).
    let gs = &state.gui_state;
    let taken = crate::engine::death_pack::e_is_taken(state) || !gs.world.death_pack.prompt.is_empty() || !gs.world.giving.prompt.is_empty() || !gs.world_dev.effects_row.prompt.is_empty() || gs.build.selected_machine.is_some();
    if taken || !gs.homes.door.may_knock(now) || !crate::engine::home_plot::aboard(state) {
        let door = &mut state.gui_state.homes.door;
        (door.before, door.prompt) = (None, String::new());
        return;
    }
    if gs.homes.door.looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return;
    }
    let (at, looks) = (state.camera.position, state.camera.forward());
    let before = gs.build.ship_structure.as_ref().and_then(|ship| door_before(ship, &gs.homes.household, &state.door_panels, at, looks));
    let key = pretty_key_name(gs.prefs.keybinds.pair(GameAction::Interact).0);
    let prompt = before.as_ref().map(|_| tf("home_door.knock", &[("key", &key)])).unwrap_or_default();
    let door = &mut state.gui_state.homes.door;
    (door.before, door.prompt, door.looked) = (before, prompt, Some(now));
}

/// The ship and my home on it.
pub(super) fn my_home(gs: &GuiState) -> Option<(&humanity_ship::ship_structure::ShipStructure, &humanity_ship::ship_structure::Plot)> {
    let (ship, mine) = gs.build.ship_structure.as_ref().zip(gs.homes.household.my_plot.as_ref())?;
    Some((ship, ship.plots.iter().find(|p| p.id == *mine)?))
}

/// Whom I see in my home. Whoever of them I blocked is shown out, and nobody is told that I blocked them, the server
/// neither: it hears that I show this one out, and only when they are there. The rest are counted, for me alone.
fn in_my_home(world: &hecs::World, gs: &GuiState) -> Vec<Person> {
    let Some((ship, plot)) = my_home(gs) else { return Vec::new() };
    let mut there = world.query::<&RemotePlayer>();
    let there = there.iter().filter(|p| ship.off_plot(plot, (p.target_position.x, p.target_position.z)) == 0.0);
    there.map(|p| p.person.clone()).filter(|p| !p.who.is_empty()).collect()
}

/// What time and the card's buttons ask for.
fn after(gs: &mut GuiState, now: Instant) {
    gs.homes.door.tidy(now);
    if gs.homes.door.nobody_answers(now) {
        gs.shell.pending_toasts.push((t("home_door.nobody").to_string(), ToastKind::Info));
    }
    // "Not now" is told to nobody.
    if let Some((who, true)) = gs.homes.door.said.take() {
        send(gs, json!({ "type": LET_IN, "by": who.who.who }));
        gs.shell.pending_toasts.push((tf("home_door.may_come_in", &[("name", &who.who.called())]), ToastKind::Info));
    }
}

fn send(gs: &GuiState, message: Value) {
    if let Some(ws) = gs.chat.ws_client.as_ref() {
        ws.send(&message.to_string());
    }
}

/// The E press at a door (the E chain in frame_keys.rs). False when there is none, so the chain carries on.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    let gs = &mut state.gui_state;
    let Some(plot) = gs.homes.door.before.take() else { return false };
    gs.homes.door.prompt.clear();
    send(gs, json!({ "type": KNOCK, "plot": plot }));
    gs.homes.door.knock(plot, Instant::now());
    gs.shell.pending_toasts.push((t("home_door.you_knocked").to_string(), ToastKind::Info));
    true
}

/// Somebody knocks at my door (`game_knock`). True when it is heard: not from somebody I blocked, not with knocks
/// switched off, and not under the protected setup, which lets nobody in. Whoever knocked cannot tell.
fn heard(gs: &mut GuiState, v: &Value, now: Instant) -> bool {
    let by: Person = serde_json::from_value(v["by"].clone()).unwrap_or_default();
    let silent = by.who.is_empty() || !gs.prefs.settings.hear_knocks || !gs.chat.protected.setup.permit_allowed() || crate::engine::block::is_blocked_person(gs, &by);
    !silent && gs.homes.door.heard(by, now)
}

/// The door I knocked at opens (`game_let_in`): that home is open to me until then (engine/household_world.rs `near_open`).
fn opened(gs: &mut GuiState, v: &Value, now_s: u64) -> bool {
    let (Some(plot), Some(for_s)) = (v.get("plot").and_then(|p| p.as_str()), v.get("for_s").and_then(|s| s.as_f64())) else { return false };
    if !gs.homes.door.opens(plot) {
        return false;
    }
    gs.homes.household.let_in_until.insert(plot.to_string(), now_s + for_s as u64);
    gs.shell.pending_toasts.push((t("home_door.come_in").to_string(), ToastKind::Success));
    true
}

/// `game_knock`, `game_let_in`, `game_in_my_home` and `game_show_out`. True when it was one of them.
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value) -> bool {
    let sound = match v["type"].as_str() {
        Some(KNOCK) => heard(&mut state.gui_state, v, Instant::now()).then_some(("sfx.notification", "audio/ui/notification.ogg")),
        Some(LET_IN) => opened(&mut state.gui_state, v, now_s()).then_some(("sfx.success", "audio/ui/success.ogg")),
        Some(IN_MY_HOME) => {
            crate::engine::household::heard_in_my_home(&mut state.gui_state, v);
            None
        }
        Some(SHOW_OUT) => {
            crate::engine::household::heard_shown_out(&mut state.gui_state, v);
            None
        }
        _ => return false,
    };
    state.pending_sfx.extend(sound);
    true
}

#[cfg(test)]
#[path = "home_door_tests.rs"]
mod tests;
