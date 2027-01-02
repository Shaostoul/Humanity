//! Calendar (`GuiPage::Calendar`): a month of days, the picked day's events, and the form that adds
//! or changes one. Since 2026-12-10 (organisations rung 3a, docs/design/organisations.md section 8c)
//! the events are MY OWN EVENTS: one record (humanity_protocol::calendar, the one an organisation's
//! events will use too) kept encrypted per identity on this device (gui/calendar_mine.rs). An event
//! is all day (on a date, or several) or timed (a start and an end in this computer's own time),
//! repeats daily, weekly, monthly or yearly until a date or for good, and has a place, details, a
//! colour and a reminder choice (kept with it; it rings on this device, engine/reminders.rs). Each
//! event on the day's list can be edited in the form or deleted (Delete, then Delete it or Keep it).
//! Locked, the month still shows and the page says my events open with the identity.
//!
//! The operator's rule behind it, 2026-12-10: "I want to avoid as many duplicate pages as
//! possible": an organisation's events come to this same page (rung 3d), not a page of their own.
//!
//! ORGANISATIONS' EVENTS (rung 3d, 2026-12-10). A row of ticks above the month, Mine and then each
//! organisation I belong to, shows or hides each calendar (kept, sealed, on this device). Each
//! card names its calendar. On an organisation's event, a member whose role holds `calendar.edit`
//! has Edit and Cancel event (each signs an `event` entry, sent to every member); everyone else
//! reads that only the organisation's organisers change it. The form's Calendar choice puts a new
//! event in my own calendar or in an organisation's where I hold `calendar.edit`. The month is
//! worked out once a frame by gui/calendar_month.rs, the calendars by gui/calendar_orgs.rs.
//!
//! REMINDERS (rung 3f, 2026-12-14, docs/design/organisations.md section 8c.4). My own event's
//! reminder is picked in the form and kept with it. An organisation's event's card has a Remind me
//! row (No reminder and each choice of `data/calendar/event_form.json`), kept on this device only
//! (gui/calendar_mine.rs); until one is picked, the file's `org_remind_default` applies, and it
//! rings only for an occurrence I answered Going or Maybe to. The ringing is engine/reminders.rs.
//!
//! BETWEEN MY OWN DEVICES (rung 3b, 2026-12-14, docs/design/organisations.md section 8c.6). Each
//! change to my own events (save, delete) waits in the sealed file and goes to my other devices as
//! a note to myself (engine/calendar_notes.rs); theirs arrive the same way. The page says so in one
//! line under the alerts (`calendar.travel`), with what a device away longer than its server keeps
//! mail misses. The ticks, the organisations' reminder choices and what rang stay on this device.
//!
//! Wide, the month and the day's column sit side by side; narrower than both (a phone held
//! upright), they stack: the month first, then the day's events and the form, each the whole width,
//! with day cells a finger's height. Web mirror: web/pages/calendar.html + calendar-app.js.

use egui::{Color32, CornerRadius, Frame, RichText, ScrollArea, Stroke, Vec2};
use humanity_protocol::calendar::{self as rules, Event, Occurrence, Repeat, DAY_MS, DETAILS_MAX, PLACE_MAX, REMIND_MAX, TITLE_MAX};
use std::cell::RefCell;
use std::sync::OnceLock;

use crate::gui::calendar_mine::{self, MINE};
use crate::gui::calendar_month::{self, DayItem, FrameZone, Month};
use crate::gui::calendar_orgs::{self, Cal};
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
    /// An organisation's event's reminder until one is picked on its card (rung 3f), read strictly
    /// by `calendar_remind::read_default`, as the website reads it.
    #[serde(default)]
    org_remind_default: Option<serde_json::Value>,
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

/// An organisation's event's reminder, in minutes before it starts, until one is picked on its card
/// (`data/calendar/event_form.json`'s `org_remind_default`); None: no reminder until one is picked.
pub(crate) fn org_remind_default() -> Option<u32> {
    humanity_protocol::calendar_remind::read_default(form_file().org_remind_default.as_ref())
}

/// The form: a new event's or a changed one's fields as typed, and what the page remembers between
/// frames (never saved).
#[derive(Default)]
struct Form {
    /// The event being changed; None for a new one.
    editing: Option<String>,
    /// The calendar it goes in: None for mine, else the organisation's id (rung 3d).
    cal: Option<String>,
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
    /// What the form could not keep, in words.
    error: Option<String>,
    /// The event whose Delete was pressed, waiting for Delete it or Keep it.
    confirm_delete: Option<String>,
    /// The organisation's event whose Cancel event was pressed, waiting for Call it off or Keep it.
    confirm_cancel: Option<String>,
    /// The organisation's event and occurrence whose Who answered list is unfolded (rung 3e).
    answers_open: Option<(String, u64)>,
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
/// daylight saving included), or UTC when Settings > Time zone says so (and in the lib tests). Each
/// call can be a call to the operating system: a frame reads it through a [`FrameZone`].
pub(crate) fn zone_offset(ms: i64) -> i64 {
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
pub(crate) fn date_short(day: i64) -> String {
    let (_, m, d) = rules::civil_from_days(day);
    tf("calendar.date_short", &[("month", &month_name(m)), ("day", &d)])
}

/// When an occurrence is, as its card says it.
pub(crate) fn when_line(o: &Occurrence) -> String {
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
/// of the words saying what to fix. An organisation's event is made the same way and signed as one
/// (`keep_form`).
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
            let reduce_motion = state.prefs.settings.reduce_motion;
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
    match &state.tools.calendar.problem {
        Some(Problem::KeptAside(path)) => widgets::alert(ui, theme, AlertKind::Warning, &tf("calendar.kept_aside", &[("path", &path.display())])),
        Some(Problem::Unreadable(why)) => widgets::alert(ui, theme, AlertKind::Error, &tf("calendar.unreadable", &[("why", why)])),
        None => {}
    }
    if let Some((_, why)) = &state.tools.calendar.failed {
        widgets::alert(ui, theme, AlertKind::Error, &tf("calendar.not_saved", &[("why", why)]));
    }
    if ready {
        // My own events go to my other devices as sealed notes to myself (rung 3b,
        // engine/calendar_notes.rs), and a mailbox keeps them only for its server's time: said
        // plainly, as 8c.6 asks.
        ui.label(RichText::new(t("calendar.travel")).color(theme.text_secondary()));
    }

    // The calendars (mine, then each organisation I belong to) and their ticks, then the month
    // worked out once a frame: what each day's dots and the picked day's cards show.
    let cals = if ready { calendar_orgs::calendars(state) } else { Vec::new() };
    if cals.len() > 1 || cals.iter().any(|c| !c.shown) {
        draw_ticks(ui, theme, state, &cals);
    }
    let month_first = rules::days_from_civil(state.tools.cal_year as i64, state.tools.cal_month, 1);
    let picked = month_first + state.tools.cal_selected_day as i64 - 1;
    let zone = FrameZone::new(&zone_offset);
    let month = calendar_month::build(calendar_orgs::sources(state, &cals), calendar_month::grid_first(month_first), picked, &|ms| zone.offset(ms));

    // The width the person can see, never more: something too wide stretches the page's scroll area
    // sideways, and the next frame would take the stretched width for a wide screen.
    if ui.available_width().min(ui.clip_rect().width()) < STACK_BELOW {
        draw_month(ui, theme, state, &month, true);
        ui.add_space(theme.spacing_md);
        draw_day(ui, theme, state, &month, &cals, ready);
    } else {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(330.0);
                draw_month(ui, theme, state, &month, false);
            });
            ui.add_space(theme.spacing_md);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width().clamp(280.0, 460.0));
                draw_day(ui, theme, state, &month, &cals, ready);
            });
        });
    }
}

/// The ticks above the month: a row per calendar, each showing or hiding its events (kept, sealed,
/// on this device). A long name wraps inside the page: in one wrapped line of ticks an
/// organisation's long name ran past a phone's edge, and the page grew sideways out of the stacked
/// layout (the phone path sweep's page_calendar_org_events, 2026-12-11).
fn draw_ticks(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, cals: &[Cal]) {
    ui.label(RichText::new(t("calendar.calendars")).color(theme.text_secondary()));
    for c in cals {
        let mut on = c.shown;
        ui.horizontal(|ui| {
            let changed = widgets::hint::with_name(ui, &c.name, |ui| with_hint(ui, "calendar.show_calendar_hint", |ui| widgets::custom_checkbox(ui, theme, &mut on)));
            ui.add(widgets::emoji::Label::new(RichText::new(&c.name).color(theme.text_primary())).wrap());
            if changed {
                state.tools.calendar.set_shown(&c.id, on);
            }
        });
    }
    ui.add_space(theme.spacing_sm);
}

/// Back a month, the month's name, forward a month, Today.
fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // The row is as tall as the month's name from the start (a row starts one control tall, and the
    // buttons in it keep a control's height): "<" came before the tall name and stood higher than
    // ">" (BUG-760).
    let name_h = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_title)));
    ui.scope(|ui| {
        let control_h = ui.spacing().interact_size.y;
        ui.spacing_mut().interact_size.y = control_h.max(name_h);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = control_h;
            if widgets::Button::secondary("<").called(t("calendar.prev_month")).hint("calendar.prev_month_hint").show(ui, theme) {
                if state.tools.cal_month == 1 {
                    state.tools.cal_month = 12;
                    state.tools.cal_year -= 1;
                } else {
                    state.tools.cal_month -= 1;
                }
                state.tools.cal_selected_day = 1;
            }
            ui.label(
                RichText::new(tf("calendar.month_year", &[("month", &month_name(state.tools.cal_month)), ("year", &state.tools.cal_year)]))
                    .size(theme.font_size_title)
                    .color(theme.text_primary()),
            );
            if widgets::Button::secondary(">").called(t("calendar.next_month")).hint("calendar.next_month_hint").show(ui, theme) {
                if state.tools.cal_month == 12 {
                    state.tools.cal_month = 1;
                    state.tools.cal_year += 1;
                } else {
                    state.tools.cal_month += 1;
                }
                state.tools.cal_selected_day = 1;
            }
            ui.add_space(theme.spacing_sm);
            if widgets::Button::primary(t("calendar.today")).hint("calendar.today_hint").show(ui, theme) {
                show_today(state);
            }
        });
    });
}

/// The month's grid: weekday names, then a cell per day with its dots, today ringed and the picked
/// day filled. `wide` cells share the whole width (the stacked layout).
fn draw_month(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, month: &Month, wide: bool) {
    let gap = 2.0;
    let cell_w = if wide { ((ui.available_width() - 6.0 * gap) / 7.0).clamp(44.0, 64.0) } else { 44.0 };
    // A finger's height on a phone (the theme's touch size), 40 points with a mouse.
    let cell_h = ui.spacing().interact_size.y.max(40.0);
    let month_first = rules::days_from_civil(state.tools.cal_year as i64, state.tools.cal_month, 1);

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

    let first_weekday = day_of_week(state.tools.cal_year, state.tools.cal_month, 1);
    let days_in = days_in_month(state.tools.cal_year, state.tools.cal_month);
    let today = self::today();
    egui::Grid::new("cal_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for _ in 0..first_weekday {
            ui.allocate_exact_size(Vec2::new(cell_w, cell_h), egui::Sense::hover());
        }
        let mut col = first_weekday;
        for day in 1..=days_in {
            let is_today = (state.tools.cal_year, state.tools.cal_month, day) == today;
            let is_selected = day == state.tools.cal_selected_day;
            let n = month_first + day as i64 - 1;
            let event_count = month.count(n) as usize;

            // allocate_exact_size's own first step, so the hint can sit on the cell's statement; a
            // grid cell is never stretched, so its rect is exactly the size asked for.
            let response = ui.allocate_response(Vec2::new(cell_w, cell_h), egui::Sense::click()).hint("calendar.day_hint");
            // Named for assistive technology, the day it is (2026-11-28: each cell was a Tab stop
            // with no name, one per day of the month).
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, tf("calendar.day_name", &[("month", &month_name(state.tools.cal_month)), ("day", &day), ("year", &state.tools.cal_year)]))
            });
            let rect = response.rect;
            if response.clicked() {
                state.tools.cal_selected_day = day;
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

/// What a card's buttons asked for, done once the cards are drawn.
enum CardAct {
    Edit(Event, Option<String>),
    Delete(String),
    Cancel(String, String, bool),
    /// Answer occurrence n of an organisation's event (organisation, event, n, the answer).
    Answer(String, String, u64, humanity_protocol::org_answers::Say),
    /// Keep this device's reminder for an organisation's event (organisation, event, minutes or
    /// none; rung 3f).
    Remind(String, String, Option<u32>),
}

/// The picked day: its events, each naming its calendar and with what I may do to it, then the form.
fn draw_day(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, month: &Month, cals: &[Cal], ready: bool) {
    ui.label(
        RichText::new(tf("calendar.events_for", &[("month", &month_name(state.tools.cal_month)), ("day", &state.tools.cal_selected_day), ("year", &state.tools.cal_year)]))
            .size(theme.font_size_heading)
            .color(theme.text_primary()),
    );
    if !ready {
        return;
    }
    ui.label(RichText::new(t("calendar.private_note")).size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_sm);

    let mut act: Option<CardAct> = None;
    if month.picked.is_empty() {
        ui.label(RichText::new(t("calendar.no_events_day")).color(theme.text_muted()));
    }
    for item in &month.picked {
        let Some(cal) = cals.get(item.cal) else { continue };
        // An organisation's event: the answers to this occurrence (rung 3e), read fresh each frame.
        let answers = (!cal.is_mine()).then(|| calendar_orgs::card_answers(state, &cal.id, &item.event.id, u64::from(item.when.n))).flatten();
        // And this device's reminder for it (rung 3f): the one picked on the card, else the default.
        let remind = state.tools.calendar.org_remind(&cal.id, &item.event.id).unwrap_or_else(org_remind_default);
        widgets::card(ui, theme, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 5.0, event_color(theme, &item.event));
                ui.vertical(|ui| draw_card(ui, theme, item, cal, answers.as_ref(), remind, &mut act));
            });
        });
        ui.add_space(2.0);
    }
    match act {
        Some(CardAct::Edit(e, cal)) => with_local(|f| {
            *f = form_from(&e);
            f.cal = cal;
        }),
        Some(CardAct::Delete(id)) => {
            state.tools.calendar.delete(&id, now_ms());
            with_local(|f| {
                f.confirm_delete = None;
                if f.editing.as_deref() == Some(id.as_str()) {
                    *f = Form::default();
                }
            });
        }
        Some(CardAct::Cancel(org, id, off)) => {
            let done = calendar_orgs::set_cancelled(state, &org, &id, off);
            with_local(|f| {
                f.confirm_cancel = None;
                f.error = done.err();
            });
        }
        Some(CardAct::Answer(org, id, n, say)) => {
            let done = calendar_orgs::answer(state, &org, &id, n, say);
            with_local(|f| f.error = done.err());
        }
        Some(CardAct::Remind(org, id, minutes)) => {
            // Kept with my own events' sealed file (written after the page draws), never sent.
            state.tools.calendar.set_org_remind(&org, &id, minutes);
        }
        None => {}
    }

    ui.add_space(theme.spacing_md);
    ui.separator();
    ui.add_space(theme.spacing_sm);
    draw_form(ui, theme, state, cals);
}

/// One card's words and buttons: mine have Edit and Delete; an organisation's have every member's
/// answers (rung 3e) and this device's reminder for it (`remind`, rung 3f), then Edit and Cancel
/// event for a member whose role holds `calendar.edit`, and for everyone else the line saying only
/// the organisers change it.
fn draw_card(ui: &mut egui::Ui, theme: &Theme, item: &DayItem, cal: &Cal, answers: Option<&calendar_orgs::CardAnswers>, remind: Option<u32>, act: &mut Option<CardAct>) {
    let e = &item.event;
    let mut title = RichText::new(&e.title).size(theme.font_size_body).color(theme.text_primary());
    if e.cancelled {
        title = title.strikethrough();
    }
    widgets::emoji::label(ui, title);
    if e.cancelled {
        ui.label(RichText::new(t("calendar.cancelled")).size(theme.font_size_small).color(theme.warning()));
    }
    ui.label(RichText::new(when_line(&item.when)).size(theme.font_size_small).color(theme.text_muted()));
    if let Some(r) = repeat_line(e) {
        ui.label(RichText::new(r).size(theme.font_size_small).color(theme.text_muted()));
    }
    for words in [&e.place, &e.details] {
        if !words.is_empty() {
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
        }
    }
    widgets::emoji::label(ui, RichText::new(tf("calendar.in_calendar", &[("name", &cal.name)])).size(theme.font_size_small).color(theme.text_muted()));
    if let Some(a) = answers {
        draw_answers(ui, theme, item, cal, a, act);
        draw_org_remind(ui, theme, item, cal, remind, act);
    }
    if !cal.edit {
        ui.label(RichText::new(t("calendar.org_read_only")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    }
    let org = (!cal.is_mine()).then(|| cal.id.clone());
    let (confirm_delete, confirm_cancel) = with_local(|f| (f.confirm_delete.as_deref() == Some(e.id.as_str()), f.confirm_cancel.as_deref() == Some(e.id.as_str())));
    ui.horizontal_wrapped(|ui| {
        if confirm_delete && org.is_none() {
            ui.label(RichText::new(t("calendar.delete_confirm")).color(theme.text_primary()));
            if Button::danger(t("calendar.delete_yes")).hint("calendar.delete_yes_hint").show(ui, theme) {
                *act = Some(CardAct::Delete(e.id.clone()));
            }
            if Button::secondary(t("calendar.keep")).hint("calendar.keep_hint").show(ui, theme) {
                with_local(|f| f.confirm_delete = None);
            }
            return;
        }
        if let (true, Some(org)) = (confirm_cancel, &org) {
            ui.label(RichText::new(t("calendar.org_cancel_confirm")).color(theme.text_primary()));
            if Button::danger(t("calendar.org_cancel_yes")).hint("calendar.org_cancel_yes_hint").show(ui, theme) {
                *act = Some(CardAct::Cancel(org.clone(), e.id.clone(), true));
            }
            if Button::secondary(t("calendar.keep")).hint("calendar.keep_hint").show(ui, theme) {
                with_local(|f| f.confirm_cancel = None);
            }
            return;
        }
        if Button::secondary(t("calendar.edit")).hint("calendar.edit_hint").show(ui, theme) {
            *act = Some(CardAct::Edit(e.clone(), org.clone()));
        }
        match &org {
            None => {
                if Button::danger(t("calendar.delete")).hint("calendar.delete_hint").show(ui, theme) {
                    with_local(|f| f.confirm_delete = Some(e.id.clone()));
                }
            }
            Some(org) if e.cancelled => {
                if Button::secondary(t("calendar.org_uncancel")).hint("calendar.org_uncancel_hint").show(ui, theme) {
                    *act = Some(CardAct::Cancel(org.clone(), e.id.clone(), false));
                }
            }
            Some(_) => {
                if Button::danger(t("calendar.org_cancel")).hint("calendar.org_cancel_hint").show(ui, theme) {
                    with_local(|f| f.confirm_cancel = Some(e.id.clone()));
                }
            }
        }
    });
}

/// An organisation's event card's answers to this occurrence (rung 3e): Going, Maybe and Can't go
/// (mine shown as the chosen one), the members' counts, and who answered, unfolded on asking (a
/// member who keeps their name to organisers counted and shown as "a member").
fn draw_answers(ui: &mut egui::Ui, theme: &Theme, item: &DayItem, cal: &Cal, a: &calendar_orgs::CardAnswers, act: &mut Option<CardAct>) {
    use humanity_protocol::org_answers::Say;
    let n = u64::from(item.when.n);
    // The row is as tall as the buttons from the start, so the small "Your answer" is centred on
    // them (as the website's `align-items: center` does): egui centres an item in the row's height
    // when it is placed, and a wrapping row starts `interact_size.y` tall.
    let body = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
    let row_h = (body + 2.0 * ui.spacing().button_padding.y).max(widgets::touch::min(ui).y);
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = ui.spacing().interact_size.y.max(row_h);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("calendar.answer_title")).size(theme.font_size_small).color(theme.text_secondary()));
            for (say, hint) in [(Say::Yes, "calendar.answer_yes_hint"), (Say::Maybe, "calendar.answer_maybe_hint"), (Say::No, "calendar.answer_no_hint")] {
                // My own answer shows as the chosen one (filled), the other two plain.
                if Button::secondary(calendar_orgs::say_word(say)).active(a.mine == Some(say)).hint(hint).show(ui, theme) {
                    *act = Some(CardAct::Answer(cal.id.clone(), item.event.id.clone(), n, say));
                }
            }
        });
    });
    let counts = if a.tally.who.is_empty() {
        t("calendar.answer_none").to_string()
    } else {
        tf("calendar.answer_counts", &[("yes", &a.tally.yes.to_string()), ("maybe", &a.tally.maybe.to_string()), ("no", &a.tally.no.to_string())])
    };
    ui.label(RichText::new(counts).size(theme.font_size_small).color(theme.text_muted()));
    if a.tally.who.is_empty() {
        return;
    }
    let key = (item.event.id.clone(), n);
    let open = with_local(|f| f.answers_open.as_ref() == Some(&key));
    if open {
        for line in calendar_orgs::who_lines(&a.tally) {
            widgets::emoji::label(ui, RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
        }
        if Button::secondary(t("calendar.answer_who_hide")).hint("calendar.answer_who_hide_hint").show(ui, theme) {
            with_local(|f| f.answers_open = None);
        }
    } else if Button::secondary(t("calendar.answer_who")).hint("calendar.answer_who_hint").show(ui, theme) {
        with_local(|f| f.answers_open = Some(key));
    }
}

/// An organisation's event card's Remind me row (rung 3f): No reminder and each of the form file's
/// choices, the one in force shown chosen. Kept on this device only; it rings for an occurrence I
/// answered Going or Maybe to (engine/reminders.rs). The row is as tall as its buttons, so its
/// small label is centred on them, as the answers' row above it.
fn draw_org_remind(ui: &mut egui::Ui, theme: &Theme, item: &DayItem, cal: &Cal, remind: Option<u32>, act: &mut Option<CardAct>) {
    let body = ui.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body)));
    let row_h = (body + 2.0 * ui.spacing().button_padding.y).max(widgets::touch::min(ui).y);
    let choices: Vec<Option<u32>> = std::iter::once(None).chain(form_file().remind_minutes.iter().copied().map(Some)).collect();
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = ui.spacing().interact_size.y.max(row_h);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("calendar.remind")).size(theme.font_size_small).color(theme.text_secondary()));
            for m in choices {
                let words = m.map_or_else(|| t("calendar.remind_none").to_string(), remind_label);
                if Button::secondary(&words).active(remind == m).hint("calendar.org_remind_hint").show(ui, theme) {
                    *act = Some(CardAct::Remind(cal.id.clone(), item.event.id.clone(), m));
                }
            }
        });
    });
}

/// The form that adds an event to the picked day, or changes the one being edited.
fn draw_form(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, cals: &[Cal]) {
    let picked = rules::date_string(rules::days_from_civil(state.tools.cal_year as i64, state.tools.cal_month, state.tools.cal_selected_day));
    let (editing, org) = with_local(|f| {
        if !f.started {
            f.started = true;
            f.remind = form_file().remind_default;
        }
        // A new event's date follows the picked day until it is typed into.
        if f.editing.is_none() && !f.date_typed {
            f.date = picked.clone();
        }
        // A calendar no longer offered (ticked off a role, left the organisation) goes back to mine.
        if f.editing.is_none() && f.cal.as_ref().is_some_and(|c| !cals.iter().any(|k| !k.is_mine() && k.edit && &k.id == c)) {
            f.cal = None;
        }
        (f.editing.is_some(), f.cal.clone())
    });
    ui.label(RichText::new(t(if editing { "calendar.edit_event" } else { "calendar.add_event" })).size(theme.font_size_heading).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    let wide = ui.available_width().min(320.0);

    with_local(|f| {
        // Which calendar: mine, or an organisation's where my role holds calendar.edit. Absent when
        // no organisation is one; an event being changed stays in its own.
        let orgs: Vec<&Cal> = cals.iter().filter(|c| !c.is_mine() && c.edit).collect();
        if !editing && !orgs.is_empty() {
            widgets::form_row(ui, theme, t("calendar.field_calendar"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    if Button::secondary(t("calendar.mine")).active(f.cal.is_none()).hint("calendar.calendar_mine_hint").show(ui, theme) {
                        f.cal = None;
                    }
                    for c in &orgs {
                        if Button::secondary(&c.name).active(f.cal.as_deref() == Some(c.id.as_str())).hint("calendar.calendar_org_hint").show(ui, theme) {
                            f.cal = Some(c.id.clone());
                        }
                    }
                });
            });
        } else if let Some(c) = org.as_ref().and_then(|o| cals.iter().find(|c| &c.id == o)) {
            widgets::form_row(ui, theme, t("calendar.field_calendar"), |ui| {
                widgets::emoji::label(ui, RichText::new(&c.name).color(theme.text_primary()));
            });
        }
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
        // The form's reminder is my own event's, kept with it; an organisation's is picked on its
        // card and kept on this device only (rung 3f, draw_org_remind).
        if f.cal.is_none() {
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
        }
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
        if let Some(words) = &f.error {
            ui.label(RichText::new(words).color(theme.danger()));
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

/// Keep what the form says: a new event, or the new version of the one being edited, in my own
/// calendar or (signed, sent to every member) in an organisation's. On success the form empties and
/// the calendar goes to the event's day, its calendar ticked to show; otherwise the form says what
/// to fix.
fn keep_form(state: &mut GuiState) {
    let (editing, cal) = with_local(|f| (f.editing.clone(), f.cal.clone()));
    let kept = match (&editing, &cal) {
        (Some(id), None) => state.tools.calendar.get(id).cloned(),
        (Some(id), Some(org)) => calendar_orgs::org_event(state, org, id).map(|e| e.fields().to_event()),
        (None, _) => None,
    };
    if editing.is_some() && kept.is_none() {
        // Deleted meanwhile: nothing to change.
        with_local(|f| *f = Form::default());
        return;
    }
    let made = with_local(|f| match form_event(f, kept.as_ref()) {
        Ok(e) => Some(e),
        Err(key) => {
            f.error = Some(t_dyn(key).to_string());
            None
        }
    });
    let Some(event) = made else { return };
    let first = event.day.as_deref().and_then(rules::parse_date).or_else(|| event.at.map(|at| {
        let at = at as i64;
        (at + zone_offset(at) * 1000).div_euclid(DAY_MS)
    }));
    let done = match &cal {
        None => state.tools.calendar.save_event(event, now_ms()).map_err(|_| t("calendar.bad_event").to_string()),
        Some(org) => calendar_orgs::sign_event(state, org, humanity_protocol::org::OrgEvent::from_calendar(&event)),
    };
    match done {
        Ok(()) => {
            with_local(|f| *f = Form::default());
            state.tools.calendar.set_shown(cal.as_deref().unwrap_or(MINE), true);
            if let Some(day) = first {
                let (y, m, d) = rules::civil_from_days(day);
                state.tools.cal_year = y as i32;
                state.tools.cal_month = m;
                state.tools.cal_selected_day = d;
            }
        }
        Err(words) => with_local(|f| f.error = Some(words)),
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

/// Turn the page to today and pick it: its Today button.
pub(crate) fn show_today(state: &mut GuiState) {
    show_day(state, today());
}

/// Turn the page to `day` (year, month 1 to 12, day 1 to 31) and pick it: [`show_today`], and the
/// four corners' clock (pages/menu/clock.rs), which opens the page on the day it shows (in UTC, the
/// UTC date, a day off this computer's for part of the day).
pub(crate) fn show_day(state: &mut GuiState, day: (i32, u32, u32)) {
    state.tools.cal_year = day.0;
    state.tools.cal_month = day.1;
    state.tools.cal_selected_day = day.2;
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

/// That date as a day number (`humanity_core::civil_date`).
pub(crate) fn today_day() -> i64 {
    let (y, m, d) = today();
    humanity_core::civil_date::ymd_to_epoch_days(i64::from(y), m, d)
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
