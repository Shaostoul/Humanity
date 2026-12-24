//! A server's word of the attack on its ship, into the game (alien invasions rung 5a, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). The server runs one attack for everybody there
//! (src/relay/handlers/attacks.rs) and sends how it stands in the `game_welcome` and, as it goes on, in
//! `game_attack` messages; this puts it where a person's own attacks are kept, so the same doors, card, rings,
//! alarm and jobs show it (engine/attacks.rs, engine/attack_jobs.rs). What happened comes as news, and is told
//! here in the person's own language. `engine::net_route` routes the messages here, and leaving the shared
//! world forgets them (home_plot.rs `forget_shared_world`).
//!
//! WHERE THE ATTACKERS ARE comes in bytes of its own (`on_pictures`, rung 5c), and engine/attackers.rs moves them.
//!
//! WHAT GOES BACK (rung 5d): work asked for (engine/attack_jobs.rs), and once a frame after the systems (`tell`)
//! whom this person struck, how they aim the gun they are at, and whether they have died. The server judges. A blow on
//! another person goes the same way, and what comes of it is engine/people_blows.rs.

use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::attack_guns::Hand;
use humanity_systems::attack_jobs::Target;
use humanity_systems::attack_news::News;
use humanity_systems::attack_seen::Seen;
use humanity_systems::attack_strikes::Strike;
use humanity_systems::attack_told::{self, Told, Yours};
use humanity_systems::attacks;
use humanity_systems::people_blows as people;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::engine::people_blows;
use crate::engine::state::EngineState;

/// How often the server is told how somebody aims, seconds.
const AIM_EVERY_S: f32 = 0.1;

/// The part `name` of a message, if it has one and this version can read it.
fn part<T: DeserializeOwned>(v: &Value, name: &str) -> Option<T> {
    let v = v.get(name).filter(|v| !v.is_null())?;
    serde_json::from_value(v.clone()).map_err(|e| log::warn!("Attack: the server's {name} could not be read: {e}")).ok()
}

/// One word of the server's: how the attack stands, this person's own part, and what happened.
fn take(data: &DataStore, v: &Value) {
    let (told, yours, news) = (part::<Told>(v, "told"), part::<Yours>(v, "you"), part::<Vec<News>>(v, "news"));
    let blows = part::<Vec<(usize, f32)>>(v, "blows");
    attacks::with(data, |a| {
        if let Some(told) = told {
            attack_told::take(a, told, data);
        }
        if let Some(yours) = yours {
            attack_told::take_yours(a, yours);
        }
        // Told and felt in the attack system's next step, as your own world's are.
        a.news.extend(news.into_iter().flatten().map(|n| (None, n)));
        a.blows.extend(blows.into_iter().flatten().filter(|(_, share)| (0.0..=1.0).contains(share)));
    });
}

/// A welcome: how things stand there, in place of whatever this game had. A server that sends none has none.
pub(crate) fn on_welcome(data: &DataStore, v: &Value) {
    attacks::with(data, |a| {
        *a = attacks::Attacks::default();
        attack_told::take(a, Told::default(), data);
    });
    take(data, &v["attack"]);
}

/// A `game_attack`: taken while in the shared world. True when the message was one.
pub(crate) fn on_game_message(data: &DataStore, v: &Value, in_shared_world: bool) -> bool {
    if v.get("type").and_then(|t| t.as_str()) != Some("game_attack") {
        return false;
    }
    if in_shared_world {
        take(data, v);
    }
    true
}

/// Where the attackers are, as it came, while in the shared world.
pub(crate) fn on_pictures(state: &mut EngineState, pictures: &[Vec<u8>]) {
    if !state.game_joined || state.gui_state.world_people.copresence_solo {
        return;
    }
    let now_s = state.net_sync.clock_s();
    for seen in pictures.iter().filter_map(|b| Seen::read(b)) {
        crate::engine::attackers::take(&mut state.game_world.world, &state.data_store, &seen, now_s);
    }
}

/// What this person has told the server of themselves.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Said {
    down: bool,
    /// The gun they are at, and seconds until the next word of how they aim it.
    gun: Option<String>,
    aim_in_s: f32,
}

/// How somebody wants the gun they are at; None: they have let go of it.
fn aim_message(at: Option<(&str, Hand)>) -> Value {
    match at {
        Some((gun, h)) => json!({ "type": "game_attack_aim", "gun": gun, "yaw": h.yaw, "pitch": h.pitch, "fire": h.fire }),
        None => json!({ "type": "game_attack_aim" }),
    }
}

fn strike_message(s: &Strike) -> Value {
    json!({ "type": "game_attack_strike", "body": s.body, "with": s.with, "at_ms": s.at_ms })
}

/// After the systems, once a frame: whatever the server there has to know of this person. Nothing in a world of
/// their own.
pub(crate) fn tell(state: &mut EngineState) {
    let Some((strikes, at_people)) = attacks::with(&state.data_store, |a| {
        let struck = (std::mem::take(&mut a.strikes), std::mem::take(&mut a.at_people));
        a.on_ours.clear();
        a.told.then_some(struck)
    })
    .flatten() else {
        state.attack_said = Said::default();
        return;
    };
    let mut words = Vec::new();
    let clock_s = state.net_sync.clock_s();
    words.extend(strikes.into_iter().filter_map(|(body, with)| {
        let at_ms = crate::engine::attackers::drawn_at_ms(&state.game_world.world, body, clock_s)?;
        Some(strike_message(&Strike { body: body as u16, with, at_ms }))
    }));
    words.extend(at_people.into_iter().map(|(whom, with)| people_blows::strike_message(&people::Strike { whom, with })));
    let down = state.gui_state.world.player_death_cause.is_some();
    let hands = if down && !state.attack_said.down { crate::engine::lending::hands_word(state) } else { Value::Null };
    let said = &mut state.attack_said;
    // Nobody there goes for the dead, and no blow of anybody's lands on them.
    if down != said.down {
        // And what they had in their hands can be borrowed meanwhile, on a server where people can be hurt (engine/lending.rs).
        words.push(json!({ "type": "game_attack_down", "down": down, "hands": hands }));
        said.down = down;
    }
    said.aim_in_s -= state.clock.dt;
    let at = state.at_gun.as_ref().and_then(|g| Some((g.id.as_str(), g.hand?)));
    let now_at = at.map(|(id, _)| id.to_string());
    if now_at != said.gun || (at.is_some() && said.aim_in_s <= 0.0) || at.is_some_and(|(_, h)| h.fire) {
        words.push(aim_message(at));
        (said.gun, said.aim_in_s) = (now_at, AIM_EVERY_S);
    }
    if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
        for w in words {
            ws.send(&w.to_string());
        }
    }
}

/// Out of the shared world: its attack is no longer this game's to show.
pub(crate) fn forget(data: &DataStore) {
    attacks::with(data, attack_told::forget);
}

/// What this game asks of the server: to be at work at `at`, or to have stopped.
pub(crate) fn work_message(at: Option<&Target>) -> Value {
    json!({ "type": "game_attack_work", "at": at })
}

#[cfg(test)]
#[path = "attack_events_tests.rs"]
mod tests;
