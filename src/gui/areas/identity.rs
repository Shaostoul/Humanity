//! Identity, unlocking and keys: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.identity.<field>`. The area's fields, as the design's sort names them: Identity, unlocking and keys.

#[allow(unused_imports)]
use crate::gui::*;

pub struct IdentityArea {
    /// "Link a device" QR (Settings > Account, v0.837): when true, the account
    /// panel renders a scannable QR of this identity's backup JSON so a phone can
    /// adopt it. Only ever shown behind the passphrase-gated seed reveal (it
    /// encodes the seed). Transient (not persisted).
    pub link_device_qr_show: bool,
    /// Cached QR texture keyed by the payload it was built for, so we build it
    /// once (not every frame) while shown and rebuild only if the identity
    /// changes. Transient; GuiState is not serialized.
    pub link_device_qr: Option<(String, egui::TextureHandle)>,
    /// Servers whose account this identity erased (`connections::erased_entry`, BUG-135), and
    /// whether the erase finished: never dialed by themselves, only by the Chat page's Connect.
    /// Kept in the config.
    pub account_erased_on: std::collections::BTreeMap<String, EraseOutcome>,
    /// Set to true when identity has been restored from the recovery phrase and WS needs reconnect.
    pub identity_recovered: bool,
    /// The unlocked identity: the key holder (src/net/keys.rs), `None` while locked. It signs, opens
    /// direct messages and derives the sealed files' keys, and never hands out the secret.
    pub identity_keys: Option<crate::net::keys::IdentityKeys>,
    /// Whether a passphrase prompt is needed before the key is usable.
    pub passphrase_needed: bool,
    /// What mode the passphrase prompt is in.
    pub passphrase_mode: PassphraseMode,
    /// Input field for the passphrase.
    pub passphrase_input: String,
    /// Input field for confirming a new passphrase.
    pub passphrase_confirm: String,
    /// Input field for the old passphrase (change mode).
    pub passphrase_old_input: String,
    /// Status/error message for the passphrase prompt.
    pub passphrase_status: String,
    /// The encrypted private key (base64), persisted through save cycles.
    pub encrypted_private_key: String,
    /// The PBKDF2 salt (base64), persisted through save cycles.
    pub key_salt: String,
    /// PBKDF2 iteration count the current vault was encrypted with.
    /// Defaults to `PBKDF2_ITERATIONS_LEGACY` (100_000) for vaults written
    /// before v0.277.0; new encryptions set it to `PBKDF2_ITERATIONS_NEW`
    /// (600_000). The Unlock site re-encrypts to the new count on the
    /// next successful unlock — silent one-time migration per vault.
    pub key_iterations: u32,
    /// User's chosen unlock mode: AlwaysPrompt / Keychain / KeychainPin.
    /// Default is AlwaysPrompt — opt-in is explicit.
    pub auto_unlock_mode: humanity_core::auto_unlock::AutoUnlockMode,
    /// AES-GCM blob of the seed encrypted with `PIN ‖ device_key`. Empty
    /// when KeychainPin mode is not set up. Persisted in AppConfig.
    pub pin_encrypted_seed: String,
    /// PBKDF2 salt for the PIN-encrypted seed (base64). Empty when unset.
    pub pin_salt: String,
    /// What the person chose that needs a passphrase first: once it is set, this unlock mode follows
    /// (widgets/passphrase_modal.rs `ask_password_then`).
    pub after_passphrase: Option<humanity_core::auto_unlock::AutoUnlockMode>,
    /// Why a passphrase is asked for a new account, by its words' key: the computer could not keep it.
    pub passphrase_why: Option<&'static str>,
    /// "Remember on this device" checkbox state on the unlock modal —
    /// when true and the modal completes successfully, the seed is
    /// stashed in the OS keychain and `auto_unlock_mode` flips to
    /// `Keychain`. Resets to false after each modal close.
    pub remember_on_device: bool,
    /// Unlock on App Launch's words for a switch or forget that did not fully happen (Settings shows it, with Try again).
    pub unlock_alert: Option<&'static str>,
    /// The start screen's offer of a kept identity, and the newest copy Start fresh hid (widgets/identity_restore.rs).
    pub identity_restore: Option<crate::gui::widgets::identity_restore::Offer>,
    pub identity_restore_dismissed_ms: u64,
    /// How long the base service keeps the identity unlocked, in minutes; 0: until sign-out or
    /// restart (config.json's `lock_after_minutes`, rung 1 piece 1c).
    pub lock_after_minutes: u32,
    /// True while the passphrase-unlock worker runs the 600k-iter PBKDF2 OFF
    /// the UI thread (v0.306.0). Drives the "Unlocking…" spinner + disables the
    /// button so the click can't re-fire. Previously the PBKDF2 ran inline on
    /// the click → ~200ms–1s UI freeze on every unlock.
    pub passphrase_unlocking: bool,
    /// Receiver for the background unlock result: `Ok((seed_bytes, optional
    /// (encrypted, salt, iters) when a legacy 100k vault was re-encrypted to
    /// 600k in the worker))`, or `Err(message)` for a wrong passphrase. Drained
    /// each frame by `draw_unlock`; the cheap post-steps (keychain stash,
    /// apply_pq_identity, save) then run on the main thread.
    #[cfg(feature = "native")]
    pub passphrase_unlock_rx: Option<
        std::sync::mpsc::Receiver<Result<(Vec<u8>, Option<(String, String, u32)>), String>>,
    >,
    /// True while the PIN-unlock worker runs `decrypt_seed_with_pin` (PBKDF2)
    /// off the UI thread (v0.307.0). Mirrors `passphrase_unlocking` for the PIN
    /// path (per-launch for KeychainPin users — the same freeze class).
    pub pin_unlocking: bool,
    /// Background PIN-unlock result: `Ok(seed_bytes)` or `Err(message)`.
    #[cfg(feature = "native")]
    pub pin_unlock_rx: Option<std::sync::mpsc::Receiver<Result<Vec<u8>, String>>>,
    /// PIN entry buffer (active digit-only field on the PinSetup /
    /// PinUnlock / PinChange modal forms).
    pub pin_input: String,
    /// Confirm-PIN entry buffer for PinSetup / PinChange.
    pub pin_confirm: String,
    /// Current-PIN entry buffer for PinChange.
    pub pin_old_input: String,
    /// Status/error text displayed under the PIN entry fields.
    pub pin_status: String,
    /// Our key card (2026-10-22, core/key_card.rs): our Kyber768 (ML-KEM-768) key, derived from
    /// the BIP39 seed, signed by our Dilithium3 identity, as the JSON sent with every sign-in.
    /// Signed on recovery/unlock (`apply_pq_identity`, engine/key_cards.rs `sign_own_card`);
    /// empty until then. The Kyber secret re-derives from the seed on demand and is never stored.
    pub own_key_card: String,
    /// Peer Dilithium pubkey hex -> the Kyber768 key (base64) to seal to them: ONLY a key from a
    /// key card this app checked itself and pinned, never one a server merely said
    /// (engine/key_cards.rs keeps it). A person whose key changed is left out until the change is
    /// accepted. Every seal to a person reads this map.
    pub peer_kyber_keys: std::collections::HashMap<String, String>,
    /// Key cards: the pins, what was asked of the servers, who has none (engine/key_cards.rs).
    pub key_cards: crate::engine::key_cards::KeyCardsState,
    /// The scanner, while it is open: what it is for, the camera's question and the camera itself
    /// (gui/scan/mod.rs, 2026-12-08).
    pub scan: crate::gui::scan::Scanner,
    /// Account export/erase UI transients (sovereignty, 2026-08-23).
    pub account_export_status: String,
    /// Worker-thread result for POST /api/account/export. None when no
    /// request is in flight. Never persisted: GuiState is not serialized.
    pub account_export_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub account_delete_confirm_input: String,
    /// An admin erases another person's data (10i, 2026-10-10): the member list's confirm and receipt.
    pub admin_erase: crate::net::admin_erase::AdminEraseUi,
    /// How many days the active server remembers an erased account (BUG-135), exactly as the
    /// server sent it in `server_settings_state`; None when it has not, which includes a relay
    /// too old to have the setting. Settings > Account says the sentence only when this is
    /// known (review finding 6): a client must not promise what a server may not do.
    pub erase_memory_days: Option<i64>,
    /// Settings > Account > Recovery through trusted people: choosing them and
    /// sending the pieces, helping someone back in, and asking for help on a
    /// new device (pages/settings/recovery.rs). Memory only, never saved.
    pub recovery: crate::gui::pages::settings::recovery::RecoveryState,
}

impl IdentityArea {
    /// An account the computer's own key store alone keeps (2027-01-01): no passphrase was ever set,
    /// so there is none to type (docs/reference/cryptography.md, Auto-unlock).
    pub fn kept_by_device_alone(&self) -> bool {
        self.encrypted_private_key.is_empty() && self.auto_unlock_mode == humanity_core::auto_unlock::AutoUnlockMode::Keychain
    }

    /// Whether this device keeps an account, open or locked: what is here when the app starts again.
    pub fn kept_here(&self) -> bool {
        !self.encrypted_private_key.is_empty() || self.kept_by_device_alone()
    }

    /// Whether there is an account on this device at all: open now, or kept here locked.
    pub fn has_account(&self) -> bool {
        self.identity_keys.is_some() || self.kept_here()
    }

    /// An account is kept here and is not open.
    pub fn locked(&self) -> bool {
        self.identity_keys.is_none() && self.kept_here()
    }
}

impl Default for IdentityArea {
    fn default() -> Self {
        Self {
            link_device_qr_show: false,
            link_device_qr: None,
            account_erased_on: std::collections::BTreeMap::new(),
            identity_recovered: false,
            identity_keys: None,
            passphrase_needed: false,
            passphrase_mode: PassphraseMode::Unlock,
            passphrase_input: String::new(),
            passphrase_confirm: String::new(),
            passphrase_old_input: String::new(),
            passphrase_status: String::new(),
            encrypted_private_key: String::new(),
            key_salt: String::new(),
            key_iterations: crate::config::PBKDF2_ITERATIONS_NEW,
            auto_unlock_mode: humanity_core::auto_unlock::AutoUnlockMode::AlwaysPrompt,
            pin_encrypted_seed: String::new(),
            pin_salt: String::new(),
            remember_on_device: false,
            after_passphrase: None,
            passphrase_why: None,
            unlock_alert: None,
            identity_restore: None,
            identity_restore_dismissed_ms: 0,
            lock_after_minutes: 0,
            passphrase_unlocking: false,
            #[cfg(feature = "native")]
            passphrase_unlock_rx: None,
            pin_unlocking: false,
            #[cfg(feature = "native")]
            pin_unlock_rx: None,
            pin_input: String::new(),
            pin_confirm: String::new(),
            pin_old_input: String::new(),
            pin_status: String::new(),
            own_key_card: String::new(),
            peer_kyber_keys: std::collections::HashMap::new(),
            key_cards: Default::default(),
            scan: Default::default(),
            account_export_status: String::new(),
            account_export_rx: None,
            account_delete_confirm_input: String::new(),
            admin_erase: Default::default(),
            erase_memory_days: None,
            recovery: Default::default(),
        }
    }
}
