//! Organisation-pass withdrawals: the organisation door's rows (rung 0, 2026-12-09;
//! docs/reference/research/2026-12-08-org-round8/design.md, section 3, D5).
//!
//! An organisation pass (pq_crypto `build_org_pass`) lets a member's change notes into the issuer's
//! mailbox whatever the issuer's message setting. Its serial is derived (the same on every device
//! of the key), so one withdrawal covers every renewal. Withdrawals live in the friendship passes'
//! table, `friend_cert_revocations`, under the same keyed fingerprint of the issuer's key (never the
//! key; storage/friend_passes.rs says why), but COUNTED APART: a row with `org_until` set is an
//! organisation row, `org_until IS NULL` a friendship row. Friendship withdrawals keep their own
//! ceiling and are never spent by organisations (the 2026-10-09 rule: "We must protect the users").
//!
//! THE TWO KINDS (`org`):
//! - `switch`: the person turned the door off (the whole organisation, one member, or a former
//!   member). Never replaced by a removal.
//! - `removal`: written by the issuer's app when a member lost membership in its state, carrying an
//!   opaque `tag` (pq_crypto `org_pass_tag`) naming the entry that keeps them out, so another device
//!   of the key deletes it only while holding that entry.
//!
//! THE RULES THIS FILE KEEPS (each has a test below):
//! - Every write sets `org_until` to the relay's today plus [`ORG_ROW_DAYS`] (187, past any `until`
//!   minted before), ON A REPEATED WITHDRAWAL TOO (a friendship withdrawal's resend changes nothing;
//!   this one must move the date, S2). The row is deleted after that day.
//! - A switch written over a removal row keeps that row's `tag`, and its `org_until` as
//!   `under_until`. A repeated switch withdrawal moves only `org_until` (the tag and `under_until`
//!   it keeps stay as they are: rewriting them would lose the removal row beneath, the delivery
//!   critic's v14 review, Item 1).
//! - `cert_restore` names the kind it deletes, so it can never remove a switch by mistake, and never
//!   touches a friendship row. Restoring a switch that keeps a tag turns the row back into that
//!   removal row (its tag, its own `org_until`) while that day is ahead; otherwise it deletes it.
//! - At most [`ORG_ROWS_MAX`] organisation rows per key at once. A new row of either kind pushes out
//!   the oldest removal row; only when all are switches is a new one refused.
//!
//! What the relay learns from these rows is section D8 of the design: that the person turned a door
//! off or counts someone removed, never which organisation or whom (a serial names nobody without
//! the issuer's seed, and a tag is keyed with the issuer's own key).

use rusqlite::{params, OptionalExtension};

use super::Storage;
use humanity_protocol::pq_crypto::ORG_ROW_DAYS;

/// The most organisation rows one key may have on record at once (the design's S1).
pub const ORG_ROWS_MAX: usize = 4_096;

/// The kind of an organisation row: the `org` column's word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrgKind {
    /// The person turned the door off.
    Switch,
    /// The person's app counts the grantee as having lost membership.
    Removal,
}

impl OrgKind {
    pub fn word(self) -> &'static str {
        match self {
            OrgKind::Switch => "switch",
            OrgKind::Removal => "removal",
        }
    }
    pub fn from_word(w: &str) -> Option<Self> {
        match w {
            "switch" => Some(OrgKind::Switch),
            "removal" => Some(OrgKind::Removal),
            _ => None,
        }
    }
}

/// One organisation row, as `cert_list` returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgRow {
    pub serial: String,
    pub kind: OrgKind,
    pub org_until: i64,
    pub tag: Option<String>,
    pub under_until: Option<i64>,
}

/// What [`Storage::withdraw_org_pass`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrgWithdrawal {
    /// A new row, standing until `org_until`.
    Recorded { org_until: i64 },
    /// A row of the same kind was there: its `org_until` moved (a removal's tag replaced by the new
    /// one; a switch's kept tag and `under_until` left as they were).
    Moved { org_until: i64 },
    /// A switch written over a removal row, which it keeps beneath (`tag`, `under_until`).
    SwitchOverRemoval { org_until: i64 },
    /// A removal asked for a serial that holds a switch: the switch stands, unchanged.
    SwitchStands,
    /// A friendship withdrawal already holds this serial for good: nothing to do.
    Friendship,
    /// Not recorded: [`ORG_ROWS_MAX`] rows, every one a switch.
    Full,
    /// Not recorded: this run cannot keep its fingerprint secret (storage/friend_passes.rs).
    CannotKeep,
}

/// What [`Storage::restore_org_pass`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrgRestore {
    /// The row is gone.
    Deleted,
    /// A switch that kept a removal row beneath it is that removal row again, until `org_until`.
    BackToRemoval { org_until: i64 },
    /// Nothing changed: no row, a row of the other kind, or a friendship row (never restored here).
    Nothing,
    /// Nothing changed: this run cannot keep its fingerprint secret.
    CannotKeep,
}

/// The row of `(fp, serial)`: (org word or None for a friendship row, org_until, tag, under_until).
type Existing = (Option<String>, Option<i64>, Option<String>, Option<i64>);

fn existing(conn: &rusqlite::Connection, fp: &str, serial: &str) -> rusqlite::Result<Option<Existing>> {
    conn.query_row(
        "SELECT org, org_until, tag, under_until FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2",
        params![fp, serial],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )
    .optional()
}

/// Delete `fp`'s organisation rows whose day has passed (each write and read does this first, so a
/// row past its `org_until` counts nowhere even before the daily sweep).
fn drop_lapsed(conn: &rusqlite::Connection, fp: &str, today: i64) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NOT NULL AND org_until < ?2",
        params![fp, today],
    )
}

impl Storage {
    /// `issuer_key` withdraws its organisation pass `serial` (kind `kind`, a removal row's `tag`) on
    /// the relay's day `today`. See the module note for every rule.
    pub fn withdraw_org_pass(&self, issuer_key: &str, serial: &str, kind: OrgKind, tag: Option<&str>, today: i64) -> Result<OrgWithdrawal, rusqlite::Error> {
        if !self.erase_secret_kept {
            return Ok(OrgWithdrawal::CannotKeep);
        }
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        let until = today + ORG_ROW_DAYS;
        self.with_conn(|conn| {
            drop_lapsed(conn, &fp, today)?;
            match existing(conn, &fp, serial)? {
                Some((None, _, _, _)) => Ok(OrgWithdrawal::Friendship),
                Some((Some(old), old_until, _, _)) => match (OrgKind::from_word(&old), kind) {
                    (Some(OrgKind::Switch), OrgKind::Switch) => {
                        // A repeated switch moves only org_until: the removal kept beneath stays.
                        conn.execute(
                            "UPDATE friend_cert_revocations SET org_until = ?3, revoked_day = ?4 WHERE issuer_fingerprint = ?1 AND serial = ?2",
                            params![fp, serial, until, today],
                        )?;
                        Ok(OrgWithdrawal::Moved { org_until: until })
                    }
                    (Some(OrgKind::Removal), OrgKind::Switch) => {
                        conn.execute(
                            "UPDATE friend_cert_revocations SET org = 'switch', under_until = ?3, org_until = ?4, revoked_day = ?5 WHERE issuer_fingerprint = ?1 AND serial = ?2",
                            params![fp, serial, old_until, until, today],
                        )?;
                        Ok(OrgWithdrawal::SwitchOverRemoval { org_until: until })
                    }
                    (Some(OrgKind::Switch), OrgKind::Removal) => Ok(OrgWithdrawal::SwitchStands),
                    // A repeated removal (another device of the key wrote one first): the date moves
                    // and the newer tag, naming what this device holds, replaces the older.
                    (_, OrgKind::Removal) => {
                        conn.execute(
                            "UPDATE friend_cert_revocations SET org = 'removal', org_until = ?3, tag = COALESCE(?4, tag), under_until = NULL, revoked_day = ?5 WHERE issuer_fingerprint = ?1 AND serial = ?2",
                            params![fp, serial, until, tag, today],
                        )?;
                        Ok(OrgWithdrawal::Moved { org_until: until })
                    }
                    // A word this relay never writes (a hand-edited database): written over as asked.
                    (None, OrgKind::Switch) => {
                        conn.execute(
                            "UPDATE friend_cert_revocations SET org = 'switch', org_until = ?3, tag = NULL, under_until = NULL, revoked_day = ?4 WHERE issuer_fingerprint = ?1 AND serial = ?2",
                            params![fp, serial, until, today],
                        )?;
                        Ok(OrgWithdrawal::Recorded { org_until: until })
                    }
                },
                None => {
                    let have: i64 = conn.query_row(
                        "SELECT COUNT(*) FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org_until IS NOT NULL",
                        params![fp],
                        |r| r.get(0),
                    )?;
                    if have as usize >= ORG_ROWS_MAX {
                        let oldest: Option<String> = conn
                            .query_row(
                                "SELECT serial FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND org = 'removal' ORDER BY org_until ASC, serial ASC LIMIT 1",
                                params![fp],
                                |r| r.get(0),
                            )
                            .optional()?;
                        let Some(oldest) = oldest else { return Ok(OrgWithdrawal::Full) };
                        conn.execute("DELETE FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2", params![fp, oldest])?;
                    }
                    let tag = if kind == OrgKind::Removal { tag } else { None };
                    conn.execute(
                        "INSERT INTO friend_cert_revocations (issuer_fingerprint, serial, revoked_day, org, org_until, tag) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![fp, serial, today, kind.word(), until, tag],
                    )?;
                    Ok(OrgWithdrawal::Recorded { org_until: until })
                }
            }
        })
    }

    /// `issuer_key` deletes its organisation row `serial` of kind `kind` (`cert_restore`), on day
    /// `today`. Never a friendship row, never a row of the other kind.
    pub fn restore_org_pass(&self, issuer_key: &str, serial: &str, kind: OrgKind, today: i64) -> Result<OrgRestore, rusqlite::Error> {
        if !self.erase_secret_kept {
            return Ok(OrgRestore::CannotKeep);
        }
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_conn(|conn| {
            drop_lapsed(conn, &fp, today)?;
            let Some((Some(word), _, tag, under)) = existing(conn, &fp, serial)? else { return Ok(OrgRestore::Nothing) };
            if OrgKind::from_word(&word) != Some(kind) {
                return Ok(OrgRestore::Nothing);
            }
            if let (OrgKind::Switch, Some(_), Some(under)) = (kind, tag.as_ref(), under) {
                if under >= today {
                    conn.execute(
                        "UPDATE friend_cert_revocations SET org = 'removal', org_until = ?3, under_until = NULL WHERE issuer_fingerprint = ?1 AND serial = ?2",
                        params![fp, serial, under],
                    )?;
                    return Ok(OrgRestore::BackToRemoval { org_until: under });
                }
            }
            conn.execute("DELETE FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2", params![fp, serial])?;
            Ok(OrgRestore::Deleted)
        })
    }

    /// `issuer_key`'s own organisation rows standing on day `today` (`cert_list`). Never a
    /// friendship row.
    pub fn org_rows_of(&self, issuer_key: &str, today: i64) -> Vec<OrgRow> {
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_read_conn(|conn| {
            let mut st = conn.prepare(
                "SELECT serial, org, org_until, tag, under_until FROM friend_cert_revocations
                 WHERE issuer_fingerprint = ?1 AND org IS NOT NULL AND org_until >= ?2 ORDER BY serial ASC",
            )?;
            let rows = st
                .query_map(params![fp, today], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, Option<String>>(3)?, r.get::<_, Option<i64>>(4)?))
                })?
                .filter_map(|r| r.ok())
                .filter_map(|(serial, org, org_until, tag, under_until)| Some(OrgRow { serial, kind: OrgKind::from_word(&org)?, org_until, tag, under_until }))
                .collect();
            Ok(rows)
        })
        .unwrap_or_default()
    }

    /// Is the organisation pass `serial` that `issuer_key` gave withdrawn on day `today`? Any
    /// friendship row, or an organisation row standing today. YES when it cannot know (the secret
    /// cannot be kept, or the database cannot be read): the safe side of not knowing whether
    /// consent stands.
    pub fn org_pass_withdrawn(&self, issuer_key: &str, serial: &str, today: i64) -> bool {
        if !self.erase_secret_kept {
            return true;
        }
        let fp = self.friend_pass_withdrawal_fingerprint(issuer_key);
        self.with_read_conn(|conn| {
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM friend_cert_revocations WHERE issuer_fingerprint = ?1 AND serial = ?2 AND (org_until IS NULL OR org_until >= ?3))",
                params![fp, serial, today],
                |r| r.get::<_, bool>(0),
            )
        })
        .unwrap_or_else(|e| {
            tracing::error!("organisation passes: could not read the withdrawals: {e}");
            true
        })
    }

    /// Delete every organisation row whose day has passed (the daily sweep, storage/expiry.rs).
    pub fn expire_org_rows(&self, today: i64) -> Result<usize, rusqlite::Error> {
        self.with_conn(|conn| conn.execute("DELETE FROM friend_cert_revocations WHERE org_until IS NOT NULL AND org_until < ?1", params![today]))
    }
}

#[cfg(test)]
#[path = "org_rows_tests.rs"]
mod tests;
