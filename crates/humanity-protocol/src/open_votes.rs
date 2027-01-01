//! An open question (2027-01-01, docs/design/votes-with-choices.md): a vote with answers of its own, without a last
//! day, where a person may vote again. What one is, what may stand in it, and who leads and what is decided. The server
//! counts with this (src/relay/storage/open_votes.rs); both apps read and write a question's signed form, held to the
//! same bytes by `scripts/tests/fixtures/open-question-v1.json` (the website's is web/shared/pq-object.js).
//!
//! It is a `proposal_v1` of the kind [`KIND`]. An answer is given with the ordinary `vote_v1`, its `choice` the id of
//! one of the answers.
//!
//! WHAT IS DECIDED when nothing ever closes: the answer that has led for [`Rule::lead_ms`], with at least
//! [`Rule::min_voters`] people having voted. It stays decided until another has done the same.

use ciborium::Value;
use serde::{Deserialize, Serialize};

use crate::encoding::{cbor_int, cbor_map, cbor_text, from_canonical_bytes};
use crate::server_books::{is_id, words};

/// The kind of proposal (data/governance/proposal_types.ron).
pub const KIND: &str = "open_question";

/// How many answers.
pub const CHOICES_MIN: usize = 2;
pub const CHOICES_MAX: usize = 12;

/// The longest texts, in characters.
pub const TITLE_MAX: usize = 200;
pub const BODY_MAX: usize = 2_000;
pub const LABEL_MAX: usize = 80;
pub const ABOUT_MAX: usize = 160;
pub const CREDIT_MAX: usize = 60;

/// The last day of what has none: the last moment a browser's date can hold, in milliseconds. A whole number every
/// reader keeps exactly (under 2^53).
pub const NO_END: i64 = 8_640_000_000_000_000;

/// How far ahead of the server's clock a vote may say it was signed.
pub const AHEAD_MS: i64 = 10 * 60_000;

/// One answer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    /// What a vote for it says.
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    /// A picture of `data/governance/pictures/`, without its ending. Never an address.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub picture: String,
}

/// The question, as it is signed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub title: String,
    pub body: String,
    pub choices: Vec<Choice>,
    /// Who wrote the words, when it is not the one who signs them.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub written_by: String,
    /// Which vote of data/governance/first_votes.json it is.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ready_made: String,
    /// The question this one waits for, and the answer of it that opens this one. Both or neither.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub opens_after: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub opens_on: String,
}

/// A vote that is ready to be opened (data/governance/first_votes.json). Its question's `opens_after` is the id of
/// another one here; signed, it becomes that question's object id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Ready {
    pub id: String,
    #[serde(flatten)]
    pub question: Question,
}

/// data/governance/first_votes.json.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ReadyVotes {
    pub votes: Vec<Ready>,
}

fn need(what: &str, text: &str, max: usize, lines: bool) -> Result<(), String> {
    if !text.is_empty() && words(text, max, lines) { Ok(()) } else { Err(format!("{what} is missing, longer than {max} characters, or holds marks that cannot be shown.")) }
}

impl Question {
    pub fn check(&self) -> Result<(), String> {
        need("The question", &self.title, TITLE_MAX, false)?;
        need("What it is about", &self.body, BODY_MAX, true)?;
        if !(CHOICES_MIN..=CHOICES_MAX).contains(&self.choices.len()) {
            return Err(format!("A question has {CHOICES_MIN} to {CHOICES_MAX} answers."));
        }
        for (i, c) in self.choices.iter().enumerate() {
            if !is_id(&c.id) || self.choices[..i].iter().any(|o| o.id == c.id || o.label == c.label) {
                return Err("Every answer needs an id and words of its own.".into());
            }
            need("An answer", &c.label, LABEL_MAX, false)?;
            if !c.about.is_empty() {
                need("What an answer says", &c.about, ABOUT_MAX, false)?;
            }
            if !c.picture.is_empty() && !is_id(&c.picture) {
                return Err("An answer's picture is not one of the app's.".into());
            }
        }
        if !self.written_by.is_empty() {
            need("Who wrote it", &self.written_by, CREDIT_MAX, false)?;
        }
        if !self.ready_made.is_empty() && !is_id(&self.ready_made) {
            return Err("The ready-made vote's name is not one.".into());
        }
        if self.opens_after.is_empty() != self.opens_on.is_empty() {
            return Err("A question that waits says for which question and for which answer.".into());
        }
        if !self.opens_on.is_empty() && !(is_id(&self.opens_on) && self.opens_after.len() == 64 && self.opens_after.bytes().all(|b| b.is_ascii_hexdigit())) {
            return Err("What the question waits for cannot be read.".into());
        }
        Ok(())
    }

    /// What is signed. It has no `closes_at`: it never closes.
    pub fn payload(&self, opens_at: u64) -> Value {
        let choices = self.choices.iter().map(|c| {
            let mut m = vec![("id", cbor_text(&c.id)), ("label", cbor_text(&c.label))];
            m.extend([("about", &c.about), ("picture", &c.picture)].into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k, cbor_text(v))));
            cbor_map(m)
        });
        let mut m = vec![
            ("proposal_type", cbor_text(KIND)),
            ("scope", cbor_text("local")),
            ("title", cbor_text(&self.title)),
            ("body", cbor_text(&self.body)),
            ("opens_at", cbor_int(opens_at)),
            ("choices", Value::Array(choices.collect())),
        ];
        let more = [("written_by", &self.written_by), ("ready_made", &self.ready_made), ("opens_after", &self.opens_after), ("opens_on", &self.opens_on)];
        m.extend(more.into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k, cbor_text(v))));
        cbor_map(m)
    }

    /// The question in a proposal's payload; None when it is another kind, or may not stand.
    pub fn read(payload: &[u8]) -> Option<Self> {
        let value = from_canonical_bytes(payload).ok()?;
        let Value::Map(rows) = &value else { return None };
        if !rows.iter().any(|(k, v)| k.as_text() == Some("proposal_type") && v.as_text() == Some(KIND)) {
            return None;
        }
        let q: Self = value.deserialized().ok()?;
        q.check().ok().map(|()| q)
    }
}

/// The ready votes that open with `id`: itself, then those that wait for it, then those that wait for them.
pub fn with_those_that_wait<'a>(votes: &'a [Ready], id: &str) -> Vec<&'a Ready> {
    let mut out: Vec<&Ready> = votes.iter().filter(|v| v.id == id).take(1).collect();
    let mut at = 0;
    while at < out.len() {
        let before = out[at];
        for v in votes.iter().filter(|v| v.question.opens_after == before.id) {
            if !out.iter().any(|o| o.id == v.id) {
                out.push(v);
            }
        }
        at += 1;
    }
    out
}

/// What it takes for an answer to be decided (data/governance/proposal_types.ron, `open_question`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub lead_ms: i64,
    pub min_voters: u64,
}

/// Who leads and what is decided, as the server writes it down.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    pub leader: Option<String>,
    pub led_since: i64,
    pub decided: Option<String>,
    pub decided_at: i64,
}

impl Standing {
    /// Bring it up to `now`, with the people for each answer in the question's order. Called before a vote changes
    /// the count (the leader has led until this moment), after it (somebody else may lead), and every hour.
    pub fn settle(&mut self, people: &[(String, u64)], rule: Rule, now: i64) {
        let voters: u64 = people.iter().map(|(_, n)| n).sum();
        if self.leader.is_some() && self.leader != self.decided && now - self.led_since >= rule.lead_ms && voters >= rule.min_voters {
            self.decided = self.leader.clone();
            self.decided_at = now;
        }
        // More votes than the one that leads, not as many: drawing level changes nothing.
        let held = people.iter().find(|(id, _)| Some(id) == self.leader.as_ref()).map_or(0, |(_, n)| *n);
        let mut top: Option<&(String, u64)> = None;
        for p in people.iter().filter(|(_, n)| *n > held) {
            if top.is_none_or(|t| p.1 > t.1) {
                top = Some(p);
            }
        }
        if let Some((id, _)) = top {
            self.leader = Some(id.clone());
            self.led_since = now;
        } else if held == 0 {
            self.leader = None;
            self.led_since = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 86_400_000;
    const RULE: Rule = Rule { lead_ms: 30 * DAY, min_voters: 10 };

    fn question() -> Question {
        let choice = |id: &str| Choice { id: id.into(), label: format!("The {id}"), ..Default::default() };
        Question { title: "Which?".into(), body: "Because.".into(), choices: vec![choice("one"), choice("two")], ..Default::default() }
    }

    fn people(one: u64, two: u64) -> Vec<(String, u64)> {
        vec![("one".into(), one), ("two".into(), two)]
    }

    /// The website signs the same bytes: the fixture holds questions and their payloads, made by web/shared/pq-object.js
    /// (scripts/tests/open-question-web.test.js keeps it to its own).
    #[test]
    fn a_question_is_the_same_bytes_as_on_the_website() {
        let text = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/open-question-v1.json"));
        let fixture: serde_json::Value = serde_json::from_str(text).unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert!(cases.len() >= 2);
        for c in cases {
            let q: Question = serde_json::from_value(c["question"].clone()).unwrap();
            q.check().unwrap();
            let bytes = crate::encoding::to_canonical_bytes(&q.payload(c["opens_at"].as_u64().unwrap())).unwrap();
            assert_eq!(hex::encode(&bytes), c["payload_hex"].as_str().unwrap(), "{}", q.title);
            assert_eq!(Question::read(&bytes), Some(q), "and it reads back");
        }
    }

    #[test]
    fn what_may_not_stand_in_a_question() {
        let bad = |change: &dyn Fn(&mut Question)| {
            let mut q = question();
            change(&mut q);
            q.check().unwrap_err()
        };
        question().check().unwrap();
        assert!(bad(&|q| q.choices.truncate(1)).contains("2 to 12"));
        assert!(bad(&|q| q.choices = (0..13).map(|i| Choice { id: format!("a{i}"), label: format!("A{i}"), ..Default::default() }).collect()).contains("2 to 12"));
        assert!(bad(&|q| q.choices[1].id = "one".into()).contains("of its own"));
        assert!(bad(&|q| q.choices[1].label = "The one".into()).contains("of its own"), "two answers that read alike");
        assert!(bad(&|q| q.choices[1].picture = "https://x.org/a.png".into()).contains("picture"));
        assert!(bad(&|q| q.opens_on = "one".into()).contains("waits"));
        assert!(bad(&|q| q.title = "Which\u{202e}?".into()).contains("marks"), "nothing that turns the text round");
        // Another kind of proposal is no question, whatever else it holds.
        let other = cbor_map(vec![("proposal_type", cbor_text("local_rule")), ("title", cbor_text("x")), ("body", cbor_text("y"))]);
        assert_eq!(Question::read(&crate::encoding::to_canonical_bytes(&other).unwrap()), None);
    }

    /// Thirty days to the millisecond, and ten people: neither is enough alone.
    #[test]
    fn an_answer_is_decided_after_thirty_days_in_front_with_ten_people() {
        let mut s = Standing::default();
        s.settle(&people(0, 0), RULE, 1);
        assert_eq!(s, Standing::default(), "nobody has voted");
        s.settle(&people(6, 4), RULE, DAY);
        assert_eq!((s.leader.as_deref(), s.led_since, s.decided.as_deref()), (Some("one"), DAY, None));
        s.settle(&people(6, 4), RULE, 31 * DAY - 1);
        assert_eq!(s.decided, None, "one millisecond short");
        s.settle(&people(6, 4), RULE, 31 * DAY);
        assert_eq!((s.decided.as_deref(), s.decided_at), (Some("one"), 31 * DAY));

        let mut few = Standing::default();
        few.settle(&people(5, 4), RULE, 0);
        few.settle(&people(5, 4), RULE, 90 * DAY);
        assert_eq!(few.decided, None, "nine people decide nothing");
        few.settle(&people(5, 5), RULE, 90 * DAY);
        few.settle(&people(5, 5), RULE, 90 * DAY + 1);
        assert_eq!(few.decided.as_deref(), Some("one"), "the tenth has voted, and it has led all along");
    }

    /// Drawing level does not start the days again; being overtaken does. What is decided stays so until another
    /// answer has led as long.
    #[test]
    fn the_lead_changes_hands_only_when_somebody_has_more() {
        let mut s = Standing { leader: Some("one".into()), led_since: 0, decided: Some("one".into()), decided_at: 30 * DAY };
        s.settle(&people(6, 6), RULE, 40 * DAY);
        assert_eq!((s.leader.as_deref(), s.led_since), (Some("one"), 0), "level is not ahead");
        s.settle(&people(6, 7), RULE, 41 * DAY);
        assert_eq!((s.leader.as_deref(), s.led_since, s.decided.as_deref()), (Some("two"), 41 * DAY, Some("one")), "ahead, and not decided yet");
        s.settle(&people(6, 7), RULE, 71 * DAY);
        assert_eq!((s.decided.as_deref(), s.decided_at), (Some("two"), 71 * DAY));
        s.settle(&people(0, 0), RULE, 72 * DAY);
        assert_eq!((s.leader, s.decided.as_deref()), (None, Some("two")), "everybody who voted has erased their account");
    }

    #[test]
    fn a_ready_vote_brings_those_that_wait_for_it() {
        let vote = |id: &str, after: &str| Ready { id: id.into(), question: Question { opens_after: after.into(), ..question() } };
        let list = [vote("a", ""), vote("c", "b"), vote("b", "a"), vote("d", "")];
        let ids = |id: &str| with_those_that_wait(&list, id).iter().map(|v| v.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids("a"), ["a", "b", "c"]);
        assert_eq!(ids("d"), ["d"]);
        let round = [vote("a", "b"), vote("b", "a")];
        assert_eq!(with_those_that_wait(&round, "a").len(), 2, "a ring ends");
    }
}
