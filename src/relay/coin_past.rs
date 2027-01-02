//! What a coin cost before this server read its trades (2027-01-01, docs/design/price-chart.md, rung 4): one price for each
//! hour of the last week and each day of the last year, from the newest back, a few at a time.
//!
//! HOW A PAST MOMENT IS FOUND. Blocks are numbered, and a number has a time (`getBlockTime`), so a few guesses lead to one that
//! was written down just before the moment. A place's list of transactions can be asked for from any transaction on, also
//! from one of somebody else's: the first of that block leads to the place's last trade before it. The block and what SOL
//! was worth then serve every coin and are looked up once (docs/reference/findings/2027-01-01-past-prices-of-a-coin.md).
//!
//! What came before that trade, and between two of these moments, is not known: the chart draws a line and no candles.
//!
//! READING TRADES COMES FIRST. This takes what they leave, never more than half of what may be asked in a day, and rests for
//! ten minutes when Solana's server does not answer: some keep no old blocks.

use humanity_protocol::coin_facts::{PastRead, Trading};
use humanity_protocol::coin_trades::{Listed, Said};
use serde_json::json;

use super::coin_check::{Solana, Trouble};
use super::coin_trades::{Reader, DAY};
use super::storage::coin_prices::Followed;
use super::storage::Storage;

/// A block no further than this from two and a half minutes before the moment will do, so none is later than it.
const NEAR: i64 = 150;
/// How many guesses a moment is worth. Two or three are usual.
const GUESSES: usize = 8;
/// Numbers in a row that may have no block.
const SKIPPED: i64 = 5;
/// Transactions tried for a trade. Others put money in, or took it out.
const TRIED: usize = 5;
const PAUSE: i64 = 600;

/// What was found of a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Then {
    /// When the block was written down, and what the coin cost in dollars.
    Price(i64, f64),
    NotKnown,
    /// Nothing had happened there yet.
    Before,
}

/// The next moment to look up, going back from `from`: the full hours of the last week, then the full days of the last year.
pub(super) fn next(from: i64, now: i64, rules: &PastRead) -> Option<i64> {
    let back = |step: i64, many: i64| Some((from - 1).div_euclid(step) * step).filter(|moment| *moment >= now - many * step);
    back(3_600, rules.hours).or_else(|| back(DAY, rules.days))
}

impl Reader {
    /// Go further back with the coins followed, the one looked at last first.
    pub(super) async fn past(&mut self, node: &Solana, db: &Storage, coins: &[Followed], now: i64) {
        let mut left = self.rules.past.a_round;
        for coin in coins {
            let Ok(trading) = serde_json::from_str::<Trading>(&coin.trading) else { continue };
            // It goes back from where its trades begin.
            let Ok(Some(since)) = db.coin_known_since(&coin.coin) else { continue };
            let mut from = coin.past_from.unwrap_or(since);
            while left > 0 && now >= self.rests_until && self.asked < self.rules.a_day / 2 {
                let Some(moment) = next(from, now, &self.rules.past) else { break };
                left -= 1;
                let (reached, price) = match self.then(node, db, &trading, moment, now).await {
                    Ok(Then::Price(at, price)) => (moment, Some((at, price))),
                    Ok(Then::NotKnown) => (moment, None),
                    Ok(Then::Before) => (0, None),
                    Err(why) => {
                        tracing::warn!("The past of a coin could not be read: {why:?}");
                        self.rests_until = now + PAUSE;
                        return;
                    }
                };
                if let Err(e) = db.keep_coin_past(&coin.coin, reached, price) {
                    tracing::error!("The past of a coin could not be kept: {e}");
                    return;
                }
                from = reached;
            }
        }
    }

    /// What the coin cost at a moment: its last trade before the block of that moment.
    pub(super) async fn then(&mut self, node: &Solana, db: &Storage, trading: &Trading, moment: i64, now: i64) -> Result<Then, Trouble> {
        let Some(block) = self.block(node, db, moment, now).await? else { return Ok(Then::NotKnown) };
        let before = self.list(node, &trading.at, json!({ "limit": 50, "before": block.signature })).await?;
        if before.is_empty() {
            return Ok(Then::Before);
        }
        for one in before.iter().filter(|t| t.good).take(TRIED) {
            if let Said::Trade(trade) = self.transaction(node, &one.signature, &trading.place).await? {
                let worth = self.sol(node, db, trading, &block).await?;
                return Ok(worth.map_or(Then::NotKnown, |worth| Then::Price(block.at, trade.price * worth)));
            }
        }
        Ok(Then::NotKnown)
    }

    /// The first transaction of a block written down in the five minutes before `moment`, looked for once for every coin.
    async fn block(&mut self, node: &Solana, db: &Storage, moment: i64, now: i64) -> Result<Option<Listed>, Trouble> {
        let trouble = |e: rusqlite::Error| Trouble::Unreachable(format!("this server's own database: {e}"));
        if let Some((at, signature)) = db.past_block(moment).map_err(trouble)? {
            return Ok(Some(Listed { signature, at, good: true }));
        }
        let wanted = moment - NEAR;
        // From the nearest block known, as fast as blocks were written there. How long one takes has changed over the years.
        let known = db.past_blocks_near(wanted).map_err(trouble)?;
        let mut near = match known.first() {
            Some(one) => *one,
            None => (self.ask(node, "getSlot", json!([])).await?.as_i64().ok_or_else(|| Trouble::Unreachable("a number that could not be read".into()))?, now),
        };
        let mut pace = known.get(1).map_or(0.4, |other| pace(near, *other));
        for _ in 0..GUESSES {
            let guess = near.0 - ((near.1 - wanted) as f64 / pace).round() as i64;
            let got = self.block_time(node, guess.max(1)).await?;
            if (got.1 - wanted).abs() <= NEAR {
                let how = json!({ "encoding": "json", "transactionDetails": "signatures", "rewards": false, "commitment": "finalized", "maxSupportedTransactionVersion": 1 });
                let block = self.ask(node, "getBlock", json!([got.0, how])).await?;
                let Some(signature) = block["signatures"][0].as_str() else { return Ok(None) };
                db.keep_past_block(moment, got, signature).map_err(trouble)?;
                return Ok(Some(Listed { signature: signature.into(), at: got.1, good: true }));
            }
            if got.0 != near.0 {
                pace = self::pace(near, got);
            }
            near = got;
        }
        Ok(None)
    }

    /// When the block of this number was written down, or the next one there is: some numbers have none.
    async fn block_time(&mut self, node: &Solana, number: i64) -> Result<(i64, i64), Trouble> {
        let mut last = Trouble::Unreachable("no block was there".into());
        for number in number..number + SKIPPED {
            match self.ask(node, "getBlockTime", json!([number])).await {
                Ok(time) => {
                    if let Some(time) = time.as_i64() {
                        return Ok((number, time));
                    }
                }
                Err(Trouble::Refused(why)) => last = Trouble::Refused(why),
                Err(why) => return Err(why),
            }
        }
        Err(last)
    }
}

/// How many seconds a block took between two of them, within what can be.
fn pace(one: (i64, i64), other: (i64, i64)) -> f64 {
    ((one.1 - other.1) as f64 / (one.0 - other.0) as f64).clamp(0.02, 5.0)
}

#[cfg(test)]
#[path = "coin_past_tests.rs"]
mod tests;
