//! The first run's offer of staying connected while the app is closed (2026-11-30,
//! docs/design/mobile-pilot.md gap C1 (a); docs/design/notifications.md section 13).
//!
//! WHY. Staying connected (`notifications::stay_connected`, Android rung A4) is OFF unless the
//! person turns it on, and until today it lived only in Settings, Notifications, so a new person on
//! a phone got no messages while the app was closed and never knew why. Now the first run asks once,
//! on a phone, right after the person chose a server (with no server nothing could arrive): what it
//! does and what it costs in plain words, Turn on or Not now. It stays off unless they choose Turn
//! on; Settings keeps the switch either way. Turn on asks Android to allow notifications (Android
//! 13 and later) and starts the service at once, while the app is on the screen, as Android 12 and
//! later require.
//!
//! The step is numbered [`STEP`] (4) though it comes between the identity step (2) and the ready
//! step (3), so everything that names the ready step 3 is unchanged.

use egui::RichText;

use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;

/// This step's number in `GuiState.shell.onboarding_step`.
pub(crate) const STEP: u8 = 4;
/// The window after Join's (title_begin.rs): where to go first.
const READY: u8 = super::begin::WHERE;

/// Whether the first run offers staying connected: on a phone (it does nothing elsewhere), and
/// only with a server to be told by (with none, nothing could arrive): the one the chat dials by itself
/// once the setup is done, or one chosen on the server step.
pub(crate) fn offered(state: &GuiState) -> bool {
    humanity_core::platform::device::phone() && (state.servers.server_connected || state.dial_address().is_some())
}

/// The step after the account is there, made or brought: this one when it is offered, else where to go first.
pub(crate) fn after_identity(state: &GuiState) -> u8 {
    if offered(state) {
        STEP
    } else {
        READY
    }
}

/// The person's answer: on or off, then where to go first. Off leaves the setting as it was (off,
/// unless they turned it on in Settings before, which a first run cannot have). Either answer asks
/// Android to allow notifications (2026-12-01): without that, Android 13 and later show none at
/// all, with the app open in the background as much as closed, and the step's words
/// (`onboarding.stay_notices`) have just said why. Until 2026-12-01 only Turn on asked, so a person
/// who said Not now never got a notice (BUG-447).
pub(crate) fn choose(state: &mut GuiState, on: bool) {
    crate::notifications::stay_connected::ask_for_notices();
    if on {
        state.prefs.settings.notifications.stay_connected = true;
        // Back by itself after a restart or an update while it is on (BUG-462).
        crate::notifications::stay_connected::follow_restarts(true);
        if !crate::notifications::stay_connected::apply(true) {
            // Refused (Android 12 and later refuse from the background): it starts with the app
            // next time (src/android.rs), and Settings, Notifications says so.
            log::info!("first run: staying connected was chosen, Android refused to start it now");
        }
    }
    state.shell.onboarding_step = READY;
}

/// Draw the step.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing_lg);
        ui.label(RichText::new(t("onboarding.stay_title")).size(theme.font_size_title).color(theme.accent()));
        ui.add_space(theme.spacing_md);
        for key in ["onboarding.stay_body", "onboarding.stay_private", "onboarding.stay_notices", "onboarding.stay_later"] {
            ui.label(RichText::new(t(key)).size(theme.font_size_body).color(theme.text_secondary()));
            ui.add_space(theme.spacing_sm);
        }
        ui.add_space(theme.spacing_md);
        if with_hint(ui, "onboarding.stay_on_hint", |ui| widgets::primary_button(ui, theme, t("onboarding.stay_on"))) {
            choose(state, true);
        }
        ui.add_space(theme.spacing_sm);
        if with_hint(ui, "onboarding.stay_off_hint", |ui| crate::gui::widgets::touch::small_button(ui, t("onboarding.stay_off")).clicked()) {
            choose(state, false);
        }
        ui.add_space(theme.spacing_md);
    });
}

#[cfg(test)]
#[path = "title_stay_tests.rs"]
mod tests;
