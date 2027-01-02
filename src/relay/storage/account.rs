//! Account data export + erasure (data sovereignty, 2026-08-23).
//!
//! "Your data" should mean it: any member can download everything this
//! server holds about them, and can erase it — self-service, no admin
//! required. The operator directive is that nobody's data leaks without
//! their permission; the strongest enforcement is the user themselves
//! holding the export and the delete button.
//!
//! Export returns a JSON object grouping every row keyed by the caller's
//! identity (key- and name-keyed tables both). Erasure hard-deletes the
//! same set; with `PRAGMA secure_delete=ON` the freed pages are zeroed,
//! and the caller runs a WAL truncate afterwards. Rotating backups hold
//! prior snapshots until they age out (documented in
//! docs/reference/retention_and_deletion_semantics.md).
//!
//! Deliberately NOT deleted:
//! - Other people's copies of public conversation (their clients already
//!   have them; replication makes global recall impossible and we don't
//!   pretend otherwise).
//! - Sealed DM envelopes in OTHER people's mailboxes (they are the
//!   recipient's data, unreadable to anyone else anyway).

use super::Storage;
use rusqlite::params;

impl Storage {
    /// Everything this server stores about `key` / `name`, as JSON.
    pub fn export_account(&self, key: &str, name: &str) -> serde_json::Value {
        let mut out = serde_json::Map::new();
        out.insert("exported_at_unix_ms".into(), serde_json::json!(super::now_millis()));
        out.insert("public_key".into(), serde_json::json!(key));
        out.insert("name".into(), serde_json::json!(name));
        // The plot their home stands on, on each ship of this server: held under their DID,
        // not their key (storage/plots.rs `plot_owner_id`).
        let plot_owner = super::plot_owner_id(key);
        // The fingerprint an earlier erase of this key is remembered under, if one is
        // (storage/erased_accounts.rs, BUG-135).
        let erased_fingerprint = self.erased_account_fingerprint(key);
        // The fingerprint this key's friendship pass withdrawals are kept under
        // (storage/friend_passes.rs, 2026-10-09).
        let withdrawal_fingerprint = self.friend_pass_withdrawal_fingerprint(key);
        // The fingerprint their signed objects and P2P group rows are kept under (hex of
        // BLAKE3(key)[..16], storage/signed_objects.rs `author_fingerprint`).
        let author_fp = super::author_fingerprint(&hex::decode(key).unwrap_or_default());

        self.with_read_conn(|conn| {
            let mut grab = |label: &str, sql: &str, binds: &[&dyn rusqlite::types::ToSql]| {
                let rows: Vec<serde_json::Value> = (|| {
                    let mut stmt = conn.prepare(sql).ok()?;
                    let ncols = stmt.column_count();
                    let names: Vec<String> =
                        (0..ncols).map(|i| stmt.column_name(i).unwrap_or("").to_string()).collect();
                    let collected = stmt
                        .query_map(binds, |row| {
                            let mut obj = serde_json::Map::new();
                            for (i, cn) in names.iter().enumerate() {
                                let v: rusqlite::types::Value = row.get(i)?;
                                let jv = match v {
                                    rusqlite::types::Value::Null => serde_json::Value::Null,
                                    rusqlite::types::Value::Integer(n) => serde_json::json!(n),
                                    rusqlite::types::Value::Real(f) => serde_json::json!(f),
                                    rusqlite::types::Value::Text(s) => serde_json::json!(s),
                                    rusqlite::types::Value::Blob(b) => serde_json::json!(format!("<{} bytes>", b.len())),
                                };
                                obj.insert(cn.clone(), jv);
                            }
                            Ok(serde_json::Value::Object(obj))
                        })
                        .ok()?
                        .filter_map(|r| r.ok())
                        .collect();
                    Some(collected)
                })()
                .unwrap_or_default();
                out.insert(label.to_string(), serde_json::Value::Array(rows));
            };

            grab("registered_names", "SELECT name, public_key, registered_at FROM registered_names WHERE public_key = ?1", &[&key]);
            grab("membership", "SELECT public_key, name, role, joined_at, last_seen, hide_presence FROM server_members WHERE public_key = ?1", &[&key]);
            grab("profile", "SELECT * FROM profiles WHERE name = ?1 COLLATE NOCASE", &[&name]);
            grab("signed_profiles", "SELECT * FROM signed_profiles WHERE public_key = ?1", &[&key]);
            // Their key card (2026-10-22, storage/key_cards.rs): the Kyber768 key their own app
            // signed, which anyone may fetch to seal things to them.
            grab("key_card", "SELECT public_key, kyber_public, signed_at, signature FROM key_cards WHERE public_key = ?1", &[&key]);
            grab("messages_authored", "SELECT id, channel_id, content, timestamp FROM messages WHERE from_key = ?1 ORDER BY timestamp ASC", &[&key]);
            // (follows removed 2026-08-24: the server stores no social
            // graph to export — following lives in the user's own client
            // store.)
            // `user_uploads`, NOT `uploads`. There is no table called `uploads`
            // and there never was: this query named one, `grab` swallowed the
            // prepare error into an empty array, and the export has been telling
            // every user "uploads": [] as though they had none. Real columns
            // per the schema: public_key, filename, uploaded_at, shared,
            // original_name, size_bytes.
            grab("uploads", "SELECT id, filename, original_name, size_bytes, shared, uploaded_at, room FROM user_uploads WHERE public_key = ?1", &[&key]);
            grab("notification_prefs", "SELECT * FROM notification_prefs WHERE public_key = ?1", &[&key]);
            // `project_tasks`, NOT `tasks`. Same phantom-table bug as uploads above.
            grab("tasks_created", "SELECT id, title, description, status, priority, created_by FROM project_tasks WHERE created_by = ?1", &[&key]);
            grab("listings", "SELECT * FROM marketplace_listings WHERE seller_key = ?1", &[&key]);
            grab("reviews_written", "SELECT * FROM listing_reviews WHERE reviewer_key = ?1", &[&key]);
            // The vault blob is the user's own client-encrypted data.
            grab("vault", "SELECT public_key, length(blob) AS blob_bytes, updated_at FROM vault_blobs WHERE public_key = ?1", &[&key]);
            // Sealed mail queued for them (counts only; contents are sealed
            // envelopes their own client decrypts via dm_fetch).
            grab("dm_mailbox_queued", "SELECT COUNT(*) AS envelopes FROM dm_mailbox WHERE to_key = ?1 AND content <> ''", &[&key]);
            // A cleared mailbox keeps one empty marker holding its last number, dated the day it was
            // cleared, until it ages out (storage/dms.rs mailbox_purge, BUG-259).
            grab("dm_mailbox_cleared", "SELECT received_day AS cleared_day, id AS last_number FROM dm_mailbox WHERE to_key = ?1 AND content = ''", &[&key]);
            // The plot their home stands on (ship homes 1b; the third review: it was neither
            // exported nor erased).
            grab("ship_plots", "SELECT world_id, plot_id, assigned_at, last_here_day FROM game_plots WHERE owner_did = ?1", &[&plot_owner]);
            // A home of theirs that went to somebody else while they were away (2026-12-24, storage/homes_away.rs).
            grab("homes_let_go", "SELECT world_id, kind, days FROM homes_let_go WHERE owner_did = ?1", &[&plot_owner]);
            // Who may come into their home (storage/home_guests.rs).
            grab("home_guests", "SELECT world_id, plot_id, who FROM game_home_guests WHERE owner_did = ?1", &[&plot_owner]);
            // The copy of their home that visitors are shown (home_copies.rs).
            grab("home_copies", "SELECT world_id, length(copy) AS copy_bytes FROM game_home_copies WHERE owner_did = ?1", &[&plot_owner]);
            // Where the house stands on their plot (handlers/home_houses.rs).
            grab("house", "SELECT world_id, plot_id, boxes FROM game_houses WHERE owner_did = ?1", &[&plot_owner]);
            // Their bunk, or their place on the emergency transport list (storage/plots.rs).
            grab("ship_waiting", "SELECT world_id, bunk, since FROM game_waiting WHERE owner_did = ?1", &[&plot_owner]);
            // That they ask to be let into the shared world, and where they found the server (storage/asks_in.rs).
            grab("asks_in", "SELECT found, at FROM asks_in WHERE public_key = ?1", &[&key]);
            // The pieces they built in the shared world, on every ship (ship homes increment 5,
            // storage/world_pieces.rs), held under the same DID as the plot. placed_at is Unix ms.
            // "packed": it waits for its home to have a place again (never for whom).
            grab("world_pieces", "SELECT piece_id, world_id, frame, blueprint_id, pos_x, pos_y, pos_z, rot_x, rot_y, rot_z, rot_w, scale_x, scale_y, scale_z, placed_at, state_json, packed_for IS NOT NULL AS packed FROM world_pieces WHERE owner_did = ?1 ORDER BY piece_id ASC", &[&plot_owner]);
            // Their progress in the shared world (their quest, completed quests, XP and
            // reputation there), kept so a returning player resumes (ship homes 1b, round 4 of
            // the review: it was neither exported nor erased).
            grab("game_progress", "SELECT current_quest, completed_quests, xp, reputation, updated_at FROM player_progress WHERE public_key = ?1", &[&key]);
            // Their fleet ledger: what they used from the fleet and gave it (2026-10-04,
            // storage/fleet_ledger.rs), oldest first. Without the row number: it counts every
            // player's lines, so the gaps in one player's numbers would say how much everyone
            // else did in between (the review's finding 8).
            grab("fleet_ledger", "SELECT kind, direction, item_id, quantity, game_time, real_day, give_id, home, adjusted FROM fleet_ledger WHERE public_key = ?1 ORDER BY id ASC", &[&key]);
            // What they put down in the shared world and nobody has yet, and their own list of what they put down and
            // picked up (2026-12-23, storage/lying.rs). It does not say who had it before or after, only to whom one is held
            // out now.
            grab("lying_things", "SELECT item, qty, wear, quality, age_s, x, y, z, since_s, to_key FROM lying_things WHERE owner_key = ?1 ORDER BY since_s ASC", &[&key]);
            grab("thing_moves", "SELECT way, item, qty, wear, quality, age_s, real_day FROM thing_moves WHERE public_key = ?1 ORDER BY real_day ASC", &[&key]);
            // The friendship passes they took back (2026-10-09, storage/friend_passes.rs): the
            // random serials and the day of each, held under a keyed fingerprint of their key,
            // which is computed here to find them. Who a pass was given to is not here, because
            // the server never knew it. The erase below leaves these (they name nobody, and
            // keeping them stops a sign-up with the same key from reviving withdrawn passes), so
            // export is wider than erase here, as the lint allows.
            grab("friend_pass_withdrawals", "SELECT serial, revoked_day FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NULL ORDER BY revoked_day ASC", &[&withdrawal_fingerprint]);
            // The organisation passes they turned off or count someone removed from (2026-12-09,
            // storage/org_rows.rs), labelled apart: each row's kind, its last day, and a removal
            // row's tag (keyed with their own key; it names nobody to anyone else).
            grab("org_pass_withdrawals", "SELECT serial, org, org_until, tag, under_until, revoked_day FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NOT NULL ORDER BY revoked_day ASC", &[&withdrawal_fingerprint]);
            // Who can reach them (2026-10-09, storage/reach.rs): the audience they chose for each
            // kind of contact. A kind with no row is at its default, which is not stored.
            grab("reach_settings", "SELECT kind, audience FROM reach_settings WHERE public_key = ?1 ORDER BY kind ASC", &[&key]);
            // Their block list (2026-12-24, storage/block_lists.rs), sealed as it is held: only
            // their own app can read it.
            grab("block_list", "SELECT data, version FROM block_lists WHERE public_key = ?1", &[&key]);
            // The server's books, when they are its owner and published some (2026-12-22,
            // storage/server_books.rs): the signed version anyone may read.
            grab("server_books", "SELECT published_at, object FROM server_books WHERE author_key = ?1", &[&key]);
            // Recovery through trusted people (2026-10-21, storage/recovery.rs), held under their
            // DID like the plot: the pieces of their setup (its shape and times; the pieces are
            // sealed to their trusted people and the notes to themselves, so the bytes are
            // counted, not shown), the time before which no old setup may come back, and the
            // requests for help that name them, with the answers those hold.
            grab("recovery_pieces", "SELECT set_id, slot, needed, total, set_time, received_at, length(object_json) AS object_bytes FROM recovery_pieces WHERE holder_did = ?1 ORDER BY set_time ASC, slot ASC", &[&plot_owner]);
            grab("recovery_floor", "SELECT floor_ms FROM recovery_floors WHERE holder_did = ?1", &[&plot_owner]);
            grab("recovery_asks", "SELECT code, opened_at, expires_at FROM recovery_asks WHERE holder_did = ?1 ORDER BY opened_at ASC", &[&plot_owner]);
            grab("recovery_answers", "SELECT code, slot, answered_at, length(sealed) AS sealed_bytes FROM recovery_answers WHERE code IN (SELECT code FROM recovery_asks WHERE holder_did = ?1) ORDER BY answered_at ASC", &[&plot_owner]);
            // Their Media page items, their picks of other people's items, and the categories they
            // suggested (2026-10-11, storage/files.rs). The files are in `uploads` above.
            grab("media_items", "SELECT id, upload_filename, title, description, category_id, kind, labels, visibility, featured, size_bytes, views, created_at, from_shelf, licence, project_use, downloads FROM media_items WHERE uploader_key = ?1 ORDER BY id ASC", &[&key]);
            // Their items' other files and covers, and every licence choice they signed, with the
            // signature (Media round 5, 2026-10-12, storage/files_items.rs).
            grab("media_item_files", "SELECT f.id, f.item_id, f.upload_filename, f.role, f.position, f.added_at FROM media_item_files f WHERE f.item_id IN (SELECT id FROM media_items WHERE uploader_key = ?1) ORDER BY f.id ASC", &[&key]);
            grab("media_licence_log", "SELECT item_id, licence, project_use, signed_purpose, signed_body, signed_ts, signature, set_at FROM media_licence_log WHERE set_by = ?1 ORDER BY id ASC", &[&key]);
            grab("media_picks", "SELECT item_id, picked_at FROM media_picks WHERE picker_key = ?1 ORDER BY picked_at ASC", &[&key]);
            grab("media_category_suggestions", "SELECT id, name, note, created_at, state FROM media_category_suggestions WHERE suggester_key = ?1 ORDER BY id ASC", &[&key]);
            // Their uploads still in progress (2026-10-11, storage/upload_sessions.rs): the file's
            // name, its size, and how much of it has arrived. Not the session id, which with any
            // of their upload tokens carries the upload on.
            grab("upload_sessions", "SELECT filename, size, offset, created_at, touched_at FROM upload_sessions WHERE public_key = ?1 ORDER BY created_at ASC", &[&key]);
            // What they used of their upload allowance today and this hour (B3, 2026-10-11,
            // storage/upload_counts.rs), and the Media items they keep on the server as an admin
            // or a moderator (A7): someone else's item, but the keeping is theirs.
            grab("upload_counts", "SELECT span, starts_at, amount FROM upload_counts WHERE public_key = ?1 ORDER BY span ASC", &[&key]);
            grab("media_items_kept", "SELECT id, kept_at FROM media_items WHERE kept_by = ?1 ORDER BY id ASC", &[&key]);
            // That this key erased its account here earlier, while this server still
            // remembers it (BUG-135, 2026-10-04): only the day and the window it is kept for,
            // under a one-way fingerprint of the key. It is listed because it is held about
            // this key. The
            // erase below never deletes it, because the erase is what writes it
            // (handlers/sign_ups.rs `remember_erase`); it goes when the person signs up here
            // again, or when the server's window or cap culls it. So the lint's "everything
            // erased is exported" rule is met in the direction it checks: export is wider.
            grab("erased_here", "SELECT erased_day, ttl_days FROM erased_accounts WHERE fingerprint = ?1", &[&erased_fingerprint]);

            // ── What the erase left behind until BUG-279 (2026-11-07), now erased, and exported ──
            // The website's settings sync (sealed by their own app: the server cannot open it) and
            // the computer details they saved (2026-11-07: neither was exported nor erased).
            grab("settings_sync", "SELECT public_key, data, updated_at FROM user_data WHERE public_key = ?1", &[&key]);
            grab("computer_details", "SELECT profile, updated_at FROM system_profiles WHERE public_key = ?1", &[&key]);
            grab("pinned_copies_of_my_messages", "SELECT channel, content, original_timestamp, pinned_at FROM pinned_messages WHERE from_key = ?1", &[&key]);
            grab("pins_i_made", "SELECT channel, original_timestamp, pinned_at FROM pinned_messages WHERE pinned_by = ?1", &[&key]);
            grab("task_comments", "SELECT id, task_id, content, created_at FROM task_comments WHERE author_key = ?1 ORDER BY id ASC", &[&key]);
            // Their signed objects (profiles, votes, credentials, group objects...), by type and
            // time; the payloads are counted, not shown (a group message is sealed).
            grab("signed_objects", "SELECT object_id, object_type, created_at, length(payload) AS payload_bytes FROM signed_objects WHERE author_fp = ?1 ORDER BY created_at ASC", &[&author_fp]);
            grab("groups_started", "SELECT group_id, name, created_at, disbanded FROM p2p_groups WHERE creator_fp = ?1", &[&author_fp]);
            grab("groups_started_members", "SELECT group_id, member_fp, active, updated_at FROM p2p_group_roster WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            grab("groups_started_invites", "SELECT invite_id, group_id, expires_at, created_at FROM p2p_group_invites WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            grab("groups_started_epochs", "SELECT group_id, epoch, object_id, created_at FROM p2p_group_epochs WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            grab("groups_started_messages", "SELECT object_id, group_id, epoch, created_at FROM p2p_group_messages WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            grab("group_memberships", "SELECT group_id, active, updated_at FROM p2p_group_roster WHERE member_fp = ?1", &[&author_fp]);
            grab("group_messages_sent", "SELECT object_id, group_id, epoch, created_at FROM p2p_group_messages WHERE author_fp = ?1", &[&author_fp]);
            grab("votes", "SELECT vote_object_id, proposal_object_id, choice, cast_at FROM votes WHERE voter_did = ?1", &[&plot_owner]);
            grab("proposals_made", "SELECT proposal_object_id, proposal_type, opens_at, closes_at FROM proposals WHERE proposer_did = ?1", &[&plot_owner]);
            grab("credentials", "SELECT vc_object_id, issuer_did, subject_did, schema_id, issued_at FROM vc_index WHERE subject_did = ?1 OR issuer_did = ?1", &[&plot_owner]);
            grab("trust_score", "SELECT total, computed_at FROM trust_scores WHERE did = ?1", &[&plot_owner]);
            grab("ai_status", "SELECT subject_class, last_updated FROM ai_status WHERE did = ?1", &[&plot_owner]);
            grab("issuer_trust", "SELECT observer_server, trust, good_count, bad_count FROM issuer_trust WHERE issuer_did = ?1", &[&plot_owner]);
            grab("reputation_events_i_caused", "SELECT id, event_type, points, created_at FROM reputation_events WHERE source_key = ?1 ORDER BY id ASC", &[&key]);
            grab("assets", "SELECT id, filename, file_type, category, size_bytes, url, uploaded_at FROM assets WHERE owner_key = ?1", &[&key]);
            grab("projects_owned", "SELECT id, name, created_at FROM projects WHERE owner_key = ?1", &[&key]);
            grab("skills", "SELECT skill_id, reality_xp, fantasy_xp, level, updated_at FROM user_skills WHERE user_key = ?1", &[&key]);
            grab("skill_verifications", "SELECT id, skill_id, note, created_at FROM skill_verifications WHERE to_key = ?1 OR from_key = ?1", &[&key]);
            grab("link_codes", "SELECT name, created_at, expires_at FROM link_codes WHERE created_by = ?1", &[&key]);
            grab("name_release_holds", "SELECT name, until_ms FROM name_release_holds WHERE public_key = ?1", &[&key]);
            grab("invite_codes", "SELECT created_at, expires_at FROM invite_codes WHERE created_by = ?1 OR used_by = ?1", &[&key]);
            grab("rooms_created", "SELECT id, name FROM channels WHERE created_by = ?1", &[&key]);
            grab("voice_rooms_created", "SELECT id, name FROM voice_channels WHERE created_by = ?1", &[&key]);
            grab("seller_rating", "SELECT avg_rating, review_count FROM seller_ratings WHERE seller_key = ?1", &[&key]);
            grab("legacy_peer", "SELECT display_name, last_seen FROM peers WHERE public_key = ?1", &[&key]);
            grab("key_rotations", "SELECT rotated_at FROM key_rotations WHERE old_key = ?1 OR new_key = ?1", &[&key]);

            // ── Things erase deletes but export never offered ──
            // These six were in delete_account() with no matching grab here.
            // That asymmetry is the signature of two hand-maintained lists, and
            // it means the server was erasing data it had never let the user
            // download. tests/account_sql_lint.rs now fails the build if a table
            // is deleted without being exported.
            grab("role", "SELECT public_key, role FROM user_roles WHERE public_key = ?1", &[&key]);
            grab("status", "SELECT name, status, status_text FROM user_status WHERE name = ?1 COLLATE NOCASE", &[&name]);
            grab("friend_codes", "SELECT code, public_key, created_at, expires_at, uses_remaining FROM friend_codes WHERE public_key = ?1", &[&key]);
            grab("push_subscriptions", "SELECT id, endpoint, p256dh, auth, created_at FROM push_subscriptions WHERE public_key = ?1", &[&key]);
            grab("reactions", "SELECT id, target_from, target_timestamp, emoji, channel, created_at FROM reactions WHERE reactor_key = ?1", &[&key]);
            grab("listing_images", "SELECT i.id, i.listing_id, i.url, i.position, i.created_at FROM listing_images i JOIN marketplace_listings l ON l.id = i.listing_id WHERE l.seller_key = ?1", &[&key]);

            // ── Moderation: visible to you, never deletable by you ──
            // (Reputation and bug reports were listed here as never deleted; neither constrains
            // anyone, since nothing reads a reputation but its public leaderboard, so the erase
            // removes them, and leaves a bug report for the admins with the reporter taken out:
            // BUG-279, 2026-11-07.)
            // A sanction whose existence is hidden from the person it constrains
            // is the opaque moderation the Accord objects to, so these ARE
            // exported. None of them is ever deleted: a record that exists to
            // constrain someone cannot be erasable by that someone, or account
            // deletion becomes a way out of a ban. web/pages/rules.html says so
            // in the same words.
            //
            // reporter_key and reputation_events.source_key are deliberately NOT
            // selected in the about-me direction. Handing someone the identity of
            // whoever reported or penalised them is a retaliation vector, and it
            // is the reporter's data, not theirs. Do not "simplify" these to
            // SELECT * later; the omission is the point.
            //
            // Reports ABOUT you are also deliberately absent: the evidence of a
            // direct-message report is the messages you sent the reporter, so it
            // names them, and the person reported is never told who reported them
            // (blocking-and-safe-mode.md 10e). What a report led to (a mute, a ban)
            // is listed here like any other sanction.
            //
            // The reports you FILED (2026-10-09, storage/reports.rs), with the
            // evidence you chose and what became of each. Not the reviewer or their
            // note: those are the staff's, as reporter_key is withheld above.
            // Of somebody in the shared world the reporter knows the code only (handlers/names_shown.rs).
            grab("reports_filed", "SELECT id, CASE WHEN context = 'world' THEN json_extract(evidence, '$[0].who') ELSE target_key END AS target_key, context, reason, note, evidence, created_at, state, decision, decided_at FROM reports_v2 WHERE reporter_key = ?1 ORDER BY id ASC", &[&key]);
            grab("chat_ban", "SELECT public_key, name, banned_at FROM banned_keys WHERE public_key = ?1", &[&key]);
            grab("chat_mute", "SELECT public_key, name, muted_at FROM muted_members WHERE public_key = ?1", &[&key]);
            grab("reputation", "SELECT public_key, score, level, updated_at FROM reputation WHERE public_key = ?1", &[&key]);
            grab("reputation_events_about_me", "SELECT id, event_type, points, reason, created_at FROM reputation_events WHERE public_key = ?1 ORDER BY created_at ASC", &[&key]);
            grab("bug_reports_filed", "SELECT id, title, severity, category, status, votes, created_at FROM bug_reports WHERE reporter_key = ?1 ORDER BY id ASC", &[&key]);
            grab("bug_votes_cast", "SELECT bug_id, voted_at FROM bug_votes WHERE voter_key = ?1", &[&key]);
            Ok(())
        })
        .ok();

        serde_json::Value::Object(out)
    }

    /// Erase this account: every row keyed by `key`/`name`, plus uploaded
    /// files on disk. Returns (table_label, rows_deleted) for the receipt
    /// shown to the user, a failed or deliberately kept table as
    /// `<label>_FAILED`. The registration is kept when a delete by name
    /// fails, and the listings when their images fail, so nothing the erase
    /// leaves is cut off from the key (`erase_left_rows`). The caller
    /// broadcasts roster updates + closes the socket afterwards.
    pub fn delete_account(&self, key: &str, name: &str) -> Vec<(String, usize)> {
        self.delete_account_in(key, name, super::files::Folders::live())
    }

    /// [`Self::delete_account`] with the upload folders named (the public one and the Media
    /// page's members-only one, storage/files.rs `Folders`), so a test can erase files in
    /// folders of its own (2026-10-11) rather than in the checkout's data folder.
    pub fn delete_account_in(&self, key: &str, name: &str, folders: super::files::Folders) -> Vec<(String, usize)> {
        // The floor under the erase handlers' own refusal (handlers/account_erase.rs): the server's
        // owner is never erased, so the owner's role row is never deleted here (the owner review's
        // finding 3, "no write may change an owner row"); the role is handed over first.
        if self.is_owner(key) {
            tracing::error!("Account erase refused at the storage floor: the key holds the owner role");
            return vec![("owner_FAILED".to_string(), 1)];
        }
        // Upload files first (need the rows to find the paths).
        let upload_files: Vec<String> = self
            .with_read_conn(|conn| {
                // This named a table that does not exist, so with_read_conn
                // returned Err, unwrap_or_default() turned it into an empty
                // list, and NO uploaded file was ever removed from disk by
                // "erase everything". files_removed was structurally always 0.
                // user_uploads stores the on-disk filename directly, not a URL.
                let mut stmt = conn.prepare("SELECT filename FROM user_uploads WHERE public_key = ?1")?;
                let v = stmt
                    .query_map(params![key], |r| r.get::<_, String>(0))?
                    .filter_map(|r| r.ok())
                    .collect();
                Ok(v)
            })
            .unwrap_or_default();
        let mut files_removed = 0usize;
        for url in &upload_files {
            // user_uploads.filename is the on-disk name; files live in
            // data/uploads/, or data/media-members/ for a members-only Media
            // item (both are tried). The rsplit is kept so a stored value that
            // happens to carry a path prefix still resolves to its basename.
            if let Some(fname) = url.rsplit('/').next() {
                if folders.delete(fname) {
                    files_removed += 1;
                }
            }
        }

        // The pieces of their uploads still in progress (storage/upload_sessions.rs), from the
        // resumable uploads' folder, or staged by a finish that could not move them back (R4-5);
        // the rows go below with the rest.
        let session_files_removed = self.delete_upload_session_files_in(key, folders);

        let mut receipt: Vec<(String, usize)> = Vec::new();
        receipt.push(("upload_files_removed".to_string(), files_removed));
        receipt.push(("upload_session_files_removed".to_string(), session_files_removed));
        let plot_owner = super::plot_owner_id(key);
        let author_fp = super::author_fingerprint(&hex::decode(key).unwrap_or_default());
        let now_ms = super::now_millis() as i64;
        self.with_conn(|conn| {
            // True when the statement ran (whatever it deleted), false when it failed.
            let mut del = |label: &str, sql: &str, binds: &[&dyn rusqlite::types::ToSql]| -> bool {
                match conn.execute(sql, binds) {
                    Ok(n) => {
                        receipt.push((label.to_string(), n));
                        true
                    }
                    Err(e) => {
                        // A failed statement stays non-fatal (one broken table
                        // must not abandon the rest of an erasure), but it no
                        // longer stays SILENT. Previously this only warned to
                        // the log, and the caller's receipt filters out zero
                        // counts, so "the statement errored", "you had no rows"
                        // and "we never ran it" were indistinguishable to the
                        // user, who was told their data was erased either way.
                        // That is how two DELETEs against tables that do not
                        // exist survived in here unnoticed.
                        tracing::error!("account erase FAILED for {label}: {e}");
                        receipt.push((format!("{label}_FAILED"), 1));
                        false
                    }
                }
            };
            del("messages", "DELETE FROM messages WHERE from_key = ?1", &[&key]);
            del("reactions", "DELETE FROM reactions WHERE reactor_key = ?1", &[&key]);
            del("uploads", "DELETE FROM user_uploads WHERE public_key = ?1", &[&key]);
            del("notification_prefs", "DELETE FROM notification_prefs WHERE public_key = ?1", &[&key]);
            del("vault", "DELETE FROM vault_blobs WHERE public_key = ?1", &[&key]);
            del("dm_mailbox", "DELETE FROM dm_mailbox WHERE to_key = ?1", &[&key]);
            del("push_subscriptions", "DELETE FROM push_subscriptions WHERE public_key = ?1", &[&key]);
            del("signed_profiles", "DELETE FROM signed_profiles WHERE public_key = ?1", &[&key]);
            del("profile_copy_senders", "DELETE FROM fed_people WHERE person = ?1", &[&super::federation_copies::named(key)]);
            // Their key card here (2026-10-22). The copies linked servers keep stay there: a card
            // holds only public keys, and lets people reach them where they still have an account
            // (docs/design/key-cards.md).
            del("key_card", "DELETE FROM key_cards WHERE public_key = ?1", &[&key]);
            // Rows keyed by the NAME, and the listing images (reached through the listings):
            // once the registration and the listings are gone, nothing keyed by the key points
            // at them. So when one of them fails to delete, the erase keeps the registration
            // (or the listings) as well: what was left then stays tied to this key, where
            // `erase_left_rows` sees it and the next erase finds it (review of BUG-135 option 2,
            // second round, finding 6). Both of these run either way (`&`, not `&&`).
            //
            // Every name the key holds, and the one it was given, and only where no other key holds
            // the name (2026-11-29, the second and third critics' reviews): the erase deleted the
            // profile and status of the one name it was given, even while another of the person's
            // devices still held it, and left every other name's, for whoever took that name next.
            let name_rows_went = del(
                "profile",
                "DELETE FROM profiles WHERE (name = ?1 COLLATE NOCASE OR name IN (SELECT name FROM registered_names WHERE public_key = ?2))
                 AND NOT EXISTS (SELECT 1 FROM registered_names r WHERE r.name = profiles.name COLLATE NOCASE AND r.public_key <> ?2)",
                &[&name, &key],
            ) & del(
                "statuses",
                "DELETE FROM user_status WHERE (name = ?1 COLLATE NOCASE OR name IN (SELECT name FROM registered_names WHERE public_key = ?2))
                 AND NOT EXISTS (SELECT 1 FROM registered_names r WHERE r.name = user_status.name COLLATE NOCASE AND r.public_key <> ?2)",
                &[&name, &key],
            );
            del("friend_codes", "DELETE FROM friend_codes WHERE public_key = ?1", &[&key]);
            del("listing_reviews", "DELETE FROM listing_reviews WHERE reviewer_key = ?1", &[&key]);
            let images_went = del("listing_images", "DELETE FROM listing_images WHERE listing_id IN (SELECT id FROM marketplace_listings WHERE seller_key = ?1)", &[&key]);
            if images_went {
                del("listings", "DELETE FROM marketplace_listings WHERE seller_key = ?1", &[&key]);
            }
            del("tasks", "DELETE FROM project_tasks WHERE created_by = ?1", &[&key]);
            del("roles", "DELETE FROM user_roles WHERE public_key = ?1", &[&key]);
            del("membership", "DELETE FROM server_members WHERE public_key = ?1", &[&key]);
            if name_rows_went {
                del("registered_name", "DELETE FROM registered_names WHERE public_key = ?1", &[&key]);
            }
            // The names an admin's /name-release took from them, held from them for a day.
            del("name_release_holds", "DELETE FROM name_release_holds WHERE public_key = ?1", &[&key]);
            // Their plot on the ship goes back for the next player (ship homes 1b, the third
            // review: an erased account held its plot for good, and nothing in the app could
            // free it, because the key an admin would name was erased with everything else).
            del("ship_plots", "DELETE FROM game_plots WHERE owner_did = ?1", &[&plot_owner]);
            del("home_guests", "DELETE FROM game_home_guests WHERE owner_did = ?1", &[&plot_owner]);
            del("home_copies", "DELETE FROM game_home_copies WHERE owner_did = ?1", &[&plot_owner]);
            del("house", "DELETE FROM game_houses WHERE owner_did = ?1", &[&plot_owner]);
            del("homes_let_go", "DELETE FROM homes_let_go WHERE owner_did = ?1", &[&plot_owner]);
            del("ship_waiting", "DELETE FROM game_waiting WHERE owner_did = ?1", &[&plot_owner]);
            del("asks_in", "DELETE FROM asks_in WHERE public_key = ?1", &[&key]);
            // Every piece they built in the shared world, on every ship (ship homes increment 5).
            // Pieces OTHER people built on their plot are not theirs and are not found here: they
            // come down with the plot when the relay gives it back (increment 5 plan, 3.3), and those
            // packed for them (homes_away.rs) go here, whoever built them.
            del("world_pieces", "DELETE FROM world_pieces WHERE owner_did = ?1 OR packed_for = ?1", &[&plot_owner]);
            // Their progress in the shared world (round 4 of the 1b review).
            del("game_progress", "DELETE FROM player_progress WHERE public_key = ?1", &[&key]);
            // Their fleet ledger (2026-10-04).
            del("fleet_ledger", "DELETE FROM fleet_ledger WHERE public_key = ?1", &[&key]);
            // What they put down and nobody has yet, and their own list of it (2026-12-23).
            del("lying_things", "DELETE FROM lying_things WHERE owner_key = ?1", &[&key]);
            del("thing_moves", "DELETE FROM thing_moves WHERE public_key = ?1", &[&key]);
            // Who can reach them (2026-10-09, storage/reach.rs).
            del("reach_settings", "DELETE FROM reach_settings WHERE public_key = ?1", &[&key]);
            // Their sealed block list (2026-12-24, storage/block_lists.rs).
            del("block_lists", "DELETE FROM block_lists WHERE public_key = ?1", &[&key]);
            // The books of a server they ran (2026-12-22, storage/server_books.rs).
            del("server_books", "DELETE FROM server_books WHERE author_key = ?1", &[&key]);
            // Recovery through trusted people (2026-10-21): the answers the requests naming them
            // hold (first: they are found through the requests), the requests, their setup and its
            // floor. With no setup standing, nobody can open a new request for them. A setup made
            // in the last day could be posted again from a copy taken before the erase (pieces
            // older than a day are refused); `erase_left_rows` would then show the erase unfinished.
            del("recovery_answers", "DELETE FROM recovery_answers WHERE code IN (SELECT code FROM recovery_asks WHERE holder_did = ?1)", &[&plot_owner]);
            del("recovery_asks", "DELETE FROM recovery_asks WHERE holder_did = ?1", &[&plot_owner]);
            del("recovery_pieces", "DELETE FROM recovery_pieces WHERE holder_did = ?1", &[&plot_owner]);
            del("recovery_floor", "DELETE FROM recovery_floors WHERE holder_did = ?1", &[&plot_owner]);
            // Their Media page items (2026-10-11, storage/files.rs): every pick of them first
            // (a pick is a reference, so it goes with the item), then the items, their own picks
            // and their suggestions. The items' files went with `uploads` above.
            del("media_picks_of_their_items", "DELETE FROM media_picks WHERE item_id IN (SELECT id FROM media_items WHERE uploader_key = ?1)", &[&key]);
            // Their items' other files and covers (the files themselves are their uploads, which
            // went above) and the licence choices on their items and the ones they signed (Media
            // round 5, 2026-10-12): before the items, which the first two are found through.
            del("media_item_files", "DELETE FROM media_item_files WHERE item_id IN (SELECT id FROM media_items WHERE uploader_key = ?1)", &[&key]);
            del("media_licence_log_of_their_items", "DELETE FROM media_licence_log WHERE item_id IN (SELECT id FROM media_items WHERE uploader_key = ?1)", &[&key]);
            del("media_licence_log", "DELETE FROM media_licence_log WHERE set_by = ?1", &[&key]);
            del("media_items", "DELETE FROM media_items WHERE uploader_key = ?1", &[&key]);
            del("media_picks", "DELETE FROM media_picks WHERE picker_key = ?1", &[&key]);
            del("media_category_suggestions", "DELETE FROM media_category_suggestions WHERE suggester_key = ?1", &[&key]);
            // Their uploads still in progress (2026-10-11); the files went before the rows.
            del("upload_sessions", "DELETE FROM upload_sessions WHERE public_key = ?1", &[&key]);
            // Their upload allowance counts (B3, 2026-10-11).
            del("upload_counts", "DELETE FROM upload_counts WHERE public_key = ?1", &[&key]);

            // ── What the erase left behind until BUG-279 (2026-11-07) ──
            // The website's settings sync (never deleted before) and the computer details.
            del("settings_sync", "DELETE FROM user_data WHERE public_key = ?1", &[&key]);
            del("computer_details", "DELETE FROM system_profiles WHERE public_key = ?1", &[&key]);
            // Pinned copies of their messages (a pin copies the text, and the retention sweep
            // skips pins); comments on tasks.
            del("pinned_copies", "DELETE FROM pinned_messages WHERE from_key = ?1", &[&key]);
            del("task_comments", "DELETE FROM task_comments WHERE author_key = ?1", &[&key]);
            // A P2P group they started is closed, with all its objects: only its starter can admit,
            // remove or re-key (docs/design/p2p-groups.md, Phase 1), so without them it cannot go on.
            // Its rows first (found through the group), then the group.
            del("groups_started_objects", "DELETE FROM signed_objects WHERE object_type LIKE 'group_%' AND (object_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1) OR EXISTS (SELECT 1 FROM p2p_groups g WHERE g.creator_fp = ?1 AND signed_objects.references_json LIKE '%' || g.group_id || '%'))", &[&author_fp]);
            del("groups_started_messages", "DELETE FROM p2p_group_messages WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            del("groups_started_epochs", "DELETE FROM p2p_group_epochs WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            del("groups_started_invites", "DELETE FROM p2p_group_invites WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            del("groups_started_members", "DELETE FROM p2p_group_roster WHERE group_id IN (SELECT group_id FROM p2p_groups WHERE creator_fp = ?1)", &[&author_fp]);
            del("groups_started", "DELETE FROM p2p_groups WHERE creator_fp = ?1", &[&author_fp]);
            // In anyone else's group: they leave it, and what they said in it goes (sealed).
            del("group_memberships", "DELETE FROM p2p_group_roster WHERE member_fp = ?1", &[&author_fp]);
            del("group_messages_sent", "DELETE FROM p2p_group_messages WHERE author_fp = ?1", &[&author_fp]);
            // Votes on decisions still open go, with their signed objects; a vote on a decision
            // already closed stays, because the result rests on it, and so do the proposals they
            // made (others voted on them). Said in both apps' erase dialogs.
            del("open_votes_objects", "DELETE FROM signed_objects WHERE object_id IN (SELECT v.vote_object_id FROM votes v LEFT JOIN proposals p ON p.proposal_object_id = v.proposal_object_id WHERE v.voter_did = ?1 AND (p.closes_at IS NULL OR p.closes_at > ?2))", &[&plot_owner, &now_ms]);
            del("open_votes", "DELETE FROM votes WHERE voter_did = ?1 AND proposal_object_id NOT IN (SELECT proposal_object_id FROM proposals WHERE closes_at <= ?2)", &[&plot_owner, &now_ms]);
            // And every vote of theirs that counts nowhere: an open question keeps the ones a newer vote took the
            // place of (storage/open_votes.rs), and a second vote on any other proposal never counted.
            del("replaced_votes_objects", "DELETE FROM signed_objects WHERE author_fp = ?1 AND object_type = 'vote_v1' AND object_id NOT IN (SELECT vote_object_id FROM votes WHERE voter_did = ?2)", &[&author_fp, &plot_owner]);
            // Every other signed object of theirs (profiles, credentials, group requests...). The
            // copies linked servers already hold stay there (the dialogs say so).
            del("signed_objects", "DELETE FROM signed_objects WHERE author_fp = ?1 AND object_type NOT IN ('proposal_v1', 'vote_v1')", &[&author_fp]);
            // Their rows in the log the linked servers catch up from (storage/federation_log.rs): what was said, their
            // profile copies, their key card, the objects that went just above, and their key in every one. The numbers
            // stay, and a link is sent a skip for each. An object that stays here (a closed vote, a proposal) stays there
            // too, and so does one that takes a credential back: a server that was away would go on showing it as good. Only a message's row has its author beside the frame; whose the others are, the frame itself says.
            let key_in_objects = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, hex::decode(key).unwrap_or_default());
            del(
                "linked_servers_log",
                "UPDATE federation_outbox SET frame = '', kind = 'scrubbed', author = '', stamp = 0 WHERE ?1 <> '' AND CASE kind
                     WHEN 'profile' THEN json_extract(frame, '$.public_key') = ?1
                     WHEN 'key_card' THEN json_extract(frame, '$.card.key') = ?1
                     WHEN 'object' THEN json_extract(frame, '$.author_public_key_b64') = ?2
                         AND json_extract(frame, '$.object_type') NOT IN ('revocation_v1', 'withdrawal_v1')
                         AND NOT EXISTS (SELECT 1 FROM signed_objects WHERE object_id = json_extract(frame, '$.object_id'))
                     ELSE author = ?1 END",
                &[&key, &key_in_objects],
            );
            del("credentials", "DELETE FROM vc_index WHERE subject_did = ?1 OR issuer_did = ?1", &[&plot_owner]);
            del("trust_score", "DELETE FROM trust_scores WHERE did = ?1", &[&plot_owner]);
            del("ai_status", "DELETE FROM ai_status WHERE did = ?1", &[&plot_owner]);
            del("issuer_trust", "DELETE FROM issuer_trust WHERE issuer_did = ?1", &[&plot_owner]);
            // Reputation: nothing reads it but its public leaderboard, so it is theirs to erase.
            del("reputation", "DELETE FROM reputation WHERE public_key = ?1", &[&key]);
            del("reputation_events", "DELETE FROM reputation_events WHERE public_key = ?1", &[&key]);
            // Their votes on bug reports, each report's count with them.
            let _ = conn.execute("UPDATE bug_reports SET votes = MAX(votes - 1, 0) WHERE id IN (SELECT bug_id FROM bug_votes WHERE voter_key = ?1)", params![key]);
            del("bug_votes", "DELETE FROM bug_votes WHERE voter_key = ?1", &[&key]);
            del("assets", "DELETE FROM assets WHERE owner_key = ?1", &[&key]);
            del("skills", "DELETE FROM user_skills WHERE user_key = ?1", &[&key]);
            del("skill_verifications", "DELETE FROM skill_verifications WHERE to_key = ?1 OR from_key = ?1", &[&key]);
            del("link_codes", "DELETE FROM link_codes WHERE created_by = ?1", &[&key]);
            del("invite_codes", "DELETE FROM invite_codes WHERE created_by = ?1", &[&key]);
            del("seller_rating", "DELETE FROM seller_ratings WHERE seller_key = ?1", &[&key]);
            del("legacy_peer", "DELETE FROM peers WHERE public_key = ?1", &[&key]);
            del("key_rotations", "DELETE FROM key_rotations WHERE old_key = ?1 OR new_key = ?1", &[&key]);
            // What stays for other people, with their key and name taken out: a pin they made of
            // someone else's message, a bug report they sent (for the admins to fix), the events
            // they caused in someone else's reputation, an
            // invite of someone else's they used, a project and a room they made.
            for (label, sql) in [
                ("pins_i_made_unnamed", "UPDATE pinned_messages SET pinned_by = '' WHERE pinned_by = ?1"),
                ("bug_reports_unnamed", "UPDATE bug_reports SET reporter_key = '', reporter_name = '', browser_info = '', page_url = '' WHERE reporter_key = ?1"),
                ("reputation_events_i_caused_unnamed", "UPDATE reputation_events SET source_key = '' WHERE source_key = ?1"),
                ("invite_codes_used_unnamed", "UPDATE invite_codes SET used_by = NULL WHERE used_by = ?1"),
                ("projects_owned_unnamed", "UPDATE projects SET owner_key = '' WHERE owner_key = ?1"),
                ("rooms_created_unnamed", "UPDATE channels SET created_by = '' WHERE created_by = ?1"),
                ("voice_rooms_created_unnamed", "UPDATE voice_channels SET created_by = '' WHERE created_by = ?1"),
            ] {
                match conn.execute(sql, params![key]) {
                    Ok(n) => receipt.push((label.to_string(), n)),
                    Err(e) => {
                        tracing::error!("account erase FAILED for {label}: {e}");
                        receipt.push((format!("{label}_FAILED"), 1));
                    }
                }
            }
            // The items they kept on the server stay kept, with their key taken out (A7): the
            // keeping is the server's decision, which outlives the person who made it.
            match conn.execute("UPDATE media_items SET kept_by = '' WHERE kept_by = ?1", params![key]) {
                Ok(n) => receipt.push(("media_items_kept_unnamed".to_string(), n)),
                Err(e) => {
                    tracing::error!("account erase FAILED for media_items_kept_unnamed: {e}");
                    receipt.push(("media_items_kept_unnamed_FAILED".to_string(), 1));
                }
            }
            // The reports they filed stay for the admins, with the reporter taken out of each
            // (2026-10-09, storage/reports.rs `forget_reporter`; blocking-and-safe-mode.md 10e).
            match super::reports::forget_reporter(conn, key) {
                Ok(n) => receipt.push(("reports_filed_unnamed".to_string(), n)),
                Err(e) => {
                    tracing::error!("account erase FAILED for reports_filed_unnamed: {e}");
                    receipt.push(("reports_filed_unnamed_FAILED".to_string(), 1));
                }
            }
            // NOT erased: the friendship passes they took back (friend_cert_revocations,
            // storage/friend_passes.rs). The rows hold a keyed fingerprint, not the key, so they
            // name nobody, and deleting them would let a sign-up with the same key (the same
            // recovery phrase) bring back every pass it had withdrawn.
            // Fold the secure_delete-zeroed pages out of the WAL.
            self.wal_truncate(conn);
            // What was kept on purpose above is said in the receipt as not erased, the way a
            // failed delete is, so the erase reports `partial` and the person erases again.
            for (kept, went) in [("listings", images_went), ("registered_name", name_rows_went)] {
                if !went {
                    tracing::error!("account erase: kept {kept}, because a delete that depends on it failed");
                    receipt.push((format!("{kept}_FAILED"), 1));
                }
            }
        });
        receipt
    }

    /// Whether anything of the account that `delete_account` answers for is still here: true
    /// after an erase that did not finish (a `<table>_FAILED` in its receipt), or when this
    /// key wrote again since (a device still signed in from before the erase). A device of the
    /// account that was offline during the erase is told what it would have been told then
    /// (handlers/sign_ups.rs `erased_here_frame`, review of BUG-135 option 2, finding 16):
    /// finished, so Connect signs up afresh, or not, so erase again; the erased-accounts entry
    /// keeps only the day, so this is read from what is left.
    ///
    /// Read: every table `delete_account` erases by the key (or by the plot owner made from it),
    /// with the same column, pinned to `delete_account` by
    /// `the_left_rows_check_reads_every_table_the_erase_answers_for`; and the reports the key
    /// filed (`reports_v2`), which the erase keeps with the reporter blanked, so one that still
    /// names the key was filed after it. Not read, because rows
    /// there come back without the erase having left anything (the second round of the review,
    /// finding 6): `dm_mailbox` (sealed mail other people send keeps arriving for the key) and
    /// `signed_profiles` (profile gossip from another server, where the key may still have an
    /// account, writes the cached copy back). The tables erased by NAME (profiles, statuses)
    /// and the listing images (reached through the listings) cannot be found from the key once
    /// the registration and the listings are gone, so `delete_account` keeps those two whenever
    /// a delete that hangs off them fails, and reading those two here covers the rest. Not
    /// read either, because the erase keeps them on purpose: `friend_cert_revocations` (the
    /// friendship passes the key withdrew, held under a keyed fingerprint that names nobody,
    /// kept so a sign-up with the same key cannot revive them; storage/friend_passes.rs).
    pub fn erase_left_rows(&self, key: &str) -> bool {
        let plot_owner = super::plot_owner_id(key);
        let author_fp = super::author_fingerprint(&hex::decode(key).unwrap_or_default());
        let q = "SELECT EXISTS(SELECT 1 FROM messages WHERE from_key = ?1)
            OR EXISTS(SELECT 1 FROM reactions WHERE reactor_key = ?1)
            OR EXISTS(SELECT 1 FROM user_uploads WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM notification_prefs WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM vault_blobs WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM push_subscriptions WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM friend_codes WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM listing_reviews WHERE reviewer_key = ?1)
            OR EXISTS(SELECT 1 FROM marketplace_listings WHERE seller_key = ?1)
            OR EXISTS(SELECT 1 FROM project_tasks WHERE created_by = ?1)
            OR EXISTS(SELECT 1 FROM user_roles WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM server_members WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM registered_names WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM name_release_holds WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM game_plots WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM game_home_guests WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM game_home_copies WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM game_houses WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM homes_let_go WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM world_pieces WHERE owner_did = ?2 OR packed_for = ?2)
            OR EXISTS(SELECT 1 FROM game_waiting WHERE owner_did = ?2)
            OR EXISTS(SELECT 1 FROM player_progress WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM fleet_ledger WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM lying_things WHERE owner_key = ?1)
            OR EXISTS(SELECT 1 FROM asks_in WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM thing_moves WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM reach_settings WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM block_lists WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM server_books WHERE author_key = ?1)
            OR EXISTS(SELECT 1 FROM key_cards WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM federation_outbox WHERE author = ?1)
            OR EXISTS(SELECT 1 FROM media_items WHERE uploader_key = ?1)
            OR EXISTS(SELECT 1 FROM media_licence_log WHERE set_by = ?1)
            OR EXISTS(SELECT 1 FROM media_picks WHERE picker_key = ?1)
            OR EXISTS(SELECT 1 FROM media_category_suggestions WHERE suggester_key = ?1)
            OR EXISTS(SELECT 1 FROM upload_sessions WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM upload_counts WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM media_items WHERE kept_by = ?1)
            OR EXISTS(SELECT 1 FROM reports_v2 WHERE reporter_key = ?1)
            OR EXISTS(SELECT 1 FROM recovery_asks WHERE holder_did = ?2)
            OR EXISTS(SELECT 1 FROM recovery_pieces WHERE holder_did = ?2)
            OR EXISTS(SELECT 1 FROM recovery_floors WHERE holder_did = ?2)
            OR EXISTS(SELECT 1 FROM user_data WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM system_profiles WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM pinned_messages WHERE from_key = ?1)
            OR EXISTS(SELECT 1 FROM task_comments WHERE author_key = ?1)
            OR EXISTS(SELECT 1 FROM p2p_groups WHERE creator_fp = ?3)
            OR EXISTS(SELECT 1 FROM p2p_group_roster WHERE member_fp = ?3)
            OR EXISTS(SELECT 1 FROM p2p_group_messages WHERE author_fp = ?3)
            OR EXISTS(SELECT 1 FROM vc_index WHERE subject_did = ?2 OR issuer_did = ?2)
            OR EXISTS(SELECT 1 FROM trust_scores WHERE did = ?2)
            OR EXISTS(SELECT 1 FROM ai_status WHERE did = ?2)
            OR EXISTS(SELECT 1 FROM issuer_trust WHERE issuer_did = ?2)
            OR EXISTS(SELECT 1 FROM reputation WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM reputation_events WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM bug_votes WHERE voter_key = ?1)
            OR EXISTS(SELECT 1 FROM bug_reports WHERE reporter_key = ?1)
            OR EXISTS(SELECT 1 FROM assets WHERE owner_key = ?1)
            OR EXISTS(SELECT 1 FROM user_skills WHERE user_key = ?1)
            OR EXISTS(SELECT 1 FROM skill_verifications WHERE to_key = ?1 OR from_key = ?1)
            OR EXISTS(SELECT 1 FROM link_codes WHERE created_by = ?1)
            OR EXISTS(SELECT 1 FROM invite_codes WHERE created_by = ?1)
            OR EXISTS(SELECT 1 FROM seller_ratings WHERE seller_key = ?1)
            OR EXISTS(SELECT 1 FROM peers WHERE public_key = ?1)
            OR EXISTS(SELECT 1 FROM key_rotations WHERE old_key = ?1 OR new_key = ?1)";
        self.with_read_conn(|conn| conn.query_row(q, params![key, plot_owner, author_fp], |r| r.get::<_, bool>(0)))
            .unwrap_or_else(|e| {
                // Unknown is said as "not finished": that note only asks the person to erase
                // again, never promises a fresh start that may not be true.
                tracing::error!("account: could not check what an erase left: {e}");
                true
            })
    }
}

/// What the erase left behind until BUG-279 (2026-11-07), every table, and the export's two gaps.
#[cfg(test)]
#[path = "account_left_behind_tests.rs"]
mod left_behind_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::storage::plot_owner_id;

    fn test_storage() -> Storage {
        Storage::open_temp("account")
    }

    /// The load-bearing safety property of this whole feature.
    ///
    /// A ban and a mute MUST be visible to the person they constrain, because a
    /// sanction hidden from its subject is the opaque moderation the Accord
    /// objects to and web/pages/rules.html promises against. And they MUST
    /// survive erasure, because a record that exists to hold someone to account
    /// cannot be erasable by that person: otherwise "delete my account" is a
    /// self-service unban, and register_name is a bare INSERT OR IGNORE with no
    /// ban check, so the same key would simply walk back in.
    ///
    /// Both halves are asserted here so neither can be lost to a later tidy-up.
    #[test]
    fn sanctions_are_visible_in_the_export_and_survive_erasure() {
        let db = test_storage();
        db.register_name("Rowan", "rowan_key").unwrap();
        db.ban_user("rowan_key", "Rowan").unwrap();
        db.mute_user("rowan_key", "Rowan").unwrap();

        // Visible before erasing, so the decision is informed.
        let export = db.export_account("rowan_key", "Rowan");
        assert_eq!(
            export["chat_ban"].as_array().expect("chat_ban array").len(),
            1,
            "a banned member must be able to see their own ban"
        );
        assert_eq!(
            export["chat_mute"].as_array().expect("chat_mute array").len(),
            1,
            "and their own mute"
        );

        // Erase, then confirm the sanctions are STILL there.
        db.delete_account("rowan_key", "Rowan");
        assert!(
            db.is_banned("rowan_key").unwrap_or(false),
            "erasing the account must NOT lift the ban: that would make account \
             deletion a self-service unban"
        );
        assert!(
            db.is_muted("rowan_key").unwrap_or(false),
            "nor the mute, which is the one a muted member can still reach, since \
             mute leaves the socket working"
        );
    }

    /// Uploads and tasks specifically, because those two were the ones that
    /// silently did nothing. The queries named `uploads` and `tasks`, neither of
    /// which is a table in this schema (the real names are `user_uploads` and
    /// `project_tasks`), and both helpers swallow a bad table name: `grab`
    /// returns an empty array and `del` only warned. So the export told the user
    /// they had no uploads, the erase receipt never mentioned them, and every
    /// uploaded row and every file on disk stayed exactly where it was.
    ///
    /// The test below passed throughout, because it never touched either table.
    /// That is the shape of the bug: a green suite over the half that worked.
    #[test]
    fn uploads_and_tasks_are_actually_exported_and_actually_erased() {
        let db = test_storage();
        db.register_name("Ann", "ann_key").unwrap();
        db.register_name("Bea", "bea_key").unwrap();
        db.record_upload("ann_key", "ann-photo.png", 100, false, "photo.png", 4096).unwrap();
        db.record_upload("bea_key", "bea-photo.png", 100, false, "photo.png", 2048).unwrap();
        db.create_task("Ann task", "", "backlog", "medium", None, "ann_key", "").unwrap();
        db.create_task("Bea task", "", "backlog", "medium", None, "bea_key", "").unwrap();

        // Export must SEE them. Before the fix both arrays came back empty,
        // which reads to a user as "you have none", not "we did not look".
        let export = db.export_account("ann_key", "Ann");
        let uploads = export["uploads"].as_array().expect("uploads array");
        assert_eq!(uploads.len(), 1, "the export must contain the upload");
        assert_eq!(uploads[0]["filename"], "ann-photo.png");
        assert_eq!(export["tasks_created"].as_array().unwrap().len(), 1);

        // Erase must actually delete them, and say so in the receipt.
        let receipt = db.delete_account("ann_key", "Ann");
        let count = |label: &str| {
            receipt.iter().find(|(l, _)| l == label).map(|(_, n)| *n).unwrap_or(0)
        };
        assert_eq!(count("uploads"), 1, "the upload row must be deleted");
        assert_eq!(count("tasks"), 1, "the task row must be deleted");
        assert!(
            !receipt.iter().any(|(l, _)| l.ends_with("_FAILED")),
            "no statement may fail: {receipt:?}"
        );

        // And they are really gone, not merely reported gone.
        let after = db.export_account("ann_key", "Ann");
        assert!(after["uploads"].as_array().unwrap().is_empty());
        assert!(after["tasks_created"].as_array().unwrap().is_empty());

        // The other member is untouched.
        let bea = db.export_account("bea_key", "Bea");
        assert_eq!(bea["uploads"].as_array().unwrap().len(), 1, "Bea keeps her upload");
        assert_eq!(bea["tasks_created"].as_array().unwrap().len(), 1, "Bea keeps her task");
    }

    /// A cleared mailbox keeps one empty marker holding its last number (BUG-259,
    /// storage/dms.rs `mailbox_purge`). It is data the server holds about the person, so their
    /// export lists it (`dm_mailbox_cleared`, with no envelope counted as queued), and their
    /// erase takes it with the rest: no row is left under the key.
    ///
    /// Seen red 2026-11-06 with the `dm_mailbox_cleared` line taken out of `export_account`: "the
    /// export lists the marker" (left: None).
    #[test]
    fn a_cleared_mailbox_marker_is_exported_and_erased() {
        let db = test_storage();
        db.register_name("Alice", "alice_key").unwrap();
        db.join_server("alice_key", "Alice").unwrap();
        db.mailbox_put("alice_key", "sealed-env").unwrap();
        db.mailbox_put("alice_key", "another").unwrap();
        assert_eq!(db.mailbox_purge("alice_key").unwrap(), 2);

        let export = db.export_account("alice_key", "Alice");
        assert_eq!(export["dm_mailbox_cleared"].as_array().map(|a| a.len()), Some(1), "the export lists the marker");
        assert_eq!(export["dm_mailbox_cleared"][0]["cleared_day"], crate::relay::storage::dms::unix_day_now());
        assert_eq!(export["dm_mailbox_queued"][0]["envelopes"], 0, "and counts no envelope as queued");

        db.delete_account("alice_key", "Alice");
        let left: i64 = db
            .with_read_conn(|c| c.query_row("SELECT COUNT(*) FROM dm_mailbox WHERE to_key = 'alice_key'", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(left, 0, "the erase leaves no row under the key, the marker included");
    }

    /// A populated account exports its data and erases to nothing, while
    /// another member's data is untouched.
    #[test]
    fn export_then_erase_leaves_no_trace_of_the_account() {
        let db = test_storage();
        db.register_name("Alice", "alice_key").unwrap();
        db.register_name("Bob", "bob_key").unwrap();
        db.join_server("alice_key", "Alice").unwrap();
        db.join_server("bob_key", "Bob").unwrap();
        db.mailbox_put("alice_key", "sealed-env").unwrap();
        db.mailbox_put("bob_key", "bobs-env").unwrap();

        // Export sees the account's rows.
        let export = db.export_account("alice_key", "Alice");
        assert_eq!(export["registered_names"].as_array().unwrap().len(), 1);
        assert_eq!(export["membership"].as_array().unwrap().len(), 1);
        assert_eq!(export["dm_mailbox_queued"][0]["envelopes"], 1);

        // Erase.
        let receipt = db.delete_account("alice_key", "Alice");
        let count = |label: &str| receipt.iter().find(|(l, _)| l == label).map(|(_, n)| *n).unwrap_or(0);
        assert_eq!(count("registered_name"), 1);
        assert_eq!(count("membership"), 1);
        assert_eq!(count("dm_mailbox"), 1);

        // Nothing left under the key or name.
        let export2 = db.export_account("alice_key", "Alice");
        assert!(export2["registered_names"].as_array().unwrap().is_empty());
        assert!(export2["membership"].as_array().unwrap().is_empty());
        // Bob is untouched.
        assert!(db.is_member("bob_key"));
        assert_eq!(db.mailbox_fetch("bob_key", 0, 10).unwrap().len(), 1);
    }

    /// Ship homes 1b, the third review: erasing an account gives back the plot its home stood
    /// on (held under the DID from the key, `plot_owner_id`, which no key- or name-keyed DELETE
    /// could match), so two erased accounts can no longer fill the shipped two-plot ship for
    /// good; and the export lists the plot first. Another player's plot is untouched.
    ///
    /// Seen red 2026-10-03 with neither the grab nor the DELETE for `game_plots` (the a504c5cd9
    /// account.rs): "the export lists the plot their home stands on: []".
    #[test]
    fn erasing_an_account_gives_back_its_plot_and_the_export_lists_it() {
        let db = test_storage();
        let (cara, dev) = ("c0ffee01", "c0ffee02"); // hex keys, held under their DIDs
        db.register_name("Cara", cara).unwrap();
        let plots = ["r0-32-0", "r0-30-0"];
        assert_eq!(db.claim_plot("mothership-1", &plot_owner_id(cara), &plots, &plots).unwrap().as_deref(), Some("r0-32-0"));
        assert_eq!(db.claim_plot("mothership-1", &plot_owner_id(dev), &plots, &plots).unwrap().as_deref(), Some("r0-30-0"));

        let export = db.export_account(cara, "Cara");
        let listed = export["ship_plots"].as_array().cloned().unwrap_or_default();
        assert!(
            listed.len() == 1 && listed[0]["plot_id"] == "r0-32-0" && listed[0]["world_id"] == "mothership-1",
            "the export lists the plot their home stands on: {listed:?}"
        );

        let receipt = db.delete_account(cara, "Cara");
        assert!(receipt.iter().any(|(l, n)| l == "ship_plots" && *n == 1), "the erase gives the plot back: {receipt:?}");
        assert_eq!(db.plot_holder("mothership-1", "r0-32-0").unwrap(), None, "r0-32-0 is free");
        assert_eq!(db.plot_holder("mothership-1", "r0-30-0").unwrap(), Some(plot_owner_id(dev)), "the other player keeps theirs");
        // The next player gets the freed plot.
        assert_eq!(db.claim_plot("mothership-1", &plot_owner_id("c0ffee03"), &plots, &plots).unwrap().as_deref(), Some("r0-32-0"));
    }

    /// Ship homes increment 5: the pieces an account built in the shared world (held under its
    /// DID, like its plot, and on every ship) are listed by its export and taken down by its
    /// erase, which says how many in its receipt. Nothing of them is left for the left-rows
    /// check afterwards, and another player's piece stays, even one standing on the erased
    /// player's plot (it comes down with the plot, when the relay gives the plot back).
    ///
    /// Seen red 2026-10-05 with the world_pieces DELETE left out of `delete_account`: "the erase
    /// takes them down and says so: [(\"upload_files_removed\", 0), (\"messages\", 0), ...
    /// (\"ship_plots\", 0), (\"game_progress\", 0), (\"fleet_ledger\", 0)]" (no world_pieces line);
    /// with the world_pieces line left out of `erase_left_rows`, "a piece of the account left
    /// behind was not seen", and the pin below said "erase_left_rows does not read what
    /// delete_account erases: [\"FROM world_pieces WHERE owner_did = ?2\"]".
    #[test]
    fn an_erase_takes_the_accounts_pieces_and_the_export_lists_them() {
        use crate::relay::storage::NewPiece;
        let db = test_storage();
        let (kai, lea) = ("ca11", "1ea0"); // hex keys, held under their DIDs
        db.register_name("Kai", kai).unwrap();
        let piece = |world: &str, frame: &str, key: &str| NewPiece {
            world_id: world.into(),
            frame: frame.into(),
            blueprint_id: "wood_wall".into(),
            position: [48.0, 0.0, 36.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [2.0, 3.0, 0.2],
            owner_did: plot_owner_id(key),
            placed_at_ms: 1_791_000_000_000,
        };
        let kai_home = db.insert_world_piece(&piece("mothership-1", "plot:r0-32-0", kai)).unwrap();
        db.insert_world_piece(&piece("mothership-2", "zone:commons", kai)).unwrap();
        let lea_on_kai = db.insert_world_piece(&piece("mothership-1", "plot:r0-32-0", lea)).unwrap();

        let export = db.export_account(kai, "Kai");
        let listed = export["world_pieces"].as_array().cloned().unwrap_or_default();
        assert!(
            listed.len() == 2
                && listed[0]["piece_id"] == kai_home
                && listed[0]["blueprint_id"] == "wood_wall"
                && listed[1]["world_id"] == "mothership-2"
                && listed[1]["frame"] == "zone:commons",
            "the export lists the pieces they built: {listed:?}"
        );

        let receipt = db.delete_account(kai, "Kai");
        assert!(receipt.iter().any(|(l, n)| l == "world_pieces" && *n == 2), "the erase takes them down and says so: {receipt:?}");
        assert!(db.load_world_pieces("mothership-2").unwrap().is_empty(), "on every ship");
        let left: Vec<u64> = db.load_world_pieces("mothership-1").unwrap().iter().map(|p| p.piece_id).collect();
        assert_eq!(left, vec![lea_on_kai], "another player's piece stays");
        assert!(!db.erase_left_rows(kai), "nothing of the account is left");
        // A piece of theirs the erase did not take (put back here by hand) is seen.
        db.insert_world_piece(&piece("mothership-1", "plot:r0-30-0", kai)).unwrap();
        assert!(db.erase_left_rows(kai), "a piece of the account left behind was not seen");
    }

    /// BUG-135, 2026-10-04: a key whose erase this server remembers sees that in its export
    /// (only the day; the row is held under a one-way fingerprint, never the key), and
    /// another key sees nothing of it. Neither an erase nor an export deletes it.
    ///
    /// Seen red 2026-10-04 with the `erased_here` grab taken out: "the export lists the
    /// remembered erase: []".
    #[test]
    fn the_export_lists_a_remembered_erase_to_its_own_key_only() {
        let db = test_storage();
        db.register_name("Fay", "fa11").unwrap();
        db.remember_erased_account("fa11").unwrap();
        let export = db.export_account("fa11", "Fay");
        let listed = export["erased_here"].as_array().cloned().unwrap_or_default();
        assert!(
            listed.len() == 1
                && listed[0]["erased_day"].as_i64().is_some()
                && listed[0]["ttl_days"] == 30
                && listed[0].as_object().map_or(0, |o| o.len()) == 2,
            "the export lists the remembered erase: {listed:?}"
        );
        assert!(db.export_account("0ther", "Other")["erased_here"].as_array().unwrap().is_empty(), "another key sees nothing");
        db.delete_account("fa11", "Fay");
        assert!(db.erased_account_remembered("fa11"), "the erase does not delete what records it");
    }

    /// Ship homes 1b, round 4 of the review (finding 11): the player's progress in the shared
    /// world (`player_progress`: their quest, completed quests, XP and reputation, kept by
    /// public key so a returning player resumes) was neither exported nor erased. The export
    /// lists it, the erase deletes it, and another player's row is untouched.
    ///
    /// Seen red 2026-10-03 on db551f530: "the export lists their progress in the shared world:
    /// []".
    #[test]
    fn erasing_an_account_erases_its_progress_in_the_shared_world() {
        let db = test_storage();
        db.register_name("Eli", "e11e").unwrap();
        db.save_player_progress("e11e", Some("survey_storage"), &["explore_ship".to_string()], 300, 15).unwrap();
        db.save_player_progress("f00d", None, &[], 5, 0).unwrap();
        let export = db.export_account("e11e", "Eli");
        let listed = export["game_progress"].as_array().cloned().unwrap_or_default();
        assert!(
            listed.len() == 1 && listed[0]["xp"] == 300 && listed[0]["current_quest"] == "survey_storage",
            "the export lists their progress in the shared world: {listed:?}"
        );
        let receipt = db.delete_account("e11e", "Eli");
        assert!(receipt.iter().any(|(l, n)| l == "game_progress" && *n == 1), "the erase deletes it: {receipt:?}");
        assert!(db.load_player_progress("e11e").unwrap().is_none(), "nothing of it is left");
        assert!(db.load_player_progress("f00d").unwrap().is_some(), "another player keeps theirs");
    }

    /// Review of BUG-135 option 2, finding 16: a device that was offline during an erase is
    /// told whether it finished, read from what is left. A finished erase leaves nothing the
    /// check reads; mail other people send the key afterwards does not count; a row the
    /// erase failed to delete (here a message, put back by hand) does.
    ///
    /// Seen red 2026-10-04 with `erase_left_rows` answering false whatever was left: "an
    /// account that was never erased has rows" (its first assertion).
    #[test]
    fn what_an_erase_left_is_read_from_the_tables_it_erases() {
        let db = test_storage();
        db.register_name("Gil", "9111").unwrap();
        db.join_server("9111", "Gil").unwrap();
        db.save_player_progress("9111", None, &[], 10, 0).unwrap();
        assert!(db.erase_left_rows("9111"), "an account that was never erased has rows");
        let receipt = db.delete_account("9111", "Gil");
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");
        assert!(!db.erase_left_rows("9111"), "a finished erase was read as unfinished");
        db.mailbox_put("9111", "sealed mail from someone else, after the erase").unwrap();
        assert!(!db.erase_left_rows("9111"), "mail that arrived after the erase counted as left over");
        db.with_conn(|c| {
            c.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json) VALUES ('chat', '9111', 'Gil', 'hi', 1, '{}')",
                [],
            )
        })
        .unwrap();
        assert!(db.erase_left_rows("9111"), "a row the erase left was not seen");
    }

    /// Review of BUG-135 option 2 (second round), finding 6: `erase_left_rows` reads only what
    /// the erase itself answers for. A delete that fails on a table keyed by the NAME (profiles,
    /// statuses) or on the listing images (found through the listings) leaves rows that nothing
    /// keyed by the key points at once the registration and the listings are gone, so the erase
    /// keeps those two whenever what hangs off them failed, and the check sees them. Failures
    /// forced with a trigger that refuses the delete (the rows stay, as after a real failure).
    ///
    /// Seen red 2026-10-04 on 8695b08d4 (the erase deleted the registration and the listings
    /// whatever failed before them): "profiles: an erase that left rows of the account was read
    /// as finished: [... (\"profile_FAILED\", 1), ... (\"registered_name\", 1), ...]".
    #[test]
    fn an_erase_that_fails_on_a_name_or_image_row_is_read_as_unfinished() {
        for table in ["profiles", "user_status", "listing_images"] {
            let db = test_storage();
            db.register_name("Hal", "4a11").unwrap();
            db.join_server("4a11", "Hal").unwrap();
            db.save_profile("Hal", "bio", "{}").unwrap();
            db.save_user_status("Hal", "online", "here").unwrap();
            db.create_listing("l1", "4a11", "Hal", "Pump", "", "tools", "used", "5", "", "").unwrap();
            db.add_listing_image("l1", "/uploads/pump.png", 0).unwrap();
            db.with_conn(|c| c.execute_batch(&format!("CREATE TRIGGER held BEFORE DELETE ON {table} BEGIN SELECT RAISE(ABORT, 'held'); END;")))
                .unwrap();
            let receipt = db.delete_account("4a11", "Hal");
            assert!(receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{table}: the forced failure did not happen: {receipt:?}");
            assert!(db.erase_left_rows("4a11"), "{table}: an erase that left rows of the account was read as finished: {receipt:?}");
        }
    }

    /// Finding 6, the other way: profile gossip from another server writes `signed_profiles`
    /// for a key that still has an account THERE. It is no part of what this server's erase
    /// left, so a finished erase stays finished.
    ///
    /// Seen red 2026-10-04 on 8695b08d4 (the check read `signed_profiles`): "a profile another
    /// server gossiped back made a finished erase read as unfinished".
    #[test]
    fn a_profile_gossiped_after_a_finished_erase_does_not_make_it_unfinished() {
        let db = test_storage();
        db.register_name("Ivy", "5b22").unwrap();
        let receipt = db.delete_account("5b22", "Ivy");
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let copy = humanity_protocol::profile_copy::PublicCopy {
            name: "Ivy".to_string(),
            bio: "from a peer server".to_string(),
            socials: "{}".to_string(),
            ..Default::default()
        };
        db.store_signed_profile("5b22", &copy, now, "sig").unwrap();
        assert!(!db.erase_left_rows("5b22"), "a profile another server gossiped back made a finished erase read as unfinished");
    }

    /// Finding 7: the pin between `erase_left_rows` and `delete_account` is read from the
    /// source however a `del(` call is laid out (one line or several, any bind), and every
    /// DELETE in `delete_account` must sit in a `del(` call the scan understood. A table the
    /// erase deletes by key (or by the plot owner) is read by the check with the same column,
    /// unless it is listed below with its reason; a table reached by name or through another
    /// table is anchored (the erase keeps the registration or the listings when it fails, which
    /// `an_erase_that_fails_on_a_name_or_image_row_is_read_as_unfinished` proves).
    ///
    /// Seen red 2026-10-04 with a `del(` call laid out over four lines added to `delete_account`
    /// (`task_comments` by `author_key`), which the one-line scan this replaces passed:
    /// "erase_left_rows does not read what delete_account erases: [\"FROM task_comments WHERE
    /// author_key = ?1\"]". That scan's "\r\n" escape had also been turned into raw line breaks,
    /// so it normalised nothing and, on a CRLF checkout (the operator's), panicked at its find of
    /// the closing brace: "called `Option::unwrap()` on a `None` value" (run 2026-10-04 on a CRLF
    /// copy of this file); this test passes on a CRLF copy.
    /// THE MEDIA PAGE IN THE EXPORT AND THE ERASE (2026-10-11, storage/files.rs): the export
    /// lists a person's items, their picks and their category suggestions; the erase takes them
    /// all, the items' files (a members-only item's from the members-only folder too), and other
    /// people's picks of their items (a pick is a reference), and leaves other people's items and
    /// picks alone.
    ///
    /// Seen red 2026-10-11 with the delete of other people's picks of the items taken out of
    /// `delete_account_in`: "the picks of an erased person's items went with them / left: 1 /
    /// right: 0".
    ///
    /// MEDIA ROUND 5 (2026-10-12): an item's added file and every licence choice the person
    /// signed are in the export (with the item's licence, game tick and downloads), and the erase
    /// takes their rows and the added file with the item. Seen red 2026-10-12 with the erase
    /// leaving `media_item_files` rows (its `del(` taken out): "the item's added files' rows went /
    /// left: 1 / right: 0".
    #[test]
    fn the_media_page_is_exported_and_erased_with_its_files() {
        use crate::relay::storage::files::{Folders, Publish};
        let db = test_storage();
        let uploads = humanity_core::test_temp::dir("account_media_uploads");
        let members = humanity_core::test_temp::dir("account_media_members");
        let resume = humanity_core::test_temp::dir("account_media_resume");
        let waiting = humanity_core::test_temp::dir("account_media_waiting");
        let folders = Folders { uploads: &uploads, members: &members, resume: &resume, waiting: &waiting };
        db.join_server("ann_key", "Ann").unwrap();
        db.join_server("bea_key", "Bea").unwrap();
        let publish = |key: &str, file: &str, visibility: &str| {
            let folder = if visibility == "public" { &uploads } else { &members };
            std::fs::write(folder.join(file), b"picture").unwrap();
            // A members-only item has to be uploaded for Media (shelf 2): a chat upload is already
            // public, so it can go on Media as public only (storage::files::was_public).
            let shelf = if visibility == "public" { 0i64 } else { crate::relay::storage::files::MEDIA_SHELF };
            db.record_upload(key, file, 100, shelf, file, 7).unwrap();
            db.publish_media(key, &Publish { filename: file, visibility, ..Default::default() }, 1 << 40, 1 << 40, None).unwrap()
        };
        let ann_item = publish("ann_key", "1_ann.png", "public");
        let bea_item = publish("bea_key", "2_bea.png", "public");
        publish("ann_key", "3_ann_inner.png", "members");
        db.pick_media("bea_key", ann_item.id).unwrap();
        db.pick_media("ann_key", bea_item.id).unwrap();
        db.suggest_media_category("ann_key", "Fire flow arts", "").unwrap();
        // Round 5: a file added to her item, and a licence choice she signed.
        std::fs::write(waiting.join("4_ann_extra.zip"), b"extra").unwrap();
        db.record_upload("ann_key", "4_ann_extra.zip", 100, crate::relay::storage::files::MEDIA_SHELF, "extra.zip", 5).unwrap();
        db.attach_media_file("ann_key", ann_item.id, "4_ann_extra.zip", crate::relay::storage::files::ROLE_FILE, 0, |m| folders.place("4_ann_extra.zip", m))
            .unwrap();
        let edit = crate::relay::storage::files::Edit { title: "", description: "", category_id: 1, labels: "", licence: "cc0_1", project_use: true };
        let signed = crate::relay::storage::files::Signed { key: "ann_key", purpose: "media_edit:1:00", body: "{}", ts: 1, sig: "sig" };
        db.edit_media("ann_key", false, ann_item.id, &edit, &signed).unwrap();

        let export = db.export_account("ann_key", "Ann");
        for (table, n) in [("media_items", 2), ("media_picks", 1), ("media_category_suggestions", 1), ("media_item_files", 1), ("media_licence_log", 1)] {
            assert_eq!(export[table].as_array().map(|a| a.len()), Some(n), "the export lists {table}");
        }
        assert_eq!(export["media_items"][0]["upload_filename"], "1_ann.png");
        assert_eq!(export["media_items"][0]["from_shelf"], 0, "the export says where the upload came from");
        assert_eq!((export["media_items"][0]["licence"].as_str(), export["media_items"][0]["project_use"].as_i64()), (Some("cc0_1"), Some(1)));
        assert_eq!(export["media_item_files"][0]["upload_filename"], "4_ann_extra.zip");
        assert_eq!(export["media_licence_log"][0]["signature"], "sig", "a licence choice is listed with its signature");

        let receipt = db.delete_account_in("ann_key", "Ann", folders);
        assert!(!members.join("3_ann_inner.png").exists(), "the members-only item's file went");
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");
        let rows = |sql: &str| db.with_conn(|c| c.query_row(sql, [], |r| r.get::<_, i64>(0))).unwrap();
        assert_eq!(rows("SELECT COUNT(*) FROM media_items WHERE uploader_key = 'ann_key'"), 0, "the items went");
        assert_eq!(rows(format!("SELECT COUNT(*) FROM media_picks WHERE item_id = {}", ann_item.id).as_str()), 0, "the picks of an erased person's items went with them");
        assert_eq!(rows("SELECT COUNT(*) FROM media_picks WHERE picker_key = 'ann_key'"), 0, "their own picks went");
        assert_eq!(rows("SELECT COUNT(*) FROM media_category_suggestions"), 0, "their suggestion went");
        assert_eq!(rows("SELECT COUNT(*) FROM media_item_files"), 0, "the item's added files' rows went");
        assert_eq!(rows("SELECT COUNT(*) FROM media_licence_log"), 0, "and the licence choices");
        assert!(!uploads.join("4_ann_extra.zip").exists(), "and the added file");
        assert!(!uploads.join("1_ann.png").exists(), "the item's file went");
        assert!(uploads.join("2_bea.png").exists(), "the other person's file stays");
        assert!(db.media_item(bea_item.id).unwrap().is_some(), "the other person's item stays");
        assert!(!db.erase_left_rows("ann_key"), "nothing of the account is left");
    }

    #[test]
    fn the_left_rows_check_reads_every_table_the_erase_answers_for() {
        // Not read, with the reason: mail other people send keeps arriving after an erase; a
        // gossiped profile is written back by other servers where the key still has an account.
        // So do signed objects: a linked server gossips its copies back (BUG-279). And with a profile
        // comes the note of which server sent it (`fed_people`, BUG-NEW-2).
        const NOT_READ: [&str; 4] = ["dm_mailbox", "signed_profiles", "signed_objects", "fed_people"];
        let src = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("src/relay/storage/account.rs")).unwrap();
        let src = src.replace("\r\n", "\n"); // a Windows checkout
        let erase = &src[src.find("pub fn delete_account").unwrap()..src.find("pub fn erase_left_rows").unwrap()];
        let check = &src[src.find("pub fn erase_left_rows").unwrap()..];
        let check = &check[..check.find("\n    }\n").unwrap()];
        // Every del( call, to its closing parenthesis, skipping string contents.
        let mut calls = Vec::new();
        let mut rest = erase;
        while let Some(at) = rest.find("del(") {
            let before = rest[..at].chars().last();
            let call = &rest[at..];
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                rest = &call["del(".len()..];
                continue;
            }
            let (mut depth, mut in_str, mut prev, mut end) = (0i32, false, ' ', call.len());
            for (i, c) in call.char_indices() {
                match c {
                    '"' if prev != '\\' => in_str = !in_str,
                    '(' if !in_str => depth += 1,
                    ')' if !in_str => {
                        depth -= 1;
                        if depth == 0 {
                            end = i + 1;
                            break;
                        }
                    }
                    _ => {}
                }
                prev = c;
            }
            calls.push(call[..end].to_string());
            rest = &call[end..];
        }
        let deletes = erase.matches("\"DELETE FROM ").count();
        let parsed: Vec<&String> = calls.iter().filter(|c| c.contains("\"DELETE FROM ")).collect();
        assert_eq!(parsed.len(), deletes, "a DELETE in delete_account is not in a del( call the scan reads: {calls:?}");
        assert!(deletes >= 18, "the scan found only {deletes} deletes");
        let mut missing = Vec::new();
        for call in &parsed {
            let sql = &call[call.find("\"DELETE FROM ").unwrap() + 1..];
            let sql = &sql[..sql.find('"').unwrap()];
            let mut words = sql.split_whitespace();
            let (table, col) = (words.nth(2).unwrap(), words.nth(1).unwrap());
            let binds = &call[call.find(sql).unwrap() + sql.len()..];
            let anchored = binds.contains("&name") || sql.contains("SELECT");
            if anchored || NOT_READ.contains(&table) {
                continue;
            }
            let n = if binds.contains("&plot_owner") { 2 } else if binds.contains("&author_fp") { 3 } else { 1 };
            let want = format!("FROM {table} WHERE {col} = ?{n}");
            if !check.contains(&want) {
                missing.push(want);
            }
        }
        assert!(missing.is_empty(), "erase_left_rows does not read what delete_account erases: {missing:?}");
        for t in NOT_READ {
            assert!(!check.contains(&format!("FROM {t} ")), "erase_left_rows reads {t}, which is not the erase's to answer for");
        }
        // The anchors the name-keyed and image rows rely on.
        assert!(
            check.contains("FROM registered_names WHERE public_key = ?1") && check.contains("FROM marketplace_listings WHERE seller_key = ?1"),
            "erase_left_rows no longer reads the registration and the listings the name and image rows are anchored to"
        );
    }
}
