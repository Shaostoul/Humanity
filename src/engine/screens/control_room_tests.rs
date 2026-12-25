// Child of engine/screens.rs: the bedroom's command center as shipped (in-world screens rung 3, the
// control room, 2026-11-27; data/machines/home.ron and home_solo.ron, `screen_walls`). Named
// "shipped" so `just validate-data` runs it after every edit to data/.

use std::path::Path;

use humanity_ship::machines::{plan_half_extents, ZoneRect};

use crate::gui::dispatch::{page_from_id, ENGINE_BOUND_PAGES};

/// A placed machine's box in the home: (min x, min y, min z), (max x, max y, max z).
fn bounds(p: &humanity_ship::machines::PlacedMachine) -> ([f32; 3], [f32; 3]) {
    let (hx, hz) = plan_half_extents(&p.shape, p.size, p.rotation);
    ([p.pos.0 - hx, p.pos.1, p.pos.2 - hz], [p.pos.0 + hx, p.top_y, p.pos.2 + hz])
}

fn overlap(a: &([f32; 3], [f32; 3]), b: &([f32; 3], [f32; 3])) -> bool {
    (0..3).all(|k| a.0[k] < b.1[k] - 1e-3 && b.0[k] < a.1[k] - 1e-3)
}

/// THE SHIPPED BEDROOM'S SCREEN WALLS NAME REAL PAGES AND OVERLAP NOTHING: in both of the
/// homestead's households (the family's home.ron and Just you's home_solo.ron) the walls refuse no
/// page, every page is one a wall screen can draw (not the title screen or the world), the
/// bedroom carries at least nine page cells plus its Profile screen, every cell stands inside the
/// bedroom (x 34 to 42, z 30 to 38, floor 3 to ceiling 6), and no cell's box meets another
/// machine's (the bed, the nightstands, the mirror, the Profile screen, the shelf, each other).
///
/// Seen red 2026-11-27 with the west wall's row lowered to 0.4 m over the floor: "home.ron:
/// bedroom_chat overlaps nightstand_2".
///
/// Since 2026-12-18 the households stand in the frozen two-storey homestead they were made for
/// (test_homes.rs), the shipped homestead until the generated ship's one-storey home took its place.
#[test]
fn shipped_bedroom_screen_walls_name_real_pages_and_overlap_nothing() {
    let frame = humanity_ship::test_homes::two_storey_homestead().machine_frame();
    let zones = vec![ZoneRect { id: "home".into(), origin: (0.0, 0.0, 0.0), size: (55.0, 89.0, 6.0), frame, half_turn: false }];
    for file in ["home.ron", "home_solo.ron"] {
        let path = Path::new(env!("HUMANITY_REPO_ROOT")).join("data/machines").join(file);
        let home = humanity_systems::grow_machines::load_home(&path).unwrap_or_else(|| panic!("{file} loads"));
        assert!(home.screen_wall_problems().is_empty(), "{file}: {:?}", home.screen_wall_problems());
        for wall in &home.screen_walls {
            for page in &wall.pages {
                let p = page_from_id(page).unwrap_or_else(|| panic!("{file}: {} names {page:?}, which is no page", wall.id_prefix));
                assert!(!ENGINE_BOUND_PAGES.contains(&p), "{file}: {page:?} cannot be drawn on a wall");
            }
        }
        let placed = home.placements(&std::collections::HashMap::new(), Some(&zones));
        let cells: Vec<_> = placed.iter().filter(|p| home.screen_walls.iter().any(|w| w.pages.iter().any(|pg| w.cell_id(pg) == p.id))).collect();
        // 7 since 2026-12-19: the Crafting screen went when Crafting folded into Inventory, then the
        // Inventory and Quests screens became one Play screen when both folded into Play (the east
        // wall holds Play, Maps, Your home and Homes; the west wall Chat, Tasks and Calendar).
        assert!(cells.len() >= 7, "{file}: {} cells", cells.len());
        assert!(placed.iter().any(|p| p.id == "profile_screen_1" && p.room == "room-bedroom"), "{file}: the Profile screen stays");
        for c in &cells {
            let b = bounds(c);
            assert!(b.0[0] >= 34.0 && b.1[0] <= 42.0 && b.0[2] >= 30.0 && b.1[2] <= 38.0, "{file}: {} stands outside the bedroom: {b:?}", c.id);
            assert!(b.0[1] >= 3.0 && b.1[1] <= 6.0, "{file}: {} is not between the bedroom's floor and ceiling: {b:?}", c.id);
            for other in placed.iter().filter(|o| o.id != c.id) {
                assert!(!overlap(&b, &bounds(other)), "{file}: {} overlaps {}: {b:?} and {:?}", c.id, other.id, bounds(other));
            }
        }
    }
}
