//! Live weather panel (v0.1050, F11).
//!
//! Operator: "is there a way for me to cycle the weather live in game? Like
//! press F11 to bring up the weather menu to press various buttons, twist
//! knobs, adjust sliders, whatever? I'd like to see the weather effects you've
//! made... I'd also like to see how the waves change based on weather. We got a
//! great lightly disturbed water but, what about calm glassy water or extremely
//! stormy water?"
//!
//! This is the GUI-first rule applied to weather: everything the sim can do to
//! the sky and the sea is reachable from inside the app, with no console and no
//! waiting for a random roll. It is also the only practical way to REVIEW the
//! ocean, whose entire character comes from the JONSWAP wind (see
//! `docs/design/sea-waves.md`): the waves follow the wind, so the
//! wind slider is the sea-state slider.
//!
//! Permanent dev/operator tooling per the forever-development norm - not a
//! debug hack to be trimmed.
//!
//! Writes into the DataStore's "weather_control" Mutex (the
//! `time_set_hour_request` pattern), because WeatherSystem lives inside the
//! SystemRunner and the GUI cannot touch it directly.

use egui::{Context, RichText};
use humanity_core::i18n::{t, tf};
use humanity_ship::station::PointsAt;

use crate::gui::theme::Theme;
use crate::gui::GuiState;
use humanity_systems::weather::WeatherCondition;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

#[cfg(test)]
thread_local! {
    static TEST_STOP_RECTS: std::cell::RefCell<
        std::collections::HashMap<&'static str, egui::Rect>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Rect of a named time stop from the last layout, for the click test.
#[cfg(test)]
pub fn test_stop_rect(name: &str) -> Option<egui::Rect> {
    TEST_STOP_RECTS.with(|m| m.borrow().get(name).copied())
}

/// One row of the preset ladder: a name, the condition, intensity, and the
/// wind that defines its sea. Wind is the important column - it is what the
/// ocean spectrum is built from.
pub struct WeatherPreset {
    /// The key of its name in data/i18n/.
    pub name: &'static str,
    pub condition: WeatherCondition,
    pub intensity: f32,
    pub wind_speed: f32,
    /// One line on what to look for, so the panel teaches as well as sets
    /// (the inline-explanation norm: the explanation lives ON the thing). A key too.
    pub note: &'static str,
}

/// The ladder, calm to violent. Wind values are the real JONSWAP drivers:
/// 0.5 m/s is glass, 8 m/s is the moderate breeze the ocean used to be
/// hardcoded to, 25 m/s is a genuine storm sea (8 m+ significant height).
pub const PRESETS: &[WeatherPreset] = &[
    WeatherPreset {
        name: "weather_panel.preset.glassy_calm",
        condition: WeatherCondition::Clear,
        intensity: 0.0,
        wind_speed: 0.5,
        note: "weather_panel.preset.glassy_calm_hint",
    },
    WeatherPreset {
        name: "weather_panel.preset.light_breeze",
        condition: WeatherCondition::Clear,
        intensity: 0.1,
        wind_speed: 3.0,
        note: "weather_panel.preset.light_breeze_hint",
    },
    WeatherPreset {
        name: "weather_panel.preset.moderate",
        condition: WeatherCondition::Cloudy,
        intensity: 0.3,
        wind_speed: 8.0,
        note: "weather_panel.preset.moderate_hint",
    },
    WeatherPreset {
        name: "weather_panel.preset.light_rain",
        condition: WeatherCondition::Rain,
        intensity: 0.4,
        wind_speed: 6.0,
        note: "weather_panel.preset.light_rain_hint",
    },
    WeatherPreset {
        name: "weather_panel.preset.heavy_rain",
        condition: WeatherCondition::Rain,
        intensity: 0.9,
        wind_speed: 12.0,
        note: "weather_panel.preset.heavy_rain_hint",
    },
    WeatherPreset {
        name: "weather.condition.storm",
        condition: WeatherCondition::Storm,
        intensity: 0.8,
        wind_speed: 18.0,
        note: "weather_panel.preset.storm_hint",
    },
    WeatherPreset {
        name: "weather_panel.preset.hurricane",
        condition: WeatherCondition::Storm,
        intensity: 1.0,
        wind_speed: 25.0,
        note: "weather_panel.preset.hurricane_hint",
    },
    WeatherPreset {
        name: "weather.condition.snow",
        condition: WeatherCondition::Snow,
        intensity: 0.6,
        wind_speed: 4.0,
        note: "weather_panel.preset.snow_hint",
    },
    WeatherPreset {
        name: "weather.condition.fog",
        condition: WeatherCondition::Fog,
        intensity: 0.7,
        wind_speed: 1.0,
        note: "weather_panel.preset.fog_hint",
    },
    WeatherPreset {
        name: "weather.condition.sandstorm",
        condition: WeatherCondition::Sandstorm,
        intensity: 0.8,
        wind_speed: 15.0,
        note: "weather_panel.preset.sandstorm_hint",
    },
];

/// Each condition, and the key of its word.
const CONDITIONS: &[(WeatherCondition, &str)] = &[
    (WeatherCondition::Clear, "weather.condition.clear"),
    (WeatherCondition::Cloudy, "weather.condition.cloudy"),
    (WeatherCondition::Rain, "weather.condition.rain"),
    (WeatherCondition::Storm, "weather.condition.storm"),
    (WeatherCondition::Snow, "weather.condition.snow"),
    (WeatherCondition::Fog, "weather.condition.fog"),
    (WeatherCondition::Sandstorm, "weather.condition.sandstorm"),
];

/// Describe a wind speed the way a sailor would, so the slider means
/// something without needing the Beaufort table memorised.
pub fn sea_description(wind: f32) -> &'static str {
    if wind < 1.0 {
        t("weather_panel.sea_glass")
    } else if wind < 3.5 {
        t("weather_panel.sea_ripples")
    } else if wind < 6.0 {
        t("weather_panel.sea_wavelets")
    } else if wind < 10.0 {
        t("weather_panel.sea_moderate")
    } else if wind < 14.0 {
        t("weather_panel.sea_fresh")
    } else if wind < 20.0 {
        t("weather_panel.sea_rough")
    } else {
        t("weather_panel.sea_storm")
    }
}

/// Turn a clock speed into how long a full day of `hours` takes in real
/// time, so the speed slider says something concrete instead of a bare number.
pub fn fmt_day_length(hours: u32, scale: f32) -> String {
    crate::gui::pages::settings_time::day_in_real_time(hours, scale)
}

/// A way for the ship to point: its button's words, and what it does.
fn points_words(at: PointsAt) -> (&'static str, &'static str) {
    match at {
        PointsAt::SternAtStar => (t("weather_panel.point_stern"), t("weather_panel.point_stern_is")),
        PointsAt::BowAtStar => (t("weather_panel.point_bow"), t("weather_panel.point_bow_is")),
        PointsAt::FloorAtPlanet => (t("weather_panel.point_floor"), t("weather_panel.point_floor_is")),
        PointsAt::Fixed => (t("weather_panel.point_fixed"), t("weather_panel.point_fixed_is")),
    }
}

/// Draw the panel. Returns true when the operator changed something, so the
/// caller can publish the new control state.
pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) -> bool {
    if !state.world.show_weather_panel {
        return false;
    }
    let mut changed = false;
    let mut open = true;
    // A dev window over the page or the world (layer 40, gui/layers.rs).
    crate::gui::layers::window(ctx, egui::Id::unique("Weather and time (F11)"), t("weather_panel.title"), crate::gui::layers::Layer::PageFloat)
        .open(&mut open)
        .default_pos([40.0, 80.0])
        .default_width(330.0)
        .resizable(true)
        .show_fitted(ctx, |ui| {
            ui.label(
                RichText::new(
                    t("weather_panel.about"),
                )
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
            );
            ui.add_space(theme.spacing_sm);

            // TIME OF DAY (v0.1224).
            // Operator: "I do not see the control for adjusting time of day
            // while on the homestead. Where can I find that?" There was none.
            // The clock could only be moved over IPC by the screenshot/probe
            // hook (v0.871), whose own comment promised "future in-app dev
            // controls" that never arrived. Time belongs in THIS panel rather
            // than Settings, because it is the same job as the wind slider:
            // it is how the sky, the sun angle and the sea get reviewed.
            //
            // The slider is LOCAL mean solar time, matching the HUD clock and
            // the sun you can actually see. The engine clock underneath is
            // GLOBAL (lon-0), so we convert on the way in. Exposing the global
            // hour here would re-run the sun-clock incident of 2026-08-18,
            // where a 20:04 readout sat beside a noon sun because the two were
            // lon/15 = 8.2 h apart.
            ui.label(RichText::new(t("weather_panel.time_of_day")).strong().color(theme.accent()));
            ui.add_space(2.0);
            let g_hour = state.world.game_time.as_ref().map(|t| t.hour).unwrap_or(0.0);
            // Hours on this clock (the Settings day length, 24 by default).
            let day_h = state.world.game_time.as_ref().map_or(24, |t| t.hours_per_day).max(1) as f32;
            let has_local = state
                .world.game_time
                .as_ref()
                .and_then(|t| t.local_hour)
                .is_some();
            let l_hour = state
                .world.game_time
                .as_ref()
                .and_then(|t| t.local_hour)
                .unwrap_or(g_hour);
            // Local minus global: this site's longitude offset, in hours.
            let lon_off = l_hour - g_hour;
            let hh = state.world.time_pick_hour.floor().clamp(0.0, day_h - 1.0) as u32;
            let mm = ((state.world.time_pick_hour - state.world.time_pick_hour.floor()) * 60.0) as u32;
            ui.label(
                RichText::new(if has_local {
                    tf("weather_panel.local_time", &[("time", &format!("{hh:02}:{mm:02}"))])
                } else {
                    format!("{:02}:{:02}", hh, mm)
                })
                .size(theme.font_size_small)
                .color(theme.text_primary()),
            );
            let scrub = crate::gui::widgets::slider(ui, theme,
                egui::Slider::new(&mut state.world.time_pick_hour, 0.0..=day_h)
                    .text(t("weather_panel.hour"))
                    .fixed_decimals(2),
            );
            if scrub.changed() {
                state.world.time_hour_request =
                    Some((state.world.time_pick_hour - lon_off).rem_euclid(day_h));
            }
            // Follow the running clock whenever the operator is not holding the
            // handle, so the slider reads as a clock instead of drifting away
            // from the sky it is meant to describe.
            if !scrub.dragged() && !scrub.has_focus() {
                state.world.time_pick_hour = l_hour;
            }
            // Named stops: the lighting situations worth returning to. They are
            // only meaningful in LOCAL solar time, which is why the slider is.
            // Written for a 24-hour day and scaled to this one's (noon is the
            // middle of any day). Each: the key of its name, the hour, the key of its hint.
            const STOPS: &[(&str, f32, &str)] = &[
                ("weather_panel.stop.dawn", 6.0, "weather_panel.stop.dawn_hint"),
                ("weather_panel.stop.morning", 9.0, "weather_panel.stop.morning_hint"),
                ("weather_panel.stop.noon", 12.0, "weather_panel.stop.noon_hint"),
                ("weather_panel.stop.golden", 17.0, "weather_panel.stop.golden_hint"),
                ("weather_panel.stop.sunset", 18.4, "weather_panel.stop.sunset_hint"),
                ("weather_panel.stop.night", 1.0, "weather_panel.stop.night_hint"),
            ];
            for row in STOPS.chunks(3) {
                ui.horizontal(|ui| {
                    for (name, hour, note) in row {
                        let b = ui.add_sized(
                            [98.0, 24.0],
                            egui::Button::new(RichText::new(t(*name)).size(theme.font_size_small))
                                .fill(theme.bg_tertiary()),
                        );
                        #[cfg(test)]
                        TEST_STOP_RECTS.with(|m| {
                            m.borrow_mut().insert(t(*name), b.rect);
                        });
                        if b.clicked() {
                            let at = *hour * day_h / 24.0;
                            state.world.time_pick_hour = at;
                            state.world.time_hour_request = Some((at - lon_off).rem_euclid(day_h));
                        }
                        b.on_hover_text(t(*note));
                    }
                });
            }
            ui.add_space(theme.spacing_sm);
            // Freeze is what earns this section its keep for review work: at
            // any faster time speed an unfrozen clock walks the sun while you
            // study one frame, and no two captures of the same scene are
            // comparable. It is a hold over the time speed, not a new speed.
            let mut frozen = state.world.time_frozen;
            if ui.checkbox(&mut frozen, t("weather_panel.hold_clock")).changed() {
                state.world.time_frozen = frozen;
                state.world.time_scale_request = Some(if frozen { Some(0.0) } else { None });
            }
            if !state.world.time_frozen {
                // The same setting as Settings > Gameplay > Time (the one
                // time speed, 2026-09-27): this slider changes it for good.
                if crate::gui::widgets::slider(ui, theme,
                        egui::Slider::new(
                            &mut state.prefs.settings.time_speed,
                            humanity_systems::time::MIN_TIME_SPEED..=humanity_systems::time::MAX_TIME_SPEED,
                        )
                            .text(t("weather_panel.time_speed"))
                            .logarithmic(true)
                            .fixed_decimals(0),
                    )
                    .changed()
                {
                    state.prefs.settings.time_speed = humanity_systems::time::clamp_time_speed(state.prefs.settings.time_speed);
                    state.prefs.settings_dirty = true;
                }
                ui.label(
                    RichText::new(tf(
                        "weather_panel.speed_line",
                        &[
                            ("speed", &format!("{:.0}", state.prefs.settings.time_speed)),
                            ("time", &fmt_day_length(day_h as u32, state.prefs.settings.time_speed)),
                        ],
                    ))
                    .size(theme.font_size_small)
                    .color(theme.text_secondary()),
                );
            }
            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            // HOME STATION (v0.1225).
            // Operator: "I may need to add a control to the mothership to
            // actually change its orientation to also change that of the
            // lighting." Correct, and it turned out to be the ONLY thing that
            // could work: the sun is 1 AU away, so moving the station around a
            // whole synchronous orbit shifts the sun direction by 0.03 degrees.
            // A hull only gets a day if it TURNS. This is a lighting control,
            // which is why it sits with the clock and not in Settings. (The rings have
            // had a day of their own since the sunline; this one is the ship's outside.)
            // The ship's own name (data/stations/home.ron, through the Maps feed), not a
            // second one for the same thing (Maps increment 1, decision 8).
            let ship = state.tools.maps.me.as_ref().map_or(t("weather_panel.your_ship"), |m| m.ship_name.as_str()).to_string();
            ui.label(RichText::new(ship).strong().color(theme.accent()));
            ui.add_space(2.0);
            if !state.world.station_readout.is_empty() {
                ui.label(
                    RichText::new(&state.world.station_readout)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            }
            ui.label(t("weather_panel.points_at"));
            let words = PointsAt::ALL.map(points_words);
            let chosen = PointsAt::ALL.iter().position(|p| *p == state.world.station_points_at).unwrap_or(0);
            ui.horizontal_wrapped(|ui| {
                if let Some(i) = crate::gui::widgets::cover_tile::choice_pills(ui, theme, &words.map(|w| w.0.to_string()), chosen, &words.map(|w| w.1)) {
                    state.world.station_points_at = PointsAt::ALL[i];
                    state.world.station_attitude_dirty = true;
                }
            });
            ui.label(RichText::new(points_words(state.world.station_points_at).1).size(theme.font_size_small).color(theme.text_muted()));
            ui.add_space(2.0);
            // Trim: how the hull sits within whichever way is chosen, about
            // its own axes.
            let mut trimmed = false;
            trimmed |= crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world.station_yaw_deg, -180.0..=180.0)
                        .text(t("weather_panel.yaw"))
                        .fixed_decimals(0),
                )
                .changed();
            trimmed |= crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world.station_pitch_deg, -180.0..=180.0)
                        .text(t("weather_panel.pitch"))
                        .fixed_decimals(0),
                )
                .changed();
            trimmed |= crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world.station_roll_deg, -180.0..=180.0)
                        .text(t("weather_panel.roll"))
                        .fixed_decimals(0),
                )
                .changed();
            if trimmed {
                state.world.station_attitude_dirty = true;
            }
            if ui.button(t("weather_panel.level_hull")).clicked() {
                state.world.station_yaw_deg = 0.0;
                state.world.station_pitch_deg = 0.0;
                state.world.station_roll_deg = 0.0;
                state.world.station_attitude_dirty = true;
            }
            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            // Manual takeover. Off = the sim rolls its own weather every
            // 5-15 minutes, which is why a chosen sky never used to stick.
            let mut manual = state.world.weather_manual;
            if ui
                .checkbox(&mut manual, t("weather_panel.take_control"))
                .changed()
            {
                state.world.weather_manual = manual;
                changed = true;
            }
            if !state.world.weather_manual {
                ui.label(
                    RichText::new(t("weather_panel.sim_driving"))
                        .size(theme.font_size_small)
                        .color(theme.text_muted()),
                );
            }
            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            ui.label(RichText::new(t("graphics.presets")).strong().color(theme.accent()));
            ui.add_space(2.0);
            // Two per row keeps the labels readable at the default width.
            for pair in PRESETS.chunks(2) {
                ui.horizontal(|ui| {
                    for p in pair {
                        let active = state.world.weather_manual
                            && state.world.weather_pick_condition == p.condition
                            && (state.world.weather_pick_wind - p.wind_speed).abs() < 0.01;
                        let btn = ui.add_sized(
                            [148.0, 26.0],
                            egui::Button::new(
                                RichText::new(t(p.name)).size(theme.font_size_small),
                            )
                            .fill(if active {
                                theme.accent()
                            } else {
                                theme.bg_tertiary()
                            }),
                        );
                        if btn.clicked() {
                            state.world.weather_manual = true;
                            state.world.weather_pick_condition = p.condition;
                            state.world.weather_pick_intensity = p.intensity;
                            state.world.weather_pick_wind = p.wind_speed;
                            state.world.weather_pick_note = t(p.note).to_string();
                            state.world.weather_retrigger = true;
                            changed = true;
                        }
                        btn.on_hover_text(t(p.note));
                    }
                });
            }
            if !state.world.weather_pick_note.is_empty() {
                ui.add_space(theme.spacing_sm);
                ui.label(
                    RichText::new(&state.world.weather_pick_note)
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
            }

            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            ui.label(RichText::new(t("weather_panel.condition")).strong().color(theme.accent()));
            ui.add_space(2.0);
            for row in CONDITIONS.chunks(4) {
                ui.horizontal(|ui| {
                    for (cond, label) in row {
                        let active = state.world.weather_pick_condition == *cond;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(t(*label)).size(theme.font_size_small),
                                )
                                .fill(if active {
                                    theme.accent()
                                } else {
                                    theme.bg_tertiary()
                                }),
                            )
                            .clicked()
                        {
                            state.world.weather_manual = true;
                            state.world.weather_pick_condition = *cond;
                            state.world.weather_retrigger = true;
                            state.world.weather_pick_note.clear();
                            changed = true;
                        }
                    }
                });
            }

            ui.add_space(theme.spacing_sm);
            if crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world.weather_pick_wind, 0.0..=30.0)
                        .text(t("weather_panel.wind"))
                        .fixed_decimals(1),
                )
                .changed()
            {
                state.world.weather_manual = true;
                changed = true;
            }
            ui.label(
                RichText::new(tf(
                    "weather_panel.sea_line",
                    &[
                        ("sea", &sea_description(state.world.weather_pick_wind)),
                        ("wind", &format!("{:.0}", state.world.weather_pick_wind)),
                    ],
                ))
                .size(theme.font_size_small)
                .color(theme.text_secondary()),
            );
            if crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.world.weather_pick_intensity, 0.0..=1.0)
                        .text(t("weather_panel.intensity"))
                        .fixed_decimals(2),
                )
                .changed()
            {
                state.world.weather_manual = true;
                changed = true;
            }

            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            // ── EFFECT KNOBS (v0.1060) ──
            // Operator: "We should add a bunch of sliders / customizable
            // variables for the various weather effects instead of using
            // specific hardcoded values." These are the real drivers, not
            // cosmetic multipliers: precipitation density scales the spawn rate
            // AND the emitter population cap, and the fog scale multiplies the
            // extinction the whole aerial term is built on.
            ui.label(RichText::new(t("weather_panel.effect_strength")).strong().color(theme.accent()));
            ui.add_space(2.0);
            if crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.prefs.settings.precip_density, 0.1..=100.0)
                        .text(t("weather_panel.precipitation"))
                        .logarithmic(true)
                        .fixed_decimals(2),
                )
                .changed()
            {
                state.prefs.settings_dirty = true;
            }
            ui.label(
                RichText::new(t("weather_panel.precipitation_note"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
            if crate::gui::widgets::slider(ui, theme,
                    egui::Slider::new(&mut state.prefs.settings.fog_density, 0.0..=4.0)
                        .text(t("weather_panel.fog"))
                        .fixed_decimals(2),
                )
                .changed()
            {
                state.prefs.settings_dirty = true;
            }
            ui.label(
                RichText::new(t("weather_panel.fog_note"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );

            ui.add_space(theme.spacing_sm);
            ui.separator();
            ui.add_space(theme.spacing_sm);

            // Live readback: what the sim actually exports, which lags the
            // sliders through the 30 s condition transition. Seeing both is
            // the point - it makes the smoothing legible instead of feeling
            // like the panel is ignoring you.
            if let Some(w) = state.world.weather.as_ref() {
                ui.label(RichText::new(t("weather_panel.live")).strong().color(theme.accent()));
                ui.label(
                    RichText::new(tf(
                        "weather_panel.live_line",
                        &[
                            ("condition", &crate::gui::pages::hud::condition_word(&w.condition)),
                            ("temperature", &format!("{:.0}", w.temperature)),
                            ("wind", &format!("{:.1}", w.wind_speed)),
                        ],
                    ))
                    .size(theme.font_size_small)
                    .color(theme.text_primary()),
                );
                // What the player feels, as the HUD says it: the phase the air
                // HERE decides (a Snow pick over the tropics rains) and the
                // prevailing wind added to the panel's.
                ui.label(
                    RichText::new(tf("weather_panel.at_player", &[("weather", &crate::gui::pages::hud::weather_line(w))]))
                        .size(theme.font_size_small)
                        .color(theme.text_secondary()),
                );
                if !w.event.is_empty() {
                    ui.label(
                        RichText::new(tf("weather_panel.event", &[("event", &w.event)]))
                            .size(theme.font_size_small)
                            .color(theme.warning()),
                    );
                }
            }
            ui.label(
                RichText::new(
                    t("weather_panel.spectrum_note"),
                )
                .size(theme.font_size_small)
                .color(theme.text_muted()),
            );
        });
    if !open {
        state.world.show_weather_panel = false;
    }
    changed
}
