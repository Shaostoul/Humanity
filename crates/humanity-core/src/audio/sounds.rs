//! Sound catalog -- data-driven sound definitions loaded from data/sounds.toml.
//!
//! Provides `SoundCatalog` for looking up sounds by ID (e.g. "sfx.footstep_grass").

use std::collections::HashMap;

// ── The footsteps' fallback paths (used when sounds.toml lacks a footstep id) ──
// The other twenty fallback constants (interface, actions, ambient, music) were read by nothing
// and named files that do not exist; the 2026-11-29 KISS pass removed them (docs/design/kiss-pass.md).
pub const FOOTSTEP_GRASS: &str = "data/audio/sfx/footstep_grass.ogg";
pub const FOOTSTEP_STONE: &str = "data/audio/sfx/footstep_stone.ogg";
pub const FOOTSTEP_METAL: &str = "data/audio/sfx/footstep_metal.ogg";
pub const FOOTSTEP_DIRT: &str = "data/audio/sfx/footstep_dirt.ogg";
pub const FOOTSTEP_WOOD: &str = "data/audio/sfx/footstep_wood.ogg";

// ── Data-driven sound catalog ──

/// A single sound entry parsed from sounds.toml.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct SoundEntry {
    /// Relative path to the audio file (e.g. "audio/sfx/footstep_grass.ogg").
    pub path: String,
    /// Base volume (0.0 to 1.0).
    #[serde(default = "default_volume")]
    pub volume: f32,
    /// Whether this sound should loop.
    #[serde(rename = "loop", default)]
    pub loop_enabled: bool,
    /// Whether this is a spatial (3D positioned) sound.
    #[serde(default)]
    pub spatial: bool,
    /// Minimum falloff distance for spatial sounds.
    #[serde(default)]
    pub falloff_min: f32,
    /// Maximum falloff distance for spatial sounds.
    #[serde(default = "default_falloff_max")]
    pub falloff_max: f32,
    /// Audio bus, the volume slider it follows: "ambient", "music", "sfx", "voice", "ui", or
    /// "notifications" (a notice's chime: Settings > Audio's Notifications volume, BUG-265).
    #[serde(default = "default_bus")]
    pub bus: String,
    /// The kind of sound it is for "Even out loudness" (a kind in data/audio/loudness.toml:
    /// "notification", "interface", ...), when its bus does not already say it. None: its bus's
    /// kind.
    #[serde(default)]
    pub category: Option<String>,
    /// Alternative audio file variations for randomization.
    #[serde(default)]
    pub variations: Vec<String>,
    /// Tags for filtering/querying sounds.
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_volume() -> f32 { 0.5 }
fn default_falloff_max() -> f32 { 20.0 }
fn default_bus() -> String { "sfx".into() }

/// The sound catalog: maps dotted IDs (e.g. "sfx.footstep_grass") to SoundEntry.
#[derive(Debug, Clone)]
pub struct SoundCatalog {
    entries: HashMap<String, SoundEntry>,
}

impl SoundCatalog {
    /// Load the sound catalog from data/sounds.toml under the given data directory.
    /// Returns an empty catalog on any error (graceful degradation).
    pub fn load(data_dir: &std::path::Path) -> Self {
        let path = data_dir.join("sounds.toml");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[sounds] Failed to read {}: {}", path.display(), e);
                return Self { entries: HashMap::new() };
            }
        };

        // sounds.toml has nested tables like [ambient.forest_day], [sfx.footstep_grass].
        // Parse as a generic TOML table, then walk the two-level structure.
        let table: toml::Table = match text.parse() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[sounds] Failed to parse sounds.toml: {}", e);
                return Self { entries: HashMap::new() };
            }
        };

        let mut entries = HashMap::new();
        for (bus_key, bus_val) in &table {
            if let Some(bus_table) = bus_val.as_table() {
                for (sound_key, sound_val) in bus_table {
                    let id = format!("{}.{}", bus_key, sound_key);
                    match sound_val.clone().try_into::<SoundEntry>() {
                        Ok(entry) => { entries.insert(id, entry); }
                        Err(e) => {
                            eprintln!("[sounds] Failed to parse {}: {}", id, e);
                        }
                    }
                }
            }
        }

        // A debug line, not a print: Settings > Audio > Sound levels reads the catalogue again every
        // few seconds while it is open (every frame with reuse off).
        log::debug!("[sounds] Loaded {} sound entries from sounds.toml", entries.len());
        Self { entries }
    }

    /// Look up a sound by dotted ID (e.g. "sfx.footstep_grass").
    pub fn get(&self, id: &str) -> Option<&SoundEntry> {
        self.entries.get(id)
    }

    /// Get the path for a sound ID, or return the fallback path if not found.
    pub fn path_or(&self, id: &str, fallback: &str) -> String {
        self.entries
            .get(id)
            .map(|e| e.path.clone())
            .unwrap_or_else(|| fallback.to_string())
    }

    /// The file for the `n`th time a sound plays: its own and its `variations` in turn, so a step never sounds twice
    /// running as it did just before (2026-12-29). The one file where the row names no other.
    pub fn take(&self, id: &str, fallback: &str, n: u32) -> String {
        let Some(e) = self.entries.get(id) else { return fallback.to_string() };
        // Every other one, then the ones between: not simply round and round.
        let all = e.variations.len() + 1;
        let i = (n as usize * 2 + n as usize / all) % all;
        if i == 0 { e.path.clone() } else { e.variations[i - 1].clone() }
    }

    /// The catalog volume for a sound ID (0.5 when the id is unknown - the
    /// same default the TOML parser applies). Feed this to
    /// `AudioManager::play_sound_vol` so authored volumes actually apply.
    pub fn volume_or_default(&self, id: &str) -> f64 {
        self.entries.get(id).map(|e| e.volume as f64).unwrap_or(0.5)
    }

    /// The catalogue bus of a sound ID ("sfx" when the id is unknown, the parser's default): the
    /// volume slider it follows (`AudioManager::one_shot`). The game plays every catalogued sound on
    /// this bus, and Settings > Audio > Sound levels' Play does too, so the two always agree
    /// (BUG-265: the game's queue played every one of them on "sfx").
    pub fn bus_or_default(&self, id: &str) -> &str {
        self.entries.get(id).map_or("sfx", |e| e.bus.as_str())
    }

    /// Get all sound IDs in this catalog.
    pub fn ids(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }

    /// Get all entries in this catalog.
    pub fn entries(&self) -> &HashMap<String, SoundEntry> {
        &self.entries
    }

    /// Every sound file the catalog names (each entry's path and its variations) with the kind it is
    /// levelled as: its own `category`, else its bus (data/audio/loudness.toml maps buses to kinds).
    /// What `levels::LoudnessLevels` is built from.
    pub fn loudness_sources(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for e in self.entries.values() {
            let kind = e.category.clone().unwrap_or_else(|| e.bus.clone());
            out.push((e.path.clone(), kind.clone()));
            for v in &e.variations {
                out.push((v.clone(), kind.clone()));
            }
        }
        out
    }

    /// Each sound file the catalog names (an entry's path and its variations) with the id of the
    /// entry naming it, by `levels::sound_key`: how `AudioManager` finds the person's level
    /// (Settings > Audio > Sound levels, kept by id) for a file it is asked to play.
    pub fn ids_by_sound_key(&self) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for (id, e) in &self.entries {
            out.insert(super::levels::sound_key(&e.path), id.clone());
            for v in &e.variations {
                out.insert(super::levels::sound_key(v), id.clone());
            }
        }
        out
    }

    /// The entries whose sound file is shipped: the file at `assets_dir`/its path exists. What
    /// Settings > Audio > Sound levels lists (a catalogue entry with no file plays nothing, so it
    /// has no level to set). By id.
    pub fn shipped(&self, assets_dir: &std::path::Path) -> Vec<(&String, &SoundEntry)> {
        let mut out: Vec<(&String, &SoundEntry)> = self.entries.iter().filter(|(_, e)| assets_dir.join(&e.path).is_file()).collect();
        out.sort_by(|a, b| a.0.cmp(b.0));
        out
    }

    /// Number of loaded sound entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the catalog is empty (no sounds loaded).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The path a catalogued sound is played from: its catalogue `path` (relative to the assets
/// folder) under `assets_dir` (`storage::assets_dir()` in the app). One spelling for the game's
/// sounds and Settings > Audio > Sound levels' Play, so both decode one shared copy.
pub fn asset_path(assets_dir: &std::path::Path, rel: &str) -> String {
    assets_dir.join(rel).to_string_lossy().into_owned()
}

impl Default for SoundCatalog {
    fn default() -> Self {
        Self { entries: HashMap::new() }
    }
}

/// Surface type for selecting footstep sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfaceType {
    Grass,
    Stone,
    Metal,
    Dirt,
    Wood,
}

impl SurfaceType {
    /// The file of the `n`th step on this surface ([`SoundCatalog::take`]), falling back to hardcoded constants.
    pub fn footstep_sound_from(&self, catalog: &SoundCatalog, n: u32) -> String {
        match self {
            SurfaceType::Grass => catalog.take("sfx.footstep_grass", FOOTSTEP_GRASS, n),
            SurfaceType::Stone => catalog.take("sfx.footstep_stone", FOOTSTEP_STONE, n),
            SurfaceType::Metal => catalog.take("sfx.footstep_metal", FOOTSTEP_METAL, n),
            SurfaceType::Dirt => catalog.take("sfx.footstep_dirt", FOOTSTEP_DIRT, n),
            SurfaceType::Wood => catalog.take("sfx.footstep_wood", FOOTSTEP_WOOD, n),
        }
    }

    /// The catalog id for this surface's footstep - pair with
    /// `SoundCatalog::volume_or_default` so authored volumes apply (v0.996).
    pub fn footstep_id(&self) -> &'static str {
        match self {
            SurfaceType::Grass => "sfx.footstep_grass",
            SurfaceType::Stone => "sfx.footstep_stone",
            SurfaceType::Metal => "sfx.footstep_metal",
            SurfaceType::Dirt => "sfx.footstep_dirt",
            SurfaceType::Wood => "sfx.footstep_wood",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped CC0 sound files (v0.960, Kenney packs) must load through
    /// the catalog AND decode through kira's actual ogg path - a silent
    /// first-click failure (missing vorbis feature, bad copy, wrong path
    /// base) surfaces here instead of in the operator's headphones.
    #[test]
    fn shipped_sounds_decode_through_kira() {
        let repo = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let cat = SoundCatalog::load(&repo.join("data"));
        assert!(
            cat.len() >= 100,
            "catalog should load its ~103 entries, got {}",
            cat.len()
        );
        let mut decoded = 0;
        for (id, e) in cat.entries() {
            let p = repo.join("assets").join(&e.path);
            if p.exists() {
                kira::sound::static_sound::StaticSoundData::from_file(&p)
                    .unwrap_or_else(|err| panic!("{id} ({}) failed to decode: {err}", e.path));
                decoded += 1;
            }
        }
        assert!(
            decoded >= 25,
            "expected the shipped CC0 files to decode, got {decoded}"
        );
    }
}
