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
//! (no cache: CLAUDE.md, the no-caches rule). A design's garden is the plan whose `default_for`
//! names its kind, until each plot picks its own (home-grid.md 13.5, `plot_look`, a later rung).
//! The engine draws it on every plot nobody gardens (src/engine/plot_gardens.rs), and the
//! ship generator's far-floor bake can read the same plan, so a plot looks the same near and far.
//!
//! COORDINATES. Design metres from the design's own corner, as data/homes/<kind>.ron measures them:
//! x along the ship's axis, z round the floor. A bed's and a plant's position is its centre on the
//! ground; the plan's `zone` is the design's zone it must stand inside (`problems`).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::ship_structure::HomeDesign;

/// The garden plans' folder, relative to the data dir.
pub const GARDENS_DIR: &str = "homes/gardens";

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

    /// The garden of design kind `kind`: the first plan, by id, whose `default_for` names it.
    pub fn for_design(data_dir: &Path, kind: &str) -> Option<(String, GardenPlan)> {
        Self::load_all(data_dir).into_iter().find(|(_, p)| p.default_for.iter().any(|k| k == kind))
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
    /// None for a machine the catalog does not know).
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

    /// THE HOMESTEAD'S GARDEN IS PLANTED (2026-12-20, home-grid.md rung 9). The shipped homestead
    /// has a garden plan; it parses, every bed and plant stands inside the design's garden, every
    /// crop is a row of data/plants.csv, the minimum-home's trees are in it ("The garden square is
    /// 5 m tall and holds dwarf fig, citrus and banana."), and the walk from the gate on the street
    /// (the design's door, (0, 31)) to the house's front door ((31.5, 34), data/homes/homestead.ron's
    /// header) stays clear: nothing stands within 1.2 m of that line.
    ///
    /// Seen red 2026-12-20 before data/homes/gardens/ existed: "the homestead has no garden plan".
    #[test]
    fn the_homestead_s_garden_is_planted() {
        let design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let (id, plan) = GardenPlan::for_design(&data(), "homestead").expect("the homestead has no garden plan");
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let problems = plan.problems(design, &footprint);
        assert!(problems.is_empty(), "{id}: {problems:#?}");
        let placed = plan.placed();
        assert!(placed.iter().any(|p| p.machine.is_some()), "{id} has soil beds");
        let ids = plant_ids();
        for p in &placed {
            assert!(ids.contains(&p.crop), "{id}: {} is not a row of data/plants.csv", p.crop);
        }
        for tree in ["fig", "orange", "lemon", "banana"] {
            assert!(placed.iter().any(|p| p.machine.is_none() && p.crop == tree), "{id} has no {tree} tree");
        }
        let (a, b) = ((design.door.0, design.door.1), (31.5f32, 34.0f32));
        let off_walk = |q: (f32, f32)| {
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            let (px, pz) = (a.0 + t * dx, a.1 + t * dz);
            ((q.0 - px).powi(2) + (q.1 - pz).powi(2)).sqrt()
        };
        for p in &placed {
            let half = p.machine.as_deref().and_then(footprint).map_or(0.0, |(w, d)| 0.5 * w.max(d));
            assert!(off_walk(p.at) - half >= 1.2, "{id}: the {} at {:?} stands on the walk from the gate to the door", p.crop, p.at);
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
    /// names at least one design; for each, the shipped design file (data/homes/shipped/<kind>.ron,
    /// read from the checkout) parses as that kind, has the plan's zone, and the plan has no problem
    /// there (`GardenPlan::problems`: every bed a catalog machine inside the zone, every growth 0 to 1);
    /// every crop is a row of data/plants.csv; and nothing stands within 1.2 m of a walk from the
    /// design's door (WALKS).
    ///
    /// Seen red 2026-12-20 with the park's and the commons' plans in place before their designs
    /// existed: "commons_green: data/homes/shipped/commons.ron".
    #[test]
    fn every_garden_plan_fits_its_designs() {
        let plans = GardenPlan::load_all(&data());
        assert!(plans.len() >= 3, "the homestead's, the park's and the commons' plans: {:?}", plans.iter().map(|(id, _)| id).collect::<Vec<_>>());
        let defs = crate::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let footprint = |m: &str| defs.get(m).map(|d| (d.size.0, d.size.2));
        let ids = plant_ids();
        for (id, plan) in &plans {
            assert!(!plan.default_for.is_empty(), "{id} names no design");
            for kind in &plan.default_for {
                let path = data().join("homes").join("shipped").join(format!("{kind}.ron"));
                let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{id}: data/homes/shipped/{kind}.ron"));
                let design = HomeDesign::parse(&text, kind).unwrap_or_else(|e| panic!("{id}: data/homes/shipped/{kind}.ron: {e}"));
                let problems = plan.problems(&design, &footprint);
                assert!(problems.is_empty(), "{id} on {kind}: {problems:#?}");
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
