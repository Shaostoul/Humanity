//! Old prices read from a stand-in for Solana (coin_trades.rs), which serves one saved coin and trades made up here.
//! Nothing reaches the real one. What a transaction says is tested where it is read
//! (crates/humanity-protocol/src/coin_trades_tests.rs).

use super::*;
use crate::relay::coin_check_tests::{relay, relay_with, stand_in, Solana as StandIn, COIN};
use crate::relay::features::{Feature, Features};

/// What the tests share: the stand-in, a reader of it, and the coin looked at once.
pub(in crate::relay) struct Bench {
    pub chain: Arc<StandIn>,
    node: Solana,
    pub db: Storage,
    pub reader: Reader,
    pub trading: Trading,
}

impl Bench {
    pub async fn new(tag: &str, now: i64) -> Bench {
        let chain = Arc::new(StandIn::default());
        let node = Solana::at(&stand_in(chain.clone()).await, true);
        let db = Storage::open_temp(tag);
        // The saved coin's own pool, holding what the tests say and no more.
        let mut trading = coin_check::told(&node, COIN).await.unwrap().trading.expect("a place");
        trading.place.more = (0.0, 0.0);
        db.look_at_coin(COIN, &serde_json::to_string(&trading).unwrap(), now, 2, 30 * DAY).unwrap();
        let rules = TradesRead { a_second: 1e4, a_day: 1_000, a_round: 5, coins: 2, days: 30, past: Default::default() };
        Bench { chain, node, db, reader: Reader { rules, day: 0, asked: 0, rests_until: 0 }, trading }
    }

    /// A transaction that touches `listed` and both accounts of a place: what these held before and after, in the
    /// smallest units, of which one holds ten to the `digits`.
    pub fn change(&self, at: i64, listed: &str, place: &Place, coins: (u64, u64, u32), money: (u64, u64, u32)) {
        let held = |coins_now: u64, money_now: u64| {
            json!([
                { "accountIndex": 1, "uiTokenAmount": { "amount": coins_now.to_string(), "decimals": coins.2 } },
                { "accountIndex": 2, "uiTokenAmount": { "amount": money_now.to_string(), "decimals": money.2 } },
            ])
        };
        let accounts = [listed.to_string(), place.coins.clone(), place.sol.clone()];
        let meta = json!({ "err": null, "preTokenBalances": held(coins.0, money.0), "postTokenBalances": held(coins.1, money.1) });
        let told = json!({ "meta": meta, "transaction": { "message": { "accountKeys": accounts } } });
        self.chain.trades.lock().unwrap().push((at, accounts, told));
    }

    /// Somebody paid `sol` into the 10 there, a hundred-thousandth for each of the million coins.
    fn trade(&self, at: i64, sol: f64) {
        let units = |n: f64| n.round() as u64;
        let coins = (units(1e12), units(1e12 - sol * 1e5 * 1e6), 6);
        self.change(at, &self.trading.at, &self.trading.place, coins, (units(10e9), units((10.0 + sol) * 1e9), 9));
    }

    /// Somebody sold one SOL for 150 dollars, in the pool that dollars come from.
    pub fn sol_is_150(&self, at: i64) {
        let pool = self.trading.dollars.as_ref().expect("one is named");
        self.change(at, "a pool", pool, (100_000_000_000, 101_000_000_000, 9), (15_000_000_000, 14_850_000_000, 6));
    }

    pub async fn round(&mut self, now: i64) {
        self.reader.round(&self.node, &self.db, now).await;
    }

    pub fn series(&self) -> candles::Series {
        self.db.coin_series(COIN, 0, APART).unwrap()
    }
}

pub(in crate::relay) fn near(got: f64, wanted: f64) {
    assert!((got / wanted - 1.0).abs() < 1e-3, "{got} is not {wanted}");
}

/// The start of five minutes.
pub(in crate::relay) const THEN: i64 = 1_798_761_600;

/// Each trade once, in dollars as SOL was worth then, and the next round goes on where this one ended.
/// Red with the newest transaction not remembered (everything asked again) and with SOL's dollars left out.
#[tokio::test]
async fn the_trades_become_candles_and_are_read_once() {
    let mut b = Bench::new("coin-trades-once", THEN).await;
    b.sol_is_150(THEN - 5);
    b.trade(THEN + 10, 0.1);
    b.trade(THEN + 20, 0.2);
    b.trade(THEN + 310, 0.1);
    b.round(THEN + 400).await;
    let got = b.series();
    assert_eq!(got.candles.iter().map(|c| c.at).collect::<Vec<_>>(), [THEN, THEN + 300]);
    near(got.candles[0].open, 150.0 * 1e-5);
    near(got.candles[0].traded.unwrap(), 0.3 * 150.0);
    assert_eq!(got.known, [(THEN + 10, THEN + 390)], "from the first trade to ten seconds ago");

    let asked = b.chain.asked("getTransaction");
    b.trade(THEN + 395, 0.2);
    b.round(THEN + 420).await;
    assert_eq!(b.chain.asked("getTransaction"), asked, "a minute has not gone by");
    b.round(THEN + 460).await;
    assert_eq!(b.chain.asked("getTransaction"), asked + 1, "only what is new, and SOL's dollars once for these five minutes");
    let got = b.series();
    near(got.candles[1].traded.unwrap(), 0.3 * 150.0);
    assert_eq!((got.candles.len(), got.known), (2, vec![(THEN + 10, THEN + 450)]));
}

/// More trades than may be asked about: one price, and the stretch is not known. Then it goes on.
/// Red with the trades that fit read, which would pass for all of them.
#[tokio::test]
async fn too_many_trades_are_one_price_and_a_gap() {
    let mut b = Bench::new("coin-trades-many", THEN).await;
    b.sol_is_150(THEN - 5);
    b.trade(THEN + 10, 0.1);
    b.round(THEN + 60).await;
    (0..6).for_each(|n| b.trade(THEN + 70 + n, 0.1));
    b.round(THEN + 130).await;
    let got = b.series();
    assert_eq!((got.candles.len(), got.known), (1, vec![(THEN + 10, THEN + 50)]));
    assert_eq!(got.prices.len(), 1);
    assert_eq!(got.prices[0].0, THEN + 75, "the newest of them");
    b.trade(THEN + 150, 0.1);
    b.round(THEN + 200).await;
    assert_eq!(b.series().known, [(THEN + 10, THEN + 50), (THEN + 120, THEN + 190)], "the gap stays one");
}

/// A transaction that is listed and not there yet is waited for; after ten minutes its moment stays unknown.
/// Red with a transaction that could not be read taken for one without a trade.
#[tokio::test]
async fn a_transaction_that_cannot_be_read_leaves_a_hole() {
    let mut b = Bench::new("coin-trades-hole", THEN).await;
    b.sol_is_150(THEN - 5);
    [10, 20, 30].into_iter().for_each(|after| b.trade(THEN + after, 0.1));
    b.chain.trades.lock().unwrap()[2].2 = Value::Null;
    b.round(THEN + 60).await;
    let got = b.series();
    assert_eq!((got.candles.len(), got.known.len()), (1, 0), "it waits for the second");

    b.db.look_at_coin(COIN, &serde_json::to_string(&b.trading).unwrap(), THEN + 690, 2, 30 * DAY).unwrap();
    b.round(THEN + 700).await;
    let got = b.series();
    assert_eq!(got.known, [(THEN + 10, THEN + 19), (THEN + 21, THEN + 690)]);
    near(got.candles[0].traded.unwrap(), 0.2 * 150.0);
    assert_eq!(got.gathered(KEPT_STEP).candles[0].traded, None, "two of three are not how much was traded");
}

/// Without a Solana server of the owner's own nothing is asked and nothing written down; with one, the first look says that
/// it is being read. Wrong questions are turned away. Red with a coin looked up although no server was named.
#[tokio::test]
async fn the_answer_says_why_there_is_no_chart() {
    let ask = |base: String, asked: Value| async move {
        let got = humanity_protocol::http_client::client().post(format!("{base}/api/v2/coin/prices")).header("Origin", &base).json(&asked).send().await.unwrap();
        (got.status().as_u16(), got.json::<Value>().await.unwrap())
    };
    let week = json!({ "address": COIN, "range": 7 * DAY, "step": 3_600 });
    let chain = Arc::new(StandIn::default());
    let public = relay("coin-prices-public", &chain, false).await;
    assert_eq!(ask(public, week.clone()).await, (200, json!({ "result": { "why": "no_server" } })));
    assert!(chain.heard.lock().unwrap().is_empty(), "nobody was asked");

    let own = relay("coin-prices-own", &chain, true).await;
    assert_eq!(ask(own.clone(), week.clone()).await, (200, json!({ "result": { "why": "reading" } })));
    let other = bs58::encode([5u8; 32]).into_string();
    assert_eq!(ask(own.clone(), json!({ "address": other, "range": DAY, "step": 300 })).await.1, json!({ "result": { "why": "no_price" } }));
    for wrong in [json!({ "address": COIN, "range": 5, "step": 300 }), json!({ "address": COIN, "range": DAY, "step": 7 }), json!({ "address": "HOS", "range": DAY, "step": 300 })] {
        assert_eq!(ask(own.clone(), wrong.clone()).await.0, 400, "{wrong}");
    }
    let mut features = Features::default();
    features.set(Feature::CoinCheck, false);
    let off = relay_with("coin-prices-off", Solana::at("http://127.0.0.1:1/", true), features).await;
    assert_eq!(ask(off, week).await.0, 403);
}

/// A server that follows as many coins as it may says so of the next one, and goes on telling of those it follows. Red with that
/// answer left out.
#[tokio::test]
async fn a_full_server_says_so() {
    let mut b = Bench::new("coin-prices-full", THEN).await;
    b.reader.rules.coins = 1;
    let why = |address: &str| prices(&b.db, &b.reader.rules, &Asked { address: address.into(), range: DAY, step: 300 }, &b.trading, THEN).unwrap()["why"].clone();
    assert_eq!((why("Another"), why(COIN)), (json!("full"), json!("reading")));
}

/// The answer holds what was asked for: that stretch, in that step or one that fits what there is. Red with the whole time
/// answered whatever stretch was asked for.
#[tokio::test]
async fn the_answer_holds_the_stretch_that_was_asked_for() {
    let mut b = Bench::new("coin-prices-stretch", THEN).await;
    b.sol_is_150(THEN - 5);
    b.trade(THEN + 10, 0.1);
    b.trade(THEN + 3_700, 0.2);
    b.round(THEN + 4_000).await;
    let asked = |range: i64, step: i64, now: i64| {
        let asked = Asked { address: COIN.into(), range, step };
        prices(&b.db, &b.reader.rules, &asked, &b.trading, now).unwrap()
    };
    let all = asked(0, 300, THEN + 4_000);
    assert_eq!((&all["since"], all["series"]["candles"].as_array().unwrap().len()), (&json!(THEN + 10), 2));
    let series: candles::Series = serde_json::from_value(asked(DAY, 300, THEN + 4_000)["series"].clone()).unwrap();
    assert!(series.sound(), "{series:?}");
    assert_eq!(series.candles[0].traded, None, "its first minute came before the first trade known");
    assert!(series.candles[1].traded.is_some());
    // Half an hour more than a day later the first trade is older than the day that is asked for.
    let later: candles::Series = serde_json::from_value(asked(DAY, 300, THEN + DAY + 1_800)["series"].clone()).unwrap();
    assert_eq!(later.candles.iter().map(|c| c.at).collect::<Vec<_>>(), [THEN + 3_600]);
}

/// With a week of hours and two months of days looked up before: a look at the week has each hour, a longer one no more than it
/// has room for, and none is left with holes. The answer tells from when every trade was read. Red with a day's distance not
/// allowed for in a longer look, and with every price sent.
#[tokio::test]
async fn the_time_before_has_no_holes_and_fits() {
    let mut b = Bench::new("coin-prices-past", THEN).await;
    b.sol_is_150(THEN - 5);
    b.trade(THEN + 10, 0.1);
    b.round(THEN + 60).await;
    let back = (0..168).map(|n| n * 3_600).chain((7..60).map(|n| n * DAY));
    back.for_each(|back| b.db.keep_coin_past(COIN, THEN - back, Some((THEN - back - 100, 0.5))).unwrap());
    for (range, many) in [(7 * DAY, 168), (30 * DAY, 84 + 23), (365 * DAY, 53 + 42)] {
        let asked = Asked { address: COIN.into(), range, step: 3_600 };
        let got = prices(&b.db, &b.reader.rules, &asked, &b.trading, THEN + 60).unwrap();
        assert_eq!((&got["each"], &got["since"]), (&json!(THEN + 10), &json!(THEN - 59 * DAY - 100)));
        let series: candles::Series = serde_json::from_value(got["series"].clone()).unwrap();
        assert!(series.sound());
        assert!(series.prices.len().abs_diff(many) <= 2, "{range}: {} prices", series.prices.len());
        assert!(series.prices.windows(2).all(|w| w[1].0 - w[0].0 <= series.apart), "{range}: a hole");
    }
}

/// A coin somebody looks at is read once a minute, any other four times an hour, and never more than is allowed in a day.
/// Red with a thousand questions more than that.
#[tokio::test]
async fn no_more_is_asked_than_the_data_file_allows() {
    let coin = |looked_at: i64, asked_at: i64| Followed { coin: "c".into(), trading: String::new(), looked_at, asked_at, newest: None, read_to: None, past_from: None };
    for (looked_at, asked_at, is_due) in [(THEN, THEN - 59, false), (THEN, THEN - 60, true), (THEN - 600, THEN - 60, false), (THEN - 600, THEN - 900, true)] {
        assert_eq!(due(&coin(looked_at, asked_at), THEN), is_due, "{} and {}", THEN - looked_at, THEN - asked_at);
    }
    let mut b = Bench::new("coin-trades-budget", THEN).await;
    (b.reader.rules.a_day, b.reader.day) = (2, THEN / DAY);
    b.sol_is_150(THEN - 5);
    (1..5).for_each(|n| b.trade(THEN + n, 0.1));
    let before = b.chain.heard.lock().unwrap().len();
    b.round(THEN + 60).await;
    b.round(THEN + 120).await;
    assert_eq!(b.chain.heard.lock().unwrap().len() - before, 2, "two questions a day are two");
    b.round(THEN + DAY).await;
    assert!(b.chain.heard.lock().unwrap().len() - before > 2, "the next day it goes on");
}
