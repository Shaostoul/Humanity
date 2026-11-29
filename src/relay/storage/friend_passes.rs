//! Withdrawn friendship passes (2026-10-09, docs/design/blocking-and-safe-mode.md 10b).
//!
//! A friendship pass (relay/core/pq_crypto.rs, v2) is held by the friend and checked by the
//! relay without a friends list. What the relay DOES keep is the list of passes their issuers
//! have taken back: `friend_cert_revocations (issuer_fingerprint, serial, revoked_day)`. A pass
//! carries a random serial, so one withdrawal names exactly one pass, and the issuer is the key
//! of the signed-in socket that sent `cert_revoke` (handlers/friend_passes.rs), so nobody can
//! withdraw a pass they did not give.
//!
//! A WITHDRAWAL IS THE PERSON'S, NOT ONE DEVICE'S (2026-11-29, the third and fourth critics'
//! reviews). A person's devices share the passes they gave (web/chat/chat-dm-store.js, "Passes
//! across my own devices"), so the phone may withdraw a pass the laptop gave; the apps keep only
//! the serial of each pass, not which device gave it. So a withdrawal is recorded under the key
//! that sent it (its own passes) and under each NAME that key holds when it sends it (a keyed
//! fingerprint of the name, in its own domain), written once each; and a pass counts as withdrawn
//! when a row for its serial sits under its issuer's key or under a name its issuer holds now.
//! - It survives the withdrawing device being revoked or erased: the row is the name's, not the
//!   device's.
//! - It reaches only devices under a name the withdrawing device held: a key holding "Bob" and
//!   "Ann" carries nothing from Bob's phone to Ann's laptop, which holds only "Ann".
//! - Every row names who wrote it (`written_by`, a fingerprint like the rest; empty in rows from
//!   before 2026-11-29, which their issuer wrote), and the ceiling counts only the rows a key wrote
//!   itself, so no other device can fill its allowance, and the table grows by at most
//!   [`FRIEND_CERT_WITHDRAWALS_MAX`] rows a key, however many keys share a name.
//! The third review copied each withdrawal to every key sharing a name with the sender, which let
//! a stolen device fill the laptop's allowance for good and grew the table with the square of the
//! keys linked under one name; the fourth review found it, and this replaced it.
//!
//! NOT THE KEY: A KEYED FINGERPRINT OF IT (the coordinator's review, 2026-10-09). Public keys
//! are public, so a row holding one would tell whoever holds a copy of the database (a backup,
//! a breach, a subpoena) that this person took back friendships, and when. The row holds
//! BLAKE3 keyed with this relay's machine-local secret (the one `erased_accounts` uses,
//! `data/erased-accounts.key` beside the live database, never in the backups) over
//! `hum/withdrawn-pass/v1\n` + the lower-cased key. The different first line keeps the two uses
//! apart: the same key gives unrelated values in the two tables, and nobody can match one
//! against the other. One secret means one file to carry when a server moves, not two.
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

/// Domain separation for a name's fingerprint: never the same value as a key's.
const WITHDRAWAL_NAME_CONTEXT: &[u8] = b"hum/withdrawn-pass-name/v1\n";

/// The one-way fingerprint a withdrawal is kept under for everyone holding `name` (see the module
/// note): 64 hex characters, the name trimmed and lower-cased as names are compared.
pub fn withdrawal_name_fingerprint(secret: &[u8; 32], name: &str) -> String {
    let mut h = blake3::Hasher::new_keyed(secret);
    h.update(WITHDRAWAL_NAME_CONTEXT);
    h.update(name.trim().to_ascii_lowercase().as_bytes());
    h.finalize().to_hex().to_string()
}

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

/// The fingerprints a withdrawal by, or a pass of, `key` is kept under: its own key's, then each
/// name it holds now (read through `idx_registered_names_key`).
fn scopes_of_on(conn: &rusqlite::Connection, secret: &[u8; 32], key: &str) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT DISTINCT lower(name) FROM registered_names WHERE public_key = ?1")?;
    let names = stmt.query_map(params![key], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()?;
    let mut scopes = vec![withdrawal_fingerprint(secret, key)];
    scopes.extend(names.iter().map(|n| withdrawal_name_fingerprint(secret, n)));
    Ok(scopes)
}

/// How many rows `writer_fp` wrote (a row from before `written_by`, empty, was written by its
/// issuer), on `idx_friend_cert_revocations_writer`.
fn written_by_on(conn: &rusqlite::Connection, writer_fp: &str) -> Result<i64, rusqlite::Error> {
    conn.query_row(
        "SELECT COUNT(*) FROM friend_cert_revocations WHERE (CASE WHEN written_by = '' THEN issuer_fingerprint ELSE written_by END) = ?1",
        params![writer_fp],
        |r| r.get(0),
    )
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
        let secret = self.erase_secret;
        self.with_conn(|conn| {
            // Under its own key and each name it holds now (the module note), each row once.
            let scopes = scopes_of_on(conn, &secret, issuer_key)?;
            let mut missing = Vec::new();
            for scope in &scopes {
                let there: bool = conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2)",
                    params![scope, serial],
                    |r| r.get(0),
                )?;
                if !there {
                    missing.push(scope.clone());
                }
            }
            if missing.is_empty() {
                return Ok(FriendCertWithdrawal::AlreadyWithdrawn);
            }
            // The ceiling counts only what this key wrote itself.
            if written_by_on(conn, &fp)? as usize + missing.len() > FRIEND_CERT_WITHDRAWALS_MAX {
                return Ok(FriendCertWithdrawal::TooMany);
            }
            let already = missing.len() < scopes.len();
            for scope in missing {
                conn.execute(
                    "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day, written_by) VALUES (?1, ?2, ?3, ?4)",
                    params![scope, serial, day, fp],
                )?;
            }
            Ok(if already { FriendCertWithdrawal::AlreadyWithdrawn } else { FriendCertWithdrawal::Recorded })
        })
    }

    /// Has the pass named `serial` that `issuer_key` gave been taken back, by that key or by any
    /// device under a name it holds now (see the module note)? Answers YES when it cannot know: a
    /// run that cannot keep its fingerprint secret (see the module note), or a database that
    /// cannot be read. The sender then falls back to the stranger's lane (their message still
    /// goes, within the daily budget), which is the safe side of not knowing whether consent
    /// stands.
    pub fn friend_cert_withdrawn(&self, issuer_key: &str, serial: &str) -> bool {
        if !self.erase_secret_kept {
            return true;
        }
        let secret = self.erase_secret;
        self.with_read_conn(|conn| {
            for scope in scopes_of_on(conn, &secret, issuer_key)? {
                let withdrawn = conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2)",
                    params![scope, serial],
                    |r| r.get::<_, bool>(0),
                )?;
                if withdrawn {
                    return Ok(true);
                }
            }
            Ok(false)
        })
        .unwrap_or_else(|e| {
            tracing::error!("friend passes: could not read the withdrawals: {e}");
            true
        })
    }

    /// How many withdrawal rows `issuer_key` wrote (what its ceiling counts).
    pub fn friend_cert_withdrawals_of(&self, issuer_key: &str) -> usize {
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_read_conn(|conn| written_by_on(conn, &fp)).unwrap_or(0) as usize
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

        // What is stored: the fingerprint, the serial, the day and who wrote it (a fingerprint too,
        // 2026-11-29). Nothing that holds the key.
        let (cols, stored, writers): (Vec<String>, Vec<String>, Vec<String>) = db
            .with_read_conn(|c| {
                let mut st = c.prepare("PRAGMA table_info(friend_cert_revocations)")?;
                let cols: Vec<String> = st.query_map([], |r| r.get::<_, String>(1))?.filter_map(|r| r.ok()).collect();
                let mut st = c.prepare("SELECT issuer_fingerprint, written_by FROM friend_cert_revocations")?;
                let rows: Vec<(String, String)> = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.filter_map(|r| r.ok()).collect();
                Ok((cols, rows.iter().map(|r| r.0.clone()).collect(), rows.into_iter().map(|r| r.1).collect()))
            })
            .unwrap();
        assert_eq!(cols, ["issuer_fingerprint", "serial", "revoked_day", "written_by"]);
        assert_eq!(writers, vec![db.friend_pass_withdrawal_fingerprint(ada)], "who wrote it, as a fingerprint");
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
    /// The fourth critic's review (2026-11-29) of the third review's fan-out, which copied each
    /// withdrawal to every key sharing a name with the sender. Each of the three tests below was seen
    /// red against that fan-out (2fbbe345f's `withdraw_friend_cert` and `friend_cert_withdrawn` put
    /// back), each failing on its own named check.
    fn serial(key: usize, i: usize) -> String {
        format!("{:016x}{:016x}", key, i)
    }

    /// THE TABLE GROWS BY WHAT EACH KEY WRITES, never with the square of the keys linked under one
    /// name: five keys linked to "Ann" in turn, each withdrawing 50 passes once linked, leave 500 rows
    /// (each withdrawal under its own key and under "Ann"), where the fan-out left 750 and growing;
    /// each key's count is what it wrote; and any device's withdrawal holds for the others.
    /// Red against the fan-out: "five keys under one name leave 500 rows" (left 750).
    #[test]
    fn withdrawals_grow_by_what_each_key_writes() {
        let db = Storage::open_temp("withdrawals_bounded");
        for k in 0..5 {
            db.register_name("Ann", &format!("ann_key_{k}")).unwrap();
            for i in 0..50 {
                assert_eq!(db.withdraw_friend_cert(&format!("ann_key_{k}"), &serial(k, i), 20_000).unwrap(), FriendCertWithdrawal::Recorded);
            }
        }
        let rows = db.with_conn(|c| c.query_row("SELECT COUNT(*) FROM friend_cert_revocations", [], |r| r.get::<_, i64>(0))).unwrap();
        assert_eq!(rows, 500, "five keys under one name leave 500 rows");
        for k in 0..5 {
            assert_eq!(db.friend_cert_withdrawals_of(&format!("ann_key_{k}")), 100, "each key's count is what it wrote");
            assert!(db.friend_cert_withdrawn("ann_key_0", &serial(k, 0)), "a withdrawal by any device under Ann holds for Ann's first key");
        }
    }

    /// A STOLEN DEVICE CANNOT FILL ANOTHER KEY'S ALLOWANCE: a phone linked under "Cleo" withdraws until
    /// its own allowance is full, through the real door, and is revoked; the laptop still withdraws.
    /// Its rows stay bounded by its own allowance. The fan-out had copied each under the laptop's key,
    /// leaving the laptop at TooMany for good. Red against the fan-out: "the laptop still withdraws
    /// once the phone that filled its allowance is revoked" (left TooMany).
    #[test]
    fn a_stolen_device_cannot_fill_another_keys_allowance() {
        let db = Storage::open_temp("withdrawals_lockout");
        let (laptop, phone) = ("laptop_key", "phone_key");
        db.register_name("Cleo", laptop).unwrap();
        db.register_name("Cleo", phone).unwrap();
        let mut i = 0usize;
        while db.withdraw_friend_cert(phone, &serial(99, i), 20_000).unwrap() == FriendCertWithdrawal::Recorded {
            i += 1;
        }
        assert!(db.friend_cert_withdrawals_of(phone) <= FRIEND_CERT_WITHDRAWALS_MAX, "the phone's rows are bounded by its allowance");
        assert_eq!(db.revoke_device(laptop, "Cleo", phone).unwrap(), crate::relay::storage::Revoked::Keys(vec![phone.to_string()]));
        assert_eq!(db.withdraw_friend_cert(laptop, &serial(98, 0), 20_000).unwrap(), FriendCertWithdrawal::Recorded, "the laptop still withdraws once the phone that filled its allowance is revoked");
    }

    /// A WITHDRAWAL DOES NOT TRAVEL TWO HOPS, AND OUTLIVES THE DEVICE THAT MADE IT: a key holding
    /// "Bob" and "Dana" carries nothing Bob's phone withdrew to Dana's laptop, which holds only
    /// "Dana" (it does reach the key holding "Bob"); and Eve's phone's withdrawal holds for her laptop
    /// after the phone is revoked. Red against the fan-out: "Bob's phone's withdrawal reached Dana's
    /// laptop".
    #[test]
    fn a_withdrawal_does_not_travel_two_hops() {
        let db = Storage::open_temp("withdrawals_two_hops");
        db.register_name("Bob", "both_key").unwrap();
        db.register_name("Dana", "both_key").unwrap();
        db.register_name("Bob", "bobs_phone").unwrap();
        db.register_name("Dana", "danas_laptop").unwrap();
        assert_eq!(db.withdraw_friend_cert("bobs_phone", &serial(77, 0), 20_000).unwrap(), FriendCertWithdrawal::Recorded);
        assert!(!db.friend_cert_withdrawn("danas_laptop", &serial(77, 0)), "Bob's phone's withdrawal reached Dana's laptop");
        assert!(db.friend_cert_withdrawn("both_key", &serial(77, 0)), "it does reach the key holding Bob too");

        db.register_name("Eve", "eve_laptop").unwrap();
        db.register_name("Eve", "eve_phone").unwrap();
        assert_eq!(db.withdraw_friend_cert("eve_phone", &serial(55, 0), 20_000).unwrap(), FriendCertWithdrawal::Recorded);
        db.revoke_device("eve_laptop", "Eve", "eve_phone").unwrap();
        assert!(db.friend_cert_withdrawn("eve_laptop", &serial(55, 0)), "the phone's withdrawal holds after the phone is revoked");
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
