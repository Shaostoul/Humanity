//! The one machine catalog (docs/design/minimum-home.md section 15, rung 1, 2026-12-12).
//!
//! `data/machines/catalog.ron` defines every machine type and every piece of furniture ONCE. A
//! home or ship machine file only places types by name; a home may give a few types its own
//! figures (`MachineHome::overrides`, the one-person household's water and power), and nothing
//! else. Until rung 1 each file carried its own full copy of the catalog (home.ron 125 types,
//! home_solo.ron 64, ship.ron 16, cabin.ron 4), and 21 of the shared types had drifted apart.
//!
//! Three kinds of thing, kept apart (minimum-home.md section 7):
//! - a MACHINE has ports or a running part (power, water, a recipe, a screen) and runs in the
//!   simulation;
//! - FURNITURE has no ports and no power: a bed, a table, a wardrobe;
//! - an ITEM (a mug, a hammer) is not in this catalog at all: it lives in storage, in the places
//!   tree a start seeds (`data/places/seed.json`), and is placed only as what it is, an item.
//!
//! Read disk first, else the copy built into the exe, like every machine file. Parsed each time
//! a machine layout loads (twice for a home that merges the ship's rows: once, through
//! `MachineHome::load`), never kept between loads (CLAUDE.md's no-caches rule).

use super::MachineDef;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// The catalog's file name, beside the home and ship machine files in `data/machines/`.
pub const CATALOG_FILE: &str = "catalog.ron";

/// The build palette's group for every piece of furniture: the catalog's `furniture` map sets it,
/// so a furniture entry never writes it, and no machine may use it (`problems`).
pub const FURNITURE_CATEGORY: &str = "Furniture";

/// `data/machines/catalog.ron`: every machine and furniture type, keyed by id.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MachineCatalog {
    /// Types with ports or a running part, each under its palette `category`.
    pub machines: BTreeMap<String, MachineDef>,
    /// Pieces with no ports and no power, all under `FURNITURE_CATEGORY`.
    #[serde(default)]
    pub furniture: BTreeMap<String, MachineDef>,
}

impl MachineCatalog {
    /// Parse the catalog's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str::<MachineCatalog>(text).map_err(|e| e.to_string())
    }

    /// The catalog beside the machine files in `machines_dir` (its `catalog.ron`), disk first,
    /// else the copy built into the exe; with no folder, the built-in copy.
    ///
    /// One this version cannot read, for a typo or because it is newer than the exe, is replaced
    /// whole by the built-in copy, and the log and the screen say which file and why
    /// (`embedded_data::load_file_or_embedded`). Until BUG-673 it came back EMPTY, so that no home was
    /// drawn from a stale copy: in play that took every bed, crop, lamp and machine out of the home
    /// and nothing on the screen said why. A copy one release old, said so, is the better of the two;
    /// a type only the unread file has is skipped as unknown (`MachineHome::placements`), as before.
    pub fn load(machines_dir: Option<&Path>) -> Self {
        let rel = format!("machines/{CATALOG_FILE}");
        let path = machines_dir.unwrap_or(Path::new("")).join(CATALOG_FILE);
        // Err only when the built-in copy does not parse either, which a test forbids; the log has it.
        humanity_core::embedded_data::load_text_file_or_embedded(&path, &rel, Self::parse).unwrap_or_default()
    }

    /// Every type, keyed by id: the machines, then the furniture, each piece of furniture under
    /// `FURNITURE_CATEGORY`. The resolved view every placed machine is looked up in
    /// (`MachineHome::catalog`) before a home's `overrides` go over it.
    pub fn defs(&self) -> BTreeMap<String, MachineDef> {
        let mut out = self.machines.clone();
        for (id, def) in &self.furniture {
            let mut def = def.clone();
            def.category = FURNITURE_CATEGORY.to_string();
            out.insert(id.clone(), def);
        }
        out
    }

    /// What is wrong with the catalog on its face, one sentence each: an id in both maps, a piece
    /// of furniture with a port, power or a running part, and a machine filed under the furniture's
    /// palette group. Checked by the catalog's test and `just validate-data`.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        for id in self.furniture.keys().filter(|id| self.machines.contains_key(*id)) {
            out.push(format!("'{id}' is both a machine and a piece of furniture in {CATALOG_FILE}"));
        }
        for (id, def) in &self.furniture {
            for part in running_parts(def) {
                out.push(format!("furniture '{id}' has {part}: a piece with one is a machine, so move it to `machines`"));
            }
        }
        for id in self.machines.iter().filter(|(_, d)| d.category == FURNITURE_CATEGORY).map(|(id, _)| id) {
            out.push(format!("machine '{id}' is filed under \"{FURNITURE_CATEGORY}\": move it to `furniture`, or give it its own group"));
        }
        out
    }
}

/// Every definition the files in `machines_dir` WRITE, with the file each is written in: the
/// catalog's types (file `CATALOG_FILE`), then each machine file's `overrides`, files in name
/// order. What a check of every written definition walks (the model inspector's box fit, the
/// skirting rule), so each is checked once, where a person would fix it.
pub fn written_defs(machines_dir: &Path) -> Vec<(String, String, MachineDef)> {
    let mut out: Vec<(String, String, MachineDef)> =
        MachineCatalog::load(Some(machines_dir)).defs().into_iter().map(|(id, d)| (CATALOG_FILE.to_string(), id, d)).collect();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(machines_dir)
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    files.retain(|p| p.extension().is_some_and(|x| x == "ron") && p.file_name().is_some_and(|n| n != CATALOG_FILE));
    files.sort();
    for path in files {
        let Some(home) = super::MachineHome::load_file(&path) else { continue };
        let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        out.extend(home.overrides.into_iter().map(|(id, d)| (file.clone(), id, d)));
    }
    out
}

/// The parts of a type that make it a machine (ports, power, or a part the simulation runs),
/// named for a sentence; empty for a piece of furniture. A container (`container_type`), a bed's
/// rest (`provides`) and a mirror are furniture's own; stored utilities (`storage`) are a machine's.
fn running_parts(def: &MachineDef) -> Vec<&'static str> {
    let checks: [(&'static str, bool); 13] = [
        ("ports", !def.ports.is_empty()),
        ("power", def.power.is_some()),
        ("stored utilities", !def.storage.is_empty()),
        ("a recipe it runs", def.auto_recipe.is_some()),
        ("irrigation", def.irrigates),
        ("a household use", def.household_use),
        ("crop lights", def.lights_crops),
        ("pollination", def.pollinates_crops),
        ("a humidifier", def.humidifies_l_h > 0.0),
        ("a heater", def.heats_w > 0.0),
        ("a burner", def.burns_fuel.is_some()),
        ("a screen", def.screen.is_some()),
        ("a camera", def.camera.is_some()),
    ];
    checks.into_iter().filter(|(_, has)| *has).map(|(name, _)| name).collect()
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
