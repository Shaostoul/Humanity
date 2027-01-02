//! The time before, looked up in a stand-in for Solana whose blocks were written at two speeds, every seventh number without
//! one (coin_past.rs). Nothing reaches the real one.

use super::*;
use crate::relay::coin_check_tests::COIN;
use crate::relay::coin_trades::tests::{near, Bench, THEN};

const HOUR: i64 = 3_600;

/// A trade at `price` SOL a coin, in a place that asks for as much.
fn cost(b: &Bench, at: i64, price: f64) {
    let units = |sol: f64| (sol * 1e9).round() as u64;
    b.change(at, &b.trading.at, &b.trading.place, (1_000_000_000_000, 990_000_000_000, 6), (units(price * 1e6), units(price * 1.01e6), 9));
}

/// A coin whose trades are read from ten seconds after [`THEN`] on, and how much of its past is to be looked up.
async fn bench(tag: &str, past: PastRead, before: &[(i64, f64)]) -> Bench {
    let mut b = Bench::new(tag, THEN).await;
    (b.reader.rules.past, b.reader.rules.a_round) = (past, 1);
    *b.chain.newest_block.lock().unwrap() = Some(THEN + 60);
    b.sol_is_150(THEN - 10 * DAY);
    before.iter().for_each(|(at, price)| cost(&b, *at, *price));
    cost(&b, THEN + 10, 3e-5);
    b
}

/// The price of a moment is that of the last trade before it, in dollars. The blocks are found in a few questions, and once
/// for every coin. Red with the pace of the blocks never measured, and with the blocks found not kept.
#[tokio::test]
async fn a_past_moment_is_found_by_its_block() {
    let mut b = bench("coin-past", PastRead { hours: 5, days: 3, a_round: 100 }, &[(THEN - 2 * DAY - 1_800, 1e-5), (THEN - 3 * HOUR - 1_800, 2e-5)]).await;
    b.round(THEN + 60).await;
    let got = b.series();
    assert_eq!(got.known, [(THEN + 10, THEN + 50)]);
    let wanted = [(2 * DAY, 1e-5), (DAY, 1e-5), (4 * HOUR, 1e-5), (3 * HOUR, 2e-5), (2 * HOUR, 2e-5), (HOUR, 2e-5), (0, 2e-5)];
    assert_eq!(got.prices.len(), wanted.len(), "{:?}", got.prices);
    for ((at, price), (back, cost)) in got.prices.iter().zip(wanted) {
        assert!((THEN - back - 300..=THEN - back).contains(at), "{} seconds before the moment {back} back", THEN - back - at);
        near(*price, 150.0 * cost);
    }
    assert_eq!(b.chain.asked("getBlock"), wanted.len());
    let guesses = b.chain.asked("getBlockTime");
    assert!(guesses <= 4 * wanted.len(), "{guesses} guesses");

    b.db.keep_coin_past(COIN, THEN + 10, None).unwrap(); // as another coin would begin
    b.round(THEN + 80).await;
    assert_eq!((b.chain.asked("getBlock"), b.chain.asked("getBlockTime"), b.series().prices.len()), (wanted.len(), guesses, wanted.len()));
}

/// A few at a time, each round where the last one stopped, until nothing had happened there yet. Red with that taken for a
/// moment that is not known, and the year before it asked about.
#[tokio::test]
async fn it_goes_back_to_the_first_day() {
    let mut b = bench("coin-past-first", PastRead { hours: 3, days: 365, a_round: 2 }, &[(THEN - 5 * HOUR - 1_800, 1e-5)]).await;
    b.round(THEN + 60).await;
    assert_eq!(b.series().prices.len(), 2);
    b.round(THEN + 80).await;
    assert_eq!((b.series().prices.len(), b.db.followed_coins().unwrap()[0].past_from), (3, Some(0)));
    let asked = b.chain.heard.lock().unwrap().len();
    b.round(THEN + 100).await;
    assert_eq!(b.chain.heard.lock().unwrap().len(), asked, "there is nothing left to ask");
    b.db.keep_coin_past("Gone", 5, Some((5, 1.0))).unwrap();
    assert_eq!(b.db.coin_known_since("Gone").unwrap(), None, "a coin nobody follows any more stays gone");
}

/// A Solana server that keeps no old blocks is left alone for ten minutes, and the trades are read all the same. Half of a
/// day's questions are kept for them. Red with no rest, and with the past asked about whatever was asked before.
#[tokio::test]
async fn the_trades_come_first() {
    let mut b = bench("coin-past-rest", PastRead { hours: 3, days: 3, a_round: 5 }, &[]).await;
    *b.chain.newest_block.lock().unwrap() = None;
    b.round(THEN + 60).await;
    b.round(THEN + 80).await;
    assert_eq!((b.chain.asked("getSlot"), b.series().candles.len()), (1, 1));
    b.round(THEN + 60 + PAUSE).await;
    assert_eq!(b.chain.asked("getSlot"), 2);
    b.reader.asked = b.reader.rules.a_day / 2;
    b.round(THEN + 60 + 3 * PAUSE).await;
    assert_eq!(b.chain.asked("getSlot"), 2, "the other half is for the trades");
}

/// The full hours of so many hours back, then the full days. Red with the days first.
#[test]
fn first_the_hours_then_the_days() {
    let rules = PastRead { hours: 3, days: 2, a_round: 1 };
    let mut moments = vec![THEN + 10];
    while let Some(moment) = next(moments[moments.len() - 1], THEN + 60, &rules) {
        moments.push(moment);
    }
    assert_eq!(moments[1..], [THEN, THEN - HOUR, THEN - 2 * HOUR, THEN - DAY]);
    assert_eq!(next(0, THEN, &rules), None);
    assert_eq!(next(THEN, THEN + 60, &PastRead::default()), None, "without a row in the data file there is no past");
}
