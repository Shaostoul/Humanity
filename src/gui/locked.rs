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

/// `words`, with a button under them: Unlock where there is a key to unlock, by the form that key asks for; else the way to an account.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, words: &str) {
    widgets::alert(ui, theme, widgets::AlertKind::Info, words);
    ui.add_space(theme.spacing_sm);
    let Some(form) = form(state) else {
        // This computer holds none yet: Settings, Account makes one or brings one back.
        if state.identity.identity_keys.is_none() && widgets::Button::primary(t("sign_in.set_up")).hint("sign_in.set_up_hint").show(ui, theme) {
            state.go_to(super::history::Place::settings(super::SettingsCategory::Account), super::How::From);
        }
        return;
    };
    let label = if matches!(form, PassphraseMode::PinUnlock) { t("chat.page.unlock_pin") } else { t("chat.page.unlock_passphrase") };
    if widgets::Button::primary(label).hint("chat.page.unlock_hint").show(ui, theme) {
        state.identity.passphrase_mode = form;
        state.identity.passphrase_needed = true;
        state.identity.passphrase_status.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::pages::{earnings, notes, orgs, stuff, test_clicks::{Draw, Kit}};
    use crate::gui::{GuiPage, SettingsCategory};

    /// A PAGE THAT NEEDS THE ACCOUNT ALWAYS HAS A BUTTON THAT LEADS TO IT: the unlock form where the key is here and locked, and Settings,
    /// Account where there is none yet (until 2027-01-01 such a page said it was locked and had nothing to press).
    #[test]
    fn a_locked_page_leads_to_the_key_or_to_an_account() {
        let pages: [(&str, Draw); 4] = [("Notes", notes::draw), ("Stuff", stuff::draw), ("Organisations", orgs::draw), ("Earnings", earnings::draw)];
        for (name, draw) in pages {
            let kit = Kit::new(draw);
            let mut nobody = GuiState::default();
            kit.click(&mut nobody, t("sign_in.set_up"));
            assert!(nobody.shell.active_page == GuiPage::Settings, "{name}: Settings opens");
            assert!(nobody.prefs.settings.scroll_to_section == Some(SettingsCategory::Account), "{name}: at the account");

            let mut locked = GuiState::default();
            locked.identity.encrypted_private_key = "sealed".to_string();
            assert!(!kit.drawn(&mut locked, t("sign_in.set_up")), "{name}: an account is here");
            kit.click(&mut locked, t("chat.page.unlock_passphrase"));
            assert!(locked.identity.passphrase_needed && matches!(locked.identity.passphrase_mode, PassphraseMode::Unlock), "{name}: the passphrase is asked for");
        }
    }
}
