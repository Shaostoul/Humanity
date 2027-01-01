//! WHAT GEAR DOES WHEN WORN OR HELD: data/equipment.csv, one row an item (its slot, warmth, armor, damage, and what it does
//! to a person's numbers), and the sums over what somebody wears. Worn gear: docs/design/loadouts.md section 2.

use std::collections::HashMap;

use serde::Deserialize;

/// One data/equipment.csv row: what an item DOES when worn. Slots reference
/// data/inventory/equipment_slots.json; stat_modifiers speak the
/// status_effects.csv `stat:value:op` grammar (ONE modifier grammar, ever).
#[derive(Debug, Clone, Deserialize)]
pub struct EquipmentDef {
    pub id: String,
    pub slot: String,
    /// Thermal insulation in clo (2026-09-27), added to the everyday outfit
    /// by the body heat model (`systems::body_heat`). Sources per row in the
    /// csv header.
    #[serde(default)]
    pub clo: f32,
    #[serde(default)]
    pub armor_kinetic: f32,
    #[serde(default)]
    pub armor_thermal: f32,
    #[serde(default)]
    pub armor_energy: f32,
    #[serde(default)]
    pub armor_chemical: f32,
    #[serde(default)]
    pub armor_radiation: f32,
    #[serde(default)]
    pub damage: f32,
    #[serde(default)]
    pub damage_type: String,
    #[serde(default)]
    pub range_m: f32,
    #[serde(default)]
    pub stat_modifiers: String,
    #[serde(default)]
    pub description: String,
    /// How a held thing is held (character animation rung 2b, 2026-11-10): a row of
    /// data/characters/grips.ron; empty for what is worn.
    #[serde(default)]
    pub grip: String,
    /// The combat skill a landed strike with it trains (skills rung 1): blades, impact_weapons,
    /// polearms; empty for what is not a weapon (bare hands train unarmed).
    #[serde(default)]
    pub skill: String,
}

/// All equipment stats keyed by item id. DataStore: `"equipment_registry"`.
#[derive(Clone, Debug, Default)]
pub struct EquipmentRegistry {
    pub defs: HashMap<String, EquipmentDef>,
}

impl EquipmentRegistry {
    pub fn from_csv(data: &[u8]) -> Result<Self, String> {
        let rows: Vec<EquipmentDef> = humanity_core::data_parse::parse_csv(data)?;
        let mut defs = HashMap::new();
        for row in rows {
            defs.insert(row.id.clone(), row);
        }
        Ok(Self { defs })
    }

    pub fn get(&self, id: &str) -> Option<&EquipmentDef> {
        self.defs.get(id)
    }

    /// Fold every WORN item's `stat_modifiers` for one stat — the same
    /// multiply/add math as StatusEffectRegistry::net_stat_multiplier, so
    /// gear and buffs never diverge in grammar. `worn` is the Outfit map's
    /// item ids.
    pub fn net_stat_multiplier<'a>(
        &self,
        worn: impl IntoIterator<Item = &'a str>,
        stat: &str,
    ) -> f32 {
        let mut mult = 1.0_f32;
        for id in worn {
            if let Some(def) = self.get(id) {
                for m in def.stat_modifiers.split('|') {
                    let mut parts = m.split(':');
                    let (Some(s), Some(v), Some(op)) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        continue;
                    };
                    if s != stat {
                        continue;
                    }
                    let Ok(value) = v.parse::<f32>() else { continue };
                    match op {
                        "multiply" => mult *= value,
                        "add" => mult += value,
                        _ => {}
                    }
                }
            }
        }
        mult.max(0.0)
    }

    /// Sum worn items' armor columns into the Armor component's
    /// per-damage-type resistance map (keys match CombatSystem's damage_type
    /// strings), capped at 0.85 per type so no outfit is ever immune. (v0.761)
    pub fn armor_from_worn<'a>(
        &self,
        worn: impl IntoIterator<Item = &'a str>,
    ) -> HashMap<String, f32> {
        let mut map: HashMap<String, f32> = HashMap::new();
        for id in worn {
            if let Some(def) = self.get(id) {
                for (key, v) in [
                    ("kinetic", def.armor_kinetic),
                    ("thermal", def.armor_thermal),
                    ("energy", def.armor_energy),
                    ("chemical", def.armor_chemical),
                    ("radiation", def.armor_radiation),
                ] {
                    if v > 0.0 {
                        *map.entry(key.to_string()).or_insert(0.0) += v;
                    }
                }
            }
        }
        for v in map.values_mut() {
            *v = v.min(0.85);
        }
        map
    }

    /// The insulation worn items add, clo (2026-09-27): garment values
    /// summed, the method the ASHRAE and ISO garment tables are built for.
    /// Items with no row add nothing.
    pub fn clo_total<'a>(&self, worn: impl IntoIterator<Item = &'a str>) -> f32 {
        worn.into_iter().filter_map(|id| self.get(id)).map(|d| d.clo.max(0.0)).sum()
    }

    /// Sum a stat's `add` values across worn items as an ABSOLUTE bonus
    /// (carry_capacity works in kg, not a multiplier).
    pub fn stat_add_total<'a>(&self, worn: impl IntoIterator<Item = &'a str>, stat: &str) -> f32 {
        let mut total = 0.0_f32;
        for id in worn {
            if let Some(def) = self.get(id) {
                for m in def.stat_modifiers.split('|') {
                    let mut parts = m.split(':');
                    if parts.next() == Some(stat) {
                        if let (Some(v), Some("add")) = (parts.next(), parts.next()) {
                            total += v.parse::<f32>().unwrap_or(0.0);
                        }
                    }
                }
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v0.750 (ladder rung 8): the shipped equipment.csv parses; the stat
    /// folds match the status-effect grammar (multiply/add), and the absolute
    /// add total works for carry capacity.
    #[test]
    fn equipment_registry_parses_and_folds_stats() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/equipment.csv");
        let reg = EquipmentRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap();
        assert!(reg.defs.len() >= 12, "shipped gear set, got {}", reg.defs.len());
        let coat = reg.get("coat_winter_0").expect("winter coat is gear");
        assert_eq!(coat.slot, "chest");

        // Winter kit (2026-09-27, the body heat model's clo): parka 0.70 +
        // knit hat 0.03 + winter gloves 0.05 + boots 0.08 = 0.86 clo over the
        // everyday outfit; a pickaxe insulates nothing.
        let worn = ["coat_winter_0", "hat_beanie_0", "gloves_winter_0", "boots_work_0", "pickaxe_0"];
        let clo = reg.clo_total(worn.iter().copied());
        assert!((clo - 0.86).abs() < 1e-4, "kit totals 0.86 clo, got {clo}");

        // Hiking boots multiply speed.
        let speed = reg.net_stat_multiplier(["boots_hiking_0"].iter().copied(), "speed");
        assert!((speed - 1.05).abs() < 1e-4, "boots are 1.05x, got {speed}");

        // Backpacks add carry kg.
        let carry = reg.stat_add_total(["backpack_large_0"].iter().copied(), "carry_capacity");
        assert!((carry - 25.0).abs() < 1e-4, "large pack adds 25 kg, got {carry}");
    }

    /// v0.761: the armor columns bite - a worn kit sums per-damage-type
    /// resistances into the Armor map, capped so no outfit is immune.
    #[test]
    fn armor_from_worn_sums_and_caps() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/equipment.csv");
        let reg = EquipmentRegistry::from_csv(&std::fs::read(path).unwrap()).unwrap();

        // Combat helmet + work boots: kinetic 0.45 + 0.15 = 0.60.
        let map = reg.armor_from_worn(["helmet_combat_0", "boots_work_0"].iter().copied());
        assert!((map.get("kinetic").copied().unwrap_or(0.0) - 0.60).abs() < 1e-4);

        // Winter kit resists thermal hits: coat 0.35 + beanie 0.05 + gloves 0.10.
        let map = reg.armor_from_worn(
            ["coat_winter_0", "hat_beanie_0", "gloves_winter_0"].iter().copied(),
        );
        assert!((map.get("thermal").copied().unwrap_or(0.0) - 0.50).abs() < 1e-4);

        // Cap: stacking the same big piece many times never exceeds 0.85.
        let stack = ["helmet_combat_0"; 5];
        let map = reg.armor_from_worn(stack.iter().copied());
        assert!(map.get("kinetic").copied().unwrap_or(0.0) <= 0.85);

        // Cosmetics with no gear row contribute nothing.
        let map = reg.armor_from_worn(["some_cosmetic_scarf"].iter().copied());
        assert!(map.is_empty());
    }
}
