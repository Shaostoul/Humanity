//! Settings > Privacy, "Calls and voice rooms" (docs/design/blocking-and-safe-mode.md 10p,
//! 2026-10-22): how this person's calls connect, and who can see their network address.
//!
//! Three choices, explained on screen in the words of data/net/call_connection.json (the web
//! chat's Settings > Safety reads the same file, so both apps say the same thing): Private (the
//! default: only the server's call relay is offered to the other side), Direct (this device's own
//! addresses too, found with the server's own STUN responder), and Direct also asking a public
//! service the person picks. Each mode's one-line summary, which says who can see the address, is
//! always shown, whatever the hint setting; the longer detail follows the hint setting like every
//! other row.
//!
//! The choice applies to calls and voice rooms started from then on (src/engine/call_relay.rs
//! hands it to the WebRTC manager every frame). With the protected setup on, every call is
//! Private and the choice cannot be opened here.

use egui::RichText;

use super::levels::{self, Level};
use crate::gui::theme::Theme;
use crate::gui::GuiState;
use crate::net::call_connection::{self as cc, CallConnection};
use humanity_core::i18n::t;

/// The card's name: the words file's own, else the app's.
pub(super) fn heading() -> &'static str {
    let words = cc::words();
    if words.heading.is_empty() { t("settings.calls.heading") } else { words.heading.as_str() }
}

/// Settings > Privacy, "Calls and voice rooms".
pub(crate) fn draw_calls(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    let words = cc::words();
    let protected = crate::engine::protected::is_on(state);
    if protected && !words.protected_line.is_empty() {
        ui.label(RichText::new(&words.protected_line).size(theme.font_size_small).color(theme.text_secondary()));
        ui.add_space(theme.spacing_xs);
    }

    // The protected setup: everything is Private, and nothing else can be picked here.
    let current = if protected { CallConnection::Private } else { state.prefs.settings.call_connection };
    let offered = CallConnection::ALL.into_iter().filter(|m| !protected || *m == CallConnection::Private);
    let all: Vec<Level> = offered
        .map(|m| {
            let mw = words.mode(m);
            Level::new(m.id(), mw.label.as_str(), humanity_core::i18n::sentences(&[mw.summary.as_str(), mw.detail.as_str()]))
        })
        .collect();
    let to = levels::plain(ui, theme, hint, "call_connection", t("settings.calls.how"), "settings.calls.mode_hint", &all, current.id(), &[words.intro.as_str()]);
    if let Some(mode) = to.and_then(|to| CallConnection::ALL.into_iter().find(|m| m.id() == to)) {
        state.prefs.settings.call_connection = mode;
        state.prefs.settings_dirty = true;
    }

    // The third mode: which public service, named, so the person knows who sees the address.
    if state.prefs.settings.call_connection == CallConnection::DirectPublicStun && !protected && !words.public_stun.is_empty() {
        let picked = words.public_stun(&state.prefs.settings.call_public_stun).map(|s| s.id.clone()).unwrap_or_default();
        let label = if words.public_stun_label.is_empty() { t("settings.calls.which_service") } else { words.public_stun_label.as_str() };
        let all: Vec<Level> = words.public_stun.iter().map(|s| Level::new(s.id.as_str(), s.name.as_str(), "")).collect();
        let to = levels::plain(ui, theme, hint, "call_service", label, "settings.calls.service_hint", &all, &picked, &[t("settings.calls.service_hint")]);
        if to.is_some() || state.prefs.settings.call_public_stun.is_empty() {
            state.prefs.settings.call_public_stun = to.unwrap_or(picked);
            state.prefs.settings_dirty = true;
        }
    }
}
