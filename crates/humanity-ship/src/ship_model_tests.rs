//! The ship's small model (ship_model.rs): it is the plan's shape, whole, and no bigger than a page can carry.

use super::*;
use crate::ship_gen::generate;

fn data() -> (GenData, Drums, ShipLooks) {
    let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    (GenData::load(&dir).expect("the generator's data loads"), Drums::load(&dir).expect("drums.ron parses"), ShipLooks::load(&dir).expect("looks.ron parses"))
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
        let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks).expect("the model");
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

#[test]
fn zz_scratch_write_the_model() {
    let (d, drums, looks) = data();
    let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).unwrap().1;
    let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
    for p in &plan.parts {
        println!("{:<34} {:?}", p.id, p.shape);
    }
    let t = std::time::Instant::now();
    let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks).unwrap();
    println!("made in {:?}", t.elapsed());
    std::fs::write(std::env::var("SCRATCH_GLB").unwrap(), file).unwrap();
}
