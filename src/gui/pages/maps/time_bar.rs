//! The Maps page's clock: the date shown, Now, the day and month skips,
//! play and pause, the speed presets, and the days-from-today scrubber. The
//! System view advances it each frame; the sky events read it.
//! Moved out of `gui/pages/cosmos.rs` in Maps increment 0 (2026-10-20).

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

// ─────────────────────── Time controls (v0.208.0) ───────────────────────────

#[cfg(test)]
thread_local! {
    /// Test-only stand-in for the wall clock. The page opens on TODAY's sky,
    /// so a snapshot of it changed every time it ran and could never be a
    /// baseline. `set_clock_for_snapshot` pins it for the calling thread.
    static TEST_NOW_SINCE_J2000: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// Test-only: pin (or with `None`, release) the clock this page reads, in
/// seconds since J2000.0, for the calling thread.
#[cfg(test)]
pub(crate) fn set_clock_for_snapshot(seconds_since_j2000: Option<f64>) {
    TEST_NOW_SINCE_J2000.with(|c| c.set(seconds_since_j2000));
}

/// The sky's "now": the world's own date and time in a world (one calendar for the sky, the seasons
/// and the crops, docs/design/game-clock.md), today's real one with none.
pub(super) fn sky_now(maps: &crate::gui::MapsState) -> f64 {
    maps.me.as_ref().map_or_else(current_real_time_seconds_since_j2000, |m| m.sky_seconds)
}

/// Seconds since J2000.0 corresponding to the current real-world clock:
/// today's planetary configuration, for a map with no world under it.
pub(crate) fn current_real_time_seconds_since_j2000() -> f64 {
    #[cfg(test)]
    if let Some(t) = TEST_NOW_SINCE_J2000.with(|c| c.get()) {
        return t;
    }
    humanity_core::cosmos::real_sky_seconds()
}

/// Format a sim_time (seconds since J2000) as "YYYY-MM-DD HH:MM UTC".
/// Uses Howard Hinnant's days-from-civil algorithm — works for any
/// proleptic-Gregorian year, no external date library required.
pub(super) fn format_sim_time(sim_time_seconds: f64) -> String {
    let unix = sim_time_seconds + humanity_core::cosmos::J2000_UNIX_S;
    let unix_i = unix.floor() as i64;
    let days = unix_i.div_euclid(86_400);
    let secs_in_day = unix_i.rem_euclid(86_400);
    let hour = (secs_in_day / 3600) as u32;
    let minute = ((secs_in_day % 3600) / 60) as u32;
    let (year, month, day) = days_to_ymd(days);
    format!("{:04}-{:02}-{:02}  {:02}:{:02} UTC", year, month, day, hour, minute)
}

/// Convert "days since UNIX epoch" to (year, month, day) using
/// Howard Hinnant's algorithm — accurate for all proleptic-Gregorian
/// dates. https://howardhinnant.github.io/date_algorithms.html
fn days_to_ymd(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468; // shift so era 0 starts at year 0
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

/// Format a sim_speed value (multiplier) into a human-readable label
/// like "1 day/sec", "1 year/sec", "paused", "REWIND 1 month/sec".
fn format_sim_speed(speed: f64) -> String {
    if speed == 0.0 { return t("maps.time.paused").to_string(); }
    let abs = speed.abs();
    let unit = if abs >= 365.25 * 86_400.0 {
        let years = abs / (365.25 * 86_400.0);
        tf("maps.time.years_per_s", &[("n", &format!("{:.1}", years))])
    } else if abs >= 30.0 * 86_400.0 {
        let mo = abs / (30.0 * 86_400.0);
        tf("maps.time.months_per_s", &[("n", &format!("{:.1}", mo))])
    } else if abs >= 86_400.0 {
        let d = abs / 86_400.0;
        tf("maps.time.days_per_s", &[("n", &format!("{:.1}", d))])
    } else if abs >= 3_600.0 {
        let h = abs / 3_600.0;
        tf("maps.time.hours_per_s", &[("n", &format!("{:.1}", h))])
    } else if abs >= 60.0 {
        tf("maps.time.minutes_per_s", &[("n", &format!("{:.1}", abs / 60.0))])
    } else if abs >= 1.0 {
        tf("maps.time.times_real", &[("n", &format!("{:.0}", abs))])
    } else {
        tf("maps.time.times_real", &[("n", &format!("{:.2}", abs))])
    };
    if speed < 0.0 { tf("maps.time.rewinding", &[("speed", &unit)]) } else { unit }
}

/// One button that moves the map's clock by `days`.
fn jump(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, sign: &str, name: &str, hint: &'static str, days: f64) {
    if widgets::Button::secondary(sign).called(name).hint(hint).show(ui, theme) {
        state.tools.maps.sim_time_seconds += days * 86_400.0;
    }
}

/// Render the time controls bar at the top of the Solar System view.
/// Operator can pause / play / fast-forward / rewind / jump to "now". Closed it is the date and one button (2027-01-01,
/// docs/design/page-walk-2027-01.md: sixteen buttons stood over the sky); off the game's clock, the way back to it and the speed too.
pub(super) fn draw_time_controls(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let frame = egui::Frame::NONE
        .fill(egui::Color32::from_rgb(15, 15, 22))  // theme-exempt: Maps time bar bg
        .inner_margin(egui::Margin::symmetric(8, 4));
    frame.show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            // ── Date display ──
            ui.label(
                RichText::new(format_sim_time(state.tools.maps.sim_time_seconds))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .monospace()
                    .strong(),
            );
            if widgets::Button::secondary(t("maps.time.change")).active(state.tools.maps.time_open).hint("maps.time.change_hint").show(ui, theme) {
                state.tools.maps.time_open = !state.tools.maps.time_open;
            }
            let open = state.tools.maps.time_open;
            if !open && state.tools.maps.live {
                return;
            }
            ui.separator();

            // ── Live (Maps increment 1; was "Now"): back on the game's own
            //    clock, the ship and the planets where the game has them. Any
            //    scrub, skip or speed change below takes the clock off it. ──
            if widgets::Button::secondary(t("maps.time.live"))
                .active(state.tools.maps.live)
                .tooltip(t("maps.time.live_hint"))
                .show(ui, theme)
            {
                state.tools.maps.live = true;
                state.tools.maps.sim_speed = 0.0;
                state.tools.maps.sim_time_seconds = sky_now(&state.tools.maps);
            }
            if !open {
                ui.label(RichText::new(format_sim_speed(state.tools.maps.sim_speed)).size(theme.font_size_small).color(theme.text_muted()).italics());
                return;
            }
            ui.separator();

            // ── Transport controls ──
            // « » jump by 1 month at a time; ⏪ ⏩ jump by 1 day. Operator
            // can combine with play/pause to scrub the orbits visually.
            jump(ui, theme, state, "«", t("maps.time.back_month"), "maps.time.back_month_hint", -30.0);
            jump(ui, theme, state, "⏪", t("maps.time.back_day"), "maps.time.back_day_hint", -1.0);
            // Play / Pause: toggle between sim_speed = 0 and the last used speed.
            let playing = state.tools.maps.sim_speed != 0.0;
            let label = if playing { t("maps.time.pause") } else { t("maps.time.play") };
            if widgets::Button::primary(label)
                .tooltip(if playing { t("maps.time.pause_hint") } else { t("maps.time.play_hint") })
                .show(ui, theme)
            {
                if playing {
                    state.tools.maps.sim_speed = 0.0;
                } else {
                    // Default to 1 day per real second when starting from paused.
                    state.tools.maps.sim_speed = 86_400.0;
                }
            }
            jump(ui, theme, state, "⏩", t("maps.time.forward_day"), "maps.time.forward_day_hint", 1.0);
            jump(ui, theme, state, "»", t("maps.time.forward_month"), "maps.time.forward_month_hint", 30.0);
            ui.separator();

            // ── Speed preset buttons ──
            ui.label(RichText::new(t("maps.time.speed")).color(theme.text_secondary()).size(theme.font_size_small));
            for &(label, speed) in &[
                (t("maps.time.preset_hour"), 3_600.0_f64),
                (t("maps.time.preset_day"), 86_400.0),
                (t("maps.time.preset_month"), 30.0 * 86_400.0),
                (t("maps.time.preset_year"), 365.25 * 86_400.0),
                (t("maps.time.preset_ten_years"), 10.0 * 365.25 * 86_400.0),
            ] {
                let is_active = (state.tools.maps.sim_speed - speed).abs() < 1e-3;
                if widgets::Button::secondary(label)
                    .active(is_active)
                    .tooltip(t("maps.time.speed_hint"))
                    .show(ui, theme)
                {
                    state.tools.maps.sim_speed = speed;
                }
            }
            // Rewind toggle: flip the sign of sim_speed.
            if widgets::Button::secondary(t("maps.time.reverse"))
                .tooltip(t("maps.time.reverse_hint"))
                .show(ui, theme)
            {
                state.tools.maps.sim_speed = -state.tools.maps.sim_speed;
            }

            // ── Current speed label ──: at the right end, on a row of its own where the buttons leave it no room.
            let speed = if state.tools.maps.live { t("maps.time.live_clock").to_string() } else { format!("· {}", format_sim_speed(state.tools.maps.sim_speed)) };
            let wide = ui.painter().layout_no_wrap(speed.clone(), egui::FontId::proportional(theme.font_size_small), theme.text_muted()).size().x;
            if ui.available_size_before_wrap().x < wide + theme.spacing_sm {
                ui.end_row();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(speed)
                        .size(theme.font_size_small)
                        .color(theme.text_muted())
                        .italics(),
                );
            });
        });

        if !state.tools.maps.time_open {
            return;
        }
        // ── Scrubber — slide to jump days/months/years quickly ──
        // Range is ±10 years from today's date, scaled in days.
        let now = sky_now(&state.tools.maps);
        let mut offset_days = (state.tools.maps.sim_time_seconds - now) / 86_400.0;
        // The wall clock runs on between the frame that set sim time to "now"
        // and this one, so a paused view at today read "-0.00". Anything
        // inside the box's display precision is today.
        if offset_days.abs() < 0.005 {
            offset_days = 0.0;
        }
        let scrubbed = widgets::slider(
            ui,
            theme,
            egui::Slider::new(&mut offset_days, -(365.25 * 10.0)..=(365.25 * 10.0))
                .text(t("maps.time.days_from_today"))
                .show_value(true),
        );
        if scrubbed.changed() {
            state.tools.maps.sim_time_seconds = now + offset_days * 86_400.0;
        }
    });
}
