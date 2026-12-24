//! THE WORLD SHIP'S PLACES (the ship generator's goal 3, 2026-12-18; docs/design/ship-generator.md
//! section 9): where homes and the shared places stand on the generated world ship, read from its
//! first ring's grid. It replaced the seed ship's file (data/blueprints/ship_structure.ron,
//! mothership-1, deleted on the operator's yes of 2026-12-18, "Yes, delete them"): the world's
//! `ShipStructure` is made here, on the game and the relay alike, from data/ship/drums.ron's
//! `world_ship`, the generator's data and data/ship/shared_places.ron, so both hold the same places
//! with nothing written down twice.
//!
//! WHERE THE SHIP STANDS. The world ship stands so that its first plot's corner (the open home nearest the
//! ring's middle, `r0-32-0` on the steel ship, the default plot) is at drums.ron's `home_at`, the world's
//! origin: home-local metres there are world metres, and every position near it is as fine as f32 gets (the
//! planet-scale rule in docs/ai/renderer.md). `frame` says where that puts the ring; the zone view
//! draws the ship there.
//!
//! THE GRID ROUND THE FLOOR. Cross path k is centred `k` blocks round from the floor's lowest
//! point, the first straight down, as the spoke lifts are
//! (`RingGrid::cell_s`); so column 0 starts half a cross path round from the lowest point.
//!
//! WHICH CELLS. One cell is one home (home-grid.md section 1: "one person, one plot, one lift").
//! The columns people can live in are data/ship/homes.ron's (home_cells.rs): the two beside Main Street,
//! column 0 and the last one, whose far edges are as far from the floor's lowest point, so every home stands
//! level with the rest and with Main Street, all the way along the ring. A shared place stands from column 0
//! on its pair's two rows, and there is no home there. A home takes the even row of its pair, whose round path runs along its fore
//! side, so every front door faces its street the same way and the one design fits every plot
//! without turning. The odd rows (back to back with these, their paths aft) wait for a home turned
//! round, and the columns further round for walking a curved floor (ship-generator.md section 11). A
//! cell the grid shares (`RingGrid::cell_kind`) holds no home.
//!
//! THE PARKS AND COMMONS ACROSS MAIN STREET (home-grid.md rung 9, 2026-12-20: "Might as well make
//! the greenery area actually have plants."). Where the grid puts a shared cell whose kind names a
//! design (gen_rules.ron's `shared_cells`, `design`) in the last column round, across the spine
//! from column 0, it stands as a plot of that design's kind: its far edge is
//! as far from the lowest point as column 0's, so it stands at the homes' height. Its design's door
//! is on its wall facing Main Street and its front walk crosses the spine's verge. Nobody claims
//! one (no start offers its kind, data/homes/starts.ron). The neighbours' view
//! draws it as it draws the homes, its design and its garden.
//!
//! THE FLOOR CURVES. Across a plot's 55 m round, the ring's floor rises `r (1 - cos(s / r))`: 76 cm
//! at the steel ship's column 0's far edge (9 cm on the 1,000,000 module's 34 m cells before
//! 2026-12-19). A zone is flat, so each stands on the path's top at its far edge round, the highest
//! point under it, and its near edge floats that much over the grass.
//!
//! THE WAYS. Each pair's street is its round path, from column 0's start to the end of what stands
//! in that pair, and on the spine's other side a second part (`street-17-part-2`) past the home there; a front walk `VERGE_M` long (a plot's door corridor, a shared place's corridor)
//! joins each door to it. The SPINE is the cross path at the floor's lowest point, running
//! along the axis past every home: every street starts at its edge, so a person walks from any
//! door to any other along streets and the spine. A shared place's street stands at the place's own
//! height, a step of at most a few centimetres up from the spine.
//!
//! Nothing here is stored or cached: the places are made again from the files each time the ship
//! is read (the world's load, the relay's start).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::drums::Drums;
use crate::home_cells::{Homes, PlotKey, RingMap};
use crate::home_structure::HomeStructure;
use crate::ship_gen::{self, GenData, GenRules, ShipPlan};
use crate::ship_structure::{HomeDesign, Plot, PlotDoor, ShipCorridor, ShipStructure, ShipZone};
use crate::tram::{TramLine, TramStop};

/// The home pod's file (`HomePod`), relative to the data dir.
pub const HOME_POD_FILE: &str = "ship/home_pod.ron";

/// The town square: a zone of the town centre's (data/ship/shared_places.ron).
const SQUARE_ID: &str = "town-square";

/// What a pod zone is (`ShipZone::purpose`).
const POD_PURPOSE: &str = "home_pod";

/// THE HOME POD (2026-12-18, docs/design/home-grid.md section 3): the room at the foot of every
/// cell's core on the underside's floor, where the cell's machines and stores stand and its lift
/// lands. Every home's plot has the same one (`ShipStructure::pod`), and a game builds its own
/// (zone `pod_zone_id`, `ShipStructure::assemble`), which the household furnishes (its rows name
/// `HOME_POD_ZONE_ID`): nobody gets into another's, whose lift goes nowhere without their home over it. Read
/// from data/ship/home_pod.ron.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomePod {
    /// Where the pod's corner stands from its plot's corner, metres (y: 18 m down).
    pub at: (f32, f32, f32),
    pub body: HomeStructure,
}

impl HomePod {
    /// The pod under `plot`.
    pub fn under(&self, plot: &Plot) -> ShipZone {
        let (o, at) = (plot.origin, self.at);
        ShipZone {
            id: pod_zone_id(&plot.id),
            // The words a person reads are the key `ship_zones.home_pod` (`room_types::zone_words`).
            label: "Home pod".to_string(),
            purpose: POD_PURPOSE.to_string(),
            origin: (o.0 + at.0, o.1 + at.1, o.2 + at.2),
            body: self.body.clone(),
        }
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(HOME_POD_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        ron::from_str(&text).map_err(|e| format!("{HOME_POD_FILE}: {e}"))
    }
}

/// The id of the pod under plot `plot`: `pod-<plot>`.
pub fn pod_zone_id(plot: &str) -> String {
    format!("pod-{plot}")
}

/// The plot a pod zone stands under, from its id (`pod_zone_id`); None for every other zone.
pub fn pod_plot(id: &str) -> Option<&str> {
    id.strip_prefix("pod-")
}

/// The shared cell kind and row of a park's or a commons' plot, from its id (`park-r23` is
/// (`park`, 23)); None for a home's plot (`r0-32-0`). It is named by its kind, never by a home's address.
pub fn shared_cell_plot(id: &str) -> Option<(&str, u64)> {
    let (kind, row) = id.rsplit_once("-r")?;
    Some((kind, row.parse().ok()?))
}

/// The cells of the first ring whose parks and shared places `ship` (`world_ship`) stands there as
/// themselves, (row, column): every other cell shows its home from above (`plot_floor`). The homes that
/// stand as themselves are `standing_cells`: which they are depends on whose game it is, and the
/// picture of a home lies unseen under its floor.
pub fn shared_cells(ship: &ShipStructure, rules: &GenRules, cells_around: u64) -> std::collections::BTreeSet<(u64, u64)> {
    let pair = |street: &str| Some(street_number(street)? - 1);
    let mut out: std::collections::BTreeSet<_> = ship.plots.iter().filter_map(|p| Some((shared_cell_plot(&p.id)?.1, cells_around.saturating_sub(1)))).collect();
    // The shared places, each as many rows and columns as it covers.
    let cells = |m: f32, cell: f64| (f64::from(m) / cell - 1e-3).ceil().max(1.0) as u64;
    for c in &ship.corridors {
        let (Some(k), Some(place)) = (pair(&c.from_zone), ship.zones.iter().find(|z| z.id == c.to_zone)) else { continue };
        for row in 0..cells(place.body.width, rules.grid.cell_along_m) {
            for col in 0..cells(place.body.depth, rules.grid.cell_around_m) {
                out.insert((k * 2 + row, col));
            }
        }
    }
    out
}

/// The cells of ring `ring` whose homes this game draws whole, its own and its neighbours'
/// (`ShipStructure::standing_plots`), (row, column): a copy standing there too would be a second home.
pub fn standing_cells(ship: &ShipStructure, ring: u64) -> std::collections::BTreeSet<(u64, u64)> {
    ship.standing_plots().iter().filter_map(|p| PlotKey::of(&p.id)).filter(|k| k.ring == ring).map(|k| (k.row, k.col)).collect()
}

/// The kind of home a plot here takes (`Plot::kind`, the design file `data/homes/<kind>.ron`).
pub const PLOT_KIND: &str = "homestead";

/// What a shared cell kind's plots need of its design (`SharedCell::design`): the plot's kind, the
/// design's door point (home-local x, z) and its depth round the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct CellDesign {
    pub kind: String,
    pub door: (f32, f32),
    pub depth: f32,
}

/// Each of `rules.shared_cells`' designs, by the kind's index: the built-in design it names, or
/// None for a kind that names none or names one not built in yet. The second is said in the log,
/// once a load: its cells stay the deck's soil until the design ships.
pub fn cell_designs(rules: &GenRules) -> Vec<Option<CellDesign>> {
    rules
        .shared_cells
        .iter()
        .map(|c| {
            let kind = c.design.as_deref()?;
            match HomeDesign::built_in_ref(kind) {
                Some(d) => Some(CellDesign { kind: kind.to_string(), door: d.door, depth: d.body.depth }),
                None => {
                    log::warn!("data/ship/gen_rules.ron: the {} cells name the {kind} design, which is not built in (data/homes/shipped/{kind}.ron); they stand unplanted", c.id);
                    None
                }
            }
        })
        .collect()
}

/// The shared places' file, relative to the data dir.
pub const SHARED_PLACES_FILE: &str = "ship/shared_places.ron";

/// The front walk between a street and a door, metres along the axis: the door's corridor.
pub(crate) const VERGE_M: f32 = 1.0;

/// How tall a street's or the spine's box is, metres (their walls stand nowhere: `open_shell` all
/// round).
const WAY_HEIGHT_M: f32 = 3.0;

/// How tall a plot's box is, metres: room over the design's 5 m greenhouses.
pub(crate) const PLOT_HEIGHT_M: f32 = 6.0;

/// What the streets' zones and Main Street's are (`ShipZone::purpose`).
pub const STREET_PURPOSE: &str = "street";

/// The spine's zone id.
pub const SPINE_ID: &str = "spine";

/// data/ship/shared_places.ron: the seed ship's shared places, each on cells of the ring.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPlaces {
    pub places: Vec<SharedPlace>,
    /// The tram lines between the places that are stops (home-grid.md section 12.6, tram.rs).
    #[serde(default)]
    pub trams: Vec<TramLine>,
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
    /// The tram stop here, by its id, if it is one (home-grid.md section 12.6): `load` stands the stop's
    /// head on the place and its hall and platform under it (data/ship/tram_stop.ron, `TramStop`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tram_stop: Option<String>,
    pub zone: ShipZone,
    /// What stands under it on the lower deck, as a home's pod is under its plot: a tram stop's hall and
    /// platform, each `origin` its corner from the place's. Lifts and stairs in them come up through the
    /// place's floor (`lifts::WayUp`). Made by `load`, never in the file.
    #[serde(skip)]
    pub below: Vec<ShipZone>,
}

impl SharedPlaces {
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(SHARED_PLACES_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut shared: SharedPlaces = ron::from_str(&text).map_err(|e| format!("{SHARED_PLACES_FILE}: {e}"))?;
        if shared.places.iter().any(|p| p.tram_stop.is_some()) {
            let stop = TramStop::load(data_dir)?;
            for place in &mut shared.places {
                let Some(id) = &place.tram_stop else { continue };
                stop.stand_head(&mut place.zone.body);
                place.below = stop.rooms(id, &place.zone.label).into();
            }
        }
        Ok(shared)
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
    let pod = HomePod::load(data_dir)?;
    of_plan(&plan, &drums, &data.rules, design.door, &shared, &Homes::load(data_dir)?, &pod, &cell_designs(&data.rules))
}

/// The places on `plan`'s first ring, standing where drums.ron puts the ship (its first plot's
/// corner at `home_at`): `shared`'s places on their pairs, a plot on every home cell of the open columns
/// (`homes`) that is left, nearest the ring's middle first, each plot door meeting the design door point `door` (home-local
/// x, z: on the design's x = 0 wall, which faces the street), the streets and the spine; the
/// parks and commons across Main Street where the grid puts them (`designs`, by shared cell kind,
/// `cell_designs`); and `pod`, the home pod, which `assemble` puts under your own plot.
#[allow(clippy::too_many_arguments)]
pub fn of_plan(plan: &ShipPlan, drums: &Drums, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces, homes: &Homes, pod: &HomePod, designs: &[Option<CellDesign>]) -> Result<ShipStructure, String> {
    let mut ship = layout(plan, Drums::ring_at_origin(plan), rules, door, shared, homes, designs)?;
    // Move everything by the same step so the first plot's corner lands on home_at exactly (in f32: its own
    // numbers minus themselves are 0), the step `frame` moves the drawn ship by.
    let o = ship.plots.first().map(|p| p.origin).ok_or_else(|| format!("the world ship '{}' has no plot", plan.order_id))?;
    let h = (drums.home_at.0 as f32, drums.home_at.1 as f32, drums.home_at.2 as f32);
    let mv = |v: (f32, f32, f32)| (v.0 - o.0 + h.0, v.1 - o.1 + h.1, v.2 - o.2 + h.2);
    let mv_x = |x: f32| x - o.0 + h.0;
    let mv_z = |z: f32| z - o.2 + h.2;
    for z in &mut ship.zones {
        z.origin = mv(z.origin);
    }
    for c in &mut ship.corridors {
        c.lat = mv_z(c.lat);
    }
    for p in &mut ship.plots {
        p.origin = mv(p.origin);
        // A home's front walk runs along the axis, so its lat is a z; a park's or a commons' runs
        // round the ring onto Main Street, so its lat is an x.
        p.door.lat = if shared_cell_plot(&p.id).is_some() { mv_x(p.door.lat) } else { mv_z(p.door.lat) };
    }
    // The places under the shared places, on the same floor as the home pods, after the streets so a
    // guest still arrives in the first shared place.
    for place in shared.places.iter().filter(|p| !p.below.is_empty()) {
        let over = ship.zones.iter().find(|z| z.id == place.zone.id).map(|z| z.origin).ok_or_else(|| format!("{SHARED_PLACES_FILE}: {} stands nowhere", place.zone.id))?;
        for below in &place.below {
            let mut zone = below.clone();
            zone.origin = (over.0 + below.origin.0, over.1 + below.origin.1, over.2 + below.origin.2);
            ship.zones.push(zone);
        }
    }
    ship.trams = shared.trams.clone();
    ship.check_trams().map_err(|e| format!("{SHARED_PLACES_FILE}: {e}"))?;
    ship.pod = Some(pod.clone());
    ship.stand = Some(homes.stand);
    ship.validate()?;
    ship.rings = ring_maps(plan, rules, shared, &ship);
    Ok(ship)
}

/// Every ring of the ship in one letter a plot (`RingMap`). The homes and the shared places stand on the first.
fn ring_maps(plan: &ShipPlan, rules: &GenRules, shared: &SharedPlaces, ship: &ShipStructure) -> Vec<RingMap> {
    let homes: std::collections::HashSet<PlotKey> = ship.plots.iter().filter_map(|p| PlotKey::of(&p.id)).collect();
    plan.rings
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let g = &ring.grid;
            let mid = g.mid_pair();
            // The cell each square lies on; a ship without one counts from its middle.
            let mut squares: Vec<(u64, u64)> = shared.places.iter().filter_map(|p| {
                let square = p.zone.body.zones.iter().find(|z| z.id == SQUARE_ID)?;
                let cells = |m: f32, cell: f64| (f64::from(m) / cell + 1e-3).floor() as u64;
                Some((mid.checked_add_signed(p.pair)? * 2 + cells(square.origin.0, rules.grid.cell_along_m), cells(square.origin.2, rules.grid.cell_around_m)))
            }).collect();
            if squares.is_empty() {
                squares.push((mid * 2, 0));
            }
            let places = if i == 0 { shared_cells(ship, rules, g.cells_around) } else { Default::default() };
            RingMap::of(rules, g, i as u64, squares, |k| homes.contains(&k), &places)
        })
        .collect()
}

/// Where `plan`'s ring frame stands in the world (world = ring + this) when its first plot's corner
/// is at drums.ron's `home_at`: the frame the zone view draws the ship in, the same step `of_plan`
/// moves the places by.
pub fn frame(plan: &ShipPlan, drums: &Drums, rules: &GenRules, shared: &SharedPlaces, homes: &Homes) -> Result<glam::DVec3, String> {
    let at = Drums::ring_at_origin(plan);
    // No parks: they come after the homes, and the first home's corner is all this needs.
    let ship = layout(plan, at, rules, (0.0, 0.0), shared, homes, &[])?;
    let o = ship.plots.first().map(|p| p.origin).ok_or_else(|| format!("the world ship '{}' has no plot", plan.order_id))?;
    let (hx, hy, hz) = drums.home_at;
    Ok(at + glam::DVec3::new(hx - f64::from(o.0), hy - f64::from(o.1), hz - f64::from(o.2)))
}

/// The world ship as it is generated from `data_dir`, the data it came from, and its ring frame's place
/// in the world ([`frame`]: world = ring + this).
pub fn world_plan(data_dir: &Path) -> Result<(ShipPlan, GenData, glam::DVec3), String> {
    let drums = Drums::load(data_dir)?;
    let data = GenData::load(data_dir)?;
    let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).ok_or_else(|| format!("no order for the world ship '{}'", drums.world_ship))?.1;
    let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
    let frame = frame(&plan, &drums, &data.rules, &SharedPlaces::load(data_dir)?, &Homes::load(data_dir)?)?;
    Ok((plan, data, frame))
}

/// Where the part `id` of `plan` has its middle on the spin axis, in ship metres (`frame`: [`frame`]).
/// None for a part the plan does not have, or one that is not a ring or a disc.
pub fn part_centre(plan: &ShipPlan, frame: glam::DVec3, id: &str) -> Option<glam::DVec3> {
    match plan.parts.iter().find(|p| p.id == id)?.shape {
        ship_gen::Shape::Ring { x0, x1, .. } => Some(frame + glam::DVec3::new((x0 + x1) / 2.0, 0.0, 0.0)),
        _ => None,
    }
}

/// The places on `plan`'s first ring with its ring frame at `at` (world = ring + at), not yet
/// checked (`of_plan` checks them where they stand).
fn layout(plan: &ShipPlan, at: glam::DVec3, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces, homes: &Homes, designs: &[Option<CellDesign>]) -> Result<ShipStructure, String> {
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
    let pairs = g.rows / 2;
    let mid_pair = g.mid_pair() as i64;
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
    // The spine's width, and where the last column round starts, across the spine from column 0.
    let width = (g.cell_s(0) * 2.0) as f32;
    let last = g.cells_around - 1;
    let z_across = z0 - width - around;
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
            // No glass lid: the ring's band roof is the walk's roof (2026-12-19). Its lid is the
            // solid one the show-roof switch alone draws.
            glass_top: false,
        });
        zones.push(st);
        zones.push(zone);
        used.push(pair);
    }

    // The homes: every even row's cell of the open columns the grid gives to nobody else. The first
    // is the nearest to the ring's middle, column by column in the file's order.
    let mut cells: Vec<PlotKey> = Vec::new();
    for col in homes.columns_of(g.cells_around)? {
        if col != 0 && col != last {
            log::warn!("data/{}: column {col} stands up the ring's curved floor, which nobody walks yet; its homes stay shut", crate::home_cells::HOMES_FILE);
            continue;
        }
        cells.extend((0..pairs).filter(|p| (col != 0 || !used.contains(p)) && g.cell_kind(rules, p * 2, col).is_none()).map(|p| PlotKey { ring: 0, row: p * 2, col }));
    }
    cells.sort_by_key(|c| {
        let offset = (c.row / 2) as i64 - mid_pair;
        (offset.abs(), offset)
    });
    for cell in &cells {
        let pair = cell.row / 2;
        // Its street, or across the spine the street's second part, which runs on over the spine's
        // verge to its paving.
        let (z, st) = if cell.col == 0 {
            (z0, street(pair, y_home, around)?)
        } else {
            let mut st = street(pair, y_home, around + VERGE_M)?;
            st.id += "-part-2";
            st.origin.2 = z_across;
            (z_across, st)
        };
        plots.push(Plot {
            id: cell.to_string(),
            parent: None,
            kind: PLOT_KIND.to_string(),
            origin: (row_x(pair), y_home, z),
            size: (along, PLOT_HEIGHT_M, around),
            door: PlotDoor {
                zone: st.id.clone(),
                lat: z + door.1,
                width: crate::ship_structure::default_corridor_width(),
                door_width: crate::ship_structure::default_corridor_door_width(),
                door_height: crate::ship_structure::default_corridor_door_height(),
                // No glass lid, as the shared places' walks (above).
                glass_top: false,
            },
            neighbourhood: String::new(),
        });
        zones.push(st);
        if !used.contains(&pair) {
            used.push(pair);
        }
    }

    // The parks and commons across Main Street (the module's doc): on the drawn pairs' rows, in the
    // last column round, the cells the grid gives a kind with a design, fore first.
    // From the first pair a home stands on to the last, and every place joined to them.
    let home_pairs = || cells.iter().map(|c| c.row / 2);
    let (mut lo, mut hi) = (home_pairs().min().unwrap_or(mid_pair as u64), home_pairs().max().unwrap_or(mid_pair as u64));
    while lo > 0 && used.contains(&(lo - 1)) {
        lo -= 1;
    }
    while used.contains(&(hi + 1)) {
        hi += 1;
    }
    let mut drawn: Vec<u64> = used.iter().copied().filter(|p| (lo..=hi).contains(p)).collect();
    drawn.sort_unstable();
    for &pair in &drawn {
        for row in [pair * 2, pair * 2 + 1] {
            let Some(Some(d)) = g.cell_kind(rules, row, last).map(|k| designs.get(k).cloned().flatten()) else { continue };
            if (d.door.1 - d.depth).abs() > 1e-3 || d.depth > around + 1e-3 {
                return Err(format!(
                    "the {} design's door point ({}, {}) is not on its wall facing Main Street (z = its depth, {} m, at most a cell's {around} m): its cells stand across Main Street from the homes",
                    d.kind, d.door.0, d.door.1, d.depth
                ));
            }
            let x = (at.x + ring.x0 + g.row_x(rules, row)) as f32;
            plots.push(Plot {
                // Named by its row, the one cell of it that stands here.
                id: format!("{}-r{row}", d.kind),
                parent: None,
                kind: d.kind.clone(),
                origin: (x, y_home, z_across),
                size: (along, PLOT_HEIGHT_M, around),
                door: PlotDoor {
                    zone: SPINE_ID.to_string(),
                    // A walk along the ship's round (a Z run): its centreline is an x.
                    lat: x + d.door.0,
                    width: crate::ship_structure::default_corridor_width(),
                    door_width: crate::ship_structure::default_corridor_door_width(),
                    door_height: crate::ship_structure::default_corridor_door_height(),
                    glass_top: false,
                },
                neighbourhood: String::new(),
            });
        }
    }

    // The spine: the cross path at the lowest point, from the first street's fore edge to the last
    // pair's aft row's end, its round edge where the streets start. Its other edge leaves the
    // front walks of the cells across it their verge.
    let x_lo = row_x(lo) - path;
    let x_hi = row_x(hi) + 2.0 * along;
    zones.push(ShipZone {
        id: SPINE_ID.to_string(),
        // The words: the key `ship_zones.spine`.
        label: "Main Street".to_string(),
        purpose: STREET_PURPOSE.to_string(),
        origin: (x_lo, y_home, z0 - width + VERGE_M),
        body: open_body(x_hi - x_lo, width - VERGE_M, WAY_HEIGHT_M)?,
    });

    // The shared places first, so a guest arrives in the first one's spawn (the Commons, as before).
    zones.sort_by_key(|z| match z.purpose.as_str() {
        STREET_PURPOSE => 1,
        _ => 0,
    });
    let default_plot = plots.first().map(|p| p.id.clone());
    Ok(ShipStructure { zones, corridors, plots, default_plot, districts: Vec::new(), id: plan.order_id.clone(), ..Default::default() })
}

/// The files `world_ship` reads, under the data dir: the world ship's, the generator's, the shared
/// places' and every order (the home design aside). A test that runs on a data folder of its own
/// copies them there with `copy_world_ship_files`.
pub fn world_ship_files(data_dir: &Path) -> Vec<String> {
    let mut files: Vec<String> = [crate::drums::DRUMS_FILE, ship_gen::RULES_FILE, ship_gen::ZONE_KINDS_FILE, ship_gen::SPACE_PROGRAM_FILE, SHARED_PLACES_FILE, crate::home_cells::HOMES_FILE, crate::tram::TRAM_STOP_FILE, HOME_POD_FILE]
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

/// The number a person reads for a street of the ring, from its id: `street-{pair}` is Street
/// pair + 1, counted from the ring's fore end like a house number (`room_types::zone_words`), in both
/// its parts. None for every other zone.
pub fn street_number(id: &str) -> Option<u64> {
    crate::room_types::whole_room(id).strip_prefix("street-")?.parse::<u64>().ok().map(|pair| pair + 1)
}

/// A floor `width` along the axis by `depth` round, `height` tall, its edges open and no roof of
/// its own: the ring's band roof is the only one over a way (`open_roof`, 2026-12-19).
fn open_body(width: f32, depth: f32, height: f32) -> Result<HomeStructure, String> {
    let (w, d) = (width, depth);
    let text = format!(
        "(width: {w}, depth: {d}, height: {height}, open_roof: true, open_shell: [\
         (a: (0.0, 0.0), b: ({w}, 0.0)), (a: ({w}, 0.0), b: ({w}, {d})), \
         (a: ({w}, {d}), b: (0.0, {d})), (a: (0.0, {d}), b: (0.0, 0.0))])"
    );
    ron::from_str(&text).map_err(|e| format!("a way's body: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many homes the steel ship's level ground holds: the even rows of the two columns beside Main
    /// Street, less the shared places, the pasture and the crossing stairs.
    const HOMES: usize = 56;

    fn data_dir() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn homes() -> Homes {
        Homes::load(&data_dir()).expect("homes.ron")
    }

    /// ONE ROOF OVERHEAD (2026-12-19). The ring's band roof of glass vaults is the only roof over
    /// its floor. The operator saw a second layer of glass under it in v0.1594.0 ("we're spawning
    /// two layers of glass ceilings, is that intentional?"): the homestead's own glass roof over its
    /// whole plot at 5 m, the streets' at 3 m and the shared halls', each a flat pane with glazing
    /// bars, a body's default roof from when a home was a box in space. It was not intentional. So
    /// every zone on the floor and the homestead stand open (`open_roof`) and draw no ceiling, the
    /// walks have no glass lid, and the greenhouses keep their warmth under pitched glass roofs of
    /// their own (greenhouse.rs), which start no storey. A home pod under the floor had the same
    /// default glass pane, flush on its ceiling slabs and across its lift's shaft: open too.
    #[test]
    fn the_ring_floor_has_one_roof_overhead() {
        use crate::home_structure::SlabMaterial;
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        for z in &ship.zones {
            assert!(z.body.open_roof, "{} has no roof of its own: the band roof over the floor, a pod's slabs under it", z.id);
        }
        assert!(ship.corridors.iter().all(|c| !c.glass_top), "a walk has no glass lid under the band roof");
        assert!(ship.plots.iter().all(|p| !p.door.glass_top), "a front walk has no glass lid under the band roof");

        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let body = &design.body;
        assert!(body.open_roof, "the homestead stands open under the band roof");
        let lids: Vec<_> = body.floors.iter().filter(|s| s.material == SlabMaterial::Glass).collect();
        assert_eq!(lids.len(), 4, "a glass roof over each of the four greenhouses");
        assert!(lids.iter().all(|s| s.greenhouse.is_some()), "every glass roof on the plot is a greenhouse's");
        let mut unlidded = body.clone();
        unlidded.floors.retain(|s| s.material != SlabMaterial::Glass);
        assert_eq!(body.storeys().len(), unlidded.storeys().len(), "a greenhouse's roof starts no storey");
        // The game draws the player's OWN home, data/homes/homestead.ron, which a fresh install
        // starts as the shipped copy without its note; the first fix changed only the shipped copy,
        // and the rig still drew the pane over the plot. Not pinned byte for byte: the editor's
        // Save rewrites that file, the operator's own home in his checkout. A save keeps the field.
        let own = std::fs::read_to_string(data_dir().join("homes").join("homestead.ron")).expect("data/homes/homestead.ron reads");
        let own = HomeDesign::parse(&own, PLOT_KIND).expect("data/homes/homestead.ron parses");
        assert!(own.body.open_roof, "data/homes/homestead.ron, the home the game draws, stands open under the band roof");

        // What is drawn: the home on its plot among the ways and the halls, no ceiling anywhere.
        let home = ship.clone().assemble(design, "r0-32-0").expect("the homestead goes on r0-32-0");
        let m = home.generate_meshes();
        assert!(m.ceilings.0.is_empty(), "no glass ceiling under the band roof: {} vertices", m.ceilings.0.len());
        assert!(m.roof_frame.0.is_empty(), "no glazing bars under the band roof: {} vertices", m.roof_frame.0.len());
    }

    /// The world ship has its places: HOMES homes on both sides of Main Street, each one cell, level with
    /// each other, r0-32-0 the default, the homestead going on every one with its street, its front walk
    /// and its car berth; and every shared place of the file, by its id.
    #[test]
    fn ring_plots_hold_a_homestead_on_every_cell() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let cells: Vec<String> = cell_designs(&data.rules).into_iter().flatten().map(|d| d.kind).collect();
        assert!(ship.plots.iter().all(|p| p.kind == PLOT_KIND || cells.contains(&p.kind)), "every plot is a home's or a park's or a commons'");
        let homes: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind == PLOT_KIND).collect();
        assert_eq!(homes.len(), HOMES);
        let across = homes.iter().filter(|p| PlotKey::of(&p.id).is_some_and(|k| k.col != 0)).count();
        assert_eq!((homes.len() - across, across), (30, 26), "the homes on each side of Main Street");
        let y = ship.plots[0].origin.1;
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        for p in homes {
            assert!((p.origin.1 - y).abs() < 1e-4, "plot {} stands level with the rest", p.id);
            let key = PlotKey::of(&p.id).unwrap_or_else(|| panic!("{} names its cell", p.id));
            assert_eq!(street_number(&p.door.zone), Some(key.street()), "{}'s door is on its street", p.id);
            assert!(ship.zones.iter().any(|z| z.id == p.door.zone), "{}'s street is there", p.id);
            assert!(ship.plot_door_tube(p, None).is_ok(), "{}'s front walk reaches it", p.id);
            let assembled = ship.clone().assemble(design.clone(), &p.id);
            assert!(assembled.is_ok(), "the homestead goes on plot {}: {:?}", p.id, assembled.err());
        }
        assert_eq!(ship.default_plot.as_deref(), Some("r0-32-0"));
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        for place in &shared.places {
            assert!(ship.zones.iter().any(|z| z.id == place.zone.id), "{} stands on the ring", place.zone.id);
        }
        assert_eq!(ship.zones.first().map(|z| z.id.as_str()), shared.places.first().map(|p| p.zone.id.as_str()), "a guest arrives in the first shared place");
    }

    /// Everything stands on the floor: each zone's near edge over the path's top at its far edge
    /// round, by no more than the floor rises across what it covers, and never under it. Every zone
    /// stands in one of the two columns beside Main Street, so the most is the floor's rise from the
    /// lowest point to such a column's far edge: 76 cm on the steel ship's 2,286 m ring under a 55 m plot (9 cm on the 1,000,000
    /// module's 34 m cells before 2026-12-19). A level plot floats that much at its spine edge until
    /// its ground follows the curve (home-grid.md section 8).
    #[test]
    fn ring_plots_stand_on_the_floor() {
        let drums = Drums::load(&data_dir()).expect("drums.ron");
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
        let at = frame(&plan, &drums, &data.rules, &SharedPlaces::load(&data_dir()).expect("shared_places.ron"), &homes()).expect("the frame");
        // The floor's lowest line, where the ring frame's axis stands its radius over it.
        let path_top = (at.y - plan.rings[0].radius_m) as f32 + ship_gen::PATH_DEPTH_M as f32;
        let r = plan.rings[0].radius_m;
        let far = plan.rings[0].grid.cell_s(0) + data.rules.grid.cell_around_m;
        let rise = (r - r * det_math::cos(far / r)) as f32 + 1e-3;
        for p in &ship.plots {
            let over = p.origin.1 - path_top;
            assert!(over >= 0.0 && over < rise, "plot {} floats {over} m over the path at the lowest point (the floor rises {rise} m under column 0)", p.id);
        }
        // On the lower deck: the places under a shared place (the station), and every home's pod.
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let below: Vec<&str> = shared.places.iter().flat_map(|p| &p.below).map(|z| z.id.as_str()).collect();
        assert!(below.contains(&"town-station"), "the central station is under the square: {below:?}");
        let pod = ship.pod.as_ref().expect("the ship's home pod");
        let pods: Vec<ShipZone> = ship.plots.iter().filter(|p| p.kind == PLOT_KIND).map(|p| pod.under(p)).collect();
        let under = |z: &ShipZone| below.contains(&z.id.as_str());
        for z in ship.zones.iter().filter(|z| !under(z)) {
            let over = z.origin.1 - path_top;
            assert!(over >= 0.0 && over < rise, "{} floats {over} m over the path at the lowest point (the floor rises {rise} m under column 0)", z.id);
        }
        // The pods and the station stand on the underside's floor, as its freight lanes do (their top PATH_DEPTH_M
        // over it), the deck and the underside's height under the grass (gen_rules.ron).
        let lane_top = path_top - (data.rules.stack.deck_m + data.rules.stack.underside_m) as f32;
        for z in ship.zones.iter().filter(|z| under(z)).chain(&pods) {
            let over = z.origin.1 - lane_top;
            assert!(over >= 0.0 && over < rise, "{} floats {over} m over the underside's floor at the lowest point", z.id);
        }
    }

    /// A HOME POD UNDER EVERY PLOT (2026-12-18, home-grid.md section 3): zone `pod-<plot>`, 18 m
    /// under its plot at the pod file's corner, its lift straight under the lift's shaft of the
    /// home the plot takes, so the lift rises into it. Assembled on r0-32-0, the home pod is r0-32-0's
    /// (`HOME_POD_ZONE_ID`), and its lift stops at the pod's floor and the house's. Nobody gets into a
    /// neighbour's pod, whose lift goes nowhere without their home over it, so a game builds its own
    /// alone (2026-12-23; every plot's until then).
    #[test]
    fn every_plot_has_its_home_pod_under_it() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let house_shaft = design.body.zones.iter().find(|z| z.id == "room-lift").expect("the homestead's lift room");
        let pod_lift = pod.body.structures.iter().find(|s| s.id == "lift").expect("the pod's lift");
        assert!(ship.zones.iter().all(|z| pod_plot(&z.id).is_none()), "the ship with nobody's home on it builds no pod");
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            let z = pod.under(p);
            assert_eq!(pod_plot(&z.id), Some(p.id.as_str()));
            let want = (p.origin.0 + pod.at.0, p.origin.1 + pod.at.1, p.origin.2 + pod.at.2);
            assert_eq!(z.origin, want, "{}'s pod stands at the pod file's corner under it", p.id);
            assert!((pod.at.1 + 18.0).abs() < 1e-6, "the pod is 18 m down");
            // The pod's lift, from the plot's corner, is in the house's lift room: centred across
            // it, and inside it along its depth (no body fits beside it at either end, below).
            let (lx, lz) = (pod.at.0 + pod_lift.pos.0, pod.at.2 + pod_lift.pos.2);
            let (cx, cz) = (house_shaft.origin.0 + house_shaft.size.0 / 2.0, house_shaft.origin.2 + house_shaft.size.2 / 2.0);
            assert!((lx - cx).abs() < 0.02 && (lz - cz).abs() < house_shaft.size.2 / 2.0, "{}'s lift at ({lx}, {lz}) is under the house's shaft at ({cx}, {cz})", p.id);
        }
        let on_p1 = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-32-0")).expect("the ship with the home on r0-32-0");
        let home_pod = on_p1.home_pod_index().map(|i| on_p1.zones[i].id.clone());
        assert_eq!(home_pod.as_deref(), Some("pod-r0-32-0"), "the home's pod is r0-32-0's");
        let built: Vec<&str> = on_p1.zones.iter().filter_map(|z| pod_plot(&z.id)).collect();
        assert_eq!(built, ["r0-32-0"], "the home's pod alone is built");
        let rects = on_p1.zone_rects();
        let alias = rects.iter().find(|r| r.id == crate::ship_structure::HOME_POD_ZONE_ID).expect("the home pod's alias rect");
        assert_eq!(alias.origin, on_p1.zones[on_p1.home_pod_index().unwrap()].origin, "the alias is r0-32-0's pod");
        let lifts = crate::lifts::lifts(&on_p1);
        let stops = |zone: &str| lifts.iter().find(|l| l.key.0 == zone).map(|l| l.stops.clone()).unwrap_or_else(|| panic!("{zone}'s lift"));
        assert_eq!(stops("pod-r0-32-0"), vec![0.0, 18.0], "the home's lift stops at its pod and its house");
        // Each landing door, the pod's and the house's, is near enough the car to be its landing's
        // (`LANDING_DOOR_REACH_M`), shut while the car is on another floor (engine footing.rs
        // `lift_landing_open`). Seen red 2026-12-18 with the reach at 0.3 m and the car in the
        // middle of its shaft: "home: the shaft's door at (9.28, 22.9) is a landing, the car behind
        // it" (the house's door slid open onto the empty shaft with the car 18 m down). And the
        // walls at the car's two ends, in the house and in the pod, stand nearer it than a body's
        // radius, so nobody stands in the shaft off the car (the car has no walls of its own; the
        // frame's posts close its sides). Seen red with the car at the door side: "home: a body
        // fits 0.515 m behind the car", where a body stood while the car rode away.
        let lift = lifts.iter().find(|l| l.key.0 == "pod-r0-32-0").expect("the home's lift");
        let home = &on_p1.zones[on_p1.home_zone_index()];
        let pod_zone = &on_p1.zones[on_p1.home_pod_index().unwrap()];
        for zone in [home, pod_zone] {
            let doors: Vec<(f32, f32)> = zone
                .body
                .walls
                .iter()
                .flat_map(|w| w.openings.iter().filter(|o| o.kind == crate::home_structure::OpeningKind::Door).map(move |o| (w, o)))
                .map(|(w, o)| {
                    let (dx, dz) = (w.b.0 - w.a.0, w.b.1 - w.a.1);
                    let along = (o.at + o.width / 2.0) / (dx * dx + dz * dz).sqrt();
                    (zone.origin.0 + w.a.0 + dx * along, zone.origin.2 + w.a.1 + dz * along)
                })
                .filter(|&(x, z)| lift.reaches(x, z, 0.6))
                .collect();
            assert_eq!(doors.len(), 1, "{}: the shaft has one door at the lift", zone.id);
            for (x, z) in doors {
                assert!(lift.reaches(x, z, crate::lifts::LANDING_DOOR_REACH_M), "{}: the shaft's door at ({x}, {z}) is a landing, the car behind it", zone.id);
            }
            // The car's two ends (its local z), and the nearest wall across each, within 0.7 m, in
            // the shaft's own frame: the lift turned a quarter with the homestead (2026-12-19).
            let (hw, hd) = (lift.ty.size.0 * 0.5, lift.ty.size.2 * 0.5);
            let local = |x: f32, z: f32| crate::structure::world_to_local_xz((lift.base.x, lift.base.y, lift.base.z), lift.yaw, x, z);
            for (end, side) in [("in front of", -1.0f32), ("behind", 1.0)] {
                let gap = zone
                    .body
                    .walls
                    .iter()
                    .map(|w| (w, local(zone.origin.0 + w.a.0, zone.origin.2 + w.a.1), local(zone.origin.0 + w.b.0, zone.origin.2 + w.b.1)))
                    .filter(|(_, a, b)| (a.1 - b.1).abs() < 1e-3)
                    .filter(|(_, a, b)| a.0.min(b.0) <= -hw && a.0.max(b.0) >= hw)
                    .map(|(w, a, _)| side * (a.1 - side * hd) - w.thickness.unwrap_or(0.0) * 0.5)
                    .filter(|&g| (-0.01..0.7).contains(&g))
                    .fold(f32::INFINITY, f32::min);
                assert!(gap.is_finite(), "{}: no wall across the shaft {end} the car", zone.id);
                assert!(gap < crate::wall_collision::PLAYER_RADIUS, "{}: a body fits {gap:.3} m {end} the car", zone.id);
            }
        }
    }

    /// The pod's stores get shelves their crates stand on (2026-12-18): the ship's pallet racks
    /// (zone_filler.ron "storage", 4 m deep with a 1.5 m walkway round them) fit no 1.8 m strip,
    /// so the stores stood empty and the household's goods were drawn nowhere (the rig's log:
    /// "6193 L stored ... 0 shown in the storage zones"). Every unit inside the zone, against the
    /// pod's outer wall behind the strip (its aft wall until the pod turned a quarter under the
    /// turned homestead, 2026-12-19, its near wall along x since), its aisle on the side the open
    /// floor reaches it from. Seen red 2026-12-19 with the turned pod and the filler unturned: "a
    /// unit at (0.44999993, 5.5500007) stands against the far wall".
    #[test]
    fn the_pods_stores_have_shelves_against_their_outer_wall() {
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let stores = pod.body.zones.iter().find(|z| z.type_id == "storage").expect("the pod has its stores");
        let f = crate::structure::zone_filler("storage").expect("the storage filler");
        let (ox, oz, zw, zd) = (stores.origin.0, stores.origin.2, stores.size.0, stores.size.2);
        let (pw, pd) = (pod.body.width, pod.body.depth);
        let cells = f.cells_within(ox, oz, zw, zd, Some((0.0, 0.0, pw, pd)));
        assert!(cells.len() >= 3, "the pod's stores hold {} shelf units", cells.len());
        let (fw, fd) = f.footprint_in(zw, zd);
        let along_x = zw >= zd;
        let (across, unit_across) = if along_x { (zd, fd) } else { (zw, fw) };
        assert!(unit_across < across * 0.7, "a shelf {unit_across} m deep leaves an aisle in a {across} m strip");
        for &(cx, cz) in &cells {
            assert!(cx >= ox && cx + fw <= ox + zw + 1e-4 && cz >= oz && cz + fd <= oz + zd + 1e-4, "a unit at ({cx}, {cz}) is inside the stores");
            // Its back: within 0.2 m of the strip's edge, and within 0.5 m of the pod's own edge
            // there (its wall, 0.2 m thick, with the strip's inset).
            let back = if along_x {
                if cz - oz < oz + zd - (cz + fd) { (cz - oz, cz) } else { (oz + zd - (cz + fd), pd - (cz + fd)) }
            } else if cx - ox < ox + zw - (cx + fw) {
                (cx - ox, cx)
            } else {
                (ox + zw - (cx + fw), pw - (cx + fw))
            };
            assert!(back.0 < 0.2 && back.1 < 0.5, "a unit at ({cx}, {cz}) stands against the pod's outer wall (off the strip's edge {}, the pod's {})", back.0, back.1);
        }
        assert_eq!(f.footprint_in(15.0, 16.0), f.footprint, "a big store keeps its pallet racks");
    }

    /// THE PARKS AND COMMONS ACROSS MAIN STREET (home-grid.md rung 9, 2026-12-20). With the park's
    /// and the commons' built-in designs (data/homes/shipped/park.ron and commons.ron, each door in
    /// the middle of its wall facing Main Street), the cells the grid shares in the last column round on the drawn pairs' rows stand as plots of
    /// that kind: on the steel ship, the commons on rows 7 and 15 and the parks on rows 23, 31, 39 and 47,
    /// at the homes' height, their front walks across the spine's verge onto Main Street, no start
    /// offering their kind; the homes and r0-32-0 as before. A design whose
    /// door faces another way (a made-up one here) is refused, saying where its cells stand.
    #[test]
    fn the_parks_and_commons_stand_across_main_street() {
        let drums = Drums::load(&data_dir()).expect("drums.ron");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let around = data.rules.grid.cell_around_m as f32;
        // Every shared cell kind that names a design finds it built in (a missing one only warns and
        // leaves its cells soil, so the test says so here).
        let designs = cell_designs(&data.rules);
        for (c, d) in data.rules.shared_cells.iter().zip(&designs) {
            assert_eq!(c.design.is_some(), d.is_some(), "{}'s design {:?} is built in", c.id, c.design);
        }
        let made_up = |door: (f32, f32)| -> Vec<Option<CellDesign>> {
            data.rules.shared_cells.iter().map(|c| c.design.as_ref().map(|k| CellDesign { kind: k.clone(), door, depth: around })).collect()
        };
        let ship = of_plan(&plan, &drums, &data.rules, design.door, &shared, &homes(), &pod, &designs).expect("the ship with its parks");
        let parks: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind != PLOT_KIND).collect();
        let ids: Vec<&str> = parks.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["commons-r7", "commons-r15", "park-r23", "park-r31", "park-r39", "park-r47"], "the steel ship's commons and parks across Main Street");
        assert_eq!(ship.plots.iter().filter(|p| p.kind == PLOT_KIND).count(), HOMES, "the homes as before");
        assert_eq!(ship.default_plot.as_deref(), Some("r0-32-0"));
        let starts = crate::starts::Starts::load(&data_dir());
        let spine = ship.zones.iter().find(|z| z.id == SPINE_ID).expect("the spine");
        let y = ship.plots[0].origin.1;
        for p in &parks {
            assert!((p.origin.1 - y).abs() < 1e-4, "{} stands at the homes' height", p.id);
            assert_eq!(p.door.zone, SPINE_ID, "{}'s front walk goes to Main Street", p.id);
            let verge = spine.origin.2 - (p.origin.2 + p.size.2);
            assert!((verge - VERGE_M).abs() < 1e-3, "{}'s walk crosses the spine's verge, {verge} m", p.id);
            assert!(ship.plot_door_tube(p, None).is_ok(), "{}'s front walk resolves", p.id);
            assert!(starts.starts.iter().all(|s| s.plot_kind != p.kind), "no start offers {}'s kind, so nobody claims it", p.id);
            assert_eq!(shared_cell_plot(&p.id).map(|(k, _)| k), Some(p.kind.as_str()), "{}'s id names its kind", p.id);
        }
        assert!(ship.plots.iter().filter(|p| p.kind == PLOT_KIND).all(|p| shared_cell_plot(&p.id).is_none()), "a home's id names no shared cell");
        // Each stands where the grid shares its cell: the row its id names, the last column round.
        let g = &plan.rings[0].grid;
        for p in &parks {
            let (kind, row) = shared_cell_plot(&p.id).expect("its kind and row");
            let at = data.rules.shared_cells.iter().position(|c| c.design.as_deref() == Some(kind));
            assert_eq!(g.cell_kind(&data.rules, row, g.cells_around - 1), at, "row {row}'s last cell is a {kind}");
        }
        let err = of_plan(&plan, &drums, &data.rules, design.door, &shared, &homes(), &pod, &made_up((0.0, around / 2.0))).expect_err("a door facing a street, not Main Street");
        assert!(err.contains("facing Main Street"), "{err}");
    }

    /// The streets meet the spine: each starts on one of the spine's two round edges and lies within its
    /// run along the axis, so every door is a walk from every other. (Until 2026-12-23 Main Street ran past
    /// the twelve homes alone, and the streets at the tram line's two ends lay off it.)
    #[test]
    fn every_street_meets_the_spine() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let spine = ship.zones.iter().find(|z| z.id == SPINE_ID).expect("the spine");
        let edges = [spine.origin.2 + spine.body.depth, spine.origin.2];
        let (x0, x1) = (spine.origin.0, spine.origin.0 + spine.body.width);
        let streets: Vec<_> = ship.zones.iter().filter(|z| z.id.starts_with("street-")).collect();
        assert!(streets.len() >= HOMES, "a street for every home");
        let by_tram: Vec<_> = ship.trams.iter().flat_map(|l| ship.tram_places(l)).collect();
        assert_eq!(by_tram.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), ["fore-green", "town-centre", "hub-green"]);
        for s in streets {
            // Column 0's streets start at the spine's far edge; those across it end at its near one.
            let across = s.id != crate::room_types::whole_room(&s.id);
            let gap = if across { s.origin.2 + s.body.depth - edges[1] } else { s.origin.2 - edges[0] };
            assert!(gap.abs() < 1e-3, "{} is {gap} m off the spine's edge", s.id);
            assert!(s.origin.0 >= x0 - 1e-3 && s.origin.0 + s.body.width <= x1 + 1e-3, "{} lies along the spine", s.id);
            assert!((s.origin.1 - spine.origin.1).abs() < 0.3, "{} is a step of {} m from the spine", s.id, s.origin.1 - spine.origin.1);
        }
    }

    /// THE TURNED ROOF'S COLUMNS AND THE CAR BERTHS (master plan 1.21, question 40, 2026-12-21).
    /// Where the vaults run round the ring, the roof's columns stand in every third street, 2 m
    /// square every 21 m round (684 under each valley on the steel ship), and the homestead parks
    /// its vehicles in the near half of its street (`HomeDesign::berth`, BUG-578). Every drawn
    /// homestead's berth, measured against every column's footprint on the floor, ship metres:
    /// the berth must stand clear of them all. Seen red 2026-12-21 with the columns every 21 m round:
    /// "4 homestead berths under the roof's columns", r0-30-0's, r0-38-0's, r0-44-0's and r0-18-0's (the homes whose
    /// street is a valley street), each 1.5 m along and 0.5 m round under a column. So the columns
    /// keep out of gen_rules.ron's `roof_column_clear_m` (sizing::round_columns).
    #[test]
    fn the_roofs_columns_stand_clear_of_every_drawn_homesteads_berth() {
        let drums = Drums::load(&data_dir()).expect("drums.ron");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
        let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let ship = of_plan(&plan, &drums, &data.rules, design.door, &shared, &homes(), &pod, &cell_designs(&data.rules)).expect("the world ship");
        let at = frame(&plan, &drums, &data.rules, &shared, &homes()).expect("the ship's frame");
        let ((bx0, bz0), (bx1, bz1)) = design.berth.expect("the homestead names its berth").rect();
        let columns = plan.parts.iter().find(|q| q.role == "roof_columns" && q.id.starts_with("car0.ring0")).map(|q| q.shape.clone());
        let Some(ship_gen::Shape::Posts { x0, pitch_m, count_along, count_around, phase, width_m, r_out, .. }) = columns else { panic!("ring 0's roof has columns") };
        let (tau, hw) = (std::f64::consts::TAU, width_m / 2.0);
        let mut clashes = Vec::new();
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            // The berth on the floor: x along the axis, s metres round from the lowest point.
            let (xa, xb) = (f64::from(p.origin.0 + bx0), f64::from(p.origin.0 + bx1));
            let (sa, sb) = (f64::from(p.origin.2 + bz0) - at.z, f64::from(p.origin.2 + bz1) - at.z);
            for j in 0..count_along {
                let cx = at.x + x0 + j as f64 * pitch_m;
                if cx + hw <= xa || cx - hw >= xb {
                    continue;
                }
                for k in 0..count_around {
                    let mut s = (r_out * (tau * k as f64 / count_around as f64 + phase)).rem_euclid(r_out * tau);
                    if s > r_out * tau / 2.0 {
                        s -= r_out * tau;
                    }
                    if s + hw > sa && s - hw < sb {
                        let (dx, ds) = ((cx + hw).min(xb) - (cx - hw).max(xa), (s + hw).min(sb) - (s - hw).max(sa));
                        clashes.push(format!("{}: column {j}/{k} at x {cx:.2}, {s:.2} m round, over its berth by {dx:.2} m along and {ds:.2} m round", p.id));
                    }
                }
            }
        }
        assert!(clashes.is_empty(), "{} homestead berths under the roof's columns:\n{}", clashes.len(), clashes.join("\n"));
    }
}
