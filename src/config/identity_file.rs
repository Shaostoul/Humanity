//! THE IDENTITY IN ITS OWN FILE (2026-12-01, after BUG-443).
//!
//! The desktop identity (the passphrase vault, its salt and iteration count, the public key, how
//! it unlocks at launch and the Quick PIN's copy of the seed) lives in `identity.json` beside
//! config.json, and only an identity action writes it: making an identity or restoring one from
//! the recovery phrase (the passphrase window's Encrypt), unlocking (the silent PBKDF2 upgrade and
//! the derived public key), changing the passphrase, choosing how it unlocks, setting or changing
//! the PIN, and the start screen's Restore my identity. Each writes the file whole
//! (`atomic_write`). An ordinary settings save (`AppConfig::save`, `save_soon`, `from_gui_state`)
//! cannot write it: config.json's identity fields are `skip_serializing`, so no settings change,
//! no test and no stray save can empty or replace an identity again. On 2026-12-01 lib tests
//! saved their own settings over the operator's config.json and emptied his identity; he
//! restored it from his recovery phrase and asked that it never happen again, to anyone.
//!
//! KEPT COPIES. An identity action that empties the file, or replaces it with a DIFFERENT identity
//! (another public key: "Yes, generate a new identity", or restoring another phrase over it),
//! first keeps the file it replaces as `identity.kept-<n>.json`, the newest three kept. A
//! passphrase change or a silent upgrade keeps no copy: it is the same identity, and a vault
//! still opened by a passphrase changed because it leaked must not stay on the disk. A file that
//! does not parse is kept whole before anything replaces it. There is no "erase my identity on
//! this device" action on the desktop today; when one is added, a confirmed erase is the only
//! action that may skip the copy. The start screen offers a kept copy back when the device has no
//! identity (gui/widgets/identity_restore.rs).
//!
//! THE ONE-TIME MOVE: an ACTIVE MIGRATION, a deliberate exception to the no-migration rule, TO
//! REMOVE AT v1.0 (like the PBKDF2 100k-to-600k one; docs/ai/storage.md). Every install before
//! this change keeps its identity in config.json; without the move each would lose it. On load,
//! when identity.json is missing and config.json still holds the identity, the identity is
//! written to identity.json whole and read back; the next settings save then drops the old fields
//! from config.json (and `identity_kept` keeps that config.json whole unless identity.json holds
//! the same identity). If the move fails, config.json keeps the identity for this run, the save
//! that drops it keeps `config.identity-kept.json`, and the next start offers it back.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::AppConfig;

/// The identity's file, beside config.json.
pub const FILE: &str = "identity.json";
/// A kept copy's name: `identity.kept-<n>.json`, n counting up.
pub(crate) const KEPT_PREFIX: &str = "identity.kept-";
/// How many kept copies stay (the newest).
const KEEP_LAST: usize = 3;

/// Everything that is the identity, not a preference.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Identity {
    /// The Dilithium3 identity's public key, hex (derived from the seed at unlock).
    #[serde(default)]
    pub public_key_hex: String,
    /// The passphrase vault: AES-256-GCM over the BIP39 seed, base64 (config.rs).
    #[serde(default)]
    pub encrypted_private_key: String,
    /// The vault's PBKDF2 salt, base64.
    #[serde(default)]
    pub key_salt: String,
    /// The vault's PBKDF2 iteration count.
    #[serde(default = "super::default_legacy_iterations")]
    pub key_iterations: u32,
    /// How the seed unlocks at launch (humanity_core::auto_unlock).
    #[serde(default)]
    pub auto_unlock_mode: humanity_core::auto_unlock::AutoUnlockMode,
    /// The Quick PIN's copy of the seed (useless without this device's key store).
    #[serde(default)]
    pub pin_encrypted_seed: String,
    /// The Quick PIN's PBKDF2 salt.
    #[serde(default)]
    pub pin_salt: String,
}

impl Identity {
    /// True when this holds an identity that can be unlocked (a vault or a PIN copy).
    pub fn holds(&self) -> bool {
        !self.encrypted_private_key.is_empty() || !self.pin_encrypted_seed.is_empty()
    }

    /// The same identity: the same public key, or the very same vault.
    fn same_as(&self, other: &Identity) -> bool {
        (!self.public_key_hex.is_empty() && self.public_key_hex == other.public_key_hex)
            || (!self.encrypted_private_key.is_empty() && self.encrypted_private_key == other.encrypted_private_key)
    }

    /// The identity a config holds (its in-memory fields).
    pub fn of_config(c: &AppConfig) -> Self {
        Self {
            public_key_hex: c.public_key_hex.clone(),
            encrypted_private_key: c.encrypted_private_key.clone(),
            key_salt: c.key_salt.clone(),
            key_iterations: c.key_iterations,
            auto_unlock_mode: c.auto_unlock_mode,
            pin_encrypted_seed: c.pin_encrypted_seed.clone(),
            pin_salt: c.pin_salt.clone(),
        }
    }

    /// Put this identity into a config's in-memory fields (which `apply_to_gui_state` reads).
    pub fn lay_into(&self, c: &mut AppConfig) {
        c.public_key_hex = self.public_key_hex.clone();
        c.encrypted_private_key = self.encrypted_private_key.clone();
        c.key_salt = self.key_salt.clone();
        c.key_iterations = self.key_iterations;
        c.auto_unlock_mode = self.auto_unlock_mode;
        c.pin_encrypted_seed = self.pin_encrypted_seed.clone();
        c.pin_salt = self.pin_salt.clone();
    }

    /// The identity the running app holds.
    pub fn of_state(s: &crate::gui::GuiState) -> Self {
        Self {
            public_key_hex: s.profile.profile_public_key.clone(),
            encrypted_private_key: s.identity.encrypted_private_key.clone(),
            key_salt: s.identity.key_salt.clone(),
            key_iterations: s.identity.key_iterations,
            auto_unlock_mode: s.identity.auto_unlock_mode,
            pin_encrypted_seed: s.identity.pin_encrypted_seed.clone(),
            pin_salt: s.identity.pin_salt.clone(),
        }
    }

    /// Put this identity into the running app, locked (the passphrase still opens it).
    pub fn lay_into_state(&self, s: &mut crate::gui::GuiState) {
        if !self.public_key_hex.is_empty() {
            s.profile.profile_public_key = self.public_key_hex.clone();
        }
        s.identity.encrypted_private_key = self.encrypted_private_key.clone();
        s.identity.key_salt = self.key_salt.clone();
        s.identity.key_iterations = self.key_iterations;
        s.identity.auto_unlock_mode = self.auto_unlock_mode;
        s.identity.pin_encrypted_seed = self.pin_encrypted_seed.clone();
        s.identity.pin_salt = self.pin_salt.clone();
    }
}

/// What a read of an identity file found.
#[derive(Debug)]
pub enum Read {
    Missing,
    /// There, but not an identity file (damaged): never written over without a kept copy.
    Unreadable,
    Held(Identity),
}

/// identity.json beside a config.json.
pub fn path_beside(config: &Path) -> PathBuf {
    config.with_file_name(FILE)
}

/// Read an identity file (identity.json, a kept copy, or an old config.json: serde reads the
/// identity's fields and ignores the rest).
pub fn read_at(path: &Path) -> Read {
    match std::fs::read_to_string(path) {
        Err(_) => Read::Missing,
        Ok(text) => match serde_json::from_str::<Identity>(&text) {
            Ok(id) => Read::Held(id),
            Err(_) => Read::Unreadable,
        },
    }
}

/// How many times this program has written identity.json (`save_at`). The base service compares it
/// after each event of its windows: a change means an identity action there wrote the file, and the
/// game is told to take the identity again (docs/design/base-service.md, piece 1f step 2).
static SAVES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many times this program has written identity.json (`SAVES`).
pub fn saves() -> u64 {
    SAVES.load(std::sync::atomic::Ordering::SeqCst)
}

/// THE ONLY WRITER OF identity.json: write `id` to `path` whole, after keeping the file it
/// replaces when that empties or replaces an identity. `why` names the identity action, for the
/// log (the values are never logged).
pub fn save_at(path: &Path, id: &Identity, why: &str) -> Result<(), String> {
    keep_if_replaced(path, id);
    let text = serde_json::to_string_pretty(id).map_err(|e| e.to_string())?;
    humanity_core::atomic_write::write_atomic(path, text.as_bytes())?;
    SAVES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    log::info!("Saved the identity to {} ({why})", path.display());
    Ok(())
}

/// An identity action in the running app: write the identity it holds now to identity.json
/// beside config.json. Off the disk for a test that asked (`keep_saves_off_disk`), as settings
/// saves are.
pub fn save_from_state(state: &crate::gui::GuiState, why: &str) {
    #[cfg(test)]
    if super::SAVES_OFF_DISK.with(|off| off.get()) {
        return;
    }
    let path = path_beside(&AppConfig::config_path());
    if let Err(e) = save_at(&path, &Identity::of_state(state), why) {
        log::warn!("Saving the identity to {} failed ({why}): {e}", path.display());
    }
}

/// Before `new` replaces the file at `path`: keep it when it is damaged, or holds an identity that
/// `new` empties or replaces with another.
fn keep_if_replaced(path: &Path, new: &Identity) {
    let replaced = match read_at(path) {
        Read::Missing => false,
        Read::Unreadable => std::fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false),
        Read::Held(old) => old.holds() && !(new.holds() && old.same_as(new)),
    };
    if replaced {
        keep_copy(path);
    }
}

/// The kept copies in `dir`, oldest first: (n, path).
pub(crate) fn kept_copies(dir: &Path) -> Vec<(u64, PathBuf)> {
    let mut out: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let n = name.strip_prefix(KEPT_PREFIX)?.strip_suffix(".json")?.parse::<u64>().ok()?;
            Some((n, e.path()))
        })
        .collect();
    out.sort();
    out
}

/// Copy the file at `path` whole to the next `identity.kept-<n>.json`, then drop all but the
/// newest [`KEEP_LAST`].
fn keep_copy(path: &Path) {
    let Some(dir) = path.parent() else { return };
    let next = kept_copies(dir).last().map(|(n, _)| n + 1).unwrap_or(1);
    let kept = dir.join(format!("{KEPT_PREFIX}{next}.json"));
    let result = std::fs::read(path).map_err(|e| e.to_string()).and_then(|bytes| humanity_core::atomic_write::write_atomic(&kept, &bytes));
    match result {
        Ok(()) => log::warn!("An identity action replaces the identity in {}; the file it replaces is kept whole at {}", path.display(), kept.display()),
        Err(e) => log::warn!("An identity action replaces the identity in {}, and keeping a copy at {} failed: {e}", path.display(), kept.display()),
    }
    let copies = kept_copies(dir);
    for (_, old) in copies.iter().take(copies.len().saturating_sub(KEEP_LAST)) {
        let _ = std::fs::remove_file(old);
    }
}

/// THE RESTORE OFFER'S COPY (gui/widgets/identity_restore.rs): the newest kept copy in `dir`
/// (`identity.kept-<n>.json`, or the `config.identity-kept.json` a settings save kept) that holds
/// an identity and was kept after `dismissed_ms` (ms since 1970: Start fresh remembers the copy
/// it hid). Returns (path, kept_ms), kept_ms being the copy's file time.
pub fn offer(dir: &Path, dismissed_ms: u64) -> Option<(PathBuf, u64)> {
    let candidates = kept_copies(dir).into_iter().map(|(_, p)| p).chain(std::iter::once(dir.join(super::identity_kept::KEPT_FILE)));
    let mut best: Option<(PathBuf, u64)> = None;
    for p in candidates {
        let Read::Held(id) = read_at(&p) else { continue };
        let kept_ms = std::fs::metadata(&p)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64);
        match kept_ms {
            Some(ms) if id.holds() && ms > dismissed_ms && best.as_ref().is_none_or(|(_, b)| ms > *b) => best = Some((p, ms)),
            _ => {}
        }
    }
    best
}

/// On load: lay identity.json's identity over a config read from `config_path`, or, the first
/// time, move the identity config.json still holds into identity.json (the one-time move above;
/// ACTIVE MIGRATION, remove at v1.0). A damaged identity.json is left as it is.
pub(super) fn lay_over(cfg: &mut AppConfig, config_path: &Path) {
    let path = path_beside(config_path);
    match read_at(&path) {
        Read::Held(id) => id.lay_into(cfg),
        Read::Unreadable => log::warn!("{} is damaged and is left as it is (an identity action keeps it whole before replacing it)", path.display()),
        Read::Missing => {
            let id = Identity::of_config(cfg);
            if !id.holds() {
                return;
            }
            let moved = save_at(&path, &id, "moved out of config.json, once").and_then(|_| match read_at(&path) {
                Read::Held(back) if back == id => Ok(()),
                _ => Err("it did not read back the same".to_string()),
            });
            match moved {
                Ok(()) => log::info!("The identity moved out of config.json into {} (the next settings save drops it from config.json)", path.display()),
                Err(e) => log::warn!("Moving the identity into {} failed: {e}. config.json keeps it this run; the save that drops it keeps a copy, offered back at the next start", path.display()),
            }
        }
    }
}

#[cfg(test)]
#[path = "identity_file_tests.rs"]
mod tests;
