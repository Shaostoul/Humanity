//! WHAT A COLUMN OF HOMES COSTS, STEP BY STEP (2026-12-23, ship-generator.md section 11.3, F4). Each step a game or a
//! server takes on the ship's places, timed with 2 to all 252 columns open. Says, holds nothing.
use crate::home_cells::Homes;
use crate::machines::MachineHome;
use crate::ring_plots::{cell_designs, of_plan, world_plan, HomePod, SharedPlaces, PLOT_KIND as KIND};
use crate::ship_structure::{HomeDesign, ShipPlots};
use std::time::Instant;

#[test]
fn column_costs() {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let (plan, rules, _) = world_plan(&data).expect("the world ship");
    let design = HomeDesign::built_in(KIND).expect("the homestead");
    let shared = SharedPlaces::load(&data).expect("shared places");
    let pod = HomePod::load(&data).expect("home pod");
    let mut household = MachineHome::load(&data.join("machines/home_cell.ron")).expect("home_cell.ron loads");
    let types = crate::room_types::RoomTypeRegistry::load(&data);
    let hangars = crate::finds::hangars(&data).expect("hangars");
    let base = Homes::load(&data).expect("homes.ron");
    for n in [2_i64, 12, 48, 128, 256] {
        let mut said: Vec<(String, f64)> = Vec::new();
        macro_rules! step {
            ($name:expr, $e:expr) => {{
                let t = Instant::now();
                let out = $e;
                said.push(($name.to_string(), t.elapsed().as_secs_f64() * 1000.0));
                out
            }};
        }
        let open = Homes { columns: (0..n / 2).flat_map(|c| [c, -1 - c]).collect(), ..base.clone() };
        let file = step!("of_plan", of_plan(&plan, &rules.rules, design.door, &shared, &open, &pod, &cell_designs(&rules.rules)).expect("the ship"));
        let _ = step!("ship_hash", file.ship_hash());
        let plots = step!("server's plots", ShipPlots::of_ship(&file));
        let _ = step!("server's build frames", crate::build_frames::BuildFrames::of_ship(&file));
        household.ship_part.centres = file.zones.iter().map(|z| (crate::ring_plots::centre_of(&z.id), z)).filter(|((_, at), _)| !at.is_empty()).map(|((p, _), z)| (p.to_string(), z.id.clone())).collect();
        let copies = household.ship_part.centres.len();
        let all = step!("every machine", household.all_instances());
        let _ = step!("machines placed", household.placements(&Default::default(), Some(&file.zone_rects())).len());
        let tracks = step!("tram tracks x 1000", (0..1000).map(|_| std::hint::black_box(file.tram_tracks()).len()).sum::<usize>());
        println!("CENTRES {n}: {copies} places of further centres, {} machines, {} tram lines, {tracks}", all.len(), file.trams.len());
        let copy = step!("clone", file.clone());
        let ship = step!("assemble", copy.assemble(design.clone(), "r0-32-0").expect("a home on it"));
        step!("validate again", ship.validate().expect("valid"));
        let view = step!("neighbour_view", crate::neighbours::neighbour_view(&ship));
        let m = step!("meshes_in_two", ship.meshes_in_two(None));
        let _ = step!("walls", crate::wall_collision::ship_wall_segments(&ship));
        let _ = step!("sight walls", crate::wall_collision::ship_sight_segments(&ship));
        let _ = step!("everyone's walls", crate::wall_collision::everyones_walls(&ship));
        let _ = step!("doors", crate::door_panels::ship_panel_placements(&ship));
        let _ = step!("air_spaces", ship.air_spaces());
        let _ = step!("lifts", crate::lifts::lifts(&ship));
        let _ = step!("levels", crate::levels::ship_levels(&ship));
        let _ = step!("zone_rects", ship.zone_rects());
        let _ = step!("transit_links", ship.transit_links());
        let _ = step!("world_bounds", ship.world_bounds());
        let _ = step!("home_design", ship.home_design());
        let _ = step!("ship_file", ship.ship_file());
        let _ = step!("standing_neighbours", ship.standing_neighbours().len());
        let _ = step!("crowd floor", crate::crowd_nav::floor::floor_rects(&ship, 0.0));
        let _ = step!("solid slabs", crate::sight::ship_solid_slabs(&ship).count());
        let _ = step!("solid pieces", crate::sight::ship_solid_pieces(&ship).count());
        let _ = step!("respawners", crate::respawners::respawners_in(&ship, &household).len());
        let _ = step!("door_points", crate::door_points::door_points(&ship));
        let rooms = step!("room bounds", types.room_bounds(&m.own.room_info));
        let (things, prints) = step!("things", crate::finds::things_of(&household, &ship));
        let list = step!("finds", crate::finds::finds(&crate::finds::FindInputs { ship: &ship, rooms: &rooms, things: &things, hangars: &hangars }));
        let _ = step!("a search", crate::finds::search(&list, "commons", None, 20).len());
        let ways = step!("ways", crate::route::Ways::build(&ship, &prints, &[]).0);
        let far = ways.places.iter().position(|p| p.id == "zone:street-20").expect("street 20");
        let walk = step!("a walk to street 20", ways.route(0, crate::route::Goal::Place(far)));
        println!("COLUMN COSTS {n}: {} ways, {} nodes, the walk {:?} m", ways.edges.len(), ways.nodes.len(), walk.map(|r| r.length_m));
        let index = step!("index", crate::zone_finder::ZoneIndex::of(&ship).with_rooms(&rooms));
        step!("asked 1000 times where a foot stands", (0..1000).map(|i| index.on(&ship).over(i as f32 * 2.0, 20.0).count()).sum::<usize>());
        step!("the list asked 1000 times", (0..1000).map(|i| crate::zone_finder::Zones::from(&ship).over(i as f32 * 2.0, 20.0).count()).sum::<usize>());
        let text = step!("written", ron::ser::to_string(&file).expect("written").len());
        let total: f64 = said.iter().map(|s| s.1).sum();
        println!("COLUMN COSTS {n}: {} homes, {} rooms, {} finds, {} places to walk between, {} KB, {} standing; all steps {total:.0} ms", plots.plots.len(), ship.zones.len(), list.len(), ways.places.len(), text / 1000, view.neighbours.len());
        said.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (name, ms) in &said {
            println!("  STEP {n} {ms:9.2} ms  {name}");
        }
    }
}
