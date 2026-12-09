//! `data/maps/packs.json`, written by scripts/gen-map-pack-catalog.js: the map packs this version of the
//! app draws, each with its size and SHA-256, and the address templates they are fetched from (the
//! module docs above say what vouches for it).

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// The catalog, relative to the data folder.
pub const CATALOG_FILE: &str = "maps/packs.json";

/// The map pack catalog.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct MapPackCatalog {
    /// Address templates tried in order: `{tag}` the release (`v0.1590.0`), `{file}` the pack's name.
    pub sources: Vec<String>,
    pub packs: Vec<MapPack>,
}

/// One map pack.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct MapPack {
    /// Its file name in `data/maps/packs/` and on the release (`f00-320212.hmpack`).
    pub file: String,
    /// Its size and SHA-256 (lowercase hex).
    pub bytes: u64,
    pub sha256: String,
}

impl MapPack {
    /// Its addresses for the release `tag`, one per source, in the catalog's order.
    pub fn urls(&self, sources: &[String], tag: &str) -> Vec<String> {
        sources.iter().map(|s| s.replace("{tag}", tag).replace("{file}", &self.file)).collect()
    }
}

/// A pack's name is a plain file name ending in `.hmpack` (no folder, nothing that leaves the packs
/// folder), so a catalog edited by hand cannot point a download anywhere else on the device.
pub fn plain_pack_name(name: &str) -> bool {
    name.ends_with(".hmpack") && !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) && !name.contains("..")
}

impl MapPackCatalog {
    /// Read `<data>/maps/packs.json`.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(CATALOG_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The catalog's text, refused when a pack's name is not a plain pack name or its hash is not one.
    pub fn parse(text: &str) -> Result<Self, String> {
        let catalog: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if let Some(bad) = catalog.packs.iter().find(|p| !plain_pack_name(&p.file) || p.sha256.len() != 64 || !p.sha256.chars().all(|c| c.is_ascii_hexdigit())) {
            return Err(format!("{:?} is not a pack's plain name with its SHA-256", bad.file));
        }
        Ok(catalog)
    }

    /// Every pack's bytes together.
    pub fn total_bytes(&self) -> u64 {
        self.packs.iter().map(|p| p.bytes).sum()
    }
}

/// Where the packs live: `<data>/maps/packs/` (the 3D world's map ground and the Maps page read them
/// there, humanity_terrain::map_ground::load_packs).
pub fn packs_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("maps").join("packs")
}

/// The part file a pack's download goes into, beside it (`f00-320212.hmpack.part`; the map ground reads
/// only `*.hmpack`, so a part is never read as a pack).
pub fn part_path(dir: &Path, pack: &MapPack) -> PathBuf {
    dir.join(format!("{}.part", pack.file))
}

/// What the device holds of a pack, by its file's size alone (cheap enough for every frame the section
/// is on screen; the SHA-256 is checked when a download ends and when the Maps page loads the pack).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnDisk {
    /// Neither the pack nor a part of it.
    Missing,
    /// A download stopped part-way: this many bytes held, to continue from.
    Partial(u64),
    /// The pack, its size the catalog's.
    Present,
    /// A file of another size where the pack goes (an older pack, or a damaged one).
    OtherSize(u64),
}

/// What `dir` holds of `pack`.
pub fn on_disk(dir: &Path, pack: &MapPack) -> OnDisk {
    match std::fs::metadata(dir.join(&pack.file)) {
        Ok(m) if m.is_file() && m.len() == pack.bytes => OnDisk::Present,
        Ok(m) if m.is_file() => OnDisk::OtherSize(m.len()),
        _ => match std::fs::metadata(part_path(dir, pack)) {
            Ok(m) if m.is_file() && m.len() > 0 => OnDisk::Partial(m.len()),
            _ => OnDisk::Missing,
        },
    }
}
