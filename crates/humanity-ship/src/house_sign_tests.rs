//! The checks on the house numbers by the gates (house_sign.rs), on the shipped file and the shipped ship.

use super::*;
use crate::drums::Drums;
use crate::floor::Floor;
use crate::home_variety::Recipe;
use crate::plot_floor::{Deal, PlotFloor};
use crate::ring_plots::{cell_designs, world_plan, world_ship, PLOT_KIND};
use crate::ship_gen::{GenData, ShipPlan};
use crate::ship_looks::ShipLooks;
use crate::ship_structure::HomeDesign;
use crate::street_lamps::StreetLamps;
use crate::streets::Streets;

fn data_dir() -> std::path::PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn shipped() -> HouseSign {
    HouseSign::load(&data_dir()).expect("data/ship/house_sign.ron parses")
}

/// The shipped ship's first ring, its homes' cells, its signs and its homes' numbers.
fn ring() -> (ShipPlan, GenData, Floor, Cells, Signs, Vec<u32>) {
    let dir = data_dir();
    let (plan, data, floor) = world_plan(&dir).expect("the world ship generates");
    let (streets, looks) = (Streets::load(&dir).expect("streets.ron"), ShipLooks::load(&dir).expect("looks.ron"));
    let ring = &plan.rings[0];
    let deal = Deal {
        rules: &data.rules,
        ship: &plan.order_id,
        ring: 0,
        designs: &cell_designs(&data.rules),
        places: &[],
        models: &|k| Recipe::load(&dir, k).map(|r| r.models),
        far: Drums::load(&dir).expect("drums.ron").far_plots,
        streets: &streets,
        looks: &looks,
    };
    let cells = Cells::new(ring, &data.rules, &PlotFloor::new(&ring.grid, ring.x0, &deal, &mut Vec::new()));
    let door = HomeDesign::built_in_ref(PLOT_KIND).expect("the homestead").door;
    let signs = Signs::new(shipped(), &data.rules, door, |l| {
        assert_eq!(looks.of(l).material, l, "{l} is a row of looks.ron");
        ([0.5; 3], 0.5)
    });
    let numbers = world_ship(&dir).expect("the world ship reads").rings[0].numbers();
    (plan, data, floor, cells, signs, numbers)
}

/// The words a sign's letters spell, line by line from the top.
fn spelt(signs: &Signs, sets: &[Set]) -> Vec<String> {
    let letters: Vec<char> = signs.sign.letters.keys().copied().collect();
    let mut lines: Vec<(f32, String)> = Vec::new();
    for s in sets {
        match lines.last_mut().filter(|(up, _)| *up == s.at.y) {
            Some((_, line)) => line.push(letters[s.mesh - 1]),
            None => lines.push((s.at.y, letters[s.mesh - 1].to_string())),
        }
    }
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    lines.into_iter().map(|(_, l)| l).collect()
}

/// THE FILE SAYS WHAT IS WRONG WITH IT: a line that says a letter it has no strokes for, letters taller than a copy can be
/// stretched, a board above its post.
#[test]
fn house_sign_file_is_checked() {
    let text = std::fs::read_to_string(data_dir().join(HOUSE_SIGN_FILE)).unwrap();
    HouseSign::from_ron(&text).expect("the shipped file");
    for (from, to, says) in [("{house} Street", "{house} Quay", "'Q'"), ("tall_m: 0.15", "tall_m: 0.9", "number"), ("post_m: (0.07, 1.35)", "post_m: (0.07, 0.2)", "taller")] {
        let e = HouseSign::from_ron(&text.replace(from, to)).expect_err(to);
        assert!(e.contains(says) && e.contains(HOUSE_SIGN_FILE), "{to}: {e}");
    }
}

/// EVERY LETTER IS DRAWN TO BE READ FROM THE STREET: all of it faces there, stays in its box, and is as thick as the file
/// says; and the board and its post are drawn from outside.
#[test]
fn house_sign_letters_face_the_street() {
    let sign = shipped();
    let wound = |(v, i): &Mesh| {
        for t in i.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(v[k as usize].position));
            let n = (b - a).cross(c - a);
            assert!(n.dot(Vec3::from(v[t[0] as usize].normal)) > -1e-9, "a face looks the wrong way: {a} {b} {c}");
        }
    };
    let mut most = 0;
    for (c, l) in &sign.letters {
        let mesh = sign.letter_mesh(l);
        wound(&mesh);
        most = most.max(mesh.1.len() / 3);
        for v in &mesh.0 {
            let [x, y, z] = v.position.map(|p| p / LETTER_M);
            assert!(x == 0.0 && (-0.01..=1.01).contains(&y) && (-0.01..=l.0 + 0.01).contains(&z), "'{c}' leaves its box at ({z}, {y})");
        }
        assert_eq!(*c == ' ', mesh.1.is_empty(), "'{c}'");
    }
    // A one is a straight stroke down its middle: as thick as `stroke`.
    let one = sign.letter_mesh(&Letter(0.3, vec![Stroke::Line(vec![(0.15, 0.1), (0.15, 0.9)])]));
    let across = one.0.iter().map(|v| v.position[2]).fold((1.0f32, -1.0f32), |(lo, hi), z| (lo.min(z), hi.max(z)));
    assert!((across.1 - across.0 - sign.stroke * LETTER_M).abs() < 1e-5, "{across:?}");
    eprintln!("the most triangles to a letter: {most}");
    assert!(most < 200, "{most} triangles to a letter");
    wound(&sign.board_mesh());
}

/// THE SIGN SAYS WHAT THE MAP SAYS (the Orchestrator, 2026-12-24: the number shows "as a house number by the front door beside
/// the address"): home number 1 stands at 2 Street 18, every home round it has its own number and its own address, a longer
/// number stays on the board, and other numbers, as the server wrote them down, are said as they are.
#[test]
fn house_sign_says_the_homes_number_and_address() {
    let (_, _, floor, cells, signs, counted) = ring();
    let at = |id: &str| PlotKey::of(id).unwrap();
    // From the street in front of home number 1.
    let eye = floor.to_plan(DVec3::new(37.0, 1.6, 30.0));
    let mut seen = BTreeMap::new();
    signs.near(0, &cells, eye, &counted, |s| {
        assert!(s.from_eye_m < signs.sign.drawn_m);
        assert!(seen.insert(s.plot, s.number).is_none(), "{} has two signs", s.plot);
    });
    assert!((6..40).contains(&seen.len()), "{} signs", seen.len());
    assert_eq!(seen.get(&at("r0-33-0")), Some(&1), "{seen:?}");
    let numbers: std::collections::BTreeSet<u32> = seen.values().copied().collect();
    assert_eq!(numbers.len(), seen.len(), "no two homes have one number");
    assert_eq!(spelt(&signs, &signs.letters(1, at("r0-33-0"))), ["1", "2 Street 18"]);
    let long = signs.letters(16005, at("r0-71-255"));
    assert_eq!(spelt(&signs, &long), ["16005", "512 Street 37"]);
    let half = signs.sign.board_m.0 / 2.0;
    for s in &long {
        let width = if s.mesh == 0 { 0.0 } else { signs.sign.letters.values().nth(s.mesh - 1).unwrap().0 * s.times * LETTER_M };
        assert!(s.at.z >= -half && s.at.z + width <= half && s.at.x < -signs.sign.board_m.2, "{s:?} leaves the board");
    }
    assert_eq!((cells.around(), counted.iter().max()), (256, Some(&16005)));
    let written: Vec<u32> = counted.iter().map(|n| if *n > 0 { n + 7 } else { 0 }).collect();
    let mut first = None;
    signs.near(0, &cells, eye, &written, |s| if s.plot == at("r0-33-0") { first = Some(s.number) });
    assert_eq!(first, Some(8));
    signs.near(0, &cells, eye, &[], |s| panic!("{s:?} stands with no number"));
}

/// NO SIGN STANDS IN ANYBODY'S WAY: each is in the grass between its plot and the street's lane, clear of the front walk, of the
/// home's parking space and of every lamp post, which would hide it.
#[test]
fn house_sign_stands_clear_of_walks_and_lamps() {
    let (plan, data, floor, cells, signs, numbers) = ring();
    let sign = &signs.sign;
    let half = sign.board_m.0 / 2.0;
    assert!(sign.out_m - sign.post_m.0 > 0.05 && sign.out_m + sign.board_m.2 < crate::ring_plots::VERGE_M, "the grass is {} m wide", crate::ring_plots::VERGE_M);
    let walk = f64::from(crate::ship_structure::default_corridor_width()) / 2.0;
    assert!(f64::from(sign.beside_m.abs() - half) > walk + 0.1, "it stands on the front walk");
    // The parking space of a home, metres round from its plot's corner (gen_rules.ron `roof_column_clear_m`).
    let z = signs.foot.z + data.rules.grid.cell_around_m / 2.0;
    assert!(z - f64::from(half) > 27.4 + 0.3, "it stands in the parking space, {z} m round");
    let lamps = StreetLamps::load(&data_dir()).expect("street_lamps.ron");
    let eye = floor.to_plan(DVec3::new(37.0, 1.6, 30.0));
    let mut posts = Vec::new();
    lamps.near(&plan.rings[0].grid, &floor, eye, |s| posts.push(s.foot));
    let mut looked = 0;
    let mut far = signs.clone();
    far.sign.drawn_m = 200.0;
    far.near(0, &cells, eye, &numbers, |s| {
        let near = posts.iter().map(|p| p.distance(s.foot)).fold(f64::MAX, f64::min);
        assert!(near > f64::from(half) + 0.5, "the sign of {} has a lamp post {near:.2} m from it", s.plot);
        looked += 1;
    });
    assert!(looked > 40 && posts.len() > 50, "{looked} signs, {} posts", posts.len());
}
