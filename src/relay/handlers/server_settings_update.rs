//! Server settings, the admin update (v0.200.0): `server_settings_update` from Server
//! Settings > ADMIN. Each field is optional; a missing field keeps its current value.
//! Admin-only; on success the expiry pass runs at once (a lowered erase window or cap
//! holds right away, storage/expiry.rs) and the new `server_settings_state` goes to
//! every client.
//! The shared world's clock speed (`world_time_scale`) also reaches the running
//! world and every connected game from here, with no restart (`set_world_clock`),
//! and so does the fleet's supply (`fleet_supply_mode`, fleet_ledger.rs
//! `set_fleet_supply`), and the shared world's gameplay rules (`gameplay_rules`,
//! gameplay_rules.rs `announce`).
//!
//! Its own file because relay.rs is held to a line budget (tests/file_size_ratchet.rs).

use crate::relay::relay::{RelayMessage, RelayState};
use std::sync::Arc;

/// Run the shared world's clock at `scale` game seconds per real second from
/// now on, and tell every connected game at once with a `game_time_sync`, so
/// nobody keeps the old pace until the next 5-second word (relay/mod.rs).
/// The clock keeps its date; only how fast it runs changes. Nothing is sent
/// when the speed is unchanged, or on a server with the game switched off.
pub async fn set_world_clock(state: &Arc<RelayState>, scale: f64) {
    let sync = {
        let mut world = state.game_world.write().await;
        if world.time_scale == scale {
            return;
        }
        if world.run_clock_at(scale) {
            super::ship_air_events::announce(state, &world);
        }
        world.time_sync_json()
    };
    tracing::info!("Shared world clock now runs at {scale}x");
    if state.features.enabled(crate::relay::features::Feature::Game) {
        let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__game__:{sync}") });
    }
}

/// Put the shared world on the date `day` from now on (everyone in it reads one calendar: the sky, the
/// seasons, the weather and the crops), keep it at once, and tell every connected game.
pub async fn set_world_date(state: &Arc<RelayState>, day: i64) {
    let sync = {
        let mut world = state.game_world.write().await;
        if world.date() == day {
            return;
        }
        world.set_date(day);
        if let Err(e) = world.save_to_db(&state.db) {
            tracing::error!("The shared world's new date could not be kept yet: {e}");
        }
        world.time_sync_json()
    };
    tracing::info!("The shared world is on {} now", humanity_core::civil_date::day_text(day));
    if state.features.enabled(crate::relay::features::Feature::Game) {
        let _ = state.broadcast_tx.send(RelayMessage::System { message: format!("__game__:{sync}") });
    }
}

/// Apply one `server_settings_update` from `my_key` (the relay checks the role here).
pub async fn handle(state: &Arc<RelayState>, my_key: &str, upd: RelayMessage) {
    let state_clone = state;
    let my_key_for_recv = my_key.to_string();
    let RelayMessage::ServerSettingsUpdate {
        max_chars_unverified, max_chars_verified, max_chars_mod, max_chars_admin,
        image_sharing_enabled, file_sharing_enabled, max_upload_mb,
        max_upload_mb_unverified, max_upload_mb_verified,
        max_upload_mb_mod, max_upload_mb_admin,
        voice_channels_enabled, video_streaming_enabled, allowed_file_extensions,
        max_uploads_per_user, max_total_upload_mb,
        max_uploads_per_user_unverified, max_uploads_per_user_verified,
        max_uploads_per_user_mod, max_uploads_per_user_admin,
        require_pq_signatures,
        p2p_distribution_enabled,
        server_description,
        server_name,
        local_channel_enabled,
        dm_mailbox_ttl_days,
        org_mail_ttl_days, door_day_mib,
        message_retention_days,
        erased_accounts_ttl_days, erased_accounts_cap,
        world_time_scale,
        world_date,
        fleet_supply_mode,
        media_visibility, media_budget_mb, media_per_person_mb,
        gameplay_rules,
    } = upd else { return };
    let role = state_clone.db.get_role(&my_key_for_recv).unwrap_or_default();
    if !crate::relay::handlers::msg_handlers::is_admin_role(&role) {
        let private = RelayMessage::Private {
            to: my_key_for_recv.clone(),
            message: "Only admins can update server settings.".to_string(),
        };
        let _ = state_clone.broadcast_tx.send(private);
    } else {
        let mut current = state_clone.db.get_server_settings().unwrap_or_default();
        let rules_before = current.gameplay_rules.clone();
        // Defensive bounds — stop the operator from typing
        // a negative or absurdly large char limit by accident.
        let clamp = |v: i64| v.clamp(1, 1_000_000);
        let clamp_mb = |v: i64| v.clamp(1, 10_000);
        if let Some(v) = max_chars_unverified  { current.max_chars_unverified  = clamp(v); }
        if let Some(v) = max_chars_verified    { current.max_chars_verified    = clamp(v); }
        if let Some(v) = max_chars_mod         { current.max_chars_mod         = clamp(v); }
        if let Some(v) = max_chars_admin       { current.max_chars_admin       = clamp(v); }
        if let Some(v) = image_sharing_enabled { current.image_sharing_enabled = v; }
        if let Some(v) = file_sharing_enabled  { current.file_sharing_enabled  = v; }
        // v0.200 legacy single max_upload_mb — if a v0.200
        // client sends only this field, propagate it to all
        // four per-role columns so behavior matches what
        // the operator presumably intended.
        if let Some(v) = max_upload_mb {
            let v = clamp_mb(v);
            current.max_upload_mb_unverified = v;
            current.max_upload_mb_verified   = v;
            current.max_upload_mb_mod        = v;
            current.max_upload_mb_admin      = v;
        }
        // v0.201 per-role upload caps. Override anything
        // the legacy field above set if both were sent.
        if let Some(v) = max_upload_mb_unverified { current.max_upload_mb_unverified = clamp_mb(v); }
        if let Some(v) = max_upload_mb_verified   { current.max_upload_mb_verified   = clamp_mb(v); }
        if let Some(v) = max_upload_mb_mod        { current.max_upload_mb_mod        = clamp_mb(v); }
        if let Some(v) = max_upload_mb_admin      { current.max_upload_mb_admin      = clamp_mb(v); }
        if let Some(v) = voice_channels_enabled  { current.voice_channels_enabled  = v; }
        if let Some(v) = video_streaming_enabled { current.video_streaming_enabled = v; }
        if let Some(v) = allowed_file_extensions {
            // Light hygiene — lowercase, strip whitespace, drop empties.
            let cleaned: Vec<String> = v.split(',')
                .map(|s| s.trim().to_lowercase())
                .filter(|s| !s.is_empty())
                .collect();
            current.allowed_file_extensions = cleaned.join(",");
        }
        // v0.237 upload-storage limits. Per-user
        // FIFO clamped 1..=1000; total disk cap
        // clamped 1..=1_000_000 MB (1 TB ceiling).
        // v0.237 legacy single FIFO — if an old
        // client sends only this, fan it out to
        // all four per-role columns.
        if let Some(v) = max_uploads_per_user {
            let v = v.clamp(1, 1_000);
            current.max_uploads_per_user_unverified = v;
            current.max_uploads_per_user_verified   = v;
            current.max_uploads_per_user_mod         = v;
            current.max_uploads_per_user_admin       = v;
        }
        if let Some(v) = max_total_upload_mb {
            current.max_total_upload_mb = v.clamp(1, 1_000_000);
        }
        // v0.238 per-role FIFO retention. Override
        // the legacy fan-out if both were sent.
        if let Some(v) = max_uploads_per_user_unverified { current.max_uploads_per_user_unverified = v.clamp(1, 1_000); }
        if let Some(v) = max_uploads_per_user_verified   { current.max_uploads_per_user_verified   = v.clamp(1, 1_000); }
        if let Some(v) = max_uploads_per_user_mod        { current.max_uploads_per_user_mod        = v.clamp(1, 1_000); }
        if let Some(v) = max_uploads_per_user_admin      { current.max_uploads_per_user_admin      = v.clamp(1, 1_000); }
        // PQ Inc 3: hard-enforcement toggle.
        if let Some(v) = require_pq_signatures { current.require_pq_signatures = v; }
        // Server→Services: P2P soft gate.
        if let Some(v) = p2p_distribution_enabled { current.p2p_distribution_enabled = v; }
        // Operator-set server description (launcher detail pane, v0.478).
        // Bounded so a huge paste can't bloat the row.
        if let Some(v) = server_description { current.server_description = v.chars().take(2000).collect(); }
        // Operator-set server name (v0.480). Tighter cap than the description.
        if let Some(v) = server_name { current.server_name = v.chars().take(120).collect(); }
        if let Some(v) = local_channel_enabled {
            let turning_on = v && !current.local_channel_enabled;
            current.local_channel_enabled = v;
            // Re-enabling the guarantee reseeds #local right
            // away if none is left (the boot-time seeding
            // would otherwise wait for a restart).
            if turning_on && !state_clone.db.any_local_only_channel().unwrap_or(false) {
                let _ = state_clone.db.create_channel(
                    "local",
                    "local",
                    Some("This server only. Never bridged to other servers."),
                    "system",
                    humanity_protocol::chat_access::PostLevel::Members,
                );
                let _ = state_clone.db.set_channel_local_only("local", true);
                let _ = state_clone.db.set_channel_position("local", 3);
                crate::relay::handlers::broadcast::broadcast_channel_list(&state_clone);
            }
        }
        // Sealed-sender DM mailbox TTL: clamped to a sane
        // window (1 day floor; a year ceiling — the point
        // of the mailbox is that it is NOT an archive).
        if let Some(v) = dm_mailbox_ttl_days {
            current.dm_mailbox_ttl_days = v.clamp(1, 365);
        }
        // The organisation door (rung 0, handlers/door.rs): door notes' days, and each sender's MiB a day.
        if let Some(v) = org_mail_ttl_days { current.org_mail_ttl_days = v.clamp(1, 365); }
        use crate::relay::storage::DOOR_DAY_MIB_RANGE as DOOR;
        if let Some(v) = door_day_mib { current.door_day_mib = v.clamp(DOOR.0, DOOR.1); }
        // Message retention: 0 = forever, else clamp to a year.
        if let Some(v) = message_retention_days {
            current.message_retention_days = if v <= 0 { 0 } else { v.min(3650) };
        }
        // Erased accounts remembered (BUG-135): held to the ranges the page offers.
        use crate::relay::storage::{ERASED_ACCOUNTS_CAP_RANGE as CAP, ERASED_ACCOUNTS_TTL_DAYS_RANGE as TTL};
        if let Some(v) = erased_accounts_ttl_days { current.erased_accounts_ttl_days = v.clamp(TTL.0, TTL.1); }
        if let Some(v) = erased_accounts_cap { current.erased_accounts_cap = v.clamp(CAP.0, CAP.1); }
        // The shared world's clock speed (2026-10-04), held to the player
        // Time setting's 1..=1000; a value that is not a number changes nothing.
        if let Some(v) = world_time_scale.and_then(crate::relay::storage::clamp_world_time_scale) {
            current.world_time_scale = v;
        }
        // The fleet's supply (2026-10-04): "unlimited" or "stocked"; anything else changes
        // nothing. No ledger is touched by a change.
        if let Some(v) = fleet_supply_mode.as_deref().and_then(crate::relay::storage::fleet_supply_mode_of) {
            current.fleet_supply_mode = v.to_string();
        }
        // The Media page (2026-10-11, relay/files.rs): "public" or "members" (anything else
        // changes nothing), and its two sizes held to 1 MB .. a million MB.
        if let Some(v) = media_visibility.as_deref().and_then(crate::relay::storage::media_visibility_of) {
            current.media_visibility = v.to_string();
        }
        use crate::relay::storage::MEDIA_MB_RANGE as MB;
        if let Some(v) = media_budget_mb { current.media_budget_mb = v.clamp(MB.0, MB.1); }
        if let Some(v) = media_per_person_mb { current.media_per_person_mb = v.clamp(MB.0, MB.1); }
        // The shared world's gameplay rules (2026-11-21): a preset the file lists or Custom;
        // anything else changes nothing (storage/gameplay_rules.rs `checked`).
        if let Some(r) = gameplay_rules.and_then(crate::relay::storage::GameplayRules::checked) {
            current.gameplay_rules = r;
        }
        match state_clone.db.set_server_settings(&current, &my_key_for_recv) {
            Ok(true) => {
                // A lowered window or cap holds at once (storage/expiry.rs), on a blocking thread: the
                // held-copy sweep takes the held folder's lock, which a hide holds across its whole
                // seal (the owner branch's seventh review, L1).
                let sweeper = state_clone.clone();
                if let Err(e) = tokio::task::spawn_blocking(move || sweeper.db.run_expiry_sweeps()).await {
                    tracing::error!("Server settings: the expiry sweeps stopped ({e})");
                }
                // Saved first, then the running world: a restart keeps it.
                set_world_clock(state, current.world_time_scale).await;
                // A word that is no date of the years the sky is right for changes nothing.
                if let Some(day) = world_date.as_deref().and_then(humanity_systems::time::world_date_of) {
                    set_world_date(state, day).await;
                }
                super::fleet_ledger::set_fleet_supply(state, &current.fleet_supply_mode).await;
                super::gameplay_rules::announce(state, &rules_before, &current.gameplay_rules);
                super::gameplay_rules::close_holes(state, &current.gameplay_rules).await;
                // Broadcast new state to everyone (no target: an admin's change).
                let _ = state_clone.broadcast_tx.send(
                    RelayMessage::ServerSettingsState { settings: current, target: None }
                );
                let sys = RelayMessage::System {
                    message: format!("Server settings updated by admin."),
                };
                let _ = state_clone.broadcast_tx.send(sys);
            }
            Ok(false) => {
                let private = RelayMessage::Private {
                    to: my_key_for_recv.clone(),
                    message: "Server settings row missing — relay restart needed.".to_string(),
                };
                let _ = state_clone.broadcast_tx.send(private);
            }
            Err(e) => {
                tracing::error!("server_settings_update failed: {e}");
                let private = RelayMessage::Private {
                    to: my_key_for_recv.clone(),
                    message: format!("Update failed: {e}"),
                };
                let _ = state_clone.broadcast_tx.send(private);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::relay::relay::RelayState;
    use crate::relay::storage::Storage;

    /// A RESTART KEEPS THE ADMIN'S SPEED (review of 2026-10-04, finding 1).
    /// An admin sets the shared world to 24x, the relay restarts, and the
    /// world must come back at 24x, not at the 1x (real time) a new world
    /// starts with. The other tests could not catch this: every test database
    /// is new, so it already says 1, the same as `GameWorld::new()`.
    ///
    /// Seen red 2026-10-04 with the line in `RelayState::new` that reads the
    /// saved speed removed, when a new world started at 72x: "after a restart
    /// the world runs at the saved 24x, left: 72.0, right: 24.0".
    #[test]
    fn a_restart_brings_the_shared_world_back_at_the_saved_speed() {
        let path = humanity_core::test_temp::db("world_clock_restart");
        {
            // The relay before the restart: the admin's Apply saved 24x.
            let db = Storage::open(&path).expect("open test db");
            let mut s = db.get_server_settings().expect("settings row");
            assert_eq!(s.world_time_scale, 1.0, "a new server starts at 1x (real time)");
            s.world_time_scale = 24.0;
            assert!(db.set_server_settings(&s, "test_admin").expect("save"), "the row was updated");
        }
        // The relay after the restart: the same file, a new RelayState.
        let state = RelayState::new(Storage::open(&path).expect("reopen test db"));
        let scale = state.game_world.try_read().expect("nothing else holds the world").time_scale;
        assert_eq!(scale, 24.0, "after a restart the world runs at the saved 24x");
    }

    /// THE MEDIA SETTINGS THROUGH THE UPDATE FRAME (2026-10-11): an admin's
    /// `server_settings_update` sets the page's visibility, budget, share and previews, the sizes
    /// held to 1 MB and up, a visibility that is no visibility changing nothing; a member who is
    /// not an admin changes nothing at all.
    ///
    /// Seen red 2026-10-11 with the `media_budget_mb` line taken out of `handle`: "the admin set
    /// the budget / left: 2048 / right: 4096".
    #[tokio::test]
    async fn an_admins_update_sets_the_media_settings() {
        let state = std::sync::Arc::new(RelayState::new(Storage::open_temp("media_settings_update")));
        state.db.set_role("op", "admin").unwrap();
        let frame = |v: serde_json::Value| serde_json::from_value::<crate::relay::relay::RelayMessage>(v).expect("the frame parses");
        let update = serde_json::json!({ "type": "server_settings_update", "media_visibility": "members", "media_budget_mb": 4096, "media_per_person_mb": 0 });

        super::handle(&state, "member", frame(update.clone())).await;
        let s = state.db.get_server_settings().unwrap();
        assert_eq!((s.media_visibility.as_str(), s.media_budget_mb), ("public", 2048), "a member who is not an admin changed the Files page settings");

        super::handle(&state, "op", frame(update)).await;
        let s = state.db.get_server_settings().unwrap();
        assert_eq!(s.media_visibility, "members");
        assert_eq!(s.media_budget_mb, 4096, "the admin set the budget");
        assert_eq!(s.media_per_person_mb, 1, "a share below 1 MB is held to 1 MB");

        super::handle(&state, "op", frame(serde_json::json!({ "type": "server_settings_update", "media_visibility": "everyone" }))).await;
        assert_eq!(state.db.get_server_settings().unwrap().media_visibility, "members", "not a visibility: nothing changed");
    }
}
