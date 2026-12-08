//! Calendar page — month view with 7-column grid, event dots, day selection,
//! event list in right panel, and add-event form with time/color/description.

use egui::{Color32, Frame, RichText, CornerRadius, ScrollArea, Stroke, Vec2};
use crate::gui::{GuiCalendarEvent, GuiState};
use humanity_core::i18n::{t, t_dyn, tf};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use std::cell::RefCell;

/// Page-local state for additional fields not in GuiState.
struct CalendarPageState {
    new_end_time: String,
    new_description: String,
}

impl Default for CalendarPageState {
    fn default() -> Self {
        Self {
            new_end_time: String::new(),
            new_description: String::new(),
        }
    }
}

thread_local! {
    static LOCAL: RefCell<CalendarPageState> = RefCell::new(CalendarPageState::default());
}

/// Whether a new event's description is being written and not yet added (src/gui/drafts.rs, which
/// keeps the phone's install by itself from starting over it, 2026-11-28).
pub(crate) fn unsent_event() -> bool {
    with_local(|local| !local.new_description.trim().is_empty())
}

fn with_local<R>(f: impl FnOnce(&mut CalendarPageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Events are kept between sessions in personal.json (2026-10-24): read once, written on change.
    crate::gui::personal_store::ensure_loaded(state);
    draw_page(ctx, theme, state);
    crate::gui::personal_store::save_if_changed(state);
}

fn draw_page(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            // Navigation header
            ui.horizontal(|ui| {
                if with_hint(ui, "calendar.prev_month_hint", |ui| widgets::secondary_button(ui, theme, "<")) {
                    if state.cal_month == 1 {
                        state.cal_month = 12;
                        state.cal_year -= 1;
                    } else {
                        state.cal_month -= 1;
                    }
                    state.cal_selected_day = 1;
                }
                let month_name = month_name(state.cal_month);
                ui.label(
                    RichText::new(tf("calendar.month_year", &[("month", &month_name), ("year", &state.cal_year)]))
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

            ui.add_space(theme.spacing_sm);

            ui.horizontal(|ui| {
                // Left: month grid
                ui.vertical(|ui| {
                    ui.set_min_width(330.0);

                    // Day-of-week headers
                    egui::Grid::new("cal_header")
                        .spacing(Vec2::new(2.0, 2.0))
                        .show(ui, |ui| {
                            // Sunday first: calendar.weekday_short_0 .. _6.
                            for d in 0..7 {
                                let (rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 22.0), egui::Sense::hover());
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

                    // Calendar day cells
                    let first_weekday = day_of_week(state.cal_year, state.cal_month, 1);
                    let days_in = days_in_month(state.cal_year, state.cal_month);
                    let today = self::today();

                    egui::Grid::new("cal_grid")
                        .spacing(Vec2::new(2.0, 2.0))
                        .show(ui, |ui| {
                            // Blank cells before first day
                            for _ in 0..first_weekday {
                                ui.allocate_exact_size(Vec2::new(44.0, 40.0), egui::Sense::hover());
                            }

                            let mut col = first_weekday;
                            for day in 1..=days_in {
                                let is_today = state.cal_year == today.0
                                    && state.cal_month == today.1
                                    && day == today.2;
                                let is_selected = day == state.cal_selected_day;
                                let event_count = state.cal_events.iter().filter(|e| {
                                    e.year == state.cal_year && e.month == state.cal_month && e.day == day
                                }).count();

                                // allocate_exact_size's own first step, so the hint can
                                // sit on the cell's statement; a grid cell is never
                                // stretched, so its rect is exactly the size asked for.
                                let response = ui
                                    .allocate_response(Vec2::new(44.0, 40.0), egui::Sense::click())
                                    .hint("calendar.day_hint");
                                // Named for assistive technology, the day it is (2026-11-28: each
                                // cell was a Tab stop with no name, one per day of the month).
                                response.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        tf("calendar.day_name", &[("month", &month_name(state.cal_month)), ("day", &day), ("year", &state.cal_year)]),
                                    )
                                });
                                let rect = response.rect;

                                if response.clicked() {
                                    state.cal_selected_day = day;
                                }

                                // Background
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

                                // Day number
                                let text_color = if is_selected {
                                    theme.text_on_accent()
                                } else {
                                    theme.text_primary()
                                };
                                ui.painter().text(
                                    rect.center() - egui::vec2(0.0, 4.0),
                                    egui::Align2::CENTER_CENTER,
                                    day.to_string(),
                                    egui::FontId::proportional(theme.font_size_body),
                                    text_color,
                                );

                                // Event dots (up to 3)
                                if event_count > 0 {
                                    let dot_y = rect.center_bottom().y - 6.0;
                                    let dots = event_count.min(3);
                                    let start_x = rect.center().x - ((dots as f32 - 1.0) * 5.0) / 2.0;
                                    for d in 0..dots {
                                        let dot_color = if is_selected { theme.text_on_accent() } else { theme.accent() };
                                        ui.painter().circle_filled(
                                            egui::pos2(start_x + d as f32 * 5.0, dot_y),
                                            2.0,
                                            dot_color,
                                        );
                                    }
                                }

                                col += 1;
                                if col % 7 == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });

                ui.add_space(theme.spacing_md);

                // Right: events for selected day + add form
                ui.vertical(|ui| {
                    ui.set_min_width(280.0);
                    ui.label(
                        RichText::new(tf(
                            "calendar.events_for",
                            &[
                                ("month", &month_name(state.cal_month)),
                                ("day", &state.cal_selected_day),
                                ("year", &state.cal_year),
                            ],
                        ))
                        .size(theme.font_size_heading)
                        .color(theme.text_primary()),
                    );
                    ui.add_space(theme.spacing_sm);

                    let selected_events: Vec<_> = state
                        .cal_events
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| {
                            e.year == state.cal_year
                                && e.month == state.cal_month
                                && e.day == state.cal_selected_day
                        })
                        .map(|(i, e)| (i, e.clone()))
                        .collect();

                    if selected_events.is_empty() {
                        ui.label(
                            RichText::new(t("calendar.no_events_day"))
                                .color(theme.text_muted()),
                        );
                    } else {
                        ScrollArea::vertical()
                            .id_salt("cal_events_list")
                            .max_height(200.0)
                            .show(ui, |ui| {
                                for (_, evt) in &selected_events {
                                    widgets::card(ui, theme, |ui| {
                                        ui.horizontal(|ui| {
                                            let (dot_rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
                                            ui.painter().circle_filled(dot_rect.center(), 5.0, evt.color);
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(&evt.title)
                                                        .size(theme.font_size_body)
                                                        .color(theme.text_primary()),
                                                );
                                                ui.label(
                                                    RichText::new(&evt.time)
                                                        .size(theme.font_size_small)
                                                        .color(theme.text_muted()),
                                                );
                                                if !evt.description.is_empty() {
                                                    ui.label(
                                                        RichText::new(&evt.description)
                                                            .size(theme.font_size_small)
                                                            .color(theme.text_secondary()),
                                                    );
                                                }
                                            });
                                        });
                                    });
                                    ui.add_space(2.0);
                                }
                            });
                    }

                    ui.add_space(theme.spacing_md);
                    ui.separator();
                    ui.add_space(theme.spacing_sm);

                    // Add event form
                    ui.label(
                        RichText::new(t("calendar.add_event"))
                            .size(theme.font_size_heading)
                            .color(theme.text_primary()),
                    );
                    ui.add_space(theme.spacing_xs);

                    widgets::form_row(ui, theme, t("calendar.field_title"), |ui| {
                        widgets::emoji::text_box::show(
                            egui::TextEdit::singleline(&mut state.cal_new_title)
                                .desired_width(220.0)
                                .hint_text(t("calendar.title_placeholder"))
                                .layouter(&mut widgets::emoji::text_box::one_line),
                            ui,
                        )
                        .response.response
                        .hint("calendar.title_hint");
                    });
                    widgets::form_row(ui, theme, t("calendar.start_time"), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut state.cal_new_time)
                                .desired_width(80.0)
                                .hint_text(t("calendar.start_time_example")),
                        )
                        .hint("calendar.start_time_hint");
                    });
                    with_local(|local| {
                        widgets::form_row(ui, theme, t("calendar.end_time"), |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut local.new_end_time)
                                    .desired_width(80.0)
                                    .hint_text(t("calendar.end_time_example")),
                            )
                            .hint("calendar.end_time_hint");
                        });
                    });
                    widgets::form_row(ui, theme, t("calendar.color"), |ui| {
                        let mut c = state.cal_new_color;
                        ui.color_edit_button_srgba(&mut c).hint("calendar.color_hint");
                        state.cal_new_color = c;
                    });
                    with_local(|local| {
                        widgets::form_row(ui, theme, t("calendar.description"), |ui| {
                            widgets::emoji::text_box::show(
                                egui::TextEdit::multiline(&mut local.new_description)
                                    .desired_width(280.0)
                                    .desired_rows(2)
                                    .hint_text(t("calendar.description_placeholder"))
                                    .layouter(&mut widgets::emoji::text_box::lines),
                                ui,
                            )
                            .response.response
                            .hint("calendar.details_hint");
                        });
                    });

                    ui.add_space(theme.spacing_sm);
                    if widgets::Button::primary(t("calendar.add_event")).hint("calendar.add_event_hint").show(ui, theme)
                        && !state.cal_new_title.trim().is_empty()
                    {
                        let (end_time, description) =
                            with_local(|local| (local.new_end_time.clone(), local.new_description.trim().to_string()));
                        let time_str = if state.cal_new_time.is_empty() {
                            t("calendar.all_day").to_string()
                        } else if end_time.is_empty() {
                            state.cal_new_time.clone()
                        } else {
                            format!("{} - {}", state.cal_new_time, end_time)
                        };
                        state.cal_events.push(GuiCalendarEvent {
                            title: state.cal_new_title.trim().to_string(),
                            year: state.cal_year,
                            month: state.cal_month,
                            day: state.cal_selected_day,
                            time: time_str,
                            description,
                            color: state.cal_new_color,
                        });
                        state.cal_new_title.clear();
                        state.cal_new_time.clear();
                        with_local(|local| {
                            local.new_end_time.clear();
                            local.new_description.clear();
                        });
                    }
                });
            });
        }));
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

/// Today's date (UTC) as (year, month 1 to 12, day 1 to 31): the page opens on it
/// (`GuiState::default`; until 2026-11-28 it opened on 1 March 2026 whatever the date, BUG-429),
/// Today goes to it, and its cell is ringed.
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
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    local_date(secs, crate::gui::pages::chat::local_offset_secs(secs))
}

/// The date at Unix time `unix_secs` in a zone `offset_secs` east of UTC.
fn local_date(unix_secs: i64, offset_secs: i64) -> (i32, u32, u32) {
    let (y, m, d) = humanity_systems::persistence::civil_from_days((unix_secs + offset_secs).div_euclid(86_400));
    (y as i32, m, d)
}

fn is_leap_year(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(y) { 29 } else { 28 },
        _ => 30,
    }
}

fn day_of_week(y: i32, m: u32, d: u32) -> u32 {
    let offsets = [0i32, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + offsets[(m - 1) as usize] + d as i32) % 7).unsigned_abs()
}

/// A month's name in the person's language: calendar.month_1 .. calendar.month_12.
fn month_name(m: u32) -> &'static str {
    match m {
        1..=12 => t_dyn(&format!("calendar.month_{m}")),
        _ => t("calendar.month_unknown"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE CALENDAR OPENS ON TODAY (BUG-429): a fresh app's Calendar shows this month with today
    /// picked. Seen red 2026-11-28 with GuiState's old defaults: "opens on (2026, 3, 1), today is
    /// (2027, 2, 14)", the page opening on 1 March 2026 whatever the date.
    #[test]
    fn the_calendar_opens_on_today() {
        set_today_for_tests(Some((2027, 2, 14)));
        let s = GuiState::default();
        set_today_for_tests(None);
        let opens = (s.cal_year, s.cal_month, s.cal_selected_day);
        assert_eq!(opens, (2027, 2, 14), "opens on {opens:?}, today is (2027, 2, 14)");
    }

    /// The clock's date is a real one: the day count of its own month holds it.
    #[test]
    fn the_clocks_date_is_a_date() {
        let (y, m, d) = current_date();
        assert!(y >= 2026 && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m), "({y}, {m}, {d})");
    }

    /// TODAY IS THE LOCAL DATE: 00:30 UTC on 29 November 2026 is still the 28th in California (8 h
    /// behind) and already the 29th in Tokyo (9 h ahead). Seen red 2026-11-28 with the offset left
    /// out (the UTC date, as the page used): "in California, left: (2026, 11, 29), right: (2026,
    /// 11, 28)".
    #[test]
    fn today_is_the_local_date() {
        let at = 1_795_912_200; // 2026-11-29 00:30 UTC
        assert_eq!(local_date(at, -8 * 3600), (2026, 11, 28), "in California");
        assert_eq!(local_date(at, 9 * 3600), (2026, 11, 29), "in Tokyo");
        assert_eq!(local_date(at, 0), (2026, 11, 29), "at UTC");
        // And a step back over a year's end.
        assert_eq!(local_date(1_798_761_600 + 1800, -5 * 3600), (2026, 12, 31), "New Year's Eve in New York at 00:30 UTC");
    }
}
