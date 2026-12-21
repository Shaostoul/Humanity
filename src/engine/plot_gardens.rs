//! PLOT GARDENS DRAWN: every plot's garden from its garden plan, wherever nobody gardens it
//! (2026-12-20, docs/design/home-grid.md section 13 and its rung 9, "Real plants on the topside";
//! the neighbours' beds since 2026-11-14, the Row Street follow-up).
//!
//! WHAT WAS WRONG. A neighbour is drawn without machines (crates/humanity-ship/src/neighbours.rs),
//! so its grow beds, and the plants in them, were not drawn at all; and since the draft homes went
//! (2026-12-11) no design had beds in a machines file of its own name, so nothing drew. The
//! homestead's 34 x 34 m garden stood bare on every plot, the player's own included, and the ring
//! read as flat ground and glass. The operator, 2026-12-20: "We could also get orchards planted so
//! it's not just glass. Might as well make the greenery area actually have plants."
//!
//! WHAT THIS DOES. Each garden, a design and a garden plan (data/homes/gardens/, read by
//! crates/humanity-ship/src/gardens.rs: blocks of soil beds sown with crops, and trees and bushes
//! standing alone), is baked ONCE, at two levels, and drawn at every plot dealt it near the
//! eye, as the operator's performance note asked (2026-11-14): "an open view shows every
//! neighbour's garden, so gardens past the near range draw through the instanced, levelled
//! vegetation path, never one draw per plant". One merged mesh a design and a level (all of its
//! beds' and trees' plants, built by the garden's own worker, `plant_pass`, through the main plant
//! pass so the stage models and materials are shared), its beds one more, and each plot draws those
//! few meshes moved to its plot: a draw a mesh a plot, whatever the plant count. Within `NEAR_M` the
//! near level (every plant the bed draws for you); out to `FAR_M` the far level (a quarter of the
//! clumps, each widened to cover the same ground: `GroupJob::cap_share`); beyond, nothing.
//!
//! WHICH GARDEN (2026-12-20, home-grid.md 13.6 rung 3). Each plot draws the garden plan its kind's
//! recipe dealt it (data/homes/variety/<kind>.ron's garden choice, crates/humanity-ship/src/
//! home_variety.rs `plot_looks`), else its kind's default plan, so the homesteads are not one garden
//! copied twelve times. A GARDEN is a design kind and a plan (`Garden`): each is baked once, and
//! every plot dealt it draws the same meshes (`plot_plans`, worked out when the plots change).
//!
//! WHICH PLOTS. Every neighbour plot, and the player's own plot while nobody gardens it: while the
//! household has no soil bed of its own standing in the plan's zone (`own_unworked`). A player who
//! places a bed there gardens it, and from then on the plot shows only what they grow. COSMETIC
//! ONLY: a planned garden is drawn, nothing of it is simulated, saved or sent, and no garden state
//! that syncs is read or written.
//!
//! THE BUDGET (stated before it was built, 2026-12-20). The homestead's kitchen garden is 56 grow
//! beds (112 plots of 1 m2) and 21 trees and bushes. At the near level about 112 plots x 10 plants
//! x 1,500 vertices is about 1.7 M vertices a design (estimate; the plot vertex budget,
//! data/plants_visual.ron `plot_vertex_budget`, caps any one plot), and the far level a quarter of
//! that. Draws: two meshes a plot, its plants and its beds, so twelve plots are at most 24 draws
//! (about 24 microseconds of CPU, renderer.md's 1 us a draw). The bake is the worker's, off the
//! frame. Memory: two levels a design, tens of megabytes at most. Measured at the noon vantage in
//! the rig: see docs/design/home-grid.md rung 9.
//!
//! THE GROUND (2026-12-20). Under the plants, each plan's `ground` (crates/humanity-ship/src/
//! gardens.rs, "THE GROUND"): its areas drawn in their looks from data/ship/looks.ron over every
//! planted plot, the player's own included whether or not they garden it, at every distance
//! (`ground_meshes`, `prepare_planted`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use glam::{Quat, Vec3};
use humanity_core::vertex::Vertex;
use humanity_ship::gardens::GardenPlan;
use humanity_ship::home_structure::SLAB_DRAW_LIFT_M;
use humanity_ship::home_variety::{Recipe, GARDEN_CHOICE};
use humanity_ship::neighbours::NeighbourView;
use humanity_ship::ship_looks::ShipLooks;
use humanity_ship::ship_structure::{HomeDesign, Plot, ShipStructure, HOME_ZONE_ID};

use crate::engine::plant_layout::{plot_rects, PlotRect};
use crate::engine::plant_pass::{CropDraw, GroupJob, GroupLayout};
use crate::engine::state::EngineState;
use crate::renderer::RenderObject;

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
/// The plant pass's key prefix for a design's garden: never drawn where it was built (at the
/// origin, in the design's own metres) but at each plot (`push_draws`).
pub const GROUP_PREFIX: &str = "plot-garden:";

/// A garden as it is built and drawn: a design kind and the plan laid on it (a file id of
/// data/homes/gardens/). Two plots of one kind dealt different plans are two gardens.
pub type Garden = (String, String);

/// The growth a design's beds are drawn at, bed by bed in turn: well grown, not all alike. A
/// planting's own `growth` in the plan wins.
const GROWTH: [f32; 3] = [0.55, 0.75, 0.9];

/// The ground one lone plant's plot is drawn on, metres a side: it holds exactly one plant
/// (`garden_job`), so the size only sets how far the plant's spot can be nudged.
const LONE_PLANT_M: f32 = 1.0;

/// One bed, or one tree or bush in the open ground, of a design's garden, in the design's own
/// metres: its machine type (None for a plant in the ground), the crop the plan sows in it, its
/// centre at its base, its turn, its footprint (the machine's; nothing for a lone plant) and the
/// growth the plan draws it at.
#[derive(Debug, Clone, PartialEq)]
pub struct Bed {
    pub machine: Option<String>,
    pub crop: Option<String>,
    pub pos: Vec3,
    pub yaw_deg: f32,
    pub size: (f32, f32, f32),
    pub growth: Option<f32>,
}

/// The plant pass key of plan `plan`'s garden on design `kind` at a level.
pub fn key(kind: &str, plan: &str, far: bool) -> String {
    format!("{GROUP_PREFIX}{kind}/{plan}:{}", if far { "far" } else { "near" })
}

/// Garden plan `plan` on `design`: its beds (each a soil bed machine, a catalog type whose
/// medium has plots on the ground: a medium id ending in "_bed", not stacked,
/// data/garden/grow_media.ron) and its lone plants, each where the plan stands it on the plan's
/// zone's floor. No plan, or a plan naming a zone the design lacks, gives none.
pub fn design_beds(data_dir: &std::path::Path, plan: &str, design: &HomeDesign, media: &[humanity_systems::grow_machines::GrowMedium]) -> Vec<Bed> {
    let Some(plan) = GardenPlan::load(data_dir, plan) else { return Vec::new() };
    let Some(zone) = design.body.zones.iter().find(|z| z.id == plan.zone) else { return Vec::new() };
    let floor = zone.origin.1;
    let defs = humanity_ship::machines::catalog::MachineCatalog::load(Some(&data_dir.join("machines"))).defs();
    plan.placed()
        .into_iter()
        .filter_map(|p| {
            let pos = Vec3::new(p.at.0, floor, p.at.1);
            match p.machine {
                Some(machine) => {
                    let medium = media.iter().find(|m| m.matches(&machine))?;
                    if !(medium.id.ends_with("_bed") && !medium.stacked) {
                        return None;
                    }
                    let size = defs.get(&machine)?.size;
                    Some(Bed { machine: Some(machine), crop: Some(p.crop), pos, yaw_deg: p.rotation, size, growth: p.growth })
                }
                None => Some(Bed { machine: None, crop: Some(p.crop), pos, yaw_deg: 0.0, size: (0.0, 0.0, 0.0), growth: p.growth }),
            }
        })
        .collect()
}

/// One garden as ONE plant pass job: every bed's plots as rects about the design's
/// origin (a bed turned a quarter swaps its plot's sides; the rest keep theirs), one crop a plot,
/// and each lone plant one plot holding exactly one plant. `crop_of(bed)` gives the crop and its
/// ground per plant (m2, data/plants.csv `area_per_plant_m2`); a plot of a bed holds as many as fit
/// (`farming::units::plants_in_plot`), at least one.
pub(crate) fn garden_job(garden: &Garden, beds: &[Bed], crop_of: &dyn Fn(&Bed) -> Option<(String, Option<f32>)>, plots_of: &dyn Fn(&str) -> u32, far: bool) -> Option<GroupJob> {
    use std::hash::{Hash, Hasher};
    let mut rects: Vec<PlotRect> = Vec::new();
    let mut crops: Vec<CropDraw> = Vec::new();
    for (bi, bed) in beds.iter().enumerate() {
        let Some((crop, each)) = crop_of(bed) else { continue };
        let t = bed.growth.unwrap_or(GROWTH[bi % GROWTH.len()]);
        let Some(machine) = &bed.machine else {
            crops.push(CropDraw { def_id: crop, slot: rects.len() as u32, t, wilt: 0.0, dead: false, holds: 1 });
            rects.push(PlotRect { center: [bed.pos.x, bed.pos.z], size: [LONE_PLANT_M, LONE_PLANT_M], floor: bed.pos.y });
            continue;
        };
        let turn = Quat::from_rotation_y(bed.yaw_deg.to_radians());
        let quarter = ((bed.yaw_deg / 90.0).round() as i32).rem_euclid(2) == 1;
        for r in plot_rects(bed.size, plots_of(machine), false) {
            let c = bed.pos + turn * Vec3::new(r.center[0], 0.0, r.center[1]);
            let size = if quarter { [r.size[1], r.size[0]] } else { r.size };
            let holds = plants_on(size[0] * size[1], each);
            crops.push(CropDraw { def_id: crop.clone(), slot: rects.len() as u32, t, wilt: 0.0, dead: false, holds });
            rects.push(PlotRect { center: [c.x, c.z], size, floor: bed.pos.y + r.floor });
        }
    }
    if crops.is_empty() {
        return None;
    }
    let key = key(&garden.0, &garden.1, far);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    for (c, r) in crops.iter().zip(&rects) {
        c.def_id.hash(&mut h);
        c.holds.hash(&mut h);
        c.t.to_bits().hash(&mut h);
        [r.center[0], r.center[1], r.size[0], r.size[1], r.floor].map(f32::to_bits).hash(&mut h);
    }
    Some(GroupJob {
        key,
        sig: h.finish().max(1),
        layout: GroupLayout::Plots { pos: Vec3::ZERO, yaw_deg: 0.0, rects },
        crops,
        cap_share: if far { FAR_SHARE } else { 1.0 },
    })
}

/// How many plants of `each` m2 apiece a plot of `area` m2 holds: as many whole ones as fit, at
/// least one (`farming::units::plants_in_plot`'s rule, with no plant data: one).
fn plants_on(area: f32, each: Option<f32>) -> u32 {
    match each {
        Some(e) if e > 0.0 && e.is_finite() && area > 0.0 => ((area / e) * (1.0 + 1e-6)).floor().max(1.0) as u32,
        _ => 1,
    }
}

/// The player's own plot while nobody gardens it: no soil bed of the household (`grow`, the own
/// home's grow machines where the game places them) stands inside `garden_zone`, the zone of its
/// design that its garden plan fills, at that plot. None with the home put away, with no such zone,
/// or once the household gardens it.
pub fn own_unworked<'a>(ship: &'a ShipStructure, garden_zone: &str, grow: &[(String, Vec3)], media: &[humanity_systems::grow_machines::GrowMedium]) -> Option<&'a Plot> {
    let plot = ship.home_plot()?;
    let design = HomeDesign::built_in_ref(&plot.kind)?;
    let zone = design.body.zones.iter().find(|z| z.id == garden_zone)?;
    let lo = Vec3::new(plot.origin.0 + zone.origin.0, plot.origin.1 + zone.origin.1, plot.origin.2 + zone.origin.2);
    let hi = lo + Vec3::new(zone.size.0, zone.size.1, zone.size.2);
    let gardened = grow.iter().any(|(ty, p)| {
        let soil = media.iter().find(|m| m.matches(ty)).is_some_and(|m| m.id.ends_with("_bed") && !m.stacked);
        soil && p.x >= lo.x && p.x <= hi.x && p.z >= lo.z && p.z <= hi.z
    });
    (!gardened).then_some(plot)
}

/// The own plot the game draws a planned garden on this frame (`own_unworked` on the game's own
/// home, the zone its plan fills as `prepare_planted` last worked it out, and its grow machines).
fn own_plot<'a>(state: &'a EngineState) -> Option<&'a Plot> {
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let zone = PLANTED.with(|p| p.borrow().own_zone.clone())?;
    let grow: Vec<(String, Vec3)> = state.grow_positions.iter().map(|g| (g.ty.clone(), g.pos)).collect();
    own_unworked(ship, &zone, &grow, &state.gui_state.homes.grow_media)
}

/// Each plot's garden plan, by plot id: its pick of its kind's recipe's garden choice
/// (data/homes/variety/<kind>.ron, `home_variety::plot_looks`, dealt over the ship's plots of that
/// kind), else the plan its kind has by default (`GardenPlan::for_design`); a plot whose kind has
/// neither has none. Reads the recipes and plans from disk, so it is asked when the plots change
/// (`prepare_planted`), never every frame.
pub fn plot_plans(ship: &ShipStructure, data_dir: &std::path::Path) -> BTreeMap<String, String> {
    let mut by_kind: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for p in &ship.plots {
        by_kind.entry(p.kind.as_str()).or_default().push(p.id.as_str());
    }
    let mut out = BTreeMap::new();
    for (kind, ids) in by_kind {
        let fallback = GardenPlan::for_design(data_dir, kind).map(|(id, _)| id);
        let looks = Recipe::load(data_dir, kind).map(|r| humanity_ship::home_variety::plot_looks(&r, &ship.id, &ids));
        for id in ids {
            let picked = looks.as_ref().and_then(|l| Some(l.get(id)?.pick(GARDEN_CHOICE)?.to_string()));
            if let Some(plan) = picked.or_else(|| fallback.clone()) {
                out.insert(id.to_string(), plan);
            }
        }
    }
    out
}

/// The gardens drawn: every neighbour's, and `own`'s, the player's own plot's while nobody gardens
/// it, each its design's kind and the plan `plans` gives its plot (the plant pass's signature reads
/// it, so a ship loaded after the first plan, a bed placed in the own garden, or a plot dealt
/// another plan, plans the gardens again).
pub fn planted_gardens(ship: Option<&ShipStructure>, own: Option<&Plot>, plans: &BTreeMap<String, String>) -> BTreeSet<Garden> {
    let Some(ship) = ship else { return BTreeSet::new() };
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let plots = view.neighbours.iter().map(|n| (n.design.kind.as_str(), n.plot.id.as_str())).chain(own.map(|p| (p.kind.as_str(), p.id.as_str())));
    plots.filter_map(|(kind, id)| Some((kind.to_string(), plans.get(id)?.clone()))).collect()
}

/// This frame's planted gardens (`planted_gardens` with the game's own plot and the plots' plans as
/// `prepare_planted` last worked them out).
pub(crate) fn planted_gardens_now(state: &EngineState) -> BTreeSet<Garden> {
    let own = own_plot(state);
    PLANTED.with(|p| planted_gardens(state.gui_state.build.ship_structure.as_ref(), own, &p.borrow().plans))
}

/// Every planted garden's jobs, both levels (`plan_plant_groups`). A bed's crop is the one
/// its plan sows, else the one data/world/showcase.ron sows in its machine; the plants a plot holds
/// come from the crop's own ground per plant.
pub(crate) fn jobs(state: &EngineState) -> Vec<GroupJob> {
    if gpu_ref!(state).renderer.room_gi.neighbours_off {
        return Vec::new();
    }
    let gardens = planted_gardens_now(state);
    if gardens.is_empty() {
        return Vec::new();
    }
    let data_dir = humanity_core::storage::data_dir();
    let showcase = humanity_systems::grow_machines::load_showcase(&data_dir);
    let reg = state.data_store.get::<humanity_systems::farming::PlantRegistry>("plant_registry");
    let media = &state.gui_state.homes.grow_media;
    let crop_of = |bed: &Bed| -> Option<(String, Option<f32>)> {
        let crop = match (&bed.crop, &bed.machine) {
            (Some(c), _) => c.clone(),
            (None, Some(m)) => showcase.as_ref()?.bed_crops.get(m)?.clone(),
            (None, None) => return None,
        };
        let def = reg?.get(&crop)?;
        Some((crop, def.area_per_plant_m2))
    };
    let plots_of = |machine: &str| media.iter().find(|m| m.matches(machine)).map_or(1, |m| m.plots.max(1));
    let mut out = Vec::new();
    for garden in gardens {
        let Some(design) = HomeDesign::built_in_ref(&garden.0) else { continue };
        let beds = design_beds(&data_dir, &garden.1, design, media);
        for far in [false, true] {
            out.extend(garden_job(&garden, &beds, &crop_of, &plots_of, far));
        }
    }
    out
}

/// The draw key of plan `plan`'s beds on design `kind` (one mesh of every soil bed of the garden),
/// drawn at both levels: a planned garden draws no machines, so without them its plants would stand
/// in the air.
pub fn bed_key(kind: &str, plan: &str) -> String {
    format!("{GROUP_PREFIX}{kind}/{plan}:beds")
}

/// Every bed of `beds` as one box mesh in the design's own metres: each its machine's footprint
/// and height, turned by its yaw, built the way a wall box is (`fibonacci::wall_box`'s faces and
/// winding). A lone plant stands in the ground and has no box.
pub fn bed_boxes(beds: &[Bed]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut vs, mut is) = (Vec::new(), Vec::new());
    for bed in beds.iter().filter(|b| b.machine.is_some()) {
        let turn = Quat::from_rotation_y(bed.yaw_deg.to_radians());
        let dir = turn * Vec3::X;
        let perp = Vec3::new(-dir.z, 0.0, dir.x);
        let (w, h, d) = bed.size;
        let (start, end) = (bed.pos - dir * (w * 0.5), bed.pos + dir * (w * 0.5));
        let (p0, p1, p2, p3) = (start - perp * (d * 0.5), start + perp * (d * 0.5), end + perp * (d * 0.5), end - perp * (d * 0.5));
        let (y0, y1) = (bed.pos.y, bed.pos.y + h);
        let v = |p: Vec3, y: f32, n: Vec3| Vertex { position: [p.x, y, p.z], normal: n.to_array(), uv: [0.0, 0.0] };
        let base = vs.len() as u32;
        vs.extend([
            v(p0, y0, Vec3::NEG_Y), v(p1, y0, Vec3::NEG_Y), v(p2, y0, Vec3::NEG_Y), v(p3, y0, Vec3::NEG_Y),
            v(p0, y1, Vec3::Y), v(p1, y1, Vec3::Y), v(p2, y1, Vec3::Y), v(p3, y1, Vec3::Y),
            v(p1, y0, perp), v(p2, y0, perp), v(p2, y1, perp), v(p1, y1, perp),
            v(p3, y0, -perp), v(p0, y0, -perp), v(p0, y1, -perp), v(p3, y1, -perp),
            v(p0, y0, -dir), v(p1, y0, -dir), v(p1, y1, -dir), v(p0, y1, -dir),
            v(p2, y0, dir), v(p3, y0, dir), v(p3, y1, dir), v(p2, y1, dir),
        ]);
        is.extend(
            [0u32, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15, 16, 17, 18, 16, 18, 19, 20, 21, 22, 20, 22, 23]
                .map(|k| base + k),
        );
    }
    (vs, is)
}

/// Work out the plots' plans and ground (`prepare_planted`), then make (or, with the reuse switch
/// off, make again) each planted garden's bed mesh and its material, once a frame before the plants
/// are planned and drawn (`home_meshes::rebuild_plant_meshes`).
pub(crate) fn prepare(state: &mut EngineState) {
    if gpu!(state).renderer.room_gi.neighbours_off {
        return;
    }
    prepare_planted(state);
    let gardens = planted_gardens_now(state);
    let reuse = humanity_core::reuse::enabled();
    let data_dir = humanity_core::storage::data_dir();
    for (kind, plan) in gardens {
        let bk = bed_key(&kind, &plan);
        let have = BEDS.with(|b| b.borrow().get(&bk).copied());
        if have.is_some() && reuse {
            continue;
        }
        let Some(design) = HomeDesign::built_in_ref(&kind) else { continue };
        let beds = design_beds(&data_dir, &plan, design, &state.gui_state.homes.grow_media);
        if !beds.iter().any(|b| b.machine.is_some()) {
            continue;
        }
        let (v, i) = bed_boxes(&beds);
        let mesh = crate::renderer::mesh::Mesh::from_vertices(&gpu!(state).renderer.device, &v, &i);
        let slot = match have {
            Some((mi, ma)) => {
                gpu!(state).renderer.replace_mesh(mi, mesh);
                (mi, ma)
            }
            None => {
                // The machine's own colour, as a bed you place is drawn (home_meshes, the machines).
                let c = bed_colour(&data_dir, &beds);
                let ma = gpu!(state).renderer.add_material_typed([c[0], c[1], c[2], 1.0], 0.1, 0.7, 0.0);
                (gpu!(state).renderer.add_mesh(mesh), ma)
            }
        };
        BEDS.with(|b| b.borrow_mut().insert(bk, slot));
    }
}

thread_local! {
    /// Each garden's bed mesh and material (`prepare`), by its `bed_key`.
    static BEDS: std::cell::RefCell<std::collections::HashMap<String, (usize, usize)>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The colour of the first bed's machine in the catalog, else a timber brown.
fn bed_colour(data_dir: &std::path::Path, beds: &[Bed]) -> [f32; 3] {
    let defs = humanity_ship::machines::catalog::MachineCatalog::load(Some(&data_dir.join("machines"))).defs();
    beds.iter()
        .find_map(|b| defs.get(b.machine.as_ref()?))
        .map(|d| [d.color.0, d.color.1, d.color.2])
        .unwrap_or([0.55, 0.42, 0.25])
}

/// THE GROUND of every planted plot in the home frame, one mesh a look (data/ship/looks.ron's
/// material id): each neighbour's plan (`plot_plans`, by plot id) on the design drawn there, and the own plot's plan on the
/// player's own design, so an area over a room they built is left out (`GardenPlan::ground_on`),
/// whether or not they garden it: soil is soil. Each area is one quad `SLAB_DRAW_LIFT_M` over its
/// zone's floor (the house's rule for a surface laid over a floor), its uv its ship metres, so the
/// look's patches run on from plot to plot instead of repeating at each.
///
/// Drawn at EVERY distance, unlike the plants: the design's floor under it is part of the ship's
/// meshes, drawn at every distance, so a ground that stopped at `FAR_M` would turn back to
/// pavement there. Its budget: four vertices an area and two areas a homestead, so a ring of a
/// hundred plots is 800 vertices in one mesh a look, one draw a look; built when the plots or the
/// own home's zones change (`prepare_planted`), never in the frame's own work.
pub fn ground_meshes(ship: &ShipStructure, plans: &[(String, GardenPlan)], plot_plans: &BTreeMap<String, String>) -> BTreeMap<String, (Vec<Vertex>, Vec<u32>)> {
    let plan_of = |plot: &str| plot_plans.get(plot).and_then(|id| plans.iter().find(|(pid, _)| pid == id)).map(|(_, p)| p);
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let home = ship.home_plot().and_then(|p| ship.zones.iter().find(|z| z.id == HOME_ZONE_ID).map(|z| (p.id.as_str(), z.origin, &z.body.zones)));
    let plots = view.neighbours.iter().map(|n| (n.plot.id.as_str(), n.plot.origin, &n.design.body.zones)).chain(home);
    let mut out: BTreeMap<String, (Vec<Vertex>, Vec<u32>)> = BTreeMap::new();
    for (plot, o, zones) in plots {
        let Some(plan) = plan_of(plot) else { continue };
        for (g, floor) in plan.ground_on(zones) {
            let (x0, z0, x1, z1) = g.rect();
            let (x0, z0, x1, z1) = (o.0 + x0, o.2 + z0, o.0 + x1, o.2 + z1);
            let y = o.1 + floor + SLAB_DRAW_LIFT_M;
            let v = |x: f32, z: f32| Vertex { position: [x, y, z], normal: [0.0, 1.0, 0.0], uv: [x, z] };
            let (vs, is) = out.entry(g.look.clone()).or_default();
            let base = vs.len() as u32;
            vs.extend([v(x0, z0), v(x1, z0), v(x1, z1), v(x0, z1)]);
            // Facing up, as the floor's own quad (`fibonacci::floor_quad`).
            is.extend([0u32, 2, 1, 0, 3, 2].map(|k| base + k));
        }
    }
    out
}

/// What the planted plots were worked out from, each plot's plan, and the ground's meshes and
/// materials by look.
#[derive(Default)]
struct Planted {
    /// The neighbours' view it was built with (held, so it stays the same view while it is ours to
    /// compare) and the hash of the own home's plot and zones (`home_key`).
    built_from: Option<(Rc<NeighbourView>, u64)>,
    /// Each plot's garden plan, by plot id (`plot_plans`).
    plans: BTreeMap<String, String>,
    /// The zone of the own design that the own plot's plan fills (its `zone`), for `own_unworked`;
    /// None with the home put away or its plot dealt no plan.
    own_zone: Option<String>,
    /// Each look's mesh and material, kept across rebuilds (a look gone holds an empty mesh).
    slots: BTreeMap<String, (usize, usize)>,
    /// This frame's draws: each look with ground, its (mesh, material).
    drawn: Vec<(usize, usize)>,
}

thread_local! {
    /// The planted plots' plans and ground (`prepare_planted`).
    static PLANTED: std::cell::RefCell<Planted> = std::cell::RefCell::new(Planted::default());
}

/// The own home's part of what the ground is built from: its plot, its zone's origin and its
/// rooms' boxes and types, hashed.
fn home_key(ship: &ShipStructure) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let (Some(p), Some(z)) = (ship.home_plot(), ship.zones.iter().find(|z| z.id == HOME_ZONE_ID)) {
        (&p.id, &p.kind).hash(&mut h);
        [z.origin.0, z.origin.1, z.origin.2].map(f32::to_bits).hash(&mut h);
        for r in &z.body.zones {
            (&r.id, &r.room_type).hash(&mut h);
            [r.origin.0, r.origin.1, r.origin.2, r.size.0, r.size.1, r.size.2].map(f32::to_bits).hash(&mut h);
        }
    }
    h.finish()
}

/// Work out the plots' plans (`plot_plans`) and build their ground again when what they are built
/// from changed (another neighbours' view, the own home moved or its rooms changed), and every
/// frame with reuse switched off (CLAUDE.md's reuse rule, `humanity_core::reuse`): the recipes,
/// the plans and the looks read from disk, each look's mesh made
/// again and its material set from its row of looks.ron (material type 29, the ship look,
/// `zone_view::MATERIAL_TYPE_SHIP_LOOK`: lit and shadowed, its pattern drawn from the uv's metres).
fn prepare_planted(state: &mut EngineState) {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else {
        PLANTED.with(|g| {
            let mut g = g.borrow_mut();
            g.drawn.clear();
            g.plans.clear();
            g.own_zone = None;
        });
        return;
    };
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let key = home_key(ship);
    let same = PLANTED.with(|g| matches!(&g.borrow().built_from, Some((v, k)) if Rc::ptr_eq(v, &view) && *k == key));
    if same && humanity_core::reuse::enabled() {
        return;
    }
    let data_dir = humanity_core::storage::data_dir();
    let all = GardenPlan::load_all(&data_dir);
    let plans = plot_plans(ship, &data_dir);
    let own_zone = ship.home_plot().and_then(|p| all.iter().find(|(id, _)| Some(id) == plans.get(&p.id))).map(|(_, plan)| plan.zone.clone());
    let meshes = ground_meshes(ship, &all, &plans);
    PLANTED.with(|g| {
        let mut g = g.borrow_mut();
        g.plans = plans;
        g.own_zone = own_zone;
    });
    let looks = match ShipLooks::load(&data_dir) {
        Ok(l) => l,
        Err(e) => {
            // Said once a build: the ground is left undrawn until looks.ron reads again.
            log::warn!("plot gardens: the ground is not drawn: {e}");
            PLANTED.with(|g| {
                let mut g = g.borrow_mut();
                g.drawn.clear();
                g.built_from = Some((view, key));
            });
            return;
        }
    };
    let renderer = &mut gpu!(state).renderer;
    PLANTED.with(|g| {
        let mut g = g.borrow_mut();
        // A look with no ground now keeps its slot, emptied, for a later build to use.
        let gone: Vec<usize> = g.slots.iter().filter(|(look, _)| !meshes.contains_key(*look)).map(|(_, &(mesh, _))| mesh).collect();
        for mesh in gone {
            renderer.replace_mesh(mesh, crate::renderer::mesh::Mesh::placeholder(&renderer.device));
        }
        g.drawn.clear();
        for (name, (v, i)) in &meshes {
            let mesh = crate::renderer::mesh::Mesh::from_vertices(&renderer.device, v, i);
            let slot = match g.slots.get(name).copied() {
                Some((mi, ma)) => {
                    renderer.replace_mesh(mi, mesh);
                    (mi, ma)
                }
                None => {
                    let ma = renderer.add_material_full([1.0; 4], 0.0, 1.0, crate::engine::zone_view::MATERIAL_TYPE_SHIP_LOOK, 0.0);
                    (renderer.add_mesh(mesh), ma)
                }
            };
            // Its look again each build, so an edit to looks.ron shows with the next one.
            let look = looks.of(name);
            let srgb = humanity_core::run_materials::srgb_to_linear;
            let (r, gr, b) = look.colour;
            renderer.update_material_full(slot.1, [srgb(r), srgb(gr), srgb(b), 1.0], look.metallic, look.roughness, crate::engine::zone_view::MATERIAL_TYPE_SHIP_LOOK, 0.0);
            renderer.update_material_params2(slot.1, look.shader_params2());
            g.slots.insert(name.clone(), slot);
            g.drawn.push(slot);
        }
        g.built_from = Some((view, key));
    });
}

/// Which levels of a plot's garden are drawn with its plot `d` metres from the eye, each with its
/// `RenderObject::fade`: `(false, _)` the near level, `(true, _)` the far one. Inside the last
/// `FADE_SHARE` of the near reach the near level dissolves out while the far one dissolves in, the
/// two fades partitioning the screen; inside the last `FADE_SHARE` of the far reach the far level
/// dissolves to nothing. Elsewhere one level drawn whole (fade 0), and none past `FAR_M`.
pub fn levels_at(d: f32) -> [Option<(bool, f32)>; 2] {
    // How far into a level's closing band `d` stands: 0 before it, rising to 1 at the reach.
    let into = |reach: f32| ((d - reach * (1.0 - FADE_SHARE)) / (reach * FADE_SHARE)).clamp(0.0, 1.0);
    if d <= NEAR_M {
        match into(NEAR_M) {
            0.0 => [Some((false, 0.0)), None],
            t => [Some((false, -t)), Some((true, t))],
        }
    } else if d <= FAR_M {
        [Some((true, -into(FAR_M))), None]
    } else {
        [None, None]
    }
}

/// This frame's gardens into `out`: for each neighbour plot, and `own` (the player's own plot while
/// nobody gardens it), within `FAR_M` of the eye, the garden of the plan `plans` gives it (by plot
/// id) on its design, at the levels its distance
/// picks, each with its fade (`levels_at`), moved to its plot. The beds are the same boxes at both
/// levels, so they are drawn once, fading only as the far level dissolves to nothing; they wait,
/// as the plants do, until a level of the design's garden is built. `slots(key)` is the plant
/// pass's meshes of a key (mesh, material).
pub fn draws(ship: &ShipStructure, plans: &BTreeMap<String, String>, own: Option<&Plot>, eye: Vec3, slots: &dyn Fn(&str) -> Option<Vec<(usize, usize)>>, out: &mut Vec<RenderObject>) {
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let plots = view.neighbours.iter().map(|n| (&n.plot, n.design.kind.as_str())).chain(own.map(|p| (p, p.kind.as_str())));
    for (plot, kind) in plots {
        let Some(plan) = plans.get(&plot.id) else { continue };
        let o = Vec3::new(plot.origin.0, plot.origin.1, plot.origin.2);
        let s = Vec3::new(plot.size.0, plot.size.1, plot.size.2);
        let d = (o - eye).max(eye - (o + s)).max(Vec3::ZERO).length();
        let levels = levels_at(d);
        let beds_fade = match levels {
            [None, None] => continue,
            [Some((true, fade)), None] => fade,
            _ => 0.0,
        };
        let obj = |(mesh, material): (usize, usize), fade: f32| RenderObject {
            fade,
            position: o,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            mesh,
            material,
        };
        let mut built = false;
        for (far, fade) in levels.into_iter().flatten() {
            let Some(meshes) = slots(&key(kind, plan, far)) else { continue };
            built = true;
            out.extend(meshes.into_iter().map(|m| obj(m, fade)));
        }
        if built {
            out.extend(slots(&bed_key(kind, plan)).unwrap_or_default().into_iter().map(|m| obj(m, beds_fade)));
        }
    }
}

/// The gardens to draw this frame (`home_meshes::push_home_plants`): their ground, one draw a look
/// at every distance (`ground_meshes`, its vertices already in the home frame), and their plants
/// (the plant pass's meshes of `GROUP_PREFIX` keys) and beds at every planted plot near the eye.
pub(crate) fn push_draws(state: &EngineState, out: &mut Vec<RenderObject>) {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return };
    if gpu_ref!(state).renderer.room_gi.neighbours_off {
        return;
    }
    PLANTED.with(|g| {
        out.extend(g.borrow().drawn.iter().map(|&(mesh, material)| RenderObject {
            fade: 0.0,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            mesh,
            material,
        }))
    });
    let eye = state.home_frame().to_home(state.camera.effective_position());
    let pass = &state.garden_draw.plants;
    let slots = |k: &str| -> Option<Vec<(usize, usize)>> {
        if k.ends_with(":beds") {
            BEDS.with(|b| b.borrow().get(k).map(|&s| vec![s]))
        } else {
            pass.slots_of(k)
        }
    };
    let own = own_plot(state);
    PLANTED.with(|p| draws(ship, &p.borrow().plans, own, eye, &slots, out));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The homestead's kitchen garden, the garden the older tests build.
    fn kitchen() -> Garden {
        ("homestead".to_string(), "kitchen_garden".to_string())
    }

    /// The shipped ship with this game's home on p1: its neighbours are the other homestead plots.
    fn ship_on_p1() -> ShipStructure {
        let ship = ShipStructure::load_ship_file(&data()).expect("the shipped ship file");
        let design = HomeDesign::built_in("homestead").expect("the shipped homestead");
        ship.assemble(design, "p1").expect("it assembles at p1")
    }

    /// A DESIGN'S GARDEN PLAN IS ITS GARDEN (2026-12-20): `design_beds` reads the homestead's plan
    /// (data/homes/gardens/) and gives its soil beds, each a machine grown in a soil medium, and its
    /// trees and bushes, each a lone plant with no machine, every one inside the design's garden;
    /// and every crop of it is drawn as a likeness of itself, a recipe in data/plants_visual.ron or a
    /// stage model set in assets/models/plants/, never the generic herb a species with neither gets
    /// (plant_mesh.rs `generic_visual`). A data folder with no plans gives none.
    ///
    /// Seen red 2026-12-20 with no garden plan: "the homestead's garden is read" (the beds were read
    /// from data/machines/homestead.ron, which no design has had since 2026-12-11).
    #[test]
    fn a_design_s_garden_plan_is_its_garden() {
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let design = HomeDesign::built_in_ref("homestead").unwrap();
        let beds = design_beds(&data(), "kitchen_garden", design, &media);
        assert!(beds.iter().any(|b| b.machine.is_some()), "the homestead's garden is read: its beds");
        assert!(beds.iter().any(|b| b.machine.is_none()), "the homestead's garden is read: its trees");
        let garden = design.body.zones.iter().find(|z| z.id == "room-garden").expect("the homestead has its garden");
        let visuals_text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = humanity_terrain::plant_mesh::PlantVisualRegistry::from_ron(&visuals_text).expect("data/plants_visual.ron parses");
        let models = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("models").join("plants");
        for b in &beds {
            if let Some(m) = &b.machine {
                let medium = media.iter().find(|x| x.matches(m)).unwrap_or_else(|| panic!("{m} has a medium"));
                assert!(medium.id.ends_with("_bed") && !medium.stacked, "{m} grows in {}, not a soil bed", medium.id);
            }
            let (x0, z0) = (garden.origin.0, garden.origin.2);
            assert!(b.pos.x >= x0 && b.pos.x <= x0 + garden.size.0 && b.pos.z >= z0 && b.pos.z <= z0 + garden.size.2, "{:?} stands in the garden: {:?}", b.crop, b.pos);
            let crop = b.crop.as_deref().expect("the plan sows every bed");
            let set = visuals.stage_model_for(crop);
            let modelled = models.join(format!("{set}_4")).is_dir();
            assert!(visuals.get(crop).is_some() || modelled, "{crop} is drawn as the generic herb: no recipe in data/plants_visual.ron and no stage model {set}_1..4");
        }
        let scratch = humanity_core::test_temp::dir("plot_garden_no_plans");
        assert!(design_beds(&scratch, "kitchen_garden", design, &media).is_empty(), "with no plans, a kind has no garden");
    }

    /// A LONE PLANT IS ONE PLANT, AND A BED HOLDS WHAT FITS: a tree in the ground is one plot holding
    /// exactly one plant, at the growth the plan gives it; a bed's plot holds as many plants as its
    /// ground over the crop's ground per plant (a 1 m2 plot of a crop at 0.25 m2 holds 4), and a
    /// crop needing more ground than the plot still draws one.
    #[test]
    fn a_lone_plant_is_one_plant() {
        let fig = Bed { machine: None, crop: Some("fig".into()), pos: Vec3::new(3.0, 0.0, 2.5), yaw_deg: 0.0, size: (0.0, 0.0, 0.0), growth: Some(0.8) };
        let bed = Bed { machine: Some("grow_bed".into()), crop: Some("potato".into()), pos: Vec3::new(6.0, 0.0, 12.0), yaw_deg: 0.0, size: (2.0, 0.4, 1.0), growth: None };
        let crop_of = |b: &Bed| Some((b.crop.clone().unwrap(), Some(if b.machine.is_none() { 16.0 } else { 0.25 })));
        let job = garden_job(&kitchen(), &[fig, bed], &crop_of, &|_: &str| 2u32, false).expect("a garden");
        assert_eq!(job.crops.len(), 3, "the fig, and the bed's two plots");
        assert_eq!((job.crops[0].def_id.as_str(), job.crops[0].holds, job.crops[0].t), ("fig", 1, 0.8));
        assert_eq!(job.crops[1].holds, 4, "a 1 m2 plot of a crop at 0.25 m2 a plant holds 4");
        assert_eq!(plants_on(1.0, Some(2.0)), 1, "a crop needing more ground than the plot still draws one");
        assert_eq!(plants_on(1.0, None), 1);
    }

    /// THE OWN PLOT SHOWS ITS PLAN UNTIL IT IS GARDENED: with no bed of the household in the garden,
    /// the player's own plot draws its planned garden; a soil bed placed in the garden ends that; a
    /// machine elsewhere on the plot (a greenhouse's bed) does not.
    #[test]
    fn the_own_plot_shows_its_plan_until_gardened() {
        let ship = ship_on_p1();
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let p1 = ship.home_plot().expect("the home stands on p1").clone();
        assert_eq!(own_unworked(&ship, "room-garden", &[], &media).map(|p| p.id.clone()), Some(p1.id.clone()), "an ungardened own plot shows its plan");
        let o = Vec3::new(p1.origin.0, p1.origin.1, p1.origin.2);
        let in_garden = [("grow_bed".to_string(), o + Vec3::new(10.0, 0.0, 10.0))];
        assert!(own_unworked(&ship, "room-garden", &in_garden, &media).is_none(), "a bed in the garden: the player gardens it");
        let in_glass = [("grow_bed".to_string(), o + Vec3::new(27.0, 0.0, 48.0))];
        assert!(own_unworked(&ship, "room-garden", &in_glass, &media).is_some(), "a bed in the warm glass leaves the garden planned");
    }

    /// A PLOT'S GARDEN DRAWS (2026-11-14, the neighbours'; the own plot's since 2026-12-20). A
    /// design's garden is its beds' plots, one crop a plot, and the far level asks for a quarter of
    /// the clumps; and with each design's garden built, a plot within the near range draws its
    /// design's near garden at its plot, one farther out the far garden, and none past `FAR_M`; the
    /// player's own plot draws only when it is given as `own`. Measured on what is DRAWN (the render
    /// objects and where they stand), not on what was asked.
    ///
    /// Seen red 2026-11-14 with `draws` pushing nothing: "r3's garden is not drawn from the green
    /// behind it" (the Row Street version of this test).
    #[test]
    fn a_plot_s_garden_draws() {
        let ship = ship_on_p1();
        // Three soil beds of two plots each, as a design's yard might hold.
        let beds: Vec<Bed> = (0..3)
            .map(|i| Bed { machine: Some("grow_bed".into()), crop: None, pos: Vec3::new(12.0, 0.0, 2.0 + 2.0 * i as f32), yaw_deg: 0.0, size: (2.4, 0.3, 1.2), growth: None })
            .collect();
        let crop_of = |_: &Bed| Some(("potato".to_string(), Some(0.25)));
        let plots_of = |_: &str| 2u32;
        let near = garden_job(&kitchen(), &beds, &crop_of, &plots_of, false).expect("a near garden");
        let far = garden_job(&kitchen(), &beds, &crop_of, &plots_of, true).expect("a far garden");
        assert_eq!(near.crops.len(), 6, "six plots, one crop each");
        assert_eq!((near.cap_share, far.cap_share), (1.0, FAR_SHARE));
        assert_ne!(near.key, far.key);
        // Meshes 7 and 8 stand for the built near and far gardens.
        let slots = |k: &str| -> Option<Vec<(usize, usize)>> {
            if k == key("homestead", "kitchen_garden", false) {
                Some(vec![(7, 1)])
            } else if k == key("homestead", "kitchen_garden", true) {
                Some(vec![(8, 1)])
            } else {
                None
            }
        };
        // Standing in the middle of p2: p2 itself within the near range, p4 (37.5 m off) in the far
        // range, p5 (85.5 m) past it, on the generated ship since 2026-12-18.
        let (inside, far_off, past) = ("p2", ["p4"], "p5");
        let p = ship.plots.iter().find(|p| p.id == inside).expect("the ship has p2");
        let eye = Vec3::new(p.origin.0 + p.size.0 / 2.0, 1.7, p.origin.2 + p.size.2 / 2.0);
        // Every plot dealt the kitchen garden, so this test is the levels', not the deal's.
        let plans: BTreeMap<String, String> = ship.plots.iter().map(|p| (p.id.clone(), "kitchen_garden".to_string())).collect();
        let mut out = Vec::new();
        draws(&ship, &plans, None, eye, &slots, &mut out);
        let plot = |id: &str| ship.plots.iter().find(|p| p.id == id).cloned().unwrap();
        let dist = |id: &str| {
            let p = plot(id);
            let (o, s) = (Vec3::new(p.origin.0, p.origin.1, p.origin.2), Vec3::new(p.size.0, p.size.1, p.size.2));
            (o - eye).max(eye - (o + s)).max(Vec3::ZERO).length()
        };
        let at = |out: &Vec<RenderObject>, id: &str| {
            let p = plot(id);
            out.iter().filter(|o| o.position == Vec3::new(p.origin.0, p.origin.1, p.origin.2)).map(|o| o.mesh).collect::<Vec<_>>()
        };
        assert_eq!(at(&out, inside), vec![7], "{inside}'s garden is not drawn from inside it");
        for id in far_off {
            assert!(dist(id) > NEAR_M && dist(id) <= FAR_M, "{id} stands in the far range ({} m)", dist(id));
            assert_eq!(at(&out, id), vec![8], "{id}, {:.0} m away, draws the far garden", dist(id));
        }
        assert!(at(&out, "p1").is_empty(), "the player's own plot draws a garden it was not given");
        assert!(dist(past) > FAR_M, "{past} stands past the far range");
        assert!(at(&out, past).is_empty(), "{past}, {:.0} m away, draws a garden", dist(past));
        // Given as the own plot, p1 draws its near garden to an eye in its middle.
        let own = ship.home_plot().cloned().expect("p1 is the home's");
        let mid = Vec3::new(own.origin.0 + own.size.0 / 2.0, 1.7, own.origin.2 + own.size.2 / 2.0);
        let mut with_own = Vec::new();
        draws(&ship, &plans, Some(&own), mid, &slots, &mut with_own);
        assert_eq!(at(&with_own, "p1"), vec![7], "the own plot, given, draws its garden");
    }

    /// A GARDEN NEVER POPS AT ITS HAND-OFFS (2026-12-20). Walking away from a plot in 1 cm steps,
    /// each level's share of the screen (its `RenderObject::fade` read as the share of the Bayer
    /// threshold it keeps: a fade t > 0 keeps t, -t keeps 1 - t, 0 keeps all) changes by at most 5%
    /// a step; the levels together never cover more than the whole, and they cover all of it until
    /// the far level's closing band; past `FAR_M` nothing is drawn. The fidelity review of
    /// 2026-12-20 saw the near level swap for the far at 30 m, and the far vanish at 72 m, in one
    /// frame.
    ///
    /// Seen red 2026-12-21 with every level drawn whole (fade 0): "the near level jumps from 1.00 to
    /// 0.00 of the screen at 30.01 m".
    #[test]
    fn a_garden_dissolves_between_its_levels() {
        let kept = |fade: f32| if fade > 0.0 { fade } else if fade < 0.0 { 1.0 + fade } else { 1.0 };
        let cover = |d: f32| {
            let mut c = [0.0f32; 2];
            for (far, fade) in levels_at(d).into_iter().flatten() {
                c[far as usize] += kept(fade);
            }
            c
        };
        let name = ["near", "far"];
        let mut last = cover(0.0);
        assert_eq!(last, [1.0, 0.0], "at the plot the near level is drawn whole");
        for step in 1..=((FAR_M + 1.0) * 100.0) as u32 {
            let d = step as f32 / 100.0;
            let c = cover(d);
            for level in 0..2 {
                assert!(
                    (c[level] - last[level]).abs() <= 0.05,
                    "the {} level jumps from {:.2} to {:.2} of the screen at {d:.2} m",
                    name[level],
                    last[level],
                    c[level]
                );
            }
            assert!(c[0] + c[1] <= 1.0 + 1e-4, "both levels drawn over each other at {d:.2} m: {c:?}");
            if d < FAR_M * (1.0 - FADE_SHARE) {
                assert!((c[0] + c[1] - 1.0).abs() < 1e-4, "the garden is thinned at {d:.2} m: {c:?}");
            }
            last = c;
        }
        assert_eq!(cover(FAR_M + 0.5), [0.0, 0.0], "nothing past the far reach");
    }

    /// EACH PLOT DRAWS THE GARDEN IT WAS DEALT (2026-12-20, home-grid.md 13.6 rung 3). On the
    /// shipped ship with the home on p1, the homestead's recipe (data/homes/variety/homestead.ron)
    /// deals every homestead plot a garden, each offered garden to as many plots as its weight says
    /// to the nearest plot, so the twelve show every one; the park and the commons, with no recipe,
    /// keep their default plans; and from the middle of each homestead plot, the near garden drawn
    /// at that plot is the one it was dealt (the player's own plot given as `own`).
    ///
    /// Seen red 2026-12-21 with every plot dealt the recipe's first option: "kitchen_garden is dealt
    /// to 12 of the 12 homesteads; its weight says 6".
    #[test]
    fn each_plot_draws_the_garden_it_was_dealt() {
        let ship = ship_on_p1();
        let plans = plot_plans(&ship, &data());
        let recipe = Recipe::load(&data(), "homestead").expect("data/homes/variety/homestead.ron");
        let offered = &recipe.choices.iter().find(|c| c.choice == GARDEN_CHOICE).expect("the homestead's garden choice").options;
        let homesteads: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind == "homestead").collect();
        let shares = humanity_ship::home_variety::shares(offered, homesteads.len());
        for (o, want) in offered.iter().zip(shares) {
            let got = homesteads.iter().filter(|p| plans.get(&p.id) == Some(&o.pick)).count();
            assert_eq!(got, want, "{} is dealt to {got} of the {} homesteads; its weight says {want}", o.pick, homesteads.len());
        }
        for p in ship.plots.iter().filter(|p| p.kind != "homestead") {
            if let Some((default, _)) = GardenPlan::for_design(&data(), &p.kind) {
                assert_eq!(plans.get(&p.id), Some(&default), "{} ({}) keeps its default plan", p.id, p.kind);
            }
        }
        // Each offered garden's near level stands as mesh 100 + its place in the offer.
        let at_offer = |plan: &str| offered.iter().position(|o| o.pick == plan);
        let slots = |k: &str| offered.iter().position(|o| k == key("homestead", &o.pick, false)).map(|i| vec![(100 + i, 1)]);
        let home = ship.home_plot().map(|h| h.id.clone());
        for p in homesteads {
            let mid = Vec3::new(p.origin.0 + p.size.0 / 2.0, 1.7, p.origin.2 + p.size.2 / 2.0);
            let own = (home.as_ref() == Some(&p.id)).then_some(p);
            let mut out = Vec::new();
            draws(&ship, &plans, own, mid, &slots, &mut out);
            let here: Vec<usize> = out.iter().filter(|o| o.position == Vec3::new(p.origin.0, p.origin.1, p.origin.2)).map(|o| o.mesh).collect();
            let dealt = plans.get(&p.id).expect("every homestead plot is dealt a garden");
            let want = 100 + at_offer(dealt).expect("it was dealt an offered garden");
            assert_eq!(here, vec![want], "{} draws {here:?}; the garden it was dealt, {dealt}, is {want}", p.id);
        }
    }

    /// EVERY PLANTED PLOT STANDS ON ITS GROUND (2026-12-20). With the home on p1, every homestead
    /// plot of the ring, the neighbours' and p1's own, has its plan's ground: its garden's 34 x 34 m
    /// and its open grass in data/ship/looks.ron's "soil_on_steel_deck", one quad each a centimetre
    /// over its floor, its uv its ship metres; every vertex of the ground lies inside some plot. A
    /// room built where the own garden was (the own design's garden zone no longer a garden) takes
    /// the own plot's garden ground away and leaves the neighbours theirs.
    ///
    /// Seen red 2026-12-20 with the plans naming no ground: "plot p1's garden stands on the bare deck".
    #[test]
    fn every_planted_plot_stands_on_its_ground() {
        let mut ship = ship_on_p1();
        let plans = GardenPlan::load_all(&data());
        let dealt = plot_plans(&ship, &data());
        let quads = |ship: &ShipStructure| -> Vec<(f32, f32, f32, f32, f32)> {
            let meshes = ground_meshes(ship, &plans, &dealt);
            let Some((vs, is)) = meshes.get("soil_on_steel_deck") else { return Vec::new() };
            assert_eq!(is.len() * 4, vs.len() * 6, "two triangles a quad");
            vs.chunks(4)
                .map(|q| {
                    for v in q {
                        assert_eq!(v.uv, [v.position[0], v.position[2]], "the ground's uv is its ship metres");
                        assert_eq!(v.normal, [0.0, 1.0, 0.0]);
                    }
                    (q[0].position[0], q[0].position[2], q[2].position[0], q[2].position[2], q[0].position[1])
                })
                .collect()
        };
        let homesteads: Vec<Plot> = ship.plots.iter().filter(|p| p.kind == "homestead").cloned().collect();
        assert!(homesteads.len() >= 2, "the ring has homestead plots");
        let has = |qs: &[(f32, f32, f32, f32, f32)], p: &Plot, rect: (f32, f32, f32, f32)| {
            let (ox, oy, oz) = p.origin;
            let want = (ox + rect.0, oz + rect.1, ox + rect.2, oz + rect.3, oy + SLAB_DRAW_LIFT_M);
            qs.iter().any(|q| [q.0 - want.0, q.1 - want.1, q.2 - want.2, q.3 - want.3, q.4 - want.4].iter().all(|d| d.abs() < 1e-3))
        };
        let all = quads(&ship);
        for p in &homesteads {
            assert!(has(&all, p, (0.0, 0.0, 34.0, 34.0)), "plot {}'s garden stands on the bare deck", p.id);
            assert!(has(&all, p, (0.0, 34.0, 13.0, 55.0)), "plot {}'s open grass stands on the bare deck", p.id);
        }
        let inside_some_plot = |x: f32, z: f32| ship.plots.iter().any(|p| x >= p.origin.0 - 1e-3 && x <= p.origin.0 + p.size.0 + 1e-3 && z >= p.origin.2 - 1e-3 && z <= p.origin.2 + p.size.2 + 1e-3);
        for q in &all {
            assert!(inside_some_plot(q.0, q.1) && inside_some_plot(q.2, q.3), "ground off every plot: {q:?}");
        }
        // A room where the own garden was: its ground goes, the neighbours' stays.
        let home = ship.zones.iter_mut().find(|z| z.id == HOME_ZONE_ID).expect("the home's zone");
        home.body.zones.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.room_type = Some("studio".into()));
        let p1 = ship.home_plot().cloned().expect("the home stands on p1");
        let built_over = quads(&ship);
        assert!(!has(&built_over, &p1, (0.0, 0.0, 34.0, 34.0)), "the own garden, built over, keeps its ground");
        assert!(has(&built_over, &p1, (0.0, 34.0, 13.0, 55.0)), "the own open grass, still a garden, loses its ground");
        let other = homesteads.iter().find(|p| p.id != p1.id).expect("a neighbour's homestead");
        assert!(has(&built_over, other, (0.0, 0.0, 34.0, 34.0)), "{}'s garden lost its ground to p1's room", other.id);
    }
}
