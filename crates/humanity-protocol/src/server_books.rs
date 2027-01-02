//! A server's books (2026-12-22, docs/design/money-page.md): what running a server costs, what comes
//! in, and every payment its owner chose to write down, published by the owner for anyone to read.
//! This file is what the app and the server agree on: the shape and its limits, the one encoding, the
//! rule that a published line is never quietly changed, and the arithmetic of the page.
//! `web/shared/server-books.js` is its twin; `scripts/tests/fixtures/server-books-v1.json` holds the
//! two to the same bytes, the same refusals and the same sums.
//!
//! WHAT IT IS. One signed object of the type [`OBJECT_TYPE`], written by the server owner's key, that
//! holds the whole of the books as they stand: the server keeps the newest one and nothing else
//! (src/relay/storage/server_books.rs). Its payload is a CBOR map of four lists:
//! - `books`: any number, in the order the page shows them. Each is its own part of the page, with a
//!   note above its rows. `counts_for_server` says whether it enters "an ordinary month" and the
//!   sentence that compares income with costs: a book for something else the owner does does not.
//! - `items`: the regular costs and income, by the month or by the year.
//! - `entries`: what happened, one line for each payment. Nothing here is ever written by a schedule.
//! - `holdings`: something held on a day.
//!
//! A KIND OF INCOME. A line for money that comes in says what kind it is ([`Item::kind`], [`Entry::kind`]):
//! tips, ad income, a commission, and whatever is added later. The kinds are data, not code: the ids an
//! editor offers are in `data/donate/income_kinds.json`, and each has its name and one plain sentence as
//! words (`books.kind_<id>`, `books.kind_<id>_what`). Here a kind is only an id, so books with a kind this
//! app has no words for are still read and shown. Nothing is ever summed by kind: a coin's fee and the
//! server's own income may both be a commission, and their figures stay in their own books.
//!
//! A COIN'S BOOK (`Book::coin` is the coin's short name) is for what an owner earns from a coin and pays
//! to have it talked about. It is kept apart from the server's money by the shape and not by care
//! (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md, "What the page must
//! do"):
//! - it can never count for the server, and it holds no regular lines, so no month of the server's can be
//!   said to be paid by it;
//! - it must have a note, which the page shows above its first figure in the reader's language;
//! - a trade says both sides and what is held after it, in the one line ([`Entry::coin_amount`],
//!   [`Entry::held_after`]), so no sale is written down without what is left;
//! - a paid promotion says who was paid, how much, where the post is, and whether the post says it was
//!   paid ([`Entry::promotion`]);
//! - its sums are kept by currency ([`coin_bars`]) and never turned into dollars, so the page works out no
//!   profit, no share, and nothing that could be added to the server's costs.
//!
//! LINES THAT STAY. Once a line is published its facts never change and it never goes away
//! ([`refusal_after`], checked by the server before it takes a new version). A correction marks the
//! line with a date (`corrected`, and `replaced_by` when another line stands in for it); a regular
//! item ends (`ended`). A marked line counts in no total and is still shown. Only an item's
//! `next_due` and `link`, and a book's title, note and order, may change.
//!
//! ONE FORM. [`decode`] takes only the exact bytes [`encode`] would write for what they hold: an empty
//! field written out, a null, a field nobody knows, are refused, so every reader shows the same books.
//!
//! MONEY is decimal text, never a float. Totals are whole US cents. A line in another currency carries
//! what it was worth in US dollars (`usd_then`, `usd_about`), given by the owner: nothing here asks
//! anyone for an exchange rate.
//!
//! DAYS are day numbers since 1970-01-01 (`calendar::parse_date`), so neither app depends on a clock's
//! time zone for the arithmetic.

use std::collections::{BTreeMap, HashMap, HashSet};

use ciborium::Value;
use serde::{Deserialize, Serialize};

use crate::calendar::{civil_from_days, date_string, days_from_civil, days_in_month, parse_date, words_ok};
use crate::encoding::{from_canonical_bytes, to_canonical_bytes};
use crate::object::{Object, ObjectBuilder};

/// The signed object's type.
pub const OBJECT_TYPE: &str = "server_books_v1";

/// The most books, regular items, payments and holdings one version holds, and the most bytes its
/// payload may take (the server's own limit for any signed object, checked again by the reader, so a
/// server that sends more is not drawn). About ten years of ten payments a month.
pub const BOOKS_MAX: usize = 20;
pub const ITEMS_MAX: usize = 200;
pub const ENTRIES_MAX: usize = 1_500;
pub const HOLDINGS_MAX: usize = 200;
pub const PAYLOAD_MAX: usize = 256 * 1024;

/// The longest texts, in characters.
pub const ID_MAX: usize = 32;
pub const TITLE_MAX: usize = 80;
pub const NAME_MAX: usize = 80;
pub const WHO_MAX: usize = 60;
pub const BOOK_NOTE_MAX: usize = 2_000;
pub const NOTE_LANGUAGES_MAX: usize = 20;
pub const COVERS_MAX: usize = 120;
pub const ENTRY_NOTE_MAX: usize = 200;
pub const LINK_MAX: usize = 300;

/// The most one line may say it is worth: ten million dollars, in cents. It keeps every total a whole
/// number both apps hold exactly.
pub const CENTS_MAX: i64 = 1_000_000_000;

/// Money in or money out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    In,
    #[default]
    Out,
}

/// How often a regular item comes round.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Every {
    #[default]
    Month,
    Year,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// One book: its own part of the page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub id: String,
    pub title: String,
    /// Shown above the book's rows, always.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// The note in other languages, by the language's code ("zh"). A reader without one there sees `note`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub note_in: BTreeMap<String, String>,
    /// Whether it enters "an ordinary month" and its sentence.
    #[serde(default, skip_serializing_if = "is_false")]
    pub counts_for_server: bool,
    /// The short name of the coin this book is about; empty for every other book.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub coin: String,
    /// A coin's book: which wallets its figures count, in the owner's words ("Every wallet I use").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub covers: String,
    /// Its owner says every line since this day is here. Then a month with nothing is nothing, and not
    /// a month nobody wrote down ([`income_by_month`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub complete_since: String,
}

impl Book {
    /// The note as a reader of `language` sees it: in their language, or as it was first written.
    pub fn note_for(&self, language: &str) -> &str {
        self.note_in.get(language).unwrap_or(&self.note)
    }
}

/// A regular cost or a regular income.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub book: String,
    pub name: String,
    /// Who is paid, or how the money comes in: the bar it sits under.
    pub paid_to_or_by: String,
    pub in_or_out: Way,
    /// What kind of income it is: an id, there exactly when it is money in.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    pub amount: String,
    pub currency: String,
    /// About what it is in US dollars, when `currency` is not USD.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub usd_about: String,
    pub every: Every,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub next_due: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// The day it ended: it counts no more, and is still shown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ended: String,
    /// The item that took its place (a new price), when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub replaced_by: String,
}

/// One payment made or received. In a coin's book it may also be a trade (`coin_amount` of the coin bought
/// for `amount`, or sold for it) or a paid promotion; the page draws each kind apart ([`coin_bars`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub book: String,
    pub date: String,
    pub name: String,
    pub paid_to_or_by: String,
    pub in_or_out: Way,
    /// What kind of income it is: an id, there exactly when it is money in and no trade.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    pub amount: String,
    pub currency: String,
    /// What it was worth in US dollars that day, when `currency` is not USD. A coin's book may leave it
    /// out: its sums are kept by currency.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub usd_then: String,
    /// The regular item it paid, when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub regular_item: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// A trade: how much of the book's coin was bought (money out) or sold (money in).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub coin_amount: String,
    /// A trade: how much of the coin its owner held after it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub held_after: String,
    /// A promotion its owner paid for: `paid_to_or_by` is the account or group it appeared in.
    #[serde(default, skip_serializing_if = "is_false")]
    pub promotion: bool,
    /// A promotion: the owner says the post itself says it was paid for.
    #[serde(default, skip_serializing_if = "is_false")]
    pub post_says_paid: bool,
    /// A promotion: the post.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// The day its owner said the line is not right: it counts no more, and is still shown.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub corrected: String,
    /// The line that stands in for it, when there is one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub replaced_by: String,
}

/// After this many days a holding is marked as not updated since its day.
pub const HOLDING_STALE_DAYS: i64 = 31;

/// Something held on a day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holding {
    pub id: String,
    pub book: String,
    pub what: String,
    pub amount: String,
    pub as_of: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub corrected: String,
}

/// The whole of a server's books.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Books {
    pub books: Vec<Book>,
    pub items: Vec<Item>,
    pub entries: Vec<Entry>,
    pub holdings: Vec<Holding>,
}

// ── What is refused ─────────────────────────────────────────────────────────────────────────────

/// Which of the four lists a line is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum List {
    #[serde(rename = "books")]
    Whole,
    Book,
    Item,
    Entry,
    Holding,
}

impl List {
    pub fn as_str(self) -> &'static str {
        match self {
            List::Whole => "books",
            List::Book => "book",
            List::Item => "item",
            List::Entry => "entry",
            List::Holding => "holding",
        }
    }
}

/// Why books are refused: a code each app has plain words for (`books.problem_<code>` in
/// data/i18n/en.json), the list and the line it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub list: List,
    /// The line's id, or empty.
    pub id: String,
}

impl Problem {
    fn new(code: &'static str, list: List, id: &str) -> Problem {
        Problem { code, list, id: id.to_string() }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.id.is_empty() {
            write!(f, "{} ({})", self.code, self.list.as_str())
        } else {
            write!(f, "{} ({} {})", self.code, self.list.as_str(), self.id)
        }
    }
}

/// An id: 1 to [`ID_MAX`] of a-z, 0-9 and "-".
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= ID_MAX && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A currency's code, or a coin's short name: 2 to 10 of A-Z and 0-9 ("USD", "EUR", "SOL").
pub fn is_currency(c: &str) -> bool {
    (2..=10).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// A language's code: 2 to 8 of a-z and "-", as the files in data/i18n are named.
pub fn is_language(code: &str) -> bool {
    (2..=8).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

/// A web address a person may open: https, printable ASCII, no quote, angle bracket, backslash or space.
pub fn is_link(link: &str) -> bool {
    link.len() <= LINK_MAX
        && link.strip_prefix("https://").is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
        && link.bytes().all(|b| (0x21..=0x7e).contains(&b) && !matches!(b, b'"' | b'<' | b'>' | b'\\' | b'`'))
}

/// The marks nobody sees: those that turn the text after them round (with one in a name, an amount could
/// be made to read as another), and the two spaces of no width (two bars with one name).
fn unseen(c: char) -> bool {
    matches!(c, '\u{061c}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// Words that may be shown: at most `max` characters, no spaces at either end, no control characters
/// (a note may have line breaks), nothing unseen ([`unseen`]).
pub fn words(text: &str, max: usize, lines: bool) -> bool {
    words_ok(text, max, lines) && !text.contains('\t') && text.trim() == text && !text.chars().any(unseen)
}

/// The value of an amount in hundredths, when `text` is one with at most two digits after the dot:
/// `0` or up to 8 digits not starting with 0, then optionally "." and one or two digits. More than
/// nothing, and at most [`CENTS_MAX`].
pub fn cents(text: &str) -> Option<i64> {
    let (whole, fraction) = split_amount(text, 2)?;
    if whole.len() > 8 {
        return None;
    }
    let hundredths = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().ok()? * 10,
        _ => fraction.parse::<i64>().ok()?,
    };
    let c = whole.parse::<i64>().ok()? * 100 + hundredths;
    (1..=CENTS_MAX).contains(&c).then_some(c)
}

/// The digits before and after the dot of a plain amount: `0` or 1 to 15 digits not starting with 0,
/// then optionally "." and 1 to `decimals` digits.
fn split_amount(text: &str, decimals: usize) -> Option<(&str, &str)> {
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return None,
        Some((w, f)) => (w, f),
        None => (text, ""),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let whole_ok = whole == "0" || (!whole.is_empty() && whole.len() <= 15 && digits(whole) && !whole.starts_with('0'));
    (whole_ok && digits(fraction) && fraction.len() <= decimals).then_some((whole, fraction))
}

/// Is `text` a plain amount of any currency or thing: more than nothing, at most 15 digits before the
/// dot and 9 after it?
pub fn is_amount(text: &str) -> bool {
    split_amount(text, 9).is_some_and(|(w, f)| w.bytes().chain(f.bytes()).any(|b| b != b'0'))
}

/// What a line comes to in US cents: its own amount in dollars, or what its owner said it was worth.
/// None when the line is not a right one.
fn line_cents(amount: &str, currency: &str, usd: &str) -> Option<i64> {
    if currency == "USD" {
        if usd.is_empty() { cents(amount) } else { None }
    } else if is_currency(currency) && is_amount(amount) {
        cents(usd)
    } else {
        None
    }
}

impl Item {
    /// What it comes to each time, in US cents (0 for a line that is not right, which no reader keeps).
    pub fn cents(&self) -> i64 {
        line_cents(&self.amount, &self.currency, &self.usd_about).unwrap_or(0)
    }

    /// The day it is next due on or after `today`: its own `next_due`, moved on by whole months or years
    /// while it lies in the past, so an owner who has not opened the editor for a while still shows when
    /// the bill comes round. None when no day was given or the item has ended.
    pub fn due_from(&self, today: i64) -> Option<i64> {
        if !self.ended.is_empty() {
            return None;
        }
        let first = parse_date(&self.next_due)?;
        if first >= today {
            return Some(first);
        }
        let step = match self.every {
            Every::Month => 1,
            Every::Year => 12,
        };
        let (y0, m0, _) = civil_from_days(first);
        let (y1, m1, _) = civil_from_days(today);
        let months = (y1 - y0) * 12 + m1 as i64 - m0 as i64;
        // The first whole number of steps that could reach today, then one more if the day is still short.
        let n = months.div_euclid(step) * step;
        let day = add_months(first, n);
        Some(if day >= today { day } else { add_months(first, n + step) })
    }
}

impl Entry {
    /// Is it a trade of the coin its book is about?
    pub fn is_trade(&self) -> bool {
        !self.coin_amount.is_empty() || !self.held_after.is_empty()
    }

    /// What it came to, in US cents (0 for a line that is not right, which no reader keeps).
    pub fn cents(&self) -> i64 {
        line_cents(&self.amount, &self.currency, &self.usd_then).unwrap_or(0)
    }
}

/// The day `n` months after `day`: the same day of the month, or the month's last day when it is shorter.
pub fn add_months(day: i64, n: i64) -> i64 {
    let (y, m, d) = civil_from_days(day);
    let months = y * 12 + (m as i64 - 1) + n;
    let (y, m) = (months.div_euclid(12), months.rem_euclid(12) as u32 + 1);
    days_from_civil(y, m, d.min(days_in_month(y, m)))
}

/// The first problem in books published on `day`, or None when every line is right.
pub fn problem(b: &Books, day: i64) -> Option<Problem> {
    let whole = |code| Some(Problem::new(code, List::Whole, ""));
    if b.books.len() > BOOKS_MAX || b.items.len() > ITEMS_MAX || b.entries.len() > ENTRIES_MAX || b.holdings.len() > HOLDINGS_MAX {
        return whole("too_many");
    }
    // A date that has happened: up to a day past the publishing day, for a zone ahead of the server's.
    let past = |d: &str| parse_date(d).is_some_and(|d| d <= day + 1);
    let mark = |d: &str| d.is_empty() || past(d);

    let mut books: HashMap<&str, &Book> = HashMap::new();
    for k in &b.books {
        let bad = |code| Some(Problem::new(code, List::Book, &k.id));
        if !is_id(&k.id) || books.insert(&k.id, k).is_some() {
            return bad("id");
        }
        let notes = k.note_in.iter().all(|(code, n)| is_language(code) && !n.is_empty() && words(n, BOOK_NOTE_MAX, true));
        if k.title.is_empty() || !words(&k.title, TITLE_MAX, false) || !words(&k.note, BOOK_NOTE_MAX, true) || !notes || k.note_in.len() > NOTE_LANGUAGES_MAX {
            return bad("words");
        }
        if !mark(&k.complete_since) {
            return bad("date");
        }
        if k.coin.is_empty() {
            if !k.covers.is_empty() {
                return bad("coin_book");
            }
            continue;
        }
        if !is_currency(&k.coin) || k.counts_for_server {
            return bad("coin_book");
        }
        if k.note.is_empty() {
            return bad("coin_note");
        }
        // A figure that does not say what it counts can mislead while every line of it is true.
        if k.covers.is_empty() {
            return bad("coin_covers");
        }
        if !words(&k.covers, COVERS_MAX, false) {
            return bad("words");
        }
    }

    let items: HashMap<&str, &Item> = b.items.iter().map(|i| (i.id.as_str(), i)).collect();
    if items.len() != b.items.len() {
        return whole("id");
    }
    for i in &b.items {
        let bad = |code| Some(Problem::new(code, List::Item, &i.id));
        if !is_id(&i.id) {
            return bad("id");
        }
        match books.get(i.book.as_str()) {
            None => return bad("no_book"),
            Some(k) if !k.coin.is_empty() => return bad("coin_book"),
            Some(_) => {}
        }
        if i.name.is_empty() || !words(&i.name, NAME_MAX, false) || i.paid_to_or_by.is_empty() || !words(&i.paid_to_or_by, WHO_MAX, false) {
            return bad("words");
        }
        if !kind_fits(&i.kind, i.in_or_out == Way::In) {
            return bad("kind");
        }
        if line_cents(&i.amount, &i.currency, &i.usd_about).is_none() {
            return bad("amount");
        }
        if !(i.next_due.is_empty() || parse_date(&i.next_due).is_some()) || !mark(&i.ended) {
            return bad("date");
        }
        if !(i.link.is_empty() || is_link(&i.link)) {
            return bad("link");
        }
        if !i.replaced_by.is_empty() && (i.ended.is_empty() || i.replaced_by == i.id || !items.contains_key(i.replaced_by.as_str())) {
            return bad("replaced");
        }
    }

    let entries: HashSet<&str> = b.entries.iter().map(|e| e.id.as_str()).collect();
    if entries.len() != b.entries.len() {
        return whole("id");
    }
    for e in &b.entries {
        let bad = |code| Some(Problem::new(code, List::Entry, &e.id));
        if !is_id(&e.id) {
            return bad("id");
        }
        let Some(book) = books.get(e.book.as_str()) else { return bad("no_book") };
        if !coin_line(e, book) {
            return bad("coin_line");
        }
        // A trade is its two sides: it has no name and nobody it was paid to.
        let named = if e.is_trade() { e.name.is_empty() && e.paid_to_or_by.is_empty() } else { !e.name.is_empty() && !e.paid_to_or_by.is_empty() };
        if !named || !words(&e.name, NAME_MAX, false) || !words(&e.paid_to_or_by, WHO_MAX, false) || !words(&e.note, ENTRY_NOTE_MAX, false) {
            return bad("words");
        }
        if !kind_fits(&e.kind, e.in_or_out == Way::In && !e.is_trade()) {
            return bad("kind");
        }
        // A coin's book may leave out what an amount was worth in dollars.
        let worth = line_cents(&e.amount, &e.currency, &e.usd_then).is_some()
            || (!book.coin.is_empty() && e.usd_then.is_empty() && e.currency != "USD" && is_currency(&e.currency) && is_amount(&e.amount));
        if !worth || (e.is_trade() && !(is_amount(&e.coin_amount) && (e.held_after == "0" || is_amount(&e.held_after)))) {
            return bad("amount");
        }
        if !(e.link.is_empty() || is_link(&e.link)) {
            return bad("link");
        }
        // What happened, never what is expected.
        if !past(&e.date) || !mark(&e.corrected) {
            return bad("date");
        }
        if !e.regular_item.is_empty() && !items.get(e.regular_item.as_str()).is_some_and(|i| i.book == e.book) {
            return bad("no_item");
        }
        if !e.replaced_by.is_empty() && (e.corrected.is_empty() || e.replaced_by == e.id || !entries.contains(e.replaced_by.as_str())) {
            return bad("replaced");
        }
    }

    let mut holdings: HashSet<&str> = HashSet::new();
    for h in &b.holdings {
        let bad = |code| Some(Problem::new(code, List::Holding, &h.id));
        if !is_id(&h.id) || !holdings.insert(&h.id) {
            return bad("id");
        }
        if !books.contains_key(h.book.as_str()) {
            return bad("no_book");
        }
        if h.what.is_empty() || !words(&h.what, NAME_MAX, false) {
            return bad("words");
        }
        if !is_amount(&h.amount) {
            return bad("amount");
        }
        if !past(&h.as_of) || !mark(&h.corrected) {
            return bad("date");
        }
    }
    None
}

/// Does a line say what kind of income it is exactly when it is income? Any id will do: which kinds there
/// are is data, and may differ between the owner's app and the reader's.
fn kind_fits(kind: &str, income: bool) -> bool {
    if income { is_id(kind) } else { kind.is_empty() }
}

/// Do the fields of a coin's book stand only where they mean something? A trade and a promotion belong
/// to a coin's book; a trade says both of its amounts and is not in the coin itself; a promotion is money
/// out, and only it has a link and says what its post says.
fn coin_line(e: &Entry, book: &Book) -> bool {
    let trade = e.is_trade();
    if (trade || e.promotion) && book.coin.is_empty() {
        return false;
    }
    if e.coin_amount.is_empty() != e.held_after.is_empty() || (trade && (e.promotion || e.currency == book.coin)) {
        return false;
    }
    if e.promotion { e.in_or_out == Way::Out } else { !e.post_says_paid && e.link.is_empty() }
}

// ── The one encoding ────────────────────────────────────────────────────────────────────────────

/// The payload bytes of the books: canonical CBOR, every empty field left out.
pub fn encode(b: &Books) -> Result<Vec<u8>, String> {
    let value = Value::serialized(b).map_err(|e| e.to_string())?;
    to_canonical_bytes(&value).map_err(|e| e.to_string())
}

/// The books `payload` holds, published on `day`, or why they are not shown.
pub fn decode(payload: &[u8], day: i64) -> Result<Books, Problem> {
    if payload.len() > PAYLOAD_MAX {
        return Err(Problem::new("too_big", List::Whole, ""));
    }
    let shape = || Problem::new("shape", List::Whole, "");
    let value = from_canonical_bytes(payload).map_err(|_| shape())?;
    let books: Books = value.deserialized().map_err(|_| shape())?;
    if encode(&books).ok().as_deref() != Some(payload) {
        return Err(shape());
    }
    match problem(&books, day) {
        None => Ok(books),
        Some(p) => Err(p),
    }
}

/// The day a signed object says it was made: its `created_at` in Unix milliseconds.
pub fn day_of_ms(ms: u64) -> i64 {
    (ms / 86_400_000) as i64
}

/// The books ready to be signed by their owner, published at `at_ms` (Unix milliseconds).
pub fn to_sign(b: &Books, at_ms: u64) -> Result<ObjectBuilder, String> {
    Ok(ObjectBuilder::new(OBJECT_TYPE).created_at(at_ms).payload_raw(encode(b)?))
}

/// The books a signed object holds and the moment it was published (Unix milliseconds), or why they are
/// not shown. It reads the shape only: whoever hands the object over checks its signature
/// (`object::verified_object_from_json`), and the server also checks that its writer is the owner.
pub fn read(o: &Object) -> Result<(Books, u64), Problem> {
    let at = match o.created_at {
        Some(at) if at > 0 && o.object_type == OBJECT_TYPE && o.payload_schema_version == 1 => at,
        _ => return Err(Problem::new("shape", List::Whole, "")),
    };
    // Books belong to no space, channel or other object.
    if o.space_id.is_some() || o.channel_id.is_some() || !o.references.is_empty() {
        return Err(Problem::new("shape", List::Whole, ""));
    }
    Ok((decode(&o.payload, day_of_ms(at))?, at))
}

// ── A published line stays ──────────────────────────────────────────────────────────────────────

/// Why `new` may not take the place of `old`, or None when every published line is still there with
/// its facts as they were. `old_day` and `new_day` are the days the two were published: a mark given
/// now is dated between them (a day of slack each side for time zones), so nobody can be told a line
/// was corrected earlier than it was.
pub fn refusal_after(old: &Books, old_day: i64, new: &Books, new_day: i64) -> Option<Problem> {
    let mark_ok = |was: &str, now: &str| -> bool {
        if was.is_empty() {
            now.is_empty() || parse_date(now).is_some_and(|d| d >= old_day - 1 && d <= new_day + 1)
        } else {
            was == now
        }
    };
    let books: HashMap<&str, &Book> = new.books.iter().map(|b| (b.id.as_str(), b)).collect();
    for b in old.books.iter().filter(|b| holds_lines(old, &b.id)) {
        match books.get(b.id.as_str()) {
            None => return Some(Problem::new("missing", List::Book, &b.id)),
            // What was said to be about a coin stays about that coin, and never becomes the server's money.
            Some(now) if now.coin != b.coin => return Some(Problem::new("changed", List::Book, &b.id)),
            Some(_) => {}
        }
    }
    let items: HashMap<&str, &Item> = new.items.iter().map(|i| (i.id.as_str(), i)).collect();
    for was in &old.items {
        let gone = |code| Some(Problem::new(code, List::Item, &was.id));
        let Some(now) = items.get(was.id.as_str()) else { return gone("missing") };
        let same = Item {
            next_due: was.next_due.clone(),
            link: was.link.clone(),
            ended: was.ended.clone(),
            replaced_by: was.replaced_by.clone(),
            ..(*now).clone()
        };
        if same != *was {
            return gone("changed");
        }
        if !mark_ok(&was.ended, &now.ended) || (!was.ended.is_empty() && was.replaced_by != now.replaced_by) {
            return gone("mark");
        }
    }
    let entries: HashMap<&str, &Entry> = new.entries.iter().map(|e| (e.id.as_str(), e)).collect();
    for was in &old.entries {
        let gone = |code| Some(Problem::new(code, List::Entry, &was.id));
        let Some(now) = entries.get(was.id.as_str()) else { return gone("missing") };
        let same = Entry { corrected: was.corrected.clone(), replaced_by: was.replaced_by.clone(), ..(*now).clone() };
        if same != *was {
            return gone("changed");
        }
        if !mark_ok(&was.corrected, &now.corrected) || (!was.corrected.is_empty() && was.replaced_by != now.replaced_by) {
            return gone("mark");
        }
    }
    let holdings: HashMap<&str, &Holding> = new.holdings.iter().map(|h| (h.id.as_str(), h)).collect();
    for was in &old.holdings {
        let gone = |code| Some(Problem::new(code, List::Holding, &was.id));
        let Some(now) = holdings.get(was.id.as_str()) else { return gone("missing") };
        if (Holding { corrected: was.corrected.clone(), ..(*now).clone() }) != *was {
            return gone("changed");
        }
        if !mark_ok(&was.corrected, &now.corrected) {
            return gone("mark");
        }
    }
    None
}

/// Does any line of `b` belong to the book `id`?
pub(crate) fn holds_lines(b: &Books, id: &str) -> bool {
    b.items.iter().any(|i| i.book == id) || b.entries.iter().any(|e| e.book == id) || b.holdings.iter().any(|h| h.book == id)
}

/// An owner's `draft` brought onto what is published now: every published line as it stands there (with
/// the draft's mark when it has none yet, and an item's `next_due` and `link` from the draft), then the
/// lines the draft adds. The books are the draft's, with any published one it lacks but whose lines
/// stay put back. What comes out always passes [`refusal_after`] for a mark dated today, whatever the
/// draft was made from (another computer may have published since).
pub fn onto_published(published: &Books, draft: &Books) -> Books {
    let mut out = Books { books: draft.books.clone(), ..Books::default() };
    for b in &published.books {
        if !holds_lines(published, &b.id) {
            continue;
        }
        match out.books.iter_mut().find(|k| k.id == b.id) {
            Some(k) if k.coin != b.coin => *k = b.clone(),
            Some(_) => {}
            None => out.books.push(b.clone()),
        }
    }
    let drafted: HashMap<&str, &Item> = draft.items.iter().map(|i| (i.id.as_str(), i)).collect();
    for was in &published.items {
        let mut line = was.clone();
        if let Some(d) = drafted.get(was.id.as_str()) {
            line.next_due = d.next_due.clone();
            line.link = d.link.clone();
            if was.ended.is_empty() {
                line.ended = d.ended.clone();
                line.replaced_by = d.replaced_by.clone();
            }
        }
        out.items.push(line);
    }
    let there: HashSet<&str> = published.items.iter().map(|i| i.id.as_str()).collect();
    out.items.extend(draft.items.iter().filter(|i| !there.contains(i.id.as_str())).cloned());

    let drafted: HashMap<&str, &Entry> = draft.entries.iter().map(|e| (e.id.as_str(), e)).collect();
    for was in &published.entries {
        let mut line = was.clone();
        if let Some(d) = drafted.get(was.id.as_str()).filter(|_| was.corrected.is_empty()) {
            line.corrected = d.corrected.clone();
            line.replaced_by = d.replaced_by.clone();
        }
        out.entries.push(line);
    }
    let there: HashSet<&str> = published.entries.iter().map(|e| e.id.as_str()).collect();
    out.entries.extend(draft.entries.iter().filter(|e| !there.contains(e.id.as_str())).cloned());

    let drafted: HashMap<&str, &Holding> = draft.holdings.iter().map(|h| (h.id.as_str(), h)).collect();
    for was in &published.holdings {
        let mut line = was.clone();
        if let Some(d) = drafted.get(was.id.as_str()).filter(|_| was.corrected.is_empty()) {
            line.corrected = d.corrected.clone();
        }
        out.holdings.push(line);
    }
    let there: HashSet<&str> = published.holdings.iter().map(|h| h.id.as_str()).collect();
    out.holdings.extend(draft.holdings.iter().filter(|h| !there.contains(h.id.as_str())).cloned());
    out
}

// ── The page's arithmetic ───────────────────────────────────────────────────────────────────────

/// Twelfths of a cent to whole cents, a half rounded up: a yearly bill counts one twelfth of itself in
/// a month, and is rounded once, after everything is added.
fn month_cents(twelfths: i64) -> i64 {
    (twelfths + 6).div_euclid(12)
}

/// What an item comes to in a month, in twelfths of a cent. Nothing once it has ended.
fn item_twelfths(i: &Item) -> i64 {
    match (i.ended.is_empty(), i.every) {
        (false, _) => 0,
        (true, Every::Month) => i.cents() * 12,
        (true, Every::Year) => i.cents(),
    }
}

/// An ordinary month of the books that count for the server, in cents: what comes in and what goes out.
/// Worked out from the regular items alone; a payment in the history never moves it.
pub fn ordinary_month(b: &Books) -> (i64, i64) {
    let counting: HashSet<&str> = b.books.iter().filter(|k| k.counts_for_server).map(|k| k.id.as_str()).collect();
    let mut sum = [0i64; 2];
    for i in b.items.iter().filter(|i| counting.contains(i.book.as_str())) {
        sum[usize::from(i.in_or_out == Way::Out)] += item_twelfths(i);
    }
    (month_cents(sum[0]), month_cents(sum[1]))
}

/// One bar: everything with one name, one way, in one book. A name that is both a cost and an income
/// has a bar on each side, never one netted off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    pub who: String,
    /// What it comes to in an ordinary month, in cents.
    pub month: i64,
    /// Everything paid or received so far, in cents, without the corrected lines.
    pub total: i64,
    /// Its part of the group, in hundredths of a percent (0 to 10,000): of what the group came to so
    /// far, or of an ordinary month while the group has no history.
    pub share: i64,
    /// Its regular items (indexes into `Books::items`): the ones still running, soonest due first and
    /// those with no day last, then the ended ones, the newest first.
    pub items: Vec<usize>,
    /// Its payments (indexes into `Books::entries`), newest first.
    pub entries: Vec<usize>,
    /// The kinds of income under the name ([`kinds`]); none for a cost.
    pub kinds: Vec<String>,
}

/// The kinds of income some lines are, each once, in the order they are met: of the lines that still stand,
/// or of all of them when none does.
fn kinds(b: &Books, items: &[usize], entries: &[usize]) -> Vec<String> {
    let lines = || {
        let items = items.iter().map(|&n| (&b.items[n].kind, b.items[n].ended.is_empty()));
        items.chain(entries.iter().map(|&n| (&b.entries[n].kind, b.entries[n].corrected.is_empty())))
    };
    let any = lines().any(|(_, stands)| stands);
    let mut out: Vec<String> = Vec::new();
    for (kind, stands) in lines() {
        if (stands || !any) && !kind.is_empty() && !out.contains(kind) {
            out.push(kind.clone());
        }
    }
    out
}

/// The bars of one side of one book, with the side's own sums.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Group {
    pub month: i64,
    pub total: i64,
    /// The shares are of what the group came to so far; false while it has no history.
    pub by_total: bool,
    pub bars: Vec<Bar>,
}

/// The costs or the income of the book `id`, as bars, the largest first.
pub fn group(b: &Books, id: &str, way: Way, today: i64) -> Group {
    #[derive(Default)]
    struct Sum {
        twelfths: i64,
        total: i64,
        items: Vec<usize>,
        entries: Vec<usize>,
    }
    let mut by: BTreeMap<&str, Sum> = BTreeMap::new();
    for (n, i) in b.items.iter().enumerate().filter(|(_, i)| i.book == id && i.in_or_out == way) {
        let s = by.entry(&i.paid_to_or_by).or_default();
        s.twelfths += item_twelfths(i);
        s.items.push(n);
    }
    for (n, e) in b.entries.iter().enumerate().filter(|(_, e)| e.book == id && e.in_or_out == way) {
        let s = by.entry(&e.paid_to_or_by).or_default();
        if e.corrected.is_empty() {
            s.total += e.cents();
        }
        s.entries.push(n);
    }
    let twelfths: i64 = by.values().map(|s| s.twelfths).sum();
    let total: i64 = by.values().map(|s| s.total).sum();
    let by_total = total > 0;
    let mut bars: Vec<Bar> = by
        .into_iter()
        .map(|(who, mut s)| {
            let (part, all) = if by_total { (s.total, total) } else { (s.twelfths, twelfths) };
            s.items.sort_by_key(|&n| {
                let i = &b.items[n];
                match (i.ended.is_empty(), i.due_from(today)) {
                    (true, Some(day)) => (0, day, n),
                    (true, None) => (1, 0, n),
                    (false, _) => (2, -parse_date(&i.ended).unwrap_or(0), n),
                }
            });
            // Newest first; two on one day, the one written later first.
            s.entries.sort_by(|&x, &y| b.entries[y].date.cmp(&b.entries[x].date).then(y.cmp(&x)));
            Bar {
                who: who.to_string(),
                month: month_cents(s.twelfths),
                total: s.total,
                share: if all > 0 { (part * 20_000 + all).div_euclid(all * 2) } else { 0 },
                kinds: kinds(b, &s.items, &s.entries),
                items: s.items,
                entries: s.entries,
            }
        })
        .collect();
    bars.sort_by(|x, y| y.total.cmp(&x.total).then(y.month.cmp(&x.month)).then(x.who.as_bytes().cmp(y.who.as_bytes())));
    Group { month: month_cents(twelfths), total, by_total, bars }
}

/// A bar's payments by month, newest first: the month as `YYYY-MM`, what it came to in cents without
/// the corrected lines, and the payments.
pub fn by_month(b: &Books, entries: &[usize]) -> Vec<(String, i64, Vec<usize>)> {
    let mut out: Vec<(String, i64, Vec<usize>)> = Vec::new();
    for &n in entries {
        let e = &b.entries[n];
        let month = e.date.get(..7).unwrap_or_default();
        if out.last().is_none_or(|(m, _, _)| m != month) {
            out.push((month.to_string(), 0, Vec::new()));
        }
        let last = out.last_mut().expect("pushed above");
        if e.corrected.is_empty() {
            last.1 += e.cents();
        }
        last.2.push(n);
    }
    out
}

// ── A coin's book ───────────────────────────────────────────────────────────────────────────────

/// What one bar of a coin's book is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CoinKind {
    /// Money that came in under one name, such as the fees its maker is paid.
    In,
    Bought,
    Sold,
    Promotions,
    /// Any other money that went out, under one name.
    Out,
}

impl CoinKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CoinKind::In => "in",
            CoinKind::Bought => "bought",
            CoinKind::Sold => "sold",
            CoinKind::Promotions => "promotions",
            CoinKind::Out => "out",
        }
    }
}

/// One bar of a coin's book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoinBar {
    pub kind: CoinKind,
    /// The name, for money in and other money out; empty for the three that hold every line of their kind.
    pub who: String,
    /// How many lines stand (a corrected one does not).
    pub count: usize,
    /// What they come to, by currency ([`sums_by_currency`]). Never one number: nothing here knows a rate.
    pub sums: Vec<(String, String)>,
    /// Trades: how much of the coin changed hands.
    pub coins: String,
    /// The lines (indexes into `Books::entries`), newest first, the corrected ones too.
    pub entries: Vec<usize>,
    /// The kinds of income under the name ([`kinds`]); none but for money in.
    pub kinds: Vec<String>,
}

/// The bars of a coin's book: money in by name, what was bought, what was sold, the paid promotions,
/// then any other money out by name.
pub fn coin_bars(b: &Books, id: &str) -> Vec<CoinBar> {
    let mut by: BTreeMap<(CoinKind, &str), Vec<usize>> = BTreeMap::new();
    for (n, e) in b.entries.iter().enumerate().filter(|(_, e)| e.book == id) {
        let key = match (e.promotion, e.is_trade(), e.in_or_out) {
            (true, _, _) => (CoinKind::Promotions, ""),
            (_, true, Way::Out) => (CoinKind::Bought, ""),
            (_, true, Way::In) => (CoinKind::Sold, ""),
            (_, _, Way::In) => (CoinKind::In, e.paid_to_or_by.as_str()),
            (_, _, Way::Out) => (CoinKind::Out, e.paid_to_or_by.as_str()),
        };
        by.entry(key).or_default().push(n);
    }
    by.into_iter()
        .map(|((kind, who), mut entries)| {
            entries.sort_by(|&x, &y| b.entries[y].date.cmp(&b.entries[x].date).then(y.cmp(&x)));
            let stand = || entries.iter().map(|&n| &b.entries[n]).filter(|e| e.corrected.is_empty());
            let coins: i128 = stand().map(|e| billionths(&e.coin_amount)).sum();
            CoinBar {
                kind,
                who: who.to_string(),
                count: stand().count(),
                sums: sums_by_currency(b, &entries),
                coins: if coins > 0 { from_billionths(coins) } else { String::new() },
                kinds: kinds(b, &[], &entries),
                entries,
            }
        })
        .collect()
}

/// What some payments come to, one plain amount for each currency, by its code, without the corrected
/// ones.
pub fn sums_by_currency(b: &Books, entries: &[usize]) -> Vec<(String, String)> {
    let mut by: BTreeMap<&str, i128> = BTreeMap::new();
    for e in entries.iter().map(|&n| &b.entries[n]).filter(|e| e.corrected.is_empty()) {
        *by.entry(&e.currency).or_default() += billionths(&e.amount);
    }
    by.into_iter().map(|(c, n)| (c.to_string(), from_billionths(n))).collect()
}

// ── What came in, month by month ────────────────────────────────────────────────────────────────

/// The most lines a chart of income has: as many as a theme has colours for. With more names, the
/// smallest of them share the last line.
pub const CHART_LINES_MAX: usize = 8;
/// The most months a chart goes back, so a book with a day a thousand years ago stays a page that moves.
pub const CHART_MONTHS_MAX: i64 = 600;

/// One way money came in, month by month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeLine {
    /// Its name; empty for the line the smallest names share.
    pub who: String,
    /// How many names it holds.
    pub names: usize,
    /// For each of the chart's months, what came in as a plain amount: "0" in a month its owner says had
    /// nothing, and none where nobody wrote anything down.
    pub months: Vec<Option<String>>,
}

/// What came into one book in one currency: a chart, and the table under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomeChart {
    pub currency: String,
    /// `YYYY-MM`, the oldest first, none left out.
    pub months: Vec<String>,
    /// The last month was not over yet when the books were written.
    pub so_far: bool,
    /// The kinds of income in it ([`kinds`]).
    pub kinds: Vec<String>,
    /// In the order they first paid, so a line keeps its colour when another way of giving is added.
    pub lines: Vec<IncomeLine>,
    /// All of a month's lines together, as far as they are written down.
    pub together: Vec<Option<String>>,
}

/// What came into the book `id`, month by month, from books written on the day `written`: in dollars, or
/// for a coin's book in the currency it came in, a chart for each. A corrected line is not in it, nor is a
/// trade of the coin.
///
/// A month with nothing is "0" only when the owner says everything since before it is listed
/// (`Book::complete_since`) and the month was over. Otherwise nobody knows, and it is a gap.
pub fn income_by_month(b: &Books, id: &str, written: i64) -> Vec<IncomeChart> {
    let Some(book) = b.books.iter().find(|k| k.id == id) else { return Vec::new() };
    let coin = !book.coin.is_empty();
    let month_of = |day: i64| {
        let (year, month, _) = civil_from_days(day);
        year * 12 + i64::from(month) - 1
    };
    let now = month_of(written);
    // The first month all of which is listed.
    let listed = parse_date(&book.complete_since).map(|day| month_of(day) + i64::from(!book.complete_since.ends_with("-01")));

    // (currency, [(month, line)]): a line of an ordinary book counts in dollars, like its bars.
    let mut by: BTreeMap<&str, Vec<(i64, usize)>> = BTreeMap::new();
    for (n, e) in b.entries.iter().enumerate() {
        let counts = e.book == id && e.in_or_out == Way::In && e.corrected.is_empty() && !e.is_trade();
        if let Some(day) = parse_date(&e.date).filter(|_| counts) {
            by.entry(if coin { e.currency.as_str() } else { "USD" }).or_default().push((month_of(day), n));
        }
    }
    by.into_iter()
        .map(|(currency, mut lines)| {
            let newest = lines.iter().map(|l| l.0).max().unwrap_or(now);
            let last = if listed.is_some() { newest.max(now - 1) } else { newest };
            lines.retain(|l| l.0 > last - CHART_MONTHS_MAX);
            let first = lines.iter().map(|l| l.0).min().unwrap_or(last);
            let worth = |n: usize| {
                let e = &b.entries[n];
                if coin { billionths(&e.amount) } else { i128::from(e.cents()) * 10_000_000 }
            };
            // By name: the day each first paid, and what each came to.
            let mut names: BTreeMap<&str, (&str, i128)> = BTreeMap::new();
            for &(_, n) in &lines {
                let e = &b.entries[n];
                let name = names.entry(&e.paid_to_or_by).or_insert((e.date.as_str(), 0));
                name.0 = name.0.min(&e.date);
                name.1 += worth(n);
            }
            let mut order: Vec<&str> = names.keys().copied().collect();
            let mut rest: Vec<&str> = Vec::new();
            if order.len() > CHART_LINES_MAX {
                order.sort_by(|x, y| names[y].1.cmp(&names[x].1).then(x.cmp(y)));
                rest = order.split_off(CHART_LINES_MAX - 1);
            }
            order.sort_by(|x, y| names[x].0.cmp(names[y].0).then(x.cmp(y)));

            let sums = |mine: &dyn Fn(&str) -> bool| -> Vec<Option<String>> {
                let nothing = |month: i64| month < now && listed.is_some_and(|from| month >= from);
                let mut out: Vec<Option<i128>> = (first..=last).map(|month| nothing(month).then_some(0)).collect();
                for &(month, n) in lines.iter().filter(|l| mine(b.entries[l.1].paid_to_or_by.as_str())) {
                    *out[(month - first) as usize].get_or_insert(0) += worth(n);
                }
                out.into_iter().map(|sum| sum.map(from_billionths)).collect()
            };
            let mut drawn: Vec<IncomeLine> = order.iter().map(|who| IncomeLine { who: who.to_string(), names: 1, months: sums(&|w| w == *who) }).collect();
            if !rest.is_empty() {
                drawn.push(IncomeLine { who: String::new(), names: rest.len(), months: sums(&|w| rest.iter().any(|r| *r == w)) });
            }
            IncomeChart {
                currency: currency.to_string(),
                months: (first..=last).map(|m| format!("{:04}-{:02}", m.div_euclid(12), m.rem_euclid(12) + 1)).collect(),
                so_far: last >= now,
                kinds: kinds(b, &[], &lines.iter().map(|l| l.1).collect::<Vec<_>>()),
                lines: drawn,
                together: sums(&|_| true),
            }
        })
        .collect()
}

/// A plain amount in billionths (nothing for one that is not right). At most 24 digits, so the largest
/// books' sum is far inside the whole numbers this holds.
fn billionths(text: &str) -> i128 {
    let Some((whole, fraction)) = split_amount(text, 9) else { return 0 };
    format!("{whole}{fraction:0<9}").parse().unwrap_or(0)
}

fn from_billionths(n: i128) -> String {
    let (whole, rest) = (n / 1_000_000_000, n % 1_000_000_000);
    if rest == 0 {
        return whole.to_string();
    }
    format!("{whole}.{}", format!("{rest:09}").trim_end_matches('0'))
}

/// Something held, as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub what: String,
    pub amount: String,
    pub as_of: String,
    pub corrected: String,
    /// It is the newest that is known of this thing, and more than [`HOLDING_STALE_DAYS`] old.
    pub stale: bool,
}

/// What the book `id` says is held, the newest first: its holdings, and what each trade of its coin left.
/// Two of one day: a holding written by hand first, then the line written later.
pub fn held(b: &Books, id: &str, today: i64) -> Vec<Held> {
    let coin = b.books.iter().find(|k| k.id == id).map(|k| k.coin.as_str()).unwrap_or_default();
    let trades = b.entries.iter().filter(|e| e.book == id && e.is_trade()).map(|e| (coin, &e.held_after, &e.date, &e.corrected));
    let written = b.holdings.iter().filter(|h| h.book == id).map(|h| (h.what.as_str(), &h.amount, &h.as_of, &h.corrected));
    let mut out: Vec<Held> = trades
        .chain(written)
        .map(|(what, amount, as_of, corrected)| Held { what: what.into(), amount: amount.clone(), as_of: as_of.clone(), corrected: corrected.clone(), stale: false })
        .collect();
    out.reverse();
    // The sort keeps the order of equals: the reverse above is what "later first" means.
    out.sort_by(|x, y| y.as_of.cmp(&x.as_of));
    let mut known: HashSet<String> = HashSet::new();
    for h in out.iter_mut().filter(|h| h.corrected.is_empty()) {
        if known.insert(h.what.clone()) {
            h.stale = parse_date(&h.as_of).is_some_and(|d| today - d > HOLDING_STALE_DAYS);
        }
    }
    out
}

/// The holdings of the book `id`, the newest first.
pub fn holdings_of(b: &Books, id: &str) -> Vec<usize> {
    let mut out: Vec<usize> = (0..b.holdings.len()).filter(|&n| b.holdings[n].book == id).collect();
    out.sort_by(|&x, &y| b.holdings[y].as_of.cmp(&b.holdings[x].as_of).then(y.cmp(&x)));
    out
}

// ── What the editor does to a draft ─────────────────────────────────────────────────────────────

/// The payment an owner is offered for a regular item they say was paid (or received): the item's
/// name, who, and amount, dated the day it was due when that has passed and `today` otherwise. Nothing
/// is written until the owner says so, and nothing is published until they publish.
pub fn paid_entry(item: &Item, id: &str, today: i64) -> Entry {
    let day = parse_date(&item.next_due).filter(|d| *d <= today).unwrap_or(today);
    Entry {
        id: id.to_string(),
        book: item.book.clone(),
        date: date_string(day),
        name: item.name.clone(),
        paid_to_or_by: item.paid_to_or_by.clone(),
        in_or_out: item.in_or_out,
        kind: item.kind.clone(),
        amount: item.amount.clone(),
        currency: item.currency.clone(),
        usd_then: item.usd_about.clone(),
        regular_item: item.id.clone(),
        ..Entry::default()
    }
}

/// The day the item is next due once the payment of its `next_due` is written down: one month or one
/// year on. Empty when it has no day.
pub fn due_after_paid(item: &Item) -> String {
    let n = match item.every {
        Every::Month => 1,
        Every::Year => 12,
    };
    parse_date(&item.next_due).map(|d| date_string(add_months(d, n))).unwrap_or_default()
}

/// Cents as people read them: "$1,234.50", or "$12" when there are no cents.
pub fn dollars(cents: i64) -> String {
    let whole = grouped(&(cents / 100).to_string());
    match cents % 100 {
        0 => format!("${whole}"),
        c => format!("${whole}.{c:02}"),
    }
}

/// A line's own amount as people read it: "$24.99", "10 EUR", "1,000,000 of it" is the caller's words.
pub fn amount_words(amount: &str, currency: &str) -> String {
    match cents(amount) {
        Some(c) if currency == "USD" => dollars(c),
        _ => format!("{} {currency}", grouped(amount)),
    }
}

/// A sum as people read it. Like [`amount_words`], and it also says nothing ("$0") and more than one line may
/// hold.
pub fn sum_words(amount: &str, currency: &str) -> String {
    let cents = split_amount(amount, 2).and_then(|(whole, fraction)| format!("{whole}{fraction:0<2}").parse().ok());
    match cents {
        Some(cents) if currency == "USD" => dollars(cents),
        _ => format!("{} {currency}", grouped(amount)),
    }
}

/// A plain amount with a comma every three digits before the dot.
pub fn grouped(amount: &str) -> String {
    let (whole, rest) = amount.split_once('.').map_or((amount, None), |(w, f)| (w, Some(f)));
    let mut out = String::with_capacity(amount.len() + 4);
    for (n, c) in whole.chars().enumerate() {
        if n > 0 && (whole.len() - n) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = rest {
        out.push('.');
        out.push_str(f);
    }
    out
}

#[cfg(test)]
#[path = "server_books_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "server_books_month_tests.rs"]
mod month_tests;
