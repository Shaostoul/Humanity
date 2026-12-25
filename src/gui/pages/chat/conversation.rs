//! What is open in the chat under its header: the Notices' list (chat/notices.rs) or a room's
//! conversation, its notices, its rows and the box you type in. One drawer for the Chat page's
//! centre, a phone's single column (chat/phone.rs) and the chat box on every other page
//! (gui/chat_box.rs); `Place` says which, and the few things only the page does (the chat videos'
//! dock, the layout tests' rectangle) look at it. Moved out of chat.rs with the chat box
//! (navigation-redesign.md 13.17, 2026-12-18).

use egui::{ScrollArea, Vec2};

use super::{composer, key_change, notices, org_chat, phone, pinned_text, protected, reach, room_history, rows, transfer_rows, video_dock};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// What is open, under its header: the Notices' list (chat/notices.rs), or the conversation (a
/// public room the protected setup leaves out shows its one line instead). The Chat page's centre,
/// a phone's, and the chat box's (gui/chat_box.rs), one drawer for all three. `place`: where.
pub(crate) fn draw_open(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, place: composer::Place) {
    if notices::is(&state.chat.chat_active_channel) {
        notices::draw(ui, theme, state, place == composer::Place::Box);
    } else if !protected::draws_hidden_room(ui, theme, state) {
        draw_conversation(ui, theme, state, place);
    }
}

/// The conversation under the header, on a desktop and a phone alike, and in the chat box on the
/// other pages (`place`, gui/chat_box.rs): a direct message's notices, the room's pinned text, the
/// message list and the input bar.
fn draw_conversation(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, place: composer::Place) {
    // A message to this person was refused by their "who can reach me" (step B): say so above the
    // conversation, and whether a contact request went (chat/reach.rs).
    org_chat::draw_strip(ui, theme, state); // an organisation's newest announcement (rung 3g)
    if let Some(peer) = state.chat.chat_active_channel.strip_prefix("dm:").map(str::to_string) {
        key_change::draw_key_change_notice(ui, theme, state, &peer); // their key changed: accept first
        reach::draw_refusal_notice(ui, theme, state, &peer);
        transfer_rows::draw(ui, theme, state, &peer); // files going device to device with them
    }
    pinned_text::draw(ui, theme, state); // what the room is for, above its messages

    // ── Message area ──
    let active_channel = state.chat.chat_active_channel.clone();
    let available = ui.available_rect_before_wrap();
    // The input bar's height as last drawn, and what the text box may add (chat/composer.rs).
    let (input_height, composer_cap) = composer::reserve(ui.ctx(), state, place, available.height());

    let messages_rect = egui::Rect::from_min_size(
        available.min,
        Vec2::new(available.width(), available.height() - input_height),
    );
    // Where the rows drawn now belong and the list's rectangle, for the chat videos' dock
    // (chat/video_dock.rs: it sits at this list's top right, never over the header or the box).
    // The Chat page's alone: in the chat box the dock finds a free spot of the page, as on any page.
    if place == composer::Place::Page {
        let here = video_dock::origin_here(state);
        state.chat.chat_video.note_chat_view(here, messages_rect);
    }

    // A Go to message waiting for its row (the chat videos' dock): the list neither sticks to its
    // bottom nor animates while it waits, or egui's stick to the bottom would undo the jump to the
    // row (it puts the offset back at the end every frame the list was at its end).
    let going_to_row = state.chat.chat_video.go_to.is_some() || state.chat.chat_local_search.jump_waiting(std::time::Instant::now()); // or a found message
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the list going (widgets/fling.rs)
    // Reading the room back to its first post (BUG-552, chat/room_history.rs): while a page read
    // back goes in above, the list neither sticks to its bottom nor animates, and draws at the
    // offset that keeps the reader's line where it was.
    let keeping_place = room_history::keeping_place(state);
    let mut area = ScrollArea::vertical().stick_to_bottom(!going_to_row && !keeping_place).animated(!going_to_row && !keeping_place).auto_shrink([false, false]);
    if let Some(at) = room_history::place_to_keep(state) {
        area = area.vertical_scroll_offset(at);
    }
    let list = ui.scope_builder(egui::UiBuilder::new().max_rect(messages_rect), |ui| {
        crate::gui::widgets::fling::vertical(ui, "chat_messages_scroll", reduce, area, |ui| {
            from_the_bottom(ui, place, messages_rect.height(), |ui| {
                room_history::draw_top(ui, theme, state); // a page on its way, one that failed, the first post
                rows::draw(ui, theme, state, &active_channel, None);
            });
        })
    });
    let out = list.inner;
    // Scrolled to the top: the page before; a page just put above: the reader's place kept.
    room_history::after_list(ui.ctx(), state, out.content_size.y, out.state.clamped_offset().y, out.inner_rect.height());
    // The list's rectangle as egui drew it, for the layout tests (chat/phone_layout_tests.rs: the
    // rows above it and the bar under it are measured against it).
    if place == composer::Place::Page {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(phone::MESSAGES_RECT_ID), out.inner_rect));
    }

    // ── Input bar ──
    let input_rect = egui::Rect::from_min_size(
        egui::pos2(available.min.x, available.max.y - input_height),
        Vec2::new(available.width(), input_height),
    );

    composer::draw(ui, theme, state, place, input_rect, composer_cap);
}

/// Draw a conversation's lines so that a few of them stand at the bottom of the list, next to the
/// box you type in, and the empty room is above them (the operator, 2026-12-24: "originating from
/// the bottom of the page next the text entry box"). `height`: the list's. The room above is what
/// the lines leave, measured as they were last drawn; when that changed, egui lays this frame out
/// again, so nobody sees them jump.
fn from_the_bottom(ui: &mut egui::Ui, place: composer::Place, height: f32, lines: impl FnOnce(&mut egui::Ui)) {
    let id = place.id("chat_lines_height");
    let was = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(height);
    ui.add_space((height - was).max(0.0).floor());
    let top = ui.cursor().min.y;
    lines(ui);
    let now = (ui.min_rect().max.y - top).max(0.0);
    if (now - was).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
        // Only where it moves something: two lists taller than their room stand the same.
        if now < height || was < height {
            ui.ctx().request_discard("chat: a short conversation stands at the bottom");
        }
    }
}
