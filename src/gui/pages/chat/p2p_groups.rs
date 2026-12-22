//! P2P GROUPS: everything the chat page does to a group that is not drawing it.
//!
//! A P2P group opens like a channel (`p2pgroup:<id>` becomes the active
//! channel and its decrypted messages render in the same centre panel as
//! channels and DMs), so the DRAWING of a group is ordinary chat drawing and
//! stays in the page. What is special about a group is everything around that
//! picture: fetching the list, loading and decrypting a log, minting an invite,
//! posting, leaving, disbanding, and the signed-object traffic that keeps other
//! members' copies in step. That is this file.
//!
//! Extracted VERBATIM from `gui/pages/chat.rs` (file-size ratchet), which stood
//! at 9,053 lines against an 8,000 budget. First of four clusters out in that
//! pass. Nothing here changed shape: the only delta is that five functions the
//! page still calls went from private to `pub(super)`, each marked where it is
//! declared, because their callers stayed behind in `chat.rs`.
//!
//! WHY THIS IS ONE CLUSTER, in the order the code runs:
//!
//!   1. `refresh_p2p_groups` / `spawn_groups_list_refresh` fill the left rail's
//!      Groups section from the relay's `/api/v2/groups` projection.
//!   2. Opening one group and keeping it fresh is the sibling
//!      `p2p_group_load.rs` (its own file since 2026-12-22).
//!   3. `drain_p2p_loaders` collects those worker threads on the UI thread.
//!   4. `send_p2p_group_message` posts, `mint_and_copy_p2p_invite` invites,
//!      `leave_p2p_group` and `disband_p2p_group` end a membership.
//!   5. `ensure_group_mesh`, `broadcast_group_obj` and `handle_p2p_group_obj`
//!      are the peer-to-peer side: the signed group objects that travel
//!      directly between members rather than through the relay.
//!
//! Like the other children of `chat.rs` this takes `use super::*`, so it sees
//! the page's imports and its private helpers (timestamps, `norm_server_url`,
//! the theme handle) without widening a single one of them.

use super::*;
use super::p2p_group_load::apply_group_load;

/// Synchronous (ureq) refresh of `state.p2p_groups` from the relay's
/// /api/v2/groups projection. Matches the existing blocking upload
/// (`attach_send::upload_flagged`) pattern — fine for occasional refreshes (create/join/first-render); promote
/// to a background tokio task if it ever feels janky.
pub(crate) fn refresh_p2p_groups(state: &mut GuiState) {
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.as_ref() {
        Some(s) => s.clone(),
        _ => return,
    };
    // A signed read of my own groups (BUG-284).
    match crate::net::api_v2::fetch_p2p_groups(&server_url, &keys) {
        Ok(list) => {
            log::info!("refresh_p2p_groups: {} groups", list.len());
            state.chat.p2p_groups = list;
        }
        Err(e) => {
            log::warn!("refresh_p2p_groups: fetch failed: {e}");
        }
    }
    state.chat.p2p_groups_last_fetch = Some(std::time::Instant::now());
}

/// Spawn a BACKGROUND refresh of the whole P2P-group list (left rail + member
/// counts). Keeps the list fresh when membership changes on another client and
/// lets us detect when the open group was disbanded/left elsewhere.
pub(crate) fn spawn_groups_list_refresh(state: &mut GuiState) {
    if state.chat.p2p_groups_list_loader.is_some() || crate::net::read_wait::held(&state.servers.server_url).is_some() {
        return; // one in flight already, or the server asked this app to wait
    }
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => return,
    };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        if let Ok(list) = crate::net::api_v2::fetch_p2p_groups(&server_url, &keys) {
            let _ = tx.send(list);
        }
    });
    state.chat.p2p_groups_list_loader = Some(rx);
}

/// Drain any finished background loaders (called once at the top of draw).
/// Applies the active-group load + the group-list refresh, and exits a group
/// that vanished from the list (disbanded or left on another device).
pub(crate) fn drain_p2p_loaders(state: &mut GuiState) {
    // (1) Active-group load.
    if let Some((_gid, rx)) = &state.chat.p2p_group_loader {
        match rx.try_recv() {
            Ok(load) => {
                state.chat.p2p_group_loader = None;
                apply_group_load(state, load);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.chat.p2p_group_loader = None; // worker died without sending
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
    // (2) Group-list refresh.
    if let Some(rx) = &state.chat.p2p_groups_list_loader {
        match rx.try_recv() {
            Ok(list) => {
                state.chat.p2p_groups_list_loader = None;
                state.chat.p2p_groups = list;
                // If the open group is gone (disbanded or we left it elsewhere),
                // exit to #global and drop its decrypted history.
                if let Some(agid) = state
                    .chat.chat_active_channel
                    .strip_prefix("p2pgroup:")
                    .map(|s| s.to_string())
                {
                    if !state.chat.p2p_groups.iter().any(|g| g.group_id == agid) {
                        let channel = format!("p2pgroup:{}", agid);
                        state.chat.chat_messages.retain(|m| m.channel != channel);
                        state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
                        state.chat.p2p_group_active_id.clear();
                        state.chat.p2p_group_epoch_keys.clear();
                        state.chat.p2p_group_chat_epoch_key = None;
                        state.chat.p2p_group_loading = false;
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.chat.p2p_groups_list_loader = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
}

/// Mint a fresh 7-day invite ticket for `group_id` and copy it to the
/// clipboard. Sets a transient status line shown in the group header.
// `pub(super)` only because its callers (the Groups section and the centre
// panel's group header) stayed in `chat.rs`.
pub(super) fn mint_and_copy_p2p_invite(
    ctx: &egui::Context,
    state: &mut GuiState,
    group_id: &str,
    group_name: &str,
) {
    if let Some(ticket) = invite_to_group(state, group_id, group_name) {
        ctx.copy_text(ticket);
    }
}

/// Mint a fresh 7-day invite ticket for `group_id` and return it (the caller copies it). With
/// the protected setup on it needs the PIN, as the routes line says (a ticket lets in whoever
/// holds it); the PIN prompt's right answer runs it again and its drawing copies the ticket
/// (engine/protected.rs `perform`, `ProtectedUi::copy_out`). Sets the group header's status line.
pub(crate) fn invite_to_group(state: &mut GuiState, group_id: &str, group_name: &str) -> Option<String> {
    let invite = crate::net::protected::ProtectedAction::InviteToGroup(group_id.to_string(), group_name.to_string());
    if !crate::engine::protected::allows(state, invite) {
        return None;
    }
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.connect_first").to_string();
            return None;
        }
    };
    let mut secret = vec![0u8; 32];
    use rand::Rng;
    rand::rng().fill_bytes(&mut secret);
    let secret_hash = blake3::hash(&secret).as_bytes().to_vec();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let expires_at = now + 7 * 24 * 3600 * 1000;
    match crate::net::api_v2::submit_group_invite_v1(&server_url, &keys, group_id, expires_at, &secret_hash) {
        Ok(invite_id) => {
            let ticket = crate::net::api_v2::encode_invite_ticket(group_id, group_name, &invite_id, &secret);
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.invite_copied").to_string();
            Some(ticket)
        }
        Err(e) => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::tf("chat.p2p_groups.invite_failed", &[("error", &e)]);
            None
        }
    }
}

/// Join a P2P group by its invite ticket (the Join group modal's Join): decode the ticket and
/// POST a `group_join_v1` revealing the secret; the relay's roster fold admits us iff
/// BLAKE3(secret) matches the creator-signed invite and it has not expired. With the protected
/// setup on (step G) it needs the PIN first, and the PIN prompt's right answer runs it again
/// (engine/protected.rs `perform`). Moved here from the modal so that second run has a function
/// to call.
pub(crate) fn join_group_with_ticket(state: &mut GuiState, ticket: &str) {
    if !crate::engine::protected::allows(state, crate::net::protected::ProtectedAction::JoinGroup(ticket.to_string())) {
        return;
    }
    let server_url = state.servers.server_url.clone();
    let Some(keys) = state.identity.identity_keys.clone() else {
        state.chat.join_group_status = humanity_core::i18n::t("chat.modals.no_identity").to_string();
        return;
    };
    match crate::net::api_v2::join_group_by_ticket(&server_url, &keys, ticket) {
        Ok((group_id, name)) => {
            log::info!("Joined P2P group: {} ({})", name, group_id);
            humanity_core::debug::push_debug(format!("Joined P2P group '{}'", name));
            state.chat.join_group_status.clear();
            state.chat.join_group_result = Some(if name.is_empty() { humanity_core::i18n::t("chat.p2p_groups.unnamed").to_string() } else { name });
            // Refresh so the joined group appears in the left-panel list once the user clicks Done.
            refresh_p2p_groups(state);
        }
        Err(e) => {
            state.chat.join_group_status = humanity_core::i18n::tf("chat.p2p_groups.join_failed", &[("error", &e)]);
            log::error!("join P2P group failed: {e}");
        }
    }
}

/// Leave a P2P group (self-remove from the roster). Submits a
/// `group_member_v1` remove for my own key, then drops the view back to
/// #global and refreshes the group list so the row disappears. Never needs
/// the protected setup's PIN; its review step's Remove for a group is this.
// `pub(crate)` for the Groups section's row menu in `chat.rs` and the
// protected setup's review step (engine/protected.rs).
pub(crate) fn leave_p2p_group(state: &mut GuiState, group_id: &str) {
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.connect_first").to_string();
            return;
        }
    };
    match crate::net::api_v2::submit_group_leave(&server_url, &keys, group_id) {
        Ok(()) => {
            // Drop any cached messages for this group + leave the view.
            let channel = format!("p2pgroup:{}", group_id);
            state.chat.chat_messages.retain(|m| m.channel != channel);
            state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
            state.chat.p2p_group_active_id.clear();
            state.chat.p2p_group_epoch_keys.clear();
            state.chat.p2p_group_chat_epoch_key = None;
            state.chat.p2p_group_loader = None; // cancel any in-flight load for the left group
            state.chat.p2p_group_loading = false;
            state.chat.p2p_group_invite_status.clear();
            refresh_p2p_groups(state);
        }
        Err(e) => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::tf("chat.p2p_groups.leave_failed", &[("error", &e)]);
        }
    }
}

/// Disband a P2P group I created (creator-only `group_disband_v1`). Removes it
/// for everyone, drops the view back to #global, and refreshes the list.
// `pub(super)` only because its caller (the Groups section's row menu) stayed
// in `chat.rs`.
pub(super) fn disband_p2p_group(state: &mut GuiState, group_id: &str) {
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.connect_first").to_string();
            return;
        }
    };
    match crate::net::api_v2::submit_group_disband(&server_url, &keys, group_id) {
        Ok(()) => {
            let channel = format!("p2pgroup:{}", group_id);
            state.chat.chat_messages.retain(|m| m.channel != channel);
            state.chat.chat_active_channel = humanity_protocol::chat_access::MAIN_CHANNEL.to_string();
            state.chat.p2p_group_active_id.clear();
            state.chat.p2p_group_epoch_keys.clear();
            state.chat.p2p_group_chat_epoch_key = None;
            state.chat.p2p_group_loader = None; // cancel any in-flight load for the disbanded group
            state.chat.p2p_group_loading = false;
            state.chat.p2p_group_invite_status.clear();
            refresh_p2p_groups(state);
        }
        Err(e) => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::tf("chat.p2p_groups.disband_failed", &[("error", &e)]);
        }
    }
}

/// Dispatch a P2P group message: do the synchronous pre-checks (we have a
/// group id, a seed, and an epoch key), then encrypt + POST on a BACKGROUND
/// thread so the UI never blocks on the network round-trip. Returns true if the
/// send was *dispatched* (caller then shows the optimistic echo + clears the
/// input); false only if a pre-check failed (no key/seed — caller aborts the
/// echo and the status line explains why).
///
/// Failure of the background POST is rare (network) and self-reconciles: the
/// optimistic echo is dropped on the next ~4s poll because the relay won't
/// serve back a message it never stored. (Previously this blocked the UI
/// thread on EVERY group message send — tens-to-hundreds of ms per message.)
// `pub(super)` only because its caller (`send_composed_content`, the page's one
// send path) stayed in `chat.rs`.
pub(super) fn send_p2p_group_message(state: &mut GuiState, channel: &str, content: &str) -> bool {
    let gid = match channel.strip_prefix("p2pgroup:") {
        Some(g) => g.to_string(),
        None => return false,
    };
    let server_url = state.servers.server_url.clone();
    let keys = match state.identity.identity_keys.clone() {
        Some(s) => s,
        _ => {
            state.chat.p2p_group_invite_status = humanity_core::i18n::t("chat.p2p_groups.connect_first").to_string();
            return false;
        }
    };
    let key = match state.chat.p2p_group_chat_epoch_key.clone() {
        Some(k) => k,
        None => {
            state.chat.p2p_group_invite_status =
                humanity_core::i18n::t("chat.p2p_groups.no_epoch_key").to_string();
            return false;
        }
    };
    let epoch = state.chat.p2p_group_chat_epoch.max(1);
    state.chat.p2p_group_invite_status.clear();
    let content = content.to_string();

    // inc-2: build+sign the group_msg_v1 ONCE on the main thread so we have its
    // object_id + submission JSON for the mesh push and the seen-set. (Signing is
    // a few ms of Dilithium — fine inline; the network POST is what we defer to a
    // background thread.) Mirrors web `sendGroupMessage`: build → broadcast →
    // POST. If the build fails we abort the send (no echo) like the web client.
    let (object_id, submission_json) = match crate::net::api_v2::build_group_msg_submission(
        &keys, &gid, epoch, &key, &content,
    ) {
        Ok(pair) => pair,
        Err(e) => {
            log::warn!("group message build failed: {e}");
            state.chat.p2p_group_invite_status = humanity_core::i18n::tf("chat.p2p_groups.send_failed", &[("error", &e)]);
            return false;
        }
    };

    // Push P2P FIRST (instant for connected roster members), then POST to the
    // relay (durable cache + offline backfill). Mark our own object seen so the
    // 2s poll doesn't re-handle it as if it were a peer push. (This whole file is
    // native-gated, so the mesh handle + seen-set always exist here.)
    state.chat.p2p_group_seen_obj_ids.insert(object_id.clone());
    broadcast_group_obj(state, &gid, &submission_json);

    // Relay POST on a BACKGROUND thread so the UI never blocks on the round-trip.
    std::thread::spawn(move || {
        if let Err(e) = crate::net::api_v2::post_submission_json(&server_url, &submission_json) {
            log::warn!("group message relay POST failed (push may still have delivered; echo drops on next poll if not stored): {e}");
        }
    });
    true
}

/// inc-2: open/maintain WebRTC DataChannels to the active group's roster so
/// pushed messages arrive P2P (low-latency); the 2s relay poll remains the
/// offline backfill + source of truth. Mirrors web `ensureGroupMesh`.
///
/// The manager's offerer rule (only `my_key > peer` actually offers) handles
/// glare, so we just call `offer_to` for EVERY roster member — offline members
/// simply never connect (their offer goes nowhere), and an already-open/-pending
/// channel is a cheap no-op inside the manager. Called from the group-load apply
/// and the periodic refresh, so the mesh tracks roster changes.
#[cfg(feature = "native")]
pub(crate) fn ensure_group_mesh(state: &GuiState) {
    // Not opened while calls hide this device's address (step E, 10f): a mesh connection shows
    // each member this device's address, and every group message already reaches them through
    // the relay and its 4-second poll. `DIRECT_CONNECTIONS` (src/net/webrtc.rs) says why.
    if !crate::net::webrtc::DIRECT_CONNECTIONS {
        return;
    }
    let webrtc = match &state.calls.webrtc {
        Some(w) => w,
        None => return, // manager not started yet (pre-connect)
    };
    // The roster (fp → pubkey hex) is populated by apply_group_load.
    for peer_hex in state.chat.p2p_group_fp_to_key.values() {
        if peer_hex.is_empty() || *peer_hex == state.profile.profile_public_key {
            continue; // skip self
        }
        // offer_to is idempotent + enforces the offerer rule internally.
        webrtc.offer_to(peer_hex.clone());
    }
}

/// inc-2: push a `{"type":"p2p_group_obj","submission":<submission json>}` frame
/// to every connected roster member over their WebRTC DataChannel. `send_text`
/// only reaches peers whose channel is open — that's correct; the relay POST in
/// the send path covers everyone else. Mirrors web `broadcastGroupObj`.
#[cfg(feature = "native")]
pub(crate) fn broadcast_group_obj(state: &GuiState, group_id: &str, submission_json: &str) {
    // Only broadcast for the group we actually have a roster for (the active one).
    if state.chat.p2p_group_active_id != group_id {
        return;
    }
    let webrtc = match &state.calls.webrtc {
        Some(w) => w,
        None => return,
    };
    // The frame's `submission` is the RAW submission JSON parsed back into a
    // value, so the receiver sees the exact object (not a double-encoded string).
    let submission_val: serde_json::Value = match serde_json::from_str(submission_json) {
        Ok(v) => v,
        Err(_) => return,
    };
    let frame = serde_json::json!({
        "type": "p2p_group_obj",
        "submission": submission_val,
    })
    .to_string();
    for peer_hex in state.chat.p2p_group_fp_to_key.values() {
        if peer_hex.is_empty() || *peer_hex == state.profile.profile_public_key {
            continue;
        }
        webrtc.send_text(peer_hex.clone(), frame.clone());
    }
}

/// inc-2: handle a `p2p_group_obj` frame that arrived over the WebRTC mesh
/// (called from the lib.rs per-frame pump when a `Frame{peer,text}` parses as
/// one). Native mirror of web `handleP2pGroupObj`. Returns true if the frame was
/// a (well-formed) p2p_group_obj we consumed — true even when dropped for a
/// legitimate reason (dup, wrong group, not a member, no key) so the caller does
/// NOT fall back to the inc-1 debug-line behavior; false only if the frame isn't
/// a p2p_group_obj at all.
///
/// SECURITY (the audit-critical path): the submission is UNTRUSTED. We
///   1. require `type == "p2p_group_obj"` with a `submission` object,
///   2. `verify_submission_json` — REJECT unless the ML-DSA signature verifies
///      over the canonical bytes (the same check the relay runs); a forged or
///      tampered object returns None here and is dropped,
///   3. dedup by the LOCALLY-recomputed object_id (never the wire id),
///   4. require object_type == "group_msg_v1" AND references[0] == active group,
///   5. gate author ∈ roster (author_fp must be a key in p2p_group_fp_to_key),
///   6. decrypt under the active epoch key; drop if absent/mismatch (the poll
///      backfills the full multi-epoch history).
/// Only after ALL of these do we render + mark the id seen.
#[cfg(feature = "native")]
pub(crate) fn handle_p2p_group_obj(state: &mut GuiState, _peer: &str, frame_text: &str) -> bool {
    // (0) Is this even a p2p_group_obj frame? If not, signal the caller to keep
    //     its existing behavior (the inc-1 "native p2p test" debug line).
    let frame: serde_json::Value = match serde_json::from_str(frame_text) {
        Ok(v) => v,
        Err(_) => return false,
    };
    if frame.get("type").and_then(|t| t.as_str()) != Some("p2p_group_obj") {
        return false;
    }
    let submission = match frame.get("submission") {
        Some(s) => s,
        None => return true, // malformed p2p_group_obj — consumed (drop)
    };
    let submission_json = submission.to_string();

    // (1+2) Verify the signature. This is the trust boundary — drop on failure.
    let verified = match crate::net::api_v2::verify_submission_json(&submission_json) {
        Some(v) => v,
        None => {
            log::debug!("p2p_group_obj: signature verify FAILED, dropping");
            return true;
        }
    };

    // (4) Only group messages, only for the currently-open group. (Epoch keys
    //     still ride the relay poll; references[0] is the group_id.)
    if verified.object_type != "group_msg_v1" {
        return true;
    }
    if verified.references.first().map(|s| s.as_str()) != Some(state.chat.p2p_group_active_id.as_str())
        || state.chat.p2p_group_active_id.is_empty()
    {
        return true; // for a different/inactive group — ignore
    }

    // (3) Dedup by the locally-recomputed object_id (push or a prior poll).
    if state.chat.p2p_group_seen_obj_ids.contains(&verified.object_id) {
        return true;
    }

    // (5) Membership gate: the author must be in the active roster. fp_to_key's
    //     keys are author fingerprints; its values are the roster pubkey hexes.
    if !state.chat.p2p_group_fp_to_key.contains_key(&verified.author_fp) {
        log::debug!("p2p_group_obj: author not in roster, dropping");
        return true;
    }

    // (6) Decrypt under the active epoch key. If we don't hold the key yet, drop
    //     — the relay poll backfills once the epoch key is fetched. For multi-
    //     epoch correctness the message carries its own epoch; for inc-2 we open
    //     under the active key and drop on mismatch (the poll's full multi-epoch
    //     load reconciles older epochs).
    let epoch_key = match &state.chat.p2p_group_chat_epoch_key {
        Some(k) => k.clone(),
        None => return true,
    };
    let text = match crate::net::group_e2ee::open_group_msg(&verified.payload, &epoch_key) {
        Ok(t) => t,
        Err(e) => {
            // Wrong epoch key (e.g. a re-key the poll hasn't applied) → drop.
            log::debug!("p2p_group_obj: decrypt failed (epoch mismatch?), dropping: {e}");
            return true;
        }
    };

    // Passed every gate — render it. Resolve sender from the roster exactly like
    // replace_p2p_messages does (fp → name / pubkey hex), and use the standard
    // "HH:MM UTC" formatter so the timestamp matches the poll-rendered copy.
    state.chat.p2p_group_seen_obj_ids.insert(verified.object_id.clone());

    let my_key = state.profile.profile_public_key.clone();
    let is_me = verified.author_pubkey_hex == my_key;
    let sender_key = if is_me {
        my_key.clone()
    } else {
        state
            .chat.p2p_group_fp_to_key
            .get(&verified.author_fp)
            .cloned()
            .unwrap_or_else(|| verified.author_pubkey_hex.clone())
    };
    let sender_name = if is_me {
        if !state.profile.user_name.is_empty() { state.profile.user_name.clone() } else { humanity_core::i18n::t("chat_find.you").to_string() }
    } else {
        state
            .chat.p2p_group_fp_to_name
            .get(&verified.author_fp)
            .cloned()
            .unwrap_or_else(|| {
                format!("{}…", humanity_core::text::prefix(&verified.author_fp, 12))
            })
    };
    let created_ms = verified.created_at.max(0) as u64;
    let channel = format!("p2pgroup:{}", state.chat.p2p_group_active_id);
    state.chat.chat_messages.push(ChatMessage {
        sender_name,
        sender_key,
        content: text,
        timestamp: format_timestamp(created_ms),
        timestamp_ms: created_ms,
        channel,
        server: norm_server_url(&state.servers.server_url),
        group_object_id: verified.object_id.clone(), // a report to the creator names it (10j)
        ..Default::default()
    });
    state.chat.chat_messages.sort_by_key(|m| m.timestamp_ms);
    crate::gui::pages::chat::room_history::trim(&mut state.chat, 400); // the bound, sparing the room read back (BUG-552)
    true
}
