//! Votes, called Governance until 2026-12-31: LIVE proposals + weighted tallies + Dilithium-signed voting
//! and proposal creation (v0.660). Mirrors web/pages/votes.html's read path
//! and goes beyond it: the native write path builds `vote_v1`/`proposal_v1`
//! signed objects with the SAME in-crate `ObjectBuilder`/`DilithiumKeypair` the
//! relay verifies with, so canonical-CBOR signing can never drift between what
//! this client produces and what the server checks.
//!
//! Data flow (all network on background threads, drained here each frame):
//! - read:  GET /api/v2/proposals -> per proposal GET /api/v2/objects/{id}
//!          (title/body live in the object's CBOR payload, not the index row)
//!          + GET /api/v2/proposals/{id}/tally
//! - write: POST /api/v2/objects with a signed object in its JSON form (object.rs `object_to_json`)
//!
//! Votes are FINAL: the relay's vote index is INSERT OR IGNORE keyed on
//! (proposal, voter DID), so a second vote by the same voter is dropped
//! server-side. The UI says so before the user commits.

use crate::net::http::RequestExt;
use egui::RichText;
use humanity_core::i18n::{t, t_marked, tf, tn};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use crate::gui::GuiState;
use super::votes_open::{self, Ask, May, OpenView, VoteWords};

/// One proposal joined for display: index row + payload title/body + tally.
#[derive(Debug, Clone)]
pub struct ProposalView {
    pub id: String,
    pub proposer_did: String,
    pub proposal_type: String,
    pub scope: String,
    pub opens_at: i64,
    pub closes_at: i64,
    pub title: String,
    pub body: String,
    pub tally: Option<TallyView>,
    /// A question with answers of its own, and how it stands (votes_open.rs); it has no `tally`.
    pub open: Option<OpenView>,
}

/// Weighted tally (vote weight = trust score at vote time, capped 0.95).
/// The rule fields (v0.759) come from the server's data-driven proposal-type
/// rules; None against older servers that predate them.
#[derive(Debug, Clone, Default)]
pub struct TallyView {
    pub yes_weight: f64,
    pub no_weight: f64,
    pub abstain_weight: f64,
    pub total_weight: f64,
    pub vote_count: u64,
    pub quorum_fraction: Option<f64>,
    pub electorate: Option<i64>,
    pub quorum_met: Option<bool>,
    pub passing: Option<bool>,
}

/// One kind of proposal the server takes, as GET /api/v2/proposal-types serves it (GitHub issue 15,
/// 2026-12-17): the rows of the server's data/governance/proposal_types.ron. The form listed three
/// kinds written here while the file has nine, so a kind a server owner added showed nowhere; the
/// form now lists what the server says, and a kind's scope is its own (no separate Scope choice,
/// which could only pair a kind with the wrong group of voters).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct ProposalKind {
    pub id: String,
    pub scope: String,
    /// The server's own words for it, shown when our words file has none for this id.
    #[serde(default)]
    pub description: String,
    /// The voting window the kind starts with, in milliseconds.
    #[serde(default)]
    pub default_duration_ms: i64,
}

/// What one fetch brings: the proposals, joined, and the kinds the server takes.
pub struct Feed {
    pub proposals: Vec<ProposalView>,
    pub kinds: Vec<ProposalKind>,
    /// Whether this person may open a question without a last day on this server.
    pub may_open: bool,
    pub words: VoteWords,
}

/// The words for a kind of proposal, by its wire id: `votes.type_<id>` from the words file,
/// else the server's own description of it (a kind a server owner added), else the id itself.
fn type_words(id: &str, kinds: &[ProposalKind]) -> String {
    let key = format!("votes.type_{id}");
    if humanity_core::i18n::has(&key) {
        return humanity_core::i18n::t_dyn(&key).to_string();
    }
    match kinds.iter().find(|k| k.id == id) {
        Some(k) if !k.description.trim().is_empty() => k.description.trim().to_string(),
        _ => id.to_string(),
    }
}

/// A kind's voting window in whole days, inside the form's 1 to 30.
fn default_days(kind: &ProposalKind) -> f32 {
    ((kind.default_duration_ms as f64 / 86_400_000.0).round() as f32).clamp(1.0, 30.0)
}

/// The kinds a server serves, or an empty list when it says nothing readable (the form says so).
fn kinds_from(text: &str) -> Vec<ProposalKind> {
    #[derive(serde::Deserialize)]
    struct Served {
        types: Vec<ProposalKind>,
    }
    serde_json::from_str::<Served>(text).map(|s| s.types).unwrap_or_default()
}

/// The words for a scope: whose vote it is.
fn scope_label(id: &str) -> &'static str {
    match id {
        "local" => t("votes.scope_local"),
        _ => t("votes.scope_civilization"),
    }
}

/// The words for a vote choice ("yes", "no", "abstain" on the wire).
fn choice_label(choice: &str) -> String {
    match choice {
        "yes" => t("votes.choice_yes").to_string(),
        "no" => t("votes.choice_no").to_string(),
        "abstain" => t("votes.choice_abstain").to_string(),
        other => other.to_string(),
    }
}

/// Is this status line one of the failures (shown in the danger colour)? Read
/// off each failure's fixed opening words, the part before any `{{`, so the
/// check holds in every language rather than only for the English "failed".
fn is_failure_status(status: &str) -> bool {
    [
        t("votes.vote_failed"),
        t("votes.proposal_failed"),
        t("votes.vote_worker_exited"),
        t("votes.proposal_worker_exited"),
        // A vote that was not sent is a failure too (it showed in the success
        // green before, 2026-10-23, found by the ELI5 conversion).
        t("votes.not_connected_vote"),
    ]
    .iter()
    .any(|words| {
        let head = words.split("{{").next().unwrap_or("");
        !head.is_empty() && status.starts_with(head)
    })
}

/// The words for a proposal of the form that was sent; the form empties with it.
const FORM_SENT: &str = "votes.proposal_submitted";

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// (is_open_for_voting, human label) for a proposal's voting window.
fn fmt_window(opens_at: i64, closes_at: i64, now: i64) -> (bool, String) {
    fn span(ms: i64) -> String {
        let mins = ms / 60_000;
        if mins >= 2880 {
            tf("votes.span_days", &[("n", &(mins / 1440))])
        } else if mins >= 120 {
            tf("votes.span_hours", &[("n", &(mins / 60))])
        } else {
            tf("votes.span_minutes", &[("n", &mins.max(1))])
        }
    }
    if now < opens_at {
        (false, tf("votes.opens_in", &[("time", &span(opens_at - now))]))
    } else if now < closes_at {
        (true, tf("votes.closes_in", &[("time", &span(closes_at - now))]))
    } else {
        (false, t("votes.closed").to_string())
    }
}

/// Decode a signed object's CBOR payload and pull the `title` + `body`
/// text fields (how proposal content travels; the index row doesn't carry them).
fn payload_texts(payload: &[u8]) -> Option<(String, String)> {
    let value = humanity_protocol::encoding::from_canonical_bytes(payload).ok()?;
    let ciborium::Value::Map(entries) = value else { return None };
    let mut title = String::new();
    let mut body = String::new();
    for (k, v) in entries {
        if let (ciborium::Value::Text(k), ciborium::Value::Text(v)) = (k, v) {
            match k.as_str() {
                "title" => title = v,
                "body" => body = v,
                _ => {}
            }
        }
    }
    Some((title, body))
}

/// Blocking: the kinds the server takes, then the proposals, each joined with its payload
/// title/body + tally. Individual object/tally failures degrade gracefully (untitled / no
/// tally) rather than failing the whole list, and kinds the server does not serve leave the
/// list empty (the form says so). `key` is the public key of who asks: the server says which vote
/// of an open question is theirs, and whether they may open one.
pub(super) fn fetch_proposals_blocking(base: &str, key: &str) -> Result<Feed, String> {
    #[derive(serde::Deserialize)]
    struct IndexRow {
        proposal_object_id: String,
        proposer_did: String,
        proposal_type: String,
        scope: String,
        opens_at: i64,
        closes_at: i64,
    }
    #[derive(serde::Deserialize)]
    struct ObjectResp {
        payload_b64: String,
    }
    #[derive(serde::Deserialize)]
    struct TallyResp {
        yes_weight: f64,
        no_weight: f64,
        abstain_weight: f64,
        total_weight: f64,
        vote_count: u64,
        #[serde(default)]
        quorum_fraction: Option<f64>,
        #[serde(default)]
        electorate: Option<i64>,
        #[serde(default)]
        quorum_met: Option<bool>,
        #[serde(default)]
        passing: Option<bool>,
    }
    let get = |url: &str| -> Result<String, String> {
        crate::net::http::get(url)
            .within(std::time::Duration::from_secs(6))
            .call()
            .map_err(|e| e.to_string())?
            .into_body().read_to_string()
            .map_err(|e| e.to_string())
    };
    let types = get(&format!("{base}/api/v2/proposal-types?key={key}")).unwrap_or_default();
    let kinds = kinds_from(&types);
    let may_open = serde_json::from_str::<serde_json::Value>(&types).is_ok_and(|v| v["may_open"] == true);
    let rows: Vec<IndexRow> = serde_json::from_str(&get(&format!("{base}/api/v2/proposals?limit=50"))?)
        .map_err(|e| format!("proposal list: {e}"))?;
    // Circuit breaker (adversarial review 2026-07-01): the join is up to 2 GETs
    // per proposal on ONE sequential thread. Against a server that answers the
    // list but black-holes the follow-ups, 100 x timeout would pin this worker
    // (and the page's "Loading...") for many minutes -- so after a few
    // consecutive failures the remaining rows fall back to untitled/no-tally
    // instead of burning a timeout each.
    let mut consecutive_failures = 0usize;
    const GIVE_UP_AFTER: usize = 3;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let joined = if consecutive_failures < GIVE_UP_AFTER {
            get(&format!("{base}/api/v2/objects/{}", r.proposal_object_id)).ok()
        } else {
            None
        };
        if consecutive_failures < GIVE_UP_AFTER {
            if joined.is_some() {
                consecutive_failures = 0;
            } else {
                consecutive_failures += 1;
            }
        }
        let payload = joined.and_then(|s| serde_json::from_str::<ObjectResp>(&s).ok()).and_then(|o| {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.decode(o.payload_b64).ok()
        });
        let (title, body) =
            payload.as_deref().and_then(payload_texts).unwrap_or_else(|| (t("votes.untitled").to_string(), String::new()));
        let question = payload.as_deref().and_then(humanity_protocol::open_votes::Question::read);
        let tally = if consecutive_failures < GIVE_UP_AFTER {
            get(&format!("{base}/api/v2/proposals/{}/tally?key={key}", r.proposal_object_id)).ok()
        } else {
            None
        };
        let open = question.map(|question| OpenView {
            question,
            standing: tally.as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default(),
        });
        let tally = tally
            .filter(|_| open.is_none())
            .and_then(|s| serde_json::from_str::<TallyResp>(&s).ok())
            .map(|tr| TallyView {
                yes_weight: tr.yes_weight,
                no_weight: tr.no_weight,
                abstain_weight: tr.abstain_weight,
                total_weight: tr.total_weight,
                vote_count: tr.vote_count,
                quorum_fraction: tr.quorum_fraction,
                electorate: tr.electorate,
                quorum_met: tr.quorum_met,
                passing: tr.passing,
            });
        out.push(ProposalView {
            id: r.proposal_object_id,
            proposer_did: r.proposer_did,
            proposal_type: r.proposal_type,
            scope: r.scope,
            opens_at: r.opens_at,
            closes_at: r.closes_at,
            title,
            body,
            tally,
            open,
        });
    }
    Ok(Feed { proposals: out, kinds, may_open, words: VoteWords::load(&humanity_core::storage::data_dir()) })
}

/// Build + Dilithium-sign a `vote_v1` object referencing `proposal_id`.
/// Uses the exact same ObjectBuilder/keypair code the relay verifies with.
pub(super) fn build_vote(keys: &crate::net::keys::IdentityKeys, proposal_id: &str, choice: &str) -> Result<humanity_protocol::object::Object, String> {
    use humanity_protocol::encoding::{cbor_map, cbor_text};
    let payload = cbor_map(vec![("choice", cbor_text(choice))]);
    let builder = humanity_protocol::object::ObjectBuilder::new("vote_v1")
        .reference(proposal_id)
        .created_at(now_ms() as u64)
        .payload_cbor(&payload)
        .map_err(|e| format!("encode vote: {e:?}"))?;
    keys.sign_object(crate::net::keys::Signing::Vote, builder).map_err(|e| format!("sign vote: {e:?}"))
}

/// Build + Dilithium-sign a `proposal_v1` object.
fn build_proposal(
    keys: &crate::net::keys::IdentityKeys,
    proposal_type: &str,
    scope: &str,
    title: &str,
    body: &str,
    window_days: f32,
) -> Result<humanity_protocol::object::Object, String> {
    use humanity_protocol::encoding::{cbor_int, cbor_map, cbor_text};
    let now = now_ms() as u64;
    // Clamp FIRST, then convert whole+fraction together in f64 -- the previous
    // split (`max(0.04) as u64` + unclamped `.fract()`) truncated a sub-day
    // clamp to 0 and produced an instantly-closed proposal for inputs <= 0.
    let days = f64::from(window_days).max(0.04);
    let closes = now + (days * 86_400_000.0) as u64;
    let payload = cbor_map(vec![
        ("proposal_type", cbor_text(proposal_type)),
        ("scope", cbor_text(scope)),
        ("title", cbor_text(title)),
        ("body", cbor_text(body)),
        ("opens_at", cbor_int(now)),
        ("closes_at", cbor_int(closes)),
    ]);
    let builder = humanity_protocol::object::ObjectBuilder::new("proposal_v1")
        .created_at(now)
        .payload_cbor(&payload)
        .map_err(|e| format!("encode proposal: {e:?}"))?;
    keys.sign_object(crate::net::keys::Signing::Vote, builder).map_err(|e| format!("sign proposal: {e:?}"))
}

/// The signed object's JSON form the relay's POST /api/v2/objects reads: object.rs
/// `object_to_json`, the one writer, read back by `object_from_json` at the door
/// (locked by the `submission_json_matches_the_relay_wire_struct` test).
fn submission_json(obj: &humanity_protocol::object::Object) -> serde_json::Value {
    humanity_protocol::object::object_to_json(obj)
}

/// Blocking: POST a signed object to the relay in its JSON form.
pub(super) fn post_signed_object(base: &str, obj: &humanity_protocol::object::Object) -> Result<(), String> {
    let submission = submission_json(obj);
    match crate::net::http::refusal(
        crate::net::http::post(&format!("{base}/api/v2/objects"))
            .keep_refusals()
            .within(std::time::Duration::from_secs(10))
            .header("Content-Type", "application/json")
            .send(&submission.to_string()),
    ) {
        Ok(_) => Ok(()),
        Err(crate::net::http::Failed::Refused(code, resp)) => {
            // The server's own words where it gave some ("This vote has closed").
            let text = crate::net::http::text(resp).unwrap_or_default();
            let said = serde_json::from_str::<serde_json::Value>(&text).ok().and_then(|v| v["error"].as_str().map(str::to_string));
            Err(said.unwrap_or_else(|| format!("server rejected ({code}): {}", text.chars().take(200).collect::<String>())))
        }
        Err(e) => Err(format!("network: {e}")),
    }
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();

    // ── Staleness guard (adversarial review 2026-07-01): proposals belonging
    // to a DIFFERENT server are cleared before anything renders. Without this,
    // server A's proposals stayed on screen after switching to server B, their
    // vote buttons stayed live, and a click posted a validly-signed vote
    // referencing A's proposal to B -- which stores it as an orphan and 200s,
    // so the user believed a vote A never received was "recorded". Same rule
    // the Donate money-routing fix follows.
    if !state.governance.votes_fetched_for.is_empty() && state.governance.votes_fetched_for != base {
        state.governance.votes_proposals.clear();
        state.governance.votes_kinds.clear();
        state.governance.votes_may_open = false;
        state.governance.votes_fetched_for.clear();
        state.governance.votes_error.clear();
    }

    // ── Land finished background work (fetch / vote / propose) ──
    if let Some((from_url, rx)) = &state.governance.votes_rx {
        match rx.try_recv() {
            Ok(res) => {
                let from_url = from_url.clone();
                state.governance.votes_rx = None;
                // A result from a server we've since switched away from is dropped.
                if from_url == base {
                    // Tag the data's origin even on error (stops a refetch loop
                    // against a failing server; Refresh retries explicitly).
                    state.governance.votes_fetched_for = from_url;
                    match res {
                        Ok(feed) => {
                            state.governance.votes_proposals = feed.proposals;
                            // A chosen kind this server does not take gives way to its first, with
                            // that kind's own voting window.
                            if !feed.kinds.iter().any(|k| k.id == state.governance.votes_new_kind) {
                                if let Some(first) = feed.kinds.first() {
                                    state.governance.votes_new_kind = first.id.clone();
                                    state.governance.votes_new_days = default_days(first);
                                }
                            }
                            state.governance.votes_kinds = feed.kinds;
                            state.governance.votes_may_open = feed.may_open;
                            state.governance.votes_words = std::sync::Arc::new(feed.words);
                            state.governance.votes_error.clear();
                        }
                        Err(e) => state.governance.votes_error = tf("votes.load_failed", &[("error", &e)]),
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.governance.votes_rx = None;
                state.governance.votes_error = t("votes.fetch_worker_exited").to_string();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
    if let Some(rx) = &state.governance.vote_rx {
        match rx.try_recv() {
            Ok(Ok((pid, choice))) => {
                state.governance.vote_rx = None;
                // Skills rung 1: a vote cast is civics practice (taught on the next tick).
                humanity_systems::skills::queue_practice("cast_vote");
                let asked = state.governance.votes_proposals.iter_mut().find(|p| p.id == pid).and_then(|p| p.open.as_mut());
                let open = asked.is_some();
                if let Some(o) = asked {
                    o.standing.yours = choice;
                } else {
                    state.governance.my_votes.insert(pid, choice);
                }
                // Honest wording: the server keeps the FIRST vote per voter
                // (INSERT OR IGNORE) but still 200s a duplicate submission, so
                // a re-vote from an earlier session cannot be detected here.
                state.governance.vote_status = t(if open { "open_votes.voted_ok" } else { "votes.vote_submitted" }).to_string();
                // Refetch so the tally reflects the new vote. votes_refresh
                // is cleared only when a fetch SPAWNS, so this survives a fetch
                // that is already in flight (no clobbered invalidation).
                state.governance.votes_refresh = true;
            }
            Ok(Err(e)) => {
                state.governance.vote_rx = None;
                state.governance.vote_status = tf("votes.vote_failed", &[("error", &e)]);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.governance.vote_rx = None;
                state.governance.vote_status = t("votes.vote_worker_exited").to_string();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
    if let Some(rx) = &state.governance.votes_propose_rx {
        match rx.try_recv() {
            Ok(Ok(said)) => {
                state.governance.votes_propose_rx = None;
                humanity_systems::skills::queue_practice("submit_proposal");
                state.governance.vote_status = t(said).to_string();
                if said == FORM_SENT {
                    state.governance.votes_new_title.clear();
                    state.governance.votes_new_body.clear();
                    state.governance.votes_show_propose = false;
                }
                state.governance.votes_refresh = true;
            }
            Ok(Err(e)) => {
                state.governance.votes_propose_rx = None;
                state.governance.vote_status = tf("votes.proposal_failed", &[("error", &e)]);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.governance.votes_propose_rx = None;
                state.governance.vote_status = t("votes.proposal_worker_exited").to_string();
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    // ── Auto-fetch on first view / server change / requested refresh. An
    // in-flight fetch aimed at a DIFFERENT server is replaced outright (its
    // receiver drops; the late send fails harmlessly) so a slow or hung old
    // server can never block loading the new one.
    let fetch_wanted = state.governance.votes_fetched_for != base || state.governance.votes_refresh;
    let fetching_this_server = state.governance.votes_rx.as_ref().map_or(false, |(u, _)| *u == base);
    if state.servers.server_connected && !base.is_empty() && fetch_wanted && !fetching_this_server {
        let (tx, rx) = std::sync::mpsc::channel();
        let url = base.clone();
        let key = state.profile.profile_public_key.clone();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_proposals_blocking(&url, &key));
        });
        state.governance.votes_rx = Some((base.clone(), rx));
        state.governance.votes_refresh = false;
    }
    if state.governance.votes_rx.is_some()
        || state.governance.vote_rx.is_some()
        || state.governance.votes_propose_rx.is_some()
    {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }

    let can_sign = state.identity.identity_keys.is_some();
    let now = now_ms();
    let mut vote_click: Option<(String, String)> = None;
    let mut ask: Option<Ask> = None;
    let said = state.governance.votes_words.clone();
    let may = May {
        vote: can_sign && state.governance.vote_rx.is_none() && state.governance.votes_propose_rx.is_none(),
        open: state.governance.votes_may_open && can_sign && state.servers.server_connected,
    };

    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(widgets::page_frame(theme))
        .show(root, |ui| {
            widgets::single_column::scroll(ui, theme, "votes_page", state.prefs.settings.reduce_motion, |ui| {
                // Heading = the nav label; the old "Civic Participation"
                // phrase survives as the subtitle (naming rule 2026-08-16).
                widgets::section_header(ui, theme, t("votes.title"));
                ui.label(
                    RichText::new(t("votes.subtitle"))
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
                ui.add_space(theme.spacing_sm);
                widgets::glossary_words(ui, theme, t_marked("votes.explainer"), theme.font_size_small, theme.text_muted());
                ui.add_space(theme.spacing_md);

                // Scope + open/all filters, refresh, and the new-proposal toggle.
                // On a phone the choices take two lines and the two buttons a line of their own, at its right end, as
                // the website's do (2027-01-01: "Open now" ran off a phone's side).
                ui.horizontal_wrapped(|ui| {
                    let scopes = [t("votes.scope_all"), t("votes.tab_local"), t("votes.tab_civilization")];
                    with_hint(ui, "votes.scope_tabs_hint", |ui| widgets::tab_bar(ui, theme, &scopes, &mut state.governance.votes_scope_tab));
                    widgets::row_gap(ui, theme.spacing_sm);
                    let filters = [t("votes.filter_open"), t("votes.filter_all")];
                    with_hint(ui, "votes.filter_tabs_hint", |ui| widgets::tab_bar(ui, theme, &filters, &mut state.governance.votes_filter_tab));
                    let label = if state.governance.votes_show_propose { t("votes.close_form") } else { t("votes.new_proposal") };
                    let wide = |words: &str| {
                        let font = egui::FontId::proportional(theme.font_size_body);
                        let g = ui.painter().layout_no_wrap(words.to_string(), font, theme.text_primary());
                        g.size().x + 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x + 2.0
                    };
                    let both = wide(label) + wide(t("common.refresh"));
                    widgets::wrap_before(ui, both);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if with_hint(ui, "votes.refresh_hint", |ui| widgets::secondary_button(ui, theme, t("common.refresh"))) {
                            // A flag, not a state clear: survives an in-flight
                            // fetch (the spawn logic runs it as soon as the
                            // current one lands) instead of being a no-op.
                            state.governance.votes_refresh = true;
                        }
                        if widgets::Button::primary(label).hint("votes.toggle_form_hint").show(ui, theme) {
                            state.governance.votes_show_propose = !state.governance.votes_show_propose;
                        }
                    });
                });
                ui.add_space(theme.spacing_sm);

                // Status lines.
                if !state.governance.vote_status.is_empty() {
                    let col = if is_failure_status(&state.governance.vote_status) {
                        theme.danger()
                    } else {
                        theme.success()
                    };
                    ui.label(RichText::new(&state.governance.vote_status).color(col).size(theme.font_size_small));
                }
                if !state.governance.votes_error.is_empty() {
                    ui.label(RichText::new(&state.governance.votes_error).color(theme.danger()).size(theme.font_size_small));
                }
                if state.governance.votes_rx.is_some() {
                    ui.label(RichText::new(t("votes.loading")).color(theme.text_muted()).size(theme.font_size_small));
                }

                // ── New-proposal form ──
                if state.governance.votes_show_propose {
                    ui.add_space(theme.spacing_sm);
                    widgets::card_with_header(ui, theme, t("votes.new_proposal"), |ui| {
                        if !can_sign {
                            widgets::glossary_words(ui, theme, t_marked("votes.unlock_to_propose"), theme.font_size_small, theme.warning());
                        }
                        ui.label(RichText::new(t("votes.title_label")).color(theme.text_secondary()).size(theme.font_size_small));
                        // A finger tall on a phone, and above its keyboard while typed in.
                        crate::gui::visible_area::add_kept(ui, egui::TextEdit::singleline(&mut state.governance.votes_new_title).desired_width(420.0).layouter(&mut widgets::emoji::text_box::one_line))
                            .hint("votes.title_hint");
                        ui.add_space(theme.spacing_xs);
                        ui.label(RichText::new(t("votes.body_label")).color(theme.text_secondary()).size(theme.font_size_small));
                        crate::gui::visible_area::add_kept(
                            ui,
                            egui::TextEdit::multiline(&mut state.governance.votes_new_body)
                                .desired_width(420.0)
                                .desired_rows(4)
                                .layouter(&mut widgets::emoji::text_box::lines),
                        )
                        .hint("votes.body_hint");
                        ui.add_space(theme.spacing_xs);
                        // The kinds this server takes (GitHub issue 15): the chosen one's scope is
                        // its own, said beside it.
                        let kinds = state.governance.votes_kinds.clone();
                        let chosen = kinds.iter().find(|k| k.id == state.governance.votes_new_kind).cloned();
                        if kinds.is_empty() {
                            ui.label(RichText::new(t("votes.no_kinds")).color(theme.text_muted()).size(theme.font_size_small));
                        }
                        ui.horizontal_wrapped(|ui| {
                            if let Some(chosen) = &chosen {
                                egui::ComboBox::from_id_salt("gov_new_type")
                                    .selected_text(type_words(&chosen.id, &kinds))
                                    .show_ui(ui, |ui| {
                                        for k in &kinds {
                                            if ui.selectable_label(k.id == chosen.id, type_words(&k.id, &kinds)).hint("votes.type_option_hint").clicked() {
                                                state.governance.votes_new_kind = k.id.clone();
                                                state.governance.votes_new_days = default_days(k);
                                            }
                                        }
                                    })
                                    .response
                                    .hint("votes.type_hint");
                                ui.label(
                                    RichText::new(tf("votes.kind_scope", &[("scope", &scope_label(&chosen.scope))]))
                                        .color(theme.text_secondary())
                                        .size(theme.font_size_small),
                                );
                            }
                            // Its rail, its number and its words, all in one: egui cannot break it.
                            widgets::wrap_before(ui, 2.6 * ui.spacing().slider_width);
                            widgets::slider(
                                ui,
                                theme,
                                egui::Slider::new(&mut state.governance.votes_new_days, 1.0..=30.0)
                                    .step_by(1.0)
                                    .fixed_decimals(0)
                                    .suffix(format!(" {}", t("votes.days_unit")))
                                    .text(t("votes.voting_window")),
                            )
                            .hint("votes.days_hint");
                        });
                        ui.add_space(theme.spacing_sm);
                        let ready = can_sign
                            && chosen.is_some()
                            && state.servers.server_connected
                            && state.governance.votes_propose_rx.is_none()
                            && !state.governance.votes_new_title.trim().is_empty()
                            && !state.governance.votes_new_body.trim().is_empty();
                        if state.governance.votes_propose_rx.is_some() {
                            ui.label(RichText::new(t("votes.submitting_proposal")).color(theme.text_muted()).size(theme.font_size_small));
                        }
                        ui.add_enabled_ui(ready, |ui| {
                            if widgets::Button::primary(t("votes.submit_proposal"))
                                .hint("votes.submit_proposal_hint")
                                .show(ui, theme)
                            {
                                let words = [state.governance.votes_new_title.clone(), state.governance.votes_new_body.clone()];
                                if crate::engine::warnings::guard_stops(state, &[&words[0], &words[1]]) {
                                    // Step F's guard: nothing is signed or sent, and the text stays.
                                } else if let (Some(keys), Some(kind)) = (state.identity.identity_keys.clone(), chosen.clone()) {
                                    let (tx, rx) = std::sync::mpsc::channel();
                                    let url = base.clone();
                                    let (ptype, scope) = (kind.id, kind.scope);
                                    let title = state.governance.votes_new_title.trim().to_string();
                                    let body = state.governance.votes_new_body.trim().to_string();
                                    let days = state.governance.votes_new_days;
                                    std::thread::spawn(move || {
                                        let res = build_proposal(&keys, &ptype, &scope, &title, &body, days)
                                            .and_then(|obj| post_signed_object(&url, &obj));
                                        let _ = tx.send(res.map(|()| FORM_SENT));
                                    });
                                    state.governance.votes_propose_rx = Some(rx);
                                    state.governance.vote_status.clear();
                                }
                            }
                        });
                    });
                }

                ui.add_space(theme.spacing_md);
                ask = votes_open::ready(ui, theme, &said, &state.governance.votes_proposals, may);

                // ── Proposal feed ──
                // Nothing to vote on, whichever server's: what the page is good for, and the first thing to do.
                let nothing_open = state.governance.votes_rx.is_none()
                    && state.governance.votes_error.is_empty()
                    && !state.governance.votes_proposals.iter().any(|p| fmt_window(p.opens_at, p.closes_at, now).0);
                if !state.servers.server_connected {
                    widgets::card(ui, theme, |ui| {
                        ui.label(
                            RichText::new(t("votes.not_connected_feed"))
                                .color(theme.text_muted()),
                        );
                    });
                } else if nothing_open && !state.governance.votes_show_propose
                    && widgets::empty_page::show(ui, theme, "page_votes", t("votes.empty_words"), Some((t("votes.new_proposal"), "votes.toggle_form_hint")))
                {
                    state.governance.votes_show_propose = true;
                }

                // The feed renders ONLY while connected: proposals held from
                // before a disconnect must not present live vote buttons (the
                // vote would go nowhere or to the wrong server).
                let proposals = if state.servers.server_connected {
                    state.governance.votes_proposals.clone()
                } else {
                    Vec::new()
                };
                let mut shown = 0usize;
                for p in &proposals {
                    // Scope tab: 0 = all, 1 = local, 2 = civilization.
                    if state.governance.votes_scope_tab == 1 && p.scope != "local" { continue; }
                    if state.governance.votes_scope_tab == 2 && p.scope != "civilization" { continue; }
                    let (is_open, window_label) = match &p.open {
                        Some(o) => votes_open::window(p, o, now),
                        None => fmt_window(p.opens_at, p.closes_at, now),
                    };
                    // Filter tab: 0 = open only (and what waits for one of those, to look at), 1 = all.
                    if state.governance.votes_filter_tab == 0 && !is_open && p.open.is_none() { continue; }
                    shown += 1;

                    let my_vote = state.governance.my_votes.get(&p.id).cloned();
                    widgets::expandable_row(
                        ui,
                        ("proposal", p.id.as_str()),
                        p.open.is_some() && is_open,
                        None,
                        |ui| { ui.horizontal_wrapped(|ui| {
                            let (chip, chip_col) = if is_open {
                                (t("votes.chip_open"), theme.success())
                            } else if p.open.is_some() {
                                (t("open_votes.chip_waits"), theme.warning())
                            } else {
                                (t("votes.chip_closed"), theme.text_muted())
                            };
                            ui.label(RichText::new(chip).strong().color(chip_col).size(theme.font_size_small));
                            widgets::row_gap(ui, theme.spacing_sm);
                            ui.label(RichText::new(scope_label(&p.scope)).color(theme.text_muted()).size(theme.font_size_small));
                            widgets::row_gap(ui, theme.spacing_sm);
                            ui.label(RichText::new(said.said(&p.title)).strong().color(theme.text_primary()));
                            widgets::row_gap(ui, theme.spacing_sm);
                            let mut meta = window_label.clone();
                            if let Some(tally) = &p.tally {
                                let votes = tn("votes.votes_count", tally.vote_count as i64, &[]);
                                meta = format!("{meta} \u{00b7} {votes}");
                                // Data-driven verdicts (v0.759): the server's
                                // proposal-type rules say what this needs.
                                if let (Some(qm), Some(pass)) = (tally.quorum_met, tally.passing) {
                                    let verdict = match (qm, pass) {
                                        (true, true) => t("votes.verdict_passing"),
                                        (true, false) => t("votes.verdict_not_passing"),
                                        (false, _) => t("votes.verdict_below_quorum"),
                                    };
                                    meta = format!("{meta} \u{00b7} {verdict}");
                                }
                            }
                            ui.label(RichText::new(meta).color(theme.text_muted()).size(theme.font_size_small));
                        }); },
                        |ui| {
                            if let Some(o) = &p.open {
                                if let Some(pressed) = votes_open::question(ui, theme, p, o, &proposals, &said, may, now) {
                                    ask = Some(pressed);
                                }
                                if is_open && !can_sign {
                                    ui.label(RichText::new(t("votes.unlock_to_vote")).color(theme.warning()).size(theme.font_size_small));
                                }
                                return;
                            }
                            ui.add_space(theme.spacing_xs);
                            if !p.body.is_empty() {
                                ui.label(RichText::new(&p.body).color(theme.text_secondary()));
                                ui.add_space(theme.spacing_xs);
                            }
                            ui.label(
                                RichText::new(tf(
                                    "votes.type_proposer",
                                    &[("type", &type_words(&p.proposal_type, &state.governance.votes_kinds)), ("proposer", &p.proposer_did)],
                                ))
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                            );
                            if let Some(tally) = &p.tally {
                                ui.add_space(theme.spacing_xs);
                                let total = tally.total_weight.max(f64::EPSILON);
                                for (label, weight, col) in [
                                    (t("votes.yes"), tally.yes_weight, theme.success()),
                                    (t("votes.no"), tally.no_weight, theme.danger()),
                                    (t("votes.abstain"), tally.abstain_weight, theme.text_muted()),
                                ] {
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [56.0, 14.0],
                                            egui::Label::new(
                                                RichText::new(label).color(theme.text_secondary()).size(theme.font_size_small),
                                            ),
                                        );
                                        let frac = if tally.total_weight > 0.0 { (weight / total) as f32 } else { 0.0 };
                                        ui.add(
                                            egui::ProgressBar::new(frac)
                                                .desired_width(180.0)
                                                .fill(col)
                                                .text(format!("{weight:.2}")),
                                        );
                                    });
                                }
                                ui.label(
                                    RichText::new(tn(
                                        "votes.tally_summary",
                                        tally.vote_count as i64,
                                        &[("weight", &format!("{:.2}", tally.total_weight))],
                                    ))
                                    .color(theme.text_muted())
                                    .size(theme.font_size_small),
                                );
                                // Data-driven quorum requirement (v0.759).
                                if let (Some(qf), Some(el)) = (tally.quorum_fraction, tally.electorate) {
                                    let needed = ((qf * el as f64).ceil() as i64).max(1);
                                    ui.label(
                                        RichText::new(tf(
                                            "votes.quorum",
                                            &[("needed", &needed), ("electorate", &el), ("n", &tally.vote_count)],
                                        ))
                                        .color(theme.text_muted())
                                        .size(theme.font_size_small),
                                    );
                                }
                            }
                            ui.add_space(theme.spacing_xs);
                            if let Some(choice) = &my_vote {
                                ui.label(
                                    RichText::new(tf("votes.your_vote", &[("choice", &choice_label(choice))]))
                                        .color(theme.accent())
                                        .size(theme.font_size_small),
                                );
                            } else if is_open {
                                if !can_sign {
                                    ui.label(
                                        RichText::new(t("votes.unlock_to_vote"))
                                            .color(theme.text_muted())
                                            .size(theme.font_size_small),
                                    );
                                } else if state.governance.vote_rx.is_some() {
                                    ui.label(
                                        RichText::new(t("votes.submitting_vote"))
                                            .color(theme.text_muted())
                                            .size(theme.font_size_small),
                                    );
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        for choice in ["yes", "no", "abstain"] {
                                            let (label, hint) = match choice {
                                                "yes" => (t("votes.vote_yes"), "votes.vote_yes_hint"),
                                                "no" => (t("votes.vote_no"), "votes.vote_no_hint"),
                                                _ => (t("votes.abstain"), "votes.abstain_hint"),
                                            };
                                            if with_hint(ui, hint, |ui| widgets::secondary_button(ui, theme, label)) {
                                                vote_click = Some((p.id.clone(), choice.to_string()));
                                            }
                                        }
                                        ui.label(
                                            RichText::new(t("votes.votes_final"))
                                                .color(theme.text_muted())
                                                .size(theme.font_size_small),
                                        );
                                    });
                                }
                            }
                        },
                    );
                }
                if shown == 0 && !nothing_open && !state.governance.votes_proposals.is_empty() {
                    ui.label(
                        RichText::new(t("votes.no_match"))
                            .color(theme.text_muted())
                            .size(theme.font_size_small),
                    );
                }

                ui.add_space(theme.spacing_md);
                ui.label(
                    RichText::new(t("votes.web_link"))
                        .color(theme.text_muted())
                        .size(theme.font_size_small),
                );
            });
        }));

    match ask {
        Some(Ask::Vote(id, choice)) => vote_click = Some((id, choice)),
        Some(Ask::Open(id)) => open_ready(state, &base, &id),
        None => {}
    }

    // Spawn the vote submission decided during rendering (kept outside the
    // closures so the borrow of the cloned proposal list has ended). Gated on
    // server_connected: a vote must only ever go to the server whose proposal
    // list is on screen.
    if let Some((pid, choice)) = vote_click {
        if !state.servers.server_connected {
            state.governance.vote_status = t("votes.not_connected_vote").to_string();
        } else if let Some(keys) = state.identity.identity_keys.clone() {
            let (tx, rx) = std::sync::mpsc::channel();
            let url = base.clone();
            let pid_for_result = pid.clone();
            let choice_for_result = choice.clone();
            std::thread::spawn(move || {
                let res = build_vote(&keys, &pid, &choice)
                    .and_then(|obj| post_signed_object(&url, &obj))
                    .map(|_| (pid_for_result, choice_for_result));
                let _ = tx.send(res);
            });
            state.governance.vote_rx = Some(rx);
            state.governance.vote_status = t("votes.submitting_vote").to_string();
        }
    }
}

/// Sign the ready-made vote `id` and those that wait for it, and send them, one after another.
fn open_ready(state: &mut GuiState, base: &str, id: &str) {
    let Some(keys) = state.identity.identity_keys.clone() else { return };
    let votes: Vec<_> = votes_open::to_send(&state.governance.votes_words, id, &state.governance.votes_proposals).into_iter().cloned().collect();
    let known = votes_open::known(&state.governance.votes_proposals);
    let (tx, rx) = std::sync::mpsc::channel();
    let url = base.to_string();
    std::thread::spawn(move || {
        let res = votes_open::open_all(&votes, known, |q| {
            let obj = build_question(&keys, q)?;
            post_signed_object(&url, &obj)?;
            obj.object_id().map(|h| h.to_hex()).map_err(|e| e.to_string())
        });
        let _ = tx.send(res.map(|()| "open_votes.opened_ok"));
    });
    state.governance.votes_propose_rx = Some(rx);
    state.governance.vote_status = t("open_votes.opening").to_string();
}

/// Build and sign an open question.
pub(super) fn build_question(keys: &crate::net::keys::IdentityKeys, q: &humanity_protocol::open_votes::Question) -> Result<humanity_protocol::object::Object, String> {
    let now = now_ms() as u64;
    let builder = humanity_protocol::object::ObjectBuilder::new("proposal_v1")
        .created_at(now)
        .payload_cbor(&q.payload(now))
        .map_err(|e| format!("encode question: {e:?}"))?;
    keys.sign_object(crate::net::keys::Signing::Vote, builder).map_err(|e| format!("sign question: {e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The vote object the native client builds must pass the EXACT verification
    /// the relay runs (verify_signature = Dilithium over the canonical CBOR with
    /// a zeroed signature placeholder). This is the whole point of building it
    /// with the in-crate ObjectBuilder: signing can never drift from verifying.
    #[test]
    fn built_vote_passes_relay_verification_and_carries_the_choice() {
        let seed = [7u8; 32];
        let obj = build_vote(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "abc123", "yes").expect("vote builds");
        assert_eq!(obj.object_type, "vote_v1");
        assert_eq!(obj.references, vec!["abc123".to_string()]);
        obj.verify_signature().expect("relay-side verification accepts the native-built vote");
        let value = humanity_protocol::encoding::from_canonical_bytes(&obj.payload).expect("payload decodes");
        let ciborium::Value::Map(entries) = value else { panic!("payload is a map") };
        let choice = entries.iter().find_map(|(k, v)| match (k, v) {
            (ciborium::Value::Text(k), ciborium::Value::Text(v)) if k == "choice" => Some(v.clone()),
            _ => None,
        });
        assert_eq!(choice.as_deref(), Some("yes"));
    }

    /// Same guarantee for proposals, plus the payload carries every field the
    /// relay's index_proposal requires (proposal_type/scope/title/body/opens/closes).
    #[test]
    fn built_proposal_passes_relay_verification_with_required_fields() {
        let seed = [9u8; 32];
        let obj = build_proposal(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "local_rule", "local", "Quiet hours", "No horns after 22:00", 7.0)
            .expect("proposal builds");
        assert_eq!(obj.object_type, "proposal_v1");
        obj.verify_signature().expect("relay-side verification accepts the native-built proposal");
        let value = humanity_protocol::encoding::from_canonical_bytes(&obj.payload).expect("payload decodes");
        let ciborium::Value::Map(entries) = value else { panic!("payload is a map") };
        let keys: Vec<String> = entries.iter().filter_map(|(k, _)| match k {
            ciborium::Value::Text(t) => Some(t.clone()),
            _ => None,
        }).collect();
        for required in ["proposal_type", "scope", "title", "body", "opens_at", "closes_at"] {
            assert!(keys.iter().any(|k| k == required), "payload missing {required}");
        }
    }

    #[test]
    fn payload_texts_round_trips_title_and_body() {
        use humanity_protocol::encoding::{cbor_map, cbor_text, to_canonical_bytes};
        let payload = cbor_map(vec![
            ("title", cbor_text("Test title")),
            ("body", cbor_text("Test body")),
            ("scope", cbor_text("local")),
        ]);
        let bytes = to_canonical_bytes(&payload).expect("encodes");
        let (title, body) = payload_texts(&bytes).expect("decodes");
        assert_eq!(title, "Test title");
        assert_eq!(body, "Test body");
    }

    /// The wire JSON must read back, through the relay's own reader and checks
    /// (`verified_object_from_json`: what POST /api/v2/objects reads and keeps), as
    /// exactly the object signed -- so the client and the handler can't silently drift.
    #[test]
    fn submission_json_matches_the_relay_wire_struct() {
        let seed = [3u8; 32];
        let obj = build_vote(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "deadbeef", "no").expect("vote builds");
        let parsed = humanity_protocol::object::verified_object_from_json(&submission_json(&obj))
            .expect("the relay's reader keeps the client JSON");
        assert_eq!(parsed.object_id().unwrap().to_hex(), obj.object_id().unwrap().to_hex(), "the same object");
        assert_eq!(parsed.references, vec!["deadbeef".to_string()]);
    }

    /// FULL LOOP against the real relay storage: a natively-built proposal
    /// stores + indexes, a natively-built vote referencing it stores + tallies.
    /// This is the end-to-end guarantee (minus HTTP transport, which the wire
    /// test above covers) that the native Votes page's write path works
    /// against the actual server logic.
    #[test]
    fn native_built_proposal_and_vote_round_trip_through_relay_storage() {
        let db = crate::relay::storage::Storage::open_temp("gov_page_test");

        let proposer_seed = [11u8; 32];
        let proposal = build_proposal(&crate::net::keys::IdentityKeys::from_seed(&proposer_seed).unwrap(), "local_rule", "local", "Test", "Body", 7.0)
            .expect("proposal builds");
        db.put_signed_object(&proposal, None).expect("proposal stores");
        let pid_hex = proposal.object_id().expect("id").to_hex();
        let indexed = db.get_proposal(&pid_hex).expect("query").expect("indexed");
        assert_eq!(indexed.proposal_type, "local_rule");
        assert_eq!(indexed.scope, "local");

        let voter_seed = [12u8; 32];
        let vote = build_vote(&crate::net::keys::IdentityKeys::from_seed(&voter_seed).unwrap(), &pid_hex, "yes").expect("vote builds");
        db.put_signed_object(&vote, None).expect("vote stores");
        let tally = db.tally_proposal(&pid_hex).expect("tally");
        assert_eq!(tally.vote_count, 1, "the native-built vote landed in the tally");
    }

    /// The minimum-window clamp must actually hold: a zero/negative window
    /// still yields a proposal that is OPEN for a while (review nit: the old
    /// clamp truncated to closes_at == opens_at, an instantly-closed proposal).
    #[test]
    fn proposal_window_clamp_prevents_instantly_closed_proposals() {
        let seed = [4u8; 32];
        for bad_days in [0.0f32, -3.0] {
            let obj = build_proposal(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "local_rule", "local", "t", "b", bad_days).expect("builds");
            let value = humanity_protocol::encoding::from_canonical_bytes(&obj.payload).expect("decodes");
            let ciborium::Value::Map(entries) = value else { panic!("map") };
            let get_int = |name: &str| -> i128 {
                entries.iter().find_map(|(k, v)| match (k, v) {
                    (ciborium::Value::Text(k), ciborium::Value::Integer(n)) if k == name => Some(i128::from(*n)),
                    _ => None,
                }).expect(name)
            };
            let opens = get_int("opens_at");
            let closes = get_int("closes_at");
            assert!(closes > opens + 3_000_000, "window_days={bad_days} must clamp to a real voting window (got {}ms)", closes - opens);
        }
        // And a fractional window converts exactly: 7.5 days.
        let obj = build_proposal(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), "local_rule", "local", "t", "b", 7.5).expect("builds");
        let value = humanity_protocol::encoding::from_canonical_bytes(&obj.payload).expect("decodes");
        let ciborium::Value::Map(entries) = value else { panic!("map") };
        let get_int = |name: &str| -> i128 {
            entries.iter().find_map(|(k, v)| match (k, v) {
                (ciborium::Value::Text(k), ciborium::Value::Integer(n)) if k == name => Some(i128::from(*n)),
                _ => None,
            }).expect(name)
        };
        assert_eq!(get_int("closes_at") - get_int("opens_at"), 7 * 86_400_000 + 43_200_000);
    }

    #[test]
    fn window_formatting_tracks_open_state() {
        let now = 1_000_000_000_000i64;
        let hour = 3_600_000i64;
        let (open, label) = fmt_window(now - hour, now + 25 * hour, now);
        assert!(open);
        assert_eq!(label, "closes in 25h");
        let (open, label) = fmt_window(now - 2 * hour, now - hour, now);
        assert!(!open);
        assert_eq!(label, "closed");
        let (open, label) = fmt_window(now + 3 * 24 * hour, now + 10 * 24 * hour, now);
        assert!(!open, "not open before opens_at");
        assert_eq!(label, "opens in 3d");
    }

    /// THE FORM LISTS THE KINDS THE SERVER TAKES (GitHub issue 15, 2026-12-17): through a relay on
    /// loopback, the fetch brings every kind its data/governance/proposal_types.ron lists, each with
    /// its scope and window, with the proposals; a kind's words are ours when we have them, else the
    /// server's own description (a kind a server owner added), else its id; and its window starts at
    /// its own default inside the form's 1 to 30 days. Seen red 2026-12-17 with the fetch not asking
    /// (the form's three written kinds): "the server's kinds arrive with the proposals" (0 of 9).
    #[tokio::test]
    async fn the_form_lists_the_kinds_the_server_takes() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let _state = crate::relay::serve_relay(crate::relay::storage::Storage::open_temp("votes_kinds"), listener).await;
        let feed = tokio::task::spawn_blocking(move || fetch_proposals_blocking(&base, "")).await.unwrap().expect("the feed loads");
        let shipped = crate::relay::api_v2_governance::ProposalTypeRegistry::from_ron(
            &std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/governance/proposal_types.ron")).unwrap(),
        )
        .unwrap();
        let ids: Vec<&str> = feed.kinds.iter().map(|k| k.id.as_str()).collect();
        let want: Vec<&str> = shipped.types.iter().map(|k| k.id.as_str()).collect();
        assert_eq!(ids, want, "the server's kinds arrive with the proposals ({} of {})", ids.len(), want.len());
        for (k, s) in feed.kinds.iter().zip(&shipped.types) {
            assert_eq!((k.scope.as_str(), k.default_duration_ms), (s.scope.as_str(), s.default_duration_ms), "{}", k.id);
            assert!(humanity_core::i18n::has(&format!("votes.type_{}", k.id)), "{}: a shipped kind has our words", k.id);
        }
        let added = ProposalKind { id: "garden_rule".into(), scope: "local".into(), description: " A rule for the shared garden ".into(), default_duration_ms: 3 * 86_400_000 };
        let kinds = vec![added.clone()];
        assert_eq!(type_words("garden_rule", &kinds), "A rule for the shared garden", "the server's own words for a kind it added");
        assert_eq!(type_words("unheard_of", &kinds), "unheard_of", "else the id itself");
        assert_eq!(default_days(&added), 3.0);
        assert_eq!(default_days(&ProposalKind { default_duration_ms: 60 * 86_400_000, ..added.clone() }), 30.0, "inside the form's 30");
        assert_eq!(default_days(&ProposalKind { default_duration_ms: 0, ..added }), 1.0, "and its 1");
    }
}
