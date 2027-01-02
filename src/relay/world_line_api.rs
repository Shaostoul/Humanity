//! Standing in line for the shared world over plain requests (2026-12-23, world_line.rs), so nobody needs a
//! connection to wait: a server with 500 connections can have thousands in line. Both apps use it, whether or not
//! they are signed in to the chat meanwhile.
//!
//! - `POST /api/world-line {key, timestamp, sig, getting_app?}`, signed for the purpose [`PURPOSE`] (signed_request.rs): take a
//!   place, or hear about the one this key has (after a restart of the app, from another device). The answer has a
//!   `ticket`. `getting_app`: the website asks, for somebody whose app does not run yet: they hold no seat while it downloads.
//! - `GET /api/world-line?ticket=`: where that ticket stands now; asking keeps the place. 404: there is no such
//!   place any more.
//! - `DELETE /api/world-line?ticket=`: leave the line.
//! - `POST /api/world-line/ask-in`: ask to be let in where the world is for verified people only (world_asks.rs).
//!
//! A ticket is 16 random bytes and says where somebody stands, nothing else: going in is a `game_join` on a socket
//! that has proven the key.

use std::sync::Arc;
use std::time::Instant;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;
use serde_json::Value;

use super::flood::{KeyId, Tier};
use super::relay::RelayState;
use super::{files_counts, signed_request, world_line};

/// What the first request is signed for.
pub const PURPOSE: &str = "world_line";

#[derive(Deserialize)]
pub struct Stand {
    key: String,
    timestamp: u64,
    sig: String,
    #[serde(default)]
    pub(crate) getting_app: bool,
}

#[derive(Deserialize)]
pub struct Asked {
    ticket: String,
}

impl Asked {
    fn id(&self) -> Option<KeyId> {
        hex::decode(&self.ticket).ok()?.try_into().ok()
    }
}

type Refused = (StatusCode, String);

fn no_such_place() -> Refused {
    (StatusCode::NOT_FOUND, "This place in line is gone. Ask for a new one.".to_string())
}

/// Whoever may not go in at all does not wait for it, and does not ask. A database that does not answer refuses, as at the join.
pub fn may_come_at_all(state: &RelayState, key: &str) -> Result<(), Refused> {
    let banned = state.db.is_banned(key).unwrap_or(true) || state.db.is_game_banned(key).map_or(true, |b| b.is_some());
    if banned || state.db.erased_account_remembered(key) {
        return Err((StatusCode::FORBIDDEN, "This account may not go into the shared world here.".to_string()));
    }
    Ok(())
}

/// `POST /api/world-line`: a place in line for this key.
pub async fn stand(State(state): State<Arc<RelayState>>, headers: HeaderMap, Json(ask): Json<Stand>) -> Result<Json<Value>, Refused> {
    signed_request::check(&state, &ask.key, ask.timestamp, &ask.sig, PURPOSE, PURPOSE).await?;
    may_come_at_all(&state, &ask.key)?;
    // Nobody waits in line for a world that is not open to them (`world_line::Who`).
    if let Some(why) = world_line::locked_out(&state, &ask.key) {
        state.line().leave(&ask.key);
        return Ok(Json(why.json()));
    }
    let tier = Tier::of_key(&state.db, &ask.key, state.flood.settings().known_after_days);
    let answer = state.line().ask_from(&ask.key, &files_counts::address_of(&headers), tier, ask.getting_app, Instant::now());
    match answer {
        world_line::Answer::Full => Err((StatusCode::SERVICE_UNAVAILABLE, world_line::LINE_FULL.to_string())),
        answer => Ok(Json(answer.json())),
    }
}

/// `GET /api/world-line?ticket=`: where that ticket stands.
pub async fn ask_again(State(state): State<Arc<RelayState>>, Query(asked): Query<Asked>) -> Result<Json<Value>, Refused> {
    let ticket = asked.id().ok_or_else(no_such_place)?;
    let mut answer = state.line().ask_again(&ticket, Instant::now()).ok_or_else(no_such_place)?;
    // The world was locked while they waited.
    if let world_line::Answer::VerifiedOnly { owner, .. } = &mut answer {
        *owner = world_line::owner_name(&state);
    }
    Ok(Json(answer.json()))
}

/// `DELETE /api/world-line?ticket=`: leave the line.
pub async fn leave(State(state): State<Arc<RelayState>>, Query(asked): Query<Asked>) -> StatusCode {
    if let Some(ticket) = asked.id() {
        state.line().leave_ticket(&ticket);
    }
    StatusCode::NO_CONTENT
}
