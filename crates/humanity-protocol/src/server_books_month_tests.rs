//! What came in, month by month (docs/design/money-page.md, "Month by month"): this crate's sums against the
//! worked examples the website reads too (scripts/tests/fixtures/income-by-month-v1.json,
//! scripts/tests/money-by-month.test.js), every one of them worked out by hand.

use super::*;
use serde_json::{json, Value as Json};

fn fixture() -> Json {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/tests/fixtures/income-by-month-v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the worked examples")).expect("JSON")
}

fn text(v: &Json) -> String {
    v.as_str().unwrap_or_default().to_string()
}

/// Charts as the worked examples write them.
fn plain(charts: Vec<IncomeChart>) -> Json {
    let line = |l: &IncomeLine| json!({ "who": l.who, "names": l.names, "months": l.months });
    let chart = |c: IncomeChart| json!({ "currency": c.currency, "months": c.months, "so_far": c.so_far, "kinds": c.kinds, "lines": c.lines.iter().map(line).collect::<Vec<_>>(), "together": c.together });
    charts.into_iter().map(chart).collect()
}

/// Every way its own line, a month with nothing 0, a month nobody wrote down a gap, and the coin in the
/// currency it came in, without its sale.
#[test]
fn a_made_up_year_month_by_month() {
    let fix = fixture();
    let books: Books = serde_json::from_value(fix["books"].clone()).unwrap();
    let written = parse_date(fix["written"].as_str().unwrap()).unwrap();
    assert_eq!(problem(&books, written), None, "books a server would take");
    for (id, charts) in fix["charts"].as_object().unwrap() {
        assert_eq!(&plain(income_by_month(&books, id, written)), charts, "{id}");
    }
    assert!(income_by_month(&books, "nobody", written).is_empty());
}

#[test]
fn the_worked_examples_of_months() {
    for c in fixture()["cases"].as_array().unwrap() {
        let entry = |(n, line): (usize, &Json)| Entry {
            id: format!("e-{n}"),
            book: "a".into(),
            date: text(&line[0]),
            name: "An example payment".into(),
            paid_to_or_by: text(&line[1]),
            in_or_out: Way::In,
            kind: "tips".into(),
            amount: text(&line[2]),
            currency: line[3].as_str().unwrap_or("USD").into(),
            usd_then: text(&line[4]),
            corrected: text(&line[5]),
            ..Entry::default()
        };
        let books = Books {
            books: vec![Book { id: "a".into(), title: "A".into(), complete_since: text(&c["complete_since"]), ..Book::default() }],
            entries: c["in"].as_array().unwrap().iter().enumerate().map(entry).collect(),
            ..Books::default()
        };
        let got = plain(income_by_month(&books, "a", parse_date(c["written"].as_str().unwrap()).unwrap()));
        let lines: Vec<Json> = c["lines"].as_array().into_iter().flatten().map(|l| json!({ "who": l[0], "names": l[1], "months": l[2] })).collect();
        let want = if c["none"] == true {
            json!([])
        } else {
            json!([{ "currency": "USD", "months": c["months"], "so_far": c["so_far"], "kinds": ["tips"], "lines": lines, "together": c["together"] }])
        };
        assert_eq!(got, want, "{}", c["why"]);
    }
}

/// A chart never goes back further than it can hold, and keeps the newest months.
#[test]
fn a_chart_goes_back_only_so_far() {
    let line = |id: &str, date: &str| Entry { id: id.into(), book: "a".into(), date: date.into(), paid_to_or_by: "A".into(), in_or_out: Way::In, amount: "5".into(), currency: "USD".into(), ..Entry::default() };
    let books = Books { books: vec![Book { id: "a".into(), ..Book::default() }], entries: vec![line("1", "0900-01-01"), line("2", "1977-01-01"), line("3", "2026-12-01")], ..Books::default() };
    let chart = &income_by_month(&books, "a", parse_date("2026-12-22").unwrap())[0];
    assert_eq!((chart.months.len() as i64, chart.months[0].as_str()), (CHART_MONTHS_MAX, "1977-01"));
    assert_eq!(chart.lines[0].months.iter().flatten().count(), 2);
}
