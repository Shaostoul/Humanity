//! Knocking at a home, the engine's half (docs/design/who-may-come-in.md, section 3): the gate or the house before the player, the E
//! press there, and the messages. And what the server is told of where my own house stands (section 4). What the two people read is gui/home_door.rs; the server's half is
//! src/relay/handlers/home_knocks.rs.

use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Vec2, Vec3};
use humanity_core::i18n::{t, tf};
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_core::person::Person;
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::indoors::Indoors;
use humanity_ship::starts::{HOUSE, IN_MY_HOME, KNOCK, LET_IN, SHOW_OUT};
use serde_json::{json, Value};

use crate::engine::household::now_s;
use crate::engine::state::EngineState;
use crate::gui::{GuiState, ToastKind};
use crate::net::household::Household;
use crate::net::sync::RemotePlayer;

/// How near its gate somebody stands to knock, metres.
const REACH_M: f32 = 3.0;
/// And how squarely they look at the home: the cosine of 60 degrees.
const FACING: f32 = 0.5;
/// The home before the player is looked for this often: there may be 16,600 to look through.
const LOOK_EVERY: Duration = Duration::from_millis(250);
/// Who is in my home is looked for this often.
const HOME_EVERY: Duration = Duration::from_secs(2);

/// The home whose gate somebody stands at (`at`, ship metres) and looks through (`looks`), or in whose garden they stand before the house
/// and look at it, when it is not open to them: its plot.
fn gate_before(ship: &ShipStructure, household: &Household, at: Vec3, looks: Vec3) -> Option<String> {
    let far = |p: &humanity_ship::ship_structure::Plot| ship.off_plot(p, (at.x, at.z));
    let near = ship.plots.iter().map(|p| (far(p), p)).filter(|(d, _)| *d < REACH_M * REACH_M);
    let (off, plot) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
    let shared = humanity_ship::ring_plots::shared_cell_plot(&plot.id).is_some();
    if shared || household.my_plot.as_ref() == Some(&plot.id) || household.walkable.contains(&plot.id) {
        return None;
    }
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    if off == 0.0 {
        let ahead = flat(at) + flat(looks).normalize_or_zero() * REACH_M;
        let off_house = |p: Vec2| humanity_ship::neighbours::off_house(ship, &plot.id, (p.x, p.y));
        return (off_house(flat(at))? > 0.0 && off_house(ahead)? == 0.0).then(|| plot.id.clone());
    }
    // From the street to the home's own edge, which is where its gate is.
    let walk = ship.plot_door_tube(plot, None).ok()?;
    let to_gate = humanity_core::round_the_ring::counted_near(at, walk.end_from, ship.floor.map(|f| f.round_m() as f32)) - walk.end_from;
    let inward = flat(walk.end_from - walk.end_to).normalize_or_zero();
    (flat(to_gate).length() < REACH_M && flat(looks).normalize_or_zero().dot(inward) > FACING).then(|| plot.id.clone())
}

/// Whether the use key does something else first: what the E chain (frame_keys.rs) tries before a door.
pub(crate) fn e_is_taken(state: &EngineState) -> bool {
    let gs = &state.gui_state;
    crate::engine::death_pack::e_is_taken(state) || !gs.world.death_pack.prompt.is_empty() || !gs.world.giving.prompt.is_empty() || !gs.world_dev.effects_row.prompt.is_empty() || gs.build.selected_machine.is_some()
}

/// Once a frame: the prompt at a gate, "Nobody answers", and what was said on the card.
pub(crate) fn frame(state: &mut EngineState) {
    if !state.gui_state.homes.household.welcomed {
        state.gui_state.homes.door.left();
        return;
    }
    let now = Instant::now();
    after(&mut state.gui_state, now);
    if state.gui_state.homes.door.home_looked.is_none_or(|at| now.duration_since(at) >= HOME_EVERY) {
        state.gui_state.homes.door.home_looked = Some(now);
        say_where_my_house_stands(&mut state.gui_state);
        let (blocked, guests): (Vec<_>, Vec<_>) = in_my_home(&state.game_world.world, &state.gui_state).into_iter().partition(|p| crate::engine::block::is_blocked_person(&state.gui_state, p));
        for p in blocked {
            let _ = crate::engine::household::show_out(&state.gui_state, &p.who, true);
        }
        state.gui_state.homes.door.visited.extend(guests.into_iter().map(|p| p.who));
    }
    // Whatever the use key does first, the crosshair says first (engine/frame_keys.rs).
    let gs = &state.gui_state;
    let taken = e_is_taken(state);
    if taken || !gs.homes.door.may_knock(now) || !crate::engine::home_plot::aboard(state) {
        let door = &mut state.gui_state.homes.door;
        (door.gate, door.prompt) = (None, String::new());
        return;
    }
    if gs.homes.door.looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return;
    }
    let gate = gs.build.ship_structure.as_ref().and_then(|ship| gate_before(ship, &gs.homes.household, state.camera.position, state.camera.forward()));
    let key = pretty_key_name(gs.prefs.keybinds.pair(GameAction::Interact).0);
    let (gate, prompt) = at_the_gate(gate, gs.world_people.line.visitor.is_some(), &key);
    let door = &mut state.gui_state.homes.door;
    (door.gate, door.prompt, door.looked) = (gate, prompt, Some(now));
}

/// What the crosshair says at a gate, and the gate there is to knock at: none for a visitor, whose knock the server would not pass on
/// (relay: visitors.rs).
fn at_the_gate(gate: Option<String>, visitor: bool, key: &str) -> (Option<String>, String) {
    match gate {
        Some(_) if visitor => (None, t("home_door.visitors_cannot").to_string()),
        Some(plot) => (Some(plot), tf("home_door.knock", &[("key", &key)])),
        None => (None, String::new()),
    }
}

/// The ship and my home on it.
pub(super) fn my_home(gs: &GuiState) -> Option<(&humanity_ship::ship_structure::ShipStructure, &humanity_ship::ship_structure::Plot)> {
    let (ship, mine) = gs.build.ship_structure.as_ref().zip(gs.homes.household.my_plot.as_ref())?;
    Some((ship, ship.plots.iter().find(|p| p.id == *mine)?))
}

/// The server hears where my house stands on my plot, when it has not yet or that changed: the garden round it is for everybody to walk
/// through, and no step into the house is taken from whoever was not let in (src/relay/handlers/home_houses.rs).
fn say_where_my_house_stands(gs: &mut GuiState) {
    let rev = gs.build.ship_rev;
    let Some(plot) = gs.homes.my_home_stands().map(str::to_string) else {
        gs.homes.door.house = None;
        return;
    };
    if gs.homes.door.house.as_ref().is_none_or(|(of, _)| *of != rev) {
        let home = gs.build.ship_structure.as_ref().and_then(|ship| ship.zones.iter().find(|z| z.id == humanity_ship::ship_structure::HOME_ZONE_ID));
        gs.homes.door.house = home.map(|z| (rev, Arc::new(Indoors::of(&z.body))));
    }
    let Some((_, house)) = gs.homes.door.house.clone() else { return };
    // Said again after a move too, for the server forgets it with the old plot (relay/storage/home_guests.rs).
    let tell = Some((plot, house));
    if gs.homes.door.house_told != tell {
        send(gs, json!({ "type": HOUSE, "boxes": tell.as_ref().map(|(_, house)| house.boxes()) }));
        gs.homes.door.house_told = tell;
    }
}

/// Whom I see in my home, in the house: the garden is for everybody to walk through. Whoever of them I blocked is shown out, and nobody is told that I blocked them, the server
/// neither: it hears that I show this one out, and only when they are there. The rest are counted, for me alone.
fn in_my_home(world: &hecs::World, gs: &GuiState) -> Vec<Person> {
    let (Some((ship, plot)), Some((_, house))) = (my_home(gs), gs.homes.door.house.as_ref()) else { return Vec::new() };
    let (o, middle) = (Vec3::from(plot.origin), Vec3::from(plot.origin) + Vec3::from(plot.size) * 0.5);
    let mut there = world.query::<&RemotePlayer>();
    let there = there.iter().filter(|p| {
        let at = humanity_core::round_the_ring::counted_near(p.target_position, middle, ship.round_m()) - o;
        house.holds(at.x, at.z)
    });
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

/// The E press at a gate (the E chain in frame_keys.rs). False when there is none, so the chain carries on.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    let gs = &mut state.gui_state;
    let Some(plot) = gs.homes.door.gate.take() else { return false };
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
