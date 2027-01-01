//! Built beds and chests in use (2026-09-27): the crosshair prompt, the E
//! press, and the built chests kept in the Avatar page's places tree. And
//! the home's own machines that are used the same way (2026-10-04, first-hour
//! audit F5): the bedroom's bed, whose def `provides: Some("rest")`, sleeps you
//! as a built bed does (`machine_use`, `use_machine`). And a built fire
//! (BUG-153, 2026-10-05): its line says how it is burning, and E puts a log
//! from the pack on it (`construction::fires`).
//!
//! The rules (which structures are usable, what the look ray meets, how a
//! chest's contents are addressed) live in `systems::construction::uses`,
//! where they are tested without a window. This is the frame glue: lib.rs
//! calls `frame` once per frame and `activate` from the E chain.

use crate::engine::state::EngineState;
use humanity_systems::construction::{uses, BlueprintRegistry, DoorOpen, Structure};

/// How far away a built structure can be used from, metres: the same reach
/// the home machines' walk-up cards use.
const REACH_M: f32 = 5.0;

/// Once per frame: keep every built chest in the places tree (so it is a
/// container on the Avatar page and in every Stash to menu), and set the
/// crosshair prompt for the bed or chest the player is looking at.
pub(crate) fn frame(state: &mut EngineState) {
    let stores = uses::built_stores(
        &state.game_world.world,
        state.data_store.get::<BlueprintRegistry>("blueprint_registry"),
    );
    crate::gui::sync_built_stores(&mut state.gui_state.homes.places, &stores);
    // A fire's line names its fuel and how it is burning (BUG-153).
    let prompt = target(state).map(|(e, u, name)| match u {
        uses::StructureUse::Tend => humanity_systems::construction::fires::tend_prompt(
            &state.game_world.world,
            state.data_store.get::<BlueprintRegistry>("blueprint_registry"),
            state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry"),
            e,
        ),
        _ => u.prompt(&name),
    });
    state.gui_state.build.structure_prompt = prompt.unwrap_or_default();
}

/// Once per frame: the crafting stations WHERE THE PLAYER IS, for
/// CraftingSystem's station gate (`placed_machine_types`, `stations_where`)
/// and the Workshop page's mirror of it (v0.749 station gate; built
/// structures since 2026-09-25; by place since 2026-09-27, the planet-build
/// review). Aboard: the home's placed machines and the stations built in
/// the home, none of which count for a guest whose home is put away
/// (`station_types_here`). On a planet's ground: the stations built at the site the player
/// stands in, and nothing of the home's, which is in orbit. Anywhere else:
/// none. Power follows the same place (`station_unpowered_at`).
pub(crate) fn publish_stations(state: &mut EngineState) {
    use humanity_systems::construction::StationsWhere;
    let here = match crate::engine::planet_build::player_frame(state) {
        Some(f) => f.site.map_or(StationsWhere::Home, StationsWhere::Site),
        None => StationsWhere::Nowhere,
    };
    publish_stations_at(&state.game_world.world, &mut state.data_store, &mut state.gui_state, here);
}

/// [`publish_stations`] with the player `here`: what a home entered with no window calls (crossing_tests/workshop.rs).
pub(crate) fn publish_stations_at(
    world: &hecs::World,
    data: &mut humanity_core::hot_reload::data_store::DataStore,
    gui: &mut crate::gui::GuiState,
    here: humanity_systems::construction::StationsWhere,
) {
    use humanity_systems::construction::StationsWhere;
    let machines: Vec<(&str, &str)> = gui
        .homes.home_machines
        .iter()
        .flat_map(|hm| {
            let rows = hm.instances.iter().map(|i| (i.machine.as_str(), i.zone.as_str()));
            let rows = rows.chain(hm.arrays.iter().map(|a| (a.machine.as_str(), a.zone.as_str())));
            // Each as its own type, and as every other it works as (the refinery is a smelter too).
            rows.flat_map(|(m, zone)| {
                let also = hm.catalog.get(m).map_or(&[][..], |d| &d.works_as);
                std::iter::once(m).chain(also.iter().map(String::as_str)).map(move |m| (m, zone))
            })
        })
        .collect();
    let types = station_types_here(
        world,
        data.get::<BlueprintRegistry>("blueprint_registry"),
        &here,
        &machines,
        gui.build.ship_structure.as_ref(),
    );
    // Electric stations here with no power, for the Workshop page.
    let unpowered = here.frame().map(|frame| humanity_systems::crafting::CraftingSystem::unpowered_stations(world, frame)).unwrap_or_default();
    // Fail-open without a home layout (headless worlds), as before.
    if gui.homes.home_machines.is_some() {
        data.insert("placed_machine_types", std::sync::Mutex::new(types.clone()));
    }
    data.insert("stations_where", std::sync::Mutex::new(here.clone()));
    // A hand craft also draws on the home's storage (BUG-147), aboard with
    // the home on this ship: a guest's home is put away, not here.
    let home_away = gui.build.ship_structure.as_ref().is_some_and(|s| s.home_is_away());
    let storage_here = here == StationsWhere::Home && !home_away;
    data.insert(
        humanity_systems::crafting::home_store::HOME_STORAGE_HERE,
        std::sync::Mutex::new(storage_here),
    );
    gui.homes.home_storage_here = storage_here;
    gui.world.stations_here = types;
    gui.world.stations_where = here;
    gui.world.unpowered_station_types = unpowered;
}

/// The crafting station types where the player is (`publish_stations`):
/// the pieces built in `here`'s frame and, aboard, the placed machines
/// (`machines`, each as its type and zone). A guest's home is put away
/// (`ShipStructure::put_home_away`, a kilometre off the ship): its machines
/// and the pieces built in it are not aboard, so they serve as no station,
/// the way its storage and tanks do not count (the review of BUG-147). The
/// ship's own machines (the Commons') are aboard for everyone.
pub(crate) fn station_types_here(
    world: &hecs::World,
    registry: Option<&BlueprintRegistry>,
    here: &humanity_systems::construction::StationsWhere,
    machines: &[(&str, &str)],
    ship: Option<&humanity_ship::ship_structure::ShipStructure>,
) -> std::collections::HashSet<String> {
    use humanity_ship::ship_structure::{HOME_POD_ZONE_ID, HOME_ZONE_ID};
    use humanity_systems::construction::{built_station_types_where, StationsWhere};
    let away = ship.is_some_and(|s| s.home_is_away());
    // Where the put-away home is kept: a piece standing over it was built in
    // that home and went away with it (home_plot::carry_built_pieces).
    let kept = ship.filter(|_| away).and_then(crate::engine::home_plot::home_box);
    let aboard = |pose: Option<&humanity_core::ecs::components::Transform>| match (kept, pose) {
        (Some(b), Some(t)) => !crate::engine::home_plot::over_plot(t.position, b),
        _ => true,
    };
    let mut types = match (here.frame(), registry) {
        // Only the home frame holds a put-away home's pieces; a planet
        // site's pieces stand on the planet.
        (Some(None), Some(reg)) => built_station_types_where(world, reg, None, aboard),
        (Some(frame), Some(reg)) => built_station_types_where(world, reg, frame, |_| true),
        _ => Default::default(),
    };
    if *here == StationsWhere::Home {
        // A ship has thousands of machines of some dozens of kinds: each kind's name is written down once.
        for (m, _) in machines.iter().filter(|(_, zone)| !(away && (*zone == HOME_ZONE_ID || *zone == HOME_POD_ZONE_ID))) {
            if !types.contains(*m) {
                types.insert(m.to_string());
            }
        }
    }
    types
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::ecs::components::Transform;
    use humanity_ship::ship_structure::{ShipStructure, HOME_AWAY_ORIGIN, HOME_ZONE_ID};
    use humanity_systems::construction::{Structure, StationsWhere};
    use glam::Vec3;

    fn shipped_blueprints() -> BlueprintRegistry {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/blueprints/basic.ron");
        BlueprintRegistry::from_ron(&std::fs::read(path).unwrap()).unwrap()
    }

    fn piece(world: &mut hecs::World, blueprint: &str, at: Vec3) {
        let s = Structure { blueprint_id: blueprint.into(), health: 1.0, max_health: 1.0, provides: None, uid: 0 };
        world.spawn((s, Transform { position: at, ..Default::default() }));
    }

    /// A guest on a shared ship (its home put away) has no station of that
    /// home aboard: not its placed machines, not the pieces built in it. The
    /// ship's own machines still serve, and so does a piece the guest built
    /// aboard. With the home on its plot, all of them serve. Seen red before
    /// the fix: "a guest: the put-away home's stove is not aboard" (the home's
    /// machines and pieces were stations wherever the home stood).
    #[test]
    fn a_put_away_home_serves_as_no_station() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).unwrap();
        let away = ship.put_home_away().unwrap();
        let reg = shipped_blueprints();
        let kept = Vec3::from(HOME_AWAY_ORIGIN) + Vec3::new(2.0, 0.0, 2.0);
        let mut world = hecs::World::new();
        piece(&mut world, "furnace", kept);
        piece(&mut world, "loom", Vec3::new(70.0, 0.0, 25.0));
        let machines = [("stove", HOME_ZONE_ID), ("stores_hatch", "commons")];
        let types = |s: &ShipStructure| station_types_here(&world, Some(&reg), &StationsWhere::Home, &machines, Some(s));

        let guest = types(&away);
        assert!(!guest.contains("stove"), "a guest: the put-away home's stove is not aboard: {guest:?}");
        assert!(!guest.contains("smelter"), "a guest: the furnace built in the put-away home is not aboard: {guest:?}");
        assert!(guest.contains("stores_hatch"), "the ship's own machines are aboard for everyone: {guest:?}");
        assert!(guest.contains("loom"), "a piece built aboard serves: {guest:?}");

        let home = types(&ship);
        for t in ["stove", "smelter", "stores_hatch", "loom"] {
            assert!(home.contains(t), "the home on its plot: {t} serves: {home:?}");
        }
    }

    /// A SHUT HOME DOOR STOPS E AND TAKE DOWN; AN OPEN ONE DOES NOT (the increment 7 follow-ups,
    /// 2026-10-21). On the shipped homestead (on r0-32-0, at the ship's origin), a chest 2 m inside the
    /// pantry, looked at from the hall through the 0.9 m door in wall 12 (x 36.0 to 36.9, z 43):
    /// with every door of the ship shut, the shut doors as the walk makes them
    /// (`shut_door_segments`, the list lib.rs keeps as `EngineState::shut_doors`) hide it from E and
    /// from F; with the pantry's door open, E and F reach it. And the game hands E and F those same
    /// doors (`reach_blockers` reads `shut_doors`, which lib.rs fills from `shut_door_segments` and
    /// the walk sweeps against).
    ///
    /// Seen red first (2026-10-21) with the reach test reading the walls and the slabs only (the
    /// live doors local to lib.rs's collision block): "[\"the pantry's door shut: E finds
    /// Some(Store)\", \"the pantry's door shut: take down finds a piece\"]".
    ///
    /// Since 2026-12-18 on the frozen two-storey homestead (test_homes.rs), the shipped homestead
    /// until then, whose pantry has the door.
    #[test]
    fn a_shut_home_door_stops_e_and_take_down() {
        use humanity_systems::construction::uses::{first_in_view, looked_at};
        let ship = humanity_ship::test_homes::two_storey_ship();
        assert_eq!(ship.zones[ship.home_zone_index()].origin, (0.0, 0.0, 0.0), "the home on r0-32-0 stands at the ship's origin");
        let walls = humanity_ship::wall_collision::ship_wall_segments(&ship);
        let placements = humanity_ship::door_panels::ship_panel_placements(&ship);
        let pantry = placements
            .iter()
            .position(|p| !p.is_window && (p.center - Vec3::new(36.45, 0.0, 43.0)).length() < 0.2)
            .expect("the pantry's door, its bottom middle at (36.45, 0, 43)");
        let reg = shipped_blueprints();
        let bp = reg.get("storage_chest").expect("a storage chest in basic.ron");
        let mut world = hecs::World::new();
        let tf = humanity_systems::construction::placement::placement_pose(bp, Vec3::new(36.45, 0.0, 45.0), 0, &world, &reg, None);
        world.spawn((tf, Structure { blueprint_id: "storage_chest".into(), health: bp.health, max_health: bp.health, provides: bp.provides.clone(), uid: 0 }));
        let eye = Vec3::new(36.45, 1.7, 41.5);
        let dir = (Vec3::new(36.45, 0.8, 45.0) - eye).normalize();
        let mut wrong = Vec::new();
        for pantry_open in [false, true] {
            let panels: Vec<_> = placements.iter().enumerate().map(|(i, p)| (p.clone(), if i == pantry && pantry_open { 1.0 } else { 0.0 })).collect();
            let shut: Vec<_> = shut_door_segments(&panels, &[], &[]).collect();
            let here = humanity_ship::sight::ReachBlockers { walls: &walls, doors: &shut, ship: Some(&ship) };
            let what = if pantry_open { "the pantry's door open" } else { "the pantry's door shut" };
            let e = looked_at(&world, Some(&reg), eye, dir, REACH_M, None, here).map(|h| h.1);
            if e.is_some() != pantry_open {
                wrong.push(format!("{what}: E finds {e:?}"));
            }
            let f = first_in_view(&world, Some(&reg), eye, dir, 8.0, None, here);
            if f.is_some() != pantry_open {
                wrong.push(format!("{what}: take down finds {}", if f.is_some() { "a piece" } else { "None" }));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
        // Wired: E and F get the doors the walk sweeps against.
        let here = include_str!("built_uses.rs").replace("\r\n", "\n");
        assert!(here.contains("doors: &state.shut_doors"), "reach_blockers does not hand E and F the shut doors");
        let lib = humanity_terrain::planet_chunks::frame_loop_source().replace("\r\n", "\n");
        assert!(lib.contains("crate::engine::built_uses::refresh_shut_doors(state)"), "lib.rs does not refresh the shut doors each frame");
        assert!(lib.contains("let mut doors = state.shut_doors.clone();"), "the walk does not sweep against the shut doors E and F read");
    }

    /// THE BEDROOM'S OWN BED SLEEPS YOU, AS A BED YOU BUILT DOES (first-hour audit F5,
    /// 2026-10-04). Its card always said "sleep here", but E only opened the card: only a
    /// built bed slept. In both shipped homes the bed's def now says `provides: Some("rest")`,
    /// the word a built bed's blueprint uses, so its label carries the use, the crosshair
    /// says what a built bed's says, and E asks for the night in it through the same request
    /// (`systems::sleep::request`, by the name the label shows). Nothing else in either home
    /// sleeps you: the court's raised beds are garden beds.
    ///
    /// Seen red 2026-10-04 on 1b66dd36d, with `machine_use` returning None and
    /// `use_machine_label` false, which is what the code did (no machine was used: E opened
    /// every machine's card, the bed's too): "home.ron: the machines E sleeps you in / left:
    /// [] / right: [\"bed\"]".
    #[test]
    fn the_bedrooms_bed_sleeps_you_as_a_built_bed_does() {
        use std::sync::Mutex;
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join("machines");
        for file in ["home.ron", "home_solo.ron"] {
            let home = humanity_systems::grow_machines::load_home(&dir.join(file)).expect("the home parses");
            // The types placed in this home that sleep you (since minimum-home rung 1 every home
            // resolves the one catalog, the cabin's single bed among it, so the placed types count).
            let placed: std::collections::BTreeSet<String> = home.all_instances().into_iter().map(|i| i.machine).collect();
            let sleepers: Vec<&str> = placed
                .iter()
                .filter(|t| home.catalog.get(*t).and_then(machine_use) == Some(uses::StructureUse::Sleep))
                .map(String::as_str)
                .collect();
            // home.ron merges the ship's rows, and since 2026-11-21 those hold General Services'
            // barracks bunks, which sleep you too (game-setting-and-intro.md rung 2), and since 2026-12-23
            // the South Commons' locker room bench, as long as a bed (the refuges' bench).
            let want: Vec<&str> = if home.ship_machines.is_some() { vec!["bed", "bunk", "steel_bench"] } else { vec!["bed"] };
            assert_eq!(sleepers, want, "{file}: the machines E sleeps you in");
            assert!(home.all_instances().iter().any(|i| i.machine == "bed"), "{file}: a bed is placed");
        }
        let home = humanity_systems::grow_machines::load_home(&dir.join("home.ron")).unwrap();
        let label = |machine: &str, name: &str| crate::gui::MachineLabel {
            pos: Vec3::ZERO,
            foot_y: 0.0,
            name: name.into(),
            stats: Vec::new(),
            room: "room-bedroom".into(),
            machine_id: format!("{machine}_1"),
            on_use: machine_use(&home.catalog[machine]),
        };
        let bed = label("bed", "Bed");
        assert_eq!(bed.prompt(false), uses::StructureUse::Sleep.prompt("Bed"), "the crosshair says what a built bed's says");

        // E at it asks for the night in the Bed, as a built bed does.
        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert(humanity_systems::sleep::REQUEST_SLOT, Mutex::new(None::<String>));
        assert!(use_machine_label(&data, &bed), "E at the bed is used, not opened");
        let asked = data.get::<Mutex<Option<String>>>(humanity_systems::sleep::REQUEST_SLOT).unwrap().lock().unwrap().clone();
        assert_eq!(asked.as_deref(), Some("Bed"), "the sleep request, by the bed's name");

        // A mirror opens Edit look: each in a home, and the one on the town square's wall.
        for mirror in ["mirror", "standing_mirror"] {
            assert_eq!(machine_use(&home.catalog[mirror]), Some(uses::StructureUse::Look), "{mirror}");
        }
        assert!(home.all_instances().iter().any(|i| i.id == "square_mirror" && i.machine == "standing_mirror"), "a mirror hangs by the square's map");

        // Any other machine still opens and closes its card.
        let nightstand = label("nightstand", "Nightstand");
        *data.get::<Mutex<Option<String>>>(humanity_systems::sleep::REQUEST_SLOT).unwrap().lock().unwrap() = None;
        assert!(!use_machine_label(&data, &nightstand), "a nightstand is opened");
        assert_eq!(nightstand.prompt(false), "[E] open Nightstand");
        assert_eq!(nightstand.prompt(true), "[E] close Nightstand");
        assert!(data.get::<Mutex<Option<String>>>(humanity_systems::sleep::REQUEST_SLOT).unwrap().lock().unwrap().is_none());
    }
}

/// The usable built structure under the crosshair, when nothing else is
/// claiming the E key: a page, the build editor, a vehicle, an animal, a
/// person, a door panel or a home machine all come first, in the same order
/// the E chain in lib.rs tries them. A built piece in hand comes before all
/// of them (lib.rs asks `build_place::key` first).
fn target(state: &EngineState) -> Option<(hecs::Entity, uses::StructureUse, String)> {
    let g = &state.gui_state;
    let busy = g.shell.active_page != crate::gui::GuiPage::None
        || g.build.construction_active
        // A piece in hand: E builds it (engine/build_place.rs).
        || g.build.build_placing.is_some()
        || g.build.showroom_active
        || state.camera.mode != crate::renderer::camera::CameraMode::FirstPerson
        || state.driving_vehicle.is_some()
        || state.targeted_vehicle.is_some()
        || state.targeted_livestock.is_some()
        || g.world_people.targeted_npc.is_some()
        || g.homes.targeted_control_panel.is_some()
        || g.homes.targeted_machine.is_some();
    if busy {
        return None;
    }
    // In the frame the player is in (2026-09-27, BUG-102): the home aboard,
    // or the build site they stand in on a planet, eye and look converted
    // into it. It used to be the raw camera against every piece.
    let world = &state.game_world.world;
    let f = crate::engine::planet_build::player_frame(state)?;
    let registry = state.data_store.get::<BlueprintRegistry>("blueprint_registry");
    // Aboard, the home's own walls (by height: a doorway is open under the wall over it) and its
    // floors hide what is behind them (`ship::sight::ReachBlockers`, the seams review of
    // 2026-10-21).
    let blockers = reach_blockers(state, f.site.is_none());
    let (e, u) = uses::looked_at(world, registry, f.eye, f.forward, REACH_M, f.site.as_ref(), blockers)?;
    let s = world.get::<&Structure>(e).ok()?;
    let name = uses::display_name(&s, registry);
    Some((e, u, name))
}

/// What stands between the player's hand and a built piece it reaches for (E here, F's take-down
/// in engine/build_place.rs): aboard (`aboard`, the player's frame is the home's), the walls the
/// walk meets (`EngineState::wall_colliders`, ship frame, the frame the camera walks in), the doors
/// shut now as the walk meets them (`EngineState::shut_doors`, the increment 7 follow-ups of
/// 2026-10-21) and the ship's floor slabs; at a planet site, nothing of the home's.
pub(crate) fn reach_blockers(state: &EngineState, aboard: bool) -> humanity_ship::sight::ReachBlockers<'_> {
    if !aboard {
        return Default::default();
    }
    humanity_ship::sight::ReachBlockers { walls: &state.wall_colliders, doors: &state.shut_doors, ship: state.gui_state.build.ship_structure.as_ref() }
}

/// THE HOME'S DOORS THAT ARE SHUT NOW, as the walk meets them (lib.rs, the wall sweep): every door
/// panel `panels` (each with its open fraction, `EngineState::door_panels`) that is not a window and
/// is less than half open or locked (`home_meshes::door_locked_now`, with its live lock states
/// `locks`, `EngineState::door_locks`), as the segment of its panel from its sill to its head
/// (`wall_collision::door_panel_segment`), so a door shut on one storey is no wall on another.
/// A window is not here: its wall's span is solid to the walk without it.
///
/// A door a hand is opening (`swings`, `EngineState::door_swing`; rung 2b's follow-up) stops being a
/// wall once it moves: it swings away from whoever opened it, at the push's pace, and its closed
/// panel's segment is not where the panel is.
pub(crate) fn shut_door_segments<'a>(
    panels: &'a [(humanity_ship::door_panels::PanelPlacement, f32)],
    locks: &'a [Vec<humanity_ship::lock_types::LockState>],
    swings: &'a [humanity_systems::door_anim::Swing],
) -> impl Iterator<Item = humanity_ship::wall_collision::WallSegment> + 'a {
    panels.iter().enumerate().filter_map(move |(i, (p, open))| {
        let locked = crate::engine::home_meshes::door_locked_now(p, locks.get(i));
        let pushed = swings.get(i).is_some_and(|s| s.by_hand) && *open > 0.02;
        // A neighbour's door that somebody else opens is no way in for this player.
        if p.is_window || ((*open >= 0.5 || pushed) && !locked && !p.others_only) {
            return None;
        }
        Some(humanity_ship::wall_collision::door_panel_segment(p.center, p.rotation, p.size))
    })
}

/// Once a frame, before the walk (lib.rs): the home's doors shut now (`shut_door_segments`) into
/// `EngineState::shut_doors`, the one list the walk's sweep and the hand's reach (`reach_blockers`:
/// E at a built piece, F's take-down) both read, so a door that stops the body stops the hand.
pub(crate) fn refresh_shut_doors(state: &mut EngineState) {
    let mut shut = std::mem::take(&mut state.shut_doors);
    shut.clear();
    shut.extend(shut_door_segments(&state.door_panels, &state.door_locks, &state.door_swing));
    state.shut_doors = shut;
}

/// What E does at a home machine instead of opening its card (first-hour audit F5,
/// 2026-10-04): what its def `provides`, read the way a built piece's blueprint is read, so
/// the home's own bed (`provides: Some("rest")` in data/machines/home.ron) sleeps you exactly
/// as a bed you built does. Only sleeping acts at a machine: a machine's storage is used
/// through its card, so any other use leaves E opening the card. Which machines carry it is
/// data, so a bunk or a hammock in a home is a data edit.
///
/// A RESPAWNER is the second (2026-11-21, docs/design/game-setting-and-intro.md 5.6): its
/// `provides: Some("respawn")` makes E choose it as the place you wake after a death
/// (`use_machine`, engine/wake.rs `choose_here`).
///
/// A MIRROR is the third (operator, 2026-12-29: "Can we just reuse the mirror at the player home and put it on a
/// wall out there?"): its `provides: Some("look")` makes E open Edit look on the spot, in whatever room it hangs,
/// so the one on the town square's wall works as the bedroom's does.
pub(crate) fn machine_use(def: &humanity_ship::machines::MachineDef) -> Option<uses::StructureUse> {
    def.provides
        .as_deref()
        .and_then(uses::StructureUse::from_provides)
        .filter(|u| matches!(u, uses::StructureUse::Sleep | uses::StructureUse::Wake | uses::StructureUse::Look))
}

/// The E press at the home machine the player looks at, when it is one that is used (the
/// home's bed): true when it was, so the E chain in lib.rs goes no further. False for every
/// other machine, whose card E opens.
pub(crate) fn use_machine(state: &mut EngineState) -> bool {
    let Some(label) = state.gui_state.homes.targeted_machine.and_then(|t| state.gui_state.build.machine_labels.get(t)) else {
        return false;
    };
    // A respawner: E makes it where you wake (game-setting-and-intro.md 5.6, rung 2).
    if label.on_use == Some(uses::StructureUse::Wake) {
        let id = label.machine_id.clone();
        crate::engine::wake::choose_here(state, &id);
        return true;
    }
    // A mirror: Edit look, with the figure where the player stands.
    if label.on_use == Some(uses::StructureUse::Look) {
        crate::native_app::open_showroom(state, 1);
        return true;
    }
    use_machine_label(&state.data_store, label)
}

/// `use_machine` for one machine's label: a machine that is slept in asks for the night in
/// it, by the name its label shows, through the request a built bed makes
/// (`systems::sleep::request`), so everything after is the built bed's (the clock runs fast
/// through the night, the shared world refuses it).
pub(crate) fn use_machine_label(data: &humanity_core::hot_reload::data_store::DataStore, label: &crate::gui::MachineLabel) -> bool {
    match label.on_use {
        Some(uses::StructureUse::Sleep) => {
            humanity_systems::sleep::request(data, &label.name);
            true
        }
        _ => false,
    }
}

/// The E press on a built structure. A bed: lie down and sleep the night
/// (`systems::sleep`). A chest: open the Avatar page, where it is a
/// container like any other. Returns false when the crosshair prompt is
/// empty, so the E chain carries on to what comes after.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    if state.gui_state.build.structure_prompt.is_empty() {
        return false;
    }
    let Some((e, u, name)) = target(state) else { return false };
    match u {
        // A door in a wall (2026-09-28): open it if shut, shut it if open.
        // The open one swings a quarter turn out of the gap and stops blocking
        // (`doorway::parts`, `build_place::built_piece_segments`).
        uses::StructureUse::Door => {
            let world = &mut state.game_world.world;
            // The same sounds the home's own doors make (home_meshes.rs); the
            // player pressing E is at the door, so no earshot test is needed.
            if world.get::<&DoorOpen>(e).is_ok() {
                let _ = world.remove_one::<DoorOpen>(e);
                state.pending_sfx.push(("sfx.door_close", "audio/sfx/door_close.ogg"));
            } else {
                let _ = world.insert_one(e, DoorOpen);
                state.pending_sfx.push(("sfx.door_open", "audio/sfx/door_open.ogg"));
            }
        }
        uses::StructureUse::Sleep => humanity_systems::sleep::request(&state.data_store, &name),
        // Only a machine is a respawner (engine/wake.rs), never a built piece, so nothing here.
        uses::StructureUse::Wake => {}
        // Only a machine is a mirror (`use_machine`).
        uses::StructureUse::Look => {}
        // A fire (BUG-153): put a log from the pack on it, or say why not.
        uses::StructureUse::Tend => {
            let msg = humanity_systems::construction::fires::add_fuel(
                &mut state.game_world.world,
                state.data_store.get::<BlueprintRegistry>("blueprint_registry"),
                state.data_store.get::<humanity_systems::inventory::ItemRegistry>("item_registry"),
                e,
            );
            state.gui_state.shell.pending_notices.push(msg);
        }
        uses::StructureUse::Store => {
            // Your home's Storage, in Your things: the home's rooms, containers and built chests
            // (on Avatar until 2026-12-20, top-menu-and-game-pages.md section 10).
            state.gui_state.go_your_home_at("things/storage", crate::gui::How::Beside);
            // Opening a page mid-walk swallows the key releases: clear held
            // movement in both movers, as the NPC talk card does.
            state.controller.stop_movement();
            state.data_store.insert("input_state", humanity_core::input::InputState::default());
            state.gui_state.shell.pending_toasts.push((
                humanity_core::i18n::tf("your_home.store_opened", &[("name", &name)]),
                crate::gui::ToastKind::Info,
            ));
        }
    }
    state.gui_state.build.structure_prompt.clear();
    true
}
