//! Calendar (`GuiPage::Calendar`): a month of days, the picked day's events, and the form that adds
//! or changes one. Since 2026-12-10 (organisations rung 3a, docs/design/organisations.md section 8c)
//! the events are MY OWN EVENTS: one record (humanity_protocol::calendar, the one an organisation's
//! events will use too) kept encrypted per identity on this device (gui/calendar_mine.rs). An event
//! is all day (on a date, or several) or timed (a start and an end in this computer's own time),
//! repeats daily, weekly, monthly or yearly until a date or for good, and has a place, details, a
//! colour and a reminder choice (kept with it; reminders do not ring yet, rung 3f). Each event on
//! the day's list can be edited in the form or deleted (Delete, then Delete it or Keep it). Locked,
//! the month still shows and the page says my events open with the identity.
//!
//! The operator's rule behind it, 2026-12-10: "I want to avoid as many duplicate pages as
//! possible": an organisation's events come to this same page (rung 3d), not a page of their own.
//!
//! Wide, the month and the day's column sit side by side; narrower than both (a phone held
//! upright), they stack: the month first, then the day's events and the form, each the whole width,
//! with day cells a finger's height. Web mirror: web/pages/calendar.html + calendar-app.js.

use egui::{Color32, CornerRadius, Frame, RichText, ScrollArea, Stroke, Vec2};
use humanity_protocol::calendar::{self as rules, Event, Occurrence, Repeat, DAY_MS, DETAILS_MAX, PLACE_MAX, REMIND_MAX, TITLE_MAX};
use std::cell::RefCell;
use std::sync::OnceLock;

use crate::gui::calendar_mine;
use humanity_core::sealed_file::Problem;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, AlertKind, Button, Hint};
use crate::gui::GuiState;
use humanity_core::i18n::{t, t_dyn, tf, tn};

/// Narrower than this, the month and the day's column stack (the month's 7 cells and gaps, about
/// 320 points, beside a column of 280, with the space between).
const STACK_BELOW: f32 = 640.0;

/// The event form's choices, from `data/calendar/event_form.json` (editable in any text editor).
#[derive(serde::Deserialize, Default)]
struct FormFile {
    #[serde(default)]
    remind_minutes: Vec<u32>,
    #[serde(default)]
    remind_default: Option<u32>,
    #[serde(default)]
    default_color: Option<String>,
}

/// The form's choices, read once for the run: the data folder's file, else the copy built in.
fn form_file() -> &'static FormFile {
    static FILE: OnceLock<FormFile> = OnceLock::new();
    FILE.get_or_init(|| {
        let parse = |s: &str| serde_json::from_str::<FormFile>(s).map_err(|e| e.to_string());
        let mut f = humanity_core::embedded_data::load_text_or_embedded(&humanity_core::storage::data_dir(), "calendar/event_form.json", parse).unwrap_or_else(|e| {
            log::warn!("{e}: the Calendar's form offers no reminder choices this run");
            FormFile::default()
        });
        f.remind_minutes.retain(|m| *m <= REMIND_MAX);
        f.remind_default = f.remind_default.filter(|m| *m <= REMIND_MAX);
        f.default_color = f.default_color.filter(|c| rules::is_color(c));
        f
    })
}

/// The form: a new event's or a changed one's fields as typed, and what the page remembers between
/// frames (never saved).
#[derive(Default)]
struct Form {
    /// The event being changed; None for a new one.
    editing: Option<String>,
    /// The defaults (the reminder) are filled in: false for a fresh form.
    started: bool,
    title: String,
    /// `YYYY-MM-DD`; follows the picked day until typed into.
    date: String,
    date_typed: bool,
    /// `HH:MM`; an empty start makes it all day.
    start: String,
    end: String,
    place: String,
    repeat: Option<Repeat>,
    repeat_until: String,
    remind: Option<u32>,
    color: Option<[u8; 3]>,
    details: String,
    /// What the form could not keep, as a word key.
    error: Option<&'static str>,
    /// The event whose Delete was pressed, waiting for Delete it or Keep it.
    confirm_delete: Option<String>,
}

thread_local! {
    static LOCAL: RefCell<Form> = RefCell::new(Form::default());
}

fn with_local<R>(f: impl FnOnce(&mut Form) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

/// Whether the form holds words not yet kept (src/gui/drafts.rs, which keeps the phone's install by
/// itself from starting over it, 2026-11-28).
pub(crate) fn unsent_event() -> bool {
    with_local(|f| [&f.title, &f.place, &f.details].iter().any(|s| !s.trim().is_empty()))
}

/// The form emptied (the tests start from it).
#[cfg(test)]
pub(crate) fn reset_form_for_tests() {
    with_local(|f| *f = Form::default());
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// The zone times are shown in at Unix ms `ms`, in seconds east of UTC: this computer's own (its
/// daylight saving included), or UTC when Settings > Time zone says so (and in the lib tests).
fn zone_offset(ms: i64) -> i64 {
    use crate::gui::pages::chat::{local_offset_secs, timestamp_zone, TimestampZone};
    match timestamp_zone() {
        TimestampZone::Utc => 0,
        TimestampZone::Local => local_offset_secs(ms.div_euclid(1000)),
    }
}

/// `HH:MM` of a local time (ms since a local midnight, or any local ms).
fn hhmm(local_ms: i64) -> String {
    let mins = local_ms.rem_euclid(DAY_MS) / 60_000;
    format!("{:02}:{:02}", mins / 60, mins % 60)
}

/// Minutes after midnight of `HH:MM` (or `H:MM`); None when it is not a time.
fn parse_hhmm(s: &str) -> Option<i64> {
    let (h, m) = s.split_once(':')?;
    let num = |p: &str| (!p.is_empty() && p.len() <= 2 && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<i64>().ok()).flatten();
    let (h, m) = (num(h)?, num(m)?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

/// Words as kept: control characters out (line breaks and tabs kept when `lines`), trimmed.
fn clean(s: &str, lines: bool) -> String {
    s.chars().filter(|c| !c.is_control() || (lines && (*c == '\n' || *c == '\t'))).collect::<String>().trim().to_string()
}

fn color_of(hex: &str) -> Option<[u8; 3]> {
    if !rules::is_color(hex) {
        return None;
    }
    // text-cut-ok: is_color checked it is "#" and six ASCII hex digits
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(1)?, byte(3)?, byte(5)?])
}

fn hex_of(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// An event's colour on screen: its own, else the form file's, else the theme's accent.
fn event_color(theme: &Theme, e: &Event) -> Color32 {
    match e.color.as_deref().and_then(color_of).or_else(|| form_file().default_color.as_deref().and_then(color_of)) {
        Some([r, g, b]) => Color32::from_rgb(r, g, b), // theme-exempt: a colour the person chose for their own event
        None => theme.accent(),
    }
}

/// "June 21" for a day number.
fn date_short(day: i64) -> String {
    let (_, m, d) = rules::civil_from_days(day);
    tf("calendar.date_short", &[("month", &month_name(m)), ("day", &d)])
}

/// When an occurrence is, as its card says it.
fn when_line(o: &Occurrence) -> String {
    match (o.start, o.end) {
        (Some(s), Some(e)) => {
            let sl = s + zone_offset(s) * 1000;
            if e <= s {
                return hhmm(sl);
            }
            let el = e + zone_offset(e) * 1000;
            if el.div_euclid(DAY_MS) == sl.div_euclid(DAY_MS) {
                tf("calendar.when_times", &[("start", &hhmm(sl)), ("end", &hhmm(el))])
            } else {
                tf("calendar.when_times_days", &[("start", &hhmm(sl)), ("end", &hhmm(el)), ("end_day", &date_short(el.div_euclid(DAY_MS)))])
            }
        }
        _ if o.last_day > o.first_day => tf("calendar.when_days", &[("first", &date_short(o.first_day)), ("last", &date_short(o.last_day))]),
        _ => t("calendar.all_day").to_string(),
    }
}

/// How an event repeats, as its card says it; None for a one-off.
fn repeat_line(e: &Event) -> Option<String> {
    let every = match e.repeat? {
        Repeat::Daily => t("calendar.repeats_daily"),
        Repeat::Weekly => t("calendar.repeats_weekly"),
        Repeat::Monthly => t("calendar.repeats_monthly"),
        Repeat::Yearly => t("calendar.repeats_yearly"),
    };
    Some(match e.repeat_until.as_deref().and_then(rules::parse_date) {
        Some(until) => tf("calendar.repeats_until", &[("repeat", &every), ("day", &date_short(until))]),
        None => every.to_string(),
    })
}

/// A reminder choice's words: "When it starts", "10 minutes before", "1 day before".
fn remind_label(m: u32) -> String {
    let n = |d: u32| (m / d) as i64;
    match m {
        0 => t("calendar.remind_at_start").to_string(),
        _ if m % 10_080 == 0 => tn("calendar.remind_weeks", n(10_080), &[]),
        _ if m % 1_440 == 0 => tn("calendar.remind_days", n(1_440), &[]),
        _ if m % 60 == 0 => tn("calendar.remind_hours", n(60), &[]),
        _ => tn("calendar.remind_minutes", m as i64, &[]),
    }
}

/// The form filled from an event, to change it.
fn form_from(e: &Event) -> Form {
    let mut f = Form {
        editing: Some(e.id.clone()),
        started: true,
        title: e.title.clone(),
        date_typed: true,
        place: e.place.clone(),
        repeat: e.repeat,
        repeat_until: e.repeat_until.clone().unwrap_or_default(),
        remind: e.remind,
        color: e.color.as_deref().and_then(color_of),
        details: e.details.clone(),
        ..Form::default()
    };
    match (&e.day, e.at) {
        (Some(day), _) => f.date = day.clone(),
        (None, Some(at)) => {
            let at = at as i64;
            let local = at + zone_offset(at) * 1000;
            f.date = rules::date_string(local.div_euclid(DAY_MS));
            f.start = hhmm(local);
            if let Some(u) = e.until {
                let u = u as i64;
                f.end = hhmm(u + zone_offset(u) * 1000);
            }
        }
        _ => {}
    }
    f
}

/// The event the form makes, from the version it changes (`kept`, None for a new one), or the key
/// of the words saying what to fix.
fn form_event(f: &Form, kept: Option<&Event>) -> Result<Event, &'static str> {
    let title = clean(&f.title, false);
    if title.is_empty() {
        return Err("calendar.bad_title");
    }
    let first = rules::parse_date(f.date.trim()).ok_or("calendar.bad_date")?;
    let start = match f.start.trim() {
        "" => None,
        s => Some(parse_hhmm(s).ok_or("calendar.bad_time")?),
    };
    let end = match f.end.trim() {
        "" => None,
        s => Some(parse_hhmm(s).ok_or("calendar.bad_time")?),
    };
    if start.is_none() && end.is_some() {
        return Err("calendar.bad_end");
    }
    let repeat_until = match (f.repeat, f.repeat_until.trim()) {
        (Some(_), s) if !s.is_empty() => Some(rules::date_string(rules::parse_date(s).ok_or("calendar.bad_repeat_until")?)),
        _ => None,
    };
    let mut e = kept.cloned().unwrap_or_else(|| Event::gone(&crate::gui::mine_tasks::new_id(), 0));
    e.deleted = false;
    e.title = title.chars().take(TITLE_MAX).collect();
    e.place = clean(&f.place, false).chars().take(PLACE_MAX).collect();
    e.details = clean(&f.details, true).chars().take(DETAILS_MAX).collect();
    e.repeat = f.repeat;
    e.repeat_until = repeat_until;
    e.remind = f.remind;
    e.color = Some(match f.color {
        Some(c) => hex_of(c),
        None => form_file().default_color.clone().unwrap_or_else(|| "#3498db".into()),
    });
    match start {
        None => {
            // A kept event's several days stay when its first day still comes first.
            let last = e.last_day.as_deref().and_then(rules::parse_date).filter(|l| *l > first);
            e.day = Some(rules::date_string(first));
            e.last_day = last.map(rules::date_string);
            e.at = None;
            e.until = None;
        }
        Some(mins) => {
            let at = rules::utc_of_local(first * DAY_MS + mins * 60_000, &zone_offset);
            let until = end.map(|em| rules::utc_of_local(first * DAY_MS + em * 60_000 + if em <= mins { DAY_MS } else { 0 }, &zone_offset));
            if at < 0 {
                return Err("calendar.bad_date");
            }
            e.day = None;
            e.last_day = None;
            e.at = Some(at as u64);
            e.until = until.map(|u| u as u64);
        }
    }
    Ok(e)
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    calendar_mine::sync(state);
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
            // A finger's flick keeps the page scrolling on a phone (widgets/fling.rs).
            let reduce_motion = state.settings.reduce_motion;
            widgets::fling::vertical(ui, "calendar_page", reduce_motion, ScrollArea::vertical().id_salt("calendar_page"), |ui| {
                draw_body(ui, theme, state);
            });
        })
    });
    calendar_mine::save_if_changed(state);
}

fn draw_body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    draw_header(ui, theme, state);
    ui.add_space(theme.spacing_sm);

    let ready = calendar_mine::ready(state);
    if !ready {
        widgets::alert(ui, theme, AlertKind::Info, t("calendar.locked"));
    }
    match &state.calendar.problem {
        Some(Problem::KeptAside(path)) => widgets::alert(ui, theme, AlertKind::Warning, &tf("calendar.kept_aside", &[("path", &path.display())])),
        Some(Problem::Unreadable(why)) => widgets::alert(ui, theme, AlertKind::Error, &tf("calendar.unreadable", &[("why", why)])),
        None => {}
    }
    if let Some((_, why)) = &state.calendar.failed {
        widgets::alert(ui, theme, AlertKind::Error, &tf("calendar.not_saved", &[("why", why)]));
    }

    // The month's occurrences, once a frame: what each day's dots and the picked day's list show.
    let month_first = rules::days_from_civil(state.cal_year as i64, state.cal_month, 1);
    let month_last = month_first + days_in_month(state.cal_year, state.cal_month) as i64 - 1;
    let shown: Vec<(Occurrence, Event)> = if ready {
        state
            .calendar
            .events()
            .flat_map(|e| rules::occurrences(e, month_first, month_last, &zone_offset).into_iter().map(move |o| (o, e.clone())))
            .collect()
    } else {
        Vec::new()
    };

    if ui.available_width() < STACK_BELOW {
        draw_month(ui, theme, state, &shown, true);
        ui.add_space(theme.spacing_md);
        draw_day(ui, theme, state, &shown, ready);
    } else {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(330.0);
                draw_month(ui, theme, state, &shown, false);
            });
            ui.add_space(theme.spacing_md);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().clamp(280.0, 460.0));
                draw_day(ui, theme, state, &shown, ready);
            });
        });
    }
}

/// Back a month, the month's name, forward a month, Today.
fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.horizontal_wrapped(|ui| {
        if with_hint(ui, "calendar.prev_month_hint", |ui| widgets::secondary_button(ui, theme, "<")) {
            if state.cal_month == 1 {
                state.cal_month = 12;
                state.cal_year -= 1;
            } else {
                state.cal_month -= 1;
            }
            state.cal_selected_day = 1;
        }
        ui.label(
            RichText::new(tf("calendar.month_year", &[("month", &month_name(state.cal_month)), ("year", &state.cal_year)]))
                .size(theme.font_size_title)
                .color(theme.text_primary()),
        );
        if with_hint(ui, "calendar.next_month_hint", |ui| widgets::secondary_button(ui, theme, ">")) {
            if state.cal_month == 12 {
                state.cal_month = 1;
                state.cal_year += 1;
            } else {
                state.cal_month += 1;
            }
            state.cal_selected_day = 1;
        }
        ui.add_space(theme.spacing_sm);
        if widgets::Button::primary(t("calendar.today")).hint("calendar.today_hint").show(ui, theme) {
            let now = today();
            state.cal_year = now.0;
            state.cal_month = now.1;
            state.cal_selected_day = now.2;
        }
    });
}

/// The month's grid: weekday names, then a cell per day with its dots, today ringed and the picked
/// day filled. `wide` cells share the whole width (the stacked layout).
fn draw_month(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, shown: &[(Occurrence, Event)], wide: bool) {
    let gap = 2.0;
    let cell_w = if wide { ((ui.available_width() - 6.0 * gap) / 7.0).clamp(44.0, 64.0) } else { 44.0 };
    // A finger's height on a phone (the theme's touch size), 40 points with a mouse.
    let cell_h = ui.spacing().interact_size.y.max(40.0);
    let month_first = rules::days_from_civil(state.cal_year as i64, state.cal_month, 1);

    egui::Grid::new("cal_header").spacing(Vec2::splat(gap)).show(ui, |ui| {
        // Sunday first: calendar.weekday_short_0 .. _6.
        for d in 0..7 {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell_w, 22.0), egui::Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                t_dyn(&format!("calendar.weekday_short_{d}")),
                egui::FontId::proportional(theme.font_size_small),
                theme.text_muted(),
            );
        }
        ui.end_row();
    });

    let first_weekday = day_of_week(state.cal_year, state.cal_month, 1);
    let days_in = days_in_month(state.cal_year, state.cal_month);
    let today = self::today();
    egui::Grid::new("cal_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for _ in 0..first_weekday {
            ui.allocate_exact_size(Vec2::new(cell_w, cell_h), egui::Sense::hover());
        }
        let mut col = first_weekday;
        for day in 1..=days_in {
            let is_today = (state.cal_year, state.cal_month, day) == today;
            let is_selected = day == state.cal_selected_day;
            let n = month_first + day as i64 - 1;
            let event_count = shown.iter().filter(|(o, _)| o.first_day <= n && n <= o.last_day).count();

            // allocate_exact_size's own first step, so the hint can sit on the cell's statement; a
            // grid cell is never stretched, so its rect is exactly the size asked for.
            let response = ui.allocate_response(Vec2::new(cell_w, cell_h), egui::Sense::click()).hint("calendar.day_hint");
            // Named for assistive technology, the day it is (2026-11-28: each cell was a Tab stop
            // with no name, one per day of the month).
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, tf("calendar.day_name", &[("month", &month_name(state.cal_month)), ("day", &day), ("year", &state.cal_year)]))
            });
            let rect = response.rect;
            if response.clicked() {
                state.cal_selected_day = day;
                with_local(|f| f.confirm_delete = None);
            }

            let fill = if is_selected {
                theme.accent()
            } else if is_today {
                theme.bg_card()
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, CornerRadius::same(4), fill);
            if is_today && !is_selected {
                ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.5_f32, theme.accent()), egui::StrokeKind::Outside);
            }
            let text_color = if is_selected { theme.text_on_accent() } else { theme.text_primary() };
            ui.painter().text(rect.center() - egui::vec2(0.0, 4.0), egui::Align2::CENTER_CENTER, day.to_string(), egui::FontId::proportional(theme.font_size_body), text_color);

            // Up to three dots, one per event that day.
            if event_count > 0 {
                let dot_y = rect.center_bottom().y - 6.0;
                let dots = event_count.min(3);
                let start_x = rect.center().x - ((dots as f32 - 1.0) * 5.0) / 2.0;
                let dot_color = if is_selected { theme.text_on_accent() } else { theme.accent() };
                for d in 0..dots {
                    ui.painter().circle_filled(egui::pos2(start_x + d as f32 * 5.0, dot_y), 2.0, dot_color);
                }
            }

            col += 1;
            if col % 7 == 0 {
                ui.end_row();
            }
        }
    });
}

/// The picked day: its events, each with Edit and Delete, then the form.
fn draw_day(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, shown: &[(Occurrence, Event)], ready: bool) {
    ui.label(
        RichText::new(tf("calendar.events_for", &[("month", &month_name(state.cal_month)), ("day", &state.cal_selected_day), ("year", &state.cal_year)]))
            .size(theme.font_size_heading)
            .color(theme.text_primary()),
    );
    if !ready {
        return;
    }
    ui.label(RichText::new(t("calendar.private_note")).size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_sm);

    let picked = rules::days_from_civil(state.cal_year as i64, state.cal_month, state.cal_selected_day);
    let mut today_list: Vec<&(Occurrence, Event)> = shown.iter().filter(|(o, _)| o.first_day <= picked && picked <= o.last_day).collect();
    // All-day events first, then by start.
    today_list.sort_by_key(|(o, _)| (o.start.is_some(), o.start.unwrap_or(0)));

    let mut edit: Option<Event> = None;
    let mut delete: Option<String> = None;
    if today_list.is_empty() {
        ui.label(RichText::new(t("calendar.no_events_day")).color(theme.text_muted()));
    }
    for (o, e) in today_list {
        widgets::card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 5.0, event_color(theme, e));
                ui.vertical(|ui| {
                    let mut title = RichText::new(&e.title).size(theme.font_size_body).color(theme.text_primary());
                    if e.cancelled {
                        title = title.strikethrough();
                    }
                    ui.label(title);
                    if e.cancelled {
                        ui.label(RichText::new(t("calendar.cancelled")).size(theme.font_size_small).color(theme.warning()));
                    }
                    ui.label(RichText::new(when_line(o)).size(theme.font_size_small).color(theme.text_muted()));
                    if let Some(r) = repeat_line(e) {
                        ui.label(RichText::new(r).size(theme.font_size_small).color(theme.text_muted()));
                    }
                    for words in [&e.place, &e.details] {
                        if !words.is_empty() {
                            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
                        }
                    }
                    let confirming = with_local(|f| f.confirm_delete.as_deref() == Some(e.id.as_str()));
                    ui.horizontal_wrapped(|ui| {
                        if confirming {
                            ui.label(RichText::new(t("calendar.delete_confirm")).color(theme.text_primary()));
                            if Button::danger(t("calendar.delete_yes")).hint("calendar.delete_yes_hint").show(ui, theme) {
                                delete = Some(e.id.clone());
                            }
                            if Button::secondary(t("calendar.keep")).hint("calendar.keep_hint").show(ui, theme) {
                                with_local(|f| f.confirm_delete = None);
                            }
                        } else {
                            if Button::secondary(t("calendar.edit")).hint("calendar.edit_hint").show(ui, theme) {
                                edit = Some(e.clone());
                            }
                            if Button::danger(t("calendar.delete")).hint("calendar.delete_hint").show(ui, theme) {
                                with_local(|f| f.confirm_delete = Some(e.id.clone()));
                            }
                        }
                    });
                });
            });
        });
        ui.add_space(2.0);
    }
    if let Some(e) = edit {
        with_local(|f| *f = form_from(&e));
    }
    if let Some(id) = delete {
        state.calendar.delete(&id, now_ms());
        with_local(|f| {
            f.confirm_delete = None;
            if f.editing.as_deref() == Some(id.as_str()) {
                *f = Form::default();
            }
        });
    }

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);
    draw_form(ui, theme, state);
}

/// The form that adds an event to the picked day, or changes the one being edited.
fn draw_form(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let picked = rules::date_string(rules::days_from_civil(state.cal_year as i64, state.cal_month, state.cal_selected_day));
    let editing = with_local(|f| {
        if !f.started {
            f.started = true;
            f.remind = form_file().remind_default;
        }
        // A new event's date follows the picked day until it is typed into.
        if f.editing.is_none() && !f.date_typed {
            f.date = picked.clone();
        }
        f.editing.is_some()
    });
    ui.label(RichText::new(t(if editing { "calendar.edit_event" } else { "calendar.add_event" })).size(theme.font_size_heading).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    let wide = ui.available_width().min(320.0);

    with_local(|f| {
        widgets::form_row(ui, theme, t("calendar.field_title"), |ui| {
            widgets::emoji::text_box::show(
                egui::TextEdit::singleline(&mut f.title)
                    .desired_width(wide)
                    .char_limit(TITLE_MAX)
                    .hint_text(t("calendar.title_placeholder"))
                    .layouter(&mut widgets::emoji::text_box::one_line),
                ui,
            )
            .response
            .response
            .hint("calendar.title_hint");
        });
        widgets::form_row(ui, theme, t("calendar.field_date"), |ui| {
            if ui.add(egui::TextEdit::singleline(&mut f.date).desired_width(110.0).char_limit(10).hint_text(t("calendar.date_example"))).hint("calendar.date_hint").changed() {
                f.date_typed = true;
            }
        });
        widgets::form_row(ui, theme, t("calendar.start_time"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut f.start).desired_width(80.0).char_limit(5).hint_text(t("calendar.start_time_example"))).hint("calendar.start_time_hint");
        });
        widgets::form_row(ui, theme, t("calendar.end_time"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut f.end).desired_width(80.0).char_limit(5).hint_text(t("calendar.end_time_example"))).hint("calendar.end_time_hint");
        });
        widgets::form_row(ui, theme, t("calendar.place"), |ui| {
            ui.add(egui::TextEdit::singleline(&mut f.place).desired_width(wide).char_limit(PLACE_MAX).hint_text(t("calendar.place_placeholder"))).hint("calendar.place_hint");
        });
        widgets::form_row(ui, theme, t("calendar.repeat"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if Button::secondary(t("calendar.repeat_none")).active(f.repeat.is_none()).hint("calendar.repeat_none_hint").show(ui, theme) {
                    f.repeat = None;
                }
                for r in Repeat::ALL {
                    let (word, hint) = match r {
                        Repeat::Daily => ("calendar.repeat_daily", "calendar.repeat_daily_hint"),
                        Repeat::Weekly => ("calendar.repeat_weekly", "calendar.repeat_weekly_hint"),
                        Repeat::Monthly => ("calendar.repeat_monthly", "calendar.repeat_monthly_hint"),
                        Repeat::Yearly => ("calendar.repeat_yearly", "calendar.repeat_yearly_hint"),
                    };
                    if Button::secondary(t(word)).active(f.repeat == Some(r)).hint(hint).show(ui, theme) {
                        f.repeat = Some(r);
                    }
                }
            });
        });
        if f.repeat.is_some() {
            widgets::form_row(ui, theme, t("calendar.repeat_until"), |ui| {
                ui.add(egui::TextEdit::singleline(&mut f.repeat_until).desired_width(110.0).char_limit(10).hint_text(t("calendar.date_example"))).hint("calendar.repeat_until_hint");
            });
        }
        widgets::form_row(ui, theme, t("calendar.remind"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if Button::secondary(t("calendar.remind_none")).active(f.remind.is_none()).hint("calendar.remind_hint").show(ui, theme) {
                    f.remind = None;
                }
                for m in &form_file().remind_minutes {
                    if Button::secondary(&remind_label(*m)).active(f.remind == Some(*m)).hint("calendar.remind_hint").show(ui, theme) {
                        f.remind = Some(*m);
                    }
                }
            });
        });
        widgets::form_row(ui, theme, t("calendar.color"), |ui| {
            let mut c = f.color.or_else(|| form_file().default_color.as_deref().and_then(color_of)).unwrap_or([52, 152, 219]);
            if ui.color_edit_button_srgb(&mut c).hint("calendar.color_hint").changed() {
                f.color = Some(c);
            }
        });
        widgets::form_row(ui, theme, t("calendar.description"), |ui| {
            widgets::emoji::text_box::show(
                egui::TextEdit::multiline(&mut f.details)
                    .desired_width(wide)
                    .desired_rows(2)
                    .char_limit(DETAILS_MAX)
                    .hint_text(t("calendar.description_placeholder"))
                    .layouter(&mut widgets::emoji::text_box::lines),
                ui,
            )
            .response
            .response
            .hint("calendar.details_hint");
        });
        if let Some(key) = f.error {
            ui.label(RichText::new(t(key)).color(theme.danger()));
        }
    });

    ui.add_space(theme.spacing_sm);
    let mut keep = false;
    ui.horizontal_wrapped(|ui| {
        let (word, hint) = if editing { ("calendar.save_changes", "calendar.save_changes_hint") } else { ("calendar.add_event", "calendar.add_event_hint") };
        keep = Button::primary(t(word)).hint(hint).show(ui, theme);
        if editing && Button::secondary(t("calendar.stop_editing")).hint("calendar.stop_editing_hint").show(ui, theme) {
            with_local(|f| *f = Form::default());
        }
    });
    if keep {
        keep_form(state);
    }
}

/// Keep what the form says: a new event, or the new version of the one being edited. On success
/// the form empties and the calendar goes to the event's day; otherwise the form says what to fix.
fn keep_form(state: &mut GuiState) {
    let made = with_local(|f| {
        let kept = f.editing.as_deref().and_then(|id| state.calendar.get(id)).cloned();
        if f.editing.is_some() && kept.is_none() {
            // Deleted meanwhile: nothing to change.
            *f = Form::default();
            return None;
        }
        match form_event(f, kept.as_ref()) {
            Ok(e) => Some(e),
            Err(key) => {
                f.error = Some(key);
                None
            }
        }
    });
    let Some(event) = made else { return };
    let first = event.day.as_deref().and_then(rules::parse_date).or_else(|| event.at.map(|at| {
        let at = at as i64;
        (at + zone_offset(at) * 1000).div_euclid(DAY_MS)
    }));
    match state.calendar.save_event(event, now_ms()) {
        Ok(()) => {
            with_local(|f| *f = Form::default());
            if let Some(day) = first {
                let (y, m, d) = rules::civil_from_days(day);
                state.cal_year = y as i32;
                state.cal_month = m;
                state.cal_selected_day = d;
            }
        }
        Err(_) => with_local(|f| f.error = Some("calendar.bad_event")),
    }
}

// Date helpers

#[cfg(test)]
thread_local! {
    /// Today's date as a test pins it on this thread (`set_today_for_tests`), else the clock's.
    static TEST_TODAY: std::cell::Cell<Option<(i32, u32, u32)>> = const { std::cell::Cell::new(None) };
}

/// Pin today's date for this thread's draws (`None` gives back the clock): the phone sweep
/// (gui/phone_path_tests.rs) draws the page on a fixed day, since the month the page opens on is
/// today's and a month's day count is its count of day cells (each one a control the sweep
/// measures), so on the clock its count changed with the month.
#[cfg(test)]
pub(crate) fn set_today_for_tests(date: Option<(i32, u32, u32)>) {
    TEST_TODAY.with(|c| c.set(date));
}

/// Today's date as (year, month 1 to 12, day 1 to 31): the page opens on it (`GuiState::default`;
/// until 2026-11-28 it opened on 1 March 2026 whatever the date, BUG-429), Today goes to it, and
/// its cell is ringed.
pub(crate) fn today() -> (i32, u32, u32) {
    #[cfg(test)]
    if let Some(d) = TEST_TODAY.with(|c| c.get()) {
        return d;
    }
    current_date()
}

/// Today on this computer's clock and in its time zone (`chat::local_offset_secs`, daylight saving
/// included): the date a person reads off their own clock. Until 2026-11-28 this was the UTC date,
/// so in California the page opened on tomorrow from 4 pm (5 pm in summer).
fn current_date() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    local_date(secs, crate::gui::pages::chat::local_offset_secs(secs))
}

/// The date at Unix time `unix_secs` in a zone `offset_secs` east of UTC.
fn local_date(unix_secs: i64, offset_secs: i64) -> (i32, u32, u32) {
    let (y, m, d) = rules::civil_from_days((unix_secs + offset_secs).div_euclid(86_400));
    (y as i32, m, d)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    rules::days_in_month(y as i64, m)
}

/// The weekday of a date, Sunday 0 (1970-01-01 was a Thursday).
fn day_of_week(y: i32, m: u32, d: u32) -> u32 {
    (rules::days_from_civil(y as i64, m, d) + 4).rem_euclid(7) as u32
}

/// A month's name in the person's language: calendar.month_1 .. calendar.month_12.
fn month_name(m: u32) -> &'static str {
    match m {
        1..=12 => t_dyn(&format!("calendar.month_{m}")),
        _ => t("calendar.month_unknown"),
    }
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
