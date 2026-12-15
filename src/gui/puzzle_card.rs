//! The card shown while this device works on a busy server's sign-in puzzle (2026-11-27,
//! docs/design/flood-defense.md, section 8): what is happening and why, about how long, how far
//! along, and Cancel, which leaves the server without reconnecting by itself. Drawn every frame
//! after the page (engine/frame_ui_run.rs), in the urgent band (gui/layers.rs) so it shows over
//! any page or popup, only while the active connection's puzzle is being solved
//! (net/ws_client.rs `puzzle_working`). The website's twin is web/shared/puzzle.js `showNotice`.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::layers;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::GuiState;

/// The card's id (one at a time: the active connection's).
const CARD: &str = "sign_in_puzzle";

/// Whole seconds to say, at least 1.
pub(crate) fn seconds_to_say(seconds: f64) -> u64 {
    seconds.round().max(1.0) as u64
}

pub(crate) fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let Some((progress, seconds)) = state.chat.ws_client.as_ref().and_then(|c| c.puzzle_working()) else {
        return;
    };
    let mut cancel = false;
    let top = layers::urgent_top(ctx, theme, state.shell.active_page);
    layers::window(ctx, egui::Id::unique(CARD), CARD, layers::Layer::Urgent)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, top])
        .fixed_size(egui::Vec2::new(380.0, 0.0))
        .frame(egui::Frame::window(&ctx.global_style()).fill(theme.bg_card()))
        .show_fitted(ctx, |ui| {
            ui.label(RichText::new(tf("puzzle.working", &[("n", &seconds_to_say(seconds))])).size(theme.font_size_body).color(theme.text_primary()).strong());
            ui.label(RichText::new(t("puzzle.why")).size(theme.font_size_small).color(theme.text_secondary()));
            ui.add(egui::ProgressBar::new(progress).desired_width(340.0));
            if widgets::Button::secondary(t("puzzle.cancel")).hint("puzzle.cancel_hint").show(ui, theme) {
                cancel = true;
            }
        });
    // Keep the bar moving while the thread works.
    ctx.request_repaint_after(std::time::Duration::from_millis(100));
    if cancel {
        if let Some(c) = state.chat.ws_client.as_mut() {
            c.cancel_puzzle();
        }
        // Left on purpose: no reconnecting by itself (gui/connections.rs `active_socket_dropped`).
        state.chat.ws_manually_disconnected = true;
        state.chat.ws_status = t("puzzle.cancelled").to_string();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_says_at_least_one_second() {
        assert_eq!(super::seconds_to_say(0.02), 1);
        assert_eq!(super::seconds_to_say(1.6), 2);
    }
}
