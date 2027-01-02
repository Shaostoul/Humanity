//! The expiry pass: everything this relay keeps only for a set time, deleted once that time is
//! up. One function so every caller runs the same list (review of BUG-135 option 2, finding 3:
//! the erased-accounts cull was wired into two places by hand, nothing showed the wiring, and
//! a settings change culled nothing until the next six-hour pass):
//!   - sealed DM envelopes past `dm_mailbox_ttl_days` (storage/dms.rs);
//!   - rooms' messages past their room's time, or the server's (`message_keep_minutes`: one year
//!     unless the owner says otherwise, BUG-469; 0 = keep forever; pins always kept; keep_time.rs);
//!     the rooms that keep a day or less are also cleaned every minute (handlers/keep_time.rs);
//!   - the log linked servers catch up from, past its days and its rows (storage/federation_log.rs);
//!   - erased accounts past their window or over the cap (storage/erased_accounts.rs);
//!   - reports decided more than 90 days ago (storage/reports.rs; open reports are kept);
//!   - the name, contact and statement of copyright reports decided more than 90 days ago,
//!     blanked (storage/takedowns.rs, 2026-10-13); the row stays, as the public takedown log;
//!   - who asked to be let into the shared world longer ago than `asks_kept_days` of data/server/world_line.ron (storage/asks_in.rs);
//!   - Media uploads not published within a day, row and file (storage/files.rs; the Media
//!     review's F1, 2026-10-11). Their files are in the relay's uploads folder, so this pass
//!     takes the folders (`run_expiry_sweeps_in` names a test's own);
//!   - resumable uploads with no piece for a day, row and pieces' file (storage/
//!     upload_sessions.rs, 2026-10-11), from the folders' `resume`, or where a finish staged it
//!     in the waiting or the public folder and could not move it back (R4-5);
//!   - requests for help with recovery that ended (seven days after they opened), with the pieces
//!     they hold, and recovery setups never finished a day after they began (storage/recovery.rs,
//!     2026-10-21). Reads already leave an ended request out; this takes it off the disk;
//!   - held items (hide and keep, storage/held.rs, 2026-11-20) a year after they were held, unless
//!     a legal hold runs; and a held file a crash left in a served folder;
//!   - last, a video's poster picture whose video is no longer beside it (storage/files.rs
//!     `sweep_lone_posters`, 2026-11-06): every road that deletes a video deletes its picture
//!     too, so this only finds one a relay stopped between the two left behind.
//!
//! Callers (relay/mod.rs, handlers/server_settings_update.rs): relay start, the six-hour
//! maintenance pass (before its backup, so nothing expired rides into the backup), and every
//! successful `server_settings_update`, so a lowered window or cap holds at once on disk too,
//! which is what the Server Settings page tells the admin.

use super::Storage;

impl Storage {
    /// Run every expiry with this server's current settings. Errors are logged, never fatal:
    /// one failing sweep must not stop the others. What it took from the rooms, for the apps
    /// (handlers/keep_time.rs).
    pub fn run_expiry_sweeps(&self) -> Vec<super::Expired> {
        self.run_expiry_sweeps_in(super::files::Folders::live())
    }

    /// [`Self::run_expiry_sweeps`] with the Media folders named, so a test deletes files in
    /// folders of its own rather than in the checkout's data folder.
    pub fn run_expiry_sweeps_in(&self, folders: super::files::Folders) -> Vec<super::Expired> {
        // A server whose settings cannot be read deletes nothing: the defaults may be shorter than
        // what its owner chose. The next pass is six hours away.
        let s = match self.get_server_settings() {
            Ok(s) => s,
            Err(e) => {
                tracing::error!("Expiry: this server's settings could not be read, so nothing was cleaned: {e}");
                return Vec::new();
            }
        };
        match self.mailbox_expire(s.dm_mailbox_ttl_days, s.org_mail_ttl_days) {
            Ok(0) => {}
            Ok(n) => tracing::info!("DM mailbox: expired {n} envelope(s) past the {}-day TTL (door notes {})", s.dm_mailbox_ttl_days, s.org_mail_ttl_days),
            Err(e) => tracing::error!("DM mailbox TTL sweep failed: {e}"),
        }
        // The organisation door's rows past their day (storage/org_rows.rs).
        match self.expire_org_rows(super::dms::unix_day_now()) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Organisation passes: {n} withdrawal row(s) past their day deleted"),
            Err(e) => tracing::error!("Organisation pass row sweep failed: {e}"),
        }
        let taken = self.expire_rooms_in(s.message_keep_minutes, folders).unwrap_or_else(|e| {
            tracing::error!("Rooms' messages: the sweep failed: {e}");
            Vec::new()
        });
        let gone: usize = taken.iter().map(|t| t.removed).sum();
        if gone > 0 {
            tracing::info!("Messages: deleted {gone} past their room's time");
        }
        if let Err(e) = Ok::<usize, rusqlite::Error>(0) {
            tracing::error!("Federation: the log linked servers catch up from could not be cleaned: {e}");
        }
        match self.erased_accounts_sweep(s.erased_accounts_ttl_days, s.erased_accounts_cap) {
            Ok((0, 0)) => {}
            Ok((expired, trimmed)) => tracing::info!(
                "Erased accounts: forgot {expired} past their window and {trimmed} over the cap of {}",
                s.erased_accounts_cap
            ),
            Err(e) => tracing::error!("Erased accounts sweep failed: {e}"),
        }
        match self.reports_expire(super::now_millis() as i64) {
            Ok(0) => {}
            Ok(n) => tracing::info!(
                "Reports: deleted {n} decided more than {} days ago",
                super::reports::REPORT_KEEP_DAYS_AFTER_DECISION
            ),
            Err(e) => tracing::error!("Reports sweep failed: {e}"),
        }
        match self.takedowns_forget_personal(super::now_millis() as i64) {
            Ok(0) => {}
            Ok(n) => tracing::info!(
                "Copyright reports: blanked the name, contact and statement of {n} decided more than {} days ago",
                super::takedowns::TAKEDOWN_PERSONAL_KEEP_DAYS
            ),
            Err(e) => tracing::error!("Copyright report sweep failed: {e}"),
        }
        let days = <crate::relay::world_line::Rules as crate::relay::owner_rules::OwnerRules>::load(self).asks_kept_days;
        match self.old_asks_in_go(super::now_millis() as i64 / 1000 - i64::from(days) * 86_400) {
            Ok(0) => {}
            Ok(n) => tracing::info!("The shared world: {n} who asked to be let in more than {days} days ago are off the list"),
            Err(e) => tracing::error!("The list of who asks to be let in: the sweep failed: {e}"),
        }
        match self.expire_unpublished_media_in(folders, super::now_millis() as i64) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Files: deleted {n} upload(s) not published within a day"),
            Err(e) => tracing::error!("Unpublished Files sweep failed: {e}"),
        }
        match self.expire_upload_sessions_in(folders, super::now_millis() as i64) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Resumable uploads: removed {n} with no piece for a day"),
            Err(e) => tracing::error!("Resumable upload sweep failed: {e}"),
        }
        // Files from private conversations leave after the DM mailbox lifetime (B5, 2026-10-11,
        // storage/private_files.rs).
        match self.recovery_expire(super::now_millis()) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Recovery: removed {n} ended request(s), answer(s) or unfinished setup piece(s)"),
            Err(e) => tracing::error!("Recovery sweep failed: {e}"),
        }
        match self.expire_private_files_in(folders, s.dm_mailbox_ttl_days, super::now_millis() as i64) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Private files: removed {n} older than the {}-day DM lifetime", s.dm_mailbox_ttl_days),
            Err(e) => tracing::error!("Private file sweep failed: {e}"),
        }
        // Held items whose year is up and that no legal hold keeps (storage/held.rs, 2026-11-20).
        match self.held_expire_in(super::now_millis() as i64, folders) {
            Ok(0) => {}
            Ok(n) => tracing::info!("Held items: deleted {n} whose year was up"),
            Err(e) => tracing::error!("Held items expiry failed: {e}"),
        }
        // A seal's staging folder a stop left behind (removed after an hour), and a sealed package
        // with no row, kept and said (storage/held.rs, 2026-11-20).
        let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3_600);
        match self.held_sweep_strays_in(folders, hour_ago) {
            Ok((0, 0)) => {}
            Ok((staging, orphans)) => tracing::warn!(
                "Held items: removed {staging} unfinished seal(s); {orphans} sealed package(s) in the held folder have no row (a restore from an older backup, or a stop mid-hide) and are kept, not deleted"
            ),
            Err(e) => tracing::error!("Held items folder sweep failed: {e}"),
        }
        // A file of a held item that a crash left in a served folder (storage/held.rs, 2026-11-20).
        match self.held_sweep_left_behind_in(folders) {
            Ok(0) => {}
            Ok(n) => tracing::warn!("Held items: took {n} held file(s) a crash had left in a served folder out of it"),
            Err(e) => tracing::error!("Held items sweep failed: {e}"),
        }
        // Last, after every sweep above that deletes files: a video's poster picture whose video is
        // no longer beside it (a relay stopped between the two deletes), 2026-11-06.
        let lone: usize = [folders.uploads, folders.members, folders.waiting].into_iter().map(super::files::sweep_lone_posters).sum();
        if lone > 0 {
            tracing::info!("Poster pictures: removed {lone} whose video was gone");
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    fn fresh_db(tag: &str) -> Storage {
        Storage::open_temp_dir(&format!("expiry_{tag}"))
    }

    /// The log linked servers catch up from keeps its rows for its days and no longer, on a server too quiet for the
    /// five hundred frames after which adding one cleans it.
    ///
    /// Seen red SEENRED.
    #[test]
    fn the_maintenance_pass_cleans_the_linked_servers_log() {
        let db = fresh_db("fed_log");
        let old = db.fed_outbox_append("key_card", "ann", 0, "", "{}").unwrap();
        let new = db.fed_outbox_append("key_card", "bo", 0, "", "{}").unwrap();
        let eight_days_ago = super::super::now_millis() as i64 - 8 * 86_400_000;
        db.with_conn(|c| c.execute("UPDATE federation_outbox SET created_at = ?1 WHERE seq = ?2", params![eight_days_ago, old])).unwrap();
        let _ = db.run_expiry_sweeps();
        let left: Vec<i64> = db.fed_outbox_after(0, 10).unwrap().iter().map(|r| r.seq).collect();
        assert_eq!(left, [new], "what the log still holds after the pass");
    }

    /// The pass the relay runs at start, every six hours and after a settings change culls
    /// the erased accounts: one past its window and one over the cap are both gone after it,
    /// while the newest stays.
    ///
    /// Seen red 2026-10-04 with the erased-accounts sweep taken out of `run_expiry_sweeps`:
    /// "assertion `left == right` failed: the maintenance pass left erased accounts on disk /
    /// left: 3 / right: 1".
    #[test]
    fn the_maintenance_pass_culls_erased_accounts() {
        let db = fresh_db("cull");
        let mut s = db.get_server_settings().unwrap();
        s.erased_accounts_ttl_days = 30;
        s.erased_accounts_cap = 1;
        assert!(db.set_server_settings(&s, "admin_key").unwrap());
        let today = super::super::dms::unix_day_now();
        for (key, day) in [("expired", today - 40), ("over_cap", today - 3), ("newest", today)] {
            let fp = db.erased_account_fingerprint(key);
            db.with_conn(|c| {
                c.execute(
                    "INSERT INTO erased_accounts (fingerprint, erased_day, ttl_days) VALUES (?1, ?2, 30)",
                    params![fp, day],
                )
            })
            .unwrap();
        }
        let _ = db.run_expiry_sweeps();
        assert_eq!(db.erased_accounts_count().unwrap(), 1, "the maintenance pass left erased accounts on disk");
        assert!(db.erased_account_remembered("newest"), "the pass dropped the newest instead of the oldest");
    }

    /// The pass is what every caller runs: relay start and the six-hour pass in relay/mod.rs,
    /// and the settings update (handlers/server_settings_update.rs, which relay.rs hands every
    /// `server_settings_update` to), after it saved; the last two through handlers/keep_time.rs, which
    /// tells the apps what went. (The storage test above shows the pass culls; this shows the relay
    /// runs it.)
    ///
    /// Seen red 2026-10-04 with the call taken out of the settings update: "relay.rs: a saved
    /// settings change does not run the expiry pass". The update moved into its own handler
    /// file in the world-clock merge (2026-10-04); the test follows it there and also checks
    /// relay.rs still hands the message to that handler.
    #[test]
    fn the_relay_runs_the_pass_at_start_on_its_timer_and_after_a_settings_change() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let mod_rs = std::fs::read_to_string(root.join("src/relay/mod.rs")).unwrap();
        let start = mod_rs.find("pub async fn run_relay()").expect("run_relay");
        let body = &mod_rs[start..];
        assert!(body.contains("db.run_expiry_sweeps()"), "relay/mod.rs: the start does not run the expiry pass");
        assert!(body.contains("handlers::keep_time::sweep_all(&"), "relay/mod.rs: the six-hour pass does not run the expiry pass");
        assert!(body.contains("handlers::keep_time::watch("), "relay/mod.rs: the rooms that keep minutes are not cleaned every minute");
        let sweeps = std::fs::read_to_string(root.join("src/relay/handlers/keep_time.rs")).unwrap();
        assert!(sweeps.contains("run_expiry_sweeps()"), "handlers/keep_time.rs: sweep_all does not run the expiry pass");
        assert!(!mod_rs.contains("mailbox_expire("), "relay/mod.rs expires the mailbox by hand instead of through the pass");
        let relay_rs = std::fs::read_to_string(root.join("src/relay/relay.rs")).unwrap();
        let arm = relay_rs.find("RelayMessage::ServerSettingsUpdate { .. } =>").expect("relay.rs: the settings update arm");
        // The arm's body is one call; it sits within a few lines of the pattern.
        let call = relay_rs[arm..].find("server_settings_update::handle(");
        assert!(
            call.is_some_and(|at| at < 400),
            "relay.rs: the settings update arm no longer hands the message to handlers/server_settings_update.rs"
        );
        let handler = std::fs::read_to_string(root.join("src/relay/handlers/server_settings_update.rs")).unwrap();
        let upd = handler.find("RelayMessage::ServerSettingsUpdate {").expect("the settings update handler");
        let saved = upd + handler[upd..].find("Ok(true) =>").expect("its saved branch");
        let next_arm = saved + handler[saved..].find("Ok(false) =>").expect("its next branch");
        assert!(handler[saved..next_arm].contains("keep_time::sweep_all("), "server_settings_update.rs: a saved settings change does not run the expiry pass");
    }
}
