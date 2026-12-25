//! `GET /api/server-books`: what this server costs, what comes in and every payment its owner wrote down
//! (2026-12-22, docs/design/money-page.md), for the Money part of the Donate page in both apps.
//!
//! Public and read-only, signed in or not. It answers `{"books": <the signed object>}`, or
//! `{"books": null}` when the owner has published none, and adds no figure of its own: the reader's app
//! checks the owner's signature and works out every sum from the signed bytes, so a server in the middle
//! can leave the books out but cannot change a number in them.
//!
//! Only the owner writes them, through `POST /api/v2/objects` (storage/server_books.rs).

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::relay::relay::RelayState;

/// `GET /api/server-books`.
pub async fn get_server_books(State(state): State<Arc<RelayState>>) -> impl IntoResponse {
    match state.db.server_books() {
        Ok(object) => (StatusCode::OK, Json(json!({ "books": object.as_ref().map(humanity_protocol::object::object_to_json) }))),
        Err(e) => {
            tracing::error!("server_books: could not read the books: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "the books could not be read" })))
        }
    }
}
