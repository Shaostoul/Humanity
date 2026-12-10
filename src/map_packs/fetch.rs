//! Fetching a map pack and removing them (the module docs above say why and what vouches for a pack).
//!
//! ONE PACK ([`fetch_pack`]): its bytes go into `<file>.part` beside its place through the updater's own
//! download (crate::updater::fetch::to_part_from): each of the catalog's addresses in turn, a dropped
//! connection tried again from where it stopped, a part left by an earlier try (a stop, a lost signal,
//! the app closed) continued with an HTTP Range request. The whole file's SHA-256 must be the catalog's
//! before the part is renamed into place; one that is not is deleted and said ([`Refusal::NotTheListedPack`]),
//! after one whole fetch when old bytes took part (they may be the fault, the updater's rule), so a bad
//! part can cost one extra download but is never drawn.

use std::path::Path;

use super::catalog::{part_path, MapPack};
use crate::updater::fetch;

/// Why a pack did not arrive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The person (or a move onto mobile data) stopped it; the part is kept.
    Stopped,
    /// No address served it (offline, a dropped connection past every retry, not on the release);
    /// the part is kept.
    Network(String),
    /// The bytes that arrived are not the pack the catalog lists: deleted, never used.
    NotTheListedPack(String),
    /// The device could not write it.
    Disk(String),
}

/// Fetch `pack` from `urls` into the packs folder `dir`: kept only when its SHA-256 is the catalog's.
/// `progress` is told the pack's bytes held so far and answers whether to go on.
pub fn fetch_pack(pack: &MapPack, urls: &[String], dir: &Path, progress: &mut dyn FnMut(u64) -> bool) -> Result<(), Refusal> {
    std::fs::create_dir_all(dir).map_err(|e| Refusal::Disk(format!("{}: {e}", dir.display())))?;
    let part = part_path(dir, pack);
    let mut whole_once = false;
    loop {
        let size = pack.bytes as f64;
        let fetched = match fetch::to_part_from(urls, &part, pack.bytes, &mut |share| progress((share as f64 * size) as u64)) {
            Ok((f, _)) => f,
            Err(e) if e == fetch::STOPPED => return Err(Refusal::Stopped),
            Err(e) if e.starts_with("File create error") || e.starts_with("Write error") => return Err(Refusal::Disk(e)),
            Err(e) => return Err(Refusal::Network(e)),
        };
        if fetched.sha256.eq_ignore_ascii_case(&pack.sha256) && fetched.size == pack.bytes {
            // In place by one rename (over an older pack of the same name), so the map ground never
            // reads half a pack.
            return std::fs::rename(&part, dir.join(&pack.file)).map_err(|e| Refusal::Disk(format!("{}: {e}", pack.file)));
        }
        let _ = std::fs::remove_file(&part);
        if fetched.resumed && !whole_once {
            log::warn!("[MapPacks] {}: the continued download is not the listed pack ({}); fetching it whole once", pack.file, fetched.sha256);
            whole_once = true;
            continue;
        }
        log::warn!("[MapPacks] {}: {} bytes with SHA-256 {} arrived, not the listed {} bytes {}; refused", pack.file, fetched.size, fetched.sha256, pack.bytes, pack.sha256);
        return Err(Refusal::NotTheListedPack(pack.file.clone()));
    }
}

/// Fetch every pack of `packs` in turn ([`fetch_pack`]), the first of `sources` (the catalog's address
/// templates) for release `tag` first. `progress` is told the bytes held of them all and answers
/// whether to go on. On a refusal, the pack it stopped at and why.
pub fn fetch_all(packs: &[MapPack], sources: &[String], tag: &str, dir: &Path, progress: &mut dyn FnMut(u64) -> bool) -> Result<(), (String, Refusal)> {
    let mut before = 0u64;
    for pack in packs {
        log::info!("[MapPacks] fetching {} ({} bytes) for {tag}", pack.file, pack.bytes);
        fetch_pack(pack, &pack.urls(sources, tag), dir, &mut |held| progress(before + held)).map_err(|r| (pack.file.clone(), r))?;
        log::info!("[MapPacks] {} is in place, checked against the catalog", pack.file);
        before += pack.bytes;
    }
    Ok(())
}

/// Remove every pack of `packs` from `dir`, and any part of one. Answers the bytes freed, or the first
/// file that could not be removed.
pub fn remove_all(packs: &[MapPack], dir: &Path) -> Result<u64, String> {
    // The person removed them: the mark keeps a desktop's update from fetching them again
    // (crate::updater::data_sync::removed_by_person, BUG-482). Written first, so a removal that stops
    // part-way still sticks; a download the person asks for takes it away (crate::map_packs::ui::tick).
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mark = dir.join(crate::updater::data_sync::REMOVED_MARK);
    std::fs::write(&mark, b"").map_err(|e| format!("{}: {e}", mark.display()))?;
    let mut freed = 0u64;
    for pack in packs {
        for path in [dir.join(&pack.file), part_path(dir, pack)] {
            match std::fs::metadata(&path) {
                Ok(m) => {
                    std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                    freed += m.len();
                }
                Err(_) => continue,
            }
        }
    }
    Ok(freed)
}

/// Whether `bytes` (a pack's whole file, read to load it) are `pack` as the catalog lists it.
pub fn is_listed_pack(bytes: &[u8], pack: &MapPack) -> bool {
    bytes.len() as u64 == pack.bytes && humanity_protocol::release_signature::sha256_hex(bytes).eq_ignore_ascii_case(&pack.sha256)
}
