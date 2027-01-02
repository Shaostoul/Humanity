//! The chart's sums against the examples the website's twin answers too (scripts/tests/fixtures/candles-v1.json,
//! scripts/tests/candles.test.js).

use super::*;
use serde_json::Value;

const SHARED: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/candles-v1.json"));

fn shared() -> Value {
    serde_json::from_str(SHARED).expect("the examples read")
}

fn read<T: serde::de::DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{e}: {v}"))
}

fn rows(v: &Value) -> &Vec<Value> {
    v.as_array().expect("a list")
}

/// The same number but for the last digits a computer writes differently.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-12)
}

fn view(v: &Value) -> View {
    View { from: read(&v["from"]), to: read(&v["to"]) }
}

/// What is known, the line and the gaps. Red with a line drawn on over a stretch nothing is known of.
#[test]
fn what_is_not_known_is_never_drawn_over() {
    let f = shared();
    let series: Series = read(&f["series"]);
    assert!(series.sound());
    assert_eq!(series.whole(), read(&f["whole"]));
    assert_eq!(series.line(), read::<Vec<Vec<(i64, f64)>>>(&f["line"]));
    assert_eq!(series.times(10.0), read(&f["times"]));
    assert_eq!(series.last(), read(&f["last"]));
    for s in rows(&f["from"]) {
        assert_eq!(series.from(read(&s["moment"])), read(&s["is"]), "{}", s["moment"]);
    }
    for u in rows(&f["unknown"]) {
        assert_eq!(series.unknown(read(&u["from"]), read(&u["to"])), read::<Vec<(i64, i64)>>(&u["is"]), "{u}");
    }
    assert_eq!(Series { step: 300, ..Series::default() }.whole(), None);
}

/// What a moment is told as. Red with a quiet stretch and an unread one answered the same.
#[test]
fn a_moment_says_what_is_known_of_it_and_when_nothing_is() {
    let f = shared();
    let told = |is: &Value| {
        if is.is_null() {
            At::Nothing
        } else if let Some(c) = is.get("candle") {
            At::Candle(read(c))
        } else if let Some(p) = is.get("price") {
            At::Price(read(&p[0]), read(&p[1]))
        } else {
            At::Quiet(read(&is["quiet"]))
        }
    };
    let series: Series = read(&f["series"]);
    for a in rows(&f["at"]) {
        assert_eq!(series.at(read(&a["moment"])), told(&a["is"]), "{a}");
    }
    let start = &f["at_start_quiet"];
    assert_eq!(read::<Series>(&start["series"]).at(read(&start["moment"])), told(&start["is"]));
}

/// An answer that is out of order or holds no price is not drawn at all.
#[test]
fn a_series_that_makes_no_sense_is_refused() {
    for (n, s) in rows(&shared()["unsound"]).iter().enumerate() {
        assert!(!read::<Series>(s).sound(), "example {n}");
    }
}

/// Neighbors become one candle: the first of the first, the last of the last, the most and the least of all. What was
/// traded is told only of a candle every trade of which was read.
#[test]
fn neighbors_are_drawn_as_one_candle() {
    let f = shared();
    for g in rows(&f["gathered"]) {
        let series: Series = read(&g["series"]);
        assert_eq!(series.gathered(read(&g["step"])).candles, read::<Vec<Candle>>(&g["is"]), "{}", g["step"]);
    }
    for d in rows(&f["drawn"]) {
        assert_eq!(drawn_step(read(&d["step"]), read(&d["wide"]), read(&d["least"])), read::<i64>(&d["is"]), "{d}");
    }
}

#[test]
fn a_range_offers_the_steps_that_fit_it() {
    let f = shared();
    for o in rows(&f["offered"]) {
        let (range, age) = (read(&o["range"]), read(&o["age"]));
        let steps: Vec<i64> = STEPS.iter().copied().filter(|s| offered(*s, range, age)).collect();
        assert_eq!(steps, read::<Vec<i64>>(&o["is"]), "{o}");
        assert_eq!(fitting(range, age), read::<i64>(&o["fitting"]), "{o}");
    }
    assert!(RANGES.iter().all(|r| rows(&f["offered"]).iter().any(|o| o["range"] == *r)), "every range has an example");
}

/// Closer and further keep the moment under the finger, and neither leaves what there is.
#[test]
fn the_chart_is_moved_within_what_there_is() {
    let f = shared();
    let whole = View { from: 0.0, to: 1_000.0 };
    let same = |a: View, b: View| near(a.from, b.from) && near(a.to, b.to);
    for z in rows(&f["views"]) {
        let is = view(&z["view"]).zoomed(read(&z["at"]), read(&z["by"]), whole, read(&z["least"]));
        assert!(same(is, view(&z["is"])), "{z}: {is:?}");
    }
    for m in rows(&f["moves"]) {
        let is = view(&m["view"]).moved(read(&m["by"]), whole);
        assert!(same(is, view(&m["is"])), "{m}: {is:?}");
    }
}

/// The marks of both scales. Red with the clock's offset of the first moment used for all of them.
#[test]
fn the_scales_have_round_marks() {
    let f = shared();
    for p in rows(&f["prices"]) {
        let (marks, places) = price_marks(read(&p["low"]), read(&p["high"]), read(&p["most"]));
        let want: Vec<f64> = read(&p["marks"]);
        assert!(marks.len() == want.len() && marks.iter().zip(&want).all(|(a, b)| near(*a, *b)), "{p}: {marks:?}");
        assert_eq!(places, read::<usize>(&p["places"]), "{p}");
    }
    let (at, before, after): (i64, i64, i64) = (read(&f["clock_forward_at"]), read(&f["before"]), read(&f["after"]));
    let offset = |t: i64| if t < at { before } else { after };
    for m in rows(&f["moments"]) {
        assert_eq!(time_marks(read(&m["from"]), read(&m["to"]), read(&m["most"]), &offset), read::<Vec<(i64, Mark)>>(&m["is"]), "{m}");
    }
}

#[test]
fn a_number_is_written_as_people_write_it() {
    let f = shared();
    for w in rows(&f["written"]) {
        assert_eq!(written_out(read(&w["n"])), w["is"].as_str().unwrap_or_default(), "{w}");
    }
    for w in rows(&f["written_to"]) {
        assert_eq!(written_to(read(&w["n"]), read(&w["places"])), w["is"].as_str().unwrap_or_default(), "{w}");
    }
}

/// The made-up price is the same in both, sound, and has one of everything a chart must be able to show.
#[test]
fn the_made_up_price_has_one_of_everything() {
    let m = &shared()["made_up"];
    let (is, want): (Series, Series) = (made_up(read(&m["step"]), read(&m["candles"]), read(&m["end"])), read(&m["is"]));
    assert!(is.sound() && is.known == want.known && is.candles.len() == want.candles.len() && is.prices.len() == want.prices.len());
    for (a, b) in is.candles.iter().zip(&want.candles) {
        assert!(a.at == b.at && near(a.open, b.open) && near(a.high, b.high) && near(a.low, b.low) && near(a.close, b.close) && a.traded == b.traded, "{a:?} {b:?}");
    }
    let (from, to) = is.whole().expect("something");
    assert_eq!(is.unknown(from, to).len(), 1, "one stretch nothing is known of");
    assert!(is.candles.windows(2).any(|w| w[1].at - w[0].at > is.step && is.known.iter().any(|k| k.0 <= w[0].at && w[1].at < k.1)), "one nobody traded in");
    assert!(is.candles.iter().any(|c| c.close > c.open) && is.candles.iter().any(|c| c.close < c.open));
}
