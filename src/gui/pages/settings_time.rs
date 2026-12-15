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
use crate::gui::widgets::{with_hint, Hint};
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

/// The key of a time speed preset's name: `settings.time.preset.<name in lower case, words joined by
/// _>` ("A day an hour" is `settings.time.preset.a_day_an_hour`). The presets live in the systems
/// crate (`time::TIME_SPEED_PRESETS`), which keeps no words of its own for a person to read.
fn preset_key(name: &str) -> String {
    format!("settings.time.preset.{}", name.to_lowercase().split_whitespace().collect::<Vec<_>>().join("_"))
}

/// A preset's name in the person's language (its English name from the systems crate when the key
/// is missing, which `every_preset_has_its_name` below fails on).
fn preset_name(name: &str) -> &str {
    let key = preset_key(name);
    if humanity_core::i18n::has(&key) {
        t_dyn(&key)
    } else {
        name
    }
}

/// Draw the Time section. Marks the settings dirty when anything changes.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    ui.label(RichText::new(t("settings.time.title")).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    widgets::setting_hint(ui, theme, hint, t("settings.time.speed_desc"));
    ui.horizontal_wrapped(|ui| {
        for (speed, name) in time::TIME_SPEED_PRESETS {
            let selected = (state.prefs.settings.time_speed - speed).abs() < f32::EPSILON;
            let label = tf("settings.time.preset_label", &[("name", &preset_name(name)), ("speed", &speed)]);
            if ui.radio(selected, RichText::new(label).color(theme.text_primary())).hint("settings.time.preset_hint").clicked() && !selected {
                state.prefs.settings.time_speed = speed;
                state.prefs.settings_dirty = true;
            }
        }
    });
    let mut speed = state.prefs.settings.time_speed;
    let custom = with_hint(ui, "settings.time.custom_speed_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.custom_speed"), &mut speed, time::MIN_TIME_SPEED..=time::MAX_TIME_SPEED)
    });
    if custom {
        state.prefs.settings.time_speed = time::clamp_time_speed(speed);
        state.prefs.settings_dirty = true;
    }
    ui.label(
        RichText::new(tf(
            "settings.time.day_takes",
            &[("time", &day_in_real_time(state.prefs.settings.hours_per_day, state.prefs.settings.time_speed))],
        ))
        .size(theme.font_size_small)
        .color(theme.text_secondary()),
    );

    ui.add_space(theme.spacing_sm);
    widgets::setting_hint(ui, theme, hint, t("settings.time.hours_desc"));
    let mut hours = state.prefs.settings.hours_per_day as f32;
    let hours_changed = with_hint(ui, "settings.time.hours_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.hours"), &mut hours, time::MIN_HOURS_PER_DAY as f32..=time::MAX_HOURS_PER_DAY as f32)
    });
    if hours_changed {
        state.prefs.settings.hours_per_day = time::clamp_hours_per_day(hours.round() as u32);
        state.prefs.settings_dirty = true;
    }

    ui.add_space(theme.spacing_sm);
    widgets::setting_hint(ui, theme, hint, t("settings.time.days_desc"));
    let mut days = state.prefs.settings.days_per_year as f32;
    let days_changed = with_hint(ui, "settings.time.days_hint", |ui| {
        widgets::labeled_slider(ui, theme, t("settings.time.days"), &mut days, time::MIN_DAYS_PER_YEAR as f32..=time::MAX_DAYS_PER_YEAR as f32)
    });
    if days_changed {
        state.prefs.settings.days_per_year = time::clamp_days_per_year(days.round() as u32);
        state.prefs.settings_dirty = true;
    }
    ui.add_space(theme.spacing_lg);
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

    /// Every time speed preset has its name in data/i18n/en.json (the key is built from the
    /// systems crate's English name, so a new or renamed preset would otherwise show untranslated).
    #[test]
    fn every_preset_has_its_name() {
        for (_, name) in humanity_systems::time::TIME_SPEED_PRESETS {
            let key = super::preset_key(name);
            assert!(humanity_core::i18n::has(&key), "the preset {name:?} has no name in plain words: add {key} to data/i18n/en.json (node scripts/i18n-add.js)");
            assert_eq!(super::preset_name(name), name, "English shows the preset by its own name");
        }
    }
}
