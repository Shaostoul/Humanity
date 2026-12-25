// Child of machines/screen_walls.rs: a screen wall expands into ordinary placed screens, one per
// page, with the right ids, places and sizes; a page named twice is refused; the first edit to a cell
// turns the wall into ordinary instances that save. Each test was seen failing once; what it saw red
// is at the test.

use super::*;
use crate::machines::{display_size_of, MachineHome, ZoneRect};

/// The smallest wall screen def RON accepts: a 1.8 x 1.05 m body, 3 cm bezel, 1280 x 720.
fn tv() -> MachineDef {
    ron::from_str(r#"(shape: "box", size: (1.8, 1.05, 0.06), color: (0.1, 0.1, 0.1), screen: Some((source: "inventory", px: (1280, 720), face: "front", bezel_m: 0.03, brightness: 1.0)))"#)
        .expect("a wall screen def parses")
}

fn catalog() -> BTreeMap<String, MachineDef> {
    let mut c = BTreeMap::new();
    c.insert("wall_screen".to_string(), tv());
    c
}

fn wall(pages: &[&str]) -> ScreenWall {
    ScreenWall {
        id_prefix: "bedroom".into(),
        machine: "wall_screen".into(),
        zone: "home".into(),
        room: "room-bedroom".into(),
        origin: (35.0, 4.8, 37.92),
        along: (1.0, 0.0, 0.0),
        rotation: 0.0,
        size_m: Some((1.92, 1.08)),
        gap_m: 0.1,
        rows: 2,
        pages: pages.iter().map(|s| s.to_string()).collect(),
    }
}

fn home_with(walls: Vec<ScreenWall>, instances: Vec<MachineInstance>) -> MachineHome {
    MachineHome {
        ship_machines: None,
        ship_part: Default::default(),
        overrides: Default::default(),
        catalog: catalog(),
        instances,
        arrays: Vec::new(),
        screen_walls: walls,
        connections: Vec::new(),
        loops: Vec::new(),
        conduit_nodes: Vec::new(),
        conduit_edges: Vec::new(),
        grown: Default::default(),
        paid: Default::default(),
    }
}

fn close(a: (f32, f32, f32), b: (f32, f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4 && (a.2 - b.2).abs() < 1e-4
}

/// A SCREEN WALL EXPANDS TO ONE PLACED SCREEN PER PAGE: six pages in two rows are six ordinary
/// placed screens named `bedroom_<page>`, each showing its page, each with the wall's picture size
/// (so its body is the picture plus the bezel and its surface 1280 x 720), the top row first along
/// the wall, the second row one body height plus the gap lower, all facing the wall's way.
///
/// Seen red 2026-11-27 with `all_instances` leaving the walls out (the expansion not yet called):
/// "one placed screen per page: left 0, right 6".
#[test]
fn a_screen_wall_expands_to_one_placed_screen_per_page_with_the_right_ids_and_sizes() {
    let pages = ["inventory", "crafting", "quests", "maps", "ship", "homes"];
    let home = home_with(vec![wall(&pages)], Vec::new());
    let zones = vec![ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (55.0, 89.0, 6.0), frame: (0.0, 0.0, 0.0), half_turn: false }];
    let placed = home.placements(&std::collections::HashMap::new(), Some(&zones));
    let cells: Vec<_> = placed.iter().filter(|p| p.id.starts_with("bedroom_")).collect();
    assert_eq!(cells.len(), pages.len(), "one placed screen per page");
    // The body of a 1.92 x 1.08 picture with a 3 cm bezel: 1.98 x 1.14; a step of 2.08 across and
    // 1.24 down.
    let body = (1.98, 1.14, 0.06);
    for (i, page) in pages.iter().enumerate() {
        let p = placed.iter().find(|p| p.id == format!("bedroom_{page}")).unwrap_or_else(|| panic!("no cell for {page}: {:?}", cells.iter().map(|c| &c.id).collect::<Vec<_>>()));
        let sd = p.screen.as_ref().expect("a cell is a screen");
        assert_eq!(sd.source, format!("page:{page}"), "{page}'s cell shows {page}");
        assert!(close(p.size, body), "{page}: the body follows the wall's picture size: {:?}", p.size);
        assert_eq!(sd.px, (1280, 720), "{page}: a 16:9 picture keeps 1280 x 720");
        assert_eq!(display_size_of(p.size, "front", 0.03), (1.92, 1.08));
        let (row, col) = (i / 3, i % 3);
        let want = (35.0 + 2.08 * col as f32, 4.8 - 1.24 * row as f32, 37.92);
        assert!(close(p.pos, want), "{page} (row {row}, column {col}) stands at {want:?}, not {:?}", p.pos);
        assert_eq!(p.rotation, 0.0);
    }
    // The cells are ordinary instances to everything that lists them.
    let ids: Vec<String> = home.all_instances().into_iter().map(|i| i.id).collect();
    assert!(ids.contains(&"bedroom_ship".to_string()), "{ids:?}");
}

/// A PAGE NAMED TWICE IS REFUSED: a second mention of a page in the same wall or in another wall,
/// or a page an ordinary screen in the same room already shows, makes no cell and one sentence for
/// the warning; the other cells keep their places (a refused page's place is left empty). A screen
/// in ANOTHER room showing the page refuses nothing (the den keeps its own inventory screen).
///
/// Seen red 2026-11-27 with the duplicate check taken out of `expand`: "a page named twice makes one
/// cell: left 2, right 1".
#[test]
fn a_page_named_twice_is_refused_with_a_warning() {
    let mut second = wall(&["chat", "tasks"]);
    second.id_prefix = "west".into();
    let profile = MachineInstance {
        id: "profile_screen_1".into(),
        machine: "wall_screen".into(),
        room: "room-bedroom".into(),
        offset: (41.92, 4.2, 31.0),
        rotation: 90.0,
        zone: "home".into(),
        screen_source: Some("profile".into()),
        screen_size_m: None,
    };
    let den = MachineInstance { id: "den_tasks".into(), room: "room-common".into(), screen_source: Some("page:tasks".into()), ..profile.clone() };
    let (cells, refused) = expand(&[wall(&["inventory", "crafting", "inventory", "profile"]), second], &[profile, den], &catalog());
    let ids: Vec<&str> = cells.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids.iter().filter(|id| **id == "bedroom_inventory").count(), 1, "a page named twice makes one cell: {ids:?}");
    assert!(!ids.contains(&"bedroom_profile"), "the room's own Profile screen already shows profile: {ids:?}");
    assert!(ids.contains(&"west_tasks"), "a Tasks screen in another room refuses nothing: {ids:?}");
    assert_eq!(refused.len(), 2, "one warning per refused page: {refused:?}");
    assert!(refused[0].contains("\"inventory\"") && refused[0].contains("twice"), "{}", refused[0]);
    assert!(refused[1].contains("profile_screen_1"), "{}", refused[1]);
    // The refused place stays empty: "profile" was the fourth page (row 1, column 1), so the cells
    // that remain keep their own places.
    let crafting = cells.iter().find(|c| c.id == "bedroom_crafting").expect("crafting");
    assert!(close(crafting.offset, (35.0 + 2.08, 4.8, 37.92)), "{:?}", crafting.offset);
    // And the warning reaches the file's own problem list, which the loader logs.
    let home = home_with(vec![wall(&["maps", "maps"])], Vec::new());
    assert_eq!(home.screen_wall_problems().len(), 1);
}

/// THE FIRST EDIT TURNS THE WALL INTO ORDINARY SCREENS THAT SAVE: detaching a cell (what the build
/// editor's handles and the cog do before they change a screen) replaces the wall with one instance
/// per cell, with the SAME ids, places, sizes and pages, so nothing moves and the edit has an
/// instance to land on; a save writes them and loads them back.
///
/// Seen red 2026-11-27 with `detach_array_member` reading only `arrays`: "a wall cell detaches".
#[test]
fn the_first_edit_turns_the_wall_into_ordinary_screens_that_save() {
    let mut home = home_with(vec![wall(&["inventory", "maps", "chat"])], Vec::new());
    let before = home.all_instances();
    assert!(home.detach_array_member("bedroom_maps"), "a wall cell detaches");
    assert!(home.screen_walls.is_empty(), "the wall became instances");
    let after = home.all_instances();
    assert_eq!(after.len(), before.len());
    for b in &before {
        let a = after.iter().find(|a| a.id == b.id).unwrap_or_else(|| panic!("{} kept its id", b.id));
        assert!(close(a.offset, b.offset) && a.screen_source == b.screen_source && a.screen_size_m == b.screen_size_m, "{} unchanged: {a:?} vs {b:?}", b.id);
    }
    assert!(!home.detach_array_member("bedroom_maps"), "an ordinary instance does not detach again");
    // A wall saves and loads back as a wall.
    let walled = home_with(vec![wall(&["inventory", "maps"])], Vec::new());
    let text = ron::ser::to_string_pretty(&walled, ron::ser::PrettyConfig::default().struct_names(false)).expect("serialise");
    let back: MachineHome = ron::from_str(&text).expect("the saved home loads");
    assert_eq!(back.screen_walls, walled.screen_walls, "the wall round-trips:\n{text}");
    // A file with no wall writes no `screen_walls` line (every other home file is unchanged).
    let plain = home_with(Vec::new(), Vec::new());
    let text = ron::ser::to_string_pretty(&plain, ron::ser::PrettyConfig::default().struct_names(false)).expect("serialise");
    assert!(!text.contains("screen_walls"), "{text}");
}
