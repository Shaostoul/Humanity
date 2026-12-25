//! THE REAL ROOMS OF A HOME THAT OTHERS MAY COME INTO (docs/design/who-may-come-in.md, rung 3): the copy its person's app
//! made of it, kept here so that whoever may come in can be shown it while that person is away.
//!
//! - `POST /api/ship/home-copy`: the copy of my home. While its door is open to everybody (storage/home_guests.rs), packed
//!   ([`pack`]); while it is not, sealed to those who may come in (`humanity_protocol::home_seal`), which this server cannot read. The
//!   one is not taken for the other, and either goes when its person chooses anew who may come in, or the home is let go.
//! - `DELETE` there: my app says that nobody is left whom the copy is for, and it goes.
//! - `GET /api/ship/home-copy/{plot}`: the copy of the home on that plot, to anybody signed in here while it is open to everybody, and
//!   otherwise only to somebody in the shared world whose pass or permit opens its gate now (handlers/home_doors.rs). The answer names
//!   nobody, and a home that is shut to the asker, one whose person only let them in after a knock, one with no copy and a plot that is
//!   none are all answered the same.
//!
//! WHAT IS KEPT of a home that is open to everybody is what the copy's own reading makes of the bytes (`HomeCopy::read`), written anew and without its name:
//! never the bytes that came, so nothing hidden in them lasts and no word a person typed is in it. Rooms its person keeps
//! closed never left their computer (`home_copy::closed_rooms`), and the server is not told which they are.
//!
//! By web request and not on the game's line: a home may be larger than one message of that line may be.

use std::sync::Arc;

use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use humanity_protocol::home_seal;
use humanity_systems::home_copy::{HomeCopy, Refused, MOST_BYTES};

use crate::relay::handlers::msg_handlers::ask_allowed;
use crate::relay::relay::RelayState;
use crate::relay::storage::plot_owner_id;

/// Where a copy goes, and where one is asked for, by its plot after a stroke.
pub const PATH: &str = "/api/ship/home-copy";
/// The largest copy, packed. A furnished homestead is about a tenth of it.
pub const MOST_PACKED: usize = 256 * 1024;
/// The largest that is sent or fetched: one of those, sealed to as many people as one may be.
pub const MOST_SENT: usize = home_seal::most(MOST_PACKED);
/// How often one person may send theirs, and how often ask for one, milliseconds.
pub const SEND_EVERY_MS: u64 = 30_000;
const ASK_EVERY_MS: u64 = 500;
/// How hard it is packed, of 10: reading it costs the same whichever it is.
const PACKED: u8 = 6;

/// `copy` as it is sent and kept.
pub fn pack(copy: &HomeCopy) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(&copy.to_bytes(), PACKED)
}

/// The copy in `bytes`, read by its own rules. What would unpack to more than a copy may be is refused before it is unpacked.
pub fn unpack(bytes: &[u8]) -> Result<HomeCopy, Refused> {
    if bytes.len() > MOST_PACKED {
        return Err(Refused::TooLarge);
    }
    let plain = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(bytes, MOST_BYTES).map_err(|e| match e.status {
        miniz_oxide::inflate::TINFLStatus::HasMoreOutput => Refused::TooLarge,
        _ => Refused::Broken,
    })?;
    HomeCopy::read(&plain)
}

type Answer = Result<Response, (StatusCode, &'static str)>;

/// Whose session asks, or why it is not answered.
async fn who(state: &RelayState, headers: &HeaderMap) -> Result<String, (StatusCode, &'static str)> {
    let token = crate::relay::files::header_token(headers);
    crate::relay::upload_rules::token_key(state, token.as_deref()).await.map_err(|_| (StatusCode::FORBIDDEN, "Sign in to the chat first."))
}

/// What the database or a worker could not do, and only that: never whose home it was.
fn failed(what: &str) -> (StatusCode, &'static str) {
    tracing::warn!("Homes: a copy of a home was not kept or read: {what}");
    (StatusCode::INTERNAL_SERVER_ERROR, "The server could not do that. Try again later.")
}

/// Keep the copy of the asker's own home.
pub async fn keep(State(state): State<Arc<RelayState>>, headers: HeaderMap, body: Bytes) -> Answer {
    let me = who(&state, &headers).await?;
    if !ask_allowed(&state, &me, "home_copy", SEND_EVERY_MS) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "Too soon after the last one."));
    }
    let ship = state.game_world.read().await.ship_plots.ship_id.clone();
    // Read, tidied and packed anew on a thread for such work: other people's messages do not wait for it.
    let kept = tokio::task::spawn_blocking(move || {
        let keep = |copy: &[u8], sealed: bool| state.db.keep_home_copy(&ship, &plot_owner_id(&me), copy, sealed).map_err(|e| failed(&e.to_string()));
        if home_seal::is_sealed(&body) {
            // Its shape is all that can be asked of it: what is in it, its reader judges.
            return match home_seal::well_made(&body, MOST_PACKED) {
                true => keep(&body, true),
                false => Err((StatusCode::BAD_REQUEST, "That is not a copy of a home.")),
            };
        }
        let copy = unpack(&body).map_err(|why| match why {
            Refused::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "That home is too large to show."),
            Refused::Broken => (StatusCode::BAD_REQUEST, "That is not a copy of a home."),
        })?;
        let packed = pack(&copy.called(""));
        if packed.len() > MOST_PACKED {
            return Err((StatusCode::PAYLOAD_TOO_LARGE, "That home is too large to show."));
        }
        keep(&packed, false)
    });
    match kept.await.map_err(|e| failed(&e.to_string()))?? {
        true => Ok(StatusCode::NO_CONTENT.into_response()),
        false => Err((StatusCode::CONFLICT, "You have no home here whose door is open so.")),
    }
}

/// Keep no copy of the asker's own home any more. There may be none.
pub async fn forget(State(state): State<Arc<RelayState>>, headers: HeaderMap) -> Answer {
    let me = who(&state, &headers).await?;
    if !ask_allowed(&state, &me, "home_copy_gone", ASK_EVERY_MS) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "Too soon after the last one."));
    }
    let ship = state.game_world.read().await.ship_plots.ship_id.clone();
    state.db.forget_home_copy(&ship, &plot_owner_id(&me)).map_err(|e| failed(&e.to_string()))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// The copy of the home on `plot`.
pub async fn show(State(state): State<Arc<RelayState>>, headers: HeaderMap, Path(plot): Path<String>) -> Answer {
    let me = who(&state, &headers).await?;
    if !ask_allowed(&state, &me, "home_copy_of", ASK_EVERY_MS) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "Too soon after the last one."));
    }
    let (ship, let_in) = {
        let mut world = state.game_world.write().await;
        let let_in = world.may_see_rooms(&me, &plot, &state.db);
        (world.ship_plots.ship_id.clone(), let_in)
    };
    let copy = state.db.home_copy(&ship, &plot, let_in).map_err(|e| failed(&e.to_string()))?;
    let copy = copy.ok_or((StatusCode::NOT_FOUND, "Nothing to show of that home."))?;
    // Nobody between here and the asker keeps it: the door may shut in a minute.
    Ok(([(header::CONTENT_TYPE, "application/octet-stream"), (header::CACHE_CONTROL, "no-store")], copy).into_response())
}

#[cfg(test)]
#[path = "home_copies_tests.rs"]
mod tests;
