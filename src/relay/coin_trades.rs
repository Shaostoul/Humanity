//! Old prices of coins, read from Solana itself (2027-01-01, docs/design/price-chart.md, rung 2). The operator: "Can we show a
//! chart? Can we add the chart? People really seem to like the candles and stuff."
//!
//! WHERE THEY COME FROM. Once a minute, for each coin somebody is looking at, this server asks Solana for the transactions of
//! the place it trades since the last time and reads each: a trade is what the place's two accounts gained and lost
//! (`humanity_protocol::coin_trades`). So the candles are true ones, and after a pause nothing is missing, because the list
//! is still there. Dollars come the same way, from a large pool of SOL against USDC, as they were at that time.
//!
//! WHO LEARNS WHAT. Solana sees this server's address and never a reader's. This server writes down which coins were looked at,
//! and never by whom (storage/coin_prices.rs). Every coin is read by the same rules.
//!
//! ONLY WITH A SOLANA SERVER OF THE OWNER'S OWN (`SOLANA_RPC_URL`): the free public ones refuse after about ten questions.
//! Without it there are no old prices here, and the answer says so. How much is asked is the row `trades` of
//! data/coins/known_programs.json, made for a free plan.
//!
//! NEVER GUESSED. Where more was traded than that allows, one price is kept and the stretch stays unknown; so does one in
//! which a transaction could not be read.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::Json;
use humanity_protocol::candles;
use humanity_protocol::coin_facts::{Trading, TradesRead};
use humanity_protocol::coin_trades::{add, know, listed, reading, said, Listed, Place, Reading, Said, KEPT_STEP};
use serde::Deserialize;
use serde_json::{json, Value};

use super::coin_check::{self, Solana, Trouble};
use super::relay::RelayState;
use super::storage::coin_prices::{Added, Followed};
use super::storage::Storage;

/// How often the coins followed are gone through.
const ROUND: Duration = Duration::from_secs(20);
/// A coin somebody looked at in the last ten minutes is read once a minute, any other four times an hour: its list waits.
const LOOKED_AT: i64 = 600;
const OFTEN: i64 = 60;
const SELDOM: i64 = 900;
/// The newest transactions may still come in another order.
const SETTLED: i64 = 10;
/// How long a transaction that is listed may take to be there. After that its moment is not known, and the reading goes on.
const COMES_BY: i64 = 600;
/// Solana's own limit for one list, and how long one may become before it is given up.
const A_PAGE: usize = 1_000;
const MOST_LISTED: usize = 10 * A_PAGE;
/// Single prices no further apart than this are joined by a line.
const APART: i64 = 2 * 3_600;
pub(super) const DAY: i64 = 86_400;
/// And where a look goes back further than a week, for which one price a day is looked up (coin_past.rs).
const DAYS_APART: i64 = DAY + 2 * 3_600;

/// Read the trades of the coins people look at, for as long as the server runs.
pub async fn run(state: Arc<RelayState>) {
    let Some(rules) = coin_check::known_programs().trades.clone().filter(|_| state.solana.owners_own().is_some()) else { return };
    let mut reader = Reader { rules, day: 0, asked: 0, rests_until: 0 };
    let mut every = tokio::time::interval(ROUND);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        every.tick().await;
        reader.round(&state.solana, &state.db, now()).await;
    }
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64)
}

/// Whether it is this coin's turn.
fn due(coin: &Followed, now: i64) -> bool {
    let wait = if now - coin.looked_at < LOOKED_AT { OFTEN } else { SELDOM };
    now - coin.asked_at >= wait
}

/// What reads the trades, and how often it asked today.
pub(super) struct Reader {
    pub rules: TradesRead,
    /// The day, counted from 1970, and the questions of that day.
    pub day: i64,
    pub asked: u32,
    /// Until when no past is looked up, after Solana's server did not answer.
    pub rests_until: i64,
}

impl Reader {
    pub async fn round(&mut self, node: &Solana, db: &Storage, now: i64) {
        if self.day != now.div_euclid(DAY) {
            (self.day, self.asked) = (now.div_euclid(DAY), 0);
        }
        if self.asked >= self.rules.a_day {
            return;
        }
        let coins = db.followed_coins().unwrap_or_else(|e| {
            tracing::error!("The coins followed could not be read: {e}");
            Vec::new()
        });
        for coin in coins.iter().filter(|coin| due(coin, now)) {
            let mut added = Added::default();
            // What came before the trouble is kept: the next round goes on after it.
            if let Err(why) = self.read(node, db, coin, now, &mut added).await {
                tracing::warn!("The trades of a coin could not all be read: {why:?}");
            }
            if let Err(e) = db.keep_coin_reading(&coin.coin, now, &added) {
                tracing::error!("The prices of a coin could not be kept: {e}");
            }
        }
        self.past(node, db, &coins, now).await;
    }

    /// One question to Solana, in its turn.
    pub(super) async fn ask(&mut self, node: &Solana, method: &str, params: Value) -> Result<Value, Trouble> {
        let url = node.owners_own().filter(|_| self.asked < self.rules.a_day).ok_or_else(|| Trouble::Unreachable("as much as the data file allows was asked today".into()))?;
        self.asked += 1;
        tokio::time::sleep(Duration::from_secs_f64(1.0 / self.rules.a_second.max(0.1))).await;
        coin_check::rpc(url, method, params).await
    }

    /// The transactions at an address, the newest first, from `with` on.
    pub(super) async fn list(&mut self, node: &Solana, at: &str, mut with: Value) -> Result<Vec<Listed>, Trouble> {
        with["commitment"] = "confirmed".into();
        let answer = self.ask(node, "getSignaturesForAddress", json!([at, with])).await?;
        listed(&answer).ok_or_else(|| Trouble::Unreachable("a list that could not be read".into()))
    }

    pub(super) async fn transaction(&mut self, node: &Solana, signature: &str, place: &Place) -> Result<Said, Trouble> {
        let how = json!({ "encoding": "json", "commitment": "confirmed", "maxSupportedTransactionVersion": 1 });
        Ok(said(&self.ask(node, "getTransaction", json!([signature, how])).await?, place))
    }

    /// Everything since the last time, or as much as may be asked about in one round when there was none.
    async fn read(&mut self, node: &Solana, db: &Storage, coin: &Followed, now: i64, added: &mut Added) -> Result<(), Trouble> {
        let Ok(trading) = serde_json::from_str::<Trading>(&coin.trading) else { return Ok(()) };
        let most = self.rules.a_round;
        let mut list = self.list(node, &trading.at, match &coin.newest {
            Some(newest) => json!({ "limit": A_PAGE, "until": newest }),
            None => json!({ "limit": A_PAGE }),
        }).await?;
        // A full page: there are more, back to where the last reading ended.
        let mut whole = true;
        while let (Some(newest), true) = (&coin.newest, !list.is_empty() && list.len() % A_PAGE == 0) {
            if list.len() >= MOST_LISTED || list.iter().filter(|t| t.good).count() > most {
                whole = false;
                break;
            }
            let more = self.list(node, &trading.at, json!({ "limit": A_PAGE, "until": newest, "before": list[list.len() - 1].signature })).await?;
            if more.is_empty() {
                break;
            }
            list.extend(more);
        }
        let last = list.first().map(|t| t.signature.clone());
        if coin.newest.is_none() {
            list = list.into_iter().filter(|t| t.good).take(most).collect();
        }
        let trades = match reading(&list, most) {
            Reading::Every(trades) if whole => trades,
            // Thousands of transactions, and hardly one that went through: of this stretch nothing is told.
            Reading::Every(_) => {
                (added.newest, added.read_to) = (last, Some(now - SETTLED));
                return Ok(());
            }
            Reading::Newest(one) => {
                if let (Said::Trade(trade), Some(worth)) = (self.transaction(node, &one.signature, &trading.place).await?, self.sol(node, db, &trading, &one).await?) {
                    added.prices.push((one.at, trade.price * worth));
                }
                (added.newest, added.read_to) = (last, Some(now - SETTLED));
                return Ok(());
            }
        };
        let trouble = |e: rusqlite::Error| Trouble::Unreachable(format!("this server's own database: {e}"));
        added.candles.extend(db.newest_candle(&coin.coin).map_err(trouble)?);
        let mut from = coin.read_to.or(trades.first().map(|t| t.at)).unwrap_or(now - SETTLED);
        for one in &trades {
            let read = match self.transaction(node, &one.signature, &trading.place).await? {
                Said::Trade(trade) => match self.sol(node, db, &trading, one).await? {
                    Some(worth) => {
                        add(&mut added.candles, one.at, trade.price * worth, trade.sol * worth);
                        true
                    }
                    None => false,
                },
                Said::NoTrade => true,
                Said::NotRead => false,
            };
            if !read && now - one.at < COMES_BY {
                return Ok(());
            }
            if read {
                know(&mut added.known, from, one.at);
            } else {
                // Everything up to it is known, and everything after it. What happened in it is not.
                know(&mut added.known, from, one.at - 1);
                from = one.at + 1;
            }
            (added.newest, added.read_to) = (Some(one.signature.clone()), Some(one.at.max(from)));
        }
        let to = (now - SETTLED).max(from);
        know(&mut added.known, from, to);
        added.read_to = Some(to);
        added.newest = last.or(added.newest.take());
        Ok(())
    }

    /// What one SOL was worth when this transaction was written down: the last trade before it in the pool dollars come from.
    /// None where none of the few before it can be read.
    pub(super) async fn sol(&mut self, node: &Solana, db: &Storage, trading: &Trading, then: &Listed) -> Result<Option<f64>, Trouble> {
        let slot = then.at.div_euclid(KEPT_STEP) * KEPT_STEP;
        if let Ok(Some(worth)) = db.sol_dollars(slot) {
            return Ok(Some(worth));
        }
        let Some(pool) = &trading.dollars else { return Ok(None) };
        let before = self.list(node, &pool.coins, json!({ "limit": 10, "before": then.signature })).await?;
        for one in before.iter().filter(|t| t.good) {
            if let Said::Trade(trade) = self.transaction(node, &one.signature, pool).await? {
                if let Err(e) = db.keep_sol_dollars(slot, trade.price) {
                    tracing::error!("What SOL was worth could not be kept: {e}");
                }
                return Ok(Some(trade.price));
            }
        }
        Ok(None)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    address: String,
    /// How many seconds back, 0 for everything, and how long a candle is to be.
    range: i64,
    step: i64,
}

/// `POST /api/v2/coin/prices`: `{"address": "...", "range": 604800, "step": 3600}`, answered
/// `{"result": {"series": <candles::Series>, "since": <the first moment known>, "each": <from when its trades were read, or null>,
/// "coins": <how many there are>}}`, or `{"result": {"why": "..."}}`:
/// `no_server` (the owner named no Solana server), `no_price` (nowhere known here to read one), `full` (as many coins are followed
/// as this server can) and `reading` (the first trades are being read).
pub async fn answer(State(state): State<Arc<RelayState>>, Json(asked): Json<Asked>) -> Response {
    let told = |result: Value| Json(json!({ "result": result })).into_response();
    let Some(rules) = coin_check::known_programs().trades.as_ref().filter(|_| state.solana.owners_own().is_some()) else {
        return told(json!({ "why": "no_server" }));
    };
    if !candles::RANGES.contains(&asked.range) || !candles::STEPS.contains(&asked.step) {
        return Trouble::Question("This server has no such stretch or step of time.").into_response();
    }
    let trading = match coin_check::told(&state.solana, &asked.address).await {
        Ok(read) => read.trading,
        Err(trouble) => return trouble.into_response(),
    };
    let Some(trading) = trading else { return told(json!({ "why": "no_price" })) };
    match prices(&state.db, rules, &asked, &trading, now()) {
        Ok(result) => told(result),
        Err(e) => {
            tracing::error!("The prices of a coin could not be read: {e}");
            Trouble::Unreachable("This server could not read what it keeps.".into()).into_response()
        }
    }
}

fn prices(db: &Storage, rules: &TradesRead, asked: &Asked, trading: &Trading, now: i64) -> rusqlite::Result<Value> {
    // The address is a coin's by now, so what is written down is no more than that.
    let coin = asked.address.trim();
    if !db.look_at_coin(coin, &serde_json::to_string(trading).unwrap_or_default(), now, rules.coins, rules.days * DAY)? {
        return Ok(json!({ "why": "full" }));
    }
    let Some(since) = db.coin_known_since(coin)? else { return Ok(json!({ "why": "reading" })) };
    let age = (now - since).max(0);
    let step = if candles::offered(asked.step, asked.range, age) { asked.step } else { candles::fitting(asked.range, age) };
    let from = if asked.range == 0 { since } else { (now - asked.range).max(since) };
    let long = now - from;
    let mut series = db.coin_series(coin, from.div_euclid(step) * step, if long > 7 * DAY + 3_600 { DAYS_APART } else { APART })?.gathered(step);
    // No more single prices than the chart has room for.
    let mut last = i64::MIN;
    series.prices.retain(|(at, _)| {
        let keeps = at.saturating_sub(last) >= long / 400;
        if keeps {
            last = *at;
        }
        keeps
    });
    Ok(json!({ "series": series, "since": since, "each": db.coin_read_since(coin)?, "coins": trading.coins }))
}

#[cfg(test)]
#[path = "coin_trades_tests.rs"]
pub(super) mod tests;
