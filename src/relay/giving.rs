//! `GET /api/giving`: the Donate page's monthly steps and wishlist as this server's owner changed them
//! (2027-01-01, storage/giving.rs). Public: both apps' Donate pages read it. `null` for a list nobody
//! changed; the app then shows its own copy of the shipped one, in the reader's language.

use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

/// What the route answers, read from `db`.
pub fn served(db: &Storage) -> Value {
    let giving = db.get_giving().unwrap_or_default();
    json!({ "steps": giving.steps, "wishes": giving.wishes })
}

/// `GET /api/giving`.
pub async fn get_giving(State(state): State<Arc<RelayState>>) -> Json<Value> {
    Json(served(&state.db))
}
