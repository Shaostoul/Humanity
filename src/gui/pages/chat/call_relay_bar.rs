//! Calls through the server (step E of docs/design/blocking-and-safe-mode.md, section 10f,
//! 2026-10-09): what the call UI says when a call or voice room cannot go through the server.
//! The 1:1 call bar (modals.rs `draw_call_bar`) shows the line under its controls; a voice room
//! has no bar of its own, so while one cannot connect a small bar like the call bar carries the
//! line, with a Dismiss. The state behind both is `GuiState.calls.call_relay`
//! (src/net/call_relay.rs), kept by src/engine/call_relay.rs.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use crate::net::call_relay::CallScope;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

/// The line under a call's or room's controls, in the warning colour.
pub(super) fn relay_line(ui: &mut egui::Ui, theme: &Theme, line: &str) {
    ui.label(RichText::new(line).size(theme.font_size_small).color(theme.warning()));
}

/// The line that says how a connected call goes (through the server over a web connection, the
/// stream route of 2026-12-08), in the secondary colour: it is news, not a warning.
pub(super) fn route_line(ui: &mut egui::Ui, theme: &Theme, line: &str) {
    ui.label(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary()));
}

/// While the voice room we are in cannot go through the server, or goes through it over a web
/// connection (the stream route): a bar at the top, like the call bar, saying so, until the person
/// dismisses it or leaves the room.
pub(super) fn draw_room_bar(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some(room) = state.calls.voice_active_room.clone() else { return };
    let scope = CallScope::Room(room.clone());
    let warning = state.calls.call_relay.line_for(&scope);
    let route = state.calls.call_relay.route_line_for(&scope);
    let Some(line) = warning.or(route) else { return };
    if state.calls.call_relay.dismissed() {
        return;
    }
    let name = state
        .chat.chat_channels
        .iter()
        .find(|c| c.id == room)
        .map(|c| c.name.clone())
        .unwrap_or(room);
    // In a Direct mode (10p) the room may well be connected, device to device.
    let title = if warning.is_none() {
        humanity_core::i18n::tf("calls.room_through_web", &[("name", &name)])
    } else if state.calls.call_relay.direct() {
        humanity_core::i18n::tf("chat.call_relay_bar.direct_only", &[("name", &name)])
    } else {
        humanity_core::i18n::tf("chat.call_relay_bar.not_connected", &[("name", &name)])
    };
    let mut dismiss = false;
    // The call's own bar, in the urgent band (layer 2, gui/layers.rs), at the top centre under the menus.
    let top = crate::gui::layers::urgent_top(ctx, theme, state.shell.active_page);
    crate::gui::layers::window(ctx, egui::Id::unique("voice_room_relay_bar"), "voice_room_relay_bar", crate::gui::layers::Layer::Urgent)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, top])
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&title)
                        .size(theme.font_size_body)
                        .color(theme.text_primary())
                        .strong(),
                );
                if widgets::Button::secondary(humanity_core::i18n::t("chat.call_relay_bar.dismiss")).hint("chat.call_relay_bar.dismiss_hint").show(ui, theme) {
                    dismiss = true;
                }
            });
            if warning.is_some() {
                relay_line(ui, theme, line);
            } else {
                route_line(ui, theme, line);
            }
        });
    if dismiss {
        state.calls.call_relay.dismiss();
    }
}
