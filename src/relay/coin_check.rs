//! Check a coin, the part that asks Solana (2026-12-22, step 4 of docs/design/money-page.md;
//! docs/design/coin-check.md).
//!
//! A person names any coin; this server asks Solana for the accounts that say who can change it, and
//! `humanity_protocol::coin_facts` reads them. It asks for nothing that depends on who is asking, so
//! everybody gets the same answer, and a question is neither logged nor kept beyond the minute below.
//! What Solana does not answer is handed on as not known. It is the only thing this server asks Solana.
//!
//! **Why not straight from the page.** Solana's public servers answer 403 "Access forbidden" to any
//! request that carries an `Origin` header, and every browser sends one (BUG-636). Solana sees this
//! server's address and never the person's; the address asked about travels in the body, never in the link.
//!
//! **What one check costs:** two questions about accounts. Where the server's owner named a Solana server
//! of their own (`SOLANA_RPC_URL`), one more about the largest accounts, which Solana's free public ones
//! refuse to everybody, and up to two about what those are. The price is worked out from the same answers.
//!
//! **What a stranger can make it do** is bounded: a question is at most [`LARGEST_QUESTION`] long, two
//! checks are with Solana at a time, none for longer than [`A_TURN`], and a whole answer is kept for a
//! minute, so a coin that many people look up at once is asked about once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use humanity_core::reuse;
use humanity_protocol::coin_facts::{self, Account, Check, Key, KnownPrograms, Largest, Report, Seen, Trading};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use tokio::time::{timeout, timeout_at, Instant};

use crate::relay::relay::RelayState;

/// The largest answer read from Solana: a hundred accounts of 16 KB, in base64, are a little over 2 MB.
const LARGEST_ANSWER: usize = 4 * 1024 * 1024;
/// Solana's own limit for one question about several accounts.
const MOST_ACCOUNTS: usize = 100;
/// The longest question taken, in bytes: an address is at most 44 letters.
pub const LARGEST_QUESTION: usize = 1024;
/// How long a check may wait for its place, and how long it may then hold it.
const A_TURN: Duration = Duration::from_secs(12);
/// How many checks are with Solana at once, for everyone together.
const AT_ONCE: usize = 2;

/// How much of each account is read. A coin with every rule there is takes under two of the 16 KB; of a
/// longer one the report says that it was not read to its end.
const START_OF_AN_ACCOUNT: usize = 16 * 1024;
/// When a check stops waiting for the largest accounts, and for anything at all, counted from its start:
/// within the turn it has (12 s), so that what did come is still told.
const LARGEST_BY: Duration = Duration::from_secs(5);
const READ_BY: Duration = Duration::from_secs(10);
/// How long a report is kept, and how many at once.
const KEPT_FOR: Duration = Duration::from_secs(60);
const MOST_KEPT: usize = 200;

/// The Solana server this relay asks, the places there, and the reports of the last minute.
/// `SOLANA_RPC_URL` names a server of the owner's choice: Solana's public ones limit how much one address
/// may ask, and do not answer everything.
#[derive(Debug)]
pub struct Solana {
    url: String,
    /// Whether the server's owner named it.
    owners: bool,
    places: Semaphore,
    kept: Kept,
}

impl Solana {
    /// The server asked, when it is one the owner named. Old prices take more questions than a public one answers (coin_trades.rs).
    pub(super) fn owners_own(&self) -> Option<&str> {
        self.owners.then_some(self.url.as_str())
    }

    pub(super) fn at(url: &str, owners: bool) -> Self {
        Solana { url: url.into(), owners, places: Semaphore::new(AT_ONCE), kept: Kept::default() }
    }

    pub fn from_env() -> Self {
        let own = std::env::var("SOLANA_RPC_URL").ok().filter(|u| !u.trim().is_empty());
        Self::at(own.as_deref().unwrap_or("https://api.mainnet-beta.solana.com"), own.is_some())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    address: String,
}

/// Why there is no answer.
#[derive(Debug)]
pub(super) enum Trouble {
    /// The question itself is wrong. Solana was not asked.
    Question(&'static str),
    /// Solana did not answer, or not with anything readable.
    Unreachable(String),
    /// Solana answered no, in its own words.
    Refused(String),
}

impl IntoResponse for Trouble {
    fn into_response(self) -> Response {
        let (status, error, message) = match self {
            Trouble::Question(m) => (StatusCode::BAD_REQUEST, "bad_question", m.to_string()),
            Trouble::Unreachable(m) => (StatusCode::BAD_GATEWAY, "solana_unreachable", m),
            Trouble::Refused(m) => (StatusCode::UNPROCESSABLE_ENTITY, "solana_refused", m),
        };
        (status, Json(json!({ "error": error, "message": message }))).into_response()
    }
}

/// `POST /api/v2/coin/check`: `{"address": "..."}`, answered `{"result": <the report>}`.
pub async fn answer(State(state): State<Arc<RelayState>>, Json(asked): Json<Asked>) -> Response {
    match told(&state.solana, &asked.address).await {
        Ok(told) => Json(json!({ "result": told.report })).into_response(),
        Err(trouble) => trouble.into_response(),
    }
}

/// What was read of a coin.
#[derive(Debug, Clone)]
pub(super) struct Told {
    /// As both apps draw it.
    report: Value,
    /// Where its trades are read (coin_trades.rs).
    pub trading: Option<Trading>,
}

/// The coin at `address`, when its turn comes.
pub(super) async fn told(solana: &Solana, address: &str) -> Result<Told, Trouble> {
    let Ok(Ok(_turn)) = timeout(A_TURN, solana.places.acquire()).await else {
        return Err(Trouble::Unreachable("Many people are asking at once. Try again in a minute.".into()));
    };
    timeout(A_TURN, check(solana, address)).await.unwrap_or_else(|_| Err(Trouble::Unreachable("Solana took too long to answer.".into())))
}

/// The reports of the last minute, by coin.
// reuse: site: a coin's report is kept for a minute; with the switch off every check asks Solana again.
#[derive(Debug, Default)]
struct Kept(Mutex<HashMap<Key, (Instant, Told)>>);

/// Whether a report from `then` may still be told at `now`.
pub(super) fn still_told(then: Instant, now: Instant, reuse: bool) -> bool {
    reuse && now.duration_since(then) < KEPT_FOR
}

impl Kept {
    fn of(&self, coin: &Key) -> Option<Told> {
        let kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.get(coin).filter(|(then, _)| still_told(*then, Instant::now(), reuse::enabled())).map(|(_, told)| told.clone())
    }

    fn keep(&self, coin: Key, told: &Told) {
        if !reuse::enabled() {
            return;
        }
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|_, (then, _)| still_told(*then, Instant::now(), true));
        if kept.len() < MOST_KEPT {
            kept.insert(coin, (Instant::now(), told.clone()));
        }
    }
}

/// The launch sites and trading pools known by name: the server's own data/coins/known_programs.json,
/// or the copy built in when it has none that reads. Read at the first check.
pub(super) fn known_programs() -> &'static KnownPrograms {
    static KNOWN: OnceLock<KnownPrograms> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let data = humanity_core::storage::data_dir();
        humanity_core::embedded_data::load_text_or_embedded(&data, coin_facts::KNOWN_PROGRAMS, KnownPrograms::parse).unwrap_or_else(|e| {
            tracing::error!("{e}; coins are checked without it");
            KnownPrograms::default()
        })
    })
}

/// What Solana says about the coin at `address`, as the report both apps draw. Called with a place held.
async fn check(node: &Solana, address: &str) -> Result<Told, Trouble> {
    let coin = coin_facts::key(address).ok_or(Trouble::Question("That is not a Solana address."))?;
    if let Some(kept) = node.kept.of(&coin) {
        return Ok(kept);
    }
    let (report, trading) = read(node, coin).await?;
    let told = Told { report: serde_json::to_value(&report).map_err(|e| Trouble::Unreachable(e.to_string()))?, trading };
    // One with a gap is asked for again by the next person.
    if report.whole {
        node.kept.keep(coin, &told);
    }
    Ok(told)
}

async fn read(node: &Solana, coin: Key) -> Result<(Report, Option<Trading>), Trouble> {
    const NO_ANSWER: &str = "Solana did not answer. Try again in a minute.";
    let start = Instant::now();
    let read_at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
    let by = start + READ_BY;
    let mut check = Check::new(known_programs(), coin);
    let first = check.wants();
    let (seen, largest) = tokio::join!(timeout_at(by, accounts(&node.url, &first)), timeout_at(start + LARGEST_BY, largest(node, &coin)));
    // Without the coin itself there is nothing to tell.
    let mut wants = first;
    let mut seen = seen.unwrap_or_else(|_| Err(Trouble::Unreachable(NO_ANSWER.into())))?;
    check.give_largest(largest.unwrap_or(Largest::NotRead));
    loop {
        for (address, seen) in wants.into_iter().zip(seen) {
            check.give(address, seen);
        }
        wants = check.wants();
        if wants.is_empty() {
            break;
        }
        seen = match timeout_at(by, accounts(&node.url, &wants)).await {
            Ok(Ok(seen)) => seen,
            _ => vec![Seen::NotRead; wants.len()],
        };
    }
    let report = check.report(read_at).ok_or_else(|| Trouble::Unreachable(NO_ANSWER.into()))?;
    Ok((report, check.trading()))
}

/// What is at each of these addresses, in their order. All in one question unless there are over a hundred.
async fn accounts(url: &str, addresses: &[Key]) -> Result<Vec<Seen>, Trouble> {
    let mut seen = Vec::with_capacity(addresses.len());
    for some in addresses.chunks(MOST_ACCOUNTS) {
        let names: Vec<String> = some.iter().map(coin_facts::written).collect();
        let got = rpc(url, "getMultipleAccounts", json!([names, {
            "encoding": "base64", "commitment": "confirmed", "dataSlice": { "offset": 0, "length": START_OF_AN_ACCOUNT },
        }])).await?;
        // One for each, in the order they were asked: a list of another length would tell of the wrong ones.
        if list(&got["value"]).count() != some.len() {
            return Err(Trouble::Unreachable("Solana's answer could not be read.".into()));
        }
        seen.extend(list(&got["value"]).map(|account| if account.is_null() { Seen::Nothing } else { there(account).map_or(Seen::NotRead, Seen::There) }));
    }
    Ok(seen)
}

/// One account as Solana wrote it; None when it is not written as it should be.
fn there(account: &Value) -> Option<Account> {
    let owner = coin_facts::key(account["owner"].as_str()?)?;
    let data = base64::engine::general_purpose::STANDARD.decode(account["data"][0].as_str()?).ok()?;
    // A server that does not say how long the whole account is: as long as what came, unless that is
    // all that was asked for.
    let size = account["space"].as_u64().unwrap_or(if data.len() < START_OF_AN_ACCOUNT { data.len() as u64 } else { u64::MAX });
    Some(Account { owner, data, size })
}

/// The accounts that hold the most of the coin.
async fn largest(node: &Solana, coin: &Key) -> Largest {
    if !node.owners {
        return Largest::NotOffered;
    }
    let Ok(got) = rpc(&node.url, "getTokenLargestAccounts", json!([coin_facts::written(coin), { "commitment": "confirmed" }])).await else {
        return Largest::NotRead;
    };
    let Some(value) = got["value"].as_array() else { return Largest::NotRead };
    let one = |held: &Value| Some((coin_facts::key(held["address"].as_str()?)?, held["amount"].as_str()?.parse().ok()?));
    value.iter().map(one).collect::<Option<Vec<_>>>().map_or(Largest::NotRead, Largest::Are)
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// One question to Solana: its `result`, or why there is none.
pub(super) async fn rpc(url: &str, method: &str, params: Value) -> Result<Value, Trouble> {
    let mut got = post(url, method, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).await?;
    if let Some(error) = got.get("error") {
        let why = error["message"].as_str().unwrap_or("Solana gave no reason.").to_string();
        return Err(Trouble::Refused(why));
    }
    Ok(got["result"].take())
}

/// Send `body` to Solana and read its answer, no longer than [`LARGEST_ANSWER`]. `method` is for the
/// log alone, which never names a coin.
async fn post(url: &str, method: &str, body: &Value) -> Result<Value, Trouble> {
    let trouble = |why: String| {
        tracing::warn!("Solana did not answer {method}: {why}");
        Trouble::Unreachable("Solana did not answer. Try again in a minute.".into())
    };
    let client = humanity_protocol::http_client::client_builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| trouble(e.without_url().to_string()))?;
    let mut response = client.post(url).json(body).send().await.map_err(|e| trouble(e.without_url().to_string()))?;
    if !response.status().is_success() {
        return Err(trouble(format!("status {}", response.status())));
    }
    let mut text = Vec::new();
    while let Some(piece) = response.chunk().await.map_err(|e| trouble(e.without_url().to_string()))? {
        if text.len() + piece.len() > LARGEST_ANSWER {
            return Err(trouble("an answer over 4 MB".into()));
        }
        text.extend_from_slice(&piece);
    }
    serde_json::from_slice(&text).map_err(|e| trouble(e.to_string()))
}
