//! THE WORLD SHIP'S PLACES (the ship generator's goal 3, 2026-12-18; docs/design/ship-generator.md
//! section 9): where homes and the shared places stand on the generated world ship, read from its
//! first ring's grid. It replaced the seed ship's file (data/blueprints/ship_structure.ron,
//! mothership-1, deleted on the operator's yes of 2026-12-18, "Yes, delete them"): the world's
//! `ShipStructure` is made here, on the game and the relay alike, from data/ship/drums.ron's
//! `world_ship`, the generator's data and data/ship/shared_places.ron, so both hold the same places
//! with nothing written down twice.
//!
//! WHERE THINGS STAND. In ship metres, which are the ring's floor laid flat (`crate::floor`,
//! 2026-12-23): x along the ship and z round it, both from the corner of the first plot (the open home
//! nearest the ring's middle, `r0-32-0` on the steel ship, the default plot), so home-local metres there
//! are ship metres, and every position near it is as
//! fine as f32 gets (the planet-scale rule in docs/ai/renderer.md); y is height over the ways. Every
//! zone lies level at y 0. `ShipStructure::floor` says where that is in the ring, which is drawn there.
//!
//! THE GRID ROUND THE FLOOR. Cross path k is centred `k` blocks round from the floor's lowest
//! point, the first straight down, as the spoke lifts are (`RingGrid::cell_s`). Main Street is the
//! first: the 8 m of the plane before z 0, where column 0 starts.
//!
//! WHICH CELLS. One cell is one home (home-grid.md section 1: "one person, one plot, one lift").
//! The columns people can live in are data/ship/homes.ron's (home_cells.rs), any of the ring's, each all the way
//! along it: the two beside Main Street, column 0 and the last one, as shipped. A pair's two rows stand back to back: the even one's street is the round path on its
//! fore side, and the odd one's the next pair's, on its aft side, so there the one design stands turned half round
//! (half_turn.rs) and its front door faces its street as every other's does. A
//! cell the grid shares (`RingGrid::cell_kind`) holds no home.
//!
//! THE TOWN CENTRES (the operator, 2026-12-23: "Let's do 8. That way the drum divides evenly easily."). The shared places of
//! data/ship/shared_places.ron, each on its pair's two rows, stand in column 0, the first past Main Street, and again in
//! the first column past every eighth cross path (`RingGrid::centre_columns`), where that column is open: the same bodies,
//! stops and tram lines, under ids that end in the avenue they stand past (`centre_of`). The grid keeps their cells whichever
//! columns are open, so no home ever has an address a centre will want.
//!
//! THE PARKS AND COMMONS (home-grid.md rung 9, 2026-12-20: "Might as well make the greenery area
//! actually have plants."). Where the grid puts a shared cell whose kind names a design
//! (gen_rules.ron's `shared_cells`, `design`) in an open column, it stands as a plot, named by its
//! kind and its cell (`shared_cell_plot`). One in the column before a cross path has its front on that
//! path, across its verge: Main Street for the last column round. Any other is open on its
//! street, as a home's garden is (`shared_cell_faces`). Nobody claims
//! one (no start offers its kind, data/homes/starts.ron). The neighbours' view
//! draws it as it draws the homes, its design and its garden. A cell with nothing built on it yet, a row kept free or a shared
//! cell whose kind names no design, stands the same way as open meadow (`GenRules::bare_design`, 2027-01-01), so a person who walks
//! out of a garden walks on, where nothing they could see would stop them otherwise.
//!
//! THE WAYS. A street is a round path, a verge on each side of it, from column 0's start to the end of what stands
//! on it, and a part more in each open column further out (`street-17-part-2` on the spine's other side, then
//! `street-17-part-3` past column 1, the two sides taking turns as the homes' names do; a part that ends at a cross path runs on over its verge to it, and the next begins at its far edge); a front walk `VERGE_M` long (a plot's door corridor, a shared place's corridor)
//! joins each door to it. The SPINE is the cross path at the floor's lowest point, running
//! along the axis past every home: every street starts at its edge, so a person walks from any
//! door to any other along streets and the spine. Every other cross path beside an open column is a way like it, an
//! AVENUE, numbered outward from Main Street (`avenue-1` past the first block, `avenue-2` before the last): the streets go on through it.
//!
//! Nothing here is stored or cached: the places are made again from the files each time the ship
//! is read (the world's load, the relay's start).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::drums::Drums;
use crate::floor::Floor;
use crate::home_cells::{Homes, PlotKey, RingMap};
use crate::home_structure::HomeStructure;
use crate::ship_gen::sizing::RingGrid;
use crate::ship_gen::{self, CellKind, GenData, GenRules, ShipPlan};
use crate::ship_structure::{HomeDesign, Plot, PlotDoor, ShipCorridor, ShipStructure, ShipZone};
use crate::tram::{TramLine, TramStop};
use crate::ways::lowest::Lowest;
use crate::ways::Ways;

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
        let half_turn = plot.half_turn();
        let body = if half_turn { self.body.half_turned() } else { self.body.clone() };
        // Its corner: under a home turned half round (half_turn.rs), the one across from the file's.
        let far = if half_turn { (body.width, body.depth) } else { (0.0, 0.0) };
        let at = plot.home_to_ship(glam::Vec3::new(self.at.0 + far.0, self.at.1, self.at.2 + far.1));
        ShipZone {
            id: pod_zone_id(&plot.id),
            // The words a person reads are the key `ship_zones.home_pod` (`room_types::zone_words`).
            label: "Home pod".to_string(),
            purpose: POD_PURPOSE.to_string(),
            origin: at.into(),
            body,
        }
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = data_dir.join(HOME_POD_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        ron::from_str(&text).map_err(|e| format!("{HOME_POD_FILE}: {e}"))
    }
}

/// THE ROOMS UNDER EVERY HOME, as a server asks about them: the pod and its refuge, but not the ground before their doors, which is the
/// yard's and everybody's. The household's, as its house is: the public lane runs past them (ship-network.md, rung 1). With all that is over
/// them up to the deck, so nobody stands on their ceiling and looks in.
#[derive(Debug, Clone, PartialEq)]
pub struct PodRooms {
    at: glam::Vec3,
    size: glam::Vec3,
    rooms: crate::indoors::Indoors,
    /// On the yard's floor before the widest door into them, in the pod file's own metres: where somebody is stood whose visit is over.
    before: glam::Vec3,
}

/// How far before that door, metres.
const BEFORE_POD_M: f32 = 1.2;

impl PodRooms {
    pub fn of(pod: &HomePod) -> Self {
        let (at, rooms) = (glam::Vec3::from(pod.at), crate::indoors::Indoors::of(&pod.body));
        let size = glam::Vec3::new(pod.body.width, pod.body.height.max(-at.y), pod.body.depth);
        let doors = crate::door_panels::panel_placements(&pod.body);
        let ways_in = doors.iter().filter(|p| !p.is_window).filter_map(|p| match rooms.way(p, glam::Vec3::ZERO) {
            crate::indoors::Way::In(way) => Some((p.size.x, p.center - way * BEFORE_POD_M)),
            _ => None,
        });
        let before = ways_in.max_by(|a, b| a.0.total_cmp(&b.0)).map_or(size * glam::Vec3::new(0.5, 0.0, 1.0), |(_, p)| p);
        Self { at, size, rooms, before: glam::Vec3::new(before.x, 0.0, before.z) }
    }

    /// The spot in the yard before the door of those of `home`, on its floor, in ship metres.
    pub fn yard(&self, home: &crate::ship_structure::PlotArrival) -> glam::Vec3 {
        glam::Vec3::from(home.origin) + crate::half_turn::on_plot(home.turned, home.size, self.at + self.before)
    }

    /// Whether `p`, in ship metres, is in those of `home`, no nearer than `edge_m` to their outside.
    pub fn holds_well(&self, home: &crate::ship_structure::PlotArrival, p: glam::Vec3, edge_m: f32) -> bool {
        let q = crate::half_turn::on_plot(home.turned, home.size, p - glam::Vec3::from(home.origin)) - self.at;
        crate::build_frames::box_holds(glam::Vec3::ZERO, self.size, q) && self.rooms.holds_well(q.x, q.z, edge_m)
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

/// The kind and the cell of a park's or a commons' plot, from its id (`park-r0-24-1` is a `park` on the cell a
/// home there would be `r0-24-1` for); None for a home's plot. So no name of one moves either (`PlotKey`).
pub fn shared_cell_plot(id: &str) -> Option<(&str, PlotKey)> {
    let (kind, _) = id.rsplit_once("-r")?;
    Some((kind, PlotKey::of(&id[kind.len() + 1..])?))
}

/// The cell plot `id` stands on, a home's or what the grid shares.
pub fn cell_of(id: &str) -> Option<PlotKey> {
    PlotKey::of(id).or_else(|| Some(shared_cell_plot(id)?.1))
}

/// The cells of ring `ring`, `cells_around` columns round, whose homes and parks this game draws whole, its own and its neighbours'
/// (`ShipStructure::standing_plots`), (row, column): a copy standing there too would be a second home.
pub fn standing_cells(ship: &ShipStructure, ring: u64, cells_around: u64) -> std::collections::BTreeSet<(u64, u64)> {
    ship.standing_plots().iter().filter_map(|p| cell_of(&p.id)).filter(|k| k.ring == ring).filter_map(|k| Some((k.row, k.column(cells_around)?))).collect()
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

/// Each of `rules.shared_cells`' designs, by the kind's index, and after them the one of a cell with nothing built on it yet
/// (`GenRules::bare_design`, [`design_of`]): the built-in design it names, with its front on a cross
/// path, and the same open on its street (`HomeDesign::by_its_street`); or
/// None for a kind that names none or names one not built in yet. The second is said in the log,
/// once a load: its cells are bare ones until the design ships.
pub fn cell_designs(rules: &GenRules) -> Vec<Option<[CellDesign; 2]>> {
    let of = |kind: String, d: &HomeDesign| CellDesign { kind, door: d.door, depth: d.body.depth };
    rules
        .shared_cells
        .iter()
        .map(|c| (c.id.as_str(), c.design.as_deref()))
        .chain([("bare", rules.bare_design.as_deref())])
        .map(|(id, kind)| {
            let kind = kind?;
            match HomeDesign::built_in_ref(kind) {
                Some(d) => {
                    let street = HomeDesign::street_kind(kind);
                    let by_street = HomeDesign::built_in_ref(&street).map_or_else(|| of(kind.to_string(), d), |s| of(street.clone(), s));
                    Some([of(kind.to_string(), d), by_street])
                }
                None => {
                    log::warn!("data/ship/gen_rules.ron: the {} cells name the {kind} design, which is not built in (data/homes/shipped/{kind}.ron); they stand unplanted", id);
                    None
                }
            }
        })
        .collect()
}

/// Which of `designs` (`cell_designs`) a cell that holds `holds` stands as: its own kind's, or a bare cell's. None for a home's, a town
/// centre's and the herds' grass, which has a fence round it.
pub fn design_of(rules: &GenRules, designs: &[Option<[CellDesign; 2]>], holds: CellKind) -> Option<usize> {
    let bare = rules.shared_cells.len();
    let k = match holds {
        CellKind::Shared(k) if designs.get(k).is_some_and(Option::is_some) => k,
        CellKind::Shared(_) | CellKind::Kept(_) => bare,
        CellKind::Home | CellKind::Centre(_) | CellKind::Grass(_) => return None,
    };
    designs.get(k)?.as_ref().map(|_| k)
}

/// Which of its two designs a shared cell of kind `kind` (`cell_designs`) has in row `row` and column `col`, and whether it stands
/// turned half round (half_turn.rs): its front on the cross path in the column before one, and anywhere else open on its
/// street, which an odd row has on its aft side, as a home there does. So is one before the cross path half way round
/// the ring, where the floor's flat metres start again (floor.rs) and no front walk reaches over.
pub fn shared_cell_faces<'a>(grid: &RingGrid, rules: &GenRules, designs: &'a [Option<[CellDesign; 2]>], kind: usize, row: u64, col: u64) -> Option<(&'a CellDesign, bool)> {
    let [by_path, by_street] = designs.get(kind)?.as_ref()?;
    let before_a_path = (col + 1) % u64::from(rules.grid.block_cells) == 0 && (col + 1) * 2 != grid.cells_around;
    Some(if before_a_path { (by_path, false) } else { (by_street, row % 2 == 1) })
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

/// Another cross path's number, `block` blocks round from Main Street on a ring of `blocks`: 1 is the first past Main Street, 2 the
/// first before it, 3 the second past it, so none moves on a ring of another size, as a home's name does not (`PlotKey`).
fn avenue_at(block: u64, blocks: u64) -> u64 {
    if block * 2 <= blocks { block * 2 - 1 } else { (blocks - block) * 2 }
}

/// The number a person reads for a cross path other than Main Street, from its zone's id. None for every other zone.
pub fn avenue_number(id: &str) -> Option<u64> {
    id.strip_prefix("avenue-")?.parse().ok()
}

/// The place, stop or tram line an id names, and which town centre's it is: ("mall", "-avenue-15") for the mall in the centre past
/// Avenue 15, and ("mall", "") for Main Street's own, whose ids say no more. Every other id comes back whole.
pub fn centre_of(id: &str) -> (&str, &str) {
    match id.rfind("-avenue-") {
        Some(i) if avenue_number(&id[i + 1..]).is_some() => id.split_at(i),
        _ => (id, ""),
    }
}

/// data/ship/shared_places.ron: the shared places of a town centre, each on cells of the ring, and how many centres it has.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPlaces {
    /// How many town centres stand round a ring. The generator reads it, and keeps their cells.
    pub centres: ship_gen::TownCentres,
    pub places: Vec<SharedPlace>,
    /// The tram line under this town's avenue, which calls at the places that are stops (home-grid.md section 12.6, tram.rs). Made by
    /// `load` from data/ways/, never in the file.
    #[serde(skip)]
    pub trams: Vec<TramLine>,
}

/// One shared place: a zone (its `origin` is ignored: the place stands at its cells) and its pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SharedPlace {
    /// Its row pair, counted from the pair nearest halfway along the ring (0), aft positive.
    pub pair: i64,
    /// Which town centres have it, by number: 1 is Main Street's, then on round the ring, so 5 of eight stands opposite. Empty: every
    /// one. Main Street's always does (`TownCentres::from_ron`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub centres: Vec<u64>,
    /// The column it stands in, its centre's: 0 as the file has it, beside Main Street (`round_the_ring`).
    #[serde(skip)]
    pub column: u64,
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
        shared.centres = ship_gen::TownCentres::from_ron(&text).map_err(|e| format!("{SHARED_PLACES_FILE}: {e}"))?;
        if shared.places.iter().any(|p| p.tram_stop.is_some()) {
            let stop = TramStop::load(data_dir)?;
            shared.trams = TramLine::through(&Ways::load(data_dir)?, &shared.places).into_iter().collect();
            for place in &mut shared.places {
                let Some(id) = &place.tram_stop else { continue };
                stop.stand_head(&mut place.zone.body);
                place.below = stop.rooms(id, &place.zone.label).into();
            }
        }
        Ok(shared)
    }

    /// What each place's pictures on the far floor go by (`plot_floor::Deal`), in the file's order: told from a plot's kind, since a
    /// neighbourhood's commons is of the kind "commons" and the Commons is a place of that name.
    pub fn pictures(&self) -> Vec<String> {
        self.places.iter().map(|p| format!("place:{}", p.zone.id)).collect()
    }

    /// The place a picture on the far floor is of, by the name `pictures` gives it.
    pub fn of_picture(&self, name: &str) -> Option<&SharedPlace> {
        let id = name.strip_prefix("place:")?;
        self.places.iter().find(|p| p.zone.id == id)
    }

    /// These places in every town centre of the ring whose column is open: Main Street's as the file has them, then in each
    /// other centre a copy of those it has, in its own column, their ids ending in its avenue (`centre_of`).
    fn round_the_ring(&self, grid: &RingGrid, rules: &GenRules, open: &[u64]) -> SharedPlaces {
        let mut out = self.clone();
        for (k, column) in grid.centre_columns(rules).into_iter().enumerate().filter(|(_, c)| *c != 0 && open.contains(c)) {
            let avenue = avenue_at(column / u64::from(rules.grid.block_cells), grid.blocks);
            let its = |id: &str| format!("{id}-avenue-{avenue}");
            let here = || self.places.iter().zip(&self.centres.places).filter(move |(_, at)| at.stands_in(k)).map(|(p, _)| p);
            out.places.extend(here().map(|p| {
                let mut p = SharedPlace { column, tram_stop: p.tram_stop.as_deref().map(its), ..p.clone() };
                for zone in std::iter::once(&mut p.zone).chain(&mut p.below) {
                    zone.id = its(&zone.id);
                    zone.label = format!("{}, Avenue {avenue}", zone.label);
                }
                p
            }));
            // Its trams call at the stops it has, and a line with one stop goes nowhere.
            let has = |s: &&String| here().any(|p| p.tram_stop.as_ref() == Some(*s));
            let lines = self.trams.iter().map(|l| TramLine { id: its(&l.id), calls_at: l.calls_at.iter().filter(has).map(|s| its(s)).collect(), ..l.clone() });
            out.trams.extend(lines.filter(|l| l.calls_at.len() > 1));
        }
        out
    }
}

/// The world ship's places, read from `data_dir`: the ship drums.ron names, planned by the
/// generator, its first ring's cells holding the shared places and plots of kind `PLOT_KIND` whose
/// doors meet that design's door point. Err says why there is no ship (a file that does not load,
/// a world ship with no ring, a place that does not fit).
pub fn world_ship(data_dir: &Path) -> Result<ShipStructure, String> {
    world_ship_of(data_dir, &Homes::load(data_dir)?)
}

/// How many columns of homes the website's map of the ship holds, the nearest to Main Street. Its two files
/// (data/maps/ship_plan.json and ship_find.json) are a download for everyone who opens the map, and they grow with every home:
/// a whole ring of them would be over ten megabytes.
pub const WEB_COLUMNS: usize = 2;

/// The ship the website's map is written from: a homestead standing on r0-32-0, and the homes of `WEB_COLUMNS`. True when
/// more are open than those.
pub fn web_ship(data_dir: &Path) -> Result<(ShipStructure, bool), String> {
    let mut homes = Homes::load(data_dir)?;
    let partly = homes.columns.len() > WEB_COLUMNS;
    homes.columns.truncate(WEB_COLUMNS);
    let design = HomeDesign::built_in(PLOT_KIND).ok_or_else(|| format!("no {PLOT_KIND} home design is built in"))?;
    Ok((world_ship_of(data_dir, &homes)?.assemble(design, "r0-32-0")?, partly))
}

/// `world_ship` with these homes open.
pub(crate) fn world_ship_of(data_dir: &Path, homes: &Homes) -> Result<ShipStructure, String> {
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
    of_plan(&plan, &data.rules, design.door, &shared, homes, &pod, &cell_designs(&data.rules))
}

/// The places on `plan`'s first ring, in ship metres (its first plot's corner at zero): `shared`'s
/// places on their pairs, a plot on every home cell of the open columns
/// (`homes`) that is left, nearest the ring's middle first, each plot door meeting the design door point `door` (home-local
/// x, z: on the design's x = 0 wall, which faces the street), the streets and the spine; the
/// parks and commons of the open columns where the grid puts them (`designs`, by shared cell kind,
/// `cell_designs`); and `pod`, the home pod, which `assemble` puts under your own plot.
pub fn of_plan(plan: &ShipPlan, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces, homes: &Homes, pod: &HomePod, designs: &[Option<[CellDesign; 2]>]) -> Result<ShipStructure, String> {
    let ring = plan.rings.first().ok_or_else(|| format!("the world ship '{}' has no ring to put homes on", plan.order_id))?;
    let shared = &shared.round_the_ring(&ring.grid, rules, &homes.columns_of(ring.grid.cells_around)?);
    let mut ship = layout(plan, rules, door, shared, homes, designs)?;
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
    // Each ring's homes are counted from its first town hall, and every ring has its towns in the same places.
    let hall = ship.first_town_hall().zip(ship.plots.first().and_then(|p| Some((p.origin.0, PlotKey::of(&p.id)?.row))));
    for map in &mut ship.rings {
        if let Some(((x, z), (corner, row))) = hall {
            map.hall_m = (z + map.cross_m / 2.0, x - f64::from(corner) + map.row_x(row));
        }
    }
    // What lies under it all: every cell the map has as a home has a pod down there.
    let home = |map: &RingMap, row: u64, col: u64| map.kinds.as_bytes().get((row * map.cols + col) as usize).is_some_and(|k| b"htxgn".contains(k));
    let lowest = ship.floor.zip(ship.rings.first()).and_then(|(floor, map)| Lowest::new(ring, rules, floor, pod, |row, col| home(map, row, col)));
    ship.lowest = lowest.map(|mut l| {
        l.open_for(&ship.zones);
        l.close_ends(plan);
        std::sync::Arc::new(l)
    });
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
            // The cell each centre's square lies on, whether its column is open or not; a ship without one counts from its middle.
            let square = |p: &SharedPlace| {
                let square = p.zone.body.zones.iter().find(|z| z.id == SQUARE_ID)?;
                let cells = |m: f32, cell: f64| (f64::from(m) / cell + 1e-3).floor() as u64;
                Some((mid.checked_add_signed(p.pair)? * 2 + cells(square.origin.0, rules.grid.cell_along_m), cells(square.origin.2, rules.grid.cell_around_m)))
            };
            let mut squares: Vec<(u64, u64)> = shared.places.iter().filter(|p| p.column == 0).filter_map(square).flat_map(|(row, col)| g.centre_columns(rules).into_iter().map(move |c| (row, c + col))).collect();
            if squares.is_empty() {
                squares.push((mid * 2, 0));
            }
            RingMap::of(rules, g, i as u64, squares, |k| homes.contains(&k))
        })
        .collect()
}

/// The floor of `plan`'s first ring, its zero at the corner of its first plot: where ship metres are in
/// the plan's.
pub fn floor_of(plan: &ShipPlan, rules: &GenRules, shared: &SharedPlaces, homes: &Homes) -> Result<Floor, String> {
    // No parks: they come after the homes, and the first home's corner is all this needs.
    layout(plan, rules, (0.0, 0.0), shared, homes, &[])?.floor.ok_or_else(|| format!("the world ship '{}' has no floor", plan.order_id))
}

/// The world ship as it is generated from `data_dir`, the data it came from, and its floor ([`floor_of`]).
pub fn world_plan(data_dir: &Path) -> Result<(ShipPlan, GenData, Floor), String> {
    let drums = Drums::load(data_dir)?;
    let data = GenData::load(data_dir)?;
    let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).ok_or_else(|| format!("no order for the world ship '{}'", drums.world_ship))?.1;
    let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
    let floor = floor_of(&plan, &data.rules, &SharedPlaces::load(data_dir)?, &Homes::load(data_dir)?)?;
    Ok((plan, data, floor))
}

/// Every zone of the town centres that stand past Main Street's, (its place's id in the file, its own), each centre's in the file's
/// order: what a file that names a place by its id has to stand again (`MachineHome::all_instances`). None while the columns beside
/// Main Street are the only ones open, which asks nothing of the generator.
pub fn centre_copies(data_dir: &Path) -> Result<Vec<(String, String)>, String> {
    let homes = Homes::load(data_dir)?;
    if homes.columns.iter().all(|c| matches!(c, 0 | -1)) {
        return Ok(Vec::new());
    }
    let (plan, data, _) = world_plan(data_dir)?;
    let Some(ring) = plan.rings.first() else { return Ok(Vec::new()) };
    let stand = SharedPlaces::load(data_dir)?.round_the_ring(&ring.grid, &data.rules, &homes.columns_of(ring.grid.cells_around)?);
    let zones = stand.places.iter().filter(|p| p.column != 0).flat_map(|p| std::iter::once(&p.zone).chain(&p.below));
    Ok(zones.map(|z| (centre_of(&z.id).0.to_string(), z.id.clone())).collect())
}

/// Where the part `id` of `plan` has its middle on the spin axis, for somebody at r0-32-0 on `floor`, ship
/// metres. None for a part the plan does not have, or one that is not a ring or a disc.
pub fn part_centre(plan: &ShipPlan, floor: &Floor, id: &str) -> Option<glam::DVec3> {
    match plan.parts.iter().find(|p| p.id == id)?.shape {
        ship_gen::Shape::Ring { x0, x1, .. } => Some(floor.pose(floor.plate_of(0)).back().point(glam::DVec3::new((x0 + x1) / 2.0, 0.0, 0.0))),
        _ => None,
    }
}

/// The places on `plan`'s first ring, not yet checked (`of_plan` checks them where they stand).
fn layout(plan: &ShipPlan, rules: &GenRules, door: (f32, f32), shared: &SharedPlaces, homes: &Homes, designs: &[Option<[CellDesign; 2]>]) -> Result<ShipStructure, String> {
    let ring = plan.rings.first().ok_or_else(|| format!("the world ship '{}' has no ring to put homes on", plan.order_id))?;
    let g = &ring.grid;
    if g.rows < 2 || g.cells_around == 0 {
        return Err(format!("the world ship '{}' has no cells on its first ring", plan.order_id));
    }
    let grid = &rules.grid;
    let path = grid.path_min_m as f32;
    let (along, around) = (grid.cell_along_m as f32, grid.cell_around_m as f32);
    let pairs = g.rows / 2;
    let mid_pair = g.mid_pair() as i64;
    let pair_at = |offset: i64| -> Result<u64, String> {
        let p = mid_pair + offset;
        if p < 0 || p >= pairs as i64 {
            return Err(format!("pair {offset} from the middle is off the ring's {pairs} pairs"));
        }
        Ok(p as u64)
    };
    let stands = shared.places.iter().map(|p| Ok((pair_at(p.pair)?, p.column))).collect::<Result<Vec<(u64, u64)>, String>>()?;
    // The row pairs something stands on.
    let mut used: std::collections::BTreeSet<u64> = stands.iter().map(|&(pair, _)| pair).collect();
    // The homes: every cell of the open columns the grid gives to nobody else (a town centre's
    // cell, a shared cell, the herds' grass and a kept row hold none), by its row and its column in the grid, the nearest to the town square first (the
    // fore one on a tie, then in the file's order of columns), which is the order they are given out in, so
    // the first to come live near each other. But the very first is the file's first
    // column's own nearest, whatever opens beside it: the ship's metres are measured from its corner.
    let last = g.cells_around - 1;
    let mut cells: Vec<(u64, u64)> = Vec::new();
    let columns = homes.columns_of(g.cells_around)?;
    let kinds = g.cell_kinds(rules);
    let holds = |row: u64, col: u64| kinds[(row * g.cells_around + col) as usize].1;
    for &col in &columns {
        cells.extend((0..pairs * 2).filter(|row| holds(*row, col) == CellKind::Home).map(|row| (row, col)));
    }
    let square = |m: f64| (m * m) as u64;
    cells.sort_by_key(|&(row, col)| {
        let offset = (row / 2) as i64 - mid_pair;
        // The two columns beside Main Street are as near as each other.
        let round = col.min(last - col);
        (square(offset as f64 * (2.0 * grid.cell_along_m + grid.path_min_m)) + square(round as f64 * grid.cell_around_m), offset)
    });
    if let Some(n) = cells.iter().position(|(_, col)| columns.first() == Some(col)) {
        cells[..=n].rotate_right(1);
    }
    // Ship metres: the first plot's row starts at x 0, and column 0 at z 0.
    let &(first_row, _) = cells.first().ok_or_else(|| format!("the world ship '{}' has no plot", plan.order_id))?;
    let floor = Floor::new(ring, ring.x0 + g.row_x(rules, first_row)).ok_or_else(|| format!("the world ship '{}' has no floor on its first ring", plan.order_id))?;
    let x_of = |row: u64| (ring.x0 + g.row_x(rules, row) - floor.origin_x) as f32;
    // The fore edge of a pair's even row.
    let row_x = |pair: u64| x_of(pair * 2);

    let mut zones: Vec<ShipZone> = Vec::new();
    let mut corridors: Vec<ShipCorridor> = Vec::new();
    let mut plots: Vec<Plot> = Vec::new();
    let mut streets = std::collections::BTreeSet::new();
    // The cross paths beside an open column, Main Street (plate 0) among them.
    let mut crossed = std::collections::BTreeSet::from([0]);
    // A street's stretch along a column: the first part from the spine, the second on the spine's other side, and the rest
    // outward from there as the homes on it are named.
    let stretch_id = |path_no: u64, col: u64| match PlotKey::at(0, 0, col, g.cells_around).out {
        0 => format!("street-{path_no}"),
        n => format!("street-{path_no}-part-{}", n + 1),
    };
    // The street of the round path on a pair's fore side along column `col`: a verge between it and the gardens on
    // each side, but none where a shared place stands before it, whose open side it reaches. One that ends at a cross path runs on
    // over that path's verge to its paving.
    let street = |pair: u64, col: u64| -> Result<ShipZone, String> {
        let after_a_place = pair.checked_sub(1).is_some_and(|before| stands.contains(&(before, col)));
        let fore = if after_a_place { 0.0 } else { VERGE_M };
        let plate = floor.plate_of(col);
        let len = if floor.cross_path(plate + 1).is_some() { around + VERGE_M } else { around };
        Ok(ShipZone {
            id: stretch_id(pair, col),
            // The words a person reads are the key `ship_zones.street_n` (`room_types::zone_words`);
            // this is the server's and the build editor's.
            label: format!("Street {}", pair + 1),
            purpose: STREET_PURPOSE.to_string(),
            origin: (row_x(pair) - path + fore, 0.0, floor.plate(plate).z[0] as f32),
            body: open_body(path - fore - VERGE_M, len, WAY_HEIGHT_M)?,
        })
    };

    // The shared places, each on its pair, two rows along and one cell round.
    for (n, (place, &(pair, col))) in shared.places.iter().zip(&stands).enumerate() {
        if stands[..n].contains(&(pair, col)) {
            return Err(format!("{SHARED_PLACES_FILE}: two places on pair {}", place.pair));
        }
        match holds(pair * 2, col) {
            CellKind::Centre(_) => {}
            CellKind::Grass(_) => return Err(format!("{SHARED_PLACES_FILE}: {} is on pair {}, where the herds have their grass ({})", place.zone.id, place.pair, ship_gen::SECTIONS_FILE)),
            _ => return Err(format!("{SHARED_PLACES_FILE}: {} is on pair {} in column {col}, where this ring keeps no cells for a town centre", place.zone.id, place.pair)),
        }
        let b = &place.zone.body;
        if b.width > 2.0 * along + 1e-3 {
            return Err(format!("{SHARED_PLACES_FILE}: {} is {} m along, more than a pair's two rows ({} m)", place.zone.id, b.width, 2.0 * along));
        }
        // The next cell round is another plate, turned from this one.
        if b.depth > around + 1e-3 {
            return Err(format!("{SHARED_PLACES_FILE}: {} is {} m round, more than a cell ({around} m)", place.zone.id, b.depth));
        }
        let mut zone = place.zone.clone();
        let st = street(pair, col)?;
        zone.origin = (row_x(pair), 0.0, st.origin.2);
        corridors.push(ShipCorridor {
            from_zone: st.id.clone(),
            to_zone: zone.id.clone(),
            lat: st.origin.2 + place.door,
            width: crate::ship_structure::default_corridor_width(),
            door_width: crate::ship_structure::default_corridor_door_width(),
            door_height: crate::ship_structure::default_corridor_door_height(),
            // No glass lid: the ring's band roof is the walk's roof (2026-12-19). Its lid is the
            // solid one the show-roof switch alone draws.
            glass_top: false,
        });
        streets.insert(st.id.clone());
        zones.push(st);
        zones.push(zone);
    }

    // The way along the ship at a cross path, by the plate number it lies at.
    let way_id = |n: i64| match floor.cross_path(n).unwrap_or(0) {
        0 => SPINE_ID.to_string(),
        block => format!("avenue-{}", avenue_at(block, g.blocks)),
    };
    let mut paths = std::collections::BTreeSet::new();
    for &(row, col) in &cells {
        let pair = row / 2;
        // Turned half round, its door is on its aft side, to the next pair's street.
        let odd = row % 2 == 1;
        let door_z = if odd { around - door.1 } else { door.1 };
        let z = floor.plate(floor.plate_of(col)).z[0] as f32;
        let path_no = pair + u64::from(odd);
        paths.insert(path_no);
        plots.push(Plot {
            id: PlotKey::at(0, row, col, g.cells_around).to_string(),
            parent: None,
            kind: PLOT_KIND.to_string(),
            origin: (x_of(row), 0.0, z),
            size: (along, PLOT_HEIGHT_M, around),
            door: PlotDoor {
                zone: stretch_id(path_no, col),
                lat: z + door_z,
                width: crate::ship_structure::default_corridor_width(),
                door_width: crate::ship_structure::default_corridor_door_width(),
                door_height: crate::ship_structure::default_corridor_door_height(),
                // No glass lid, as the shared places' walks (above).
                glass_top: false,
            },
            neighbourhood: String::new(),
            turned: odd,
        });
        used.insert(pair);
    }

    // From the first pair a home stands on to the last, and every place joined to them.
    let home_pairs = || cells.iter().map(|(row, _)| row / 2);
    let (mut lo, mut hi) = (home_pairs().min().unwrap_or(mid_pair as u64), home_pairs().max().unwrap_or(mid_pair as u64));
    while lo > 0 && used.contains(&(lo - 1)) {
        lo -= 1;
    }
    while used.contains(&(hi + 1)) {
        hi += 1;
    }
    let drawn: Vec<u64> = used.iter().copied().filter(|p| (lo..=hi).contains(p)).collect();

    // The parks and commons, and the meadow where nothing is built yet (the module's doc): the cells of the open columns that hold no
    // home, on the drawn pairs' rows, column by column and fore first.
    for &col in &columns {
        let plate = floor.plate_of(col);
        let z = floor.plate(plate).z[0] as f32;
        for row in drawn.iter().flat_map(|p| [p * 2, p * 2 + 1]) {
            let Some(k) = design_of(rules, designs, holds(row, col)) else { continue };
            let (Some((d, turned)), Some(Some([named, _]))) = (shared_cell_faces(g, rules, designs, k, row, col), designs.get(k)) else { continue };
            if (named.door.1 - named.depth).abs() > 1e-3 || named.depth > around + 1e-3 {
                return Err(format!(
                    "the {} design's door point ({}, {}) is not at its front (z = its depth, {} m, at most a cell's {around} m), which faces a cross path (ring_plots.rs)",
                    named.kind, named.door.0, named.door.1, named.depth
                ));
            }
            // A walk along the ship's round (a Z run) has an x for its centreline, and one along it a z.
            let (zone, lat) = if d.door.1 == d.depth {
                (way_id(plate + 1), x_of(row) + d.door.0)
            } else {
                let path_no = row / 2 + u64::from(turned);
                paths.insert(path_no);
                (stretch_id(path_no, col), z + if turned { around - d.door.1 } else { d.door.1 })
            };
            plots.push(Plot {
                id: format!("{}-{}", named.kind, PlotKey::at(0, row, col, g.cells_around)),
                parent: None,
                kind: d.kind.clone(),
                origin: (x_of(row), 0.0, z),
                size: (along, PLOT_HEIGHT_M, around),
                door: PlotDoor {
                    zone,
                    lat,
                    width: crate::ship_structure::default_corridor_width(),
                    door_width: crate::ship_structure::default_corridor_door_width(),
                    door_height: crate::ship_structure::default_corridor_door_height(),
                    glass_top: false,
                },
                neighbourhood: String::new(),
                turned,
            });
        }
    }
    // Every street somebody's door is on runs the whole way through the open columns, past the parks too, or a home beyond one
    // would stand on a stretch joined to nothing.
    for &col in &columns {
        let plate = floor.plate_of(col);
        crossed.extend([plate - 1, plate + 1].into_iter().filter(|&n| floor.cross_path(n).is_some()).map(|n| floor.nearest(n)));
        for &path_no in &paths {
            if streets.insert(stretch_id(path_no, col)) {
                zones.push(street(path_no, col)?);
            }
        }
    }

    // The spine: the cross path at the lowest point, from the first street's fore edge to the aft edge of the one
    // past the last pair, its round edge where the streets start. Its other edge leaves the
    // front walks of the cells across it their verge. And every other cross path beside an open column, the same: a street
    // stops at each and goes on past it, so without them nobody would find a way past the first block.
    let x_lo = row_x(lo) - path;
    let x_hi = row_x(hi + 1);
    for &n in &crossed {
        let id = way_id(n);
        let [z0, z1] = floor.plate(n).z;
        zones.push(ShipZone {
            // The words: the keys `ship_zones.spine` and `ship_zones.avenue_n`.
            label: avenue_number(&id).map_or_else(|| "Main Street".to_string(), |n| format!("Avenue {n}")),
            id,
            purpose: STREET_PURPOSE.to_string(),
            origin: (x_lo, 0.0, z0 as f32 + VERGE_M),
            body: open_body(x_hi - x_lo, (z1 - z0) as f32 - VERGE_M, WAY_HEIGHT_M)?,
        });
    }

    // The shared places first, so a guest arrives in the first one's spawn (the Commons, as before).
    zones.sort_by_key(|z| match z.purpose.as_str() {
        STREET_PURPOSE => 1,
        _ => 0,
    });
    let default_plot = plots.first().map(|p| p.id.clone());
    Ok(ShipStructure { zones, corridors, plots, default_plot, districts: Vec::new(), id: plan.order_id.clone(), floor: Some(floor), ..Default::default() })
}

/// The files `world_ship` reads, under the data dir: the world ship's, the generator's, the shared
/// places' and every order (the home design aside). A test that runs on a data folder of its own
/// copies them there with `copy_world_ship_files`.
pub fn world_ship_files(data_dir: &Path) -> Vec<String> {
    let mut files: Vec<String> = [crate::drums::DRUMS_FILE, ship_gen::RULES_FILE, ship_gen::SECTIONS_FILE, ship_gen::ZONE_KINDS_FILE, ship_gen::SPACE_PROGRAM_FILE, SHARED_PLACES_FILE, crate::home_cells::HOMES_FILE, crate::tram::TRAM_STOP_FILE, HOME_POD_FILE]
        .iter()
        .chain(&Ways::FILES)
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

/// Open `n` columns of homes in the copy of the ship's files in `dir` (`copy_world_ship_files`), whatever the shipped file says.
pub fn open_columns_in(dir: &Path, n: usize) -> std::io::Result<()> {
    let file = dir.join(crate::home_cells::HOMES_FILE);
    let text = std::fs::read_to_string(&file)?;
    let lines: Vec<String> = text.lines().map(|l| if l.trim_start().starts_with("columns:") { format!("    columns: {n},") } else { l.to_string() }).collect();
    std::fs::write(&file, lines.join("\n"))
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

    /// How many homes the steel ship's level ground holds: the rows of the two columns beside Main
    /// Street, less the shared places, the pasture and the crossing stairs. (54 until 2026-12-23, when only
    /// the even rows' could be lived in. Worked out apart from this code, from the ring's 16,005 homes; 112 until 2026-12-24, when three rows of the ring were kept free.)
    const HOMES: usize = 106;

    /// The file's homes with the two columns beside Main Street open and no more.
    fn beside_main_street() -> Homes {
        Homes { columns: crate::home_cells::outward(2), ..homes() }
    }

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

    /// The world ship has its places: HOMES homes on both sides of Main Street and about as many again for every two columns
    /// more, each one cell, level with each other, r0-32-0 the default, the homestead going on every one (beside Main Street;
    /// one in each other column, for putting a home on checks the whole ship) with its street, its front walk and its car berth; and every shared place of the file, by its id.
    #[test]
    fn ring_plots_hold_a_homestead_on_every_cell() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let data = GenData::load(&data_dir()).expect("the generator's data");
        let cells: Vec<String> = cell_designs(&data.rules).into_iter().flatten().flatten().map(|d| d.kind).collect();
        assert!(ship.plots.iter().all(|p| p.kind == PLOT_KIND || cells.contains(&p.kind)), "every plot is a home's or a park's or a commons'");
        let homes: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind == PLOT_KIND).collect();
        let mut in_column = std::collections::BTreeMap::new();
        for p in &homes {
            *in_column.entry(PlotKey::of(&p.id).unwrap_or_else(|| panic!("{} names its cell", p.id)).out).or_insert(0usize) += 1;
        }
        assert_eq!((in_column[&0], in_column[&1]), (56, 50), "the homes on each side of Main Street");
        assert_eq!(in_column.len(), crate::ring_plots::tests::homes().columns.len(), "every open column has homes: {in_column:?}");
        assert!(in_column.values().all(|n| *n >= 50), "{in_column:?}");
        assert_eq!((ship.plots[0].id.as_str(), ship.plots[0].origin.0, ship.plots[0].origin.2), ("r0-32-0", 0.0, 0.0));
        assert!(homes.iter().any(|p| p.id == "r0-33-0"), "the one behind it");
        let y = ship.plots[0].origin.1;
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        for p in homes {
            assert!((p.origin.1 - y).abs() < 1e-4, "plot {} stands level with the rest", p.id);
            let key = PlotKey::of(&p.id).unwrap_or_else(|| panic!("{} names its cell", p.id));
            assert_eq!(street_number(&p.door.zone), Some(key.street()), "{}'s door is on its street", p.id);
            assert!(ship.zones.iter().any(|z| z.id == p.door.zone), "{}'s street is there", p.id);
            assert!(ship.plot_door_tube(p, None).is_ok(), "{}'s front walk reaches it", p.id);
            if key.out > 1 && in_column.insert(key.out, 0) == Some(0) {
                continue;
            }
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

    /// EVERYTHING STANDS LEVEL ON THE FLOOR (2026-12-23, ship-generator.md section 11): every plot, street
    /// and place at y 0, whole half metres from r0-32-0's corner, each inside one plate of the ring, so none of it
    /// floats and none of it steps (a street across Main Street runs on over its verge, 1 m). The pods and the stations' feet stand on the lowest floor,
    /// as its freight lanes do (their top LEVEL_M over it), and the stations and their platforms hang with the trams.
    #[test]
    fn ring_plots_stand_on_the_floor() {
        let ship = world_ship(&data_dir()).expect("the world ship's places");
        let (plan, data, floor) = world_plan(&data_dir()).expect("its plan");
        assert_eq!(ship.floor, Some(floor), "the ship says where its floor is");
        assert_eq!(ship.plots[0].origin, (0.0, 0.0, 0.0), "r0-32-0's corner is the zero of ship metres");
        let on_one_plate = |id: &str, z: f32, depth: f32| {
            let (z0, z1) = (f64::from(z), f64::from(z + depth));
            let plate = floor.plate(floor.plate_at((z0 + z1) / 2.0));
            // The tram's platforms run along the joint beside Main Street, 1 m of their 3 on the other side
            // of it, where the floor under them is 1.4 cm off theirs.
            let platform = id.ends_with("-platform");
            let over = if platform || id.contains("-part-") { f64::from(VERGE_M) } else { 0.0 };
            let under = if platform { f64::from(VERGE_M) } else { 0.0 };
            assert!(z0 >= plate.z[0] - under - 1e-3 && z1 <= plate.z[1] + over + 1e-3, "{id} at {z} for {depth} m is over the edge of its plate, {:?}", plate.z);
        };
        for p in &ship.plots {
            assert_eq!(p.origin.1, 0.0, "{} stands on the ways' top", p.id);
            assert_eq!(((2.0 * p.origin.0).fract(), (2.0 * p.origin.2).fract()), (0.0, 0.0), "{} starts at {:?}, no whole half metre", p.id, p.origin);
            on_one_plate(&p.id, p.origin.2, p.size.2);
        }
        // On the lower deck: the places under a shared place (the station), and every home's pod.
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let below: Vec<&str> = shared.places.iter().flat_map(|p| &p.below).map(|z| z.id.as_str()).collect();
        assert!(below.contains(&"town-station") && below.contains(&"town-foot"), "the central station is under the square: {below:?}");
        let hung = ship.lowest.as_ref().expect("the lowest floor").hung_y as f32;
        let pod = ship.pod.as_ref().expect("the ship's home pod");
        let pods: Vec<ShipZone> = ship.plots.iter().filter(|p| p.kind == PLOT_KIND).map(|p| pod.under(p)).collect();
        let under = -(data.rules.stack.deck_m + data.rules.stack.underside_m) as f32;
        for z in ship.zones.iter().chain(&pods) {
            let at = match below.contains(&z.id.as_str()) {
                true if crate::tram::is_foot(&z.id) => under,
                true => hung,
                false if pod_plot(&z.id).is_some() => under,
                false => 0.0,
            };
            assert!((z.origin.1 - at).abs() < 1e-3, "{} stands at {} m, not {at}", z.id, z.origin.1);
            on_one_plate(&z.id, z.origin.2, z.body.depth);
        }
        // And there it is on the ring's own floor: r0-32-0's corner over the circle its deck is on.
        let corner = floor.to_plan(glam::DVec3::ZERO);
        assert!((plan.rings[0].radius_m - corner.y.hypot(corner.z) - ship_gen::LEVEL_M).abs() < 1e-4, "{corner}");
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
        assert!(ship.zones.iter().all(|z| pod_plot(&z.id).is_none()), "the ship with nobody's home on it builds no pod");
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            let z = pod.under(p);
            assert_eq!(pod_plot(&z.id), Some(p.id.as_str()));
            let corner = if p.half_turn() { glam::Vec3::new(pod.body.width, 0.0, pod.body.depth) } else { glam::Vec3::ZERO };
            let want = p.home_to_ship(glam::Vec3::from(pod.at) + corner);
            assert!((z.origin_vec() - want).length() < 1e-3, "{}'s pod stands at the pod file's corner under it", p.id);
            assert!((pod.at.1 + 18.0).abs() < 1e-6, "the pod is 18 m down");
            // The pod's lift, in the home's own metres, is in the house's lift room: centred across
            // it, and inside it along its depth (no body fits beside it at either end, below).
            let lift = z.body.structures.iter().find(|s| s.id == "lift").expect("the pod's lift").pos;
            let at = p.ship_to_home(z.origin_vec() + glam::Vec3::from(lift));
            let (lx, lz) = (at.x, at.z);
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

    /// THE PARKS AND COMMONS (home-grid.md rung 9, 2026-12-20; in every open column since 2026-12-24). With the park's
    /// and the commons' built-in designs (data/homes/shipped/park.ron and commons.ron, each door in
    /// the middle of its front), the cells the grid shares in the open columns stand as plots of
    /// that kind, at the homes' height, each open on the way it faces: Main Street across from column 0, an avenue in
    /// the column before one, and its own street anywhere else. No start
    /// offers their kind; the homes and r0-32-0 are as before. A design whose
    /// door is not at its front (a made-up one here) is refused, saying so.
    #[test]
    fn the_parks_and_commons_stand_in_every_open_column() {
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
        let bare = data.rules.bare_design.as_deref().expect("a cell with nothing on it has a design");
        assert!(designs.len() == data.rules.shared_cells.len() + 1 && designs.last().is_some_and(Option::is_some), "the design {bare} is built in");
        let made_up = |door: (f32, f32)| -> Vec<Option<[CellDesign; 2]>> {
            data.rules.shared_cells.iter().map(|c| c.design.as_ref().map(|k| [(); 2].map(|_| CellDesign { kind: k.clone(), door, depth: around }))).collect()
        };
        let ship = of_plan(&plan, &data.rules, design.door, &shared, &beside_main_street(), &pod, &designs).expect("the ship with its parks");
        let parks: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind != PLOT_KIND).collect();
        let ids: Vec<&str> = parks.iter().map(|p| p.id.as_str()).filter(|id| !id.starts_with(bare)).collect();
        assert_eq!(ids, ["park-r0-21-1", "park-r0-26-1", "park-r0-31-1", "park-r0-36-1", "commons-r0-41-1", "commons-r0-46-1"], "what the steel ship shares on either side of Main Street");
        assert_eq!(ship.plots.iter().filter(|p| p.kind == PLOT_KIND).count(), HOMES, "the homes as before");
        assert_eq!(ship.default_plot.as_deref(), Some("r0-32-0"));
        let starts = crate::starts::Starts::load(&data_dir());
        assert!(ship.plots.iter().filter(|p| p.kind == PLOT_KIND).all(|p| shared_cell_plot(&p.id).is_none()), "a home's id names no shared cell");
        // In a whole block past Main Street and the one across it, and at the ring's far side: each stands where the grid shares its
        // cell, and opens on the way it faces, a verge off.
        let g = &plan.rings[0].grid;
        let more = Homes { columns: vec![0, -1, 1, 2, 3, 4, -2, -3, -4, 127, -128], ..homes() };
        let wide = of_plan(&plan, &data.rules, design.door, &shared, &more, &pod, &designs).expect("the ship with more columns");
        let mut on = std::collections::BTreeMap::<&str, u32>::new();
        for p in ship.plots.iter().chain(&wide.plots).filter(|p| p.kind != PLOT_KIND) {
            assert!(p.origin.1.abs() < 1e-4, "{} stands at the homes' height", p.id);
            let of = if ship.plots.iter().any(|q| std::ptr::eq(q, p)) { &ship } else { &wide };
            let walk = of.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)).unwrap_or_else(|e| panic!("{}'s front walk: {e}", p.id));
            assert!((walk.end - walk.start - VERGE_M).abs() < 1e-3, "{}'s walk crosses a verge, {} m", p.id, walk.end - walk.start);
            let ground = walk.ground.unwrap_or_else(|| panic!("{} is shut", p.id));
            assert!(starts.starts.iter().all(|s| s.plot_kind != p.kind), "no start offers {}'s kind, so nobody claims it", p.id);
            let (kind, key) = shared_cell_plot(&p.id).expect("its kind and cell");
            let col = key.column(g.cells_around).expect("on the ring");
            match g.cell_kind(&data.rules, key.row, col) {
                CellKind::Shared(k) => assert_eq!(data.rules.shared_cells[k].design.as_deref().unwrap_or(bare), kind, "{}'s cell", p.id),
                CellKind::Kept(_) => assert_eq!(kind, bare, "{}'s cell", p.id),
                other => panic!("{} stands on a cell of {other:?}", p.id),
            }
            let (way, open) = match col {
                255 => ("Main Street", p.size.0),
                3 | 251 => ("an avenue", p.size.0),
                _ => ("its street", p.size.2),
            };
            let zone = p.door.zone.as_str();
            let right = match way {
                "Main Street" => zone == SPINE_ID,
                "an avenue" => avenue_number(zone).is_some(),
                _ => street_number(zone) == Some(key.street()),
            };
            assert!(right, "{} in column {col} opens on {zone}, not {way}", p.id);
            assert!(ground.hi - ground.lo >= open - 1e-3, "{} is open for {} of its {open} m", p.id, ground.hi - ground.lo);
            *on.entry(way).or_default() += 1;
        }
        println!("parks and commons by the way they open on: {on:?}");
        assert_eq!(on.len(), 3, "{on:?}");
        let err = of_plan(&plan, &data.rules, design.door, &shared, &homes(), &pod, &made_up((0.0, around / 2.0))).expect_err("a door facing a street, not Main Street");
        assert!(err.contains("not at its front"), "{err}");
    }

    /// A HOME IN ANY COLUMN (2026-12-23): with columns open all round the ring, up its two sides and at the far side
    /// of it, every home's corner is where the grid has its cell, on the floor there; its door is on its street,
    /// past it and as long as it; and the homestead goes on it.
    #[test]
    fn a_home_can_stand_in_any_column_of_the_ring() {
        let (plan, data, _) = world_plan(&data_dir()).expect("the world ship");
        let g = &plan.rings[0].grid;
        let columns = [0, -1, 1, 3, 4, 63, 125, 126, -100];
        let open = Homes { columns: columns.to_vec(), ..homes() };
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let ship = of_plan(&plan, &data.rules, design.door, &shared, &open, &pod, &cell_designs(&data.rules)).expect("the ship");
        let floor = ship.floor.expect("its floor");
        let mut count = std::collections::BTreeMap::new();
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            let key = PlotKey::of(&p.id).unwrap_or_else(|| panic!("{} names no cell", p.id));
            let col = key.column(g.cells_around).unwrap_or_else(|| panic!("{} is off the ring", p.id));
            let n: &mut u32 = count.entry(col).or_default();
            *n += 1;
            let corner = floor.to_plan(glam::Vec3::from(p.origin).as_dvec3());
            let (round, along) = (corner.z.atan2(-corner.y).rem_euclid(std::f64::consts::TAU) * g.radius_m, corner.x - plan.rings[0].x0);
            assert!((round - g.cell_s(col)).abs() < 0.01 && (along - g.row_x(&data.rules, key.row)).abs() < 1e-3, "{} starts {round} m round and {along} m along", p.id);
            assert!((g.radius_m - corner.y.hypot(corner.z) - ship_gen::LEVEL_M).abs() < 1e-3, "{} is off the floor", p.id);
            let street = ship.zones.iter().find(|z| z.id == p.door.zone).unwrap_or_else(|| panic!("{} has no street", p.id));
            assert_eq!((street_number(&street.id), street.origin.2), (Some(key.street()), p.origin.2), "{}'s street", p.id);
            assert!(street.body.depth >= p.size.2, "{}'s street runs past it", p.id);
            // Putting a home on one plot checks the whole ship, so one a column.
            if *n == 1 {
                let home = ship.clone().assemble(design.clone(), &p.id);
                assert!(home.is_ok(), "the homestead goes on {}: {:?}", p.id, home.err());
            }
        }
        assert_eq!(count.len(), columns.len(), "a home in every open column: {count:?}");
        assert!(count.values().all(|n| *n >= 25), "{count:?}");
    }

    /// MORE COLUMNS, MORE HOMES, THE NEAREST FIRST (2026-12-23, ship-generator.md section 11, F4). Each column opened adds its
    /// homes and leaves every other's name and place as they were; homes are given out from the town square outward, so
    /// with twelve columns open the first hundred stand within 350 m of it. What each number of columns costs a game is
    /// said, not held to a figure: the time to make the ship, its own meshes (their bytes are its share of video memory:
    /// the dozen homes that stand and the ring's copies are as many whatever is open), its walls, doors and rooms. Its draws
    /// are as many whatever is open: the floors of one look are drawn together (home_meshes.rs `shell_parts`). Counted
    /// 2026-12-23 with one draw a floor: 174 with two columns open, 317 with six and 533 with twelve.
    #[test]
    fn a_column_opened_adds_its_homes_and_moves_no_other() {
        let (plan, data, _) = world_plan(&data_dir()).expect("the world ship");
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let mut before: Option<ShipStructure> = None;
        let mut draws = std::collections::BTreeSet::new();
        for n in [1_u32, 3, 6] {
            let open = Homes { columns: crate::home_cells::outward(2 * n), ..homes() };
            let clock = std::time::Instant::now();
            let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
            let ship = of_plan(&plan, &data.rules, design.door, &shared, &open, &pod, &cell_designs(&data.rules)).expect("the ship");
            let made = ms(clock);
            let ship = ship.assemble(design.clone(), "r0-32-0").expect("a home on it");
            let assembled = ms(clock) - made;
            let _ = ship.meshes_in_two(None);
            let clock = std::time::Instant::now();
            let own = ship.meshes_in_two(None).own;
            let meshes = ms(clock);
            let clock = std::time::Instant::now();
            let (walls, sight) = (crate::wall_collision::ship_wall_segments(&ship).len(), crate::wall_collision::ship_sight_segments(&ship).len());
            let walls_ms = ms(clock);
            let doors = crate::door_panels::ship_panel_placements(&ship).len();
            let mut parts: Vec<(usize, usize)> = own.floors.iter().map(|f| (f.0.len(), f.1.len())).collect();
            parts.extend(own.material_walls.iter().map(|w| (w.0.len(), w.1.len())));
            parts.extend(own.trim.iter().map(|t| (t.verts.len(), t.indices.len())));
            parts.extend([&own.walls, &own.windows, &own.mirrors, &own.ceilings, &own.ceilings_opaque, &own.roof_frame].map(|m| (m.0.len(), m.1.len())));
            parts.retain(|p| p.1 > 0);
            let triangles = parts.iter().map(|p| p.1 / 3).sum::<usize>();
            let bytes = parts.iter().map(|p| p.0 * std::mem::size_of::<humanity_core::vertex::Vertex>() + p.1 * 4).sum::<usize>();
            let floors: Vec<String> = own.floors.iter().filter(|f| !f.1.is_empty()).map(|f| format!("{:?} {}", f.2, f.3)).collect();
            let looks: std::collections::BTreeSet<&String> = floors.iter().collect();
            let drawn = parts.len() - floors.len() + looks.len();
            draws.insert(drawn);
            let written = ron::ser::to_string(&ship.ship_file()).expect("the ship is written").len();
            let clock = std::time::Instant::now();
            let (ways, _) = crate::route::Ways::build(&ship, &[], &[]);
            let ways_ms = ms(clock);
            let of_homes = |s: &ShipStructure| s.plots.iter().filter(|p| p.kind == PLOT_KIND).map(|p| (p.id.clone(), p.origin, p.door.lat)).collect::<Vec<_>>();
            let homes = of_homes(&ship);
            println!(
                "OPEN COLUMNS {}: {} homes, {} shared cells; the ship {made:.0} ms, a home on it {assembled:.0} ms; its own {} places, {} rooms, {} draws, {triangles} triangles and {:.2} MB of meshes in {meshes:.0} ms; {walls} walls you walk into and {sight} you cannot see through in {walls_ms:.1} ms, {doors} doors; {} KB written out; the ways to walk: {} places, {} points and {} lines in {ways_ms:.0} ms",
                2 * n,
                homes.len(),
                ship.plots.len() - homes.len(),
                ship.zones.len(),
                own.room_info.len(),
                drawn,
                bytes as f64 / 1e6,
                written / 1000,
                ways.places.len(),
                ways.nodes.len(),
                ways.edges.len()
            );
            assert!(homes.len() >= HOMES + (2 * n as usize - 2) * 50, "{} homes in {} columns", homes.len(), 2 * n);
            assert_eq!(homes[0].0, "r0-32-0", "metres are counted from the same corner");
            if let Some(b) = &before {
                let now: std::collections::BTreeMap<_, _> = homes.iter().map(|h| (&h.0, h)).collect();
                for h in &of_homes(b) {
                    assert_eq!(now.get(&h.0), Some(&h), "{} moved as a column opened", h.0);
                }
            }
            if n == 6 {
                let square = ship.zones.iter().find(|z| z.id == "town-centre").expect("the town square").origin_vec();
                let far = homes[..100].iter().map(|h| glam::Vec3::from(h.1).distance(square)).fold(0.0_f32, f32::max);
                assert!(far < 350.0, "the hundredth home is {far:.0} m from the square");
            }
            before = Some(ship);
        }
        assert_eq!(draws.len(), 1, "opening columns adds draws: {draws:?}");
    }

    /// EIGHT TOWN CENTRES STAND EVENLY ROUND THE RING (the operator, 2026-12-23: "Let's do 8. That way the drum divides evenly
    /// easily."). The grid keeps twelve cells for each, every eighth cross path, whichever columns are open; and a centre whose column is
    /// open has every place Main Street's has, as far along the ship and as far past its own cross path, its trams calling at its
    /// own stops, and a home can still be put on.
    #[test]
    fn a_town_centre_stands_past_every_eighth_cross_path() {
        let (plan, data, _) = world_plan(&data_dir()).expect("the world ship");
        let g = &plan.rings[0].grid;
        let columns = g.centre_columns(&data.rules);
        assert_eq!(columns, (0..8).map(|k| k * 32).collect::<Vec<u64>>());
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let kept: Vec<(u64, u64)> = g.cell_kinds(&data.rules).into_iter().filter(|(_, k)| matches!(k, CellKind::Centre(_))).map(|(cell, _)| cell).collect();
        assert_eq!(kept.len(), (0..8).map(|k| 2 * shared.centres.places.iter().filter(|p| p.stands_in(k)).count()).sum::<usize>());
        assert_eq!(kept.len() as u64, g.centre);

        let open = Homes { columns: vec![0, -1, 32, -32], ..homes() };
        let design = HomeDesign::built_in(PLOT_KIND).expect("the homestead is built in");
        let pod = HomePod::load(&data_dir()).expect("home_pod.ron");
        let ship = of_plan(&plan, &data.rules, design.door, &shared, &open, &pod, &cell_designs(&data.rules)).expect("the ship");
        let floor = ship.floor.expect("its floor");
        let round = |z: &ShipZone| {
            let p = floor.to_plan(z.origin_vec().as_dvec3());
            p.z.atan2(-p.y).rem_euclid(std::f64::consts::TAU) * g.radius_m
        };
        let zone = |id: &str| ship.zones.iter().find(|z| z.id == id).unwrap_or_else(|| panic!("no {id}"));
        for (col, at) in [(32, "-avenue-15"), (224, "-avenue-16")] {
            for p in &shared.places {
                for z in std::iter::once(&p.zone).chain(&p.below) {
                    let (ours, its) = (zone(&z.id), zone(&format!("{}{at}", z.id)));
                    assert_eq!((centre_of(&its.id), centre_of(&ours.id)), ((z.id.as_str(), at), (z.id.as_str(), "")));
                    assert_eq!((its.origin.0, its.origin.1, &its.purpose), (ours.origin.0, ours.origin.1, &ours.purpose), "{}", its.id);
                    let past = (round(its) - round(ours)).rem_euclid(g.radius_m * std::f64::consts::TAU);
                    assert!((past - g.cell_s(col) + g.cell_s(0)).abs() < 0.05, "{} is {past} m round from {}", its.id, ours.id);
                }
            }
        }
        assert_eq!(ship.zones[0].id, "commons", "a guest still arrives beside Main Street");
        let stops: Vec<usize> = ship.trams.iter().map(|l| ship.tram_places(l).len()).collect();
        assert_eq!(stops, [3, 3, 3], "each centre's trams call at its own three stops");
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            let key = PlotKey::of(&p.id).expect("a home names its cell");
            let cell = (key.row, key.column(g.cells_around).expect("on the ring"));
            assert!(!kept.contains(&cell), "{} stands where a town centre does", p.id);
        }
        ship.assemble(design, "r0-32-0").expect("a home goes on with three centres standing");
    }

    /// A PLACE SAYS WHICH CENTRES HAVE IT (Homesteads, 2026-12-24: the centre opposite Main Street's gets what the other six do not). In
    /// a centre without it its cells are the ring's again, no machine of it stands there, and no tram calls at its stop.
    #[test]
    fn a_place_stands_in_the_centres_it_names() {
        let (plan, mut data, _) = world_plan(&data_dir()).expect("the world ship");
        let g = plan.rings[0].grid.clone();
        let mut shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let n = shared.places.iter().position(|p| p.tram_stop.as_deref() == Some("hub")).expect("the stop at the hub's end");
        shared.places[n].centres = vec![1, 5];
        shared.centres.places[n].centres = vec![1, 5];
        data.rules.centres = shared.centres.clone();
        let row = ((g.mid_pair() as i64 + shared.places[n].pair) * 2) as u64;
        let kept: Vec<bool> = g.centre_columns(&data.rules).iter().map(|&c| matches!(g.cell_kind(&data.rules, row, c), CellKind::Centre(_))).collect();
        assert_eq!(kept, [true, false, false, false, true, false, false, false]);

        let stand = shared.round_the_ring(&g, &data.rules, &[0, 32, 128]);
        let id = shared.places[n].zone.id.as_str();
        let of: Vec<&str> = stand.places.iter().filter(|p| centre_of(&p.zone.id).0 == id).map(|p| p.zone.id.as_str()).collect();
        assert_eq!(of, [id.to_string(), format!("{id}-avenue-63")]);
        assert_eq!(stand.trams.iter().map(|l| l.calls_at.len()).collect::<Vec<_>>(), [3, 2, 3], "the centre without the stop has two");

        let file = |centres: &str| format!("(centres: (from_radius_m: 0.0, round_a_ring: 8), places: [(pair: 0, centres: {centres})])");
        assert!(ship_gen::TownCentres::from_ron(&file("[1, 5]")).is_ok());
        for wrong in ["[5]", "[0, 1]", "[1, 9]"] {
            assert!(ship_gen::TownCentres::from_ron(&file(wrong)).is_err(), "{wrong}");
        }
    }

    /// A FURTHER TOWN CENTRE HAS THE MACHINES OF MAIN STREET'S: the ship file's rows once, stood again in each centre that stands, at the
    /// same spot of the same place and by an id of their own, which nothing edits. Beside Main Street alone there are the file's
    /// rows and no more.
    #[test]
    fn a_further_town_centre_has_its_machines() {
        use crate::machines::{MachineHome, MachineInstance};
        let dir = std::env::temp_dir().join(format!("humanity_centres_{}", std::process::id()));
        copy_world_ship_files(&data_dir(), &dir).expect("copy the ship's files");
        open_columns_in(&dir, 2).expect("write homes.ron");
        let one = MachineHome::load_ship(&dir).expect("the ship's machines");
        assert!(one.ship_part.centres.is_empty() && one.all_instances().iter().all(|i| centre_of(&i.id).1.is_empty()));
        open_columns_in(&dir, 66).expect("write homes.ron");
        let ship = world_ship(&dir).expect("the ship with 66 columns open");
        let all = MachineHome::load_ship(&dir).expect("its machines");
        std::fs::remove_dir_all(&dir).ok();

        let rows = one.all_instances();
        let now = all.all_instances();
        let shared: std::collections::BTreeSet<&str> = all.ship_part.centres.iter().map(|(place, _)| place.as_str()).collect();
        let again = rows.iter().filter(|i| shared.contains(i.zone.as_str())).count();
        assert!(again > 150, "{again} machines stand in a town centre");
        assert_eq!(now.len(), rows.len() + 2 * again, "once more in each of the two centres");
        let ids: std::collections::BTreeSet<&str> = now.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids.len(), now.len(), "each by an id of its own");
        let placed = all.placements(&Default::default(), Some(&ship.zone_rects()));
        let at: std::collections::HashMap<&str, (f32, f32, f32)> = placed.iter().map(|p| (p.id.as_str(), p.pos)).collect();
        let origin = |i: &MachineInstance| ship.zones.iter().find(|z| z.id == i.zone).unwrap_or_else(|| panic!("{} stands in {}, not aboard", i.id, i.zone)).origin;
        for i in now.iter().filter(|i| !centre_of(&i.id).1.is_empty()) {
            let first = rows.iter().find(|r| r.id == centre_of(&i.id).0).unwrap_or_else(|| panic!("{} is no row's", i.id));
            let (a, b, o, p) = (at[i.id.as_str()], at[first.id.as_str()], origin(i), origin(first));
            let off = [a.0 - o.0 - (b.0 - p.0), a.1 - o.1 - (b.1 - p.1), a.2 - o.2 - (b.2 - p.2)];
            assert!(off.iter().all(|d| d.abs() < 0.01), "{} stands {off:?} m from {}'s spot", i.id, first.id);
            assert!(all.is_locked(&i.id), "{} is no row to edit", i.id);
            assert_eq!(all.kind_of(&i.id), Some(i.machine.as_str()), "what {} is, asked by its id", i.id);
        }
        // Its pipes too, between its own machines.
        let (file, pipes) = (one.all_connections(), all.all_connections());
        assert!(!file.is_empty() && pipes.len() == 3 * file.len(), "{} pipes of the file's {}", pipes.len(), file.len());
        assert!(pipes.iter().all(|c| centre_of(&c.from).1 == centre_of(&c.to).1 && at.contains_key(c.from.as_str()) && at.contains_key(c.to.as_str())));
        // And its screens show its own cameras, each with a cable of its own.
        let shows = |i: &&MachineInstance| i.screen_source.as_deref().is_some_and(|s| s.starts_with("camera:"));
        for screen in now.iter().filter(shows) {
            let camera = screen.screen_source.as_deref().and_then(|s| s.strip_prefix("camera:")).unwrap();
            assert_eq!(centre_of(camera).1, centre_of(&screen.id).1, "{} shows {camera}", screen.id);
            assert!(at.contains_key(camera), "{} shows {camera}, which stands nowhere", screen.id);
            assert!(pipes.iter().any(|c| c.from == camera || c.to == camera), "{camera} has no cable");
        }
        assert_eq!(now.iter().filter(shows).count(), 3 * rows.iter().filter(shows).count());
        assert!(rows.iter().filter(shows).count() > 0, "the ship's screens that show a camera are read");
        // The list for the website's map, on a ship whose further columns are shut: Main Street's machines and nobody else's.
        // The app makes that list; a server's build has no `finds`.
        #[cfg(feature = "native")]
        {
            let shut = world_ship(&data_dir()).expect("the ship with 2 columns open");
            let (things, prints) = crate::finds::things_of(&all, &shut);
            assert_eq!((things.len(), prints.len()), { let (a, b) = crate::finds::things_of(&one, &shut); (a.len(), b.len()) });
        }
    }

    /// A SHARED PLACE'S OPEN SIDE MEETS THE STREET PAST IT: the Commons' green, the square and the mall each lie open to the next
    /// street round their aft side, with no verge between, so people walk straight in and Directions say so.
    ///
    /// Seen red 2026-12-24 with a verge on both sides of every street, in the Map's directions: "Street 15, 27 m", "Main Street,
    /// 39 m", "The Commons, 2 m" from half a metre outside the Commons.
    #[test]
    fn a_shared_places_open_side_meets_the_street_past_it() {
        let ship = world_ship(&data_dir()).expect("the world ship");
        let mut met = Vec::new();
        for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| z.purpose != STREET_PURPOSE && z.origin.1 == 0.0) {
            let edge = z.origin.0 + z.body.width;
            let past = |s: &ShipZone| s.purpose == STREET_PURPOSE && s.origin.2 == z.origin.2 && (-1e-3..6.0).contains(&(s.origin.0 - edge));
            let Some(st) = ship.zones.iter().position(past) else { continue };
            assert!(ship.open_span_joins(zi).iter().any(|(k, _)| *k == st), "{} is {edge} m aft and {} starts at {}: nothing joins them", z.id, ship.zones[st].id, ship.zones[st].origin.0);
            met.push(z.id.as_str());
        }
        for id in ["commons", "town-centre", "mall"] {
            assert!(met.contains(&id), "no street past {id}: {met:?}");
        }
    }

    /// Every street is a walk from Main Street: from the spine, along what is open to what (`open_span_joins`), every stretch of
    /// every street is reached and every other cross path, whatever number of columns is open, and all of them level; so every
    /// door is a walk from every other. (Until 2026-12-23 Main Street ran past the twelve homes alone, and the streets at the
    /// tram line's two ends lay off it.)
    ///
    /// Seen red 2026-12-23 with twelve columns open, before the other cross paths were places: `every_find_but_a_hangar_is_reached`
    /// said "no way reaches 271 of 1018", every home past the first block.
    #[test]
    fn every_street_meets_the_spine() {
        let file = homes();
        for open in [file.columns.clone(), crate::home_cells::outward(3), crate::home_cells::outward(12)] {
            let ship = world_ship_of(&data_dir(), &Homes { columns: open.clone(), ..file.clone() }).expect("the world ship's places");
            let index = crate::zone_finder::ZoneIndex::of(&ship);
            let zones = index.on(&ship);
            let spine = zones.index_of(SPINE_ID).expect("the spine");
            let ways: Vec<usize> = (0..ship.zones.len()).filter(|&i| ship.zones[i].purpose == STREET_PURPOSE).collect();
            let homes = || ship.plots.iter().filter(|p| p.kind == PLOT_KIND);
            assert!(homes().all(|p| zones.index_of(&p.door.zone).is_some_and(|z| ways.contains(&z))), "a street for every home");
            let (mut reached, mut next) = (std::collections::BTreeSet::from([spine]), vec![spine]);
            while let Some(zi) = next.pop() {
                next.extend(ship.open_span_joins_by(&zones, zi).into_iter().map(|(zj, _)| zj).filter(|zj| ways.contains(zj) && reached.insert(*zj)));
            }
            let off: Vec<&str> = ways.iter().filter(|&w| !reached.contains(w)).map(|&w| ship.zones[w].id.as_str()).collect();
            assert!(off.is_empty(), "{} columns open: no way from Main Street to {off:?}", open.len());
            assert!(ways.iter().all(|&w| ship.zones[w].origin.1 == ship.zones[spine].origin.1), "a step between two streets");
            let by_tram: Vec<_> = ship.trams.iter().flat_map(|l| ship.tram_places(l)).collect();
            assert_eq!(by_tram.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), ["fore-green", "town-centre", "hub-green"]);
            // A cross path for each block an open column stands at the end of.
            let avenues: Vec<u64> = ship.zones.iter().filter_map(|z| avenue_number(&z.id)).collect();
            let ends = |c: &i64| [c.rem_euclid(4) == 0, c.rem_euclid(4) == 3];
            let want = open.iter().any(|c| *c != 0 && *c != -1 && ends(c).contains(&true));
            assert_eq!(!avenues.is_empty(), want, "{open:?}: {avenues:?}");
        }
        // Their numbers go outward, the two sides taking turns, and none moves when the ring has more of them.
        for blocks in [63, 64] {
            assert_eq!([1, blocks - 1, 2, blocks - 2].map(|b| avenue_at(b, blocks)), [1, 2, 3, 4], "{blocks} cross paths");
            let mut all: Vec<u64> = (1..blocks).map(|b| avenue_at(b, blocks)).collect();
            all.sort_unstable();
            assert_eq!(all, (1..blocks).collect::<Vec<u64>>());
        }
    }

    /// THE TURNED ROOF'S COLUMNS AND THE CAR BERTHS (master plan 1.21, question 40, 2026-12-21).
    /// Where the vaults run round the ring, the roof's columns stand in every third street, 2 m
    /// square every 21 m round (684 under each valley on the steel ship), and the homestead parks
    /// its vehicles in the near half of its street (`HomeDesign::berth`, BUG-578). Every drawn
    /// homestead's berth on an even row, measured against every column's footprint on the floor, ship metres:
    /// the berth must stand clear of them all. AN ODD ROW'S ARE COUNTED AND SAID, NOT REFUSED: those homes stand
    /// half round, no even spacing under 57 m clears both, and the roof's width is being chosen (master plan
    /// question 43): the narrow roof's columns stand on the back fences, the wide one's would go two to a home.
    /// Seen red 2026-12-21 with the columns every 21 m round:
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
        let ship = of_plan(&plan, &data.rules, design.door, &shared, &homes(), &pod, &cell_designs(&data.rules)).expect("the world ship");
        let floor = ship.floor.expect("its floor");
        let ((bx0, bz0), (bx1, bz1)) = design.berth.expect("the homestead names its berth").rect();
        let columns = plan.parts.iter().find(|q| q.role == "roof_columns" && q.id.starts_with("car0.ring0")).map(|q| q.shape.clone());
        let Some(ship_gen::Shape::Posts { x0, pitch_m, count_along, count_around, phase, width_m, r_out, .. }) = columns else { panic!("ring 0's roof has columns") };
        let (tau, hw) = (std::f64::consts::TAU, width_m / 2.0);
        let (mut clashes, mut across) = (Vec::new(), Vec::new());
        for p in ship.plots.iter().filter(|p| p.kind == PLOT_KIND) {
            let clashes = if p.half_turn() { &mut across } else { &mut clashes };
            // The berth on the floor: x along the axis, s metres round from the lowest point.
            let ends = [(bx0, bz0), (bx1, bz1)].map(|(x, z)| p.home_to_ship(glam::Vec3::new(x, 0.0, z)));
            let (lo, hi) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            let (xa, xb) = (f64::from(lo.x), f64::from(hi.x));
            let round = |z: f32| {
                let q = floor.to_plan(glam::DVec3::new(0.0, 0.0, f64::from(z)));
                q.z.atan2(-q.y) * r_out
            };
            let (sa, sb) = (round(lo.z), round(hi.z));
            for j in 0..count_along {
                let cx = x0 + j as f64 * pitch_m - floor.origin_x;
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
        eprintln!("{} berths of the homes across the street have a column in them until the roof's width is chosen:\n{}", across.len(), across.join("\n"));
    }
}
