//! The header's notices (rung 2, 2026-10-31, docs/design/notifications.md section 3): the bell
//! with the count of notices not opened yet, and the panel of the last 100 it opens, each entry
//! opening its conversation.
//!
//! - **Where:** an anchored spot just left of the help button (`pages/keymap.rs`
//!   `draw_help_toggle`), so it never moves when the nav row wraps; the nav row reserves its width
//!   (`pages/escape_menu.rs`). On every page that has the header; not in the first-person world
//!   (the in-world banner shows a notice there, widgets/notice_banner.rs) nor on the title screen;
//!   leaving the header shuts the panel ([`keep_to_header`], every frame).
//! - **What a row shows:** the kind, who and where, as a notice's title says it
//!   (`notifications::decide::words` with the person's "What a notice shows"), and when; the
//!   message itself only when that setting shows it (`notifications::list` keeps it only then).
//! - **Seen means the panel was opened:** opening marks every entry seen, and while it stays open
//!   a new one is seen as it arrives.
//! - **Nothing here is saved:** the list is the run's (`notifications::Runtime::list`).
//!
//! The website's twin is the bell in the chat page's header (web/chat/chat-notify.js).

use egui::{Context, RichText};

use crate::gui::layers::{self, Layer};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState};
use humanity_core::i18n::{t, tf};
use crate::notifications::{self as n, list::Entry};

/// The bell is the help button's size, beside it.
pub const BELL_SIZE: f32 = crate::gui::pages::keymap::HELP_TOGGLE_SIZE;
/// The gap between the bell and the help button.
pub const BELL_GAP: f32 = 6.0;
/// How wide the panel is.
const PANEL_WIDTH: f32 = 340.0;

/// Should the bell show: every page with the header, never the world view or the title screen.
fn shows(state: &GuiState) -> bool {
    !matches!(state.shell.active_page, GuiPage::None | GuiPage::Title)
}

/// The bell, and the panel while it is open. Called right after the nav bar.
pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    if !shows(state) {
        state.updates.notify.panel_open = false;
        return;
    }
    let unseen = state.updates.notify.list.unseen();
    // Conversations with something unread: the bell's dot when no notice waits (widgets/notice_bell.rs).
    let chats = crate::gui::bottom_strip::chat_footer::unread_count(state);
    let open = state.updates.notify.panel_open;
    // With the four corners the bell stands on a band of its own at the end of Society's corner
    // (docs/design/navigation-redesign.md 13.12), in the theme's `realm_bell`.
    let band = if crate::gui::pages::menu::corners::on(state) { crate::gui::pages::menu::corners::bell_band(ctx, theme) } else { None };
    // Part of the primary menu (layer 10, gui/layers.rs): drawn on its row, under any popup's shade.
    let area = layers::area(ctx, egui::Id::unique("notice_bell_button"), Layer::Primary)
        // Centred in the top menu's primary row, beside help (navigation rung 2), placed from the
        // screen and its size alone (escape_menu::corner_rect: a finger tall on a phone).
        // With the four corners it stands in the bottom bar, just inside Society's corner (13.1).
        // On the band, the Area is the band's middle, all of it taking the click (corners.rs `band_rect`).
        .fixed_pos(band.map_or_else(|| crate::gui::pages::escape_menu::bell_rect(ctx, theme, state).min, |b| crate::gui::pages::menu::corners::band_rect(&b).min))
        // The Area's own response senses hover only: egui's default for an Area is a click, which
        // made it a nameless Tab stop of its own beside the bell (the top menu's a11y walk).
        .sense(egui::Sense::hover())
        .show(ctx, |ui| {
            let label = widgets::notice_bell::label_with(unseen, chats);
            let size = crate::gui::pages::escape_menu::corner_size(ctx, theme);
            let Some(band) = band else {
                return widgets::notice_bell::notice_bell(ui, theme, size, unseen, chats, open, &label);
            };
            // The band goes under the bell; its edge turns white once the bell says it is hovered.
            let p = ui.painter().with_clip_rect(ctx.content_rect());
            let under = p.add(egui::Shape::Noop);
            let hit = crate::gui::pages::menu::corners::band_rect(&band).size();
            let resp = widgets::notice_bell::notice_bell_on(ui, theme, size, unseen, chats, open, &label, theme.realm_bell(), hit);
            p.set(under, crate::gui::pages::menu::corners::band_shape(theme, &band, theme.realm_bell(), resp.hovered() || open));
            resp
        });
    let anchor = area.response.rect;
    let mut just_opened = false;
    if area.inner.clicked() {
        state.updates.notify.panel_open = !open;
        just_opened = !open;
    }
    if state.updates.notify.panel_open {
        // Seen means the panel was opened; a notice arriving while it is open is seen at once.
        state.updates.notify.list.mark_seen();
        if !draw_panel(ctx, theme, state, anchor, just_opened, chats) {
            state.updates.notify.panel_open = false;
        }
    }
}

/// The panel under the bell. False when it should close (Escape, a click outside it and the bell,
/// an entry opened, or the Chat page). `chats`: how many conversations have something unread, said
/// in a line of its own above the notices (the bell's dot, widgets/notice_bell.rs).
fn draw_panel(ctx: &Context, theme: &Theme, state: &mut GuiState, anchor: egui::Rect, just_opened: bool, chats: usize) -> bool {
    let mut keep_open = true;
    let mut picked: Option<Entry> = None;
    let mut to_chat = false;
    let mut clear = false;
    let show = state.prefs.settings.notifications.show;
    let file = n::data::get();
    // The primary row's drop-down (layer 9, gui/layers.rs): under a popup's shade, which used to
    // be the other way round (it was egui's Foreground, over an open dialog's dimmed screen).
    // Under the bell, or over it where the bell stands at the bottom (the four corners' bottom bar).
    let up = anchor.center().y > ctx.content_rect().center().y;
    let (pivot, at) = if up {
        (egui::Align2::RIGHT_BOTTOM, egui::pos2(anchor.right(), anchor.top() - 4.0))
    } else {
        (egui::Align2::RIGHT_TOP, egui::pos2(anchor.right(), anchor.bottom() + 4.0))
    };
    let area = layers::area(ctx, egui::Id::unique("notice_panel"), Layer::PrimaryDrop)
        .pivot(pivot)
        .fixed_pos(at)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(theme.bg_card()).stroke(egui::Stroke::new(1.0_f32, theme.border())).show(ui, |ui| {
                ui.set_width(PANEL_WIDTH);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("notifications.panel_heading")).size(theme.font_size_body).color(theme.text_primary()).strong());
                    if !state.updates.notify.list.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::Button::secondary(t("notifications.panel_clear")).hint("notifications.panel_clear_hint").show(ui, theme) {
                                clear = true;
                            }
                        });
                    }
                });
                ui.label(RichText::new(t("notifications.panel_note")).size(theme.font_size_small).color(theme.text_muted()));
                ui.add_space(theme.spacing_xs);
                if chats > 0 {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tf("notifications.panel_chats", &[("count", &chats.to_string())])).size(theme.font_size_small).color(theme.text_primary()));
                        if widgets::Button::secondary(t("notifications.panel_chats_open")).hint("notifications.panel_chats_open_hint").show(ui, theme) {
                            to_chat = true;
                        }
                    });
                    ui.add_space(theme.spacing_xs);
                }
                if state.updates.notify.list.is_empty() {
                    ui.label(RichText::new(t("notifications.panel_empty")).size(theme.font_size_small).color(theme.text_secondary()));
                    return;
                }
                egui::ScrollArea::vertical().max_height(360.0).auto_shrink([false, true]).show(ui, |ui| {
                    for (i, e) in state.updates.notify.list.entries().enumerate() {
                        if entry_row(ui, theme, state, file, e, show, i) {
                            picked = Some(e.clone());
                        }
                    }
                });
            });
        });
    if clear {
        state.updates.notify.list.clear();
    }
    if let Some(e) = picked {
        open_entry(state, &e);
        keep_open = false;
    }
    if to_chat {
        state.go(GuiPage::Chat, crate::gui::How::From);
        keep_open = false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }
    // A click outside the panel and the bell closes it; the opening click is on the bell.
    if !just_opened && ctx.input(|i| i.pointer.any_click()) {
        let at = ctx.input(|i| i.pointer.interact_pos());
        if at.is_some_and(|p| !area.response.rect.contains(p) && !anchor.contains(p)) {
            keep_open = false;
        }
    }
    keep_open
}

/// One entry: its title (the kind, who and where), the message when kept, and when it came and
/// through which server. True when clicked.
fn entry_row(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, file: &n::data::File, e: &Entry, show: n::Show, i: usize) -> bool {
    let c = e.candidate();
    let (title, _) = n::decide::words(file, &c, show);
    let when = crate::gui::pages::chat::format_timestamp((e.at.max(0) as u64) * 1000);
    let server = server_label(state, &e.server);
    let resp = ui
        .push_id(("notice_entry", i), |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 4)).show(ui, |ui| {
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
    if resp.hovered() {
        ui.painter().rect_stroke(resp.rect, egui::CornerRadius::same(theme.border_radius as u8), egui::Stroke::new(1.0_f32, theme.accent()), egui::StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// A server's name for an entry: its saved name, else its address.
fn server_label(state: &GuiState, url: &str) -> String {
    let norm = crate::gui::pages::chat::norm_server_url;
    state
        .chat.chat_servers
        .iter()
        .find(|s| norm(&s.url) == url)
        .map(|s| s.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| url.to_string())
}

/// Open the conversation `e` came from: switch to its server when it is another one this device
/// keeps, then the DM, the room, or the shared room's Commons view, on the Chat page. A game event
/// opens its page, a Calendar reminder the Calendar on its day.
pub(crate) fn open_entry(state: &mut GuiState, e: &Entry) {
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
        crate::gui::pages::chat::org_chat::open(state, org);
        return;
    }
    let norm = crate::gui::pages::chat::norm_server_url;
    if norm(&state.servers.server_url) != e.server {
        match state.chat.chat_servers.iter().find(|s| norm(&s.url) == e.server).map(|s| (s.url.clone(), s.name.clone())) {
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
        crate::gui::pages::chat::open_dm_conversation(state, peer);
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
            crate::gui::pages::chat::open_commons_room(state, room);
        }
    }
    if state.shell.active_page != GuiPage::Chat {
        state.go(GuiPage::Chat, crate::gui::How::From);
    }
}

/// Every frame, whether the header is drawn or not (`engine/notify.rs` `pump`): the panel closes
/// on a page without the header (the world view, the title screen), so it is not still open when
/// the person comes back to a page (rung 2 part 1's leftover: the close ran only inside `draw`,
/// which those pages never call).
pub(crate) fn keep_to_header(state: &mut GuiState) {
    if !shows(state) {
        state.updates.notify.panel_open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The panel open when the person goes into the world is shut when they come back. Seen red
    /// 2026-10-31 with `keep_to_header` doing nothing (the page check only inside `draw`): the
    /// panel came back open over the page.
    #[test]
    fn the_panel_does_not_outlive_the_header() {
        let mut g = GuiState::default();
        g.shell.active_page = GuiPage::Chat;
        g.updates.notify.panel_open = true;
        keep_to_header(&mut g);
        assert!(g.updates.notify.panel_open, "a page with the header keeps it open");
        g.shell.active_page = GuiPage::None;
        keep_to_header(&mut g);
        g.shell.active_page = GuiPage::Chat;
        assert!(!g.updates.notify.panel_open, "the world view shut it");
    }
}
