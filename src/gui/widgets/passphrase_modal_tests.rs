// Child of widgets/passphrase_modal.rs (#[path]): Unlock on App Launch through the GUI's own
// switch (the second review of the Android key store fixes, 2026-11-20). Each test runs the
// function a button calls, with a stand-in key store and saves kept off disk, and measures what
// it leaves in the state and the store, never what it was told.
//
// RED FIRST, 2026-11-20, each against the code as the review found it (moved behind these
// functions unchanged):
// - always_ask_with_no_identity_switches: "Always ask with no identity is refused:
//   Err(\"unlock.stash_failed\")" (set_unlock_mode's own check refused it before anything).
// - a_failed_forget_is_said_and_try_again_finishes_it: "a retry that fails again says so: left:
//   Ok(())" (no retry existed: an already-selected Always ask did nothing; run against a Try
//   again that did nothing).
// - skip_drops_the_remember_tick: "Skip left the Remember tick on, so a later Reveal recovery
//   phrase would remember the seed unasked".
// - a_failed_remember_after_unlock_is_said_in_words: "the unlock dialog's failed Remember is only
//   a log line: []".

use super::*;
use humanity_core::auto_unlock::{AutoUnlockMode, KeychainSlot, SecretStore};

/// A key store that can refuse to keep or to forget.
#[derive(Default)]
struct Store {
    kept: std::collections::HashMap<String, [u8; 32]>,
    refuse_stash: bool,
    refuse_clear: bool,
    /// Says it keeps, and keeps nothing.
    forgets: bool,
}

fn entry(slot: KeychainSlot, pk: &str) -> String {
    format!("{slot:?}/{pk}")
}

impl SecretStore for Store {
    fn stash(&mut self, slot: KeychainSlot, pk: &str, secret: &[u8; 32]) -> Result<(), String> {
        if self.refuse_stash {
            return Err("java.security.ProviderException: Keystore operation failed".into());
        }
        if !self.forgets {
            self.kept.insert(entry(slot, pk), *secret);
        }
        Ok(())
    }
    fn load(&mut self, slot: KeychainSlot, pk: &str) -> Result<Option<[u8; 32]>, String> {
        Ok(self.kept.get(&entry(slot, pk)).copied())
    }
    fn clear(&mut self, slot: KeychainSlot, pk: &str) -> Result<(), String> {
        if self.refuse_clear {
            return Err("the keyring is locked".into());
        }
        self.kept.remove(&entry(slot, pk));
        Ok(())
    }
}

const PK: &str = "abcdef0123456789abcdef0123456789abcdef";

fn state(pk: &str) -> GuiState {
    crate::config::keep_saves_off_disk();
    let mut s = GuiState::default();
    s.profile.profile_public_key = pk.into();
    s
}

/// Switching to Always ask always works: with no identity loaded there is nothing to forget, and
/// the PIN blob still goes.
#[test]
fn always_ask_with_no_identity_switches() {
    let mut state = state("");
    state.identity.auto_unlock_mode = AutoUnlockMode::KeychainPin;
    state.identity.pin_encrypted_seed = "blob".into();
    state.identity.pin_salt = "salt".into();
    let got = set_unlock_mode_in(&mut Store::default(), &mut state, AutoUnlockMode::AlwaysPrompt, None, None);
    assert_eq!(got, Ok(()), "Always ask with no identity is refused: {got:?}");
    assert_eq!(state.identity.auto_unlock_mode, AutoUnlockMode::AlwaysPrompt);
    assert!(state.identity.pin_encrypted_seed.is_empty() && state.identity.pin_salt.is_empty(), "the PIN blob went with the mode");
    assert_eq!(state.identity.unlock_alert, None);
}

/// A forget that fails is said (Settings' alert), the switch still happens, and Try again
/// finishes it with no secret needed, taking the alert away.
#[test]
fn a_failed_forget_is_said_and_try_again_finishes_it() {
    let mut store = Store::default();
    let mut state = state(PK);
    state.identity.encrypted_private_key = "sealed with a passphrase".into();
    set_unlock_mode_in(&mut store, &mut state, AutoUnlockMode::Keychain, Some(&[1u8; 32]), None).unwrap();
    store.refuse_clear = true;
    assert_eq!(set_unlock_mode_in(&mut store, &mut state, AutoUnlockMode::AlwaysPrompt, None, None), Err("unlock.forget_failed"));
    assert_eq!(state.identity.auto_unlock_mode, AutoUnlockMode::AlwaysPrompt, "the switch still happens");
    assert_eq!(state.identity.unlock_alert, Some("unlock.forget_failed"), "Settings says so");
    assert_eq!(forget_other_modes_in(&mut store, &mut state), Err("unlock.forget_failed"), "a retry that fails again says so");
    store.refuse_clear = false;
    assert_eq!(forget_other_modes_in(&mut store, &mut state), Ok(()));
    assert_eq!(store.load(KeychainSlot::Seed, PK).unwrap(), None, "Try again left the seed Remember kept");
    assert_eq!(state.identity.unlock_alert, None, "the alert goes once it is forgotten");
}

/// Skipping the unlock dialog drops its Remember tick, so the next unlock that is not the
/// dialog's (Settings, Account's Reveal recovery phrase) cannot remember the seed unasked.
#[test]
fn skip_drops_the_remember_tick() {
    let mut state = state(PK);
    state.identity.passphrase_needed = true;
    state.identity.remember_on_device = true;
    state.identity.passphrase_input = "correct horse".into();
    skip_unlock(&mut state);
    assert!(!state.identity.remember_on_device, "Skip left the Remember tick on, so a later Reveal recovery phrase would remember the seed unasked");
    assert!(!state.identity.passphrase_needed && state.identity.passphrase_input.is_empty());
}

/// The unlock dialog's Remember tick that fails says so in words (a notice now, and Settings'
/// alert), never the store's own error, and changes nothing.
#[test]
fn a_failed_remember_after_unlock_is_said_in_words() {
    let mut store = Store { refuse_stash: true, ..Default::default() };
    let mut state = state(PK);
    remember_after_unlock(&mut store, &mut state, &[3u8; 32], 1.0);
    let words = humanity_core::i18n::t("unlock.stash_failed");
    let shown: Vec<&str> = state.shell.toasts.iter().map(|t| t.text.as_str()).collect();
    assert!(shown.contains(&words), "the unlock dialog's failed Remember is only a log line: {shown:?}");
    assert!(!shown.iter().any(|t| t.contains("Exception")), "the store's own error reached the screen: {shown:?}");
    assert_eq!(state.identity.unlock_alert, Some("unlock.stash_failed"));
    assert_eq!(state.identity.auto_unlock_mode, AutoUnlockMode::AlwaysPrompt, "nothing changed");
    assert!(store.kept.is_empty());
}

/// A state whose new account, made from `seed`, is open and not kept anywhere yet.
fn new_account(seed: [u8; 32]) -> GuiState {
    let mut s = state(PK);
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    s
}

/// The first hour's worst finding (2027-01-01, docs/design/first-hour-2027-01.md row 28): a new
/// account is kept by the computer at once, with no passphrase asked for, and is there when the app
/// starts again.
///
/// Seen red 2027-01-01 with an account only the computer keeps not counted as one: "the identity file says it holds
/// none".
#[test]
fn a_new_account_is_kept_by_the_computer() {
    let mut store = Store::default();
    let mut s = new_account([7u8; 32]);
    assert!(keep_new_in(&mut store, &mut s, true), "the new account is not kept");
    assert!(!s.identity.passphrase_needed, "a passphrase is asked for over the new words");
    assert_eq!(store.load(KeychainSlot::Seed, PK).unwrap(), Some([7u8; 32]), "the computer's key store holds the account's key");
    let saved = crate::config::identity_file::Identity::of_state(&s);
    assert!(saved.holds(), "the identity file says it holds none");
    let mut next = crate::config::AppConfig::default();
    saved.lay_into(&mut next);
    assert!(next.holds_account(), "the next start does not look for the account");
}

/// Where the computer cannot keep it, nothing is claimed: no key store, one that loses what it is
/// given, a portable install, and an account that stood behind a passphrase before.
///
/// Seen red 2027-01-01 with what the store gives back not compared: "a key store that loses it: said to be kept".
#[test]
fn an_account_the_computer_cannot_keep_asks_for_a_passphrase() {
    let none = Store { refuse_stash: true, ..Default::default() };
    let losing = Store { forgets: true, ..Default::default() };
    for (what, mut store, may) in [("no key store", none, true), ("a key store that loses it", losing, true), ("a portable install", Store::default(), false)] {
        let mut s = new_account([7u8; 32]);
        assert!(!keep_new_in(&mut store, &mut s, may), "{what}: said to be kept");
        assert!(!s.identity.kept_here() && store.kept.is_empty(), "{what}: taken for an account that is kept");
        assert_eq!(s.identity.unlock_alert, None, "{what}: an alert about a passphrase that was never set");
    }
    let mut store = Store::default();
    let mut s = new_account([8u8; 32]);
    s.identity.encrypted_private_key = "the account before, sealed".into();
    s.identity.key_salt = "salt".into();
    assert!(!keep_new_in(&mut store, &mut s, true), "an account behind a passphrase was replaced by one without");
    assert!(s.identity.encrypted_private_key.is_empty() && s.identity.key_salt.is_empty(), "what sealed the account before stands beside the new one's key");
}

/// Where a passphrase has to be asked for, the window says why, and only then.
///
/// Seen red 2027-01-01 with one reason said for another.
#[test]
fn a_passphrase_asked_for_a_new_account_says_why() {
    let none = Store { refuse_stash: true, ..Default::default() };
    for (why, mut store, may, had) in [
        ("passphrase.why_no_store", none, true, false),
        ("passphrase.why_beside_app", Store::default(), false, false),
        ("passphrase.why_had_one", Store::default(), true, true),
    ] {
        let mut s = new_account([7u8; 32]);
        if had {
            s.identity.encrypted_private_key = "the account before, sealed".into();
        }
        keep_or_ask_in(&mut store, may, &mut s);
        assert!(s.identity.passphrase_needed, "{why}: nothing keeps the account and nothing is asked");
        assert_eq!(s.identity.passphrase_why, Some(why));
        ask_password_then(&mut s, None);
        assert_eq!(s.identity.passphrase_why, None, "{why}: still said when a passphrase is set by choice");
    }
    let mut s = new_account([7u8; 32]);
    keep_or_ask_in(&mut Store::default(), true, &mut s);
    assert!(!s.identity.passphrase_needed && s.identity.passphrase_why.is_none(), "a kept account is asked about");
}

/// Nothing makes the computer forget an account only it keeps: Always ask and Quick PIN wait until
/// a passphrase is set, and then happen.
///
/// Seen red 2027-01-01 with the store told to forget it at once.
#[test]
fn the_only_copy_is_not_forgotten_before_a_passphrase_is_set() {
    let mut store = Store::default();
    let mut s = new_account([9u8; 32]);
    assert!(keep_new_in(&mut store, &mut s, true));
    assert_eq!(set_unlock_mode_in(&mut store, &mut s, AutoUnlockMode::AlwaysPrompt, None, None), Err("unlock.password_first"));
    assert_eq!(store.load(KeychainSlot::Seed, PK).unwrap(), Some([9u8; 32]), "Always ask threw the only copy away");
    ask_password_then(&mut s, Some(AutoUnlockMode::AlwaysPrompt));
    assert!(s.identity.passphrase_needed && s.identity.passphrase_mode == PassphraseMode::SetNew);
    s.identity.encrypted_private_key = "sealed".into(); // the window's Set passphrase
    after_password(&mut store, &mut s);
    assert_eq!(s.identity.auto_unlock_mode, AutoUnlockMode::AlwaysPrompt, "the passphrase they set is not asked for");
    assert!(store.kept.is_empty(), "the computer still opens it by itself");
}

/// An account only the computer kept, locked: its key store is asked once more, and when it has
/// nothing the 24 words are asked for, never a passphrase that was never set.
///
/// Seen red 2027-01-01 with nothing said when the store has lost the key.
#[test]
fn a_lost_key_asks_for_the_words_never_a_passphrase() {
    let mut store = Store::default();
    let mut s = new_account([5u8; 32]);
    assert!(keep_new_in(&mut store, &mut s, true));
    s.identity.identity_keys = None;
    assert!(s.identity.locked(), "an account that is here counts as none");
    ask_to_open_in(&mut store, &mut s);
    assert!(s.identity.identity_keys.is_some(), "the key store has the key and the account stays locked");
    s.identity.identity_keys = None;
    s.profile.profile_public_key = PK.into();
    store.kept.clear();
    ask_to_open_in(&mut store, &mut s);
    assert!(!s.identity.passphrase_needed, "asks for a passphrase nobody ever set");
    assert_eq!(s.identity.unlock_alert, Some("unlock.key_gone"));
    assert!(s.shell.active_page == crate::gui::GuiPage::Settings && s.prefs.settings.seed_phrase_show_recover, "the place for the 24 words is not open");
}
