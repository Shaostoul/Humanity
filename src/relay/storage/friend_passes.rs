//! Withdrawn friendship passes (2026-10-09, docs/design/blocking-and-safe-mode.md 10b).
//!
//! A friendship pass (humanity-protocol's pq_crypto.rs, v3) is held by the friend and checked by the
//! relay without a friends list. What the relay DOES keep is the list of passes their issuers
//! have taken back: `friend_cert_revocations (issuer_fingerprint, serial, revoked_day)`. A pass
//! carries a random serial, so one withdrawal names exactly one pass, and the issuer is the key
//! of the signed-in socket that sent `cert_revoke` (handlers/friend_passes.rs), so nobody can
//! withdraw a pass they did not give.
//!
//! A WITHDRAWAL IS ITS KEY'S, WHATEVER NAMES THAT KEY HOLDS (2026-11-29, the fifth critic's review,
//! which settled three reviews of this). A pass is given by a key, and the only devices that know
//! it are those holding that key: both apps share the passes they gave through the self-copy into
//! the key's own mailbox, which a device takes only when it comes from its own key
//! (web/chat/chat-social.js and chat-privacy.js `inner.from === myKey`, src/engine/dm.rs
//! `inner.from == me`), and `cert_revoked` goes only to that key's sockets. A device linked under the
//! same name by a link code has a key of its own, gets none of those copies, and never withdraws
//! another key's passes. So the row is kept under the one key that gave the pass and took it back:
//! - it never lapses, whatever names that key gains or loses (a release, `/gc`, a kick, a revoke,
//!   an erase), since no name is part of it;
//! - a revoked or stolen device with its own key can withdraw only its own passes, before or after;
//! - the ceiling is one row a withdrawal, per key, and a resend of a recorded one is answered as
//!   recorded before the ceiling is asked;
//! - nothing reaches another key, so nothing travels.
//! The second review's reading (a phone withdrawing a pass its laptop gave, as different keys) and
//! the name-scoped rows of the third and fourth reviews built on it described a flow no app has; the
//! fifth review found the name scope lapsed when the giving key lost the name, and this replaced it.
//!
//! NOT THE KEY: A KEYED FINGERPRINT OF IT (the coordinator's review, 2026-10-09). Public keys
//! are public, so a row holding one would tell whoever holds a copy of the database (a backup,
//! a breach, a subpoena) that this person took back friendships, and when. The row holds
//! BLAKE3 keyed with this relay's machine-local secret (the one `erased_accounts` uses,
//! `data/erased-accounts.key` beside the live database, never in the backups) over
//! `hum/withdrawn-pass/v1\n` + the lower-cased key. The different first line keeps the two uses
//! apart: the same key gives unrelated values in the two tables, and nobody can match one
//! against the other. One secret means one file to carry for both when a server moves (what else
//! travels with it: docs/ai/storage.md, "Moving a server").
//! With the database alone a row names nobody; the serial means nothing without the pass,
//! which only the two friends hold. A relay changed to log every pass presented could match a
//! serial to its holder, but the same changed relay could log who writes to whom today, so
//! this adds no new kind of exposure (section 5.3 of the design).
//!
//! KEPT PAST AN ACCOUNT ERASE. A pass has no end date (the operator, 2026-10-09), and the rows
//! no longer name anybody, so an erase leaves them: otherwise someone who erased their account
//! and signed up again with the same key (the same recovery phrase) would bring back every pass
//! they had withdrawn. The person's own export still lists them, by computing their fingerprint.
//!
//! WHEN THE SECRET CANNOT BE KEPT (a damaged or unwritable `erased-accounts.key`, which
//! `erased_accounts::load_secret` reports as `erase_secret_kept == false`, and /health as
//! `erase_memory: this_run_only`): this run's own secret would make every row written before it
//! unreadable, and every row written now unreadable after the next start. So the relay fails
//! safe: it records no withdrawal (and does not confirm one, so the issuer's client keeps
//! resending until a run can keep it), and counts every pass as withdrawn, which puts friends in
//! the stranger's lane (their messages still go, within the daily budget). A MISSING file is
//! created afresh, as for erased accounts; then the old rows never match again, which brings
//! withdrawn passes back. That is why CLAUDE.md says to carry the key file when moving a server.

use rusqlite::params;

use super::Storage;

/// The most withdrawals one key may have on record (a few thousand friendships changed or ended
/// over a lifetime is far beyond normal use). A ceiling, so a script with a key cannot fill the
/// server's disk with made-up serials.
pub const FRIEND_CERT_WITHDRAWALS_MAX: usize = 4_096;

/// Domain separation for the fingerprint: never the same value as `erased_accounts`' under the
/// same secret.
const WITHDRAWAL_FINGERPRINT_CONTEXT: &[u8] = b"hum/withdrawn-pass/v1\n";

/// The one-way fingerprint a withdrawal by `issuer_key` is kept under, with this relay's
/// `secret`: 64 hex characters. Trimmed and lower-cased first, so one identity written in
/// upper-case hex is the same issuer.
pub fn withdrawal_fingerprint(secret: &[u8; 32], issuer_key: &str) -> String {
    let mut h = blake3::Hasher::new_keyed(secret);
    h.update(WITHDRAWAL_FINGERPRINT_CONTEXT);
    h.update(issuer_key.trim().to_ascii_lowercase().as_bytes());
    h.finalize().to_hex().to_string()
}

/// What `withdraw_friend_cert` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendCertWithdrawal {
    /// Recorded now: from this moment the pass counts as no pass.
    Recorded,
    /// It was already withdrawn (a resend, or another of the issuer's devices got there first).
    AlreadyWithdrawn,
    /// Not recorded: this key already has [`FRIEND_CERT_WITHDRAWALS_MAX`] on record.
    TooMany,
    /// Not recorded: this run cannot keep its fingerprint secret (see the module note), so a row
    /// written now would stop matching at the next start. The issuer's client resends it later.
    CannotKeep,
}

impl Storage {
    /// The fingerprint `issuer_key`'s withdrawals are kept under on this relay.
    pub fn friend_pass_withdrawal_fingerprint(&self, issuer_key: &str) -> String {
        withdrawal_fingerprint(&self.erase_secret, issuer_key)
    }

    /// Record that `issuer_key` has taken back the pass named `serial`, on `day` (Unix days).
    /// Idempotent: withdrawing the same pass twice is [`FriendCertWithdrawal::AlreadyWithdrawn`].
    pub fn withdraw_friend_cert(&self, issuer_key: &str, serial: &str, day: i64) -> Result<FriendCertWithdrawal, rusqlite::Error> {
        if !self.erase_secret_kept {
            return Ok(FriendCertWithdrawal::CannotKeep);
        }
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_conn(|conn| {
            let exists: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2)",
                params![fp, serial],
                |r| r.get(0),
            )?;
            if exists {
                return Ok(FriendCertWithdrawal::AlreadyWithdrawn);
            }
            let have: i64 = conn.query_row(
                "SELECT COUNT(*) FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NULL",
                params![fp],
                |r| r.get(0),
            )?;
            if have as usize >= FRIEND_CERT_WITHDRAWALS_MAX {
                return Ok(FriendCertWithdrawal::TooMany);
            }
            conn.execute(
                "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day) VALUES (?1, ?2, ?3)",
                params![fp, serial, day],
            )?;
            Ok(FriendCertWithdrawal::Recorded)
        })
    }

    /// Has `issuer_key` taken back the pass named `serial`? Answers YES when it cannot know: a
    /// run that cannot keep its fingerprint secret (see the module note), or a database that
    /// cannot be read. The sender then falls back to the stranger's lane (their message still
    /// goes, within the daily budget), which is the safe side of not knowing whether consent
    /// stands.
    pub fn friend_cert_withdrawn(&self, issuer_key: &str, serial: &str) -> bool {
        if !self.erase_secret_kept {
            return true;
        }
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2)",
                params![fp, serial],
                |r| r.get::<_, bool>(0),
            )
        })
        .unwrap_or_else(|e| {
            tracing::error!("friend passes: could not read the withdrawals: {e}");
            true
        })
    }

    /// How many withdrawals `issuer_key` has on record.
    pub fn friend_cert_withdrawals_of(&self, issuer_key: &str) -> usize {
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NULL",
                params![fp],
                |r| r.get::<_, i64>(0),
            )
        })
        .unwrap_or(0) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own, for a test that opens its database more than once or puts a secret
    /// file beside it first (the guard outlives the storages declared after it).
    fn fresh_dir(tag: &str) -> humanity_core::test_temp::TempPath {
        humanity_core::test_temp::dir(&format!("friend_passes_{tag}"))
    }

    /// A withdrawal is recorded once, read back for its issuer only, and a resend is harmless.
    /// The table holds a keyed fingerprint, never the key, and not the value the erased-accounts
    /// table would hold for the same key under the same secret; a restart on the same database
    /// still reads it. One key cannot fill the table: past the ceiling nothing more is recorded.
    /// An account erase LEAVES the rows (they name nobody, and keeping them stops a sign-up with
    /// the same key from bringing back passes it withdrew), is not reported as unfinished
    /// because of them, and the person's own export still lists them.
    /// Seen red 2026-10-09 four ways: with the erase deleting the rows again under its own
    /// receipt label (the receipt assertion, listing `friend_pass_withdrawals`) and under
    /// another label ("an erase keeps the withdrawal"); with the plain lower-cased key stored
    /// instead of its fingerprint ("a stored value holds the key"); and, in the first version of
    /// this test, with the issuer left out of `friend_cert_withdrawn`'s WHERE clause ("another
    /// key's pass with the same serial is untouched").
    #[test]
    fn withdrawals_are_fingerprinted_capped_and_outlive_an_erase() {
        let dir = fresh_dir("main");
        let path = dir.join("relay.db");
        let db = Storage::open(&path).expect("open");
        let ada = "4F2A9C11D0E7B35A6C88AA01F4E2D9B7";
        let serial = "00112233445566778899aabbccddeeff";
        assert!(!db.friend_cert_withdrawn(ada, serial));
        assert_eq!(db.withdraw_friend_cert(ada, serial, 20_000).unwrap(), FriendCertWithdrawal::Recorded);
        assert!(db.friend_cert_withdrawn(ada, serial));
        assert!(db.friend_cert_withdrawn(&ada.to_lowercase(), serial), "the same key in lower case is the same issuer");
        assert!(!db.friend_cert_withdrawn("bo_key", serial), "another key's pass with the same serial is untouched");
        assert_eq!(db.withdraw_friend_cert(ada, serial, 20_001).unwrap(), FriendCertWithdrawal::AlreadyWithdrawn);
        assert_eq!(db.friend_cert_withdrawals_of(ada), 1);

        // What is stored: the fingerprint, the serial and the day. Nothing that holds the key.
        let (cols, stored): (Vec<String>, Vec<String>) = db
            .with_read_conn(|c| {
                let mut st = c.prepare("PRAGMA table_info(friend_cert_revocations)")?;
                let cols: Vec<String> = st.query_map([], |r| r.get::<_, String>(1))?.filter_map(|r| r.ok()).collect();
                let mut st = c.prepare("SELECT issuer_fingerprint FROM friend_cert_revocations")?;
                let fps: Vec<String> = st.query_map([], |r| r.get::<_, String>(0))?.filter_map(|r| r.ok()).collect();
                Ok((cols, fps))
            })
            .unwrap();
        assert_eq!(cols, ["issuer_fingerprint", "serial", "revoked_day", "org", "org_until", "tag", "under_until"], "the organisation door's columns are its own (storage/org_rows.rs); none holds the key");
        let lower = ada.to_lowercase();
        assert!(stored.iter().all(|v| !v.to_lowercase().contains(humanity_core::text::prefix(&lower, 8)) && v.len() == 64), "a stored value holds the key: {stored:?}");
        assert_eq!(stored, vec![db.friend_pass_withdrawal_fingerprint(ada)]);
        assert_ne!(stored[0], db.erased_account_fingerprint(ada), "not the erased-accounts value for the same key");
        assert_ne!(stored[0], withdrawal_fingerprint(&[0u8; 32], ada), "another secret gives another fingerprint");

        // The ceiling, for one key only. All but one filled in a single transaction (thousands
        // of separate writes would only make the test slow), the last through the real door.
        let spam_fp = db.friend_pass_withdrawal_fingerprint("spam_key");
        db.with_conn_mut(|conn| {
            let tx = conn.transaction().unwrap();
            for i in 1..FRIEND_CERT_WITHDRAWALS_MAX {
                tx.execute(
                    "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day) VALUES (?1, ?2, 20000)",
                    params![spam_fp, format!("{i:032x}")],
                )
                .unwrap();
            }
            tx.commit().unwrap();
        });
        assert_eq!(db.withdraw_friend_cert("spam_key", &format!("{:032x}", 0xffff_ffffu32), 20_000).unwrap(), FriendCertWithdrawal::Recorded);
        assert_eq!(db.withdraw_friend_cert("spam_key", &format!("{:032x}", 0xffff_fffeu32), 20_000).unwrap(), FriendCertWithdrawal::TooMany);
        // A resend of one already recorded is answered as recorded at the ceiling too (its
        // `cert_revoked` goes, so the app stops resending), with names gained or not (2026-11-29).
        db.register_name("Spam", "spam_key").unwrap();
        assert_eq!(db.withdraw_friend_cert("spam_key", &format!("{:032x}", 1), 20_001).unwrap(), FriendCertWithdrawal::AlreadyWithdrawn, "a resend at the ceiling");
        assert_eq!(db.friend_cert_withdrawals_of("spam_key"), FRIEND_CERT_WITHDRAWALS_MAX);
        assert_eq!(db.withdraw_friend_cert(ada, "ffeeddccbbaa99887766554433221100", 20_000).unwrap(), FriendCertWithdrawal::Recorded, "the ceiling is per key");

        // An erase leaves Ada's withdrawals: they still count, the erase is not reported as
        // unfinished because of them, and her export lists them.
        db.register_name("Ada", ada).unwrap();
        let export = db.export_account(ada, "Ada");
        assert_eq!(export["friend_pass_withdrawals"].as_array().map(|a| a.len()), Some(2), "her export lists her withdrawals");
        let receipt = db.delete_account(ada, "Ada");
        assert!(!receipt.iter().any(|(label, _)| label.contains("friend_pass")), "{receipt:?}");
        assert!(db.friend_cert_withdrawn(ada, serial), "an erase keeps the withdrawal");
        assert_eq!(db.friend_cert_withdrawals_of(ada), 2);
        assert!(!db.erase_left_rows(ada), "the kept withdrawals do not make the erase unfinished");
        assert_eq!(db.export_account(ada, "Ada")["friend_pass_withdrawals"].as_array().map(|a| a.len()), Some(2));

        // A restart on the same database (and secret file) still reads them.
        drop(db);
        let reopened = Storage::open(&path).expect("reopen");
        assert!(reopened.friend_cert_withdrawn(ada, serial), "a restart forgot the withdrawal");
    }

    /// A damaged secret file (the erased-accounts module's "this run only" case): nothing can be
    /// recorded so that it lasts, and nothing written before can be read, so no withdrawal is
    /// recorded or confirmed, and every pass counts as withdrawn this run.
    /// Seen red 2026-10-09 with the `erase_secret_kept` check taken out of
    /// `friend_cert_withdrawn`: "every pass counts as withdrawn when the secret cannot be kept".
    /// A WITHDRAWAL IS ITS KEY'S, WHATEVER NAMES THE KEY LOSES (2026-11-29, the fifth critic's review:
    /// the name-scoped rows of the third and fourth reviews lapsed when the key that gave the pass
    /// stopped holding the name). One key for each way a key loses a name, each taking back a pass
    /// it gave first: an admin's `/name-release`, `/gc`, a kick by key and by name, a revoke from
    /// another of its devices, and an erase. Each pass stays withdrawn, and when the key takes a name
    /// again. A key that did not give a pass cannot take it back.
    ///
    /// Seen red 2026-11-29 with the withdrawal kept under the key's names only (a78e2a12e's scope
    /// without the key's own row): "lapsed when the key's name was released" failed.
    #[test]
    fn a_withdrawal_is_its_keys_whatever_names_it_loses() {
        let dir = fresh_dir("names_lost");
        let db = Storage::open(&dir.join("relay.db")).expect("open");
        let serial = |n: u8| format!("{:032x}", 0x5e00 + n as u32);
        let paths = ["released", "collected", "kicked by key", "kicked by name", "revoked", "erased"];
        for i in 0..paths.len() {
            let (key, name) = (format!("key_{i:02}_issuer"), format!("Name{i}"));
            db.register_name(&name, &key).unwrap();
            assert_eq!(db.withdraw_friend_cert(&key, &serial(i as u8), 20_000).unwrap(), FriendCertWithdrawal::Recorded);
        }
        db.release_name("Name0").unwrap();
        db.delete_registered_name("key_02_issuer").unwrap();
        db.delete_registered_names_by_name("Name3").unwrap();
        db.register_name("Name4", "key_04_phone").unwrap();
        db.revoke_device("key_04_phone", "Name4", "key_04_issuer").unwrap();
        let uploads = humanity_core::test_temp::dir("names_lost_uploads");
        let members = humanity_core::test_temp::dir("names_lost_members");
        let resume = humanity_core::test_temp::dir("names_lost_resume");
        let waiting = humanity_core::test_temp::dir("names_lost_waiting");
        let folders = crate::relay::storage::files::Folders { uploads: &uploads, members: &members, resume: &resume, waiting: &waiting };
        db.delete_account_in("key_05_issuer", "Name5", folders);
        // Last: /gc takes every name nobody has written under in 90 days, these included.
        assert!(db.garbage_collect_names(90).unwrap().contains(&"Name1".to_string()), "test setup: /gc takes Name1");
        for (i, path) in paths.iter().enumerate() {
            let key = format!("key_{i:02}_issuer");
            assert!(db.names_of_key(&key).is_empty(), "test setup: {path} took the key's name");
            assert!(db.friend_cert_withdrawn(&key, &serial(i as u8)), "lapsed when the key's name was {path}");
            db.register_name(&format!("Again{i}"), &key).unwrap();
            assert!(db.friend_cert_withdrawn(&key, &serial(i as u8)), "lapsed when the key took a name again after it was {path}");
        }
        db.register_name("Shared", "giver").unwrap();
        db.register_name("Shared", "linked").unwrap();
        db.withdraw_friend_cert("linked", &serial(99), 20_000).unwrap();
        assert!(!db.friend_cert_withdrawn("giver", &serial(99)), "a key took back a pass it did not give");
    }

    #[test]
    fn a_damaged_secret_counts_every_pass_as_withdrawn_and_records_nothing() {
        let dir = fresh_dir("damaged");
        std::fs::write(dir.join(super::super::erased_accounts::KEY_FILE), b"0123456789").unwrap();
        let db = Storage::open(&dir.join("relay.db")).expect("a damaged secret file must not stop the relay");
        assert!(!db.erase_memory_kept(), "precondition: this run cannot keep its secret");
        let serial = "00112233445566778899aabbccddeeff";
        assert!(db.friend_cert_withdrawn("ada_key", serial), "every pass counts as withdrawn when the secret cannot be kept");
        assert_eq!(db.withdraw_friend_cert("ada_key", serial, 20_000).unwrap(), FriendCertWithdrawal::CannotKeep);
        assert_eq!(db.friend_cert_withdrawals_of("ada_key"), 0, "nothing recorded");
    }
}
