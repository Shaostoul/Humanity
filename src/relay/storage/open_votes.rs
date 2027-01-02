//! Open questions on the server (2027-01-01, docs/design/votes-with-choices.md): a proposal with answers of its own
//! and no last day. This keeps who leads and since when, what is decided, and which question waits for which; the
//! rules themselves are humanity_protocol::open_votes.
//!
//! The lead is written down as the votes arrive, by this server's clock: a date inside a vote is its voter's own
//! claim. Reading never writes; `settle_open_questions` runs every hour, so a decision shows at most an hour late.

use rusqlite::{params, Connection, OptionalExtension};

use humanity_protocol::did::did_for_pubkey;
use humanity_protocol::object::Object;
use humanity_protocol::open_votes::{Question, Rule, Standing, AHEAD_MS, NO_END};

use super::governance::read_text;
use super::Storage;

/// An open question as it is served (`GET /api/v2/proposals/{id}/tally`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct OpenTally {
    pub proposal_object_id: String,
    pub vote_count: u64,
    /// People for each answer, in the question's order.
    pub choices: Vec<ChoiceCount>,
    pub leader: Option<String>,
    pub led_since: i64,
    pub decided: Option<String>,
    pub decided_at: i64,
    /// What it waits for; empty when nothing.
    pub opens_after: String,
    pub opens_on: String,
    /// The name of who opened it; empty for somebody who is not in the server's list of people.
    pub opened_by: String,
    /// The answer that counts for the person who asks; empty when they have not voted, or did not say who they are.
    pub yours: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ChoiceCount {
    pub id: String,
    pub people: u64,
}

/// The server's rule, from data/governance/proposal_types.ron.
fn rule() -> Rule {
    crate::relay::api_v2_governance::ProposalTypeRegistry::load().map(|r| r.open_question).unwrap_or_default().rule()
}

fn hex_id(object: &Object) -> Result<String, rusqlite::Error> {
    object.object_id().map(|h| h.to_hex()).map_err(|e| {
        rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string())))
    })
}

/// The ids of a question's answers; None when `id` is no open question here.
fn answers(conn: &Connection, id: &str) -> Result<Option<Vec<String>>, rusqlite::Error> {
    let kept: Option<String> = conn.query_row("SELECT answers FROM open_questions WHERE proposal_object_id = ?1", params![id], |r| r.get(0)).optional()?;
    Ok(kept.map(|a| a.split(' ').map(str::to_string).collect()))
}

/// The people for each answer, in the question's order. A vote for anything else counts nowhere.
fn people(conn: &Connection, id: &str, answers: &[String]) -> Result<Vec<(String, u64)>, rusqlite::Error> {
    let mut stmt = conn.prepare_cached("SELECT choice, COUNT(*) FROM votes WHERE proposal_object_id = ?1 GROUP BY choice")?;
    let counted: std::collections::HashMap<String, i64> = stmt.query_map(params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?.collect::<Result<_, _>>()?;
    Ok(answers.iter().map(|a| (a.clone(), counted.get(a).copied().unwrap_or(0) as u64)).collect())
}

/// Bring one question's lead and decision up to `now`, and open what waited for that decision.
fn settle(conn: &Connection, id: &str, rule: Rule, now: i64) -> Result<(), rusqlite::Error> {
    let Some(answers) = answers(conn, id)? else { return Ok(()) };
    let was = standing(conn, id)?;
    let mut s = was.clone();
    s.settle(&people(conn, id, &answers)?, rule, now);
    if s != was {
        conn.execute(
            "UPDATE open_questions SET leader = ?2, led_since = ?3, decided = ?4, decided_at = ?5 WHERE proposal_object_id = ?1",
            params![id, s.leader, s.led_since, s.decided, s.decided_at],
        )?;
    }
    if let Some(decided) = &s.decided {
        conn.execute(
            "UPDATE proposals SET opens_at = ?3 WHERE opens_at = ?4 AND proposal_object_id IN
                (SELECT proposal_object_id FROM open_questions WHERE opens_after = ?1 AND opens_on = ?2)",
            params![id, decided, now, NO_END],
        )?;
    }
    Ok(())
}

fn standing(conn: &Connection, id: &str) -> Result<Standing, rusqlite::Error> {
    conn.query_row("SELECT leader, led_since, decided, decided_at FROM open_questions WHERE proposal_object_id = ?1", params![id], |r| {
        Ok(Standing { leader: r.get(0)?, led_since: r.get(1)?, decided: r.get(2)?, decided_at: r.get(3)? })
    })
}

impl Storage {
    /// Keep an open question, once its object is stored. False when it may not stand, or waits for a question that is
    /// not its author's: then it is only a signed statement, and no vote.
    pub(super) fn index_open_question(&self, object: &Object, now: i64) -> Result<bool, rusqlite::Error> {
        let Some(q) = Question::read(&object.payload).filter(|_| self.may_open_questions(&hex::encode(&object.author_public_key))) else { return Ok(false) };
        let (id, author, rule) = (hex_id(object)?, did_for_pubkey(&object.author_public_key), rule());
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let waits = !q.opens_after.is_empty();
            if waits {
                let owner: Option<String> =
                    tx.query_row("SELECT proposer_did FROM proposals WHERE proposal_object_id = ?1", params![q.opens_after], |r| r.get(0)).optional()?;
                let there = answers(&tx, &q.opens_after)?.is_some_and(|a| a.contains(&q.opens_on));
                if owner.as_deref() != Some(author.as_str()) || !there {
                    return Ok(false);
                }
            }
            let rows = tx.execute(
                "INSERT OR IGNORE INTO proposals (proposal_object_id, proposer_did, proposal_type, scope, space_id, opens_at, closes_at, created_at)
                 VALUES (?1, ?2, ?3, 'local', ?4, ?5, ?6, ?7)",
                params![id, author, humanity_protocol::open_votes::KIND, object.space_id, if waits { NO_END } else { now }, NO_END, now],
            )?;
            let ids: Vec<&str> = q.choices.iter().map(|c| c.id.as_str()).collect();
            tx.execute(
                "INSERT OR IGNORE INTO open_questions (proposal_object_id, answers, opens_after, opens_on) VALUES (?1, ?2, ?3, ?4)",
                params![id, ids.join(" "), q.opens_after, q.opens_on],
            )?;
            settle(&tx, &id, rule, now)?;
            if waits {
                // What it waits for may have been decided already.
                settle(&tx, &q.opens_after, rule, now)?;
            }
            tx.commit()?;
            Ok(rows > 0)
        })
    }

    /// Count a vote on an open question: the newest of each person, every person once, all the same. None when the
    /// proposal is no open question here.
    pub(super) fn index_open_vote(&self, object: &Object, proposal_id: &str, choice: &str, now: i64) -> Result<Option<bool>, rusqlite::Error> {
        let (vote_id, voter, rule) = (hex_id(object)?, did_for_pubkey(&object.author_public_key), rule());
        let member = self.is_member(&hex::encode(&object.author_public_key));
        let signed = object.created_at.map_or(0, |t| t as i64);
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let Some(answers) = answers(&tx, proposal_id)? else { return Ok(None) };
            let opens: i64 = tx.query_row("SELECT opens_at FROM proposals WHERE proposal_object_id = ?1", params![proposal_id], |r| r.get(0))?;
            if !member || opens > now || signed > now + AHEAD_MS || !answers.iter().any(|a| a == choice) {
                return Ok(Some(false));
            }
            // The one that counts now, by when its voter signed it: an old vote sent again is not newer.
            let held: Option<i64> = tx
                .query_row(
                    "SELECT COALESCE(o.created_at, 0) FROM votes v LEFT JOIN signed_objects o ON o.object_id = v.vote_object_id
                      WHERE v.proposal_object_id = ?1 AND v.voter_did = ?2",
                    params![proposal_id, voter],
                    |r| r.get(0),
                )
                .optional()?;
            if held.is_some_and(|h| h >= signed) {
                return Ok(Some(false));
            }
            settle(&tx, proposal_id, rule, now)?;
            tx.execute(
                "INSERT INTO votes (vote_object_id, proposal_object_id, voter_did, choice, weight_at_vote, cast_at) VALUES (?1, ?2, ?3, ?4, 1.0, ?5)
                 ON CONFLICT(proposal_object_id, voter_did) DO UPDATE SET
                    vote_object_id = excluded.vote_object_id, choice = excluded.choice, weight_at_vote = 1.0, cast_at = excluded.cast_at",
                params![vote_id, proposal_id, voter, choice, now],
            )?;
            settle(&tx, proposal_id, rule, now)?;
            tx.commit()?;
            Ok(Some(true))
        })
    }

    /// Every open question brought up to `now`: a lead that has lasted long enough is a decision, and what waited for
    /// it opens; a lead that an erased account leaves behind is worked out anew. Run every hour (governance_revotes.rs).
    pub fn settle_open_questions(&self, now: i64) -> Result<(), rusqlite::Error> {
        let rule = rule();
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let ids: Vec<String> = tx.prepare("SELECT proposal_object_id FROM open_questions")?.query_map([], |r| r.get::<_, String>(0))?.collect::<Result<_, _>>()?;
            for id in ids {
                settle(&tx, &id, rule, now)?;
            }
            tx.commit()
        })
    }

    /// How an open question stands, for the person with the public key `key` (empty for nobody); None when `id` is none.
    pub fn open_tally(&self, id: &str, key: &str) -> Result<Option<OpenTally>, rusqlite::Error> {
        let Some(mut tally) = self.open_tally_row(id, key)? else { return Ok(None) };
        // As the list of people shows it: nobody who is not in it is named here.
        tally.opened_by = self.get_member(&tally.opened_by)?.and_then(|m| m.name).unwrap_or_default();
        Ok(Some(tally))
    }

    fn open_tally_row(&self, id: &str, key: &str) -> Result<Option<OpenTally>, rusqlite::Error> {
        let voter = hex::decode(key).map(|k| did_for_pubkey(&k)).unwrap_or_default();
        self.with_conn(|conn| {
            let Some(answers) = answers(conn, id)? else { return Ok(None) };
            let (s, people) = (standing(conn, id)?, people(conn, id, &answers)?);
            let (opens_after, opens_on) =
                conn.query_row("SELECT opens_after, opens_on FROM open_questions WHERE proposal_object_id = ?1", params![id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            let yours: Option<String> =
                conn.query_row("SELECT choice FROM votes WHERE proposal_object_id = ?1 AND voter_did = ?2", params![id, voter], |r| r.get(0)).optional()?;
            let author: Option<String> =
                conn.query_row("SELECT lower(hex(author_pubkey)) FROM signed_objects WHERE object_id = ?1", params![id], |r| r.get(0)).optional()?;
            Ok(Some(OpenTally {
                proposal_object_id: id.to_string(),
                vote_count: people.iter().map(|(_, n)| n).sum(),
                choices: people.into_iter().map(|(id, people)| ChoiceCount { id, people }).collect(),
                leader: s.leader,
                led_since: s.led_since,
                decided: s.decided,
                decided_at: s.decided_at,
                opens_after,
                opens_on,
                opened_by: author.unwrap_or_default(),
                yours: yours.unwrap_or_default(),
            }))
        })
    }

    /// Who may open a question without a last day: the server's owner and its admins. It never leaves the page by
    /// itself, so until one can be taken down it is not for everybody.
    pub fn may_open_questions(&self, key: &str) -> bool {
        self.get_role(key).is_ok_and(|r| crate::relay::handlers::msg_handlers::is_admin_role(&r))
    }

    /// Why this server would not count `object`, a vote or an open question, in words for the person who sent it; None
    /// when it would, and for anything else, or a vote on something this server does not have.
    pub fn vote_refusal(&self, object: &Object, now: i64) -> Option<&'static str> {
        if object.object_type == "proposal_v1" && read_text(object, "proposal_type").as_deref() == Some(humanity_protocol::open_votes::KIND) {
            if !self.may_open_questions(&hex::encode(&object.author_public_key)) {
                return Some("Only those who run this server can open a question without a last day.");
            }
            return Question::read(&object.payload).is_none().then_some("This question cannot be opened: it needs 2 to 12 answers, each with words of its own.");
        }
        if object.object_type != "vote_v1" {
            return None;
        }
        let id = object.references.first()?;
        let p = self.get_proposal(id).ok()??;
        if now < p.opens_at {
            return Some("This vote has not opened yet.");
        }
        if now >= p.closes_at {
            return Some("This vote has closed, so your vote could not be counted.");
        }
        let answers = self.with_conn(|conn| answers(conn, id)).ok()??;
        let choice = read_text(object, "choice").unwrap_or_default();
        if !answers.contains(&choice) {
            return Some("That is not one of the answers.");
        }
        if !self.is_member(&hex::encode(&object.author_public_key)) {
            return Some("Join this server first: open its chat once, then vote.");
        }
        if object.created_at.map_or(0, |t| t as i64) > now + AHEAD_MS {
            return Some("Your device's clock is ahead. Set it right, then vote again.");
        }
        None
    }
}

#[cfg(test)]
#[path = "open_votes_tests.rs"]
mod tests;
