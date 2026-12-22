//! Broadcast and state-update helper functions extracted from relay.rs.
//! These functions push state changes to connected WebSocket clients.

use std::sync::Arc;

use crate::relay::relay::{
    CategoryInfo, ChannelInfo, PeerInfo, RelayMessage, RelayState,
    TaskData, UserInfo, VoiceChannelData, VoiceRoomParticipant,
};

/// Broadcast updated channel list (with categories) to all clients.
pub fn broadcast_channel_list(state: &Arc<RelayState>) {
    let infos = build_channel_list(&state.db);
    let categories: Vec<CategoryInfo> = state.db.list_categories().unwrap_or_default().into_iter()
        .map(|(id, name, pos)| CategoryInfo { id, name, position: pos }).collect();
    let _ = state.broadcast_tx.send(RelayMessage::ChannelList { channels: infos, categories: Some(categories) });
}

/// This person's own line limit as a `my_limits` message: their role's `max_chars`, the first check
/// a chat line meets (2026-10-24). Sent on sign-in (relay.rs) and by the two below.
pub fn line_limit_message(state: &RelayState, key: &str) -> RelayMessage {
    let role = state.db.get_role(key).unwrap_or_default();
    RelayMessage::MyLimits { to: key.to_string(), max_chars: state.db.role_def(&role).max_chars }
}

/// Tells this person their line limit now, after their role changed: a page that counted against
/// the old one would otherwise refuse (or flag) a line the server would take, until a reload.
pub fn send_line_limit(state: &RelayState, key: &str) {
    let _ = state.broadcast_tx.send(line_limit_message(state, key));
}

/// Tells everyone connected who holds `role_id` their line limit, after that role was saved or
/// deleted (a deleted role's holders fall back to the default role's limit).
pub async fn send_line_limits_for_role(state: &Arc<RelayState>, role_id: &str) {
    let keys: Vec<String> = state.peers.read().await.keys().cloned().collect();
    for key in keys {
        if state.db.get_role(&key).unwrap_or_default() == role_id {
            send_line_limit(state, &key);
        }
    }
}

/// Build the task list with comment counts (helper).
pub fn build_task_list(db: &crate::relay::storage::Storage) -> Vec<TaskData> {
    let tasks = db.list_tasks().unwrap_or_default();
    let counts = db.get_task_comment_counts().unwrap_or_default();
    tasks.into_iter().map(|t| TaskData {
        id: t.id, title: t.title, description: t.description, status: t.status,
        priority: t.priority, assignee: t.assignee, created_by: t.created_by,
        created_at: t.created_at, updated_at: t.updated_at, position: t.position,
        labels: t.labels, comment_count: *counts.get(&t.id).unwrap_or(&0),
        project: t.project,
    }).collect()
}

/// Build ChannelInfo list with category data from the database. As of
/// v0.192.0 this includes `voice_enabled` so the client can persist the
/// admin-toggled state across restarts (operator bug 2026-05-08: voice
/// re-enabled itself on app restart).
pub fn build_channel_list(db: &crate::relay::storage::Storage) -> Vec<ChannelInfo> {
    let categories = db.list_categories().unwrap_or_default();
    let cat_map: std::collections::HashMap<i64, String> = categories.into_iter().map(|(id, name, _)| (id, name)).collect();
    let channels = db.list_channels_with_categories_and_voice().unwrap_or_default();
    channels.into_iter().map(|(id, name, desc, (read, post), cat_id, voice_enabled)| {
        let cat_name = cat_id.and_then(|cid| cat_map.get(&cid).cloned());
        let federated = db.is_channel_federated(&id).unwrap_or(false);
        let local_only = db.is_channel_local_only(&id).unwrap_or(false);
        let max_chars = db.channel_max_chars(&id);
        ChannelInfo {
            id,
            name,
            description: desc,
            read_level: read.as_str().to_string(),
            post_level: humanity_protocol::chat_access::normalized_post(read, post).as_str().to_string(),
            category_id: cat_id,
            category_name: cat_name,
            federated,
            voice_enabled,
            local_only,
            max_chars,
        }
    }).collect()
}

// The relay checks no person's or server's Ed25519 signature (2026-11-28): every person's request
// is a Dilithium3 signed request (`crate::relay::signed_request::check`), every chat line and every
// server's words are the Dilithium3 check below. (Its one Ed25519 check left is half of the
// release signature's hybrid, `POST /api/release-signature`, front_door.rs, where both halves must
// verify.) The Ed25519 verifier that stood here ("H-1") had had no caller outside one test since
// the full-PQ cutover (v0.266 moved api.rs's routes to Dilithium3, 2026-09-06 the server
// identity), and was removed with that test's line.

/// Verify a Dilithium3 (ML-DSA-65) signature over `content\ntimestamp`: a CHAT
/// MESSAGE's shape, and the words servers sign to each other (federation). Never
/// a person's REQUEST: those are signed over `hum/request/v2\n{audience}\n{purpose}\n{timestamp}`
/// and checked by `crate::relay::signed_request` (2026-11-20), because a request
/// signed in this shape was a chat line, and a chat line was a credential.
/// `dilithium_pub_hex` = 1952-byte ML-DSA-65 key hex (from
/// registered_names.dilithium_public); `sig_hex` = 3309-byte sig hex.
pub fn verify_dilithium_signature(dilithium_pub_hex: &str, content: &str, timestamp: u64, sig_hex: &str) -> bool {
    let Ok(pk) = hex::decode(dilithium_pub_hex) else { return false };
    let Ok(sig) = hex::decode(sig_hex) else { return false };
    let message = format!("{}\n{}", content, timestamp);
    humanity_protocol::pq_crypto::verify_dilithium(&pk, message.as_bytes(), &sig).is_ok()
}

/// Generic Dilithium3 verify for raw message bytes + base64 sig.
/// Used by Inc3b identify proof-of-possession (the preimage is a
/// domain-separated string, not chat's `content\ntimestamp` shape).
/// `dilithium_pub_hex` = 1952-byte ML-DSA-65 key hex; `sig_b64` =
/// base64 of the 3309-byte Dilithium signature. Returns false on any
/// decode or verify failure.
pub fn verify_dilithium_b64(dilithium_pub_hex: &str, message: &[u8], sig_b64: &str) -> bool {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let Ok(pk) = hex::decode(dilithium_pub_hex) else { return false };
    let Ok(sig) = B64.decode(sig_b64.trim()) else { return false };
    humanity_protocol::pq_crypto::verify_dilithium(&pk, message, &sig).is_ok()
}

#[cfg(test)]
mod inc3b_tests {
    use super::*;
    use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
    use base64::{engine::general_purpose::STANDARD as B64, Engine};

    /// Round-trip: sign a domain-separated identify preimage with a
    /// seed-derived Dilithium key, base64 the sig, verify_dilithium_b64
    /// accepts it — and rejects tampered preimage / wrong key / corrupt
    /// sig. This is the EXACT path the relay uses for Inc3b.
    #[test]
    fn identify_challenge_sign_verify_roundtrip() {
        let seed = [11u8; 32];
        let dil_seed = derive_dilithium_seed(&seed);
        let kp = DilithiumKeypair::from_seed(&dil_seed);
        let pk_hex = hex::encode(kp.public_key());
        let preimage = b"hum/identify/v1\nabc123def456\ndeadbeefcafe";
        let sig_b64 = B64.encode(&kp.sign(preimage));

        // Happy path.
        assert!(verify_dilithium_b64(&pk_hex, preimage, &sig_b64));

        // Tampered preimage → reject.
        assert!(!verify_dilithium_b64(&pk_hex, b"tampered preimage", &sig_b64));

        // Wrong key → reject.
        let other = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[22u8; 32]));
        let other_hex = hex::encode(other.public_key());
        assert!(!verify_dilithium_b64(&other_hex, preimage, &sig_b64));

        // Corrupt sig (single byte flipped) → reject.
        let mut bad = kp.sign(preimage);
        bad[0] ^= 0xFF;
        let bad_b64 = B64.encode(&bad);
        assert!(!verify_dilithium_b64(&pk_hex, preimage, &bad_b64));

        // Garbage base64 → reject (not panic).
        assert!(!verify_dilithium_b64(&pk_hex, preimage, "not~valid~base64!"));
    }
}

/// Maximum tolerated drift for inbound timestamped messages.
/// 5 minutes matches the existing `/api/vault/sync` freshness window.
/// Any inbound message with a timestamp outside `[now - MAX, now + MAX]`
/// is a replay (or clock skew so bad it's indistinguishable). Reject.
pub const MAX_TIMESTAMP_SKEW_MS: u64 = 5 * 60 * 1000;

/// Returns true iff the given millisecond timestamp is within the
/// freshness window. Used by federation hello / federated chat / profile
/// gossip to defeat replay attacks. (Security audit 2026-05-03 H2.)
pub fn is_timestamp_fresh(message_ts_ms: u64) -> bool {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let too_old    = now_ms.saturating_sub(message_ts_ms) > MAX_TIMESTAMP_SKEW_MS;
    let too_future = message_ts_ms.saturating_sub(now_ms) > MAX_TIMESTAMP_SKEW_MS;
    !too_old && !too_future
}

#[cfg(test)]
mod freshness_tests {
    use super::*;

    fn now_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
    }

    #[test] fn fresh_now_is_accepted() { assert!(is_timestamp_fresh(now_ms())); }
    #[test] fn fresh_one_minute_ago_is_accepted() { assert!(is_timestamp_fresh(now_ms() - 60_000)); }
    #[test] fn stale_one_hour_ago_is_rejected() { assert!(!is_timestamp_fresh(now_ms() - 60 * 60_000)); }
    #[test] fn future_ten_min_ahead_is_rejected() { assert!(!is_timestamp_fresh(now_ms() + 10 * 60_000)); }
    #[test] fn epoch_zero_is_rejected() { assert!(!is_timestamp_fresh(0)); }
}

/// Broadcast an updated peer list to all connected clients.
/// WHY: After role changes (verify, mod, etc.) clients need fresh data for badges.
pub async fn broadcast_peer_list(state: &Arc<RelayState>) {
    let peers_raw: Vec<crate::relay::relay::Peer> = state
        .peers
        .read()
        .await
        .values()
        .cloned()
        .collect();
    let statuses = state.user_statuses.read().await;
    let peers: Vec<PeerInfo> = peers_raw.into_iter()
        .map(|p| {
            let role = state.db.get_role(&p.public_key_hex).unwrap_or_default();
            let name_lower = p.display_name.as_ref().map(|n| n.to_lowercase()).unwrap_or_default();
            let (user_status, user_status_text) = statuses.get(&name_lower).cloned().unwrap_or(("online".to_string(), String::new()));
            let key_card_at = state.db.key_card_at(&p.public_key_hex);
            PeerInfo {
                public_key: p.public_key_hex.clone(),
                display_name: p.display_name.clone(),
                role,
                upload_token: None,
                status: user_status,
                status_text: user_status_text,
                key_card_at,
                upload_limit_mb: None,
                private_limit_mb: None,
                private_held_limit_mb: None,
            }
        })
        .collect();
    drop(statuses);
    // Every socket gets this one message, so the presence-hidden people in it are named here and
    // the send loop takes them out of each copy but their own (BUG-278, live_conns.rs `for_socket`).
    let hidden = state.db.hidden_presence_keys();
    let hidden_keys = peers.iter().filter(|p| hidden.contains(&p.public_key)).map(|p| p.public_key.clone()).collect();
    let _ = state.broadcast_tx.send(RelayMessage::PeerList { peers, server_version: None, hidden_keys });
}

/// Broadcast the full user list (online + offline) to all connected clients.
pub async fn broadcast_full_user_list(state: &Arc<RelayState>) {
    if let Ok(all_users) = state.db.list_all_users_with_keys() {
        let online_names: std::collections::HashSet<String> = state
            .peers
            .read()
            .await
            .values()
            .filter_map(|p| p.display_name.clone())
            .map(|n| n.to_lowercase())
            .collect();

        // Presence privacy (2026-08-23): hidden members stay LISTED (so
        // friends can find them and fetch their key card) but are
        // masked as offline with no status — their real presence never
        // leaves the server.
        let hidden = state.db.hidden_presence_keys();
        let statuses = state.user_statuses.read().await;
        let lives = state.db.live_times().unwrap_or_default(); // the "live" badges (2026-11-29)
        let users: Vec<UserInfo> = all_users
            .into_iter()
            .map(|(name, first_key, role, key_count)| {
                let masked = hidden.contains(&first_key);
                // Bot accounts (bot_ prefix keys) are always shown as online.
                let online = !masked
                    && (first_key.starts_with("bot_") || online_names.contains(&name.to_lowercase()));
                let (user_status, user_status_text) = if masked {
                    ("offline".to_string(), String::new())
                } else {
                    statuses.get(&name.to_lowercase()).cloned().unwrap_or(("online".to_string(), String::new()))
                };
                let key_card_at = state.db.key_card_at(&first_key);
                let live = lives.get(&name.to_lowercase()).copied();
                UserInfo { name, public_key: first_key, role, online, key_count, status: user_status, status_text: user_status_text, key_card_at, live }
            })
            .collect();
        drop(statuses);

        let _ = state.broadcast_tx.send(RelayMessage::FullUserList { users });
    }
}

/// Handle moderation commands. Returns a status message for the caller.
pub async fn handle_mod_command(
    state: &Arc<RelayState>,
    cmd: &str,
    caller_role: &str,
    target_name: &str,
    caller_key: &str,
) -> String {
    // Resolve target name → public key(s).
    let target_keys = match state.db.keys_for_name(target_name) {
        Ok(keys) if !keys.is_empty() => keys,
        _ => return format!("User '{}' not found.", target_name),
    };

    // The owner counts as an admin, and "moderator" as "mod" (BUG-332's sweep).
    let is_admin = crate::relay::handlers::msg_handlers::is_admin_role(caller_role);
    let is_mod = crate::relay::handlers::msg_handlers::is_staff_role(caller_role);

    // ── The two guards the button path has had since v0.247 ──
    //
    // There are two ways to moderate: this one (a slash command typed in chat)
    // and `mod_action` (the buttons in the profile modal). The button path
    // refuses self-targeting and refuses a non-admin acting on an admin. This
    // path had NEITHER, and its caller_key parameter was prefixed with an
    // underscore to say so, so a moderator could /kick or /mute an admin, and
    // could kick themselves, simply by typing instead of clicking. Two doors
    // into the same room, one of them unlocked.
    //
    // Same checks, same order, same wording as msg_handlers::handle_mod_action,
    // deliberately: divergence between these two paths is the bug being fixed,
    // so a future edit to one should read strangely if it is not made to both.
    if matches!(cmd, "/kick" | "/ban" | "/mute") && target_keys.iter().any(|k| k == caller_key) {
        // An admin locking themselves out is the sharper edge here: a self-ban
        // leaves role='admin' in place, so the zero-admins claim code never
        // mints and there is no in-app way back.
        return format!("You can't {} yourself.", cmd.trim_start_matches('/'));
    }
    if let Some(why) = crate::relay::handlers::owner::refuse_if_owner(state, &target_keys, cmd) {
        return why;
    }
    if !is_admin {
        let touches_protected = target_keys.iter().any(|k| crate::relay::handlers::msg_handlers::is_admin_role(&state.db.get_role(k).unwrap_or_default()));
        if touches_protected {
            return "Only an admin can act on another admin.".to_string();
        }
    }

    match cmd {
        "/kick" => {
            if !is_mod { return "You need moderator permissions.".to_string(); }
            // Mark keys as kicked so their WebSocket loops will close.
            {
                let mut kicked = state.kicked_keys.write().await;
                for key in &target_keys {
                    kicked.insert(key.clone());
                }
            }
            // Disconnect all sessions for this name by broadcasting a kick.
            let kick_msg = RelayMessage::System {
                message: format!("{} was kicked.", target_name),
            };
            let _ = state.broadcast_tx.send(kick_msg);
            // Remove from connected peers.
            let mut peers = state.peers.write().await;
            for key in &target_keys {
                peers.remove(key);
            }
            format!("Kicked {}.", target_name)
        }
        "/ban" => {
            if !is_admin { return "Only admins can ban users.".to_string(); }
            for key in &target_keys {
                // ban_user (not set_banned) so the name lands in the
                // banned_keys table for the admin "Banned users" panel.
                if let Err(e) = state.db.ban_user(key, target_name) {
                    tracing::error!("Failed to ban: {e}");
                }
                // Honoured in the rooms this server shares with linked servers (federation_log.rs).
                crate::relay::handlers::federation_log::after_ban(state, key, target_name, true).await;
            }
            // Mark keys as kicked so their WebSocket loops will close.
            {
                let mut kicked = state.kicked_keys.write().await;
                for key in &target_keys {
                    kicked.insert(key.clone());
                }
            }
            // Also kick them.
            let mut peers = state.peers.write().await;
            for key in &target_keys {
                peers.remove(key);
            }
            let ban_msg = RelayMessage::System {
                message: format!("{} was banned.", target_name),
            };
            let _ = state.broadcast_tx.send(ban_msg);
            format!("Banned {}.", target_name)
        }
        "/unban" => {
            if !is_admin { return "Only admins can unban users.".to_string(); }
            for key in &target_keys {
                if let Err(e) = state.db.set_banned(key, false) {
                    tracing::error!("Failed to unban: {e}");
                }
                crate::relay::handlers::federation_log::after_ban(state, key, "", false).await;
            }
            format!("Unbanned {}.", target_name)
        }
        "/mod" => {
            if !is_admin { return "Only admins can assign moderators.".to_string(); }
            for key in &target_keys {
                if let Err(e) = state.db.set_role(key, "mod") {
                    tracing::error!("Failed to set mod: {e}");
                }
                send_line_limit(state, key);
            }
            format!("{} is now a moderator.", target_name)
        }
        "/unmod" => {
            if !is_admin { return "Only admins can remove moderators.".to_string(); }
            for key in &target_keys {
                if let Err(e) = state.db.set_role(key, "user") {
                    tracing::error!("Failed to unmod: {e}");
                }
                send_line_limit(state, key);
            }
            format!("{} is no longer a moderator.", target_name)
        }
        "/mute" => {
            if !is_mod { return "You need moderator permissions.".to_string(); }
            for key in &target_keys {
                // mute_user (NOT set_role "muted") — keeps the user's
                // real role intact so unmute restores them exactly.
                if let Err(e) = state.db.mute_user(key, target_name) {
                    tracing::error!("Failed to mute: {e}");
                }
            }
            format!("{} has been muted.", target_name)
        }
        "/unmute" => {
            if !is_mod { return "You need moderator permissions.".to_string(); }
            for key in &target_keys {
                // unmute_user clears the muted_members row AND any legacy
                // role='muted' (old destructive /mute) — see channels.rs.
                if let Err(e) = state.db.unmute_user(key) {
                    tracing::error!("Failed to unmute: {e}");
                }
            }
            format!("{} has been unmuted.", target_name)
        }
        _ => "Unknown moderation command.".to_string(),
    }
}

/// A moderation command typed in chat (`/kick`, `/ban`, `/unban`, `/mod`, `/unmod`, `/mute` or
/// `/unmute`, then a name) from `me`: run it ([`handle_mod_command`]), put it in the admin log, tell
/// `me` what happened, and send the lists again. Moved out of relay.rs's chat arm on 2026-12-17 so
/// the log has a test (BUG-535, GitHub issue 5): the typed commands never reached the admin log, so
/// a moderator could ban someone and the log showed nothing. The row is the one the action registry
/// writes for the same action (admin/members.rs `log_moderation`).
pub async fn mod_command(state: &Arc<RelayState>, me: &str, cmd: &str, target_name: &str) {
    if target_name.is_empty() {
        let _ = state.broadcast_tx.send(RelayMessage::Private { to: me.to_string(), message: format!("Usage: {cmd} <name>") });
        return;
    }
    let role = state.db.get_role(me).unwrap_or_default();
    let answer = handle_mod_command(state, cmd, &role, target_name, me).await;
    crate::relay::admin::members::log_moderation(state, me, cmd, !crate::relay::admin::members::is_refusal(&answer));
    let _ = state.broadcast_tx.send(RelayMessage::Private { to: me.to_string(), message: answer });
    // The peer and user lists again, after a role or status changed.
    broadcast_peer_list(state).await;
    broadcast_full_user_list(state).await;
}

/// Build the voice channel list message (persistent channels + active participants).
pub async fn build_voice_channel_list_msg(state: &Arc<RelayState>) -> RelayMessage {
    // Voice is per TEXT channel (the voice_enabled flag), v0.493. Report every
    // voice-enabled channel keyed by its string id, with its live roster from the
    // in-memory voice_rooms (empty if no one is connected). Sending all of them
    // (not just active ones) lets clients clear a roster when the last leaves.
    let text_channels = state.db.list_channels_with_categories_and_voice().unwrap_or_default();
    let rooms = state.voice_rooms.read().await;
    let channels: Vec<VoiceChannelData> = text_channels
        .into_iter()
        .filter(|(_, _, _, _, _, voice_enabled)| *voice_enabled)
        .map(|(id, name, _desc, _ro, _cat, _ve)| {
            let participants = rooms
                .get(&id)
                .map(|r| {
                    r.participants
                        .iter()
                        .map(|(k, n)| VoiceRoomParticipant {
                            public_key: k.clone(),
                            display_name: n.clone(),
                            muted: false,
                        })
                        .collect()
                })
                .unwrap_or_default();
            VoiceChannelData { id, name, participants }
        })
        .collect();
    drop(rooms);
    RelayMessage::VoiceChannelList { channels }
}

/// Broadcast persistent voice channel list to all connected clients.
pub async fn broadcast_voice_channel_list(state: &Arc<RelayState>) {
    let msg = build_voice_channel_list_msg(state).await;
    let _ = state.broadcast_tx.send(msg);
}

/// Remove a user from any voice room they're in.
pub async fn leave_voice_room(state: &Arc<RelayState>, key: &str) {
    let mut rooms = state.voice_rooms.write().await;
    let mut empty_rooms = Vec::new();
    for (rid, room) in rooms.iter_mut() {
        room.participants.retain(|(k, _)| k != key);
        if room.participants.is_empty() {
            empty_rooms.push(rid.clone());
        }
    }
    // Remove empty in-memory rooms but keep channels in DB.
    for rid in empty_rooms {
        rooms.remove(&rid);
    }
    drop(rooms);
    broadcast_voice_channel_list(state).await;
}

// NOTE: send_dm_list_update was deleted in the sealed-sender DM cutover
// (2026-08-23) — the relay no longer holds any DM conversation data to
// list. Clients build their own conversation lists from their decrypted
// local history stores.

#[cfg(test)]
mod mod_command_guard_tests {
    use super::*;
    use crate::relay::storage::Storage;

    fn fresh_state() -> Arc<RelayState> {
        let db = Storage::open_temp("modcmd");
        Arc::new(RelayState::new(db))
    }

    fn block<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    /// The divergence this guard closes: the button path (mod_action) has
    /// refused self-targeting since v0.247, the typed path never did. A
    /// moderator could kick themselves, and an admin could /ban themselves,
    /// which is the unrecoverable one: a self-ban leaves role='admin' in place,
    /// so the zero-admins claim code never mints and there is no way back in.
    #[test]
    fn a_moderator_cannot_target_themselves() {
        let st = fresh_state();
        st.db.register_name("Mod", "mod_key").unwrap();
        st.db.set_role("mod_key", "mod").unwrap();

        for cmd in ["/kick", "/ban", "/mute"] {
            let out = block(handle_mod_command(&st, cmd, "admin", "Mod", "mod_key"));
            assert!(
                out.contains("yourself"),
                "{cmd} on self must be refused, got: {out}"
            );
        }
        assert!(
            !st.db.is_banned("mod_key").unwrap_or(false),
            "a refused self-ban must not have landed anyway"
        );
    }

    /// Targeting SOMEONE ELSE still works, so the guard did not simply break
    /// moderation. Without this the test above passes on a handler that
    /// refuses everything.
    #[test]
    fn targeting_another_member_still_works() {
        let st = fresh_state();
        st.db.register_name("Mod", "mod_key").unwrap();
        st.db.set_role("mod_key", "mod").unwrap();
        st.db.register_name("Member", "member_key").unwrap();

        let out = block(handle_mod_command(&st, "/mute", "mod", "Member", "mod_key"));
        assert!(!out.contains("yourself"), "unexpected self-guard: {out}");
        assert!(
            st.db.is_muted("member_key").unwrap_or(false),
            "the mute must actually have been applied, got: {out}"
        );
    }

    /// A moderator may not act on an admin from the typed path either. The
    /// button path has refused this since v0.247; this one accepted it.
    #[test]
    fn a_moderator_cannot_act_on_an_admin() {
        let st = fresh_state();
        st.db.register_name("Mod", "mod_key").unwrap();
        st.db.set_role("mod_key", "mod").unwrap();
        st.db.register_name("Boss", "boss_key").unwrap();
        st.db.set_role("boss_key", "admin").unwrap();

        let out = block(handle_mod_command(&st, "/mute", "mod", "Boss", "mod_key"));
        assert!(
            out.contains("Only an admin"),
            "a mod muting an admin must be refused, got: {out}"
        );
        assert!(
            !st.db.is_muted("boss_key").unwrap_or(false),
            "and the mute must not have landed"
        );

        // An ADMIN acting on another admin is still allowed: the guard is about
        // privilege, not about admins being untouchable.
        let out = block(handle_mod_command(&st, "/mute", "admin", "Boss", "other_admin"));
        assert!(!out.contains("Only an admin"), "admin-on-admin must pass: {out}");
        assert!(st.db.is_muted("boss_key").unwrap_or(false), "and must apply");
    }

    /// The name-only path resolves to EVERY key registered under that name, so
    /// a second device cannot be used to slip past either guard.
    #[test]
    fn guards_cover_every_key_registered_to_the_name() {
        let st = fresh_state();
        st.db.register_name("Boss", "boss_phone").unwrap();
        st.db.register_name("Boss", "boss_laptop").unwrap();
        st.db.set_role("boss_laptop", "admin").unwrap();
        st.db.register_name("Mod", "mod_key").unwrap();

        // Only ONE of Boss's keys is the admin one; the guard must still fire.
        let out = block(handle_mod_command(&st, "/kick", "mod", "Boss", "mod_key"));
        assert!(
            out.contains("Only an admin"),
            "one admin registration under the name must protect the name, got: {out}"
        );
    }
}
