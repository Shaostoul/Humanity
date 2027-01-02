//! SQLite persistence for relay message history and peers.
//!
//! Security note: The security of the Humanity protocol lives in the
//! cryptographic object layer (objects signed with Dilithium3 / ML-DSA-65, and what is private
//! sealed before it arrives, under AES-256-GCM: docs/reference/cryptography.md), not in the
//! storage layer. SQLite is just the container for signed, tamper-evident objects.

use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;
use tracing::info;

/// A persisted pinned message record.
#[derive(Debug, Clone)]
pub struct PinnedMessageRecord {
    pub channel: String,
    pub from_key: String,
    pub from_name: String,
    pub content: String,
    pub original_timestamp: u64,
    pub pinned_by: String,
    pub pinned_at: u64,
}

/// A persisted emoji reaction record.
#[derive(Debug, Clone)]
pub struct ReactionRecord {
    pub target_from: String,
    pub target_timestamp: u64,
    pub emoji: String,
    pub reactor_key: String,
    pub reactor_name: String,
}

/// A project task record from the database.
#[derive(Debug, Clone)]
pub struct TaskRecord {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub assignee: Option<String>,
    pub created_by: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub position: i64,
    pub labels: String,
    pub project: String,
}

/// A task comment record from the database.
#[derive(Debug, Clone)]
pub struct TaskCommentRecord {
    pub id: i64,
    pub task_id: i64,
    pub author_key: String,
    pub author_name: String,
    pub content: String,
    pub created_at: i64,
}

/// A cached link preview record.
#[derive(Debug, Clone)]
pub struct LinkPreviewRecord {
    pub url: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub site_name: Option<String>,
    pub fetched_at: i64,
}

/// A voice channel record from the database.
#[derive(Debug, Clone)]
pub struct VoiceChannelRecord {
    pub id: i64,
    pub name: String,
    pub position: i64,
    pub created_by: Option<String>,
    pub created_at: i64,
}

/// A project record from the database (re-exported from projects.rs).
pub use projects::ProjectRecord;

/// A listing review record (re-exported from reviews.rs).
pub use reviews::ReviewRecord;

/// A server member record (re-exported from members.rs).
pub use members::MemberRecord;

/// A signed profile record (re-exported from signed_profiles.rs).
pub use signed_profiles::SignedProfileRecord;

/// A generic signed object record from the Phase 0 PQ substrate.
pub use signed_objects::{
    MARKET_OBJECTS, MAX_SIGNED_OBJECT_PAYLOAD, NOT_IN_ITS_ONE_FORM, SignedObjectRecord, author_fingerprint, compute_object_id,
    stored_payload,
};

/// DID resolution: DID → current Dilithium3 pubkey + first/last-seen metadata.
pub use dids::DidResolution;

/// Verifiable Credential index row (Phase 1 PR 2).
pub use credentials::{CredentialIndex, extract_subject_did};

/// Multi-layer trust score (Phase 2 PR 1).
pub use trust_score::{SubScores, TrustInputs, TrustScore};

/// Governance: proposals + votes + tally (Phase 5 PR 1).
pub use governance::{ProposalIndex, ProposalTally, MAX_VOTE_WEIGHT};

/// AI-as-citizen status (Phase 8 PR 1).
pub use ai_status::{AiStatus, SubjectClass};

/// Recovery through trusted people (2026-10-21): the pieces, asks and answers the server keeps.
pub use recovery::{AskView, OpenAsk, RecoveryRefusal, RecoverySetupView};

/// Per-observer per-issuer continuous trust (Phase 3 PR 2).
pub use issuer_trust::{IssuerTrustRow, NEUTRAL_TRUST, MAX_DELTA};

/// Multi-AI agent coordination tracking (v0.116.0).
pub use agent_sessions::{AgentSessionRow, CLAIM_TIMEOUT_SECS};

/// Whoever this server's market leaves out (handlers/market_access.rs).
pub use marketplace::KEPT_OUT;

/// A marketplace listing record from the database.
#[derive(Debug, Clone)]
pub struct MarketplaceListing {
    pub id: String,
    pub seller_key: String,
    pub seller_name: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub category: String,
    pub condition: Option<String>,
    pub price: Option<String>,
    pub payment_methods: Option<String>,
    pub location: Option<String>,
    pub images: Option<String>,
    pub status: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// A listing image record from the database.
#[derive(Debug, Clone)]
pub struct ListingImage {
    pub id: i64,
    pub listing_id: String,
    pub url: String,
    pub position: i32,
    pub created_at: String,
}

/// A federated server record from the database.
#[derive(Debug, Clone)]
pub struct FederatedServer {
    pub server_id: String,
    pub name: String,
    pub url: String,
    pub public_key: Option<String>,
    pub trust_tier: i32,
    pub accord_compliant: bool,
    pub status: String,
    pub last_seen: Option<i64>,
    pub added_at: i64,
}

/// A push notification subscription record.
#[derive(Debug, Clone)]
pub struct PushSubscriptionRecord {
    pub public_key: String,
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

/// Persistent storage backed by SQLite.
///
/// ## Connection model (R3 concurrency work)
///
/// SQLite in WAL mode allows **one writer + many concurrent readers**. To get
/// that benefit we split the connections by role:
///
/// * `conn` — the SINGLE dedicated **writer**, behind a `Mutex`. Every write
///   (INSERT/UPDATE/DELETE/CREATE, transactions, `last_insert_rowid()`) goes
///   here, serialized, exactly as WAL requires. Reached via
///   [`Storage::with_conn`] and [`Storage::with_conn_mut`] — signatures
///   unchanged so the 30 storage modules' ~300 call sites compile untouched.
///
///   IMPORTANT: `with_conn` is used pervasively for WRITES today (e.g.
///   `dms::mailbox_put` does `INSERT … ; last_insert_rowid()`), so it MUST
///   stay on the writer. Do not "optimize" it onto the read pool.
///
/// * `read_pool` — a small pool of **read-only** connections (see
///   [`pool`]). Reached via [`Storage::with_read_conn`]. A path may use this
///   ONLY if its closure is CERTAIN to be read-only; the pooled connections are
///   physically read-only, so a stray write fails loudly instead of corrupting.
///   This is the opt-in surface that lets independent reads run in parallel
///   instead of serializing on the writer mutex.
pub struct Storage {
    pub(crate) conn: Mutex<Connection>,
    /// Pool of read-only connections for concurrent reads. See [`pool`] and
    /// [`Storage::with_read_conn`].
    pub(crate) read_pool: pool::ReadPool,
    /// The secret erased accounts are remembered under (a keyed one-way fingerprint of the
    /// key, never the key), read from or created beside this database at open. See
    /// [`erased_accounts`] (BUG-135, 2026-10-04).
    pub(crate) erase_secret: [u8; 32],
    /// False when that secret could not be read or kept (a damaged or unwritable
    /// `erased-accounts.key`): this run uses a secret of its own, so the erases remembered now
    /// are forgotten at the next start. Reported by /health (`erase_memory`) and `just brief`.
    pub(crate) erase_secret_kept: bool,
    /// Continuous backup (2026-10-22, relay/backup_stream): the capturer that follows this
    /// database's write-ahead log, and what the Backups panel shows. Empty until
    /// `backup_stream_install` (relay start) or the panel turns it on.
    pub(crate) stream: crate::relay::backup_stream::Slot,
    /// The held folder's one lock (2026-11-20, the owner branch's second review, R4): an owner
    /// change's swap, clearing its new parts, the stray sweep and destroying a copy each hold it, so
    /// none runs inside another (storage/owner_handover.rs).
    pub(crate) held_swap: Mutex<()>,
    /// Who holds the writer connection and who waits for it, for how long, while that is measured (world_lock.rs): whoever waits
    /// here holds up a whole processor core of the relay, and the crowd's beats with it.
    pub(crate) times: crate::relay::world_lock::WorldTimes,
    /// Test builds only (BUG-159): the temporary database (or folder) this storage was opened
    /// on by `open_temp`, `open_temp_dir` or `open_sharing`, deleted when the last holder of it
    /// is dropped. Declared last so it is dropped after the writer and the read pool have
    /// closed the file.
    #[cfg(test)]
    pub(crate) temp: Option<std::sync::Arc<humanity_core::test_temp::TempPath>>,
}

/// Shared timestamp helper used by multiple submodules.
pub(crate) fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl Storage {
    /// Execute a closure with the **writer** connection (locked).
    ///
    /// This is the write path AND the default catch-all read path. It is used
    /// pervasively for writes today (INSERT/UPDATE/DELETE, and crucially
    /// `last_insert_rowid()` immediately after an INSERT — e.g.
    /// `dms::mailbox_put`), so it MUST run on the single writer connection.
    /// Do NOT reroute this onto the read pool: a write through a read-only
    /// connection would fail, and `last_insert_rowid()` must be read on the
    /// same connection that did the INSERT.
    ///
    /// Reads that are provably read-only can opt into [`with_read_conn`] for
    /// concurrency; everything else stays here. A panic inside a closure no longer poisons the
    /// connection for good (conn_lock.rs, the owner branch's sixth review, L3).
    #[track_caller]
    pub(crate) fn with_conn<F, T>(&self, f: F) -> T
    where
        F: FnOnce(&Connection) -> T,
    {
        let by = std::panic::Location::caller();
        conn_lock::aside(|| {
            let asked = self.times.now();
            let conn = self.lock_conn();
            let _kept = self.times.kept(by, "the database", asked);
            f(&conn)
        })
    }

    /// Like `with_conn` but provides a mutable reference (needed for
    /// transactions). Also the writer connection.
    #[track_caller]
    pub(crate) fn with_conn_mut<F, T>(&self, f: F) -> T
    where
        F: FnOnce(&mut Connection) -> T,
    {
        let by = std::panic::Location::caller();
        conn_lock::aside(|| {
            let asked = self.times.now();
            let mut conn = self.lock_conn();
            let _kept = self.times.kept(by, "the database", asked);
            f(&mut conn)
        })
    }

    /// Execute a **read-only** closure on a pooled connection, enabling
    /// concurrent reads (WAL allows many simultaneous readers).
    ///
    /// Use this ONLY when the closure is CERTAIN to be read-only (`SELECT` /
    /// `PRAGMA` reads / `query_row` / `query_map`). The pooled connections are
    /// opened `SQLITE_OPEN_READ_ONLY`, so any write attempted through here fails
    /// at the SQLite layer ("attempt to write a readonly database") rather than
    /// corrupting data — a mis-route is caught, not silent. When in doubt, use
    /// [`with_conn`] (the writer); erring toward the writer is always correct,
    /// just less parallel.
    ///
    /// On pool exhaustion (all connections checked out longer than the pool's
    /// checkout timeout) this returns a `SQLITE_BUSY` error rather than
    /// panicking, so a caller can degrade gracefully or fall back to
    /// [`with_conn`]. The closure therefore receives `Result<&Connection, _>`
    /// only indirectly: the pool-acquisition error is surfaced as the closure's
    /// `T` is wrapped — see the signature. To keep call sites simple, callers
    /// get the connection directly and any pool error is mapped into a
    /// `rusqlite::Error`; closures that already return `Result<_, rusqlite::Error>`
    /// compose cleanly via `?`.
    pub(crate) fn with_read_conn<F, T>(&self, f: F) -> Result<T, rusqlite::Error>
    where
        F: FnOnce(&Connection) -> Result<T, rusqlite::Error>,
    {
        // Acquire a read connection from the pool. A checkout failure (pool
        // exhausted past the timeout, or a connection failed validation) is
        // folded into the rusqlite error channel as SQLITE_BUSY so callers can
        // treat it like any other transient DB error / fall back to the writer.
        let conn = self.read_pool.get().map_err(|e| {
            rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                Some(format!("read pool checkout failed: {e}")),
            )
        })?;
        f(&conn)
    }

    /// Open the relay's database at start: check it, upgrade it, and restore a backup only when
    /// the FILE is damaged. The boot-path entry point (`run_relay`); the plain [`Storage::open`]
    /// below is the upgrade on its own, used by tests and tools.
    ///
    /// A start, step by step (BUG-230, 2026-11-03: until then any error from the open, an
    /// upgrade step the code got wrong included, sent the file to recovery, so a bad release
    /// moved the newest data aside and started on an older backup):
    ///   1. THE CHECK, before any upgrade step touches the file: open it READ-ONLY and run
    ///      `PRAGMA quick_check` (`Storage::check_readonly`). No file yet is a new database.
    ///      Only this phase can call a file damaged: SQLite saying it is not a database or is
    ///      malformed, or quick_check listing damage.
    ///   2. A file that could not be checked for a reason that says nothing about its bytes (its
    ///      permissions, a lock another program holds, the disk): refuse to start, nothing
    ///      moved ([`OpenFailure::NotChecked`]).
    ///   3. A healthy file: [`Storage::open`], the upgrade, all of it in one transaction. A step
    ///      that fails is the code's fault, not the file's: the transaction is undone, the file
    ///      is left byte for byte as it was, and the start stops with the step named
    ///      ([`OpenFailure::UpgradeFailed`]). The previous release still opens that file.
    ///   4. A damaged file: recovery, as since 2026-05-21. Walk the backups newest-first (both
    ///      layers: the caller's dir, the VPS script's 30-minute rotation, and the in-process
    ///      6-hour rotation beside the live DB, `<db_dir>/backups`), checking each READ-ONLY;
    ///      sealed ones (.db.enc, 2026-08-23) are unsealed to a scratch file first. The first
    ///      that passes and holds a relay schema is copied beside the live file and checked
    ///      again; then the damaged file is kept as `<path>.corrupt-<ts>` (for forensics, never
    ///      deleted) and the copy takes its place, so `relay.db` is never missing (a missing one
    ///      would start as a fresh, empty database). Then step 3 on the restored copy.
    ///   5. No backup passes: the damaged file is left in place and the start refuses
    ///      ([`OpenFailure::Damaged`]), rather than run on damage or start empty. The boot site
    ///      panics with the words: a loud, visible failure the watchdog flags. Operator decides.
    ///
    /// Added after the 2026-05-21 incident review (TIER 1 #3 SQLite WAL corruption recovery).
    /// What the operator sees in each case: docs/INCIDENT-PLAYBOOK.md, "The relay will not start
    /// after an update".
    pub fn open_resilient(path: &Path, backups_dir: &Path) -> Result<Self, OpenFailure> {
        // 1. The check, before anything writes.
        let damage = if !path.exists() {
            None
        } else {
            match Self::check_readonly(path) {
                Checked::Healthy => None,
                Checked::Damaged(found) => Some(found),
                // 2. Not damage: nothing to recover from.
                Checked::NotChecked(error) => return Err(OpenFailure::NotChecked { path: path.to_path_buf(), error }),
            }
        };
        // 3. A healthy file (or none yet): the upgrade. Its failure is never sent to recovery.
        let Some(damage) = damage else {
            return Self::open(path).map_err(|failed| OpenFailure::UpgradeFailed { path: path.to_path_buf(), failed, restored_from: None });
        };

        // 4. Recovery: newest-first, restore the first backup that passes.
        tracing::error!("The database at {} is damaged ({damage}). Looking for the newest backup that passes the check.", path.display());
        let mut candidates = Self::list_backups(backups_dir);
        let inproc_dir = backup_crypto::key_dir_for_db(path).join("backups");
        if inproc_dir != backups_dir {
            candidates.extend(Self::list_backups(&inproc_dir));
        }
        // Newest first across both layers.
        candidates.sort_by_key(|p| {
            std::cmp::Reverse(
                std::fs::metadata(p).and_then(|m| m.modified()).ok()
            )
        });
        tracing::warn!("Recovery: {} backup candidate(s) across {} and {}", candidates.len(), backups_dir.display(), inproc_dir.display());
        let backup_key = backup_crypto::load_or_create_key(&backup_crypto::key_dir_for_db(path));
        let scratch = backups_dir.join("restore-scratch.db");
        let restoring = std::path::PathBuf::from(format!("{}.restoring", path.display()));
        let mut restored: Option<std::path::PathBuf> = None;
        for candidate in &candidates {
            let backup: &Path = if backup_crypto::is_encrypted_backup(candidate) {
                let Some(ref key) = backup_key else {
                    tracing::warn!("Recovery: {} is sealed but no backup key is loadable; trying older", candidate.display());
                    continue;
                };
                if let Err(e) = backup_crypto::decrypt_file(key, candidate, &scratch) {
                    tracing::warn!("Recovery: could not unseal {} ({e}); trying older", candidate.display());
                    continue;
                }
                &scratch
            } else {
                candidate
            };
            if !Self::is_restorable_backup(backup) {
                tracing::warn!("Recovery: backup {} fails the check or holds no relay database; trying older", candidate.display());
                continue;
            }
            // Copy it beside the live file and check the copy, before anything is moved.
            if let Err(e) = std::fs::copy(backup, &restoring) {
                tracing::error!("Recovery: could not copy backup {} beside the database ({e}); trying older", candidate.display());
                let _ = std::fs::remove_file(&restoring);
                continue;
            }
            if !matches!(Self::check_readonly(&restoring), Checked::Healthy) {
                tracing::error!("Recovery: the copy of backup {} fails the check; trying older", candidate.display());
                let _ = std::fs::remove_file(&restoring);
                continue;
            }
            // Keep the damaged file aside, then put the copy in its place.
            let Some(kept) = Self::quarantine_corrupt(path) else {
                let _ = std::fs::remove_file(&restoring);
                break;
            };
            if let Err(e) = std::fs::rename(&restoring, path) {
                tracing::error!("Recovery: could not put the copy of backup {} in place ({e})", candidate.display());
                let _ = std::fs::remove_file(&restoring);
                break;
            }
            tracing::warn!("DB RECOVERED from backup {}; the damaged file is kept as {}", candidate.display(), kept.display());
            restored = Some(candidate.clone());
            break;
        }
        // Never leave a decrypted scratch copy behind, whichever way the loop ended.
        let _ = std::fs::remove_file(&scratch);

        match restored {
            // Step 3 on the restored copy: an upgrade that fails on it stops the start the same
            // way, the copy left as it was (the next start finds it healthy and moves nothing).
            Some(from) => Self::open(path).map_err(|failed| OpenFailure::UpgradeFailed { path: path.to_path_buf(), failed, restored_from: Some(from) }),
            // 5. No healthy backup (or it could not be put in place). Fail loud, the damaged
            // file where it was.
            None => Err(OpenFailure::Damaged { path: path.to_path_buf(), backups: vec![backups_dir.to_path_buf(), inproc_dir], damage }),
        }
    }

    /// Check a database file WITHOUT changing it: open it read-only and run `PRAGMA quick_check`.
    /// Read-only matters: no upgrade step, and no write of any kind, may run before the verdict
    /// (BUG-230), and a backup we might not use must not be touched.
    ///
    /// quick_check, not integrity_check: quick_check reads every page of every b-tree, the
    /// freelist and every record, which is the damage a disk does (torn or overwritten pages, a
    /// file cut short); integrity_check also checks that each index holds exactly its table's
    /// rows, which takes many times longer on a large database at every start, and the one kind
    /// of damage it adds is repaired in place with `REINDEX`, where restoring an older backup
    /// over it would lose everything written since that backup.
    fn check_readonly(path: &Path) -> Checked {
        use rusqlite::OpenFlags;
        let conn = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX) {
            Ok(c) => c,
            Err(e) => return Checked::of_error(e),
        };
        let found = conn.prepare("PRAGMA quick_check").and_then(|mut statement| {
            let rows = statement.query_map([], |r| r.get::<_, String>(0))?;
            rows.take(5).collect::<Result<Vec<String>, _>>()
        });
        match found {
            Ok(rows) if rows.len() == 1 && rows[0] == "ok" => Checked::Healthy,
            Ok(rows) => Checked::Damaged(format!("quick_check found: {}", rows.join("; "))),
            Err(e) => Checked::of_error(e),
        }
    }

    /// A backup that may be put in the live file's place: it passes the check AND holds a relay
    /// database. SQLite opens a file of no bytes as an empty database, which passes; restoring
    /// one would start the relay on nothing, a wipe that looks like a recovery.
    fn is_restorable_backup(path: &Path) -> bool {
        if !matches!(Self::check_readonly(path), Checked::Healthy) {
            return false;
        }
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX)
            .and_then(|c| c.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'messages'", [], |r| r.get::<_, i64>(0)))
            .map(|n| n == 1)
            .unwrap_or(false)
    }

    /// List `relay-*.db` backups in `backups_dir`, newest-first by mtime.
    fn list_backups(backups_dir: &Path) -> Vec<std::path::PathBuf> {
        let mut entries: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(backups_dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_name()?.to_str()?;
                // Both naming schemes (in-process `relay_`, VPS script
                // `relay-`) and both storage forms (legacy plain .db,
                // sealed .db.enc from the 2026-08-23 encryption).
                let named = name.starts_with("relay-") || name.starts_with("relay_");
                let typed = name.ends_with(".db") || name.ends_with(".db.enc");
                if named && typed {
                    let mtime = e.metadata().ok()?.modified().ok()?;
                    Some((mtime, p))
                } else {
                    None
                }
            })
            .collect();
        entries.sort_by(|a, b| b.0.cmp(&a.0)); // newest first
        entries.into_iter().map(|(_, p)| p).collect()
    }

    /// Keep a damaged database aside as `<path>.corrupt-<ts>` (its -wal and -shm beside it) for
    /// forensics, before a backup's copy takes its place. Never deleted.
    ///
    /// The main file is hard-linked (or copied, where links are not possible), not moved, so
    /// `path` is never missing: the checked copy is renamed over it afterwards in one step. (Until
    /// BUG-230's fix it was moved first and the backup copied after, so a copy that failed, on a
    /// full disk say, left no `relay.db`, and the next start made a fresh, empty one.) Its -wal and
    /// -shm are moved, since a log left beside the restored copy would be replayed into it. None
    /// when any of that could not be done: the restore then does not happen, because a damaged
    /// file is still the newest data there is.
    fn quarantine_corrupt(path: &Path) -> Option<std::path::PathBuf> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // Two restores within one second must not share a name (a copy would overwrite the first).
        let mut kept = std::path::PathBuf::from(format!("{}.corrupt-{ts}", path.display()));
        let mut n = 1;
        while kept.exists() {
            n += 1;
            kept = std::path::PathBuf::from(format!("{}.corrupt-{ts}-{n}", path.display()));
        }
        if let Err(e) = std::fs::hard_link(path, &kept).or_else(|_| std::fs::copy(path, &kept).map(|_| ())) {
            tracing::error!("quarantine: could not keep {} aside as {} ({e}); not restoring over it", path.display(), kept.display());
            return None;
        }
        tracing::warn!("quarantine: kept {} as {}", path.display(), kept.display());
        for suffix in ["-wal", "-shm"] {
            let src = std::path::PathBuf::from(format!("{}{suffix}", path.display()));
            if src.exists() {
                let dst = std::path::PathBuf::from(format!("{}{suffix}", kept.display()));
                match std::fs::rename(&src, &dst) {
                    Ok(()) => tracing::warn!("quarantine: moved {} -> {}", src.display(), dst.display()),
                    // The -wal goes first, so nothing else has moved yet: stop here.
                    Err(e) if suffix == "-wal" => {
                        tracing::error!("quarantine: could not move {} aside ({e}); not restoring over it", src.display());
                        return None;
                    }
                    // A -shm is only an index of the -wal, which the first connection to open
                    // the restored copy rebuilds, so one left behind does no harm.
                    Err(e) => tracing::warn!("quarantine: could not move {} aside ({e}); SQLite rebuilds it", src.display()),
                }
            }
        }
        Some(kept)
    }

    /// Open or create the database at the given path, and bring it to this code's shape: the
    /// upgrade, every step of it in ONE transaction (`UpgradeTransaction` in start.rs, BUG-230,
    /// 2026-11-03). A step that fails undoes all of them, so the file is left as it was and the
    /// release before still opens it; the error names the step ([`UpgradeFailed`]: its line here,
    /// and what SQLite said). Until then each step committed on its own, so a failure, or a crash
    /// part way, left a half-upgraded file whose next start skipped what its probes saw as done
    /// (the two-ALTER `reply_to` step, the four `max_uploads_per_user_*` ALTERs and the copy of
    /// the old value into them, and others).
    ///
    /// `open_resilient` checks the file before calling this; tests and tools call it directly.
    pub fn open(path: &Path) -> Result<Self, UpgradeFailed> {
        let mut writer = Connection::open(path)?;

        // Enable WAL mode for better concurrent read/write performance.
        // secure_delete=ON zeroes the bytes of deleted rows in the main DB file
        // rather than leaving them as free-page slack (audit 2026-06-12: hard-deleted
        // PUBLIC messages used to linger recoverable in free pages). Deletes go through
        // this writer connection, so enabling it here covers them. Negligible cost at
        // our delete volume. It does NOT scrub the WAL or rotating backups, see the
        // bulk-wipe checkpoint in channels.rs and the documented residual in
        // docs/reference/retention_and_deletion_semantics.md.
        // Outside the transaction: SQLite cannot change the journal mode inside one (every relay
        // database is in WAL mode already, so on one this changes nothing).
        writer.execute_batch("PRAGMA journal_mode=WAL; PRAGMA secure_delete=ON;")?;

        // THE UPGRADE'S ONE TRANSACTION, from here to `upgrade.commit()` below. A `?` that returns
        // early drops it, which undoes every step. SQLite runs CREATE, ALTER and DROP inside a
        // transaction. What it cannot run inside one waits for the commit: the checkpoint that
        // folds a dropped table's zeroed pages into the file (`scrub_wal`). The transaction holds
        // the writer until it ends, so every step reaches the connection through it (`conn`).
        let upgrade = UpgradeTransaction::begin(&mut writer)?;
        let conn: &Connection = &upgrade;
        let mut scrub_wal = false;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS messages (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                msg_type  TEXT NOT NULL,
                from_key  TEXT,
                from_name TEXT,
                content   TEXT,
                timestamp INTEGER NOT NULL,
                signature TEXT,
                raw_json  TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_messages_timestamp
                ON messages(timestamp);

            -- Add channel_id column if it doesn't exist (migration).
            -- SQLite doesn't have IF NOT EXISTS for ALTER TABLE, so we handle it in code.

            CREATE TABLE IF NOT EXISTS peers (
                public_key  TEXT PRIMARY KEY,
                display_name TEXT,
                last_seen   INTEGER NOT NULL
            );

            -- Full-PQ cutover (v0.262.33): `public_key` is the
            -- Dilithium3 public-key hex (THE identity; DID derives from
            -- it). Ed25519 never reaches the
            -- relay. `kyber_public` = recipient ML-KEM-768 encapsulation
            -- key (base64) for E2EE DMs. No ecdh/dilithium_public cols
            -- (dual-stack scaffolding trimmed).
            CREATE TABLE IF NOT EXISTS registered_names (
                name        TEXT NOT NULL COLLATE NOCASE,
                public_key  TEXT NOT NULL,
                kyber_public TEXT DEFAULT NULL,
                registered_at INTEGER NOT NULL,
                PRIMARY KEY (name, public_key)
            );

            CREATE INDEX IF NOT EXISTS idx_registered_names_name
                ON registered_names(name COLLATE NOCASE);

            -- A key's names (2026-11-29): looked up by key in the erase, a kick, the member
            -- directory's join and the name checks; the primary key starts with the name.
            CREATE INDEX IF NOT EXISTS idx_registered_names_key
                ON registered_names(public_key);

            CREATE TABLE IF NOT EXISTS link_codes (
                code        TEXT PRIMARY KEY,
                name        TEXT NOT NULL COLLATE NOCASE,
                created_by  TEXT NOT NULL,
                created_at  INTEGER NOT NULL,
                expires_at  INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS channels (
                id          TEXT PRIMARY KEY,
                name        TEXT NOT NULL,
                description TEXT,
                created_by  TEXT,
                created_at  INTEGER NOT NULL,
                local_only  INTEGER DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS invite_codes (
                code        TEXT PRIMARY KEY,
                created_by  TEXT NOT NULL,
                created_at  INTEGER NOT NULL,
                expires_at  INTEGER NOT NULL,
                used_by     TEXT
            );

            CREATE TABLE IF NOT EXISTS user_roles (
                public_key  TEXT PRIMARY KEY,
                role        TEXT NOT NULL DEFAULT 'user'
            );

            CREATE TABLE IF NOT EXISTS banned_keys (
                public_key  TEXT PRIMARY KEY,
                banned_at   INTEGER NOT NULL,
                name        TEXT NOT NULL DEFAULT ''
            );

            -- v0.246: mute is orthogonal to roles. The OLD /mute set
            -- user_roles.role=muted which clobbered the user real role
            -- (donor/verified/mod) and /unmute reset it to a bogus user
            -- role (data loss). This table records a mute WITHOUT
            -- touching the role, so unmute leaves the original role
            -- intact. The name column is captured so the mod Muted-users
            -- panel can show who it is. Created fresh on every startup
            -- so existing DBs pick it up with no ALTER needed.
            CREATE TABLE IF NOT EXISTS muted_members (
                public_key  TEXT PRIMARY KEY,
                muted_at    INTEGER NOT NULL,
                name        TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS user_uploads (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                public_key  TEXT NOT NULL,
                filename    TEXT NOT NULL,
                uploaded_at INTEGER NOT NULL,
                -- Shared-file library (v0.675): shared=1 files are publicly
                -- LISTED via GET /api/uploads and exempt from the per-user
                -- media FIFO (a shared .blend must not vanish because its
                -- uploader posted four chat photos). original_name keeps the
                -- human filename (the stored name is timestamp-mangled).
                shared        INTEGER NOT NULL DEFAULT 0,
                original_name TEXT NOT NULL DEFAULT '',
                size_bytes    INTEGER NOT NULL DEFAULT 0,
                -- A video's poster picture (2026-11-06, docs/design/media-player.md, Rung 2:
                -- the poster picture): its size, kept beside the video as <filename>.poster.jpg.
                poster_bytes  INTEGER NOT NULL DEFAULT 0,
                -- The chat room the file was posted in (BUG-282, 2026-11-07; upload_rooms.rs): a
                -- file bound to a room that does not read at Anyone is served to its readers alone.
                -- '' for a file never posted in a room. ALTER-added below for older databases.
                room          TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_user_uploads_key
                ON user_uploads(public_key, id);

            CREATE TABLE IF NOT EXISTS reactions (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                target_from     TEXT NOT NULL,
                target_timestamp INTEGER NOT NULL,
                emoji           TEXT NOT NULL,
                reactor_key     TEXT NOT NULL,
                reactor_name    TEXT NOT NULL DEFAULT '',
                channel         TEXT NOT NULL DEFAULT 'global',
                created_at      INTEGER NOT NULL,
                UNIQUE(target_from, target_timestamp, emoji, reactor_key)
            );

            CREATE INDEX IF NOT EXISTS idx_reactions_target
                ON reactions(target_from, target_timestamp);
            CREATE INDEX IF NOT EXISTS idx_reactions_channel
                ON reactions(channel);

            CREATE TABLE IF NOT EXISTS pinned_messages (
                id                INTEGER PRIMARY KEY AUTOINCREMENT,
                channel           TEXT NOT NULL,
                from_key          TEXT NOT NULL,
                from_name         TEXT NOT NULL,
                content           TEXT NOT NULL,
                original_timestamp INTEGER NOT NULL,
                pinned_by         TEXT NOT NULL,
                pinned_at         INTEGER NOT NULL,
                UNIQUE(channel, from_key, original_timestamp)
            );

            CREATE INDEX IF NOT EXISTS idx_pinned_channel
                ON pinned_messages(channel);"
        )?;

        // Server state key-value store (for persisting lockdown, etc.).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS server_state (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );"
        )?;

        // ── Game-state persistence (relay game-world durability) ──
        // The server-authoritative GameWorld (entities/positions/game_time)
        // and per-player quest/XP/reputation used to live ONLY in memory and
        // reset on every relay restart. These two tables make them durable.
        // See storage/game_persistence.rs for the full rationale.
        //
        //   game_world_snapshots — one row per logical world. snapshot_json is
        //   the opaque serialized world blob (entities + the two scalars);
        //   game_time + next_entity_id are also broken out as columns for cheap
        //   inspection without parsing the JSON.
        //
        //   player_progress — one row per player (their Dilithium pubkey hex).
        //   completed_quests is a JSON array string (SQLite has no array type,
        //   matching how project_tasks.labels is stored).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_world_snapshots (
                world_id        TEXT PRIMARY KEY,
                snapshot_json   TEXT NOT NULL,
                game_time       REAL NOT NULL DEFAULT 0,
                next_entity_id  INTEGER NOT NULL DEFAULT 1,
                updated_at      INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS player_progress (
                public_key       TEXT PRIMARY KEY,
                current_quest    TEXT,
                completed_quests TEXT NOT NULL DEFAULT '[]',
                xp               INTEGER NOT NULL DEFAULT 0,
                reputation       INTEGER NOT NULL DEFAULT 0,
                updated_at       INTEGER NOT NULL DEFAULT 0
            );"
        )?;

        // Game-world bans (v0.474), DELIBERATELY SEPARATE from chat's
        // banned_keys (above). A game ban blocks a player from the shared 3D
        // world only; chat stays fully accessible. character_id NULL = an
        // account-wide game ban (the v1 default); the composite PK leaves room
        // for per-character bans (SQLite treats NULL as distinct in a PK).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_banned_keys (
                public_key   TEXT NOT NULL,
                character_id TEXT,
                reason       TEXT NOT NULL DEFAULT '',
                banned_by    TEXT NOT NULL DEFAULT '',
                banned_at    INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (public_key, character_id)
            );"
        )?;

        // Who holds which plot of the ship (increment 1b, storage/plots.rs).
        // Ownership only: plot geometry stays in the ship file. Its own batch;
        // `last_here_day` comes with the ALTER below.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_plots (
                world_id    TEXT NOT NULL,
                plot_id     TEXT NOT NULL,
                owner_did   TEXT NOT NULL,
                assigned_at INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (world_id, plot_id),
                UNIQUE (world_id, owner_did)
            );"
        )?;

        // Whose home is open to friends or to everybody (storage/home_guests.rs); no row: to nobody.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_home_guests (
                world_id  TEXT NOT NULL,
                plot_id   TEXT NOT NULL,
                owner_did TEXT NOT NULL,
                who       TEXT NOT NULL,
                PRIMARY KEY (world_id, owner_did)
            );"
        )?;

        // The copy of a home, to show to whoever may come in: sealed, unless that is everybody (home_copies.rs). It goes with the
        // home, whichever of the ways a home goes: the trigger is there so that none of them can forget it.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_home_copies (
                world_id  TEXT NOT NULL,
                owner_did TEXT NOT NULL,
                copy      BLOB NOT NULL,
                PRIMARY KEY (world_id, owner_did)
            );
            CREATE TRIGGER IF NOT EXISTS game_home_copies_go AFTER DELETE ON game_plots
            BEGIN DELETE FROM game_home_copies WHERE world_id = OLD.world_id AND owner_did = OLD.owner_did; END;"
        )?;

        // Where the house stands on a plot, by what its person's app said (handlers/home_houses.rs). It goes with the home, as that does.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_houses (
                world_id  TEXT NOT NULL,
                owner_did TEXT NOT NULL,
                plot_id   TEXT NOT NULL,
                boxes     TEXT NOT NULL,
                PRIMARY KEY (world_id, owner_did)
            );
            CREATE TRIGGER IF NOT EXISTS game_houses_go AFTER DELETE ON game_plots
            BEGIN DELETE FROM game_houses WHERE world_id = OLD.world_id AND owner_did = OLD.owner_did; END;"
        )?;

        // Who has a bunk in the barracks, and who is on the emergency transport list in the order they came
        // (storage/plots.rs `Waiting`). A row goes when its person gets a home.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS game_waiting (
                place     INTEGER PRIMARY KEY AUTOINCREMENT,
                world_id  TEXT NOT NULL,
                owner_did TEXT NOT NULL,
                bunk      INTEGER NOT NULL DEFAULT 0,
                since     INTEGER NOT NULL DEFAULT 0,
                UNIQUE (world_id, owner_did)
            );
            -- How many homes and bunks were taken and how many people waited at the end of each day (days since
            -- 1970, UTC): totals for everybody to see, nothing of any person.
            CREATE TABLE IF NOT EXISTS game_homes_by_day (
                world_id  TEXT NOT NULL,
                day       INTEGER NOT NULL,
                homes     INTEGER NOT NULL,
                bunks     INTEGER NOT NULL,
                waiting   INTEGER NOT NULL,
                PRIMARY KEY (world_id, day)
            );"
        )?;

        // The building pieces the server keeps in its shared world (ship homes increment 5,
        // storage/world_pieces.rs): one row per piece, in a FRAME (`plot:r0-38-0`, `zone:commons`),
        // its pose measured from the frame's corner, and its builder's `did:hum:`, which is
        // never sent anywhere. Its own batch; `packed_for` comes with the ALTER below. AUTOINCREMENT, so a piece's number is never given to another piece,
        // even after it is taken down or the relay restarts. Its indexes come with the
        // ALTER below too.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS world_pieces (
                piece_id     INTEGER PRIMARY KEY AUTOINCREMENT,
                world_id     TEXT NOT NULL,
                frame        TEXT NOT NULL,
                blueprint_id TEXT NOT NULL,
                pos_x        REAL NOT NULL,
                pos_y        REAL NOT NULL,
                pos_z        REAL NOT NULL,
                rot_x        REAL NOT NULL,
                rot_y        REAL NOT NULL,
                rot_z        REAL NOT NULL,
                rot_w        REAL NOT NULL,
                scale_x      REAL NOT NULL,
                scale_y      REAL NOT NULL,
                scale_z      REAL NOT NULL,
                owner_did    TEXT NOT NULL,
                placed_at    INTEGER NOT NULL,
                state_json   TEXT NOT NULL DEFAULT '{}'
            );"
        )?;

        // The homes of people who stay away (2026-12-24, homes_away.rs). 0: nobody wrote the day down, and the home
        // counts from the day the server next starts (`home_days_pass`).
        if conn.prepare("SELECT last_here_day FROM game_plots LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE game_plots ADD COLUMN last_here_day INTEGER NOT NULL DEFAULT 0;")?;
            info!("Migration: added last_here_day (game_plots)");
        }
        if conn.prepare("SELECT packed_for FROM world_pieces LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE world_pieces ADD COLUMN packed_for TEXT;")?;
            info!("Migration: added packed_for (world_pieces)");
        }
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_game_plots_owner ON game_plots(owner_did);
             CREATE INDEX IF NOT EXISTS idx_world_pieces_packed ON world_pieces(packed_for) WHERE packed_for IS NOT NULL;
             CREATE INDEX IF NOT EXISTS idx_world_pieces_frame ON world_pieces(world_id, frame);
             CREATE INDEX IF NOT EXISTS idx_world_pieces_owner ON world_pieces(owner_did);
             CREATE TABLE IF NOT EXISTS homes_let_go (
                world_id  TEXT NOT NULL,
                owner_did TEXT NOT NULL,
                kind      TEXT NOT NULL,
                days      INTEGER NOT NULL,
                PRIMARY KEY (world_id, owner_did)
             ) WITHOUT ROWID;"
        )?;

        // Federation: federated server registry.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS federated_servers (
                server_id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                url TEXT NOT NULL,
                public_key TEXT,
                trust_tier INTEGER NOT NULL DEFAULT 0,
                accord_compliant INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'unknown',
                last_seen INTEGER,
                added_at INTEGER NOT NULL
            );"
        )?;

        // Federation's numbered outbox, this server's place in each linked server's, and the bans
        // linked servers told it about (2026-10-22, storage/federation_log.rs). New tables, so no
        // ALTER-added column is named here (BUG-046).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS federation_outbox (
                seq INTEGER PRIMARY KEY AUTOINCREMENT,
                kind TEXT NOT NULL,
                author TEXT NOT NULL DEFAULT '',
                stamp INTEGER NOT NULL DEFAULT 0,
                not_to TEXT NOT NULL DEFAULT '',
                frame TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_federation_outbox_author ON federation_outbox(author, stamp);
            CREATE INDEX IF NOT EXISTS idx_federation_outbox_created ON federation_outbox(created_at);
            -- Which linked servers sent the profile copy held here of a person, both in short
            -- (federation_copies.rs, 2027-01-02): it goes when none of them has the person any more.
            CREATE TABLE IF NOT EXISTS fed_people (
                source TEXT NOT NULL,
                person TEXT NOT NULL,
                PRIMARY KEY (source, person)
            ) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS federation_cursors (
                peer_key TEXT PRIMARY KEY,
                log_id TEXT NOT NULL,
                last_seq INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            ) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS federated_bans (
                origin_key TEXT NOT NULL,
                public_key TEXT NOT NULL,
                name TEXT NOT NULL DEFAULT '',
                banned_at INTEGER NOT NULL,
                PRIMARY KEY (origin_key, public_key)
            ) WITHOUT ROWID;
            -- A linked server's post whose copy was removed here (BUG-580, 2026-12-20): filling in a
            -- shared room's history (handlers/federation_history.rs) never copies it again, so a
            -- removal here stays one. Written by the trigger `fed_copy_removed` on every delete of a
            -- copy (a moderator, an admin's clear, a hold), so no delete path can forget it; the
            -- origin's own delete or erase takes its trace away again, and the expiry of old messages
            -- takes the traces older than their room keeps (storage/federation_log.rs, keep_time.rs).
            CREATE TABLE IF NOT EXISTS fed_removed (
                origin TEXT NOT NULL,
                author TEXT NOT NULL DEFAULT '',
                stamp INTEGER NOT NULL,
                channel TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (origin, author, stamp)
            ) WITHOUT ROWID;"
        )?;
        // The room a trace is about (2026-12-24), so that it goes by that room's own time
        // (keep_time.rs). A database from before writes them without one: the trigger is made anew
        // below, once `messages` has its channel too.
        if conn.prepare("SELECT channel FROM fed_removed LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE fed_removed ADD COLUMN channel TEXT NOT NULL DEFAULT '';
                 DROP TRIGGER IF EXISTS fed_copy_removed;"
            )?;
            info!("Migration: added channel (fed_removed)");
        }

        // DM mailbox — sealed-sender store-and-forward (v2, 2026-08-23).
        // Deliberately NO sender column and only day-granularity arrival:
        // the sender's identity is Dilithium-signed INSIDE the sealed
        // envelope (net::dm_pq v2), so this table cannot yield a social
        // graph to a subpoena or a breach. Kept by mailbox, not by arrival
        // (2026-11-06, BUG-259): WITHOUT ROWID, keyed (to_key, id), `id`
        // numbered per mailbox from the day, so neither the file's order
        // nor the numbers pair a message with its sender's own copy. An
        // arrival-order table is replaced by this shape in the migration
        // block below, and old-numbered rows dropped. See storage/dms.rs.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS dm_mailbox (
                id INTEGER NOT NULL,
                to_key TEXT NOT NULL,
                content TEXT NOT NULL,
                received_day INTEGER NOT NULL,
                PRIMARY KEY (to_key, id)
            ) WITHOUT ROWID;

            CREATE INDEX IF NOT EXISTS idx_dm_mailbox_day
                ON dm_mailbox(received_day);"
        )?;

        // Migration: add channel_id column to messages if missing.
        let has_channel_id: bool = conn
            .prepare("SELECT channel_id FROM messages LIMIT 0")
            .is_ok();
        if !has_channel_id {
            conn.execute_batch(
                "ALTER TABLE messages ADD COLUMN channel_id TEXT DEFAULT 'global';"
            )?;
            info!("Migration: added channel_id column to messages");
        }
        // The trace of a linked server's post whose copy is deleted here (`fed_removed`, above).
        conn.execute_batch(
            "CREATE TRIGGER IF NOT EXISTS fed_copy_removed AFTER DELETE ON messages
            WHEN OLD.msg_type = 'federated_chat' BEGIN
                INSERT OR IGNORE INTO fed_removed (origin, author, stamp, channel) VALUES (
                    COALESCE(OLD.from_key, ''),
                    COALESCE(CASE WHEN json_valid(OLD.raw_json) THEN json_extract(OLD.raw_json, '$.from_key') END, ''),
                    OLD.timestamp,
                    COALESCE(OLD.channel_id, '')
                );
            END;"
        )?;

        // Create index on channel_id for efficient per-channel queries: by row (a poll for what
        // arrived) and by time (a channel's pages of history, read by time since BUG-580,
        // storage/channels.rs `load_channel_page`).
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id, id);
             CREATE INDEX IF NOT EXISTS idx_messages_channel_time ON messages(channel_id, timestamp, id);"
        )?;

        // User data sync table (settings, notes, todos, etc.).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_data (
                public_key TEXT PRIMARY KEY,
                data BLOB NOT NULL,
                updated_at INTEGER NOT NULL
            );"
        )?;

        // Migration: user_status table.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_status (
                name TEXT PRIMARY KEY COLLATE NOCASE,
                status TEXT NOT NULL DEFAULT 'online',
                status_text TEXT NOT NULL DEFAULT ''
            );"
        )?;

        // Migration: profiles table for user bios and social links.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS profiles (
                name    TEXT PRIMARY KEY COLLATE NOCASE,
                bio     TEXT NOT NULL DEFAULT '',
                socials TEXT NOT NULL DEFAULT '{}'
            );"
        )?;

        // Migration: add extended profile columns if the table was created without them.
        // SQLite ALTER TABLE ADD COLUMN is safe to run if the column already exists — it will
        // return an error that we intentionally ignore by using execute_batch's best-effort mode.
        for alter in &[
            "ALTER TABLE profiles ADD COLUMN avatar_url TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE profiles ADD COLUMN banner_url  TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE profiles ADD COLUMN pronouns    TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE profiles ADD COLUMN location    TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE profiles ADD COLUMN website     TEXT NOT NULL DEFAULT ''",
            // privacy is a JSON map: {"location":"private", ...}  — default = all public.
            "ALTER TABLE profiles ADD COLUMN privacy     TEXT NOT NULL DEFAULT '{}'",
            // Who the person accepts files in messages from (2026-10-11, files-showcase.md
            // "Files on the sender's device and in messages"): "nobody", "friends" or "anyone",
            // published so a sender's app can say so first. Only ever ALTER-added (BUG-046);
            // storage/profile.rs `ACCEPTS_FILES_WORDS`.
            "ALTER TABLE profiles ADD COLUMN accepts_files TEXT NOT NULL DEFAULT 'friends'",
            // The links a person keeps for friends (2026-11-29, docs/design/stream-live-status.md):
            // a link set (humanity_protocol::profile_links) shown only to someone holding their
            // friendship pass, never in a copy for other servers. Only ever ALTER-added (BUG-046).
            "ALTER TABLE profiles ADD COLUMN socials_for_friends TEXT NOT NULL DEFAULT '{}'",
            // Shared-file library columns (v0.675) for DBs created before them.
            "ALTER TABLE user_uploads ADD COLUMN shared        INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE user_uploads ADD COLUMN original_name TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE user_uploads ADD COLUMN size_bytes    INTEGER NOT NULL DEFAULT 0",
            // A video's poster picture's size (2026-11-06), for DBs created before it.
            "ALTER TABLE user_uploads ADD COLUMN poster_bytes  INTEGER NOT NULL DEFAULT 0",
            // The room a chat file was posted in (BUG-282, 2026-11-07), for DBs created before it.
            "ALTER TABLE user_uploads ADD COLUMN room          TEXT NOT NULL DEFAULT ''",
        ] {
            let _ = conn.execute(alter, []);
        }

        // No placeholder name ("Player", "Anonymous", "DesktopUser_1234", any case) is ever
        // registered or keeps a profile, a link code or a status (2026-11-29, the second critic's
        // review): a standing rule held each time the database opens, not a migration
        // (storage/profile.rs `remove_placeholder_names`), behind one switch
        // (`profile::REMOVE_PLACEHOLDER_ROWS_ON_OPEN`).
        if profile::REMOVE_PLACEHOLDER_ROWS_ON_OPEN {
            match profile::remove_placeholder_names(&conn) {
                Ok(0) => {}
                Ok(n) => tracing::warn!("Removed {n} rows under placeholder names (nothing is kept under a name nobody owns)"),
                Err(e) => tracing::error!("Could not remove the rows under placeholder names: {e}"),
            }
        }

        // v0.675.1: this index MUST be created after the ALTER block above, not in
        // the main schema batch -- on a pre-v0.675 live DB the user_uploads table
        // already exists WITHOUT the shared column when the batch runs, so indexing
        // (shared, id) there aborts the whole batch and the relay dies at startup
        // (took down the v0.675.0 deploy; a fresh-DB smoke test can't catch this).
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_user_uploads_shared
                 ON user_uploads(shared, id);"
        )?;
        // Every read of /uploads/ asks which room its file is bound to (BUG-282,
        // relay/upload_rooms.rs `members_only_room`): by stored name, not a scan of the table.
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_user_uploads_filename
                 ON user_uploads(filename);"
        )?;

        // Persistent voice channels.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS voice_channels (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                name        TEXT NOT NULL,
                position    INTEGER DEFAULT 0,
                created_by  TEXT,
                created_at  INTEGER NOT NULL
            );"
        )?;

        // Link preview cache for URL embeds.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS link_previews (
                url TEXT PRIMARY KEY,
                title TEXT,
                description TEXT,
                image TEXT,
                site_name TEXT,
                fetched_at INTEGER NOT NULL
            );"
        )?;

        // Project board: tasks (kanban).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS project_tasks (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                title       TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                status      TEXT NOT NULL DEFAULT 'backlog',
                priority    TEXT NOT NULL DEFAULT 'medium',
                assignee    TEXT,
                created_by  TEXT NOT NULL,
                created_at  INTEGER NOT NULL,
                updated_at  INTEGER NOT NULL,
                position    INTEGER NOT NULL DEFAULT 0,
                labels      TEXT NOT NULL DEFAULT '[]'
            );

            CREATE INDEX IF NOT EXISTS idx_project_tasks_status
                ON project_tasks(status);

            CREATE TABLE IF NOT EXISTS task_comments (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                task_id     INTEGER NOT NULL,
                author_key  TEXT NOT NULL,
                author_name TEXT NOT NULL,
                content     TEXT NOT NULL,
                created_at  INTEGER NOT NULL,
                FOREIGN KEY (task_id) REFERENCES project_tasks(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_task_comments_task
                ON task_comments(task_id);"
        )?;

        // (The `read_only` column's ALTER stood here until 2026-11-02: who may post is
        // `post_level` now, added with the chat access levels below, which carry an older
        // database's read_only into it and drop the column.)

        // ── v0.1132 — guaranteed local-only room ──
        // local_only channels REFUSE federation while the server-settings
        // guarantee is enabled: whatever happens in them stays on this
        // server. Guarded ALTER before any read of the column
        // (migration-ordering rule, BUG-046).
        if conn.prepare("SELECT local_only FROM channels LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE channels ADD COLUMN local_only INTEGER DEFAULT 0;"
            )?;
            info!("Migration: added local_only column to channels");
        }

        // Migration: add position column to channels if missing.
        let has_position: bool = conn
            .prepare("SELECT position FROM channels LIMIT 0")
            .is_ok();
        if !has_position {
            conn.execute_batch(
                "ALTER TABLE channels ADD COLUMN position INTEGER DEFAULT 100;"
            )?;
            info!("Migration: added position column to channels");
        }

        // Full-PQ cutover (v0.262.33): the ecdh_public + dilithium_public
        // dual-stack ALTERs are GONE. `public_key` is the Dilithium
        // identity; `kyber_public` is in the CREATE TABLE above. This
        // idempotent ALTER only covers a pre-cutover DB; `just pq-wipe
        // yes` makes it irrelevant (fresh schema).
        let has_kyber: bool = conn
            .prepare("SELECT kyber_public FROM registered_names LIMIT 0")
            .is_ok();
        if !has_kyber {
            conn.execute_batch(
                "ALTER TABLE registered_names ADD COLUMN kyber_public TEXT DEFAULT NULL;"
            )?;
            info!("Migration: added kyber_public column to registered_names");
        }
        // Key cards (2026-10-22) replaced this column: a Kyber key the server alone vouched for is
        // exactly what no app may seal to any more, so none is left lying here. Nothing writes the
        // column now; this finds nothing after the first start. After the ALTER above (BUG-046).
        let unvouched = conn.execute("UPDATE registered_names SET kyber_public = NULL WHERE kyber_public IS NOT NULL", [])?;
        if unvouched > 0 {
            info!("Cleared {unvouched} Kyber keys kept without a key card (key cards replace them)");
        }

        // Migration (v2 sealed-sender DMs, 2026-08-23): DROP the legacy
        // `direct_messages` table outright. It stored from_key/from_name/
        // to_key/timestamp in the clear — a complete DM social graph a
        // subpoena or breach could export. The data is not migrated
        // ANYWHERE on purpose: the whole point is that it stops existing.
        // secure_delete=ON (set at open) zeroes the freed pages, and the
        // checkpoint folds them out of the WAL: once the upgrade has
        // committed (`scrub_wal`), since SQLite refuses a checkpoint inside
        // a transaction (BUG-230). Rotating file backups
        // still hold pre-drop copies until they age out (documented in
        // docs/reference/retention_and_deletion_semantics.md).
        let has_legacy_dms: bool = conn
            .prepare("SELECT 1 FROM direct_messages LIMIT 0")
            .is_ok();
        if has_legacy_dms {
            conn.execute_batch("DROP TABLE direct_messages;")?;
            scrub_wal = true;
            info!("Migration: dropped legacy direct_messages table (sealed-sender DM cutover — the server-side DM graph is gone)");
        }

        // Player trades and sell orders in the game, gone 2026-12-24: there is no money in the game, and
        // nobody trades in it (docs/design/ship-stores.md). They said who traded with whom, so the rows go
        // out of the file too. Do not add them again.
        if conn.prepare("SELECT 1 FROM trades LIMIT 0").is_ok() {
            conn.execute_batch("DROP TABLE trades; DROP TABLE IF EXISTS trade_orders; DROP TABLE IF EXISTS trade_history;")?;
            scrub_wal = true;
            info!("Migration: dropped the game's trades, sell orders and sales");
        }

        // The old screen sharing's tables, gone 2026-12-25 on the operator's word: who streamed and when, and
        // what was said beside it. No app had sent its messages for a long time, and today's streams (live.rs)
        // keep nothing. The rows go out of the file too. Do not add them again.
        if ["stream_chat", "streams"].iter().any(|t| conn.prepare(&format!("SELECT 1 FROM {t} LIMIT 0")).is_ok()) {
            conn.execute_batch("DROP TABLE IF EXISTS stream_chat; DROP TABLE IF EXISTS streams;")?;
            scrub_wal = true;
            info!("Migration: dropped the old screen sharing's tables (who streamed and when, and its chat)");
        }

        // Migration (the mailbox kept by mailbox, 2026-11-06, BUG-259): a `dm_mailbox` that is
        // `id INTEGER PRIMARY KEY AUTOINCREMENT` numbers and stores rows in arrival order, which
        // paired a message with its sender's own copy (storage/dms.rs). A table with a rowid is that
        // shape (the new one is WITHOUT ROWID); it is replaced by the shape keyed (to_key, id). Its
        // rows all carry arrival-order numbers, so none is carried over (2026-11-07, BUG-262: the
        // operator, "Just drop them now. Let's not bother with backwards compatibility until
        // v1.0."): mail not yet fetched there is lost, and every device's next fetch finds the new
        // numbers above its place. The old table's pages are zeroed (secure_delete) and folded out
        // of the log after the commit (`scrub_wal`).
        if conn.prepare("SELECT rowid FROM dm_mailbox LIMIT 0").is_ok() {
            conn.execute_batch(
                "DROP TABLE dm_mailbox;
                CREATE TABLE dm_mailbox (
                    id INTEGER NOT NULL,
                    to_key TEXT NOT NULL,
                    content TEXT NOT NULL,
                    received_day INTEGER NOT NULL,
                    PRIMARY KEY (to_key, id)
                ) WITHOUT ROWID;
                CREATE INDEX IF NOT EXISTS idx_dm_mailbox_day ON dm_mailbox(received_day);",
            )?;
            scrub_wal = true;
            info!("Migration: replaced the arrival-order dm_mailbox with the one kept by mailbox (its rows dropped)");
        }

        // Migration (the old numbers dropped, 2026-11-07, BUG-262): the live table was rebuilt on
        // 2026-11-07 keeping its rows WITH their arrival-order numbers, to age out over the window.
        // The operator, the same day: "Just drop them now." Every row numbered below
        // `OLD_NUMBER_CEILING` goes, envelopes and the marker of a mailbox cleared while it held
        // only old numbers alike, and nothing else: a new number is never below it (the proof is at
        // the constant, storage/dms.rs). Runs on every start and finds nothing after the first.
        let old = conn.execute("DELETE FROM dm_mailbox WHERE id < ?1", [dms::OLD_NUMBER_CEILING])?;
        if old > 0 {
            scrub_wal = true;
            info!("Migration: dropped {old} DM mailbox rows still numbered in arrival order");
        }

        // Guarded ALTERs (the organisation door, rung 0, 2026-12-09, storage/dms.rs): what the relay
        // checked on a door note, delivered back to its recipient: `door` ('org', or 'org-pass' for a
        // note its sender marks as carrying a pass), the pass's serial and its last day. AFTER the
        // BUG-259 rebuild above, which recreates the table without them, and named by nothing before
        // this point (BUG-046). NULL on every ordinary DM.
        if conn.prepare("SELECT door FROM dm_mailbox LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE dm_mailbox ADD COLUMN door TEXT;")?;
            info!("Migration: added door (dm_mailbox)");
        }
        if conn.prepare("SELECT door_serial FROM dm_mailbox LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE dm_mailbox ADD COLUMN door_serial TEXT;")?;
            info!("Migration: added door_serial (dm_mailbox)");
        }
        if conn.prepare("SELECT door_until FROM dm_mailbox LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE dm_mailbox ADD COLUMN door_until INTEGER;")?;
            info!("Migration: added door_until (dm_mailbox)");
        }

        // Migration (privacy hardening, 2026-08-23): DROP the plaintext
        // buyer-seller listing_messages table. Marketplace contact rides
        // sealed-sender E2EE DMs now; this correspondence class stops
        // existing server-side, same rationale as direct_messages above.
        let has_listing_msgs: bool = conn
            .prepare("SELECT 1 FROM listing_messages LIMIT 0")
            .is_ok();
        if has_listing_msgs {
            conn.execute_batch("DROP TABLE listing_messages;")?;
            scrub_wal = true;
            info!("Migration: dropped plaintext listing_messages table (marketplace contact is E2EE DMs now)");
        }

        // Migration (privacy hardening, 2026-08-23): DROP the legacy
        // plaintext group tables. Group membership + messages are the
        // E2EE P2P signed-object system now (groups_p2p.rs).
        let has_legacy_groups: bool = conn
            .prepare("SELECT 1 FROM group_messages LIMIT 0")
            .is_ok();
        if has_legacy_groups {
            conn.execute_batch(
                "DROP TABLE IF EXISTS group_messages;
                 DROP TABLE IF EXISTS group_members;
                 DROP TABLE IF EXISTS groups;",
            )?;
            scrub_wal = true;
            info!("Migration: dropped legacy plaintext group tables (groups are E2EE P2P now)");
        }

        // Migration (follows-graph removal, 2026-08-24): DROP the follows
        // table — the last server-side social graph. Friendship became a
        // client-held certificate verified statelessly; following became
        // sealed client-to-client control messages. Same rationale and
        // secure-delete discipline as direct_messages above.
        let has_follows: bool = conn.prepare("SELECT 1 FROM follows LIMIT 0").is_ok();
        if has_follows {
            conn.execute_batch("DROP TABLE follows;")?;
            scrub_wal = true;
            info!("Migration: dropped follows table (the social graph is client-side now)");
        }

        // Migration (reports the admins can check, 2026-10-09, blocking-and-safe-mode.md 10e):
        // DROP the old `reports` table. It held a typed name and a reason, no key and no
        // evidence, so nothing in it could be checked or acted on, and nothing reads it any more:
        // `reports_v2` replaces it (storage/reports.rs). Not migrated, on purpose (no
        // compatibility code before launch, CLAUDE.md).
        if conn.prepare("SELECT 1 FROM reports LIMIT 0").is_ok() {
            conn.execute_batch("DROP TABLE reports;")?;
            scrub_wal = true;
            info!("Migration: dropped the old name-and-reason reports table (reports_v2 replaces it)");
        }

        // Migration (Recovery through trusted people, 2026-10-21): DROP the first design's
        // tables. `recovery_shares` named every guardian in the clear beside the person they
        // guarded, a server-side social graph (the follows table above was dropped for the same
        // reason); the request and approval tables served a key change that no longer exists.
        // No app ever wrote a setup into them (there was no screen to make one), so nothing is
        // migrated; the objects of those types go too. recovery_pieces replaces them.
        if conn.prepare("SELECT 1 FROM recovery_shares LIMIT 0").is_ok() {
            conn.execute_batch(
                "DROP TABLE IF EXISTS recovery_shares;
                 DROP TABLE IF EXISTS recovery_requests;
                 DROP TABLE IF EXISTS recovery_approvals;
                 DELETE FROM signed_objects WHERE object_type IN ('recovery_share_v1', 'recovery_request_v1', 'recovery_approval_v1');",
            )?;
            scrub_wal = true;
            info!("Migration: dropped the first recovery tables (recovery_pieces replaces them; no trusted person is named on the server)");
        }

        // Migration (guilds retired into organisations, 2026-11-15, docs/design/organisations.md
        // "Decided"): DROP the guild tables. `guild_members` listed who belonged to which guild
        // in the clear on one server, the shape the privacy hardening removed everywhere else
        // (the groups and follows tables above); an organisation keeps its member list on its
        // members' devices instead. Nobody used guilds, so nothing is migrated (no compatibility
        // code before launch, CLAUDE.md). Their indexes go with them; secure_delete zeroes the
        // pages and the checkpoint after the commit folds them out of the log (`scrub_wal`).
        let has_guilds = ["guilds", "guild_members", "guild_invites"]
            .iter()
            .any(|t| conn.prepare(&format!("SELECT 1 FROM {t} LIMIT 0")).is_ok());
        if has_guilds {
            conn.execute_batch(
                "DROP TABLE IF EXISTS guild_invites;
                 DROP TABLE IF EXISTS guild_members;
                 DROP TABLE IF EXISTS guilds;",
            )?;
            scrub_wal = true;
            info!("Migration: dropped the guild tables (guilds retired into organisations, which no server holds)");
        }

        // Migration: add reply_to columns to messages for threaded replies.
        let has_reply_to: bool = conn
            .prepare("SELECT reply_to_from FROM messages LIMIT 0")
            .is_ok();
        if !has_reply_to {
            conn.execute_batch(
                "ALTER TABLE messages ADD COLUMN reply_to_from TEXT DEFAULT NULL;
                 ALTER TABLE messages ADD COLUMN reply_to_timestamp INTEGER DEFAULT NULL;"
            )?;
            info!("Migration: added reply_to_from/reply_to_timestamp columns to messages");
        }

        // Index for efficient thread queries (find all replies to a message).
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_messages_reply_to
                ON messages(reply_to_from, reply_to_timestamp);"
        )?;

        // Migration: add label column to registered_names for device labeling.
        if conn.prepare("SELECT label FROM registered_names LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE registered_names ADD COLUMN label TEXT DEFAULT NULL;"
            )?;
            info!("Migration: added label column to registered_names");
        }

        // What each name looks like (2026-12-22, docs/design/names.md section 3), for finding a
        // person in any capitals and refusing a lookalike.
        names::refresh_looks(&conn)?;

        // Migration: add federated column to channels for federation phase 2.
        if conn.prepare("SELECT federated FROM channels LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE channels ADD COLUMN federated INTEGER DEFAULT 0;"
            )?;
            info!("Migration: added federated column to channels");
        }

        // Migration: add voice_enabled column to channels (v0.192.0).
        // Default 1 = voice ON for all existing channels (matches the
        // pre-migration behavior where voice was implicitly always
        // available). Server Settings → Channels admin can toggle it
        // per-channel via channel_update.
        if conn.prepare("SELECT voice_enabled FROM channels LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE channels ADD COLUMN voice_enabled INTEGER DEFAULT 1;"
            )?;
            info!("Migration: added voice_enabled column to channels");
        }

        // ── Chat access levels (2026-11-02, docs/design/chat-access.md) ──
        // Who can read a channel and who can post in it. The column defaults are a new channel's
        // levels: Members and Members (safe by default). `anyone_since` is when the read level last
        // became Anyone; a visitor is shown only posts made after it (design section 4.1). The
        // upgrade opens #global (the old #general) and #announcements to Anyone and keeps every other channel at
        // Members: they were readable by anyone, and nobody posting was told. #global's visitors
        // see only what is posted from now (its earlier posts were made under "encrypted", BUG-223);
        // #announcements' whole history stays public, since only the Deploy Bot ever posted there
        // (all 2,449 lines on united-humanity.us, read 2026-11-02) and the front page shows it already.
        // An older database's read-only flag becomes its post level, then the column goes (no
        // compatibility shims before v1.0, CLAUDE.md).
        //
        // ONE TRANSACTION (the migration review, 2026-11-02): each step is decided first, then all of
        // them run together or none do. Run one at a time, a crash after the read_level column was
        // added but before #global and #announcements were opened would have left both at Members
        // for good (the next start sees the column and skips), quietly ending the read view and
        // their federation. SQLite runs ALTER TABLE inside a transaction. Since BUG-230
        // (2026-11-03) the transaction is the whole upgrade's (`UpgradeTransaction`, above the
        // schema batch), so these steps need none of their own; a DROP SQLite refuses here undoes
        // every step before it too (chat_access_tests.rs `the_upgrade_is_all_or_nothing`).
        //
        // #GENERAL BECOMES #GLOBAL in the same transaction (2026-11-02, docs/design/chat-channels.md
        // section 2). The operator: "What do you think about renaming #general chat to #global since
        // were federating that channel." It runs first, so the steps after it name #global, and
        // only where there is a #general and no #global (a server whose admin made a #global of
        // their own keeps both, and nothing moves into theirs). The channel's row and everything
        // filed under it move (channels.rs `move_channel_on`: the levels, the stamp and the
        // Federated tick, the lines and their stored copies, threads, lines from linked servers,
        // reactions, pins, the search index). The search index's triggers named the old channel as
        // the fallback for a line with none: they are dropped, and the index section below makes
        // them again naming #global. The live servers' #general holds the operator's real history
        // (149 lines, 12 reactions, 2 pins on united-humanity.us, read 2026-11-02).
        // `tests`: chat_access_tests.rs `the_v0_1456_database_renames_general_to_global`.
        let main = humanity_protocol::chat_access::MAIN_CHANNEL;
        let has_channel = |id: &str| conn.query_row("SELECT 1 FROM channels WHERE id = ?1", [id], |_| Ok(())).is_ok();
        let rename_to_global = has_channel("general") && !has_channel(main);
        let lacks = |column: &str| conn.prepare(&format!("SELECT {column} FROM channels LIMIT 0")).is_err();
        let mut steps: Vec<String> = Vec::new();
        if lacks("anyone_since") {
            steps.push("ALTER TABLE channels ADD COLUMN anyone_since INTEGER NOT NULL DEFAULT 0;".to_string());
        }
        if lacks("read_level") {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            // A fresh database has no channels yet: #global and #announcements are opened when
            // they are made (relay/default_channels.rs, from data/server/default_channels.json).
            steps.push("ALTER TABLE channels ADD COLUMN read_level TEXT NOT NULL DEFAULT 'members';".to_string());
            steps.push(format!("UPDATE channels SET read_level = 'anyone' WHERE id IN ('{main}', 'announcements');"));
            steps.push(format!("UPDATE channels SET anyone_since = {now_ms} WHERE id = '{main}';"));
        }
        if lacks("post_level") {
            steps.push("ALTER TABLE channels ADD COLUMN post_level TEXT NOT NULL DEFAULT 'members';".to_string());
        }
        // A channel's own longest line (GitHub #85, 2026-12-21; 0: each poster's role limit). A
        // default channel already made on this server (the live servers' #feedback) takes the
        // file's limit as the column comes, the one time it comes: a default channel's levels are
        // set only when it is made (relay/default_channels.rs), and #feedback was made before the
        // column existed. A channel made later takes it when it is made.
        if lacks("max_chars") {
            steps.push("ALTER TABLE channels ADD COLUMN max_chars INTEGER NOT NULL DEFAULT 0;".to_string());
            for ch in crate::relay::default_channels::all().iter().filter(|c| c.max_chars > 0) {
                let n = (ch.max_chars as usize).min(humanity_protocol::chat_access::CHANNEL_LINE_CEILING);
                steps.push(format!("UPDATE channels SET max_chars = {n} WHERE id = '{}';", ch.id.replace('\'', "''")));
            }
        }
        // The text pinned at a channel's top (2026-12-24, docs/design/chat-channels.md section 8).
        // Empty as it comes: relay/default_channels.rs writes the default channels' at the start.
        if lacks("pinned_text") {
            steps.push("ALTER TABLE channels ADD COLUMN pinned_text TEXT NOT NULL DEFAULT '';".to_string());
        }
        // How long a room keeps its messages, in minutes (2026-12-24, keep_time.rs): 0 forever, NULL
        // as the server. A default channel already made here takes the file's as the column comes:
        // #announcements, whose posts the front page and the Devlog show, is kept forever, and must
        // say so before the first clean-up runs.
        if lacks("keep_minutes") {
            steps.push("ALTER TABLE channels ADD COLUMN keep_minutes INTEGER;".to_string());
            for ch in crate::relay::default_channels::all() {
                if let Some(n) = ch.keep_minutes.and_then(humanity_protocol::keep_time::room_time) {
                    steps.push(format!("UPDATE channels SET keep_minutes = {n} WHERE id = '{}';", ch.id.replace('\'', "''")));
                }
            }
        }
        // The heading a room stands under (2026-12-24, docs/design/chat-channels.md section 10): the
        // room's own words. Before, a table of categories only a chat command could fill, which no app
        // ever showed: a category somebody made becomes its rooms' heading.
        if lacks("heading") {
            steps.push("ALTER TABLE channels ADD COLUMN heading TEXT NOT NULL DEFAULT '';".to_string());
            if !lacks("category_id") {
                steps.push("UPDATE channels SET heading = COALESCE((SELECT name FROM channel_categories c WHERE c.id = category_id), '');".to_string());
                steps.push("ALTER TABLE channels DROP COLUMN category_id;".to_string());
                steps.push("DROP TABLE channel_categories;".to_string());
            }
        }
        if !lacks("read_only") {
            steps.push("UPDATE channels SET post_level = 'mods' WHERE COALESCE(read_only, 0) = 1;".to_string());
            steps.push("ALTER TABLE channels DROP COLUMN read_only;".to_string());
        }
        if rename_to_global || !steps.is_empty() {
            if rename_to_global {
                channels::move_channel_on(&conn, "general", main)?;
                // The words #general was made with give way to #global's (data/server/default_channels.json);
                // words an admin wrote stay theirs.
                if let Some(words) = crate::relay::default_channels::get(main).map(|c| c.words()) {
                    conn.execute(
                        "UPDATE channels SET description = ?1 WHERE id = ?2 AND COALESCE(description, '') IN ('', 'General discussion')",
                        rusqlite::params![words, main],
                    )?;
                }
                conn.execute_batch(
                    "DROP TRIGGER IF EXISTS messages_fts_ai;
                     DROP TRIGGER IF EXISTS messages_fts_ad;
                     DROP TRIGGER IF EXISTS messages_fts_au;",
                )?;
            }
            conn.execute_batch(&steps.join("\n"))?;
            if rename_to_global {
                info!("Migration: #general renamed to #{main}, with everything filed under it");
            }
            if !steps.is_empty() {
                info!("Migration: chat access levels ({} steps, in the upgrade's one transaction)", steps.len());
            }
        }

        // ── Server settings singleton table (v0.200.0) ──
        // One row per server, identified by id=1. Holds operator-tunable
        // policies that previously lived as compile-time constants or
        // were entirely missing. UI exposes these in Server Settings →
        // Admin section. WS protocol: server_settings_request /
        // server_settings_update broadcast a fresh server_settings_state
        // to all clients on change.
        // (A database from before 2026-12-25 also has `allowed_file_extensions`, which nothing reads or writes any
        // more: which files are taken is src/relay/upload_rules.rs. It has a default, so it stays there unused, and
        // the program from before still starts on that database.)
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS server_settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                max_chars_unverified      INTEGER NOT NULL DEFAULT 280,
                max_chars_verified        INTEGER NOT NULL DEFAULT 1000,
                max_chars_mod             INTEGER NOT NULL DEFAULT 4000,
                max_chars_admin           INTEGER NOT NULL DEFAULT 10000,
                image_sharing_enabled     INTEGER NOT NULL DEFAULT 1,
                file_sharing_enabled      INTEGER NOT NULL DEFAULT 1,
                max_upload_mb             INTEGER NOT NULL DEFAULT 25,
                voice_channels_enabled    INTEGER NOT NULL DEFAULT 1,
                video_streaming_enabled   INTEGER NOT NULL DEFAULT 1,
                max_uploads_per_user      INTEGER NOT NULL DEFAULT 4,
                max_total_upload_mb       INTEGER NOT NULL DEFAULT 500,
                max_uploads_per_user_unverified INTEGER NOT NULL DEFAULT 4,
                max_uploads_per_user_verified   INTEGER NOT NULL DEFAULT 20,
                max_uploads_per_user_mod        INTEGER NOT NULL DEFAULT 100,
                max_uploads_per_user_admin      INTEGER NOT NULL DEFAULT 500,
                require_pq_signatures           INTEGER NOT NULL DEFAULT 0,
                p2p_distribution_enabled        INTEGER NOT NULL DEFAULT 0,
                server_description        TEXT    NOT NULL DEFAULT '',
                server_name               TEXT    NOT NULL DEFAULT '',
                dm_mailbox_ttl_days       INTEGER NOT NULL DEFAULT 30,
                message_keep_minutes      INTEGER NOT NULL DEFAULT 525600,
                erased_accounts_ttl_days  INTEGER NOT NULL DEFAULT 30,
                erased_accounts_cap       INTEGER NOT NULL DEFAULT 100000,
                world_time_scale          REAL    NOT NULL DEFAULT 1,
                fleet_supply_mode         TEXT    NOT NULL DEFAULT 'unlimited',
                media_visibility          TEXT    NOT NULL DEFAULT 'public',
                media_budget_mb           INTEGER NOT NULL DEFAULT 2048,
                media_per_person_mb       INTEGER NOT NULL DEFAULT 512,
                gameplay_preset           TEXT    NOT NULL DEFAULT 'forgiving',
                gameplay_levels           TEXT    NOT NULL DEFAULT '{}',
                operator                  TEXT    NOT NULL DEFAULT '',
                org_mail_ttl_days         INTEGER NOT NULL DEFAULT 7,
                door_day_mib              INTEGER NOT NULL DEFAULT 256,
                updated_at               INTEGER NOT NULL DEFAULT 0,
                updated_by                TEXT
            );
            INSERT OR IGNORE INTO server_settings (id) VALUES (1);"
        )?;

        // ── v0.237.0 — upload-storage limits became tunable ──
        // Operator: "we seem to have a limit to how many images the
        // server stores ... we should have whatever the variable is in
        // the server settings page." The per-user FIFO retention (was a
        // hardcoded 4 in storage/uploads.rs) and the server-wide disk
        // cap (was a hardcoded 500 MB in relay/api.rs) are now columns.
        // Idempotent ALTER for relays created before this migration.
        if conn.prepare("SELECT max_uploads_per_user FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN max_uploads_per_user INTEGER NOT NULL DEFAULT 4;
                 ALTER TABLE server_settings ADD COLUMN max_total_upload_mb  INTEGER NOT NULL DEFAULT 500;"
            )?;
            info!("Migration: added max_uploads_per_user + max_total_upload_mb (server_settings)");
        }

        // ── v0.253.0 — PQ Increment 3: gated PQ-signature enforcement ──
        // require_pq_signatures defaults 0 (OFF) so existing relays keep
        // accepting Ed25519-only exactly as before until the operator
        // explicitly opts in. Idempotent ALTER for pre-v0.253 relays.
        if conn.prepare("SELECT require_pq_signatures FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN require_pq_signatures INTEGER NOT NULL DEFAULT 0;"
            )?;
            info!("Migration: added require_pq_signatures (server_settings)");
        }

        // ── v0.262.16 — Server→Services: P2P-distribution soft gate ──
        // Soft toggle for the future BitTorrent model-distribution
        // feature. DEFAULT 0 (OFF) so existing relays are unaffected
        // (the feature isn't built; this is plumbing + a no-op gate).
        // Idempotent guarded ALTER, run BEFORE any SELECT of the column
        // (get_server_settings now reads it) — the 2026-05-17
        // migration-ordering lesson. The server_settings seed is
        // `(id) VALUES (1)` (never names columns) so the seed-names-new-
        // column failure class cannot occur here; the guarded ALTER is
        // purely for pre-v0.262.16 databases.
        if conn.prepare("SELECT p2p_distribution_enabled FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN p2p_distribution_enabled INTEGER NOT NULL DEFAULT 0;"
            )?;
            info!("Migration: added p2p_distribution_enabled (server_settings)");
        }

        // ── v0.478.0 — operator-set server description (shown in the launcher
        // server-detail pane). DEFAULT '' so existing relays are unaffected.
        // Guarded ALTER for pre-v0.478 databases, run before get_server_settings
        // reads the column (the migration-ordering lesson).
        if conn.prepare("SELECT server_description FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN server_description TEXT NOT NULL DEFAULT '';"
            )?;
            info!("Migration: added server_description (server_settings)");
        }

        // ── v0.480.0 — operator-set server NAME (shown in the launcher + chat).
        // DEFAULT '' so existing relays keep their config/env name. Guarded ALTER
        // before any read of the column (migration-ordering rule).
        if conn.prepare("SELECT server_name FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN server_name TEXT NOT NULL DEFAULT '';"
            )?;
            info!("Migration: added server_name (server_settings)");
        }

        // Guarded ALTER for pre-sealed-sender databases (2026-08-23): how
        // many days sealed DM envelopes sit in dm_mailbox before expiry.
        if conn.prepare("SELECT dm_mailbox_ttl_days FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN dm_mailbox_ttl_days INTEGER NOT NULL DEFAULT 30;"
            )?;
            info!("Migration: added dm_mailbox_ttl_days (server_settings)");
        }

        // Guarded ALTER (how long rooms keep their messages, in minutes, 2026-12-24): one year unless
        // the owner says otherwise (BUG-469). 0 = keep forever. A server from before kept it in days
        // (`message_retention_days`, 2026-08-24): its owner's number carries over, and the days go.
        let days = conn.prepare("SELECT message_retention_days FROM server_settings LIMIT 0").is_ok();
        if conn.prepare("SELECT message_keep_minutes FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN message_keep_minutes INTEGER NOT NULL DEFAULT 525600;"
            )?;
            if days {
                conn.execute_batch("UPDATE server_settings SET message_keep_minutes = message_retention_days * 1440;")?;
            }
            info!("Migration: added message_keep_minutes (server_settings)");
        }
        // Also when both are there: a release from before ran on this database in between and put its
        // own back at one year, which is nobody's choice.
        if days {
            conn.execute_batch("ALTER TABLE server_settings DROP COLUMN message_retention_days;")?;
        }
        // After the ALTER, so the column is there on a table of any age (BUG-046): a server that
        // still kept its room messages for ever keeps them one year from now on, once (BUG-469).
        let rooms_moved = server_settings::move_rooms_to_a_year(conn)?;

        // Guarded ALTERs (erased accounts remembered for a while, 2026-10-04, BUG-135): how
        // many days this relay remembers that an account was erased here, and the most such
        // entries it keeps at once (storage/erased_accounts.rs).
        if conn.prepare("SELECT erased_accounts_ttl_days FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN erased_accounts_ttl_days INTEGER NOT NULL DEFAULT 30;"
            )?;
            info!("Migration: added erased_accounts_ttl_days (server_settings)");
        }
        if conn.prepare("SELECT erased_accounts_cap FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN erased_accounts_cap INTEGER NOT NULL DEFAULT 100000;"
            )?;
            info!("Migration: added erased_accounts_cap (server_settings)");
        }

        // ── Erased accounts, remembered for a while (2026-10-04, BUG-135) ──
        // Its own batch with every column in the CREATE (the BUG-046 rule: nothing here
        // depends on an ALTER-added column). One row per key that erased its account here:
        // a one-way keyed fingerprint of the key, the DAY of the erase, and the window in days
        // in force then (the number the person read before deciding: a longer window set
        // later never extends it). Nothing else. WITHOUT ROWID, so not even the order of
        // erases within one day is kept. Culled by age and by a cap
        // (storage/erased_accounts.rs).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS erased_accounts (
                fingerprint TEXT PRIMARY KEY,
                erased_day  INTEGER NOT NULL,
                ttl_days    INTEGER NOT NULL
            ) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS idx_erased_accounts_day ON erased_accounts(erased_day);"
        )?;

        // Guarded ALTER (the shared world's clock speed, 2026-10-04): 1x, real
        // time (the operator's call that evening; it was 72x before), until an
        // admin sets another in Server Settings. No index or trigger reads the
        // column (BUG-046). A database that already has the column keeps the
        // speed stored in it: this DEFAULT only fills a row that has none.
        if conn.prepare("SELECT world_time_scale FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN world_time_scale REAL NOT NULL DEFAULT 1;"
            )?;
            info!("Migration: added world_time_scale (server_settings)");
        }

        // Guarded ALTER (the fleet's supply, 2026-10-04): "unlimited" (the operator: "the fleet
        // has unlimited of everything" during early development) until an admin picks
        // "stocked", the stores that can run empty, in Server Settings > Rules of the game > Fleet supply.
        if conn.prepare("SELECT fleet_supply_mode FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN fleet_supply_mode TEXT NOT NULL DEFAULT 'unlimited';"
            )?;
            info!("Migration: added fleet_supply_mode (server_settings)");
        }

        // Guarded ALTERs (the Media page, 2026-10-11; docs/design/files-showcase.md): who sees it,
        // its storage budget and each person's share of it. (A fourth, whether the public got
        // previews only, was taken out on 2026-12-15, BUG-525: nothing enforced it. A database made
        // before then keeps the column, unread and unwritten.) No index or trigger reads these
        // columns (BUG-046); each DEFAULT is the CREATE
        // TABLE's, and `ServerSettings::default()` matches it (storage/server_settings.rs
        // `media_settings_default_and_round_trip`).
        for (column, add) in [
            ("media_visibility", "ALTER TABLE server_settings ADD COLUMN media_visibility TEXT NOT NULL DEFAULT 'public';"),
            ("media_budget_mb", "ALTER TABLE server_settings ADD COLUMN media_budget_mb INTEGER NOT NULL DEFAULT 2048;"),
            ("media_per_person_mb", "ALTER TABLE server_settings ADD COLUMN media_per_person_mb INTEGER NOT NULL DEFAULT 512;"),
            // A server's gameplay rules (2026-11-21, storage/gameplay_rules.rs): Forgiving until an
            // admin picks another in Server Settings > Rules of the game.
            ("gameplay_preset", "ALTER TABLE server_settings ADD COLUMN gameplay_preset TEXT NOT NULL DEFAULT 'forgiving';"),
            ("gameplay_levels", "ALTER TABLE server_settings ADD COLUMN gameplay_levels TEXT NOT NULL DEFAULT '{}';"),
            // Who runs this server (2026-11-30, storage/server_operator.rs): nothing said until its
            // owner fills it in under Server Settings > Who runs this server.
            ("operator", "ALTER TABLE server_settings ADD COLUMN operator TEXT NOT NULL DEFAULT '';"),
            // What giving goes to (2027-01-01, storage/giving.rs): the shipped steps and wishlist until
            // its owner changes them under Server Settings > Goal and wishlist.
            ("giving", "ALTER TABLE server_settings ADD COLUMN giving TEXT NOT NULL DEFAULT '';"),
            // The organisation door (rung 0, 2026-12-09, handlers/door.rs): days a door note waits in a
            // mailbox (a note carrying a pass waits dm_mailbox_ttl_days instead), and the MiB of door
            // notes one sender may put in a day. Server Settings, beside the DM lifetime.
            ("org_mail_ttl_days", "ALTER TABLE server_settings ADD COLUMN org_mail_ttl_days INTEGER NOT NULL DEFAULT 7;"),
            ("door_day_mib", "ALTER TABLE server_settings ADD COLUMN door_day_mib INTEGER NOT NULL DEFAULT 256;"),
        ] {
            if conn.prepare(&format!("SELECT {column} FROM server_settings LIMIT 0")).is_err() {
                conn.execute_batch(add)?;
                info!("Migration: added {column} (server_settings)");
            }
        }

        // The fleet ledger (2026-10-04, storage/fleet_ledger.rs): what each player used from the
        // fleet and what they gave it. A new table in a batch of its own, every index over its
        // own CREATE TABLE columns, so a live database from before it simply gains it (BUG-046).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS fleet_ledger (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                public_key  TEXT    NOT NULL,
                kind        TEXT    NOT NULL,
                direction   TEXT    NOT NULL,
                item_id     TEXT    NOT NULL DEFAULT '',
                quantity    REAL    NOT NULL,
                game_time   REAL    NOT NULL,
                real_day    INTEGER NOT NULL,
                give_id     TEXT,
                home        TEXT    NOT NULL DEFAULT '',
                adjusted    INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_fleet_ledger_key ON fleet_ledger(public_key, id);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_fleet_ledger_give ON fleet_ledger(public_key, give_id) WHERE give_id IS NOT NULL;"
        )?;
        // What a line was worth in credits, gone with the game's money (2026-12-24): a line says what and
        // how many, which the old lines said too.
        if conn.prepare("SELECT value FROM fleet_ledger LIMIT 0").is_ok() {
            conn.execute_batch("ALTER TABLE fleet_ledger DROP COLUMN value;")?;
        }

        // Who asks to be let into the shared world (2026-12-31, storage/asks_in.rs). A batch of its own (BUG-046).
        conn.execute_batch("CREATE TABLE IF NOT EXISTS asks_in (public_key TEXT NOT NULL PRIMARY KEY, found TEXT NOT NULL, at INTEGER NOT NULL) WITHOUT ROWID;")?;

        // What people put down in the shared world, and each person's own list of what they put down and picked up
        // (2026-12-23, storage/lying.rs). New tables in a batch of their own (BUG-046).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS lying_things (
                id            TEXT    NOT NULL PRIMARY KEY,
                owner_key     TEXT    NOT NULL,
                by_name       TEXT    NOT NULL,
                home          TEXT    NOT NULL,
                item          TEXT    NOT NULL,
                qty           INTEGER NOT NULL,
                wear          INTEGER NOT NULL,
                quality       INTEGER NOT NULL,
                age_s         REAL    NOT NULL,
                x             REAL    NOT NULL,
                y             REAL    NOT NULL,
                z             REAL    NOT NULL,
                since_s       INTEGER NOT NULL,
                since_world_s REAL    NOT NULL,
                to_key        TEXT
            ) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS idx_lying_things_owner ON lying_things(owner_key);
            CREATE TABLE IF NOT EXISTS thing_moves (
                n          INTEGER PRIMARY KEY,
                public_key TEXT    NOT NULL,
                id         TEXT    NOT NULL,
                home       TEXT    NOT NULL,
                way        TEXT    NOT NULL,
                item       TEXT    NOT NULL,
                qty        INTEGER NOT NULL,
                wear       INTEGER NOT NULL,
                quality    INTEGER NOT NULL,
                age_s      REAL    NOT NULL,
                real_day   INTEGER NOT NULL,
                had        INTEGER NOT NULL DEFAULT 0,
                UNIQUE (public_key, id)
            );
            CREATE INDEX IF NOT EXISTS idx_thing_moves_day ON thing_moves(real_day);"
        )?;

        // The keys an admin's /name-release took a name from, and until when they cannot take it back
        // (2026-11-29, storage/channels.rs `release_name`). A new table, so an older database simply
        // gains it (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS name_release_holds (
                name       TEXT    NOT NULL COLLATE NOCASE,
                public_key TEXT    NOT NULL,
                until_ms   INTEGER NOT NULL,
                PRIMARY KEY (name, public_key)
            ) WITHOUT ROWID;"
        )?;

        // Withdrawn friendship passes (2026-10-09, storage/friend_passes.rs; blocking-and-safe-
        // mode.md 10b): the serials a key has taken back of the passes it gave, under a keyed
        // one-way fingerprint of that key (the erased-accounts secret, its own domain), never the
        // key. No end date (a pass has none), and kept past an account erase, since a row names
        // nobody. WITHOUT ROWID: small rows, looked up by their key. A new table in a batch of
        // its own, its key over its own CREATE TABLE columns, so a live database from before it
        // simply gains it (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS friend_cert_revocations (
                issuer_fingerprint TEXT    NOT NULL,
                serial             TEXT    NOT NULL,
                revoked_day        INTEGER NOT NULL,
                PRIMARY KEY (issuer_fingerprint, serial)
            ) WITHOUT ROWID;"
        )?;
        // Guarded ALTERs (the organisation door, rung 0, 2026-12-09, storage/org_rows.rs): an
        // organisation pass's withdrawal, counted apart from friendship ones. `org` is 'switch' or
        // 'removal' (NULL on a friendship row, which never lapses); `org_until` the relay's day plus
        // 187, after which the row is deleted; `tag` a removal row's opaque tag; `under_until` the
        // `org_until` of the removal row a switch was written over (whose `tag` it keeps). AFTER the
        // CREATE above, named by nothing before this point (BUG-046).
        if conn.prepare("SELECT org FROM friend_cert_revocations LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE friend_cert_revocations ADD COLUMN org TEXT;")?;
            info!("Migration: added org (friend_cert_revocations)");
        }
        if conn.prepare("SELECT org_until FROM friend_cert_revocations LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE friend_cert_revocations ADD COLUMN org_until INTEGER;")?;
            info!("Migration: added org_until (friend_cert_revocations)");
        }
        if conn.prepare("SELECT tag FROM friend_cert_revocations LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE friend_cert_revocations ADD COLUMN tag TEXT;")?;
            info!("Migration: added tag (friend_cert_revocations)");
        }
        if conn.prepare("SELECT under_until FROM friend_cert_revocations LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE friend_cert_revocations ADD COLUMN under_until INTEGER;")?;
            info!("Migration: added under_until (friend_cert_revocations)");
        }

        // This server's books (2026-12-22, storage/server_books.rs): the newest version its owner
        // signed, whole, as the object's JSON. A new table in a batch of its own, its key over its own
        // CREATE TABLE columns, so a live database from before it simply gains it (BUG-046). It took
        // the place of `server_settings.funding_figures` (2026-11-22): a database made before then
        // keeps that column, unread and unwritten.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS server_books (
                author_key   TEXT    PRIMARY KEY,
                published_at INTEGER NOT NULL,
                object       TEXT    NOT NULL
            ) WITHOUT ROWID;"
        )?;

        // What coins traded for (2027-01-01, storage/coin_prices.rs): six new tables in a batch of their own.
        conn.execute_batch(coin_prices::TABLES)?;

        // "Who can reach me" (2026-10-09, storage/reach.rs; blocking-and-safe-mode.md 10c): the
        // audience a person chose for each kind of contact. No row means the safe default for that
        // kind, so nobody needs a row to be protected. Listed by the account export and deleted by
        // the account erase. A new table in a batch of its own, its key over its own CREATE TABLE
        // columns, so a live database from before it simply gains it (BUG-046 concerns ALTER-added
        // columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS reach_settings (
                public_key TEXT NOT NULL,
                kind       TEXT NOT NULL,
                audience   TEXT NOT NULL,
                PRIMARY KEY (public_key, kind)
            ) WITHOUT ROWID;"
        )?;

        // Each person's block list as their app sealed it, for all their devices (2026-12-24,
        // storage/block_lists.rs, BUG-437). A new table in a batch of its own.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS block_lists (
                public_key TEXT PRIMARY KEY,
                data       TEXT NOT NULL,
                version    INTEGER NOT NULL
            );"
        )?;

        // Reports the admins can check (2026-10-09, storage/reports.rs; blocking-and-safe-mode.md
        // 10e): who reported whom, why, the evidence the reporter chose (with what the relay
        // could prove of it), the reporter's signature over it, and the decision. Culled 90 days
        // after its decision (storage/expiry.rs); open reports are kept. In the reporter's
        // export; their erase blanks the reporter and keeps the report. A new table in a batch of
        // its own, every index over its own CREATE TABLE columns, so a live database from before
        // it simply gains it (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS reports_v2 (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                reporter_key    TEXT    NOT NULL,
                target_key      TEXT    NOT NULL,
                context         TEXT    NOT NULL,
                reason          TEXT    NOT NULL,
                note            TEXT    NOT NULL DEFAULT '',
                evidence        TEXT    NOT NULL DEFAULT '[]',
                evidence_signed TEXT    NOT NULL DEFAULT '',
                evidence_hash   TEXT    NOT NULL,
                report_ts       INTEGER NOT NULL,
                report_sig      TEXT    NOT NULL,
                created_at      INTEGER NOT NULL,
                state           TEXT    NOT NULL DEFAULT 'open',
                decision        TEXT,
                decision_note   TEXT    NOT NULL DEFAULT '',
                decided_by      TEXT,
                decided_at      INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_reports_v2_reporter ON reports_v2(reporter_key, created_at);
            CREATE INDEX IF NOT EXISTS idx_reports_v2_state ON reports_v2(state, id);
            CREATE INDEX IF NOT EXISTS idx_reports_v2_decided ON reports_v2(decided_at);"
        )?;

        // Hide and keep (2026-11-20, storage/held.rs, docs/design/hide-and-keep.md): one row per
        // hidden post, its sealed package under data/held/<package>/. Nothing readable about the
        // content (the post's words are sealed with its files; the files' names only as keyed
        // hashes). Kept for its year whatever an erase asks (2258A(h)). A new table in a batch of
        // its own, every index over its own CREATE TABLE columns, so a live database from before it
        // simply gains it (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS held_items (
                id               INTEGER PRIMARY KEY AUTOINCREMENT,
                package          TEXT    NOT NULL UNIQUE,
                report_id        INTEGER NOT NULL,
                author_key       TEXT    NOT NULL,
                stamp            INTEGER NOT NULL,
                channel          TEXT    NOT NULL DEFAULT '',
                file_count       INTEGER NOT NULL DEFAULT 0,
                parts            INTEGER NOT NULL,
                sealed_bytes     INTEGER NOT NULL DEFAULT 0,
                sealed_to        TEXT    NOT NULL,
                card_at          INTEGER NOT NULL,
                name_hashes      TEXT    NOT NULL DEFAULT '[]',
                held_by          TEXT    NOT NULL,
                held_at          INTEGER NOT NULL,
                delete_after     INTEGER NOT NULL,
                legal_hold_until INTEGER NOT NULL DEFAULT 0,
                exported_count   INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_held_items_report ON held_items(report_id);
            CREATE INDEX IF NOT EXISTS idx_held_items_due ON held_items(delete_after);"
        )?;

        // The owner log (2026-11-20, storage/owner.rs): one row per claim of the owner role and per
        // handover of it, with the signed handover as it arrived. Never deleted; shown to admins.
        // A new table in a batch of its own (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS owner_log (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                kind      TEXT    NOT NULL,
                old_key   TEXT    NOT NULL,
                new_key   TEXT    NOT NULL,
                object_id TEXT    UNIQUE,
                reason    TEXT    NOT NULL,
                at        INTEGER NOT NULL,
                object    TEXT    NOT NULL
            );
            CREATE TABLE IF NOT EXISTS owner_successor (
                id         INTEGER PRIMARY KEY CHECK (id = 1),
                public_key TEXT    NOT NULL,
                card_at    INTEGER NOT NULL,
                named_at   INTEGER NOT NULL
            );"
        )?;
        // Guarded ALTER (the named successor, 2026-11-20, storage/owner.rs): who a held item is also
        // sealed to. AFTER held_items' CREATE above, per the BUG-046 ordering rule; empty for rows
        // sealed to the owner alone.
        if conn.prepare("SELECT also_sealed_to FROM held_items LIMIT 0").is_err() {
            conn.execute_batch("ALTER TABLE held_items ADD COLUMN also_sealed_to TEXT NOT NULL DEFAULT '';")?;
            info!("Migration: added also_sealed_to (held_items)");
        }

        // Hide and keep's signed actions (2026-11-20, storage/moderation_held.rs): one row per
        // hide, export, legal hold, destroy and restore carried out, with the signed object as it
        // arrived. Never deleted (the accountability record and the source of the public counts);
        // shown to admins only. A new table in a batch of its own (BUG-046 concerns ALTER-added
        // columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS held_actions (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                object_id   TEXT    NOT NULL UNIQUE,
                action      TEXT    NOT NULL,
                target      INTEGER NOT NULL,
                signer_key  TEXT    NOT NULL,
                reason      TEXT    NOT NULL,
                until_ms    INTEGER NOT NULL DEFAULT 0,
                signed_at   INTEGER NOT NULL,
                received_at INTEGER NOT NULL,
                object      TEXT    NOT NULL
            );"
        )?;

        // A hide and keep run in progress (round 10, after its critic: storage/held_runs.rs): a row
        // written before a run hides anything and gone once its words or its decision are written,
        // so a start acts only on a run a stop really cut short, never on held copies the owner
        // destroyed or restored since. A new table in a batch of its own (BUG-046 concerns
        // ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS hide_runs (
                id         INTEGER PRIMARY KEY AUTOINCREMENT,
                report_id  INTEGER NOT NULL,
                held_by    TEXT    NOT NULL,
                started_at INTEGER NOT NULL,
                recorded   INTEGER NOT NULL DEFAULT 0
            );"
        )?;

        // The Media page (2026-10-11, storage/files.rs and relay/files.rs; docs/design/
        // files-showcase.md "Increment 1, exact"): the items people published from their own
        // uploads, the server's categories (row 1 is General, never removed, because a removed
        // category's items move to it; seeded here, and put back if it is ever missing), the
        // categories members suggested, and each person's picks. New tables in a batch of their
        // own, every index over its own CREATE TABLE columns, so a live database from before them
        // simply gains them (BUG-046 concerns ALTER-added columns only). In the account export;
        // the erase takes a person's items, their picks and the picks of their items, and their
        // suggestions (storage/account.rs). `from_shelf` is where an item's upload was before it
        // was published (0 chat, 1 Shared Files, 2 uploaded for Media), so removing the item gives
        // it back there (the review's F2, 2026-10-11); no index reads it. `id` is AUTOINCREMENT so
        // a removed item's number is never given to the next one: an admin acting on a stale tile
        // must never reach someone else's item (W5, 2026-10-11). `kept_by` and `kept_at`: an admin
        // or a moderator who keeps the item on the server (A7, the operator's answers of
        // 2026-10-11, number 1), NULL when nobody does; '' once that person erased their account.
        // The table is new in this unreleased version, so these are in its CREATE TABLE.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS media_items (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                upload_filename TEXT    NOT NULL UNIQUE,
                uploader_key    TEXT    NOT NULL,
                title           TEXT    NOT NULL DEFAULT '',
                description     TEXT    NOT NULL DEFAULT '',
                category_id     INTEGER NOT NULL,
                kind            TEXT    NOT NULL,
                labels          TEXT    NOT NULL DEFAULT '',
                visibility      TEXT    NOT NULL DEFAULT 'public',
                featured        INTEGER NOT NULL DEFAULT 0,
                size_bytes      INTEGER NOT NULL,
                views           INTEGER NOT NULL DEFAULT 0,
                created_at      INTEGER NOT NULL,
                from_shelf      INTEGER NOT NULL,
                kept_by         TEXT,
                kept_at         INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_media_items_uploader ON media_items(uploader_key, id);
            CREATE INDEX IF NOT EXISTS idx_media_items_category ON media_items(category_id, id);
            CREATE TABLE IF NOT EXISTS media_categories (
                id          INTEGER PRIMARY KEY,
                name        TEXT    NOT NULL,
                description TEXT    NOT NULL DEFAULT '',
                position    INTEGER NOT NULL DEFAULT 0
            );
            INSERT OR IGNORE INTO media_categories (id, name, description, position) VALUES (1, 'General', '', 0);
            CREATE TABLE IF NOT EXISTS media_category_suggestions (
                id            INTEGER PRIMARY KEY,
                suggester_key TEXT    NOT NULL,
                name          TEXT    NOT NULL,
                note          TEXT    NOT NULL DEFAULT '',
                created_at    INTEGER NOT NULL,
                state         TEXT    NOT NULL DEFAULT 'open'
            );
            CREATE INDEX IF NOT EXISTS idx_media_suggestions_key ON media_category_suggestions(suggester_key, state);
            CREATE TABLE IF NOT EXISTS media_picks (
                picker_key TEXT    NOT NULL,
                item_id    INTEGER NOT NULL,
                picked_at  INTEGER NOT NULL,
                PRIMARY KEY (picker_key, item_id)
            ) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS idx_media_picks_item ON media_picks(item_id);"
        )?;

        // Media round 5 (2026-10-12, storage/files_items.rs; docs/design/media-round-5-plan.md
        // 3.1 and 10): an item's licence, whether its uploader offered it for the game
        // (`project_use`, off; only under CC0 or CC BY 4.0), and how many people downloaded it. `media_items` has shipped since
        // v0.1485.0, so live databases already hold it: these are guarded ALTERs, and they are
        // never named in its CREATE TABLE, so a fresh database gains them by the same path as an
        // old one. Every item published before reads "All rights reserved", what the law gives
        // every uploader with no statement at all (docs/reference/findings/
        // 2026-10-12-media-item-licences.md). `featured` keeps its column and gains a value: 0 none,
        // 1 the main shelf, 2 its category's shelf only (rows written so far are 0 or 1 and mean
        // what they did).
        for (column, add) in [
            ("licence", "ALTER TABLE media_items ADD COLUMN licence TEXT NOT NULL DEFAULT 'all_rights_reserved';"),
            ("project_use", "ALTER TABLE media_items ADD COLUMN project_use INTEGER NOT NULL DEFAULT 0;"),
            ("downloads", "ALTER TABLE media_items ADD COLUMN downloads INTEGER NOT NULL DEFAULT 0;"),
        ] {
            if conn.prepare(&format!("SELECT {column} FROM media_items LIMIT 0")).is_err() {
                conn.execute_batch(add)?;
                info!("Migration: added {column} (media_items)");
            }
        }
        // The indexes over those columns, in a batch of their own AFTER the ALTERs: an index that
        // names an ALTER-added column anywhere earlier stops a live database from opening (BUG-046;
        // `opens_a_v0_1489_media_database_and_migrates_it` opens one shaped like v0.1489.0's).
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_media_items_downloads ON media_items(downloads, id);
            CREATE INDEX IF NOT EXISTS idx_media_items_featured ON media_items(featured, category_id, id);"
        )?;
        // An item's other files and its cover (`media_item_files`: one row each; the item's own
        // file stays `media_items.upload_filename`, file 0), and every licence choice with the
        // signature over it (`media_licence_log`: the publish's, and each edit that changed the
        // licence or the game tick, with the edit's text so the hash can be checked again). New
        // tables in a batch of their own, every index over its own CREATE TABLE columns. A file's
        // size is its `user_uploads` row's; none is copied. In the account export and the erase
        // (storage/account.rs).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS media_item_files (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                item_id         INTEGER NOT NULL,
                upload_filename TEXT    NOT NULL UNIQUE,
                role            TEXT    NOT NULL,
                position        INTEGER NOT NULL,
                added_at        INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_media_item_files_item ON media_item_files(item_id, role, position);
            CREATE TABLE IF NOT EXISTS media_licence_log (
                id             INTEGER PRIMARY KEY AUTOINCREMENT,
                item_id        INTEGER NOT NULL,
                licence        TEXT    NOT NULL,
                project_use    INTEGER NOT NULL,
                set_by         TEXT    NOT NULL,
                signed_purpose TEXT    NOT NULL,
                signed_body    TEXT    NOT NULL DEFAULT '',
                signed_ts      INTEGER NOT NULL,
                signature      TEXT    NOT NULL,
                set_at         INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_media_licence_log_item ON media_licence_log(item_id, id);"
        )?;

        // Copyright reports about Media items (2026-10-13, storage/takedowns.rs and relay/
        // media_takedown.rs): the "Report a copyright problem" form anyone may send, signed in or
        // not, and the admin's decision, which the public takedown log shows. `name`, `contact`
        // and `statement` are personal: blanked 90 days after the decision (storage/expiry.rs).
        // A new table in a batch of its own, every index over its own CREATE TABLE columns, so a
        // live database from before it simply gains it (BUG-046 concerns ALTER-added columns only;
        // `a_database_from_before_takedowns_opens_and_gains_the_table` opens one). `id` is
        // AUTOINCREMENT so a number in the public log is never given to another report.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS takedown_requests (
                id            INTEGER PRIMARY KEY AUTOINCREMENT,
                item_id       INTEGER NOT NULL,
                item_title    TEXT    NOT NULL DEFAULT '',
                item_public   INTEGER NOT NULL DEFAULT 0,
                created_at    INTEGER NOT NULL,
                name          TEXT    NOT NULL DEFAULT '',
                contact       TEXT    NOT NULL DEFAULT '',
                statement     TEXT    NOT NULL DEFAULT '',
                state         TEXT    NOT NULL DEFAULT 'open',
                decision_note TEXT    NOT NULL DEFAULT '',
                decided_by    TEXT,
                decided_at    INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_takedown_requests_state ON takedown_requests(state, id);
            CREATE INDEX IF NOT EXISTS idx_takedown_requests_decided ON takedown_requests(decided_at);"
        )?;

        // Resumable uploads (2026-10-11, storage/upload_sessions.rs and relay/resumable.rs; docs/
        // design/files-showcase.md "Resumable uploads, exact"): one row per big Media file being
        // sent in pieces, until it is whole and stored (or cancelled, or idle for a day). `id` is
        // 32 random hex characters and names the pieces' file, `data/uploads-resume/<id>.part`;
        // `offset` is how many bytes of it are safely on disk; `size` what the file will be;
        // `shelf` where it goes when whole (2, Media); `blake3` the hash the app gave at start
        // ('' when none). A new table in a batch of its own, its index over its own CREATE TABLE
        // columns, so a live database from before it simply gains it (BUG-046 concerns
        // ALTER-added columns only; `an_older_database_gains_the_sessions_table` opens one). In
        // the account export (file name, size, offset) and the erase, which deletes the pieces
        // too (storage/account.rs).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS upload_sessions (
                id           TEXT    PRIMARY KEY,
                public_key   TEXT    NOT NULL,
                filename     TEXT    NOT NULL,
                content_type TEXT    NOT NULL,
                size         INTEGER NOT NULL,
                offset       INTEGER NOT NULL DEFAULT 0,
                shelf        INTEGER NOT NULL,
                blake3       TEXT    NOT NULL DEFAULT '',
                created_at   INTEGER NOT NULL,
                touched_at   INTEGER NOT NULL,
                keep_metadata INTEGER NOT NULL DEFAULT 0,
                hash_checked  INTEGER NOT NULL DEFAULT 0,
                done_answer   TEXT    NOT NULL DEFAULT '',
                counted_bytes INTEGER NOT NULL DEFAULT 0,
                counted_at    INTEGER NOT NULL DEFAULT 0
            ) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS idx_upload_sessions_key ON upload_sessions(public_key);"
        )?;
        // The last five columns (2026-10-11, new in this unreleased version, so in the CREATE
        // TABLE; the live database had no upload_sessions table when this was written, checked
        // 2026-10-11): `keep_metadata` is the person's choice to keep the file's hidden information
        // (B4); `hash_checked` says the BLAKE3 hash matched once, before anything changed the file
        // (the location strip changes it, so it is never hashed again: R1); `done_answer` is the
        // finished upload's answer, kept until the idle expiry so an app that lost its connection
        // during the finish still learns the stored name (R2). `counted_bytes` and `counted_at`
        // (R4-3) are a piece counted against the day's allowance whose offset is not stored yet,
        // and when it was counted: a relay that stops before the offset is stored gives those
        // bytes back, at the next start, to the day they were counted in.

        // Upload allowances (B3, 2026-10-11, storage/upload_counts.rs; the operator's answers of
        // 2026-10-11, number 3): how much each person uploaded in the current UTC day (`span`
        // 'day', `amount` in bytes) and how many uploads they started in the current clock hour
        // ('hour', a count), over every upload route. A row's window ends a day or an hour after
        // `starts_at`; ended windows are deleted when a new amount is added. A new table in a
        // batch of its own, its key over its own columns (BUG-046 concerns ALTER-added columns).
        // In the account export and erased with the account (storage/account.rs).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS upload_counts (
                public_key TEXT    NOT NULL,
                span       TEXT    NOT NULL,
                starts_at  INTEGER NOT NULL,
                amount     INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (public_key, span, starts_at)
            ) WITHOUT ROWID;"
        )?;

        // The admin log (2026-10-22, storage/admin_log.rs; docs/design/in-app-ops.md): every
        // change an admin makes through the action registry, when, which action, a summary that
        // never holds a token, an address or a person's key, and whether it worked. The admin is
        // a keyed one-way fingerprint (the erased-accounts secret, its own domain), never the
        // key, so a row names nobody once its admin's account is gone, as erased_accounts and
        // friend_cert_revocations already do. Trimmed to the newest ADMIN_LOG_KEEP rows. A new
        // table in a batch of its own (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS admin_log (
                id                INTEGER PRIMARY KEY AUTOINCREMENT,
                at_ms             INTEGER NOT NULL,
                admin_fingerprint TEXT    NOT NULL,
                action            TEXT    NOT NULL,
                summary           TEXT    NOT NULL,
                ok                INTEGER NOT NULL
            );"
        )?;

        // Paused federation peers (2026-10-22, storage/federation_pause.rs): a peer an admin
        // stopped federating with for now, its row and trust kept. While a row is here,
        // `list_federated_servers` leaves the peer out, so every federation path that reads the
        // registry treats it as absent: no outbound link, inbound hellos refused, an open link
        // closed by `until_removed`. Removing the peer removes this row with it. A new table in
        // a batch of its own (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS federation_paused (
                server_id TEXT    PRIMARY KEY,
                paused_at INTEGER NOT NULL
            ) WITHOUT ROWID;"
        )?;


        // ── v0.1132 — guaranteed local-only room toggle. Default ON: every
        // server keeps a #local channel that refuses federation, so members
        // always have a room that provably stays on this server. Operators
        // who don't want one turn it off here (the room stops being seeded
        // and the federation refusal lifts).
        if conn
            .prepare("SELECT local_channel_enabled FROM server_settings LIMIT 0")
            .is_err()
        {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN local_channel_enabled INTEGER NOT NULL DEFAULT 1;"
            )?;
            info!("Migration: added local_channel_enabled (server_settings)");
        }

        // ── v0.238.0 — per-role FIFO retention ──
        // Operator: "expand the sensible settings to include per ranking
        // such as unverified, verified, mod, admin." Same idempotent
        // ALTER pattern. On a relay that already had the v0.237 single
        // max_uploads_per_user column, forward a customized value (non-
        // default, != 4) into all four per-role columns so the operator's
        // tuning isn't lost.
        if conn.prepare("SELECT max_uploads_per_user_unverified FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN max_uploads_per_user_unverified INTEGER NOT NULL DEFAULT 4;
                 ALTER TABLE server_settings ADD COLUMN max_uploads_per_user_verified   INTEGER NOT NULL DEFAULT 20;
                 ALTER TABLE server_settings ADD COLUMN max_uploads_per_user_mod        INTEGER NOT NULL DEFAULT 100;
                 ALTER TABLE server_settings ADD COLUMN max_uploads_per_user_admin      INTEGER NOT NULL DEFAULT 500;"
            )?;
            let prev: i64 = conn.query_row(
                "SELECT max_uploads_per_user FROM server_settings WHERE id = 1",
                [],
                |row| row.get(0),
            ).unwrap_or(4);
            if prev != 4 {
                conn.execute(
                    "UPDATE server_settings SET
                        max_uploads_per_user_unverified = ?1,
                        max_uploads_per_user_verified   = ?1,
                        max_uploads_per_user_mod        = ?1,
                        max_uploads_per_user_admin      = ?1
                     WHERE id = 1",
                    rusqlite::params![prev],
                )?;
                info!("Migration: forwarded v0.237 max_uploads_per_user={} into all 4 per-role columns", prev);
            }
            info!("Migration: split max_uploads_per_user into per-role columns (server_settings)");
        }

        // ── v0.239.0 — data-driven roles table ──
        // See docs/design/roles-system.md. Creates `roles` + seeds the
        // 5 built-ins (unverified/verified/donor/mod/admin). Idempotent
        // (INSERT OR IGNORE preserves operator-tuned seed capabilities).
        // Inlined here (not a Storage method) because we're already
        // inside the migration's `conn` closure — calling a method that
        // re-enters with_conn would re-borrow the connection.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS roles (
                id          TEXT PRIMARY KEY,
                label       TEXT NOT NULL,
                color       TEXT NOT NULL,
                trust_level INTEGER NOT NULL,
                built_in    INTEGER NOT NULL,
                can_stream  INTEGER NOT NULL DEFAULT 1,
                can_upload  INTEGER NOT NULL,
                can_voice   INTEGER NOT NULL,
                base_tier   TEXT NOT NULL,
                sort_order  INTEGER NOT NULL DEFAULT 0,
                can_image_share INTEGER NOT NULL DEFAULT 1,
                can_file_share  INTEGER NOT NULL DEFAULT 1,
                max_chars        INTEGER NOT NULL DEFAULT 280,
                max_upload_mb    INTEGER NOT NULL DEFAULT 5,
                max_uploads_kept INTEGER NOT NULL DEFAULT 4,
                can_edit_ship    INTEGER NOT NULL DEFAULT 0,
                max_media_file_mb     INTEGER NOT NULL DEFAULT 0,
                max_private_file_mb   INTEGER NOT NULL DEFAULT 6,
                max_upload_mb_per_day INTEGER NOT NULL DEFAULT 100,
                max_uploads_per_hour  INTEGER NOT NULL DEFAULT 20,
                max_private_held_mb   INTEGER NOT NULL DEFAULT 30,
                max_forwarded_mb_per_day INTEGER NOT NULL DEFAULT 2048
             );",
        )?;
        // CRITICAL ORDERING (fixed v0.262.2 — production incident
        // 2026-05-17): the guarded ALTERs below MUST run BEFORE the seed
        // INSERT. On an existing relay.db the `CREATE TABLE IF NOT
        // EXISTS` above is a no-op, so the new columns
        // (can_image_share / max_chars / …) only exist after these
        // ALTERs. v0.261/v0.262 wrongly seeded first → on every live DB
        // the seed INSERT referenced a missing column → panic →
        // crash-loop → relay down. Fresh DBs were unaffected (CREATE
        // makes the columns) which is exactly why the bug shipped: the
        // upgrade path was never exercised. ALTER-then-seed is correct
        // for BOTH paths.

        // ── v0.261.0 — per-role image/file sharing capability ──
        // Operator: make image/file sharing per-role like streaming, so
        // effective = server master AND role capability. DEFAULT 1 so
        // every EXISTING role keeps sharing (sharing stays gated only by
        // the server-wide toggle exactly as before) — the upgrade is
        // non-breaking; the per-role denial is purely additive/opt-in.
        if conn.prepare("SELECT can_image_share FROM roles LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE roles ADD COLUMN can_image_share INTEGER NOT NULL DEFAULT 1;
                 ALTER TABLE roles ADD COLUMN can_file_share  INTEGER NOT NULL DEFAULT 1;"
            )?;
            info!("Migration: added can_image_share + can_file_share (roles)");
        }

        // ── v0.262.0 — R4: per-role numeric limits (operator-requested) ──
        // The Per-role-limits matrix + Roles grid merge into ONE table:
        // each role now OWNS max_chars / max_upload_mb / max_uploads_kept
        // instead of inheriting them from a server_settings tier via
        // base_tier. NON-BREAKING upgrade: after adding the columns,
        // backfill every existing role from the LIVE server_settings row
        // using its old base_tier, so each role keeps the EXACT effective
        // numbers it had pre-R4. base_tier is retained only as the
        // migration source + the add-form "prefill from preset"
        // convenience; it is no longer a runtime indirection.
        if conn.prepare("SELECT max_chars FROM roles LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE roles ADD COLUMN max_chars        INTEGER NOT NULL DEFAULT 280;
                 ALTER TABLE roles ADD COLUMN max_upload_mb    INTEGER NOT NULL DEFAULT 5;
                 ALTER TABLE roles ADD COLUMN max_uploads_kept INTEGER NOT NULL DEFAULT 4;"
            )?;
            // Backfill from the live server_settings tier the role used
            // to point at — behaviour is identical post-upgrade. (On a
            // fresh DB this whole block is skipped — CREATE already made
            // max_chars — so the seed below provides the numbers.)
            conn.execute_batch(
                "UPDATE roles SET
                   max_chars = (SELECT CASE roles.base_tier
                       WHEN 'verified' THEN s.max_chars_verified
                       WHEN 'mod'      THEN s.max_chars_mod
                       WHEN 'admin'    THEN s.max_chars_admin
                       ELSE s.max_chars_unverified END
                     FROM server_settings s WHERE s.id = 1),
                   max_upload_mb = (SELECT CASE roles.base_tier
                       WHEN 'verified' THEN s.max_upload_mb_verified
                       WHEN 'mod'      THEN s.max_upload_mb_mod
                       WHEN 'admin'    THEN s.max_upload_mb_admin
                       ELSE s.max_upload_mb_unverified END
                     FROM server_settings s WHERE s.id = 1),
                   max_uploads_kept = (SELECT CASE roles.base_tier
                       WHEN 'verified' THEN s.max_uploads_per_user_verified
                       WHEN 'mod'      THEN s.max_uploads_per_user_mod
                       WHEN 'admin'    THEN s.max_uploads_per_user_admin
                       ELSE s.max_uploads_per_user_unverified END
                     FROM server_settings s WHERE s.id = 1);"
            )?;
            info!("Migration: R4 — added per-role max_chars/max_upload_mb/max_uploads_kept + backfilled from base_tier");
        }

        // ── 2026-10-05: the ship-editing rank (ship homes increment 5) ──
        // `can_edit_ship`: a role with it builds in the ship's shared spaces
        // (the `zone:` frames: the Commons, First Street) through the server
        // (storage/roles.rs `has_ship_rank`). DEFAULT 0, so no existing role
        // gains it, except the built-in Admin, which has it by default (the
        // decisions taken for docs/design/ship-homes-increment-5-plan.md,
        // number 4). The UPDATE runs once, with the ALTER, so an admin who
        // later turns the rank off for Admin finds it still off after a
        // restart. One transaction (the upgrade's, since BUG-230), so a stop
        // between the two cannot leave
        // the column without Admin's rank. Placed after the ALTERs above and
        // before the seed below (the v0.262.2 ordering), and no index over
        // the column (BUG-046).
        if conn.prepare("SELECT can_edit_ship FROM roles LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE roles ADD COLUMN can_edit_ship INTEGER NOT NULL DEFAULT 0;
                 UPDATE roles SET can_edit_ship = 1 WHERE id = 'admin';"
            )?;
            info!("Migration: added can_edit_ship (roles); the built-in Admin role has it");
        }

        // ── 2026-10-11: four upload limits per role (docs/design/files-showcase.md, follow-ups
        // B1 to B3; storage/roles.rs) ──
        // `max_media_file_mb` (the largest Media file, 0 = up to the person's Media share),
        // `max_private_file_mb` (the largest file in a DM or a group, 6 as both apps used),
        // `max_upload_mb_per_day` and `max_uploads_per_hour` (0 = no limit), and
        // `max_private_held_mb` (B5: private files one person holds at once, 0 = no limit). The
        // allowances are given by tier once, with the columns, in one transaction (the upgrade's,
        // since BUG-230): Admin none,
        // Moderator 4096 MB, 200 an hour and 120 MB held, Verified (and Donor, and any custom role
        // on that tier) 1024 MB, 60 and 60 MB, anything else 100 MB, 20 and 30 MB; an admin's
        // later change survives a restart. After
        // the ALTERs above, before the seed below (the v0.262.2 ordering), no index over them
        // (BUG-046). `an_existing_roles_table_gains_the_upload_limits` opens a table from before.
        if conn.prepare("SELECT max_upload_mb_per_day FROM roles LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE roles ADD COLUMN max_media_file_mb     INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE roles ADD COLUMN max_private_file_mb   INTEGER NOT NULL DEFAULT 6;
                 ALTER TABLE roles ADD COLUMN max_upload_mb_per_day INTEGER NOT NULL DEFAULT 100;
                 ALTER TABLE roles ADD COLUMN max_uploads_per_hour  INTEGER NOT NULL DEFAULT 20;
                 ALTER TABLE roles ADD COLUMN max_private_held_mb   INTEGER NOT NULL DEFAULT 30;
                 UPDATE roles SET
                   max_upload_mb_per_day = CASE base_tier WHEN 'admin' THEN 0 WHEN 'mod' THEN 4096 WHEN 'verified' THEN 1024 ELSE 100 END,
                   max_uploads_per_hour  = CASE base_tier WHEN 'admin' THEN 0 WHEN 'mod' THEN 200  WHEN 'verified' THEN 60   ELSE 20  END,
                   max_private_held_mb   = CASE base_tier WHEN 'admin' THEN 0 WHEN 'mod' THEN 120  WHEN 'verified' THEN 60   ELSE 30  END;"
            )?;
            info!("Migration: added the Media file, private file, day, hour and private-held upload limits (roles)");
        }

        // ── 2026-10-11: what each role may send through the call forwarder a day ──
        // `max_forwarded_mb_per_day` (docs/design/files-showcase.md, "Device-to-device big files:
        // the shapes, exact", part 2; storage/roles.rs): MB a day one person's big files sent
        // device to device may pass through the server's call forwarder, counted there in memory.
        // 0 = no limit. Given by tier once, with the column, in one transaction (the upgrade's,
        // since BUG-230): Admin (and any
        // custom role on its tier) none, everything else 2048, as the upload limits above are; an
        // admin's later change survives a restart. After the ALTERs above, before the seed below
        // (the v0.262.2 ordering), no index over it (BUG-046).
        // `an_existing_roles_table_gains_the_forwarded_limit` opens a table from before.
        if conn.prepare("SELECT max_forwarded_mb_per_day FROM roles LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE roles ADD COLUMN max_forwarded_mb_per_day INTEGER NOT NULL DEFAULT 2048;
                 UPDATE roles SET max_forwarded_mb_per_day = CASE base_tier WHEN 'admin' THEN 0 ELSE 2048 END;"
            )?;
            info!("Migration: added the forwarded MB a day limit (roles)");
        }

        // Seed the 5 built-ins. Runs AFTER the ALTERs above so every
        // column exists on both fresh and upgraded DBs. INSERT OR IGNORE
        // → existing built-ins (already backfilled above on an upgrade)
        // are preserved untouched; only genuinely-missing rows insert.
        {
            // Tuple tail (mc,mu,mk) = the canonical historical per-tier
            // numbers (chars / upload MB / uploads-kept) each built-in
            // used to inherit via base_tier — now owned per-role (R4,
            // v0.262). Fresh DBs seed these directly; upgrades keep the
            // backfilled values (rows already exist → IGNORE). The last
            // number (ship) is `can_edit_ship`: only Admin has it (ship
            // homes increment 5). The two after it are the day's upload allowance in MB and the
            // hour's in uploads (B3, 2026-10-11; 0 = none, Admin's), then the MB of private files
            // one person may hold (B5): the same numbers the upgrade above gives by tier. The last
            // is the MB a day one person may send through the call forwarder (device-to-device big
            // files; 0 = none, Admin's).
            let seeds: &[(&str, &str, &str, i64, i64, i64, i64, &str, i64, i64, i64, i64, i64, i64, i64, i64, i64)] = &[
                ("unverified", "Unverified", "#9E9E9E", 0, 1, 0, 0, "unverified", 0,   280,   5,   4, 0,  100,  20,  30, 2048),
                ("verified",   "Verified",   "#4FC3F7", 1, 1, 1, 1, "verified",   1,  1000,  25,  20, 0, 1024,  60,  60, 2048),
                ("donor",      "Donor",      "#FFD54F", 2, 1, 1, 1, "verified",   2,  1000,  25,  20, 0, 1024,  60,  60, 2048),
                ("mod",        "Moderator",  "#81C784", 3, 1, 1, 1, "mod",        3,  4000, 100, 100, 0, 4096, 200, 120, 2048),
                ("admin",      "Admin",      "#E57373", 4, 1, 1, 1, "admin",      4, 10000, 500, 500, 1,    0,   0,   0,    0),
            ];
            for (id, label, color, trust, stream, upload, voice, tier, sort, mc, mu, mk, ship, per_day, per_hour, held, forwarded) in seeds {
                conn.execute(
                    "INSERT OR IGNORE INTO roles
                       (id,label,color,trust_level,built_in,can_stream,can_upload,can_voice,base_tier,sort_order,can_image_share,can_file_share,max_chars,max_upload_mb,max_uploads_kept,can_edit_ship,max_upload_mb_per_day,max_uploads_per_hour,max_private_held_mb,max_forwarded_mb_per_day)
                     VALUES (?1,?2,?3,?4,1,?5,?6,?7,?8,?9,1,1,?10,?11,?12,?13,?14,?15,?16,?17)",
                    rusqlite::params![id, label, color, trust, stream, upload, voice, tier, sort, mc, mu, mk, ship, per_day, per_hour, held, forwarded],
                )?;
            }
            info!("Migration: roles built-ins seeded (post-ALTER ordering)");
        }

        // ── v0.245.0 — banned_keys gains a display name ──
        // The modal Ban button deletes the user's registered_names rows
        // (so they vanish from the member list), which means /unban <name>
        // could no longer resolve a key — a ban became irreversible. Store
        // the display name at ban time so the server-settings "Banned
        // users" panel can list who's banned and offer a per-row Unban.
        // Idempotent ALTER for relays banned before this migration (their
        // rows just show an empty name until re-banned).
        if conn.prepare("SELECT name FROM banned_keys LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE banned_keys ADD COLUMN name TEXT NOT NULL DEFAULT '';"
            )?;
            info!("Migration: added name column to banned_keys");
        }

        // ── v0.201.0 — split max_upload_mb into per-role columns ──
        // Operator: upload size should be variable per rank. New columns
        // default to a trust ladder (5/25/100/500 MB for unverified/
        // verified/mod/admin). On a relay that already has the v0.200
        // single-column row, we copy the existing max_upload_mb forward
        // into all four new columns so the operator's tuning isn't lost.
        // The old max_upload_mb column is RETAINED for backward compat
        // with v0.200 clients but is no longer the source of truth.
        if conn.prepare("SELECT max_upload_mb_unverified FROM server_settings LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_settings ADD COLUMN max_upload_mb_unverified INTEGER NOT NULL DEFAULT 5;
                 ALTER TABLE server_settings ADD COLUMN max_upload_mb_verified   INTEGER NOT NULL DEFAULT 25;
                 ALTER TABLE server_settings ADD COLUMN max_upload_mb_mod        INTEGER NOT NULL DEFAULT 100;
                 ALTER TABLE server_settings ADD COLUMN max_upload_mb_admin      INTEGER NOT NULL DEFAULT 500;"
            )?;
            // Data migration: if the relay was on v0.200 with a customized
            // max_upload_mb (anything other than the default 25), forward
            // that value into all four per-role columns so the operator's
            // tuning is preserved. Pure defaults (25) stay defaulted.
            let prev: i64 = conn.query_row(
                "SELECT max_upload_mb FROM server_settings WHERE id = 1",
                [],
                |row| row.get(0),
            ).unwrap_or(25);
            if prev != 25 {
                conn.execute(
                    "UPDATE server_settings SET
                        max_upload_mb_unverified = ?1,
                        max_upload_mb_verified   = ?1,
                        max_upload_mb_mod        = ?1,
                        max_upload_mb_admin      = ?1
                     WHERE id = 1",
                    rusqlite::params![prev],
                )?;
                info!(
                    "Migration: forwarded v0.200 max_upload_mb={} into all 4 per-role columns",
                    prev
                );
            }
            info!("Migration: split max_upload_mb into per-role columns (server_settings)");
        }

        // (follows table removed 2026-08-24: it was the last server-side
        // social graph. Following is client-side over sealed control
        // messages; friendship is a client-held certificate verified
        // statelessly. Dropped in the migration section below.)

        // (Legacy groups/group_members/group_messages tables removed
        // 2026-08-23: they stored membership rosters and every group
        // message in plaintext. Groups are the E2EE P2P signed-object
        // system now (groups_p2p.rs — the relay stores only opaque
        // ciphertext). The legacy tables are dropped in the migration
        // section below.)

        // Friend codes table (out-of-band friend discovery).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS friend_codes (
                code TEXT PRIMARY KEY,
                public_key TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                expires_at INTEGER NOT NULL,
                uses_remaining INTEGER NOT NULL DEFAULT 1
            );

            CREATE INDEX IF NOT EXISTS idx_friend_codes_key
                ON friend_codes(public_key);"
        )?;

        // Marketplace listings table.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS marketplace_listings (
                id TEXT PRIMARY KEY,
                seller_key TEXT NOT NULL,
                seller_name TEXT,
                title TEXT NOT NULL,
                description TEXT,
                category TEXT NOT NULL,
                condition TEXT,
                price TEXT,
                payment_methods TEXT,
                location TEXT,
                images TEXT,
                status TEXT DEFAULT 'active',
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_marketplace_seller
                ON marketplace_listings(seller_key);
            CREATE INDEX IF NOT EXISTS idx_marketplace_status
                ON marketplace_listings(status);
            CREATE INDEX IF NOT EXISTS idx_marketplace_category
                ON marketplace_listings(category);

            CREATE TABLE IF NOT EXISTS listing_images (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                listing_id TEXT NOT NULL,
                url TEXT NOT NULL,
                position INTEGER DEFAULT 0,
                created_at TEXT NOT NULL,
                FOREIGN KEY (listing_id) REFERENCES marketplace_listings(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_listing_images_listing
                ON listing_images(listing_id, position);"
        )?;

        // FTS5 full-text search over marketplace listings.
        // Falls back silently if FTS5 is not compiled into this SQLite build.
        let marketplace_fts_ok = conn.execute_batch("
            CREATE VIRTUAL TABLE IF NOT EXISTS marketplace_fts
            USING fts5(listing_id UNINDEXED, title, description, category);
        ");

        if marketplace_fts_ok.is_ok() {
            info!("Marketplace FTS5 search index ready");
        } else {
            info!("Marketplace FTS5 not available — falling back to LIKE search");
        }

        // Listing reviews and seller aggregate ratings.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS listing_reviews (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                listing_id TEXT NOT NULL,
                reviewer_key TEXT NOT NULL,
                reviewer_name TEXT,
                rating INTEGER NOT NULL CHECK(rating >= 1 AND rating <= 5),
                comment TEXT DEFAULT '',
                created_at TEXT NOT NULL,
                FOREIGN KEY (listing_id) REFERENCES marketplace_listings(id) ON DELETE CASCADE,
                UNIQUE(listing_id, reviewer_key)
            );

            CREATE INDEX IF NOT EXISTS idx_reviews_listing
                ON listing_reviews(listing_id);
            CREATE INDEX IF NOT EXISTS idx_reviews_reviewer
                ON listing_reviews(reviewer_key);

            CREATE TABLE IF NOT EXISTS seller_ratings (
                seller_key TEXT PRIMARY KEY,
                avg_rating REAL DEFAULT 0,
                review_count INTEGER DEFAULT 0
            );"
        )?;

        // Assets table for the Asset Library.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS assets (
                id          TEXT PRIMARY KEY,
                owner_key   TEXT NOT NULL,
                filename    TEXT NOT NULL,
                file_type   TEXT NOT NULL,
                category    TEXT NOT NULL,
                tags        TEXT DEFAULT '[]',
                size_bytes  INTEGER NOT NULL DEFAULT 0,
                url         TEXT NOT NULL,
                description TEXT DEFAULT '',
                uploaded_at TEXT DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_assets_owner ON assets(owner_key);
            CREATE INDEX IF NOT EXISTS idx_assets_category ON assets(category);
            CREATE INDEX IF NOT EXISTS idx_assets_file_type ON assets(file_type);"
        )?;

        // Skill DNA tables
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS user_skills (
                user_key    TEXT NOT NULL,
                skill_id    TEXT NOT NULL,
                reality_xp  REAL NOT NULL DEFAULT 0,
                fantasy_xp  REAL NOT NULL DEFAULT 0,
                level       INTEGER NOT NULL DEFAULT 0,
                updated_at  INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (user_key, skill_id)
            );

            CREATE INDEX IF NOT EXISTS idx_user_skills_skill
                ON user_skills(skill_id, level);

            CREATE TABLE IF NOT EXISTS skill_verifications (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                skill_id    TEXT NOT NULL,
                from_key    TEXT NOT NULL,
                to_key      TEXT NOT NULL,
                note        TEXT NOT NULL DEFAULT '',
                created_at  INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_skill_verifications_to
                ON skill_verifications(to_key, skill_id);"
        )?;

        // Push notification subscriptions (WebPush API).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS push_subscriptions (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                public_key  TEXT NOT NULL,
                endpoint    TEXT NOT NULL UNIQUE,
                p256dh      TEXT NOT NULL,
                auth        TEXT NOT NULL,
                created_at  INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_push_subs_key
                ON push_subscriptions(public_key);"
        )?;

        // Notification preferences per user (DM, mentions, tasks, DND schedule, and since
        // notifications rung 2 the quiet-hours exceptions).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS notification_prefs (
                public_key        TEXT PRIMARY KEY,
                dm_enabled        INTEGER NOT NULL DEFAULT 1,
                mentions_enabled  INTEGER NOT NULL DEFAULT 1,
                tasks_enabled     INTEGER NOT NULL DEFAULT 1,
                dnd_start         TEXT DEFAULT NULL,
                dnd_end           TEXT DEFAULT NULL,
                quiet_friends     INTEGER NOT NULL DEFAULT 0,
                quiet_mentions    INTEGER NOT NULL DEFAULT 0
            );"
        )?;
        // Guarded ALTERs (notifications rung 2, 2026-10-31; docs/design/notifications.md): the
        // quiet-hours exceptions, a friend's DM and a mention or reply still notifying during quiet
        // hours, both off by default. A database from before them gains the columns here, right
        // after the CREATE that a fresh one gets them from; no index, trigger or view reads them
        // (BUG-046), and each DEFAULT is the CREATE TABLE's.
        for (column, add) in [
            ("quiet_friends", "ALTER TABLE notification_prefs ADD COLUMN quiet_friends INTEGER NOT NULL DEFAULT 0;"),
            ("quiet_mentions", "ALTER TABLE notification_prefs ADD COLUMN quiet_mentions INTEGER NOT NULL DEFAULT 0;"),
        ] {
            if conn.prepare(&format!("SELECT {column} FROM notification_prefs LIMIT 0")).is_err() {
                conn.execute_batch(add)?;
                info!("Migration: added {column} (notification_prefs)");
            }
        }

        // (listing_messages removed 2026-08-23: buyer-seller marketplace
        // conversations were stored plaintext with sender identity AND
        // broadcast to every connected client. Marketplace contact rides
        // sealed-sender E2EE DMs now; the legacy table is dropped in the
        // migration section below.)

        conn.execute_batch("
            -- Key rotation: maps an old identity key to a new one.
            -- old_key is PRIMARY KEY so each identity can only rotate forward once per entry.
            CREATE TABLE IF NOT EXISTS key_rotations (
                old_key    TEXT PRIMARY KEY,
                new_key    TEXT NOT NULL,
                sig_by_old TEXT NOT NULL,
                sig_by_new TEXT NOT NULL,
                rotated_at INTEGER NOT NULL
            );

            -- Encrypted vault blobs for cross-device sync.
            -- The blob is already AES-256-GCM encrypted by the client — we store it opaquely.
            CREATE TABLE IF NOT EXISTS vault_blobs (
                public_key TEXT PRIMARY KEY,
                blob       TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- System profiles for hardware/OS context (not sensitive, stored as JSON).
            CREATE TABLE IF NOT EXISTS system_profiles (
                public_key TEXT PRIMARY KEY,
                profile    TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );"
        )?;

        // Projects table for grouping tasks.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS projects (
                id          TEXT PRIMARY KEY,
                name        TEXT NOT NULL,
                description TEXT DEFAULT '',
                owner_key   TEXT NOT NULL,
                visibility  TEXT DEFAULT 'public',
                color       TEXT DEFAULT '#4488ff',
                icon        TEXT DEFAULT '📋',
                created_at  TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_projects_owner ON projects(owner_key);

            -- Seed the default project so the system works immediately.
            INSERT OR IGNORE INTO projects (id, name, description, owner_key, visibility, created_at)
            VALUES ('default', 'General', 'Default project', 'system', 'public', datetime('now'));"
        )?;

        // Migration: add project column to project_tasks if missing.
        if conn.prepare("SELECT project FROM project_tasks LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE project_tasks ADD COLUMN project TEXT DEFAULT 'default';"
            )?;
            info!("Migration: added project column to project_tasks");
        }
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_project_tasks_project ON project_tasks(project);"
        )?;

        // Signed profiles: cryptographically signed, replicated across servers.
        // No home server — the signature is the authority. Latest timestamp wins.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS signed_profiles (
                public_key  TEXT PRIMARY KEY,
                name        TEXT NOT NULL DEFAULT '',
                bio         TEXT NOT NULL DEFAULT '',
                avatar_url  TEXT NOT NULL DEFAULT '',
                banner_url  TEXT NOT NULL DEFAULT '',
                socials     TEXT NOT NULL DEFAULT '{}',
                pronouns    TEXT NOT NULL DEFAULT '',
                location    TEXT NOT NULL DEFAULT '',
                website     TEXT NOT NULL DEFAULT '',
                timestamp   INTEGER NOT NULL DEFAULT 0,
                signature   TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_signed_profiles_timestamp
                ON signed_profiles(timestamp);"
        )?;
        // The copies the profile save used to store with an empty signature (BUG-191): never valid
        // copies (no server could check one), and those from before 2026-10-11 hold fields their
        // owners keep for friends. Every copy is signed by its owner's app now, and the storage
        // refuses an unsigned one, so this finds nothing after the first start. `signature` has
        // been in the table since it was created, so this is safe on an old database (BUG-046).
        let unsigned = conn.execute("DELETE FROM signed_profiles WHERE signature = ''", [])?;
        if unsigned > 0 {
            info!("Removed {unsigned} unsigned profile copies kept for other servers (BUG-191)");
        }

        // Key cards (2026-10-22, storage/key_cards.rs, docs/design/key-cards.md): each person's
        // Kyber768 key signed by their own Dilithium3 identity, one row per person, the card's own
        // time and signature beside it. Replaced `registered_names.kyber_public`, a key the server
        // vouched for alone. A new table in a batch of its own, its key over its own CREATE TABLE
        // columns, so a live database from before it simply gains it (BUG-046 concerns ALTER-added
        // columns only). In the person's export and deleted by their erase.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS key_cards (
                public_key   TEXT PRIMARY KEY,
                kyber_public TEXT NOT NULL,
                signed_at    INTEGER NOT NULL,
                signature    TEXT NOT NULL
            ) WITHOUT ROWID;"
        )?;

        // Release signatures the server checked itself (2026-11-02, storage/front_door.rs,
        // docs/design/front-door.md section 3.1): one row per release version, written only after
        // both signatures over the manifest verified against the project's compiled-in release
        // keys, so the website can mark that release Signed. A new table in a batch of its own,
        // naming only its own CREATE TABLE columns (BUG-046 concerns ALTER-added columns only).
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS release_signatures (
                version         TEXT PRIMARY KEY,
                manifest_sha256 TEXT NOT NULL,
                manifest        TEXT NOT NULL,
                signature       TEXT NOT NULL,
                checked_at      INTEGER NOT NULL
            ) WITHOUT ROWID;"
        )?;

        // Phase 0 substrate: generic post-quantum signed objects.
        // Every higher-level domain (signed_profiles, vouches, VCs, governance proposals,
        // recovery shares, etc.) is a projection of this table.
        // Format: see docs/network/object_format.md and crates/humanity-protocol/src/object.rs
        // Crypto: ML-DSA-65 (Dilithium3) — 1952-byte pubkey, 3309-byte signature.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS signed_objects (
                object_id              TEXT PRIMARY KEY,
                protocol_version       INTEGER NOT NULL,
                object_type            TEXT NOT NULL,
                space_id               TEXT,
                channel_id             TEXT,
                author_fp              TEXT NOT NULL,
                author_pubkey          BLOB NOT NULL,
                created_at             INTEGER,
                payload_schema_version INTEGER NOT NULL,
                payload_encoding       TEXT NOT NULL,
                payload                BLOB NOT NULL,
                signature              BLOB NOT NULL,
                references_json        TEXT NOT NULL DEFAULT '[]',
                source_server          TEXT,
                received_at            INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_signed_objects_type_space
                ON signed_objects(object_type, space_id);

            CREATE INDEX IF NOT EXISTS idx_signed_objects_author_fp
                ON signed_objects(author_fp);

            CREATE INDEX IF NOT EXISTS idx_signed_objects_received_at
                ON signed_objects(received_at);

            -- P2P groups (docs/design/p2p-groups.md, Phase 1). PROJECTION of the
            -- group_v1 + group_member_v1 signed objects — a fast-read cache; the
            -- signed objects remain the authority and replicate peer-to-peer.
            -- group_id = the group_v1 object's object_id (self-certifying).
            CREATE TABLE IF NOT EXISTS p2p_groups (
                group_id        TEXT PRIMARY KEY,
                name            TEXT NOT NULL,
                creator_fp      TEXT NOT NULL,
                creator_pubkey  BLOB NOT NULL,
                created_at      INTEGER,
                -- 1 once the creator publishes a group_disband_v1 — the group
                -- then disappears from every member's list (the disband object
                -- is the durable, P2P-replicable tombstone).
                disbanded       INTEGER NOT NULL DEFAULT 0
            );

            -- The fold of the append-only membership log: who is currently in.
            CREATE TABLE IF NOT EXISTS p2p_group_roster (
                group_id      TEXT NOT NULL,
                member_fp     TEXT NOT NULL,
                member_pubkey BLOB NOT NULL,
                active        INTEGER NOT NULL DEFAULT 1,
                updated_at    INTEGER NOT NULL,
                PRIMARY KEY (group_id, member_fp)
            );
            CREATE INDEX IF NOT EXISTS idx_p2p_roster_member
                ON p2p_group_roster(member_fp);

            -- Creator-signed invite capabilities (projection of group_invite_v1).
            -- secret_hash = BLAKE3(invite secret); a joiner proves they hold the
            -- out-of-band ticket by revealing the secret in their group_join_v1.
            -- Lets members join WITHOUT the creator being online (the creator's
            -- signature on the invite is the standing authorization).
            CREATE TABLE IF NOT EXISTS p2p_group_invites (
                invite_id    TEXT PRIMARY KEY,
                group_id     TEXT NOT NULL,
                secret_hash  BLOB NOT NULL,
                expires_at   INTEGER NOT NULL,
                created_at   INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_p2p_invites_group
                ON p2p_group_invites(group_id);

            -- Phase 2: per-epoch group key objects (group_epoch_key_v1). The
            -- relay only indexes WHICH object holds epoch N's sealed keys — it
            -- never sees the key (each member's copy is ML-KEM-sealed inside the
            -- object payload). Members fetch the object + decrypt their entry.
            CREATE TABLE IF NOT EXISTS p2p_group_epochs (
                group_id    TEXT NOT NULL,
                epoch       INTEGER NOT NULL,
                object_id   TEXT NOT NULL,
                created_at  INTEGER,
                PRIMARY KEY (group_id, epoch)
            );

            -- Phase 2: encrypted group message log (group_msg_v1). The relay
            -- stores/serves the OPAQUE ciphertext (it cannot decrypt); only
            -- active members (roster) are projected here. The payload lives in
            -- signed_objects keyed by object_id.
            CREATE TABLE IF NOT EXISTS p2p_group_messages (
                object_id   TEXT PRIMARY KEY,
                group_id    TEXT NOT NULL,
                author_fp   TEXT NOT NULL,
                epoch       INTEGER NOT NULL,
                created_at  INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_p2p_messages_group
                ON p2p_group_messages(group_id, created_at);

            -- Phase 1 PR 2: Verifiable Credentials fast-lookup index.
            -- Auto-populated when a known VC schema is stored. The credential itself
            -- (signed authority) lives in signed_objects keyed by vc_object_id.
            CREATE TABLE IF NOT EXISTS vc_index (
                vc_object_id          TEXT PRIMARY KEY,
                issuer_did            TEXT NOT NULL,
                subject_did           TEXT NOT NULL,
                schema_id             TEXT NOT NULL,
                issued_at             INTEGER NOT NULL,
                expires_at            INTEGER,
                revoked_by_object_id  TEXT,
                withdrawn             INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_vc_subject ON vc_index(subject_did);
            CREATE INDEX IF NOT EXISTS idx_vc_issuer  ON vc_index(issuer_did);
            CREATE INDEX IF NOT EXISTS idx_vc_schema  ON vc_index(schema_id);

            -- Phase 2 PR 1: Multi-layer trust score cache.
            CREATE TABLE IF NOT EXISTS trust_scores (
                did                TEXT PRIMARY KEY,
                total              REAL NOT NULL,
                sub_scores_json    TEXT NOT NULL,
                inputs_json        TEXT NOT NULL,
                weights_version    INTEGER NOT NULL,
                computed_at        INTEGER NOT NULL
            );

            -- Phase 5 PR 1: Governance proposals fast-lookup index.
            CREATE TABLE IF NOT EXISTS proposals (
                proposal_object_id  TEXT PRIMARY KEY,
                proposer_did        TEXT NOT NULL,
                proposal_type       TEXT NOT NULL,
                scope               TEXT NOT NULL,
                space_id            TEXT,
                opens_at            INTEGER NOT NULL,
                closes_at           INTEGER NOT NULL,
                created_at          INTEGER NOT NULL,
                -- Scheduled re-votes (v0.1302). A decision is never mutated; it
                -- is SUPERSEDED by a later proposal on the same question, so the
                -- chain stays a real audit trail. All three are nullable and a
                -- proposal with all three NULL behaves exactly as before.
                --   review_after      absolute ms when this should be reviewed
                --   review_cadence_ms recurring interval, set the next review
                --   supersedes        proposal_object_id this one replaces
                review_after        INTEGER,
                review_cadence_ms   INTEGER,
                supersedes          TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_proposals_scope ON proposals(scope);
            CREATE INDEX IF NOT EXISTS idx_proposals_type  ON proposals(proposal_type);
            CREATE INDEX IF NOT EXISTS idx_proposals_space ON proposals(space_id);

            -- Phase 5 PR 1: Vote records. UNIQUE on (proposal, voter) prevents
            -- double-voting at the index level even if multiple distinct vote
            -- objects from the same voter survive deduplication.
            CREATE TABLE IF NOT EXISTS votes (
                vote_object_id      TEXT PRIMARY KEY,
                proposal_object_id  TEXT NOT NULL,
                voter_did           TEXT NOT NULL,
                choice              TEXT NOT NULL,
                weight_at_vote      REAL NOT NULL,
                cast_at             INTEGER NOT NULL,
                UNIQUE(proposal_object_id, voter_did)
            );
            CREATE INDEX IF NOT EXISTS idx_votes_proposal ON votes(proposal_object_id);
            CREATE INDEX IF NOT EXISTS idx_votes_voter    ON votes(voter_did);

            -- Open questions (2027-01-01, storage/open_votes.rs, docs/design/votes-with-choices.md): the ids of
            -- their answers in order, who leads and since when, what is decided, and what one waits for.
            CREATE TABLE IF NOT EXISTS open_questions (
                proposal_object_id  TEXT PRIMARY KEY,
                answers             TEXT NOT NULL,
                leader              TEXT,
                led_since           INTEGER NOT NULL DEFAULT 0,
                decided             TEXT,
                decided_at          INTEGER NOT NULL DEFAULT 0,
                opens_after         TEXT NOT NULL DEFAULT '',
                opens_on            TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_open_questions_after ON open_questions(opens_after);

            -- Phase 8 PR 1: AI-as-citizen status. Tracks subject_class declarations
            -- and controlled_by_v1 operator bindings per DID. AI agents must have
            -- a non-NULL operator_did to interact (enforced in put_signed_object).
            CREATE TABLE IF NOT EXISTS ai_status (
                did             TEXT PRIMARY KEY,
                subject_class   TEXT NOT NULL,
                operator_did    TEXT,
                last_updated    INTEGER NOT NULL
            );

            -- Recovery through trusted people (2026-10-21, storage/recovery.rs, the design
            -- docs/design/recovery-through-trusted-people.md). Nothing here names a trusted
            -- person: a piece is sealed to them and its note to the person themselves, so no
            -- social graph is kept. Replaced recovery_shares (which named each guardian in the
            -- clear), recovery_requests and recovery_approvals, dropped at start.
            CREATE TABLE IF NOT EXISTS recovery_pieces (
                holder_did   TEXT NOT NULL,
                set_id       TEXT NOT NULL,
                slot         INTEGER NOT NULL,
                needed       INTEGER NOT NULL,
                total        INTEGER NOT NULL,
                set_time     INTEGER NOT NULL,
                token_hash   BLOB NOT NULL,
                object_json  TEXT NOT NULL,
                received_at  INTEGER NOT NULL,
                PRIMARY KEY (holder_did, set_id, slot)
            ) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS recovery_floors (
                holder_did  TEXT PRIMARY KEY,
                floor_ms    INTEGER NOT NULL
            ) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS recovery_asks (
                code          TEXT PRIMARY KEY,
                holder_did    TEXT NOT NULL,
                one_time_key  BLOB NOT NULL,
                close_hash    TEXT NOT NULL,
                opened_at     INTEGER NOT NULL,
                expires_at    INTEGER NOT NULL
            ) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS idx_recovery_asks_holder ON recovery_asks(holder_did);
            CREATE INDEX IF NOT EXISTS idx_recovery_asks_expiry ON recovery_asks(expires_at);
            CREATE TABLE IF NOT EXISTS recovery_answers (
                code         TEXT NOT NULL,
                slot         INTEGER NOT NULL,
                set_id       TEXT NOT NULL,
                sealed       BLOB NOT NULL,
                answered_at  INTEGER NOT NULL,
                PRIMARY KEY (code, slot)
            ) WITHOUT ROWID;

            -- v0.116.0: multi-AI agent coordination — claim/heartbeat/release a scope.
            -- Lets multiple Claude Code sessions check in / out of specific scopes
            -- without trampling each other. agent_registry.ron declares canonical
            -- scopes; this table is the live runtime state.
            CREATE TABLE IF NOT EXISTS agent_sessions (
                scope_id            TEXT PRIMARY KEY,
                agent_id            TEXT NOT NULL,
                state               TEXT NOT NULL DEFAULT 'working',
                last_state_notes    TEXT NOT NULL DEFAULT '',
                claimed_at          INTEGER NOT NULL,
                last_heartbeat      INTEGER NOT NULL,
                completion_estimate REAL
            );
            CREATE INDEX IF NOT EXISTS idx_agent_sessions_heartbeat
                ON agent_sessions(last_heartbeat);

            -- Phase 3 PR 2: per-observer per-issuer continuous trust matrix.
            -- Each server tracks how much it trusts each issuer DID it has seen.
            -- Disputes drop trust; valid VCs raise it. Caps in [0, 1].
            CREATE TABLE IF NOT EXISTS issuer_trust (
                observer_server  TEXT NOT NULL,
                issuer_did       TEXT NOT NULL,
                trust            REAL NOT NULL,
                good_count       INTEGER NOT NULL DEFAULT 0,
                bad_count        INTEGER NOT NULL DEFAULT 0,
                last_event_at    INTEGER NOT NULL,
                PRIMARY KEY (observer_server, issuer_did)
            );
            CREATE INDEX IF NOT EXISTS idx_issuer_trust_did ON issuer_trust(issuer_did);"
        )?;

        // Migration: add origin_server column to messages for federated message persistence.
        if conn.prepare("SELECT origin_server FROM messages LIMIT 0").is_err() {
            let _ = conn.execute(
                "ALTER TABLE messages ADD COLUMN origin_server TEXT DEFAULT NULL",
                [],
            );
            info!("Migration: added origin_server column to messages");
        }

        // Migration (v0.301.0): add disbanded flag to p2p_groups so a creator
        // can tear a group down (group_disband_v1). Existing live DBs created
        // the table pre-v0.301 without the column; fresh DBs get it from the
        // CREATE above. DEFAULT 0 = every existing group stays live.
        if conn.prepare("SELECT disbanded FROM p2p_groups LIMIT 0").is_err() {
            let _ = conn.execute(
                "ALTER TABLE p2p_groups ADD COLUMN disbanded INTEGER NOT NULL DEFAULT 0",
                [],
            );
            info!("Migration: added disbanded column to p2p_groups");
        }

        // Migration (v0.1302): scheduled re-votes. A live DB created its
        // proposals table before these three columns existed; fresh DBs get
        // them from the CREATE above. All nullable, so every existing proposal
        // keeps behaving exactly as it did.
        //
        // BUG-046 discipline: these are ALTER-added, so the index over
        // `supersedes` lives HERE, after the ALTERs, and NOT in the main schema
        // batch. An index over an ALTER-added column in that batch passes on
        // every fresh-DB test and aborts the whole batch on the live database,
        // which is exactly how the relay went down for 25 minutes in v0.675.0.
        for (col, ddl) in [
            ("review_after", "ALTER TABLE proposals ADD COLUMN review_after INTEGER"),
            ("review_cadence_ms", "ALTER TABLE proposals ADD COLUMN review_cadence_ms INTEGER"),
            ("supersedes", "ALTER TABLE proposals ADD COLUMN supersedes TEXT"),
        ] {
            let probe = format!("SELECT {col} FROM proposals LIMIT 0");
            if conn.prepare(&probe).is_err() {
                let _ = conn.execute(ddl, []);
                info!("Migration: added {col} column to proposals");
            }
        }
        // Safe only because it follows the ALTERs above.
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_proposals_supersedes ON proposals(supersedes);
             CREATE INDEX IF NOT EXISTS idx_proposals_review ON proposals(review_after);"
        )?;

        // Server members table (membership tiers: member, contributor, mod, admin).
        // Guests have no row — they're just connected WebSocket peers.
        // Owner is stored in server-config.json, not this table.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS server_members (
                public_key TEXT PRIMARY KEY,
                name       TEXT,
                role       TEXT NOT NULL DEFAULT 'member',
                joined_at  TEXT NOT NULL,
                last_seen  TEXT,
                hide_presence INTEGER NOT NULL DEFAULT 0
            );"
        )?;

        // Guarded ALTER (privacy tiers, 2026-08-23) — placed AFTER the
        // CREATE above per the BUG-046 ordering rule (a fresh DB must
        // have the table before any probe/ALTER touches it). DEFAULT 0
        // for EXISTING rows (people already visible stay visible — no
        // surprise disappearances); join_server inserts NEW members with
        // 1 (fail-private until the onboarding tier picker records a
        // choice).
        if conn.prepare("SELECT hide_presence FROM server_members LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_members ADD COLUMN hide_presence INTEGER NOT NULL DEFAULT 0;"
            )?;
            info!("Migration: added hide_presence (server_members)");
        }

        // Guarded ALTER (DID resolution, 2026-09-06) — same BUG-046 ordering
        // rule as above: the ALTER and its index must come AFTER the CREATE,
        // because on a live database the table already exists without the
        // column and an index over it in the main batch would abort startup.
        //
        // did_fp is hex of BLAKE3(public_key)[..16], the same fingerprint a
        // did:hum: is base58 of. It is stored rather than computed per lookup
        // because resolution is a public unauthenticated endpoint, and hashing
        // every member's 1952-byte key on each miss is a table scan someone can
        // ask for as often as they like.
        //
        // Backfill lives in backfill_member_did_fp(), called after open.
        if conn.prepare("SELECT did_fp FROM server_members LIMIT 0").is_err() {
            conn.execute_batch(
                "ALTER TABLE server_members ADD COLUMN did_fp TEXT;"
            )?;
            info!("Migration: added did_fp (server_members)");
        }
        // Index created unconditionally but AFTER the ALTER, so it is present
        // on both a fresh database and a migrated one.
        conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_server_members_did_fp ON server_members(did_fp);"
        )?;

        // FTS5 full-text search over chat messages.
        // Uses a content table (content=messages) so we don't duplicate data.
        // Triggers keep the index in sync with every insert/update/delete.
        // Falls back silently if FTS5 is not compiled into this SQLite build.
        //
        // Migration: drop old 2-column FTS table if it exists (was: content, from_name).
        // The new table adds channel_id for column-scoped search.
        let has_fts_channel: bool = conn
            .prepare("SELECT channel_id FROM messages_fts LIMIT 0")
            .is_ok();
        if !has_fts_channel {
            let _ = conn.execute_batch("
                DROP TRIGGER IF EXISTS messages_fts_ai;
                DROP TRIGGER IF EXISTS messages_fts_ad;
                DROP TRIGGER IF EXISTS messages_fts_au;
                DROP TABLE IF EXISTS messages_fts;
            ");
            info!("Migration: rebuilding FTS5 index with channel_id column");
        }

        let fts_ok = conn.execute_batch("
            CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts
            USING fts5(content, from_name, channel_id, content='messages', content_rowid='id');

            -- Keep FTS index up to date automatically
            CREATE TRIGGER IF NOT EXISTS messages_fts_ai AFTER INSERT ON messages BEGIN
                INSERT INTO messages_fts(rowid, content, from_name, channel_id)
                VALUES (new.id, COALESCE(new.content,''), COALESCE(new.from_name,''), COALESCE(new.channel_id,'global'));
            END;
            CREATE TRIGGER IF NOT EXISTS messages_fts_ad AFTER DELETE ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, content, from_name, channel_id)
                VALUES ('delete', old.id, COALESCE(old.content,''), COALESCE(old.from_name,''), COALESCE(old.channel_id,'global'));
            END;
            CREATE TRIGGER IF NOT EXISTS messages_fts_au AFTER UPDATE ON messages BEGIN
                INSERT INTO messages_fts(messages_fts, rowid, content, from_name, channel_id)
                VALUES ('delete', old.id, COALESCE(old.content,''), COALESCE(old.from_name,''), COALESCE(old.channel_id,'global'));
                INSERT INTO messages_fts(rowid, content, from_name, channel_id)
                VALUES (new.id, COALESCE(new.content,''), COALESCE(new.from_name,''), COALESCE(new.channel_id,'global'));
            END;
        ");

        if fts_ok.is_ok() {
            // Populate FTS for any rows that pre-date the virtual table.
            // 'rebuild' is idempotent with content tables and only re-reads missing rows.
            let _ = conn.execute_batch(
                "INSERT INTO messages_fts(messages_fts) VALUES ('rebuild');"
            );
            info!("FTS5 search index ready");
        } else {
            info!("FTS5 not available — falling back to LIKE search");
        }

        // Reputation tables.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS reputation (
                public_key  TEXT PRIMARY KEY,
                score       INTEGER NOT NULL DEFAULT 0,
                level       INTEGER NOT NULL DEFAULT 0,
                updated_at  INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS reputation_events (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                public_key  TEXT NOT NULL,
                event_type  TEXT NOT NULL,
                points      INTEGER NOT NULL,
                reason      TEXT NOT NULL DEFAULT '',
                created_at  INTEGER NOT NULL,
                source_key  TEXT NOT NULL DEFAULT ''
            );

            CREATE INDEX IF NOT EXISTS idx_reputation_events_key
                ON reputation_events(public_key, created_at);
            CREATE INDEX IF NOT EXISTS idx_reputation_score
                ON reputation(score DESC);"
        )?;

        // Bug reports table.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS bug_reports (
                id              INTEGER PRIMARY KEY AUTOINCREMENT,
                title           TEXT NOT NULL,
                description     TEXT NOT NULL,
                steps           TEXT NOT NULL DEFAULT '',
                expected        TEXT NOT NULL DEFAULT '',
                actual          TEXT NOT NULL DEFAULT '',
                severity        TEXT NOT NULL DEFAULT 'medium',
                category        TEXT NOT NULL DEFAULT 'other',
                reporter_key    TEXT NOT NULL,
                reporter_name   TEXT NOT NULL DEFAULT '',
                browser_info    TEXT NOT NULL DEFAULT '',
                page_url        TEXT NOT NULL DEFAULT '',
                version         TEXT NOT NULL DEFAULT '',
                status          TEXT NOT NULL DEFAULT 'open',
                votes           INTEGER NOT NULL DEFAULT 0,
                created_at      INTEGER NOT NULL,
                updated_at      INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_bug_reports_status ON bug_reports(status);
            CREATE INDEX IF NOT EXISTS idx_bug_reports_severity ON bug_reports(severity);
            CREATE INDEX IF NOT EXISTS idx_bug_reports_category ON bug_reports(category);
            CREATE INDEX IF NOT EXISTS idx_bug_reports_reporter ON bug_reports(reporter_key);

            CREATE TABLE IF NOT EXISTS bug_votes (
                bug_id      INTEGER NOT NULL,
                voter_key   TEXT NOT NULL,
                voted_at    INTEGER NOT NULL,
                PRIMARY KEY (bug_id, voter_key),
                FOREIGN KEY (bug_id) REFERENCES bug_reports(id) ON DELETE CASCADE
            );"
        )?;

        // The last step: the upgrade commits, every step at once.
        upgrade.commit()?;
        let conn = writer;
        // A table holding people's data was dropped above: fold the zeroed pages out of the WAL
        // into the file now (the checkpoint cannot run inside the transaction).
        if scrub_wal {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        }

        // Build the read-only connection pool NOW — after every CREATE
        // TABLE / migration above has run on the writer `conn` and committed, so a pooled
        // reader never observes a schema-less database. The pool opens the
        // SAME file read-only with matching WAL/foreign_keys/busy_timeout
        // pragmas (see `pool::build_read_pool`). All current call sites still
        // use the writer via `with_conn`; read-heavy paths can adopt
        // `with_read_conn` incrementally for concurrency.
        let read_pool = pool::build_read_pool(path)?;

        info!("Database opened: {}", path.display());
        let (erase_secret, erase_secret_kept) = erased_accounts::load_secret(path);
        let db = Self {
            conn: Mutex::new(conn),
            read_pool,
            erase_secret,
            erase_secret_kept,
            stream: Default::default(),
            times: crate::relay::world_lock::WorldTimes::from_env(),
            held_swap: Mutex::new(()),
            #[cfg(test)]
            temp: None,
        };
        // Told to the owner where they look: the admin log, beside the log line above (BUG-469).
        if rooms_moved {
            if let Err(e) = db.admin_log_append(admin_log::THE_SERVER, server_settings::ROOMS_MOVED_ACTION, server_settings::ROOMS_MOVED_SAID, true) {
                tracing::error!("admin log: could not record the move of room messages to one year: {e}");
            }
        }
        Ok(db)
    }

    /// Tests only (BUG-159): a fresh database in the temp folder
    /// (`hum_<tag>_<pid>_<nanos>_<n>.db`), deleted with its `-wal` and `-shm` files when this
    /// storage is dropped. The guard rides inside the storage, so a relay built on it keeps
    /// the files exactly as long as it keeps the database, whoever drops it last. A test that
    /// reopens the same file holds a `humanity_core::test_temp::db` guard itself and uses `open`.
    #[cfg(test)]
    pub(crate) fn open_temp(tag: &str) -> Self {
        Self::open_sharing(&std::sync::Arc::new(humanity_core::test_temp::db(tag)))
    }

    /// Tests only (BUG-159): a fresh `relay.db` in a new temp folder of its own, for a test
    /// whose database must not share what is made beside it (the erased-accounts secret, a
    /// backups folder). The storage keeps the folder's guard, so the folder goes when it does.
    #[cfg(test)]
    pub(crate) fn open_temp_dir(tag: &str) -> Self {
        let dir = humanity_core::test_temp::dir(tag);
        let mut storage = Self::open(&dir.join("relay.db")).expect("open test db");
        storage.temp = Some(std::sync::Arc::new(dir));
        storage.homes_open()
    }

    /// Tests only: on a test's server homes are open, the map of them is shown and no number is kept aside, whatever
    /// data/server/homes.ron says a new server starts with. What a test set itself stays.
    #[cfg(test)]
    fn homes_open(self) -> Self {
        if self.get_state("homes").expect("the test db reads").is_none() {
            self.set_state("homes", r#"{"open":true,"map":true,"aside":[]}"#).expect("the test db writes");
        }
        // And everybody may enter the shared world, as on a server somebody hosts for friends: a test's people have fresh keys.
        // The lock's own tests (features.rs) set data/server/world_line.ron's rule back.
        if self.get_state("world_line").expect("the test db reads").is_none() {
            self.set_state("world_line", r#"{"who":"everybody"}"#).expect("the test db writes");
        }
        self
    }

    /// Tests only (BUG-159): open the database at `guard`'s path and keep a share of the
    /// guard, so the files are deleted only once the test's own handle and every storage
    /// opened this way on it are gone. For a relay a test starts (and may restart) on one
    /// file: the relay's tasks hold its storage past the end of the test body, until the
    /// runtime drops them, and the files must outlive the last of them.
    #[cfg(test)]
    pub(crate) fn open_sharing(guard: &std::sync::Arc<humanity_core::test_temp::TempPath>) -> Self {
        let mut storage = Self::open(guard).expect("open test db");
        storage.temp = Some(guard.clone());
        storage.homes_open()
    }
}

// Connection-pool plumbing for concurrent reads (R3). Not a domain module —
// it provides the read-only `r2d2` pool that backs `Storage::with_read_conn`.
mod pool;

/// The relay's database at start (BUG-230): the check's verdict, the upgrade's one transaction,
/// and the words a start that fails stops with.
mod start;
pub use start::{OpenFailure, UpgradeFailed};
use start::{Checked, UpgradeTransaction};

// Domain method modules — each has its own impl Storage block.
// Rust supports splitting impl blocks across files via the module system.
mod assets;
pub mod account;
/// The admin log of the action registry (2026-10-22, docs/design/in-app-ops.md).
pub mod admin_log;
/// Paused federation peers (2026-10-22): kept in the registry, left out of federation.
mod federation_pause;
pub mod backup_crypto;
pub mod backups;
pub mod erased_accounts;
mod expiry;
/// How long each room keeps its messages, and the clean-up that goes by it (2026-12-24).
mod keep_time;
pub use keep_time::Expired;
/// Federation's numbered outbox, places in linked servers' outboxes, and their bans (2026-10-22).
pub mod federation_log;
/// The copies held here of linked servers' posts and people, and what of them is gone there (2027-01-02, BUG-NEW-2).
pub mod federation_copies;
/// Each person's block list, sealed by their own app (2026-12-24, BUG-437).
mod block_lists;
mod board;
mod channels;
pub use channels::{ChannelPage, Page, Revoked, RELEASE_HOLD_MS, REVOKE_PREFIX_MIN};
/// The sealed DM mailbox; crate-visible for its day and numbering (BUG-259's handler test).
pub(crate) mod dms;
mod key_rotation;
mod marketplace;
mod messages;
pub mod names;
/// Rung 2 of the signed moderation logs: verify a signed action against the
/// space authority and apply it. See docs/design/signed_moderation_logs.md.
pub mod moderation;
mod misc;
mod pins;
/// Public for its `accepts_files` words (handlers/msg_handlers.rs checks a profile update by them).
pub mod profile;
mod projects;
mod push;
mod reactions;
mod skill_dna;
mod social;
mod system;
mod uploads;
mod reviews;
mod members;
// A server's gameplay rules: the realism levels its shared world plays by (2026-11-21).
pub mod gameplay_rules;
pub use gameplay_rules::GameplayRules;
/// A server's books, signed by its owner (2026-12-22, docs/design/money-page.md).
pub mod server_books;
pub mod coin_prices;
/// The monthly steps and the wishlist as this server's owner changed them (2027-01-01).
pub mod giving;
/// Who runs this server, said by its owner for the privacy page (2026-11-30).
pub mod server_operator;
pub use server_operator::ServerOperator;
mod server_settings;
pub use server_settings::{
    clamp_world_time_scale, default_world_time_scale, fleet_supply_mode_of, media_visibility_of, ServerSettings,
    DEFAULT_FLEET_SUPPLY_MODE, MEDIA_MB_RANGE, MEDIA_MEMBERS_NOTE,
    ERASED_ACCOUNTS_CAP_RANGE, ERASED_ACCOUNTS_TTL_DAYS_RANGE, DOOR_DAY_MIB_RANGE,
};
mod roles;
pub use roles::RoleDef;
pub use channels::BannedUser;
pub use channels::MutedUser;
mod agent_sessions;
mod ai_status;
mod credentials;
mod dids;
mod governance;
mod open_votes;
mod issuer_trust;
mod recovery;
mod signed_objects;
mod groups_p2p;
mod signed_profiles;
// Key cards: each person's Kyber768 key signed by their own identity (2026-10-22).
pub mod key_cards;
/// The website's front door: the release posts in #announcements and the release signatures the
/// server checked itself (2026-11-02, docs/design/front-door.md).
pub mod front_door;
mod trust_score;
mod notification_prefs;
mod vault_sync;
mod civilization;
/// The data/ folder's text files for the data-file routes (/api/data-files: called /api/files and
/// storage::files until 2026-10-19, when Files became the page people put their files on).
pub mod data_files;
mod bugs;
mod reputation;
mod game_persistence;
mod game_bans;
mod plots;
pub use plots::{plot_owner_id, wait_left_ms, PlotMove, WaitFor, Waiting};
pub mod homes_away;
/// Who may come into each home (2026-12-25).
pub mod home_guests;
// The building pieces the server keeps in its shared world (ship homes increment 5).
mod world_pieces;
pub use world_pieces::{NewPiece, StoredPiece};
pub mod fleet_ledger;
pub mod lying;
/// Who asks to be let into the shared world.
mod asks_in;
pub use asks_in::Asks;
pub use fleet_ledger::real_day_now;
pub use fleet_ledger::{Adjusted, FleetEntry, FleetGiveRecord, FleetSum, FleetTotals, NewFleetEntry, Recorded};
// Withdrawn friendship passes (2026-10-09, blocking-and-safe-mode.md 10b).
mod friend_passes;
pub use friend_passes::{FriendCertWithdrawal, FRIEND_CERT_WITHDRAWALS_MAX};
mod org_rows;
pub use org_rows::{OrgKind, OrgRestore, OrgRow, OrgWithdrawal, ORG_ROWS_MAX};
// "Who can reach me": the audience each person chose per kind of contact (2026-10-09, 10c).
mod reach;
pub mod reports;
// Hide and keep (2026-11-20, docs/design/hide-and-keep.md): a reported post out of view, kept sealed.
pub mod held;
// A hide and keep run in progress, marked until its words or its decision land (round 10).
pub mod held_runs;
// The server's owner (2026-11-20): the claim, the handover, the guard and their log.
pub mod owner;
// The writer connection's lock, which a panic inside a closure no longer poisons for good (2026-11-21).
mod conn_lock;
// Copyright reports about Media items and the public takedown log (2026-10-13).
pub mod takedowns;
// The Media page (2026-10-11, docs/design/files-showcase.md): items, categories, suggestions, picks.
pub mod files;
/// Resumable uploads' sessions (2026-10-11): a big Media file sent in pieces. Routes in relay/resumable.rs.
pub mod upload_sessions;
/// Each person's upload allowance used in the current day and hour (B3, 2026-10-11).
pub mod upload_counts;
/// Files from private conversations: how long they stay and how much one person holds (B5).
pub mod private_files;
pub mod docs_accord;

pub use civilization::CivilizationStats;
pub use notification_prefs::{sent_or_null, NotifPrefs, NotifPrefsChange, PushKind};
pub use bugs::BugReport;
pub use reputation::{ReputationRecord, ReputationEventRecord};
// Durable game-world snapshot + per-player progress (relay game-state
// persistence). See game_persistence.rs for the rationale + schema.
pub use game_persistence::{GameWorldSnapshot, PlayerProgress};
// Game-world bans, structurally SEPARATE from chat bans (free speech is a
// right; play is a privilege). See game_bans.rs.
pub use game_bans::GameBan;

#[cfg(test)]
mod resilient_open_tests {
    //! Coverage for open_resilient() corruption detection + backup
    //! restore (TIER 1 #3, post-2026-05-21). The healthy path must be a
    //! no-op wrapper around open(); the corrupt path must restore the
    //! newest HEALTHY backup; with no healthy backup it must FAIL LOUD
    //! (Err) rather than silently wipe or run corrupt.
    use super::*;

    fn tmp_dir(tag: &str) -> humanity_core::test_temp::TempPath {
        humanity_core::test_temp::dir(&format!("resilient_{tag}"))
    }

    /// Create a real, healthy relay DB at `path` with one known message
    /// so we can later assert which DB we ended up with.
    fn make_healthy_db(path: &Path, marker_ts: u64) {
        let s = Storage::open(path).expect("open healthy");
        s.with_conn(|c| {
            c.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                 VALUES ('chat','pk','name','hello', ?1, '{}', 'global')",
                rusqlite::params![marker_ts as i64],
            )
        }).unwrap();
        // Drop so WAL is checkpointed + file is closed before we copy it.
        drop(s);
    }

    fn marker_count(path: &Path, ts: u64) -> i64 {
        let s = Storage::open(path).unwrap();
        s.with_conn(|c| c.query_row(
            "SELECT COUNT(*) FROM messages WHERE timestamp = ?1",
            rusqlite::params![ts as i64],
            |r| r.get::<_, i64>(0),
        )).unwrap()
    }

    #[test]
    fn secure_delete_scrubs_deleted_message_bytes() {
        // Proves secure_delete=ON + the post-wipe wal_checkpoint(TRUNCATE) actually
        // remove deleted content from the on-disk files (audit 2026-06-12), not just
        // from the live table. Insert a uniquely-marked message, wipe, and assert the
        // marker is absent from both relay.db and its -wal.
        let dir = tmp_dir("secdel");
        let db = dir.join("relay.db");
        const MARKER: &str = "SECDEL_UNIQUE_MARKER_8f3a2c91";

        let s = Storage::open(&db).expect("open");
        s.with_conn(|c| {
            c.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                 VALUES ('chat','pk','name', ?1, 1, '{}', 'global')",
                rusqlite::params![MARKER],
            )
        }).unwrap();
        // Sanity: the marker is on disk before the wipe (so the test can fail).
        let _ = s.wipe_messages_in(files::Folders::live()).unwrap();
        drop(s); // final checkpoint + close

        let scan = |p: &std::path::Path| -> bool {
            match std::fs::read(p) {
                Ok(bytes) => bytes
                    .windows(MARKER.len())
                    .any(|w| w == MARKER.as_bytes()),
                Err(_) => false, // file absent (e.g. truncated -wal) counts as clean
            }
        };
        let wal = db.with_extension("db-wal");
        assert!(!scan(&db), "marker must be scrubbed from relay.db after secure delete");
        assert!(!scan(&wal), "marker must not linger in the WAL after checkpoint");
    }

    #[test]
    fn healthy_db_opens_normally() {
        let dir = tmp_dir("healthy");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();
        make_healthy_db(&db, 111);

        let s = Storage::open_resilient(&db, &backups).expect("healthy open_resilient");
        // The marker row is intact -> we opened the real DB, not a fresh one.
        let n = s.with_conn(|c| c.query_row(
            "SELECT COUNT(*) FROM messages WHERE timestamp = 111",
            [], |r| r.get::<_, i64>(0),
        )).unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn corrupt_db_restores_newest_healthy_backup() {
        let dir = tmp_dir("restore");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();

        // A healthy backup carrying marker 222.
        let backup = backups.join("relay-20260101-000000.db");
        make_healthy_db(&backup, 222);

        // The live DB is garbage (not a SQLite file at all).
        std::fs::write(&db, b"this is not a database, it is corrupt garbage").unwrap();

        let s = Storage::open_resilient(&db, &backups).expect("should recover from backup");
        // We restored the backup -> marker 222 present.
        let n = s.with_conn(|c| c.query_row(
            "SELECT COUNT(*) FROM messages WHERE timestamp = 222",
            [], |r| r.get::<_, i64>(0),
        )).unwrap();
        assert_eq!(n, 1);
        // The corrupt original was quarantined, not deleted.
        let quarantined = std::fs::read_dir(&dir).unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains("relay.db.corrupt-"));
        assert!(quarantined, "expected a quarantined relay.db.corrupt-* file");
    }

    /// The 2026-08-23 encrypted-backup path end-to-end: a SEALED backup
    /// (.db.enc, machine-local key beside the live DB) restores a corrupt
    /// database, and no decrypted scratch copy is left behind.
    #[test]
    fn corrupt_db_restores_from_sealed_backup() {
        let dir = tmp_dir("restore_sealed");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();

        // A healthy backup carrying marker 333, then sealed + plain removed
        // (exactly what the 6h backup loop does).
        let plain = backups.join("relay_20260101_000000.db");
        make_healthy_db(&plain, 333);
        let key = backup_crypto::load_or_create_key(&dir).expect("key");
        let sealed = backups.join("relay_20260101_000000.db.enc");
        backup_crypto::encrypt_file(&key, &plain, &sealed).unwrap();
        std::fs::remove_file(&plain).unwrap();

        // The live DB is garbage.
        std::fs::write(&db, b"corrupt garbage").unwrap();

        let s = Storage::open_resilient(&db, &backups).expect("should recover from sealed backup");
        let n = s.with_conn(|c| c.query_row(
            "SELECT COUNT(*) FROM messages WHERE timestamp = 333",
            [], |r| r.get::<_, i64>(0),
        )).unwrap();
        assert_eq!(n, 1);
        // The decrypted scratch copy must not linger.
        assert!(
            !backups.join("restore-scratch.db").exists(),
            "decrypted scratch copy must be removed after recovery"
        );
    }

    #[test]
    fn corrupt_db_no_backup_fails_loud_without_wiping() {
        let dir = tmp_dir("noback");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();

        // Corrupt live DB, EMPTY backups dir.
        std::fs::write(&db, b"corrupt, and no backups exist").unwrap();
        let before = std::fs::read(&db).unwrap();

        let result = Storage::open_resilient(&db, &backups);
        assert!(result.is_err(), "must fail loud when no healthy backup exists");
        // CRITICAL: the corrupt file must be LEFT IN PLACE (not quarantined
        // into a fresh-empty-schema situation, not wiped). Operator decides.
        let after = std::fs::read(&db).unwrap();
        assert_eq!(before, after, "corrupt live DB must be untouched on failed recovery");
    }

    #[test]
    fn skips_corrupt_backup_for_older_healthy_one() {
        let dir = tmp_dir("skip");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();

        // Older healthy backup (marker 333).
        let good = backups.join("relay-20260101-000000.db");
        make_healthy_db(&good, 333);
        // Make sure the newer one has a later mtime by writing it second.
        std::thread::sleep(std::time::Duration::from_millis(20));
        // Newer but CORRUPT backup.
        let bad = backups.join("relay-20260102-000000.db");
        std::fs::write(&bad, b"newer but corrupt backup").unwrap();

        // Corrupt live DB.
        std::fs::write(&db, b"corrupt live").unwrap();

        let _s = Storage::open_resilient(&db, &backups).expect("should fall back to older healthy backup");
        assert_eq!(marker_count(&db, 333), 1, "should have restored the older HEALTHY backup");
    }

    /// The names of the files in `dir` that contain `needle`.
    fn files_containing(dir: &Path, needle: &str) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains(needle))
            .collect()
    }

    /// How many messages carry the timestamp `ts`, read through a read-only connection, so a
    /// file whose upgrade fails can still be looked into without upgrading it.
    fn marker_count_readonly(path: &Path, ts: u64) -> i64 {
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        conn.query_row("SELECT COUNT(*) FROM messages WHERE timestamp = ?1", rusqlite::params![ts as i64], |r| r.get(0)).unwrap()
    }

    /// A real relay database with enough rows to span many pages, its newest line marked `ts`.
    /// The other lines are stamped from 1,000,000 on, clear of every marker the tests use (a
    /// first version stamped them 0 to 399, which holds 222, the backup's marker, and so passed
    /// "the backup is what opened" on the damaged file itself).
    fn make_full_db(path: &Path, ts: u64) {
        let s = Storage::open(path).expect("open");
        s.with_conn(|c| {
            for i in 0..400 {
                c.execute(
                    "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                     VALUES ('chat', 'pk', 'name', ?1, ?2, '{}', 'global')",
                    rusqlite::params![format!("line {i} of a day's talk, long enough to fill the pages {}", "x".repeat(200)), 1_000_000 + i as i64],
                )?;
            }
            c.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                 VALUES ('chat', 'pk', 'name', 'the newest line', ?1, '{}', 'global')",
                rusqlite::params![ts as i64],
            )
        })
        .unwrap();
    }

    /// BUG-230: A DAMAGED FILE IS STILL RESTORED FROM THE NEWEST BACKUP, the two ways a file is
    /// damaged on a disk: pages overwritten with garbage in the middle (the header and the schema
    /// still read, so it opens as a database and only the check finds the damage), and a file cut
    /// off at half its length. Each is moved aside as `relay.db.corrupt-<time>`, and the newest
    /// backup that passes the check is put in its place.
    ///
    /// Green on the code before the fix (this is what it already did). Seen red 2026-11-03 with the
    /// check's verdict planted wrong (a damaged file treated as healthy and sent straight to the
    /// upgrade): "garbage pages: the backup is what opened" (left: 0, right: 1): the upgrade ran
    /// through the damaged pages without a word, and the relay would have started on them. So the
    /// check before the upgrade is what finds the damage; the upgrade does not.
    #[test]
    fn a_damaged_file_is_still_restored_from_the_newest_backup() {
        let garbage = |p: &Path| {
            let mut bytes = std::fs::read(p).unwrap();
            let middle = (bytes.len() / 2) & !4095;
            for b in &mut bytes[middle..middle + 8 * 4096] {
                *b = 0xA5;
            }
            std::fs::write(p, bytes).unwrap();
        };
        let truncate = |p: &Path| {
            let len = std::fs::metadata(p).unwrap().len();
            std::fs::OpenOptions::new().write(true).open(p).unwrap().set_len((len / 2) & !4095).unwrap();
        };
        let cases: [(&str, &dyn Fn(&Path)); 2] = [("garbage pages", &garbage), ("cut off at half", &truncate)];
        for (case, damage) in cases {
            let dir = tmp_dir("damaged");
            let db = dir.join("relay.db");
            let backups = dir.join("backups");
            std::fs::create_dir_all(&backups).unwrap();
            make_healthy_db(&backups.join("relay-20260101-000000.db"), 222);
            make_full_db(&db, 111);
            damage(&db);

            let s = match Storage::open_resilient(&db, &backups) {
                Ok(s) => s,
                Err(e) => panic!("{case}: a damaged file is restored from its backup: {e}"),
            };
            let n = s.with_conn(|c| c.query_row("SELECT COUNT(*) FROM messages WHERE timestamp = 222", [], |r| r.get::<_, i64>(0))).unwrap();
            assert_eq!(n, 1, "{case}: the backup is what opened");
            assert_eq!(files_containing(&dir, "relay.db.corrupt-").iter().filter(|n| !n.ends_with("-wal") && !n.ends_with("-shm")).count(), 1, "{case}: the damaged file is kept beside it");
        }
    }

    /// BUG-230: A HEALTHY FILE WHOSE UPGRADE FAILS IS LEFT BYTE FOR BYTE AS IT WAS. The database the
    /// code before the chat access upgrade wrote (tests/fixtures/relay/relay_v0_1456.sql), in WAL
    /// mode as every relay database is, holding a view over `channels.read_only`: SQLite refuses the
    /// upgrade's DROP of that column (the plant of chat_access_tests.rs
    /// `the_upgrade_is_all_or_nothing`). Its backup is the same file from before its newest line
    /// was posted, so it fails the same step. Started twice (a start, then systemd's restart),
    /// through `open_resilient`, the path the relay's start takes: the file is not moved aside, no
    /// backup is copied in, every byte of it is as it was (the steps of the upgrade before the
    /// failing one included: the schema batch makes the tables added since v0.1456, so with the
    /// upgrade committed a step at a time they would stay), nothing waits beside it, and the error
    /// names the step.
    ///
    /// Seen red 2026-11-03 on the code before the fix: "the first start: the file is not moved
    /// aside" (left: ["relay.db.corrupt-1793713598"], right: []): the live file was quarantined and
    /// the older backup put in its place. With the start told apart but the upgrade's one
    /// transaction taken out (every step committing on its own, as before the fix): "the first
    /// start: every byte of the file is as it was (974848 bytes before, 1003520 after)".
    #[test]
    fn a_healthy_file_whose_upgrade_fails_is_left_as_it_was() {
        let dir = tmp_dir("upgrade_fails");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();
        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch("PRAGMA journal_mode=WAL;").unwrap();
            conn.execute_batch(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/relay/relay_v0_1456.sql"))).expect("the previous code's database loads from its dump");
            conn.execute_batch(
                "INSERT INTO channels (id, name, created_at, read_only, federated) VALUES ('general', 'general', 1, 0, 1);
                 INSERT INTO channels (id, name, created_at, read_only, federated) VALUES ('announcements', 'announcements', 1, 1, 1);
                 INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                     VALUES ('chat', 'pk', 'name', 'an older line', 444, '{}', 'general');
                 CREATE VIEW read_only_channels AS SELECT id FROM channels WHERE read_only = 1;",
            )
            .unwrap();
        }
        // The backup the 30-minute snapshot took before the newest line was posted.
        std::fs::copy(&db, backups.join("relay-20260101-000000.db")).unwrap();
        {
            let conn = Connection::open(&db).unwrap();
            conn.execute(
                "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json, channel_id)
                 VALUES ('chat', 'pk', 'name', 'the newest line', 555, '{}', 'general')",
                [],
            )
            .unwrap();
        }
        let before = std::fs::read(&db).unwrap();
        assert!(!dir.join("relay.db-wal").exists(), "the planted file was closed cleanly");

        for start in ["the first start", "a restart"] {
            let err = match Storage::open_resilient(&db, &backups) {
                Ok(_) => panic!("{start}: the upgrade fails, so the database does not open"),
                Err(e) => e.to_string(),
            };
            println!("{start}: {err}");
            assert_eq!(files_containing(&dir, ".corrupt-"), Vec::<String>::new(), "{start}: the file is not moved aside");
            let after = std::fs::read(&db).unwrap();
            assert!(after == before, "{start}: every byte of the file is as it was ({} bytes before, {} after)", before.len(), after.len());
            assert!(!dir.join("relay.db-wal").exists(), "{start}: nothing of the upgrade waits beside it");
            assert_eq!(marker_count_readonly(&db, 555), 1, "{start}: it still holds the newest line (no backup was copied in)");
            assert!(err.contains("read_only"), "{start}: the error says what SQLite refused: {err}");
            assert!(err.contains("src/relay/storage/mod.rs:"), "{start}: and names the step's place in the code: {err}");
        }
    }

    /// BUG-230: A FILE THAT CANNOT BE OPENED AT ALL IS NOT DAMAGE. Here `relay.db` is a folder,
    /// the stand-in for every reason SQLite cannot read a file that says nothing about its bytes
    /// (its permissions after a copy made as another user, a lock another program holds, the disk).
    /// Nothing is moved aside and no backup is put in its place.
    ///
    /// Seen red 2026-11-03 on the code before the fix: "it does not open": it opened, on the
    /// backup, copied in where the folder had been after the folder was moved aside.
    #[test]
    fn a_file_that_cannot_be_read_is_not_damage() {
        let dir = tmp_dir("unreadable");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();
        make_healthy_db(&backups.join("relay-20260101-000000.db"), 222);
        std::fs::create_dir_all(&db).unwrap();

        assert!(Storage::open_resilient(&db, &backups).is_err(), "it does not open");
        assert_eq!(files_containing(&dir, ".corrupt-"), Vec::<String>::new(), "nothing is moved aside");
        assert!(db.is_dir(), "the folder is where it was");
    }

    /// AN EMPTY FILE IS NOT A BACKUP. SQLite opens a file of no bytes as an empty database, which
    /// passes its check; restoring one would start the relay on nothing, a wipe that looks like a
    /// recovery. A backup has to hold a schema; an empty newest one is passed over for the older
    /// real one.
    ///
    /// Seen red 2026-11-03 on the code before the fix: "the older real backup is restored" (left:
    /// 0, right: 1): the empty file was put in place and opened as a fresh database.
    #[test]
    fn an_empty_backup_is_not_restored() {
        let dir = tmp_dir("empty_backup");
        let db = dir.join("relay.db");
        let backups = dir.join("backups");
        std::fs::create_dir_all(&backups).unwrap();
        make_healthy_db(&backups.join("relay-20260101-000000.db"), 333);
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(backups.join("relay-20260102-000000.db"), b"").unwrap();
        std::fs::write(&db, b"corrupt live").unwrap();

        let _s = Storage::open_resilient(&db, &backups).expect("the older real backup restores");
        drop(_s);
        assert_eq!(marker_count(&db, 333), 1, "the older real backup is restored");
    }

    /// A TABLE THE UPGRADE DROPS IS STILL SCRUBBED FROM THE FILE, now that the whole upgrade is one
    /// transaction (BUG-230): the checkpoint that folds the zeroed pages into the database file runs
    /// once the upgrade has committed, not inside it, where SQLite refuses it. Looked at while the
    /// database is still open, before closing it folds the log in anyway.
    ///
    /// Seen red 2026-11-03 with the checkpoint after the commit taken out (the run also had the
    /// transaction taken out, which leaves the DROP committed and the file the same): "the dropped
    /// DM graph is gone from relay.db" (the marker still in the main file). Green on the code before the fix,
    /// whose checkpoint ran inside each DROP's own batch.
    #[test]
    fn a_table_the_upgrade_drops_is_scrubbed_once_it_commits() {
        const MARKER: &str = "DROPPED_GRAPH_EDGE_5c1e09d7";
        let dir = tmp_dir("drop_scrub");
        let db = dir.join("relay.db");
        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch("PRAGMA journal_mode=WAL;").unwrap();
            conn.execute_batch(&format!(
                "CREATE TABLE direct_messages (id INTEGER PRIMARY KEY, from_key TEXT, to_key TEXT, content TEXT);
                 INSERT INTO direct_messages (from_key, to_key, content) VALUES ('alice', 'bob', '{MARKER}');"
            ))
            .unwrap();
        }
        let scan = |p: &Path| std::fs::read(p).map(|b| b.windows(MARKER.len()).any(|w| w == MARKER.as_bytes())).unwrap_or(false);
        assert!(scan(&db), "the marker is on disk before the upgrade (so the test can fail)");
        let s = Storage::open(&db).expect("open drops the table");
        assert!(!scan(&db), "the dropped DM graph is gone from relay.db");
        assert!(!scan(&dir.join("relay.db-wal")), "and from its log");
        drop(s);
    }
}
