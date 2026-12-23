//! The phone's ONE header row over the open conversation (2026-11-27; docs/design/chat-layout.md,
//! "The phone layout", target 1). The operator's phone screenshots of 2026-11-23 showed the server
//! strip, a row holding only the Rooms button, and the room's own header stacked above the
//! messages under the top menu's two rows, about a quarter of his screen. On a phone the three
//! fold into one row a finger tall:
//!
//! ```text
//! [<]  united-humanity.us / # general        [:]
//!      Talk about anything here: intro...
//! ```
//!
//! - **The Rooms arrow** opens the rooms list (chat/phone.rs), as the Rooms button did.
//! - **The title**: the server (the server strip's name for it, else its host, after the strip's
//!   connection dot) and the room as one line, cut short with an ellipsis, and the room's
//!   description under it in the small style, one line, cut short. A tap on it opens About this
//!   room ([`draw_room_info`]), which holds the whole description. With the keyboard up the
//!   description steps aside and the title has the row to itself (target 5).
//! - **The menu** holds what the folded rows held: Copy link, Switch server (the server strip's own
//!   list, `server_strip::draw_folded`), About this room, and the room's notification setting (Mute
//!   room and Notify me about, chat/mute_menu.rs, as the room row's right-click menu). A direct
//!   message's menu holds its Report, Block and Mute conversation; a group's, Copy invite.
//!
//! A desktop keeps its room header as it is (chat.rs `draw_channel_header`), and draws no server
//! strip on Chat (2026-12-19: the rooms list names the server, pages/server_strip.rs). Colours are theme tokens; the arrow and the dots are painted
//! (widgets/icons.rs), not glyphs; every word is by key with its hint. The menu is egui's drop-down
//! (gui/layers.rs: egui's own, in Foreground) and About this room a page window
//! (`layers::window`, layer 40). Whether About this room is open lives in egui's memory for the run.

use egui::{Id, Rect, Sense, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;

use super::phone::note_drawn;

/// The room menu's drop-down, by id.
const MENU_ID: &str = "chat_phone_room_menu_list";
/// About this room, open, in egui's memory; and its window's id.
const INFO_OPEN_ID: &str = "chat_phone_room_info_open";
const INFO_WINDOW_ID: &str = "chat_phone_room_info";

/// What the header was asked this frame.
#[derive(Default)]
pub(super) struct Asked {
    /// The Rooms arrow was pressed.
    pub rooms: bool,
    /// The People button was pressed (chat/people.rs, 2026-11-30).
    pub people: bool,
    /// Switch server was chosen: the strip's list opens under this rectangle (the menu button).
    pub switch_at: Option<Rect>,
}

/// What kind of conversation is open, for the title's words and the menu's items.
enum Open {
    /// A room the server lists: its address can be copied, it has a description and a setting.
    Room { id: String, desc: String },
    /// A room of this device only (the scratch pad), or one the server no longer lists.
    Unlisted { id: String },
    /// The Notices, this device's list (chat/notices.rs): no room to describe, nothing to set.
    Notices,
    Dm { key: String, name: String },
    Group { id: String, name: String, status: String },
    /// An organisation's chat (rung 3g, chat/org_chat.rs).
    Org { id: String, name: String },
    /// A room two or more of my servers bridge: its carriers signed in, and what it is about, from
    /// their lists (`commons_description`, BUG-565).
    Commons { room: String, carriers: String, desc: String },
}

fn open_of(state: &GuiState) -> Open {
    let ac = state.chat.chat_active_channel.clone();
    if super::notices::is(&ac) {
        return Open::Notices;
    }
    if let Some(key) = ac.strip_prefix("dm:") {
        let name = state
            .chat.chat_dms
            .iter()
            .find(|d| d.user_key == key)
            .map(|d| d.user_name.clone())
            .unwrap_or_else(|| crate::engine::dm::dm_display_name(state, key));
        return Open::Dm { key: key.to_string(), name };
    }
    if let Some(org) = super::org_chat::org_of(&ac) {
        let name = state.chat.orgs_page.folded(org).map(|st| st.name.clone()).unwrap_or_default();
        return Open::Org { id: org.to_string(), name };
    }
    if let Some(gid) = ac.strip_prefix("p2pgroup:") {
        let name = state.chat.p2p_groups.iter().find(|g| g.group_id == gid).map(|g| g.name.clone()).unwrap_or_else(|| gid.to_string());
        return Open::Group { id: gid.to_string(), name, status: state.chat.p2p_group_invite_status.clone() };
    }
    if let Some(room) = super::commons_room_of(&ac) {
        let room = room.to_string();
        // The room's carriers signed in, as the desktop header names them (chat/commons.rs).
        let linked = super::commons_carriers(state, &room);
        let mut names: Vec<String> = Vec::new();
        if linked.active && state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected()) {
            names.push(super::server_display_name(&state.servers.server_url));
        }
        for &i in &linked.parked {
            if state.chat.connections[i].identified {
                names.push(super::server_display_name(&state.chat.connections[i].url));
            }
        }
        let desc = super::commons_description(state, &room);
        return Open::Commons { room, carriers: names.join(" + "), desc };
    }
    match state.chat.chat_channels.iter().find(|c| c.id == ac) {
        Some(c) => Open::Room { id: ac.clone(), desc: c.description.clone() },
        None => Open::Unlisted { id: ac },
    }
}

/// The title's two lines.
struct TitleWords {
    /// "server / # room", or the conversation's own name.
    line: String,
    /// Where the room's part starts in `line`; the server's part before it is drawn muted.
    room_at: usize,
    /// The room's own ink (a direct message's, a group's), else the main ink.
    ink: egui::Color32,
    /// The line under it: the description, "end-to-end encrypted", the Commons' carriers.
    desc: String,
    /// The title opens About this room (a room has one; a conversation does not).
    has_info: bool,
}

fn title_words(theme: &Theme, state: &GuiState, open: &Open) -> TitleWords {
    let server = crate::gui::pages::server_strip::short_label(state);
    let with_server = |room: String| {
        let line = format!("{server} / {room}");
        (line.len() - room.len(), line)
    };
    match open {
        Open::Room { id, desc } => {
            let (room_at, line) = with_server(format!("# {id}"));
            TitleWords { line, room_at, ink: theme.text_primary(), desc: desc.clone(), has_info: true }
        }
        Open::Unlisted { id } => TitleWords { line: format!("# {id}"), room_at: 0, ink: theme.text_primary(), desc: String::new(), has_info: true },
        Open::Notices => TitleWords { line: t("notifications.channel").to_string(), room_at: 0, ink: theme.text_primary(), desc: String::new(), has_info: false },
        Open::Dm { name, .. } => TitleWords { line: tf("chat.phone.dm_title", &[("name", name)]), room_at: 0, ink: theme.dm_accent(), desc: String::new(), has_info: false },
        Open::Group { name, status, .. } => {
            let desc = if status.is_empty() { t("chat.phone.encrypted").to_string() } else { format!("{}  {status}", t("chat.phone.encrypted")) };
            TitleWords { line: name.clone(), room_at: 0, ink: theme.group_accent(), desc, has_info: false }
        }
        Open::Org { name, .. } => TitleWords { line: name.clone(), room_at: 0, ink: theme.group_accent(), desc: t("chat.org_sealed").to_string(), has_info: false },
        // The line under a Commons room's name is what the room is about, as a server's room has;
        // a room no carrier describes names its carriers there instead. About this room holds both
        // (BUG-565: before, the line and About both held only the carriers).
        Open::Commons { room, carriers, desc } => TitleWords {
            line: format!("# {room}"),
            room_at: 0,
            ink: theme.text_primary(),
            desc: if desc.is_empty() { tf("chat.phone.commons", &[("servers", carriers)]) } else { desc.clone() },
            has_info: true,
        },
    }
}

/// Draw the header row (a panel across the top of the page). `keyboard`: the on-screen keyboard is
/// up, so the description steps aside.
pub(super) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, keyboard: bool) -> Asked {
    let mut asked = Asked::default();
    let open = open_of(state);
    let words = title_words(theme, state, &open);
    let panel = ctx.root_ui(|root| egui::Panel::top("chat_phone_header")
        .frame(egui::Frame::NONE.fill(theme.bg_sidebar_dark()).inner_margin(egui::Margin::same(theme.spacing_xs as i8)))
        .resizable(false)
        .show(root, |ui| {
            let side = theme.touch_target;
            let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), side), Sense::hover());
            let gap = theme.spacing_xs;
            let rooms_r = Rect::from_min_size(row.min, Vec2::splat(side));
            let menu_r = Rect::from_min_size(egui::pos2(row.right() - side, row.top()), Vec2::splat(side));
            let people_r = Rect::from_min_size(egui::pos2(menu_r.left() - gap - side, row.top()), Vec2::splat(side));
            let title_r = Rect::from_min_max(egui::pos2(rooms_r.right() + gap, row.top()), egui::pos2(people_r.left() - gap, row.bottom()));

            // The Rooms arrow.
            let rooms = square_button(ui, theme, rooms_r, "chat_phone_rooms", t("chat.phone.rooms"), "chat.phone.rooms_hint");
            widgets::icons::paint_arrow_left(ui.painter(), rooms_r.shrink(side * 0.22), theme.text_primary());
            note_drawn(ui.ctx(), "rooms", rooms_r);
            if rooms.clicked() {
                asked.rooms = true;
            }

            // The title: the server and the room, the description under it.
            let title = ui.interact(title_r, Id::unique("chat_phone_title"), Sense::click());
            title.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words.line.clone()));
            if title.hovered() || title.has_focus() {
                ui.painter().rect_filled(title_r, theme.border_radius, theme.bg_secondary());
            }
            paint_title(ui, theme, state, title_r, &words, keyboard);
            widgets::focus_ring(ui, theme, &title);
            note_drawn(ui.ctx(), "title", title_r);
            if title.hint("chat.phone.title_hint").clicked() && words.has_info {
                ui.ctx().data_mut(|d| d.insert_temp(Id::unique(INFO_OPEN_ID), true));
            }

            // The People button: who is here, friends, the server's members, and My code.
            let people = square_button(ui, theme, people_r, "chat_phone_people", t("chat.phone.people"), "chat.phone.people_hint");
            widgets::icons::paint_person(ui.painter(), people_r.shrink(side * 0.24), theme.text_primary());
            note_drawn(ui.ctx(), "people", people_r);
            if people.clicked() {
                asked.people = true;
            }

            // The menu.
            let menu = square_button(ui, theme, menu_r, "chat_phone_room_menu", t("chat.phone.menu"), "chat.phone.menu_hint");
            widgets::icons::paint_dots_vertical(ui.painter(), menu_r.shrink(side * 0.25), theme.text_primary());
            note_drawn(ui.ctx(), "room_menu", menu_r);
            let list = Id::unique(MENU_ID);
            // A long menu (a room's notification setting) scrolls inside the room under the row.
            let room_under = ui.ctx().content_rect().bottom() - menu_r.bottom() - 2.0 * theme.spacing_md;
            widgets::drop_down::drop_down(&menu, list, false, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_min_width(240.0);
                egui::ScrollArea::vertical().max_height(room_under.max(2.0 * side)).show(ui, |ui| {
                    if menu_items(ui, theme, state, &open) {
                        asked.switch_at = Some(menu_r);
                    }
                });
            });
        }));
    note_drawn(ctx, "header", panel.response.rect);
    asked
}

/// A square control a finger wide at `rect`, its hover ground painted; `name` is what a screen
/// reader says for it, `hint` the key of its plain-language hint.
fn square_button(ui: &mut egui::Ui, theme: &Theme, rect: Rect, id: &str, name: &str, hint: &'static str) -> egui::Response {
    let resp = ui.interact(rect, Id::unique(id), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let resp = resp.called(name).hint(hint);
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(rect, theme.border_radius, theme.bg_tertiary());
    }
    widgets::focus_ring(ui, theme, &resp);
    resp
}

/// The title's lines inside `rect`: the connection dot and the line, the description under it
/// (not with the keyboard up), each one line cut short with an ellipsis, centred as a block.
fn paint_title(ui: &egui::Ui, theme: &Theme, state: &GuiState, rect: Rect, words: &TitleWords, keyboard: bool) {
    let dot_r = 4.0;
    let dot_w = 2.0 * dot_r + theme.spacing_sm;
    let line_w = (rect.width() - dot_w).max(1.0);
    let body = egui::FontId::proportional(theme.font_size_body);
    let small = egui::FontId::proportional(theme.font_size_small);
    let one_line = |width: f32| egui::text::TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };

    let mut job = egui::text::LayoutJob::default();
    job.wrap = one_line(line_w);
    let (server_part, room_part) = words.line.split_at(words.room_at.min(words.line.len()));
    if !server_part.is_empty() {
        job.append(server_part, 0.0, egui::TextFormat { font_id: body.clone(), color: theme.text_secondary(), ..Default::default() });
    }
    job.append(room_part, 0.0, egui::TextFormat { font_id: body, color: words.ink, ..Default::default() });
    let line = ui.fonts_mut(|f| f.layout_job(job));

    let desc = (!keyboard && !words.desc.is_empty()).then(|| {
        let mut job = egui::text::LayoutJob::single_section(words.desc.clone(), egui::TextFormat { font_id: small, color: theme.text_muted(), ..Default::default() });
        job.wrap = one_line(rect.width());
        ui.fonts_mut(|f| f.layout_job(job))
    });
    let block_h = line.size().y + desc.as_ref().map_or(0.0, |d| d.size().y);
    let top = rect.center().y - block_h / 2.0;
    let painter = ui.painter().with_clip_rect(rect);
    // The connection dot: green while this server's connection is up (the server strip's dot).
    let up = state.chat.ws_client.as_ref().is_some_and(|c| c.is_connected());
    let dot_c = if up { theme.success() } else { theme.text_muted() };
    painter.circle_filled(egui::pos2(rect.left() + dot_r, top + line.size().y / 2.0), dot_r, dot_c);
    let line_h = line.size().y;
    painter.galley(egui::pos2(rect.left() + dot_w, top), line, theme.text_primary());
    if let Some(d) = desc {
        painter.galley(egui::pos2(rect.left(), top + line_h), d, theme.text_muted());
    }
}

/// The room menu's items for what is open. True when Switch server was chosen.
fn menu_items(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, open: &Open) -> bool {
    let mut switch = false;
    let mut switch_item = |ui: &mut egui::Ui| {
        if ui.button(t("chat.phone.switch_server")).hint("chat.phone.switch_server_hint").clicked() {
            switch = true;
        }
    };
    let info_item = |ui: &mut egui::Ui| {
        if ui.button(t("chat.phone.room_info")).hint("chat.phone.room_info_hint").clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(Id::unique(INFO_OPEN_ID), true));
        }
    };
    match open {
        Open::Room { id, .. } => {
            let server = state.active_server();
            super::channel_link::copy_link_item(ui, state, &server, id);
            switch_item(ui);
            info_item(ui);
            ui.separator();
            super::mute_menu::room_items(ui, theme, state, &server, id);
            ui.separator();
            super::mute_menu::level_items(ui, theme, state, &server, id);
        }
        Open::Unlisted { .. } | Open::Commons { .. } => {
            info_item(ui);
            switch_item(ui);
        }
        Open::Notices => switch_item(ui),
        Open::Dm { key, name } => {
            // Call, first (2026-12-01): the operator's phone test of v0.1581.0 found no way to
            // start a call on a phone; the only Call was on the person card, reached through
            // People. Through the call gate, as the card's (chat/call_gate.rs).
            let can = super::call_gate::may_ring(state, key);
            let hint = if can { "chat.phone.call_hint" } else { "chat.phone.call_busy_hint" };
            if ui.add_enabled(can, egui::Button::new(t("chat.phone.call"))).hint(hint).clicked() {
                super::call_gate::call_pressed(state, key, name);
            }
            ui.separator();
            super::report_dialog::draw_dm_header_report(ui, theme, state, key);
            super::blocking::draw_dm_header_block(ui, theme, state, key);
            ui.separator();
            super::mute_menu::person_items(ui, theme, state, &format!("dm:{key}"));
            ui.separator();
            switch_item(ui);
        }
        Open::Group { id, name, .. } => {
            if ui.button(t("chat.phone.copy_invite")).hint("chat.phone.copy_invite_hint").clicked() {
                super::mint_and_copy_p2p_invite(ui.ctx(), state, id, name);
            }
            switch_item(ui);
        }
        Open::Org { id, .. } => {
            super::org_chat::menu_items(ui, theme, state, id);
            ui.separator();
            switch_item(ui);
        }
    }
    switch
}

/// About this room, while it is open: the room's name, its server, its whole description and who
/// can read and post in it, with Close.
pub(super) fn draw_room_info(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    use crate::gui::widgets::window_fit::Fitted;
    let id = Id::unique(INFO_OPEN_ID);
    let mut open = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if !open {
        return;
    }
    let room = open_of(state);
    // Server: the server the room is on, or, for a Commons room, the servers that carry it.
    let server = crate::gui::pages::server_strip::short_label(state);
    let (name, desc, server) = match &room {
        Open::Room { id, desc } => (format!("# {id}"), desc.clone(), server),
        Open::Unlisted { id } => (format!("# {id}"), String::new(), server),
        Open::Commons { room, carriers, desc } => (format!("# {room}"), desc.clone(), tf("chat.phone.commons", &[("servers", carriers)])),
        // A conversation, or the Notices, has no room to describe: the window closes.
        Open::Dm { .. } | Open::Group { .. } | Open::Org { .. } | Open::Notices => {
            ctx.data_mut(|d| d.insert_temp(id, false));
            return;
        }
    };
    let mut close = false;
    crate::gui::layers::window(ctx, Id::unique(INFO_WINDOW_ID), name.clone(), crate::gui::layers::Layer::PageFloat)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show_fitted(ctx, |ui| {
            ui.set_max_width(360.0);
            let head = |ui: &mut egui::Ui, key: &'static str| {
                ui.add_space(theme.spacing_sm);
                ui.label(egui::RichText::new(t(key)).size(theme.font_size_small).color(theme.text_muted()));
            };
            head(ui, "chat.phone.info_server");
            ui.label(egui::RichText::new(&server).color(theme.text_primary()));
            head(ui, "chat.phone.info_about");
            let about = if desc.trim().is_empty() { t("chat.phone.info_none").to_string() } else { desc.clone() };
            ui.add(egui::Label::new(egui::RichText::new(about).color(theme.text_primary())).wrap());
            if matches!(room, Open::Room { .. }) {
                head(ui, "chat.phone.info_who");
                super::access::draw_audience_words(ui, theme, state);
            }
            ui.add_space(theme.spacing_md);
            if widgets::Button::secondary(t("common.close")).hint("chat.phone.info_close_hint").show(ui, theme) {
                close = true;
            }
        });
    if close {
        open = false;
    }
    ctx.data_mut(|d| d.insert_temp(id, open));
}
