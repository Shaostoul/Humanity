//! A person's block list, kept for all their devices (2026-12-24, BUG-437,
//! docs/design/blocking-and-safe-mode.md 10d).
//!
//! THE WIRE. After every sign-in, and after every put, each of the person's sockets is told
//! `{"type":"block_list","data":"<base64>" or null,"version":N}`. An app that holds more than that
//! says so with `{"type":"block_list_put","data":"<base64>","after":N}`, `after` being the version
//! it read. A put over any other version is not kept: its sender reads what is held, which it is
//! told like the rest, adds its own and puts again. When the list could not be read, or a put could
//! not be kept, the frame is `{"type":"block_list","failed":true}` and holds nothing: the app tells the
//! person, and puts nothing more on that connection.
//!
//! WHAT THE SERVER KNOWS. That the person keeps a list, when it changes, and its size to the next
//! power of two (the apps pad it). Whom it names is sealed under a key from the recovery phrase.
//!
//! Always on, whatever the owner switches off (features.rs `WS_ALWAYS_ON`): keeping someone away is
//! a person's own protection.
//!
//! The list itself never rides the broadcast channel, which copies each message for every socket:
//! the change is announced, and the person's own sockets read it (relay.rs).

use std::sync::Arc;

use crate::relay::relay::{RelayMessage, RelayState};

/// The most characters a sealed list may have. The apps send 64 KiB of padded text at the most
/// (src/net/block_list.rs `SENT_MOST`), which is 87,420 characters sealed, under the 128 KB a
/// message to the server may be.
const DATA_MOST: usize = 90_000;

/// What the server holds for `key`, as its own sockets are told; `"failed": true` when it could not be
/// read, since an app told "nothing", or nothing at all, would take it that nobody is blocked.
pub fn frame(state: &RelayState, key: &str) -> String {
    match state.db.block_list_of(key) {
        Ok(held) => {
            let (data, version) = held.map_or((None, 0), |(data, version)| (Some(data), version));
            serde_json::json!({ "type": "block_list", "data": data, "version": version }).to_string()
        }
        Err(e) => {
            tracing::error!("block list: could not be read: {e}");
            failed_frame()
        }
    }
}

/// The frame of a server that could not read the list, or could not keep it.
pub fn failed_frame() -> String {
    serde_json::json!({ "type": "block_list", "failed": true }).to_string()
}

/// `block_list_put`: keep the list, or not when another device's came first. Either way the
/// person's sockets are told what is held now, or that it could not be kept: told what was held before,
/// each of their devices would put its own again, and again, for ever.
pub fn handle_put(state: &Arc<RelayState>, my_key: &str, raw: &serde_json::Value) {
    let data = raw.get("data").and_then(|d| d.as_str()).unwrap_or("");
    let after = raw.get("after").and_then(|a| a.as_u64()).unwrap_or(0);
    let sealed = !data.is_empty() && data.len() <= DATA_MOST && data.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='));
    if !sealed {
        tracing::warn!("block list: a put that is no sealed list, or is too long, was not kept");
        return;
    }
    let kept = state.db.keep_block_list(my_key, data, after).inspect_err(|e| tracing::error!("block list: could not be kept: {e}"));
    let _ = state.broadcast_tx.send(RelayMessage::BlockList { to: my_key.to_string(), failed: kept.is_err() });
}
