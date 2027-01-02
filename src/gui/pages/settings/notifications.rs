//! Settings > Notifications (2026-10-30, docs/design/notifications.md, section 5): the whole set,
//! mirroring the website's Settings > Notifications.
//!
//! Three cards:
//! - **On this computer** (kept in `config.json` `notifications`): desktop notices, what a notice
//!   shows (who it is from by default; the message only by choice), the sound and which one with
//!   Play, Show a test notification, (rung 2, part 2) the tray icon and (base service piece 1e)
//!   whether HumanityOS keeps running beside the clock after the game closes (src/base/tray.rs),
//!   and Stay connected, which a phone keeps with a foreground service and a desktop with its base
//!   service (src/base/links.rs, piece 1d).
//! - **What notifies you** (the person's own switches, kept on their server, `notification_prefs`):
//!   direct messages, mentions, task updates, and quiet hours by the hour. A change goes to EVERY
//!   server this device is signed in to ([`send_synced`]), so each one's Web Push agrees.
//! - **Muted**: Mute everything, and every server and room muted, each with Unmute; and the
//!   unfinished-software warning bar, muted until when with Show it again, or Mute
//!   (gui/bottom_strip/mute.rs `settings_row`).
//!
//! Every word is a key in `data/i18n/en.json`; every control carries its plain-language hint.

use egui::{Color32, RichText};

use humanity_core::i18n::{t, t_dyn, tf};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use crate::gui::GuiState;
use crate::notifications::{self as n, Show};

/// The words of a "show" choice: its label and its hint.
fn show_words(s: Show) -> (&'static str, &'static str) {
    match s {
        Show::Nothing => ("notifications.show_nothing", "notifications.show_nothing_hint"),
        Show::Name => ("notifications.show_name", "notifications.show_name_hint"),
        Show::NameAndText => ("notifications.show_name_and_text", "notifications.show_name_and_text_hint"),
    }
}

/// The phone's rows in "On this device" (Android rung A4, 2026-11-20), in place of the tray's:
/// staying connected while closed (`notifications::stay_connected`, off by default, its hint saying
/// a notification stays in the bar and it uses some battery), and a notice when Android is not
/// letting the app show notifications. Turning it on asks Android to allow notices (Android 13
/// and later) and starts the service; off stops it. True when a setting changed.
fn phone_rows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) -> bool {
    use crate::notifications::stay_connected as stay;
    let refused = egui::Id::unique("stay_connected_refused");
    let s = &mut state.prefs.settings.notifications;
    let changed = with_hint(ui, stay::HINT, |ui| widgets::toggle(ui, theme, t(stay::LABEL), &mut s.stay_connected));
    widgets::setting_hint(ui, theme, hint, t(stay::HINT));
    if changed {
        if s.stay_connected {
            stay::ask_for_notices();
        }
        let ok = stay::apply(s.stay_connected);
        // Back by itself after a restart or an update while it is on (BUG-462).
        stay::follow_restarts(s.stay_connected);
        ui.ctx().data_mut(|d| d.insert_temp(refused, !ok));
    }
    if ui.ctx().data(|d| d.get_temp::<bool>(refused)).unwrap_or(false) {
        widgets::alert(ui, theme, widgets::AlertKind::Warning, t(stay::REFUSED));
    }
    if stay::notices_allowed() == Some(false) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t(stay::BLOCKED));
    }
    if state.prefs.settings.notifications.stay_connected {
        battery_rows(ui, theme);
    }
    // What a locked phone shows of a notice (2026-11-20): with a screen lock (a PIN, pattern or
    // password; a swipe-only lock shows it whole, as the hint says) a line saying only that something
    // new arrived, on by default (2026-12-01), nothing once the person turns this off; the hint says the line hides the message only where the phone's own "hide sensitive
    // content" setting is on (notifications::toast, the Android Backend).
    let s = &mut state.prefs.settings.notifications;
    let line = with_hint(ui, stay::LOCK_SCREEN_HINT, |ui| widgets::toggle(ui, theme, t(stay::LOCK_SCREEN_LABEL), &mut s.lock_screen_line));
    widgets::setting_hint(ui, theme, hint, t(stay::LOCK_SCREEN_HINT));
    changed | line
}

/// Under the stay-connected switch, while it is on (2026-11-30, `notifications::stay_connected`'s
/// battery words): what to do when a phone's battery saver stops the app, whether Android's own
/// optimisation already leaves it alone, and a button to Android's battery optimisation list.
fn battery_rows(ui: &mut egui::Ui, theme: &Theme) {
    use crate::notifications::stay_connected as stay;
    let no_screen = egui::Id::unique("battery_list_missing");
    ui.label(RichText::new(t(stay::BATTERY_LINE)).size(theme.font_size_small).color(theme.text_secondary()));
    ui.label(RichText::new(t(stay::BATTERY_RESTART)).size(theme.font_size_small).color(theme.text_secondary()));
    match stay::battery_exempt() {
        Some(true) => widgets::alert(ui, theme, widgets::AlertKind::Success, t(stay::BATTERY_EXEMPT)),
        Some(false) => widgets::alert(ui, theme, widgets::AlertKind::Info, t(stay::BATTERY_NOT_EXEMPT)),
        None => {}
    }
    if with_hint(ui, stay::BATTERY_OPEN_HINT, |ui| widgets::secondary_button(ui, theme, t(stay::BATTERY_OPEN))) {
        let opened = stay::open_battery_settings();
        ui.ctx().data_mut(|d| d.insert_temp(no_screen, !opened));
    }
    if ui.ctx().data(|d| d.get_temp::<bool>(no_screen)).unwrap_or(false) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t(stay::BATTERY_NO_SCREEN));
    }
}

/// The person's synced switches as the relay takes them: all five, quiet hours off as null (which
/// the relay reads as "clear them"). `None` until the server has said what it holds
/// (`notif_prefs_loaded`): before that this device has only the defaults, and sending them would
/// undo what the person chose on another device (2026-10-30). Every write goes through here.
pub(crate) fn synced_frame(state: &GuiState) -> Option<String> {
    if !state.chat.notif_prefs_loaded {
        return None;
    }
    Some(serde_json::json!({
        "type": "update_notification_prefs",
        "dm": state.chat.notif_dm_enabled,
        "mentions": state.chat.notif_mentions_enabled,
        "tasks": state.chat.notif_tasks_enabled,
        "dnd_start": state.chat.notif_dnd_start,
        "dnd_end": state.chat.notif_dnd_end,
        "quiet_friends": state.chat.notif_quiet_friends,
        "quiet_mentions": state.chat.notif_quiet_mentions,
    })
    .to_string())
}

/// Send the person's synced switches to every server this device is signed in to: the active one
/// and each saved server's background link (the switches are the person's, not one server's).
pub(crate) fn send_synced(state: &GuiState) {
    let Some(frame) = synced_frame(state) else { return };
    if let Some(c) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
        c.send(&frame);
    }
    for conn in state.chat.connections.iter().filter(|c| c.identified) {
        if let Some(ws) = conn.ws.as_ref() {
            ws.send(&frame);
        }
    }
}

/// "until 14:00" or "until you unmute it".
pub(crate) fn until_words(until: i64) -> String {
    if until == 0 {
        t("notifications.muted_until_unmuted").to_string()
    } else {
        let time = crate::gui::pages::chat::format_timestamp((until.max(0) as u64) * 1000);
        tf("notifications.muted_until", &[("time", &time)])
    }
}

/// A server's name for the muted list: its saved name, else its address.
fn server_name(state: &GuiState, url: &str) -> String {
    let norm = crate::gui::pages::chat::norm_server_url;
    state
        .chat.chat_servers
        .iter()
        .find(|s| norm(&s.url) == url)
        .map(|s| s.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| url.to_string())
}

/// The mute-length choices as menu items; `Some(seconds)` for the one clicked (0: until unmuted).
pub(crate) fn mute_choices(ui: &mut egui::Ui) -> Option<u64> {
    let mut chosen = None;
    for m in &n::data::get().mute_for {
        if ui.button(t_dyn(&m.label)).hint_dyn(&m.hint).clicked() {
            chosen = Some(m.seconds);
        }
    }
    chosen
}

/// How wide the example notice is, in points.
const EXAMPLE_WIDE: f32 = 320.0;

/// A notice of a made-up message, in the words a real one has for this choice (`decide::words`).
fn example(ui: &mut egui::Ui, theme: &Theme, show: Show) {
    let message = n::decide::Candidate { kind: "dm".into(), sender: t("notifications.example_name").into(), text: t("notifications.example_text").into(), ..Default::default() };
    let (title, body) = n::decide::words(n::data::get(), &message, show);
    egui::Frame::NONE.fill(theme.bg_secondary()).stroke(egui::Stroke::new(1.0_f32, theme.border())).corner_radius(theme.border_radius as u8).inner_margin(theme.spacing_md).show(ui, |ui| {
        ui.set_width(EXAMPLE_WIDE - 2.0 * theme.spacing_md);
        ui.vertical(|ui| {
            ui.label(RichText::new("HumanityOS").size(theme.font_size_small).color(theme.text_muted())); // i18n-exempt: the app's name
            ui.label(RichText::new(title).strong().color(theme.text_strong()));
            ui.label(RichText::new(body).color(theme.text_secondary()));
        });
    });
}

/// Settings > Notifications.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, accent: Color32) {
    let hint = state.prefs.settings.hint_display;
    let now = n::now_secs();
    if state.prefs.settings.notifications.mutes.prune(now) {
        state.prefs.settings_dirty = true;
    }

    // ── On this computer ──
    widgets::subsection_header(ui, theme, accent, t("notifications.device_heading"), "");
    widgets::card(ui, theme, |ui| {
        widgets::setting_hint(ui, theme, hint, t("notifications.device_note"));
        let s = &mut state.prefs.settings.notifications;
        let mut dirty = false;
        dirty |= with_hint(ui, "notifications.desktop_hint", |ui| widgets::toggle(ui, theme, t("notifications.desktop"), &mut s.desktop));
        widgets::setting_hint(ui, theme, hint, t("notifications.desktop_hint"));

        widgets::named_rows::heading(ui, theme, t("notifications.show"));
        widgets::setting_hint(ui, theme, hint, t("notifications.show_hint"));
        let before = s.show;
        let choices = |ui: &mut egui::Ui, show: &mut Show| {
            for choice in Show::ALL {
                let (label, choice_hint) = show_words(choice);
                ui.radio_value(show, choice, RichText::new(t(label)).color(theme.text_primary())).hint(choice_hint);
            }
        };
        // Beside a notice as it will be, which follows the choice.
        if ui.available_width() < 2.0 * EXAMPLE_WIDE {
            choices(ui, &mut s.show);
            ui.add_space(theme.spacing_sm);
            example(ui, theme, s.show);
        } else {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| choices(ui, &mut s.show));
                ui.add_space(theme.spacing_xl);
                example(ui, theme, s.show);
            });
        }
        ui.add_space(theme.spacing_md);
        dirty |= s.show != before;

        dirty |= with_hint(ui, "notifications.sound_hint", |ui| widgets::toggle(ui, theme, t("notifications.sound"), &mut s.sound));
        widgets::setting_hint(ui, theme, hint, t("notifications.sound_hint"));

        // Sounds (rung 3): one row per kind that notifies, its sound or None, with Play.
        let file = n::data::get();
        let mut preview = None;
        widgets::fold::show(ui, theme, &mut state.prefs.settings.folds, "notice_sounds", t("notifications.sounds_heading"), t("notifications.sounds_says"), |ui| {
            widgets::body_hint(ui, theme, t("notifications.sounds_note"));
            ui.add_enabled_ui(s.sound, |ui| {
                for kind in file.kinds.iter().filter(|k| k.built) {
                    let current = s.sound_of(file, &kind.id).map(str::to_string);
                    let shown = current.as_deref().and_then(|id| file.sounds.iter().find(|x| x.id == id)).map_or(t("notifications.sound_none"), |x| t_dyn(&x.label));
                    let mut picked: Option<String> = None;
                    widgets::form_row(ui, theme, t_dyn(&kind.label), |ui| {
                        egui::ComboBox::from_id_salt(("notify_sound_combo", kind.id.as_str()))
                            .selected_text(shown)
                            .show_ui(ui, |ui| {
                                for snd in &file.sounds {
                                    if ui.selectable_label(current.as_deref() == Some(snd.id.as_str()), t_dyn(&snd.label)).hint("notifications.sound_kind_hint").clicked() {
                                        picked = Some(snd.id.clone());
                                    }
                                }
                                if ui.selectable_label(current.is_none(), t("notifications.sound_none")).hint("notifications.sound_kind_hint").clicked() {
                                    picked = Some(n::settings::NO_SOUND.to_string());
                                }
                            })
                            .response
                            .hint("notifications.sound_kind_hint");
                        ui.add_enabled_ui(current.is_some(), |ui| {
                            if widgets::Button::secondary(t("notifications.sound_play")).hint("notifications.sound_play_hint").show(ui, theme) {
                                preview = current.clone();
                            }
                        });
                    });
                    if let Some(id) = picked {
                        s.set_sound(file, &kind.id, &id);
                        dirty = true;
                    }
                }
            });
        });
        if preview.is_some() {
            state.updates.notify.preview_sound = preview;
        }

        let shown_at = egui::Id::unique("notify_test_shown_at");
        if widgets::Button::secondary(t("notifications.test")).hint("notifications.test_hint").show(ui, theme) {
            state.updates.notify.test_requested = true;
            let now_t = ui.ctx().input(|i| i.time);
            ui.ctx().data_mut(|d| d.insert_temp(shown_at, now_t));
        }
        let pressed = ui.ctx().data(|d| d.get_temp::<f64>(shown_at));
        if pressed.is_some_and(|at| ui.ctx().input(|i| i.time) - at < 12.0) {
            ui.label(RichText::new(t("notifications.test_shown")).size(theme.font_size_small).color(theme.text_secondary()));
        }
        widgets::setting_hint(ui, theme, hint, t("notifications.test_hint"));

        // On a phone (Android rung A4, 2026-11-20) there is no tray: staying connected while closed
        // is a foreground service instead, and Android may be blocking the notices outright.
        if humanity_core::platform::device::phone() {
            dirty |= phone_rows(ui, theme, state, hint);
            if dirty {
                state.prefs.settings_dirty = true;
            }
            return;
        }

        // The notification area (rung 2, part 2; the base service's since base service piece 1e): the
        // tray icon, and HumanityOS staying beside the clock after the game closes.
        let s = &mut state.prefs.settings.notifications;
        dirty |= with_hint(ui, "notifications.tray_hint", |ui| widgets::toggle(ui, theme, t("notifications.tray"), &mut s.tray));
        widgets::setting_hint(ui, theme, hint, t("notifications.tray_hint"));
        // A desktop's own rule, said where a person meets it (CLAUDE.md, "Saying what we will not
        // build"): GNOME shows no tray icons without its AppIndicator extension.
        if cfg!(target_os = "linux") {
            widgets::setting_hint(ui, theme, hint, t("notifications.tray_linux_note"));
        }
        ui.add_enabled_ui(s.tray, |ui| {
            dirty |= with_hint(ui, "notifications.background_hint", |ui| widgets::toggle(ui, theme, t("notifications.background"), &mut s.background));
        });
        widgets::setting_hint(ui, theme, hint, t("notifications.background_hint"));
        if !s.tray && s.background {
            ui.label(RichText::new(t("notifications.background_needs_tray")).size(theme.font_size_small).color(theme.text_muted()));
        }
        // Stay connected on a desktop (base service piece 1d): the phone's own switch, the same
        // setting, kept by the base service (src/base/links.rs) while it runs in the background, so
        // it sits under that switch, and turning it on turns that on too (piece 1e).
        let was = s.stay_connected;
        dirty |= with_hint(ui, "notifications.stay_connected_desktop_hint", |ui| widgets::toggle(ui, theme, t(crate::notifications::stay_connected::LABEL), &mut s.stay_connected));
        if s.stay_connected && !was {
            s.background = true;
        }
        widgets::setting_hint(ui, theme, hint, t("notifications.stay_connected_desktop_hint"));
        if dirty {
            state.prefs.settings_dirty = true;
        }
    });

    // ── What notifies you (kept on the server) ──
    widgets::subsection_header(ui, theme, accent, t("notifications.synced_heading"), "");
    let connected = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let mut changed = false;
    widgets::card(ui, theme, |ui| {
        widgets::setting_hint(ui, theme, hint, t("notifications.synced_note"));
        if !connected {
            ui.label(RichText::new(t("notifications.not_connected")).size(theme.font_size_small).color(theme.text_muted()));
        } else if !state.chat.notif_prefs_loaded {
            ui.label(RichText::new(t("notifications.loading")).size(theme.font_size_small).color(theme.text_muted()));
        }
        // Until the server has answered there is nothing true to show or change (synced_frame).
        ui.add_enabled_ui(connected && state.chat.notif_prefs_loaded, |ui| {
            changed |= with_hint(ui, "notifications.kind_dm_hint", |ui| widgets::toggle(ui, theme, t("notifications.kind_dm"), &mut state.chat.notif_dm_enabled));
            widgets::setting_hint(ui, theme, hint, t("notifications.kind_dm_hint"));
            changed |= with_hint(ui, "notifications.kind_mention_hint", |ui| widgets::toggle(ui, theme, t("notifications.kind_mention"), &mut state.chat.notif_mentions_enabled));
            widgets::setting_hint(ui, theme, hint, t("notifications.kind_mention_hint"));
            changed |= with_hint(ui, "notifications.kind_task_hint", |ui| widgets::toggle(ui, theme, t("notifications.kind_task"), &mut state.chat.notif_tasks_enabled));
            widgets::setting_hint(ui, theme, hint, t("notifications.kind_task_hint"));

            // Quiet hours, by the hour (the website's choice too); both ends set, or neither.
            let window = n::quiet::window(state.chat.notif_dnd_start.as_deref(), state.chat.notif_dnd_end.as_deref());
            let mut on = window.is_some();
            if with_hint(ui, "notifications.quiet_hint", |ui| widgets::toggle(ui, theme, t("notifications.quiet"), &mut on)) {
                changed = true;
                if on {
                    state.chat.notif_dnd_start = Some(n::quiet::format_clock(22 * 60));
                    state.chat.notif_dnd_end = Some(n::quiet::format_clock(7 * 60));
                } else {
                    state.chat.notif_dnd_start = None;
                    state.chat.notif_dnd_end = None;
                }
            }
            widgets::setting_hint(ui, theme, hint, t("notifications.quiet_hint"));
            // The operator, 2026-11-01: calls wait during quiet hours unless the person added the
            // caller to the always-allow list, "and we should include that information in the quiet
            // hours gui element": said here, always, in plain words.
            ui.label(RichText::new(t("notifications.quiet_allow_note")).size(theme.font_size_small).color(theme.text_secondary()));
            if let Some((start, end)) = n::quiet::window(state.chat.notif_dnd_start.as_deref(), state.chat.notif_dnd_end.as_deref()) {
                for (label, key, id, value, is_start) in [
                    (t("notifications.quiet_from"), "notifications.quiet_from_hint", "notify_quiet_from", start, true),
                    (t("notifications.quiet_to"), "notifications.quiet_to_hint", "notify_quiet_to", end, false),
                ] {
                    widgets::form_row(ui, theme, label, |ui| {
                        let mut hour = value / 60;
                        let before = hour;
                        egui::ComboBox::from_id_salt(id)
                            .selected_text(n::quiet::format_clock(hour * 60))
                            .show_ui(ui, |ui| {
                                for h in 0..24u16 {
                                    ui.selectable_value(&mut hour, h, n::quiet::format_clock(h * 60)).hint(key);
                                }
                            })
                            .response
                            .hint(key);
                        if hour != before {
                            changed = true;
                            let v = Some(n::quiet::format_clock(hour * 60));
                            if is_start {
                                state.chat.notif_dnd_start = v;
                            } else {
                                state.chat.notif_dnd_end = v;
                            }
                        }
                    });
                }
                // What still comes through quiet hours, read as one list: the people always allowed
                // (rung 3, kept on my devices), then the two exceptions (rung 2, synced).
                draw_allow_list(ui, theme, state);
                changed |= with_hint(ui, "notifications.quiet_friends_hint", |ui| {
                    widgets::toggle(ui, theme, t("notifications.quiet_friends"), &mut state.chat.notif_quiet_friends)
                });
                widgets::setting_hint(ui, theme, hint, t("notifications.quiet_friends_hint"));
                changed |= with_hint(ui, "notifications.quiet_mentions_hint", |ui| {
                    widgets::toggle(ui, theme, t("notifications.quiet_mentions"), &mut state.chat.notif_quiet_mentions)
                });
                widgets::setting_hint(ui, theme, hint, t("notifications.quiet_mentions_hint"));
            }
        });
    });
    if changed && connected {
        send_synced(state);
    }

    // ── Your home (rung 3: the game events, on this computer) ──
    widgets::subsection_header(ui, theme, accent, t("notifications.events_heading"), "");
    widgets::card(ui, theme, |ui| draw_events(ui, theme, state));

    // ── Muted ──
    widgets::subsection_header(ui, theme, accent, t("notifications.muted_heading"), "");
    widgets::card(ui, theme, |ui| draw_muted(ui, theme, state, now));
}

/// The always-allow list (rung 3): everyone on it, each with Remove, or "Nobody yet." Adding is in a
/// conversation's menu (the note above says so).
fn draw_allow_list(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(t("notifications.quiet_allow_heading")).color(theme.text_primary()));
    let people: Vec<String> = state.prefs.settings.notifications.allow_list(&state.profile.profile_public_key).map(|l| l.allowed().map(str::to_string).collect()).unwrap_or_default();
    if people.is_empty() {
        ui.label(RichText::new(t("notifications.quiet_allow_empty")).size(theme.font_size_small).color(theme.text_muted()));
    }
    for key in people {
        let name = crate::engine::dm::dm_display_name(state, &key);
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).color(theme.text_primary()));
            if widgets::Button::secondary(t("notifications.quiet_allow_remove")).hint("notifications.quiet_allow_remove_hint").show(ui, theme) {
                crate::engine::quiet_allow::set(state, &key, false);
            }
        });
    }
}

/// "Your home" (rung 3): a switch per game event the simulation raises, on this computer.
fn draw_events(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let file = n::data::get();
    widgets::setting_hint(ui, theme, hint, t("notifications.events_note"));
    for e in file.game_events.iter().filter(|e| e.built) {
        let mut on = state.prefs.settings.notifications.event_on(file, &e.id);
        if with_hint(ui, e.hint.as_str(), |ui| widgets::toggle(ui, theme, t_dyn(&e.label), &mut on)) {
            state.prefs.settings.notifications.set_event(file, &e.id, on);
            state.prefs.settings_dirty = true;
        }
        widgets::setting_hint(ui, theme, hint, t_dyn(&e.hint));
    }
}

/// The muted list: Mute everything, then each muted server and room, each with Unmute.
fn draw_muted(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, now: i64) {
    let hint = state.prefs.settings.hint_display;
    let mutes = state.prefs.settings.notifications.mutes.clone();
    match mutes.everything_muted(now) {
        Some(until) => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("notifications.muted_everything")).color(theme.text_primary()));
                ui.label(RichText::new(until_words(until)).size(theme.font_size_small).color(theme.text_secondary()));
                if widgets::Button::secondary(t("notifications.unmute")).hint("notifications.unmute_hint").show(ui, theme) {
                    state.prefs.settings.notifications.mutes.unmute_everything();
                    state.prefs.settings_dirty = true;
                }
            });
        }
        None => {
            let menu = ui.menu_button(t("notifications.mute_everything"), |ui| mute_choices(ui));
            menu.response.hint("notifications.mute_everything_hint");
            if let Some(seconds) = menu.inner.flatten() {
                state.prefs.settings.notifications.mutes.mute_everything(now, seconds);
                state.prefs.settings_dirty = true;
            }
        }
    }
    widgets::setting_hint(ui, theme, hint, t("notifications.mute_everything_hint"));

    let live = |m: &std::collections::BTreeMap<String, i64>| -> Vec<(String, i64)> {
        m.iter().filter(|(_, u)| n::mutes::active(**u, now)).map(|(k, u)| (k.clone(), *u)).collect()
    };
    let (servers, rooms, people) = (live(&mutes.servers), live(&mutes.rooms), live(&mutes.people));
    if servers.is_empty() && rooms.is_empty() && people.is_empty() {
        ui.label(RichText::new(t("notifications.muted_none")).size(theme.font_size_small).color(theme.text_muted()));
    }
    for (conversation, until) in people {
        let key = conversation.strip_prefix("dm:").unwrap_or(&conversation);
        let words = tf("notifications.muted_person", &[("name", &crate::engine::dm::dm_display_name(state, key))]);
        ui.horizontal(|ui| {
            ui.label(RichText::new(words).color(theme.text_primary()));
            ui.label(RichText::new(until_words(until)).size(theme.font_size_small).color(theme.text_secondary()));
            if widgets::Button::secondary(t("notifications.unmute")).hint("notifications.unmute_hint").show(ui, theme) {
                state.prefs.settings.notifications.mutes.unmute_person(&conversation);
                state.prefs.settings_dirty = true;
            }
        });
    }
    for (url, until) in servers {
        let name = server_name(state, &url);
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).color(theme.text_primary()));
            ui.label(RichText::new(until_words(until)).size(theme.font_size_small).color(theme.text_secondary()));
            if widgets::Button::secondary(t("notifications.unmute")).hint("notifications.unmute_hint").show(ui, theme) {
                state.prefs.settings.notifications.mutes.unmute_server(&url);
                state.prefs.settings_dirty = true;
            }
        });
    }
    for (key, until) in rooms {
        let (url, room) = key.split_once('|').unwrap_or((key.as_str(), ""));
        let words = tf("notifications.muted_room", &[("room", &room), ("server", &server_name(state, url))]);
        ui.horizontal(|ui| {
            ui.label(RichText::new(words).color(theme.text_primary()));
            ui.label(RichText::new(until_words(until)).size(theme.font_size_small).color(theme.text_secondary()));
            if widgets::Button::secondary(t("notifications.unmute")).hint("notifications.unmute_hint").show(ui, theme) {
                state.prefs.settings.notifications.mutes.unmute_room(url, room);
                state.prefs.settings_dirty = true;
            }
        });
    }
    draw_room_levels(ui, theme, state);
    // The unfinished-software warning bar, muted from its own Mute or from here (2026-11-02).
    ui.separator();
    crate::gui::bottom_strip::mute::settings_row(ui, theme, state);
}

/// The words of a room level: its label, by the data file's `levels`.
pub(crate) fn level_words(level: n::Level) -> &'static str {
    n::data::get().levels.iter().find(|l| l.id == level).map(|l| t_dyn(&l.label)).unwrap_or("")
}

/// The rooms set to something other than mentions (every line, or nothing), each with Back to
/// mentions: a room set to nothing is as quiet as one muted until unmuted, so it is listed here
/// where the mutes are, never left to be found only from its right-click.
fn draw_room_levels(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.prefs.settings.notifications.room_levels.is_empty() {
        return;
    }
    let hint = state.prefs.settings.hint_display;
    ui.separator();
    ui.label(RichText::new(t("notifications.levels_heading")).size(theme.font_size_small).color(theme.text_secondary()).strong());
    let levels: Vec<(String, n::Level)> = state.prefs.settings.notifications.room_levels.iter().map(|(k, l)| (k.clone(), *l)).collect();
    for (key, level) in levels {
        let (url, room) = key.split_once('|').unwrap_or((key.as_str(), ""));
        let words = tf("notifications.room_level_row", &[("room", &room), ("server", &server_name(state, url)), ("level", &level_words(level))]);
        ui.horizontal(|ui| {
            ui.label(RichText::new(words).color(theme.text_primary()));
            if widgets::Button::secondary(t("notifications.level_reset")).hint("notifications.level_reset_hint").show(ui, theme) {
                state.prefs.settings.notifications.set_room_level(url, room, n::Level::Mentions);
                state.prefs.settings_dirty = true;
            }
        });
    }
    widgets::setting_hint(ui, theme, hint, t("notifications.level_reset_hint"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The person's switches are written only once their server has said what it holds
    /// (2026-10-30): before that the app holds only the defaults (every switch on, no quiet
    /// hours), and sending those would undo what the person chose on another device. Every
    /// write from this device goes through `synced_frame` (Settings and the chat's DM cog).
    ///
    /// Seen red 2026-10-30: `synced_frame` built a frame from the defaults before the answer.
    #[test]
    fn nothing_is_written_until_the_server_answered() {
        let mut state = GuiState::default();
        assert!(!state.chat.notif_prefs_loaded);
        assert!(synced_frame(&state).is_none(), "the defaults must never reach the server");
        state.chat.notif_prefs_loaded = true;
        state.chat.notif_mentions_enabled = false;
        state.chat.notif_dnd_start = Some("22:00".into());
        state.chat.notif_dnd_end = Some("07:00".into());
        let frame: serde_json::Value = serde_json::from_str(&synced_frame(&state).expect("loaded: a frame")).unwrap();
        assert_eq!(frame["type"], "update_notification_prefs");
        assert_eq!(frame["mentions"], false);
        assert_eq!(frame["dnd_start"], "22:00");
        // Quiet hours off travel as null, which the relay reads as "clear them".
        state.chat.notif_dnd_start = None;
        state.chat.notif_dnd_end = None;
        let off: serde_json::Value = serde_json::from_str(&synced_frame(&state).unwrap()).unwrap();
        assert!(off.get("dnd_start").is_some_and(|v| v.is_null()), "{off}");
        // The quiet-hours exceptions (rung 2) travel with the rest, so every server holds them.
        // Seen red 2026-10-31 with `quiet_mentions` left out of the frame.
        state.chat.notif_quiet_mentions = true;
        let ex: serde_json::Value = serde_json::from_str(&synced_frame(&state).unwrap()).unwrap();
        assert_eq!((ex["quiet_friends"].as_bool(), ex["quiet_mentions"].as_bool()), (Some(false), Some(true)), "{ex}");
    }
}
