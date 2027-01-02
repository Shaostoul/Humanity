//! What coins traded for, as this server read it from Solana (docs/design/price-chart.md, rung 2): candles of five
//! minutes, the stretches every trade of which was read, and single prices where there were too many trades to read.
//!
//! Six tables (created in storage/mod.rs). `coin_followed` holds the coins whose trades are read, with when somebody last
//! looked at each, and never who: nothing here says that a person asked. A coin nobody looked at for the days its data file
//! names goes, with everything kept of it, so the tables stay as small as the number of coins a server follows.
//! `sol_dollars` says what one SOL was worth, and `past_blocks` which block was written down just before a moment of the past
//! (relay/coin_past.rs), both for every coin alike.

use humanity_protocol::candles::{Candle, Series};
use humanity_protocol::coin_trades::KEPT_STEP;
use rusqlite::{params, OptionalExtension};

use super::Storage;

/// The tables. Each key stands over columns of its own CREATE TABLE (BUG-046).
pub(super) const TABLES: &str = "
    CREATE TABLE IF NOT EXISTS coin_followed (
        coin      TEXT    PRIMARY KEY,
        trading   TEXT    NOT NULL,
        looked_at INTEGER NOT NULL,
        asked_at  INTEGER NOT NULL,
        newest    TEXT,
        read_to   INTEGER,
        past_from INTEGER
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS coin_candles (
        coin TEXT NOT NULL, at INTEGER NOT NULL,
        open REAL NOT NULL, high REAL NOT NULL, low REAL NOT NULL, close REAL NOT NULL, traded REAL,
        PRIMARY KEY (coin, at)
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS coin_known (coin TEXT NOT NULL, from_at INTEGER NOT NULL, to_at INTEGER NOT NULL, PRIMARY KEY (coin, from_at)) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS coin_prices (coin TEXT NOT NULL, at INTEGER NOT NULL, price REAL NOT NULL, PRIMARY KEY (coin, at)) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS sol_dollars (at INTEGER PRIMARY KEY, price REAL NOT NULL);
    CREATE TABLE IF NOT EXISTS past_blocks (moment INTEGER PRIMARY KEY, number INTEGER NOT NULL, at INTEGER NOT NULL, signature TEXT NOT NULL);
";
/// Everything kept of one coin.
const OF_A_COIN: [&str; 4] = ["coin_followed", "coin_candles", "coin_known", "coin_prices"];

/// A coin whose trades this server reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Followed {
    pub coin: String,
    /// Where it trades, as `coin_facts::Trading` in JSON.
    pub trading: String,
    /// When somebody last looked at it, and when Solana was last asked about it. Unix seconds.
    pub looked_at: i64,
    pub asked_at: i64,
    /// The newest transaction read, and until when everything is.
    pub newest: Option<String>,
    pub read_to: Option<i64>,
    /// How far back single prices were looked up (coin_past.rs); 0 when its first day was reached.
    pub past_from: Option<i64>,
}

/// What one reading adds to what is kept of a coin.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Added {
    /// Whole candles: one that was there is written over.
    pub candles: Vec<Candle>,
    pub known: Vec<(i64, i64)>,
    pub prices: Vec<(i64, f64)>,
    pub newest: Option<String>,
    pub read_to: Option<i64>,
}

impl Storage {
    /// Somebody looked at `coin`, which trades where `trading` says. `most` coins are followed at once, each for `keep`
    /// seconds after the last look; with all places taken a new one waits until one is free. Returns whether it is followed.
    pub fn look_at_coin(&self, coin: &str, trading: &str, now: i64, most: usize, keep: i64) -> rusqlite::Result<bool> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let old: Vec<String> = tx
                .prepare("SELECT coin FROM coin_followed WHERE looked_at < ?1")?
                .query_map(params![now - keep], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            for (gone, table) in old.iter().flat_map(|gone| OF_A_COIN.map(|table| (gone, table))) {
                tx.execute(&format!("DELETE FROM {table} WHERE coin = ?1"), params![gone])?;
            }
            let there = tx.execute("UPDATE coin_followed SET looked_at = ?2, trading = ?3 WHERE coin = ?1", params![coin, now, trading])? > 0;
            let taken: i64 = tx.query_row("SELECT COUNT(*) FROM coin_followed", [], |r| r.get(0))?;
            let follows = there || taken < most as i64;
            if follows && !there {
                tx.execute("INSERT INTO coin_followed (coin, trading, looked_at, asked_at) VALUES (?1, ?2, ?3, 0)", params![coin, trading, now])?;
            }
            tx.commit()?;
            Ok(follows)
        })
    }

    /// The coins followed, the one looked at last first.
    pub fn followed_coins(&self) -> rusqlite::Result<Vec<Followed>> {
        self.with_conn(|conn| {
            conn.prepare("SELECT coin, trading, looked_at, asked_at, newest, read_to, past_from FROM coin_followed ORDER BY looked_at DESC, coin")?
                .query_map([], |r| {
                    Ok(Followed { coin: r.get(0)?, trading: r.get(1)?, looked_at: r.get(2)?, asked_at: r.get(3)?, newest: r.get(4)?, read_to: r.get(5)?, past_from: r.get(6)? })
                })?
                .collect()
        })
    }

    /// The newest candle kept of a coin, which the next trade may belong to.
    pub fn newest_candle(&self, coin: &str) -> rusqlite::Result<Option<Candle>> {
        self.with_conn(|conn| conn.query_row("SELECT at, open, high, low, close, traded FROM coin_candles WHERE coin = ?1 ORDER BY at DESC LIMIT 1", params![coin], candle).optional())
    }

    /// Keep what a reading at `now` added, all of it or nothing: a candle without the place the next reading starts from
    /// would be counted twice. A coin that went meanwhile stays gone.
    pub fn keep_coin_reading(&self, coin: &str, now: i64, added: &Added) -> rusqlite::Result<()> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let there = tx.execute(
                "UPDATE coin_followed SET asked_at = ?2, newest = COALESCE(?3, newest), read_to = COALESCE(?4, read_to) WHERE coin = ?1",
                params![coin, now, added.newest, added.read_to],
            )?;
            if there == 0 {
                return Ok(());
            }
            for c in &added.candles {
                tx.execute(
                    "INSERT OR REPLACE INTO coin_candles (coin, at, open, high, low, close, traded) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![coin, c.at, c.open, c.high, c.low, c.close, c.traded],
                )?;
            }
            for (from, to) in &added.known {
                // One row with the stretch it goes on from.
                if tx.execute("UPDATE coin_known SET to_at = MAX(to_at, ?3) WHERE coin = ?1 AND from_at <= ?2 AND to_at >= ?2", params![coin, from, to])? == 0 {
                    tx.execute("INSERT OR REPLACE INTO coin_known (coin, from_at, to_at) VALUES (?1, ?2, ?3)", params![coin, from, to])?;
                }
            }
            for (at, price) in &added.prices {
                tx.execute("INSERT OR REPLACE INTO coin_prices (coin, at, price) VALUES (?1, ?2, ?3)", params![coin, at, price])?;
            }
            tx.commit()
        })
    }

    /// Everything kept of a coin from a moment on, single prices joined by a line where they lie no further than `apart` from
    /// each other.
    pub fn coin_series(&self, coin: &str, from: i64, apart: i64) -> rusqlite::Result<Series> {
        self.with_conn(|conn| {
            let candles = conn
                .prepare("SELECT at, open, high, low, close, traded FROM coin_candles WHERE coin = ?1 AND at >= ?2 ORDER BY at")?
                .query_map(params![coin, from], candle)?
                .collect::<Result<_, _>>()?;
            let known = conn
                .prepare("SELECT MAX(from_at, ?2), to_at FROM coin_known WHERE coin = ?1 AND to_at > ?2 ORDER BY from_at")?
                .query_map(params![coin, from], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?;
            let prices = conn
                .prepare("SELECT at, price FROM coin_prices WHERE coin = ?1 AND at >= ?2 ORDER BY at")?
                .query_map(params![coin, from], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?;
            Ok(Series { step: KEPT_STEP, candles, known, prices, apart })
        })
    }

    /// The first moment anything is known of a coin.
    pub fn coin_known_since(&self, coin: &str) -> rusqlite::Result<Option<i64>> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT MIN(at) FROM (SELECT MIN(from_at) AS at FROM coin_known WHERE coin = ?1 UNION ALL SELECT MIN(at) FROM coin_prices WHERE coin = ?1)",
                params![coin],
                |r| r.get(0),
            )
        })
    }

    /// The first moment from which its trades were read.
    pub fn coin_read_since(&self, coin: &str) -> rusqlite::Result<Option<i64>> {
        self.with_conn(|conn| conn.query_row("SELECT MIN(from_at) FROM coin_known WHERE coin = ?1", params![coin], |r| r.get(0)))
    }

    /// Keep that the past of a coin was looked up back to `from`, and the price found there. A coin that went meanwhile stays
    /// gone.
    pub fn keep_coin_past(&self, coin: &str, from: i64, price: Option<(i64, f64)>) -> rusqlite::Result<()> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            let there = tx.execute("UPDATE coin_followed SET past_from = ?2 WHERE coin = ?1", params![coin, from])? > 0;
            if let Some((at, price)) = price.filter(|_| there) {
                tx.execute("INSERT OR REPLACE INTO coin_prices (coin, at, price) VALUES (?1, ?2, ?3)", params![coin, at, price])?;
            }
            tx.commit()
        })
    }

    /// The block found for a moment: when it was written down, and its first transaction.
    pub fn past_block(&self, moment: i64) -> rusqlite::Result<Option<(i64, String)>> {
        self.with_conn(|conn| conn.query_row("SELECT at, signature FROM past_blocks WHERE moment = ?1", params![moment], |r| Ok((r.get(0)?, r.get(1)?))).optional())
    }

    /// The numbers and times of the two blocks kept that are nearest to `at`, the nearest first.
    pub fn past_blocks_near(&self, at: i64) -> rusqlite::Result<Vec<(i64, i64)>> {
        self.with_conn(|conn| {
            conn.prepare("SELECT number, at FROM past_blocks ORDER BY ABS(at - ?1) LIMIT 2")?.query_map(params![at], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
        })
    }

    /// Keep the block found for a moment: its number and time, and its first transaction.
    pub fn keep_past_block(&self, moment: i64, block: (i64, i64), signature: &str) -> rusqlite::Result<()> {
        self.with_conn(|conn| {
            conn.execute("INSERT OR REPLACE INTO past_blocks (moment, number, at, signature) VALUES (?1, ?2, ?3, ?4)", params![moment, block.0, block.1, signature]).map(drop)
        })
    }

    /// What one SOL was worth in the five minutes that begin at `at`.
    pub fn sol_dollars(&self, at: i64) -> rusqlite::Result<Option<f64>> {
        self.with_conn(|conn| conn.query_row("SELECT price FROM sol_dollars WHERE at = ?1", params![at], |r| r.get(0)).optional())
    }

    pub fn keep_sol_dollars(&self, at: i64, price: f64) -> rusqlite::Result<()> {
        self.with_conn(|conn| conn.execute("INSERT OR REPLACE INTO sol_dollars (at, price) VALUES (?1, ?2)", params![at, price]).map(drop))
    }
}

fn candle(r: &rusqlite::Row) -> rusqlite::Result<Candle> {
    Ok(Candle { at: r.get(0)?, open: r.get(1)?, high: r.get(2)?, low: r.get(3)?, close: r.get(4)?, traded: r.get(5)? })
}

#[cfg(test)]
#[path = "coin_prices_tests.rs"]
mod tests;
