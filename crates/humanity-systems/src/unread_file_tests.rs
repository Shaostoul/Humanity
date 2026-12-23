//! A FILE OF THE SIMULATION THAT DOES NOT READ LEAVES THE SHIPPED ONE, NEVER AN EMPTY LIST (BUG-673,
//! 2026-12-22): the crops the home's beds are sown with, the food they count for, the drives and what
//! their thrust does to people, the power parts, the factory's stages and the pipes' lanes. Each file
//! gets one stray character at its end, as a slip in Notepad leaves, and is loaded.
//! (crates/humanity-ship/src/unread_file_tests.rs is the home's own files.)

use std::path::Path;

/// Each loader, by the file it reads, and what it gives as text.
fn loaders() -> Vec<(&'static str, fn(&Path) -> String)> {
    fn sorted<T: std::fmt::Debug>(rows: impl IntoIterator<Item = T>) -> String {
        let mut rows: Vec<String> = rows.into_iter().map(|r| format!("{r:?}")).collect();
        rows.sort();
        rows.join("\n")
    }
    vec![
        ("world/showcase.ron", |d| crate::grow_machines::load_showcase(d).map(|s| sorted(s.bed_crops) + &sorted(s.tower_overrides)).unwrap_or_default()),
        ("food/crop_nutrition.ron", |d| crate::self_sufficiency::CropNutrition::load(&d.join("food/crop_nutrition.ron")).map(|c| format!("{c:?}")).unwrap_or_default()),
        ("ship/flight.ron", |d| format!("{:?}", crate::flight::FlightData::load(d))),
        ("electrical.ron", |d| {
            let e = crate::electrical::ElectricalSystem::new(d).data;
            format!("{:?}", (e.wires.len(), e.generators.len(), e.distribution.len(), e.consumers.len()))
        }),
        ("manufacturing.ron", |d| {
            let m = crate::manufacturing::ManufacturingSystem::new(d).data;
            format!("{:?}", (m.production_stages.len(), m.assembly_lines.len(), m.quality_levels.len(), m.waste_products.len()))
        }),
        ("routing_rules.ron", |d| {
            let mut lines: Vec<String> = format!("{:#?}", crate::construction::routing::RoutingRules::load(&d.join("routing_rules.ron"))).lines().map(str::to_string).collect();
            lines.sort();
            lines.join("\n")
        }),
    ]
}

/// Seen red 2026-12-22 with `load_showcase` and the rest reading as they did, each giving nothing or
/// its defaults: "world/showcase.ron, food/crop_nutrition.ron, ship/flight.ron, electrical.ron,
/// manufacturing.ron do not give the shipped rows".
#[test]
fn the_simulations_files_leave_the_shipped_rows_when_they_do_not_read() {
    let shipped = Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
    let dir = humanity_core::test_temp::dir("unread_sim_file");
    let mut lost = Vec::new();
    for (rel, load) in loaders() {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, std::fs::read_to_string(shipped.join(rel)).unwrap() + "\n@").unwrap();
        if load(&dir) != load(shipped) {
            lost.push(rel);
        }
    }
    assert!(lost.is_empty(), "{} do not give the shipped rows", lost.join(", "));
}
