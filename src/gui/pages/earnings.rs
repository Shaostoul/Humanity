//! Earnings: what you earned, paid and sold, kept encrypted on this device (2027-01-01, docs/design/earnings.md, rung 1).
//! The entries and the sums are `humanity_protocol::earnings`, the file is src/gui/earnings_store.rs, and the website's
//! twin is web/pages/earnings-app.js: the same words by key, in the same order.
//!
//! One column: a year's sums, three buttons that start an entry, the entry being written, then the year's list. The open
//! entry stands above the list and not in it, so that changing its day never moves it out from under the cursor.

use egui::{Frame, RichText, Stroke};
use humanity_core::sealed_file::Problem;
use humanity_protocol::calendar::{date_string, parse_date};
use humanity_protocol::earnings::{of_year, sums, years, Entry, Kind, LONG_MAX, MONEY, SHORT_MAX, WHO_MAX};
use humanity_protocol::server_books::{amount_words, dollars};
use std::cell::RefCell;

use super::calendar::today_day;
use super::money::{day_words, kind_words};
use crate::gui::earnings_store::{self, new_entry};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, AlertKind, Button, Hint, TouchField};
use crate::gui::GuiState;
use humanity_core::i18n::{t, t_dyn, tf, tn};

/// What the page remembers between frames and keeps out of the saved list.
#[derive(Default)]
struct PageState {
    /// The year shown; this one until another is pressed.
    year: Option<String>,
    /// The entry opened for changing, and whether the page is still to go to it.
    open: Option<String>,
    go_to: bool,
    /// Delete was pressed: waiting for Delete it or Keep it.
    confirm: bool,
}

thread_local! {
    static LOCAL: RefCell<PageState> = RefCell::new(PageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut PageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

fn open(id: Option<String>) {
    with_local(|l| (l.go_to, l.open, l.confirm) = (id.is_some(), id, false));
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// How many minutes this computer's clock stood ahead of UTC on `day` at `time` (noon while no time is written).
fn zone_on(day: &str, time: &str) -> i32 {
    let minutes = time.split_once(':').and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?)).filter(|m| (0..1440).contains(m));
    parse_date(day).map_or(0, |d| (super::chat::local_offset_secs(d * 86_400 + minutes.unwrap_or(720) * 60) / 60) as i32)
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    earnings_store::sync(state);
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(widgets::page_frame(theme)).show(root, |ui| {
            let reduce_motion = state.prefs.settings.reduce_motion;
            widgets::single_column::scroll(ui, theme, "earnings_page", reduce_motion, |ui| draw_body(ui, theme, state));
        })
    });
    earnings_store::save_if_changed(state);
}

fn small(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).wrap());
}

fn draw_body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(t("earnings.title")).size(theme.font_size_title).color(theme.text_primary()));
    ui.label(RichText::new(t("earnings.intro")).color(theme.text_secondary()));
    small(ui, theme, t("earnings.private_note"));
    ui.add_space(theme.spacing_md);
    if !earnings_store::ready(state) {
        widgets::alert(ui, theme, AlertKind::Info, t("earnings.locked"));
        return;
    }
    let keep = &mut state.tools.earnings;
    match &keep.problem {
        Some(Problem::KeptAside(path)) => widgets::alert(ui, theme, AlertKind::Warning, &tf("earnings.kept_aside", &[("path", &path.display())])),
        Some(Problem::Unreadable(why)) => widgets::alert(ui, theme, AlertKind::Error, &tf("earnings.unreadable", &[("why", why)])),
        None => {}
    }
    if let Some((_, why)) = &keep.failed {
        widgets::alert(ui, theme, AlertKind::Error, &tf("earnings.not_saved", &[("why", why)]));
    }
    let year = draw_sums(ui, theme, &keep.items);
    ui.add_space(theme.spacing_sm);
    draw_add(ui, theme, &mut keep.items);
    ui.add_space(theme.spacing_sm);
    let now_open = with_local(|l| l.open.clone());
    if let Some(i) = keep.items.iter().position(|e| now_open.as_ref() == Some(&e.id)) {
        if draw_open(ui, theme, &mut keep.items[i]) {
            keep.items.remove(i);
            open(None);
        }
        ui.add_space(theme.spacing_sm);
    }
    draw_list(ui, theme, &keep.items, &year, now_open.as_deref());
}

/// The years, and the sums of the one shown, which is returned.
fn draw_sums(ui: &mut egui::Ui, theme: &Theme, items: &[Entry]) -> String {
    let this_year = humanity_core::text::prefix(&date_string(today_day()), 4).to_string();
    let mut all: Vec<String> = years(items).into_iter().map(str::to_string).collect();
    if !all.contains(&this_year) {
        all.push(this_year.clone());
        all.sort_unstable_by(|a, b| b.cmp(a));
    }
    let mut year = with_local(|l| l.year.clone()).filter(|y| all.contains(y)).unwrap_or(this_year);
    ui.horizontal_wrapped(|ui| {
        for y in all {
            if Button::tab(&y, y == year).hint("earnings.year_hint").show(ui, theme) {
                with_local(|l| l.year = Some(y.clone()));
                year = y;
            }
        }
    });
    ui.add_space(theme.spacing_sm);
    let s = sums(items, &year, MONEY);
    let cards = [("earnings.came_in", s.came_in), ("earnings.gifts", s.gifts), ("earnings.paid", s.paid), ("earnings.sold", s.sold)];
    // Two and two on a phone, so that none is left alone.
    let across = if ui.available_width() < 600.0 { 2 } else { 4 };
    for row in cards.chunks(across) {
        ui.columns(across, |cols| {
            for (col, (label, cents)) in cols.iter_mut().zip(row) {
                widgets::stat_card(col, theme, t_dyn(label), &dollars(*cents), None, None);
            }
        });
        ui.add_space(theme.spacing_xs);
    }
    small(ui, theme, t("earnings.sums_note"));
    if s.unfinished > 0 {
        ui.label(RichText::new(tn("earnings.unfinished", s.unfinished as i64, &[])).color(theme.warning()));
    }
    year
}

/// The three buttons: each puts an entry of today on the list and opens it.
fn draw_add(ui: &mut egui::Ui, theme: &Theme, items: &mut Vec<Entry>) {
    ui.horizontal_wrapped(|ui| {
        for (kind, word, hint) in [
            (Kind::In, "earnings.add_in", "earnings.add_in_hint"),
            (Kind::Cost, "earnings.add_cost", "earnings.add_cost_hint"),
            (Kind::Sold, "earnings.add_sold", "earnings.add_sold_hint"),
        ] {
            if Button::secondary(t_dyn(word)).hint(hint).show(ui, theme) {
                let day = date_string(today_day());
                let zone = zone_on(&day, "");
                let entry = new_entry(kind, day, zone, now_secs());
                open(Some(entry.id.clone()));
                with_local(|l| l.year = None);
                items.push(entry);
            }
        }
    });
}

/// What an entry still lacks, in words; nothing once it counts.
fn lacks(e: &Entry) -> Option<&'static str> {
    e.cents(MONEY).err().map(|l| t_dyn(&format!("earnings.lacks_{}", l.as_str())))
}

/// A label over a text box of the entry, each the whole width. The box's id is the entry's own, so the keyboard stays in it.
fn field(ui: &mut egui::Ui, theme: &Theme, id: &str, label: &'static str, value: &mut String, max: usize, hint: &'static str) -> egui::Response {
    ui.add(egui::Label::new(RichText::new(t(label)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
    let id = egui::Id::unique(("earnings_field", id.to_string(), label));
    let r = ui.add(egui::TextEdit::singleline(value).id(id).touch(ui).desired_width(f32::INFINITY).char_limit(max)).called(t(label)).hint(hint);
    crate::gui::visible_area::keep_in_view(ui, &r);
    ui.add_space(theme.spacing_xs);
    r
}

/// The entry being written. True when Delete it was pressed.
fn draw_open(ui: &mut egui::Ui, theme: &Theme, e: &mut Entry) -> bool {
    let before = e.clone();
    let mut gone = false;
    let card = Frame::NONE.fill(theme.bg_card()).stroke(Stroke::new(1.0_f32, theme.accent())).corner_radius(theme.border_radius).inner_margin(theme.card_padding);
    let card = card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let id = e.id.clone();
        let (title, who, who_hint, worth, why) = match e.kind {
            Kind::In => ("earnings.add_in", "earnings.who_in", "earnings.who_in_hint", "earnings.worth", "earnings.why_in"),
            Kind::Cost => ("earnings.add_cost", "earnings.who_cost", "earnings.who_cost_hint", "earnings.worth", "earnings.why_cost"),
            Kind::Sold => ("earnings.add_sold", "earnings.who_sold", "earnings.who_sold_hint", "earnings.worth_sold", "earnings.why_sold"),
        };
        ui.label(RichText::new(t_dyn(title)).color(theme.text_primary()));
        if let Some(words) = lacks(e) {
            ui.add(egui::Label::new(RichText::new(words).color(theme.warning())).wrap());
        }
        ui.add_space(theme.spacing_xs);
        ui.columns(2, |cols| {
            field(&mut cols[0], theme, &id, "earnings.day", &mut e.day, 10, "earnings.day_hint");
            field(&mut cols[1], theme, &id, "earnings.time", &mut e.time, 5, "earnings.time_hint");
        });
        field(ui, theme, &id, who, &mut e.who, WHO_MAX, who_hint);
        ui.columns(2, |cols| {
            field(&mut cols[0], theme, &id, "earnings.amount", &mut e.amount, SHORT_MAX, "earnings.amount_hint");
            field(&mut cols[1], theme, &id, "earnings.unit", &mut e.unit, 10, "earnings.unit_hint");
        });
        if !e.in_money(MONEY) && !e.unit.is_empty() {
            field(ui, theme, &id, worth, &mut e.worth, SHORT_MAX, "earnings.worth_hint");
            if e.kind != Kind::Sold {
                field(ui, theme, &id, "earnings.read_at", &mut e.read_at, WHO_MAX, "earnings.read_at_hint");
            }
        }
        if e.kind != Kind::Cost {
            field(ui, theme, &id, "earnings.cut", &mut e.cut, SHORT_MAX, "earnings.cut_hint");
        }
        if e.kind == Kind::In {
            super::server_settings::books::kind_field(ui, theme, &mut e.what);
            widgets::with_hint(ui, "earnings.gift_hint", |ui| widgets::toggle(ui, theme, t("earnings.gift"), &mut e.gift));
            ui.add_space(theme.spacing_xs);
        }
        field(ui, theme, &id, "earnings.proof", &mut e.proof, WHO_MAX, "earnings.proof_hint");
        ui.add(egui::Label::new(RichText::new(t_dyn(why)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        let why_id = egui::Id::unique(("earnings_field", id, "why"));
        ui.add(egui::TextEdit::multiline(&mut e.why).id(why_id).desired_rows(2).desired_width(f32::INFINITY).char_limit(LONG_MAX))
            .called(t_dyn(why))
            .hint("earnings.why_hint");
        ui.add_space(theme.spacing_sm);
        gone = draw_end(ui, theme);
    });
    if with_local(|l| std::mem::take(&mut l.go_to)) {
        card.response.scroll_to_me(Some(egui::Align::Min));
    }
    // A space typed into a number or the letters of a coin is never meant.
    for short in [&mut e.day, &mut e.time, &mut e.amount, &mut e.unit, &mut e.worth, &mut e.cut] {
        short.retain(|c| !c.is_whitespace());
    }
    e.unit.make_ascii_uppercase();
    if *e != before {
        if (&e.day, &e.time) != (&before.day, &before.time) {
            e.zone = zone_on(&e.day, &e.time);
        }
        e.updated_at = now_secs().max(before.updated_at + 1);
    }
    gone
}

/// Done and Delete, or the question before a deletion. True when Delete it was pressed.
fn draw_end(ui: &mut egui::Ui, theme: &Theme) -> bool {
    let mut gone = false;
    if with_local(|l| l.confirm) {
        ui.label(RichText::new(t("earnings.confirm_delete")).color(theme.text_primary()));
        ui.horizontal_wrapped(|ui| {
            gone = Button::danger(t("earnings.delete_yes")).hint("earnings.delete_yes_hint").show(ui, theme);
            if Button::secondary(t("earnings.keep")).hint("earnings.keep_hint").show(ui, theme) {
                with_local(|l| l.confirm = false);
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("earnings.done")).hint("earnings.done_hint").show(ui, theme) {
                open(None);
            }
            if Button::danger(t("earnings.delete")).hint("earnings.delete_hint").show(ui, theme) {
                with_local(|l| l.confirm = true);
            }
        });
    }
    gone
}

/// The year's entries, the newest first, without the open one.
fn draw_list(ui: &mut egui::Ui, theme: &Theme, items: &[Entry], year: &str, now_open: Option<&str>) {
    let shown: Vec<&Entry> = of_year(items, year).into_iter().map(|i| &items[i]).filter(|e| now_open != Some(e.id.as_str())).collect();
    if shown.is_empty() && now_open.is_none() {
        ui.label(RichText::new(t("earnings.empty")).color(theme.text_secondary()));
    }
    for e in shown {
        widgets::card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let (tag, color) = match e.kind {
                    Kind::In if e.gift => ("earnings.tag_gift", theme.success()),
                    Kind::In => ("earnings.tag_in", theme.success()),
                    Kind::Cost => ("earnings.tag_cost", theme.text_secondary()),
                    Kind::Sold => ("earnings.tag_sold", theme.info()),
                };
                let name = if e.who.trim().is_empty() { t("earnings.unnamed") } else { e.who.as_str() };
                if Button::ghost(name).hint("earnings.open_hint").show(ui, theme) {
                    open(Some(e.id.clone()));
                }
                let amount = match e.cents(MONEY) {
                    Ok(c) if e.in_money(MONEY) => dollars(c),
                    Ok(c) => format!("{} ({})", dollars(c), amount_words(&e.amount, &e.unit)),
                    Err(_) => String::new(),
                };
                ui.label(RichText::new(amount).color(theme.text_primary()));
                ui.label(RichText::new(t_dyn(tag)).size(theme.font_size_small).color(color));
                if e.kind == Kind::In && !e.what.is_empty() {
                    small(ui, theme, kind_words(&e.what).0);
                }
                if !e.year().is_empty() {
                    small(ui, theme, &day_words(&e.day));
                }
            });
            if let Some(words) = lacks(e) {
                ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.warning())).wrap());
            }
        });
        ui.add_space(theme.spacing_xs);
    }
}

/// Whether the page holds words kept nowhere yet (src/gui/drafts.rs): only when the last write failed, for everything
/// typed is written as it is typed.
pub(crate) fn unsent(state: &GuiState) -> bool {
    state.tools.earnings.failed.is_some()
}

/// Open the entry named `id` in `year` (the page snapshots draw an open one).
#[cfg(test)]
pub(crate) fn open_for_test(id: Option<&str>, year: Option<&str>) {
    open(id.map(str::to_string));
    with_local(|l| l.year = year.map(str::to_string));
}

#[cfg(test)]
#[path = "earnings_tests.rs"]
mod tests;
