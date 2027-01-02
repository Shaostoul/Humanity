//! HTTP API v2: governance proposals + votes (Phase 5 PR 1).
//!
//! To **propose**: POST a `proposal_v1` signed_object via `POST /api/v2/objects`.
//! To **vote**:    POST a `vote_v1` signed_object referencing the proposal.
//!
//! Routes here:
//! - `GET /api/v2/proposals` — list with optional scope/type/space filters
//! - `GET /api/v2/proposals/{id}` — fetch a proposal
//! - `GET /api/v2/proposals/{id}/tally` — current weighted tally
//! - `GET /api/v2/proposal-types` — the proposal kinds this server takes (GitHub issue 15)

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::relay::relay::RelayState;

#[derive(Debug, Deserialize)]
pub struct ListProposalsQuery {
    pub scope: Option<String>,
    pub proposal_type: Option<String>,
    pub space_id: Option<String>,
    /// If true, only proposals currently open at the given timestamp (or now).
    pub only_open: Option<bool>,
    pub limit: Option<usize>,
}

/// `GET /api/v2/proposals`
pub async fn list_proposals(
    State(state): State<Arc<RelayState>>,
    Query(q): Query<ListProposalsQuery>,
) -> impl IntoResponse {
    let only_open_at = if q.only_open.unwrap_or(false) {
        Some(crate::relay::storage::now_millis() as i64)
    } else {
        None
    };

    match state.db.list_proposals(
        q.scope.as_deref(),
        q.proposal_type.as_deref(),
        q.space_id.as_deref(),
        only_open_at,
        q.limit,
    ) {
        Ok(rows) => (
            StatusCode::OK,
            Json(serde_json::to_value(rows).unwrap_or_default()),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage: {e}")})),
        )
            .into_response(),
    }
}

/// `GET /api/v2/proposals/{id}`
pub async fn get_proposal(
    State(state): State<Arc<RelayState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.db.get_proposal(&id) {
        Ok(Some(p)) => (
            StatusCode::OK,
            Json(serde_json::to_value(p).unwrap_or_default()),
        )
            .into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "not found"})),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage: {e}")})),
        )
            .into_response(),
    }
}

/// `GET /api/v2/proposals/{id}/chain`
///
/// The supersession chain this proposal belongs to, oldest first, plus which
/// link currently stands. Scheduled re-votes never mutate a decision; they open
/// a successor, so "what is the answer right now" and "how did we get here" are
/// two different questions and this endpoint answers both at once.
///
/// A proposal that has never been revisited returns a one-element chain, which
/// is the honest answer rather than an error.
///
/// Each link also carries `question_digest`, plus `auto_opened` and
/// `auto_opened_note` when the server opened that link itself. A chain whose
/// links all share one `question_digest` is a chain where the same question was
/// asked every time, which is exactly what an automatically-opened re-vote must
/// not be able to change.
///
/// **That digest is a convenience, not the authority.** A client that does not
/// want to take this server's word for it fetches each link from
/// `GET /api/v2/objects/{id}`, verifies the Dilithium signature itself, strips
/// the scheduling and machine fields listed in
/// `governance_revotes::SCHEDULE_AND_MACHINE_FIELDS`, re-encodes the rest as
/// canonical CBOR and compares the bytes. That is the same computation this
/// endpoint runs, over objects the server cannot forge.
pub async fn proposal_chain(
    State(state): State<Arc<RelayState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.db.decision_chain(&id) {
        Ok(chain) if chain.is_empty() => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "not found"})),
        )
            .into_response(),
        Ok(chain) => {
            // NOT chain.last(). The newest link is the newest PROPOSAL, which
            // may be open, or closed and defeated. The standing answer is the
            // newest link that actually carried, which is what
            // standing_decision computes. v0.1303.0 conflated the two, so
            // merely opening a review appeared to change the answer.
            let standing = chain
                .first()
                .and_then(|p| state.db.standing_decision(&p.proposal_object_id).ok().flatten());

            // Enrich each link with what the question IS and who opened it.
            // Read straight off the stored signed object, so it reflects the
            // bytes the author signed rather than anything re-derived.
            use crate::relay::governance_revotes as revotes;
            let mut links: Vec<serde_json::Value> = Vec::with_capacity(chain.len());
            let mut digests: Vec<Option<String>> = Vec::with_capacity(chain.len());
            for p in &chain {
                let mut link = serde_json::to_value(p).unwrap_or_default();
                let mut digest = None;
                // A stored link not in its one form (BUG-517) shows no digest, and the log names it.
                if let Ok(Some(obj)) = state.db.get_signed_object(&p.proposal_object_id)
                    .map(|o| o.filter(|o| crate::relay::storage::stored_payload(&o.object_id, &o.payload).is_some()))
                {
                    digest = revotes::question_digest(&obj.payload);
                    link["question_digest"] = serde_json::json!(digest);
                    if revotes::is_auto_opened(&obj.payload) {
                        link["auto_opened"] = serde_json::json!(true);
                        link["auto_opened_note"] =
                            serde_json::json!(revotes::auto_opened_note(&obj.payload));
                    }
                }
                digests.push(digest);
                links.push(link);
            }
            // True only when every link asks the identical question. A client
            // can show "the same question, asked N times" on the strength of
            // it, or recompute it from the signed objects to be sure. An
            // unreadable link (digest None) makes this false rather than
            // vacuously true.
            let same_question = digests
                .first()
                .map(|first| first.is_some() && digests.iter().all(|d| d == first))
                .unwrap_or(false);
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "standing": standing,
                    "revisions": links.len(),
                    "same_question": same_question,
                    "chain": links,
                })),
            )
                .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("storage: {e}")})),
        )
            .into_response(),
    }
}

// ── Proposal-type rules (v0.759, ladder rung 10): vote rules are DATA ──
// data/governance/proposal_types.ron authored quorum/pass rules per proposal
// kind in Phase 5 PR 1, then nothing ever loaded it. The tally endpoint now
// reads it per request (the file header always promised hot-reload) and
// returns the verdicts both clients render.

/// One proposal-type row from data/governance/proposal_types.ron, served whole by
/// [`list_proposal_types`].
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProposalTypeDef {
    pub id: String,
    pub scope: String,
    #[serde(default)]
    pub description: String,
    /// Min fraction of the electorate that must cast a vote.
    pub quorum_fraction: f64,
    /// Min yes/(yes+no) ratio of decisive votes to pass.
    pub pass_threshold: f64,
    pub default_duration_ms: i64,
}

/// The whole rules file. Loaded per tally request: disk first (hot-editable
/// on the server), embedded copy as the fallback.
#[derive(Debug, Clone, Deserialize)]
pub struct ProposalTypeRegistry {
    pub version: u32,
    pub types: Vec<ProposalTypeDef>,
    /// When an open question's leading answer is decided (docs/design/votes-with-choices.md).
    #[serde(default)]
    pub open_question: OpenQuestionRule,
}

/// Who asks, for what the answer says about them: their public key, in hex. Empty for nobody.
#[derive(Debug, Default, Deserialize)]
pub struct Asker {
    #[serde(default)]
    pub key: String,
}

/// The two numbers of an open question's rule.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct OpenQuestionRule {
    /// For how many days an answer must have led.
    pub lead_days: u32,
    /// How many people must have voted.
    pub min_voters: u32,
}

impl Default for OpenQuestionRule {
    fn default() -> Self {
        Self { lead_days: 30, min_voters: 10 }
    }
}

impl OpenQuestionRule {
    pub fn rule(&self) -> humanity_protocol::open_votes::Rule {
        humanity_protocol::open_votes::Rule { lead_ms: i64::from(self.lead_days) * 86_400_000, min_voters: u64::from(self.min_voters) }
    }
}

impl ProposalTypeRegistry {
    pub fn from_ron(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    pub fn load() -> Option<Self> {
        let text = match std::fs::read_to_string("data/governance/proposal_types.ron") {
            Ok(t) => t,
            Err(e) => {
                let built_in = humanity_core::embedded_data::get_embedded("governance/proposal_types.ron")?;
                humanity_core::embedded_data::note_builtin_copy(
                    "governance/proposal_types.ron",
                    format_args!("data/governance/proposal_types.ron could not be read ({e})"),
                );
                built_in.to_string()
            }
        };
        Self::from_ron(&text).ok()
    }

    pub fn get(&self, id: &str) -> Option<&ProposalTypeDef> {
        self.types.iter().find(|t| t.id == id)
    }
}

/// Verdict math, pure for tests: quorum counts every CAST vote (abstain
/// included) against the electorate; the pass ratio is yes/(yes+no), so an
/// abstention helps reach quorum without counting as a no.
pub fn tally_verdict(
    rules: &ProposalTypeDef,
    vote_count: u64,
    electorate: i64,
    yes_weight: f64,
    no_weight: f64,
) -> (bool, bool) {
    let quorum_met =
        electorate > 0 && (vote_count as f64 / electorate as f64) >= rules.quorum_fraction;
    let decisive = yes_weight + no_weight;
    let passing = decisive > 0.0 && (yes_weight / decisive) >= rules.pass_threshold;
    (quorum_met, passing)
}

/// `GET /api/v2/proposal-types` (GitHub issue 15, 2026-12-17): the proposal kinds this server takes,
/// every row of data/governance/proposal_types.ron, read per request as the tally reads it. Both
/// apps' New proposal forms list what this returns: the forms offered the same three kinds written
/// in their code while the file has nine, so a kind a server owner added or edited in the file
/// (CLAUDE.md's Moddable-with-a-text-editor rule) showed in neither. 503 when neither the file
/// nor the copy built into the exe reads.
///
/// `may_open`: whether the person who asks may open a question without a last day, so that both apps show
/// them the votes that are ready to be opened (data/governance/first_votes.json).
pub async fn list_proposal_types(State(state): State<Arc<RelayState>>, Query(asker): Query<Asker>) -> impl IntoResponse {
    match ProposalTypeRegistry::load() {
        Some(reg) => {
            let may_open = state.db.may_open_questions(&asker.key);
            (StatusCode::OK, Json(serde_json::json!({"version": reg.version, "types": reg.types, "may_open": may_open}))).into_response()
        }
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error": "this server's proposal kinds could not be read"})),
        )
            .into_response(),
    }
}

/// `GET /api/v2/proposals/{id}/tally`. An open question answers with its own shape
/// (storage/open_votes.rs `OpenTally`) and the two numbers of its rule.
pub async fn tally_proposal(
    State(state): State<Arc<RelayState>>,
    Path(id): Path<String>,
    Query(asker): Query<Asker>,
) -> impl IntoResponse {
    if let Ok(Some(open)) = state.db.open_tally(&id, &asker.key) {
        let rule = ProposalTypeRegistry::load().map(|r| r.open_question).unwrap_or_default();
        let mut out = serde_json::to_value(&open).unwrap_or_default();
        out["lead_days"] = serde_json::json!(rule.lead_days);
        out["min_voters"] = serde_json::json!(rule.min_voters);
        return (StatusCode::OK, Json(out)).into_response();
    }
    match state.db.tally_proposal(&id) {
        Ok(t) => {
            let mut out = serde_json::to_value(&t).unwrap_or_default();
            // Join the data-driven rules + verdicts (v0.759). Absent rules
            // (unknown type, unreadable file) leave the plain tally intact.
            if let Ok(Some(p)) = state.db.get_proposal(&id) {
                if let Some(rules) =
                    ProposalTypeRegistry::load().and_then(|r| r.get(&p.proposal_type).cloned())
                {
                    // Every member, listed in the public directory or not (BUG-241): a privacy
                    // choice must not move the denominator, and since 2026-11-03 nobody is listed
                    // until they choose it.
                    let electorate = state.db.member_total().unwrap_or(0);
                    let (quorum_met, passing) =
                        tally_verdict(&rules, t.vote_count, electorate, t.yes_weight, t.no_weight);
                    out["quorum_fraction"] = serde_json::json!(rules.quorum_fraction);
                    out["pass_threshold"] = serde_json::json!(rules.pass_threshold);
                    out["electorate"] = serde_json::json!(electorate);
                    out["quorum_met"] = serde_json::json!(quorum_met);
                    out["passing"] = serde_json::json!(passing);
                }
            }
            (StatusCode::OK, Json(out)).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": format!("tally: {e}")})),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod proposal_rules_tests {
    use super::*;

    /// The SHIPPED rules file parses whole, every quorum/pass value is a
    /// sane fraction, ids are unique, and every scope is one of the two.
    #[test]
    fn shipped_proposal_types_parse_and_are_sane() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
            .join("data")
            .join("governance")
            .join("proposal_types.ron");
        let reg =
            ProposalTypeRegistry::from_ron(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert!(reg.types.len() >= 5, "got {} types", reg.types.len());
        let mut seen = std::collections::HashSet::new();
        for t in &reg.types {
            assert!(seen.insert(t.id.clone()), "duplicate proposal type {}", t.id);
            assert!(
                (0.0..=1.0).contains(&t.quorum_fraction),
                "{}: quorum {} out of range",
                t.id,
                t.quorum_fraction
            );
            assert!(
                (0.0..=1.0).contains(&t.pass_threshold),
                "{}: threshold {} out of range",
                t.id,
                t.pass_threshold
            );
            assert!(t.default_duration_ms > 0, "{}: zero duration", t.id);
            assert!(
                ["local", "civilization"].contains(&t.scope.as_str()),
                "{}: unknown scope {}",
                t.id,
                t.scope
            );
        }
    }

    /// THE SERVER SAYS WHICH KINDS OF PROPOSAL IT TAKES (GitHub issue 15, 2026-12-17): through the
    /// relay's own router, `GET /api/v2/proposal-types` answers every row of the shipped
    /// data/governance/proposal_types.ron, each with its scope, thresholds and default window, so
    /// the forms can list them. Red before the route: "the kinds are served" (404).
    #[tokio::test]
    async fn the_server_serves_its_proposal_kinds() {
        use tower::ServiceExt;
        let state = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("proposal_kinds")));
        let app = crate::relay::build_router(state);
        let req = axum::http::Request::get("/api/v2/proposal-types").body(axum::body::Body::empty()).unwrap();
        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "the kinds are served");
        let body: serde_json::Value = serde_json::from_slice(&axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap()).unwrap();
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/governance/proposal_types.ron");
        let shipped = ProposalTypeRegistry::from_ron(&std::fs::read_to_string(path).unwrap()).unwrap();
        let served = body["types"].as_array().expect("a list of kinds");
        assert_eq!(served.len(), shipped.types.len(), "every kind in the file");
        for (s, t) in served.iter().zip(&shipped.types) {
            assert_eq!(s["id"], t.id.as_str());
            assert_eq!(s["scope"], t.scope.as_str(), "{}", t.id);
            assert_eq!(s["quorum_fraction"], t.quorum_fraction, "{}", t.id);
            assert_eq!(s["pass_threshold"], t.pass_threshold, "{}", t.id);
            assert_eq!(s["default_duration_ms"], t.default_duration_ms, "{}", t.id);
        }
    }

    /// Verdict math: quorum counts abstains, the pass ratio does not, and a
    /// zero electorate can never reach quorum.
    #[test]
    fn tally_verdicts_follow_the_authored_rules() {
        let rules = ProposalTypeDef {
            id: "local_rule".into(),
            scope: "local".into(),
            description: String::new(),
            quorum_fraction: 0.10,
            pass_threshold: 0.66,
            default_duration_ms: 1,
        };
        // 10 members, 1 vote = exactly 10% quorum; 1 yes, 0 no = passing.
        assert_eq!(tally_verdict(&rules, 1, 10, 1.0, 0.0), (true, true));
        // Below quorum.
        assert_eq!(tally_verdict(&rules, 1, 20, 1.0, 0.0), (false, true));
        // Abstains reach quorum but do not dilute the ratio: 3 casts (2
        // abstain + 1 yes) on 10 members = quorum met, ratio 1/1 = passing.
        assert_eq!(tally_verdict(&rules, 3, 10, 1.0, 0.0), (true, true));
        // 65% yes fails a 66% threshold.
        assert_eq!(tally_verdict(&rules, 10, 10, 0.65, 0.35), (true, false));
        // Zero electorate: no quorum, ever.
        assert_eq!(tally_verdict(&rules, 5, 0, 5.0, 0.0), (false, true));
        // No decisive votes: not passing (all abstain).
        assert_eq!(tally_verdict(&rules, 2, 10, 0.0, 0.0), (true, false));
    }

    /// THE ELECTORATE IS EVERY MEMBER, LISTED OR NOT (BUG-241, 2026-11-03). Since the fix nobody
    /// is in the public member directory until they choose it, so the directory's count, which
    /// this used, left the electorate at zero on a server where nobody had listed themselves, and
    /// then no proposal could ever reach quorum (`tally_verdict`); a privacy choice must not move
    /// a vote's denominator either (docs/design/signing-tiers.md, B-F3). Ten members, none listed.
    ///
    /// Seen red 2026-11-03 with the directory's count (`get_member_count(None)`): "every member
    /// counts, none of them listed" (left Number(0), right 10).
    #[test]
    fn the_electorate_is_every_member_listed_or_not() {
        use humanity_protocol::encoding::{cbor_int, cbor_map, cbor_text};
        use humanity_protocol::object::ObjectBuilder;
        use humanity_protocol::pq_crypto::DilithiumKeypair;
        let st = Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("electorate")));
        for i in 0..10 {
            st.db.join_server(&format!("member_key_{i}"), &format!("Member{i}")).unwrap();
        }
        assert_eq!(st.db.get_member_count(None).unwrap(), 0, "test setup: nobody is in the directory");
        let now = crate::relay::storage::now_millis();
        let payload = cbor_map(vec![
            ("proposal_type", cbor_text("local_rule")),
            ("scope", cbor_text("local")),
            ("title", cbor_text("A rule")),
            ("body", cbor_text("Its words")),
            ("opens_at", cbor_int(now)),
            ("closes_at", cbor_int(now + 86_400_000)),
        ]);
        let proposal = ObjectBuilder::new("proposal_v1")
            .space_id("test_server")
            .created_at(now)
            .payload_cbor(&payload)
            .unwrap()
            .sign(&DilithiumKeypair::generate().unwrap())
            .unwrap();
        st.db.put_signed_object(&proposal, None).unwrap();
        let id = proposal.object_id().unwrap().to_hex();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let resp = rt.block_on(tally_proposal(State(st.clone()), Path(id), Query(Asker::default()))).into_response();
        assert_eq!(resp.status(), StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&rt.block_on(axum::body::to_bytes(resp.into_body(), usize::MAX)).unwrap()).unwrap();
        assert_eq!(body["electorate"], 10, "every member counts, none of them listed");
    }
}
