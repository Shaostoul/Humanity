//! `GET /api/recalls`: recalled products by the numbers on their labels, for the Stuff page of both apps
//! (2027-01-01, rung 2 of docs/design/real-products.md; the reading is `humanity_protocol::recalls`).
//!
//! **Everybody gets the whole list**, 620 KB packed, and compares at home: the question says nothing about
//! what a person owns, so there is nothing to know, log or hand over.
//!
//! **Read when somebody asks, at most once a day.** The agency's list is 28 MB. No timer runs, so a server whose
//! people never ask never reads it. Those who ask while it is being read wait for the same reading. Where the
//! agency does not answer, the list of the day before is handed on with its day, and it is asked again in
//! ten minutes. Nothing is kept on disk.

use std::io::Write;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use humanity_core::reuse;
use humanity_protocol::recalls::Recalls;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::Instant;

use super::relay::RelayState;
use super::storage::server_operator::today;

/// The whole list of the US Consumer Product Safety Commission. It asks for no key
/// (docs/reference/findings/2027-01-01-real-makers-products-in-the-app.md, section 5).
const LIST: &str = "https://www.saferproducts.gov/RestWebServices/Recall?format=json";
/// The longest list that is read: twice today's.
const LARGEST: usize = 64 * 1024 * 1024;
const WITHIN: Duration = Duration::from_secs(50);
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);
const AFTER_A_FAILURE: Duration = Duration::from_secs(10 * 60);

/// The list as it is handed on: the day it was read, and its packed bytes.
#[derive(Clone)]
struct Held {
    day: String,
    packed: Bytes,
}

/// What the server holds of it between two questions.
pub struct Kept {
    address: String,
    held: Mutex<(Option<Held>, Option<Instant>)>,
}

impl Default for Kept {
    fn default() -> Self {
        Kept::from(LIST)
    }
}

impl From<&str> for Kept {
    /// Read from `address` (the tests' stand-in for the agency).
    fn from(address: &str) -> Self {
        Kept { address: address.into(), held: Mutex::new((None, None)) }
    }
}

impl Kept {
    /// The list of today, or the newest there is; nothing where it could never be read.
    async fn list(&self) -> Option<Held> {
        let mut held = self.held.lock().await;
        // reuse: site: the list is kept for a day; with the switch off every question reads it again.
        if !reuse::enabled() || held.1.is_none_or(|at| Instant::now() >= at) {
            let next = match read(&self.address).await {
                Ok(new) => {
                    held.0 = Some(new);
                    A_DAY
                }
                Err(why) => {
                    tracing::warn!("The list of recalls could not be read: {why}");
                    AFTER_A_FAILURE
                }
            };
            held.1 = Some(Instant::now() + next);
        }
        held.0.clone()
    }
}

async fn read(address: &str) -> Result<Held, String> {
    let client = humanity_protocol::http_client::client_builder().timeout(WITHIN).build().map_err(|e| e.to_string())?;
    let mut answer = client.get(address).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    let mut list = Vec::new();
    while let Some(piece) = answer.chunk().await.map_err(|e| e.to_string())? {
        if list.len() + piece.len() > LARGEST {
            return Err("it is over 64 MB".into());
        }
        list.extend_from_slice(&piece);
    }
    let day = today();
    // Seconds of reading and packing: not on a thread that answers people.
    tokio::task::spawn_blocking(move || -> Result<Held, String> {
        let recalls = Recalls::from_agency(&list, &day).map_err(|e| e.to_string())?;
        if recalls.recalls.is_empty() {
            return Err("it names no product".into());
        }
        let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        packer.write_all(&serde_json::to_vec(&recalls).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        Ok(Held { day, packed: packer.finish().map_err(|e| e.to_string())?.into() })
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn get_recalls(State(state): State<Arc<RelayState>>, asked: HeaderMap) -> Response {
    let Some(held) = state.recalls.list().await else {
        return (StatusCode::BAD_GATEWAY, axum::Json(serde_json::json!({ "error": "recalls_unreachable" }))).into_response();
    };
    // A device that has the list of that day is told so, and nothing is sent twice.
    let mark = format!("\"{}\"", held.day);
    let same = asked.get(header::IF_NONE_MATCH).is_some_and(|m| m.as_bytes() == mark.as_bytes());
    let headers = [(header::ETAG, mark), (header::CACHE_CONTROL, "no-cache".into())];
    if same {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    let kind = [(header::CONTENT_TYPE, "application/json"), (header::CONTENT_ENCODING, "gzip")];
    (headers, kind, held.packed).into_response()
}

#[cfg(test)]
#[path = "recalls_tests.rs"]
mod tests;
