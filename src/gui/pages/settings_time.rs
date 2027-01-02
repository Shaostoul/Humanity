//! Settings > Gameplay > Time: the one game clock's three settings
//! (2026-09-27, decision-briefs.md Brief 6, `systems::time`).
//!
//! The operator: "The default day length should be 24 hours. Though we want
//! it to be configurable. Like, maybe prefer a 20 hour day or 36 hour day.
//! However that shouldn't change how long an hour is unless they change the
//! setting that makes stuff happen faster/slower." So there are three
//! controls: the time speed (the only thing that speeds the world up), the
//! hours in a day, and the days in a year. The F11 panel's clock speed is the
//! same setting; its "Hold the clock still" is a dev hold over it.

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::pages::settings::levels::{self, Level};
use crate::gui::widgets::with_hint;
use crate::gui::{widgets, GuiState, HintDisplay};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use humanity_systems::time;

/// How long a day of `hours` takes in real time at `speed`, in words.
pub fn day_in_real_time(hours: u32, speed: f32) -> String {
    // `.round()` takes a half up, as the web's Math.round does; `{:.0}` would
    // take it to the even number (576x: 2.5 minutes said "2", the web "3").
    let secs = f64::from(hours) * time::SECONDS_PER_HOUR / f64::from(speed.max(0.001));
    if secs >= 2.0 * 3600.0 {
        tn("settings.time.real_hours", (secs / 3600.0).round() as i64, &[])
    } else if secs >= 90.0 {
        tn("settings.time.real_minutes", (secs / 60.0).round() as i64, &[])
    } else {
        tn("settings.time.real_seconds", secs.round() as i64, &[])
    }
}


/// Draw the Time card's rows. Marks the settings dirty when anything changes.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    // Each preset carries the key of its name (`settings.time.preset.<slug>`): the systems
    // crate keeps no words for a person to read.
    let named = |(speed, key): (f32, &str)| tf("settings.time.preset_label", &[("name", &t_dyn(key)), ("speed", &speed)]);
    let presets: Vec<Level> = time::TIME_SPEED_PRESETS.into_iter().enumerate().map(|(i, p)| Level::new(i.to_string(), named(p), "")).collect();
    let now = time::TIME_SPEED_PRESETS.iter().position(|(s, _)| (state.prefs.settings.time_speed - s).abs() < f32::EPSILON);
    let now = now.map(|i| i.to_string()).unwrap_or_default();
    if let Some(to) = levels::plain(ui, theme, hint, "time_speed", t("settings.time.speed"), "settings.time.preset_hint", &presets, &now, &[t("settings.time.preset_hint")]) {
        if let Some((speed, _)) = to.parse::<usize>().ok().and_then(|i| time::TIME_SPEED_PRESETS.get(i)) {
            state.prefs.settings.time_speed = *speed;
            state.prefs.settings_dirty = true;
        }
    }
    let mut speed = state.prefs.settings.time_speed;
    let custom = with_hint(ui, "settings.time.custom_speed_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.custom_speed"), &mut speed, time::MIN_TIME_SPEED..=time::MAX_TIME_SPEED)
    });
    widgets::setting_hint(ui, theme, hint, t("settings.time.custom_speed_hint"));
    if custom {
        state.prefs.settings.time_speed = time::clamp_time_speed(speed);
        state.prefs.settings_dirty = true;
    }
    let mut hours = state.prefs.settings.hours_per_day as f32;
    let hours_changed = with_hint(ui, "settings.time.hours_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.hours"), &mut hours, time::MIN_HOURS_PER_DAY as f32..=time::MAX_HOURS_PER_DAY as f32)
    });
    widgets::setting_hint(ui, theme, hint, t("settings.time.hours_desc"));
    if hours_changed {
        state.prefs.settings.hours_per_day = time::clamp_hours_per_day(hours.round() as u32);
        state.prefs.settings_dirty = true;
    }
    let mut days = state.prefs.settings.days_per_year as f32;
    let days_changed = with_hint(ui, "settings.time.days_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.days"), &mut days, time::MIN_DAYS_PER_YEAR as f32..=time::MAX_DAYS_PER_YEAR as f32)
    });
    widgets::setting_hint(ui, theme, hint, t("settings.time.days_desc"));
    if days_changed {
        state.prefs.settings.days_per_year = time::clamp_days_per_year(days.round() as u32);
        state.prefs.settings_dirty = true;
    }
    // What the speed and the hours come to together.
    let day = day_in_real_time(state.prefs.settings.hours_per_day, state.prefs.settings.time_speed);
    ui.label(RichText::new(tf("settings.time.day_takes", &[("time", &day)])).size(theme.font_size_small).color(theme.text_secondary()));
}

#[cfg(test)]
mod tests {
    /// The readout names a day in units a person can picture.
    #[test]
    fn a_day_reads_in_real_time() {
        assert_eq!(super::day_in_real_time(24, 1.0), "24 hours");
        assert_eq!(super::day_in_real_time(24, 72.0), "20 minutes");
        assert_eq!(super::day_in_real_time(36, 72.0), "30 minutes");
        assert_eq!(super::day_in_real_time(24, 1000.0), "86 seconds");
    }

    /// Every time speed preset's key (the systems crate holds keys, not words) has its name in
    /// data/i18n/en.json, so a new preset can never show its key on screen; the i18n lint reads only
    /// literal `t("..")` keys, so this is the check for these.
    #[test]
    fn every_preset_has_its_name() {
        for (_, key) in humanity_systems::time::TIME_SPEED_PRESETS {
            assert!(key.starts_with("settings.time.preset."), "{key:?} is a preset name's key");
            assert!(humanity_core::i18n::has(key), "the preset {key:?} has no name in plain words: add it to data/i18n/en.json (node scripts/i18n-add.js)");
        }
    }
}
