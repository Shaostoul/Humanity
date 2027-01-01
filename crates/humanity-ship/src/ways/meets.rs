//! WHAT HAPPENS WHERE TWO WAYS MEET: data/ways/meets.ron (its head says what every field means).

use serde::{Deserialize, Serialize};

use super::kinds::{Kind, Level};

pub const MEETS_FILE: &str = "ways/meets.ron";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Meet {
    /// On one floor: the one that goes first has the way.
    Level,
    /// One over the other.
    Apart,
    /// Both by the timetable, never at the same moment.
    Clock,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub a: String,
    pub b: String,
    pub meets: Meet,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meets {
    pub meets: Vec<Rule>,
}

/// Whether `name` in a rule means this kind: by its id, or its level's.
fn means(name: &str, kind: &Kind) -> bool {
    let level = match kind.level {
        Level::Grass => "Grass",
        Level::Hung => "Hung",
        Level::Lowest => "Lowest",
    };
    name == kind.id || name == level
}

impl Meets {
    pub fn from_ron(text: &str) -> Result<Meets, String> {
        ron::from_str(text).map_err(|e| format!("{MEETS_FILE}: {e}"))
    }

    /// What happens where these two cross: the first rule that fits them, either way round.
    pub fn of(&self, a: &Kind, b: &Kind) -> Option<Meet> {
        self.meets.iter().find(|r| (means(&r.a, a) && means(&r.b, b)) || (means(&r.a, b) && means(&r.b, a))).map(|r| r.meets)
    }
}
