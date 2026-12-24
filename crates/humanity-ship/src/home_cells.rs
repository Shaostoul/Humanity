//! WHICH CELLS OF THE RING PEOPLE CAN LIVE ON, AND WHAT EACH IS CALLED (docs/design/ship-homes-and-logistics.md
//! section 10, rung 1, 2026-12-23). The operator: "Let's make every plot assignable."
//!
//! A PLOT IS A CELL. Until this rung the homes were a list, `p1` to `p12`, and a plot's name said nothing of
//! where it stood. Now a plot is named by its cell of the ship's grid: `r0-32-0` is ring 0, row 32, column 0
//! (`PlotKey`). Whether a cell is a home, and where it stands, the grid answers; nothing lists them.
//!
//! ITS ADDRESS is worked out from the same three numbers, for a person to read: "1 Street 17". A street
//! runs round the ring between two rows of homes, and the streets are counted from the ring's glass end: a
//! pair's fore row (even) faces the street before it, its aft row (odd) the one after it.
//! The house numbers go up round the ring from Main Street, odd on the street's one side and even on the
//! other, so number 503 is next door to Main Street on its other side. The page's map of the homes and the
//! website's number them the same way (src/gui/pages/home_map/plan.rs, web/shared/home-map.js).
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
//!
//! THE MAP ([`RingMap`]): a ring in one letter a plot, what a person choosing where to live is shown
//! (`game_home`'s `map`, starts.rs). It says that a home is lived in and never by whom.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// The file, relative to the data dir.
pub const HOMES_FILE: &str = "ship/homes.ron";

/// One cell of the ship: its ring, counted from the bow; its row along the ring, from the glass end; and
/// its column round the ring, from Main Street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlotKey {
    pub ring: u64,
    pub row: u64,
    pub col: u64,
}

impl PlotKey {
    /// The cell a home's plot id names; None for a park's or a commons' plot, and for anything else. Only the one
    /// spelling `Display` writes is read, so a plot has one name.
    pub fn of(id: &str) -> Option<PlotKey> {
        let mut parts = id.strip_prefix('r')?.split('-').map(|n| n.parse::<u64>().ok());
        let key = PlotKey { ring: parts.next()??, row: parts.next()??, col: parts.next()?? };
        (parts.next().is_none() && key.to_string() == id).then_some(key)
    }

    /// The cell a person names: by its id, or by its address in English as [`plain_address`] writes it ("503
    /// Street 17", in small letters or capitals), which is on the ring people live in.
    pub fn named(text: &str) -> Option<PlotKey> {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [house, "street", street] => PlotKey::at_address(0, street.parse().ok()?, house.parse().ok()?),
            _ => PlotKey::of(text.trim()),
        }
    }

    /// The number of its street: the round path its row faces, counted from 1 at the ring's glass end.
    pub fn street(&self) -> u64 {
        self.row.div_ceil(2) + 1
    }

    /// Its house number on that street.
    pub fn house(&self) -> u64 {
        self.col * 2 + self.row % 2 + 1
    }

    /// The home with house number `house` on street `street` of ring `ring`; None for a number no street or no
    /// house has. The way back from an address: [`PlotKey::street`] and [`PlotKey::house`].
    pub fn at_address(ring: u64, street: u64, house: u64) -> Option<PlotKey> {
        let (street, house) = (street.checked_sub(1)?, house.checked_sub(1)?);
        Some(PlotKey { ring, row: (street * 2).checked_sub(house % 2)?, col: house / 2 })
    }
}

impl std::fmt::Display for PlotKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{}-{}-{}", self.ring, self.row, self.col)
    }
}

/// A plot's address in English, for what a server says itself ("You already have a home on this ship: a
/// homestead, 1 Street 17."): the server has no word files. An id that is no cell's is given back as it is.
pub fn plain_address(plot: &str) -> String {
    PlotKey::of(plot).map_or_else(|| plot.to_string(), |key| format!("{} Street {}", key.house(), key.street()))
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

/// A HOME'S LETTER in [`RingMap::kinds`]: nobody lives there and you can.
pub const FREE: u8 = b'h';
/// Somebody lives there. Never who.
pub const TAKEN: u8 = b't';
/// A home nobody can live in yet.
pub const SHUT: u8 = b'x';

/// THE MAP OF A RING'S HOMES: the ring laid flat, its measures in metres, and what each of its plots is. The
/// map on the page Your home, the website's, and the one on the town square's floor are all drawn from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RingMap {
    pub ring: u64,
    /// Rows along the ring from its glass end, and plots round it from Main Street.
    pub rows: u64,
    pub cols: u64,
    /// Plots side by side between two cross paths.
    pub block: u64,
    pub along_m: f64,
    pub around_m: f64,
    /// The width of a street, and of a cross path.
    pub path_m: f64,
    pub cross_m: f64,
    /// From the ring's end to its first street.
    pub margin_m: f64,
    /// A tram line runs under every so many blocks' cross path.
    pub line_every: u64,
    /// The row and column of each town square: the first at Main Street.
    pub squares: Vec<(u64, u64)>,
    /// One letter a plot, row by row: [`FREE`], [`TAKEN`] or [`SHUT`] for a home; c for a place everybody shares, p a park,
    /// s the stairs down, r a ramp down, l an air shaft.
    pub kinds: String,
}

impl RingMap {
    /// The ring `ring` of the grid `g` with nobody living on it. `open`: can people live on this cell;
    /// `shared`: do the shared places stand on it.
    pub fn of(rules: &crate::ship_gen::GenRules, g: &crate::ship_gen::RingGrid, ring: u64, squares: Vec<(u64, u64)>, open: impl Fn(PlotKey) -> bool, shared: &std::collections::BTreeSet<(u64, u64)>) -> RingMap {
        let block = g.cells_around / g.blocks.max(1);
        let kind = g.cell_kinds(rules);
        let letter = |row: u64, col: u64| match kind(row, col).map(|k| rules.shared_cells[k].id.as_str()) {
            Some("park") => 'p',
            Some("stair") => 's',
            Some("ramp") => 'r',
            Some("shaft") => 'l',
            Some(_) => 'c',
            None if shared.contains(&(row, col)) => 'c',
            None => char::from(if open(PlotKey { ring, row, col }) { FREE } else { SHUT }),
        };
        RingMap {
            ring,
            rows: g.rows,
            cols: g.cells_around,
            block,
            along_m: rules.grid.cell_along_m,
            around_m: (g.block_pitch_m - g.path_around_m) / block.max(1) as f64,
            path_m: g.round_path_m,
            cross_m: g.path_around_m,
            margin_m: g.margin_m,
            line_every: g.tram_every(rules),
            squares,
            kinds: (0..g.rows).flat_map(|row| (0..g.cells_around).map(move |col| (row, col))).map(|(row, col)| letter(row, col)).collect(),
        }
    }

    /// The same ring with somebody living on each of `plots`; one that is no home of it changes nothing.
    pub fn lived_in<'a>(&self, plots: impl IntoIterator<Item = &'a str>) -> RingMap {
        let mut kinds = self.kinds.clone().into_bytes();
        for key in plots.into_iter().filter_map(PlotKey::of).filter(|k| k.ring == self.ring && k.col < self.cols) {
            if let Some(k) = kinds.get_mut((key.row * self.cols + key.col) as usize).filter(|k| matches!(**k, FREE | SHUT)) {
                *k = TAKEN;
            }
        }
        RingMap { kinds: String::from_utf8(kinds).unwrap_or_default(), ..self.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE MAP OF THE SHIP AS IT STANDS: a letter for each of a ring's plots; the homes people can live in and no
    /// others free; the shared places, and the town square among them, everybody's; and nobody living anywhere until
    /// it is said, when only that home changes. The second ring is all shut.
    #[cfg(feature = "native")]
    #[test]
    fn the_map_says_what_every_plot_of_the_ring_is() {
        let ship = crate::ring_plots::world_ship(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
        assert_eq!(ship.rings.len(), 2);
        let map = &ship.rings[0];
        assert_eq!((map.ring, map.rows, map.cols, map.block, map.kinds.len()), (0, 72, 252, 4, 18_144));
        assert_eq!((map.along_m, map.around_m, map.path_m, map.line_every), (34.0, 55.0, 6.0, 3));
        let at = |map: &RingMap, row: u64, col: u64| map.kinds.as_bytes()[(row * map.cols + col) as usize];
        let all = |map: &RingMap, letter: u8| map.kinds.bytes().enumerate().filter(|(_, k)| *k == letter).map(|(i, _)| PlotKey { ring: map.ring, row: i as u64 / map.cols, col: i as u64 % map.cols }.to_string()).collect::<std::collections::BTreeSet<_>>();
        let homes: std::collections::BTreeSet<String> = ship.plots.iter().filter(|p| PlotKey::of(&p.id).is_some()).map(|p| p.id.clone()).collect();
        assert_eq!(all(map, FREE), homes, "the homes that can be lived in");
        assert_eq!(map.squares, [(35, 0)]);
        for (row, col) in &map.squares {
            assert_eq!(at(map, *row, *col), b'c', "the town square at row {row}, column {col}");
        }
        for (row, col, what) in [(34, 0, b'c'), (36, 0, b'c'), (26, 0, b'c'), (23, 251, b'p'), (0, 1, SHUT)] {
            assert_eq!(char::from(at(map, row, col)), char::from(what), "row {row}, column {col}");
        }
        for letter in [b's', b'r', b'l'] {
            assert!(all(map, letter).len() > 50, "{} is on the map", char::from(letter));
        }
        assert!(all(map, TAKEN).is_empty() && all(&ship.rings[1], FREE).is_empty(), "nobody lives here yet, and nobody can on the second ring");

        let lived = map.lived_in(["r0-30-0", "r0-32-251", "park-r23", "r1-30-0", "r0-34-0", "r9-9-999", "p1"]);
        assert_eq!(all(&lived, TAKEN).into_iter().collect::<Vec<_>>(), ["r0-30-0", "r0-32-251"]);
        assert_eq!(all(&lived, FREE).len(), homes.len() - 2);
        assert_eq!(RingMap { kinds: map.kinds.clone(), ..lived }, *map, "and nothing else changed");
        let sent: RingMap = serde_json::from_str(&serde_json::to_string(map).unwrap()).unwrap();
        assert_eq!(sent, *map, "as it is sent");
    }

    /// Every cell of the steel ship's two rings, there and back again: by its id, and by its address.
    #[test]
    fn a_plot_s_name_and_its_address_lead_back_to_it() {
        let mut addresses = std::collections::HashSet::new();
        for ring in 0..2 {
            for row in 0..72 {
                for col in 0..252 {
                    let key = PlotKey { ring, row, col };
                    assert_eq!(PlotKey::of(&key.to_string()), Some(key));
                    assert_eq!(PlotKey::at_address(ring, key.street(), key.house()), Some(key), "{key} from its address");
                    assert!(addresses.insert((ring, key.street(), key.house())), "{key} has an address of its own");
                }
            }
        }
        assert_eq!(addresses.len(), 2 * 18_144);
        let first = PlotKey { ring: 0, row: 32, col: 0 };
        assert_eq!((first.to_string().as_str(), first.house(), first.street()), ("r0-32-0", 1, 17));
        // Across the street from it stands the aft row of the pair before; behind it, a home on the next street.
        let of = |row, col| { let k = PlotKey { ring: 0, row, col }; (k.house(), k.street()) };
        assert_eq!((of(32, 251), of(31, 0), of(33, 0), of(71, 0)), ((503, 17), (2, 17), (2, 18), (2, 37)));
    }

    /// What a person reads of a plot is its address, never its id.
    #[cfg(feature = "native")]
    #[test]
    fn a_person_reads_an_address() {
        for (plot, address) in [("r0-32-0", "1 Street 17"), ("r0-32-251", "503 Street 17"), ("p2", "p2")] {
            assert_eq!((address_words(plot).as_str(), plain_address(plot).as_str()), (address, address));
        }
        for text in ["503 Street 17", " 503  street 17 ", "r0-32-251"] {
            assert_eq!(PlotKey::named(text).map(|k| k.to_string()).as_deref(), Some("r0-32-251"), "{text:?}");
        }
        for text in ["503 Street", "Street 17", "0 Street 17", "503 Road 17", "a1b2c3d4", ""] {
            assert_eq!(PlotKey::named(text), None, "{text:?}");
        }
    }

    /// One plot, one name: another spelling of it, a park's plot and the old ids name no cell.
    #[test]
    fn only_a_cell_s_own_name_names_it() {
        for id in ["p1", "park-r23", "r0-32", "r0-32-0-1", "r0-032-0", "r+0-32-0", "R0-32-0", "r0-32--1", " r0-32-0", "r0-32-0 ", "", "r"] {
            assert_eq!(PlotKey::of(id), None, "{id:?}");
        }
        assert_eq!((PlotKey::at_address(0, 0, 1), PlotKey::at_address(0, 1, 0)), (None, None), "no street 0 and no house 0");
        assert_eq!(PlotKey::at_address(0, 1, 2), None, "the first street has homes on one side only");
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
