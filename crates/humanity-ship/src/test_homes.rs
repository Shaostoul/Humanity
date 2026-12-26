//! THE TEST HOMES (2026-12-18, the ship generator's goal 3): the two-storey homestead and the bit of
//! the seed ship round it, frozen in tests/fixtures/homes/ when the seed ship and its homes were
//! deleted on the operator's yes ("Yes, delete them"). The shipped homestead is now the one-storey
//! home on a cell of the ring, round its lift pillar; the tests of what only a taller home has (a
//! second storey, a stair, a ladder hatch, glass lids, an elevator, teleporters, sight through
//! floors) read these, and so do the tests of the acre's households (data/machines/home.ron and
//! home_solo.ron), which are laid out in its rooms. The engine's tests reach them through the
//! `test-support` feature. A test of the SHIPPED world reads the ring (`ShipStructure::load_ship_file`).

use crate::ship_structure::{HomeDesign, ShipStructure};

/// The world ship with `n` columns of homes open, whatever data/ship/homes.ron says today: a test that walks the ship home by home
/// takes few, for the file has thousands of homes open.
pub fn ship_with_columns(n: u32) -> ShipStructure {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let homes = crate::home_cells::Homes::load(&data).expect("data/ship/homes.ron");
    crate::ring_plots::world_ship_of(&data, &crate::home_cells::Homes { columns: crate::home_cells::outward(n), ..homes }).expect("the world ship")
}

/// One home of `s` of each kind there is, by the way it stands and what is past its garden's end and behind it: a home, a cross path, a park,
/// a commons, a column not open, or the town centre, each row of which is a kind of its own.
pub fn one_of_each_kind(s: &ShipStructure) -> Vec<String> {
    use crate::home_cells::PlotKey;
    let on: std::collections::HashMap<(u64, i64), &str> = s.plots.iter().filter_map(|p| Some((crate::ring_plots::cell_of(&p.id)?, p.kind.as_str()))).map(|(k, kind)| ((k.row, k.from_main_street()), kind)).collect();
    let (first, last) = (on.keys().map(|k| k.1).min().unwrap(), on.keys().map(|k| k.1).max().unwrap());
    let mut seen = std::collections::BTreeSet::new();
    let homes = s.plots.iter().filter(|p| p.kind == "homestead");
    let of_each = homes.filter(|p| {
        let k = PlotKey::of(&p.id).expect("a home names its cell");
        let c = k.from_main_street();
        let there = |next: i64| match on.get(&(k.row, next)) {
            // A cross path before every fourth column.
            _ if c.max(next).rem_euclid(4) == 0 => "a cross path".to_string(),
            Some(kind) => kind.to_string(),
            None if next < first || next > last => "not open".to_string(),
            None => format!("the town centre at row {}", k.row),
        };
        seen.insert((k.home_turned(), there(c - 1), there(c + 1)))
    });
    of_each.map(|p| p.id.clone()).collect()
}

/// The kind the tests that walk "every home with each of its households" give the two-storey
/// homestead beside the shipped ones, so a finding names it.
pub const TWO_STOREY_KIND: &str = "two-storey homestead";

/// The households laid out in its rooms: the acre's family and one-person files in data/machines/,
/// kept on disk (no start names them since 2026-12-18).
pub const TWO_STOREY_HOUSEHOLDS: [&str; 2] = ["home.ron", "home_solo.ron"];

/// The two-storey homestead's text, compiled into the test program.
pub const TWO_STOREY_HOMESTEAD_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/homes/two_storey_homestead.ron"));

/// Its world's text: plot r0-32-0 at the origin and the Commons its front door opens into.
pub const TWO_STOREY_SHIP_RON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/homes/two_storey_ship.ron"));

/// The two-storey homestead, parsed.
pub fn two_storey_homestead() -> HomeDesign {
    ron::from_str(TWO_STOREY_HOMESTEAD_RON).expect("tests/fixtures/homes/two_storey_homestead.ron parses")
}

/// Its world with nothing on r0-32-0 yet.
pub fn two_storey_ship_unassembled() -> ShipStructure {
    ShipStructure::parse_ship_file(TWO_STOREY_SHIP_RON).expect("tests/fixtures/homes/two_storey_ship.ron parses").0
}

/// Its world with the two-storey homestead on r0-32-0, at the world's origin.
pub fn two_storey_ship() -> ShipStructure {
    two_storey_ship_unassembled().assemble(two_storey_homestead(), "r0-32-0").expect("the two-storey homestead goes on its r0-32-0")
}
