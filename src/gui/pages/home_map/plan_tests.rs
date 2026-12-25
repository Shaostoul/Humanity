//! The map's sums against the website's: scripts/tests/fixtures/home-map.json holds the answers both
//! give (scripts/tests/home-map.test.js writes and checks the same file).

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    let path = concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/home-map.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the shared answers")).expect("JSON")
}
fn whole(v: &Value) -> usize {
    v.as_u64().unwrap_or_else(|| panic!("a whole number, not {v}")) as usize
}
fn part(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("a number, not {v}"))
}
fn list(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("a list, not {v}"))
}
/// A plot's number, or none for the website's -1.
fn plot(v: &Value) -> Option<usize> {
    v.as_u64().map(|n| n as usize)
}
fn near(got: f64, want: &Value, what: &str) {
    assert!((got - part(want)).abs() < 2e-6, "{what}: {got}, and the website says {want}");
}

/// The fixture's ring with who lives where.
fn ring(f: &Value) -> (Plan, Vec<Standing>) {
    let plan = Plan::new(serde_json::from_value(f["ring"].clone()).expect("a ring")).expect("a plan");
    let mine = plan.plot_at(serde_json::from_value(f["mine"].clone()).expect("an address"));
    let st = plan.standings(mine);
    (plan, st)
}

#[test]
fn the_app_and_the_website_give_the_same_answers() {
    let f = fixture();
    let (p, st) = ring(&f);
    let letters: String = st.iter().map(|s| char::from(b'0' + *s as u8)).collect();
    assert_eq!(letters, f["standings"].as_str().unwrap());
    for h in list(&f["homes"]) {
        let i = whole(&h["i"]);
        let (row, col) = p.row_col(i);
        assert_eq!(PlotKey::at(p.said.ring.into(), row as u64, col as u64, p.said.cols as u64).to_string(), h["id"].as_str().unwrap(), "the plot's name");
        assert_eq!(p.address(i), serde_json::from_value(h["address"].clone()).unwrap());
        near(p.middle(i).0, &h["middle"][0], "round");
        near(p.middle(i).1, &h["middle"][1], "along");
        near(p.walk_m(i), &h["walk_m"], "the walk");
        assert_eq!(p.walk_minutes(i), h["minutes"].as_i64().unwrap());
    }
    for n in list(&f["none"]) {
        assert_eq!(p.plot_at(Address { street: whole(&n[0]), number: whole(&n[1]) }), None, "{n}");
    }
    for q in list(&f["free"]) {
        let from: Address = serde_json::from_value(q.clone()).unwrap();
        assert_eq!(p.next_free(&st, from, 1), plot(&q["next"]), "{q}");
        assert_eq!(p.next_free(&st, from, -1), plot(&q["before"]), "{q}");
        assert_eq!(p.free_on_street(&st, from, 5), list(&q["list"]).iter().map(whole).collect::<Vec<_>>(), "{q}");
    }
    for n in list(&f["nearest"]) {
        assert_eq!(p.nearest_free(&st, part(&n["s"]), part(&n["x"])), plot(&n["i"]), "{n}");
    }
    assert_eq!(p.nearest_square(&st), plot(&f["nearest_square"]));
    let full: Vec<Standing> = st.iter().map(|s| if *s == Standing::Free { Standing::Taken } else { *s }).collect();
    assert_eq!(p.nearest_square(&full), plot(&f["nearest_square_full"]), "with no home free");
    for s in list(&f["steps"]) {
        assert_eq!(p.step(&st, whole(&s["i"]), s["ds"].as_i64().unwrap(), s["dx"].as_i64().unwrap()), whole(&s["to"]), "{s}");
    }
    for g in list(&f["grain"]) {
        near(grain(g["x"].as_i64().unwrap() as i32, g["y"].as_i64().unwrap() as i32), &g["is"], "grain");
    }
    for c in list(&f["cloud"]) {
        near(cloud(part(&c["x"]), part(&c["y"])), &c["is"], "cloud");
    }
    for h in list(&f["house"]) {
        let parts = house_parts(whole(&h["row"]), whole(&h["col"]));
        for n in 0..4 {
            near(parts.house[n], &h["house"][n], "the house");
            near(parts.glass[n], &h["glass"][n], "the glasshouse");
            near(parts.beds[2][n], &h["bed"][n], "a bed");
        }
        for n in 0..3 {
            near(parts.trees[3][n], &h["tree"][n], "a tree");
        }
    }
    for w in list(&f["views"]) {
        let mut v = View { s: part(&w["s"]), x: part(&w["x"]), z: part(&w["z"]), ..View::new(&p, part(&w["w"]), part(&w["h"])) };
        v.settle(&p);
        for (n, got) in [v.s, v.x, v.z].into_iter().enumerate() {
            near(got, &w["settled"][n], "settled");
        }
        let k = v.scales(&p);
        near(k.0, &w["scales"][0], "points a metre round");
        near(k.1, &w["scales"][1], "points a metre along");
        let at = v.to_box(&p, k, 330.0, 150.0);
        near(at.0, &w["box_of_330_150"][0], "across the box");
        near(at.1, &w["box_of_330_150"][1], "down the box");
        for u in list(&w["under"]) {
            assert_eq!(v.plot_under(&p, part(&u[0]), part(&u[1])), plot(&u[2]), "{w}");
        }
    }
}

/// A home, a bunk, the transport list: the same words and the same buttons on both.
#[test]
fn the_app_and_the_website_offer_the_same() {
    let f = fixture();
    let cases = list(&f["offers"]);
    assert!(cases.len() > 10, "{}", cases.len());
    for c in cases {
        let room: Option<Room> = serde_json::from_value(c["room"].clone()).unwrap();
        let yes = |name: &str| c[name].as_bool().unwrap();
        let got = offer(room.as_ref(), yes("home"), whole(&c["free"]), yes("held"), yes("closed"));
        let want = &c["offer"];
        let key = |v: &Value| v.as_str().map(|k| format!("home_map.{k}"));
        assert_eq!(Some(got.says.to_string()), key(&want["says"]), "{c}");
        assert_eq!(got.better.map(str::to_string), key(&want["better"]), "{c}");
        assert_eq!(got.note.map(str::to_string), key(&want["note"]), "{c}");
        assert_eq!(got.can, serde_json::from_value::<Vec<Step>>(want["can"].clone()).unwrap(), "{c}");
    }
}

/// The app's numbers are the website's, home by home, and each finds its home again.
#[test]
fn the_app_and_the_website_count_the_homes_the_same() {
    let f = fixture();
    let (p, st) = ring(&f);
    let numbers: Vec<u32> = (0..p.plots()).map(|i| p.home_number(i).unwrap_or(0)).collect();
    assert_eq!(numbers, list(&f["numbers"]).iter().map(|n| whole(n) as u32).collect::<Vec<_>>());
    for (i, n) in numbers.iter().enumerate().filter(|(_, n)| **n > 0) {
        assert_eq!(p.home_numbered(*n), Some(i));
    }
    assert_eq!((p.home_numbered(0), p.home_numbered(p.last_home() + 1)), (None, None));
    for near in list(&f["nearest_free_number"]) {
        assert_eq!(p.nearest_free_number(&st, whole(&near["n"]) as u32), plot(&near["i"]), "{near}");
    }
    // As the server wrote them down, on a ship that counts them otherwise.
    let written: Vec<u32> = numbers.iter().map(|n| if *n > 0 { 1000 - n } else { 0 }).collect();
    let q = Plan::new(Ring { written: written.clone(), ..p.said.clone() }).unwrap();
    assert_eq!((0..q.plots()).map(|i| q.home_number(i).unwrap_or(0)).collect::<Vec<_>>(), written);
}

#[test]
fn every_plot_of_the_ships_ring_has_an_address_of_its_own() {
    let mut said: Ring = serde_json::from_value(fixture()["ring"].clone()).unwrap();
    (said.rows, said.cols, said.squares, said.kinds) = (72, 252, vec![(35, 0)], "h".repeat(72 * 252));
    let p = Plan::new(said).unwrap();
    let mut seen = std::collections::HashSet::new();
    for i in 0..p.plots() {
        let a = p.address(i);
        assert_eq!(p.plot_at(a), Some(i));
        assert!(seen.insert((a.street, a.number)), "{a:?} twice");
    }
}

#[test]
fn a_ring_whose_letters_do_not_cover_it_is_refused() {
    let said: Ring = serde_json::from_value(fixture()["ring"].clone()).unwrap();
    assert!(Plan::new(said.clone()).is_some());
    assert!(Plan::new(Ring { kinds: "h".repeat(said.kinds.len() - 1), ..said.clone() }).is_none(), "a letter short");
    assert!(Plan::new(Ring { squares: vec![(3, 0), (99, 0)], ..said.clone() }).is_none(), "a square off the ring");
    assert!(Plan::new(Ring { squares: Vec::new(), ..said.clone() }).is_none(), "no square to walk to");
    assert!(Plan::new(Ring { rows: 0, kinds: String::new(), ..said }).is_none(), "no rows");
}
