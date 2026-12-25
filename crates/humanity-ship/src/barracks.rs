//! THE BARRACKS (docs/design/home-grid.md section 11.7, 2026-12-23): how many people live there for good when every
//! home is taken, and how many more it takes in an emergency. data/ship/barracks.ron, read by the app and the server alike,
//! so what the server hands out and what a page says are one number.
//!
//! Bunks count only where a barracks STANDS (`standing`): the plan came before the building.

use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BARRACKS_FILE: &str = "ship/barracks.ron";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Barracks {
    /// How many stand on the ship.
    pub standing: u32,
    /// Bunks in one, for good.
    pub bunks: u32,
    /// How many more one takes in an emergency, its own hangar hall included.
    pub emergency_more: u32,
    /// How many people the ship feeds for good beyond one to a home.
    pub fed_beyond_homes: u32,
}

impl Barracks {
    /// The data folder's file, else the copy built into the exe.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, BARRACKS_FILE, |bytes| {
            let b: Self = humanity_core::data_parse::parse_ron(bytes)?;
            b.check()?;
            Ok(b)
        })
    }

    /// Bunks to live in, on the whole ship, today.
    pub fn bunks_standing(&self) -> u32 {
        self.standing.saturating_mul(self.bunks)
    }

    /// How many more the barracks standing take in an emergency.
    pub fn emergency_more_standing(&self) -> u32 {
        self.standing.saturating_mul(self.emergency_more)
    }

    fn check(&self) -> Result<(), String> {
        if self.bunks == 0 {
            return Err(format!("{BARRACKS_FILE}: a barracks has no bunks"));
        }
        if self.bunks_standing() > self.fed_beyond_homes {
            return Err(format!("{BARRACKS_FILE}: {} bunks stand, and the ship feeds {} people beyond its homes", self.bunks_standing(), self.fed_beyond_homes));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Barracks {
        Barracks::load(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("data/ship/barracks.ron")
    }

    /// The numbers the plan gives, and no bunk promised before one stands.
    #[test]
    fn the_shipped_barracks_is_the_plans() {
        let b = shipped();
        assert_eq!((b.bunks, b.emergency_more, b.fed_beyond_homes), (144, 676, 7268), "docs/reference/research/2026-12-23-how-many-people");
        assert_eq!(b.bunks_standing(), b.standing * 144);
        assert_eq!(Barracks { standing: 0, ..b }.bunks_standing(), 0);
        assert_eq!(Barracks { standing: 2, ..b }.emergency_more_standing(), 1352);
    }

    /// A ship may not offer more bunks than it feeds: 50 barracks pass, 51 do not.
    #[test]
    fn no_more_bunks_than_the_ship_feeds() {
        let b = shipped();
        assert!(Barracks { standing: 50, ..b }.check().is_ok());
        assert!(Barracks { standing: 51, ..b }.check().is_err());
        assert!(Barracks { bunks: 0, ..b }.check().is_err());
    }
}
