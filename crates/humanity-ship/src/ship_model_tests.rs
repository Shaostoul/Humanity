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

/// Every order's hull becomes a model as long as its plan says, and reaching as far out.
#[test]
fn the_small_model_is_as_long_and_as_wide_as_the_plan() {
    let (d, drums, looks) = data();
    for (id, order) in &d.orders {
        let plan = generate(id, order, &d.rules, &d.bow);
        let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks, None).expect("the model");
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

/// THE MODEL IS THE SHIP AS SHE IS SEEN FROM OUTSIDE (GitHub issue 220: "it is a plain gray cylinder: no petals, no solar cells, no armor
/// round the bow, no still rings"): all four are on it, the leaves reach as far out as the flower's own ends, the cells lie nearer the hull
/// than the bare film, and one sees through both.
#[test]
fn the_small_model_has_the_leaves_the_armor_and_the_still_rings() {
    let (d, drums, looks) = data();
    let outside = LeavesAndArmor::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).0;
    let order = &d.orders.iter().find(|(id, _)| *id == "steel_ship").expect("the steel ship's order").1;
    let plan = generate("steel_ship", order, &d.rules, &d.bow);
    let file = glb(&plan, &order.hull_material, &d.rules, &drums, &looks, Some(&outside)).expect("the model");
    let (json, bytes) = parts_of(&file);
    // How far out the corners drawn with `name` are, from the nearest to the farthest, and along the ship the same, the bow at the high end.
    let spans = |name: &str| {
        let n = json["materials"].as_array().unwrap().iter().position(|m| m["name"] == name).unwrap_or_else(|| panic!("no material {name}"));
        let (mut out, mut along) = ((f64::MAX, 0.0f64), (f64::MAX, f64::MIN));
        for p in json["meshes"][0]["primitives"].as_array().unwrap().iter().filter(|p| json["materials"][p["material"].as_u64().unwrap() as usize]["name"] == name) {
            let a = &json["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize];
            let from = json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize]["byteOffset"].as_u64().unwrap() as usize;
            for c in bytes[from..from + 12 * a["count"].as_u64().unwrap() as usize].chunks_exact(12) {
                let of = |i: usize| f64::from(f32::from_le_bytes(c[4 * i..4 * i + 4].try_into().unwrap()));
                let r = of(1).hypot(of(2));
                out = (out.0.min(r), out.1.max(r));
                along = (along.0.min(of(0)), along.1.max(of(0)));
            }
        }
        (out, along, json["materials"][n]["pbrMetallicRoughness"]["baseColorFactor"][3].as_f64().unwrap())
    };
    let (film, cells, keel, armor) = (spans("leaf_film"), spans("leaf_solar_cells"), spans("leaf_keel_carbon"), spans("armor_steel"));
    println!("film {film:?}, cells {cells:?}, keel {keel:?}, armor {armor:?}, {} KB", file.len() / 1024);
    let f = &outside.flower;
    let turn = f.turn_deg(f.position(&f.every_day).expect("the position of every day"));
    let tip = (0..f.crowns.len()).map(|c| f.point(c, 0, f.crowns[c].long_m, 0.0, turn)).map(|p| p.y.hypot(p.z)).fold(0.0, f64::max);
    assert!((film.0 .1 - tip).abs() < 20.0, "the film ends {} m out, the flower {tip}", film.0 .1);
    assert!(cells.0 .0 < 2_700.0 && cells.0 .1 < 0.7 * film.0 .1, "the cells are at the foot: {:?}", cells.0);
    assert!((0.3..0.95).contains(&film.2) && (0.3..0.95).contains(&cells.2) && film.2 < cells.2, "one sees through them: {} and {}", film.2, cells.2);
    assert!(keel.2 == 1.0 && armor.2 == 1.0);
    // The armor and the rings: from the ring's inner face before the bow to the ring at the disc.
    let hull = plan.rings.iter().fold((f64::MAX, f64::MIN), |a, r| (a.0.min(r.x0), a.1.max(r.x1)));
    assert!(armor.1 .1 - armor.1 .0 > hull.1 - hull.0, "from before the bow to behind the last drum: {:?}", armor.1);
    assert!(armor.0 .0 < plan.rings[0].radius_m, "the still rings reach in under the floor: {:?}", armor.0);
    assert_eq!(json["materials"].as_array().unwrap().iter().filter(|m| m["alphaMode"] == "BLEND" && m["name"].as_str().unwrap().starts_with("leaf_")).count(), 2);
}
