//! THE OPEN PRIVATE GROUP: loading it, refreshing it and putting what was read on the screen.
//!
//! A group opens like a channel: clicking it makes `p2pgroup:<id>` the active channel, and its
//! decrypted messages go into `state.chat_messages` under that channel, so the ordinary message
//! renderer draws them. This file is what gets them there:
//!
//!   1. `poll_open_group`, each frame: a full load when the view just became this group, then a
//!      light refresh every 2 s (the log and whether there is a newer key, two reads), a full load
//!      every 30 s or when the member count changed, and nothing while the server has asked this app
//!      to wait (`net/read_wait.rs`).
//!   2. `spawn_group_load` does the reading and opening on a worker thread (`net/api_v2.rs`).
//!   3. `apply_group_load` (called by `p2p_groups.rs` `drain_p2p_loaders`) takes in what was read
//!      and keeps the view's own copy of what was not; `replace_p2p_messages` repaints the log.
//!
//! Moved word for word out of `p2p_groups.rs` on 2026-12-22 (its size budget, `file_size_ratchet`),
//! which keeps the group list, posting, inviting, leaving, disbanding and the peer objects.

use super::*;
#[cfg(feature = "native")]
use super::p2p_groups::ensure_group_mesh;

/// Replace cached messages for `channel` with the freshly-decrypted set, while
/// preserving any of my just-sent local echoes the reload hasn't indexed yet.
/// Repaints from the relay's authoritative log (the source of truth) so edits/
/// removals elsewhere converge.
fn replace_p2p_messages(
    state: &mut GuiState,
    channel: &str,
    msgs: Vec<crate::net::api_v2::GroupMessage>,
) {
    let my_key = state.profile.profile_public_key.clone();
    // My author fingerprint = BLAKE3(my Dilithium pubkey)[..16]. profile_public_key
    // IS the Dilithium pubkey hex (set in mod.rs from the PQ identity), so we
    // compute it with a cheap hex-decode + hash instead of derive_pq_identity —
    // which ran a full Dilithium + Kyber KEYGEN on every poll-apply (~ every 4s)
    // purely to recover a value we already have. Same result, no keygen churn.
    let my_fp = hex::decode(&my_key)
        .ok()
        .map(|b| crate::net::api_v2::author_fingerprint_hex(&b))
        .unwrap_or_default();

    // Preserve very-recent messages the reload hasn't indexed yet — so a poll
    // that races the relay (the author's POST, or a peer's mesh push that the
    // relay hasn't stored yet) doesn't blink a just-shown message out (the
    // "briefly disappeared then reappeared" the operator saw). Two sources:
    //   (a) my own optimistic local echoes (sender_key == my_key), and
    //   (b) inc-2 peer messages rendered from a WebRTC mesh push (handle_p2p_
    //       group_obj), which the 2s relay poll may not have indexed yet.
    // A pending message is kept only until the reload includes it (matched by
    // author fingerprint + content) and at most ~20s (a never-stored message
    // then falls off instead of lingering forever). For a peer message we map
    // its sender_key (pubkey hex) → fingerprint to compare against the reload.
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let pending: Vec<ChatMessage> = state
        .chat.chat_messages
        .iter()
        .filter(|m| {
            if m.channel != channel || now_ms.saturating_sub(m.timestamp_ms) >= 20_000 {
                return false;
            }
            // Fingerprint for this message's author: cheap hex-decode + hash of
            // the sender_key (== my_fp for my own echoes; the peer's fp for a
            // pushed peer message). Falls back to empty (never matches) on a
            // non-hex sender_key, which just means we keep it until it ages out.
            let author_fp = if m.sender_key == my_key {
                my_fp.clone()
            } else {
                hex::decode(&m.sender_key)
                    .ok()
                    .map(|b| crate::net::api_v2::author_fingerprint_hex(&b))
                    .unwrap_or_default()
            };
            // Keep it only if the reload doesn't already contain it.
            !msgs.iter().any(|lm| lm.author_fp == author_fp && lm.text == m.content)
        })
        .cloned()
        .collect();

    state.chat.chat_messages.retain(|m| m.channel != channel);
    for m in msgs {
        // inc-2: mark every poll-loaded object_id seen so a mesh push that
        // arrives AFTER the poll already rendered this object (peer's relay POST
        // beat their push to us) is deduped by handle_p2p_group_obj instead of
        // double-rendering. The poll itself rebuilds from the authoritative relay
        // log and never consults the seen-set, so this can't suppress the poll.
        #[cfg(feature = "native")]
        if !m.object_id.is_empty() {
            state.chat.p2p_group_seen_obj_ids.insert(m.object_id.clone());
        }
        let is_me = !my_fp.is_empty() && m.author_fp == my_fp;
        let sender_key = if is_me {
            my_key.clone()
        } else {
            state
                .chat.p2p_group_fp_to_key
                .get(&m.author_fp)
                .cloned()
                .unwrap_or_else(|| m.author_fp.clone())
        };
        let sender_name = if is_me {
            if !state.profile.user_name.is_empty() { state.profile.user_name.clone() } else { humanity_core::i18n::t("chat_find.you").to_string() }
        } else {
            state
                .chat.p2p_group_fp_to_name
                .get(&m.author_fp)
                .cloned()
                .unwrap_or_else(|| format!("{}…", humanity_core::text::prefix(&m.author_fp, 12)))
        };
        // Use the app-standard "HH:MM UTC" formatter (same as chrono_now_str,
        // which the local send-echo uses) so a message keeps ONE timestamp
        // format — fixes the echo's HH:MM flipping to HH:MM:SS on reconcile.
        let ts_str = format_timestamp(m.created_at as u64);
        state.chat.chat_messages.push(ChatMessage {
            sender_name,
            sender_key,
            content: m.text,
            timestamp: ts_str,
            timestamp_ms: m.created_at as u64,
            channel: channel.to_string(),
            server: norm_server_url(&state.servers.server_url),
            group_object_id: m.object_id, // a report to the creator names it (10j)
            ..Default::default()
        });
    }
    // Re-add my preserved local echoes (just-sent, not yet in the reload).
    for p in pending {
        state.chat.chat_messages.push(p);
    }
    // Global sort by ms keeps each channel's relative order correct (the
    // renderer filters by channel + iterates in vec order). Cross-channel
    // interleave is irrelevant since only one channel renders at a time.
    state.chat.chat_messages.sort_by_key(|m| m.timestamp_ms);
    crate::gui::pages::chat::room_history::trim(&mut state.chat, 400); // the bound, sparing the room read back (BUG-552)

    // inc-2: bound the dedup set so a very long single-group session can't grow
    // it without limit. HashSet has no ordering to evict by, and the poll just
    // re-inserted every currently-loaded (authoritative) object_id above, so if
    // it has ballooned far past the message cap we simply clear it. The only
    // cost is that a push which raced THIS exact rebuild could re-render once;
    // the next 2s poll collapses it. (In practice this branch ~never fires —
    // the set is reset on every group switch.)
    #[cfg(feature = "native")]
    if state.chat.p2p_group_seen_obj_ids.len() > 4000 {
        state.chat.p2p_group_seen_obj_ids.clear();
    }
}

/// Spawn a BACKGROUND load of `group_id` (rekey/epoch/roster/messages) and
/// stash the receiver. The UI never blocks: `drain_p2p_loaders` applies the
/// result when the worker returns. `fresh` = true for a click (resets cached
/// state + shows "Loading…"); false for a periodic refresh (keeps the current
/// view until new data arrives, so polling doesn't flicker), which is light while the group's
/// keys are held and no full load is due ([`full_load_due`]).
pub(crate) fn spawn_group_load(state: &mut GuiState, group_id: &str, fresh: bool) {
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.connect_first").to_string();
            return;
        }
    };
    let light = !fresh && !full_load_due(state, group_id);
    state.chat.p2p_group_active_id = group_id.to_string();
    state.chat.p2p_group_last_fetch = Some(std::time::Instant::now());
    if fresh {
        // Clear cached state so a stale prior group's key/maps can't leak into
        // the loading view; show the spinner hint until the worker returns.
        state.chat.p2p_group_chat_epoch = 0;
        state.chat.p2p_group_chat_epoch_key = None;
        state.chat.p2p_group_epoch_keys.clear();
        state.chat.p2p_group_last_full = None;
        state.chat.p2p_group_read_failed = false;
        state.chat.p2p_group_fp_to_key.clear();
        state.chat.p2p_group_fp_to_name.clear();
        state.chat.p2p_group_loading = true;
        // inc-2: fresh dedup set per opened group (mirror web's clear on switch),
        // so object_ids from a prior group can't suppress a new group's messages.
        #[cfg(feature = "native")]
        state.chat.p2p_group_seen_obj_ids.clear();
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let gid = group_id.to_string();
    let held = light.then(|| state.chat.p2p_group_epoch_keys.clone());
    std::thread::spawn(move || {
        let load = match held {
            Some(held) => crate::net::api_v2::refresh_group_blocking(&server_url, &keys, &gid, &held),
            None => crate::net::api_v2::load_group_blocking(&server_url, &keys, &gid),
        };
        let _ = tx.send(load); // receiver may be gone if the user switched away
    });
    state.chat.p2p_group_loader = Some((group_id.to_string(), rx));
}

/// How often an open group is loaded in full; between, it is refreshed (two reads, not four to six).
const FULL_LOAD_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

/// Is a full load of the open group due, not a light refresh: no key held yet, none for
/// [`FULL_LOAD_EVERY`], or the group list (read every 6 s) counts other members than the roster read
/// (someone joined or left: names, and the creator's re-key that lets a newcomer read)?
fn full_load_due(state: &GuiState, group_id: &str) -> bool {
    if state.chat.p2p_group_epoch_keys.is_empty() || state.chat.p2p_group_last_full.map_or(true, |t| t.elapsed() >= FULL_LOAD_EVERY) {
        return true;
    }
    let listed = state.chat.p2p_groups.iter().find(|g| g.group_id == group_id).map(|g| g.members.len());
    listed.is_some_and(|n| n != state.chat.p2p_group_fp_to_key.len())
}

/// The open group's part of each frame: a fresh load when the view just became this group, else a
/// refresh every 2 s, one at a time. Nothing while the server has asked this app to wait (its 429's
/// `Retry-After`, `net/read_wait.rs`).
pub(crate) fn poll_open_group(state: &mut GuiState, gid: &str) {
    if state.chat.p2p_group_loader.is_some() || crate::net::read_wait::held(&state.servers.server_url).is_some() {
        return;
    }
    if state.chat.p2p_group_active_id != gid {
        // Freshly switched to a group (e.g. via the URL/restore path). The click handler already
        // loads it; this covers any other way the active channel becomes a group.
        spawn_group_load(state, gid, true);
    } else if state.chat.p2p_group_last_fetch.map_or(true, |t| t.elapsed().as_millis() >= 2000) {
        // Picks up new messages, re-keys and roster changes without blocking. My own sends echo
        // instantly and are kept across refreshes, so a tight poll can't blink them out.
        spawn_group_load(state, gid, false);
    }
}

/// Apply a finished background `GroupLoad` to state (main thread): cache the
/// epoch key + roster maps and repaint the message log. Ignored if the user
/// has since switched to a different group. A part the load did not read (None) leaves what the
/// view has: before (BUG-612), a refused or failed read of the log emptied the open group.
// `pub(super)` for `p2p_groups.rs` `drain_p2p_loaders`, which calls it.
pub(super) fn apply_group_load(state: &mut GuiState, load: crate::net::api_v2::GroupLoad) {
    if state.chat.p2p_group_active_id != load.group_id {
        return; // stale — user switched away before this returned
    }
    let channel = format!("p2pgroup:{}", load.group_id);
    if load.full && load.keys.is_some() && load.members.is_some() {
        state.chat.p2p_group_last_full = Some(std::time::Instant::now());
    }
    if let Some(keys) = load.keys {
        if !load.full {
            // A newer key found by a light refresh: the roster changed with it, so a full load is next.
            state.chat.p2p_group_last_full = None;
        }
        // Added, never put in place of those held: a load that was on its way when a newer key was
        // made (someone removed, engine/group_report.rs) must not bring the older one back, which
        // the person removed holds.
        state.chat.p2p_group_epoch_keys.extend(keys);
        // The highest epoch's key is the one new messages are sent under.
        let newest = state.chat.p2p_group_epoch_keys.keys().copied().max();
        state.chat.p2p_group_chat_epoch = newest.unwrap_or(0);
        state.chat.p2p_group_chat_epoch_key = newest.and_then(|e| state.chat.p2p_group_epoch_keys.get(&e).cloned());
    }
    // Rebuild the fp → pubkey / name maps (name resolved here on the main
    // thread, where chat_users is available).
    if load.members.is_some() {
        state.chat.p2p_group_fp_to_key.clear();
        state.chat.p2p_group_fp_to_name.clear();
    }
    for (fp, pubkey_hex) in load.members.iter().flatten() {
        let name = state
            .chat.chat_users
            .iter()
            .find(|u| u.public_key == *pubkey_hex)
            .map(|u| u.name.clone())
            .unwrap_or_else(|| format!("{}…", humanity_core::text::prefix(&pubkey_hex, 8)));
        state.chat.p2p_group_fp_to_name.insert(fp.clone(), name);
        state.chat.p2p_group_fp_to_key.insert(fp.clone(), pubkey_hex.clone());
    }
    state.chat.p2p_group_read_failed = load.messages.is_none();
    if let Some(messages) = load.messages {
        replace_p2p_messages(state, &channel, messages);
    }
    state.chat.p2p_group_loading = false;
    // inc-2: now that the roster is known, open/maintain DataChannels to every
    // member so subsequent messages arrive P2P (low-latency). Runs on every load
    // (initial + each 2s refresh) so the mesh tracks roster changes; offer_to is
    // idempotent for already-connected peers.
    #[cfg(feature = "native")]
    ensure_group_mesh(state);
}

#[cfg(test)]
#[path = "p2p_group_load_tests.rs"]
mod p2p_group_load_tests;
