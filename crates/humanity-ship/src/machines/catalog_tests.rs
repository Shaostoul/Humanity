//! The one machine catalog (minimum-home rung 1, 2026-12-12): its own checks on made-up
//! catalogs, and the shipped catalog and machine files held to them.

use super::*;
use crate::machines::MachineHome;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// A catalog from RON text, for the checks below.
fn catalog(text: &str) -> MachineCatalog {
    MachineCatalog::parse(text).unwrap_or_else(|e| panic!("the test catalog parses: {e}"))
}

/// A furniture entry with a port, power or a running part is a machine in the wrong map, and a
/// machine filed under the furniture's palette group is furniture in the wrong map; an id in
/// both maps is refused. A clean catalog has no problem. Seen red 2026-12-12 with `problems`
/// returning nothing: the first broken catalog, a lamp filed as furniture with power, passed (`[]`).
#[test]
fn the_catalog_refuses_furniture_that_runs_and_machines_filed_as_furniture() {
    let clean = catalog(
        r#"(machines: {"pump": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5), category: "Water",
             power: Some(Consumer(watts: 7.0, priority: 3)))},
            furniture: {"chair": (shape: "box", size: (0.5, 0.9, 0.5), color: (0.5, 0.5, 0.5), container_type: Some("drawer"))})"#,
    );
    assert!(clean.problems().is_empty(), "a clean catalog: {:?}", clean.problems());

    let powered = catalog(r#"(machines: {}, furniture: {"lamp": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5), power: Some(Consumer(watts: 9.0, priority: 4)))})"#);
    assert!(powered.problems().iter().any(|p| p.contains("'lamp'") && p.contains("power")), "{:?}", powered.problems());

    let ported = catalog(
        r#"(machines: {}, furniture: {"sink": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5),
             ports: [(utility: Water, dir: In, label: "cold")])})"#,
    );
    assert!(ported.problems().iter().any(|p| p.contains("'sink'") && p.contains("ports")), "{:?}", ported.problems());

    let filed = catalog(r#"(machines: {"bed": (shape: "box", size: (2.0, 0.6, 1.6), color: (0.5, 0.5, 0.5), category: "Furniture")}, furniture: {})"#);
    assert!(filed.problems().iter().any(|p| p.contains("'bed'") && p.contains("Furniture")), "{:?}", filed.problems());

    let both = catalog(
        r#"(machines: {"desk": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5), category: "Data")},
            furniture: {"desk": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5))})"#,
    );
    assert!(both.problems().iter().any(|p| p.contains("'desk'") && p.contains("both")), "{:?}", both.problems());
}

/// Every piece of furniture comes out under the "Furniture" palette group without writing it, and
/// every machine keeps its own group.
#[test]
fn defs_file_every_piece_of_furniture_under_furniture() {
    let c = catalog(
        r#"(machines: {"pump": (shape: "box", size: (1.0, 1.0, 1.0), color: (0.5, 0.5, 0.5), category: "Water")},
            furniture: {"chair": (shape: "box", size: (0.5, 0.9, 0.5), color: (0.5, 0.5, 0.5))})"#,
    );
    let defs = c.defs();
    assert_eq!(defs["chair"].category, FURNITURE_CATEGORY);
    assert_eq!(defs["pump"].category, "Water");
}

/// The shipped catalog parses, has no problem, and keeps the three kinds apart: furniture and
/// machines both present, and none of the hand items that used to stand on counters and benches
/// (they are items in storage now: `the_shipped_starting_storage_holds_the_hand_items` below).
#[test]
fn the_shipped_catalog_parses_and_keeps_machines_furniture_and_items_apart() {
    let text = std::fs::read_to_string(data().join("machines").join(CATALOG_FILE)).expect("data/machines/catalog.ron");
    let c = MachineCatalog::parse(&text).expect("data/machines/catalog.ron parses");
    assert!(c.problems().is_empty(), "data/machines/catalog.ron: {:#?}", c.problems());
    assert!(c.machines.len() >= 80 && c.furniture.len() >= 15, "{} machines, {} furniture", c.machines.len(), c.furniture.len());
    for item in ["mug", "kettle", "hammer", "towel", "first_aid_kit"] {
        assert!(!c.defs().contains_key(item), "'{item}' is an item, kept in storage, not a catalog type");
    }
}

/// Every machine file places only types the one catalog defines, and its `overrides` only tune
/// types the catalog defines, never invent one (minimum-home rung 1). Seen red 2026-12-12 with an
/// override renamed to "shower_one_person": "override 'shower_one_person' names a type
/// catalog.ron does not define".
#[test]
fn every_shipped_machine_file_places_and_overrides_only_catalog_types() {
    let dir = data().join("machines");
    let c = MachineCatalog::load(Some(&dir));
    let defs = c.defs();
    let mut files: Vec<_> = std::fs::read_dir(&dir).expect("data/machines").flatten().map(|e| e.path()).collect();
    files.retain(|p| p.extension().is_some_and(|x| x == "ron") && p.file_name().is_some_and(|n| n != CATALOG_FILE));
    files.sort();
    assert!(files.len() >= 4, "the cell home, the acre's two households and the ship files: {files:?}");
    for path in files {
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        let home = MachineHome::load_file(&path).unwrap_or_else(|| panic!("{file} parses"));
        assert!(home.override_problems(&c).is_empty(), "{file}: {:?}", home.override_problems(&c));
        for inst in home.all_instances() {
            assert!(defs.contains_key(&inst.machine), "{file}: '{}' places '{}', which catalog.ron does not define", inst.id, inst.machine);
        }
    }
}

/// A home's override wins over the catalog's definition, and only in that home: the one-person
/// household's shower draws a third of the family's water (home_solo.ron's `overrides`), while the
/// family home, which overrides nothing, gets the catalog's.
#[test]
fn a_homes_override_wins_over_the_catalog_in_that_home_only() {
    let dir = data().join("machines");
    let flow = |file: &str| -> f32 {
        let home = MachineHome::load(&dir.join(file)).unwrap_or_else(|| panic!("{file} loads"));
        home.catalog["shower"].ports.iter().map(|p| p.flow_lpm).sum()
    };
    let (family, alone) = (flow("home.ron"), flow("home_solo.ron"));
    let catalog_flow: f32 = MachineCatalog::load(Some(&dir)).defs()["shower"].ports.iter().map(|p| p.flow_lpm).sum();
    assert!((family - catalog_flow).abs() < 1e-6, "the family home's shower is the catalog's: {family} vs {catalog_flow}");
    assert!((alone * 3.0 - family).abs() < 1e-3, "the one-person shower draws a third of the family's: {alone} vs {family}");
}

/// The hand items that stood on the acre's counters and benches until rung 1 (the mug, the kettle,
/// the hammer and the rest) are in the start's storage, each a real item of data/items.csv, in the
/// room it stood in.
#[test]
fn the_shipped_starting_storage_holds_the_hand_items() {
    let seed: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(data().join("places").join("seed.json")).expect("seed.json")).expect("seed.json parses");
    let items_csv = std::fs::read_to_string(data().join("items.csv")).expect("items.csv");
    let known: std::collections::BTreeSet<&str> = items_csv.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split(',').next()).collect();
    // (room node, item id): where each one is kept.
    let mut held: Vec<(String, String)> = Vec::new();
    fn walk(n: &serde_json::Value, room: &str, out: &mut Vec<(String, String)>) {
        let here = if n["kind"] == "room" { n["id"].as_str().unwrap_or(room) } else { room };
        if let Some(item) = n["item"].as_str() {
            out.push((here.to_string(), item.to_string()));
        }
        for c in n["children"].as_array().into_iter().flatten() {
            walk(c, here, out);
        }
    }
    for e in seed["entities"].as_array().expect("entities") {
        walk(e, "", &mut held);
    }
    for (room, item) in [
        ("kitchen", "enamel_camp_mug_0"),
        ("kitchen", "stovetop_kettle_0"),
        ("kitchen", "chef_knife_0"),
        ("kitchen", "medkit_0"),
        ("workshop", "hammer_0"),
        ("workshop", "multimeter_0"),
        ("bathroom", "towel_0"),
    ] {
        assert!(held.iter().any(|(r, i)| r == room && i == item), "the {room} keeps {item}: {held:?}");
    }
    for (_, item) in &held {
        assert!(known.contains(item.as_str()), "seed.json holds '{item}', which data/items.csv does not define");
    }
}
