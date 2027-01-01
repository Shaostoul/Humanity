//! What giving goes to, on the Donate page (2027-01-01, docs/design/funding.md): what HumanityOS costs a
//! month in steps, the wishlist, and what a server costs in each part of the world. Drawn by donate.rs,
//! after the ways to give and to help without money. The website's twin: web/pages/donate-giving.js.
//!
//! No amount is typed anywhere: a step's is the sum of its lines on the day it is read
//! (`humanity_protocol::giving`), and every line can be opened and checked. What comes in is shown only
//! where the server's books say it (gui/server_books.rs); without them there is no empty bar.

use egui::RichText;

use humanity_core::i18n::{t, t_dyn, tf};
use humanity_protocol::calendar::{date_string, parse_date};
use humanity_protocol::giving::{about, amounts, months, Amount, Kind, Line, Step, Wish};
use humanity_protocol::server_books::{cents, dollars, grouped, ordinary_month, Every};

use super::money::{day_words, month_words};
use super::wish_parts;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, icons, view_toggle};
use crate::gui::{DonateGiving, GuiPage, GuiState, How, ServerPrice};

/// The people of "For N people it takes N servers".
const MANY: u32 = 10_000;

/// Whole dollars, as people read them: "$5,010".
fn whole(amount: i64) -> String {
    format!("${}", grouped(&amount.to_string()))
}

/// A day something changes: "April 2027" for the first of a month, else the day.
fn when_words(day: i64) -> String {
    let date = date_string(day);
    if date.ends_with("-01") { month_words(&date[..7]) } else { day_words(&date) }
}

/// The card's big line, and what it will be when that is known to change.
pub fn amount_words(a: &Amount) -> (String, Option<String>) {
    let later = a.next.filter(|(_, c)| about(*c) != about(a.total));
    (
        tf("donate_goal.about_month", &[("amount", &whole(about(a.total)))]),
        later.map(|(day, c)| tf("donate_goal.about_from", &[("amount", &whole(about(c))), ("when", &when_words(day))])),
    )
}

/// Which months a step's figures are from.
pub fn figures_words(lines: &[Line]) -> Option<String> {
    let (first, last) = months(lines)?;
    Some(if first == last {
        tf("donate_goal.figures_one", &[("month", &month_words(first))])
    } else {
        tf("donate_goal.figures_range", &[("first", &month_words(first)), ("last", &month_words(last))])
    })
}

/// What one line costs each time, and under it the month that is from and what it changes to. The month is
/// not said again on each line when they are all from the one the step names (`one_month`).
pub fn line_words(l: &Line, one_month: bool, today: i64) -> (String, String) {
    let from = parse_date(&l.later_from);
    let later = from.is_some_and(|d| today >= d);
    let amount = |text: &str| dollars(cents(text).unwrap_or(0));
    let key = if l.every == Every::Year { "donate_goal.a_year" } else { "donate_goal.a_month" };
    let now = tf(key, &[("amount", &amount(if later { &l.later_usd } else { &l.usd }))]);
    let month = (!one_month).then(|| tf("donate_goal.line_from", &[("month", &month_words(&l.as_of))]));
    let change = from.filter(|_| !later).map(|day| tf("donate_goal.line_later", &[("amount", &amount(&l.later_usd)), ("when", &when_words(day))]));
    (now, month.into_iter().chain(change).collect::<Vec<_>>().join(" "))
}

/// What one person's share of a full server comes to: cents under a dollar, dollars from there on.
pub fn each_words(usd: f64, people: u32) -> String {
    let cents = (usd * 100.0 / people.max(1) as f64).round() as i64;
    if cents < 100 { tf("donate_goal.servers_cents", &[("cents", &cents)]) } else { tf("donate_goal.servers_each", &[("amount", &dollars(cents))]) }
}

/// What a strong server could hold later, with its price: an estimate, and said to be one.
pub fn planned_words(s: &ServerPrice) -> Option<String> {
    let key = if s.planned_price_sure == Some(true) { "donate_goal.servers_planned" } else { "donate_goal.servers_planned_from" };
    Some(tf(key, &[("people", &grouped(&s.people_planned?.to_string())), ("amount", &whole(s.full_planned_usd?.round() as i64))]))
}

fn words(ui: &mut egui::Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

fn heading(ui: &mut egui::Ui, theme: &Theme, title: &str, under: &str) {
    words(ui, title, theme.font_size_heading, theme.text_primary());
    words(ui, under, theme.font_size_body, theme.text_secondary());
    ui.add_space(theme.spacing_sm);
}

/// A picture and a name beside it.
fn named(ui: &mut egui::Ui, theme: &Theme, icon: &str, name: &str) {
    ui.horizontal(|ui| {
        let side = theme.font_size_heading * 1.3;
        if let Some(picture) = icons::named(icon) {
            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::hover());
            picture.paint(ui.painter(), rect, theme.accent());
        }
        words(ui, name, theme.font_size_heading, theme.text_primary());
    });
}

/// The three parts, each only when it has something to show. `today`: a day number (calendar.rs).
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, today: i64) {
    let steps = crate::gui::giving::steps(state);
    let wishes = crate::gui::giving::wishes(state);
    let comes_in = state.governance.books.published().map(|p| ordinary_month(&p.books).0).filter(|c| *c > 0);
    let given = &state.governance.donate_giving;
    if !steps.is_empty() {
        draw_steps(ui, theme, given, &steps, comes_in, today);
        ui.add_space(theme.spacing_lg);
    }
    let chat = !wishes.is_empty() && draw_wishes(ui, theme, given, &wishes);
    if !wishes.is_empty() {
        ui.add_space(theme.spacing_lg);
    }
    if !given.servers.is_empty() {
        let guide = draw_servers(ui, theme, &given.servers);
        ui.add_space(theme.spacing_lg);
        if guide {
            crate::gui::bottom_strip::open_library_doc(&ui.ctx().clone(), state, "self-hosting", "donate_goal.servers_own_hint");
        }
    }
    if chat {
        state.go(GuiPage::Chat, How::From);
    }
}

/// `text` in the person's language, where the shipped lists have it (gui/donate_data.rs).
fn said<'a>(given: &'a DonateGiving, text: &'a str) -> &'a str {
    given.words.get(text).map_or(text, String::as_str)
}

fn draw_steps(ui: &mut egui::Ui, theme: &Theme, given: &DonateGiving, steps: &[Step], comes_in: Option<i64>, today: i64) {
    heading(ui, theme, t("donate_goal.steps_title"), t("donate_goal.steps_line"));
    let sums = amounts(steps, today);
    cards::Grid::new("giving_steps").min_width(theme.font_size_body * 17.0).max_columns(3).gap(theme.spacing_sm).show_with_details(
        ui,
        theme,
        steps.len(),
        |ui, i| {
            let (step, sum) = (&steps[i], &sums[i]);
            named(ui, theme, &step.icon, said(given, &step.name));
            if sum.total > 0 {
                let (now, later) = amount_words(sum);
                words(ui, &now, theme.font_size_title, theme.accent());
                if let Some(later) = later {
                    words(ui, &later, theme.font_size_small, theme.text_secondary());
                }
                if let Some(comes_in) = comes_in {
                    ui.add_space(theme.spacing_xs);
                    cards::gauge(ui, theme, comes_in as f32, sum.total as f32, theme.success());
                    words(ui, &tf("donate_goal.comes_in", &[("amount", &whole(about(comes_in)))]), theme.font_size_small, theme.text_secondary());
                }
            }
            if !step.brings.is_empty() {
                ui.add_space(theme.spacing_xs);
                words(ui, said(given, &step.brings), theme.font_size_body, theme.text_primary());
            }
            if step.lines.is_empty() {
                return false;
            }
            if let Some(figures) = figures_words(&step.lines) {
                words(ui, &figures, theme.font_size_small, theme.text_secondary());
            }
            ui.add_space(theme.spacing_xs);
            cards::fold(ui, theme, ("giving_step", &step.id), t("donate_goal.step_open"), "donate_goal.step_open_hint")
        },
        |ui, i| draw_lines(ui, theme, given, &steps[i], &sums[i], i > 0, today),
    );
}

/// Everything a step pays, its sum, and whose figures they are.
fn draw_lines(ui: &mut egui::Ui, theme: &Theme, given: &DonateGiving, step: &Step, sum: &Amount, later_step: bool, today: i64) {
    cards::detail_heading(ui, theme, said(given, &step.name), t("donate_goal.step_open"));
    let row = |ui: &mut egui::Ui, what: &str, amount: &str, under: &str, strong: bool| {
        // From the top: a plain `horizontal` centred the name, and the amount stood higher than it.
        ui.horizontal_top(|ui| {
            let amount_w = theme.font_size_body * 9.0;
            let left = (ui.available_width() - amount_w - ui.spacing().item_spacing.x).max(1.0);
            ui.allocate_ui_with_layout(egui::vec2(left, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_min_width(left);
                words(ui, what, theme.font_size_body, if strong { theme.accent() } else { theme.text_primary() });
                if !under.is_empty() {
                    words(ui, under, theme.font_size_small, theme.text_secondary());
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                words(ui, amount, theme.font_size_body, if strong { theme.accent() } else { theme.text_primary() });
            });
        });
    };
    let one_month = months(&step.lines).is_some_and(|(first, last)| first == last);
    for l in &step.lines {
        let (amount, under) = line_words(l, one_month, today);
        row(ui, said(given, &l.what), &amount, &under, false);
    }
    ui.separator();
    row(ui, t("donate_goal.sum_own"), &tf("donate_goal.a_month", &[("amount", &dollars(sum.own))]), "", true);
    if later_step {
        row(ui, t("donate_goal.sum_total"), &tf("donate_goal.a_month", &[("amount", &dollars(sum.total))]), "", true);
    }
    for text in [&step.note, &step.cite].into_iter().filter(|x| !x.is_empty()) {
        ui.add_space(theme.spacing_xs);
        words(ui, said(given, text), theme.font_size_small, theme.text_secondary());
    }
    if !step.link.is_empty() {
        ui.add_space(theme.spacing_xs);
        if widgets::Button::secondary(t("donate_goal.source")).hint("donate_goal.source_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&step.link));
        }
    }
}

/// True when an opened wish asked for the chat.
fn draw_wishes(ui: &mut egui::Ui, theme: &Theme, given: &DonateGiving, wishes: &[Wish]) -> bool {
    heading(ui, theme, t("donate_goal.wishes_title"), t("donate_goal.wishes_line"));
    // What has come stands last: what would help now is what the list is for.
    let mut rows: Vec<&Wish> = wishes.iter().collect();
    rows.sort_by_key(|w| !w.got.is_empty());
    let open = wish_parts::opened(ui.ctx());
    let list = |w: &Wish| given.parts.get(&w.parts).filter(|_| w.got.is_empty());
    cards::Grid::new("giving_wishes").min_width(theme.font_size_body * 12.0).max_columns(4).gap(theme.spacing_sm).show(ui, theme, rows.len(), |ui, i| {
        let w = rows[i];
        let here = !w.got.is_empty();
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(theme.font_size_title), egui::Sense::hover());
            if let Some(picture) = icons::named(if here { "check" } else if w.icon.is_empty() { "star" } else { &w.icon }) {
                picture.paint(ui.painter(), rect, if here { theme.success() } else { theme.accent() });
            }
            match (here, w.kind) {
                (true, _) => {}
                (_, Kind::Need) => cards::status_badge(ui, theme, t("donate_goal.need"), theme.accent()),
                (_, Kind::Want) => cards::plain_badge(ui, theme, t("donate_goal.want")),
            }
        });
        words(ui, said(given, &w.name), theme.font_size_body, theme.text_primary());
        if here {
            words(ui, &tf("donate_goal.got", &[("day", &day_words(&w.got))]), theme.font_size_small, theme.success());
            words(ui, said(given, &w.thanks), theme.font_size_small, theme.text_secondary());
            return;
        }
        words(ui, said(given, &w.why), theme.font_size_small, theme.text_secondary());
        // A wish of several things costs what its parts add up to.
        let price = match cents(&w.usd).map(|c| (c, &w.usd_read)).or_else(|| list(w).map(|l| (l.sums().0, &l.read))) {
            Some((c, read)) => tf("donate_goal.price", &[("amount", &dollars(c)), ("day", &day_words(read))]),
            None => t("donate_goal.price_unknown").to_string(),
        };
        words(ui, &price, theme.font_size_small, theme.text_secondary());
        if !w.link.is_empty() && widgets::Button::secondary(t("donate_goal.wish_link")).hint("donate_goal.wish_link_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&w.link));
        }
        if list(w).is_some() {
            let is_open = open.as_deref() == Some(w.parts.as_str());
            let (says, hint) = if is_open { (t("wish_parts.close"), "wish_parts.close_hint") } else { (t("wish_parts.open"), "wish_parts.open_hint") };
            if widgets::Button::primary(says).hint(hint).show(ui, theme) {
                wish_parts::set_opened(ui.ctx(), (!is_open).then_some(w.parts.as_str()));
            }
        }
    });
    words(ui, t("donate_goal.wishes_plain"), theme.font_size_body, theme.text_secondary());
    // Opened, it stands under all the cards, as wide as the page.
    let Some(w) = rows.iter().copied().find(|w| open.as_deref() == Some(w.parts.as_str())) else { return false };
    let Some(parts) = list(w) else { return false };
    ui.add_space(theme.spacing_lg);
    wish_parts::draw(ui, theme, given, said(given, &w.name), parts)
}

/// A card for each part of the world. True when the guide to running a server was pressed.
fn draw_servers(ui: &mut egui::Ui, theme: &Theme, servers: &[ServerPrice]) -> bool {
    let read = servers.iter().map(|s| s.read.as_str()).max().unwrap_or_default();
    heading(ui, theme, t("donate_goal.servers_title"), &tf("donate_goal.servers_line", &[("day", &day_words(read))]));
    let id = egui::Id::unique("giving_servers_strong");
    let mut chosen: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    let choices = [
        view_toggle::Choice { word: t("donate_goal.servers_today"), hint: "donate_goal.servers_today_hint", picture: view_toggle::Picture::None },
        view_toggle::Choice { word: t("donate_goal.servers_strong"), hint: "donate_goal.servers_strong_hint", picture: view_toggle::Picture::None },
    ];
    if view_toggle::show_choices(ui, theme, "giving_servers", &choices, &mut chosen) {
        ui.data_mut(|d| d.insert_temp(id, chosen));
    }
    ui.add_space(theme.spacing_sm);
    let strong = chosen == 1;
    let rows: Vec<&ServerPrice> = servers.iter().filter(|s| s.full_today_usd.is_some() && (s.size == "strong") == strong).collect();
    cards::Grid::new("giving_servers_grid").min_width(theme.font_size_body * 10.5).max_columns(3).keep_column_width().gap(theme.spacing_sm).show(ui, theme, rows.len(), |ui, i| {
        let s = rows[i];
        let usd = s.full_today_usd.unwrap_or_default();
        words(ui, t_dyn(&format!("donate_goal.region_{}", s.region.replace('-', "_"))), theme.font_size_body, theme.text_primary());
        words(ui, &tf("donate_goal.a_month", &[("amount", &whole(usd.round() as i64))]), theme.font_size_heading, theme.accent());
        words(ui, &tf("donate_goal.servers_at_once", &[("people", &grouped(&s.people_today.to_string()))]), theme.font_size_small, theme.text_primary());
        words(ui, &each_words(usd, s.people_today), theme.font_size_small, theme.text_secondary());
        if let Some(planned) = planned_words(s).filter(|_| strong) {
            words(ui, &planned, theme.font_size_small, theme.text_secondary());
        }
        ui.add_space(theme.spacing_xs);
        if widgets::Button::ghost(&format!("{}, {}", s.host, s.city)).hint("donate_goal.servers_source_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&s.source));
        }
    });
    if let Some(people) = servers.iter().map(|s| s.people_today).min().filter(|p| *p > 0) {
        let many = tf("donate_goal.servers_people", &[("people", &grouped(&people.to_string())), ("many", &grouped(&MANY.to_string())), ("servers", &MANY.div_ceil(people))]);
        words(ui, &many, theme.font_size_body, theme.text_primary());
    }
    ui.add_space(theme.spacing_xs);
    words(ui, t("donate_goal.servers_own"), theme.font_size_body, theme.text_primary());
    widgets::Button::secondary(t("donate_goal.servers_own_button")).hint("donate_goal.servers_own_hint").show(ui, theme)
}

#[cfg(test)]
#[path = "giving_tests.rs"]
mod tests;
