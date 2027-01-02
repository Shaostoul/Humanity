//! What is kept of a coin's trades (coin_prices.rs).

use super::*;

const DAY: i64 = 86_400;
/// A moment at the start of a day.
const THEN: i64 = 1_798_761_600;

fn candle(at: i64, price: f64) -> Candle {
    Candle { at, open: price, high: price * 2.0, low: price, close: price, traded: Some(10.0) }
}

/// Only so many coins are followed at once, and one that nobody looked at for the days goes with everything kept of it.
/// Red with its candles left behind.
#[test]
fn a_coin_nobody_looks_at_goes_with_all_that_is_kept_of_it() {
    let db = Storage::open_temp("coin-prices-goes");
    let look = |coin: &str, now: i64| db.look_at_coin(coin, "{}", now, 2, 30 * DAY).unwrap();
    assert!(look("First", THEN) && look("Second", THEN + DAY), "two places");
    assert!(!look("Third", THEN + DAY), "and no third");
    let added = Added { candles: vec![candle(THEN, 1.0)], known: vec![(THEN, THEN + 300)], prices: vec![(THEN + 900, 2.0)], newest: Some("sign".into()), read_to: Some(THEN + 900) };
    db.keep_coin_reading("First", THEN + 1_000, &added).unwrap();
    assert!(look("First", THEN + 2 * DAY), "a coin that is followed is always found again");
    let names = || db.followed_coins().unwrap().into_iter().map(|f| f.coin).collect::<Vec<_>>();
    assert_eq!(names(), ["First", "Second"], "the one looked at last first");

    assert!(look("Third", THEN + 33 * DAY), "both old ones were due");
    assert_eq!(names(), ["Third"]);
    let left = db.coin_series("First", 0, 1).unwrap();
    assert!(left.candles.is_empty() && left.known.is_empty() && left.prices.is_empty(), "{left:?}");
    // What was being read while it went is not put back.
    db.keep_coin_reading("First", THEN + 33 * DAY, &added).unwrap();
    assert_eq!(db.coin_known_since("First").unwrap(), None);
}

/// A reading goes on where the last one ended: its candle is written over, its stretch is one row with the one before, and
/// what the reading does not say stays. Red with a second row for a stretch that goes on.
#[test]
fn a_reading_goes_on_where_the_last_one_ended() {
    let db = Storage::open_temp("coin-prices-on");
    db.look_at_coin("Coin", "where", THEN, 2, DAY).unwrap();
    let first = Added { candles: vec![candle(THEN, 1.0), candle(THEN + 300, 2.0)], known: vec![(THEN, THEN + 400)], newest: Some("one".into()), read_to: Some(THEN + 400), ..Added::default() };
    db.keep_coin_reading("Coin", THEN + 410, &first).unwrap();
    assert_eq!(db.newest_candle("Coin").unwrap(), Some(candle(THEN + 300, 2.0)));
    let next = Added { candles: vec![candle(THEN + 300, 3.0)], known: vec![(THEN + 400, THEN + 500), (THEN + 800, THEN + 900)], read_to: Some(THEN + 900), ..Added::default() };
    db.keep_coin_reading("Coin", THEN + 910, &next).unwrap();

    let all = db.coin_series("Coin", 0, 7_200).unwrap();
    assert_eq!(all.candles, [candle(THEN, 1.0), candle(THEN + 300, 3.0)]);
    assert_eq!(all.known, [(THEN, THEN + 500), (THEN + 800, THEN + 900)]);
    assert_eq!((all.step, all.apart), (KEPT_STEP, 7_200));
    let followed = db.followed_coins().unwrap().remove(0);
    assert_eq!((followed.newest.as_deref(), followed.read_to, followed.asked_at, followed.looked_at), (Some("one"), Some(THEN + 900), THEN + 910, THEN));
    assert_eq!(db.coin_known_since("Coin").unwrap(), Some(THEN));

    // Of a part, only what lies in it: a stretch that began before is known from there on.
    let part = db.coin_series("Coin", THEN + 300, 7_200).unwrap();
    assert_eq!((part.candles.len(), part.known[0]), (1, (THEN + 300, THEN + 500)));
}

/// What SOL was worth is kept once for everybody. Red with the worth of an earlier moment given for a later one.
#[test]
fn what_sol_was_worth_is_kept_for_every_coin() {
    let db = Storage::open_temp("coin-prices-sol");
    assert_eq!(db.sol_dollars(THEN).unwrap(), None);
    db.keep_sol_dollars(THEN, 150.0).unwrap();
    db.keep_sol_dollars(THEN, 151.0).unwrap();
    assert_eq!((db.sol_dollars(THEN).unwrap(), db.sol_dollars(THEN + 300).unwrap()), (Some(151.0), None));
}
