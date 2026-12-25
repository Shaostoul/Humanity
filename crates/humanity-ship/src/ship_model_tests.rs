//! The ship's small model (ship_model.rs): it is the plan's shape, whole, and no bigger than a page can carry.

use super::*;
use crate::ship_gen::generate;

fn data() -> (GenData, Drums, ShipLooks) {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    (GenData::load(&dir).expect("the generator's data loads"), Drums::load(&dir).expect("drums.ron parses"), ShipLooks::load(&dir).expect("looks.ron parses"))
}

fn font() -> FontRef<'static> {
    FontRef::try_from_slice(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fonts/NotoSans-Regular.ttf"))).expect("the font reads")
}

/// The file's own description, and its bytes after it.
fn parts_of(glb: &[u8]) -> (serde_json::Value, &[u8]) {
    let n = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    (serde_json::from_slice(&glb[20..20 + n]).expect("its JSON"), &glb[28 + n..])
}

/// Every order's ship becomes a model as long and as wide as its plan says.
#[test]
fn the_small_model_is_as_long_and_as_wide_as_the_plan() {
    let (d, drums, looks) = data();
    for (id, order) in &d.orders {
        let plan = generate(id, order, &d.rules, &d.bow);
        let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks, &font()).expect("the model");
        let (json, _) = parts_of(&file);
        let ends = |key: &str, i: usize, pick: fn(f64, f64) -> f64, from: f64| {
            let all = json["accessors"].as_array().unwrap().iter().filter_map(|a| a[key][i].as_f64());
            all.fold(from, pick)
        };
        let across = |i: usize| ends("max", i, f64::max, f64::MIN) - ends("min", i, f64::min, f64::MAX);
        let triangles: u64 = json["accessors"].as_array().unwrap().iter().filter(|a| a["type"] == "SCALAR").map(|a| a["count"].as_u64().unwrap() / 3).sum();
        println!("{id}: {:.0} by {:.0} by {:.0} m, {triangles} triangles, {} KB", across(0), across(1), across(2), file.len() / 1024);
        assert!((across(0) - plan.figures.ship_length_m).abs() < 1.0, "{id}: {} m long, the plan's {}", across(0), plan.figures.ship_length_m);
        for i in [1, 2] {
            // A 96-sided hoop is up to a thousandth narrower than the circle.
            assert!((across(i) - plan.figures.width_m).abs() < plan.figures.width_m * 0.002 + 1.0, "{id}: {} m wide, the plan's {}", across(i), plan.figures.width_m);
        }
    }
}

/// The steel ship's hull has the panels its homes need, to within a part's rounding, its stripes and its words, and the
/// words are upright: a T's bar is over its stem, on the side they are read from.
#[test]
fn the_hull_has_its_panels_its_stripes_and_its_name() {
    let (d, drums, _) = data();
    let order = &d.orders["steel_ship"];
    let plan = generate("steel_ship", order, &d.rules, &d.bow);
    let grid = &plan.rings[0].grid;
    let paint = HullPaint { name: "T".to_string(), panel_line_m: 0.0, ..drums.small_model.paint.clone() };
    let bare = [0.8f32; 3];
    let map = hull_map(grid, bare, &paint, &font());
    let is = |x: u32, y: u32, c: (u8, u8, u8)| map.rgb[((y * map.width + x) * 3) as usize..][..3] == [c.0, c.1, c.2];
    let area = |c| (0..map.height).flat_map(|y| (0..map.width).map(move |x| (x, y))).filter(|(x, y)| is(*x, *y, c)).count() as f64 / (map.width * map.height) as f64 * TAU * grid.radius_m * grid.length_m;
    let need = grid.homes as f64 / paint.homes_a_panel as f64 * paint.panel_m.0 * paint.panel_m.1;
    assert!((area(paint.panel) / need - 1.0).abs() < 0.12, "{:.1} km2 of panel, {:.1} needed", area(paint.panel) / 1e6, need / 1e6);
    assert!(area(paint.stripe) > 0.0 && area(paint.letters) > 0.0, "no stripes or no words");
    // The first lane's letter, away from its number: more ink in the half nearer the lane's start, which is the top.
    let lane = map.width / paint.parts - 2 * ((paint.panel_m.1 + paint.panel_gap_m) / (TAU * grid.radius_m) * map.width as f64) as u32;
    let ink: Vec<u32> = (0..lane).flat_map(|x| (map.height / 3..map.height).map(move |y| (x, y))).filter(|(x, y)| is(*x, *y, paint.letters)).map(|(x, _)| x).collect();
    let (top, foot) = (*ink.iter().min().unwrap(), *ink.iter().max().unwrap());
    let upper = ink.iter().filter(|x| **x < (top + foot) / 2).count();
    assert!(upper * 2 > ink.len() + ink.len() / 10, "{upper} of {} pixels of the T are in its upper half", ink.len());
}
