//! Hide and keep runs in progress (round 10, after its critic, 2026-11-28): the durable mark that a
//! run of a report's hide began and has not yet left true words or a decision behind.
//!
//! WHY A MARK. A start used to INFER that a stop cut a run short: first from a report being open
//! with posts held (the seventh review's L2), then from its words no longer naming what it holds
//! (round 10). Both are fooled by what changes the held set legitimately: the owner's Destroy now
//! or Restore, and the year's expiry. The critic's case: a run holds posts 1 and 2 and stops at 3,
//! saying so; the author deletes post 3; the owner destroys post 1's copy; the relay restarts (every
//! deploy does), and the start recorded hide_and_keep, "completed when the server started again",
//! under a moderator who decided nothing, for a copy that was gone. So a run writes its mark FIRST
//! (`hide_run_begin`, with its moderator and its one time, which every post it hides carries as its
//! held item's `held_at`), notes when its signed action is recorded, and drops the mark once its
//! words are written (`hide_run_end`) or its report is decided (`report_record_decision` drops every
//! mark of the report). A start acts only on a mark it finds (handlers/held.rs
//! `complete_unfinished_hides`), on exactly the posts that run hid, credited to that run's moderator.
//!
//! Kept only while a run runs: a handful of rows at most, never part of an account's data.

use rusqlite::params;

use super::Storage;

/// A run a start finds still marked ([`Storage::hide_runs`]).
#[derive(Debug, Clone, PartialEq)]
pub struct HideRun {
    pub id: i64,
    pub report_id: i64,
    /// The moderator whose run it is.
    pub held_by: String,
    /// The run's one time: every post it hid carries it as its held item's `held_at`.
    pub started_at: i64,
    /// Whether its signed action was recorded before the stop.
    pub recorded: bool,
}

impl Storage {
    /// Mark that `held_by` begins a run of report `report_id`'s hide at `started_at`. Its id.
    pub fn hide_run_begin(&self, report_id: i64, held_by: &str, started_at: i64) -> Result<i64, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute("INSERT INTO hide_runs (report_id, held_by, started_at) VALUES (?1, ?2, ?3)", params![report_id, held_by, started_at])?;
            Ok(conn.last_insert_rowid())
        })
    }

    /// Record run `run`'s signed action and note it on the run's mark, in ONE transaction: both or
    /// neither (the round-10 critic's last look: two separate writes, the second's error dropped,
    /// let a kill or a failed update between them make a start say a record was lost that
    /// held_actions held).
    pub fn record_held_action_of_run(&self, a: &crate::relay::storage::moderation::held::HeldAction, object_json: &str, now_ms: i64, run: i64) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO held_actions (object_id, action, target, signer_key, reason, until_ms, signed_at, received_at, object)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![a.object_id, a.action, a.target, a.signer, a.reason, a.until, a.signed_at, now_ms, object_json],
            )?;
            tx.execute("UPDATE hide_runs SET recorded = 1 WHERE id = ?1", params![run])?;
            tx.commit()
        })
    }

    /// Put `note` on open report `report_id` (after any words already there, as
    /// `report_note_open` does) and drop run `run`'s mark, in ONE transaction: the words that
    /// finish a run and the end of its mark land together, so no start ever finds a mark whose words
    /// are already written and writes them a second time (the round-10 critic's last look).
    pub fn report_note_open_ending_run(&self, report_id: i64, note: &str, run: i64) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "UPDATE reports_v2 SET decision_note = CASE WHEN decision_note = '' THEN ?2 ELSE decision_note || char(10) || ?2 END
                 WHERE id = ?1 AND state = 'open'",
                params![report_id, note],
            )?;
            tx.execute("DELETE FROM hide_runs WHERE id = ?1", params![run])?;
            tx.commit()
        })
    }

    /// Drop run `id`'s mark: its words are written, or it changed nothing.
    pub fn hide_run_end(&self, id: i64) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| conn.execute("DELETE FROM hide_runs WHERE id = ?1", params![id]).map(|_| ()))
    }

    /// Every run still marked, oldest first: what a start looks over.
    pub fn hide_runs(&self) -> Result<Vec<HideRun>, rusqlite::Error> {
        self.with_conn(|conn| {
            let mut st = conn.prepare("SELECT id, report_id, held_by, started_at, recorded FROM hide_runs ORDER BY id")?;
            let rows = st.query_map([], |r| Ok(HideRun { id: r.get(0)?, report_id: r.get(1)?, held_by: r.get(2)?, started_at: r.get(3)?, recorded: r.get::<_, i64>(4)? != 0 }))?;
            rows.collect()
        })
    }

    /// The posts run `run` hid that are out of view now, as (author, time, room): report
    /// `run.report_id`'s held items carrying the run's time, and its hides whose copy still waits for
    /// an owner change (`waiting`, storage/held.rs `held_waiting_runs_in`: report, author, time, room,
    /// held time), so a run that hid only waiting posts the start could not seal is not taken for one
    /// that hid nothing (the round-10 critic's last look).
    pub fn hide_run_posts(&self, run: &HideRun, waiting: &[(i64, String, u64, String, i64)]) -> Result<Vec<(String, u64, String)>, rusqlite::Error> {
        let mut out: Vec<(String, u64, String)> = self.with_conn(|conn| {
            let mut st = conn.prepare("SELECT author_key, stamp, channel FROM held_items WHERE report_id = ?1 AND held_at = ?2 ORDER BY id")?;
            let rows = st.query_map(params![run.report_id, run.started_at], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64, r.get::<_, String>(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()
        })?;
        out.extend(waiting.iter().filter(|w| w.0 == run.report_id && w.4 == run.started_at).map(|w| (w.1.clone(), w.2, w.3.clone())));
        Ok(out)
    }
}
