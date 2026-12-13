//! One encrypted file per identity on this device, for a person's own records that no server ever
//! holds (2026-12-10, written for the Stuff page, docs/design/stuff.md, as `gui::sealed_file`).
//!
//! WHY A HELPER. Four stores grew the same code each (src/gui/mine_tasks.rs, src/gui/orgs_store.rs,
//! src/gui/private_profile.rs, src/net/synced_folders.rs): a key derived from the seed under the
//! store's own domain, AES-256-GCM with a random 96-bit nonce per save, a file named by a hash of the
//! identity, a crash-safe write, and the rule that a file which does not open is never written over.
//! The Stuff store would have been the fifth, so the rule was written here once and the four moved
//! onto it the same day: one copy of the cipher, the naming and the set-aside rule, so a fix lands
//! in every store at once. (Before the move, the organisations and Profile stores named a copy kept
//! aside by the second alone, so a second copy set aside in the same second replaced the first.)
//!
//! WHY THE CORE. The synced folders' state is the network code's (`net`), which sits below the GUI
//! in the crate split (docs/design/crate-split.md: humanity-net needs only core and protocol), so
//! the helper lives here, beside the crash-safe write it uses, and both sides reach it.
//!
//! USED BY src/gui/mine_tasks.rs, src/gui/orgs_store.rs (its main file, its door's record and each
//! record of an organisation's part), src/gui/private_profile.rs, src/gui/stuff_store.rs and
//! src/net/synced_folders.rs. Their bytes and names did not change in the move: the frozen-file tests
//! of My tasks, Organisations and the Profile open files sealed outside this crate (Node's AES-GCM),
//! and each store's name test pins the file name web/shared/blake3.js gives.
//!
//! THE FILE. `<dir>/<24 hex of BLAKE3("<tag>\n<identity>")>.<ext>`: the name holds no name or key in
//! plain sight (anyone who already has the public key, which is public, can work out whose it is;
//! what is inside opens for no one without the seed). Its bytes are `nonce(12) || AES-256-GCM`
//! under BLAKE3 `derive_key(<domain>, seed)`; every domain is listed in
//! docs/reference/cryptography.md.
//!
//! A FILE THAT DOES NOT OPEN IS NEVER WRITTEN OVER. Only a file that is not there is an ordinary
//! empty start. One that is there but does not open (damaged, or not this seed's) is renamed aside
//! to `<name>.unreadable-<unix seconds>` (a rename, never a delete) and the store starts empty; one
//! that cannot be read at all (a lock, a permission), or cannot be set aside, keeps the store from
//! saving this session. Either way the page says so ([`Problem`]).

use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, Generate, KeyInit, Nonce};
use aes_gcm::Aes256Gcm;
use serde::de::DeserializeOwned;

/// Why a store's file did not open as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The file was there but did not open: it was renamed aside to this path, kept as it was, and
    /// the store started empty.
    KeptAside(PathBuf),
    /// The file could not be read (for a reason other than not being there), or could not be set
    /// aside: nothing is saved over it until the app starts again. Why, in the system's words.
    Unreadable(String),
}

impl Problem {
    /// Whether the store must not save this session.
    pub fn blocks_saving(&self) -> bool {
        matches!(self, Problem::Unreadable(_))
    }
}

/// This identity's file in `dir`: `tag` names the store in the hash, `ext` is the file's ending.
pub fn path_in(dir: &Path, tag: &str, identity_hex: &str, ext: &str) -> PathBuf {
    let hash = blake3::hash(format!("{tag}\n{identity_hex}").as_bytes());
    dir.join(format!("{}.{ext}", crate::text::prefix(&hash.to_hex(), 24)))
}

/// The store's key: BLAKE3 `derive_key(domain, seed)`.
pub fn key(domain: &str, seed: &[u8]) -> [u8; 32] {
    blake3::derive_key(domain, seed)
}

/// `plain` sealed: `nonce(12) || AES-256-GCM`. None only if the cipher refuses (never seen).
pub fn seal(key: &[u8; 32], plain: &[u8]) -> Option<Vec<u8>> {
    let nonce = Nonce::<Aes256Gcm>::generate();
    let ct = Aes256Gcm::new(key.into()).encrypt(&nonce, plain).ok()?;
    let mut out = Vec::with_capacity(12 + ct.len());
    out.extend_from_slice(nonce.as_slice());
    out.extend_from_slice(&ct);
    Some(out)
}

/// What `raw` holds, or None when it does not open under `key` (too short, damaged, another key).
pub fn open(key: &[u8; 32], raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() <= 12 {
        return None;
    }
    let (nonce, ct) = raw.split_at(12);
    Aes256Gcm::new(key.into()).decrypt(&Nonce::<Aes256Gcm>::try_from(nonce).ok()?, ct).ok()
}

/// Rename a file that does not open to `<name>.unreadable-<unix seconds>` beside it (another number
/// after it when that name is taken), so nothing is ever written over it. [`read_json`] does it
/// itself; a store that reads its own way (an organisation's part of appended records) calls it.
pub fn set_aside(path: &Path, log_tag: &str) -> Problem {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut aside = path.with_file_name(format!("{name}.unreadable-{secs}"));
    let mut n = 1;
    while aside.exists() {
        aside = path.with_file_name(format!("{name}.unreadable-{secs}-{n}"));
        n += 1;
    }
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            log::warn!("[{log_tag}] the file did not open; kept aside as {}", aside.display());
            Problem::KeptAside(aside)
        }
        Err(e) => {
            log::warn!("[{log_tag}] the file did not open and could not be set aside ({e}); not saving over it");
            Problem::Unreadable(format!("could not be set aside: {e}"))
        }
    }
}

/// Read the JSON record sealed in `path`. `Ok(None)`: no file (an empty start). `Ok(Some)`: it
/// opened, read as `T` and passed `valid`. `Err`: it is there but did not open, read or pass (it
/// was set aside), or could not be read at all.
pub fn read_json<T: DeserializeOwned>(path: &Path, key: &[u8; 32], valid: impl Fn(&T) -> bool, log_tag: &str) -> Result<Option<T>, Problem> {
    let raw = match std::fs::read(path) {
        Ok(raw) => raw,
        // Not there. A file standing where the folder would be is not there either: Windows says
        // NotFound for it, Linux NotADirectory, and taking that for unreadable stopped every save
        // on Linux (seen 2026-12-12 when CI first ran the stores' tests there).
        Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => return Ok(None),
        Err(e) => {
            log::warn!("[{log_tag}] the file could not be read ({e}); not saving over it");
            return Err(Problem::Unreadable(e.to_string()));
        }
    };
    let record = open(key, &raw).and_then(|plain| serde_json::from_slice::<T>(&plain).ok()).filter(|r| valid(r));
    match record {
        Some(r) => Ok(Some(r)),
        None => Err(set_aside(path, log_tag)),
    }
}

/// Seal `plain` and write it to `path` crash-safely (a crash leaves the whole old file or the whole
/// new one), making its folder first. How many bytes the file holds now, or the error in the
/// system's words.
pub fn write(path: &Path, key: &[u8; 32], plain: &[u8]) -> Result<usize, String> {
    let bytes = seal(key, plain).ok_or_else(|| "the file could not be sealed".to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    crate::atomic_write::write_atomic(path, &bytes).map_err(|e| e.to_string())?;
    Ok(bytes.len())
}

#[cfg(test)]
#[path = "sealed_file_tests.rs"]
mod tests;
