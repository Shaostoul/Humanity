//! THE TEST HOMES (2026-12-18, the ship generator's goal 3): the two-storey homestead and the bit of
//! the seed ship round it, frozen in tests/fixtures/homes/ when the seed ship and its homes were
//! deleted on the operator's yes ("Yes, delete them"). The shipped homestead is now the one-storey
//! home on a cell of the ring, round its lift pillar; the tests of what only a taller home has (a
//! second storey, a stair, a ladder hatch, glass lids, an elevator, teleporters, sight through
//! floors) read these, and so do the tests of the acre's households (data/machines/home.ron and
//! home_solo.ron), which are laid out in its rooms. The engine's tests reach them through the
//! `test-support` feature. A test of the SHIPPED world reads the ring (`ShipStructure::load_ship_file`).

use crate::ship_structure::{HomeDesign, ShipStructure};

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
