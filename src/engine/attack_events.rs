//! A server's word of the attack on its ship, into the game (alien invasions rung 5a, 2026-12-23;
//! docs/design/alien-invasions.md, section 10). The server runs one attack for everybody there
//! (src/relay/handlers/attacks.rs) and sends how it stands in the `game_welcome` and, as it goes on, in
//! `game_attack` messages; this puts it where a person's own attacks are kept, so the same doors, card, rings,
//! alarm and jobs show it (engine/attacks.rs, engine/attack_jobs.rs). What happened comes as news, and is told
//! here in the person's own language. `engine::net_route` routes the messages here, and leaving the shared
//! world forgets them (home_plot.rs `forget_shared_world`).

use humanity_core::hot_reload::data_store::DataStore;
use humanity_systems::attack_jobs::Target;
use humanity_systems::attack_news::News;
use humanity_systems::attack_told::{self, Told, Yours};
use humanity_systems::attacks;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

/// The part `name` of a message, if it has one and this version can read it.
fn part<T: DeserializeOwned>(v: &Value, name: &str) -> Option<T> {
    let v = v.get(name).filter(|v| !v.is_null())?;
    serde_json::from_value(v.clone()).map_err(|e| log::warn!("Attack: the server's {name} could not be read: {e}")).ok()
}

/// One word of the server's: how the attack stands, this person's own part, and what happened.
fn take(data: &DataStore, v: &Value) {
    let (told, yours, news) = (part::<Told>(v, "told"), part::<Yours>(v, "you"), part::<Vec<News>>(v, "news"));
    attacks::with(data, |a| {
        if let Some(told) = told {
            attack_told::take(a, told, data);
        }
        if let Some(yours) = yours {
            attack_told::take_yours(a, yours);
        }
        // Told in the attack system's next step, as your own world's is.
        a.news.extend(news.into_iter().flatten().map(|n| (None, n)));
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
