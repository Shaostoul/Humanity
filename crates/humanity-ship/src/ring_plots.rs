//! THE WORLD SHIP'S PLACES (the ship generator's goal 3, 2026-12-18; docs/design/ship-generator.md
//! section 9): where homes and the shared places stand on the generated world ship, read from its
//! first ring's grid. It replaced the seed ship's file (data/blueprints/ship_structure.ron,
//! mothership-1, deleted on the operator's yes of 2026-12-18, "Yes, delete them"): the world's
//! `ShipStructure` is made here, on the game and the relay alike, from data/ship/drums.ron's
//! `world_ship`, the generator's data and data/ship/shared_places.ron, so both hold the same places
//! with nothing written down twice.
//!
//! WHERE THE SHIP STANDS. The world ship stands so that its first plot's corner (p1's, the
//! default plot) is at drums.ron's `home_at`, the world's origin: home-local metres on p1 are world
//! metres, as on the seed ship, and every position near the home is as fine as f32 gets (the
//! planet-scale rule in docs/ai/renderer.md). `frame` says where that puts the ring; the zone view
//! draws the ship there.
//!
//! THE GRID ROUND THE FLOOR. Cross path k is centred `k` blocks round from the floor's lowest
//! point, the first straight down, as the spoke lifts are
//! (`RingGrid::cell_s`); so column 0 starts half a cross path round from the lowest point.
//!
//! WHICH CELLS. One cell is one home (home-grid.md section 1: "one person, one plot, one lift").
//! Everything stands in column 0 (column 0 and 1 for a shared place two cells round), in the row
//! pairs nearest halfway along the ring: cells along the axis at the same place round the floor
//! stand at the same height, so every home is level with its neighbours, and column 0 is where the
//! floor curves least. A home takes the even row of its pair, whose round path runs along its fore
//! side, so every front door faces its street the same way and the one design fits every plot
//! without turning. The odd rows (back to back with these, their paths aft) and the cells further
//! round wait for a mirrored design and for walking a curved floor.
//!
//! THE FLOOR CURVES. Across a cell's 34 m round, the ring's floor rises `r (1 - cos(s / r))`: 9 cm at
//! colony_1m's column 0's far edge. A zone is flat, so each stands on the path's top at its far edge
//! round, the highest point under it, and its near edge floats that much over the grass (32 cm
//! under a shared place two cells round).
//!
//! THE WAYS. Each pair's street is its round path, from column 0's start to the end of what stands
//! in that pair; a front walk `VERGE_M` long (a plot's door corridor, a shared place's corridor)
//! joins each door to it. The SPINE is the cross path at the floor's lowest point, running the
//! whole row of pairs along the axis: every street starts at its edge, so a person walks from any
//! door to any other along streets and the spine. A shared place's street stands at the place's own
//! height, a step of at most a few centimetres up from the spine.
//!
//! Nothing here is stored or cached: the places are made again from the files each time the ship
//! is read (the world's load, the relay's start).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::drums::Drums;
use crate::home_structure::HomeStructure;
use crate::ship_gen::{self, GenData, GenRules, ShipPlan};
use crate::ship_structure::{HomeDesign, Plot, PlotDoor, ShipCorridor, ShipStructure, ShipZone};

/// The kind of home a plot here takes (`Plot::kind`, the design file `data/homes/<kind>.ron`).
pub const PLOT_KIND: &str = "homestead";

/// The shared places' file, relative to the data dir.
pub const SHARED_PLACES_FILE: &str = "ship/shared_places.ron";

/// How many plots: as many as the seed ship had homesteads (twelve), so a server holds as many
/// homes as before.
const PLOTS: u64 = 12;

/// The front walk between a street and a door, metres along the axis: the door's corridor.
const VERGE_M: f32 = 1.0;

/// How tall a street's or the spine's box is, metres (their walls stand nowhere: `open_shell` all
/// round).
const WAY_HEIGHT_M: f32 = 3.0;

/// How tall a plot's box is, metres: room over the design's 5 m greenhouses.
const PLOT_HEIGHT_M: f32 = 6.0;

/// The street zones' purpose (the seed ship's First Street's).
const STREET_PURPOSE: &str = "street";

/// The spine's zone id.
pub const SPINE_ID: &str = "spine";

/// data/ship/shared_places.ron: the seed ship's shared places, each on cells of the ring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPlaces {
    pub places: Vec<SharedPlace>,
}

/// One shared place: a zone (its `origin` is ignored: the place stands at its cells) and its pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPlace {
    /// Its row pair, counted from the pair nearest halfway along the ring (0), aft positive.
    pub pair: i64,
    /// Where its corridor comes in through its fore wall (the body's x = 0, facing the street):
    /// metres round from the body's z = 0.
    pub door: f32,
    pub zone: ShipZone,
}

impl SharedPlaces {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(SHARED_PLACES_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        ron::from_str(&text).map_err(|e| format!("{SHARED_PLACES_FILE}: {e}"))
    }
}

/// The world ship's places, read from `data_dir`: the ship drums.ron names, planned by the
/// generator, its first ring's cells holding the shared places and plots of kind `PLOT_KIND` whose
/// doors meet that design's door point. Err says why there is no ship (a file that does not load,
/// a world ship with no ring, a place that does not fit).
pub fn world_ship(data_dir: &Path) -> Result<ShipStructure, String> {
    let drums = Drums::load(data_dir)?;
    let data = GenData::load(data_dir)?;
    let order = &data
        .orders
        .iter()
        .find(|(id, _)| *id == drums.world_ship)
        .ok_or_else(|| format!("data/ship/drums.ron names world ship '{}', which has no order in data/{}/", drums.world_ship, ship_gen::ORDERS_DIR))?
        .1;
    let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
    // The SHIPPED design's door, never this computer's own home's (data/homes/), so every computer and
    // the relay make the same plots, and the same ship hash.
    let design = HomeDesign::built_in(PLOT_KIND).ok_or_else(|| format!("no {PLOT_KIND} home design is built in"))?;
    let shared = SharedPlaces::load(data_dir)?;
    of_plan(&plan, &drums, &data.rules, design.door, &shared)
}

/// The places on `plan`'s first ring, standing where drums.ron puts the ship (its first plot's
/// corner at `home_at`): `shared`'s places on their pairs, PLOTS plots on the pairs nearest halfway
/// that are left (p1 the nearest), each plot door meeting the design door point `door` (home-local
/// x, z: on the design's x = 0 wall, which faces the street), the streets and the spine.
pub fn of_plan(plan: &ShipPlan, drums: &Drums, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces) -> Result<ShipStructure, String> {
    let mut ship = layout(plan, Drums::ring_at_origin(plan), rules, door, shared)?;
    // Move everything by the same step so p1's corner lands on home_at exactly (in f32: p1's own
    // numbers minus themselves are 0), the step `frame` moves the drawn ship by.
    let o = ship.plots.first().map(|p| p.origin).ok_or_else(|| format!("the world ship '{}' has no plot", plan.order_id))?;
    let h = (drums.home_at.0 as f32, drums.home_at.1 as f32, drums.home_at.2 as f32);
    let mv = |v: (f32, f32, f32)| (v.0 - o.0 + h.0, v.1 - o.1 + h.1, v.2 - o.2 + h.2);
    let mv_z = |z: f32| z - o.2 + h.2;
    for z in &mut ship.zones {
        z.origin = mv(z.origin);
    }
    for c in &mut ship.corridors {
        c.lat = mv_z(c.lat);
    }
    for p in &mut ship.plots {
        p.origin = mv(p.origin);
        p.door.lat = mv_z(p.door.lat);
    }
    ship.validate()?;
    Ok(ship)
}

/// Where `plan`'s ring frame stands in the world (world = ring + this) when its first plot's corner
/// is at drums.ron's `home_at`: the frame the zone view draws the ship in, the same step `of_plan`
/// moves the places by.
pub fn frame(plan: &ShipPlan, drums: &Drums, rules: &GenRules, shared: &SharedPlaces) -> Result<glam::DVec3, String> {
    let at = Drums::ring_at_origin(plan);
    let ship = layout(plan, at, rules, (0.0, 0.0), shared)?;
    let o = ship.plots.first().map(|p| p.origin).ok_or_else(|| format!("the world ship '{}' has no plot", plan.order_id))?;
    let (hx, hy, hz) = drums.home_at;
    Ok(at + glam::DVec3::new(hx - f64::from(o.0), hy - f64::from(o.1), hz - f64::from(o.2)))
}

/// The places on `plan`'s first ring with its ring frame at `at` (world = ring + at), not yet
/// checked (`of_plan` checks them where they stand).
fn layout(plan: &ShipPlan, at: glam::DVec3, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces) -> Result<ShipStructure, String> {
    let ring = plan.rings.first().ok_or_else(|| format!("the world ship '{}' has no ring to put homes on", plan.order_id))?;
    let g = &ring.grid;
    if g.rows < 2 || g.cells_around == 0 {
        return Err(format!("the world ship '{}' has no cells on its first ring", plan.order_id));
    }
    let grid = &rules.grid;
    let r = ring.radius_m;
    let path = grid.path_min_m as f32;
    let (along, around) = (grid.cell_along_m as f32, grid.cell_around_m as f32);
    // Round the floor: the lowest point's z, column 0's start, and the height of the path's top at
    // `s` metres round from the lowest point.
    let z_low = at.z;
    let z0 = (z_low + g.cell_s(0)) as f32;
    let top_at = |s: f64| (at.y - r + ship_gen::PATH_DEPTH_M + (r - r * det_math::cos(s / r))) as f32;
    let cols_y = |cols: u64| top_at(g.cell_s(0) + cols as f64 * grid.cell_around_m);
    let y_home = cols_y(1);
    // The pair nearest halfway along.
    let middle = (ring.x1 - ring.x0) / 2.0;
    let pairs = g.rows / 2;
    let mid_pair = (0..pairs)
        .min_by(|&a, &b| {
            let da = (g.row_x(rules, a * 2) + grid.cell_along_m - middle).abs();
            let db = (g.row_x(rules, b * 2) + grid.cell_along_m - middle).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0) as i64;
    let pair_at = |offset: i64| -> Result<u64, String> {
        let p = mid_pair + offset;
        if p < 0 || p >= pairs as i64 {
            return Err(format!("pair {offset} from the middle is off the ring's {pairs} pairs"));
        }
        Ok(p as u64)
    };
    // The fore edge of a pair's even row, ship x.
    let row_x = |pair: u64| (at.x + ring.x0 + g.row_x(rules, pair * 2)) as f32;

    let mut zones: Vec<ShipZone> = Vec::new();
    let mut corridors: Vec<ShipCorridor> = Vec::new();
    let mut plots: Vec<Plot> = Vec::new();
    let mut used: Vec<u64> = Vec::new();
    // A pair's street: its round path from column 0's start, `len` round, at height `y`.
    let street = |pair: u64, y: f32, len: f32| -> Result<ShipZone, String> {
        Ok(ShipZone {
            id: format!("street-{pair}"),
            // The words a person reads are the key `ship_zones.street_n` (`room_types::zone_words`);
            // this is the server's and the build editor's.
            label: format!("Street {}", pair + 1),
            purpose: STREET_PURPOSE.to_string(),
            origin: (row_x(pair) - path, y, z0),
            body: open_body(path - VERGE_M, len, WAY_HEIGHT_M)?,
        })
    };

    // The shared places, each on its pair, two rows along and as many cells round as it needs.
    for place in &shared.places {
        let pair = pair_at(place.pair)?;
        if used.contains(&pair) {
            return Err(format!("{SHARED_PLACES_FILE}: two places on pair {}", place.pair));
        }
        let b = &place.zone.body;
        if b.width > 2.0 * along + 1e-3 {
            return Err(format!("{SHARED_PLACES_FILE}: {} is {} m along, more than a pair's two rows ({} m)", place.zone.id, b.width, 2.0 * along));
        }
        let cols = (b.depth / around - 1e-3).ceil().max(1.0) as u64;
        if cols > grid.block_cells as u64 {
            return Err(format!("{SHARED_PLACES_FILE}: {} is {} m round, more than a block", place.zone.id, b.depth));
        }
        let y = cols_y(cols);
        let mut zone = place.zone.clone();
        zone.origin = (row_x(pair), y, z0);
        let st = street(pair, y, cols as f32 * around)?;
        corridors.push(ShipCorridor {
            from_zone: st.id.clone(),
            to_zone: zone.id.clone(),
            lat: z0 + place.door,
            width: crate::ship_structure::default_corridor_width(),
            door_width: crate::ship_structure::default_corridor_door_width(),
            door_height: crate::ship_structure::default_corridor_door_height(),
            glass_top: true,
        });
        zones.push(st);
        zones.push(zone);
        used.push(pair);
    }

    // The plots, on the pairs nearest halfway that are left: p1 the nearest (fore first on a tie).
    let mut offsets: Vec<i64> = (-(pairs as i64)..pairs as i64).filter(|o| pair_at(*o).is_ok() && !used.contains(&((mid_pair + o) as u64))).collect();
    offsets.sort_by_key(|o| (o.abs(), *o));
    offsets.truncate(PLOTS as usize);
    for (i, offset) in offsets.iter().enumerate() {
        let pair = pair_at(*offset)?;
        let st = street(pair, y_home, around)?;
        plots.push(Plot {
            id: format!("p{}", i + 1),
            parent: None,
            kind: PLOT_KIND.to_string(),
            origin: (row_x(pair), y_home, z0),
            size: (along, PLOT_HEIGHT_M, around),
            door: PlotDoor {
                zone: st.id.clone(),
                lat: z0 + door.1,
                width: crate::ship_structure::default_corridor_width(),
                door_width: crate::ship_structure::default_corridor_door_width(),
                door_height: crate::ship_structure::default_corridor_door_height(),
                glass_top: true,
            },
            neighbourhood: String::new(),
        });
        zones.push(st);
        used.push(pair);
    }

    // The spine: the cross path at the lowest point, from the first street's fore edge to the last
    // pair's aft row's end, its round edge where the streets start.
    let (lo, hi) = (*used.iter().min().unwrap_or(&0), *used.iter().max().unwrap_or(&0));
    let x_lo = row_x(lo) - path;
    let x_hi = row_x(hi) + 2.0 * along;
    let width = (g.cell_s(0) * 2.0) as f32;
    zones.push(ShipZone {
        id: SPINE_ID.to_string(),
        // The words: the key `ship_zones.spine`.
        label: "Main Street".to_string(),
        purpose: STREET_PURPOSE.to_string(),
        origin: (x_lo, y_home, z0 - width),
        body: open_body(x_hi - x_lo, width, WAY_HEIGHT_M)?,
    });

    // The shared places first, so a guest arrives in the first one's spawn (the Commons, as before).
    zones.sort_by_key(|z| match z.purpose.as_str() {
        STREET_PURPOSE => 1,
        _ => 0,
    });
    let default_plot = plots.first().map(|p| p.id.clone());
    Ok(ShipStructure { zones, corridors, plots, default_plot, districts: Vec::new(), id: plan.order_id.clone(), home: None, open: Default::default() })
}

/// The files `world_ship` reads, under the data dir: the world ship's, the generator's, the shared
/// places' and every order (the home design aside). A test that runs on a data folder of its own
/// copies them there with `copy_world_ship_files`.
pub fn world_ship_files(data_dir: &Path) -> Vec<String> {
    let mut files: Vec<String> = [crate::drums::DRUMS_FILE, ship_gen::RULES_FILE, ship_gen::ZONE_KINDS_FILE, ship_gen::SPACE_PROGRAM_FILE, SHARED_PLACES_FILE]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Ok(rd) = std::fs::read_dir(data_dir.join(ship_gen::ORDERS_DIR)) {
        let mut orders: Vec<String> = rd.flatten().filter_map(|e| e.file_name().to_str().filter(|n| n.ends_with(".ron")).map(|n| format!("{}/{n}", ship_gen::ORDERS_DIR))).collect();
        orders.sort();
        files.extend(orders);
    }
    files
}

/// Copy `world_ship_files` from the data dir `from` to `to`, folders made as needed.
pub fn copy_world_ship_files(from: &Path, to: &Path) -> std::io::Result<()> {
    for rel in world_ship_files(from) {
        let dst = to.join(&rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from.join(&rel), &dst)?;
    }
    Ok(())
}

/// A floor `width` along the axis by `depth` round, `height` tall, its edges open.
/// The number a person reads for a street of the ring, from its id: `street-{pair}` is Street
/// pair + 1, counted from the ring's fore end like a house number (`room_types::zone_words`). None
/// for every other zone.
pub fn street_number(id: &str) -> Option<u64> {
    id.strip_prefix("street-")?.parse::<u64>().ok().map(|pair| pair + 1)
}

fn open_body(width: f32, depth: f32, height: f32) -> Result<HomeStructure, String> {
    let (w, d) = (width, depth);
    let text = format!(
        "(width: {w}, depth: {d}, height: {height}, open_shell: [\
         (a: (0.0, 0.0), b: ({w}, 0.0)), (a: ({w}, 0.0), b: ({w}, {d})), \
         (a: ({w}, {d}), b: (0.0, {d})), (a: (0.0, {d}), b: (0.0, 0.0))])"
    );
    ron::from_str(&text).map_err(|e| format!("a way's body: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The world ship has its places: PLOTS plots, each one cell, level with each other, p1 the
    /// default, the homestead going on every one; and every shared place of the file, by its id.
    #[test]
    fn ring_plots_hold_a_homestead_on_every_cell() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        assert_eq!(ship.plots.len(), PLOTS as usize);
        let y = ship.plots[0].origin.1;
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        for p in &ship.plots {
            assert_eq!(p.kind, PLOT_KIND);
            assert!((p.origin.1 - y).abs() < 1e-4, "plot {} stands level with the rest", p.id);
            let assembled = ship.clone().assemble(design.clone(), &p.id);
            assert!(assembled.is_ok(), "the homestead goes on plot {}: {:?}", p.id, assembled.err());
        }
        assert_eq!(ship.default_plot.as_deref(), Some("p1"));
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        for place in &shared.places {
            assert!(ship.zones.iter().any(|z| z.id == place.zone.id), "{} stands on the ring", place.zone.id);
        }
        assert_eq!(ship.zones.first().map(|z| z.id.as_str()), shared.places.first().map(|p| p.zone.id.as_str()), "a guest arrives in the first shared place");
    }

    /// Everything stands on the floor: each zone's near edge over the path's top at its far edge
    /// round, by no more than the floor rises across what it covers, and never under it.
    #[test]
    fn ring_plots_stand_on_the_floor() {
        let drums = Drums::load(&data_dir()).expect("drums.ron");
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
        let at = frame(&plan, &drums, &data.rules, &SharedPlaces::load(&data_dir()).expect("shared_places.ron")).expect("the frame");
        // The floor's lowest line, where the ring frame's axis stands its radius over it.
        let path_top = (at.y - plan.rings[0].radius_m) as f32 + ship_gen::PATH_DEPTH_M as f32;
        for p in &ship.plots {
            let over = p.origin.1 - path_top;
            assert!(over >= 0.0 && over < 0.12, "plot {} floats {over} m over the path at the lowest point", p.id);
        }
        for z in &ship.zones {
            let over = z.origin.1 - path_top;
            assert!(over >= 0.0 && over < 0.4, "{} floats {over} m over the path at the lowest point", z.id);
        }
    }

    /// The streets meet the spine: each starts on the spine's round edge and lies within its run
    /// along the axis, so every door is a walk from every other.
    #[test]
    fn every_street_meets_the_spine() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let spine = ship.zones.iter().find(|z| z.id == SPINE_ID).expect("the spine");
        let spine_edge = spine.origin.2 + spine.body.depth;
        let (x0, x1) = (spine.origin.0, spine.origin.0 + spine.body.width);
        let streets: Vec<_> = ship.zones.iter().filter(|z| z.id.starts_with("street-")).collect();
        assert!(streets.len() >= PLOTS as usize);
        for s in streets {
            assert!((s.origin.2 - spine_edge).abs() < 1e-3, "{} starts at the spine's edge", s.id);
            assert!(s.origin.0 >= x0 - 1e-3 && s.origin.0 + s.body.width <= x1 + 1e-3, "{} lies along the spine", s.id);
            assert!((s.origin.1 - spine.origin.1).abs() < 0.3, "{} is a step of {} m from the spine", s.id, s.origin.1 - spine.origin.1);
        }
    }
}
