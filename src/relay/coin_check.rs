//! The Wallet's coin checker, the part that asks Solana (2026-12-22, step 4 of
//! docs/design/money-page.md; docs/design/wallet.md, "Checking a coin").
//!
//! A person names any coin; this server asks Solana for the accounts that say who can change it, and
//! `humanity_protocol::coin_facts` reads them. It asks for nothing that depends on who is asking, so
//! everybody gets the same answer, and like every other question here it is neither logged nor kept
//! beyond the minute below. What Solana does not answer is handed on as not known.
//!
//! **What one check costs:** three questions about accounts at the most, and one about the largest
//! accounts, which is only asked where the server's owner named a Solana server of their own
//! (`SOLANA_RPC_URL`): Solana's free public ones refuse it to everybody. Two checks are with Solana at
//! a time (`Places`), and a whole answer is kept for a minute, so a coin that many people look up at
//! once is asked about once.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use humanity_core::reuse;
use humanity_protocol::coin_facts::{self, Account, Check, Key, KnownPrograms, Largest, Report, Seen};
use serde_json::{json, Value};
use tokio::time::{timeout_at, Instant};

use super::api_v2_solana::{list, rpc, Node, Trouble, MOST_ACCOUNTS};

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

/// The reports of the last minute, by coin.
// reuse: site: a coin's report is kept for a minute; with the switch off every check asks Solana again.
#[derive(Debug, Default)]
pub(super) struct Kept(Mutex<HashMap<Key, (Instant, Value)>>);

/// Whether a report from `then` may still be told at `now`.
pub(super) fn still_told(then: Instant, now: Instant, reuse: bool) -> bool {
    reuse && now.duration_since(then) < KEPT_FOR
}

impl Kept {
    fn of(&self, coin: &Key) -> Option<Value> {
        let kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.get(coin).filter(|(then, _)| still_told(*then, Instant::now(), reuse::enabled())).map(|(_, report)| report.clone())
    }

    fn keep(&self, coin: Key, report: &Value) {
        if !reuse::enabled() {
            return;
        }
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|_, (then, _)| still_told(*then, Instant::now(), true));
        if kept.len() < MOST_KEPT {
            kept.insert(coin, (Instant::now(), report.clone()));
        }
    }
}

/// The launch sites and trading pools known by name: the server's own data/coins/known_programs.json,
/// or the copy built in when it has none that reads. Read at the first check.
fn known_programs() -> &'static KnownPrograms {
    static KNOWN: OnceLock<KnownPrograms> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let path = humanity_core::storage::data_dir().join("coins").join("known_programs.json");
        let from_disk = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| KnownPrograms::parse(&text));
        from_disk.unwrap_or_else(|why| {
            humanity_core::embedded_data::note_builtin_copy("coins/known_programs.json", why);
            KnownPrograms::parse(coin_facts::BUILT_IN).unwrap_or_else(|e| {
                tracing::error!("The built-in coins/known_programs.json does not parse ({e}); coins are checked without it");
                KnownPrograms::default()
            })
        })
    })
}

/// What Solana says about the coin at `address`, as the report both apps draw. Called with a place held.
pub(super) async fn check(node: &Node, address: &str) -> Result<Value, Trouble> {
    let coin = coin_facts::key(address).ok_or(Trouble::Question("That is not a Solana address."))?;
    if let Some(kept) = node.coins.of(&coin) {
        return Ok(kept);
    }
    let report = read(node, coin).await?;
    let told = serde_json::to_value(&report).map_err(|e| Trouble::Unreachable(e.to_string()))?;
    // One with a gap is asked for again by the next person.
    if report.whole {
        node.coins.keep(coin, &told);
    }
    Ok(told)
}

async fn read(node: &Node, coin: Key) -> Result<Report, Trouble> {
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
    check.report(read_at).ok_or_else(|| Trouble::Unreachable(NO_ANSWER.into()))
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
async fn largest(node: &Node, coin: &Key) -> Largest {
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
