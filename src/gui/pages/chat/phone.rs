//! Chat on a phone: one column at a time (Android rung A1, 2026-11-14; docs/design/platforms.md).
//!
//! The desktop's Chat is three columns side by side: the rooms (at least 150 points), the open room,
//! and the people (at least 150 points). On the operator's phone the window is about 412 points
//! wide, which would leave the messages about a hundred. So a phone shows ONE column, the way phone
//! chat apps do: a conversation first (the last room open on this server, else #global); the Rooms
//! arrow in its header opens the rooms list, whose Close button (or a tap on any room, the open one
//! too) comes back to the conversation. The People button in the header opens the People list the
//! same way (chat/people.rs, 2026-11-30): who is here, friends, the server's members, a search by
//! name and My code; its Close comes back.
//!
//! THE PHONE LAYOUT (2026-11-27; docs/design/chat-layout.md, "The phone layout"). Over the
//! conversation stands ONE header row (chat/phone_header.rs): the Rooms arrow, the server and the
//! room as one line with the description under it, and the room's menu; the server strip and the
//! Rooms row fold into it, so the rows above the messages take at most a fifth of the operator's
//! screen. Under the messages the box takes the whole width, with Attach, the message tools and
//! Send in a row under it (chat/composer_phone.rs). The top menu's second row shows no More of its
//! own (pages/escape_menu.rs). And when the phone is turned with the keyboard up, the screen is too
//! short for the menus, the header, the box and four lines of messages together: while the keyboard
//! is up there, the conversation takes the screen ([`typing_on_short_screen`]), and the menus and
//! the header come back when it goes down. The measurements: chat/phone_layout_tests.rs.
//!
//! Which column shows lives in egui's memory for the run, not in the saved settings: the app opens
//! on the conversation. (Operator, 2026-11-23: "when I log in on my phone and go to chat have it load
//! the last channel or default to global. Right now it loads the server list".) Since 2026-11-30 the
//! last room on each server is saved, so a restart opens it too (pages/menu/prefs.rs), and the
//! phone's own Back button closes the rooms list ([`close_rooms_list`]).

use egui::Frame;
use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::{GuiPage, GuiState};

/// The egui memory key for "the rooms list is up" (the tests set it).
const SHOWS_ROOMS: &str = "chat_phone_shows_rooms";
/// Set for the frame a room row was tapped, selected already or not.
const ROOM_TAPPED: &str = "chat_phone_room_tapped";
/// Where the open room's message list keeps its rectangle as drawn (chat.rs), for the layout tests.
pub(crate) const MESSAGES_RECT_ID: &str = "chat_messages_list_rect";
/// Where the Chat page's input bar keeps its rectangle as drawn (chat/composer.rs).
pub(crate) const INPUT_BAR_RECT_ID: &str = "chat_input_bar_rect";
/// The bottom strip's height when it was last drawn on this page with no box typed in, and with one
/// typed in: on a phone its warning steps aside while a box is typed in (bottom_strip.rs), so the
/// strip is shorter then. It is not drawn at all while the conversation takes a short screen, and
/// the choice must not change with that.
const STRIP_H_ID: &str = "chat_phone_strip_h";
const STRIP_TYPING_H_ID: &str = "chat_phone_strip_typing_h";
/// Less than this covering the window's bottom is a navigation bar; this much or more is the
/// on-screen keyboard (a phone's keyboard is a few hundred points tall, its bars under fifty).
const KEYBOARD_LEAST: f32 = 120.0;

/// The least width a conversation is given beside the two side lists.
pub(super) const CONVERSATION_LEAST: f32 = 280.0;
/// A window narrower than this shows Chat one column at a time, as a phone does (BUG-NEW-17): the two
/// side lists at their first width (220 points each) and the least a conversation needs. Under it the
/// lists took the whole window (412 points wide, the conversation had none of it).
const THREE_COLUMNS: f32 = 2.0 * 220.0 + CONVERSATION_LEAST;

/// Whether Chat shows one column at a time here: on a phone, and in any window too narrow for three.
pub(super) fn one_column(ctx: &egui::Context) -> bool {
    humanity_core::platform::device::phone() || ctx.content_rect().width() < THREE_COLUMNS
}

/// Note where the phone's control `name` was drawn this frame (its response's rectangle), for the
/// layout tests (chat/phone_layout_tests.rs) to measure what was drawn, not what was meant.
pub(super) fn note_drawn(ctx: &egui::Context, name: &'static str, rect: egui::Rect) {
    // The pass number first: asking the context for it inside `data_mut` waits on the lock that
    // call holds, for ever (the first run of the layout tests hung there, 2026-11-27).
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("chat_phone_drawn", name)), (pass, rect)));
}

/// Where the phone's control `name` was drawn on the last pass, if it was.
#[cfg(test)]
pub(super) fn drawn(ctx: &egui::Context, name: &'static str) -> Option<egui::Rect> {
    let (pass, rect) = ctx.data(|d| d.get_temp::<(u64, egui::Rect)>(egui::Id::unique(("chat_phone_drawn", name))))?;
    (pass + 1 >= ctx.cumulative_pass_nr()).then_some(rect)
}

/// The on-screen keyboard is up: what covers the window's bottom is taller than a navigation bar
/// (gui/visible_area.rs).
pub(crate) fn keyboard_up(ctx: &egui::Context) -> bool {
    crate::gui::visible_area::covered(ctx).bottom >= KEYBOARD_LEAST
}

/// Where the strip's height is kept for the strip as drawn now: typed in or not, asked the way the
/// bottom strip asks it before it steps its warning aside (a touch screen and a box with the
/// keyboard's focus, bottom_strip.rs `typing_on_phone`).
fn strip_key(ctx: &egui::Context) -> egui::Id {
    let typing = crate::gui::widgets::touch::target(ctx).is_some() && ctx.egui_wants_keyboard_input();
    egui::Id::unique(if typing { STRIP_TYPING_H_ID } else { STRIP_H_ID })
}

/// Whether `page` is a phone's Chat being typed in on a screen too short for the top menu's two
/// rows, the header, the input bar, the bottom strip and four lines of messages together (the
/// phone turned with the keyboard up). Then the conversation takes the screen: the app's frame
/// leaves out the top menu (engine/frame_ui_run.rs) and the bottom strip (gui/bottom_strip.rs), and
/// the page its header, until the keyboard goes down. Everything it weighs is the same whichever
/// way it answers (the theme's rows and a stacked bar, the strip as last drawn on the page), so
/// the answer cannot flip back and forth from one frame to the next.
///
/// THE STRIP WEIGHED IS THE ONE DRAWN NOW (2026-11-28, BUG-418): while a box is typed in, the strip
/// as last drawn while typing, its warning stepped aside (nothing yet, before the first such frame:
/// the warning is not drawn then). It weighed the strip from before the box was tapped, warning and
/// all (about 130 points on a 360-point-wide phone), so upright on a 360 x 780 phone the
/// conversation took the screen though the menus and the header fit.
pub(crate) fn typing_on_short_screen(ctx: &egui::Context, theme: &Theme, page: GuiPage) -> bool {
    if page != GuiPage::Chat || !humanity_core::platform::device::phone() || !keyboard_up(ctx) {
        return false;
    }
    let line = ctx.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_body))) + ctx.global_style().spacing.item_spacing.y;
    // The input bar as a phone stacks it (a line of text and the row of tools a finger tall), from
    // the theme, not as last drawn: on a short screen the bar is one row and shorter, and weighing
    // that would answer "not short" the next frame and flip back and forth.
    let bar = 2.0 * theme.touch_target;
    let key = strip_key(ctx);
    let strip = ctx.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
    let header = theme.touch_target + 2.0 * theme.spacing_xs;
    let need = crate::gui::pages::escape_menu::rows_height(ctx, theme) + header + bar + strip + 4.0 * line;
    ctx.content_rect().height() < need
}

/// Close the rooms list when it is up, for the phone's own Back button (pages/menu/mod.rs
/// `phone_back`, 2026-11-30: question 4 of docs/design/navigation-redesign.md, decided "yes"). True
/// when it was up, so the press does nothing more.
pub(crate) fn close_rooms_list(ctx: &egui::Context) -> bool {
    let id = egui::Id::unique(SHOWS_ROOMS);
    let up = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if up {
        ctx.data_mut(|d| d.insert_temp(id, false));
    }
    up
}

/// A room row (or a conversation row) was tapped: the list closes on the conversation even when
/// that room was already the open one (2026-11-23: the list moved on only when the selection
/// CHANGED, so tapping #global while #global was selected left the list up over the chat).
pub(super) fn room_tapped(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ROOM_TAPPED), true));
}

/// Forget a row's tap, before a rooms list is drawn (the chat box's narrow list, gui/chat_box.rs).
pub(crate) fn clear_room_tapped(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ROOM_TAPPED), false));
}

/// Whether a row was tapped in the rooms list drawn since [`clear_room_tapped`], forgetting it.
pub(crate) fn take_room_tapped(ctx: &egui::Context) -> bool {
    let tapped = ctx.data(|d| d.get_temp::<bool>(egui::Id::unique(ROOM_TAPPED))).unwrap_or(false);
    clear_room_tapped(ctx);
    tapped
}

/// Draw Chat's columns as a phone shows them (the module docs).
pub(super) fn columns(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The bottom strip as drawn this frame (it is drawn before the page), for the choice above,
    // kept for the way it was drawn (typed in or not). Only on a frame it was drawn: it is left out
    // exactly when the conversation takes a short screen, and the choice must not change with that.
    if !typing_on_short_screen(ctx, theme, GuiPage::Chat) {
        let strip = crate::gui::bottom_strip::height(ctx);
        let key = strip_key(ctx);
        ctx.data_mut(|d| d.insert_temp(key, strip));
    }
    let id = egui::Id::unique(SHOWS_ROOMS);
    // A phone opens on a conversation: the room this person had open on this server (kept per
    // server in `chat_active_channel`), else #global, which is that field's default.
    let mut rooms = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let mut switch_at = None;
    if super::people::shown(ctx) && !rooms {
        // The People list in place of the conversation (chat/people.rs), until its Close.
        super::people::draw_sheet(ctx, theme, state);
    } else if rooms {
        let open_before = state.chat.chat_active_channel.clone();
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ROOM_TAPPED), false));
        ctx.root_ui(|root| egui::Panel::top("chat_phone_close")
            .frame(Frame::NONE.fill(theme.bg_sidebar_dark()).inner_margin(theme.spacing_xs))
            .show(root, |ui| {
                if widgets::Button::secondary(t("chat.phone.close")).hint("chat.phone.close_hint").show(ui, theme) {
                    rooms = false;
                }
            }));
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(Frame::NONE.fill(theme.bg_sidebar_dark()).inner_margin(0.0))
            .show(root, |ui| {
                super::draw_left_panel(ui, theme, state);
            }));
        // Picking a room opens it, a different one or the one already open.
        let tapped = ctx.data(|d| d.get_temp::<bool>(egui::Id::unique(ROOM_TAPPED))).unwrap_or(false);
        if tapped || state.chat.chat_active_channel != open_before {
            rooms = false;
        }
    } else {
        // The one header row, unless the conversation takes a short screen.
        if !typing_on_short_screen(ctx, theme, GuiPage::Chat) {
            let asked = super::phone_header::draw(ctx, theme, state, keyboard_up(ctx));
            rooms |= asked.rooms;
            switch_at = asked.switch_at;
            if asked.people {
                super::people::set_shown(ctx, true);
            }
        }
        ctx.root_ui(|root| egui::CentralPanel::default()
            .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(0.0))
            .show(root, |ui| {
                // The conversation, or the Notices (chat/notices.rs), as the desktop's centre draws them.
                super::draw_open(ui, theme, state, super::composer::Place::Page);
            }));
    }
    ctx.data_mut(|d| d.insert_temp(id, rooms));
    // The server strip, folded into the header: its Switch list (from the header's menu) and its
    // question, while either is open.
    crate::gui::pages::server_strip::draw_folded(ctx, theme, state, switch_at);
    super::phone_header::draw_room_info(ctx, theme, state);
}
