//! The chat's search dialog (2026-12-08, gap C12 of docs/design/mobile-pilot.md; it replaced the
//! room-only server search that lived in `modals.rs`).
//!
//! Three places to look, chosen by tabs:
//! * **This conversation** and **All my private conversations**: searched on this device only, by
//!   `local_search.rs`, which reads what the app already holds unlocked and sends nothing. The
//!   dialog says so in words, and says when the key is locked or the messages are not open yet.
//! * **This room, on its server**: only in a room (never a direct message, a group or the scratch
//!   pad, whose words the server must never see), and only when its button is pressed: the old
//!   `search` request, behind the recovery phrase guard (step F), with a line saying the server
//!   sees the words. Everything that reaches the network is in [`ask_server`], nowhere else here.
//!
//! A result shows its conversation, who wrote it, when, and its words around what was found with
//! the found words marked (`widgets::marked_text`); choosing it opens the conversation at that
//! message (`local_search::open`, the row scrolled to and outlined by `local_search::mark_row`).
//! Web twin: web/chat/chat-local-search.js and the search bar in chat-ui.js.

use std::time::Instant;

use egui::{RichText, ScrollArea};
use humanity_core::i18n::{t, tf, tn};

use super::local_search::{self, Blocked, Hit, Scope};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, hint::Hint};
use crate::gui::GuiState;

/// The widest the dialog grows; on a phone it is the screen's width.
const WIDEST: f32 = 560.0;
/// How long the results list may be before it scrolls, at most.
const LIST_TALLEST: f32 = 380.0;

/// Is the conversation open now a room on a server (not private: a direct message, a group or the
/// scratch pad)? Only a room's history may be asked of its server.
pub(crate) fn in_room(channel: &str) -> bool {
    !super::is_private_channel(channel)
}

/// Draw the dialog while it is open, and forget its search once it closed.
pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    if !state.chat.chat_search_open {
        if state.chat.chat_local_search.was_open {
            state.chat.chat_local_search.close();
            state.chat.chat_search_results.clear();
        }
        return;
    }
    let opening = !state.chat.chat_local_search.was_open;
    if opening {
        // Each time it opens: the conversation open now, and never a room search left chosen.
        state.chat.chat_local_search.scope = Scope::Here;
        state.chat.chat_local_search.was_open = true;
    }
    // A step of the local search, before drawing, so the results drawn are this frame's.
    let words = state.chat.chat_search_query.clone();
    if local_search::tick(state, &words, local_search::SLICE, Instant::now()) {
        ctx.request_repaint();
    }

    let room = widgets::dialog::body_room(ctx, theme);
    let width = room.x.min(WIDEST);
    let mut open = true;
    let mut chosen: Option<Hit> = None;
    let mut jump_room: Option<String> = None;
    widgets::dialog(ctx, theme, "chat_search_dialog", t("chat_find.title"), &mut open, |ui| {
        ui.set_width(width);
        let channel = state.chat.chat_active_channel.clone();
        let box_resp = ui.add(
            egui::TextEdit::singleline(&mut state.chat.chat_search_query)
                .desired_width(width)
                .hint_text(t("chat_find.placeholder")),
        ).hint("chat_find.box_hint");
        if opening {
            box_resp.request_focus();
        }
        ui.add_space(theme.spacing_sm);
        scope_tabs(ui, theme, state, in_room(&channel));
        ui.add_space(theme.spacing_xs);
        let scope = state.chat.chat_local_search.scope;
        if scope == Scope::Server {
            let enter = box_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            server_part(ui, theme, state, enter, &mut jump_room);
        } else {
            local_part(ui, theme, state, &channel, &mut chosen);
        }
    });
    if let Some(hit) = chosen {
        local_search::open(state, &hit, Instant::now());
    }
    if let Some(ch) = jump_room {
        state.chat.chat_active_channel = ch;
        state.chat.chat_search_open = false;
    }
    if !open {
        state.chat.chat_search_open = false;
    }
}

/// The three tabs (the server's only in a room) and the accents choice.
fn scope_tabs(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, room: bool) {
    let ls = &mut state.chat.chat_local_search;
    if !room && ls.scope == Scope::Server {
        ls.scope = Scope::Here;
    }
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::tab(t("chat_find.scope_here"), ls.scope == Scope::Here).hint("chat_find.scope_here_hint").show(ui, theme) {
            ls.scope = Scope::Here;
        }
        if widgets::Button::tab(t("chat_find.scope_private"), ls.scope == Scope::Private).hint("chat_find.scope_private_hint").show(ui, theme) {
            ls.scope = Scope::Private;
        }
        if room && widgets::Button::tab(t("chat_find.scope_server"), ls.scope == Scope::Server).hint("chat_find.scope_server_hint").show(ui, theme) {
            ls.scope = Scope::Server;
        }
    });
    if ls.scope != Scope::Server {
        ui.checkbox(&mut ls.keep_accents, t("chat_find.accents")).hint("chat_find.accents_hint");
    }
}

/// A plain line in the small muted style.
fn note(ui: &mut egui::Ui, theme: &Theme, words: &str) {
    ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
}

/// This device's search: where it looked, how far it got, and its results.
fn local_part(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, channel: &str, chosen: &mut Option<Hit>) {
    let ls = &state.chat.chat_local_search;
    note(ui, theme, t("chat_find.local_note"));
    if ls.scope == Scope::Private {
        note(ui, theme, t("chat_find.groups_note"));
    }
    ui.add_space(theme.spacing_sm);
    ui.separator();
    if local_search::reads_store(ls.scope, channel) {
        match local_search::blocked(state) {
            Some(Blocked::Locked) => return note(ui, theme, t("chat_find.locked")),
            Some(Blocked::NotOpen) => return note(ui, theme, t("chat_find.not_open")),
            None => {}
        }
    }
    if state.chat.chat_search_query.trim().is_empty() {
        return note(ui, theme, t("chat_find.type_first"));
    }
    let hits = ls.hits();
    let total = ls.total();
    let status = if ls.searching() {
        tn("chat_find.searching", total as i64, &[])
    } else if total == 0 {
        t("chat_find.nothing").to_string()
    } else if total > hits.len() {
        tf("chat_find.capped", &[("n", &total), ("shown", &hits.len())])
    } else {
        tn("chat_find.found", total as i64, &[])
    };
    note(ui, theme, &status);
    ui.add_space(theme.spacing_xs);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the list going (widgets/fling.rs)
    widgets::fling::vertical(ui, "chat_find_results", reduce, ScrollArea::vertical().max_height(LIST_TALLEST).auto_shrink([false, true]), |ui| {
        for hit in hits {
            if result_card(ui, theme, state, hit) {
                *chosen = Some(hit.clone());
            }
            ui.add_space(theme.spacing_xs);
        }
    });
}

/// Who wrote what was found, their name in their own colour (person_color.rs).
fn from_line(theme: &Theme, key: &str, name: &str) -> egui::text::LayoutJob {
    let ink = theme.text_secondary();
    let own = super::person_color::hue_of_key(key).map_or(ink, |h| theme.people().name(h));
    super::person_color::sentence("chat_find.from", name, &[], theme.font_size_small, own, ink)
}

/// One result: its conversation, who wrote it and when, and its words with the found ones marked.
/// True when it is chosen.
fn result_card(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, hit: &Hit) -> bool {
    let place = local_search::place_name(state, &hit.place);
    let when = super::format_date_minute(hit.ts_ms);
    let from = tf("chat_find.from", &[("name", &hit.sender_name)]);
    let resp = widgets::card_clickable(ui, theme, |ui| {
        ui.style_mut().interaction.selectable_labels = false; // a press anywhere on the card chooses it
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            widgets::emoji::label(ui, RichText::new(&place).size(theme.font_size_small).color(theme.accent()).strong());
            widgets::emoji::label(ui, from_line(theme, &hit.sender_key, &hit.sender_name));
            ui.label(RichText::new(&when).size(theme.font_size_small).color(theme.text_muted()));
        });
        widgets::marked_text::marked_text(ui, theme, &hit.snippet.text, &hit.snippet.marks, theme.font_size_body, theme.text_secondary());
    }).hint("chat_find.result_hint");
    let words = humanity_core::i18n::tf("common.label_value", &[("label", &humanity_core::i18n::clauses(&[&place, &from, &when])), ("value", &hit.snippet.text)]);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words));
    resp.clicked()
}

/// A room's search on its server: the line that says the server sees the words, the button, and
/// what the server sent back.
fn server_part(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, enter: bool, jump_room: &mut Option<String>) {
    note(ui, theme, t("chat_find.server_note"));
    ui.add_space(theme.spacing_xs);
    let can_ask = state.chat.chat_search_query.trim().chars().count() >= 2;
    let pressed = ui.add_enabled_ui(can_ask, |ui| widgets::Button::primary(t("chat_find.ask_server")).hint("chat_find.ask_server_hint").show(ui, theme)).inner;
    if can_ask && (pressed || enter) {
        ask_server(state);
    }
    ui.add_space(theme.spacing_sm);
    ui.separator();
    if state.chat.chat_search_results.is_empty() {
        return note(ui, theme, t("chat_find.server_none"));
    }
    note(ui, theme, &tn("chat_find.server_results", state.chat.chat_search_results.len() as i64, &[]));
    ui.add_space(theme.spacing_xs);
    let reduce = state.prefs.settings.reduce_motion;
    widgets::fling::vertical(ui, "chat_find_server_results", reduce, ScrollArea::vertical().max_height(LIST_TALLEST).auto_shrink([false, true]), |ui| {
        for r in &state.chat.chat_search_results {
            let resp = widgets::card_clickable(ui, theme, |ui| {
                ui.style_mut().interaction.selectable_labels = false;
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("#{}", r.channel)).size(theme.font_size_small).color(theme.accent()).strong());
                    widgets::emoji::label(ui, from_line(theme, &r.sender_key, &r.sender_name));
                    ui.label(RichText::new(super::format_date_minute(r.timestamp_ms)).size(theme.font_size_small).color(theme.text_muted()));
                });
                widgets::emoji::label(ui, RichText::new(&r.content).size(theme.font_size_body).color(theme.text_secondary()));
            }).hint("chat_find.server_result_hint");
            if resp.clicked() {
                *jump_room = Some(r.channel.clone());
            }
            ui.add_space(theme.spacing_xs);
        }
    });
}

/// THE ONLY PLACE THE DIALOG REACHES THE NETWORK: a room's search, asked of its server when its
/// button is pressed, never in a private conversation (`in_room`), and stopped by the recovery
/// phrase guard (step F) when the words are the person's phrase.
pub(crate) fn ask_server(state: &mut GuiState) {
    if !in_room(&state.chat.chat_active_channel) {
        return;
    }
    let query = state.chat.chat_search_query.trim().to_string();
    if crate::engine::warnings::guard_stops(state, &[&query]) {
        return;
    }
    if let Some(client) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
        client.send(&serde_json::json!({ "type": "search", "query": query, "limit": 50 }).to_string());
        state.chat.chat_search_results.clear();
    }
}

