//! WHAT MAY GO WHERE (2027-01-01, docs/design/ship-network.md section 2.7): data/ways/loads.ron. The operator: "We need to think about how heavy of
//! things we want to transport. We could transport a giant mech that weighs 100 tons." Every class of load, how heavy and how big it may
//! be, and the kinds of way that carry it. The signs at the ways say it (halls/signs.rs).

use std::path::Path;

use humanity_core::embedded_data::load_text_or_embedded;
use serde::{Deserialize, Serialize};

use super::{Kinds, KINDS_FILE};

pub const LOADS_FILE: &str = "ways/loads.ron";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub id: String,
    /// What one vehicle carries at the most, and that with the vehicle, tonnes.
    pub load_t: f64,
    pub whole_t: f64,
    pub high_m: f64,
    pub wide_m: f64,
    pub speed_kmh: f64,
    /// The kinds of way that carry it.
    pub ways: Vec<String>,
}

/// data/ways/loads.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loads {
    pub classes: Vec<Class>,
}

impl Loads {
    /// The file, a wrong row named: each way it names is one of kinds.ron, and is as high and as wide as what it is to carry.
    pub fn load(data_dir: &Path) -> Result<Loads, String> {
        let kinds = load_text_or_embedded(data_dir, KINDS_FILE, Kinds::from_ron)?;
        let text = std::fs::read_to_string(data_dir.join(LOADS_FILE)).map_err(|e| format!("data/{LOADS_FILE}: {e}"))?;
        let loads: Loads = ron::from_str(&text).map_err(|e| format!("data/{LOADS_FILE}: {e}"))?;
        loads.check(&kinds)?;
        Ok(loads)
    }

    fn check(&self, kinds: &Kinds) -> Result<(), String> {
        for c in &self.classes {
            let wrong = |what: String| Err(format!("data/{LOADS_FILE}: {}: {what}", c.id));
            if !(c.load_t > 0.0 && c.whole_t >= c.load_t && c.high_m > 0.0 && c.wide_m > 0.0 && c.speed_kmh > 0.0) || c.ways.is_empty() {
                return wrong("every size and speed is more than 0, whole_t is no less than load_t, and it has a way".into());
            }
            for id in &c.ways {
                let Some(kind) = kinds.get(id) else { return wrong(format!("kinds.ron has no '{id}'")) };
                let wide = kind.across.last().map_or(0.0, |b| b.to_m);
                if c.wide_m > wide {
                    return wrong(format!("it is {} m wide, and '{id}' is {wide}", c.wide_m));
                }
                if kind.clear_m > 0.0 && c.high_m > kind.clear_m {
                    return wrong(format!("it is {} m high, and '{id}' is clear for {}", c.high_m, kind.clear_m));
                }
            }
        }
        Ok(())
    }

    /// The heaviest that the way `kind` carries, with what it goes on, tonnes.
    pub fn most_t(&self, kind: &str) -> Option<f64> {
        self.classes.iter().filter(|c| c.ways.iter().any(|w| w == kind)).map(|c| c.whole_t).reduce(f64::max)
    }
}

#[cfg(test)]
#[path = "loads_tests.rs"]
mod tests;
