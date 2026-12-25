//! Settings > Updates (moved out of settings.rs and put into words by key on 2026-11-27, when the
//! phone app began updating itself; src/updater.rs, src/updater/phone.rs).
//!
//! - **Look for updates**: Always (at start and once an hour, the default) or Never by itself.
//!   Kept on this device (config.json `update_channel`) since that day; before, it went back to
//!   Always at every start. Check now looks once whatever it says.
//! - **What the updater has to say, and its buttons**: the same sentence and the same buttons as
//!   the update line at the bottom of every page (gui/bottom_strip/update_offer.rs `sentence`,
//!   `detail`, `actions`), so the two never say different things.
//! - **When a new version is found** (the phone only, 2026-11-28; src/updater.rs `InstallMode`,
//!   config.json `update_install`): Install by itself (the default, the operator's decision that day:
//!   "I feel like auto-update should be default on to protect users."; downloaded when found,
//!   installed without Android asking when the person leaves the app, never while they type) or Ask
//!   me first (the line offers it, Install hands it to Android, which asks). Its note says what the
//!   default does, and in words what
//!   stays the person's by Android's rule (Google's, the platform holder's): Android 11 and older,
//!   the "Install unknown apps" switch, and whenever Android asks anyway
//!   (docs/reference/findings/2026-11-28-android-self-update.md). The desktop has no such choice.
//! - **Available versions**: a desktop can install any listed version; the phone app offers only
//!   the newest, because Android does not install an older version over a newer one (a platform
//!   holder's rule, Google's), and the page says so.

use egui::{CornerRadius, RichText};

use humanity_core::i18n::{t, t_dyn, tf};
use crate::gui::bottom_strip::update_offer;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiState, VERSION};
use crate::updater::{InstallMode, UpdateChannel, UpdateState, UpdateTarget};

pub(crate) fn draw_updates_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let phone = state.updates.updater.target == UpdateTarget::Phone;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(tf("app_update.current_version", &[("version", &VERSION)])).strong());
        // What's new in the version this start was updated to (2026-11-29, src/updater/whats_new.rs).
        if state.updates.updater.whats_new.as_ref().is_some_and(|w| !w.notes.is_empty())
            && widgets::Button::secondary(t("app_update.whats_new")).hint("app_update.whats_new_hint").show(ui, theme)
        {
            state.updates.updater.whats_new_open = true;
        }
        ui.add_space(theme.spacing_sm);

        // Look for updates: kept with the settings (config.rs `update_channel`).
        ui.label(RichText::new(t("app_update.look")).color(theme.text_secondary()));
        let before = state.updates.updater.channel;
        ui.radio_value(&mut state.updates.updater.channel, UpdateChannel::AlwaysLatest, t("app_update.look_latest"))
            .hint("app_update.look_latest_hint");
        ui.radio_value(&mut state.updates.updater.channel, UpdateChannel::Disabled, t("app_update.look_off"))
            .hint("app_update.look_off_hint");
        if state.updates.updater.channel != before {
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t("app_update.look_note"));

        // How often (2026-11-29): the choices are data (data/updater/check_every.json), each with what
        // it means; the hold is read every hour whatever is chosen, and the note says so.
        if state.updates.updater.channel == UpdateChannel::AlwaysLatest {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("app_update.how_often")).color(theme.text_secondary()));
            let chosen = crate::updater::choices::every(&state.updates.updater.check_every).id.clone();
            for choice in &crate::updater::choices::check_every().choices {
                if ui.radio(chosen == choice.id, t_dyn(&choice.words)).hint_dyn(&choice.hint).clicked() && chosen != choice.id {
                    state.updates.updater.set_check_every(&choice.id);
                    state.prefs.settings_dirty = true;
                }
            }
            widgets::setting_hint(ui, theme, hint, t("app_update.how_often_note"));
        }

        // When a new version is found (the phone only): install by itself (the default, first, as
        // "Always" is above) or ask first. Kept with the settings (config.rs `update_install`).
        if phone {
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("app_update.install_when")).color(theme.text_secondary()));
            let before = state.updates.updater.install_mode;
            ui.radio_value(&mut state.updates.updater.install_mode, InstallMode::ByItself, t("app_update.install_by_itself"))
                .hint("app_update.install_by_itself_hint");
            ui.radio_value(&mut state.updates.updater.install_mode, InstallMode::AskFirst, t("app_update.install_ask"))
                .hint("app_update.install_ask_hint");
            if state.updates.updater.install_mode != before {
                state.prefs.settings_dirty = true;
            }
            // Always shown, whatever the hints setting: what the default does, Wi-Fi and the size
            // (the batch critic, 2026-11-28: people who pay for every megabyte must see it).
            ui.label(RichText::new(t("app_update.install_note")).size(theme.font_size_small).color(theme.text_muted()));
            // Also download on mobile data (off by default; the operator, 2026-11-28: "for people
            // with unlimited data they can have it auto-update on mobile data."). Its note names the
            // real size of an update, read from the newest release.
            if state.updates.updater.install_mode == InstallMode::ByItself {
                ui.add_space(theme.spacing_xs);
                if ui.checkbox(&mut state.updates.updater.on_mobile_data, t("app_update.mobile_data")).hint("app_update.mobile_data_hint").changed() {
                    state.prefs.settings_dirty = true;
                }
                // Only while charging (off by default, 2026-11-29): saves battery; never stops a
                // Download or Install the person taps.
                if ui.checkbox(&mut state.updates.updater.charging_only, t("app_update.charging_only")).hint("app_update.charging_only_hint").changed() {
                    state.prefs.settings_dirty = true;
                }
                // The program alone when the newest release carries the update APK (2026-11-28,
                // src/updater/data_sync.rs: what an update usually downloads), else the whole APK.
                let size_words = match state.updates.updater.newest_apk_size() {
                    Some((bytes, true)) => tf("app_update.mobile_data_size_program", &[("size", &widgets::file_browser::human_size(bytes))]),
                    Some((bytes, false)) => tf("app_update.mobile_data_size", &[("size", &widgets::file_browser::human_size(bytes))]),
                    None => t("app_update.mobile_data_size_unknown").to_string(),
                };
                ui.label(RichText::new(size_words).size(theme.font_size_small).color(theme.text_muted()));
            }
        } else {
            // When a new version is found, on a desktop (2026-11-29, src/updater/desktop.rs): install by
            // itself (the default) or ask first. It never restarts by itself.
            ui.add_space(theme.spacing_sm);
            ui.label(RichText::new(t("app_update.install_when")).color(theme.text_secondary()));
            let before = state.updates.updater.install_mode;
            ui.radio_value(&mut state.updates.updater.install_mode, InstallMode::ByItself, t("app_update.install_by_itself"))
                .hint("app_update.install_by_itself_desktop_hint");
            ui.radio_value(&mut state.updates.updater.install_mode, InstallMode::AskFirst, t("app_update.install_ask"))
                .hint("app_update.install_ask_desktop_hint");
            if state.updates.updater.install_mode != before {
                state.prefs.settings_dirty = true;
            }
            ui.label(RichText::new(t("app_update.install_note_desktop")).size(theme.font_size_small).color(theme.text_muted()));
            if state.updates.updater.files_left_alone {
                ui.label(RichText::new(t("app_update.files_left_alone")).size(theme.font_size_small).color(theme.warning()));
            }
            // The files an update left out because this install never had them (the operator,
            // 2026-11-29): always offered here, with their size, whatever was answered on the line.
            if let Some(lo) = state.updates.updater.left_out.clone() {
                let size = widgets::file_browser::human_size(lo.bytes);
                ui.add_space(theme.spacing_xs);
                ui.label(RichText::new(tf("app_update.left_out_settings", &[("size", &size), ("count", &lo.files.to_string())])).size(theme.font_size_small).color(theme.text_primary()));
                match state.updates.updater.left_out_step.clone() {
                    crate::updater::LeftOutStep::Downloading(p) => widgets::progress_bar(ui, theme, p, None),
                    _ => {
                        let label = tf("app_update.left_out_download_size", &[("size", &size)]);
                        if widgets::Button::secondary(&label).hint("app_update.left_out_download_hint").show(ui, theme) {
                            state.updates.updater.download_left_out();
                        }
                    }
                }
            }
            if state.updates.updater.left_out_step == crate::updater::LeftOutStep::Done {
                ui.label(RichText::new(t("app_update.left_out_done")).size(theme.font_size_small).color(theme.text_muted()));
            }
            if state.updates.updater.is_dev_build() {
                ui.label(RichText::new(t("app_update.dev_build")).size(theme.font_size_small).color(theme.warning()));
            }
            if state.updates.updater.install_mode == InstallMode::ByItself {
                ui.add_space(theme.spacing_xs);
                if ui.checkbox(&mut state.updates.updater.charging_only, t("app_update.charging_only")).hint("app_update.charging_only_hint").changed() {
                    state.prefs.settings_dirty = true;
                }
                // What this computer says about its power, when that changes what the setting does
                // (the hardware-notice rule): no battery, or a power state not read here.
                if state.updates.updater.charging_only {
                    let words = match crate::updater::power::desktop() {
                        crate::updater::power::Power::NoBattery => Some(t("app_update.charging_no_battery")),
                        crate::updater::power::Power::Unknown => Some(t("app_update.charging_unknown")),
                        _ => None,
                    };
                    if let Some(words) = words {
                        ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
                    }
                }
            }
        }

        // What the updater has to say: the update line's own words, glossary marks kept.
        ui.add_space(theme.spacing_sm);
        let color = match &state.updates.updater.state {
            UpdateState::Available { .. } => theme.accent(),
            UpdateState::Error(_) | UpdateState::Failed { .. } => theme.danger(),
            UpdateState::Ready { .. } => theme.success(),
            _ => theme.text_secondary(),
        };
        widgets::glossary_words(ui, theme, &update_offer::sentence(&state.updates.updater), theme.font_size_body, color);
        if let Some(d) = update_offer::detail(&state.updates.updater) {
            ui.label(RichText::new(d).size(theme.font_size_small).color(theme.text_muted()));
        }
        // The version the person went back from (crates/humanity-first, way_back.rs): not installed by itself again,
        // and where the copy of their files is.
        if let Some(r) = &state.updates.updater.went_back {
            let words = match &r.copy {
                Some(folder) => tf("app_update.went_back", &[("version", &r.version), ("folder", &folder.display())]),
                None => tf("app_update.went_back_by_hand", &[("version", &r.version)]),
            };
            ui.label(RichText::new(words).size(theme.font_size_small).color(theme.warning()));
        }
        // A newer version the project held back (2026-11-28, src/updater/hold.rs), whatever the line's
        // Close: the version and why.
        if let Some(h) = state.updates.updater.newest_held() {
            widgets::glossary_words(ui, theme, &update_offer::held_words(h), theme.font_size_small, theme.warning());
        }
        ui.add_space(theme.spacing_sm);

        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("app_update.check_now")).hint("app_update.check_now_hint").show(ui, theme) {
                state.updates.updater.check_now();
            }
            update_offer::actions(ui, theme, state, false);
        });

        if let UpdateState::Downloading { progress, .. } = &state.updates.updater.state {
            ui.add_space(theme.spacing_sm);
            widgets::progress_bar(ui, theme, *progress, None);
        }

        // What changed in the offered version, as its release notes say.
        if let UpdateState::Available { ref release_notes, .. } = &state.updates.updater.state {
            if !release_notes.is_empty() {
                ui.add_space(theme.spacing_md);
                ui.label(RichText::new(t("app_update.notes")).color(theme.text_secondary()).strong());
                ui.add_space(theme.spacing_xs);
                egui::Frame::NONE
                    .fill(theme.bg_sidebar_dark())
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.label(RichText::new(release_notes).color(theme.text_muted()).size(theme.font_size_small));
                    });
            }
        }
    });

    ui.add_space(theme.spacing_md);

    // Version picker: a desktop can put any listed version in place; the phone app cannot go back.
    widgets::card_with_header(ui, theme, t("app_update.versions"), |ui| {
        if phone {
            ui.label(RichText::new(t("app_update.versions_phone")).color(theme.text_muted()));
            return;
        }
        let versions = state.updates.updater.available_versions();
        if versions.is_empty() {
            ui.label(RichText::new(t("app_update.versions_none")).color(theme.text_muted()));
            return;
        }
        for (tag, date, is_current) in &versions {
            // A version held back is listed but offers no Install (src/updater/hold.rs).
            let held = !state.updates.updater.may_install(tag);
            ui.horizontal(|ui| {
                let label = if *is_current {
                    RichText::new(tf("app_update.versions_current", &[("version", tag)])).strong().color(theme.success())
                } else {
                    RichText::new(tag).color(theme.text_primary())
                };
                ui.label(label);
                ui.label(RichText::new(date).small().color(theme.text_muted()));
                if held {
                    ui.label(RichText::new(t("app_update.versions_held")).small().color(theme.warning()));
                } else if !is_current
                    && widgets::Button::secondary(t("app_update.versions_install")).hint("app_update.versions_install_hint").show(ui, theme)
                {
                    state.updates.updater.download_version(tag);
                }
            });
        }
    });

    // Hold back a release (2026-11-28): only on the computer that holds the release key, and never at a
    // phone's layout (release_hold.rs judges both).
    super::release_hold::draw(ui, theme, state);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SETTINGS SAYS A LINKED FOLDER'S FILES ARE LEFT ALONE (2026-11-29, the critic's fifth look: the words had
    /// no test): Settings > Updates on a desktop whose data or assets folder is reached through a link says
    /// so; without it, it does not.
    ///
    /// Seen red 2026-11-29 with the line left out of Settings: "Settings does not say the files are left
    /// alone".
    #[test]
    fn settings_say_a_linked_folders_files_are_left_alone() {
        let words = |left_alone: bool| {
            let theme = crate::gui::theme::load_theme();
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            theme.apply_to_egui(&ctx);
            let mut state = GuiState::default();
            state.updates.updater.target = UpdateTarget::Desktop;
            state.updates.updater.files_left_alone = left_alone;
            let mut out = None;
            for _ in 0..2 {
                out = Some(ctx.run_pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 3000.0))), ..Default::default() }, |ctx| {
                    ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_updates_content(ui, &theme, &mut state)));
                }));
            }
            crate::gui::pages::apps::tests::texts(out.as_ref().unwrap()).into_iter().map(|(t, _)| t).collect::<Vec<_>>().join(" | ")
        };
        let said = |w: &str| w.contains("reached through a link");
        assert!(said(&words(true)), "Settings does not say the files are left alone: {}", words(true));
        assert!(!said(&words(false)), "Settings says it with no link");
    }

    /// SETTINGS OFFERS THE FILES LEFT OUT WITH THEIR SIZE (the operator, 2026-11-29), also after Not now.
    ///
    /// Seen red 2026-11-29 with the offer left out of Settings: "Settings does not offer the files left out".
    #[test]
    fn settings_offer_the_files_left_out_with_their_size() {
        let theme = crate::gui::theme::load_theme();
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.updates.updater.target = UpdateTarget::Desktop;
        state.updates.updater.left_out = Some(crate::updater::desktop::LeftOut { version: "0.1600.9".into(), files: 4120, bytes: 557 * 1024 * 1024 });
        state.updates.updater.not_now_left_out();
        let mut out = None;
        for _ in 0..2 {
            out = Some(ctx.run_pass(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 3000.0))), ..Default::default() }, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_updates_content(ui, &theme, &mut state)));
            }));
        }
        let words = crate::gui::pages::apps::tests::texts(out.as_ref().unwrap()).into_iter().map(|(t, _)| t).collect::<Vec<_>>().join(" | ");
        assert!(words.contains("557") && words.contains("4120"), "Settings does not offer the files left out: {words}");
    }
}
