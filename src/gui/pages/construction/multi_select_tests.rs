//! The Construction page's multi-select tests (moved out of construction.rs on 2026-12-15, to keep
//! it under its file-size budget when its words were keyed).

use super::*;
use humanity_ship::machines::{MachineConnection, MachineDef, MachineHome, MachineInstance};
use std::collections::BTreeMap;

fn box_def() -> MachineDef {
    MachineDef {
        shape: "box".into(),
        size: (1.0, 1.0, 1.0),
        color: (0.5, 0.5, 0.5),
        label: String::new(),
        category: "Machines".into(),
        stats: Vec::new(),
        power: None,
        ports: Vec::new(),
        storage: Vec::new(),
        outlet_media: BTreeMap::new(),
        circulates_lpm: 0.0,
        auto_recipe: None,
        irrigates: false,
        household_use: false,
        shared: false,
        auto_keep: None,
        lights_crops: false,
        pollinates_crops: false,
        ventilation_m3_h: 0.0,
        co2_setpoint_ppm: 0.0,
        humidifies_l_h: 0.0,
        dehumidifies_m3_h: 0.0,
        scrubs_co2_kg_day: 0.0,
        heats_w: 0.0,
        heat_setpoint_c: 0.0,
        heat_setpoint_range_c: None,
        heat_cop: Vec::new(),
        burns_fuel: None,
        level_gauge: false,
        container_type: None,
        provides: None,
        works_as: Vec::new(),
        anchors: Vec::new(),
        model: None,
        finer_model: None,
        finer_yaw: 0.0,
        model_yaw: 0.0,
        clears_skirting: false,
        screen: None,
        camera: None,
        camera_px: humanity_ship::machines::CAMERA_PX_DEFAULT,
        mirror: None,
    }
}

fn home_abc() -> MachineHome {
    let mut catalog = BTreeMap::new();
    catalog.insert("box".to_string(), box_def());
    let inst = |id: &str| MachineInstance { id: id.into(), machine: "box".into(), room: "g".into(), offset: (0.0, 0.0, 0.0), rotation: 0.0, zone: "home".into(), screen_source: None, screen_size_m: None };
    MachineHome {
        ship_machines: None,
        ship_part: Default::default(),
        catalog,
        overrides: BTreeMap::new(),
        instances: vec![inst("a"), inst("b"), inst("c")],
        arrays: Vec::new(),
        connections: vec![MachineConnection { from: "a".into(), to: "b".into(), kind: "power".into(), spec: None, under_floor: false }],
        loops: Vec::new(),
        conduit_nodes: Vec::new(),
        conduit_edges: Vec::new(),
        screen_walls: Vec::new(),
        grown: Default::default(),
        paid: Default::default(),
    }
}

/// v0.612: group_delete removes every selected machine + prunes connections that touched them.
#[test]
fn group_delete_removes_selected_machines_and_prunes_connections() {
    let mut state = GuiState::default();
    state.homes.home_machines = Some(home_abc());
    state.build.construction_multi.insert("Machine:a".into());
    state.build.construction_multi.insert("Machine:b".into());
    group_delete(&mut state);
    let h = state.homes.home_machines.as_ref().unwrap();
    assert_eq!(h.instances.len(), 1, "a + b deleted, c remains");
    assert_eq!(h.instances[0].id, "c");
    assert!(h.connections.is_empty(), "the a-b connection was pruned");
    assert!(state.build.construction_machines_dirty, "machines marked dirty");
}

/// v0.612: group_nudge shifts only the selected machines' floor offsets, keeping the rest put.
#[test]
fn group_nudge_shifts_only_selected_machines() {
    let mut state = GuiState::default();
    state.homes.home_machines = Some(home_abc());
    state.build.construction_multi.insert("Machine:a".into());
    group_nudge(&mut state, 0.5, -0.5);
    let h = state.homes.home_machines.as_ref().unwrap();
    let a = h.instances.iter().find(|i| i.id == "a").unwrap();
    assert!((a.offset.0 - 0.5).abs() < 1e-6 && (a.offset.2 + 0.5).abs() < 1e-6, "selected 'a' nudged");
    let b = h.instances.iter().find(|i| i.id == "b").unwrap();
    assert!(b.offset.0.abs() < 1e-6 && b.offset.2.abs() < 1e-6, "unselected 'b' unchanged");
}

/// The exact descending-index removal pattern group_delete uses for index-keyed types
/// (walls/lights/structures): removing sorted-desc indices never shifts a not-yet-removed one.
#[test]
fn descending_index_removal_keeps_remaining_valid() {
    let mut v = vec!['a', 'b', 'c', 'd', 'e'];
    let mut idx = vec![3usize, 1, 1];
    idx.sort_unstable();
    idx.dedup();
    for &i in idx.iter().rev() {
        if i < v.len() {
            v.remove(i);
        }
    }
    assert_eq!(v, vec!['a', 'c', 'e'], "removed b (idx 1) + d (idx 3), order preserved");
}
