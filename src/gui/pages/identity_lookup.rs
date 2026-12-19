//! LOOK SOMEONE UP, ON THE PEOPLE PAGE (BUG-435, 2026-12-17; the Identity page's until it moved into
//! People on 2026-12-19, pages/people/look_up.rs): what the server you are on knows of a DID, asked
//! in the background as the website's People page asks (web/pages/people-app.js, reading each
//! answer the same way), four questions at once:
//!
//! - the resolution, `GET /api/v2/did/{did}` (src/relay/api_v2_did.rs): its current key and
//!   suite, and when the server first and last saw it sign something (a member found on the
//!   roster has no history: "membership");
//! - the trust score, `GET /api/v2/trust/{did}` (src/relay/api_v2_trust.rs) with every part of it;
//! - the AI status, `GET /api/v2/ai-status/{did}` (src/relay/api_v2_ai.rs);
//! - the credentials issued to it, `GET /api/v2/credentials?subject={did}&limit=50`
//!   (src/relay/api_v2_credentials.rs).
//!
//! Until then "Look up" set a flag nothing read, and the page showed the same cards for any text
//! typed (the DID as typed, a fixed crypto suite, the routes as text), reading as a result when
//! nothing had been looked up.
//!
//! Only a well-formed did:hum is sent (humanity_protocol::did::parse_did_hum), so what is typed
//! never shapes the request beyond that. Each answer stands alone: one that fails says why beside
//! the others. Nothing is kept: a new look-up replaces it.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use humanity_core::i18n::{t, tf};

/// How long the four questions may take together before the page says the server did not answer.
const ASK_WITHIN: Duration = Duration::from_secs(15);

/// The most credentials listed (the website's `limit: 50`).
const CREDENTIALS_SHOWN: usize = 50;

/// One of the four answers.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Part<T> {
    /// The server answered with this.
    Found(T),
    /// The server knows nothing of this DID for this part (it answered 404).
    Nothing,
    /// It could not be asked, or its answer made no sense: why, in words.
    Failed(String),
}

/// What the server holds of the DID itself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Resolution {
    pub crypto_suite: String,
    /// The start of its current key as the server gives it (base64): enough to compare by eye.
    pub key_head: String,
    /// "objects" (found through something it signed) or "membership" (on the member roster).
    pub source: String,
    /// Unix milliseconds; None for a membership hit (unknown, not zero).
    pub first_seen: Option<i64>,
    pub last_seen: Option<i64>,
    pub object_count: Option<i64>,
}

/// The trust score and the parts it is made of, each 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Trust {
    pub total: f64,
    /// Each part by its name, in name order.
    pub parts: Vec<(String, f64)>,
}

/// What the DID says it is (human, ai_agent, institution, or unknown when it said nothing).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiStatus {
    pub subject_class: String,
    /// The human operator an AI agent named, if any.
    pub operator_did: Option<String>,
    /// An AI agent with an operator binding (always true of a non-AI).
    pub compliant: bool,
}

/// One credential issued to the DID.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Credential {
    pub schema_id: String,
    pub issuer_did: String,
    /// Revoked by its issuer or withdrawn by its subject.
    pub ended: bool,
}

/// The four answers about one DID.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    pub did: String,
    pub resolution: Part<Resolution>,
    pub trust: Part<Trust>,
    pub ai: Part<AiStatus>,
    pub credentials: Part<Vec<Credential>>,
}

/// What the page shows of a look-up.
#[derive(Clone, Debug, Default)]
pub(crate) enum Lookup {
    /// Nothing asked yet.
    #[default]
    Idle,
    /// Refused before anything was sent: why, in words.
    Refused(String),
    /// Asked; the answers arrive in the slot.
    Asking { answer: Arc<Mutex<Option<Found>>> },
    /// Answered.
    Done(Found),
}

/// Look `typed` up on the server at `base` (its address, as the app is connected to it): refused at
/// once when it is not a did:hum or there is no server, otherwise asked on a thread of its own.
pub(crate) fn start(base: &str, typed: &str) -> Lookup {
    let did = typed.trim();
    if humanity_protocol::did::parse_did_hum(did).is_err() {
        return Lookup::Refused(t("identity.lookup_not_a_did").to_string());
    }
    let base = base.trim().trim_end_matches('/');
    if base.is_empty() {
        return Lookup::Refused(t("identity.lookup_no_server").to_string());
    }
    let answer = Arc::new(Mutex::new(None));
    let slot = answer.clone();
    let (base, asked) = (base.to_string(), did.to_string());
    std::thread::spawn(move || {
        let found = ask(&base, &asked);
        if let Ok(mut s) = slot.lock() {
            *s = Some(found);
        }
    });
    Lookup::Asking { answer }
}

/// Each frame the page draws: a look-up's answers, once they have come.
pub(crate) fn poll(lookup: &mut Lookup, ctx: &egui::Context) {
    let Lookup::Asking { answer, .. } = lookup else { return };
    let got = answer.lock().ok().and_then(|mut s| s.take());
    match got {
        Some(found) => *lookup = Lookup::Done(found),
        None => ctx.request_repaint_after(Duration::from_millis(250)),
    }
}

/// What one question to the server came to, before reading it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Got {
    /// A 2xx answer's body.
    Body(String),
    /// Any other status.
    Status(u16),
    /// No answer at all (no connection, a timeout, an answer that could not be read).
    Unreachable,
}

/// Ask the server at `base` the four questions about `did` (blocking: run it off the frame).
pub(crate) fn ask(base: &str, did: &str) -> Found {
    let agent = crate::net::http::agent_within(ASK_WITHIN);
    let get = |path: String| -> Got {
        match agent.get(&format!("{base}{path}")).call() {
            Ok(r) => r.into_body().read_to_string().map(Got::Body).unwrap_or(Got::Unreachable),
            Err(ureq::Error::StatusCode(code)) => Got::Status(code),
            Err(_) => Got::Unreachable,
        }
    };
    Found {
        did: did.to_string(),
        resolution: part(get(format!("/api/v2/did/{did}")), resolution_of),
        trust: part(get(format!("/api/v2/trust/{did}")), trust_of),
        ai: part(get(format!("/api/v2/ai-status/{did}")), ai_of),
        credentials: part(get(format!("/api/v2/credentials?subject={did}&limit={CREDENTIALS_SHOWN}")), credentials_of),
    }
}

/// One answer read with `read`: a 404 is Nothing, anything else that is not a readable answer
/// says why.
pub(crate) fn part<T>(got: Got, read: fn(&serde_json::Value) -> Option<T>) -> Part<T> {
    match got {
        Got::Body(body) => match serde_json::from_str::<serde_json::Value>(&body).ok().as_ref().and_then(read) {
            Some(v) => Part::Found(v),
            None => Part::Failed(t("identity.lookup_unreadable").to_string()),
        },
        Got::Status(404) => Part::Nothing,
        Got::Status(code) => Part::Failed(tf("identity.lookup_server_said", &[("code", &code.to_string())])),
        Got::Unreachable => Part::Failed(t("identity.lookup_unreachable").to_string()),
    }
}

/// `/api/v2/did/{did}`'s answer (`DidResolutionResponse`).
pub(crate) fn resolution_of(v: &serde_json::Value) -> Option<Resolution> {
    let key = v["current_pubkey_b64"].as_str()?;
    Some(Resolution {
        crypto_suite: v["crypto_suite"].as_str().unwrap_or_default().to_string(),
        key_head: key.chars().take(32).collect(),
        source: v["source"].as_str().unwrap_or_default().to_string(),
        first_seen: v["first_seen"].as_i64(),
        last_seen: v["last_seen"].as_i64(),
        object_count: v["object_count"].as_i64(),
    })
}

/// `/api/v2/trust/{did}`'s answer (`TrustScore`).
pub(crate) fn trust_of(v: &serde_json::Value) -> Option<Trust> {
    let total = v["total"].as_f64()?;
    let mut parts: Vec<(String, f64)> = v["sub_scores"]
        .as_object()
        .map(|m| m.iter().filter_map(|(k, x)| x.as_f64().map(|f| (k.clone(), f))).collect())
        .unwrap_or_default();
    parts.sort_by(|a, b| a.0.cmp(&b.0));
    Some(Trust { total, parts })
}

/// `/api/v2/ai-status/{did}`'s answer.
pub(crate) fn ai_of(v: &serde_json::Value) -> Option<AiStatus> {
    Some(AiStatus {
        subject_class: v["subject_class"].as_str()?.to_string(),
        operator_did: v["operator_did"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
        compliant: v["compliant"].as_bool().unwrap_or(false),
    })
}

/// `/api/v2/credentials?subject=`'s answer: a list of `CredentialResponse`.
pub(crate) fn credentials_of(v: &serde_json::Value) -> Option<Vec<Credential>> {
    Some(
        v.as_array()?
            .iter()
            .take(CREDENTIALS_SHOWN)
            .map(|c| Credential {
                schema_id: c["schema_id"].as_str().unwrap_or_default().to_string(),
                issuer_did: c["issuer_did"].as_str().unwrap_or_default().to_string(),
                ended: c["revoked"].as_bool().unwrap_or(false) || c["withdrawn"].as_bool().unwrap_or(false),
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "identity_lookup_tests.rs"]
mod tests;
