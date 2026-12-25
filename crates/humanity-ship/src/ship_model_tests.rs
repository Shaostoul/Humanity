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

/// How far its farthest point is from the ship's axis, which the model keeps at 0 of its other two ways.
fn reach(json: &serde_json::Value, bytes: &[u8]) -> f64 {
    let number = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
    let mut far = 0.0f64;
    for a in json["accessors"].as_array().unwrap().iter().filter(|a| !a["min"].is_null()) {
        let from = number(&json["bufferViews"][number(&a["bufferView"])]["byteOffset"]) + number(&a["byteOffset"]);
        for p in bytes[from..from + 12 * number(&a["count"])].chunks_exact(12) {
            let of = |i: usize| f64::from(f32::from_le_bytes(p[4 * i..4 * i + 4].try_into().unwrap()));
            far = far.max(of(1).hypot(of(2)));
        }
    }
    far
}

/// Every order's ship becomes a model as long as its plan says, and reaching as far out.
#[test]
fn the_small_model_is_as_long_and_as_wide_as_the_plan() {
    let (d, drums, looks) = data();
    for (id, order) in &d.orders {
        let plan = generate(id, order, &d.rules, &d.bow);
        let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks).expect("the model");
        let (json, bytes) = parts_of(&file);
        let ends = |key: &str, i: usize, pick: fn(f64, f64) -> f64, from: f64| {
            let all = json["accessors"].as_array().unwrap().iter().filter_map(|a| a[key][i].as_f64());
            all.fold(from, pick)
        };
        let across = |i: usize| ends("max", i, f64::max, f64::MIN) - ends("min", i, f64::min, f64::MAX);
        let triangles: u64 = json["accessors"].as_array().unwrap().iter().filter(|a| a["type"] == "SCALAR").map(|a| a["count"].as_u64().unwrap() / 3).sum();
        println!("{id}: {:.0} by {:.0} by {:.0} m, {triangles} triangles, {} KB", across(0), across(1), across(2), file.len() / 1024);
        assert!((across(0) - plan.figures.ship_length_m).abs() < 1.0, "{id}: {} m long, the plan's {}", across(0), plan.figures.ship_length_m);
        // Its width is that of the circle it needs, all the way round: the steel ship's three dishes stand out past its disc's rim, so no
        // box around it is as wide. A 96-sided hoop is up to a thousandth narrower than its circle.
        let wide = 2.0 * reach(&json, bytes);
        assert!((wide - plan.figures.width_m).abs() < plan.figures.width_m * 0.002 + 1.0, "{id}: {wide} m wide, the plan's {}", plan.figures.width_m);
    }
}
