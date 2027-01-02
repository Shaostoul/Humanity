//! What a page shows while the account's key is locked: what is kept behind it, and the button that opens it (2027-01-01,
//! docs/design/page-walk-2027-01.md: pages said "Unlock your key" and had no way to do it). The website's is /shared/sign-in.js.

use super::theme::Theme;
use super::{widgets, GuiState, PassphraseMode};
use humanity_core::i18n::t;

/// Which form opens the key, for a page here and for the base service's unlock window (src/base/unlock.rs): the PIN while Quick PIN is
/// chosen and its sealed copy is there, else the passphrase while there is a passphrase-sealed key; `None` with nothing to unlock. (The PIN
/// form offers the passphrase too.)
pub fn form(state: &GuiState) -> Option<PassphraseMode> {
    use humanity_core::auto_unlock::AutoUnlockMode;
    if state.identity.auto_unlock_mode == AutoUnlockMode::KeychainPin && !state.identity.pin_encrypted_seed.is_empty() {
        return Some(PassphraseMode::PinUnlock);
    }
    (!state.identity.encrypted_private_key.is_empty()).then_some(PassphraseMode::Unlock)
}

/// `words`, with Unlock under them where there is a key to unlock. The form it opens is the one their key asks for.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, words: &str) {
    widgets::alert(ui, theme, widgets::AlertKind::Info, words);
    let Some(form) = form(state) else { return };
    ui.add_space(theme.spacing_sm);
    let label = if matches!(form, PassphraseMode::PinUnlock) { t("chat.page.unlock_pin") } else { t("chat.page.unlock_passphrase") };
    if widgets::Button::primary(label).hint("chat.page.unlock_hint").show(ui, theme) {
        state.identity.passphrase_mode = form;
        state.identity.passphrase_needed = true;
        state.identity.passphrase_status.clear();
    }
}
