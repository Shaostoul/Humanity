//! THE NOTICES, a place in the chat's list (docs/design/notifications.md section 3; 2026-12-18). The
//! operator, 2026-12-18: "I think the bell should just open chat. Notifications can be a channel in
//! the chat, like the scratch pad and what not. That way things are in predictable locations."
//!
//! So the notices are no longer a panel under a bell: they are a row in the chat's list, just under
//! the scratch pad (both are this device's own, above every server's rooms), named Notices, with the
//! count of the ones not opened yet. Opening it shows the list where a conversation would be: on the
//! Chat page and in the chat box on every other page alike (gui/chat_box.rs), one drawer for both.
//! The button that was the bell opens the chat (gui/chat_box.rs); its pill still counts the notices
//! not opened, so it says when this row has something.
//!
//! - **What a row shows:** the kind, who and where, as a notice's title says it
//!   (`notifications::decide::words` with the person's "What a notice shows"), and when; the
//!   message itself only when that setting shows it (`notifications::list` keeps it only then).
//! - **Seen means it was shown:** every frame the list is drawn marks every entry seen, so opening
//!   it sees them all and a new one arriving while it shows is seen as it arrives (the panel's rule).
//! - **Nothing here is saved:** the list is the run's (`notifications::Runtime::list`). It is not a
//!   server's room, so nothing is fetched or sent for it ([`CHANNEL`] counts as private, chat.rs
//!   `is_private_channel`), and it is never kept as a server's last room (menu/prefs.rs keeps only
//!   rooms the server lists).
//! - **Opening an entry** opens its conversation ([`open_entry`]); from the chat box it opens there,
//!   on the page you are on.
//!
//! The website's twin is the Notices row in its chat's list (web/chat/chat-notify.js).
//!
//! COST: a row a frame in the list; the list itself only while it is open (its entries, at most
//! `notifications::list::KEPT`, laid out in a scroll area). No file, no cache, no repaint asked for.

use super::*;
use crate::gui::GuiPage;
use crate::notifications::{self as n, list::Entry};
use humanity_core::i18n::{t, t_dyn};

/// The open channel's id while the Notices show: a colon, so it can never be a server's room (a
/// relay takes only letters, digits, `-` and `_` in a room's name, src/relay/relay.rs).
pub const CHANNEL: &str = "app:notices";

/// Whether `channel` is the Notices.
pub(crate) fn is(channel: &str) -> bool {
    channel == CHANNEL
}

/// Open the Notices in the chat: the Chat page's centre, or the chat box's.
pub(crate) fn open(state: &mut GuiState) {
    if is(&state.chat.chat_active_channel) {
        return;
    }
    state.chat.chat_active_channel = CHANNEL.to_string();
    state.chat.chat_reply_to = None;
    state.chat.chat_messages.clear();
}

/// The Notices' row in the chat's list, under the scratch pad: its name and, when some are not
/// opened yet, their count in the unread pill (widgets/chat_button.rs, the button's own).
pub(super) fn draw_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let is_active = is(&state.chat.chat_active_channel);
    // A line of the body text tall, as every sidebar row is (chat/channel_row.rs, BUG-243).
    let row_height = super::channel_row::text_row_height(ui, theme);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_height), egui::Sense::click());
    let resp = resp.hint("notifications.channel_hint");
    let unseen = state.updates.notify.list.unseen();
    let words = t("notifications.channel");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_active, crate::gui::widgets::chat_button::notices_by_group(words, state.updates.notify.list.unseen_by_group())));
    if ui.is_rect_visible(rect) {
        // As the scratch pad's row: the open one a wash of its accent with a bar at its edge, hover
        // and rest the shared surfaces. The accent is the theme's own.
        let accent = theme.accent();
        let bg = if is_active {
            crate::gui::theme::translucent(accent, 70)
        } else if resp.hovered() {
            theme.bg_tertiary()
        } else {
            theme.bg_card()
        };
        ui.painter().rect_filled(rect, 0.0, bg);
        if is_active {
            let bar = egui::Rect::from_min_size(rect.min, Vec2::new(theme.row_accent_width, rect.height()));
            ui.painter().rect_filled(bar, 0.0, accent);
        }
        let text_color = if is_active || unseen > 0 { theme.text_primary() } else { theme.text_secondary() };
        ui.painter().text(
            egui::pos2(rect.left() + theme.item_padding + 2.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            words,
            egui::FontId::proportional(theme.body_size),
            text_color,
        );
        if let Some(count) = crate::gui::widgets::chat_button::count_text(unseen) {
            crate::gui::widgets::chat_button::paint_pill(ui.painter(), theme, egui::pos2(rect.right() - theme.item_padding, rect.center().y), &count);
        }
    }
    if resp.clicked() {
        super::phone::room_tapped(ui.ctx()); // a phone closes the rooms list on any tap (the box's too)
        open(state);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// The Chat page's header over the list: its name, as a room's header names the room.
pub(super) fn draw_header(ui: &mut egui::Ui, theme: &Theme) {
    ui.label(RichText::new(t("notifications.channel")).size(theme.font_size_heading).color(theme.text_primary()).strong());
}

/// The list, where a conversation would be (the Chat page's centre, the chat box's): the note that
/// it is kept only for the run, Clear, and the entries, each opening its conversation: the two groups the
/// bell counts apart (from people, from the game; 2026-12-25), each under its heading, newest first.
/// `in_box`: drawn in the chat box, so an entry's conversation opens there.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, in_box: bool) {
    // Seen means it was shown: every frame it draws, so a new one arriving now is seen at once.
    state.updates.notify.list.mark_seen();
    let mut picked: Option<Entry> = None;
    let mut clear = false;
    let show = state.prefs.settings.notifications.show;
    let file = n::data::get();
    Frame::NONE.inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("notifications.list_note")).size(theme.font_size_small).color(theme.text_muted()));
            if !state.updates.notify.list.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::Button::secondary(t("notifications.list_clear")).hint("notifications.list_clear_hint").show(ui, theme) {
                        clear = true;
                    }
                });
            }
        });
        ui.add_space(theme.spacing_xs);
        if state.updates.notify.list.is_empty() {
            ui.label(RichText::new(t("notifications.list_empty")).size(theme.font_size_body).color(theme.text_secondary()));
            return;
        }
        // A finger's flick keeps it scrolling (widgets/fling.rs), as every page's list does.
        let reduce = state.prefs.settings.reduce_motion;
        crate::gui::widgets::fling::vertical(ui, "chat_notices_list", reduce, ScrollArea::vertical().id_salt("chat_notices_list").auto_shrink([false, false]), |ui| {
            for (g, group) in file.groups.iter().enumerate() {
                let mut headed = false;
                for (i, e) in state.updates.notify.list.entries().enumerate().filter(|(_, e)| file.group_of(&e.kind) == g) {
                    if !std::mem::replace(&mut headed, true) {
                        ui.add_space(theme.spacing_sm);
                        widgets::subsection_label(ui, theme, t_dyn(&group.label));
                    }
                    if entry_row(ui, theme, state, file, e, show, i) {
                        picked = Some(e.clone());
                    }
                }
            }
        });
    });
    if clear {
        state.updates.notify.list.clear();
    }
    if let Some(e) = picked {
        open_entry_from(state, &e, in_box);
    }
}

/// One entry: its title (the kind, who and where), the message when kept, and when it came and
/// through which server. True when clicked.
fn entry_row(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, file: &n::data::File, e: &Entry, show: n::Show, i: usize) -> bool {
    let c = e.candidate();
    let (title, _) = n::decide::words(file, &c, show);
    let when = format_timestamp((e.at.max(0) as u64) * 1000);
    let server = server_label(state, &e.server);
    let resp = ui
        .push_id(("notice_entry", i), |ui| {
            Frame::NONE.inner_margin(egui::Margin::symmetric(6, 4)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&title).size(theme.font_size_body).color(theme.text_primary()));
                if show == n::Show::NameAndText {
                    if let Some(text) = e.text.as_deref() {
                        let body = n::decide::clean(text, 120);
                        ui.label(RichText::new(body).size(theme.font_size_small).color(theme.text_secondary()));
                    }
                }
                // A game event (rung 3) came through no server.
                let line = if server.is_empty() { when.clone() } else { format!("{when} \u{00b7} {server}") };
                ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_muted()));
            })
        })
        .inner
        .response;
    let resp = ui.interact(resp.rect, egui::Id::unique(("notice_entry_click", i)), egui::Sense::click()).hint("notifications.entry_hint");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &title));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_stroke(resp.rect, egui::CornerRadius::same(theme.border_radius as u8), theme.hover_stroke(), egui::StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// A server's name for an entry: its saved name, else its address.
fn server_label(state: &GuiState, url: &str) -> String {
    state
        .chat.chat_servers
        .iter()
        .find(|s| norm_server_url(&s.url) == url)
        .map(|s| s.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| url.to_string())
}

/// Open the conversation `e` came from, on the Chat page: a click on a notice of the operating
/// system's (engine/notice_clicks.rs), on a link to one (links/mod.rs), or the base service's tray
/// (base/mod.rs). An entry in the list opens through [`open_entry_from`].
pub(crate) fn open_entry(state: &mut GuiState, e: &Entry) {
    open_entry_from(state, e, false);
}

/// Open the conversation `e` came from: switch to its server when it is another one this device
/// keeps, then the DM, the room, or the shared room's Commons view. A game event opens its page, a
/// Calendar reminder the Calendar on its day, a task the Tasks page. A conversation opens on the
/// Chat page, or, `in_box`, in the chat box where the entry was pressed (it shows the conversation
/// now open), on the page you are on.
pub(crate) fn open_entry_from(state: &mut GuiState, e: &Entry, in_box: bool) {
    // A game event (rung 3) is this device's: its page, or the world.
    if let Some(event) = e.conversation.strip_prefix("game:") {
        let page = n::data::get().game_event(event).and_then(|g| crate::gui::dispatch::page_from_id(&g.opens)).unwrap_or(GuiPage::None);
        if state.shell.active_page != page {
            state.go(page, crate::gui::How::From);
        }
        return;
    }
    // A Calendar reminder (organisations rung 3f) is this device's too: the Calendar on its day,
    // its calendar ticked to show.
    if let Some((cal, day)) = crate::gui::calendar_orgs::reminder_day(&e.conversation) {
        let cal = cal.to_string();
        crate::gui::calendar_orgs::open_day(state, &cal, day);
        return;
    }
    // An organisation's chat is the identity's, on no server (rung 3g): opened wherever I am.
    if let Some(org) = e.conversation.strip_prefix("org:") {
        org_chat::open(state, org);
        return;
    }
    if norm_server_url(&state.servers.server_url) != e.server {
        match state.chat.chat_servers.iter().find(|s| norm_server_url(&s.url) == e.server).map(|s| (s.url.clone(), s.name.clone())) {
            Some((url, name)) => {
                state.switch_to_server(&url, &name);
            }
            None => {
                // A server no longer saved here: its conversation cannot be opened.
                log::info!("notices: {} is no longer a saved server", e.server);
                return;
            }
        }
    }
    // A task (rung 3): the Tasks page on its server, with the task open once the board has it,
    // asked for afresh (the page does not follow the board's live changes).
    if let Some(id) = e.conversation.strip_prefix("task:").and_then(|id| id.parse::<u32>().ok()) {
        state.tools.task_open_id = Some(id);
        if let Some(c) = state.chat.ws_client.as_ref().filter(|c| c.is_connected()) {
            c.send(&serde_json::json!({ "type": "task_list" }).to_string());
        }
        if state.shell.active_page != GuiPage::Tasks {
            state.go(GuiPage::Tasks, crate::gui::How::From);
        }
        return;
    }
    if let Some(peer) = e.conversation.strip_prefix("dm:") {
        open_dm_conversation(state, peer);
    } else if let Some(room) = e.room.as_deref() {
        if state.chat.chat_channels.iter().any(|c| c.id == room) {
            state.chat.chat_active_channel = room.to_string();
            state.chat.chat_reply_to = None;
            state.chat.chat_messages.clear();
            state.chat.history_fetched = false;
            if let Some(c) = state.chat.chat_channels.iter_mut().find(|c| c.id == room) {
                c.unread = false;
            }
        } else {
            open_commons_room(state, room);
        }
    }
    if in_box {
        return;
    }
    if state.shell.active_page != GuiPage::Chat {
        state.go(GuiPage::Chat, crate::gui::How::From);
    }
}

#[cfg(test)]
#[path = "notices_tests.rs"]
mod tests;
