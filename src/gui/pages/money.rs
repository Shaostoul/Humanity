//! The Money part of the Donate page (2026-12-22, docs/design/money-page.md): what running a server
//! costs, what comes in, and every payment its owner chose to write down. The operator, that day: "I
//! want people to be able to got to a single URL and see what's what." The address is `/money`, which
//! opens this part on the website and is never a page of its own.
//!
//! From the top: **Now** (what comes in and goes out in an ordinary month, and one sentence comparing the
//! two), then each book as a part of its own, the ones that count for the server first: its title, its
//! note, its costs and its income. Each company or way of giving is one bar, and it opens in steps (his
//! words for that are in the document, "How it looks"):
//!
//! | The bar is | It shows |
//! |---|---|
//! | closed | its name, an ordinary month, the total so far, and its share as length AND as words |
//! | open | what is coming up: each regular item, its amount, how often, when it is next due |
//! | open, "All payments" pressed | every payment, newest first, by month with totals, corrected lines marked |
//!
//! A COIN'S BOOK is drawn apart (`coin_book`), after every other: its note first in the reader's language,
//! one line saying none of it is the server's money, then a bar each for money that came in, what was
//! bought, what was sold and the promotions its owner paid for. Its sums stay in the currencies they were
//! paid in, so nothing on the page is a profit, a share or a part of what the server costs
//! (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md, "What the page must
//! do").
//!
//! A bar of money that came in also says what kind of income it is, and open it says in one plain sentence
//! what that means ([`kind_words`]). The kinds are data: data/donate/income_kinds.json, with their words.
//!
//! The bar is a real button to a keyboard and a screen reader (its words are the numbers it shows, and it
//! says whether it is open). A long list arrives in pieces, so the largest books a server may send
//! (server_books.rs, the limits) stay a page that moves.
//!
//! Drawn from books this app has already checked (src/gui/server_books.rs), on the Donate page and in the
//! owner's preview (server_settings/books.rs), so what the owner sees before publishing is what everybody
//! sees after. The website's twin is web/shared/money-view.js: the same words by key, in the same order.

use std::collections::HashMap;

use egui::{CornerRadius, Margin, RichText, Sense, Stroke, StrokeKind};
use humanity_core::i18n::{self, language, list_and, t, t_dyn, tf};
use humanity_protocol::calendar::{civil_from_days, parse_date};
use humanity_protocol::server_books::{
    amount_words, by_month, coin_bars, dollars, group, grouped, held, ordinary_month, sums_by_currency, Bar, Book, Books, CoinBar, CoinKind, Entry, Every, Group, Held, Item, Way,
};

use crate::gui::server_books::Published;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};

#[path = "money_months.rs"]
pub(crate) mod months;

/// How many bars a side of a book shows before "Show more", how many payments a bar shows at a time, and
/// how many holdings.
const BARS_AT_A_TIME: usize = 25;
const PAYMENTS_AT_A_TIME: usize = 50;
const HELD_AT_A_TIME: usize = 5;

/// How far a bar is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Step {
    #[default]
    Closed,
    /// What is coming up.
    Coming,
    /// And every payment.
    Payments,
}

/// What the reader has opened, on this device and for this server only.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct View {
    open: HashMap<String, Step>,
    /// How many of a long list are shown, past the first piece.
    more: HashMap<String, usize>,
    /// Bring the Money part to the top of the window the next time it is drawn.
    pub go_to: bool,
}

/// A bar's own name in the [`View`]: its book, its side and who it is.
pub fn bar_key(book: &str, way: Way, who: &str) -> String {
    format!("{book}/{}/{who}", if way == Way::In { "in" } else { "out" })
}

impl View {
    pub fn step(&self, key: &str) -> Step {
        self.open.get(key).copied().unwrap_or_default()
    }
    pub fn set(&mut self, key: &str, step: Step) {
        self.open.insert(key.to_string(), step);
    }
    fn shown(&self, list: &str, piece: usize) -> usize {
        piece + self.more.get(list).copied().unwrap_or(0)
    }
}

// ── The words ───────────────────────────────────────────────────────────────────────────────────

/// A day as people write it, in the person's language: "9 March 2027".
pub fn day_words(date: &str) -> String {
    match parse_date(date) {
        Some(d) => crate::net::household::date_words(d.max(0) as u64 * 86_400),
        None => date.to_string(),
    }
}

/// A month of the history: "March 2027", from "2027-03".
pub(crate) fn month_words(month: &str) -> String {
    match parse_date(&format!("{month}-01")).map(civil_from_days) {
        Some((y, m, _)) => tf("calendar.month_year", &[("month", &t_dyn(&format!("calendar.month_{m}"))), ("year", &y)]),
        None => month.to_string(),
    }
}

/// The one sentence that compares what comes in with what goes out, in an ordinary month.
pub fn compare_words(comes_in: i64, goes_out: i64) -> String {
    let (inn, out) = (dollars(comes_in), dollars(goes_out));
    match (comes_in, goes_out) {
        (0, 0) => t("books.compare_none").to_string(),
        (_, 0) => tf("books.compare_only_in", &[("in", &inn)]),
        (0, _) => tf("books.compare_only_out", &[("out", &out)]),
        (i, o) if i >= o => tf("books.compare_covered", &[("in", &inn), ("out", &out)]),
        (i, o) => tf("books.compare_short", &[("in", &inn), ("out", &out), ("short", &dollars(o - i))]),
    }
}

/// "$22.31 in an ordinary month, $39.60 so far".
pub fn sums_words(month: i64, total: i64, any_payment: bool) -> String {
    if any_payment {
        tf("books.sums", &[("month", &dollars(month)), ("total", &dollars(total))])
    } else {
        tf("books.sums_no_history", &[("month", &dollars(month))])
    }
}

/// A bar's share as words: "24% of all costs so far". What the length says is always said.
pub fn share_words(share: i64, by_total: bool, way: Way) -> String {
    let percent = match share {
        0 => "0%".to_string(),
        s if s < 100 => t("books.under_one").to_string(),
        s if s > 9_900 && s < 10_000 => t("books.over_99").to_string(),
        s => format!("{}%", (s + 50) / 100),
    };
    let key = match (way, by_total) {
        (Way::Out, true) => "books.share_costs",
        (Way::Out, false) => "books.share_costs_month",
        (Way::In, true) => "books.share_income",
        (Way::In, false) => "books.share_income_month",
    };
    tf(key, &[("percent", &percent)])
}

/// "$43.21 a year", or "19.25 EUR a month (about $22.31)".
pub fn item_amount(i: &Item) -> String {
    let amount = amount_words(&i.amount, &i.currency);
    let line = tf(if i.every == Every::Month { "books.a_month" } else { "books.a_year" }, &[("amount", &amount)]);
    if i.currency == "USD" {
        line
    } else {
        tf("books.about", &[("line", &line), ("usd", &dollars(i.cents()))])
    }
}

/// When it is next due, that it ended, or that no day is given.
pub fn item_when(i: &Item, today: i64) -> String {
    if !i.ended.is_empty() {
        let day = day_words(&i.ended);
        return tf(if i.replaced_by.is_empty() { "books.ended" } else { "books.ended_replaced" }, &[("day", &day)]);
    }
    match i.due_from(today) {
        Some(d) => tf(if i.in_or_out == Way::Out { "books.next_due" } else { "books.next_in" }, &[("day", &day_words(&humanity_protocol::calendar::date_string(d)))]),
        None => t("books.no_day").to_string(),
    }
}

/// "$61.07", or "19.25 EUR (worth $22.60 that day)". In a coin's book the worth may be left out.
pub fn entry_amount(e: &Entry) -> String {
    let amount = amount_words(&e.amount, &e.currency);
    if e.usd_then.is_empty() {
        amount
    } else {
        tf("books.worth_then", &[("amount", &amount), ("usd", &dollars(e.cents()))])
    }
}

/// The words of a kind of income: its name, and a key for the sentence that says what it means. A kind this
/// app has no words for is another kind of income, never its bare id.
pub fn kind_words(kind: &str) -> (&'static str, String) {
    let key = format!("books.kind_{kind}");
    let key = if i18n::has(&key) { key } else { "books.kind_unknown".to_string() };
    (t_dyn(&key), format!("{key}_what"))
}

/// "Ad income and Tips": the kinds of income under one name, or nothing for a cost.
pub fn kinds_list(kinds: &[String]) -> String {
    list_and(&kinds.iter().map(|k| kind_words(k).0).collect::<Vec<_>>())
}

/// What a corrected line says about itself; empty for one that stands.
pub fn entry_mark(e: &Entry) -> String {
    match (e.corrected.is_empty(), e.replaced_by.is_empty()) {
        (true, _) => String::new(),
        (false, true) => tf("books.taken_back", &[("day", &day_words(&e.corrected))]),
        (false, false) => tf("books.corrected", &[("day", &day_words(&e.corrected))]),
    }
}

/// "0.2 SOL and $30": what lines came to, in the currencies they were paid in.
fn sums_list(sums: &[(String, String)]) -> String {
    list_and(&sums.iter().map(|(currency, amount)| amount_words(amount, currency)).collect::<Vec<_>>())
}

/// A coin bar's name and what it comes to: "Paid promotions", "0.2 SOL and $30 in all. Promotions: 2".
pub fn coin_bar_words(x: &CoinBar, coin: &str) -> (String, String) {
    let name = match x.kind {
        CoinKind::In | CoinKind::Out => x.who.clone(),
        CoinKind::Bought => tf("books.coin_bought", &[("coin", &coin)]),
        CoinKind::Sold => tf("books.coin_sold", &[("coin", &coin)]),
        CoinKind::Promotions => t("books.promotions").to_string(),
    };
    if x.count == 0 {
        return (name, t("books.coin_none_stand").to_string());
    }
    let key = match x.kind {
        CoinKind::In => "books.coin_in_sums",
        CoinKind::Out => "books.coin_out_sums",
        CoinKind::Bought => "books.coin_bought_sums",
        CoinKind::Sold => "books.coin_sold_sums",
        CoinKind::Promotions => "books.promotions_sums",
    };
    let coins = format!("{} {coin}", grouped(&x.coins));
    (name, tf(key, &[("sums", &sums_list(&x.sums)), ("coins", &coins), ("count", &x.count)]))
}

/// Both sides of a trade: "150,000 SMPL for 0.4 SOL".
pub fn trade_words(e: &Entry, coin: &str) -> String {
    tf("books.trade_line", &[("coins", &format!("{} {coin}", grouped(&e.coin_amount))), ("paid", &entry_amount(e))])
}

/// What was held after a trade.
pub fn held_after_words(e: &Entry, coin: &str) -> String {
    tf("books.held_after", &[("amount", &format!("{} {coin}", grouped(&e.held_after)))])
}

/// What a promotion's owner says about the words in the post.
pub fn post_words(e: &Entry) -> &'static str {
    t(if e.post_says_paid { "books.post_says_paid" } else { "books.post_not_said" })
}

// ── The page ────────────────────────────────────────────────────────────────────────────────────

/// The books in the order they are drawn: those that count for the server, then the others, then a coin's,
/// each in the order its owner put them. What is not the server's never stands above what is.
pub fn in_order(b: &Books) -> Vec<&Book> {
    let mut out: Vec<&Book> = b.books.iter().collect();
    // The sort keeps the order of equals.
    out.sort_by_key(|k| (!k.counts_for_server, !k.coin.is_empty()));
    out
}

/// Draw the whole part. `today` is a day number (gui/server_books.rs `today`).
pub fn draw(ui: &mut egui::Ui, theme: &Theme, p: &Published, today: i64, view: &mut View) {
    let title = ui.label(RichText::new(t("books.title")).size(theme.font_size_heading).color(theme.text_primary()));
    if std::mem::take(&mut view.go_to) {
        title.scroll_to_me(Some(egui::Align::Min));
    }
    ui.add_space(theme.spacing_sm);
    if p.books.books.iter().any(|k| k.counts_for_server) {
        part(ui, theme, |ui| now(ui, theme, &p.books));
    }
    for book in in_order(&p.books) {
        part(ui, theme, |ui| one_book(ui, theme, p, book, today, view));
    }
    // Whose words these are, and what this app did and did not check.
    let day = crate::net::household::date_words(p.at / 1000);
    small(ui, theme, &tf("books.whose_words", &[("day", &day)]));
    small(ui, theme, &tf("books.signed_with", &[("key", &humanity_core::text::prefix(&p.author, 16))]));
}

/// One card of the page, as wide as the page however little is in it.
fn part(ui: &mut egui::Ui, theme: &Theme, inside: impl FnOnce(&mut egui::Ui)) {
    widgets::card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        inside(ui);
    });
    ui.add_space(theme.spacing_sm);
}

/// A line that wraps, in the page's small text.
fn small(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary())).wrap());
}

/// An ordinary month of the books that count for the server, and the sentence that compares it.
fn now(ui: &mut egui::Ui, theme: &Theme, b: &Books) {
    let (comes_in, goes_out) = ordinary_month(b);
    ui.label(RichText::new(t("books.now")).size(theme.font_size_heading).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    widgets::columns_or_stacked(ui, 2, 220.0, |ui, n| {
        let (key, cents) = if n == 0 { ("books.comes_in", comes_in) } else { ("books.goes_out", goes_out) };
        ui.label(RichText::new(t(key)).size(theme.font_size_small).color(theme.text_secondary()));
        ui.label(RichText::new(dollars(cents)).size(theme.title_size).color(theme.text_primary()));
    });
    ui.add_space(theme.spacing_xs);
    ui.add(egui::Label::new(RichText::new(compare_words(comes_in, goes_out)).size(theme.font_size_body).color(theme.text_primary())).wrap());
}

/// One book: its title, its note at its full size above every figure, then its two sides and what is held.
fn one_book(ui: &mut egui::Ui, theme: &Theme, p: &Published, book: &Book, today: i64, view: &mut View) {
    let b = &p.books;
    ui.add(egui::Label::new(RichText::new(&book.title).size(theme.font_size_heading).color(theme.text_primary())).wrap());
    let note = book.note_for(language());
    if !note.is_empty() {
        ui.add_space(theme.spacing_xs);
        ui.add(egui::Label::new(RichText::new(note).size(theme.font_size_body).color(theme.text_primary())).wrap());
    }
    if !book.coin.is_empty() {
        coin_book(ui, theme, p, book, today, view);
        return;
    }
    if !book.complete_since.is_empty() {
        ui.add_space(theme.spacing_xs);
        small(ui, theme, &tf("books.complete_since", &[("day", &day_words(&book.complete_since))]));
    }
    let sides = [Way::Out, Way::In].map(|way| (way, group(b, &book.id, way, today)));
    let held = held(b, &book.id, today);
    if held.is_empty() && sides.iter().all(|(_, g)| g.bars.is_empty()) {
        ui.add_space(theme.spacing_xs);
        small(ui, theme, t("books.empty_book"));
    }
    for (way, g) in &sides {
        if !g.bars.is_empty() {
            side(ui, theme, p, book, *way, g, today, view);
        }
    }
    if !held.is_empty() {
        holdings(ui, theme, book, &held, today, view);
    }
}

/// A coin's book, under its note: that none of it is the server's money, which wallets it counts, since
/// when it is complete, the coin's own facts, what came in month by month, then one bar for each kind of line
/// and what is held.
fn coin_book(ui: &mut egui::Ui, theme: &Theme, p: &Published, book: &Book, today: i64, view: &mut View) {
    let b = &p.books;
    // The page's own words start a paragraph of their own after the owner's.
    ui.add_space(theme.spacing_xl);
    let mut say = |words: &str| {
        ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(theme.text_primary())).wrap());
    };
    say(t("books.coin_apart"));
    say(&tf("books.covers", &[("covers", &book.covers)]));
    if !book.complete_since.is_empty() {
        say(&tf("books.complete_since", &[("day", &day_words(&book.complete_since))]));
    }
    coin_facts(ui, theme, book);
    ui.add_space(theme.spacing_sm);
    let bars = coin_bars(b, &book.id);
    let held = held(b, &book.id, today);
    if bars.is_empty() && held.is_empty() {
        small(ui, theme, t("books.empty_book"));
    }
    months::show(ui, theme, p, book, view);
    let list = format!("{}/coin", book.id);
    for x in bars.iter().take(view.shown(&list, BARS_AT_A_TIME)) {
        coin_bar(ui, theme, b, book, x, view);
        ui.add_space(theme.spacing_xs);
    }
    more(ui, theme, view, &list, bars.len(), BARS_AT_A_TIME);
    if !held.is_empty() {
        holdings(ui, theme, book, &held, today, view);
    }
}

/// One bar of a coin's book: closed, what it comes to and how many lines; open, every line.
fn coin_bar(ui: &mut egui::Ui, theme: &Theme, b: &Books, book: &Book, x: &CoinBar, view: &mut View) {
    let key = format!("{}/{}/{}", book.id, x.kind.as_str(), x.who);
    let open = view.step(&key) != Step::Closed;
    let (name, sums) = coin_bar_words(x, &book.coin);
    if row(ui, theme, &key, open, &name, &kinds_list(&x.kinds), &sums, None, "books.coin_bar_hint") {
        view.set(&key, if open { Step::Closed } else { Step::Payments });
    }
    if open {
        opened(ui, theme, |ui| {
            if x.kind == CoinKind::Promotions {
                small(ui, theme, t("books.promotions_note"));
            }
            kinds_meaning(ui, theme, &x.kinds);
            payments(ui, theme, b, &x.entries, x.kinds.len() > 1, Some(&book.coin), &key, view);
        });
    }
}

/// WHERE A COIN'S FACTS GO (money-page.md, the coin checker): under the book's note and above its first
/// figure. Nothing is drawn yet: the checker is built beside this (src/relay/api_v2_solana.rs,
/// src/gui/pages/wallet.rs), and a book has no field for the coin's address until the two meet. Then this
/// draws the same answers the Wallet's "Check a coin" gives, for the address the owner entered.
fn coin_facts(_ui: &mut egui::Ui, _theme: &Theme, _book: &Book) {}

/// The costs, or the income, of one book: its sums, what came in month by month, then its bars.
#[allow(clippy::too_many_arguments)]
fn side(ui: &mut egui::Ui, theme: &Theme, p: &Published, book: &Book, way: Way, g: &Group, today: i64, view: &mut View) {
    ui.add_space(theme.spacing_md);
    let any = g.bars.iter().any(|x| !x.entries.is_empty());
    ui.label(RichText::new(t(if way == Way::Out { "books.costs" } else { "books.income" })).size(theme.font_size_body).strong().color(theme.text_primary()));
    small(ui, theme, &sums_words(g.month, g.total, any));
    if way == Way::In {
        months::show(ui, theme, p, book, view);
    }
    ui.add_space(theme.spacing_xs);
    let list = format!("{}/{}", book.id, if way == Way::In { "in" } else { "out" });
    let shown = view.shown(&list, BARS_AT_A_TIME);
    for x in g.bars.iter().take(shown) {
        bar(ui, theme, &p.books, book, way, g, x, today, view);
        ui.add_space(theme.spacing_xs);
    }
    more(ui, theme, view, &list, g.bars.len(), BARS_AT_A_TIME);
}

/// "Show more", when a list has more than is shown.
fn more(ui: &mut egui::Ui, theme: &Theme, view: &mut View, list: &str, len: usize, piece: usize) {
    let shown = view.shown(list, piece);
    if len > shown {
        let label = tf("books.more", &[("count", &(len - shown))]);
        ui.push_id(("money_more", list), |ui| {
            if widgets::Button::secondary(&label).hint("books.more_hint").show(ui, theme) {
                *view.more.entry(list.to_string()).or_insert(0) += piece;
            }
        });
    }
}

/// One company or way of giving, and what has been opened under it.
#[allow(clippy::too_many_arguments)]
fn bar(ui: &mut egui::Ui, theme: &Theme, b: &Books, book: &Book, way: Way, g: &Group, x: &Bar, today: i64, view: &mut View) {
    let key = bar_key(&book.id, way, &x.who);
    let step = view.step(&key);
    let sums = sums_words(x.month, x.total, !x.entries.is_empty());
    let share = share_words(x.share, g.by_total, way);
    let length = (x.share as f32 / 10_000.0).clamp(0.0, 1.0);
    let colour = if way == Way::Out { theme.info() } else { theme.success() };
    if row(ui, theme, &key, step != Step::Closed, &x.who, &kinds_list(&x.kinds), &sums, Some((share.as_str(), length, colour)), "books.bar_hint") {
        view.set(&key, if step == Step::Closed { Step::Coming } else { Step::Closed });
    }
    if step == Step::Closed {
        return;
    }
    opened(ui, theme, |ui| {
        kinds_meaning(ui, theme, &x.kinds);
        coming(ui, theme, b, x, today, &key);
        ui.add_space(theme.spacing_sm);
        if x.entries.is_empty() {
            small(ui, theme, t("books.no_payments"));
            return;
        }
        let open = step == Step::Payments;
        let label = if open { t("books.hide_payments").to_string() } else { tf("books.all_payments", &[("count", &x.entries.len())]) };
        let pressed = ui.push_id(("money_payments", &key), |ui| widgets::Button::secondary(&label).hint(if open { "books.hide_payments_hint" } else { "books.all_payments_hint" }).show(ui, theme)).inner;
        if pressed {
            view.set(&key, if open { Step::Coming } else { Step::Payments });
        }
        if open {
            payments(ui, theme, b, &x.entries, x.kinds.len() > 1, None, &key, view);
        }
    });
}

/// What each kind of income under a name means, one sentence each.
fn kinds_meaning(ui: &mut egui::Ui, theme: &Theme, kinds: &[String]) {
    for k in kinds {
        small(ui, theme, t_dyn(&kind_words(k).1));
    }
}

/// What is under an open bar, set in from its edges.
fn opened(ui: &mut egui::Ui, theme: &Theme, draw: impl FnOnce(&mut egui::Ui)) {
    let indent = Margin { left: theme.card_padding as i8, right: theme.card_padding as i8, top: theme.spacing_sm as i8, bottom: theme.spacing_sm as i8 };
    egui::Frame::NONE.inner_margin(indent).show(ui, |ui| {
        ui.set_width(ui.available_width());
        draw(ui);
    });
}

/// A bar: its name, the kinds of income it is (`kinds`, empty for a cost), what it comes to, and (for a side
/// of a book) its share in words, as a filled length and in a colour. The whole of it is one button. True
/// when it was pressed.
#[allow(clippy::too_many_arguments)]
fn row(ui: &mut egui::Ui, theme: &Theme, key: &str, open: bool, name: &str, kinds: &str, sums: &str, share: Option<(&str, f32, egui::Color32)>, hint: &'static str) -> bool {
    let (track, fill) = (ui.painter().add(egui::Shape::Noop), ui.painter().add(egui::Shape::Noop));
    let inner = egui::Frame::NONE.inner_margin(theme.card_padding).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // The words are part of the button: a label that can be selected would take the press.
        ui.style_mut().interaction.selectable_labels = false;
        ui.horizontal_top(|ui| {
            let (mark, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_body), Sense::hover());
            if open {
                widgets::icons::paint_triangle_down(ui.painter(), mark, theme.text_secondary());
            } else {
                widgets::icons::paint_triangle_right(ui.painter(), mark, theme.text_secondary());
            }
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(name).size(theme.font_size_body).strong().color(theme.text_primary()));
                    if !kinds.is_empty() {
                        ui.label(RichText::new(kinds).size(theme.font_size_small).color(theme.text_primary()));
                    }
                });
                ui.add(egui::Label::new(RichText::new(sums).size(theme.font_size_body).color(theme.text_primary())).wrap());
                if let Some((share, _, _)) = share {
                    ui.add(egui::Label::new(RichText::new(share).size(theme.font_size_small).color(theme.text_primary())).wrap());
                }
            });
        });
    });
    let rect = inner.response.rect;
    let round = CornerRadius::same(theme.border_radius as u8);
    ui.painter().set(track, egui::epaint::RectShape::new(rect, round, theme.bg_panel(), Stroke::new(1.0_f32, theme.border()), StrokeKind::Inside));
    if let Some((_, length, colour)) = share {
        let mut filled = rect;
        filled.set_width(rect.width() * length);
        // A quarter of the side's colour over the track: the words stay readable on both halves.
        ui.painter().set(fill, egui::epaint::RectShape::filled(filled, round, crate::gui::theme::translucent(colour, 64)));
    }

    let resp = ui.interact(rect, ui.make_persistent_id(("money_bar", key)), Sense::click());
    let share = share.map_or("", |(words, _, _)| words);
    let said = [name, kinds, sums, share].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(". ");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &said));
    if ui.ctx().has_accesskit_node(resp.id) {
        ui.ctx().accesskit_node_builder(resp.id, |n| n.set_expanded(open));
    }
    widgets::focus_ring(ui, theme, &resp);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_stroke(rect, round, Stroke::new(1.0_f32, theme.accent()), StrokeKind::Inside);
    }
    resp.hint(hint).clicked()
}

/// The first step: each regular item under the name, soonest first, then the ended ones.
fn coming(ui: &mut egui::Ui, theme: &Theme, b: &Books, x: &Bar, today: i64, key: &str) {
    if x.items.is_empty() {
        small(ui, theme, t("books.nothing_regular"));
        return;
    }
    ui.label(RichText::new(t("books.coming")).size(theme.font_size_small).strong().color(theme.text_secondary()));
    for &n in &x.items {
        let i = &b.items[n];
        let colour = if i.ended.is_empty() { theme.text_primary() } else { theme.text_secondary() };
        // The scope is round the row, never in it: in one of its own the button would see only what is
        // left of the row, and break its words letter by letter on a phone.
        ui.push_id(("money_item", key, n), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&i.name).size(theme.font_size_body).color(colour));
                if x.kinds.len() > 1 {
                    ui.label(RichText::new(kind_words(&i.kind).0).size(theme.font_size_small).color(theme.text_secondary()));
                }
                ui.label(RichText::new(item_amount(i)).size(theme.font_size_body).strong().color(colour));
                ui.label(RichText::new(item_when(i, today)).size(theme.font_size_body).color(theme.text_secondary()));
                if !i.link.is_empty() && widgets::Button::ghost(t("books.open_link")).hint("books.open_link_hint").show(ui, theme) {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&i.link));
                }
            });
        });
    }
}

/// The second step: every payment under the name, newest first, month by month. `kinds`: the name has more
/// than one kind of income, so each line says which it is. In a coin's book (`coin` is its name) a month
/// comes to what it did in each currency, never in dollars.
#[allow(clippy::too_many_arguments)]
fn payments(ui: &mut egui::Ui, theme: &Theme, b: &Books, entries: &[usize], kinds: bool, coin: Option<&str>, key: &str, view: &mut View) {
    let mut left = view.shown(key, PAYMENTS_AT_A_TIME);
    for (month, sum, lines) in by_month(b, entries) {
        if left == 0 {
            break;
        }
        ui.add_space(theme.spacing_sm);
        let sums = coin.map(|_| sums_by_currency(b, &lines));
        let heading = match &sums {
            Some(s) if s.is_empty() => month_words(&month),
            _ => tf("books.month_total", &[("month", &month_words(&month)), ("total", &sums.as_ref().map_or_else(|| dollars(sum), |s| sums_list(s)))]),
        };
        ui.add(egui::Label::new(RichText::new(heading).size(theme.font_size_body).strong().color(theme.text_primary())).wrap());
        for &n in lines.iter().take(left) {
            ui.push_id(("money_payment", n), |ui| payment(ui, theme, &b.entries[n], kinds, coin.unwrap_or_default()));
        }
        left -= lines.len().min(left);
    }
    ui.add_space(theme.spacing_sm);
    more(ui, theme, view, key, entries.len(), PAYMENTS_AT_A_TIME);
}

/// One payment, trade or paid promotion (`coin` is the name of the coin its book is about, if any; `kind`:
/// say what kind of income it is). A corrected one is struck through and says so, and why it does not count.
fn payment(ui: &mut egui::Ui, theme: &Theme, e: &Entry, kind: bool, coin: &str) {
    let mark = entry_mark(e);
    let text = |words: String| {
        let r = RichText::new(words).size(theme.font_size_body);
        if mark.is_empty() { r.color(theme.text_primary()) } else { r.color(theme.text_secondary()).strikethrough() }
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(day_words(&e.date)).size(theme.font_size_body).color(theme.text_secondary()));
        if e.is_trade() {
            ui.label(text(trade_words(e, coin)).strong());
            return;
        }
        if e.promotion {
            ui.label(text(e.paid_to_or_by.clone()).strong());
        }
        ui.label(text(e.name.clone()));
        if kind {
            ui.label(RichText::new(kind_words(&e.kind).0).size(theme.font_size_small).color(theme.text_secondary()));
        }
        ui.label(text(entry_amount(e)).strong());
        if !e.link.is_empty() && widgets::Button::ghost(t("books.open_post")).hint("books.open_post_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&e.link));
        }
    });
    if e.is_trade() {
        small(ui, theme, &held_after_words(e, coin));
    }
    if e.promotion {
        small(ui, theme, post_words(e));
    }
    for line in [&e.note, &mark] {
        if !line.is_empty() {
            small(ui, theme, line);
        }
    }
}

/// What a book holds, each with the day it was true and how long ago that is when it is old.
fn holdings(ui: &mut egui::Ui, theme: &Theme, book: &Book, held: &[Held], today: i64, view: &mut View) {
    ui.add_space(theme.spacing_md);
    ui.label(RichText::new(t("books.held")).size(theme.font_size_body).strong().color(theme.text_primary()));
    let list = format!("{}/held", book.id);
    for h in held.iter().take(view.shown(&list, HELD_AT_A_TIME)) {
        let line = tf("books.held_line", &[("amount", &grouped(&h.amount)), ("what", &h.what), ("day", &day_words(&h.as_of))]);
        let struck = !h.corrected.is_empty();
        let r = RichText::new(line).size(theme.font_size_body);
        ui.add(egui::Label::new(if struck { r.color(theme.text_secondary()).strikethrough() } else { r.color(theme.text_primary()) }).wrap());
        if struck {
            small(ui, theme, &tf("books.taken_back", &[("day", &day_words(&h.corrected))]));
        } else if h.stale {
            let days = today - parse_date(&h.as_of).unwrap_or(today);
            small(ui, theme, &tf("books.held_old", &[("days", &days)]));
        }
    }
    more(ui, theme, view, &list, held.len(), HELD_AT_A_TIME);
}

#[cfg(test)]
#[path = "money_tests.rs"]
pub(crate) mod tests;
