//! SETTINGS > SOUND > LOUDNESS AND CALLS (2027-01-01, docs/design/settings-page.md, section 7). How loud everything is, on a
//! dial, with a level under it that moves with what the app plays; beside it the loudness of each kind of sound, with one
//! of its own sounds to hear: when its Play is pressed, and when its slider is let go. Then the microphone, with a level
//! that moves while it is tried out. What few people touch stands in groups that open: videos, each sound on its own and the
//! recorded instruments.

use egui::{Align, Layout, RichText, Ui, Vec2};
use humanity_core::i18n::t;

use super::{instruments, sound_levels, video_start_choices};
use crate::gui::theme::Theme;
use crate::gui::widgets::view_toggle::{show_choices, Choice, Picture};
use crate::gui::widgets::{self, dial, fold, sound_meter, with_hint, Hint};
use crate::gui::{GuiState, HintDisplay};
use crate::net::voice::{self, VoiceFilterMode, VoiceTransmitMode};

/// The dial and the kinds of sound stand beside each other from this width on, in points.
const BESIDE: f32 = 620.0;
/// How wide and high the dial is, in points.
const DIAL: f32 = 150.0;
/// Room at the end of a loudness slider for its percent, and for its Play.
const PERCENT_ROOM: f32 = 56.0;
const PLAY_ROOM: f32 = 76.0;

pub(crate) fn draw_audio_content(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    widgets::card(ui, theme, |ui| {
        if ui.available_width() < BESIDE {
            everything(ui, theme, state, hint);
            ui.add_space(theme.spacing_md);
            kinds(ui, theme, state, hint);
            return;
        }
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(DIAL + theme.spacing_lg, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(DIAL + theme.spacing_lg);
                everything(ui, theme, state, hint);
            });
            ui.add_space(theme.spacing_md);
            ui.vertical(|ui| kinds(ui, theme, state, hint));
        });
    });
    widgets::card(ui, theme, |ui| calls(ui, theme, state, hint));

    // The groups' open ones are lent out while their rows are drawn.
    let mut open = std::mem::take(&mut state.prefs.settings.folds);
    let mut changed = false;
    fold::show(ui, theme, &mut open, "videos", t("settings.videos"), t("settings.audio.videos_says"), |ui| changed |= video_start_choices(ui, theme, hint));
    // Each shipped sound's own level, on top of Even out loudness (2026-11-06; sound_levels.rs).
    fold::show(ui, theme, &mut open, "sound_levels", t("sound_levels.title"), t("settings.audio.levels_says"), |ui| changed |= sound_levels::draw_kept(ui, theme, hint));
    // The recorded instruments the music plays (2026-11-06, music.md rung 6).
    fold::show(ui, theme, &mut open, "instruments", t("instrument_packs.title"), t("settings.audio.instruments_says"), |ui| {
        instruments::draw_instruments(ui, theme, hint, &mut crate::instrument_packs::ui::shared());
    });
    state.prefs.settings.folds.append(&mut open);
    state.prefs.settings_dirty |= changed;
}

fn percent(value: f32) -> String {
    format!("{value:.0} %")
}

/// How loud everything is, and what is heard now.
fn everything(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    widgets::named_rows::heading(ui, theme, t("settings.audio.master"));
    widgets::setting_hint(ui, theme, hint, t("settings.audio.master_desc"));
    let mut loud = state.prefs.settings.master_volume * 100.0;
    let look = dial::Look { range: 0.0..=100.0, step: 1.0, round: false, size: DIAL, say: &percent, name: "" };
    if with_hint(ui, "settings.audio.master_desc", |ui| dial::show(ui, theme, "settings_loudness", &mut loud, &look)).changed() {
        state.prefs.settings.master_volume = loud / 100.0;
        state.prefs.settings_dirty = true;
    }
    ui.label(RichText::new(t("settings.audio.heard_now")).size(theme.font_size_small).color(theme.text_muted()));
    let level = humanity_music::score::meter_fraction(humanity_core::audio::output_meter::heard());
    with_hint(ui, "settings.audio.heard_now_hint", |ui| sound_meter::show(ui, theme, "settings_heard", Vec2::new(DIAL, 14.0), level, true));
}

/// The loudness of each kind of sound.
fn kinds(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    let s = &mut state.prefs.settings;
    // The music is heard at once while it plays, so it has no sound to try.
    let mut changed = loudness(ui, theme, hint, "settings.audio.music", "settings.audio.music_desc", &mut s.music_volume, None);
    changed |= loudness(ui, theme, hint, "settings.audio.sfx", "settings.audio.sfx_desc", &mut s.sfx_volume, Some("sfx.door_open"));
    // Every notice's chime is a kind of its own (BUG-265), so clicks can go silent without a notice going silent.
    changed |= loudness(ui, theme, hint, "settings.notifications_volume", "settings.notifications_volume_hint", &mut s.notifications_volume, Some("sfx.notification"));
    changed |= widgets::toggle(ui, theme, t("settings.audio.ui_sounds"), &mut s.ui_sounds_enabled);
    widgets::setting_hint(ui, theme, hint, t("settings.audio.ui_sounds_desc"));
    changed |= loudness(ui, theme, hint, "settings.audio.ui_volume", "settings.audio.ui_volume_desc", &mut s.ui_volume, Some("sfx.button_click"));
    // Every sound at its kind's loudness (2026-11-06, docs/design/loudness.md).
    changed |= with_hint(ui, "settings.even_loudness_hint", |ui| widgets::toggle(ui, theme, t("settings.even_loudness"), &mut s.even_loudness));
    widgets::setting_hint(ui, theme, hint, t("settings.even_loudness_hint"));
    state.prefs.settings_dirty |= changed;
}

/// One kind's row: its slider, the percent, and Play for `sample`, a sound of that kind, heard as well when the slider
/// is let go. True when it changed.
fn loudness(ui: &mut Ui, theme: &Theme, hint: HintDisplay, name: &'static str, says: &'static str, value: &mut f32, sample: Option<&'static str>) -> bool {
    share(ui, theme, hint, name, says, value, 1.0, sample)
}

/// A row that goes from nothing to `most`, 1 being 100 %.
fn share(ui: &mut Ui, theme: &Theme, hint: HintDisplay, name: &'static str, says: &'static str, value: &mut f32, most: f32, sample: Option<&'static str>) -> bool {
    let moved = egui::Id::unique(("settings_loudness_moved", name));
    let mut changed = false;
    widgets::settings_row(ui, theme, t(name), |ui| {
        let room = PERCENT_ROOM + if sample.is_some() { PLAY_ROOM } else { 0.0 };
        changed = with_hint(ui, says, |ui| widgets::custom_slider_capped(ui, theme, value, 0.0..=most, room));
        ui.label(RichText::new(percent(*value * 100.0)).size(theme.font_size_small).color(theme.text_muted()));
        let Some(sample) = sample else { return };
        let mut hear = widgets::Button::ghost(t("sound_levels.play")).hint("settings.audio.hear_hint").show(ui, theme);
        if changed {
            ui.data_mut(|d| d.insert_temp(moved, true));
        }
        if !ui.input(|i| i.pointer.any_down()) {
            hear |= ui.data_mut(|d| d.remove_temp::<bool>(moved)).is_some();
        }
        if hear {
            sound_levels::hear(ui.ctx(), sample);
        }
    });
    widgets::setting_hint(ui, theme, hint, t(says));
    changed
}

/// The microphone and the speakers of calls, tried out here.
fn calls(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    ui.label(RichText::new(t("settings.audio.voice")).size(theme.font_size_heading).color(theme.text_strong()));
    ui.add_space(theme.spacing_sm);
    devices(ui, theme, state, hint);

    // Heard back until it is pressed again, with a level that moves; louder, the filter and the rest below count at once.
    widgets::settings_row(ui, theme, t("settings.audio.test"), |ui| {
        let on = state.calls.mic_test_active;
        let word = if on { t("settings.audio.test_stop") } else { t("settings.audio.test_start") };
        if widgets::Button::secondary(word).hint("settings.audio.test_hint").active(on).show(ui, theme) {
            state.calls.mic_test_active = !on;
        }
        let wide = ui.available_width().clamp(80.0, 240.0);
        with_hint(ui, "settings.audio.test_level_hint", |ui| sound_meter::show(ui, theme, "settings_microphone", Vec2::new(wide, 16.0), state.calls.mic_meter.clamp(0.0, 1.0), on));
    });
    widgets::setting_hint(ui, theme, hint, t("settings.audio.test_note"));
    if state.calls.mic_test_active {
        let status = voice::mic_status();
        if !status.is_empty() {
            ui.label(RichText::new(status).size(theme.font_size_small).color(theme.text_secondary()));
        }
        // Whether the others would hear it, so that talking by a key or by loudness is seen to work.
        let (words, ink) = if voice::is_transmitting() { (t("settings.audio.transmitting"), theme.success()) } else { (t("settings.audio.silent"), theme.text_muted()) };
        ui.label(RichText::new(words).size(theme.font_size_small).color(ink));
        ui.add_space(theme.spacing_sm);
    }

    // 100 % is the microphone as it is.
    state.prefs.settings_dirty |= share(ui, theme, hint, "settings.audio.gain", "settings.audio.gain_desc", &mut state.calls.voice_gain, 2.0, None);

    // Each choice's words say "No AI" or "AI" (the AI rule: only RNNoise is AI).
    let choices = VoiceFilterMode::ALL.map(|m| Choice { word: t(m.label_key()), hint: m.hint_key(), picture: Picture::None });
    let mut chosen = VoiceFilterMode::ALL.iter().position(|m| *m == state.calls.voice_filter_mode).unwrap_or(0);
    widgets::settings_row(ui, theme, t("settings.audio.noise_filter"), |ui| {
        if show_choices(ui, theme, "settings_noise_filter", &choices, &mut chosen) {
            state.calls.voice_filter_mode = VoiceFilterMode::ALL[chosen];
            state.prefs.settings_dirty = true;
        }
    });
    widgets::setting_hint(ui, theme, hint, t(state.calls.voice_filter_mode.hint_key()));

    // Echo cancelling (2026-12-02): ours on the desktop; on a phone, the phone's own.
    if voice::OWN_ECHO_CANCELLER {
        if widgets::toggle(ui, theme, t("settings.voice_echo_cancel"), &mut state.calls.voice_echo_cancel) {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("settings.voice_echo_cancel_hint"));
    } else {
        widgets::body_hint(ui, theme, t("settings.voice_echo_cancel_phone"));
    }

    let choices = VoiceTransmitMode::ALL.map(|m| Choice { word: t(m.label_key()), hint: m.hint_key(), picture: Picture::None });
    let mut chosen = VoiceTransmitMode::ALL.iter().position(|m| *m == state.calls.voice_transmit_mode).unwrap_or(0);
    widgets::settings_row(ui, theme, t("settings.audio.transmit"), |ui| {
        if show_choices(ui, theme, "settings_when_heard", &choices, &mut chosen) {
            state.calls.voice_transmit_mode = VoiceTransmitMode::ALL[chosen];
            state.prefs.settings_dirty = true;
        }
    });
    widgets::setting_hint(ui, theme, hint, t(state.calls.voice_transmit_mode.hint_key()));

    // The key it is talked by, where there is one: the keymap's push_to_talk, chosen here as on the Controls page (the raw
    // winit handler takes the key, so it can be Caps Lock; settings_controls.rs).
    if state.calls.voice_transmit_mode.uses_key() {
        crate::gui::pages::settings_controls::push_key_row(ui, theme, state);
    }
    // How loud one has to speak, where the voice itself opens the microphone.
    if state.calls.voice_transmit_mode == VoiceTransmitMode::VoiceActivated {
        state.prefs.settings_dirty |= share(ui, theme, hint, "settings.audio.threshold", "settings.audio.threshold_desc", &mut state.calls.voice_vad_threshold, 0.3, None);
    }
}

/// Which microphone and which speakers, out of those the computer has.
fn devices(ui: &mut Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    // Asked of the computer once, and again by the button: it is slow, and the level above is drawn every frame.
    let p = &mut state.prefs;
    if !p.audio_devices_loaded {
        p.audio_input_devices = voice::list_input_devices();
        p.audio_output_devices = voice::list_output_devices();
        p.audio_devices_loaded = true;
    }
    let pick = |ui: &mut Ui, salt: &str, chosen: &mut String, all: &[String], own: &'static str, one: &'static str, hint: &'static str| {
        let mut changed = false;
        let usual = t("settings.audio.system_default");
        egui::ComboBox::from_id_salt(salt)
            .selected_text(if chosen.is_empty() { usual } else { chosen.as_str() }.to_string())
            .width(ui.available_width().min(320.0))
            .show_ui(ui, |ui| {
                changed |= ui.selectable_value(chosen, String::new(), usual).hint(own).changed();
                for d in all {
                    changed |= ui.selectable_value(chosen, d.clone(), d).hint(one).changed();
                }
            })
            .response
            .hint(hint);
        changed
    };
    let mut changed = false;
    widgets::settings_row(ui, theme, t("settings.audio.input"), |ui| {
        changed |= pick(ui, "audio_in_dev", &mut p.audio_input_device, &p.audio_input_devices, "settings.audio.input_default_hint", "settings.audio.input_device_hint", "settings.audio.input_hint");
    });
    widgets::setting_hint(ui, theme, hint, t("settings.audio.devices_desc"));
    widgets::settings_row(ui, theme, t("settings.audio.output"), |ui| {
        changed |= pick(ui, "audio_out_dev", &mut p.audio_output_device, &p.audio_output_devices, "settings.audio.output_default_hint", "settings.audio.output_device_hint", "settings.audio.output_hint");
    });
    widgets::setting_hint(ui, theme, hint, t("settings.audio.devices_desc"));
    if widgets::Button::ghost(t("settings.audio.refresh")).hint("settings.audio.refresh_hint").show(ui, theme) {
        p.audio_devices_loaded = false;
    }
    ui.add_space(theme.spacing_sm);
    p.settings_dirty |= changed;
}
