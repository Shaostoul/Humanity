//! `GET /api/server-operator`: who runs this server, as its owner said it, and how long this server
//! keeps what the privacy page talks about (2026-11-30; storage/server_operator.rs says why).
//!
//! Public and read-only: the privacy page (web/pages/privacy-app.js), the rules page's legal-notices
//! line (web/shared/server-operator.js) and the desktop app's Server Settings > Who runs this server
//! (src/gui/pages/server_settings/operator.rs) read it, on any server, signed in or not. It serves:
//! - `operator`: exactly the stored record (who is responsible, the contact address, the country,
//!   the regulators' ids, the day it was saved), nothing added and nothing left out;
//! - `regulators`: each regulator named, from data/server/regulators.json (name, country, web
//!   address, the notes' word keys), so a page needs no second request;
//! - `keeps`: this server's own numbers behind the privacy page's "how long it is kept", read from
//!   its settings (private messages, room messages, the erased-account record) and the code
//!   (reports), so the page says the real numbers of the server it is on.
//!
//! Only the owner changes the record, through the action registry's `operator.set`
//! (admin/operator.rs). Nothing here is secret: it is what a server must tell people.

use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::relay::relay::RelayState;
use crate::relay::storage::Storage;

/// What the route answers, read from `db`.
pub fn served(db: &Storage) -> Value {
    let operator = db.get_server_operator().unwrap_or_default();
    let regulators: Vec<_> = operator.regulators_named().into_iter().cloned().collect();
    let s = db.get_server_settings().unwrap_or_default();
    json!({
        "operator": operator,
        "regulators": regulators,
        "keeps": {
            "private_message_days": s.dm_mailbox_ttl_days,
            // In minutes: one year unless the owner says otherwise (BUG-469); 0: kept until the author
            // deletes them or erases their account. A room can have a time of its own (the channel
            // list's `keep_minutes`). The website's chat says it above the box you type in.
            "room_message_minutes": s.message_keep_minutes,
            "erased_account_days": s.erased_accounts_ttl_days,
            "report_days_after_decision": crate::relay::storage::reports::REPORT_KEEP_DAYS_AFTER_DECISION,
        },
    })
}

/// `GET /api/server-operator`.
pub async fn get_server_operator(State(state): State<Arc<RelayState>>) -> Json<Value> {
    Json(served(&state.db))
}
