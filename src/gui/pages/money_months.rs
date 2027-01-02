//! What came in, month by month (docs/design/money-page.md, "Month by month"): one line for each way money came
//! in, and the same figures in a table a button opens. The operator, 2027-01-01: "We could have like a line
//! chart or whatever that should the monthly income?"
//!
//! A book of the server's or of anything else is counted in dollars. A coin's book stands under its own notice
//! and keeps its own chart, in the currency it came in: nothing of it is ever added to the others, and nothing
//! is turned into dollars (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md).
//!
//! Nothing is guessed. A month with nothing is $0 where the owner says everything is listed; where nobody says so
//! the line breaks, and a line under the chart says what a break means. A month that is not over says "so far".

use humanity_core::i18n::{labelled, t, t_dyn, tf};
use humanity_protocol::calendar::{civil_from_days, parse_date};
use humanity_protocol::server_books::{income_by_month, sum_words, Book, IncomeChart, IncomeLine};

use super::{kinds_list, month_words, more, small, Step, View};
use crate::gui::server_books::Published;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, data_table, named_lines};

/// How many months the table shows at a time.
const MONTHS_AT_A_TIME: usize = 24;
/// What the table writes for a month nobody wrote anything down for; the line under the chart says so.
const NOTHING_WRITTEN: &str = "\u{2013}";

/// A month under the chart, short: "Oct 2026".
fn short_month(month: &str) -> String {
    match parse_date(&format!("{month}-01")).map(civil_from_days) {
        Some((y, m, _)) => tf("calendar.month_year", &[("month", &t_dyn(&format!("calendar.month_short_{m}"))), ("year", &y)]),
        None => month.to_string(),
    }
}

/// A month's words, which say when it was not over yet: "December 2026, so far".
pub fn month_so_far(c: &IncomeChart, n: usize, short: bool) -> String {
    let words = if short { short_month(&c.months[n]) } else { month_words(&c.months[n]) };
    if c.so_far && n + 1 == c.months.len() {
        tf("books.chart_so_far", &[("month", &words)])
    } else {
        words
    }
}

/// What a line is called: its name, or how many smaller ones share it.
pub fn line_name(l: &IncomeLine) -> String {
    if l.who.is_empty() {
        tf("books.chart_others", &[("count", &l.names)])
    } else {
        l.who.clone()
    }
}

/// What a chart is of: "What came in each month, in dollars", or for a coin "Commission each month, in SOL".
pub fn chart_words(book: &Book, c: &IncomeChart) -> String {
    if book.coin.is_empty() {
        t("books.chart_dollars").to_string()
    } else {
        tf("books.chart_coin", &[("kinds", &kinds_list(&c.kinds)), ("currency", &c.currency)])
    }
}

/// A month pointed at: its name, then every line with what it was, or that nothing was written down.
pub fn told(c: &IncomeChart, n: usize) -> String {
    let line = |l: &IncomeLine| labelled(&line_name(l), l.months[n].as_ref().map_or_else(|| t("books.chart_nothing").to_string(), |a| sum_words(a, &c.currency)));
    std::iter::once(month_so_far(c, n, false)).chain(c.lines.iter().map(line)).collect::<Vec<_>>().join("\n")
}

/// The charts of what came into `book`: one, or for a coin's book one for each currency. A single month is no
/// chart: the bars under it say it.
pub(super) fn show(ui: &mut egui::Ui, theme: &Theme, p: &Published, book: &Book, view: &mut View) {
    for c in income_by_month(&p.books, &book.id, (p.at / 86_400_000) as i64).iter().filter(|c| c.months.len() > 1) {
        chart(ui, theme, book, c, view);
    }
}

fn chart(ui: &mut egui::Ui, theme: &Theme, book: &Book, c: &IncomeChart, view: &mut View) {
    let words = chart_words(book, c);
    ui.add_space(theme.spacing_sm);
    small(ui, theme, &words);
    ui.add_space(theme.spacing_xs);
    let names: Vec<String> = c.lines.iter().map(line_name).collect();
    let colours = theme.chart_colors();
    let line = |(n, l): (usize, &IncomeLine)| named_lines::Line {
        name: &names[n],
        colour: colours[n % colours.len()],
        values: l.months.iter().map(|a| a.as_ref().and_then(|a| a.parse().ok())).collect(),
    };
    let lines = named_lines::Lines {
        label: &words,
        lines: c.lines.iter().enumerate().map(line).collect(),
        value_words: &|v| sum_words(&plain(v), &c.currency),
        under: &|n| month_so_far(c, n, true),
        told: &|n| told(c, n),
    };
    named_lines::show(ui, theme, &lines);
    if c.lines.iter().any(|l| l.months.iter().any(Option::is_none)) {
        small(ui, theme, t("books.chart_gap"));
    }
    ui.add_space(theme.spacing_xs);

    let key = format!("{}/months/{}", book.id, c.currency);
    let open = view.step(&key) != Step::Closed;
    let (label, hint) = if open { ("books.chart_hide", "books.chart_hide_hint") } else { ("books.chart_numbers", "books.chart_numbers_hint") };
    if ui.push_id(("money_months", &key), |ui| widgets::Button::secondary(t(label)).hint(hint).show(ui, theme)).inner {
        view.set(&key, if open { Step::Closed } else { Step::Coming });
    }
    if open {
        ui.add_space(theme.spacing_xs);
        table(ui, theme, c, &names, &key, view);
    }
    ui.add_space(theme.spacing_sm);
}

/// The chart's figures: a row for each month, the newest first, and with more than one way what they came to
/// together.
fn table(ui: &mut egui::Ui, theme: &Theme, c: &IncomeChart, names: &[String], key: &str, view: &mut View) {
    let min = theme.touch_target * 2.0;
    let mut columns = vec![data_table::Column::new(t("books.chart_month"), 1.3, min * 1.3)];
    // First, where a phone shows it before the table is moved sideways.
    let together = names.len() > 1;
    if together {
        columns.push(data_table::Column::new(t("books.chart_together"), 1.0, min));
    }
    columns.extend(names.iter().map(|n| data_table::Column::new(n, 1.0, min)));
    let shown = view.shown(key, MONTHS_AT_A_TIME).min(c.months.len());
    data_table::show(ui, theme, ("money_months_table", key), &columns, shown, |ui, row, column| {
        let n = c.months.len() - 1 - row;
        if column == 0 {
            data_table::text_cell(ui, theme, &month_so_far(c, n, false), theme.text_primary(), false);
            return;
        }
        let all = together && column == 1;
        let amount = if all { &c.together[n] } else { &c.lines[column - 1 - usize::from(together)].months[n] };
        match amount {
            Some(a) => data_table::text_cell(ui, theme, &sum_words(a, &c.currency), theme.text_primary(), all),
            None => data_table::text_cell(ui, theme, NOTHING_WRITTEN, theme.text_secondary(), false),
        }
    });
    more(ui, theme, view, key, c.months.len(), MONTHS_AT_A_TIME);
}

/// A value of the scale as a plain amount: up to nine decimals, none that is not needed.
fn plain(v: f64) -> String {
    let words = format!("{v:.9}");
    words.trim_end_matches('0').trim_end_matches('.').to_string()
}
