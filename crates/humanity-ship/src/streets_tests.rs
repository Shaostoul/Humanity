//! What lies across a street (streets.rs).

use super::*;
use crate::ring_plots::world_ship;
use crate::ship_structure::HomeDesign;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// THE FILE SAYS WHAT IS WRONG WITH IT: a band that ends before it begins, more bands or looks than the shader's
/// table holds, a word it does not know.
#[test]
fn streets_file_is_checked() {
    let ok = "(main_streets: [(to_m: 2.0, look: \"a\"), (to_m: 8.0)], streets: [(to_m: 6.0, look: \"b\")])";
    let s = Streets::from_ron(ok).expect("this one reads");
    assert_eq!(s.looks(), ["a", "b"]);
    for (bad, says) in [
        ("(main_streets: [], streets: [(to_m: 6.0)])", "1 to 4 bands"),
        ("(main_streets: [(to_m: 2.0), (to_m: 2.0)], streets: [(to_m: 6.0)])", "must end past"),
        ("(main_streets: [(to_m: 1.0, look: \"a\"), (to_m: 2.0, look: \"b\"), (to_m: 3.0, look: \"c\")], streets: [(to_m: 6.0, look: \"d\")])", "3 different looks"),
        ("(main_streets: [(to_m: 2.0, colour: 3)], streets: [(to_m: 6.0)])", "colour"),
    ] {
        let e = Streets::from_ron(bad).expect_err(bad);
        assert!(e.contains(says) && e.contains(STREETS_FILE), "{bad}: {e}");
    }
}

/// THE BANDS FILL THE STREET: the last one ends at its far edge, a wider street's and a narrower one's.
#[test]
fn streets_bands_fill_the_whole_width() {
    let s = Streets::load(&data_dir()).expect("streets.ron");
    for wide in [8.0011, 11.0, 5.0] {
        let laid = s.laid(true, wide);
        assert_eq!((laid[0].0, laid.last().unwrap().1), (0.0, wide), "{laid:?}");
        assert!(laid.windows(2).all(|w| w[0].1 == w[1].0), "one begins where the last ends: {laid:?}");
    }
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    for name in s.looks() {
        assert_eq!(looks.of(name).material, name, "{name} is a row of looks.ron");
    }
}

/// Which look lies at (x, z) of the near floor, and how many pieces of it do.
fn under(floor: &[TrimGroup], x: f32, z: f32) -> Vec<usize> {
    let mut out = Vec::new();
    for (g, group) in floor.iter().enumerate() {
        for quad in group.verts.chunks_exact(4) {
            let (a, b) = (quad[0].position, quad[2].position);
            if (a[0]..b[0]).contains(&x) && (a[2]..b[2]).contains(&z) {
                out.push(g);
            }
        }
    }
    out
}

/// MAIN STREET HAS A SIDEWALK ON BOTH SIDES AND A ROAD BETWEEN THEM, all along it and across the mouths of the
/// streets; a street round the ring has its lane between two strips of grass; no two pieces lie on one another; and
/// every front walk and gate onto Main Street comes out on a sidewalk.
#[test]
fn streets_near_floor_is_laid_in_bands() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let streets = Streets::load(&data_dir()).expect("streets.ron");
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    let floor = near_floor(&ship, &streets, &looks).expect("the ship has its floor");
    assert_eq!(floor.len(), 2, "a sidewalk's look and a road's");
    let is = |name: &str| floor.iter().position(|g| g.look == looks.of(name).as_group()).expect(name);
    let (walk, road) = (is("street_sidewalk"), is("street_road"));
    let spine = ship.zones.iter().find(|z| z.id == SPINE_ID).expect("Main Street");
    let (x0, x1) = (spine.origin.0, spine.origin.0 + spine.body.width);
    let mut x = x0 + 0.37;
    while x < x1 {
        for (z, want) in [(-7.9, walk), (-6.1, walk), (-5.9, road), (-4.0, road), (-2.1, road), (-1.9, walk), (-0.1, walk)] {
            assert_eq!(under(&floor, x, z), [want], "at ({x}, {z})");
        }
        x += 1.7;
    }
    let mut lanes = 0;
    for z in ship.zones.iter().filter(|z| z.purpose == STREET_PURPOSE && !runs_along(z)) {
        let (right, wide) = (z.origin.0 + z.body.width, z.body.width);
        let mut at = z.origin.2.max(0.1) + 0.2;
        while at < z.origin.2 + z.body.depth - 1.5 {
            for (x, want) in [(right - 0.1, true), (right - 3.9, true), (right + 0.5, false), (right - wide - 0.5, false)] {
                assert_eq!(under(&floor, x, at), if want { vec![road] } else { vec![] }, "{} at ({x}, {at})", z.id);
            }
            at += 5.3;
            lanes += 1;
        }
    }
    assert!(lanes > 50, "{lanes} spots looked at");
    let mut walks = 0;
    let gates = ship.plots.iter().filter_map(|p| Some((p.id.clone(), ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)).ok()?)));
    for (id, g) in gates.filter(|(_, g)| on_a_sidewalk(&ship, g)) {
        assert_eq!(under(&floor, g.lat, (g.start + g.end) / 2.0), [walk], "{id}'s gate opens onto a sidewalk, x {}", g.lat);
        walks += 1;
    }
    assert!(walks > 0, "a park's gate opens onto Main Street");
}

/// THE SHIP DRAWS THEM: its floors have no plain quad under a street, and its trim has the two looks.
#[test]
fn streets_are_in_the_ships_meshes() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    let m = ship.meshes_in_two(None).own;
    for name in ["street_sidewalk", "street_road"] {
        assert!(m.trim.iter().any(|g| g.look == looks.of(name).as_group()), "{name} is drawn");
    }
    let plain = m.floors.iter().flat_map(|f| f.0.chunks_exact(4)).any(|q| q[0].position[0] < 20.0 && q[2].position[0] > 20.0 && q[0].position[2] < -4.0 && q[2].position[2] > -4.0 && q[0].position[1].abs() < 0.05);
    assert!(!plain, "a plain floor lies on Main Street too");
}
