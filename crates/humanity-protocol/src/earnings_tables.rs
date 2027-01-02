//! A year of your earnings as tables any spreadsheet opens, for a tax adviser (2027-01-01, docs/design/earnings.md,
//! rung 3). Child of earnings.rs; the website's twin is web/shared/earnings-tables.js, held to the same bytes by
//! scripts/tests/fixtures/earnings-v1.json.

use super::{of_year, origins, sums, Entry, Kind};
use crate::calendar::{date_string, parse_date};
use crate::server_books::dollars;

/// The words of an i18n key in the person's language, its places filled in.
pub type Say<'a> = &'a dyn Fn(&str, &[(&str, &str)]) -> String;

/// The columns of the table of everything, and of the one of coins that left: words under `earnings.table`.
const ALL: [&str; 18] =
    ["day", "time", "utc", "kind", "who", "what", "amount", "unit", "wallet", "into", "worth", "read_at", "cut", "proof", "files", "gift", "why", "lacks"];
const COINS: [&str; 12] = ["unit", "amount", "came", "left", "from", "to", "wallet", "brought", "cost", "gain", "long", "note"];

/// What a person typed. A spreadsheet takes a cell that begins with one of these signs for a formula to work out, so it
/// gets an apostrophe in front.
fn typed(text: &str) -> String {
    if text.starts_with(['=', '+', '-', '@']) { format!("'{text}") } else { text.to_string() }
}

/// Cents as a plain number, "1234.50".
fn plain(cents: i64) -> String {
    format!("{}{}.{:02}", if cents < 0 { "-" } else { "" }, cents.abs() / 100, cents.abs() % 100)
}

/// A table as spreadsheets read one: the mark that says it is UTF-8, a line for each row, and quotes around a cell that
/// holds a comma, a quote or a line break.
fn table(rows: &[Vec<String>]) -> String {
    let cell = |c: &String| if c.contains([',', '"', '\n']) { format!("\"{}\"", c.replace('"', "\"\"")) } else { c.clone() };
    let lines = rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>().join(",") + "\r\n");
    "\u{feff}".to_string() + &lines.collect::<String>()
}

/// The entry's moment in UTC, "2027-01-15 22:05"; empty while it has no right time.
fn utc(e: &Entry) -> String {
    let minutes = e.time.split_once(':').and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?));
    let (Some(day), Some(minutes), true) = (parse_date(&e.day), minutes, super::is_time(&e.time)) else { return String::new() };
    let at = day * 1440 + minutes - i64::from(e.zone);
    let of_day = at.rem_euclid(1440);
    format!("{} {:02}:{:02}", date_string(at.div_euclid(1440)), of_day / 60, of_day % 60)
}

/// The files kept with the entries of `year`, the oldest first: which entry, which of its files, and the name it gets in
/// the folder for a tax adviser. Its day stands in front, no sign a folder cannot hold is in it, and no two are the same.
pub fn proofs(entries: &[Entry], year: &str) -> Vec<(usize, usize, String)> {
    let mut out: Vec<(usize, usize, String)> = Vec::new();
    let mut taken = std::collections::BTreeSet::new();
    for i in of_year(entries, year).into_iter().rev() {
        for (k, file) in entries[i].files.iter().enumerate() {
            let whole = format!("{} {}", entries[i].day, file.name).replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
            let whole = whole.trim().trim_end_matches('.');
            let (stem, end) = whole.rfind('.').map_or((whole, ""), |at| whole.split_at(at));
            let mut name = whole.to_string();
            let mut n = 1;
            while !taken.insert(name.to_lowercase()) {
                n += 1;
                name = format!("{stem} ({n}){end}");
            }
            out.push((i, k, name));
        }
    }
    out
}

/// Every entry of `year`, the oldest first. One that is not finished is told too, with what it lacks.
fn everything(entries: &[Entry], year: &str, money: &str, say: Say) -> String {
    let word = |key: &str| say(key, &[]);
    let kept = proofs(entries, year);
    let mut rows = vec![ALL.iter().map(|c| word(&format!("earnings.table.{c}"))).collect::<Vec<_>>()];
    for i in of_year(entries, year).into_iter().rev() {
        let e = &entries[i];
        let worth = match e.cents(money) {
            Ok(_) if e.kind == Kind::Moved => String::new(),
            Ok(c) => plain(c),
            Err(_) => typed(&e.worth),
        };
        let kind = if e.kind == Kind::In && e.gift { "gift" } else { e.kind.as_str() };
        rows.push(vec![
            typed(&e.day),
            typed(&e.time),
            utc(e),
            word(&format!("earnings.tag_{kind}")),
            typed(&e.who),
            if e.what.is_empty() { String::new() } else { word(&format!("books.kind_{}", e.what)) },
            typed(&e.amount),
            typed(&e.unit),
            typed(&e.wallet),
            typed(&e.into),
            worth,
            typed(&e.read_at),
            typed(&e.cut),
            typed(&e.proof),
            typed(&kept.iter().filter(|(of, ..)| *of == i).map(|(.., name)| name.as_str()).collect::<Vec<_>>().join("; ")),
            if e.gift { word("earnings.table.yes") } else { String::new() },
            typed(&e.why),
            e.lacks(money).map_or_else(String::new, |l| word(&format!("earnings.lacks_{l}"))),
        ]);
    }
    table(&rows)
}

/// The coins sold or spent in `year`, a row for each entry they came from; nothing when none left.
fn coins(entries: &[Entry], year: &str, money: &str, say: Say) -> Option<String> {
    let word = |key: &str| say(key, &[]);
    let all = origins(entries, money);
    let mut left: Vec<usize> = all.keys().copied().filter(|&i| entries[i].year() == year && entries[i].kind != Kind::Moved).collect();
    left.sort_by(|&a, &b| entries[a].when().cmp(&entries[b].when()));
    let mut rows = vec![COINS.iter().map(|c| word(&format!("earnings.table.{c}"))).collect::<Vec<_>>()];
    for i in left {
        let (e, o) = (&entries[i], &all[&i]);
        let row = |amount: &str, came: &str, from: &str, brought: i64, cost: String, gain: String, long: &str, note: String| {
            let end = [typed(&e.wallet), plain(brought), cost, gain, if long.is_empty() { String::new() } else { word(long) }, note];
            let mut cells = vec![typed(&e.unit), amount.to_string(), came.to_string(), e.day.clone(), typed(from), typed(&e.who)];
            cells.extend(end);
            cells
        };
        for p in &o.pieces {
            let from = &entries[p.from];
            let long = if p.long { "earnings.table.yes" } else { "earnings.table.no" };
            rows.push(if from.gift {
                row(&p.amount, &from.day, &from.who, p.brought, String::new(), String::new(), "", word("earnings.gift_gain"))
            } else {
                row(&p.amount, &from.day, &from.who, p.brought, plain(p.cost), plain(p.brought - p.cost), long, String::new())
            });
        }
        if !o.missing.is_empty() {
            let rest = e.net(money) - o.pieces.iter().map(|p| p.brought).sum::<i64>();
            rows.push(row(&o.missing, "", "", rest, String::new(), String::new(), "", word("earnings.table.unknown")));
        }
    }
    (rows.len() > 1).then(|| table(&rows))
}

/// The year's sums and how they were counted, to read first.
fn read_first(entries: &[Entry], year: &str, money: &str, say: Say) -> String {
    let word = |key: &str| say(key, &[]);
    let s = sums(entries, year, money);
    let amount = |c: i64| format!("{}{}", if c < 0 { "-" } else { "" }, dollars(c.abs()));
    let mut lines = vec![say("earnings.save_title", &[("year", year)]), word("earnings.save_about"), String::new()];
    for (key, c) in [("came_in", s.came_in), ("gifts", s.gifts), ("paid", s.paid), ("sold", s.sold), ("table.gain_all", s.gain), ("table.gain_long", s.gain_long)] {
        lines.push(format!("{}: {}", word(&format!("earnings.{key}")), amount(c)));
    }
    for (key, n) in [("table.gain_unknown", s.gain_unknown), ("table.unfinished", s.unfinished)] {
        if n > 0 {
            lines.push(format!("{}: {n}", word(&format!("earnings.{key}"))));
        }
    }
    lines.extend([String::new(), word("earnings.sums_note"), word("earnings.first_out")]);
    if entries.iter().any(|e| e.kind == Kind::Waiting && e.year() == year) {
        lines.push(word("earnings.table.waiting_note"));
    }
    lines.iter().map(|l| format!("{l}\r\n")).collect()
}

/// The files of `year` for a tax adviser, each with its name: what to read first, every entry, and the coins that left.
pub fn files(entries: &[Entry], year: &str, money: &str, say: Say) -> Vec<(String, String)> {
    let name = |key: &str, end: &str| format!("{}.{end}", say(key, &[]));
    let mut out = vec![
        (name("earnings.save_read", "txt"), "\u{feff}".to_string() + &read_first(entries, year, money, say)),
        (name("earnings.save_all", "csv"), everything(entries, year, money, say)),
    ];
    out.extend(coins(entries, year, money, say).map(|t| (name("earnings.save_coins", "csv"), t)));
    out
}
