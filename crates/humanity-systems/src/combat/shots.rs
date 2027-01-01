//! HOW EACH GUN BEHAVES (2027-01-01; docs/design/combat-on-two-rings.md, piece R1): rounds a minute,
//! magazine, time to reload, spread and kick, for every row of `data/equipment.csv` whose skill is
//! marksmanship. The rows are `data/combat/shots.ron`. Each number has its source. A weapon's real
//! numbers teach what it does, never how to make one.

use serde::Deserialize;

use crate::equipment::EquipmentRegistry;

/// data/combat/shots.ron
pub const FILE: &str = "combat/shots.ron";
/// The data store's name for the rows in play.
pub const KEY: &str = "combat_shots";
/// The skill that marks a gun in equipment.csv.
pub const MARKSMANSHIP: &str = "marksmanship";

/// The least and most a real gun's number has been known to be.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub least: f32,
    pub most: f32,
}

/// The range real guns have, for each number.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Real {
    pub rounds_a_minute: Range,
    pub magazine: Range,
    pub reload_s: Range,
    pub spread_deg: Range,
    pub kick_j: Range,
}

/// One number and where it comes from.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub n: f32,
    pub source: String,
}

/// One gun: a row of equipment.csv whose skill is marksmanship.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gun {
    /// The equipment.csv id.
    pub id: String,
    /// What real gun the numbers are taken from, since equipment.csv names a kind, not a model.
    pub stands_for: String,
    pub rounds_a_minute: Measure,
    pub magazine: Measure,
    pub reload_s: Measure,
    pub spread_deg: Measure,
    pub kick_j: Measure,
}

/// The rows of shots.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shots {
    pub real: Real,
    pub guns: Vec<Gun>,
}

impl Shots {
    pub fn from_ron(bytes: &[u8]) -> Result<Shots, String> {
        let s: Shots = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        s.check()?;
        Ok(s)
    }

    pub fn load(data_dir: &std::path::Path) -> Result<Shots, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, FILE, Shots::from_ron)
    }

    pub fn get(&self, id: &str) -> Option<&Gun> {
        self.guns.iter().find(|g| g.id == id)
    }

    /// Every marksmanship row of equipment.csv has a gun here, and no other id does.
    pub fn check_against(&self, gear: &EquipmentRegistry) -> Result<(), String> {
        let mut wanted: Vec<&str> = gear.defs.values().filter(|d| d.skill == MARKSMANSHIP).map(|d| d.id.as_str()).collect();
        wanted.sort_unstable();
        for id in &wanted {
            if self.get(id).is_none() {
                return Err(format!("{id}: a marksmanship gun with no row in shots.ron"));
            }
        }
        for gun in &self.guns {
            match gear.get(&gun.id) {
                Some(d) if d.skill == MARKSMANSHIP => {}
                Some(_) => return Err(format!("{}: shots.ron names a row whose skill is not marksmanship", gun.id)),
                None => return Err(format!("{}: shots.ron names a gun equipment.csv does not", gun.id)),
            }
        }
        if self.guns.len() != wanted.len() {
            return Err("shots.ron does not name each marksmanship gun once".into());
        }
        Ok(())
    }

    pub fn check(&self) -> Result<(), String> {
        if self.guns.is_empty() {
            return Err("shots.ron has no guns".into());
        }
        range_ok("rounds_a_minute", self.real.rounds_a_minute)?;
        range_ok("magazine", self.real.magazine)?;
        range_ok("reload_s", self.real.reload_s)?;
        range_ok("spread_deg", self.real.spread_deg)?;
        range_ok("kick_j", self.real.kick_j)?;
        let mut seen = std::collections::HashSet::new();
        for gun in &self.guns {
            if gun.id.is_empty() {
                return Err("a gun with no id".into());
            }
            if !seen.insert(gun.id.as_str()) {
                return Err(format!("{}: named twice", gun.id));
            }
            if gun.stands_for.trim().is_empty() {
                return Err(format!("{}: stands_for is empty", gun.id));
            }
            inside(&gun.id, "rounds_a_minute", &gun.rounds_a_minute, self.real.rounds_a_minute)?;
            inside(&gun.id, "magazine", &gun.magazine, self.real.magazine)?;
            if gun.magazine.n.fract() != 0.0 {
                return Err(format!("{}: magazine is a whole number of rounds", gun.id));
            }
            inside(&gun.id, "reload_s", &gun.reload_s, self.real.reload_s)?;
            inside(&gun.id, "spread_deg", &gun.spread_deg, self.real.spread_deg)?;
            inside(&gun.id, "kick_j", &gun.kick_j, self.real.kick_j)?;
        }
        Ok(())
    }
}

fn range_ok(name: &str, r: Range) -> Result<(), String> {
    if !(r.least.is_finite() && r.most.is_finite() && r.least <= r.most) {
        return Err(format!("real.{name}: least is at most most"));
    }
    Ok(())
}

fn inside(id: &str, name: &str, m: &Measure, r: Range) -> Result<(), String> {
    if m.source.trim().is_empty() {
        return Err(format!("{id}: {name} has no source"));
    }
    if !m.n.is_finite() || m.n < r.least || m.n > r.most {
        return Err(format!("{id}: {name} {} is outside the range real guns have ({} to {})", m.n, r.least, r.most));
    }
    Ok(())
}

/// The shipped equipment.csv.
pub fn shipped_equipment() -> Result<EquipmentRegistry, String> {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/equipment.csv");
    EquipmentRegistry::from_csv(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?)
}

#[cfg(test)]
#[path = "shots_tests.rs"]
mod tests;
