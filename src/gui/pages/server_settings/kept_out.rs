//! Server settings > Muted and banned (2026-12-25): who can't write here, who can't come in and who can't come aboard,
//! each with a press that gives it back. Taking it away is done on the person's own page (members.rs).

use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::{t, tf};

use super::members;
use crate::gui::areas::servers::StatusLine;
use crate::gui::pages::chat::person_color;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, emoji, Button};
use crate::gui::GuiState;

/// Somebody in one of the lists.
struct Out {
    /// Each of their devices has a key of its own, and each was taken out by itself.
    keys: Vec<String>,
    name: String,
    since: i64,
    /// Why, where somebody wrote it down.
    why: String,
}

/// One row for each person: the devices that go by one name are one of them.
fn people(all: impl Iterator<Item = (String, String, i64, String)>) -> Vec<Out> {
    let mut out: Vec<Out> = Vec::new();
    for (key, name, since, why) in all {
        let name = name.trim().to_string();
        match out.iter_mut().find(|o| !name.is_empty() && o.name.to_lowercase() == name.to_lowercase()) {
            Some(same) => same.keys.push(key),
            None => out.push(Out { keys: vec![key], name, since, why }),
        }
    }
    out
}

/// What one of the lists says, by its keys, and the message that takes somebody off it.
struct Words {
    title: &'static str,
    about: &'static str,
    nobody: &'static str,
    since: &'static str,
    back: &'static str,
    hint: &'static str,
    asked: &'static str,
    message: &'static str,
}

const MUTED: Words = Words {
    title: "server_settings.kept_out.muted",
    about: "server_settings.kept_out.muted_about",
    nobody: "server_settings.kept_out.muted_nobody",
    since: "server_settings.kept_out.since",
    back: "server_settings.kept_out.unmute",
    hint: "server_settings.kept_out.unmute_hint",
    asked: "server_settings.kept_out.unmuted",
    message: "unmute",
};
const BANNED: Words = Words {
    title: "server_settings.kept_out.banned",
    about: "server_settings.kept_out.banned_about",
    nobody: "server_settings.kept_out.banned_nobody",
    since: "server_settings.kept_out.since",
    back: "server_settings.kept_out.unban",
    hint: "server_settings.kept_out.unban_hint",
    asked: "server_settings.kept_out.unbanned",
    message: "unban",
};
const GAME: Words = Words {
    title: "server_settings.kept_out.game",
    about: "server_settings.kept_out.game_about",
    nobody: "server_settings.kept_out.game_nobody",
    since: "server_settings.kept_out.since",
    back: "server_settings.kept_out.game_back",
    hint: "server_settings.kept_out.game_back_hint",
    asked: "server_settings.members.plays_again",
    message: "game_unban",
};

pub(super) fn draw_muted(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    super::ask_who_is_muted(state);
    let all = people(state.chat.chat_muted_users.iter().map(|m| (m.public_key.clone(), m.name.clone(), m.muted_at, String::new())));
    list(ui, theme, state, &MUTED, all);
}

pub(super) fn draw_banned(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    super::ask_who_is_banned(state);
    let all = people(state.chat.chat_banned_users.iter().map(|b| (b.public_key.clone(), b.name.clone(), b.banned_at, String::new())));
    list(ui, theme, state, &BANNED, all);
}

pub(super) fn draw_game(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    super::ask_who_is_out_of_the_game(state);
    let all = people(state.servers.game_bans.iter().map(|b| (b.public_key.clone(), b.name.clone(), b.banned_at, b.reason.clone())));
    list(ui, theme, state, &GAME, all);
}

/// The day of `ms`, as people write it: "25 December 2026".
fn day(ms: i64) -> String {
    crate::gui::pages::money::day_words(humanity_core::text::prefix(&super::format_ban_date(ms), 10))
}

/// One list: a row for each, on two grounds in turn, with their picture, their name, since when and why, and the way back.
fn list(ui: &mut Ui, theme: &Theme, state: &mut GuiState, says: &Words, all: Vec<Out>) {
    widgets::subsection_label(ui, theme, t(says.title));
    widgets::body_hint(ui, theme, t(says.about));
    ui.add_space(theme.spacing_sm);
    if all.is_empty() {
        widgets::body_hint(ui, theme, t(says.nobody));
        return;
    }
    let mut back = None;
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, who) in all.iter().enumerate() {
        let ground = if i % 2 == 0 { theme.list_row_bg() } else { theme.list_row_alt_bg() };
        // Somebody muted or banned before the server kept the name with it.
        let name = if who.name.is_empty() { t("server_settings.kept_out.no_name") } else { who.name.as_str() };
        egui::Frame::NONE.fill(ground).inner_margin(theme.spacing_sm).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(theme.spacing_sm);
                let hue = person_color::hue_of_key(&who.keys[0]);
                let side = theme.font_size_body + theme.font_size_small + theme.spacing_xs;
                let (at, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                members::picture(ui, theme, at, hue, name);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let ink = hue.map_or(theme.text_primary(), |h| theme.people().name(h));
                    ui.add(emoji::Label::new(RichText::new(name).size(theme.font_size_body).color(ink)).truncate());
                    let since = if who.since > 0 { tf(says.since, &[("when", &day(who.since))]) } else { String::new() };
                    ui.label(RichText::new(since).size(theme.font_size_small).color(theme.text_secondary()));
                    if !who.why.trim().is_empty() {
                        ui.add(emoji::Label::new(RichText::new(who.why.trim()).size(theme.font_size_small).color(theme.text_secondary())).truncate());
                    }
                });
                if ui.push_id(&who.keys[0], |ui| Button::secondary(t(says.back)).hint_dyn(says.hint).show(ui, theme)).inner {
                    back = Some((who.keys.clone(), name.to_string()));
                }
            });
        });
    }
    let Some((keys, name)) = back else { return };
    let client = state.chat.ws_client.as_ref().filter(|c| c.is_connected());
    state.servers.server_settings_status = if let Some(client) = client {
        for key in keys {
            client.send(&serde_json::json!({ "type": says.message, "target": key }).to_string());
        }
        StatusLine::done(tf(says.asked, &[("name", &name)]))
    } else {
        StatusLine::problem(t("server_settings.channels.offline"))
    };
}

#[cfg(test)]
#[path = "kept_out_tests.rs"]
mod tests;
