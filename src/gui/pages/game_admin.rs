//! Server settings, Homes: an admin gives a home on the ship back. And [`format_ban_date`], a day and a time in
//! numbers, which several pages write. (Who may not come aboard is under Muted and banned and on each person's page,
//! server_settings/kept_out.rs and members.rs, since 2026-12-25.)

use crate::gui::areas::servers::StatusLine;
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use humanity_core::i18n::t;

/// Homes on the ship (ship homes increment 1b, docs/design/ship-homes-and-logistics.md): give
/// back a plot, so the next player who joins without one gets it. The in-app control for the
/// relay's plot table (GUI-first: nobody should need a shell for it). The admin names the
/// plot's id ("r0-32-0") or the public key of the player who holds it: a plot id still works when
/// the holder's key is gone from every list (an erased account; erasing an account gives its
/// plot back by itself now, but an id is the one name an admin always has). The relay refuses
/// while the holder is in the world (their home stands on the plot) and says whether anyone
/// held it; its reply lands in the status line below. Nothing releases an idle plot by itself:
/// when one should go back is the operator's call (the design's open questions).
pub(crate) fn draw_plot_release(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::section_header(ui, theme, t("game_admin.homes_title"));
    widgets::body_hint(
        ui, theme,
        t("game_admin.homes_intro"),
    );
    ui.add_space(theme.spacing_sm);
    widgets::form_row(ui, theme, t("game_admin.plot_or_key"), |ui| {
        ui.add(
            egui::TextEdit::singleline(&mut state.servers.game_admin_plot_key)
                .desired_width(360.0)
                .hint_text(t("game_admin.plot_placeholder")),
        );
    });
    ui.add_space(theme.spacing_sm);
    let target_valid = !state.servers.game_admin_plot_key.trim().is_empty();
    ui.add_enabled_ui(target_valid, |ui| {
        if widgets::Button::secondary(t("game_admin.release"))
            .tooltip(t("game_admin.release_hint"))
            .show(ui, theme)
        {
            let target = state.servers.game_admin_plot_key.trim().to_string();
            // Only a message that went out is reported as asked, and only then is the field
            // cleared (the third review: with the link down this said "Asked the server" and
            // threw the key away, while the web window said "Not connected").
            if send_release_plot(state, &target) {
                state.servers.server_settings_status = StatusLine::done(t("game_admin.release_asked"));
                state.servers.game_admin_plot_key.clear();
            } else {
                state.servers.server_settings_status = StatusLine::problem(t("world_clock.not_connected"));
            }
        }
    });
}

/// Send a `game_release_plot` (admin-gated server-side; the relay replies privately with a
/// `game_admin_notice` or a `game_admin_error`). False when there is no open connection to
/// send it on, so the caller says so instead of claiming it asked.
fn send_release_plot(state: &GuiState, target: &str) -> bool {
    match state.chat.ws_client.as_ref() {
        Some(client) if client.is_connected() => {
            let msg = serde_json::json!({ "type": "game_release_plot", "target": target });
            client.send(&msg.to_string());
            true
        }
        _ => false,
    }
}

/// Format a Unix-ms timestamp as `YYYY-MM-DD HH:MM` (UTC), chrono-free
/// (same Howard Hinnant civil-date math as server_settings::format_ban_date).
pub(crate) fn format_ban_date(ms: i64) -> String {
    if ms <= 0 {
        return t("server_settings.page.health_unknown").to_string();
    }
    let secs = ms / 1000;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (hh, mm) = (tod / 3600, (tod % 3600) / 60);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::screen_surface::find_text_in_shapes;

    /// One headless frame of the plot-release form in a plain panel, with `events`.
    fn frame(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 600.0))),
            events,
            ..Default::default()
        };
        ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| draw_plot_release(ui, theme, state)));
        })
    }

    /// Release plot with the server link down, clicked the way an admin clicks it: the status
    /// says the server was NOT asked and the plot id stays in the field, as the web Game Admin
    /// window does (the third review of ship homes 1b: the native form said "Asked the server
    /// to release that player's plot." and emptied the field, while nothing was sent).
    ///
    /// Seen red 2026-10-03 with the status set whether or not anything was sent (the a504c5cd9
    /// form's way): "with no connection the form says: Asked the server to release that plot.".
    #[test]
    fn release_plot_with_no_connection_says_so_and_keeps_what_was_typed() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        assert!(state.chat.ws_client.is_none());
        state.servers.game_admin_plot_key = "r0-32-0".into();
        let out = frame(&ctx, &theme, &mut state, Vec::new());
        let pos = find_text_in_shapes(&out.shapes, t("game_admin.release")).expect("the button is drawn").rect.center();
        let m = egui::Modifiers::default();
        frame(&ctx, &theme, &mut state, vec![egui::Event::PointerMoved(pos)]);
        frame(&ctx, &theme, &mut state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        frame(&ctx, &theme, &mut state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        assert_eq!(state.servers.server_settings_status, StatusLine::problem(t("world_clock.not_connected")), "with no connection the page says so");
        assert_eq!(state.servers.game_admin_plot_key, "r0-32-0", "and keeps what was typed");
    }
}
