//! The unlock rules (docs/design/base-service.md, rung 1 piece 1c, 2026-12-15).
//!
//! ONE HOLDER. The base service holds the person's identity unlocked ([`Held`]), and that is the only
//! unlocked copy it keeps: the pipe check signs with it, and each tool window gets a copy of it
//! (`AppConfig::apply_held`) instead of opening the key store again, so a lock reaches every copy.
//! The key's holder wipes its 32 bytes when the last copy drops (src/net/keys.rs), so locking is
//! dropping them all: the held one ([`Held::take`]) and every window's ([`lock_state`]).
//!
//! THE PERSON'S CHOICE ([`open_by_choice`]). The identity opens the way the person chose it unlocks,
//! by the app's own start-up rules (`AppConfig::apply_to_gui_state`), never in a way the app would not:
//! "Remember on this device" (and a key from before passphrases) opens without asking; Quick PIN and
//! Always ask stay locked until the person types theirs into the unlock window, a tool window drawing
//! the app's own unlock forms (gui/widgets/passphrase_modal.rs, [`form`]). The PIN and the passphrase
//! never cross the pipe.
//!
//! HOW LONG ([`LockAfter`]). Unlocked, it stays unlocked until the person signs out of the computer or
//! restarts it (the process ends, and its memory with it), locks it (the tray's Lock from piece 1e,
//! `HumanityOS --lock`), or reaches the time they chose (`lock_after_minutes` in config.json, Settings,
//! Account): the operator's answer 4, "Default until sign-out. Like how Steam is always on for me."
//! The time counts on the wall clock from the unlock, and while one is set the base service looks at
//! least once a minute ([`CHECK_AT_LEAST_EVERY`]; a wait's timer may not count the time a computer
//! sleeps), so a computer that slept past it locks within a minute of waking.
//!
//! NOT YET: until piece 1f the game holds a key of its own and unlocks it itself, so this lock and
//! this time reach the base service's copy alone; from 1f the game signs through the base service and
//! holds none.

use crate::gui::{GuiState, PassphraseMode};
use crate::net::keys::IdentityKeys;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

/// While a lock-after time runs, the event loop wakes at least this often to look at the wall clock
/// (the module notes); with none set it sleeps until something happens.
pub const CHECK_AT_LEAST_EVERY: Duration = Duration::from_secs(60);

/// The page name of the unlock window (a tool window, opened only by [`humanity_protocol::pipe::ToBase::Unlock`]).
pub const UNLOCK_PAGE: &str = "unlock";

/// The identity this base service holds unlocked, shared by the pipe's threads and the event loop.
#[derive(Clone, Default)]
pub struct Held(Arc<Mutex<Option<IdentityKeys>>>);

impl Held {
    /// A copy to use and drop (signing a pipe check, giving a window the key). `None`: locked.
    pub fn get(&self) -> Option<IdentityKeys> {
        self.slot().clone()
    }

    /// Hold this identity (an unlock), in place of any held before.
    pub fn set(&self, keys: IdentityKeys) {
        *self.slot() = Some(keys);
    }

    /// Lock: the held copy goes; `true` when one was held. The key's memory is wiped once every
    /// window's copy has gone as well ([`lock_state`]).
    pub fn take(&self) -> bool {
        self.slot().take().is_some()
    }

    /// The slot, even after a thread panicked while holding it: a lock must always reach the key.
    fn slot(&self) -> MutexGuard<'_, Option<IdentityKeys>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// What an unlock does, by the way the person chose the identity unlocks.
pub enum Way {
    /// Opened without asking: remembered on this device, or a key from before passphrases.
    Opened(IdentityKeys),
    /// The unlock window asks, with this form (the PIN, or the passphrase).
    Ask(PassphraseMode),
    /// There is no identity on this computer to unlock.
    Nothing,
}

/// Open the identity the way the person chose, from config.json as it is now (the choice may have
/// changed since the base service started): the app's own start-up rules on a scratch state, of
/// which only the key is kept.
pub fn open_by_choice() -> Way {
    let config = crate::config::AppConfig::load();
    let mut state = GuiState::default();
    config.apply_to_gui_state(&mut state);
    match state.identity.identity_keys.take() {
        Some(keys) => Way::Opened(keys),
        None => form(&state).map_or(Way::Nothing, Way::Ask),
    }
}

/// Which form the unlock window asks with: the PIN while Quick PIN is chosen and its sealed copy is
/// there, else the passphrase while there is a passphrase-sealed key; `None` with nothing to unlock.
/// (The PIN form offers the passphrase too, as it does in the app.)
pub fn form(state: &GuiState) -> Option<PassphraseMode> {
    use humanity_core::auto_unlock::AutoUnlockMode;
    if state.identity.auto_unlock_mode == AutoUnlockMode::KeychainPin && !state.identity.pin_encrypted_seed.is_empty() {
        return Some(PassphraseMode::PinUnlock);
    }
    (!state.identity.encrypted_private_key.is_empty()).then_some(PassphraseMode::Unlock)
}

/// Lock a tool window's state: its copy of the key goes, and what was opened with it: the message
/// store (its file key and the messages read; the Identity window reads it for recovery through
/// trusted people, piece 1f step 2) and the keys pinned from key cards. (What is typed into an unlock
/// form stays: the unlock window is where a locked identity is opened again.)
pub fn lock_state(state: &mut GuiState) {
    state.identity.identity_keys = None;
    state.chat.dm_store = None;
    state.identity.key_cards = Default::default();
    state.identity.peer_kyber_keys.clear();
}

/// When the held identity locks by itself: `minutes` after it was unlocked, or never (0).
#[derive(Default)]
pub struct LockAfter {
    minutes: u32,
    unlocked_at: Option<SystemTime>,
}

impl LockAfter {
    pub fn new(minutes: u32) -> LockAfter {
        LockAfter { minutes, unlocked_at: None }
    }

    /// The person chose another time (a settings change): it counts from the same unlock.
    pub fn set_minutes(&mut self, minutes: u32) {
        self.minutes = minutes;
    }

    pub fn unlocked(&mut self, now: SystemTime) {
        self.unlocked_at = Some(now);
    }

    pub fn locked(&mut self) {
        self.unlocked_at = None;
    }

    /// How long until it locks, from `now`: `None` while locked or with no time chosen; zero once due.
    /// A clock set back before the unlock counts from the unlock as if no time had passed.
    pub fn left(&self, now: SystemTime) -> Option<Duration> {
        let at = self.unlocked_at?;
        if self.minutes == 0 {
            return None;
        }
        let due = at + Duration::from_secs(u64::from(self.minutes) * 60);
        Some(due.duration_since(now).unwrap_or(Duration::ZERO))
    }
}

/// The lock-after time a settings change names (`lock_after_minutes`, piece 1b's merge patch): `None`
/// when the change does not name it; a removed or unreadable value is the default, 0.
pub fn minutes_in(patch: &serde_json::Value) -> Option<u32> {
    let value = patch.get("lock_after_minutes")?;
    Some(value.as_u64().map_or(0, |m| u32::try_from(m).unwrap_or(u32::MAX)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Locking leaves no copy of the key behind: the held one and every window's go, so the key's
    /// holder wipes its bytes, and so does what a window opened with it (the message store, the pinned
    /// keys). Seen red 2026-12-15 with `lock_state` left empty: the window's copy still held the key;
    /// and 2026-12-16 with only the key dropped: the Identity window's message store stayed open.
    #[test]
    fn a_lock_leaves_no_copy_of_the_key() {
        let probe = IdentityKeys::generate();
        let held = Held::default();
        held.set(probe.clone());
        let mut window = GuiState::default();
        window.identity.identity_keys = held.get();
        // Opened with the key (a test build's store lives in its stand-in folder): no holder of it.
        window.chat.dm_store = Some(crate::net::dm_store::DmStore::load(&probe, &probe.public_key_hex(), "wss://lock-test.example"));
        window.identity.peer_kyber_keys.insert("someone".into(), "their key".into());
        assert_eq!(probe.holders(), 3, "the probe, the held copy and the window's");

        let signing = held.get();
        assert_eq!(probe.holders(), 4, "a pipe check signing at the moment of the lock");
        assert!(held.take());
        lock_state(&mut window);
        assert!(window.chat.dm_store.is_none(), "the message store opened with the key goes with it");
        assert!(window.identity.peer_kyber_keys.is_empty() && window.identity.key_cards.pins.is_none(), "so do the pinned keys");
        drop(signing);
        assert_eq!(probe.holders(), 1, "only the test's own probe is left: the key's memory is wiped with it");
        assert!(held.get().is_none());
        assert!(!held.take(), "a second lock finds nothing");
    }

    /// The unlock window asks with the PIN only while Quick PIN is chosen and its sealed copy is there,
    /// else with the passphrase; with no sealed key there is nothing to unlock. Seen red 2026-12-15 with
    /// the sealed copy's check left out: Quick PIN with no copy asked for the PIN.
    #[test]
    fn the_unlock_window_asks_the_way_the_person_chose() {
        use humanity_core::auto_unlock::AutoUnlockMode;
        let mut state = GuiState::default();
        assert_eq!(form(&state), None, "no identity");
        state.identity.encrypted_private_key = "sealed".into();
        assert_eq!(form(&state), Some(PassphraseMode::Unlock));
        state.identity.auto_unlock_mode = AutoUnlockMode::KeychainPin;
        assert_eq!(form(&state), Some(PassphraseMode::Unlock), "Quick PIN chosen, but its sealed copy is gone");
        state.identity.pin_encrypted_seed = "pin-sealed".into();
        assert_eq!(form(&state), Some(PassphraseMode::PinUnlock));
        state.identity.auto_unlock_mode = AutoUnlockMode::AlwaysPrompt;
        assert_eq!(form(&state), Some(PassphraseMode::Unlock), "Always ask asks for the passphrase");
    }

    /// The lock-after time: none by default (until sign-out or restart), counted from the unlock,
    /// changed from the same unlock, due at its end, and nothing while locked.
    #[test]
    fn the_lock_after_time_counts_from_the_unlock() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let mut after = LockAfter::default();
        after.unlocked(t0);
        assert_eq!(after.left(t0 + Duration::from_secs(86_400 * 365)), None, "the default: until sign-out or restart");

        after.set_minutes(15);
        assert_eq!(after.left(t0), Some(Duration::from_secs(900)));
        assert_eq!(after.left(t0 + Duration::from_secs(600)), Some(Duration::from_secs(300)));
        assert_eq!(after.left(t0 + Duration::from_secs(5_000)), Some(Duration::ZERO), "a computer that slept past it locks at once");
        assert_eq!(after.left(t0 - Duration::from_secs(60)), Some(Duration::from_secs(960)), "a clock set back");
        after.set_minutes(5);
        assert_eq!(after.left(t0 + Duration::from_secs(600)), Some(Duration::ZERO), "a shorter time chosen after it had passed");

        after.locked();
        assert_eq!(after.left(t0), None);
    }

    /// A settings change names the time, removes it (the default), or does not name it. Seen red
    /// 2026-12-15 with a removed time read as not named: the base service kept the old time.
    #[test]
    fn a_settings_change_names_the_lock_after_time() {
        assert_eq!(minutes_in(&serde_json::json!({"lock_after_minutes": 30})), Some(30));
        assert_eq!(minutes_in(&serde_json::json!({"lock_after_minutes": null})), Some(0));
        assert_eq!(minutes_in(&serde_json::json!({"lock_after_minutes": "soon"})), Some(0));
        assert_eq!(minutes_in(&serde_json::json!({"fov": 70})), None);
    }
}
