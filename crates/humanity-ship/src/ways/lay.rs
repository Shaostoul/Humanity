//! WHERE THE WAYS LIE ROUND A RING: data/ways/ring.ron (its head says what every field means).

use serde::{Deserialize, Serialize};

pub const RING_FILE: &str = "ways/ring.ron";

/// Where a kind of way lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum At {
    EveryPairOfRows,
    EveryTown,
    EveryBlock { nth: u64 },
    OtherBlocks,
    EveryHall,
    MiddleHall,
}

impl At {
    /// Whether it runs round the ring, not along it.
    pub fn goes_round(self) -> bool {
        matches!(self, At::EveryPairOfRows | At::EveryHall | At::MiddleHall)
    }
}

/// One row: a kind and where it lies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    pub kind: String,
    pub at: At,
    #[serde(default)]
    pub from_radius_m: f64,
    #[serde(default)]
    pub stop_every_pairs: u64,
    #[serde(default)]
    pub cars: u32,
}

/// Every row of the file, and the walls the ways go through.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RingWays {
    pub lay: Vec<Laid>,
    /// How far under the homes' floor the floor of the hung ways is.
    pub hung_m: f64,
    /// How thick the fire walls along the halls are.
    pub fire_wall_m: f64,
    /// A door in one: how wide and how high it opens.
    pub door_m: (f64, f64),
    /// The plates with a door more from the strip before the hall under the towns' street into that hall.
    pub town_doors: Vec<i64>,
}

impl RingWays {
    pub fn from_ron(text: &str) -> Result<RingWays, String> {
        let r: RingWays = ron::from_str(text).map_err(|e| format!("{RING_FILE}: {e}"))?;
        for (i, l) in r.lay.iter().enumerate() {
            if r.lay[..i].iter().any(|o| o.kind == l.kind) {
                return Err(format!("{RING_FILE}: {} is laid twice", l.kind));
            }
            if l.at == (At::EveryBlock { nth: 0 }) {
                return Err(format!("{RING_FILE}: {}: every 0th block is none: leave the row out", l.kind));
            }
        }
        if !(r.fire_wall_m > 0.0 && r.fire_wall_m < 2.0 && r.door_m.0 > 1.0 && r.door_m.1 > 2.0) {
            return Err(format!("{RING_FILE}: a fire wall is over 0 and under 2 m thick, and its doors are over 1 m wide and 2 m high"));
        }
        Ok(r)
    }
}
