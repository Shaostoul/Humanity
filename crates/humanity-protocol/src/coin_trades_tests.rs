//! Trades read out of transactions, over made-up ones in the shape Solana writes them. No address here is anybody's.

use serde_json::json;

use super::*;
use crate::candles::Series;

fn pool() -> Place {
    Place { coins: "PoolCoins".into(), sol: "PoolSol".into(), itself: false, more: (0.0, 0.0) }
}

/// A transaction in which the pool's coins and its SOL went from one amount to another, in the smallest units.
fn transaction(coins: [&str; 2], sol: [&str; 2]) -> Value {
    let held = |n: usize| {
        json!([
            { "accountIndex": 1, "uiTokenAmount": { "amount": coins[n], "decimals": 6 } },
            { "accountIndex": 3, "uiTokenAmount": { "amount": sol[n], "decimals": 9 } },
            { "accountIndex": 0, "uiTokenAmount": { "amount": "5", "decimals": 6 } },
        ])
    };
    json!({
        // The pool's SOL stands among the accounts taken from a table.
        "transaction": { "message": { "accountKeys": ["Somebody", "PoolCoins", "Program"] } },
        "meta": { "err": null, "loadedAddresses": { "writable": ["PoolSol"], "readonly": ["Other"] }, "preTokenBalances": held(0), "postTokenBalances": held(1),
            "preBalances": [9, 0, 0, 4_000_000_000u64, 0], "postBalances": [9, 0, 0, 1_000_000_000u64, 0] },
    })
}

/// The price and the SOL of a trade.
fn trade(said: Said) -> (f64, f64) {
    let Said::Trade(trade) = said else { panic!("no trade: {said:?}") };
    ((trade.price * 1e9).round() / 1e9, (trade.sol * 1e9).round() / 1e9)
}

/// Coins out and SOL in is a trade, and so is the other way round. Red with the two changes not told apart by their sign.
#[test]
fn the_two_changes_are_the_trade() {
    // 100,000 coins and 5 SOL: 0.00005 SOL each, and a little more for whoever takes a tenth of them.
    let bought = transaction(["100000000000", "90000000000"], ["5000000000", "5555555555"]);
    assert_eq!(trade(said(&bought, &pool())), (0.000055556, 0.555555555));
    let sold = transaction(["90000000000", "100000000000"], ["5555555555", "5000000000"]);
    assert_eq!(said(&sold, &pool()), said(&bought, &pool()), "the same price either way");

    let both = transaction(["90000000000", "100000000000"], ["5000000000", "5500000000"]);
    assert_eq!(said(&both, &pool()), Said::NoTrade, "money put into the pool");
    assert_eq!(said(&transaction(["1", "1"], ["5", "6"]), &pool()), Said::NoTrade, "a gift to the pool");
    let elsewhere = Place { coins: "OtherCoins".into(), ..pool() };
    assert_eq!(said(&bought, &elsewhere), Said::NoTrade, "another place's");
}

/// Somebody who bought and sold at once leaves the crumbs of both, whose ratio is no price: here 5 SOL for a coin worth
/// 0.00005. The place's own price is taken. Red with the ratio taken as it is.
#[test]
fn what_is_left_of_buying_and_selling_at_once_is_no_price() {
    let round = transaction(["100000000000", "99999998000"], ["5000000000", "5010000000"]);
    assert_eq!(trade(said(&round, &pool())), (0.0000501, 0.01));
    // Of a place that counts more than is there, its own way of counting: 5.01 SOL and 25 more, for 100,000 coins.
    let propped = Place { more: (0.0, 25.0), ..pool() };
    assert_eq!(trade(said(&round, &propped)), (0.0003001, 0.01));
}

/// In a first sale the SOL lies in the sale's own account, and the sale counts coins and SOL that are not there.
/// Red with the price taken from the two changes alone, as if nothing were counted beside them.
#[test]
fn a_first_sale_holds_its_sol_itself() {
    let sale = Place { itself: true, more: (4.0, 6.0), ..pool() };
    // 4 SOL and 6 more for 4 coins more than none, then 1 and 6 more for 6 and 4 more.
    assert_eq!(trade(said(&transaction(["0", "6000000"], ["7", "7"]), &sale)), (0.7, 3.0));
}

/// One that failed changed nothing; one that is not there is not known. Red with an answer of `null` taken for no trade.
#[test]
fn what_cannot_be_read_is_not_called_no_trade() {
    let good = transaction(["100000000000", "90000000000"], ["5000000000", "5500000000"]);
    let mut failed = good.clone();
    failed["meta"]["err"] = json!({ "InstructionError": [0, "Custom"] });
    assert_eq!(said(&failed, &pool()), Said::NoTrade);
    assert_eq!(said(&Value::Null, &pool()), Said::NotRead);
    for hole in ["meta", "transaction"] {
        let mut broken = good.clone();
        broken[hole] = Value::Null;
        assert_eq!(said(&broken, &pool()), Said::NotRead, "without {hole}");
    }
    let mut number = good;
    number["meta"]["postTokenBalances"][0]["uiTokenAmount"]["amount"] = json!(90_000_000_000u64);
    assert_eq!(said(&number, &pool()), Said::NotRead, "an amount that is no text");
}

/// The list goes from the newest to the oldest, is read the other way round, and never in part. Red with it read as it came.
#[test]
fn a_list_is_read_from_the_oldest_on_or_for_its_newest_alone() {
    let line = |signature: &str, at: i64, err: Value| json!({ "signature": signature, "blockTime": at, "err": err, "slot": at });
    let answer = json!([line("d", 40, Value::Null), line("c", 30, json!("failed")), line("b", 20, Value::Null), line("a", 10, Value::Null)]);
    let list = listed(&answer).expect("a list");
    let names = |reading: Reading| match reading {
        Reading::Every(all) => all.into_iter().map(|t| t.signature).collect::<Vec<_>>().join(""),
        Reading::Newest(one) => format!("only {}", one.signature),
    };
    assert_eq!(names(reading(&list, 3)), "abd");
    assert_eq!(names(reading(&list, 2)), "only d");
    assert_eq!(names(reading(&[], 2)), "");
    assert!(listed(&json!([line("a", 10, Value::Null), { "signature": "b", "err": null }])).is_none(), "one without its time");
    assert!(listed(&json!({ "error": "busy" })).is_none());
}

/// Trades become candles, a pause leaves none, and what was read hangs together: a series the charts take.
/// Red with a candle's highest price left at its first.
#[test]
fn trades_become_candles_the_chart_takes() {
    let mut series = Series { step: KEPT_STEP, ..Series::default() };
    for (at, price, traded) in [(600, 2.0, 10.0), (700, 3.0, 5.0), (899, 1.0, 1.0), (1_500, 4.0, 2.0)] {
        add(&mut series.candles, at, price, traded);
    }
    know(&mut series.known, 600, 1_000);
    know(&mut series.known, 1_000, 1_800);
    know(&mut series.known, 1_800, 1_800);
    know(&mut series.known, 2_400, 2_700);
    let first = Candle { at: 600, open: 2.0, high: 3.0, low: 1.0, close: 1.0, traded: Some(16.0) };
    assert_eq!(series.candles, [first, Candle { at: 1_500, open: 4.0, high: 4.0, low: 4.0, close: 4.0, traded: Some(2.0) }]);
    assert_eq!(series.known, [(600, 1_800), (2_400, 2_700)]);
    assert!(series.sound());
    assert_eq!(series.at(1_200), crate::candles::At::Quiet(1.0));
    assert_eq!(series.at(2_000), crate::candles::At::Nothing);
}
