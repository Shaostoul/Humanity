//! When the pillar over your own home stands (engine/home_pillar.rs), on the ship the game ships with.

use super::*;
use humanity_ship::floor_map::{corners, FloorMapFile};
use humanity_ship::ship_structure::ShipStructure;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// IT SHOWS THE WAY AND THEN GETS OUT OF IT: from a square, and anywhere while the game leads you home, but not on a street with nobody
/// leading you, nor at the home itself. Counted once more round the ring it is the same place.
#[test]
fn it_stands_from_a_square_and_while_you_are_led_home() {
    let file = FloorMapFile::load(&data()).expect("the floor map's file");
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-40-2")).expect("the shipped ship with a home on it");
    let (home, squares, round) = (ship.home_plot().expect("a home"), corners(&ship, &file), ship.round_m());
    let seen = |me: Vec3, led: bool| stands(&file.pillar, home, &squares, me, led, round);
    let eye = Vec3::Y * 1.7;
    let square = *squares.first().expect("a town square") + Vec3::new(5.0, 1.7, 5.0);
    assert!(seen(square, false), "from the square");
    assert!(seen(square + Vec3::Z * round.expect("a ring"), false), "the same square, having walked round the ring");

    let street = foot(home) + eye + Vec3::X * 300.0;
    assert!(squares.iter().all(|s| (*s - street).length() > file.pillar.square_m), "a place far from every square");
    assert_eq!((seen(street, false), seen(street, true)), (false, true), "on a street only while you are led");

    for (what, at) in [("in it", foot(home) + eye), ("at its front", home.aabb().0 + eye - Vec3::X * 2.0), ("in it, once more round", foot(home) + eye - Vec3::Z * round.unwrap())] {
        assert!(!seen(at, true), "{what}: you are there");
    }
}

/// Its foot is the middle of the plot's floor, and its effect is one the game has, which goes on until it is ended.
#[test]
fn its_effect_goes_on_over_the_middle_of_the_home() {
    let file = FloorMapFile::load(&data()).expect("the floor map's file");
    let ship = ShipStructure::load_and_assemble_shipped(&data(), Some("r0-40-2")).expect("the shipped ship with a home on it");
    let home = ship.home_plot().expect("a home");
    let ((lo, hi), at) = (home.aabb(), foot(home));
    assert!(at.y == lo.y && (at.x - lo.x - (hi.x - at.x)).abs() < 0.01 && (at.z - lo.z - (hi.z - at.z)).abs() < 0.01, "{at} in {lo} to {hi}");
    let text = std::fs::read_to_string(data().join("effects").join(format!("{}.ron", file.pillar.effect))).expect("its effect");
    assert!(text.contains("lasts_s: 0.0"));
}
