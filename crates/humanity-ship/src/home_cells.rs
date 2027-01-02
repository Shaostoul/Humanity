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
//! WHICH ARE OPEN (data/ship/homes.ron, [`Homes`]): so many columns of the ring, the nearest to Main Street first. The
//! two beside it as shipped: every open home is held in a list still, so the rest open when a home is worked out from
//! its cell (ship-generator.md section 11, F3). In an odd row the home stands turned half round (half_turn.rs).
//!
//! WHICH STAND AS THEMSELVES. A home standing whole has its rooms, its lamps, its doors and its garden, and
//! costs the frame for each; every other home of the ring is a copy of a home (engine/plot_copies.rs). So
//! only the few nearest to where you are stand whole ([`Homes::stand`], `ShipStructure::standing_plots`), and
//! as you walk others take their place (engine/surroundings.rs). It is a matter of drawing alone: every
//! open home is as real to the server, and the number is not in the ship's hash.
//!
//! THE MAP ([`RingMap`]): a ring in one letter a plot, what a person choosing where to live is shown
//! (`game_home`'s `map`, starts.rs). It says that a home is lived in and never by whom.

use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};

use crate::ship_gen::CellKind;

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

    /// Its column as data/ship/homes.ron counts them, the same on a ring of any size: 0 is the first past Main Street, -1 the
    /// first before it.
    pub fn from_main_street(&self) -> i64 {
        let n = (self.out / 2) as i64;
        if self.out % 2 == 0 { n } else { -1 - n }
    }

    /// The cell a home's plot id names; None for a park's or a commons' plot, and for anything else. Only the one
    /// spelling `Display` writes is read, so a plot has one name.
    pub fn of(id: &str) -> Option<PlotKey> {
        let mut parts = id.strip_prefix('r')?.split('-').map(|n| n.parse::<u64>().ok());
        let key = PlotKey { ring: parts.next()??, row: parts.next()??, out: parts.next()?? };
        (parts.next().is_none() && key.to_string() == id).then_some(key)
    }

    /// The cell a person names: by its id, or by its address in English as [`plain_address`] writes it ("3
    /// Street 17", in small letters or capitals), which is on the ring people live in.
    pub fn named(text: &str) -> Option<PlotKey> {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            [house, "street", street] => PlotKey::at_address(0, street.parse().ok()?, house.parse().ok()?),
            _ => PlotKey::of(text.trim()),
        }
    }

    /// The number of its street: the round path its row faces, counted from 1 at the ring's glass end. An even
    /// row has it on its fore side and an odd row on its aft, so Street 18 runs between rows 33 and 34.
    pub fn street(&self) -> u64 {
        (self.row + 1) / 2 + 1
    }

    /// Its house number on that street.
    pub fn house(&self) -> u64 {
        self.out * 2 + self.row % 2 + 1
    }

    /// Whether a home here stands turned half round (half_turn.rs): an odd row has its street on its aft side.
    pub fn home_turned(&self) -> bool {
        self.row % 2 == 1
    }

    /// The home with house number `house` on street `street` of ring `ring`; None for a number no street or no
    /// house has. The way back from an address: [`PlotKey::street`] and [`PlotKey::house`].
    pub fn at_address(ring: u64, street: u64, house: u64) -> Option<PlotKey> {
        let (way, house) = (street.checked_sub(1)?, house.checked_sub(1)?);
        // No row stands before the first street.
        Some(PlotKey { ring, row: (way * 2).checked_sub(house % 2)?, out: house / 2 })
    }
}

impl std::fmt::Display for PlotKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{}-{}-{}", self.ring, self.row, self.out)
    }
}

/// A plot's address in English, for what a server says itself ("You already have a home on this ship: a
/// homestead, 1 Street 17."): the server has no word files. An id that is no cell's is given back as it is.
pub fn plain_address(plot: &str) -> String {
    PlotKey::of(plot).map_or_else(|| plot.to_string(), |key| format!("{} Street {}", key.house(), key.street()))
}

/// A plot's address as a person reads it: "1 Street 17" (`maps.find.address`). An id that is no cell's is given back as it is.
#[cfg(feature = "native")]
pub fn address_words(plot: &str) -> String {
    PlotKey::of(plot).map_or_else(|| plot.to_string(), address_of)
}

/// A home's address with its number, as a person reads it: "2 Street 18, home 1", and on a ring but the first "2 Street 18, ring 2, home 1".
/// Without a number, the address.
#[cfg(feature = "native")]
pub fn home_words(plot: &str, number: Option<u32>) -> String {
    let address = address_words(plot);
    match (number, PlotKey::of(plot).map_or(0, |key| key.ring)) {
        (None, _) => address,
        (Some(n), 0) => humanity_core::i18n::tf("home_map.address_home", &[("address", &address), ("n", &n)]),
        (Some(n), ring) => humanity_core::i18n::tf("home_map.address_ring_home", &[("address", &address), ("ring", &(ring + 1)), ("n", &n)]),
    }
}

/// The address of a cell, a home's or not.
#[cfg(feature = "native")]
pub fn address_of(key: PlotKey) -> String {
    let street = humanity_core::i18n::tf("ship_zones.street_n", &[("n", &key.street())]);
    humanity_core::i18n::tf("maps.find.address", &[("n", &key.house()), ("street", &street)])
}

/// data/ship/homes.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Homes {
    /// The columns people can live in, counted round the ring from Main Street: 0 is the first past it, -1
    /// the first before it. The file says how many (`outward`).
    #[serde(deserialize_with = "columns_outward")]
    pub columns: Vec<i64>,
    pub stand: Stand,
}

/// How many of the ring's plots stand as themselves, their rooms, doors and gardens and all: the nearest to where you are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub homes: usize,
    /// Parks, commons and meadows.
    pub shared: usize,
}

/// The nearest `n` columns to Main Street, one past it, one before it, and so on out.
pub fn outward(n: u32) -> Vec<i64> {
    (0..i64::from(n)).map(|k| if k % 2 == 0 { k / 2 } else { -1 - k / 2 }).collect()
}

fn columns_outward<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<i64>, D::Error> {
    u32::deserialize(d).map(outward)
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
/// A home the server's owner keeps aside, to give away as a gift or a prize.
pub const PRIZE: u8 = b'g';
/// A home nobody is ever given: the hens'.
pub const NEVER: u8 = b'n';

/// Whether a plot's letter is a home's.
pub fn is_home(letter: u8) -> bool {
    matches!(letter, FREE | TAKEN | SHUT | PRIZE | NEVER)
}

/// THE LIST OF A RING'S HOMES: each home's number, 1 for the nearest to `hall`, straight across the floor the shorter way round, to the
/// whole square metre; of two as near, the one first in the map. `kinds`: a letter a plot; `middle`: a plot's middle, metres round and
/// along; `round_m`: once round. The website counts them the same (web/shared/home-map.js).
pub fn numbered(kinds: &[u8], middle: impl Fn(usize) -> (f64, f64), hall: (f64, f64), round_m: f64) -> Vec<u32> {
    let homes = kinds.iter().enumerate().filter(|(_, k)| is_home(**k)).map(|(i, _)| i);
    let mut far: Vec<(f64, usize)> = homes
        .map(|i| {
            let (s, x) = middle(i);
            let round = (s - hall.0).rem_euclid(round_m);
            let (a, b) = (if round > round_m / 2.0 { round - round_m } else { round }, x - hall.1);
            ((a * a + b * b).round(), i)
        })
        .collect();
    far.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut numbers = vec![0; kinds.len()];
    for (n, (_, i)) in far.into_iter().enumerate() {
        numbers[i] = n as u32 + 1;
    }
    numbers
}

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
    /// The width of a street, and of a cross path as if all were alike (a town centre's is wider than the rest).
    pub path_m: f64,
    pub cross_m: f64,
    /// From the ring's end to its first street.
    pub margin_m: f64,
    /// A tram line runs under every so many blocks' cross path.
    pub line_every: u64,
    /// The row and column of each town square: the first at Main Street.
    pub squares: Vec<(u64, u64)>,
    /// The middle of the first town hall, metres round and along on this map: home number 1 is the nearest to it.
    pub hall_m: (f64, f64),
    /// One letter a plot, row by row: [`FREE`], [`TAKEN`], [`SHUT`], [`PRIZE`] or [`NEVER`] for a home; c for a place everybody shares, p a
    /// park, s the stairs down, r a ramp down, l an air shaft, a the herds' grass, m a meadow kept free of homes.
    pub kinds: String,
    /// The homes' numbers never change again: the server wrote them down when its owner opened the homes ([`write_down`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
    /// The numbers as they were written down, plot by plot, 0 for one that is no home. Empty while the ship counts them so anyway: only
    /// a ship rebuilt since then has any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub written: Vec<u32>,
}

impl RingMap {
    /// The ring `ring` of the grid `g` with nobody living on it. `open`: can people live on this cell.
    /// Its numbers count from its middle on Main Street until the ship says where the first town hall is (`ring_plots`).
    pub fn of(rules: &crate::ship_gen::GenRules, g: &crate::ship_gen::RingGrid, ring: u64, squares: Vec<(u64, u64)>, open: impl Fn(PlotKey) -> bool) -> RingMap {
        let block = g.cells_around / g.blocks.max(1);
        let letter = |(row, col): (u64, u64), kind: CellKind| match kind {
            CellKind::Shared(k) => match rules.shared_cells[k].id.as_str() {
                "park" => 'p',
                "stair" => 's',
                "ramp" => 'r',
                "shaft" => 'l',
                _ => 'c',
            },
            CellKind::Grass(_) => 'a',
            CellKind::Kept(_) => 'm',
            CellKind::Centre(_) => 'c',
            CellKind::Home => char::from(if open(PlotKey::at(ring, row, col, g.cells_around)) { FREE } else { SHUT }),
        };
        RingMap {
            ring,
            rows: g.rows,
            cols: g.cells_around,
            block,
            along_m: rules.grid.cell_along_m,
            around_m: (g.block_pitch_m - g.path_around_m) / block.max(1) as f64,
            path_m: g.round_path_m,
            cross_m: g.mean_path_m(),
            margin_m: g.margin_m,
            line_every: g.tram_every(rules),
            squares,
            hall_m: (0.0, 0.0),
            fixed: false,
            written: Vec::new(),
            kinds: g.cell_kinds(rules).into_iter().map(|(cell, kind)| letter(cell, kind)).collect(),
        }
    }

    /// Whether a home stands, or will, in row `row` and column `col`.
    pub fn is_home(&self, row: u64, col: u64) -> bool {
        self.kinds.as_bytes().get((row * self.cols + col) as usize).is_some_and(|k| is_home(*k))
    }

    /// The plot in row `row` and column `col` of it.
    pub fn key(&self, row: u64, col: u64) -> PlotKey {
        PlotKey::at(self.ring, row, col, self.cols)
    }

    /// The row and column `key` has here; None for a plot this ring has not.
    pub fn row_col(&self, key: PlotKey) -> Option<(u64, u64)> {
        Some((key.row, key.column(self.cols)?)).filter(|(row, _)| key.ring == self.ring && *row < self.rows)
    }

    /// A row's fore edge, metres along.
    pub fn row_x(&self, row: u64) -> f64 {
        self.margin_m + self.path_m + (row / 2) as f64 * (2.0 * self.along_m + self.path_m) + (row % 2) as f64 * self.along_m
    }

    /// EVERY HOME'S NUMBER, plot by plot, 0 for one that is no home (the operator, 2026-12-24: "I want to be the first home in the
    /// list closest to the town hall"; and each ring has "all the numbers players might want"). All of the ring's homes are counted, free,
    /// lived in or not open yet, so a home keeps its number while more of the ship opens ([`numbered`]); and as they were written down, if they were.
    pub fn numbers(&self) -> Vec<u32> {
        if self.written.len() == self.kinds.len() { self.written.clone() } else { self.counted() }
    }

    fn counted(&self) -> Vec<u32> {
        let pitch = self.block as f64 * self.around_m + self.cross_m;
        let middle = |i: usize| {
            let (row, col) = (i as u64 / self.cols.max(1), i as u64 % self.cols.max(1));
            let s = (col / self.block.max(1)) as f64 * pitch + self.cross_m / 2.0 + (col % self.block.max(1)) as f64 * self.around_m;
            (s + self.around_m / 2.0, self.row_x(row) + self.along_m / 2.0)
        };
        numbered(self.kinds.as_bytes(), middle, self.hall_m, (self.cols / self.block.max(1)) as f64 * pitch)
    }

    /// The homes' numbers as `order` has them, every home of the ship when its owner opened the homes, each ring's by its number: a home keeps
    /// its own for good, a home that is gone leaves its number to nobody, and one added since has the next number at the end.
    pub fn write_down(&mut self, order: &[PlotKey]) {
        self.written.clear();
        let counted = self.counted();
        let (mut numbers, mut last) = (vec![0; counted.len()], 0);
        for key in order.iter().filter(|k| k.ring == self.ring) {
            last += 1;
            if let Some(i) = self.cell(key).filter(|&i| counted[i] > 0) {
                numbers[i] = last;
            }
        }
        let mut new: Vec<usize> = (0..counted.len()).filter(|&i| counted[i] > 0 && numbers[i] == 0).collect();
        new.sort_by_key(|&i| counted[i]);
        for i in new {
            last += 1;
            numbers[i] = last;
        }
        self.fixed = true;
        self.written = if numbers == counted { Vec::new() } else { numbers };
    }

    /// Where a cell stands in `kinds`.
    fn cell(&self, key: &PlotKey) -> Option<usize> {
        let i = (key.row * self.cols + key.column(self.cols)?) as usize;
        (key.ring == self.ring && i < self.kinds.len()).then_some(i)
    }

    /// The ring's homes by their number, each with it.
    pub fn in_order(&self) -> Vec<(u32, PlotKey)> {
        let mut homes: Vec<(u32, PlotKey)> = self
            .numbers()
            .into_iter()
            .enumerate()
            .filter(|(_, n)| *n > 0)
            .map(|(i, n)| (n, PlotKey::at(self.ring, i as u64 / self.cols, i as u64 % self.cols, self.cols)))
            .collect();
        homes.sort_unstable_by_key(|(n, _)| *n);
        homes
    }

    /// The same ring with `letter` ([`TAKEN`], [`PRIZE`], [`NEVER`]) on each home of `plots` that has none of its own yet; a plot that is no home of
    /// it changes nothing.
    pub fn with<'a>(&self, plots: impl IntoIterator<Item = &'a str>, letter: u8) -> RingMap {
        let mut kinds = self.kinds.clone().into_bytes();
        for i in plots.into_iter().filter_map(PlotKey::of).filter_map(|k| self.cell(&k)) {
            if matches!(kinds[i], FREE | SHUT) {
                kinds[i] = letter;
            }
        }
        RingMap { kinds: String::from_utf8(kinds).unwrap_or_default(), ..self.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A HOME'S NUMBER IS ITS OWN (the operator, 2026-12-24: number 1 is the home nearest the first town hall, on every ring): every home has
    /// one, counted from there; and it stays the same while more of the ship opens.
    #[cfg(feature = "native")]
    #[test]
    fn every_home_has_a_number_that_stays_while_the_ship_opens() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = |columns: u32| {
            let homes = Homes { columns: outward(columns), ..Homes::load(&data).expect("homes.ron") };
            crate::ring_plots::world_ship_of(&data, &homes).expect("the world ship")
        };
        let (few, more) = (ship(2), ship(24));
        let of = |s: &crate::ship_structure::ShipStructure| s.rings.iter().map(RingMap::numbers).collect::<Vec<_>>();
        let numbers = of(&few);
        assert_eq!(numbers, of(&more), "opening twenty-two more columns of homes changes no number");
        assert_eq!(numbers[0], numbers[1], "each ring counts its own from 1, and they are alike");
        let mut seen: Vec<u32> = numbers[0].iter().copied().filter(|n| *n > 0).collect();
        seen.sort_unstable();
        assert_eq!(seen, (1..=16_005).collect::<Vec<u32>>(), "every home of the ring has one");
        for ship in [&few, &more] {
            let plots = crate::ship_structure::ShipPlots::of_ship(ship);
            let id = |name: &str| plots.home_named(name).map(|(ring, n, id)| (ring, n, id.to_string()));
            assert_eq!(id("1"), Some((1, 1, "r0-33-0".into())), "home number 1 is the nearest to the first town hall");
            assert_eq!(plots.nearest_first().next().map(|p| p.id.as_str()), Some("r0-33-0"), "and is given out first");
            for p in plots.nearest_first().filter(|p| PlotKey::of(&p.id).is_some()) {
                let n = plots.number(&p.id).expect("a home has a number");
                assert_eq!(id(&n.to_string()), Some((1, n, p.id.clone())));
            }
            assert_eq!(plots.number("park-r0-31-1"), None, "a park has none");
            // As a person writes it: on another ring, by its address, by its plot's id; and what no home is.
            for name in ["ring 2, home 1", "Ring 2 Home 1", "2, 1", "2/1", "r1-33-0"] {
                assert_eq!(id(name), Some((2, 1, "r1-33-0".into())), "{name}");
            }
            for name in ["home 1", "Home 1", " 1 ", "ring 1, home 1", "2 Street 18", "r0-33-0"] {
                assert_eq!(id(name), Some((1, 1, "r0-33-0".into())), "{name}");
            }
            for name in ["0", "16006", "3, 1", "ring 2", "ring 2, home", "one", "", "1 2 3", "-1", "1 Street 18", "park-r0-31-1"] {
                assert_eq!(id(name), None, "{name}");
            }
            let far = id("16005").expect("the last of the first ring").2;
            assert!(plots.plot(&far).is_none(), "{far}: a home nobody can live in yet has its number too");
            assert_eq!(plots.homes_numbered(1).collect::<Vec<_>>(), ["r0-33-0", "r1-33-0"], "one of each number on each ring");
        }
    }

    /// WHAT IS WRITTEN DOWN STAYS (the Orchestrator, 2026-12-24: "write the order down once, on opening day, and read it from then on"): on a ship
    /// whose homes changed since, each home keeps its number, a new one has the next at the end, and nobody gets the number of one that is gone.
    /// On a ship that counts them so anyway nothing is sent. (Seen red with the new homes counted among the old.)
    #[cfg(feature = "native")]
    #[test]
    fn numbers_written_down_stay_on_a_ship_that_is_rebuilt() {
        let ship = crate::ring_plots::world_ship(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
        let mut plots = crate::ship_structure::ShipPlots::of_ship(&ship);
        let text = plots.numbers_text();
        assert_eq!(text.split(' ').count(), 32_010);
        plots.write_down(&text);
        assert!(plots.rings.iter().all(|m| m.fixed && m.written.is_empty()), "this ship counts them so");
        assert_eq!(plots.numbers_text(), text);

        // Homes 2 and 5 become a park, and a park becomes a home, right beside the first town hall.
        let mut rebuilt = ship.clone();
        let of = |n: u32| ship.rings[0].in_order()[n as usize - 1].1;
        let map = &mut rebuilt.rings[0];
        let mut kinds = map.kinds.clone().into_bytes();
        let park = PlotKey::of("r0-31-1").unwrap();
        for (key, letter) in [(of(2), b'p'), (of(5), b'p'), (park, SHUT)] {
            let i = map.cell(&key).unwrap();
            assert_ne!(kinds[i], letter, "{key}");
            kinds[i] = letter;
        }
        map.kinds = String::from_utf8(kinds).unwrap();
        let mut plots = crate::ship_structure::ShipPlots::of_ship(&rebuilt);
        let id = |plots: &crate::ship_structure::ShipPlots, n: u32| plots.home_named(&n.to_string()).map(|(_, _, id)| id.to_string());
        assert_ne!(id(&plots, 3), Some(of(3).to_string()), "counted anew they would move");
        plots.write_down(&text);
        for n in [1, 3, 4, 6, 7, 69, 420, 16_005] {
            assert_eq!(id(&plots, n), Some(of(n).to_string()), "home {n}");
        }
        assert_eq!((id(&plots, 2), id(&plots, 5), id(&plots, 16_006)), (None, None, Some(park.to_string())));
        assert_eq!(plots.number(&of(3).to_string()), Some(3), "the way back");
        assert!(plots.rings[0].fixed && plots.rings[0].written.len() == 18_432 && plots.rings[1].written.is_empty());
        let sent: RingMap = serde_json::from_str(&serde_json::to_string(&plots.rings[0]).unwrap()).unwrap();
        assert_eq!(sent.numbers(), plots.rings[0].numbers(), "as it is sent");
    }

    /// THE MAP OF THE SHIP AS IT STANDS: a letter for each of a ring's plots; the homes people can live in and no
    /// others free; the shared places, and the town square among them, everybody's; and nobody living anywhere until
    /// it is said, when only that home changes. The second ring is all shut.
    #[cfg(feature = "native")]
    #[test]
    fn the_map_says_what_every_plot_of_the_ring_is() {
        let ship = crate::ring_plots::world_ship(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the world ship");
        assert_eq!(ship.rings.len(), 2);
        let map = &ship.rings[0];
        assert_eq!((map.ring, map.rows, map.cols, map.block, map.kinds.len()), (0, 72, 256, 4, 18_432));
        assert_eq!((map.along_m, map.around_m, map.path_m, map.line_every), (34.0, 55.0, 6.0, 4));
        let at = |map: &RingMap, row: u64, col: u64| map.kinds.as_bytes()[(row * map.cols + col) as usize];
        let all = |map: &RingMap, letter: u8| map.kinds.bytes().enumerate().filter(|(_, k)| *k == letter).map(|(i, _)| PlotKey::at(map.ring, i as u64 / map.cols, i as u64 % map.cols, map.cols).to_string()).collect::<std::collections::BTreeSet<_>>();
        let homes: std::collections::BTreeSet<String> = ship.plots.iter().filter(|p| PlotKey::of(&p.id).is_some()).map(|p| p.id.clone()).collect();
        assert_eq!(all(map, FREE), homes, "the homes that can be lived in");
        assert_eq!(all(map, SHUT).len() + homes.len(), 16_005, "every home of the ring");
        assert_eq!(map.squares, (0..8).map(|k| (35, 32 * k)).collect::<Vec<_>>(), "a square in each of the eight town centres");
        for (row, col) in &map.squares {
            assert_eq!(at(map, *row, *col), b'c', "the town square at row {row}, column {col}");
        }
        for (row, col, what) in [(34, 0, b'c'), (36, 0, b'c'), (26, 0, b'c'), (31, 255, b'p'), (0, 1, b'm'), (35, 1, b'm')] {
            assert_eq!(char::from(at(map, row, col)), char::from(what), "row {row}, column {col}");
        }
        for letter in [b's', b'r', b'l', b'a', b'm'] {
            assert!(all(map, letter).len() > 50, "{} is on the map", char::from(letter));
        }
        assert!(all(map, TAKEN).is_empty() && all(&ship.rings[1], FREE).is_empty(), "nobody lives here yet, and nobody can on the second ring");

        let lived = map.with(["r0-30-0", "r0-32-1", "park-r23", "r1-30-0", "r0-34-0", "r9-9-999", "r0-9-999", "p1"], TAKEN);
        assert_eq!(all(&lived, TAKEN).into_iter().collect::<Vec<_>>(), ["r0-30-0", "r0-32-1"]);
        assert_eq!((at(&lived, 30, 0), at(&lived, 32, 255)), (TAKEN, TAKEN), "each side of Main Street");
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
                for col in 0..256 {
                    let key = PlotKey::at(ring, row, col, 256);
                    assert_eq!(key.column(256), Some(col), "{key} from its column");
                    assert_eq!(PlotKey::of(&key.to_string()), Some(key));
                    assert_eq!(PlotKey::at_address(ring, key.street(), key.house()), Some(key), "{key} from its address");
                    assert!(addresses.insert((ring, key.street(), key.house())), "{key} has an address of its own");
                }
            }
        }
        assert_eq!(addresses.len(), 2 * 18_432);
        let first = PlotKey { ring: 0, row: 32, out: 0 };
        assert_eq!((first.to_string().as_str(), first.house(), first.street()), ("r0-32-0", 1, 17));
        assert_eq!((PlotKey { out: 1, ..first }.house(), PlotKey { row: 31, ..first }.house()), (3, 2));
        assert_eq!((PlotKey { row: 31, ..first }.street(), PlotKey { row: 33, ..first }.street()), (17, 18), "across the street, and back to back with it");
        assert_eq!(PlotKey::at_address(0, 1, 2), None, "nobody lives before the first street");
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
        // The names go out from Main Street in the order the columns open in, and lead back to the file's own count.
        let homes = Homes { columns: outward(12), stand: Stand::default() };
        let open: Vec<PlotKey> = homes.columns_of(252).expect("the columns").into_iter().map(|c| PlotKey::at(0, 32, c, 252)).collect();
        assert_eq!(open.iter().map(|k| k.out).collect::<Vec<_>>(), (0..12).collect::<Vec<u64>>());
        assert_eq!(open.iter().map(PlotKey::from_main_street).collect::<Vec<_>>(), homes.columns);
    }

    /// What a person reads of a plot is its address, never its id.
    #[cfg(feature = "native")]
    #[test]
    fn a_person_reads_an_address() {
        for (plot, address) in [("r0-32-0", "1 Street 17"), ("r0-32-1", "3 Street 17"), ("p2", "p2")] {
            assert_eq!((address_words(plot).as_str(), plain_address(plot).as_str()), (address, address));
        }
        for text in ["3 Street 17", " 3  street 17 ", "r0-32-1"] {
            assert_eq!(PlotKey::named(text).map(|k| k.to_string()).as_deref(), Some("r0-32-1"), "{text:?}");
        }
        for text in ["3 Street", "Street 17", "0 Street 17", "3 Road 17", "a1b2c3d4", ""] {
            assert_eq!(PlotKey::named(text), None, "{text:?}");
        }
    }

    /// One plot, one name: another spelling of it, a park's plot and the old ids name no cell.
    #[test]
    fn only_a_cell_s_own_name_names_it() {
        for id in ["p1", "park-r0-24-1", "r0-32", "r0-32-0-1", "r0-032-0", "r+0-32-0", "R0-32-0", "r0-32--1", " r0-32-0", "r0-32-0 ", "", "r"] {
            assert_eq!(PlotKey::of(id), None, "{id:?}");
        }
        assert_eq!((PlotKey::at_address(0, 0, 1), PlotKey::at_address(0, 1, 0)), (None, None), "no street 0 and no house 0");
        assert_eq!(PlotKey::at_address(0, 1, 2), None, "the first street has homes on one side only");
    }

    #[test]
    fn the_columns_count_both_ways_from_main_street() {
        let homes = |columns: &[i64]| Homes { columns: columns.to_vec(), stand: Stand::default() };
        assert_eq!(homes(&[0, -1, 255]).columns_of(256), Ok(vec![0, 255]), "the last column is the one before Main Street");
        assert_eq!(homes(&[-256]).columns_of(256), Ok(vec![0]));
        assert!(homes(&[256]).columns_of(256).is_err() && homes(&[-257]).columns_of(256).is_err());
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let file = Homes::load(&data).expect("homes.ron").columns_of(256).expect("columns of the ring");
        assert_eq!(file[..2], [0, 255], "the two beside Main Street, whatever else is open");
        // The file says how many: outward from Main Street, and 256 is every column of the ring once.
        assert_eq!(outward(5), [0, -1, 1, -2, 2]);
        let mut all = homes(&outward(256)).columns_of(256).expect("the whole ring");
        all.sort_unstable();
        assert_eq!(all, (0..256).collect::<Vec<u64>>());
    }
}
