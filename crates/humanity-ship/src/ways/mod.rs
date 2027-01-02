//! THE WAYS OF THE SHIP (2026-12-31, docs/design/ship-network.md): every street, road, lane and tram line as one network.
//! Three files say it all: what kinds of way there are (data/ways/kinds.ron, `kinds`), where each lies round a ring
//! (data/ways/ring.ron, `lay`), and what happens where two meet (data/ways/meets.ron, `meets`). `check` proves that they fit
//! together, and refuses them by name where they do not.
//!
//! NO LIST OF WAYS IS KEPT. A ring is one pattern repeated, so where a way lies is worked out from the ring's grid
//! (`ship_gen::RingGrid`) whenever it is asked for. `lowest` does it for the floor under the halls and the homes' pods.

pub mod cargo;
pub mod carts;
pub mod check;
pub mod goods;
pub mod halls;
pub mod kinds;
pub mod lay;
pub mod loads;
pub mod lowest;
pub mod meets;
pub mod plan;
pub mod sets;
pub mod smooth;
pub mod things;
pub mod walk;

use std::path::Path;

use humanity_core::embedded_data::load_text_or_embedded;

pub use kinds::{Band, Kind, Kinds, Level, Traffic, Way, KINDS_FILE};
pub use lay::{At, Laid, RingWays, RING_FILE};
pub use meets::{Meet, Meets, MEETS_FILE};

/// The three files, read and checked against each other.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ways {
    pub kinds: Kinds,
    pub ring: RingWays,
    pub meets: Meets,
}

impl Ways {
    /// Every file this reads, under the data dir.
    pub const FILES: [&'static str; 3] = [KINDS_FILE, RING_FILE, MEETS_FILE];

    /// Read them from `data_dir`, a file that is not there or does not read being the one built in. Err names the file and what is wrong
    /// with it.
    pub fn load(data_dir: &Path) -> Result<Ways, String> {
        let ways = Ways {
            kinds: load_text_or_embedded(data_dir, KINDS_FILE, Kinds::from_ron)?,
            ring: load_text_or_embedded(data_dir, RING_FILE, RingWays::from_ron)?,
            meets: load_text_or_embedded(data_dir, MEETS_FILE, Meets::from_ron)?,
        };
        ways.check()?;
        Ok(ways)
    }

    /// The row of ring.ron that lays kind `id`, and the kind.
    pub fn laid(&self, id: &str) -> Option<(&Laid, &Kind)> {
        Some((self.ring.lay.iter().find(|l| l.kind == id)?, self.kinds.get(id)?))
    }

    /// The same, on a ring of this radius: None where the ring is too small for it.
    pub fn laid_on(&self, id: &str, radius_m: f64) -> Option<(&Laid, &Kind)> {
        self.laid(id).filter(|(l, _)| radius_m >= l.from_radius_m)
    }
}

/// The kinds the code itself knows by name: what runs on them, or what is built beside them, is a part of the game.
pub const TOWN_AVENUE: &str = "town_avenue";
pub const AVENUE: &str = "avenue";
pub const STREET: &str = "street";
pub const TRAM: &str = "tram";
pub const ROUND_TRAM: &str = "round_tram";
pub const HALL_ROAD: &str = "hall_road";
pub const LANE: &str = "lane";

/// Kilometres an hour as metres a second.
pub fn m_s(kmh: f64) -> f64 {
    kmh / 3.6
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
