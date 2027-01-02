//! Settings > Safety > What is protected, and what is not (2026-12-08, gap F3 of
//! docs/design/mobile-pilot.md): one sentence and one button that opens the short page in plain
//! words in the Library (docs/user/what_is_protected.md, copied into data/library/ by
//! scripts/build-library.js under the slug `what-is-protected`).
//!
//! WHY. The page says what the apps keep private and what they cannot, for people new to
//! technology: rooms are not sealed, what a server knows at the moment you send, that the recovery
//! phrase is the account, a shared phone, who sees a bug report's sender, and what nobody can
//! protect and why. The first run's welcome step links it (pages/title.rs), and so does this
//! section, first on the page where a person goes to feel safe.
//!
//! The website's Safety panel mirrors it (web/chat/chat-privacy.js `protectedPageSafetyHtml`). Words
//! and the button's hint by key (`protected_page.*` in data/i18n/en.json). Child of safety.rs.

use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

/// The section, drawn first on Settings > Safety (after the protected setup's line, while that is
/// on), online or not: the page is the project's, not a server's.
pub(crate) fn draw_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::card_wide(ui, theme, |ui| {
        let mut pressed = false;
        widgets::settings_row(ui, theme, t("protected_page.heading"), |ui| {
            let shown = ui.scope(|ui| widgets::Button::secondary(t("protected_page.open")).hint("protected_page.open_hint").show(ui, theme));
            #[cfg(test)]
            tests::record_button(shown.response.rect);
            pressed = shown.inner;
        });
        widgets::setting_hint(ui, theme, state.prefs.settings.hint_display, t("protected_page.body"));
        if pressed {
            let ctx = ui.ctx().clone();
            // Outside the first run this opens the Library on the page (bottom_strip.rs).
            crate::gui::bottom_strip::open_library_doc(&ctx, state, super::title::PROTECTED_SLUG, "protected_page.body");
        }
    });
    ui.add_space(theme.spacing_sm);
}

#[cfg(test)]
#[path = "safety_what_is_protected_tests.rs"]
mod tests;
