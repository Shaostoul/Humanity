//! The website's Wallet reaches Solana through its own server (BUG-636, 2026-12-22;
//! docs/design/wallet.md).
//!
//! **Why not straight from the page.** Solana's public servers answer 403 "Access forbidden" to any
//! request that carries an `Origin` header, and every browser sends one: the same question without
//! it is answered. So the page asks here and this server asks Solana. Solana sees this server's
//! address and never the person's; this server sees which wallet was asked about, keeps none of it
//! and logs none of it (a question travels in the body, never in the address).
//!
//! **Two doors, two switches** (features.rs):
//! - `POST /api/v2/solana/read` answers the fixed list in [`Read`] and nothing else, so this server
//!   is no open door to Solana. Feature `wallet`, on by default.
//! - `POST /api/v2/solana/pay` passes on a payment the person's own device made and signed. Feature
//!   `wallet_payments`, OFF until the server's owner turns it on: whether passing a payment on needs
//!   a licence is a question of law where that server stands
//!   (docs/reference/findings/2026-12-22-passing-on-payments.md). [`payment`] lets a plain payment
//!   through (SOL, or a token with the account it lands in) and refuses every other transaction.
//!
//! The server never holds a key or a coin and cannot change a payment: a change breaks its signature.
//!
//! **What a stranger can make it do** is bounded: a question is at most [`LARGEST_QUESTION`] long,
//! an account's contents come back 128 bytes long, and only so many reads are with Solana at a time,
//! none for longer than [`A_TURN`] ([`Places`]). What became of payments is asked for everybody in one
//! question ([`Looks`]), so strangers asking about payments do not keep a person from learning that theirs
//! went through. Solana's public servers count every question from this server's address, though: on a
//! busy server its owner should name one of their own (`SOLANA_RPC_URL`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::{oneshot, Semaphore};
use tokio::time::Instant;

use crate::relay::relay::RelayState;

const SYSTEM_PROGRAM: &str = "11111111111111111111111111111111";
const TOKEN_PROGRAM: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const TOKEN_ACCOUNT_PROGRAM: &str = "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL";
const STAKE_PROGRAM: &str = "Stake11111111111111111111111111111111111111";

/// The largest answer read from Solana. Its whole validator list is about 300 KB.
const LARGEST_ANSWER: usize = 4 * 1024 * 1024;
/// Solana's own limit on one transaction, in bytes.
const LARGEST_TRANSACTION: usize = 1232;
/// How many of a wallet's newest transactions the history holds: as many as Solana's public servers
/// tell the contents of in one question. They count ten in ten seconds, and of ten asked for they told
/// nine or seven, of eight all of them (measured 2026-12-22, BUG-674).
const HISTORY_ROWS: usize = 8;
/// Solana's own limit for one question about several accounts.
pub(super) const MOST_ACCOUNTS: usize = 100;
/// How much of an account's contents is handed on. An NFT's name, the furthest thing the page reads,
/// ends at byte 101.
const ACCOUNT_START: usize = 128;
/// The longest question taken, in bytes. A hundred addresses are under 5,000, a payment under 2,000.
pub const LARGEST_QUESTION: usize = 8 * 1024;
/// How long a question may wait for its place, and how long it may then hold it.
const A_TURN: Duration = Duration::from_secs(12);
/// When a history stops waiting for its amounts, counted from the start of its turn: early enough for the
/// rows to go out without them before the turn ends (BUG-672).
const AMOUNTS_BY: Duration = Duration::from_secs(10);

/// The wait between two questions about payments ([`Looks`]), within what Solana's public servers allow.
const LOOK_EVERY: Duration = Duration::from_secs(3);

/// How many reads of each kind are with one network's servers at once, for everyone together: an
/// answer can be 4 MB, and a small server must hold them all. The rest wait their turn. Apart by
/// network, so that a practice network that hangs holds up nobody's real wallet.
#[derive(Debug)]
struct Places {
    /// One history asks Solana up to twelve things.
    history: Semaphore,
    /// One check of a coin asks up to four, and is never of the reader's own wallet, so it may not
    /// keep somebody from seeing theirs (coin_check.rs).
    coin: Semaphore,
    other: Semaphore,
}

impl Places {
    fn of(&self, ask: &Read) -> &Semaphore {
        match ask {
            Read::History { .. } => &self.history,
            Read::Coin { .. } => &self.coin,
            _ => &self.other,
        }
    }
}

/// Looks at what became of payments: whoever comes within one wait goes into one question to Solana.
///
/// Measured on 2026-12-22: Solana's public servers let one address ask this about five times in ten
/// seconds, and count the refused ones too. All of a relay's people share its address, so a question for
/// each would let one stranger, or three people paying at once, use that up. Answers from Solana's
/// memory of the last minute come in under 0.2 s for 256 payments at once. A look through its records
/// takes one to two seconds for each payment it does not have (six took 5.5 to 9.5 s, of the 12 this server
/// waits), so few of those fit into one.
#[derive(Debug)]
struct Looks {
    /// Through Solana's records, not only its memory.
    records: bool,
    /// The wait from one question to the next.
    every: Duration,
    /// How many payments go into one. Whoever comes after that is told to look again.
    most: usize,
    waiting: Mutex<Vec<(String, oneshot::Sender<Option<Seen>>)>>,
    last: tokio::sync::Mutex<Option<Instant>>,
}

/// What one of Solana's servers knows of a payment.
#[derive(Debug)]
struct Seen {
    /// Null when it has not seen it.
    status: Value,
    /// How far this server has got, and the newest slot and block that are final (never undone).
    slot: Option<u64>,
    final_slot: Option<u64>,
    final_block: Option<u64>,
    /// The oldest slot this look goes back to.
    oldest: Option<u64>,
}

/// How many slots back Solana's memory of payments is trusted. It held 280 and not 310 on 2026-12-22;
/// a payment can go through for about 150.
const REMEMBERED: u64 = 250;

impl Looks {
    fn new(records: bool, every: Duration, most: usize) -> Arc<Self> {
        Arc::new(Looks { records, every, most, waiting: Default::default(), last: Default::default() })
    }

    async fn at(self: &Arc<Self>, url: &str, signature: &str) -> Result<Seen, Trouble> {
        let (tell, told) = oneshot::channel();
        {
            let mut waiting = self.waiting.lock().unwrap_or_else(|e| e.into_inner());
            if waiting.len() >= self.most {
                return Err(Trouble::Unreachable("Many people are asking at once. Try again in a minute.".into()));
            }
            waiting.push((signature.into(), tell));
            if waiting.len() == 1 {
                // On its own, so that it goes on for the others when the first of them hangs up.
                tokio::spawn(self.clone().ask(url.into()));
            }
        }
        told.await.ok().flatten().ok_or_else(|| Trouble::Unreachable("Solana did not answer. Try again in a minute.".into()))
    }

    /// Wait for the next question's time, and ask for everybody who is there by then.
    async fn ask(self: Arc<Self>, url: String) {
        {
            let mut last = self.last.lock().await;
            if let Some(last) = *last {
                tokio::time::sleep_until(last + self.every).await;
            }
            *last = Some(Instant::now());
        }
        let waiting = std::mem::take(&mut *self.waiting.lock().unwrap_or_else(|e| e.into_inner()));
        let signatures: Vec<&str> = waiting.iter().map(|(signature, _)| signature.as_str()).collect();
        let asked = json!([signatures, { "searchTransactionHistory": self.records }]);
        // What is final is final on every server, so it is asked first, of any of them: one that then
        // answers from a later slot has seen all of that.
        let last = rpc(&url, "getEpochInfo", json!([{ "commitment": "finalized" }])).await.unwrap_or_default();
        let (statuses, oldest) = if self.records {
            // In one question, which one server answers: another's records may go back further.
            let got = post(&url, "getSignatureStatuses", &json!([
                { "jsonrpc": "2.0", "id": 0, "method": "getSignatureStatuses", "params": asked },
                { "jsonrpc": "2.0", "id": 1, "method": "minimumLedgerSlot", "params": [] },
            ])).await.unwrap_or_default();
            let said = |id: u64| list(&got).find(|one| one["id"] == id).map(|one| one["result"].clone()).unwrap_or_default();
            (said(0), said(1).as_u64())
        } else {
            let got = rpc(&url, "getSignatureStatuses", asked).await.unwrap_or_default();
            let oldest = got["context"]["slot"].as_u64().map(|slot| slot.saturating_sub(REMEMBERED));
            (got, oldest)
        };
        // One for each, in the order they were asked: a list of another length could give a person
        // somebody else's answer.
        let whole = list(&statuses["value"]).count() == waiting.len();
        for (i, (_, tell)) in waiting.into_iter().enumerate() {
            let seen = whole.then(|| Seen {
                status: statuses["value"][i].clone(),
                slot: statuses["context"]["slot"].as_u64(),
                final_slot: last["absoluteSlot"].as_u64(),
                final_block: last["blockHeight"].as_u64(),
                oldest,
            });
            let _ = tell.send(seen); // whoever hung up meanwhile hears nothing
        }
    }
}

/// One network: the server asked, the places there, and the looks at payments, quick and thorough.
#[derive(Clone, Debug)]
pub(super) struct Node {
    pub(super) url: String,
    /// Whether the server's owner named it. Solana's own public ones do not answer everything.
    pub(super) owners: bool,
    places: Arc<Places>,
    memory: Arc<Looks>,
    records: Arc<Looks>,
    pub(super) coins: Arc<super::coin_check::Kept>,
}

impl Node {
    fn new(url: &str, look_every: Duration) -> Self {
        Node {
            url: url.into(),
            owners: false,
            places: Arc::new(Places { history: Semaphore::new(2), coin: Semaphore::new(2), other: Semaphore::new(4) }),
            // Solana takes 256 at the most.
            memory: Looks::new(false, look_every, 256),
            records: Looks::new(true, look_every * 3, 4),
            coins: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Network {
    #[default]
    Mainnet,
    Devnet,
    Testnet,
}

/// The Solana servers this relay asks. `SOLANA_RPC_URL` points the real network at a server of the
/// owner's choice: Solana's public ones limit how much one address may ask.
#[derive(Clone, Debug)]
pub struct Nodes {
    mainnet: Node,
    devnet: Node,
    testnet: Node,
}

impl Nodes {
    pub fn new(mainnet: &str, devnet: &str, testnet: &str, look_every: Duration) -> Self {
        let node = |url: &str| Node::new(url, look_every);
        Nodes { mainnet: node(mainnet), devnet: node(devnet), testnet: node(testnet) }
    }

    pub fn from_env() -> Self {
        let own = std::env::var("SOLANA_RPC_URL").ok().filter(|u| !u.trim().is_empty());
        let mainnet = own.as_deref().unwrap_or("https://api.mainnet-beta.solana.com");
        let mut nodes = Self::new(mainnet, "https://api.devnet.solana.com", "https://api.testnet.solana.com", LOOK_EVERY);
        nodes.mainnet.owners = own.is_some();
        nodes
    }

    /// The same, with the real network's server named by this server's owner.
    #[cfg(test)]
    pub(super) fn named_by_the_owner(mut self) -> Self {
        self.mainnet.owners = true;
        self
    }

    fn on(&self, network: Network) -> &Node {
        match network {
            Network::Mainnet => &self.mainnet,
            Network::Devnet => &self.devnet,
            Network::Testnet => &self.testnet,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked<T> {
    #[serde(default)]
    network: Network,
    ask: T,
}

/// Everything the Wallet page may ask about.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Read {
    /// A wallet's SOL, in lamports (a billionth of one).
    Balance { address: String },
    /// The tokens a wallet holds, or of one kind only.
    Tokens { address: String, #[serde(default)] mint: Option<String> },
    /// The newest transactions, each with what it moved for this wallet. Solana lists a transaction
    /// under the addresses it names, and a token paid into an account that is already there names
    /// that account and not its owner: so the wallet's USDC account is asked about beside it.
    History { address: String, #[serde(default)] token_account: Option<String> },
    /// Several accounts' owner and the start of what they hold (the names of NFTs, and who or what
    /// is at an address before it is paid).
    Accounts { addresses: Vec<String> },
    /// What became of a payment ([`follow`]). A look and no more, so a payment already made can be
    /// followed on a server that has stopped passing payments on.
    Follow { signature: String, slot: u64, last_block: u64 },
    /// What the blockchain says about who can change a coin, any coin (coin_check.rs).
    Coin { address: String },
    /// What this wallet has staked.
    Stakes { address: String },
    Validators,
}

/// The steps of one payment, in order.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Pay {
    /// The mark a payment carries that makes it valid for 150 blocks (about half a minute on 2026-12-22),
    /// the slot it is from and the block that ends it.
    Start,
    /// Whether Solana would take this payment. Nothing is sent.
    Try { transaction: String },
    Send { transaction: String },
}

/// Why there is no answer.
#[derive(Debug)]
pub(super) enum Trouble {
    /// The question itself is wrong. Solana was not asked.
    Question(&'static str),
    /// Solana did not answer, or not with anything readable.
    Unreachable(String),
    /// Solana answered no: its number for why, and its own words.
    Refused(i64, String),
}

impl IntoResponse for Trouble {
    fn into_response(self) -> Response {
        let (status, error, message) = match self {
            Trouble::Question(m) => (StatusCode::BAD_REQUEST, "bad_question", m.to_string()),
            Trouble::Unreachable(m) => (StatusCode::BAD_GATEWAY, "solana_unreachable", m),
            Trouble::Refused(_, m) => (StatusCode::UNPROCESSABLE_ENTITY, "solana_refused", m),
        };
        (status, Json(json!({ "error": error, "message": message }))).into_response()
    }
}

/// `POST /api/v2/solana/read`: `{"network": "mainnet", "ask": {"balance": {"address": "..."}}}`,
/// answered `{"result": ...}`.
pub async fn read(State(state): State<Arc<RelayState>>, Json(asked): Json<Asked<Read>>) -> Response {
    let node = state.solana.on(asked.network);
    if let Read::Follow { signature, slot, last_block } = &asked.ask {
        return answer(follow(node, signature, *slot, *last_block).await.map(Value::from));
    }
    let Ok(Ok(_turn)) = tokio::time::timeout(A_TURN, node.places.of(&asked.ask).acquire()).await else {
        return Trouble::Unreachable("Many people are asking at once. Try again in a minute.".into()).into_response();
    };
    let read = async {
        match asked.ask {
            Read::Coin { address } => super::coin_check::check(node, &address).await,
            ask => read_answer(&node.url, ask).await,
        }
    };
    let got = tokio::time::timeout(A_TURN, read).await;
    answer(got.unwrap_or_else(|_| Err(Trouble::Unreachable("Solana took too long to answer.".into()))))
}

/// `POST /api/v2/solana/pay`: `{"network": "mainnet", "ask": {"send": {"transaction": "..."}}}`.
pub async fn pay(State(state): State<Arc<RelayState>>, Json(asked): Json<Asked<Pay>>) -> Response {
    answer(pay_answer(&state.solana.on(asked.network).url, asked.ask).await)
}

fn answer(got: Result<Value, Trouble>) -> Response {
    match got {
        Ok(result) => Json(json!({ "result": result })).into_response(),
        Err(trouble) => trouble.into_response(),
    }
}

async fn read_answer(url: &str, ask: Read) -> Result<Value, Trouble> {
    let confirmed = json!({ "commitment": "confirmed" });
    Ok(match ask {
        Read::Balance { address } => {
            is_address(&address)?;
            rpc(url, "getBalance", json!([address, confirmed])).await?["value"].clone()
        }
        Read::Tokens { address, mint } => {
            is_address(&address)?;
            let which = match mint {
                Some(mint) => {
                    is_address(&mint)?;
                    json!({ "mint": mint })
                }
                None => json!({ "programId": TOKEN_PROGRAM }),
            };
            let held = rpc(url, "getTokenAccountsByOwner", json!([address, which, { "encoding": "jsonParsed", "commitment": "confirmed" }])).await?;
            list(&held["value"])
                .map(|t| {
                    let info = &t["account"]["data"]["parsed"]["info"];
                    json!({
                        "mint": info["mint"], "account": t["pubkey"],
                        "units": info["tokenAmount"]["amount"], "decimals": info["tokenAmount"]["decimals"],
                    })
                })
                .collect()
        }
        Read::History { address, token_account } => {
            is_address(&address)?;
            if let Some(account) = &token_account {
                is_address(account)?;
            }
            history(url, &address, token_account.as_deref(), Instant::now() + AMOUNTS_BY).await?
        }
        Read::Accounts { addresses } => {
            if addresses.len() > MOST_ACCOUNTS {
                return Err(Trouble::Question("At most 100 accounts can be asked about at once."));
            }
            for a in &addresses {
                is_address(a)?;
            }
            let got = rpc(url, "getMultipleAccounts", json!([addresses, {
                "encoding": "base64", "commitment": "confirmed", "dataSlice": { "offset": 0, "length": ACCOUNT_START },
            }])).await?;
            list(&got["value"]).map(|a| if a.is_null() { Value::Null } else { json!({ "owner": a["owner"], "data": a["data"][0] }) }).collect()
        }
        Read::Follow { .. } | Read::Coin { .. } => return Err(Trouble::Question("This is answered in `read`, where the network's own server is known.")),
        Read::Stakes { address } => {
            is_address(&address)?;
            // Byte 44 of a stake account is who may take the coins out, whose they are. Byte 12 is who
            // may point them at a validator: anybody can name somebody else there.
            let filter = json!({ "encoding": "jsonParsed", "filters": [{ "memcmp": { "offset": 44, "bytes": address } }] });
            list(&rpc(url, "getProgramAccounts", json!([STAKE_PROGRAM, filter])).await?)
                .map(|s| {
                    let parsed = &s["account"]["data"]["parsed"];
                    json!({
                        "account": s["pubkey"], "lamports": s["account"]["lamports"], "state": parsed["type"],
                        "validator": parsed["info"]["stake"]["delegation"]["voter"],
                    })
                })
                .collect()
        }
        Read::Validators => list(&rpc(url, "getVoteAccounts", json!([])).await?["current"])
            .map(|v| json!({ "vote": v["votePubkey"], "commission": v["commission"], "lamports": v["activatedStake"] }))
            .collect(),
    })
}

async fn pay_answer(url: &str, ask: Pay) -> Result<Value, Trouble> {
    Ok(match ask {
        Pay::Start => {
            let got = rpc(url, "getLatestBlockhash", json!([{ "commitment": "confirmed" }])).await?;
            json!({ "blockhash": got["value"]["blockhash"], "slot": got["context"]["slot"], "last_block": got["value"]["lastValidBlockHeight"] })
        }
        Pay::Try { transaction } => {
            payment(&transaction)?;
            let how = json!({ "encoding": "base64", "sigVerify": false, "commitment": "confirmed" });
            let got = rpc(url, "simulateTransaction", json!([transaction, how])).await?;
            json!({ "failed": got["value"]["err"], "logs": got["value"]["logs"] })
        }
        Pay::Send { transaction } => {
            payment(&transaction)?;
            match rpc(url, "sendTransaction", json!([transaction, { "encoding": "base64", "preflightCommitment": "confirmed" }])).await {
                // Its trial failed, or its signature is wrong: Solana says these before it passes a
                // payment on. After any other no it may be on its way, so that is no plain no.
                Err(Trouble::Refused(code, _)) if !matches!(code, -32002 | -32003) => {
                    return Err(Trouble::Unreachable("Solana did not say whether it took the payment.".into()));
                }
                got => got?,
            }
        }
    })
}

/// What became of the payment with this signature, made in `slot`, which could go through up to
/// `last_block`:
/// - `confirmed`: it went through. `failed`: Solana took it, and it did not work.
/// - `expired`: it never went through and never can. This is what makes it safe to pay again, so it
///   is only said when it is certain: a block past the last one must be final (never undone), and the
///   server that has not seen the payment must itself have got that far, and look back to its slot.
/// - `long_ago`: it is over, but from before this server's own records begin (some hours on mainnet).
///   Behind those is a store a server can fail to reach and then say "not seen". So whether it went
///   through cannot be told.
/// - `over`: as `long_ago`, but only because the records did not answer this time. Asking again may tell.
/// - `waiting`: none of these yet.
async fn follow(node: &Node, signature: &str, made_in: u64, last_block: u64) -> Result<&'static str, Trouble> {
    // Into 64 bytes and no more: reading base58 takes the square of its length.
    if !matches!(bs58::decode(signature).onto(&mut [0u8; 64]), Ok(64)) {
        return Err(Trouble::Question("That is not a transaction's signature."));
    }
    // Solana's memory holds every payment that can still go through, and those just done. Its records
    // are asked only about one from before that: a page opened again on a payment made earlier.
    let end = came_to(&node.memory.at(&node.url, signature).await?, made_in, last_block);
    if end != "long_ago" {
        return Ok(end);
    }
    // Nothing about it is `waiting` any more, whatever the records say, or if they cannot be asked: a
    // server of the owner's choice may not offer that at all.
    Ok(match node.records.at(&node.url, signature).await {
        Ok(seen) => match came_to(&seen, made_in, last_block) {
            "waiting" => "over",
            end => end,
        },
        Err(_) => "over",
    })
}

fn came_to(seen: &Seen, made_in: u64, last_block: u64) -> &'static str {
    if !seen.status.is_null() {
        let settled = matches!(seen.status["confirmationStatus"].as_str(), Some("confirmed" | "finalized"));
        return match (settled, seen.status["err"].is_null()) {
            (false, _) => "waiting",
            (true, true) => "confirmed",
            (true, false) => "failed",
        };
    }
    let over = seen.final_block.is_some_and(|block| block > last_block);
    let got_that_far = seen.final_slot.is_some_and(|slot| seen.slot >= Some(slot));
    match seen.oldest {
        Some(oldest) if over && got_that_far => if oldest <= made_in { "expired" } else { "long_ago" },
        _ => "waiting",
    }
}

/// The newest transactions that name `address` or its `token_account`. Solana lists signatures alone,
/// so each one's contents are asked for in a second question, all together, and boiled down here: a
/// trade's own record is tens of kilobytes, and a phone needs the amount.
///
/// Solana's public servers take 2 to 6 seconds for each question. So the two lists are asked for at the
/// same time, and the contents are waited for no later than `by`: a row whose contents did not come says
/// when, and that it was not `read` (BUG-672).
pub(super) async fn history(url: &str, address: &str, token_account: Option<&str>, by: Instant) -> Result<Value, Trouble> {
    let listed = |named: String| async move {
        rpc(url, "getSignaturesForAddress", json!([named, { "limit": HISTORY_ROWS, "commitment": "confirmed" }])).await
    };
    let of_tokens = async {
        match token_account {
            Some(account) => listed(account.to_string()).await,
            None => Ok(Value::Null),
        }
    };
    let (of_wallet, of_tokens) = tokio::join!(listed(address.to_string()), of_tokens);
    let mut signatures: Vec<Value> = Vec::new();
    for some in [of_wallet?, of_tokens?] {
        for s in list(&some) {
            if !signatures.iter().any(|known| known["signature"] == s["signature"]) {
                signatures.push(s.clone());
            }
        }
    }
    signatures.sort_by_key(|s| std::cmp::Reverse(s["slot"].as_u64()));
    signatures.truncate(HISTORY_ROWS);
    if signatures.is_empty() {
        return Ok(json!([]));
    }
    let how = json!({ "encoding": "jsonParsed", "maxSupportedTransactionVersion": 255, "commitment": "confirmed" });
    let ask: Vec<Value> = signatures.iter().enumerate()
        .map(|(i, s)| json!({ "jsonrpc": "2.0", "id": i, "method": "getTransaction", "params": [s["signature"], how] }))
        .collect();
    // Without the contents (Solana slow or busy, or too old for it to hold) the rows still say when.
    let ask = Value::Array(ask);
    let contents: HashMap<u64, Value> = match tokio::time::timeout_at(by, post(url, "getTransaction", &ask)).await {
        Ok(Ok(Value::Array(all))) => all.into_iter().filter_map(|mut one| Some((one["id"].as_u64()?, part(&mut one, "result")))).collect(),
        _ => HashMap::new(),
    };
    Ok(signatures.iter().enumerate()
        .map(|(i, s)| {
            let read = contents.get(&(i as u64)).filter(|t| !t.is_null());
            json!({
                "signature": s["signature"], "time": s["blockTime"], "failed": !s["err"].is_null(),
                "read": read.is_some(), "moved": read.and_then(|t| moved(address, t)),
            })
        })
        .collect())
}

/// What one transaction moved for `address`: `units` below nothing is what left it, the network's
/// fee left out. A token before SOL, since moving a token moves a little SOL beside it. None when it
/// moved nothing for this wallet, or cannot be read.
fn moved(address: &str, transaction: &Value) -> Option<Value> {
    let meta = &transaction["meta"];
    let mut tokens: Vec<(&str, &str, i128, u64)> = Vec::new(); // mint, whose, change, decimals
    for (which, sign) in [("preTokenBalances", -1), ("postTokenBalances", 1)] {
        for t in list(&meta[which]) {
            let (Some(mint), Some(whose)) = (t["mint"].as_str(), t["owner"].as_str()) else { continue };
            let units = sign * t["uiTokenAmount"]["amount"].as_str()?.parse::<i128>().ok()?;
            match tokens.iter_mut().find(|k| k.0 == mint && k.1 == whose) {
                Some(known) => known.2 += units,
                None => tokens.push((mint, whose, units, t["uiTokenAmount"]["decimals"].as_u64()?)),
            }
        }
    }
    if let Some(&(mint, _, units, decimals)) = tokens.iter().find(|t| t.1 == address && t.2 != 0) {
        let other = tokens.iter().filter(|t| t.0 == mint && t.2.signum() == -units.signum()).max_by_key(|t| t.2.abs()).map(|t| t.1);
        return Some(json!({ "mint": mint, "units": units.to_string(), "decimals": decimals, "other": other }));
    }
    let keys: Vec<&str> = list(&transaction["transaction"]["message"]["accountKeys"]).filter_map(|k| k["pubkey"].as_str()).collect();
    let me = keys.iter().position(|k| *k == address)?;
    let change = |i: usize| -> Option<i128> {
        let fee = if i == 0 { meta["fee"].as_i64()? } else { 0 }; // the first account pays it
        Some(i128::from(meta["postBalances"][i].as_i64()?) - i128::from(meta["preBalances"][i].as_i64()?) + i128::from(fee))
    };
    let units = change(me).filter(|c| *c != 0)?;
    let other = (0..keys.len())
        .filter_map(|i| change(i).map(|c| (i, c)))
        .filter(|(_, c)| c.signum() == -units.signum())
        .max_by_key(|(_, c)| c.abs())
        .map(|(i, _)| keys[i]);
    Some(json!({ "mint": Value::Null, "units": units.to_string(), "decimals": 9, "other": other }))
}

fn is_address(text: &str) -> Result<(), Trouble> {
    let mut bytes = [0u8; 32];
    match bs58::decode(text).onto(&mut bytes) {
        Ok(32) => Ok(()),
        _ => Err(Trouble::Question("That is not a Solana address.")),
    }
}

/// Whether a transaction is a payment and nothing else: one signer, and each step one of SOL to an
/// address, a token to an account of the same token, or making that account for it.
fn payment(transaction: &str) -> Result<(), Trouble> {
    const NOT_ONE: Trouble = Trouble::Question("This server passes on plain payments only: SOL or a token, from one signer.");
    let bytes = base64::engine::general_purpose::STANDARD.decode(transaction).map_err(|_| NOT_ONE)?;
    if bytes.len() > LARGEST_TRANSACTION {
        return Err(NOT_ONE);
    }
    plain_steps(&bytes).filter(|plain| *plain).map(|_| ()).ok_or(NOT_ONE)
}

/// [`payment`]'s reading of the bytes; None when they run out. Every count in a plain payment is
/// under 128, where Solana writes it as one byte. A larger one is refused where it stands: Solana
/// would read two bytes there, and from then on something else than is read here.
fn plain_steps(bytes: &[u8]) -> Option<bool> {
    let mut rest = bytes;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (head, tail) = rest.split_at_checked(n)?;
        rest = tail;
        Some(head)
    };
    if take(1)? != [1] {
        return Some(false);
    }
    take(64)?; // the signature
    // A newer kind of transaction starts with a byte above 127 here.
    if take(3)?[0] != 1 {
        return Some(false);
    }
    let count = take(1)?[0];
    if count > 127 {
        return Some(false);
    }
    let keys: Vec<String> = (0..count).map(|_| take(32).map(|k| bs58::encode(k).into_string())).collect::<Option<_>>()?;
    take(32)?; // the blockhash
    let steps = take(1)?[0];
    if steps == 0 || steps > 127 {
        return Some(false);
    }
    for _ in 0..steps {
        let program = keys.get(usize::from(take(1)?[0]))?.as_str();
        // How many accounts and bytes each kind of step has, and how its bytes begin.
        let (accounts, size, begins): (u8, u8, &[u8]) = match program {
            SYSTEM_PROGRAM => (2, 12, &[2, 0, 0, 0]),
            TOKEN_PROGRAM => (4, 10, &[12]),
            TOKEN_ACCOUNT_PROGRAM => (6, 1, &[1]),
            _ => return Some(false),
        };
        if take(1)?[0] != accounts || take(accounts.into())?.iter().any(|a| *a >= count) {
            return Some(false);
        }
        if take(1)?[0] != size || !take(size.into())?.starts_with(begins) {
            return Some(false);
        }
    }
    Some(rest.is_empty())
}

pub(super) fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// One part of an answer, taken out of it; nothing when it has no such part.
fn part(v: &mut Value, name: &str) -> Value {
    v.get_mut(name).map(Value::take).unwrap_or_default()
}

/// One question to Solana: its `result`, or why there is none.
pub(super) async fn rpc(url: &str, method: &str, params: Value) -> Result<Value, Trouble> {
    let mut got = post(url, method, &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).await?;
    if let Some(error) = got.get("error") {
        let why = error["message"].as_str().unwrap_or("Solana gave no reason.").to_string();
        return Err(Trouble::Refused(error["code"].as_i64().unwrap_or(0), why));
    }
    Ok(part(&mut got, "result"))
}

/// Send `body` to Solana and read its answer, no longer than [`LARGEST_ANSWER`]. `method` is for the
/// log alone, which never names a wallet.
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
