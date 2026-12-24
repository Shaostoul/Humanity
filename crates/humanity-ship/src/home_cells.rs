//! WHICH CELLS OF THE RING PEOPLE CAN LIVE ON, AND WHAT EACH IS CALLED (docs/design/ship-homes-and-logistics.md
//! section 10, rung 1, 2026-12-23). The operator: "Let's make every plot assignable."
//!
//! A PLOT IS A CELL. Until this rung the homes were a list, `p1` to `p12`, and a plot's name said nothing of
//! where it stood. Now a plot is named by its cell of the ship's grid: `r0-32-0` is ring 0, row 32, the first column
//! past Main Street (`PlotKey`). Whether a cell is a home, and where it stands, the grid answers; nothing lists them.
//!
//! ITS ADDRESS is worked out from the same three numbers, for a person to read: "1 Street 17". A street
//! runs round the ring between two rows of homes, and the streets are counted from the ring's glass end.
//! The house numbers go up outward from Main Street, odd on the street's one side and even on the other: 1, 5 and
//! 9 on one side of Main Street, 3, 7 and 11 on the other, so a low number is near the middle of town either way.
//!
//! A NAME NEVER MOVES (the operator's wish that every plot be somebody's, 2026-12-24). The last number counts how far
//! out from Main Street a home lies, the two sides taking turns, and not its place right round the ring: until then
//! the home across Main Street from `r0-32-0` was `r0-32-251`, number 503, and would have been another number on a ring
//! of any other size. Now it is `r0-32-1`, number 3, and stays so; a ring that grows has new names at its far side.
//!
//! WHICH ARE OPEN (data/ship/homes.ron, [`Homes`]): the columns people can live in. The two beside Main
//! Street for now, whose floor is level with it; the rest wait for the curved floor's rungs (ship-generator.md
//! section 11). The odd rows wait for a home that faces the other way.
//!
//! WHICH STAND AS THEMSELVES. A home standing whole has its rooms, its lamps, its doors and its garden, and
//! costs the frame for each; every other home of the ring is a copy of a home (engine/plot_copies.rs). So
//! only the nearest few to your own home stand whole, with the nearest few to the middle of the ring, where
//! the town square is ([`Stand`], `ShipStructure::standing_plots`). It is a matter of drawing alone: every
//! open home is as real to the server, and the numbers are not in the ship's hash.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file, relative to the data dir.
pub const HOMES_FILE: &str = "ship/homes.ron";

/// One cell of the ship: its ring, counted from the bow; its row along the ring, from the glass end; and
/// how far out from Main Street its column is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlotKey {
    pub ring: u64,
    pub row: u64,
    /// The two sides of Main Street taking turns: 0 is the first column past it, 1 the first before it, 2 the second
    /// past it. Not the grid's own column, which is [`PlotKey::column`].
    pub out: u64,
}

impl PlotKey {
    /// The cell in row `row` and the grid's column `col` of a ring `around` columns round.
    pub fn at(ring: u64, row: u64, col: u64, around: u64) -> PlotKey {
        PlotKey { ring, row, out: if col < around.div_ceil(2) { col * 2 } else { around.saturating_sub(col) * 2 - 1 } }
    }

    /// Its column in the grid of a ring `around` columns round, counted right round from Main Street; None for a ring that
    /// has no such column.
    pub fn column(&self, around: u64) -> Option<u64> {
        (self.out < around).then(|| if self.out % 2 == 0 { self.out / 2 } else { around - 1 - self.out / 2 })
    }

    /// The cell a home's plot id names; None for a park's or a commons' plot, and for anything else. Only the one
    /// spelling `Display` writes is read, so a plot has one name.
    pub fn of(id: &str) -> Option<PlotKey> {
        let mut parts = id.strip_prefix('r')?.split('-').map(|n| n.parse::<u64>().ok());
        let key = PlotKey { ring: parts.next()??, row: parts.next()??, out: parts.next()?? };
        (parts.next().is_none() && key.to_string() == id).then_some(key)
    }

    /// The number of its street: the round path its row faces, counted from 1 at the ring's glass end.
    pub fn street(&self) -> u64 {
        self.row / 2 + 1
    }

    /// Its house number on that street.
    pub fn house(&self) -> u64 {
        self.out * 2 + self.row % 2 + 1
    }

    /// The home with house number `house` on street `street` of ring `ring`; None for a number no street or no
    /// house has. The way back from an address: [`PlotKey::street`] and [`PlotKey::house`].
    pub fn at_address(ring: u64, street: u64, house: u64) -> Option<PlotKey> {
        let (street, house) = (street.checked_sub(1)?, house.checked_sub(1)?);
        Some(PlotKey { ring, row: street * 2 + house % 2, out: house / 2 })
    }
}

impl std::fmt::Display for PlotKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{}-{}-{}", self.ring, self.row, self.out)
    }
}

/// A plot's address as a person reads it: "1 Street 17" (`maps.find.address`; the map's "Home 1, Street 17" names the
/// home there). An id that is no cell's is given back as it is.
#[cfg(feature = "native")]
pub fn address_words(plot: &str) -> String {
    let Some(key) = PlotKey::of(plot) else { return plot.to_string() };
    let street = humanity_core::i18n::tf("ship_zones.street_n", &[("n", &key.street())]);
    humanity_core::i18n::tf("maps.find.address", &[("n", &key.house()), ("street", &street)])
}

/// data/ship/homes.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Homes {
    /// The columns people can live in, counted round the ring from Main Street: 0 is the first past it, -1
    /// the first before it.
    pub columns: Vec<i64>,
    pub stand: Stand,
}

/// How many homes stand as themselves, their rooms, doors and gardens and all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// The nearest to your own home, without it.
    pub near_yours: usize,
    /// The nearest to the middle of the ring.
    pub near_middle: usize,
}

impl Homes {
    pub fn load(data_dir: &Path) -> Result<Homes, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, HOMES_FILE, |text| ron::from_str(text).map_err(|e| e.to_string()))
    }

    /// The open columns of a ring of `around` columns, as the grid numbers them, each once, in the file's
    /// order. Err for a column the ring does not have.
    pub fn columns_of(&self, around: u64) -> Result<Vec<u64>, String> {
        let mut out = Vec::new();
        for &c in &self.columns {
            if c.unsigned_abs() > around || c == around as i64 {
                return Err(format!("{HOMES_FILE}: column {c} is not one of the ring's {around}"));
            }
            let col = if c < 0 { around - c.unsigned_abs() } else { c as u64 };
            if !out.contains(&col) {
                out.push(col);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every cell of the steel ship's two rings, there and back again: by its id, and by its address.
    #[test]
    fn a_plot_s_name_and_its_address_lead_back_to_it() {
        let mut addresses = std::collections::HashSet::new();
        for ring in 0..2 {
            for row in 0..72 {
                for col in 0..252 {
                    let key = PlotKey::at(ring, row, col, 252);
                    assert_eq!(key.column(252), Some(col), "{key} from its column");
                    assert_eq!(PlotKey::of(&key.to_string()), Some(key));
                    assert_eq!(PlotKey::at_address(ring, key.street(), key.house()), Some(key), "{key} from its address");
                    assert!(addresses.insert((ring, key.street(), key.house())), "{key} has an address of its own");
                }
            }
        }
        assert_eq!(addresses.len(), 2 * 18_144);
        let first = PlotKey { ring: 0, row: 32, out: 0 };
        assert_eq!((first.to_string().as_str(), first.house(), first.street()), ("r0-32-0", 1, 17));
        assert_eq!((PlotKey { out: 1, ..first }.house(), PlotKey { row: 33, ..first }.house()), (3, 2));
    }

    /// A NAME NEVER MOVES: on a ring of any size the home so many columns past Main Street or before it has the same
    /// name, and a ring that grows has the names it had and new ones. Seen red with the name counting right round.
    #[test]
    fn a_home_keeps_its_name_on_a_ring_of_another_size() {
        let named = |around: u64, col: u64| PlotKey::at(0, 32, col, around).to_string();
        for around in [251, 252, 256, 600] {
            let first: Vec<String> = [0, around - 1, 1, around - 2, 2].iter().map(|&c| named(around, c)).collect();
            assert_eq!(first, ["r0-32-0", "r0-32-1", "r0-32-2", "r0-32-3", "r0-32-4"], "{around} columns");
            let mut all: Vec<u64> = (0..around).map(|c| PlotKey::at(0, 32, c, around).out).collect();
            all.sort_unstable();
            assert_eq!(all, (0..around).collect::<Vec<u64>>(), "{around} columns, each its own name and none left out");
            assert_eq!(PlotKey { ring: 0, row: 32, out: around }.column(around), None);
        }
        // The names go out from Main Street in the order the columns open in.
        let homes = Homes { columns: vec![0, -1, 1, -2], stand: Stand { near_yours: 0, near_middle: 0 } };
        let open: Vec<u64> = homes.columns_of(252).expect("the columns").into_iter().map(|c| PlotKey::at(0, 32, c, 252).out).collect();
        assert_eq!(open, [0, 1, 2, 3]);
    }

    /// What a person reads of a plot is its address, never its id.
    #[cfg(feature = "native")]
    #[test]
    fn a_person_reads_an_address() {
        assert_eq!(address_words("r0-32-0"), "1 Street 17");
        assert_eq!(address_words("r0-32-1"), "3 Street 17");
        assert_eq!(address_words("p2"), "p2");
    }

    /// One plot, one name: another spelling of it, a park's plot and the old ids name no cell.
    #[test]
    fn only_a_cell_s_own_name_names_it() {
        for id in ["p1", "park-r23", "r0-32", "r0-32-0-1", "r0-032-0", "r+0-32-0", "R0-32-0", "r0-32--1", " r0-32-0", "r0-32-0 ", "", "r"] {
            assert_eq!(PlotKey::of(id), None, "{id:?}");
        }
        assert_eq!((PlotKey::at_address(0, 0, 1), PlotKey::at_address(0, 1, 0)), (None, None), "no street 0 and no house 0");
    }

    #[test]
    fn the_columns_count_both_ways_from_main_street() {
        let homes = |columns: &[i64]| Homes { columns: columns.to_vec(), stand: Stand { near_yours: 0, near_middle: 0 } };
        assert_eq!(homes(&[0, -1, 251]).columns_of(252), Ok(vec![0, 251]), "the last column is the one before Main Street");
        assert_eq!(homes(&[-252]).columns_of(252), Ok(vec![0]));
        assert!(homes(&[252]).columns_of(252).is_err() && homes(&[-253]).columns_of(252).is_err());
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        assert_eq!(Homes::load(&data).expect("homes.ron").columns_of(252), Ok(vec![0, 251]));
    }
}
