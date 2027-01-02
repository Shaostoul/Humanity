//! What the blockchain tells of a coin's trades (docs/design/price-chart.md, rung 2): how a server that asks Solana once a
//! minute gets true candles out of it. Where old prices come from, and why not from a price service:
//! docs/reference/findings/2027-01-01-past-prices-of-a-coin.md.
//!
//! A place where a coin trades holds two accounts, its coins and its SOL. A transaction says what each held before and
//! after, and the two changes are the trade: coins out and SOL in is somebody who bought. That is so for every place,
//! whatever program runs it. Where both change the same way, somebody put money in or took it out, which is no trade.
//! Where somebody bought and sold at once, the two changes are what was left over and say nothing about the price: then the
//! price is the one the place itself had afterwards, what it counts as SOL for what it counts as coins.
//!
//! Nothing here asks anybody: the server hands the answers in (`src/relay/coin_trades.rs` (planned)). Who traded is never read.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::candles::Candle;

/// How long the candles a server keeps are. The longer ones are put together from these.
pub const KEPT_STEP: i64 = crate::candles::STEPS[0];
/// A price outside this comes of a wrong reading.
const READABLE: std::ops::RangeInclusive<f64> = 1e-15..=1e12;
/// How many units one SOL is divided into.
const LAMPORTS: f64 = 1e9;

/// One transaction in a place's list (`getSignaturesForAddress`), which goes from the newest to the oldest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub signature: String,
    /// When it was written down, Unix seconds.
    pub at: i64,
    /// Whether it went through. One that did not changed nothing.
    pub good: bool,
}

/// The list as Solana wrote it. None when any of it cannot be read: a list with a hole would hide a trade.
pub fn listed(answer: &Value) -> Option<Vec<Listed>> {
    answer
        .as_array()?
        .iter()
        .map(|t| Some(Listed { signature: t["signature"].as_str()?.to_string(), at: t["blockTime"].as_i64()?, good: t.get("err")?.is_null() }))
        .collect()
}

/// A place where a coin trades against SOL, by the addresses of the two accounts it holds. The pool that says what SOL is
/// worth is one too: there the coin is SOL, and it is paid for with dollars.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub coins: String,
    pub sol: String,
    /// Whether the SOL lies in the account itself (Pump.fun's first sale), and not in a token account of it (a pool).
    pub itself: bool,
    /// The coins and the SOL it counts beyond those that are there when it works out its price.
    pub more: (f64, f64),
}

/// One trade: what a coin cost and how much SOL was paid, never by whom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trade {
    /// SOL for one coin.
    pub price: f64,
    pub sol: f64,
}

/// What came of reading one transaction (`getTransaction`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Said {
    Trade(Trade),
    /// Read to its end, and no trade here.
    NoTrade,
    /// Not there, or not written as it should be: what it was is not known.
    NotRead,
}

/// What a transaction did at a place.
pub fn said(transaction: &Value, place: &Place) -> Said {
    read(transaction, place).unwrap_or(Said::NotRead)
}

fn read(transaction: &Value, place: &Place) -> Option<Said> {
    let meta = transaction.get("meta").filter(|m| m.is_object())?;
    if !meta.get("err")?.is_null() {
        return Some(Said::NoTrade);
    }
    // Its accounts are numbered: those it names itself, then those it takes from tables kept on the blockchain.
    let tables = [&meta["loadedAddresses"]["writable"], &meta["loadedAddresses"]["readonly"]];
    let named = transaction["transaction"]["message"]["accountKeys"].as_array()?;
    let accounts: Vec<&str> = named.iter().chain(tables.into_iter().filter_map(Value::as_array).flatten()).map(Value::as_str).collect::<Option<_>>()?;
    let number = |address: &str| accounts.iter().position(|a| *a == address);
    // A transaction that does not touch both of them traded nothing here.
    let (Some(coins), Some(sol)) = (number(&place.coins), number(&place.sol)) else { return Some(Said::NoTrade) };
    let coins = tokens(meta, coins)?;
    let sol = if place.itself {
        let held = |list: &str| Some(meta[list][sol].as_u64()? as f64 / LAMPORTS);
        (held("preBalances")?, held("postBalances")?)
    } else {
        tokens(meta, sol)?
    };
    let (got, paid) = (coins.1 - coins.0, sol.1 - sol.0);
    if got * paid >= 0.0 {
        return Some(Said::NoTrade);
    }
    // What the place asked for one coin before, and after.
    let asks = |coins: f64, sol: f64| (sol + place.more.1) / (coins + place.more.0);
    let (before, after) = (asks(coins.0, sol.0), asks(coins.1, sol.1));
    let ratio = (paid / got).abs();
    let price = if (before.min(after) * 0.9..=before.max(after) * 1.1).contains(&ratio) { ratio } else { after };
    Some(if READABLE.contains(&price) { Said::Trade(Trade { price, sol: paid.abs() }) } else { Said::NoTrade })
}

/// What a token account held before and after. One that is not listed was empty then.
fn tokens(meta: &Value, account: usize) -> Option<(f64, f64)> {
    let held = |list: &Value| -> Option<f64> {
        let Some(balance) = list.as_array()?.iter().find(|b| b["accountIndex"].as_u64() == Some(account as u64)) else { return Some(0.0) };
        let amount = &balance["uiTokenAmount"];
        // The amount in the smallest units is a text: a number in JSON would lose the last digits of a large one.
        Some(amount["amount"].as_str()?.parse::<u64>().ok()? as f64 / 10f64.powi(i32::try_from(amount["decimals"].as_u64()?).ok()?))
    };
    Some((held(&meta["preTokenBalances"])?, held(&meta["postTokenBalances"])?))
}

/// Put a trade into the candles kept, at `price` and worth `traded`. The trades come in the order they were written down.
pub fn add(candles: &mut Vec<Candle>, at: i64, price: f64, traded: f64) {
    let start = at.div_euclid(KEPT_STEP) * KEPT_STEP;
    match candles.last_mut() {
        Some(c) if c.at == start => {
            (c.high, c.low, c.close) = (c.high.max(price), c.low.min(price), price);
            c.traded = c.traded.map(|sum| sum + traded);
        }
        _ => candles.push(Candle { at: start, open: price, high: price, low: price, close: price, traded: Some(traded) }),
    }
}

/// Write down that every trade between two moments was read: one stretch with the last one where they touch.
pub fn know(known: &mut Vec<(i64, i64)>, from: i64, to: i64) {
    if to <= from {
        return;
    }
    match known.last_mut() {
        Some(last) if from <= last.1 => last.1 = last.1.max(to),
        _ => known.push((from, to)),
    }
}

/// What to read of a list, and whether that is every trade there was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    /// Each of them, the oldest first.
    Every(Vec<Listed>),
    /// More than a server may ask about: the newest alone, for the price it ended at.
    Newest(Listed),
}

/// What to read of the transactions since the last time, where `most` may be asked about.
pub fn reading(list: &[Listed], most: usize) -> Reading {
    let good: Vec<&Listed> = list.iter().filter(|t| t.good).collect();
    match good.first() {
        Some(newest) if good.len() > most => Reading::Newest((*newest).clone()),
        _ => Reading::Every(good.into_iter().rev().cloned().collect()),
    }
}

#[cfg(test)]
#[path = "coin_trades_tests.rs"]
mod tests;
