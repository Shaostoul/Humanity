//! A server's books (server_books.rs) against scripts/tests/fixtures/server-books-v1.json, whose bytes
//! and sums the web twin worked out: neither half checks itself. The same file drives
//! scripts/tests/server-books-web.test.js. Every rule was switched off once and its test seen to fail
//! (docs/design/money-page.md, "Checks").

use super::*;

/// The fixture. `serde_json::Value` throughout: a change is made to the JSON and then read as books, the
/// way a stored draft is.
fn fixture() -> serde_json::Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/server-books-v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the books fixture")).expect("the books fixture is JSON")
}

fn books_of(v: &serde_json::Value) -> Books {
    serde_json::from_value(v.clone()).expect("the fixture's books read")
}

fn day(v: &serde_json::Value) -> i64 {
    parse_date(v.as_str().expect("a day")).expect("a real day")
}

/// The sample with one row of the fixture's changes made to it.
fn changed(fix: &serde_json::Value, row: &serde_json::Value) -> Books {
    let mut out = fix["books"].clone();
    for c in row["change"].as_array().expect("a list of changes") {
        let list = out[c["list"].as_str().expect("a list")].as_array_mut().expect("one of the four lists");
        if c["add"].is_object() {
            list.push(c["add"].clone());
            continue;
        }
        let at = list.iter().position(|l| l["id"] == c["id"]).expect("the fixture names a line that is there");
        if c["remove"] == true {
            list.remove(at);
            continue;
        }
        for (k, v) in c["set"].as_object().expect("fields to set") {
            list[at][k] = v.clone();
        }
    }
    books_of(&out)
}

fn named(p: &Problem) -> serde_json::Value {
    serde_json::json!({ "code": p.code, "list": p.list.as_str(), "id": p.id })
}

#[test]
fn the_sample_is_the_same_bytes_as_the_websites() {
    let fix = fixture();
    let sample = books_of(&fix["books"]);
    let bytes = encode(&sample).unwrap();
    assert_eq!(hex::encode(&bytes), fix["payload_hex"].as_str().unwrap());
    assert_eq!(decode(&bytes, day(&fix["today"])).unwrap(), sample);
    // A draft is kept as JSON, with the empty fields left out too.
    assert_eq!(serde_json::to_value(&sample).unwrap(), fix["books"]);
}

#[test]
fn a_line_that_is_not_right_is_refused_by_its_reason() {
    let fix = fixture();
    let today = day(&fix["today"]);
    for r in fix["refused"].as_array().unwrap() {
        let b = changed(&fix, r);
        let want = serde_json::json!({ "code": r["code"], "list": r["list"], "id": r["id"] });
        assert_eq!(problem(&b, today).as_ref().map(named), Some(want.clone()), "{}", r["why"]);
        assert_eq!(decode(&encode(&b).unwrap(), today).as_ref().map_err(named), Err(want), "{}, read from bytes", r["why"]);
    }
    for a in fix["allowed"].as_array().unwrap() {
        assert_eq!(problem(&changed(&fix, a), today), None, "{}", a["why"]);
    }
}

#[test]
fn bytes_that_are_not_the_one_form_are_refused() {
    let fix = fixture();
    let today = day(&fix["today"]);
    for b in fix["bytes"].as_array().unwrap() {
        let read = decode(&hex::decode(b["hex"].as_str().unwrap()).unwrap(), today);
        assert_eq!(read.err().map(|p| p.code), b["code"].as_str(), "{}", b["why"]);
    }
    assert_eq!(decode(&vec![0; PAYLOAD_MAX + 1], today).unwrap_err().code, "too_big");
}

#[test]
fn more_lines_than_the_limits_are_refused() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let sample = books_of(&fix["books"]);
    let entries = |n: usize| Books {
        entries: (0..n).map(|i| Entry { id: format!("x{i}"), ..sample.entries[5].clone() }).collect(),
        ..sample.clone()
    };
    assert_eq!(problem(&entries(ENTRIES_MAX), today), None);
    assert_eq!(problem(&entries(ENTRIES_MAX + 1), today).unwrap().code, "too_many");
    let holdings = (0..=HOLDINGS_MAX).map(|i| Holding { id: format!("x{i}"), ..sample.holdings[0].clone() }).collect();
    assert_eq!(problem(&Books { holdings, ..sample.clone() }, today).unwrap().code, "too_many");
    let items = (0..=ITEMS_MAX).map(|i| Item { id: format!("x{i}"), ..sample.items[0].clone() }).collect();
    assert_eq!(problem(&Books { items, entries: Vec::new(), ..sample.clone() }, today).unwrap().code, "too_many");
    let books = (0..=BOOKS_MAX).map(|i| Book { id: format!("x{i}"), ..sample.books[0].clone() }).collect();
    assert_eq!(problem(&Books { books, ..Books::default() }, today).unwrap().code, "too_many");
}

/// "A published line is never quietly changed": the fixture's changes against the sample as published.
#[test]
fn a_published_line_stays_and_only_a_dated_mark_is_added() {
    let fix = fixture();
    let (today, was_day) = (day(&fix["today"]), day(&fix["was_day"]));
    let sample = books_of(&fix["books"]);
    for a in fix["after"].as_array().unwrap() {
        let now = changed(&fix, a);
        let got = refusal_after(&sample, was_day, &now, today);
        assert_eq!(got.as_ref().map(named).unwrap_or(serde_json::Value::Null), a["refusal"], "{}", a["why"]);
        if got.is_none() {
            assert_eq!(problem(&now, today), None, "{}: right in itself too", a["why"]);
        }
    }
}

#[test]
fn a_draft_brought_onto_what_is_published_keeps_the_rule_and_its_own_lines() {
    let fix = fixture();
    let (today, was_day) = (day(&fix["today"]), day(&fix["was_day"]));
    let sample = books_of(&fix["books"]);
    for a in fix["after"].as_array().unwrap() {
        let draft = changed(&fix, a);
        let out = onto_published(&sample, &draft);
        let p = refusal_after(&sample, was_day, &out, today);
        if a["why"].as_str().unwrap().contains("dated before") {
            assert_eq!(p.unwrap().code, "mark", "{}: the draft's own day is refused, not hidden", a["why"]);
        } else {
            assert_eq!(p, None, "{}", a["why"]);
        }
        if a["refusal"].is_null() {
            assert_eq!(out, draft, "{}", a["why"]);
        }
    }
    // A draft made before another computer published: the lines it never saw are kept.
    let mut old = sample.clone();
    old.books.retain(|b| b.id != "prints");
    old.entries.retain(|e| e.book != "prints");
    old.holdings.clear();
    let out = onto_published(&sample, &old);
    assert_eq!(refusal_after(&sample, was_day, &out, today), None);
    assert!(out.books.iter().any(|b| b.id == "prints") && out.entries.iter().any(|e| e.id == "e-9") && out.holdings.len() == 3);
}

/// A COIN'S BOOK IS NEVER THE SERVER'S MONEY: whatever is in it, the server's month and its bars are the
/// same as without it, and its own sums stay in the currencies they were paid in.
#[test]
fn a_coins_book_is_apart_from_the_servers_money() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let b = books_of(&fix["books"]);
    let mut without = b.clone();
    without.books.retain(|k| k.coin.is_empty());
    without.entries.retain(|e| e.book != "coin");
    without.holdings.retain(|h| h.book != "coin");
    assert_eq!(ordinary_month(&b), ordinary_month(&without));
    for way in [Way::In, Way::Out] {
        let (x, y) = (group(&b, "running", way, today), group(&without, "running", way, today));
        assert_eq!((x.month, x.total, x.bars.len()), (y.month, y.total, y.bars.len()));
    }
    let bars = coin_bars(&b, "coin");
    let named: Vec<_> = bars.iter().map(|x| serde_json::json!({ "kind": x.kind.as_str(), "who": x.who, "count": x.count, "sums": x.sums, "coins": x.coins, "entries": x.entries, "kinds": x.kinds })).collect();
    assert_eq!(serde_json::Value::from(named), fix["coin_bars"]);
    // In plain numbers, so the fixture is not its own judge: 0.2 SOL and 30 dollars were paid for two
    // promotions, and the line with a zero too many is not in either.
    let paid = bars.iter().find(|x| x.kind == CoinKind::Promotions).unwrap();
    assert_eq!((paid.count, paid.sums.clone()), (2, vec![("SOL".into(), "0.2".into()), ("USD".into(), "30".into())]));
    assert_eq!(paid.entries.len(), 3, "the corrected line is still listed");
    let coin = b.books.iter().find(|k| k.coin == "SMPL").unwrap();
    assert_ne!(coin.note_for("zh"), coin.note);
    assert_eq!(coin.note_for("fr"), coin.note, "never nothing");
}

/// THE SAME WORD ON BOTH SIDES, AND THE FIGURES NEVER MIX (operator, 2026-12-23): a coin's fee is a
/// commission and so may be a line of the server's own income. The server's counts in its month and its
/// bars; the coin's moves neither, whatever it comes to.
#[test]
fn a_coins_commission_and_the_servers_own_never_mix() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let b = books_of(&fix["books"]);
    let line = b.items.iter().find(|i| i.id == "i-tips").unwrap();
    let mut own = b.clone();
    own.items.push(Item { id: "x".into(), paid_to_or_by: "Sample Store".into(), kind: "commission".into(), amount: "2.50".into(), ..line.clone() });
    assert_eq!(problem(&own, today), None, "a shop's commission needs no new code");
    assert_eq!(ordinary_month(&own).0, ordinary_month(&b).0 + 250);
    let income = |b: &Books| group(b, "running", Way::In, today);
    assert_eq!(income(&own).bars.iter().find(|x| x.who == "Sample Store").unwrap().kinds, ["commission"]);
    // Ten thousand times the coin's fee, and the server's figures are the same to the cent.
    let mut rich = own.clone();
    for e in rich.entries.iter_mut().filter(|e| e.book == "coin" && e.kind == "commission") {
        e.amount = "12500".into();
        e.usd_then = "999999".into();
    }
    assert_eq!(problem(&rich, today), None);
    assert_ne!(coin_bars(&rich, "coin"), coin_bars(&own, "coin"));
    assert_eq!((ordinary_month(&rich), income(&rich)), (ordinary_month(&own), income(&own)));
}

/// The kinds of income under a name: of the lines that stand, or of all of them when none does.
#[test]
fn a_name_says_what_kinds_of_income_it_is() {
    let fix = fixture();
    let today = day(&fix["today"]);
    for k in fix["kinds"].as_array().unwrap() {
        let b = changed(&fix, k);
        let (book, who) = (k["book"].as_str().unwrap(), k["who"].as_str().unwrap());
        let sides = [Way::In, Way::Out].into_iter().flat_map(|way| group(&b, book, way, today).bars).map(|x| (x.who, x.kinds));
        let coin = coin_bars(&b, book).into_iter().map(|x| (x.who, x.kinds));
        let got = if book == "coin" { coin.collect::<Vec<_>>() } else { sides.collect() };
        assert_eq!(serde_json::json!(got.iter().find(|(name, _)| name == who).unwrap().1), k["kinds"], "{}", k["why"]);
    }
}

/// What is held: a trade says it too, and only the newest known of a thing can be old.
#[test]
fn what_is_held_and_when_it_is_old() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let mut b = books_of(&fix["books"]);
    for id in ["coin", "prints"] {
        let got: Vec<_> = held(&b, id, today)
            .iter()
            .map(|h| serde_json::json!({ "what": h.what, "amount": h.amount, "as_of": h.as_of, "corrected": h.corrected, "stale": h.stale }))
            .collect();
        assert_eq!(serde_json::Value::from(got), fix["held"][id], "{id}");
    }
    b.holdings.retain(|h| h.id != "h-3");
    let h = held(&b, "coin", today);
    assert_eq!((h[0].as_of.as_str(), h[0].stale), ("2026-11-20", true), "32 days after the sale that left it");
    assert!(!held(&b, "coin", today - 1)[0].stale && !h[1].stale);
}

/// A yearly bill counts one twelfth in an ordinary month; a book that does not count is not in it.
#[test]
fn an_ordinary_month_is_the_counting_books_and_a_yearly_bill_is_one_twelfth() {
    let fix = fixture();
    let mut b = books_of(&fix["books"]);
    let (come_in, go_out) = ordinary_month(&b);
    assert_eq!(serde_json::json!({ "in": come_in, "out": go_out }), fix["ordinary_month"]);
    // Again in plain numbers, so the fixture is not its own judge: 43.21 a year, then 3.50, 22.31 and 8
    // a month go out; 11.40 and 4.02 come in. The other two books' money is not in it.
    assert_eq!(go_out, 4321 / 12 + 350 + 2231 + 800);
    assert_eq!(come_in, 1140 + 402);
    b.books[0].counts_for_server = false;
    assert_eq!(ordinary_month(&b), (0, 0));
}

#[test]
fn the_bars_are_the_same_as_the_websites() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let b = books_of(&fix["books"]);
    for g in fix["groups"].as_array().unwrap() {
        let way = if g["way"] == "in" { Way::In } else { Way::Out };
        let got = group(&b, g["book"].as_str().unwrap(), way, today);
        let bars: Vec<_> = got
            .bars
            .iter()
            .map(|r| serde_json::json!({ "who": r.who, "month": r.month, "total": r.total, "share": r.share, "items": r.items, "entries": r.entries, "kinds": r.kinds }))
            .collect();
        let got = serde_json::json!({ "book": g["book"], "way": g["way"], "month": got.month, "total": got.total, "by_total": got.by_total, "bars": bars });
        assert_eq!(&got, g);
    }
    let out = group(&b, "running", Way::Out, today);
    let bar = |g: &Group, who: &str| g.bars.iter().find(|r| r.who == who).cloned();
    assert!(bar(&out, "Sample Video").is_some() && bar(&group(&b, "running", Way::In, today), "Sample Video").is_some(), "a cost and an income of one name are two bars");
    // The whole of a yearly bill is in the history once; the line with a zero too many is not in it.
    assert_eq!(bar(&out, "Sample Names").unwrap().total, 4321);
    let hosting = bar(&out, "Sample Hosting").unwrap();
    assert_eq!(hosting.total, 1700 + 1700 + 2260);
    assert_eq!(out.total, 4321 + 5660 + 6107);
    let months: Vec<_> = by_month(&b, &hosting.entries).into_iter().map(|(month, total, entries)| serde_json::json!({ "month": month, "total": total, "entries": entries })).collect();
    assert_eq!(serde_json::Value::from(months), fix["by_month"]);
    assert_eq!(holdings_of(&b, "prints"), vec![1, 0], "the newest first");
    assert_eq!(group(&b, "running", Way::Out, today).bars.iter().map(|r| r.entries.len()).sum::<usize>(), 6, "nothing of another book");
}

#[test]
fn the_next_day_the_amounts_and_their_words() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let item = books_of(&fix["books"]).items[1].clone();
    for d in fix["due"].as_array().unwrap() {
        let every = if d["every"] == "year" { Every::Year } else { Every::Month };
        let i = Item { next_due: d["next_due"].as_str().unwrap().into(), every, ..item.clone() };
        assert_eq!(i.due_from(today).map(date_string).unwrap_or_default(), d["due"], "{} {}", d["next_due"], d["every"]);
    }
    for a in fix["amounts"].as_array().unwrap() {
        assert_eq!(cents(a["text"].as_str().unwrap()), a["cents"].as_i64(), "{}", a["text"]);
    }
    for d in fix["dollars"].as_array().unwrap() {
        assert_eq!(dollars(d["cents"].as_i64().unwrap()), d["text"]);
    }
    assert_eq!(amount_words("1234567.5", "EUR"), "1,234,567.5 EUR");
    assert_eq!(amount_words("24.9", "USD"), "$24.90");
}

/// "Paid" offers a payment and nothing more: the books are as they were until the owner adds it.
#[test]
fn paid_offers_the_usual_amount_and_moves_the_next_day_on() {
    let fix = fixture();
    let today = day(&fix["today"]);
    let mut b = books_of(&fix["books"]);
    let mail = b.items[1].clone();
    let e = paid_entry(&mail, "new", today);
    assert_eq!((e.date.as_str(), e.amount.as_str(), e.paid_to_or_by.as_str(), e.regular_item.as_str()), ("2026-11-30", "3.5", "Sample Names", "i-mail"));
    assert_eq!(paid_entry(&b.items[0], "new", today).date, "2026-12-22", "today, when it is paid early");
    let tips = paid_entry(b.items.iter().find(|i| i.id == "i-tips").unwrap(), "new-2", today);
    assert_eq!(tips.kind, "tips", "money received is the kind its regular line is");
    assert_eq!(due_after_paid(&mail), "2026-12-30");
    assert_eq!(due_after_paid(&b.items[0]), "2028-03-09");
    b.entries.extend([e, tips]);
    assert_eq!(problem(&b, today), None);
}

/// The books of a signed object are read from what was signed, with its own day.
#[test]
fn a_signed_version_reads_back_with_its_day() {
    let fix = fixture();
    let b = books_of(&fix["books"]);
    let at = day(&fix["today"]) as u64 * 86_400_000 + 1_000;
    let key = crate::pq_crypto::DilithiumKeypair::from_seed(&[7; 32]);
    let o = to_sign(&b, at).unwrap().sign(&key).unwrap();
    assert!(o.verify_signature().is_ok() && o.check_canonical().is_ok());
    assert_eq!(read(&o), Ok((b.clone(), at)));
    let other = ObjectBuilder::new("server_books_v2").created_at(at).payload_raw(encode(&b).unwrap()).sign(&key).unwrap();
    assert_eq!(read(&other).unwrap_err().code, "shape");
    let undated = ObjectBuilder::new(OBJECT_TYPE).payload_raw(encode(&b).unwrap()).sign(&key).unwrap();
    assert_eq!(read(&undated).unwrap_err().code, "shape");
    // Books belong to no space, channel or other object.
    let loose = || ObjectBuilder::new(OBJECT_TYPE).created_at(at).payload_raw(encode(&b).unwrap());
    for o in [loose().space_id("a"), loose().channel_id("a"), loose().reference(&"ab".repeat(32))] {
        assert_eq!(read(&o.sign(&key).unwrap()).unwrap_err().code, "shape");
    }
}
