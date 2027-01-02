//! THE KINDS OF WAY: data/ways/kinds.ron (its head says what every field means).

use serde::{Deserialize, Serialize};

use crate::tram::{Car, Motor, Running, Weighs};

pub const KINDS_FILE: &str = "ways/kinds.ron";

/// Which of the ship's levels a way lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    /// Among the homes, on the grass.
    Grass,
    /// Under the deck, over the halls.
    Hung,
    /// The floor of the halls and the homes' pods.
    Lowest,
}

/// Who may use a band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Traffic {
    Feet,
    Cart,
    Car,
}

/// Which way a lane of one direction goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    /// The way its numbers go up: round the ring with the plots, along it aft.
    On,
    Back,
}

/// One band across a way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    /// Where it ends, metres from the way's edge.
    pub to_m: f64,
    /// Its row of looks.ron; empty is what lies under it.
    #[serde(default)]
    pub look: String,
    /// What it is laid in where the planted strips stand open; empty is the same all along.
    #[serde(default)]
    pub open: String,
    #[serde(default)]
    pub takes: Vec<Traffic>,
    #[serde(default)]
    pub runs: Option<Way>,
}

/// The lamps along a way.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampsAlong {
    pub every_m: f64,
    pub lumens: f64,
}

/// What runs on a tram line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TramKind {
    pub running: Running,
    pub weighs: Weighs,
    pub motor: Motor,
    pub car: Car,
}

/// One kind of way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub id: String,
    /// The word for it, a key of en.json.
    pub name: String,
    pub level: Level,
    pub across: Vec<Band>,
    #[serde(default)]
    pub openings_m: Vec<(f64, f64)>,
    #[serde(default)]
    pub clear_m: f64,
    pub speed_kmh: f64,
    pub goes_first: u32,
    #[serde(default)]
    pub lamps: Option<LampsAlong>,
    #[serde(default)]
    pub tram: Option<TramKind>,
}

impl Kind {
    /// How wide it is as its bands have it, metres.
    pub fn wide_m(&self) -> f64 {
        self.across.last().map_or(0.0, |b| b.to_m)
    }

    /// Its bands, each with where it begins.
    pub fn bands(&self) -> impl Iterator<Item = (f64, &Band)> + '_ {
        self.across.iter().scan(0.0, |from, b| Some((std::mem::replace(from, b.to_m), b)))
    }

    fn check(&self) -> Result<(), String> {
        let wrong = |what: String| Err(format!("{KINDS_FILE}: {}: {what}", self.id));
        if self.across.is_empty() {
            return wrong("`across` takes one band at least".into());
        }
        for (from, b) in self.bands() {
            if !(b.to_m > from && b.to_m < 100.0) {
                return wrong(format!("the band to {} m must end past the one before it ({from} m), and before 100 m", b.to_m));
            }
        }
        if !(self.speed_kmh > 0.0) {
            return wrong("`speed_kmh` must be over 0".into());
        }
        if self.lamps.is_some_and(|l| !(l.every_m >= 1.0 && l.lumens > 0.0)) {
            return wrong("its lamps stand 1 m apart at least and give some light".into());
        }
        if let Some(t) = &self.tram {
            if !(t.weighs.empty_t > 0.0 && t.weighs.load_t >= 0.0) {
                return wrong(format!("its cars weigh something: {:?}", t.weighs));
            }
            t.motor.validate().or_else(|e| wrong(format!("motor: {e}")))?;
            if t.running.speed_m_s > super::m_s(self.speed_kmh) + 0.01 {
                return wrong(format!("its cars go {} m/s, faster than its {} km/h", t.running.speed_m_s, self.speed_kmh));
            }
        }
        Ok(())
    }
}

/// Every kind of the file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kinds {
    pub kinds: Vec<Kind>,
}

impl Kinds {
    pub fn from_ron(text: &str) -> Result<Kinds, String> {
        let k: Kinds = ron::from_str(text).map_err(|e| format!("{KINDS_FILE}: {e}"))?;
        for (i, kind) in k.kinds.iter().enumerate() {
            kind.check()?;
            if k.kinds[..i].iter().any(|o| o.id == kind.id) {
                return Err(format!("{KINDS_FILE}: two kinds are called {}", kind.id));
            }
        }
        Ok(k)
    }

    pub fn get(&self, id: &str) -> Option<&Kind> {
        self.kinds.iter().find(|k| k.id == id)
    }
}
