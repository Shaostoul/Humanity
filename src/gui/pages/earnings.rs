//! Earnings: what you earned, paid and sold, kept encrypted on this device (2027-01-01, docs/design/earnings.md, rungs 1 to 4).
//! The entries and the sums are `humanity_protocol::earnings`, the file is src/gui/earnings_store.rs, and the website's
//! twin is web/pages/earnings-app.js: the same words by key, in the same order.
//!
//! One column: a year's sums, three buttons that start an entry, the entry being written, then the year's list. The open
//! entry stands above the list and not in it, so that changing its day never moves it out from under the cursor.

use egui::{Color32, Frame, RichText, Stroke};
use humanity_core::sealed_file::Problem;
use humanity_protocol::calendar::{date_string, parse_date};
use humanity_protocol::earnings::{of_year, origins, sums, year_end_open, years, Entry, Kind, Origin, FILES_MAX, FILE_BYTES_MAX, LONG_MAX, MONEY, SHORT_MAX, WHO_MAX};
use humanity_protocol::server_books::{amount_words, dollars};
use std::cell::RefCell;

use super::calendar::today_day;
use super::money::{day_words, kind_words};
use crate::gui::earnings_store::{self, new_entry, NotKept, Proofs};
use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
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
    /// The year saved for a tax adviser, and where that file is or why there is none.
    saved: Option<(String, Result<(String, Vec<String>), String>)>,
    /// The open entry's files: the picker while it is open, the one waiting for a yes before it is deleted, and what the
    /// last press came to.
    picker: Option<FilePickerState>,
    remove: Option<String>,
    told: Option<(AlertKind, String)>,
}

thread_local! {
    static LOCAL: RefCell<PageState> = RefCell::new(PageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut PageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

fn open(id: Option<String>) {
    with_local(|l| (l.go_to, l.open, l.confirm, l.picker, l.remove, l.told) = (id.is_some(), id, false, None, None, None));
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
    draw_picker(ctx, theme, state);
    earnings_store::save_if_changed(state);
}

/// The file picker of the open entry, while it is open: what is chosen is kept with that entry.
fn draw_picker(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(mut picker) = with_local(|l| l.picker.take()) else { return };
    match file_picker_modal(ctx, theme, &mut picker, t("earnings.file_add")) {
        FilePickerResult::Open => with_local(|l| l.picker = Some(picker)),
        FilePickerResult::Cancelled => {}
        FilePickerResult::Picked(paths) => keep_files(state, &paths),
    }
}

/// Keep a copy of each of `paths` with the open entry, as many as it can hold, and say which was not kept.
fn keep_files(state: &mut GuiState, paths: &[std::path::PathBuf]) {
    let Some(proofs) = earnings_store::proofs(state) else { return };
    let id = with_local(|l| l.open.clone());
    let Some(e) = state.tools.earnings.items.iter_mut().find(|e| id.as_ref() == Some(&e.id)) else { return };
    let mut told = Vec::new();
    for path in paths {
        if e.files.len() == FILES_MAX {
            break;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match proofs.keep(path) {
            Ok(file) => {
                e.files.push(file);
                e.updated_at = now_secs().max(e.updated_at + 1);
            }
            Err(NotKept::TooBig) => told.push(tf("earnings.file_too_big", &[("name", &name), ("max", &(FILE_BYTES_MAX >> 20))])),
            Err(NotKept::Because(why)) => told.push(tf("earnings.file_failed", &[("name", &name), ("why", &why)])),
        }
    }
    with_local(|l| l.told = (!told.is_empty()).then(|| (AlertKind::Error, told.join("\n"))));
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
        crate::gui::locked::draw(ui, theme, state, t("earnings.locked"));
        return;
    }
    let Some(proofs) = earnings_store::proofs(state) else { return };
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
    draw_save(ui, theme, &keep.items, &year, &proofs);
    draw_year_end(ui, theme, &mut keep.items);
    ui.add_space(theme.spacing_sm);
    draw_add(ui, theme, &mut keep.items);
    ui.add_space(theme.spacing_sm);
    let now_open = with_local(|l| l.open.clone());
    if let Some(i) = keep.items.iter().position(|e| now_open.as_ref() == Some(&e.id)) {
        let told = origins(&keep.items, MONEY).get(&i).map(|o| came_from(theme, &keep.items, &keep.items[i], o)).unwrap_or_default();
        if draw_open(ui, theme, &mut keep.items[i], &told, &proofs) {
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
    if s.gain != 0 || s.gain_long != 0 {
        ui.add(egui::Label::new(tf("earnings.gain_year", &[("sum", &gain_words(s.gain)), ("long", &gain_words(s.gain_long))])).wrap());
    }
    if s.gain_unknown > 0 {
        ui.label(RichText::new(tn("earnings.gain_unknown", s.gain_unknown as i64, &[])).color(theme.warning()));
    }
    if s.unfinished > 0 {
        ui.label(RichText::new(tn("earnings.unfinished", s.unfinished as i64, &[])).color(theme.warning()));
    }
    year
}

/// The year as one file for a tax adviser, once it has an entry. The file is not locked, and the line under it says so.
fn draw_save(ui: &mut egui::Ui, theme: &Theme, items: &[Entry], year: &str, proofs: &Proofs) {
    if !items.iter().any(|e| e.year() == year) {
        return;
    }
    if Button::secondary(t("earnings.save")).hint("earnings.save_hint").show(ui, theme) {
        let saved = super::earnings_save::save(items, year, proofs, &super::earnings_save::folder()).map(|(p, without)| (p.display().to_string(), without));
        with_local(|l| l.saved = Some((year.to_string(), saved)));
    }
    match with_local(|l| l.saved.clone()).filter(|(y, _)| y == year) {
        Some((_, Ok((path, without)))) => {
            widgets::alert(ui, theme, AlertKind::Info, &tf("earnings.saved", &[("path", &path)]));
            if !without.is_empty() {
                widgets::alert(ui, theme, AlertKind::Warning, &tf("earnings.save_without", &[("names", &without.join("; "))]));
            }
        }
        Some((_, Err(why))) => widgets::alert(ui, theme, AlertKind::Error, &tf("earnings.save_failed", &[("why", &why)])),
        None => {}
    }
}

/// "gain $25" or "loss $25".
fn gain_words(cents: i64) -> String {
    let amount = dollars(cents.abs());
    if cents < 0 { tf("earnings.loss", &[("amount", &amount)]) } else { tf("earnings.gain", &[("amount", &amount)]) }
}

fn gain_color(theme: &Theme, cents: i64) -> Color32 {
    if cents < 0 { theme.text_secondary() } else { theme.success() }
}

/// The name an entry goes by in the list: who it was with, or for coins moved from which wallet into which.
fn name(e: &Entry) -> String {
    let wallet = |name: &str| if name.trim().is_empty() { t("earnings.unnamed_wallet").to_string() } else { name.trim().to_string() };
    match e.who.trim() {
        _ if e.kind == Kind::Moved => tf("earnings.moved_row", &[("from", &wallet(&e.wallet)), ("into", &wallet(&e.into))]),
        "" => t("earnings.unnamed").to_string(),
        who => who.to_string(),
    }
}

/// Why the gain of coins that left is not known; nothing when it is, or when they were only moved.
fn open_point(theme: &Theme, e: &Entry, o: &Origin) -> Option<(String, Color32)> {
    if !o.missing.is_empty() {
        Some((tf("earnings.missing", &[("coins", &amount_words(&o.missing, &e.unit))]), theme.warning()))
    } else {
        (o.gift && e.kind != Kind::Moved).then(|| (t("earnings.gift_gain").to_string(), theme.text_secondary()))
    }
}

/// Where the coins of an entry came from, a line for each part, for the open entry.
fn came_from(theme: &Theme, items: &[Entry], e: &Entry, o: &Origin) -> Vec<(String, Color32)> {
    let mut lines: Vec<_> = o
        .pieces
        .iter()
        .map(|p| {
            let source = &items[p.from];
            let coins = amount_words(&p.amount, &e.unit);
            let words = tf("earnings.came_from", &[("coins", &coins), ("who", &name(source)), ("day", &day_words(&source.day)), ("worth", &dollars(p.cost))]);
            (words, theme.text_secondary())
        })
        .collect();
    lines.extend(o.gain.map(|g| (gain_words(g), gain_color(theme, g))));
    if !o.pieces.is_empty() {
        lines.push((t("earnings.first_out").to_string(), theme.text_muted()));
    }
    lines.extend(open_point(theme, e, o));
    lines
}

/// On the day after a year that brought fees in coins: what was left unclaimed on its last day? Asked until an entry says so.
fn draw_year_end(ui: &mut egui::Ui, theme: &Theme, items: &mut Vec<Entry>) {
    let Some((day, unit)) = year_end_open(items, today_day(), MONEY) else { return };
    ui.add_space(theme.spacing_sm);
    widgets::alert(ui, theme, AlertKind::Info, &tf("earnings.year_end", &[("day", &day_words(&day))]));
    ui.horizontal_wrapped(|ui| {
        let some = Button::secondary(t("earnings.year_end_add")).hint("earnings.year_end_add_hint").show(ui, theme);
        let none = Button::secondary(t("earnings.year_end_none")).hint("earnings.year_end_none_hint").show(ui, theme);
        if some || none {
            let zone = zone_on(&day, "");
            let amount = if none { "0".to_string() } else { String::new() };
            let entry = Entry { unit, amount, ..new_entry(Kind::Waiting, day.clone(), zone, now_secs()) };
            open(some.then(|| entry.id.clone()));
            with_local(|l| l.year = Some(humanity_core::text::prefix(&day, 4).to_string()));
            items.push(entry);
        }
    });
    ui.add_space(theme.spacing_sm);
}

/// The three buttons: each puts an entry of today on the list and opens it.
fn draw_add(ui: &mut egui::Ui, theme: &Theme, items: &mut Vec<Entry>) {
    ui.horizontal_wrapped(|ui| {
        for (kind, word, hint) in [
            (Kind::In, "earnings.add_in", "earnings.add_in_hint"),
            (Kind::Cost, "earnings.add_cost", "earnings.add_cost_hint"),
            (Kind::Sold, "earnings.add_coins", "earnings.add_coins_hint"),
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
    e.lacks(MONEY).map(|l| t_dyn(&format!("earnings.lacks_{l}")))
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

/// The entry being written, and where its coins came from. True when Delete it was pressed.
fn draw_open(ui: &mut egui::Ui, theme: &Theme, e: &mut Entry, told: &[(String, Color32)], proofs: &Proofs) -> bool {
    let before = e.clone();
    let mut gone = false;
    let card = Frame::NONE.fill(theme.bg_card()).stroke(Stroke::new(1.0_f32, theme.accent())).corner_radius(theme.border_radius).inner_margin(theme.card_padding);
    let card = card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let id = e.id.clone();
        let (title, who, who_hint, worth, why) = match e.kind {
            Kind::In => ("earnings.add_in", "earnings.who_in", "earnings.who_in_hint", "earnings.worth", "earnings.why_in"),
            Kind::Cost => ("earnings.add_cost", "earnings.who_cost", "earnings.who_cost_hint", "earnings.worth", "earnings.why_cost"),
            Kind::Bought => ("earnings.add_coins", "earnings.who_bought", "earnings.who_bought_hint", "earnings.worth_bought", "earnings.why_sold"),
            Kind::Waiting => ("earnings.add_coins", "earnings.who_waiting", "earnings.who_waiting_hint", "earnings.worth", "earnings.why_sold"),
            Kind::Sold | Kind::Moved => ("earnings.add_coins", "earnings.who_sold", "earnings.who_sold_hint", "earnings.worth_sold", "earnings.why_sold"),
        };
        ui.label(RichText::new(t_dyn(title)).color(theme.text_primary()));
        if e.of_coins() {
            ui.horizontal_wrapped(|ui| {
                for (kind, word, hint) in [
                    (Kind::Sold, "earnings.kind_sold", "earnings.kind_sold_hint"),
                    (Kind::Bought, "earnings.kind_bought", "earnings.kind_bought_hint"),
                    (Kind::Moved, "earnings.kind_moved", "earnings.kind_moved_hint"),
                    (Kind::Waiting, "earnings.kind_waiting", "earnings.kind_waiting_hint"),
                ] {
                    if Button::tab(t_dyn(word), kind == e.kind).hint(hint).show(ui, theme) {
                        e.kind = kind;
                    }
                }
            });
        }
        if let Some(words) = lacks(e) {
            ui.add(egui::Label::new(RichText::new(words).color(theme.warning())).wrap());
        }
        ui.add_space(theme.spacing_xs);
        ui.columns(2, |cols| {
            field(&mut cols[0], theme, &id, "earnings.day", &mut e.day, 10, "earnings.day_hint");
            field(&mut cols[1], theme, &id, "earnings.time", &mut e.time, 5, "earnings.time_hint");
        });
        if e.kind != Kind::Moved {
            field(ui, theme, &id, who, &mut e.who, WHO_MAX, who_hint);
        }
        ui.columns(2, |cols| {
            field(&mut cols[0], theme, &id, "earnings.amount", &mut e.amount, SHORT_MAX, "earnings.amount_hint");
            field(&mut cols[1], theme, &id, "earnings.unit", &mut e.unit, 10, "earnings.unit_hint");
        });
        if e.of_coins() || (!e.in_money(MONEY) && !e.unit.is_empty()) {
            let wallet = if e.kind == Kind::Moved { "earnings.wallet_from" } else { "earnings.wallet" };
            if e.kind != Kind::Waiting {
                field(ui, theme, &id, wallet, &mut e.wallet, SHORT_MAX, "earnings.wallet_hint");
            }
            if e.kind == Kind::Moved {
                field(ui, theme, &id, "earnings.wallet_into", &mut e.into, SHORT_MAX, "earnings.wallet_hint");
            } else {
                field(ui, theme, &id, worth, &mut e.worth, SHORT_MAX, "earnings.worth_hint");
            }
            if !matches!(e.kind, Kind::Sold | Kind::Bought | Kind::Moved) {
                field(ui, theme, &id, "earnings.read_at", &mut e.read_at, WHO_MAX, "earnings.read_at_hint");
            }
        }
        if matches!(e.kind, Kind::In | Kind::Sold) {
            field(ui, theme, &id, "earnings.cut", &mut e.cut, SHORT_MAX, "earnings.cut_hint");
        }
        if e.kind == Kind::In {
            super::server_settings::books::kind_field(ui, theme, &mut e.what);
            widgets::with_hint(ui, "earnings.gift_hint", |ui| widgets::toggle(ui, theme, t("earnings.gift"), &mut e.gift));
            ui.add_space(theme.spacing_xs);
        }
        field(ui, theme, &id, "earnings.proof", &mut e.proof, WHO_MAX, "earnings.proof_hint");
        draw_files(ui, theme, e, proofs);
        ui.add(egui::Label::new(RichText::new(t_dyn(why)).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        let why_id = egui::Id::unique(("earnings_field", id, "why"));
        ui.add(egui::TextEdit::multiline(&mut e.why).id(why_id).desired_rows(2).desired_width(f32::INFINITY).char_limit(LONG_MAX))
            .called(t_dyn(why))
            .hint("earnings.why_hint");
        for (words, color) in told {
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(*color)).wrap());
        }
        ui.add_space(theme.spacing_sm);
        gone = draw_end(ui, theme, !e.files.is_empty());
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

/// The files kept with the entry: each with a copy to save and a way to delete it, asked about first, and one to add.
fn draw_files(ui: &mut egui::Ui, theme: &Theme, e: &mut Entry, proofs: &Proofs) {
    if !e.files.is_empty() {
        small(ui, theme, t("earnings.files"));
    }
    let asked = with_local(|l| l.remove.clone());
    let mut gone = None;
    for file in &e.files {
        if asked.as_ref() == Some(&file.id) {
            ui.add(egui::Label::new(RichText::new(tf("earnings.file_ask", &[("name", &file.name)])).color(theme.text_primary())).wrap());
            ui.horizontal_wrapped(|ui| {
                if Button::danger(t("earnings.delete_yes")).hint("earnings.file_remove_yes_hint").show(ui, theme) {
                    gone = Some(file.id.clone());
                }
                if Button::secondary(t("earnings.keep")).hint("earnings.file_keep_hint").show(ui, theme) {
                    with_local(|l| l.remove = None);
                }
            });
            continue;
        }
        ui.add(egui::Label::new(RichText::new(&file.name).color(theme.text_primary())).wrap());
        ui.horizontal_wrapped(|ui| {
            if Button::secondary(t("earnings.file_save")).hint("earnings.file_save_hint").show(ui, theme) {
                let told = match proofs.open(&file.id).map(|bytes| super::earnings_save::copy(&file.name, &bytes, &super::earnings_save::folder())) {
                    Some(Ok(path)) => (AlertKind::Info, tf("earnings.file_saved", &[("path", &path.display())])),
                    Some(Err(why)) => (AlertKind::Error, tf("earnings.save_failed", &[("why", &why)])),
                    None => (AlertKind::Error, tf("earnings.file_missing", &[("name", &file.name)])),
                };
                with_local(|l| l.told = Some(told));
            }
            if Button::secondary(t("earnings.file_remove")).hint("earnings.file_remove_hint").show(ui, theme) {
                with_local(|l| (l.remove, l.told) = (Some(file.id.clone()), None));
            }
        });
    }
    if let Some(id) = gone {
        e.files.retain(|f| f.id != id);
        with_local(|l| l.remove = None);
    }
    if let Some((kind, words)) = with_local(|l| l.told.clone()) {
        widgets::alert(ui, theme, kind, &words);
    }
    ui.add_space(theme.spacing_sm);
    if e.files.len() == FILES_MAX {
        small(ui, theme, &tf("earnings.files_full", &[("max", &FILES_MAX)]));
    } else if Button::secondary(t("earnings.file_add")).hint("earnings.file_add_hint").show(ui, theme) {
        with_local(|l| (l.picker, l.told) = (Some(FilePickerState::new(&[], FILE_BYTES_MAX).with_pick_verb(t("earnings.file_pick")).multiple()), None));
    }
    ui.add_space(theme.spacing_xs);
}

/// Done and Delete, or the question before a deletion. True when Delete it was pressed.
fn draw_end(ui: &mut egui::Ui, theme: &Theme, has_files: bool) -> bool {
    let mut gone = false;
    if with_local(|l| l.confirm) {
        ui.label(RichText::new(t("earnings.confirm_delete")).color(theme.text_primary()));
        if has_files {
            ui.label(RichText::new(t("earnings.files_go_too")).color(theme.text_primary()));
        }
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
    let shown: Vec<usize> = of_year(items, year).into_iter().filter(|&i| now_open != Some(items[i].id.as_str())).collect();
    let gone = origins(items, MONEY);
    if shown.is_empty() && now_open.is_none() {
        ui.label(RichText::new(t("earnings.empty")).color(theme.text_secondary()));
    }
    for i in shown {
        let (e, origin) = (&items[i], gone.get(&i));
        widgets::card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let (tag, color) = match e.kind {
                    Kind::In if e.gift => ("earnings.tag_gift", theme.success()),
                    Kind::In => ("earnings.tag_in", theme.success()),
                    Kind::Cost => ("earnings.tag_cost", theme.text_secondary()),
                    Kind::Bought => ("earnings.tag_bought", theme.text_secondary()),
                    Kind::Sold => ("earnings.tag_sold", theme.info()),
                    Kind::Moved => ("earnings.tag_moved", theme.text_secondary()),
                    Kind::Waiting => ("earnings.tag_waiting", theme.text_secondary()),
                };
                if Button::ghost(&name(e)).hint("earnings.open_hint").show(ui, theme) {
                    open(Some(e.id.clone()));
                }
                let amount = match e.cents(MONEY) {
                    Ok(c) if e.in_money(MONEY) => dollars(c),
                    Ok(0) => amount_words(&e.amount, &e.unit),
                    Ok(c) => format!("{} ({})", dollars(c), amount_words(&e.amount, &e.unit)),
                    Err(_) => String::new(),
                };
                // An empty label in a wrapping row sends what follows back to its start, over the name.
                if !amount.is_empty() {
                    ui.label(RichText::new(amount).color(theme.text_primary()));
                }
                // In one piece each: a day is not cut in two at the edge of a phone.
                let whole = |ui: &mut egui::Ui, words: &str, color: Color32| {
                    ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(color)).extend());
                };
                whole(ui, t_dyn(tag), color);
                if let Some(gain) = origin.and_then(|o| o.gain) {
                    whole(ui, &gain_words(gain), gain_color(theme, gain));
                }
                if e.kind == Kind::In && !e.what.is_empty() {
                    whole(ui, kind_words(&e.what).0, theme.text_muted());
                }
                if !e.year().is_empty() {
                    whole(ui, &day_words(&e.day), theme.text_muted());
                }
            });
            if let Some(words) = lacks(e) {
                ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.warning())).wrap());
            }
            if let Some((words, color)) = origin.and_then(|o| open_point(theme, e, o)) {
                ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(color)).wrap());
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
    with_local(|l| (l.year, l.saved) = (year.map(str::to_string), None));
}

#[cfg(test)]
#[path = "earnings_tests.rs"]
mod tests;
