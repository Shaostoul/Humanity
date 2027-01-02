//! Tests of board_papers.rs, on the shipped files, the shipped ship and the boards' own model.

use std::collections::HashSet;

use humanity_ship::ring_plots::world_ship;
use humanity_ship::street_things::StreetThings;

use super::*;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// TWO BOARDS IN A ROW DIFFER, and so do the two sides of one; and along the avenues of the town every set hangs somewhere.
#[test]
fn boards_in_a_row_have_other_papers() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let things = StreetThings::load(&data_dir()).expect("the streets' things read");
    let read = read(&data_dir()).expect("the papers read");
    let of = read.sets.len();
    let (floor, map) = (ship.floor.expect("the ship has its floor"), &ship.rings[0]);
    let mut feet = Vec::new();
    things.near(&floor, map, Vec3::ZERO, 3000.0, |s| {
        if things.rows[s.row].machine == read.boards.machine {
            feet.push(s.foot);
        }
    });
    assert!(feet.len() >= 10, "{} boards on the town's avenues", feet.len());
    let mut seen = HashSet::new();
    for a in &feet {
        let sets = sets_at(*a, of);
        assert_ne!(sets[0], sets[1], "both sides of the board at {a}");
        seen.extend(sets);
        for b in feet.iter().filter(|b| *b != a && (b.z - a.z).abs() < 1.0 && b.distance(*a) < 160.0) {
            assert_ne!(sets, sets_at(*b, of), "the boards at {a} and {b}");
            assert_ne!(sets[0], sets_at(*b, of)[0], "the fronts at {a} and {b}");
        }
    }
    assert_eq!(seen.len(), of, "only the sets {seen:?} hang");
}

/// THE MAP IS AS ONE SEES THE STREETS FROM THERE: what is before you is up, what is on your right is right; from the other side of the
/// board the same places lie the other way round; and there is no plot on the avenue the board stands in.
#[test]
fn the_map_is_as_one_sees_the_streets() {
    let ship = world_ship(&data_dir()).expect("the world ship reads");
    let (floor, map) = (ship.floor.expect("the ship has its floor"), &ship.rings[0]);
    let at = Vec3::new(37.0, 0.0, floor.plate(0).z[0] as f32 + 2.43);
    let out = Vec3::new(0.0, 0.0, 1.0);
    let (one, other) = (plots_round(&floor, map, at, out, 220.0), plots_round(&floor, map, at, -out, 220.0));
    assert!(one.len() >= 40, "{} plots round it", one.len());
    assert_eq!(one.len(), other.len());
    for (a, b) in one.iter().zip(&other) {
        assert!((a.0 .0 + b.0 .0).abs() < 1.0e-3 && (a.0 .1 + b.0 .1).abs() < 1.0e-3 && a.1 == b.1 && a.2 == b.2, "{a:?} and {b:?}");
        let ((right, ahead), (wide, high), _) = *a;
        assert!(right.abs() > 0.5 * wide || ahead.abs() > 0.5 * high, "a plot lies on the board: {a:?}");
        // Somebody who looks at it looks toward less z, with more x on the right.
        let (x, z) = (at.x + right, at.z - ahead);
        let key = (0..map.rows).find(|r| (map.row_x(*r) - floor.origin_x + 0.5 * map.along_m - f64::from(x)).abs() < 0.1);
        let col = floor.cell_col(floor.plate_at(f64::from(z)));
        let letter = map.kinds.as_bytes()[(key.expect("a row") * map.cols + col.expect("a column")) as usize];
        assert_eq!(char::from(letter), a.2, "at {x}, {z}");
    }
    // The town hall's own places are on it, and homes.
    assert!(one.iter().any(|p| p.2 == 'c') && one.iter().filter(|p| "htxgn".contains(p.2)).count() > 20);
}

/// WHERE THE PAPERS LIE IS WHERE THE BOARD'S CORK IS: the model's two faces are as large, as high and as far out as boards.ron says.
#[test]
fn the_papers_lie_on_the_cork() {
    let read = read(&data_dir()).expect("the papers read");
    let home = humanity_ship::machines::MachineHome::load_ship(&data_dir()).expect("the ship's machines read");
    let model = home.catalog[&read.boards.machine].model.clone().expect("the board has a model");
    let assets = crate::assets::AssetManager::new(data_dir());
    let models = crate::engine::machine_models::read_models(&assets, &HashSet::from([model.as_str()]), &HashSet::new(), 1);
    let (up, off) = read.boards.cork_m;
    let (w, h) = read.boards.face_m;
    let corner = |p: [f32; 3]| (p[0].abs() - 0.5 * w).abs() < 0.002 && ((p[1] - up).abs() - 0.5 * h).abs() < 0.006 && (p[2].abs() - off).abs() < 0.001;
    let found = models[model.as_str()].as_ref().expect("the model reads").mesh.vertices.iter().filter(|v| corner(v.position)).count();
    assert!(found >= 8, "{found} corners of the cork are where the file says");
}
