//! The Chat page's own tools around the box you type in (moved out of chat/composer.rs on
//! 2026-11-27, when the phone got its own row of them). The chat box on the other pages has them
//! too (gui/chat_box.rs): its windows are drawn there as here (chat.rs `windows`).
//!
//! - **A desktop** ([`inline`]): search, the pins (with their count), the commands' help and Attach
//!   in the box's row, before Send, as they always were, then Voice in a direct message or a group
//!   (chat/voice_note.rs, 2026-12-08).
//! - **A phone** ([`phone_row`]; docs/design/chat-layout.md, "The phone layout", target 3): the box
//!   takes the bar's whole width, and ONE row under it holds Attach, the message tools (search,
//!   the pins and the commands' help in one menu, each item with its hint) and Send at the row's
//!   end, with who can read the room between them (the line that stands above the box on a
//!   desktop, chat/access.rs), so the bar stays within a tenth of the operator's screen.

use egui::{Align, Id, Layout, Sense, Vec2};
use humanity_core::i18n::t;

use crate::gui::widgets::Hint;

use super::*;

/// The message tools' drop-down, by id.
const TOOLS_MENU_ID: &str = "chat_composer_tools_list";

/// Attach's words on hover, and how big a file may be here.
fn attach_tip(state: &GuiState) -> (String, u64) {
    let limit = attach_send::limit_for(attach_send::Limits::of(state), attach_send::Destination::of(&state.chat.chat_active_channel));
    let tip = format!(
        "Attach a file from your computer (images, documents, video, 3D models - up to {} MB here). \
         3D files from a server's room are also published to its Shared Files library.",
        limit / (1024 * 1024)
    );
    (tip, limit)
}

/// Attach pressed: a phone opens Android's own document picker (Photos, Downloads, Drive), since
/// the app's folder browser cannot see the phone's pictures under scoped storage (2026-11-23,
/// chat/attach_android.rs); a desktop, the app's own file browser (v0.708, the all-in-one
/// direction: our own browser widget, not an operating system dialog).
fn press_attach(state: &mut GuiState, limit: u64) {
    #[cfg(target_os = "android")]
    super::attach_android::open(state, limit);
    #[cfg(not(target_os = "android"))]
    {
        state.chat.chat_attach_picker = Some(crate::gui::widgets::file_browser::FilePickerState::new(ATTACH_EXTS, limit).multiple());
    }
}

/// A desktop's tools in the box's row, before Send: search, the pins, the commands' help, Attach.
/// `bar_top` is the input bar's top edge, where their hints open above.
pub(super) fn inline(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, bar_top: f32) {
    // Search: opens the message search.
    if widgets::Button::ghost("🔍").called(t("chat.phone.search")).hint("chat.phone.search_hint").above(bar_top).show(ui, theme) {
        state.chat.chat_search_open = true;
    }
    // Pins: the pin count, and the pins' list.
    let pin_count = state.chat.chat_pins.get(&state.chat.chat_active_channel).map(|p| p.len()).unwrap_or(0);
    let pin_label = if pin_count > 0 { format!("📌 {}", pin_count) } else { "📌".to_string() };
    if widgets::Button::ghost(&pin_label).called(t("chat.phone.pins")).hint("chat.phone.pins_hint").above(bar_top).show(ui, theme) {
        state.chat.chat_pins_open = true;
    }
    // Help (?): the slash commands' reference.
    if widgets::Button::ghost("?").called(t("chat.phone.commands")).hint("chat.phone.commands_hint").above(bar_top).show(ui, theme) {
        state.shell.show_help_modal = !state.shell.show_help_modal;
    }
    // Attach, hidden in a DM or a group when the person turned it off ("receive only").
    let (tip, limit) = attach_tip(state);
    if !attach_step::attach_off_here(state) && widgets::Button::secondary(t("chat.attach")).tooltip_above(&tip, bar_top).show(ui, theme) {
        press_attach(state, limit);
    }
    // Voice, in a direct message or a group (chat/voice_note.rs).
    super::voice_note::button(ui, theme, state, false);
}

/// Attach and the message tools (search, the pins, the commands' help in one menu), in the row
/// they are drawn in: under the box on a phone, beside it on a phone turned with the keyboard up.
pub(super) fn phone_tools(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, bar_top: f32) {
    if !attach_step::attach_off_here(state) {
        let (tip, limit) = attach_tip(state);
        let attach = ui.scope(|ui| widgets::Button::secondary(t("chat.attach")).tooltip_above(&tip, bar_top).show(ui, theme));
        super::phone::note_drawn(ui.ctx(), "attach", attach.response.rect);
        if attach.inner {
            press_attach(state, limit);
        }
    }
    // Voice, in a direct message or a group (chat/voice_note.rs).
    super::voice_note::button(ui, theme, state, true);

    // The message tools: one square a finger wide, its list opening above it.
    let side = theme.touch_target;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let tools = ui.interact(rect, Id::unique("chat_composer_tools"), Sense::click());
    tools.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("chat.phone.tools")));
    if tools.hovered() || tools.has_focus() {
        ui.painter().rect_filled(rect, theme.border_radius, theme.bg_tertiary());
    }
    widgets::icons::paint_dots_vertical(ui.painter(), rect.shrink(side * 0.25), theme.text_secondary());
    widgets::focus_ring(ui, theme, &tools);
    super::phone::note_drawn(ui.ctx(), "tools", rect);
    let tools = tools.called(t("chat.phone.tools")).hint("chat.phone.tools_hint");
    let list = Id::unique(TOOLS_MENU_ID);
    widgets::drop_down::drop_down(&tools, list, true, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(220.0);
        if ui.button(t("chat.phone.search")).hint("chat.phone.search_hint").clicked() {
            state.chat.chat_search_open = true;
        }
        let pins = state.chat.chat_pins.get(&state.chat.chat_active_channel).map(|p| p.len()).unwrap_or(0);
        let pins_words = if pins > 0 { humanity_core::i18n::aside(t("chat.phone.pins"), pins) } else { t("chat.phone.pins").to_string() };
        if ui.button(pins_words).hint("chat.phone.pins_hint").clicked() {
            state.chat.chat_pins_open = true;
        }
        if ui.button(t("chat.phone.commands")).hint("chat.phone.commands_hint").clicked() {
            state.shell.show_help_modal = !state.shell.show_help_modal;
        }
    });
}

/// A phone's row under the box: Attach, the message tools, who can read the room, and Send at the
/// end. True when Send was pressed.
pub(super) fn phone_row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, bar_top: f32) -> bool {
    let mut send = false;
    ui.horizontal(|ui| {
        phone_tools(ui, theme, state, bar_top);

        // Send at the row's end; who can read the room in what is left between.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let pressed = ui.scope(|ui| widgets::Button::primary(t("chat.send")).tooltip_above(t("chat.send_tip"), bar_top).show(ui, theme));
            super::phone::note_drawn(ui.ctx(), "send", pressed.response.rect);
            send = pressed.inner;
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                super::access::draw_audience_compact(ui, theme, state);
            });
        });
    });
    send
}
