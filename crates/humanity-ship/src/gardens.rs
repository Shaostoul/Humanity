//! GARDEN PLANS: what fills a home's garden, as data (2026-12-20; docs/design/home-grid.md
//! section 13, "Homes that differ", and its rung 9, "Real plants on the topside").
//!
//! WHY. The operator, 2026-12-20: "I'm most interested in the homestead design and getting the drum
//! populated with all of the stuff so it's more visually interesting. We could also get orchards
//! planted so it's not just glass. Might as well make the greenery area actually have plants." The
//! homestead's 34 x 34 m garden stood as bare ground on every plot. A garden plan says what grows
//! there: blocks of soil beds, each sown with a crop, and trees and bushes standing alone in the
//! ground, every plant a row of data/plants.csv.
//!
//! WHERE A PLAN IS READ. `data/homes/gardens/<id>.ron`, one plan a file, read from disk each time
//! (no cache: CLAUDE.md, the no-caches rule). A plot's garden is the plan its kind's recipe dealt
//! it (data/homes/variety/<kind>.ron's garden choice, crate::home_variety, home-grid.md 13.1), else
//! the plan whose `default_for` names its kind.
//! The engine draws it on every plot nobody gardens (src/engine/plot_gardens.rs), and the
//! ship generator's far-floor bake can read the same plan, so a plot looks the same near and far.
//!
//! COORDINATES. Design metres from the design's own corner, as data/homes/<kind>.ron measures them:
//! x along the ship's axis, z round the floor. A bed's and a plant's position is its centre on the
//! ground; the plan's `zone` is the design's zone it must stand inside (`problems`).
//!
//! THE GROUND (2026-12-20, home-grid.md rung 9's ground). The orchestrator, from the first rig
//! picture of the planted garden: the orchard and beds stood "on a white-grey floor", the design's
//! own floor in its shell's steel, so the garden read as a pavement. A plan's `ground` names areas
//! of the design's floor and the look each is drawn in, a material id of data/ship/looks.ron, so the
//! garden's soil and grass are the ship's own looks, changed in one place. An area stands only in an
//! open garden zone (`GROUND_ROOM`), never over a house's floor (`ground_on`).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::home_structure::Zone;
use crate::ship_structure::HomeDesign;

/// The garden plans' folder, relative to the data dir.
pub const GARDENS_DIR: &str = "homes/gardens";

/// The room type (a data/rooms.ron key) of the zones a plan's ground may cover: the open gardens,
/// never a house's rooms, its greenhouses or its coop.
pub const GROUND_ROOM: &str = "garden";

/// How far an area's edge may stand past its zone's and still lie inside it, metres (a file's
/// rounding).
const GROUND_EPS_M: f32 = 1e-3;

// THE LEVELS A GARDEN IS DRAWN AT (2026-12-21: here beside the plans since the far gardens'
// pictures, so the engine that draws them, src/engine/plot_gardens.rs, and the setting that says
// how far they reach, Settings > Graphics > Far gardens, read one number each).
/// The near level is drawn while a plot is within this of the eye (metres).
pub const NEAR_M: f32 = 30.0;
/// The far level out to here; past it no plot's garden is drawn (the same reach as the
/// neighbours' rooms lit, `neighbour_rooms::LIT_RANGE_M`).
pub const FAR_M: f32 = 72.0;
/// The share of a plot's clumps the far level draws, each widened to cover the same ground.
pub const FAR_SHARE: f32 = 0.25;
/// The share of a level's reach over which it dissolves into the next, or into nothing at
/// `FAR_M`: its last 12%, 3.6 m before `NEAR_M` and 8.6 m before `FAR_M`, so the change takes the
/// same share of the view at both. A level fading out and its partner fading in split the screen
/// pixel by pixel (`RenderObject::fade`, the Bayer threshold), so a plot is never drawn twice over
/// and never thinned while both are drawn. A distance-dithered hand-off, as engines cross-fade a
/// model's levels of detail.
pub const FADE_SHARE: f32 = 0.12;
/// Past the far mesh level, out to here, a garden's lone plants (its trees and bushes) are drawn as
/// pictures, the impostors (renderer/plant_impostors.rs, docs/design/plant-impostors.md): far enough
/// that every garden of the steel ship's row is in view from any home, the drum's own curve hiding
/// the rest. At 600 m a 2.5 m tree is about 4 pixels tall, the pictures' coarsest mip.
pub const PICTURE_M: f32 = 600.0;

/// One garden plan (`data/homes/gardens/<id>.ron`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GardenPlan {
    /// The name a person reads ("Kitchen garden and orchard").
    pub name: String,
    /// The design kinds (`HomeDesign::kind`) this is the garden of, until a plot picks its own.
    pub default_for: Vec<String>,
    /// The design's zone the garden fills (its id in the design's `zones`): every bed and plant
    /// stands inside it.
    pub zone: String,
    /// Blocks of soil beds.
    #[serde(default)]
    pub beds: Vec<BedBlock>,
    /// Trees and bushes standing alone in the ground.
    #[serde(default)]
    pub plants: Vec<Planting>,
    /// The ground the garden stands on: areas of the design's floor, each drawn in a look of
    /// data/ship/looks.ron. Empty: the design's own floor shows.
    #[serde(default)]
    pub ground: Vec<GroundArea>,
}

/// One area of a garden's ground: a rectangle of the design's floor from one corner to the
/// opposite one, (x, z) design metres, drawn in `look`, a material id of data/ship/looks.ron (its
/// colours and pattern: "soil_on_steel_deck" is grass and soil in patches).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundArea {
    pub look: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
}

impl GroundArea {
    /// Its rectangle, (x0, z0, x1, z1), the corners sorted.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        (self.from.0.min(self.to.0), self.from.1.min(self.to.1), self.from.0.max(self.to.0), self.from.1.max(self.to.1))
    }

    /// The open garden zone of `zones` this area lies inside (room type `GROUND_ROOM`), if any, and
    /// it has an area at all.
    pub fn zone_in<'a>(&self, zones: &'a [Zone]) -> Option<&'a Zone> {
        let (x0, z0, x1, z1) = self.rect();
        if x1 - x0 < GROUND_EPS_M || z1 - z0 < GROUND_EPS_M {
            return None;
        }
        zones.iter().find(|z| {
            z.room_type.as_deref() == Some(GROUND_ROOM)
                && x0 >= z.origin.0 - GROUND_EPS_M
                && z0 >= z.origin.2 - GROUND_EPS_M
                && x1 <= z.origin.0 + z.size.0 + GROUND_EPS_M
                && z1 <= z.origin.2 + z.size.2 + GROUND_EPS_M
        })
    }
}

/// A block of soil beds of one machine (a data/machines/catalog.ron type grown in a soil medium,
/// data/garden/grow_media.ron), `rows` x `cols` of them, sown in turn with `crops`: bed k (row by
/// row, along x first) takes `crops[k % crops.len()]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BedBlock {
    pub machine: String,
    pub crops: Vec<String>,
    /// The first bed's centre on the ground, (x, z) design metres.
    pub origin: (f32, f32),
    pub rows: u32,
    pub cols: u32,
    /// From one bed's centre to the next: (along x between columns, round z between rows), metres.
    pub spacing: (f32, f32),
    /// Each bed's turn about the vertical, degrees.
    #[serde(default)]
    pub rotation: f32,
}

/// One tree or bush in the open ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planting {
    /// Its data/plants.csv id.
    pub plant: String,
    /// Where its stem stands, (x, z) design metres.
    pub at: (f32, f32),
    /// How grown it is drawn, 0 to 1 (the drawing's growth; None: the drawing's own choice).
    #[serde(default)]
    pub growth: Option<f32>,
}

/// One bed or plant of a plan where it stands: `machine` is the bed's type, None for a plant in the
/// open ground (it holds exactly one plant).
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub machine: Option<String>,
    pub crop: String,
    pub at: (f32, f32),
    pub rotation: f32,
    pub growth: Option<f32>,
}

impl GardenPlan {
    /// Parse one plan's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Every plan in `data_dir`'s gardens folder, by id (the file name without `.ron`), sorted by
    /// id. A plan that does not parse is said in the log and left out.
    pub fn load_all(data_dir: &Path) -> Vec<(String, GardenPlan)> {
        let dir = data_dir.join(GARDENS_DIR);
        let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
        let mut out: Vec<(String, GardenPlan)> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "ron"))
            .filter_map(|p| {
                let id = p.file_stem()?.to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&p).ok()?;
                match Self::parse(&text) {
                    Ok(plan) => Some((id, plan)),
                    Err(e) => {
                        log::warn!("gardens: {} does not parse, so it is not drawn: {e}", p.display());
                        None
                    }
                }
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// Plan `id` from `data_dir` (`data/homes/gardens/<id>.ron`), None with no such file or one
    /// that does not parse (said in the log).
    pub fn load(data_dir: &Path, id: &str) -> Option<Self> {
        let path = data_dir.join(GARDENS_DIR).join(format!("{id}.ron"));
        let text = std::fs::read_to_string(&path).ok()?;
        match Self::parse(&text) {
            Ok(plan) => Some(plan),
            Err(e) => {
                log::warn!("gardens: {} does not parse, so it is not drawn: {e}", path.display());
                None
            }
        }
    }

    /// The garden of design kind `kind` by default (a plot its kind's recipe deals none): the first
    /// plan, by id, whose `default_for` names it.
    pub fn for_design(data_dir: &Path, kind: &str) -> Option<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().find(|(_, p)| p.default_for.iter().any(|k| k == kind))
    }

    /// The plan's ground on a design with `zones`: each area that lies inside one of its open garden
    /// zones (`GroundArea::zone_in`), with that zone's floor height, in the plan's order. An area that
    /// lies in none is left out: on a player's own design, a room built where the garden was keeps
    /// its own floor.
    pub fn ground_on<'a>(&'a self, zones: &[Zone]) -> Vec<(&'a GroundArea, f32)> {
        self.ground.iter().filter_map(|g| g.zone_in(zones).map(|z| (g, z.origin.1))).collect()
    }

    /// Every bed and plant where it stands: the beds block by block, row by row, then the plants.
    pub fn placed(&self) -> Vec<Placed> {
        let mut out = Vec::new();
        for b in &self.beds {
            if b.crops.is_empty() {
                continue;
            }
            let mut k = 0usize;
            for r in 0..b.rows {
                for c in 0..b.cols {
                    out.push(Placed {
                        machine: Some(b.machine.clone()),
                        crop: b.crops[k % b.crops.len()].clone(),
                        at: (b.origin.0 + c as f32 * b.spacing.0, b.origin.1 + r as f32 * b.spacing.1),
                        rotation: b.rotation,
                        growth: None,
                    });
                    k += 1;
                }
            }
        }
        out.extend(self.plants.iter().map(|p| Placed { machine: None, crop: p.plant.clone(), at: p.at, rotation: 0.0, growth: p.growth }));
        out
    }

    /// What is wrong with the plan for `design`, one sentence each: a zone the design does not
    /// have, a bed block with no crops, a growth outside 0 to 1, a bed or plant outside its zone
    /// (a bed by its `footprint` turned by its rotation; `footprint(machine)` gives (x, z) metres,
    /// None for a machine the catalog does not know), a ground area that lies in none of the
    /// design's open garden zones.
    pub fn problems(&self, design: &HomeDesign, footprint: &dyn Fn(&str) -> Option<(f32, f32)>) -> Vec<String> {
        let mut out = Vec::new();
        let Some(zone) = design.body.zones.iter().find(|z| z.id == self.zone) else {
            out.push(format!("{}: the design has no zone {}", self.name, self.zone));
            return out;
        };
        let (x0, z0) = (zone.origin.0, zone.origin.2);
        let (x1, z1) = (x0 + zone.size.0, z0 + zone.size.2);
        for b in &self.beds {
            if b.crops.is_empty() {
                out.push(format!("{}: the {} beds at {:?} have no crops", self.name, b.machine, b.origin));
            }
        }
        for g in &self.ground {
            if g.zone_in(&design.body.zones).is_none() {
                out.push(format!("{}: the {} ground from {:?} to {:?} lies in none of the design's open garden zones (room type {GROUND_ROOM})", self.name, g.look, g.from, g.to));
            }
        }
        for p in &self.plants {
            if let Some(g) = p.growth {
                if !(0.0..=1.0).contains(&g) {
                    out.push(format!("{}: the {} at {:?} is drawn {g} grown, outside 0 to 1", self.name, p.plant, p.at));
                }
            }
        }
        for p in self.placed() {
            let (hx, hz) = match &p.machine {
                Some(m) => match footprint(m) {
                    Some((w, d)) => {
                        let quarter = ((p.rotation / 90.0).round() as i32).rem_euclid(2) == 1;
                        if quarter { (d * 0.5, w * 0.5) } else { (w * 0.5, d * 0.5) }
                    }
                    None => {
                        out.push(format!("{}: no machine {} in the catalog", self.name, m));
                        continue;
                    }
                },
                None => (0.0, 0.0),
            };
            if p.at.0 - hx < x0 || p.at.0 + hx > x1 || p.at.1 - hz < z0 || p.at.1 + hz > z1 {
                out.push(format!("{}: the {} at {:?} stands outside {}", self.name, p.crop, p.at, self.zone));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The ids of data/plants.csv's rows (its first column, past the comment lines and the header).
    fn plant_ids() -> std::collections::BTreeSet<String> {
        let text = std::fs::read_to_string(data().join("plants.csv")).expect("data/plants.csv");
        text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).skip(1).filter_map(|l| l.split(',').next()).map(str::to_string).collect()
    }

    /// The kinds whose recipe (data/homes/variety/<kind>.ron) deals plan `id` as a garden.
    fn dealt_to(id: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(data().join(crate::home_variety::VARIETY_DIR)) else { return Vec::new() };
        entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let kind = e.path().file_stem()?.to_string_lossy().into_owned();
                let recipe = crate::home_variety::Recipe::load(&data(), &kind)?;
                let deals = recipe.choices.iter().any(|c| c.choice == crate::home_variety::GARDEN_CHOICE && c.options.iter().any(|o| o.pick == id && o.weight > 0.0));
                deals.then_some(kind)
            })
            .collect()
    }

    /// EVERY HOMESTEAD GARDEN IS PLANTED (2026-12-20, home-grid.md rung 9; every garden its recipe
    /// deals since the variety rung, 13.6 rung 3). The homestead has a default plan, and its recipe
    /// deals at least three; each parses, every bed and plant stands inside the design's garden,
    /// every crop is a row of data/plants.csv, it has soil beds, the minimum-home's trees are in it
    /// ("The garden square is 5 m tall and holds dwarf fig, citrus and banana."), and the walk from
    /// the gate on the street (the design's door, (0, 31)) to the house's front door ((31.5, 34),
    /// data/homes/homestead.ron's header) stays clear: nothing stands within 1.2 m of that line.
    ///
    /// Seen red 2026-12-20 before data/homes/gardens/ existed: "the homestead has no garden plan".
    #[test]
    fn every_homestead_garden_is_planted() {
        let design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let (default, _) = GardenPlan::for_design(&data(), "homestead").expect("the homestead has no garden plan");
        let mut gardens: Vec<String> = GardenPlan::load_all(&data()).into_iter().map(|(id, _)| id).filter(|id| dealt_to(id).iter().any(|k| k == "homestead")).collect();
        assert!(gardens.len() >= 3, "the homestead's recipe deals {gardens:?}: at least three gardens");
        if !gardens.contains(&default) {
            gardens.push(default);
        }
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let ids = plant_ids();
        let (a, b) = ((design.door.0, design.door.1), (31.5f32, 34.0f32));
        let off_walk = |q: (f32, f32)| {
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
            ((q.0 - px).powi(2) + (q.1 - pz).powi(2)).sqrt()
        };
        for id in &gardens {
            let plan = GardenPlan::load(&data(), id).unwrap_or_else(|| panic!("{id} loads"));
            let problems = plan.problems(design, &footprint);
            assert!(problems.is_empty(), "{id}: {problems:#?}");
            let placed = plan.placed();
            assert!(placed.iter().any(|p| p.machine.is_some()), "{id} has soil beds");
            for p in &placed {
                assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
            }
            for tree in ["fig", "orange", "lemon", "banana"] {
                assert!(placed.iter().any(|p| p.machine.is_none() && p.crop == tree), "{id} has no {tree} tree");
            }
            for p in &placed {
                let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                assert!(off_walk(p.at) - half >= 1.2, "{id}: the {} at {:?} stands on the walk from the gate to the door", p.crop, p.at);
            }
        }
    }

    /// The walks each shipped design keeps clear: from its door (the gate on the street) to each
    /// point here, in the design's metres. A kind a garden plan names that is missing here fails
    /// `every_garden_plan_fits_its_designs`, so a new design says where people walk before it is
    /// planted.
    const WALKS: &[(&str, &[(f32, f32)])] = &[
        // To the house's front door (data/homes/homestead.ron's header).
        ("homestead", &[(31.5, 34.0)]),
        // In from Main Street to the lawn's far half (data/homes/shipped/park.ron).
        ("park", &[(17.0, 20.0)]),
        // To the mess hall's door, the lobby's, and the hall's far corner on the way round to the
        // first-aid door (data/homes/shipped/commons.ron).
        ("commons", &[(12.0, 16.0), (21.5, 16.0), (31.0, 17.0)]),
    ];

    /// How far `q` stands from the segment a..b.
    fn off_segment(a: (f32, f32), b: (f32, f32), q: (f32, f32)) -> f32 {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
        ((q.0 - px).powi(2) + (q.1 - pz).powi(2)).sqrt()
    }

    /// EVERY GARDEN PLAN FITS ITS DESIGNS (2026-12-20, home-grid.md rung 9; the park and the commons
    /// cells, ship-gen's answer to the homestead lane's request 9). Each plan in data/homes/gardens/
    /// is some design's garden: one its `default_for` names, or one whose recipe deals it
    /// (data/homes/variety/, `dealt_to`); for each, the shipped design file (data/homes/shipped/<kind>.ron,
    /// read from the checkout) parses as that kind, has the plan's zone, and the plan has no problem
    /// there (`GardenPlan::problems`: every bed a catalog machine inside the zone, every growth 0 to 1,
    /// every ground area inside an open garden zone); every crop is a row of data/plants.csv; nothing
    /// stands within 1.2 m of a walk from the design's door (WALKS); and the plan names its ground,
    /// every area's look a drawn row of data/ship/looks.ron (not Void, not the fallback), and the
    /// plan's own zone covered whole by it, so no garden stands on the bare deck (the orchestrator,
    /// 2026-12-20: the garden stood "on a white-grey floor").
    ///
    /// Seen red 2026-12-20 with the park's and the commons' plans in place before their designs
    /// existed: "commons_green: data/homes/shipped/commons.ron". Seen red again
    /// 2026-12-20 with the plans naming no ground: "commons_green names no ground, so its garden stands on the design's bare floor".
    #[test]
    fn every_garden_plan_fits_its_designs() {
        let plans = GardenPlan::load_all(&data());
        assert!(plans.len() >= 3, "the homestead's, the park's and the commons' plans: {:?}", plans.iter().map(|(id, _)| id).collect::<Vec<_>>());
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let ids = plant_ids();
        let looks = crate::ship_looks::ShipLooks::load(&data()).expect("data/ship/looks.ron");
        for (id, plan) in &plans {
            let mut kinds = plan.default_for.clone();
            kinds.extend(dealt_to(id).into_iter().filter(|k| !plan.default_for.contains(k)));
            assert!(!kinds.is_empty(), "{id} is no design's garden: its default_for names none and no recipe deals it");
            assert!(!plan.ground.is_empty(), "{id} names no ground, so its garden stands on the design's bare floor");
            for g in &plan.ground {
                let row = looks.looks.iter().find(|l| l.material == g.look);
                assert!(row.is_some_and(|l| l.pattern != crate::ship_looks::Pattern::Void), "{id}: its ground's look {} is no drawn row of data/ship/looks.ron", g.look);
            }
            for kind in &kinds {
                let path = data().join("homes").join("shipped").join(format!("{kind}.ron"));
                let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{id}: data/homes/shipped/{kind}.ron"));
                let design = HomeDesign::parse(&text, kind).unwrap_or_else(|e| panic!("{id}: data/homes/shipped/{kind}.ron: {e}"));
                let problems = plan.problems(&design, &footprint);
                assert!(problems.is_empty(), "{id} on {kind}: {problems:#?}");
                let zone = design.body.zones.iter().find(|z| z.id == plan.zone).expect("problems found the zone");
                let covered: f32 = plan.ground_on(&design.body.zones).iter().map(|(g, _)| {
                    let (x0, z0, x1, z1) = g.rect();
                    let (ix, iz) = ((x1.min(zone.origin.0 + zone.size.0) - x0.max(zone.origin.0)).max(0.0), (z1.min(zone.origin.2 + zone.size.2) - z0.max(zone.origin.2)).max(0.0));
                    ix * iz
                }).sum();
                assert!((covered - zone.size.0 * zone.size.2).abs() < 0.01, "{id} on {kind}: its ground covers {covered:.1} m2 of {}'s {:.1} m2", plan.zone, zone.size.0 * zone.size.2);
                let walks = WALKS.iter().find(|(k, _)| k == kind).unwrap_or_else(|| panic!("{id}: {kind} has no walks in WALKS")).1;
                for p in plan.placed() {
                    assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
                    let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
                    for to in walks {
                        let off = off_segment(design.door, *to, p.at) - half;
                        assert!(off >= 1.2, "{id} on {kind}: the {} at {:?} stands {off:.2} m from the walk from the gate to {to:?}", p.crop, p.at);
                    }
                }
            }
        }
    }

    /// A GARDEN'S GROUND STANDS ONLY IN AN OPEN GARDEN (2026-12-20). On the shipped homestead, an
    /// area inside the garden and one inside the open grass are drawn, each at its zone's floor (the
    /// garden's raised a quarter metre here to tell); one reaching from the garden into the coop, one
    /// inside the studio, and one with no area are left out, and `problems` names each of those
    /// three.
    #[test]
    fn a_garden_s_ground_stands_only_in_an_open_garden() {
        let design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let plan = GardenPlan::parse(
            r#"(name: "t", default_for: ["homestead"], zone: "room-garden", ground: [
                (look: "soil_on_steel_deck", from: (34.0, 34.0), to: (0.0, 0.0)),
                (look: "soil_on_steel_deck", from: (10.0, 30.0), to: (20.0, 40.0)),
                (look: "soil_on_steel_deck", from: (29.5, 34.5), to: (33.0, 38.0)),
                (look: "soil_on_steel_deck", from: (2.0, 2.0), to: (2.0, 8.0)),
                (look: "soil_on_steel_deck", from: (0.0, 34.0), to: (13.0, 55.0)),
            ])"#,
        )
        .expect("parses");
        let mut zones = design.body.zones.clone();
        zones.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.origin.1 = 0.25);
        let on: Vec<((f32, f32, f32, f32), f32)> = plan.ground_on(&zones).iter().map(|(g, y)| (g.rect(), *y)).collect();
        assert_eq!(on, vec![((0.0, 0.0, 34.0, 34.0), 0.25), ((0.0, 34.0, 13.0, 55.0), 0.0)]);
        let problems = plan.problems(design, &|_| None);
        assert_eq!(problems.iter().filter(|p| p.contains("lies in none")).count(), 3, "{problems:#?}");
    }

    /// A PLAN'S BEDS ARE SOWN IN TURN AND ITS PLANTS STAND ALONE: a block of 2 x 3 beds with two
    /// crops places six beds row by row, along x first, the crops alternating, and a planting is
    /// one plant with no machine.
    #[test]
    fn a_plan_s_beds_are_sown_in_turn() {
        let plan = GardenPlan::parse(
            r#"(name: "t", default_for: ["x"], zone: "z",
                beds: [(machine: "grow_bed", crops: ["potato", "bean"], origin: (1.0, 2.0), rows: 2, cols: 3, spacing: (3.0, 2.0))],
                plants: [(plant: "fig", at: (9.0, 9.0), growth: Some(0.8))])"#,
        )
        .expect("parses");
        let placed = plan.placed();
        assert_eq!(placed.len(), 7);
        assert_eq!(placed[1].at, (4.0, 2.0));
        assert_eq!(placed[3].at, (1.0, 4.0));
        assert_eq!(placed.iter().take(6).map(|p| p.crop.as_str()).collect::<Vec<_>>(), ["potato", "bean", "potato", "bean", "potato", "bean"]);
        assert_eq!(placed[6], Placed { machine: None, crop: "fig".into(), at: (9.0, 9.0), rotation: 0.0, growth: Some(0.8) });
    }
}
