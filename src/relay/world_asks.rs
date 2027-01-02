//! ASK TO BE LET IN (2026-12-31, docs/design/flood-defense.md section 15): where the shared world is for verified people only (world_line.rs,
//! THE LOCK), whoever is not one says in a line where they found the server. Name and line stand in a list for the admins in Server Settings,
//! with "Mark verified" beside each. The operator, 2026-12-28: "People can bother me directly to get verified. I mostly just want to know where
//! they came from, like X, reddit, youtube, pumpfun, wherever it is they had an account." Until now that meant writing in a public channel,
//! because out of the box only friends may send the owner a message.
//!
//! `POST /api/world-line/ask-in {key, timestamp, sig, found}`, signed for [`PURPOSE`] and, on the next line, `found` itself. It answers as the
//! line does: `verified_only` with `asked: true` (`visitor` where they may visit meanwhile, visitors.rs), or `let_in` for somebody who is verified by now. Only an account with a name here may ask,
//! since the badge goes to a name. The limits are data (data/server/world_line.ron): so many on the list, so many a day from one address
//! (counted in memory only, as the copyright reports are), and so many days that an ask is kept.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use super::flood::key_id;
use super::relay::{RelayMessage, RelayState};
use super::{files_counts, signed_request, world_line, world_line_api};

/// What the request is signed for, followed by a line feed and the words themselves.
pub const PURPOSE: &str = "world_line_ask_in";
/// The most somebody can say, in characters.
pub const MOST_CHARS: usize = 200;
/// So many of them an admin is shown at once, those who wait longest first.
pub const SHOWN: usize = 50;

#[derive(Deserialize)]
pub struct AskIn {
    key: String,
    timestamp: u64,
    sig: String,
    found: String,
}

/// What they wrote, as one line.
fn one_line(words: &str) -> String {
    words.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `POST /api/world-line/ask-in`
pub async fn ask_in(State(state): State<Arc<RelayState>>, headers: HeaderMap, Json(ask): Json<AskIn>) -> Result<Json<Value>, (StatusCode, String)> {
    let no = |status: StatusCode, words: &str| Err((status, words.to_string()));
    signed_request::check(&state, &ask.key, ask.timestamp, &ask.sig, &format!("{PURPOSE}\n{}", ask.found), PURPOSE).await?;
    world_line_api::may_come_at_all(&state, &ask.key)?;
    if world_line::unverified(&state, &ask.key).is_none() {
        return Ok(Json(world_line::locked_out(&state, &ask.key).map_or(json!({ "let_in": true }), |why| why.json())));
    }
    let found = one_line(&ask.found);
    if found.is_empty() || found.chars().count() > MOST_CHARS {
        return no(StatusCode::BAD_REQUEST, "Say in a few words where you found this server.");
    }
    if state.db.current_name_for_key(&ask.key).ok().flatten().is_none() {
        return no(StatusCode::CONFLICT, "Choose a name in the chat of this server first: whoever runs it lets people in by their name.");
    }
    let rules = state.line().rules.clone();
    let now_ms = super::storage::now_millis() as i64;
    if state.asks_in.take_up_to(&files_counts::counted_address_of(&headers), now_ms, rules.asks_an_address_a_day, rules.asks_kept).is_err() {
        return no(StatusCode::TOO_MANY_REQUESTS, "As many people asked from your connection today as may in a day. Try again tomorrow, or write in the chat.");
    }
    let broken = |e: rusqlite::Error| (StatusCode::INTERNAL_SERVER_ERROR, format!("It could not be kept: {e}"));
    let first = state.db.who_asks_in(0).map_err(broken)?.0 == 0;
    if !state.db.ask_in(&ask.key, &found, now_ms / 1000, rules.asks_kept).map_err(broken)? {
        return no(StatusCode::SERVICE_UNAVAILABLE, "The list is full for now. Try again tomorrow, or write in the chat.");
    }
    if first {
        // Once, and not for each: the list says the rest.
        for to in state.db.owner_keys().unwrap_or_default() {
            let message = "Somebody asks to be let into the shared world. Who, and where they found this server, is in Server Settings, under Waiting line.".to_string();
            let _ = state.broadcast_tx.send(RelayMessage::Private { to, message });
        }
    }
    Ok(Json(world_line::unverified(&state, &ask.key).unwrap_or_else(|| json!({ "let_in": true }))))
}

/// `key`'s role was changed, or the world was opened to everybody: if they asked to be let in and may come in now, they are told so and are on
/// the list no more.
pub fn perhaps_let_in(state: &RelayState, key: &str) {
    if state.db.asks_in(key).unwrap_or(false) && world_line::unverified(state, key).is_none() && world_line::locked_out(state, key).is_none() {
        if let Err(e) = state.db.asks_in_no_more(key) {
            tracing::error!("The list of who asks to be let in: one could not be taken off it: {e}");
        }
        world_line::tell(state, key, json!({ "type": "game_line", "let_in": true }));
    }
}

/// For the admins: how many ask, and the names and words of those who wait longest. `who` is what the actions know them by; whoever has no
/// name here any more has none on it.
pub fn list(state: &RelayState) -> Value {
    let (of, first) = state.db.who_asks_in(SHOWN).unwrap_or_default();
    let name = |key: &str| state.db.current_name_for_key(key).ok().flatten().unwrap_or_default();
    json!({ "of": of, "first": first.iter().map(|a| json!({ "who": hex::encode(key_id(&a.key)), "name": name(&a.key), "found": a.found, "at": a.at })).collect::<Vec<_>>() })
}

#[cfg(test)]
#[path = "world_asks_tests.rs"]
mod tests;
