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
//! WHAT THIS DOES. Each garden, one garden plan (data/homes/gardens/, read by
//! crates/humanity-ship/src/gardens.rs: blocks of soil beds sown with crops, and trees and bushes
//! standing alone), is baked ONCE, at two levels, and drawn at every plot dealt it near the
//! eye, as the operator's performance note asked (2026-11-14): "an open view shows every
//! neighbour's garden, so gardens past the near range draw through the instanced, levelled
//! vegetation path, never one draw per plant". One merged mesh a garden and a level (all of its
//! beds' and trees' plants, built by the garden's own worker, `plant_pass`, through the main plant
//! pass so the stage models and materials are shared), its beds one more, and each plot draws those
//! few meshes moved to its plot: a draw a mesh a plot, whatever the plant count. Within `NEAR_M` the
//! near level (every plant the bed draws for you); out to `FAR_M` the far level (a quarter of the
//! clumps, each widened to cover the same ground: `GroupJob::cap_share`); beyond, nothing.
//!
//! WHICH GARDEN (2026-12-20, home-grid.md 13.6 rung 3). Each plot draws the garden plan its kind's
//! recipe dealt it (data/homes/variety/<kind>.ron's garden choice, crates/humanity-ship/src/
//! home_variety.rs `plot_looks`), else its kind's default plan, so the homesteads are not one garden
//! copied twelve times. A GARDEN is a plan (`Garden`), built from the corner of the room it fills: each
//! is baked once, and every plot dealt it draws the same meshes there, whichever house design stands on
//! the plot and wherever that design has the room (`plot_plans`, worked out when the plots change).
//!
//! A SHARED PLACE'S GARDEN (2026-12-22, home-grid.md section 11 and its rung 6). A plan whose `place`
//! names a shared place (the town centre's square, data/homes/gardens/town_square.ron) is drawn there
//! by the same path as a plot's: its rooms are the ship's own, and it stands where the place does
//! (`sites`). A plan for the towns' streets (humanity_ship::street_trees) stands on every stretch of them the same way.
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
//! that. Draws: a garden's plants, its beds' boards, the soil in them and a trained row's wires, for
//! the garden and each planted greenhouse of a plot, so the dozen plots that stand are at most some 200 draws
//! (about 0.2 ms of CPU, renderer.md's 1 us a draw). The bake is the worker's, off the
//! frame. Memory: two levels a design, tens of megabytes at most. Measured at the noon vantage in
//! the rig: see docs/design/home-grid.md rung 9.
//!
//! THE PICTURES (2026-12-21, docs/design/plant-impostors.md rung 1). Past the far mesh level, out to
//! `PICTURE_M`, each garden's lone plants (its trees and bushes) are drawn as pictures: the plant
//! seen from 64 directions ahead of time, one picture a crop and growth whatever the garden, drawn
//! one quad a plant and lit live (renderer/plant_impostors.rs). The far mesh dissolves into them
//! over its last 12%, as the near mesh dissolves into the far one (`levels_at`), and they dissolve
//! to nothing over their own last 12%; the beds' boxes go on to there too. Before them every garden
//! past 72 m stood bare, so from any home ten of the other eleven gardens were ground and nothing on
//! it. Settings > Graphics > Far gardens and the `impostors` pin turn them off (the red twin).
//!
//! THE TREES WITH FULL CROWNS (2026-12-25, renderer/tree_garden.rs; which they are, data/plants_visual.ron
//! `crown`, `planet_tree`), the bushes among them. A near garden leaves them out of its mesh and each is drawn by itself (`tree_draws`), whole close
//! by and plain past `TREE_NEAR_M`, and with leaves of many pieces within `TREE_CLOSE_M`, from two or three meshes a kind (`Finely`) that every garden shares; they cast shadows and stand
//! in mirrors as anything drawn does. The far mesh and the pictures hold the plain ones.
//!
//! WHAT IS BUILT FROM ITS PARTS (2026-12-25, crates/humanity-terrain/src/crop_mesh.rs) and stands alone, a lavender, a rose, a sage, is drawn
//! by itself near by too, close to `ONE_CLOSE_M`, whole to `ONE_NEAR_M` and plain past it. In its garden's one mesh all of it was whole, and every lamp whose light
//! reached the garden drew all of it for its shadows: the town hall's roof had 450,000 triangles, and the lamps' shadows at home 1's gate
//! had become 1.4 ms dearer.
//!
//! THE GROUND (2026-12-20). Under the plants, each plan's `ground` (crates/humanity-ship/src/
//! gardens.rs, "THE GROUND"): its areas drawn in their looks from data/ship/looks.ron over every
//! planted plot, the player's own included whether or not they garden it, at every distance
//! (`ground_meshes`, `prepare_planted`).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use glam::{Mat3, Quat, Vec3};
use humanity_core::cores;
use humanity_core::vertex::Vertex;
use humanity_ship::gardens::{GardenPlan, GroundArea, COPY_PLANTS_M, FADE_SHARE, FAR_M, FAR_SHARE, NEAR_M, PICTURE_M};
use humanity_ship::home_structure::{rect_without, Zone, SLAB_DRAW_LIFT_M};
use humanity_ship::home_variety::{design_of, looks_of_plots, models, Recipe, GARDEN_CHOICE};
use humanity_ship::near_ground::NearGround;
use humanity_ship::neighbours::NeighbourView;
use humanity_ship::ring_plots::{centre_of, STREET_PURPOSE};
use humanity_ship::ship_looks::ShipLooks;
use humanity_ship::ship_structure::{Plot, ShipStructure, ShipZone, HOME_ZONE_ID};
use humanity_ship::shown_home::House;
use humanity_ship::street_trees::{stretches, Stretch, TOWN_STREET};
use humanity_ship::streets::Streets;
use humanity_ship::zone_finder::Zones;
use humanity_terrain::plant_mesh::PlantVisualRegistry;

use crate::engine::frame_floor::PlateParts;
use crate::engine::grow_tower::Helix;
use crate::engine::home_meshes::picture_of;
use crate::engine::lawns::{self, Block, Heap};
use crate::engine::petals::{self, Blossom};
use crate::engine::plant_layout::{plot_rects, PlotRect};
use crate::engine::plant_pass::{CropDraw, GroupJob, GroupLayout};
use crate::engine::plot_copies::Grove;
use crate::engine::state::EngineState;
use crate::renderer::mesh::Mesh;
use crate::renderer::plant_impostors::{ImpostorInstance, PartColour, PicturePart};
use crate::renderer::tree_mesh::{self, garden_tree_stage, stands_as_a_tree};
use crate::renderer::RenderObject;

/// The plant pass's key prefix for a planned garden: never drawn where it was built (at the
/// origin, in the plan's own metres) but at each plot (`push_draws`).
pub const GROUP_PREFIX: &str = "plot-garden:";

/// A garden as it is built and drawn: its plan, a file id of data/homes/gardens/.
pub type Garden = String;

/// Each site's garden plans, by plot id or a shared place's name (`PLACE`), one a room: its garden's
/// first, then its greenhouses' (`plot_plans`). Each with the low corner of the room it fills, in the
/// metres of its site's own file (`room_corner`, `Site::at`).
pub type SitePlans = BTreeMap<String, Vec<(Garden, Vec3)>>;

/// What a shared place is called where a plot's id would be: this and the place's zone id, so no
/// place is ever taken for a plot.
const PLACE: &str = "place:";
/// The same for a stretch of a town's street, by its name (`Stretch::name`).
const STREET: &str = "street:";

/// A garden whose room's floor is higher than this over its site's stands on a roof, metres (`Site::garden_away`).
const UPSTAIRS_M: f32 = 1.0;
/// How much farther off a roof's garden counts for each metre the eye is below its floor.
const BELOW: f32 = 18.0;

/// Where a garden stands on the ship: a plot, or a shared place with a plan (`PLACE`), its corner and
/// size in ship metres, whether what stands on it is turned half round (humanity_ship::half_turn), and its rooms
/// as they stand.
struct Site<'a> {
    id: &'a str,
    origin: Vec3,
    size: Vec3,
    half_turn: bool,
    zones: &'a [Zone],
}

impl<'a> Site<'a> {
    fn of_plot(p: &'a Plot, zones: &'a [Zone]) -> Self {
        Site { id: &p.id, origin: p.origin.into(), size: p.size.into(), half_turn: p.half_turn(), zones }
    }

    /// The rooms as the file of what stands here has them, which is what a plan is laid on.
    fn rooms(&self) -> Cow<'a, [Zone]> {
        if self.half_turn { Cow::Owned(humanity_ship::half_turn::rooms((self.size.x, self.size.z), self.zones)) } else { Cow::Borrowed(self.zones) }
    }

    /// Where a point of that file is, ship metres.
    fn at(&self, p: Vec3) -> Vec3 {
        self.origin + if self.half_turn { Vec3::new(self.size.x - p.x, p.y, self.size.z - p.z) } else { p }
    }

    /// How far `eye` is from the box it fills, metres: none inside it.
    fn away(&self, eye: Vec3) -> f32 {
        (self.origin - eye).max(eye - (self.origin + self.size)).max(Vec3::ZERO).length()
    }

    /// How far `eye` is from the garden whose room's low corner is `at` in that file, metres, and None where nothing of it can be
    /// seen. One on the ground is as far as its site. One on a roof (its floor over `UPSTAIRS_M`) is as far as its own room,
    /// and `BELOW` metres farther for each metre the eye is under its floor: from the ground no more than the tops of it shows
    /// over the roof's edge, and as you climb to it the near garden comes in. Right under that floor, nothing of it shows.
    fn garden_away(&self, at: Vec3, eye: Vec3) -> Option<f32> {
        if at.y < UPSTAIRS_M {
            return Some(self.away(eye));
        }
        let Some(room) = self.rooms().iter().find(|z| Vec3::from(z.origin) == at).map(|z| Vec3::from(z.size)) else { return Some(self.away(eye)) };
        let (a, b) = (self.at(at), self.at(at + room));
        let (lo, hi) = (a.min(b), a.max(b));
        let off = (lo - eye).max(eye - hi).max(Vec3::ZERO);
        let below = (lo.y - eye.y).max(0.0);
        let aside = Vec3::new(off.x, 0.0, off.z).length();
        (below == 0.0 || aside > 0.0).then_some(off.length() + BELOW * below)
    }

    /// How what that file holds stands.
    fn turn(&self) -> Quat {
        if self.half_turn { Quat::from_xyzw(0.0, 1.0, 0.0, 0.0) } else { Quat::IDENTITY }
    }
}

/// Every site but the player's own plot: each neighbour's, and each shared place and each stretch of a town's street `plans` names.
fn sites<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, plans: &'a SitePlans) -> impl Iterator<Item = Site<'a>> {
    let zones: Zones<'a> = ship.into();
    let places = plans.keys().filter_map(move |key| {
        let z = &zones.ship.zones[zones.index_of(key.strip_prefix(PLACE)?)?];
        let size = Vec3::new(z.body.width, z.body.height, z.body.depth);
        Some(Site { id: key, origin: z.origin.into(), size, half_turn: false, zones: &z.body.zones })
    });
    let along = plans.range(STREET.to_string()..).map_while(|(key, _)| Some((key, key.strip_prefix(STREET)?))).filter_map(move |(key, name)| {
        let s = Stretch::of_name(zones.ship.floor.as_ref()?, name)?;
        // As tall as a street tree, so that an eye among the branches is still in it.
        Some(Site { id: key, origin: s.corner.into(), size: Vec3::new(s.size.0, 6.0, s.size.1), half_turn: false, zones: &[] })
    });
    view.neighbours.iter().map(|n| Site::of_plot(&n.plot, &n.design.body.zones)).chain(places).chain(along)
}

/// The low corner of room `id` of `zones`, on its floor, in their body's metres: where the plan that
/// fills it is measured from. None with no such room.
pub(crate) fn room_corner(zones: &[Zone], id: &str) -> Option<Vec3> {
    zones.iter().find(|z| z.id == id).map(|z| z.origin.into())
}

/// The player's own rooms, standing on their plot: None with the home put away.
fn own_rooms(ship: &ShipStructure) -> Option<(&Plot, &humanity_ship::ship_structure::ShipZone)> {
    ship.home_plot().zip(ship.zones.iter().find(|z| z.id == HOME_ZONE_ID))
}

/// The growth a design's beds are drawn at, bed by bed in turn: well grown, not all alike. A
/// planting's own `growth` in the plan wins.
const GROWTH: [f32; 3] = [0.55, 0.75, 0.9];

/// The ground one lone plant's plot is drawn on, metres a side: it holds exactly one plant
/// (`garden_job`), so the size only sets how far the plant's spot can be nudged.
const LONE_PLANT_M: f32 = 1.0;

/// One bed, or one tree or bush in the open ground, of a planned garden, in the plan's own
/// metres (from the corner of the room it fills): its machine type (None for a plant in the ground), the crop the plan sows in it, its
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

/// The plant pass key of plan `plan`'s garden at a level.
pub fn key(plan: &str, far: bool) -> String {
    format!("{GROUP_PREFIX}{plan}:{}", if far { "far" } else { "near" })
}

/// How finely a plant that stands by itself is drawn: right before your eyes its leaves have many pieces, a few steps off it is whole, and
/// farther off plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finely {
    Close,
    Whole,
    Plain,
}

impl Finely {
    /// Those `crop` is made in, nearest first: close only what has leaves of a shape.
    fn of(visuals: &PlantVisualRegistry, crop: &str) -> impl Iterator<Item = Finely> {
        let finer = match visuals.get(crop).filter(|v| tree_mesh::stands_as_a_tree(v)) {
            Some(tree) => tree.finer_close_by(),
            None => visuals.crop(crop).is_some_and(|c| c.finer_close_by()),
        };
        [Finely::Close, Finely::Whole, Finely::Plain].into_iter().filter(move |how| finer || *how != Finely::Close)
    }

    fn name(self) -> &'static str {
        match self {
            Finely::Close => "close",
            Finely::Whole => "full",
            Finely::Plain => "plain",
        }
    }
}

/// The plant pass key of the tree of `crop` at `stage` (`garden_tree_stage`), drawn so finely.
fn tree_key(crop: &str, stage: u32, how: Finely) -> String {
    format!("{GROUP_PREFIX}tree:{crop}:{stage}:{}", how.name())
}

/// The key of what the plants of `key` are drawn with farther off; None for the plainest, and for what is no garden's.
pub(crate) fn plainer(key: &str) -> Option<String> {
    let of = key.strip_prefix(GROUP_PREFIX)?;
    let name = [(":near", ":far"), (":close", ":plain"), (":full", ":plain")].iter().find_map(|(fine, plain)| Some(of.strip_suffix(fine)?.to_string() + plain))?;
    Some(format!("{GROUP_PREFIX}{name}"))
}

/// Whether `crop` is a tree with a full crown (data/plants_visual.ron `crown`, `planet_tree`).
fn crowned(visuals: &PlantVisualRegistry, crop: &str) -> bool {
    visuals.get(crop).is_some_and(tree_mesh::stands_as_a_tree)
}

/// How many plants of a kind built from its parts are made for all that stand alone, each turned its own way.
const ONES: u32 = 3;

/// The plant pass key of such a plant (`crops` in data/plants_visual.ron), `age` hundredths grown: `one` of `ONES`.
fn one_key(crop: &str, age: u32, one: u32, how: Finely) -> String {
    format!("{GROUP_PREFIX}one:{crop}:{age}:{one}:{}", how.name())
}

/// Its growth as its key has it.
fn hundredths(t: f32) -> u32 {
    (t * 100.0).round() as u32
}

/// The key of the mesh a lone plant is drawn with near by, so finely; None for one that stays in its garden's mesh.
fn lone_key(visuals: &PlantVisualRegistry, plant: &LonePlant, how: Finely) -> Option<String> {
    if crowned(visuals, &plant.crop) {
        return Some(tree_key(&plant.crop, garden_tree_stage(plant.t), how));
    }
    visuals.crop(&plant.crop)?;
    Some(one_key(&plant.crop, hundredths(plant.t), (plant.seed % u64::from(ONES)) as u32, how))
}

/// Garden plan `plan`'s beds (each a catalog type whose medium is soil: `GrowMedium::soil`,
/// data/garden/grow_media.ron) and its lone plants, each where the plan stands it, on its room's floor
/// or the raised ground it is on (`GardenPlan::height_at`). No plan gives none.
pub fn plan_beds(data_dir: &std::path::Path, plan: &str, media: &[humanity_systems::grow_machines::GrowMedium]) -> Vec<Bed> {
    let Some(plan) = GardenPlan::load(data_dir, plan) else { return Vec::new() };
    let defs = humanity_ship::machines::catalog::MachineCatalog::load(Some(&data_dir.join("machines"))).defs();
    plan.placed()
        .into_iter()
        .filter_map(|p| {
            let pos = Vec3::new(p.at.0, plan.height_at(p.at), p.at.1);
            match p.machine {
                Some(machine) => {
                    let medium = media.iter().find(|m| m.matches(&machine))?;
                    if !medium.soil {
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

/// One garden as ONE plant pass job: every bed's plots as rects about the plan's
/// corner (a bed turned a quarter swaps its plot's sides; the rest keep theirs), one crop a plot,
/// and each lone plant one plot holding exactly one plant. `crop_of(bed)` gives the crop and its
/// ground per plant (m2, data/plants.csv `area_per_plant_m2`); a plot of a bed holds as many as fit
/// (`farming::units::plants_in_plot`), at least one.
pub(crate) fn garden_job(garden: &str, beds: &[Bed], crop_of: &dyn Fn(&Bed) -> Option<(String, Option<f32>)>, plots_of: &dyn Fn(&str) -> u32, far: bool) -> Option<GroupJob> {
    use std::hash::{Hash, Hasher};
    let mut rects: Vec<PlotRect> = Vec::new();
    let mut crops: Vec<CropDraw> = Vec::new();
    for (bi, bed) in beds.iter().enumerate() {
        let Some((crop, each)) = crop_of(bed) else { continue };
        let t = bed.growth.unwrap_or(GROWTH[bi % GROWTH.len()]);
        let Some(machine) = &bed.machine else {
            crops.push(CropDraw { def_id: crop, slot: rects.len() as u32, t, wilt: 0.0, dead: false, holds: 1, apart: !far });
            rects.push(PlotRect { center: [bed.pos.x, bed.pos.z], size: [LONE_PLANT_M, LONE_PLANT_M], floor: bed.pos.y });
            continue;
        };
        let turn = Quat::from_rotation_y(bed.yaw_deg.to_radians());
        let quarter = ((bed.yaw_deg / 90.0).round() as i32).rem_euclid(2) == 1;
        for r in plot_rects(bed.size, plots_of(machine), false) {
            let c = bed.pos + turn * Vec3::new(r.center[0], 0.0, r.center[1]);
            let size = if quarter { [r.size[1], r.size[0]] } else { r.size };
            let holds = plants_on(size[0] * size[1], each);
            crops.push(CropDraw { def_id: crop.clone(), slot: rects.len() as u32, t, wilt: 0.0, dead: false, holds, apart: false });
            rects.push(PlotRect { center: [c.x, c.z], size, floor: bed.pos.y + r.floor });
        }
    }
    if crops.is_empty() {
        return None;
    }
    let key = key(garden, far);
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
/// home's grow machines where the game places them) stands inside `garden_zone`, the room of the home
/// that its garden plan fills. None with the home put away, with no such zone,
/// or once the household gardens it.
pub fn own_unworked<'a>(ship: &'a ShipStructure, garden_zone: &str, grow: &[(String, Vec3)], media: &[humanity_systems::grow_machines::GrowMedium]) -> Option<&'a Plot> {
    let (plot, home) = own_rooms(ship)?;
    let zone = home.body.zones.iter().find(|z| z.id == garden_zone)?;
    let lo = Vec3::from(home.origin) + Vec3::from(zone.origin);
    let hi = lo + Vec3::new(zone.size.0, zone.size.1, zone.size.2);
    (!gardened(lo, hi, grow.iter().map(|(ty, p)| (ty.as_str(), *p)), media)).then_some(plot)
}

/// Whether a soil bed stands between `lo` and `hi`, among the grow machines `grow`, each by its type and where it is.
fn gardened<'a>(lo: Vec3, hi: Vec3, mut grow: impl Iterator<Item = (&'a str, Vec3)>, media: &[humanity_systems::grow_machines::GrowMedium]) -> bool {
    grow.any(|(ty, p)| {
        let soil = media.iter().find(|m| m.matches(ty)).is_some_and(|m| m.soil);
        soil && p.x >= lo.x && p.x <= hi.x && p.z >= lo.z && p.z <= hi.z
    })
}

/// Whether whoever built the home shown on `plot` (engine/shown_home.rs) gardens the room `zone` of it.
fn theirs_gardened(ship: &ShipStructure, plot: &Plot, zone: &str, data_dir: &std::path::Path) -> bool {
    let Some(shown) = humanity_ship::shown_home::ShownHome::at(ship, &plot.id) else { return false };
    let Some(room) = shown.design.body.zones.iter().find(|z| z.id == zone) else { return false };
    let lo = Vec3::from(plot.origin) + Vec3::from(room.origin);
    let grow = shown.furniture.iter().map(|f| (f.kind.as_str(), Vec3::from(f.placed.pos)));
    gardened(lo, lo + Vec3::from(room.size), grow, &humanity_systems::grow_machines::load_grow_media(data_dir))
}

/// The own plot the game draws a planned garden on this frame (`own_unworked` on the game's own
/// home, the zone its plan fills as `prepare_planted` last worked it out, and its grow machines).
fn own_plot<'a>(state: &'a EngineState) -> Option<&'a Plot> {
    let ship = state.gui_state.build.ship_structure.as_ref()?;
    let zone = PLANTED.with(|p| p.borrow().own_zone.clone())?;
    let grow: Vec<(String, Vec3)> = state.grow_positions.iter().map(|g| (g.ty.clone(), g.pos)).collect();
    own_unworked(ship, &zone, &grow, &state.gui_state.homes.grow_media)
}

/// Each plot's plans, by plot id (`GardenPlan::for_plot`): the garden its kind's recipe dealt it
/// (data/homes/variety/<kind>.ron, the model home it is by `home_variety::model_of`), else its kind's by default, and its greenhouses', its grass's and its run's; a plot whose kind
/// has none has none, and a plan whose room the design standing there does not have is left out. The
/// player's own plot has none of the greenhouses': they hold their own machines and crops. And
/// each shared place's that a plan names (`GardenPlan::place`), by `PLACE` and its zone id, and the towns' streets' (`STREET`). Reads
/// the recipes and plans from disk, so it is asked when the plots change (`prepare_planted`), never
/// every frame.
pub fn plot_plans(ship: &ShipStructure, data_dir: &std::path::Path) -> SitePlans {
    let standing = ship.standing_plots();
    let looks = looks_of_plots(data_dir, &ship.id, standing.iter().map(|p| (p.id.as_str(), p.kind.as_str())));
    // What each design's plots are dealt, read once a garden.
    let mut dealt: BTreeMap<(&str, Option<&str>), Vec<(String, GardenPlan)>> = BTreeMap::new();
    let mut out = SitePlans::new();
    let view = humanity_ship::neighbours::neighbour_view(ship);
    // A home shown as its owner built it has its owner's machines and crops in its greenhouses, as your own has.
    let theirs = view.neighbours.iter().map(|n| (&n.plot, n.design_id, n.design.body.zones.as_slice(), matches!(n.design, House::Shown(_)), None));
    // Your home may name its garden itself: a home of the Home plans page does, looked round (engine/home_look.rs `plan`).
    let own = own_rooms(ship).map(|(p, home)| (p, p.kind.as_str(), home.body.zones.as_slice(), true, home.body.finishes.get(GARDEN_CHOICE)));
    for (p, design, zones, own, named) in theirs.chain(own) {
        let rooms = Site::of_plot(p, zones).rooms();
        let mut plans_of = |picked| dealt.entry((design, picked)).or_insert_with(|| GardenPlan::for_plot(data_dir, &p.kind, design, picked)).clone();
        let mut plans = plans_of(named.map(String::as_str).or_else(|| looks.get(&p.id).and_then(|l| l.pick(GARDEN_CHOICE))));
        // A garden with a tree or a bed where the room two homes share stands gives way to its kind's usual one, which has none there.
        if plans.iter().any(|(_, plan)| humanity_ship::joined::garden_in_the_way(plan, &rooms)) {
            plans = plans_of(None);
        }
        let drawn = plans.iter().enumerate().filter(|(k, (_, plan))| !own || *k == 0 || !plan.grows());
        let drawn = drawn.filter(|(k, (_, plan))| *k != 0 || !theirs_gardened(ship, p, &plan.zone, data_dir));
        let here: Vec<(Garden, Vec3)> = drawn.filter_map(|(_, (id, plan))| Some((id.clone(), room_corner(&rooms, &plan.zone)?))).collect();
        if !here.is_empty() {
            out.insert(p.id.clone(), here);
        }
    }
    let all = GardenPlan::load_all(data_dir);
    for (id, plan) in &all {
        // In every town centre that stands.
        for place in ship.zones.iter().filter(|z| plan.place.as_deref() == Some(centre_of(&z.id).0)) {
            let Some(at) = room_corner(&place.body.zones, &plan.zone) else { continue };
            out.entry(format!("{PLACE}{}", place.id)).or_default().push((id.clone(), at));
        }
    }
    // Along the towns' streets, the plans for them in turn.
    let along: Vec<&Garden> = all.iter().filter(|(_, p)| p.place.as_deref() == Some(TOWN_STREET)).map(|(id, _)| id).collect();
    if let Some(floor) = ship.floor.as_ref().filter(|_| !along.is_empty()) {
        out.extend(stretches(floor).into_iter().map(|(town, s)| (format!("{STREET}{}", s.name()), vec![(along[town % along.len()].clone(), Vec3::ZERO)])));
    }
    out
}

/// The gardens drawn: every plan `plans` gives a neighbour or a shared place (`sites`), and `own`, the
/// player's own plot while nobody gardens it (the plant pass's signature reads
/// it, so a ship loaded after the first plan, a bed placed in the own garden, or a plot dealt
/// another plan, plans the gardens again).
pub fn planted_gardens<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, own: Option<&'a Plot>, plans: &'a SitePlans) -> BTreeSet<Garden> {
    let all = sites(ship, view, plans).chain(own.map(|p| Site::of_plot(p, &[])));
    all.flat_map(|s| plans.get(s.id).into_iter().flatten().map(|(plan, _)| plan.clone())).collect()
}

/// Every garden a home of the ship's kinds may have: its model homes' (`home_variety::models`), whichever stand round you.
/// Drawn from the start, so walking from street to street builds no plant again.
fn gardens_of_kinds(ship: &ShipStructure, data_dir: &std::path::Path) -> BTreeSet<Garden> {
    let kinds: BTreeSet<&str> = ship.plots.iter().map(|p| p.kind.as_str()).collect();
    let mut out = BTreeSet::new();
    for kind in kinds {
        // A park and a commons have no recipe: every one of a kind is the same.
        let looks = Recipe::load(data_dir, kind).map_or_else(|| vec![None], |r| models(&r, &ship.id).into_iter().map(Some).collect());
        for look in looks {
            let Some((id, design)) = design_of(kind, look.as_ref()) else { continue };
            let plans = GardenPlan::for_plot(data_dir, kind, id, look.as_ref().and_then(|l| l.pick(GARDEN_CHOICE)));
            out.extend(plans.into_iter().filter(|(_, plan)| room_corner(&design.body.zones, &plan.zone).is_some()).map(|(id, _)| id));
        }
    }
    out
}

/// The gardens built and drawn now: every one a home of the ship's may have (`gardens_of_kinds`), and
/// `planted_gardens` with the game's own plot and the plots' plans as `prepare_planted` last worked them out.
pub(crate) fn planted_gardens_now(state: &EngineState) -> BTreeSet<Garden> {
    let own = own_plot(state);
    PLANTED.with(|p| {
        let p = p.borrow();
        let build = &state.gui_state.build;
        let Some((ship, view)) = build.ship_zones().zip(state.surroundings.view(build)) else { return BTreeSet::new() };
        let mut all = planted_gardens(ship, &view, own, &p.plans);
        all.extend(p.every.iter().cloned());
        all
    })
}

/// The gardens the ship's far homes show, whose trees stand past the dozen homes drawn as themselves
/// (engine/plot_copies.rs, ship generator rung 3c): none until their pictures are made.
pub(crate) fn far_gardens(state: &EngineState) -> BTreeSet<Garden> {
    state.zone_view.far.copies.gardens.iter().flatten().map(|(plan, _)| plan.clone()).collect()
}

/// The lone plants of `gardens` (`lone_plants`).
fn lone_of(state: &EngineState, gardens: impl Iterator<Item = Garden>) -> BTreeMap<Garden, Vec<LonePlant>> {
    let data_dir = humanity_core::storage::data_dir();
    let (crop_of, plots_of) = bed_readers(state, &data_dir);
    let media = &state.gui_state.homes.grow_media;
    let plants = |garden: &Garden| lone_plants(garden, &plan_beds(&data_dir, garden, media), &crop_of, &plots_of);
    let gardens: BTreeSet<Garden> = gardens.collect();
    gardens.into_iter().map(|garden| (garden.clone(), plants(&garden))).collect()
}

/// The far homes' gardens that no near plot has, their lone plants added to the near ones'.
fn prepare_far(state: &EngineState, far: &BTreeSet<Garden>) {
    let missing: Vec<Garden> = PLANTED.with(|p| far.iter().filter(|g| !p.borrow().lone.contains_key(*g)).cloned().collect());
    if missing.is_empty() {
        return;
    }
    let lone = lone_of(state, missing.into_iter());
    PLANTED.with(|p| p.borrow_mut().lone.extend(lone));
    PICTURES.with(|p| p.borrow_mut().built_from = None);
}

/// Every planted garden's jobs, both levels (`plan_plant_groups`). A bed's crop is the one
/// its plan sows, else the one data/world/showcase.ron sows in its machine; the plants a plot holds
/// come from the crop's own ground per plant.
///
/// Then each tree with a full crown that stands alone in a near garden, and each plant built from its parts, once whole and once plain
/// (`tree_draws`).
/// All of them go by the recipes too: `visuals`, whose text's hash is `vis_hash`.
pub(crate) fn jobs(state: &EngineState, visuals: &PlantVisualRegistry, vis_hash: u64) -> Vec<GroupJob> {
    if gpu_ref!(state).renderer.room_gi.neighbours_off {
        return Vec::new();
    }
    let near = planted_gardens_now(state);
    // A garden only far homes have is built at the far level alone: drawn at the homes near enough
    // (`COPY_PLANTS_M`), and it brings in the stage models its trees' pictures are taken of
    // (`prepare_pictures`).
    let gardens: BTreeSet<Garden> = near.iter().cloned().chain(far_gardens(state)).collect();
    if gardens.is_empty() {
        return Vec::new();
    }
    let data_dir = humanity_core::storage::data_dir();
    let media = &state.gui_state.homes.grow_media;
    let (crop_of, plots_of) = bed_readers(state, &data_dir);
    let mut out = Vec::new();
    for garden in gardens {
        let beds = plan_beds(&data_dir, &garden, media);
        for far in [false, true] {
            if far || near.contains(&garden) {
                out.extend(garden_job(&garden, &beds, &crop_of, &plots_of, far));
            }
        }
    }
    let trees = tree_jobs(&out, visuals);
    out.extend(trees);
    in_turn(&mut out);
    for job in &mut out {
        job.sig = (job.sig ^ vis_hash).max(1);
    }
    out
}

/// A garden's key as it looks from beside it: the biggest meshes by far, and the ones another can stand in for (`draws`).
fn is_near(key: &str) -> bool {
    key.starts_with(GROUP_PREFIX) && key.ends_with(":near")
}

/// The order the worker makes them in: every garden as it looks from afar and every tree, then the gardens as they look from beside
/// them. By name, the kitchen gardens behind the walls came before the square's trees, and somebody new saw those spring up 14 s
/// after they had arrived.
fn in_turn(jobs: &mut [GroupJob]) {
    jobs.sort_by_key(|j| is_near(&j.key));
}

/// Whether each of `wanted` is to be seen: `made` says which keys are made, and a garden's plain one stands in for its near one.
pub(crate) fn all_stand<'a>(mut wanted: impl Iterator<Item = &'a String>, made: &dyn Fn(&str) -> bool) -> bool {
    wanted.all(|k| made(k) || is_near(k) && plainer(k).is_some_and(|p| made(&p)))
}

/// The jobs of what `gardens` leave to be drawn by itself (`CropDraw::apart`), each as finely as it is drawn (`Finely::of`): the trees with full crowns, and `ONES` of each
/// plant built from its parts.
fn tree_jobs(gardens: &[GroupJob], visuals: &PlantVisualRegistry) -> Vec<GroupJob> {
    let apart = || gardens.iter().flat_map(|j| &j.crops).filter(|c| c.apart);
    let trees: BTreeSet<(&str, u32)> = apart().filter(|c| crowned(visuals, &c.def_id)).map(|c| (c.def_id.as_str(), garden_tree_stage(c.t))).collect();
    let plants: BTreeSet<(&str, u32)> = apart().filter(|c| visuals.crop(&c.def_id).is_some()).map(|c| (c.def_id.as_str(), hundredths(c.t))).collect();
    let trees = trees.into_iter().flat_map(|(crop, stage)| Finely::of(visuals, crop).map(move |how| tree_job(tree_key(crop, stage, how), crop, stage, how)));
    let plants = plants.into_iter().flat_map(|(crop, age)| (0..ONES).flat_map(move |one| Finely::of(visuals, crop).map(move |how| lone_job(one_key(crop, age, one, how), crop, age as f32 * 0.01, how))));
    trees.chain(plants).collect()
}

/// The job of one tree with a full crown by itself.
fn tree_job(key: String, crop: &str, stage: u32, how: Finely) -> GroupJob {
    lone_job(key, crop, stage as f32 * 0.25, how)
}

/// The job of one plant by itself, its foot at the origin.
fn lone_job(key: String, crop: &str, t: f32, how: Finely) -> GroupJob {
    let crops = vec![CropDraw { def_id: crop.to_string(), slot: 0, t, wilt: 0.0, dead: false, holds: 1, apart: false }];
    GroupJob { key, sig: 1, layout: GroupLayout::Alone { close: how == Finely::Close }, crops, cap_share: if how == Finely::Plain { FAR_SHARE } else { 1.0 } }
}

/// The crop a bed grows: the one its plan sows, else the one data/world/showcase.ron sows in its
/// machine.
pub(crate) fn sown(bed: &Bed, showcase: Option<&humanity_systems::grow_machines::ShowcaseCfg>) -> Option<String> {
    match (&bed.crop, &bed.machine) {
        (Some(c), _) => Some(c.clone()),
        (None, Some(m)) => showcase?.bed_crops.get(m).cloned(),
        (None, None) => None,
    }
}

/// How many plots a machine's medium has (data/garden/grow_media.ron).
pub(crate) fn plots_in(media: &[humanity_systems::grow_machines::GrowMedium], machine: &str) -> u32 {
    media.iter().find(|m| m.matches(machine)).map_or(1, |m| m.plots.max(1))
}

/// The draw key of plan `plan`'s beds on design `kind` (one mesh of every soil bed of the garden and
/// its trained rows' posts and crosspieces, and one of those rows' wires),
/// drawn at both levels: a planned garden draws no machines, so without them its plants would stand
/// in the air.
pub fn bed_key(plan: &str) -> String {
    format!("{GROUP_PREFIX}{plan}:beds")
}

/// One box a bed or a trained row's post is drawn as: the centre of its base, its turn about the
/// vertical, degrees, and its size along its own length, up and across, design metres.
pub type TurnedBox = (Vec3, f32, (f32, f32, f32));

/// The boxes of `beds` seen from far off, each its machine's footprint and height; near you each is its boards
/// (`bed_frame`). A lone plant stands in the ground and has none.
pub fn bed_boxes(beds: &[Bed]) -> Vec<TurnedBox> {
    beds.iter().filter(|b| b.machine.is_some()).map(|b| (b.pos, b.yaw_deg, b.size)).collect()
}

/// What holds up plan `plan`'s trained rows (`gardens::TrainedRow`) and its benches and things to play on
/// (`GardenPlan::woodwork`): their timber, and the rows' wires, on the floor or the raised ground each piece is over, in the plan's metres.
pub fn row_boxes(data_dir: &std::path::Path, plan: &str) -> (Vec<TurnedBox>, Vec<TurnedBox>) {
    let Some(plan) = GardenPlan::load(data_dir, plan) else { return Default::default() };
    let stand = |p: humanity_ship::gardens::Piece| (Vec3::new(p.at.0, plan.height_at((p.at.0, p.at.2)) + p.at.1, p.at.2), p.rotation, p.size);
    let of = |pieces: fn(&humanity_ship::gardens::TrainedRow) -> Vec<humanity_ship::gardens::Piece>| plan.rows.iter().flat_map(pieces).map(stand).collect();
    let mut timber: Vec<TurnedBox> = of(humanity_ship::gardens::TrainedRow::timber);
    if !plan.woodwork.is_empty() {
        match humanity_ship::woodwork::Woodwork::load(data_dir) {
            Ok(all) => timber.extend(plan.woodwork.iter().flat_map(|w| all.of(w)).map(stand)),
            Err(e) => log::warn!("plot gardens: the parks' benches are not drawn: {e}"),
        }
    }
    (timber, of(humanity_ship::gardens::TrainedRow::wires))
}

/// The look of the soil in a bed, a row of data/ship/looks.ron.
pub(crate) const BED_SOIL: &str = "bed_soil";
/// The look of the boards round a bed and of a trained row's posts, a row of data/ship/looks.ron.
pub(crate) const BED_BOARDS: &str = "bed_boards";
/// How thick the boards round a bed are, metres (a 38 mm plank, the common raised bed's).
const BED_BOARD_M: f32 = 0.04;
/// How high one of its boards is, metres: `BED_BOARDS`' own.
const BED_COURSE_M: f32 = 0.2;
/// How far the boards stand over the soil, metres: a bed is filled to a little under its rim.
const BED_RIM_M: f32 = 0.03;
/// The posts its boards are nailed to, inside its corners: how thick, and how far they stand over the boards, metres.
const BED_POST_M: f32 = 0.07;
const BED_POST_OVER_M: f32 = 0.02;

/// What stands round the soil of a bed of `size` at `pos`: its two long sides, its two ends between them, and a post in
/// each corner. No plain block (2026-12-25).
pub fn bed_frame(pos: Vec3, yaw_deg: f32, size: (f32, f32, f32)) -> Vec<TurnedBox> {
    let (w, h, d) = size;
    let turn = Quat::from_rotation_y(yaw_deg.to_radians());
    let at = |x: f32, z: f32| pos + turn * Vec3::new(x, 0.0, z);
    let (high, t) = (h + BED_RIM_M, BED_BOARD_M);
    let (side, end) = ((d - t) * 0.5, (w - t) * 0.5);
    let post = (w * 0.5 - t - BED_POST_M * 0.5, d * 0.5 - t - BED_POST_M * 0.5);
    let mut out = Vec::with_capacity(8);
    for s in [-1.0f32, 1.0] {
        out.push((at(0.0, s * side), yaw_deg, (w, high, t)));
        out.push((at(s * end, 0.0), yaw_deg + 90.0, (d - 2.0 * t, high, t)));
        out.extend([-1.0f32, 1.0].map(|e| (at(s * post.0, e * post.1), yaw_deg, (BED_POST_M, high + BED_POST_OVER_M, BED_POST_M))));
    }
    out
}

/// Pieces of wood as one mesh in the `BED_BOARDS` look: `box_mesh`, its uv metres of board, the first way along the
/// grain, which runs along the longer side of each face. A face as high as a board or higher is a whole number of them, a
/// narrower one the middle of one board, and each piece is of other boards than the next.
pub fn boards_mesh(pieces: &[TurnedBox]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut vs, is) = box_mesh(pieces);
    for (face, corners) in vs.chunks_exact_mut(4).enumerate() {
        let p = [0, 1, 2, 3].map(|k| Vec3::from(corners[k].position));
        let (a, b) = (p[1] - p[0], p[3] - p[0]);
        let (long, short, swapped) = if a.length() >= b.length() { (a.length(), b.length(), false) } else { (b.length(), a.length(), true) };
        let boards = (short / BED_COURSE_M).round();
        let across = |v: f32| if boards >= 1.0 { v * boards * BED_COURSE_M } else { BED_COURSE_M * 0.5 + (v - 0.5) * short };
        // Whole boards along and pairs of them up, so that the ends stay where they are (every other row is half a board on).
        let piece = (face / 6) as f32;
        let from = (0.2 + 3.0 * (piece % 7.0), 2.0 * BED_COURSE_M * (piece % 5.0));
        for (k, (x, y)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().enumerate() {
            let (u, v) = if swapped { (y, x) } else { (x, y) };
            corners[k].uv = [from.0 + u * long, from.1 + across(v)];
        }
    }
    (vs, is)
}

/// The soil that fills `beds` (each a machine's; a lone plant has none), one quad a bed inside its
/// boards, `SLAB_DRAW_LIFT_M` over its top, where its plants stand (`plant_layout::plot_rects`), its
/// uv the design's own metres.
pub fn bed_soil(beds: &[Bed]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut vs, mut is) = (Vec::new(), Vec::new());
    for b in beds.iter().filter(|b| b.machine.is_some()) {
        let half = [b.size.0, b.size.2].map(|s| (s * 0.5 - BED_BOARD_M).max(0.0));
        let turn = Quat::from_rotation_y(b.yaw_deg.to_radians());
        let base = vs.len() as u32;
        vs.extend([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| {
            let p = b.pos + turn * Vec3::new(x * half[0], b.size.1 + SLAB_DRAW_LIFT_M, z * half[1]);
            Vertex { position: p.to_array(), normal: [0.0, 1.0, 0.0], uv: [p.x, p.z] }
        }));
        // Facing up, as `lay_ground`'s quads.
        is.extend([0u32, 2, 1, 0, 3, 2].map(|k| base + k));
    }
    (vs, is)
}

/// `boxes` as one mesh in the design's own metres, a face a side, each wound to face out. (Until
/// 2026-12-22 the tops and undersides kept `fibonacci::wall_box`'s winding, which faces them in: a
/// wall box draws every face from both sides, these do not, so a bed was a box with no lid.)
pub fn box_mesh(boxes: &[TurnedBox]) -> (Vec<Vertex>, Vec<u32>) {
    let (mut vs, mut is) = (Vec::new(), Vec::new());
    for &(pos, yaw_deg, (w, h, d)) in boxes {
        let turn = Quat::from_rotation_y(yaw_deg.to_radians());
        let dir = turn * Vec3::X;
        let perp = Vec3::new(-dir.z, 0.0, dir.x);
        let (start, end) = (pos - dir * (w * 0.5), pos + dir * (w * 0.5));
        let (p0, p1, p2, p3) = (start - perp * (d * 0.5), start + perp * (d * 0.5), end + perp * (d * 0.5), end - perp * (d * 0.5));
        let (y0, y1) = (pos.y, pos.y + h);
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
            [0u32, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15, 16, 17, 18, 16, 18, 19, 20, 21, 22, 20, 22, 23]
                .map(|k| base + k),
        );
    }
    (vs, is)
}

/// What the player's own plants stand in: the soil in the beds, trays and fields the home holds
/// (`placed_beds`) and the clay pebbles in its grow towers' cups (`placed_towers`). What its mesh was
/// built from, and the mesh.
#[derive(Default)]
struct PlacedSoil {
    beds: Vec<Bed>,
    towers: Vec<(Vec3, Helix)>,
    mesh: Option<usize>,
}

thread_local! {
    static PLACED_SOIL: std::cell::RefCell<PlacedSoil> = std::cell::RefCell::new(PlacedSoil::default());
}

/// The machines of `placed` that are boards round soil (`GrowMedium::soil`), each where it stands, but
/// those the build editor's cut-away leaves out (`home_meshes::push_home_machines`).
fn placed_beds(placed: &[crate::engine::state::GrowSpot], media: &[humanity_systems::grow_machines::GrowMedium], cut: &crate::engine::editor::Cuts) -> Vec<Bed> {
    placed
        .iter()
        .filter(|g| is_boards(media, &g.ty) && !cut.hides(g.pos))
        .map(|g| Bed { machine: Some(g.ty.clone()), crop: None, pos: g.pos, yaw_deg: g.yaw, size: g.size, growth: None })
        .collect()
}

/// The grow towers of `placed`, each where it stands, but those the build editor's cut-away leaves out.
fn placed_towers(placed: &[crate::engine::state::GrowSpot], cut: &crate::engine::editor::Cuts) -> Vec<(Vec3, Helix)> {
    placed.iter().filter(|g| !cut.hides(g.pos)).filter_map(|g| Some((g.pos, g.helix?))).collect()
}

/// Fill the player's own beds with soil and the cups of their towers with pebbles, one mesh for them
/// all, as the gardens' beds are (`bed_soil`): a placed bed was a closed wooden box with plants on its
/// lid until 2026-12-22. Built again when one comes, goes or moves, and every frame with reuse switched
/// off.
fn prepare_placed_soil(state: &mut EngineState) {
    let beds = placed_beds(&state.grow_positions, &state.gui_state.homes.grow_media, &state.home_draw.cut);
    let towers = placed_towers(&state.grow_positions, &state.home_draw.cut);
    if humanity_core::reuse::enabled() && PLACED_SOIL.with(|s| s.borrow().beds == beds && s.borrow().towers == towers) {
        return;
    }
    let (mut v, mut i) = bed_soil(&beds);
    for (at, tower) in &towers {
        let (tv, ti) = tower.filling(*at);
        let first = v.len() as u32;
        v.extend(tv);
        i.extend(ti.into_iter().map(|k| k + first));
    }
    let renderer = &mut gpu!(state).renderer;
    let mesh = if i.is_empty() { crate::renderer::mesh::Mesh::placeholder(&renderer.device) } else { crate::renderer::mesh::Mesh::from_vertices(&renderer.device, &v, &i) };
    PLACED_SOIL.with(|s| {
        let mut s = s.borrow_mut();
        match s.mesh {
            Some(m) => renderer.replace_mesh(m, mesh),
            None => s.mesh = Some(renderer.add_mesh(mesh)),
        }
        s.beds = beds;
        s.towers = towers;
    });
    // The look every bed's soil is drawn in, made here for a home with no garden round it.
    if PLANTED.with(|p| p.borrow().soil.is_none()) {
        match ShipLooks::load(&humanity_core::storage::data_dir()) {
            Ok(looks) => {
                let m = in_look(renderer, None, looks.of(BED_SOIL), false);
                PLANTED.with(|p| p.borrow_mut().soil = Some(m));
            }
            Err(e) => log::warn!("plot gardens: the soil in the home's beds is not drawn: {e}"),
        }
    }
}

/// The material every bed's boards are drawn in (`BED_BOARDS`), a bed you place too, made at the first call; None when the
/// looks do not read, and the bed keeps its row's flat colour.
pub(crate) fn boards_material(renderer: &mut crate::renderer::Renderer) -> Option<usize> {
    let have = PLANTED.with(|p| p.borrow().boards);
    if have.is_some() {
        return have;
    }
    match ShipLooks::load(&humanity_core::storage::data_dir()) {
        Ok(looks) => {
            let m = in_look(renderer, None, looks.of(BED_BOARDS), false);
            PLANTED.with(|p| p.borrow_mut().boards = Some(m));
            Some(m)
        }
        Err(e) => {
            log::warn!("plot gardens: the beds' boards have no look: {e}");
            None
        }
    }
}

/// Whether a machine of type `ty` is boards round soil.
pub(crate) fn is_boards(media: &[humanity_systems::grow_machines::GrowMedium], ty: &str) -> bool {
    media.iter().find(|m| m.matches(ty)).is_some_and(|m| m.soil)
}

/// Work out the plots' plans and ground (`prepare_planted`), then make (or, with the reuse switch
/// off, make again) each planted garden's bed mesh and its material, once a frame before the plants
/// are planned and drawn (`home_meshes::rebuild_plant_meshes`).
pub(crate) fn prepare(state: &mut EngineState) {
    prepare_placed_soil(state);
    if gpu!(state).renderer.room_gi.neighbours_off {
        return;
    }
    prepare_planted(state);
    let gardens = planted_gardens_now(state);
    let reuse = humanity_core::reuse::enabled();
    let data_dir = humanity_core::storage::data_dir();
    for plan in &gardens {
        let bk = bed_key(plan);
        let have = BEDS.with(|b| b.borrow().get(&bk).cloned());
        if have.is_some() && reuse {
            continue;
        }
        let beds = plan_beds(&data_dir, plan, &state.gui_state.homes.grow_media);
        let (posts, wires) = row_boxes(&data_dir, plan);
        let mut boards: Vec<TurnedBox> = beds.iter().filter(|b| b.machine.is_some()).flat_map(|b| bed_frame(b.pos, b.yaw_deg, b.size)).collect();
        boards.extend(posts);
        let have = have.unwrap_or_default();
        let renderer = &mut gpu!(state).renderer;
        boards_material(renderer);
        let (soft, plain) = (crate::renderer::mesh::Mesh::soft_edged, crate::renderer::mesh::Mesh::from_vertices);
        let mut lay = |(v, i): (Vec<Vertex>, Vec<u32>), make: fn(&wgpu::Device, &[Vertex], &[u32]) -> crate::renderer::mesh::Mesh, had: Option<usize>| {
            (!i.is_empty()).then(|| {
                let mesh = make(&renderer.device, &v, &i);
                match had {
                    Some(m) => {
                        renderer.replace_mesh(m, mesh);
                        m
                    }
                    None => renderer.add_mesh(mesh),
                }
            })
        };
        let boards = lay(boards_mesh(&boards), soft, have.boards);
        let soil = lay(bed_soil(&beds), plain, have.soil);
        let wires = lay(box_mesh(&wires), soft, have.wires.map(|w| w.0)).map(|mesh| {
            let [r, g, b] = WIRE_RGB;
            (mesh, have.wires.map_or_else(|| renderer.add_material_typed([r, g, b, 1.0], 0.8, 0.4, 0.0), |w| w.1))
        });
        BEDS.with(|b| b.borrow_mut().insert(bk, BedMeshes { boards, wires, soil, beds: Arc::new(beds) }));
    }
    let far = far_gardens(state);
    prepare_far(state, &far);
    prepare_pictures(state, gardens.into_iter().chain(far).collect());
}

/// Galvanized wire's grey.
const WIRE_RGB: [f32; 3] = [0.62, 0.64, 0.66];

/// What a garden's beds are drawn as, each part None in a garden without it: the mesh of their boards and its trained rows'
/// posts, in the `BED_BOARDS` look's one material (`Planted::boards`); the mesh and material of those rows' wires, bright
/// steel; and the mesh of the soil in the beds, in the `BED_SOIL` look's (`Planted::soil`).
#[derive(Debug, Clone, Default)]
struct BedMeshes {
    boards: Option<usize>,
    wires: Option<(usize, usize)>,
    soil: Option<usize>,
    /// The beds themselves, which the lawns are told of (`beds_near`).
    beds: Arc<Vec<Bed>>,
}

thread_local! {
    /// Each garden's (`prepare`), by its `bed_key`.
    static BEDS: std::cell::RefCell<std::collections::HashMap<String, BedMeshes>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// The colour of a bed's boards from far off (`BED_BOARDS`), linear.
pub(crate) fn boards_colour(data_dir: &std::path::Path) -> [f32; 3] {
    ShipLooks::load(data_dir).map_or([0.33, 0.2, 0.11], |looks| crate::engine::far_plots::from_afar(looks.of(BED_BOARDS)).0)
}

/// THE GROUND of every planted plot in the home frame, one mesh a look (data/ship/looks.ron's
/// material id): each neighbour's plans (`plot_plans`, by plot id) on the design drawn there, each
/// shared place's on its own rooms, and the own plot's plan on the
/// player's own design, so an area over a room they built is left out (`GardenPlan::ground_on`),
/// whether or not they garden it: soil is soil; and the ways between them (`paved_ways`). Each area is one quad `SLAB_DRAW_LIFT_M` over its
/// zone's floor (the house's rule for a surface laid over a floor), or over its own height there (a
/// planter's soil), its uv its ship metres, so the
/// look's patches run on from plot to plot instead of repeating at each.
///
/// Drawn at EVERY distance, unlike the plants: the design's floor under it is part of the ship's
/// meshes, drawn at every distance, so a ground that stopped at `FAR_M` would turn back to
/// pavement there. Its budget: four vertices an area and at most a dozen areas a homestead, so a ring of a
/// hundred plots is 4,800 vertices in one mesh a look, one draw a look; built when the plots or the
/// own home's zones change (`prepare_planted`), never in the frame's own work.
pub(crate) fn ground_meshes(ship: &ShipStructure, plans: &[(String, GardenPlan)], plot_plans: &SitePlans, streets: Option<&Streets>) -> (BTreeMap<String, (Vec<Vertex>, Vec<u32>)>, Vec<Heap>) {
    let plans_of = |site: &str| plot_plans.get(site).into_iter().flatten().filter_map(|(id, _)| plans.iter().find(|(pid, _)| pid == id)).map(|(_, p)| p);
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let home = own_rooms(ship).map(|(p, z)| Site { origin: z.origin.into(), ..Site::of_plot(p, &z.body.zones) });
    let mut out: BTreeMap<String, (Vec<Vertex>, Vec<u32>)> = BTreeMap::new();
    let mut heaps = Vec::new();
    for site in sites(ship, &view, plot_plans).chain(home) {
        let rooms = site.rooms();
        // A place's floor stands open for a station's stair and lifts, and so does what lies on it.
        let zones: Zones = ship.into();
        let holes = site.id.strip_prefix(PLACE).and_then(|p| zones.index_of(p)).map_or_else(Vec::new, |zi| humanity_ship::lifts::floor_openings(zones, zi));
        for (g, floor) in plans_of(site.id).flat_map(|plan| plan.ground_on(&rooms)) {
            lay_area_of(&mut out, &mut heaps, &g, if g.height == 0.0 { &holes } else { &[] }, |(x, z)| site.at(Vec3::new(x, floor, z)));
        }
    }
    // The streets, the front walks and the paths of the shared places, which no plan lays (BUG-783).
    let (plain, bands) = (humanity_ship::paved_ways::street_look(), streets.map(Streets::looks).unwrap_or_default());
    for w in humanity_ship::paved_ways::paved_ways(ship, &view, streets) {
        if let Some(look) = w.look.map_or(plain, |l| bands.get(l).copied()) {
            lay_ground(out.entry(look.to_string()).or_default(), w.lo, w.hi);
        }
    }
    for (lo, hi) in verges(ship, &view) {
        lay_ground(out.entry(VERGE_LOOK.to_string()).or_default(), lo, hi);
    }
    (out, heaps)
}

/// One area of a plan's ground, where `at` puts each spot of it: into its look's mesh, without the `holes` in a whole one, and a round
/// bed's heap besides.
pub(crate) fn lay_area_of(out: &mut BTreeMap<String, (Vec<Vertex>, Vec<u32>)>, heaps: &mut Vec<Heap>, g: &GroundArea, holes: &[Rect], at: impl Fn((f32, f32)) -> Vec3) {
    if let Some(mound) = g.mound() {
        heaps.push(Heap { look: g.look.clone(), at: at(mound.at) + Vec3::Y * SLAB_DRAW_LIFT_M, mound });
    }
    if !g.shape.whole() {
        lay_area(out.entry(g.look.clone()).or_default(), g, at);
        return;
    }
    // The look's mesh is asked for a face at a time, so that one with no face gets no empty mesh.
    for (x0, z0, x1, z1) in rect_without(g.rect(), holes) {
        lay_face(out.entry(g.look.clone()).or_default(), g.back.from_the_front([(x0, z0), (x1, z0), (x1, z1), (x0, z1)]).map(&at));
    }
}

/// What the ground between a street or a cross path and what stands along it is laid in: a row of data/ship/looks.ron, and what grows there, of
/// data/ship/lawns.ron.
const VERGE_LOOK: &str = "home_verge";

/// A piece of the floor: its low x and z and its high ones.
pub(crate) type Rect = (f32, f32, f32, f32);

/// What stands no farther than this from a street or a cross path has a verge before it, metres.
const VERGE_AT_MOST_M: f32 = 1.2;

/// THE VERGES (2026-12-25): the metre between a street or a cross path and every home, park and shared place along it, round their corners
/// too, but for the front walks over it; their low and their high corners, on the way's floor. No plan lays them, since they lie on nobody's
/// plot. So the ring's own floor showed there, painted flat and a few centimetres lower, with nothing drawn between: a bare green strip,
/// and a black line at the foot of every fence.
fn verges(ship: &ShipStructure, view: &NeighbourView) -> Vec<(Vec3, Vec3)> {
    let of_zone = |z: &ShipZone| (z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth);
    let (ways, places): (Vec<&ShipZone>, Vec<&ShipZone>) = ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID).partition(|z| z.purpose == STREET_PURPOSE);
    let plots = view.neighbours.iter().map(|n| &n.plot).chain(ship.home_plot());
    let plots = plots.map(|p| ((p.origin.0, p.origin.2, p.origin.0 + p.size.0, p.origin.2 + p.size.2), p.origin.1));
    let stand: Vec<(Rect, f32)> = plots.chain(places.iter().map(|z| (of_zone(z), z.origin.1))).collect();
    // What has its floor already, and each verge once it is laid.
    let mut taken: Vec<(Rect, f32)> = walks_over(ship, view).into_iter().chain(ways.iter().map(|w| (of_zone(w), w.origin.1))).chain(stand.iter().copied()).collect();
    let mut out = Vec::new();
    for way in ways {
        let y = way.origin.1;
        for (b, _) in stand.iter().filter(|(_, at)| (at - y).abs() < 0.05) {
            for whole in between(of_zone(way), *b) {
                let there = |(r, at): &&(Rect, f32)| (at - y).abs() < 0.05 && r.0 < whole.2 && r.2 > whole.0 && r.1 < whole.3 && r.3 > whole.1;
                let holes: Vec<Rect> = taken.iter().filter(there).map(|t| t.0).collect();
                // What is thinner than a finger is where two edges say the same place a hair apart.
                for r in rect_without(whole, &holes).into_iter().filter(|r| r.2 - r.0 > 0.01 && r.3 - r.1 > 0.01) {
                    taken.push((r, y));
                    out.push((Vec3::new(r.0, y, r.1), Vec3::new(r.2, y, r.3)));
                }
            }
        }
    }
    out
}

/// The front walks over the verges, the own home's and the neighbours': the floor of each, and how high it lies.
fn walks_over(ship: &ShipStructure, view: &NeighbourView) -> Vec<(Rect, f32)> {
    let zones: Zones = ship.into();
    let walks = ship.corridors.iter().filter_map(|c| ship.corridor_geometry_by(&zones, c).ok()).chain(view.neighbours.iter().filter_map(|n| n.tube.clone()));
    let floor = |g: humanity_ship::ship_structure::CorridorGeom| {
        let (a, b) = g.footprint();
        ((a.0, a.1, b.0, b.1), g.floor_y)
    };
    walks.map(floor).collect()
}

/// The front walks of the homes that stand now, as the gardens were built: what grows beside the streets leaves them free
/// (engine/street_grass.rs). The same list until they are built again.
pub(crate) fn front_walks() -> Arc<Vec<(Rect, f32)>> {
    PLANTED.with(|g| g.borrow().walks.clone())
}

/// The strips between the way `w` and what stands at `b` beside it, all along `b` and round its corners as far as the way goes. A corner
/// round the ring is a strip of its own, as the next plate of the floor may begin there.
fn between(w: Rect, b: Rect) -> Vec<Rect> {
    let mut out = Vec::new();
    let near = |(lo, hi): &(f32, f32)| (0.05..VERGE_AT_MOST_M).contains(&(hi - lo));
    for (x0, x1) in [(w.2, b.0), (b.2, w.0)].into_iter().filter(near) {
        let wide = x1 - x0;
        for (z0, z1) in [(b.1 - wide, b.1), (b.1, b.3), (b.3, b.3 + wide)] {
            out.push((x0, z0.max(w.1), x1, z1.min(w.3)));
        }
    }
    for (z0, z1) in [(w.3, b.1), (b.3, w.1)].into_iter().filter(near) {
        let wide = z1 - z0;
        out.push(((b.0 - wide).max(w.0), z0, (b.2 + wide).min(w.2), z1));
    }
    out.retain(|r| r.2 - r.0 > 0.01 && r.3 - r.1 > 0.01);
    out
}

/// Add a ground area to its look's mesh: the floor from its low corner to its high one.
pub(crate) fn lay_ground(mesh: &mut (Vec<Vertex>, Vec<u32>), lo: Vec3, hi: Vec3) {
    lay_face(mesh, [lo, Vec3::new(hi.x, lo.y, lo.z), Vec3::new(hi.x, lo.y, hi.z), Vec3::new(lo.x, lo.y, hi.z)]);
}

/// Add a garden's ground area, its rounds and all, `at` telling where a spot of it lies.
pub(crate) fn lay_area(mesh: &mut (Vec<Vertex>, Vec<u32>), area: &GroundArea, at: impl Fn((f32, f32)) -> Vec3) {
    if let Some(mound) = area.mound() {
        let middle = at(mound.at);
        for face in mound.faces() {
            let first = mesh.0.len();
            lay_face(mesh, face.map(|(spot, off)| at(spot) + Vec3::Y * mound.height(off)));
            for (v, (spot, off)) in mesh.0[first..].iter_mut().zip(face) {
                // How it falls there, from a little nearer its middle to a little farther.
                let falls = (mound.height((off - 0.01).max(0.0)) - mound.height(off + 0.01)) / 0.02;
                v.normal = (Vec3::Y + (at(spot) - middle).normalize_or_zero() * falls).normalize().to_array();
            }
        }
        return;
    }
    for face in area.faces() {
        lay_face(mesh, face.map(&at));
    }
}

/// Add one face of the ground, its corners round it as `GroundArea::faces` has them, the first two its front edge (`Side::from_the_front`),
/// which `lawns::growing` goes by.
fn lay_face((vs, is): &mut (Vec<Vertex>, Vec<u32>), corners: [Vec3; 4]) {
    let base = vs.len() as u32;
    vs.extend(corners.map(|c| Vertex { position: [c.x, c.y + SLAB_DRAW_LIFT_M, c.z], normal: [0.0, 1.0, 0.0], uv: [c.x, c.z] }));
    // Facing up, as the floor's own quad (`fibonacci::floor_quad`).
    is.extend([0u32, 2, 1, 0, 3, 2].map(|k| base + k));
}

/// What the planted plots were worked out from, each plot's plan, and the ground's meshes and
/// materials by look.
#[derive(Default)]
struct Planted {
    /// The neighbours' view it was built with (held, so it stays the same view while it is ours to
    /// compare) and the hash of the own home's and the planted places' rooms (`rooms_key`).
    built_from: Option<(Arc<NeighbourView>, u64)>,
    /// Each plot's garden plans, by plot id, and each shared place's (`plot_plans`).
    plans: SitePlans,
    /// The zone of the own design that the own plot's garden plan fills (its `zone`), for `own_unworked`;
    /// None with the home put away or its plot dealt no plan.
    own_zone: Option<String>,
    /// Every garden a home of the ship's may have (`gardens_of_kinds`).
    every: BTreeSet<Garden>,
    /// Each garden's lone plants (`lone_plants`), every garden a plot is dealt, for their pictures
    /// past the far mesh level (`prepare_pictures`).
    lone: BTreeMap<Garden, Vec<LonePlant>>,
    /// Each look's mesh and material, kept across rebuilds (a look gone holds an empty mesh).
    slots: BTreeMap<String, (usize, usize)>,
    /// The material the soil in the beds is drawn in (`BED_SOIL`), once the looks have read.
    soil: Option<usize>,
    /// And the boards round them (`BED_BOARDS`, `boards_material`).
    boards: Option<usize>,
    /// This frame's draws: each look with ground, its (mesh, material).
    drawn: Vec<(usize, usize)>,
    /// The front walks (`front_walks`).
    walks: Arc<Vec<(Rect, f32)>>,
}

thread_local! {
    /// The planted plots' plans and ground (`prepare_planted`).
    static PLANTED: std::cell::RefCell<Planted> = std::cell::RefCell::new(Planted::default());
}

/// The part of what the ground is built from that is the ship's own zones: the own home's (its plot
/// too) and each shared place's `plans` names, their origins and their rooms' boxes and types, hashed.
fn rooms_key<'a>(ship: impl Into<Zones<'a>>, plans: &SitePlans) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let zones: Zones = ship.into();
    if let Some(p) = zones.ship.home_plot() {
        (&p.id, &p.kind).hash(&mut h);
    }
    let planted = plans.keys().filter_map(|k| k.strip_prefix(PLACE));
    for z in std::iter::once(HOME_ZONE_ID).chain(planted).filter_map(|id| zones.index_of(id)).map(|zi| &zones.ship.zones[zi]) {
        z.id.hash(&mut h);
        [z.origin.0, z.origin.1, z.origin.2].map(f32::to_bits).hash(&mut h);
        for r in &z.body.zones {
            (&r.id, &r.room_type).hash(&mut h);
            [r.origin.0, r.origin.1, r.origin.2, r.size.0, r.size.1, r.size.2].map(f32::to_bits).hash(&mut h);
        }
    }
    h.finish()
}

/// The gardens of the homes that stand, worked out and their ground on the GPU, not in its slots yet: made on any thread
/// (`work_out`; engine/surroundings.rs makes it with the homes themselves) and put in place on the game's (`plant`).
pub(crate) struct WorkedOut {
    /// What they are made from: the homes that stand, and `rooms_key`.
    built_from: (Arc<NeighbourView>, u64),
    plans: SitePlans,
    own_zone: Option<String>,
    every: BTreeSet<Garden>,
    /// Each look's ground, its mesh whole and in the plates' parts (`PlateParts::cut`).
    ground: Vec<(String, Mesh, Vec<(i64, Mesh)>)>,
    /// The grass and the flowers that grow on it (`lawns::growing`).
    lawns: Option<lawns::Lay>,
    walks: Vec<(Rect, f32)>,
    looks: Result<ShipLooks, String>,
}

/// Work out the plots' plans (`plot_plans`) and their ground for the homes that stand on `ship`, the recipes, the plans and
/// the looks read from disk. `near`: the cells round you where nothing stands, once the far homes' worker has told of them.
pub(crate) fn work_out(device: &wgpu::Device, ship: &ShipStructure, near: Option<&NearGround>, data_dir: &std::path::Path) -> WorkedOut {
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let all = GardenPlan::load_all(data_dir);
    let plans = plot_plans(ship, data_dir);
    let own_plan = ship.home_plot().and_then(|p| plans.get(&p.id)?.first());
    let own_zone = own_plan.and_then(|(own, _)| all.iter().find(|(id, _)| id == own)).map(|(_, plan)| plan.zone.clone());
    let streets = Streets::load(data_dir).map_err(|e| log::warn!("the ring's streets are laid in one look: {e}")).ok();
    let made = |(look, (v, i)): (String, (Vec<Vertex>, Vec<u32>))| {
        // Its hard edges are told before it is cut (`make_shell`).
        let (v, i) = crate::renderer::soft_edges::mark(&v, &i);
        (look, Mesh::from_vertices(device, &v, &i), PlateParts::cut(device, ship.floor.as_ref(), &v, &i))
    };
    let ((mut ground, mut heaps), looks) = (ground_meshes(ship, &all, &plans, streets.as_ref()), ShipLooks::load(data_dir));
    if let Some(near) = near {
        crate::engine::near_ground::lay(near, ship, &mut ground, &mut heaps);
    }
    WorkedOut {
        walks: walks_over(ship, &view),
        built_from: (view, rooms_key(ship, &plans)),
        own_zone,
        every: gardens_of_kinds(ship, data_dir),
        lawns: lawns::growing(&ground, &heaps, looks.as_ref().ok(), data_dir),
        ground: ground.into_iter().map(made).collect(),
        looks,
        plans,
    }
}

/// Work out the plots' plans and build their ground again when what they are built
/// from changed (another neighbours' view, the own home moved or its rooms changed), and every
/// frame with reuse switched off (CLAUDE.md's reuse rule, `humanity_core::reuse`): `work_out`, then `plant`.
fn prepare_planted(state: &mut EngineState) {
    let Some(ship) = state.gui_state.build.ship_zones() else {
        PLANTED.with(|g| {
            let mut g = g.borrow_mut();
            g.drawn.clear();
            g.plans.clear();
            g.walks = Arc::default();
            g.own_zone = None;
        });
        lawns::lay(None);
        return;
    };
    let Some(view) = state.surroundings.view(&state.gui_state.build) else { return };
    let same = PLANTED.with(|g| {
        let g = g.borrow();
        matches!(&g.built_from, Some((v, k)) if Arc::ptr_eq(v, &view) && *k == rooms_key(ship, &g.plans))
    });
    if same && humanity_core::reuse::enabled() {
        return;
    }
    let near = state.zone_view.far.near.clone();
    let made = work_out(&gpu!(state).renderer.device, ship.ship, near.as_deref(), &humanity_core::storage::data_dir());
    plant(state, made, true);
}

/// Put what `work_out` made in place: each look's mesh in its slot, its material set from its row of looks.ron (material type
/// 29, the ship look, `zone_view::MATERIAL_TYPE_SHIP_LOOK`: lit and shadowed, its pattern drawn from the uv's metres).
/// `again`: every garden's lone plants are read again, and their pictures' stands with them; else only those of a garden not
/// met before, since which homes stand changes no garden.
pub(crate) fn plant(state: &mut EngineState, made: WorkedOut, again: bool) {
    let WorkedOut { built_from, plans, own_zone, every, ground, lawns, walks, looks } = made;
    lawns::lay(lawns);
    // Each garden's lone plants, once a garden whatever the plots it is dealt, as its far job draws
    // them (`lone_plants`).
    let known: BTreeSet<Garden> = PLANTED.with(|g| if again { BTreeSet::new() } else { g.borrow().lone.keys().cloned().collect() });
    let wanted: Vec<Garden> = plans.values().flatten().map(|(plan, _)| plan).chain(&every).filter(|g| !known.contains(*g)).cloned().collect();
    let new = !wanted.is_empty();
    let lone = lone_of(state, wanted.into_iter());
    PLANTED.with(|g| {
        let mut g = g.borrow_mut();
        g.plans = plans;
        g.walks = Arc::new(walks);
        g.own_zone = own_zone;
        g.every = every;
        if again {
            g.lone = lone;
        } else {
            g.lone.extend(lone);
        }
    });
    if new {
        // The pictures' stands were worked out from the plants just replaced (`prepare_pictures`).
        PICTURES.with(|p| p.borrow_mut().built_from = None);
    }
    let looks = match looks {
        Ok(l) => l,
        Err(e) => {
            // Said once a build: the ground is left undrawn until looks.ron reads again.
            log::warn!("plot gardens: the ground is not drawn: {e}");
            PLANTED.with(|g| {
                let mut g = g.borrow_mut();
                g.drawn.clear();
                g.built_from = Some(built_from);
            });
            return;
        }
    };
    let renderer = &mut gpu!(state).renderer;
    PLANTED.with(|g| {
        let mut g = g.borrow_mut();
        // A look with no ground now keeps its slot, emptied, for a later build to use.
        let gone: Vec<usize> = g.slots.iter().filter(|(look, _)| ground.iter().all(|(l, ..)| l != *look)).map(|(_, &(mesh, _))| mesh).collect();
        for mesh in gone {
            renderer.replace_mesh(mesh, Mesh::placeholder(&renderer.device));
            state.plate_parts.let_go(renderer, mesh);
        }
        g.drawn.clear();
        for (name, mesh, parts) in ground {
            let have = g.slots.get(&name).copied();
            let material = in_look(renderer, have.map(|(_, ma)| ma), looks.of(&name), true);
            let mesh = match have {
                Some((mi, _)) => {
                    renderer.replace_mesh(mi, mesh);
                    mi
                }
                None => renderer.add_mesh(mesh),
            };
            g.slots.insert(name, (mesh, material));
            state.plate_parts.put(renderer, mesh, parts);
            g.drawn.push((mesh, material));
        }
        g.soil = Some(in_look(renderer, g.soil, looks.of(BED_SOIL), false));
        g.boards = Some(in_look(renderer, g.boards, looks.of(BED_BOARDS), false));
        g.built_from = Some(built_from);
    });
}

/// `material`, or a new one, set to draw `look` on a surface whose uv is its metres; `paved` where it is ground that a
/// street's stones and drawings can lie on (renderer/pipeline.rs `PAVED`): the ways between the homes are, a planter's soil is
/// not. Set again each build, so an edit to looks.ron shows with the next one.
pub(crate) fn in_look(renderer: &mut crate::renderer::Renderer, material: Option<usize>, look: &humanity_ship::ship_looks::Look, paved: bool) -> usize {
    use crate::engine::zone_view::MATERIAL_TYPE_SHIP_LOOK;
    let m = material.unwrap_or_else(|| renderer.add_material_full([1.0; 4], 0.0, 1.0, MATERIAL_TYPE_SHIP_LOOK, 0.0));
    let srgb = humanity_core::run_materials::srgb_to_linear;
    let (r, g, b) = look.colour;
    renderer.update_material_full(m, [srgb(r), srgb(g), srgb(b), 1.0], look.metallic, look.roughness, MATERIAL_TYPE_SHIP_LOOK, 0.0);
    renderer.update_material_params2(m, look.shader_params2());
    renderer.set_relief(m, look.shader_relief());
    renderer.set_paved(m, paved);
    m
}

/// A level a plot's garden is drawn at: its near mesh, its far mesh, or the pictures of its lone
/// plants (the impostors, renderer/plant_impostors.rs, docs/design/plant-impostors.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Near,
    Far,
    Picture,
}

/// Which levels of a plot's garden are drawn with its plot `d` metres from the eye, each with its
/// `RenderObject::fade`. Inside the last `FADE_SHARE` of a level's reach it dissolves out while the
/// next level out dissolves in, the two fades partitioning the screen; the last level dissolves to
/// nothing. Elsewhere one level drawn whole (fade 0). The levels out from the plot: the near mesh
/// to `NEAR_M`, the far mesh to `FAR_M`, and with `pictures` (the Far gardens setting on, the
/// `impostors` pin not "0") the pictures to `PICTURE_M`; without them the far mesh is the last.
pub fn levels_at(d: f32, pictures: bool) -> [Option<(Level, f32)>; 2] {
    let reaches = [(Level::Near, NEAR_M), (Level::Far, FAR_M), (Level::Picture, PICTURE_M)];
    levels_in(d, if pictures { &reaches } else { &reaches[..2] })
}

/// Which levels of a copied home's garden are drawn with its plot `d` metres from the eye, as
/// `levels_at`: the far level's meshes within `COPY_PLANTS_M`, then, with `pictures`, its trees'
/// pictures, whose own end is the far homes' (`Reach::trees`).
pub(crate) fn copy_levels_at(d: f32, pictures: bool) -> [Option<(Level, f32)>; 2] {
    let reaches = [(Level::Far, COPY_PLANTS_M), (Level::Picture, f32::MAX)];
    levels_in(d, if pictures { &reaches } else { &reaches[..1] })
}

/// The levels drawn `d` metres off, of `reaches`, each level with how far it reaches, nearest first.
pub(crate) fn levels_in<L: Copy>(d: f32, reaches: &[(L, f32)]) -> [Option<(L, f32)>; 2] {
    let Some(n) = reaches.iter().position(|&(_, reach)| d <= reach) else { return [None, None] };
    let (this, reach) = reaches[n];
    // How far into the level's closing band `d` stands: 0 before it, rising to 1 at the reach.
    let t = ((d - reach * (1.0 - FADE_SHARE)) / (reach * FADE_SHARE)).clamp(0.0, 1.0);
    match reaches.get(n + 1) {
        _ if t <= 0.0 => [Some((this, 0.0)), None],
        Some(&(next, _)) => [Some((this, -t)), Some((next, t))],
        None => [Some((this, -t)), None],
    }
}

/// A site whose lone plants are drawn as pictures this frame: its garden, where its corner stands
/// (home metres), how it is turned and the pictures' fade (`levels_at`).
#[derive(Debug, Clone, PartialEq)]
pub struct Pictured {
    pub garden: Garden,
    pub origin: Vec3,
    pub turn: Quat,
    pub fade: f32,
}

/// This frame's gardens into `out`: for each neighbour plot and planted shared place (`sites`), and
/// `own` (the player's own plot while nobody gardens it), within reach of the eye, the garden of each
/// plan `plans` gives it (by its id), at the levels its distance picks, each with its fade (`levels_at`, `pictures`
/// passed on), moved to its plot. The beds are the same boxes at every level, so they are drawn
/// once, fading only as the last level drawn dissolves to nothing; they wait, as the plants do,
/// until a mesh level of the design's garden is built (in the pictures' band, its far one).
/// `slots(key)` is the plant pass's meshes of a key (mesh, material). Returns the plots drawn at
/// the picture level, for their impostors (`draw_impostors`).
pub fn draws<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, plans: &'a SitePlans, own: Option<&'a Plot>, eye: Vec3, pictures: bool, slots: &dyn Fn(&str) -> Option<Vec<(usize, usize)>>, out: &mut Vec<RenderObject>) -> Vec<Pictured> {
    let mut pictured = Vec::new();
    for site in sites(ship, view, plans).chain(own.map(|p| Site::of_plot(p, &[]))) {
        let Some(plans) = plans.get(site.id) else { continue };
        let turn = site.turn();
        for (plan, at) in plans {
            let Some(away) = site.garden_away(*at, eye) else { continue };
            let levels = levels_at(away, pictures);
            let beds_fade = match levels {
                [None, None] => continue,
                [Some((Level::Far | Level::Picture, fade)), None] => fade,
                _ => 0.0,
            };
            let corner = site.at(*at);
            let obj = |(mesh, material): (usize, usize), fade: f32| RenderObject {
                fade,
                position: corner,
                rotation: turn,
                scale: Vec3::ONE,
                mesh,
                material,
            };
            let mut built = false;
            for (level, fade) in levels.into_iter().flatten() {
                if level == Level::Picture {
                    pictured.push(Pictured { garden: plan.clone(), origin: corner, turn, fade });
                    built |= slots(&key(plan, true)).is_some();
                    continue;
                }
                // The plain one until the near one is made: the near ones come last (`in_turn`).
                let Some(meshes) = slots(&key(plan, level == Level::Far)).or_else(|| slots(&key(plan, true))) else { continue };
                built = true;
                out.extend(meshes.into_iter().map(|m| obj(m, fade)));
            }
            if built {
                out.extend(slots(&bed_key(plan)).unwrap_or_default().into_iter().map(|m| obj(m, beds_fade)));
            }
        }
    }
    pictured
}

/// The gardens to draw this frame (`home_meshes::push_home_plants`): their ground, one draw a look
/// at every distance (`ground_meshes`, its vertices already in the home frame), and their plants
/// (the plant pass's meshes of `GROUP_PREFIX` keys) and beds at every planted plot near the eye;
/// the plots drawn at the picture level are kept for this frame's impostors (`draw_impostors`).
pub(crate) fn push_draws(state: &EngineState, out: &mut Vec<RenderObject>) {
    let soil = PLACED_SOIL.with(|s| s.borrow().mesh.filter(|_| !s.borrow().beds.is_empty() || !s.borrow().towers.is_empty())).zip(PLANTED.with(|p| p.borrow().soil));
    out.extend(soil.map(|(mesh, material)| RenderObject { fade: 0.0, position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material }));
    let build = &state.gui_state.build;
    let Some((ship, view)) = build.ship_zones().zip(state.surroundings.view(build)) else { return };
    if gpu_ref!(state).renderer.room_gi.neighbours_off {
        PICTURED.with(|p| p.borrow_mut().clear());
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
    let (soil_material, boards_material) = PLANTED.with(|p| (p.borrow().soil, p.borrow().boards));
    let slots = |k: &str| -> Option<Vec<(usize, usize)>> {
        if k.ends_with(":beds") {
            let BedMeshes { boards, wires, soil, .. } = BEDS.with(|b| b.borrow().get(k).cloned())?;
            Some(boards.zip(boards_material).into_iter().chain(wires).chain(soil.zip(soil_material)).collect())
        } else {
            pass.slots_of(k)
        }
    };
    let own = own_plot(state);
    let pictures = !gpu_ref!(state).renderer.plant_impostors.off;
    let pictured = PLANTED.with(|p| draws(ship, &view, &p.borrow().plans, own, eye, pictures, &slots, out));
    PICTURED.with(|p| *p.borrow_mut() = pictured);
    let Some((visuals, _)) = pass.picture_inputs() else { return };
    PLANTED.with(|p| tree_draws(ship, &view, &p.borrow().plans, own, eye, &p.borrow().lone, &visuals, &slots, out));
    let beds_of = |plan: &str| BEDS.with(|b| b.borrow().get(&bed_key(plan)).map(|m| m.beds.clone()));
    let mut blocks = PLANTED.with(|p| beds_near(ship, &view, &p.borrow().plans, own, eye, &beds_of));
    PLACED_SOIL.with(|s| blocks.extend(s.borrow().beds.iter().filter_map(|b| block(b, Vec3::ZERO, Quat::IDENTITY, eye))));
    lawns::under(PLANTED.with(|p| blossoms(ship, &view, &p.borrow().plans, own, eye, &p.borrow().lone, &visuals)), blocks);
}

/// The bed `b` of a garden whose corner is at `corner`, turned as `turn` says, as the lawns are told of it: None for a plant in the
/// ground, and for one too far from the eye.
fn block(b: &Bed, corner: Vec3, turn: Quat, eye: Vec3) -> Option<Block> {
    let at = corner + turn * b.pos;
    let near = b.machine.is_some() && (at - eye).length() < lawns::BLOCKS_TO_M;
    near.then(|| Block { at, turn: turn * Quat::from_rotation_y(b.yaw_deg.to_radians()), size: b.size.into() })
}

/// The beds near the eye in the gardens that `draws` draws, `of` telling each garden's.
fn beds_near<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, plans: &'a SitePlans, own: Option<&'a Plot>, eye: Vec3, of: &dyn Fn(&str) -> Option<Arc<Vec<Bed>>>) -> Vec<Block> {
    let mut out = Vec::new();
    for site in sites(ship, view, plans).chain(own.map(|p| Site::of_plot(p, &[]))).filter(|s| s.away(eye) < lawns::BLOCKS_TO_M) {
        for (plan, at) in plans.get(site.id).into_iter().flatten() {
            let (corner, turn) = (site.at(*at), site.turn());
            out.extend(of(plan).iter().flat_map(|beds| beds.iter()).filter_map(|b| block(b, corner, turn, eye)));
        }
    }
    out
}

/// The trees in flower within `petals::TO_M` of the eye, for the petals under them: a recipe's that flowers at the growth it stands at.
fn blossoms<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, plans: &'a SitePlans, own: Option<&'a Plot>, eye: Vec3, lone: &BTreeMap<Garden, Vec<LonePlant>>, visuals: &PlantVisualRegistry) -> Vec<Blossom> {
    let mut out = Vec::new();
    for site in sites(ship, view, plans).chain(own.map(|p| Site::of_plot(p, &[]))).filter(|s| s.away(eye) < petals::TO_M) {
        let turn = site.turn();
        for (plan, at) in plans.get(site.id).into_iter().flatten() {
            let corner = site.at(*at);
            for plant in lone.get(plan).into_iter().flatten() {
                let Some(def) = visuals.get(&plant.crop).filter(|d| d.petal_count > 0 && stands_as_a_tree(d) && (d.flower_at..d.fruit_at).contains(&plant.t)) else { continue };
                let foot = corner + turn * (plant.pos + far_placement(plant, true).0);
                let (tall, reach) = (def.height_m * plant.t.sqrt(), (def.spread_m * 0.5).max(def.height_m * 0.36));
                if (foot - eye).length() < petals::TO_M + reach {
                    out.push(Blossom { foot, reach, tall, colour: def.flower_color.into() });
                }
            }
        }
    }
    out
}

/// How far off a tree with a full crown is drawn whole, metres; past it, and in a garden's far mesh, plain
/// (`tree_mesh::Detail`).
///
/// THE BUDGET, stated before it was built (2026-12-25) and not measured yet: under 28,000 triangles a tree within this (10,000
/// until its leaves got a leaf's shape),
/// and in an orchard set five metres apart some two dozen of them stand there; under 4,500 each beyond it, to the end
/// of the near gardens (`NEAR_M`). So 0.7 million triangles in view at most, 1.6 ms at the 2.3 ns a triangle that the
/// planet's grass was measured at, and their shadows; one draw a tree; two meshes a kind of tree, 3 MB. A bush is half
/// a tree, and a home has thirteen along its walk: 160,000 triangles close by, 0.4 ms. One of the planet's trees has
/// 8,600 triangles at most within this and 3,000 beyond, in four draws and three. The leaves in its pictures of
/// twigs are cut out a pixel at a time, which no count of triangles tells: only the measured frame does.
const TREE_NEAR_M: f32 = 14.0;
/// The same of a plant built from its parts: of the planted roof's 124 there are six to sixteen whole then, 23,000 to 37,000 triangles, and
/// the others plain, 100,000 together, where all of them whole are 530,000 (counted from the files, 2026-12-25).
const ONE_NEAR_M: f32 = 6.0;
/// How near to your eye its foot must be for it to be drawn with leaves of many pieces: a tree's crown is then a metre or two from you,
/// and any other plant what you stand in front of (`close_to_m` in data/ship/lawns.ron is the same of a border's).
///
/// THE BUDGET, stated before it was built (2026-12-25) and not measured yet: a tree has up to 90,000 triangles of leaves then instead of
/// 22,000, and there is one or none within this; 0.15 ms by the planet's 2.3 ns a triangle, and again for each shadow it is drawn for.
const TREE_CLOSE_M: f32 = 3.2;
const ONE_CLOSE_M: f32 = 2.4;

/// This frame's trees with full crowns in the gardens near the eye into `out`, each by itself: at every site whose garden
/// is drawn near (`levels_at`), the lone plants (`lone`) that have a crown, each standing, turned and as tall as it is in
/// the garden's far mesh (`far_placement`), so that the one dissolves into the other. And those built from their parts, each at its own
/// place, as one of the `ONES` of its kind.
#[allow(clippy::too_many_arguments)]
fn tree_draws<'a>(ship: impl Into<Zones<'a>>, view: &'a NeighbourView, plans: &'a SitePlans, own: Option<&'a Plot>, eye: Vec3, lone: &BTreeMap<Garden, Vec<LonePlant>>, visuals: &PlantVisualRegistry, slots: &dyn Fn(&str) -> Option<Vec<(usize, usize)>>, out: &mut Vec<RenderObject>) {
    for site in sites(ship, view, plans).chain(own.map(|p| Site::of_plot(p, &[]))) {
        let Some(plans) = plans.get(site.id) else { continue };
        let turn = site.turn();
        for (plan, at) in plans {
            let near = site.garden_away(*at, eye).and_then(|away| levels_at(away, false).into_iter().flatten().find(|(level, _)| *level == Level::Near));
            let Some((_, fade)) = near else { continue };
            let corner = site.at(*at);
            for plant in lone.get(plan).into_iter().flatten() {
                let key = |how| lone_key(visuals, plant, how);
                let Some(keys) = key(Finely::Whole).zip(key(Finely::Plain)) else { continue };
                let (close_to, whole_to) = if crowned(visuals, &plant.crop) { (TREE_CLOSE_M, TREE_NEAR_M) } else { (ONE_CLOSE_M, ONE_NEAR_M) };
                let (spot, yaw, tall) = far_placement(plant, true);
                let position = corner + turn * (plant.pos + spot);
                // No tree is near enough to be whole while its garden is dissolving (`NEAR_M`), so one
                // fade is enough.
                let away = (position - eye).length();
                // The close one once it is made: until then, and for what has none, the whole one.
                let close = (away <= close_to).then(|| key(Finely::Close)).flatten().filter(|k| slots(k).is_some());
                let details: Vec<(&String, f32)> = close.iter().map(|k| (k, close_to)).chain([(&keys.0, whole_to), (&keys.1, f32::MAX)]).collect();
                for (key, own_fade) in levels_in(away, &details).into_iter().flatten() {
                    let slots = slots(key).unwrap_or_default();
                    let fade = if fade == 0.0 { own_fade } else { fade };
                    out.extend(slots.into_iter().map(|(mesh, material)| RenderObject { fade, position, rotation: turn * Quat::from_rotation_y(yaw), scale: Vec3::new(1.0, tall, 1.0), mesh, material }));
                }
            }
        }
    }
}

thread_local! {
    /// This frame's plots at the picture level (`push_draws`), for `draw_impostors`.
    static PICTURED: std::cell::RefCell<Vec<Pictured>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// One lone plant of a garden (a tree or bush standing in the open ground, `Bed::machine` None):
/// its crop and growth (the picture it is drawn with past the far mesh level is `picture_look`'s),
/// where it stands in the plan's own metres, and the seed
/// of its slot in the garden's far job (`plant_pass::slot_seed`), which places and turns its far
/// mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct LonePlant {
    pub crop: String,
    pub t: f32,
    pub pos: Vec3,
    pub seed: u64,
}

/// The picture of a crop with no stage model at growth `t`: one a crop and growth, whatever garden it
/// stands in (the growths are the few `GROWTH` gives, or a plan's own).
pub fn picture_key(crop: &str, t: f32) -> String {
    format!("{crop}@{t:.2}")
}

/// The picture a lone plant of `crop` at growth `t` is drawn with, and whether it is a stage
/// model's (2026-12-21). A stage model's picture is the model the far job draws the plant with
/// (`plant_pass::stage_model_name`, its growth's quartile), so the growths one model covers share
/// one picture (a prickly pear at 0.55 and at 0.75 is the one model cactus_3, baked once, not twice); a
/// plant with none is pictured from its recipe at its own growth (`picture_key`), which grows with
/// it. A tree with a full crown is pictured at its stage, and turned as a stage model is. `has_model`
/// says whether a stage model exists: None while that is not known yet.
pub(crate) fn picture_look(crop: &str, t: f32, visuals: &PlantVisualRegistry, has_model: &dyn Fn(&str) -> Option<bool>) -> Option<(String, bool)> {
    if crowned(visuals, crop) {
        return Some((format!("{crop}^{}", garden_tree_stage(t)), true));
    }
    // Built from its parts, it has no stage model to look for (`plant_pass::stand_crop`).
    if visuals.crop(crop).is_some() {
        return Some((picture_key(crop, t), false));
    }
    let name = crate::engine::plant_pass::stage_model_name(crop, t, visuals);
    Some(if has_model(&name)? { (name, true) } else { (picture_key(crop, t), false) })
}

/// The lone plants of a garden's `beds` as its far job draws them (`garden_job`, the same
/// `crop_of` and `plots_of`): each found at its slot of that job, so its growth is the one drawn
/// and its seed the one its far mesh is placed and turned by. A lone plant the far job leaves out
/// (a crop the plant data does not know) is left out here too.
pub(crate) fn lone_plants(garden: &str, beds: &[Bed], crop_of: &dyn Fn(&Bed) -> Option<(String, Option<f32>)>, plots_of: &dyn Fn(&str) -> u32) -> Vec<LonePlant> {
    let Some(job) = garden_job(garden, beds, crop_of, plots_of, true) else { return Vec::new() };
    let GroupLayout::Plots { rects, .. } = &job.layout else { return Vec::new() };
    beds.iter()
        .filter(|b| b.machine.is_none())
        .filter_map(|b| {
            let crop = b.crop.as_ref()?;
            let c = job.crops.iter().find(|c| {
                let r = &rects[c.slot as usize];
                &c.def_id == crop && r.center == [b.pos.x, b.pos.z] && r.size == [LONE_PLANT_M; 2]
            })?;
            Some(LonePlant { crop: crop.clone(), t: c.t, pos: b.pos, seed: crate::engine::plant_pass::slot_seed(&job.key, c.slot) })
        })
        .collect()
}

/// What the gardens' jobs read a bed by: the crop it grows (its own, else the one
/// data/world/showcase.ron sows in its machine) with its ground per plant, known to the plant data;
/// and the plots a machine's medium holds (`jobs`, `prepare_planted`).
fn bed_readers<'a>(state: &'a EngineState, data_dir: &std::path::Path) -> (impl Fn(&Bed) -> Option<(String, Option<f32>)> + 'a, impl Fn(&str) -> u32 + 'a) {
    let showcase = humanity_systems::grow_machines::load_showcase(data_dir);
    let reg = state.data_store.get::<humanity_systems::farming::PlantRegistry>("plant_registry");
    let media = &state.gui_state.homes.grow_media;
    let crop_of = move |bed: &Bed| -> Option<(String, Option<f32>)> {
        let crop = sown(bed, showcase.as_ref())?;
        let def = reg?.get(&crop)?;
        Some((crop, def.area_per_plant_m2))
    };
    let plots_of = move |machine: &str| plots_in(media, machine);
    (crop_of, plots_of)
}

/// Where a lone plant's far mesh stands and how it is turned, as `plant_pass::build_group` places
/// it in its far job: its spot in its one-metre plot (one plant, at most one drawn: the far job's
/// share of one is one) and, for a stage model, the model's turn about +Y and height factor. A
/// picture of a stage model is drawn at that spot, so turned and that tall (uniformly), so the far
/// mesh dissolves into a picture of itself; a recipe-built plant's picture is one plant of its
/// kind (its shape differs plant to plant), at the spot, unturned.
fn far_placement(plant: &LonePlant, model: bool) -> (Vec3, f32, f32) {
    use crate::engine::plant_pass::{model_turn, spot_seed};
    let spot = crate::engine::plant_layout::plot_plants([LONE_PLANT_M; 2], 1, 1, plant.seed).spots[0];
    let (yaw, tall) = if model { model_turn(spot_seed(plant.seed, 0)) } else { (0.0, 1.0) };
    (Vec3::new(spot[0], 0.0, spot[1]), yaw, tall)
}

/// One lone plant's picture as it stands in its garden (`pictures_of`): the picture's layer, the
/// plant's spot in the plan's own metres, its turn and its height factor (`far_placement`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stand {
    layer: usize,
    spot: Vec3,
    turn: Quat,
    tall: f32,
}

/// The pictures of a set of gardens (`pictures_of`).
#[derive(Debug, Default)]
struct PictureSet {
    /// Each picture and a plant it shows (its crop and growth), in key order, which is the order of
    /// their layers.
    wanted: BTreeMap<String, (String, f32)>,
    /// Each garden's plants, every one with its picture.
    stands: BTreeMap<Garden, Vec<Stand>>,
}

/// The pictures `gardens` want and where each stands, from their lone plants (`Planted::lone`). None
/// while it is not known whether some plant has a stage model (`picture_look`).
fn pictures_of(lone: &BTreeMap<Garden, Vec<LonePlant>>, gardens: &BTreeSet<Garden>, visuals: &humanity_terrain::plant_mesh::PlantVisualRegistry, has_model: &dyn Fn(&str) -> Option<bool>) -> Option<PictureSet> {
    let mut set = PictureSet::default();
    let mut placed: Vec<(&Garden, String, Vec3, Quat, f32)> = Vec::new();
    for (garden, plants) in lone.iter().filter(|(g, _)| gardens.contains(*g)) {
        for plant in plants {
            let (picture, model) = picture_look(&plant.crop, plant.t, visuals, has_model)?;
            let (spot, yaw, tall) = far_placement(plant, model);
            set.wanted.insert(picture.clone(), (plant.crop.clone(), plant.t));
            placed.push((garden, picture, plant.pos + spot, Quat::from_rotation_y(yaw), tall));
        }
    }
    // The layers once every picture is known: a picture's place in the keys' order.
    let layers: BTreeMap<&String, usize> = set.wanted.keys().zip(0..).collect();
    for (garden, picture, spot, turn, tall) in placed {
        let stand = Stand { layer: layers[&picture], spot, turn, tall };
        set.stands.entry(garden.clone()).or_default().push(stand);
    }
    Some(set)
}

/// The far gardens' pictures as last worked out (`prepare_pictures`).
#[derive(Default)]
struct Pictures {
    /// The gardens and the plant recipes' hash they were worked out from; None: again, their plants
    /// having changed (`prepare_planted`).
    // reuse: site: the pictures' list and every plant's stand; worked out every frame with the switch off.
    built_from: Option<(BTreeSet<Garden>, u64)>,
    set: PictureSet,
    /// The pictures' keys, in layer order, and the version they are asked for under.
    keys: Vec<String>,
    version: u64,
}

thread_local! {
    /// The far gardens' pictures (`prepare_pictures`), for `draw_impostors`.
    static PICTURES: std::cell::RefCell<Pictures> = std::cell::RefCell::new(Pictures::default());
}

/// Fewer far trees than this are written by one core: waking another costs more than it saves.
const TREES_WORTH_SHARING: usize = 4000;

/// Draw this frame's pictures onto `view` (frame_world_passes, after the scene pass): every lone plant of
/// every plot at the picture level (`push_draws`), in render space, its picture's layer and frame
/// (`PlantImpostors::picture`), standing and turned as its far mesh is (`Stand`), fading with its
/// plot; then the trees of the homes on the ship's far plots, from as many cores as there are, straight into the card's buffer
/// (renderer/rows.rs). A plant whose picture is not baked yet is left out until it is.
pub(crate) fn draw_impostors(state: &EngineState, view: &wgpu::TextureView) {
    let r = &gpu_ref!(state).renderer;
    if r.plant_impostors.off || r.room_gi.neighbours_off {
        return;
    }
    let frame = state.home_frame();
    PICTURES.with(|pictures| {
        let pictures = pictures.borrow();
        let picture = |layer| r.plant_impostors.picture(layer);
        let mut near = Vec::new();
        PICTURED.with(|pictured| {
            for p in pictured.borrow().iter() {
                let turn = frame.turn_at(p.origin);
                let up = turn * Vec3::Y;
                for s in pictures.set.stands.get(&p.garden).into_iter().flatten() {
                    let Some(pf) = picture(s.layer) else { continue };
                    // A stage model is scaled `tall` up only (`bake_copy`); the picture, a sphere, takes it whole.
                    let centre = frame.to_render(p.origin + p.turn * (s.spot + s.turn * (pf.centre * Vec3::new(1.0, s.tall, 1.0))));
                    let fwd = turn * (p.turn * (s.turn * Vec3::Z));
                    near.push(ImpostorInstance {
                        centre_radius: [centre.x, centre.y, centre.z, pf.radius * s.tall],
                        up_fade: [up.x, up.y, up.z, p.fade],
                        fwd_layer: [fwd.x, fwd.y, fwd.z, s.layer as f32],
                    });
                }
            }
        });
        let copies = &state.zone_view.far.copies;
        let kinds = trees_of_homes(copies, &pictures.set, &picture);
        let homes: Vec<(&Grove, f32, &[Tree])> = copies.groves.iter().filter_map(|g| Some((g, g.trees?, kinds.get(&g.picture)?.as_slice()))).collect();
        let sizes: Vec<usize> = homes.iter().map(|h| h.2.len()).collect();
        let pieces = if sizes.iter().sum::<usize>() < TREES_WORTH_SHARING { 1 } else { 2 * cores::hands() };
        let at = cores::cuts(&sizes, pieces);
        // The near ones are the first piece.
        let mut cuts = vec![0, near.len()];
        for w in at.windows(2) {
            cuts.push(cuts[cuts.len() - 1] + sizes[w[0]..w[1]].iter().sum::<usize>());
        }
        r.render_impostors_onto(
            &cuts,
            &|k, rows| match k {
                0 => near.iter().for_each(|i| rows.push(*i)),
                _ => homes[at[k - 1]..at[k]].iter().for_each(|&(g, fade, trees)| stand_trees(g, fade, trees, |i| rows.push(i))),
            },
            view,
        );
    });
}

/// One tree on its home's ground: its picture's middle, its forward, its radius and its layer. Its up is its home's.
type Tree = (Vec3, Vec3, f32, f32);

/// The trees of the homes that stand on the ship's far plots, past the nearest, whose plants stand
/// themselves (`COPY_PLANTS_M`; engine/plot_copies.rs `Grove`), each its
/// garden's as `draw_impostors` stands a near plot's: worked out once a frame for each picture a home in view has, then stood
/// with each home (`stand_trees`).
fn trees_of_homes(copies: &crate::engine::plot_copies::PlotCopies, set: &PictureSet, picture: &dyn Fn(usize) -> Option<crate::renderer::plant_impostors::PictureFrame>) -> BTreeMap<usize, Vec<Tree>> {
    let mut made: BTreeMap<usize, Vec<Tree>> = BTreeMap::new();
    let Some(site) = copies.site else { return made };
    for g in copies.groves.iter().filter(|g| g.trees.is_some()) {
        let Some(gardens) = copies.gardens.get(g.picture) else { continue };
        made.entry(g.picture).or_insert_with(|| {
            gardens.iter().flat_map(|(garden, corner)| set.stands.get(garden).into_iter().flatten().map(move |s| (s, *corner))).filter_map(|(s, corner)| {
                let pf = picture(s.layer)?;
                let at = corner + s.spot + s.turn * (pf.centre * Vec3::new(1.0, s.tall, 1.0));
                Some((site.spot(at), s.turn * Vec3::Z, pf.radius * s.tall, s.layer as f32))
            }).collect()
        });
    }
    made
}

/// One home's trees where it stands. Its turn is made a matrix once: two products a tree instead of two turns, and their up is one.
fn stand_trees(g: &Grove, fade: f32, trees: &[Tree], mut put: impl FnMut(ImpostorInstance)) {
    let turn = Mat3::from_quat(g.turn);
    let up = turn.y_axis.extend(fade).to_array();
    for &(at, fwd, radius, layer) in trees {
        put(ImpostorInstance { centre_radius: (g.foot + turn * at).extend(radius).to_array(), up_fade: up, fwd_layer: (turn * fwd).extend(layer).to_array() });
    }
}

/// THE PICTURES (renderer/plant_impostors.rs): the pictures the lone plants of `gardens`, this
/// frame's, are drawn with past the far mesh level (`pictures_of`, worked out again only when the
/// gardens, their plants or the plant recipes change), asked for under the version of what they are
/// built from (the pictures and the plant recipes' hash), and baked one at a time (the last one
/// finished first, when its readback has landed): the plant built exactly as the gardens build it
/// (the plant pass's own `build_group`, one plant at the origin, its stage model or its recipe),
/// its stage model's material read for its texture. None is asked for until the gardens' own build
/// has loaded, or found missing, every stage model they use (`jobs` builds every planted garden's
/// far job, whatever its distance, so it does), so the list is asked for once, not again as each
/// model lands. Off (the setting, the pin) asks for none.
fn prepare_pictures(state: &mut EngineState, gardens: BTreeSet<Garden>) {
    use std::hash::{Hash, Hasher};
    if gpu!(state).renderer.plant_impostors.off {
        return;
    }
    // The impostors' whole CPU cost is one line: this, their instances and their draw (frame_world_passes).
    let _cost = humanity_core::frame_costs::stage("cpu.impostors");
    let Some((visuals, vis_hash)) = state.garden_draw.plants.picture_inputs() else { return };
    // Whether the leaves deep in a plant are darker (renderer/leaves.rs): a picture has it in its colours.
    let inside = gpu!(state).renderer.leaf_light.inside();
    let vis_hash = vis_hash ^ u64::from(inside.is_some());
    let built_from = Some((gardens, vis_hash));
    let same = PICTURES.with(|p| p.borrow().built_from == built_from);
    if !(same && humanity_core::reuse::enabled()) {
        let pass = &state.garden_draw.plants;
        let missing = &state.hero_plant_missing;
        let has_model = |name: &str| match pass.model(name) {
            Some(_) => Some(true),
            None => missing.contains(name).then_some(false),
        };
        let gardens = built_from.as_ref().map(|(g, _)| g);
        let set = gardens.and_then(|g| PLANTED.with(|p| pictures_of(&p.borrow().lone, g, &visuals, &has_model)));
        let Some(set) = set else { return };
        let keys: Vec<String> = set.wanted.keys().cloned().collect();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        keys.hash(&mut h);
        vis_hash.hash(&mut h);
        let version = h.finish();
        PICTURES.with(|p| *p.borrow_mut() = Pictures { built_from, set, keys, version });
    }
    let r = &mut gpu!(state).renderer;
    let device = r.device.clone();
    PICTURES.with(|p| {
        let p = p.borrow();
        r.plant_impostors.want(&device, &p.keys, p.version);
    });
    if r.finish_impostor_bake() && humanity_core::reuse::enabled() {
        let (done, wanted) = r.plant_impostors.baked();
        if done == wanted {
            log::info!("[Impostors] {done} plant pictures baked, {:.1} MB", r.plant_impostors.vram_bytes() as f64 / 1.0e6);
        }
    }
    let Some(key) = r.plant_impostors.next_to_bake() else { return };
    let Some((crop, t)) = PICTURES.with(|p| p.borrow().set.wanted.get(&key).cloned()) else { return };
    let alone = crowned(&visuals, &crop);
    if let Some((species, tree, twigs)) = visuals.get(&crop).and_then(|v| tree_mesh::planet_tree_to_picture(&crop, v, garden_tree_stage(t))) {
        let (_, pictures) = state.garden_draw.plants.tree_looks(r, species);
        let mut parts = vec![PicturePart::of(&tree, PartColour::Packed)];
        parts.extend(twigs.iter().filter_map(|c| Some(PicturePart::of(&c.mesh, PartColour::Twig(picture_of(&pictures, c.layer)?)))));
        r.bake_impostor(&key, &parts);
        return;
    }
    let job = if alone {
        tree_job(format!("picture:{key}"), &crop, garden_tree_stage(t), Finely::Plain)
    } else {
        GroupJob {
            key: format!("picture:{key}"),
            sig: 1,
            layout: GroupLayout::Plots { pos: Vec3::ZERO, yaw_deg: 0.0, rects: vec![PlotRect { center: [0.0, 0.0], size: [LONE_PLANT_M, LONE_PLANT_M], floor: 0.0 }] },
            crops: vec![CropDraw { def_id: crop, slot: 0, t, wilt: 0.0, dead: false, holds: 1, apart: false }],
            cap_share: 1.0,
        }
    };
    let pass = &state.garden_draw.plants;
    let mut built = crate::engine::plant_pass::build_group(&job, &visuals, &mut |name: &str| pass.model(name).map(|(cpu, _)| cpu));
    if let Some(inside) = inside {
        // Counted twice as coarsely as a near plant is: it is seen from `FAR_M` on, and this is the frame's own thread.
        built.tell_open(&crate::renderer::leaves::Inside { cell_m: inside.cell_m * 2.0, ..inside });
    }
    // Pictured at the origin, unturned, as each is then drawn where and turned as its far mesh is
    // (`far_placement`): a stage model as it is (not the turned, heightened copy the job made), a
    // recipe-built plant moved back from the spot its one-metre plot gave it (`plot_plants`, which
    // nudges a plant only when the plant data sets a cap: `plot_draw_cap`).
    let models: Vec<(std::sync::Arc<crate::assets::GltfCpuMesh>, usize)> = built.models.iter().filter_map(|(name, _)| pass.model(name)).collect();
    if visuals.plot_visual_cap != 0 && !alone {
        let spot = crate::engine::plant_layout::plot_plants([LONE_PLANT_M; 2], 1, 1, crate::engine::plant_pass::slot_seed(&job.key, 0)).spots[0];
        for v in built.procedural.vertices.iter_mut().chain(built.rigid.vertices.iter_mut()) {
            v.position[0] -= spot[0];
            v.position[2] -= spot[1];
        }
    }
    let mut parts: Vec<PicturePart> = [&built.procedural, &built.rigid].map(|m| PicturePart::of(m, PartColour::Packed)).into();
    parts.extend(models.iter().map(|(cpu, material)| PicturePart { vertices: &cpu.vertices, indices: &cpu.indices, colour: PartColour::Picture(*material) }));
    if gpu!(state).renderer.bake_impostor(&key, &parts).is_none() {
        log::info!("[Impostors] the picture {key} holds nothing: its plants past {FAR_M} m are left out");
    }
}

#[cfg(test)]
#[path = "street_trees_tests.rs"]
mod street_trees_tests;

#[cfg(test)]
mod tests {
    /// A garden's shadow in a coarse map is cast by what the garden is drawn with from afar, and a lone plant's by its plain one; the
    /// plainest has none plainer, and no other key a plainer one of ours.
    #[test]
    fn each_garden_mesh_knows_its_plainer_one() {
        assert_eq!(plainer(&key("kitchen", false)), Some(key("kitchen", true)));
        for how in [Finely::Close, Finely::Whole] {
            assert_eq!(plainer(&tree_key("apple", 4, how)), Some(tree_key("apple", 4, Finely::Plain)));
            assert_eq!(plainer(&one_key("lavender", 80, 2, how)), Some(one_key("lavender", 80, 2, Finely::Plain)));
        }
        assert_eq!([key("kitchen", true), tree_key("apple", 4, Finely::Plain), bed_key("kitchen"), "tower:near".into()].map(|k| plainer(&k)), [None, None, None, None]);
    }

    /// THE SQUARE'S TREES WAIT FOR NO KITCHEN GARDEN (2026-12-28, a newcomer's first look): the near gardens are made last, and
    /// everything is to be seen, the near ones by their plain ones, as soon as the rest is made. A tree has nothing to stand in for it.
    #[test]
    fn the_near_gardens_are_made_last_and_nobody_waits_for_them() {
        let tree = [Finely::Close, Finely::Whole, Finely::Plain].map(|how| tree_key("cherry_blossom", 4, how));
        let gardens = ["kitchen", "town_square"].into_iter().flat_map(|g| [key(g, false), key(g, true)]);
        let keys: Vec<String> = gardens.chain(tree).chain([one_key("lavender", 80, 2, Finely::Whole)]).collect();
        let mut jobs: Vec<GroupJob> = keys.iter().map(|k| lone_job(k.clone(), "apple", 1.0, Finely::Plain)).collect();
        in_turn(&mut jobs);
        let made: Vec<&str> = jobs.iter().map(|j| j.key.as_str()).collect();
        assert_eq!(made[6..], [key("kitchen", false), key("town_square", false)], "{made:?}");
        for n in 0..=made.len() {
            assert_eq!(all_stand(keys.iter(), &|k| made[..n].contains(&k)), n >= 6, "after {n} of {made:?}");
        }
    }

    /// A far home's trees stand where its home does: each turned and moved with it, upright on its floor, in the size, the dissolve
    /// and the picture of its own.
    #[test]
    fn a_far_homes_trees_stand_with_it() {
        let turn = Quat::from_xyzw(0.3, -0.5, 0.2, 0.7).normalize();
        let g = Grove { picture: 2, foot: Vec3::new(1200.0, -340.0, 77.0), turn, plants: None, trees: Some(0.4) };
        let trees = [(Vec3::new(3.0, 2.0, -9.0), Vec3::Z, 2.5, 7.0), (Vec3::new(-14.0, 5.0, 21.0), Vec3::new(0.6, 0.0, 0.8), 4.0, 1.0)];
        let mut stood = Vec::new();
        stand_trees(&g, 0.4, &trees, |i| stood.push(i));
        assert_eq!(stood.len(), 2);
        let near = |a: [f32; 4], b: Vec3, w: f32| Vec3::new(a[0], a[1], a[2]).distance(b) < 1.0e-3 && a[3] == w;
        for (i, &(at, fwd, radius, layer)) in stood.iter().zip(&trees) {
            assert!(near(i.centre_radius, g.foot + turn * at, radius), "{i:?}");
            assert!(near(i.up_fade, turn * Vec3::Y, 0.4), "{i:?}");
            assert!(near(i.fwd_layer, turn * fwd, layer), "{i:?}");
        }
    }

    use super::*;
    use humanity_ship::ship_structure::{CorridorAxis, HomeDesign};

    fn data() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The homestead's kitchen garden, the garden the older tests build.
    const KITCHEN: &str = "kitchen_garden";

    /// The shipped ship with this game's home on r0-32-0: its neighbours are the other homestead plots.
    pub(super) fn ship_on_p1() -> ShipStructure {
        let ship = ShipStructure::load_ship_file(&data()).expect("the shipped ship file");
        let design = HomeDesign::built_in("homestead").expect("the shipped homestead");
        ship.assemble(design, "r0-32-0").expect("it assembles at r0-32-0")
    }

    /// A GARDEN PLAN IS A GARDEN (2026-12-20): `plan_beds` reads the homestead's plan
    /// (data/homes/gardens/) and gives its soil beds, each a machine grown in a soil medium, and its
    /// trees and bushes, each a lone plant with no machine, every one inside the room it fills;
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
        let beds = plan_beds(&data(), KITCHEN, &media);
        assert!(beds.iter().any(|b| b.machine.is_some()), "the homestead's garden is read: its beds");
        assert!(beds.iter().any(|b| b.machine.is_none()), "the homestead's garden is read: its trees");
        let garden = design.body.zones.iter().find(|z| z.id == "room-garden").expect("the homestead has its garden");
        let visuals_text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = humanity_terrain::plant_mesh::PlantVisualRegistry::from_ron(&visuals_text).expect("data/plants_visual.ron parses");
        let models = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("models").join("plants");
        for b in &beds {
            if let Some(m) = &b.machine {
                let medium = media.iter().find(|x| x.matches(m)).unwrap_or_else(|| panic!("{m} has a medium"));
                assert!(medium.soil, "{m} grows in {}, not in soil", medium.id);
            }
            assert!(b.pos.x >= 0.0 && b.pos.x <= garden.size.0 && b.pos.z >= 0.0 && b.pos.z <= garden.size.2, "{:?} stands in the garden: {:?}", b.crop, b.pos);
            let crop = b.crop.as_deref().expect("the plan sows every bed");
            let set = visuals.stage_model_for(crop);
            let modelled = models.join(format!("{set}_4")).is_dir();
            assert!(visuals.crop(crop).is_some() || visuals.get(crop).is_some() || modelled, "{crop} is drawn as the generic herb: no recipe in data/plants_visual.ron and no stage model {set}_1..4");
        }
        let scratch = humanity_core::test_temp::dir("plot_garden_no_plans");
        assert!(plan_beds(&scratch, KITCHEN, &media).is_empty(), "with no plans, a kind has no garden");
    }

    /// A BED NEAR YOU IS BOARDS ROUND SOIL (2026-12-25), turned or not: no wider than its machine, open above, its soil a
    /// little under its rim and reaching the boards on every side, a post in each corner; each face is wound to face out;
    /// and the boards' look lies on it as wood does, the grain along the longer side, each face as many whole boards as fit.
    #[test]
    fn a_bed_near_you_is_boards_round_soil() {
        for yaw in [0.0f32, 30.0, 90.0] {
            let b = Bed { machine: Some("grow_bed".into()), crop: None, pos: Vec3::new(6.0, 0.5, 12.0), yaw_deg: yaw, size: (2.0, 0.4, 1.0), growth: None };
            let back = Quat::from_rotation_y(-yaw.to_radians());
            let own = |v: &Vertex| back * (Vec3::from(v.position) - b.pos);
            let frame = bed_frame(b.pos, b.yaw_deg, b.size);
            let (vs, is) = boards_mesh(&frame);
            assert_eq!(is.len() / 3, 8 * 12, "four boards and four posts");
            for t in is.chunks(3) {
                let [p, q, r] = [t[0], t[1], t[2]].map(|k| Vec3::from(vs[k as usize].position));
                assert!((q - p).cross(r - p).dot(Vec3::from(vs[t[0] as usize].normal)) > 0.0, "turned {yaw}: a face is wound away");
            }
            let (lo, hi) = vs.iter().map(own).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
            assert!((lo - Vec3::new(-1.0, 0.0, -0.5)).length() < 1.0e-4 && (hi - Vec3::new(1.0, 0.45, 0.5)).length() < 1.0e-4, "turned {yaw}: from {lo} to {hi}");
            // Nothing lies over the soil but the posts in its corners.
            let (soil, _) = bed_soil(std::slice::from_ref(&b));
            let edge = soil.iter().map(own).fold(Vec3::ZERO, |m, p| m.max(p.abs()));
            assert!((edge - Vec3::new(0.96, 0.4 + SLAB_DRAW_LIFT_M, 0.46)).length() < 1.0e-4, "the soil reaches {edge}");
            let over = |p: Vec3| p.x.abs() < 0.96 - BED_POST_M - 1.0e-4 && p.z.abs() < 0.46 - BED_POST_M - 1.0e-4;
            assert!(!vs.iter().map(own).any(over), "turned {yaw}: wood stands in the middle of the soil");
            for face in vs.chunks_exact(4) {
                let p = [0, 1, 2, 3].map(|k| Vec3::from(face[k].position));
                let uv = [0, 1, 2, 3].map(|k| glam::Vec2::from(face[k].uv));
                let (lo, hi) = uv.iter().fold((uv[0], uv[0]), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
                let sides = [(p[1] - p[0]).length(), (p[3] - p[0]).length()];
                let (long, short) = (sides[0].max(sides[1]), sides[0].min(sides[1]));
                assert!((hi.x - lo.x - long).abs() < 1.0e-3, "{long} m of grain and not {}", hi.x - lo.x);
                let (first, last) = (lo.y / BED_COURSE_M, hi.y / BED_COURSE_M);
                if short < BED_COURSE_M * 0.5 {
                    assert!((hi.y - lo.y - short).abs() < 1.0e-3 && (first + 1.0e-3).floor() == (last - 1.0e-3).floor(), "a narrow piece of one board: {first} to {last}");
                } else {
                    assert!((first - first.round()).abs() < 1.0e-3 && (last - last.round()).abs() < 1.0e-3 && last - first > 0.99, "whole boards: {first} to {last}");
                }
            }
        }
        let looks = ShipLooks::load(&data()).expect("data/ship/looks.ron");
        assert_eq!(looks.of(BED_BOARDS).size_m.1 as f32, BED_COURSE_M, "a board of the look is a board of the bed");
    }

    /// FROM FAR OFF A BED IS A CLOSED BOX WITH SOIL IN IT (2026-12-22): every face of a bed is wound to face out,
    /// so its lid is drawn; the soil lies inside its boards on every side, over the lid and no more
    /// than 2 cm over it, faces up, and covers most of the bed, a turned bed's too; and a lone plant
    /// brings neither.
    #[test]
    fn a_bed_is_a_closed_box_with_soil_in_it() {
        let bed = |yaw_deg: f32| Bed { machine: Some("grow_bed".into()), crop: None, pos: Vec3::new(6.0, 0.5, 12.0), yaw_deg, size: (2.0, 0.4, 1.0), growth: None };
        let tree = Bed { machine: None, ..bed(0.0) };
        for yaw in [0.0f32, 30.0, 90.0] {
            let b = bed(yaw);
            let faces = |(v, i): (Vec<Vertex>, Vec<u32>)| {
                i.chunks(3)
                    .map(|t| {
                        let [a, b, c] = [t[0], t[1], t[2]].map(|k| Vec3::from(v[k as usize].position));
                        (a, (b - a).cross(c - a), Vec3::from(v[t[0] as usize].normal))
                    })
                    .collect::<Vec<_>>()
            };
            let boxed = faces(box_mesh(&bed_boxes(&[tree.clone(), b.clone()])));
            assert_eq!(boxed.len(), 12, "one bed's six sides");
            for (a, toward, n) in &boxed {
                assert!(toward.dot(*n) > 0.0, "turned {yaw}: the face at {a} is wound away from its normal {n}");
            }
            let soil = bed_soil(&[tree.clone(), b.clone()]);
            let lid = b.pos.y + b.size.1;
            let back = Quat::from_rotation_y(-yaw.to_radians());
            for v in &soil.0 {
                let at = back * (Vec3::from(v.position) - b.pos);
                assert!(v.position[1] > lid && v.position[1] < lid + 0.02, "the soil at {:?} is not on the lid at {lid}", v.position);
                assert!(at.x.abs() < 1.0 - 0.02 && at.z.abs() < 0.5 - 0.02, "turned {yaw}: the soil reaches over the boards: {at}");
            }
            let laid = faces(soil);
            assert_eq!(laid.len(), 2, "one bed's soil");
            assert!(laid.iter().all(|(_, toward, n)| toward.y > 0.0 && *n == Vec3::Y), "the soil faces up");
            let area: f32 = laid.iter().map(|(_, toward, _)| toward.length() * 0.5).sum();
            assert!(area > 0.85 * 2.0, "the soil covers {area} of the bed's 2 m2");
        }
    }

    /// THE PLAYER'S OWN BEDS SHOW THEIR SOIL (2026-12-22): of the machines crops grow in, each bed, tray
    /// and field is filled, where it stands, turned and sized as it is, and no tower, rack or tank is;
    /// one the build editor's cut-away leaves out is left out here too.
    #[test]
    fn a_placed_bed_shows_its_soil() {
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let defs = humanity_ship::machines::catalog::MachineCatalog::load(Some(&data().join("machines"))).defs();
        let designs = crate::gui::load_tower_configs(&data());
        let placed: Vec<crate::engine::state::GrowSpot> = defs
            .iter()
            .filter(|(ty, _)| media.iter().any(|m| m.matches(ty)))
            .enumerate()
            .map(|(k, (ty, d))| crate::engine::state::GrowSpot { ty: ty.clone(), id: format!("{ty}_1"), pos: Vec3::new(3.0 * k as f32, 0.0, 1.0), yaw: 15.0, top_y: d.size.1, size: d.size, helix: Helix::of_machine(&designs, ty) })
            .collect();
        let boards = |ty: &str| ["_bed", "_field", "_tray"].iter().any(|e| ty.ends_with(e));
        assert!(placed.iter().any(|g| boards(&g.ty)) && placed.iter().any(|g| !boards(&g.ty)), "the catalog has beds and towers");
        let beds = placed_beds(&placed, &media, &Default::default());
        let filled: Vec<&str> = beds.iter().filter_map(|b| b.machine.as_deref()).collect();
        let want: Vec<&str> = placed.iter().map(|g| g.ty.as_str()).filter(|t| boards(t)).collect();
        assert_eq!(filled, want, "the machines filled with soil");
        for b in &beds {
            let g = placed.iter().find(|g| Some(&g.ty) == b.machine.as_ref()).unwrap();
            assert_eq!((b.pos, b.yaw_deg, b.size), (g.pos, g.yaw, g.size));
        }
        assert_eq!(bed_soil(&beds).1.len(), beds.len() * 6, "one quad of soil a bed");
        let cut: crate::engine::editor::Cuts = Some(humanity_ship::storey_edits::CutAway { min: (-1.0, -1.0), max: (999.0, 3.0), cut_y: -0.5 }).into();
        assert!(placed_beds(&placed, &media, &cut).is_empty(), "a bed over the cut is left out");
        // And each tower in the catalog is one whose cups are filled where it stands.
        let towers = placed_towers(&placed, &Default::default());
        let want: Vec<Vec3> = placed.iter().filter(|g| g.ty.contains("tower")).map(|g| g.pos).collect();
        assert!(want.len() >= 2 && towers.iter().map(|t| t.0).collect::<Vec<_>>() == want, "{towers:?}");
        assert!(placed_towers(&placed, &cut).is_empty(), "nor a tower over the cut");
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
        let job = garden_job(KITCHEN, &[fig, bed], &crop_of, &|_: &str| 2u32, false).expect("a garden");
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
        let p1 = ship.home_plot().expect("the home stands on r0-32-0").clone();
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
        let mut ship = ship_on_p1();
        // Three soil beds of two plots each, as a design's yard might hold.
        let beds: Vec<Bed> = (0..3)
            .map(|i| Bed { machine: Some("grow_bed".into()), crop: None, pos: Vec3::new(12.0, 0.0, 2.0 + 2.0 * i as f32), yaw_deg: 0.0, size: (2.4, 0.3, 1.2), growth: None })
            .collect();
        let crop_of = |_: &Bed| Some(("potato".to_string(), Some(0.25)));
        let plots_of = |_: &str| 2u32;
        let near = garden_job(KITCHEN, &beds, &crop_of, &plots_of, false).expect("a near garden");
        let far = garden_job(KITCHEN, &beds, &crop_of, &plots_of, true).expect("a far garden");
        assert_eq!(near.crops.len(), 6, "six plots, one crop each");
        assert_eq!((near.cap_share, far.cap_share), (1.0, FAR_SHARE));
        assert_ne!(near.key, far.key);
        // Meshes 7 and 8 stand for the built near and far gardens.
        let slots = |k: &str| -> Option<Vec<(usize, usize)>> {
            if k == key(KITCHEN, false) {
                Some(vec![(7, 1)])
            } else if k == key(KITCHEN, true) {
                Some(vec![(8, 1)])
            } else {
                None
            }
        };
        // Standing in the middle of r0-30-0, the homes round there standing as themselves: r0-30-0 itself within the near
        // range, r0-28-0 (57 m off) in the far range, r0-40-0 past it.
        let (inside, far_off, past) = ("r0-30-0", ["r0-28-0"], "r0-40-0");
        let p = ship.plots.iter().find(|p| p.id == inside).expect("the ship has r0-30-0");
        let eye = Vec3::new(p.origin.0 + p.size.0 / 2.0, 1.7, p.origin.2 + p.size.2 / 2.0);
        ship.around = Some((eye.x, eye.z));
        // Every plot dealt the kitchen garden, so this test is the levels', not the deal's.
        let plans: SitePlans = ship.plots.iter().map(|p| (p.id.clone(), vec![(KITCHEN.to_string(), Vec3::ZERO)])).collect();
        let mut out = Vec::new();
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        draws(&ship, &view, &plans, None, eye, false, &slots, &mut out);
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
        // While its near garden is still being made, the plain one stands there, and no bare ground.
        let mut early = Vec::new();
        draws(&ship, &view, &plans, None, eye, false, &|k| if is_near(k) { None } else { slots(k) }, &mut early);
        assert_eq!(at(&early, inside), vec![8], "{inside}'s garden before its near one is made");
        for id in far_off {
            assert!(dist(id) > NEAR_M && dist(id) <= FAR_M, "{id} stands in the far range ({} m)", dist(id));
            assert_eq!(at(&out, id), vec![8], "{id}, {:.0} m away, draws the far garden", dist(id));
        }
        assert!(at(&out, "r0-32-0").is_empty(), "the player's own plot draws a garden it was not given");
        assert!(dist(past) > FAR_M, "{past} stands past the far range");
        assert!(at(&out, past).is_empty(), "{past}, {:.0} m away, draws a garden", dist(past));
        // Given as the own plot, r0-32-0 draws its near garden to an eye in its middle.
        let own = ship.home_plot().cloned().expect("r0-32-0 is the home's");
        let mid = Vec3::new(own.origin.0 + own.size.0 / 2.0, 1.7, own.origin.2 + own.size.2 / 2.0);
        let mut with_own = Vec::new();
        draws(&ship, &view, &plans, Some(&own), mid, false, &slots, &mut with_own);
        assert_eq!(at(&with_own, "r0-32-0"), vec![7], "the own plot, given, draws its garden");
    }

    /// THE LAWNS ARE TOLD OF EVERY BED NEAR THE EYE, WHERE IT IS DRAWN (2026-12-25), so that no grass grows through it: of each of a
    /// garden's within reach, one block, over all the soil in it, whichever way round its plot stands; of its trees none, and none of
    /// a garden far off.
    #[test]
    fn the_lawns_are_told_of_the_beds_near_the_eye() {
        const LAWN: &str = "lawn_and_beds";
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let beds = Arc::new(plan_beds(&data(), LAWN, &media));
        let machines: Vec<Bed> = beds.iter().filter(|b| b.machine.is_some()).cloned().collect();
        assert!(machines.len() > 8 && machines.len() < beds.len(), "{LAWN} has beds, and trees");
        let ship = ship_on_p1();
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        for plot in ["r0-32-0", "r0-33-0"] {
            let plot = ship.plots.iter().find(|p| p.id == plot).cloned().unwrap_or_else(|| panic!("there is a plot {plot}"));
            let plans = SitePlans::from([(plot.id.clone(), vec![(LAWN.to_string(), Vec3::ZERO)])]);
            let site = Site::of_plot(&plot, &[]);
            let told = |eye: Vec3| beds_near(&ship, &view, &plans, Some(&plot), eye, &|_| Some(beds.clone()));
            let eye = site.at(Vec3::new(2.0, 1.7, 16.0));
            let blocks = told(eye);
            let near = machines.iter().filter(|b| (site.at(b.pos) - eye).length() < lawns::BLOCKS_TO_M - 0.5).count();
            assert!(near > 8 && blocks.len() >= near, "{}: {} blocks for {near} beds", plot.id, blocks.len());
            let (soil, _) = bed_soil(&machines);
            let soil: Vec<Vec3> = soil.iter().map(|v| site.at(Vec3::ZERO) + site.turn() * Vec3::from(v.position)).filter(|p| (*p - eye).length() < lawns::BLOCKS_TO_M - 2.0).collect();
            assert!(!soil.is_empty() && soil.iter().all(|p| blocks.iter().any(|b| b.covers(*p, 0.0))), "{}: soil that no block covers", plot.id);
            assert!(told(eye + Vec3::X * 200.0).is_empty(), "{}: told of beds 200 m off", plot.id);
        }
    }

    /// A TREE WITH A FULL CROWN STANDS BY ITSELF NEAR BY (2026-12-25): a near garden's own mesh leaves such a tree out, and
    /// `tree_draws` stands it, whole near the eye and plain farther off, once a level's mesh is made (`tree_jobs`, one a
    /// kind and stage); exactly where, and turned and as tall as, the garden's far mesh has it. A plant with neither a crown nor parts
    /// stays in the garden's mesh.
    #[test]
    fn a_tree_near_by_stands_where_the_far_mesh_has_it() {
        let ship = ship_on_p1();
        let tree = |crop: &str, x: f32, z: f32| Bed { machine: None, crop: Some(crop.into()), pos: Vec3::new(x, 0.25, z), yaw_deg: 0.0, size: (0.0, 0.0, 0.0), growth: Some(0.9) };
        let beds = [tree("apple", 5.0, 5.0), tree("fig", 5.0, 25.0), tree("wheat", 9.0, 5.0)];
        let crop_of = |b: &Bed| Some((b.crop.clone().unwrap(), Some(4.0)));
        let plots_of = |_: &str| 1u32;
        let visuals_text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = PlantVisualRegistry::from_ron(&visuals_text).expect("data/plants_visual.ron parses");
        let build = |job: &GroupJob| crate::engine::plant_pass::build_group(job, &visuals, &mut |_: &str| None).procedural.vertices;
        let gardens = [false, true].map(|far| garden_job(KITCHEN, &beds, &crop_of, &plots_of, far).expect("a garden"));
        let trees = tree_jobs(&gardens, &visuals);
        let keys: Vec<&str> = trees.iter().map(|j| j.key.as_str()).collect();
        let each = ["apple", "fig"].into_iter().flat_map(|crop| [Finely::Close, Finely::Whole, Finely::Plain].map(|how| tree_key(crop, 4, how)));
        assert_eq!(keys, each.collect::<Vec<_>>(), "each kind close, whole and plain");
        let near = build(&gardens[0]);
        assert!(!near.is_empty() && near.iter().all(|v| v.position[0] > 7.0), "only the wheat is in the near garden's mesh");

        let slots = |k: &str| keys.iter().position(|key| *key == k).map(|n| vec![(n, 1)]);
        let own = ship.home_plot().cloned().expect("r0-32-0 is the home's");
        let plans = SitePlans::from([(own.id.clone(), vec![(KITCHEN.to_string(), Vec3::ZERO)])]);
        let lone = BTreeMap::from([(KITCHEN.to_string(), lone_plants(KITCHEN, &beds, &crop_of, &plots_of))]);
        let site = Site::of_plot(&own, &[]);
        // Two metres from the apple tree, and then past `TREE_CLOSE_M` from it and past `TREE_NEAR_M` from the fig.
        let mut out = Vec::new();
        tree_draws(&ship, &humanity_ship::neighbours::neighbour_view(&ship), &plans, Some(&own), site.at(Vec3::new(5.0, 1.7, 7.0)), &lone, &visuals, &slots, &mut out);
        assert_eq!(out.iter().map(|o| (keys[o.mesh], o.fade)).collect::<Vec<_>>(), [(keys[0], 0.0), (keys[5], 0.0)], "right before the apple tree");
        let eye = site.at(Vec3::new(5.0, 1.7, 8.0));
        out.clear();
        tree_draws(&ship, &humanity_ship::neighbours::neighbour_view(&ship), &plans, Some(&own), eye, &lone, &visuals, &slots, &mut out);
        let drawn: Vec<(&str, f32)> = out.iter().map(|o| (keys[o.mesh], o.fade)).collect();
        assert_eq!(drawn, [(keys[1], 0.0), (keys[5], 0.0)], "the apple tree whole, the fig plain");

        // The far mesh has the plain apple tree's corners first, then the fig's.
        let far = build(&gardens[1]);
        let plain = [build(&trees[2]), build(&trees[5])];
        let first = [0, plain[0].len()];
        for (n, object) in out.iter().enumerate() {
            for k in [0, plain[n].len() / 2, plain[n].len() - 1] {
                let by_itself = object.position + object.rotation * (object.scale * Vec3::from(plain[n][k].position));
                let in_the_mesh = site.at(Vec3::ZERO) + site.turn() * Vec3::from(far[first[n] + k].position);
                assert!((by_itself - in_the_mesh).length() < 2.0e-3, "{} corner {k}: by itself at {by_itself}, in the far mesh at {in_the_mesh}", keys[object.mesh]);
            }
        }
    }

    /// A PLANT BUILT FROM ITS PARTS STANDS BY ITSELF NEAR BY (2026-12-25): the Commons' court, with its lavenders and its
    /// roses along the lawns, leaves nothing in the garden's one near mesh, which every lamp that reaches it would draw whole; each of them is
    /// drawn once, where the garden has it, whole within `ONE_NEAR_M` and plain past it, by a mesh that is made; not all of a kind
    /// alike; and all of them together weigh less than half of what they do whole.
    #[test]
    fn a_plant_of_parts_stands_by_itself_near_by() {
        const COURT: &str = "commons_court";
        let text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let beds: Vec<Bed> = plan_beds(&data(), COURT, &humanity_systems::grow_machines::load_grow_media(&data())).into_iter().filter(|b| b.machine.is_none()).collect();
        let crop_of = |b: &Bed| Some((b.crop.clone()?, Some(4.0)));
        let plots_of = |_: &str| 1u32;
        let build = |job: &GroupJob| crate::engine::plant_pass::build_group(job, &visuals, &mut |_: &str| None);
        let near = garden_job(COURT, &beds, &crop_of, &plots_of, false).expect("a garden");
        assert_eq!(build(&near).vertex_count(), 0, "a plant of the court is in its one near mesh");

        let lone = lone_plants(COURT, &beds, &crop_of, &plots_of);
        let of_parts: Vec<&LonePlant> = lone.iter().filter(|p| visuals.crop(&p.crop).is_some()).collect();
        assert!(of_parts.len() > 30 && of_parts.len() < lone.len(), "{} of its {} plants are built from their parts", of_parts.len(), lone.len());
        let jobs = tree_jobs(std::slice::from_ref(&near), &visuals);
        let slots = |k: &str| jobs.iter().position(|j| j.key == k).map(|n| vec![(n, 1)]);
        let ship = ship_on_p1();
        let own = ship.home_plot().cloned().expect("r0-32-0 is the home's");
        let plans = SitePlans::from([(own.id.clone(), vec![(COURT.to_string(), Vec3::ZERO)])]);
        let site = Site::of_plot(&own, &[]);
        let eye = site.at(of_parts[0].pos + Vec3::Y * 1.7);
        let mut out = Vec::new();
        let all = BTreeMap::from([(COURT.to_string(), lone.clone())]);
        tree_draws(&ship, &humanity_ship::neighbours::neighbour_view(&ship), &plans, Some(&own), eye, &all, &visuals, &slots, &mut out);

        let weighs = |key: &str| build(jobs.iter().find(|j| j.key == key).expect("made")).procedural.indices.len() / 3;
        // What is drawn of them, and what all of them whole are; and by their kind and level, for whoever reads a red run.
        let (mut drawn, mut all_whole, mut each) = (0, 0, BTreeMap::<String, (usize, usize)>::new());
        let (mut whole, mut ones) = (0, BTreeSet::new());
        for plant in &of_parts {
            let at = site.at(plant.pos + far_placement(plant, true).0);
            let kind = format!("one:{}:", plant.crop);
            let here: Vec<&RenderObject> = out.iter().filter(|o| (o.position - at).length() < 1.0e-3 && jobs[o.mesh].key.contains(&kind)).collect();
            // Two where the whole one is dissolving into the plain one.
            assert!(here.len() == 1 || (here.len() == 2 && here.iter().all(|o| o.fade != 0.0)), "{} at {at} is drawn {} times", plant.crop, here.len());
            let away = (at - eye).length();
            let is_whole = here.iter().any(|o| jobs[o.mesh].cap_share == 1.0);
            assert_eq!(is_whole, away <= ONE_NEAR_M, "{} at {away} m", plant.crop);
            whole += usize::from(is_whole);
            ones.extend(here.iter().map(|o| jobs[o.mesh].key.clone()).filter(|k| k.contains(":lavender:") && k.ends_with(":plain")));
            assert_eq!(here.iter().any(|o| jobs[o.mesh].key.ends_with(":close")), away <= ONE_CLOSE_M && Finely::of(&visuals, &plant.crop).next() == Some(Finely::Close), "{} at {away} m", plant.crop);
            let (heavy, key) = here.iter().map(|o| (weighs(&jobs[o.mesh].key), &jobs[o.mesh].key)).max().expect("drawn");
            drawn += heavy;
            all_whole += weighs(&lone_key(&visuals, plant, Finely::Whole).expect("of parts"));
            let kind = each.entry(format!("{} {}", plant.crop, key.rsplit(':').next().unwrap_or(""))).or_default();
            *kind = (kind.0 + 1, kind.1 + heavy);
        }
        assert!(whole > 3 && whole < of_parts.len() / 2, "{whole} of {} are whole", of_parts.len());
        assert_eq!(ones.len(), ONES as usize, "its lavenders are all alike: {ones:?}");
        eprintln!("the court: {} plants of parts, {whole} whole, {drawn} triangles, all of them whole {all_whole}: {each:?}", of_parts.len());
        assert!(drawn > 40_000 && drawn < 160_000 && drawn * 2 < all_whole, "{drawn} triangles for {} plants, {all_whole} for all of them whole: {each:?}", of_parts.len());
    }

    /// ONE OF THE PLANET'S TREES IS THE SAME TREE NEAR AND FAR (2026-12-25): made whole and plain, as a tree with a crown is; its near
    /// garden's mesh leaves it out and it is drawn by itself; and the far garden's mesh has the plain one's wood and its twigs,
    /// two trees' in one mesh a material, where they stand by themselves.
    #[test]
    fn a_planets_tree_is_the_same_near_and_far() {
        let ship = ship_on_p1();
        let tree = |x: f32, z: f32| Bed { machine: None, crop: Some("cherry_blossom".into()), pos: Vec3::new(x, 0.25, z), yaw_deg: 0.0, size: (0.0, 0.0, 0.0), growth: Some(0.95) };
        let beds = [tree(5.0, 5.0), tree(5.0, 28.0)];
        let crop_of = |b: &Bed| Some((b.crop.clone().unwrap(), Some(4.0)));
        let plots_of = |_: &str| 1u32;
        let text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let build = |job: &GroupJob| crate::engine::plant_pass::build_group(job, &visuals, &mut |_: &str| None);
        let gardens = [false, true].map(|far| garden_job(KITCHEN, &beds, &crop_of, &plots_of, far).expect("a garden"));
        let jobs = tree_jobs(&gardens, &visuals);
        assert_eq!(jobs.iter().map(|j| j.key.clone()).collect::<Vec<_>>(), [Finely::Close, Finely::Whole, Finely::Plain].map(|how| tree_key("cherry_blossom", 4, how)), "close, whole and plain");
        assert_eq!(build(&gardens[0]).vertex_count(), 0, "the near garden leaves its trees out");

        let slots = |k: &str| jobs.iter().position(|j| j.key == k).map(|plain| [1, 2, 3].map(|material| (plain * 3 + material - 1, material)).to_vec());
        let own = ship.home_plot().cloned().expect("r0-32-0 is the home's");
        let plans = SitePlans::from([(own.id.clone(), vec![(KITCHEN.to_string(), Vec3::ZERO)])]);
        let lone = BTreeMap::from([(KITCHEN.to_string(), lone_plants(KITCHEN, &beds, &crop_of, &plots_of))]);
        let site = Site::of_plot(&own, &[]);
        let mut out = Vec::new();
        tree_draws(&ship, &humanity_ship::neighbours::neighbour_view(&ship), &plans, Some(&own), site.at(Vec3::new(5.0, 1.7, 8.0)), &lone, &visuals, &slots, &mut out);
        assert_eq!(out.iter().map(|o| (o.mesh, o.fade)).collect::<Vec<_>>(), [3, 4, 5, 6, 7, 8].map(|mesh| (mesh, 0.0)), "three metres off whole, twenty plain, each material's mesh");

        let (one, far) = (build(&jobs[2]), build(&gardens[1]));
        let [one, far] = [&one, &far].map(|g| {
            assert_eq!(g.trees.iter().map(|t| t.species.id.as_str()).collect::<Vec<_>>(), ["sakura"]);
            assert!(g.procedural.vertices.is_empty(), "a plain one has no single leaves");
            g.trees[0].meshes().collect::<Vec<_>>()
        });
        assert_eq!(one.len(), far.len(), "as many materials");
        assert!(one.len() >= 3, "wood and the pictures of twigs in flower and in leaf: {}", one.len());
        for (one, far) in one.iter().zip(&far) {
            assert_eq!(far.vertices.len(), 2 * one.vertices.len(), "two of the one tree");
            for (n, object) in [&out[0], &out[3]].into_iter().enumerate() {
                for k in [0, one.vertices.len() / 2, one.vertices.len() - 1] {
                    let by_itself = object.position + object.rotation * (object.scale * Vec3::from(one.vertices[k].position));
                    let in_the_mesh = site.at(Vec3::ZERO) + site.turn() * Vec3::from(far.vertices[n * one.vertices.len() + k].position);
                    assert!((by_itself - in_the_mesh).length() < 2.0e-3, "tree {n} corner {k}: by itself at {by_itself}, in the far mesh at {in_the_mesh}");
                }
            }
        }
    }

    /// A GARDEN NEVER POPS AT ITS HAND-OFFS (2026-12-20). Walking away from a plot in 1 cm steps,
    /// each level's share of the screen (its `RenderObject::fade` read as the share of the Bayer
    /// threshold it keeps: a fade t > 0 keeps t, -t keeps 1 - t, 0 keeps all) changes by at most 5%
    /// a step; the levels together never cover more than the whole, and they cover all of it until
    /// the last level's closing band; past its reach nothing is drawn. With the pictures (Far
    /// gardens on) that last level is the pictures', out to `PICTURE_M`, the far mesh handing over
    /// to them as the near hands over to the far; without them the far mesh is the last, to `FAR_M`.
    /// The fidelity review of 2026-12-20 saw the near level swap for the far at 30 m, and the far
    /// vanish at 72 m, in one frame.
    ///
    /// Seen red 2026-12-21 with every level drawn whole (fade 0): "the near level jumps from 1.00 to
    /// 0.00 of the screen at 30.01 m"; and again with `levels_at` ignoring the pictures: "the garden
    /// is thinned at 63.37 m (pictures true): [0.0, 0.9988428, 0.0]".
    #[test]
    fn a_garden_dissolves_between_its_levels() {
        let kept = |fade: f32| if fade > 0.0 { fade } else if fade < 0.0 { 1.0 + fade } else { 1.0 };
        let cover = |d: f32, pictures: bool| {
            let mut c = [0.0f32; 3];
            for (level, fade) in levels_at(d, pictures).into_iter().flatten() {
                c[level as usize] += kept(fade);
            }
            c
        };
        let name = ["near", "far", "picture"];
        for (pictures, reach) in [(false, FAR_M), (true, PICTURE_M)] {
            let mut last = cover(0.0, pictures);
            assert_eq!(last, [1.0, 0.0, 0.0], "at the plot the near level is drawn whole");
            for step in 1..=((reach + 1.0) * 100.0) as u32 {
                let d = step as f32 / 100.0;
                let c = cover(d, pictures);
                for level in 0..3 {
                    assert!(
                        (c[level] - last[level]).abs() <= 0.05,
                        "the {} level jumps from {:.2} to {:.2} of the screen at {d:.2} m (pictures {pictures})",
                        name[level],
                        last[level],
                        c[level]
                    );
                }
                let sum = c[0] + c[1] + c[2];
                assert!(sum <= 1.0 + 1e-4, "two levels drawn over each other at {d:.2} m (pictures {pictures}): {c:?}");
                if d < reach * (1.0 - FADE_SHARE) {
                    assert!((sum - 1.0).abs() < 1e-4, "the garden is thinned at {d:.2} m (pictures {pictures}): {c:?}");
                }
                last = c;
            }
            assert_eq!(cover(reach + 0.5, pictures), [0.0; 3], "nothing past the last level's reach (pictures {pictures})");
        }
        assert_eq!(cover(FAR_M + 0.5, true), [0.0, 0.0, 1.0], "past the far mesh, the pictures whole");
        assert_eq!(cover(FAR_M + 0.5, false), [0.0; 3], "and without them, nothing (the red twin)");
    }

    /// NOBODY WALKS UP TO A PICTURE (2026-12-23). Every home but the dozen drawn as themselves is a copy,
    /// the one across your street too, and its trees were pictures made for 72 m and more at any
    /// distance: a few metres off they were blocks. Now a copy's plants stand themselves within
    /// `COPY_PLANTS_M`, handing over to the pictures as the near gardens' levels do, never both nor
    /// neither; with the pictures off the plants end there.
    ///
    /// Seen red 2026-12-23 with every copy's plants a picture: "left: [Some((Picture, 0.0)), None],
    /// right: [Some((Far, 0.0)), None]".
    #[test]
    fn nobody_walks_up_to_a_picture() {
        let kept = |fade: f32| if fade > 0.0 { fade } else if fade < 0.0 { 1.0 + fade } else { 1.0 };
        assert_eq!(copy_levels_at(0.0, true), [Some((Level::Far, 0.0)), None]);
        assert_eq!(copy_levels_at(COPY_PLANTS_M * 0.8, true), [Some((Level::Far, 0.0)), None]);
        assert_eq!(copy_levels_at(COPY_PLANTS_M + 0.1, true), [Some((Level::Picture, 0.0)), None]);
        assert_eq!(copy_levels_at(COPY_PLANTS_M + 0.1, false), [None, None]);
        let mut both = 0;
        for d in (0..1000).map(|i| i as f32 / 10.0) {
            let levels = copy_levels_at(d, true);
            let whole: f32 = levels.iter().flatten().map(|(_, f)| kept(*f)).sum();
            assert!((whole - 1.0).abs() < 1e-4, "{whole} of a garden {d} m away: {levels:?}");
            both += usize::from(levels[1].is_some());
        }
        assert!((30..70).contains(&both), "the two share the screen over the last metres: {both}");
        // A picture is never drawn much larger than it was taken: 33 pixels tall at `FAR_M` (a 2.5 m tree).
        let tall = 33.0 * FAR_M / (COPY_PLANTS_M * (1.0 - FADE_SHARE));
        assert!(tall < 1.1 * crate::renderer::plant_impostors::FRAME_PX as f32, "a picture {tall} pixels tall");
    }

    /// THE FAR GARDENS WANT FEW PICTURES (2026-12-21, docs/design/plant-impostors.md section 4): a
    /// picture is what it shows (`picture_look`): a stage model's is the model its growth's quartile
    /// draws, a recipe plant's is its crop at its growth, whatever garden or plot. So the steel ship's
    /// lone trees and bushes, in the homes' gardens (dealt five plans between them), the commons' and
    /// parks', the town centre's square, the arcade and the two greens over the tram's ends, want few: at
    /// most 21 (about 59 MB of video memory at 2.8 MB a picture, the design's budget is 60). Every lone plant stands in the pictures' set once (`pictures_of`), its layer
    /// the place of its own picture in the keys' order, which is the order they are baked in; and the
    /// growths one model draws share its picture while a recipe plant's grows with it. Whether a stage model exists is
    /// read here from its folder in assets/models/plants/, as `a_design_s_garden_plan_is_its_garden`
    /// reads it; the game reads it from the plant pass's loaded and missing models.
    ///
    /// Seen red 2026-12-21 with a picture for each plant's place: "70 pictures for 276 lone plants";
    /// and, once main placed the four parks, with every picture its plant's crop and growth (before
    /// `picture_look`): "17 pictures for 352 lone plants". And 2026-12-22 with each stand's layer
    /// taken as the picture was met, not in the keys' order: "the fig at 0.9 is drawn with its own
    /// picture", left "apple_4", right "fig@0.90".
    #[test]
    fn the_far_gardens_want_few_pictures() {
        let ship = ship_on_p1();
        let plans = plot_plans(&ship, &data());
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let crop_of = |b: &Bed| b.crop.clone().map(|c| (c, None));
        let plots_of = |m: &str| media.iter().find(|x| x.matches(m)).map_or(1, |x| x.plots.max(1));
        let mut lone_of = BTreeMap::new();
        let mut plants = 0;
        for (site, plan) in plans.iter().flat_map(|(site, l)| l.iter().map(move |(plan, _)| (site, plan))) {
            let beds = plan_beds(&data(), plan, &media);
            let lone = lone_plants(plan, &beds, &crop_of, &plots_of);
            let trees = beds.iter().filter(|b| b.machine.is_none() && b.crop.is_some()).count();
            assert_eq!(lone.len(), trees, "{site}: every tree and bush is found at its slot of the far job");
            plants += lone.len();
            lone_of.insert(plan.clone(), lone);
        }
        let visuals_text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = humanity_terrain::plant_mesh::PlantVisualRegistry::from_ron(&visuals_text).expect("data/plants_visual.ron parses");
        let models = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("assets").join("models").join("plants");
        let has_model = |name: &str| Some(models.join(name).is_dir());
        let look = |crop: &str, t: f32| picture_look(crop, t, &visuals, &has_model).expect("known");
        let gardens: BTreeSet<Garden> = lone_of.keys().cloned().collect();
        let set = pictures_of(&lone_of, &gardens, &visuals, &has_model).expect("every model is known");
        let pictures: Vec<&String> = set.wanted.keys().collect();
        assert!(plants >= 12, "the gardens have lone plants to picture: {plants}");
        // 20 until 2026-12-23, when the Fore Green brought the ring its first olives. Seen red that day with
        // five growths of each tree on the greens: "31 pictures for 668 lone plants"; and 2026-12-25, when roses and lavender got recipes
        // and with them a picture for each growth, with three growths of lavender on the town hall's roof: "23 pictures for 3430 lone plants".
        assert!(pictures.len() <= 21, "{} pictures for {plants} lone plants: {pictures:?}", pictures.len());
        for (garden, lone) in &lone_of {
            let stands = set.stands.get(garden).map_or(&[][..], Vec::as_slice);
            assert_eq!(stands.len(), lone.len(), "{garden:?}: every lone plant stands once");
            for (l, s) in lone.iter().zip(stands) {
                assert_eq!(*pictures[s.layer], look(&l.crop, l.t).0, "{garden:?}: the {} at {} is drawn with its own picture", l.crop, l.t);
            }
        }
        let one: BTreeSet<Garden> = set.stands.keys().take(1).cloned().collect();
        assert!(pictures_of(&lone_of, &one, &visuals, &has_model).expect("known").stands.keys().eq(one.iter()), "only the gardens asked for");
        // No plant that stands alone in the gardens has a stage model any more, so one is set beside them.
        let mut with_a_pear = lone_of.clone();
        with_a_pear.values_mut().next().expect("a garden").push(LonePlant { crop: "prickly_pear".into(), t: 0.55, pos: Vec3::ZERO, seed: 1 });
        assert!(pictures_of(&with_a_pear, &gardens, &visuals, &|_: &str| None).is_none(), "nothing is worked out until every stage model is known");
        assert_eq!(look("prickly_pear", 0.55), ("cactus_3".to_string(), true), "a prickly pear at 0.55 is pictured as the model it is drawn with");
        assert_eq!(look("prickly_pear", 0.55), look("prickly_pear", 0.75), "two growths one stage model draws share its picture");
        assert_ne!(look("prickly_pear", 0.75), look("prickly_pear", 0.9), "the next quartile's model is another picture");
        assert_ne!(look("banana", 0.55), look("banana", 0.75), "a recipe plant's picture grows with it");
        assert_eq!(look("apple", 0.8), ("apple^4".to_string(), true), "a tree with a full crown is pictured at its stage, though its crop has stage models");
        assert_eq!(look("apple", 0.8), look("apple", 0.95), "and a stage has one picture");
        let mb = pictures.len() as f64 * crate::renderer::plant_impostors::picture_bytes(1) as f64 / 1.0e6;
        assert!(mb < 60.0, "the pictures take {mb:.0} MB");
    }

    /// A TREE'S PICTURE STANDS AS ITS FAR MESH (2026-12-21): a stage model's far mesh, as the plant
    /// pass builds it from the garden's far job, and its picture's stand (`pictures_of`, from the slot
    /// `lone_plants` found it at) put the model's foot, side and tip in the same places, so
    /// the far mesh dissolves into a picture of itself and not into a twin turned another way. The bed
    /// before the tree takes slots 0 and 1, so the tree's slot is the far job's (2), not its place in
    /// the list (1).
    ///
    /// Seen red 2026-12-21 with the picture turned by its slot's seed instead of its spot's: "vertex 1:
    /// the picture puts it at [3.0146048, 0, 1.9931912], the far mesh at [3.6180599, 0, 2.5749238]"; and
    /// 2026-12-22 with the stand left unturned: "the picture puts it at [3.6270804, 0, 2.4803762]".
    #[test]
    fn a_tree_s_picture_stands_as_its_far_mesh() {
        let bed = Bed { machine: Some("grow_bed".into()), crop: Some("potato".into()), pos: Vec3::new(6.0, 0.0, 12.0), yaw_deg: 0.0, size: (2.0, 0.4, 1.0), growth: None };
        let fig = Bed { machine: None, crop: Some("fig".into()), pos: Vec3::new(3.0, 0.0, 2.5), yaw_deg: 0.0, size: (0.0, 0.0, 0.0), growth: Some(0.8) };
        let beds = [bed, fig];
        let crop_of = |b: &Bed| Some((b.crop.clone().unwrap(), Some(if b.machine.is_none() { 16.0 } else { 0.25 })));
        let plots_of = |_: &str| 2u32;
        let lone = lone_plants(KITCHEN, &beds, &crop_of, &plots_of);
        assert_eq!(lone.len(), 1, "the fig is the garden's one lone plant");
        let job = garden_job(KITCHEN, &beds, &crop_of, &plots_of, true).expect("a far garden");
        // A stand-in stage model: its foot at the origin, a side 0.5 m along +x, its tip 2 m up.
        let v = |p: [f32; 3]| Vertex { position: p, normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] };
        let model = std::sync::Arc::new(crate::assets::GltfCpuMesh { vertices: vec![v([0.0, 0.0, 0.0]), v([0.5, 0.0, 0.0]), v([0.0, 2.0, 0.0])], indices: vec![0, 1, 2] });
        let visuals = humanity_terrain::plant_mesh::PlantVisualRegistry { plot_visual_cap: 128, plot_vertex_budget: 65_536, ..Default::default() };
        let built = crate::engine::plant_pass::build_group(&job, &visuals, &mut |name: &str| name.starts_with("fig_").then(|| model.clone()));
        let (_, far) = built.models.iter().find(|(name, _)| name.starts_with("fig_")).expect("the fig's far mesh is its stage model");
        let gardens = BTreeSet::from([KITCHEN.to_string()]);
        let set = pictures_of(&BTreeMap::from([(KITCHEN.to_string(), lone)]), &gardens, &visuals, &|_: &str| Some(true)).expect("known");
        let stand = set.stands[KITCHEN][0];
        for (k, local) in [Vec3::ZERO, Vec3::new(0.5, 0.0, 0.0), Vec3::new(0.0, 2.0, 0.0)].into_iter().enumerate() {
            let pictured = stand.spot + stand.turn * (local * Vec3::new(1.0, stand.tall, 1.0));
            let meshed = Vec3::from(far.vertices[k].position);
            assert!((pictured - meshed).length() < 1.0e-4, "vertex {k}: the picture puts it at {pictured}, the far mesh at {meshed}");
        }
    }

    /// EACH PLOT DRAWS THE GARDEN IT WAS DEALT (2026-12-20, home-grid.md 13.6 rung 3). On the
    /// shipped ship with the home on r0-32-0, each homestead that stands here draws the garden of the model
    /// home its plot is (data/homes/variety/homestead.ron; a copied home's is
    /// engine/plot_copies.rs's), and every garden the recipe offers is some plot's; the park and the commons, with no recipe,
    /// keep their default plans; and from the middle of each homestead that stands, the near garden drawn
    /// there is the one it was dealt (the player's own plot given as `own`).
    #[test]
    fn each_plot_draws_the_garden_it_was_dealt() {
        let ship = ship_on_p1();
        let plans = plot_plans(&ship, &data());
        let garden_of = |id: &String| plans.get(id).and_then(|l| l.first()).map(|(plan, _)| plan);
        let recipe = humanity_ship::home_variety::Recipe::load(&data(), "homestead").expect("data/homes/variety/homestead.ron");
        let offered = &recipe.choices.iter().find(|c| c.choice == GARDEN_CHOICE).expect("the homestead's garden choice").options;
        let homesteads: Vec<&Plot> = ship.plots.iter().filter(|p| p.kind == "homestead").collect();
        let looks = looks_of_plots(&data(), &ship.id, ship.plots.iter().map(|p| (p.id.as_str(), p.kind.as_str())));
        let dealt = |p: &Plot| looks.get(&p.id).and_then(|l| l.pick(GARDEN_CHOICE)).map(str::to_string);
        for o in offered {
            assert!(homesteads.iter().any(|p| dealt(p).as_ref() == Some(&o.pick)), "no homestead of the ship's has the {}", o.pick);
        }
        let mut parks = 0;
        for p in ship.standing_plots().into_iter().filter(|p| p.kind != "homestead") {
            if let Some((default, _)) = GardenPlan::for_design(&data(), &p.kind) {
                assert_eq!(garden_of(&p.id), Some(&default), "{} ({}) keeps its default plan", p.id, p.kind);
                parks += 1;
            }
        }
        assert!(parks > 0, "a park or a commons stands near the home");
        // Each offered garden's near level stands as mesh 100 + its place in the offer.
        let at_offer = |plan: &str| offered.iter().position(|o| o.pick == plan);
        let slots = |k: &str| offered.iter().position(|o| k == key(&o.pick, false)).map(|i| vec![(100 + i, 1)]);
        let home = ship.home_plot().map(|h| h.id.clone());
        let standing = ship.standing_plots();
        for p in &homesteads {
            assert_eq!(plans.contains_key(&p.id), standing.iter().any(|s| s.id == p.id), "{} has a garden here when it stands, and only then", p.id);
        }
        for p in standing.into_iter().filter(|p| p.kind == "homestead") {
            let mid = Vec3::new(p.origin.0 + p.size.0 / 2.0, 1.7, p.origin.2 + p.size.2 / 2.0);
            let own = (home.as_ref() == Some(&p.id)).then_some(p);
            let mut out = Vec::new();
            draws(&ship, &humanity_ship::neighbours::neighbour_view(&ship), &plans, own, mid, false, &slots, &mut out);
            // Its corner is where the home's own metres begin, whichever way round it stands.
            let here: Vec<usize> = out.iter().filter(|o| (o.position - p.home_to_ship(Vec3::ZERO)).length() < 1e-3).map(|o| o.mesh).collect();
            let has = garden_of(&p.id).expect("every homestead plot is dealt a garden");
            assert_eq!(dealt(p).as_ref(), Some(has), "{} has the garden of its model", p.id);
            let want = 100 + at_offer(has).expect("it was dealt an offered garden");
            assert_eq!(here, vec![want], "{} draws {here:?}; the garden it was dealt, {has}, is {want}", p.id);
            // The neighbours' greenhouses grow too; the player's own hold their own machines.
            let glass = plans[&p.id].iter().filter(|(plan, _)| plan.starts_with("under_glass_")).count();
            assert_eq!(glass, if own.is_some() { 0 } else { 4 }, "{}'s plans are {:?}", p.id, plans[&p.id]);
        }
    }

    /// A GREENHOUSE GROWS WHEREVER ITS HOUSE STANDS IT (2026-12-22, home-grid.md 13.3): each neighbour's
    /// plants are drawn at the corner of the room they fill, as the house on that plot lays its rooms
    /// out, so the plots do not all draw their temperate glass's plants at one spot; and that is one
    /// garden, built once, whichever house it stands in.
    #[test]
    fn a_greenhouse_grows_wherever_its_house_stands_it() {
        const TEMPERATE: &str = "under_glass_temperate";
        // Every home, not the dozen round yours: which houses those are changes with what the plots are called.
        let mut ship = ship_on_p1();
        ship.stand = None;
        let plans = plot_plans(&ship, &data());
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        let slots = |k: &str| (k == key(TEMPERATE, false)).then(|| vec![(7, 1)]);
        let mut spots = BTreeSet::new();
        for n in view.neighbours.iter().filter(|n| n.plot.kind == "homestead") {
            let o = Vec3::from(n.plot.origin);
            let room = n.design.body.zones.iter().find(|z| z.id == "room-temperate").expect("every homestead has its temperate glass");
            let mut out = Vec::new();
            draws(&ship, &view, &plans, None, o + Vec3::new(17.0, 1.7, 40.0), false, &slots, &mut out);
            let here: Vec<Vec3> = out.iter().map(|r| r.position).filter(|p| (*p - o).x >= 0.0 && (*p - o).x < n.plot.size.0 && (*p - o).z >= 0.0 && (*p - o).z < n.plot.size.2).collect();
            // Laid from the room's near corner, which on a home turned half round is its far one.
            let corner = Vec3::from(room.origin) + if n.plot.half_turn() { Vec3::new(room.size.0, 0.0, room.size.2) } else { Vec3::ZERO };
            assert!(here.len() == 1 && (here[0] - o - corner).length() < 1e-3, "{}'s {} draws its temperate glass's plants at {here:?}, not {:?}", n.plot.id, n.design_id, o + corner);
            spots.insert((corner.x as i32, corner.z as i32));
        }
        assert!(spots.len() >= 3, "the houses stand their temperate glass at {spots:?}");
        let built = planted_gardens(&ship, &view, None, &plans);
        assert_eq!(built.iter().filter(|g| g.starts_with(TEMPERATE)).count(), 1, "one garden for them all: {built:?}");
    }

    /// WALKING BUILDS NO PLANT AGAIN (2026-12-23, ship generator rung F3). Wherever along the ring you stand, every garden of the
    /// homes standing round you is one the ship's kinds have (`gardens_of_kinds`), whose plants were built at the start;
    /// and the homes round the two ends of the ring differ, so this looked at more than one lot.
    #[test]
    fn the_gardens_round_you_are_among_the_kinds_own() {
        let mut ship = ship_on_p1();
        let mut every = gardens_of_kinds(&ship, &data());
        every.extend(GardenPlan::load_all(&data()).into_iter().filter(|(_, p)| p.place.is_some()).map(|(id, _)| id));
        let mut lots = BTreeSet::new();
        for x in [-1200.0, -600.0, 0.0, 700.0, 1300.0] {
            ship.around = Some((x, 27.0));
            let plans = plot_plans(&ship, &data());
            let here = planted_gardens(&ship, &humanity_ship::neighbours::neighbour_view(&ship), None, &plans);
            assert!(here.len() > 3, "round x {x}: {here:?}");
            assert!(here.is_subset(&every), "round x {x} stand gardens the kinds do not have: {:?}", here.difference(&every).collect::<Vec<_>>());
            lots.insert(plans.keys().cloned().collect::<Vec<_>>());
        }
        assert!(lots.len() >= 4, "{} different lots of homes along the ring", lots.len());
    }

    /// THE SQUARE HAS ITS TREES (2026-12-22, home-grid.md rung 6): the shipped town centre is a site of
    /// its plan (data/homes/gardens/town_square.ron) under its own name, so its garden is one of those
    /// built; an eye in the square's middle draws it, once, at the place's corner, and one past the far
    /// meshes has it among the pictured; each tree stands on its planter's soil, over the paving; and
    /// that soil is drawn at the height the trees stand at.
    #[test]
    fn the_square_has_its_trees() {
        let ship = ship_on_p1();
        let plans = plot_plans(&ship, &data());
        let site = format!("{PLACE}town-centre");
        let dealt: Vec<&str> = plans.get(&site).into_iter().flatten().map(|(plan, _)| plan.as_str()).collect();
        assert_eq!(dealt, ["town_back", "town_roof", "town_square"], "the town centre is dealt every plan of its own");
        let garden: Garden = "town_square".to_string();
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        assert!(planted_gardens(&ship, &view, None, &plans).contains(&garden), "its garden is built");
        let centre = ship.zones.iter().find(|z| z.id == "town-centre").expect("the town centre");
        let o = Vec3::from(centre.origin);
        let corner = o + room_corner(&centre.body.zones, "town-square").expect("the square");
        let slots = |k: &str| (k == key(&garden, false) || k == key(&garden, true)).then(|| vec![(7, 1)]);
        let drawn_from = |eye: Vec3| {
            let mut out = Vec::new();
            let pictured = draws(&ship, &view, &plans, None, eye, true, &slots, &mut out);
            (out, pictured)
        };
        let (out, pictured) = drawn_from(o + Vec3::new(51.0, 1.7, 27.5));
        assert_eq!(out.iter().filter(|r| r.mesh == 7).map(|r| r.position).collect::<Vec<_>>(), vec![corner], "the trees are drawn once, at the square's corner");
        assert!(pictured.iter().all(|p| p.garden != garden), "in the square its trees are meshes");
        let (_, pictured) = drawn_from(o + Vec3::new(-200.0, 1.7, 27.5));
        assert_eq!(pictured.iter().filter(|p| p.garden == garden).map(|p| p.origin).collect::<Vec<_>>(), vec![corner], "from 200 m they are pictures");
        let media = humanity_systems::grow_machines::load_grow_media(&data());
        let trees = plan_beds(&data(), &garden, &media);
        assert!(trees.len() >= 6, "the square's trees: {trees:?}");
        let soil = ground_meshes(&ship, &GardenPlan::load_all(&data()), &plans, None).0.remove("flower_bed").expect("the planters' beds").0;
        for t in &trees {
            assert!(t.pos.y > 0.2, "the {:?} at {:?} stands on its planter's soil, not on the paving", t.crop, t.pos);
            let at = corner + t.pos;
            let under = soil.chunks(4).any(|q| {
                let (a, b) = (Vec3::from(q[0].position), Vec3::from(q[2].position));
                let (lo, hi) = (a.min(b), a.max(b));
                at.x > lo.x && at.x < hi.x && at.z > lo.z && at.z < hi.z && (lo.y - SLAB_DRAW_LIFT_M - at.y).abs() < 1e-3
            });
            assert!(under, "the {:?} at {:?} stands on no soil drawn there", t.crop, t.pos);
        }
    }

    /// A GARDEN ON A ROOF IS SEEN FROM THE ROOF (2026-12-25, home-grid.md 11.11). Standing among the beds on the town hall you have
    /// its near garden, its trees one by one; from the square below, the light one, whose tops show over the edge; in the hall
    /// under it, nothing of it; and on the way up its stair the near garden comes in before your eye is over the edge.
    /// The square's own garden is near from all four.
    #[test]
    fn a_roofs_garden_is_near_only_from_the_roof() {
        let ship = ship_on_p1();
        let plans = plot_plans(&ship, &data());
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        let o = Vec3::from(ship.zones.iter().find(|z| z.id == "town-centre").expect("the town centre").origin);
        let key_of = |i: usize| key(["town_roof", "town_square"][i / 2], i % 2 == 1);
        let slots = |k: &str| (0..4).find(|&i| k == key_of(i)).map(|i| vec![(i, 1)]);
        let drawn = |x: f32, y: f32, z: f32| {
            let mut out = Vec::new();
            draws(&ship, &view, &plans, None, o + Vec3::new(x, y, z), true, &slots, &mut out);
            [0, 1, 2, 3].map(|i| out.iter().find(|r| r.mesh == i && (r.position - o).length() < 60.0).map(|r| r.fade))
        };
        let whole = Some(0.0);
        assert_eq!(drawn(21.3, 5.2, 26.5), [whole, None, whole, None], "among its beds: roof near, roof far, square near, square far");
        assert_eq!(drawn(51.0, 1.7, 27.5), [None, whole, whole, None], "from the square");
        assert_eq!(drawn(26.0, 1.7, 41.0), [None, None, whole, None], "in the hall under it");
        assert_eq!(drawn(10.8, 1.7, 54.2), [None, whole, whole, None], "at the foot of its stair");
        assert_eq!(drawn(10.8, 3.2, 52.0), [whole, None, whole, None], "half way up it");
    }

    /// THE PLANET'S TREES STAND CLEAR (2026-12-25). The orchestrator, for the operator: "branches stay clear of the roads, the lamps and people's
    /// windows". They are the tall ones, whose branches begin over a person's head: in every garden plan that has some, their
    /// crowns stay inside the park or the place they stand in, so over no street and no neighbour's plot, and off every lamp and every
    /// wall as high as a branch.
    #[test]
    fn the_planets_trees_stand_clear() {
        /// A crown reaches this much farther on one side than half its width: it is no circle.
        const LOPSIDED: f32 = 1.2;
        /// From a branch's end to a lamp or a wall, metres.
        const CLEAR_M: f32 = 0.5;
        /// A wall lower than this is under the lowest branch: a planter's, a hedge's.
        const UNDER_M: f32 = 1.9;
        let text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
        let visuals = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
        let places = humanity_ship::ring_plots::SharedPlaces::load(&data()).expect("data/ship/shared_places.ron").places;
        let (mut trees, mut kinds, mut wrong) = (0, BTreeSet::new(), Vec::new());
        for (id, plan) in GardenPlan::load_all(&data()) {
            let bodies: Vec<_> = match &plan.place {
                Some(place) => places.iter().filter(|p| &p.zone.id == place).map(|p| &p.zone.body).collect(),
                None => plan.default_for.iter().filter_map(|k| humanity_ship::ship_structure::HomeDesign::built_in_ref(k)).map(|d| &d.body).collect(),
            };
            for body in bodies {
                let Some(stood) = plan.stood(&body.zones) else { continue };
                for p in stood.placed() {
                    let Some(def) = visuals.get(&p.crop).filter(|v| v.planet_tree.is_some()) else { continue };
                    trees += 1;
                    kinds.insert(p.crop.clone());
                    let (reach, at) = (def.spread_m * 0.5 * LOPSIDED, glam::Vec2::new(p.at.0, p.at.1));
                    let edge = at.x.min(at.y).min(body.width - at.x).min(body.depth - at.y);
                    let lamp = body.lights.iter().flat_map(|l| std::iter::once(&l.pos).chain(&l.path)).map(|l| at.distance(glam::Vec2::new(l.0, l.2))).fold(f32::MAX, f32::min);
                    let to_wall = |w: &humanity_ship::home_structure::InteriorWall| {
                        let (a, b) = (glam::Vec2::from(w.a), glam::Vec2::from(w.b));
                        let along = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
                        at.distance(a + (b - a) * along)
                    };
                    let wall = body.walls.iter().filter(|w| w.base + w.height > UNDER_M).map(to_wall).fold(f32::MAX, f32::min);
                    if edge < reach || lamp.min(wall) < reach + CLEAR_M {
                        wrong.push(format!("{id}: the {} at {:?} reaches {reach:.1} m; the edge is {edge:.1} m off, a lamp {lamp:.1} m, a wall {wall:.1} m", p.crop, p.at));
                    }
                }
            }
        }
        assert!(trees >= 20 && kinds.len() >= 3, "{trees} of the planet's trees, of the kinds {kinds:?}");
        assert!(wrong.is_empty(), "{} tree(s) in the way:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// EVERY PLANTED PLOT STANDS ON ITS GROUND (2026-12-20). With the home on r0-32-0, every homestead
    /// that stands, the neighbours' and r0-32-0's own, has its plan's ground: its garden's 34 x 34 m
    /// and its open grass and its hens' run, wherever its house lays them out, covered whole, whatever looks its plan names (soil, a
    /// lawn, straw), a centimetre over its floor, its uv its ship metres; every vertex of the ground lies inside some plot or some
    /// planted room of a shared place, or is a paved way's (`paved_ways`). A
    /// room built where the own garden was (the own design's garden zone no longer a garden) takes
    /// the own plot's garden ground away and leaves the neighbours theirs.
    ///
    /// Seen red 2026-12-20 with the plans naming no ground: "plot p1's garden stands on the bare deck".
    #[test]
    fn every_planted_plot_stands_on_its_ground() {
        let mut ship = ship_on_p1();
        let plans = GardenPlan::load_all(&data());
        let dealt = plot_plans(&ship, &data());
        let streets = Streets::load(&data()).expect("kinds.ron");
        let quads = |ship: &ShipStructure| -> Vec<(f32, f32, f32, f32, f32)> {
            let mut out = Vec::new();
            for (vs, is) in ground_meshes(ship, &plans, &dealt, Some(&streets)).0.values() {
                assert_eq!(is.len() * 4, vs.len() * 6, "two triangles a quad");
                out.extend(vs.chunks(4).map(|q| {
                    for v in q {
                        assert_eq!(v.uv, [v.position[0], v.position[2]], "the ground's uv is its ship metres");
                        // Straight up, but on a bed heaped on a lawn.
                        let level = q.iter().all(|c| c.position[1] == v.position[1]);
                        assert!(if level { v.normal == [0.0, 1.0, 0.0] } else { v.normal[1] > 0.5 }, "{v:?}");
                    }
                    // Its corners go from its front edge on (`Side::from_the_front`).
                    let (a, b) = (Vec3::from(q[0].position), Vec3::from(q[2].position));
                    let (lo, hi) = (a.min(b), a.max(b));
                    (lo.x, lo.z, hi.x, hi.z, lo.y)
                }));
            }
            out
        };
        let homesteads: Vec<Plot> = ship.standing_plots().into_iter().filter(|p| p.kind == "homestead").cloned().collect();
        assert!(homesteads.len() >= 2, "the ring has homesteads standing");
        // How much of `rect`, in p's metres, the ground at its floor covers (no plan's areas overlap):
        // its share, 1 the whole of it.
        let covered = |qs: &[(f32, f32, f32, f32, f32)], p: &Plot, rect: (f32, f32, f32, f32)| -> f32 {
            let (ox, oy, oz) = p.origin;
            let on = |lo: f32, hi: f32, from: f32, to: f32| (hi.min(to) - lo.max(from)).max(0.0);
            let level = qs.iter().filter(|q| (q.4 - oy - SLAB_DRAW_LIFT_M).abs() < 1e-3);
            let area: f32 = level.map(|q| on(q.0, q.2, ox + rect.0, ox + rect.2) * on(q.1, q.3, oz + rect.1, oz + rect.3)).sum();
            area / ((rect.2 - rect.0) * (rect.3 - rect.1))
        };
        let whole = |share: f32| (share - 1.0).abs() < 1e-3;
        let (garden, grass) = ((0.0, 0.0, 34.0, 34.0), (0.0, 34.0, 13.0, 55.0));
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        let own_design = HomeDesign::built_in_ref("homestead").expect("the shipped homestead");
        let all = quads(&ship);
        for p in &homesteads {
            let design = view.neighbours.iter().find(|n| n.plot.id == p.id).map_or(own_design, |n| &*n.design);
            for room in design.body.zones.iter().filter(|z| ["room-garden", "room-grass", "room-grass-part-2", "room-coop"].contains(&z.id.as_str())) {
                let share = covered(&all, p, (room.origin.0, room.origin.2, room.origin.0 + room.size.0, room.origin.2 + room.size.2));
                assert!(whole(share), "plot {}'s {} stands on the bare deck: {share} of it is covered", p.id, room.id);
            }
        }
        // Each planted room of a shared place, every part of it.
        let planted = [("town-centre", "town-square"), ("town-centre", "town-roof"), ("town-centre", "town-back"), ("mall", "mall-arcade"), ("fore-green", "room_lawns"), ("hub-green", "room_lawns"), ("commons", "commons-green"), ("commons-2", "south-green")];
        let rooms = planted.into_iter().flat_map(|(place, room)| {
            let place = ship.zones.iter().find(|z| z.id == place).unwrap_or_else(|| panic!("no shared place {place}"));
            let parts: Vec<_> = place.body.zones.iter().filter(|z| z.id.starts_with(room)).collect();
            assert!(!parts.is_empty(), "no room {room}");
            parts.into_iter().map(|r| (place.origin.0 + r.origin.0, place.origin.2 + r.origin.2, r.size.0, r.size.2)).collect::<Vec<_>>()
        });
        let boxes: Vec<_> = ship.plots.iter().map(|p| (p.origin.0, p.origin.2, p.size.0, p.size.2)).chain(rooms).collect();
        let on_a_site = |x: f32, z: f32| boxes.iter().any(|b| x >= b.0 - 1e-3 && x <= b.0 + b.2 + 1e-3 && z >= b.1 - 1e-3 && z <= b.1 + b.3 + 1e-3);
        // The square is paved, but for the station's stair and lifts, where its floor stands open.
        let zones: Zones = (&ship).into();
        let zi = zones.index_of("town-centre").expect("the town centre");
        let o = ship.zones[zi].origin;
        let square = ship.zones[zi].body.zones.iter().find(|z| z.id == "town-square").expect("the square");
        let (x0, z0) = (o.0 + square.origin.0, o.2 + square.origin.2);
        let inside = |q: &&(f32, f32, f32, f32, f32)| q.0 >= x0 - 1e-3 && q.2 <= x0 + square.size.0 + 1e-3 && q.1 >= z0 - 1e-3 && q.3 <= z0 + square.size.2 + 1e-3 && (q.4 - o.1 - SLAB_DRAW_LIFT_M).abs() < 1e-3;
        let paved: f32 = all.iter().filter(inside).map(|q| (q.2 - q.0) * (q.3 - q.1)).sum();
        let holes = humanity_ship::lifts::floor_openings(zones, zi);
        let open: f32 = holes.iter().map(|h| (h.2 - h.0) * (h.3 - h.1)).sum();
        assert!(open > 4.0 && (paved + open - square.size.0 * square.size.2).abs() < 0.1, "{paved} m2 are paved and {open} open of {}", square.size.0 * square.size.2);
        // The Commons' greens lie whole too, every part of them: what is no lawn, bed or meadow there is paved (2026-12-25).
        let commons = ship.zones.iter().find(|z| z.id == "commons").expect("the Commons");
        for room in commons.body.zones.iter().filter(|z| z.id.starts_with("commons-green")) {
            let (x0, z0) = (commons.origin.0 + room.origin.0, commons.origin.2 + room.origin.2);
            let on = |lo: f32, hi: f32, from: f32, long: f32| (hi.min(from + long) - lo.max(from)).max(0.0);
            let laid: f32 = all.iter().map(|q| on(q.0, q.2, x0, room.size.0) * on(q.1, q.3, z0, room.size.2)).sum();
            let size = room.size.0 * room.size.2;
            assert!((laid - size).abs() < 1e-3 * size, "{laid} m2 of {}'s {size} are laid", room.id);
        }
        // The town hall's roof: its paths lie over the slab as that is drawn, not in its plane, where they flickered.
        let up_there = |over: f32| all.iter().filter(|q| q.0 >= o.0 - 1e-3 && q.2 <= o.0 + 34.001 && q.1 >= o.2 - 1e-3 && q.3 <= o.2 + 55.001 && (q.4 - o.1 - 3.5 - over).abs() < 1e-3).count();
        assert_eq!((up_there(SLAB_DRAW_LIFT_M), up_there(2.0 * SLAB_DRAW_LIFT_M) > 0), (0, true), "the roof's paths lie in the slab's own plane");
        let ways = humanity_ship::paved_ways::paved_ways(&ship, &view, Some(&streets));
        let beside = verges(&ship, &view);
        let of_a_verge = |q: &(f32, f32, f32, f32, f32)| beside.iter().any(|(lo, hi)| [lo.x - q.0, lo.z - q.1, hi.x - q.2, hi.z - q.3].iter().all(|d| d.abs() < 1e-3));
        let of_a_way = |q: &(f32, f32, f32, f32, f32)| ways.iter().any(|humanity_ship::paved_ways::Paved { lo, hi, .. }| [lo.x - q.0, lo.z - q.1, hi.x - q.2, hi.z - q.3].iter().all(|d| d.abs() < 1e-3));
        assert_eq!(all.iter().filter(|q| of_a_way(q)).count(), ways.len(), "every way is paved, once");
        assert_eq!(all.iter().filter(|q| of_a_verge(q)).count(), beside.len(), "every verge is laid, once");
        for q in all.iter().filter(|q| !of_a_way(q) && !of_a_verge(q)) {
            assert!(on_a_site(q.0, q.1) && on_a_site(q.2, q.3), "ground off every plot and every shared place's green: {q:?}");
        }
        // A room where the own garden was: its ground goes, the neighbours' stays.
        let home = ship.zones.iter_mut().find(|z| z.id == HOME_ZONE_ID).expect("the home's zone");
        home.body.zones.iter_mut().filter(|z| z.id == "room-garden").for_each(|z| z.room_type = Some("studio".into()));
        let p1 = ship.home_plot().cloned().expect("the home stands on r0-32-0");
        let built_over = quads(&ship);
        assert!(covered(&built_over, &p1, garden) < 1e-3, "the own garden, built over, keeps its ground");
        assert!(whole(covered(&built_over, &p1, grass)), "the own open grass, still a garden, loses its ground");
        let other = homesteads.iter().find(|p| p.id != p1.id).expect("a neighbour's homestead");
        // The garden in the plot's metres: past the grass on a home turned half round.
        let theirs = if other.half_turn() { (0.0, 21.0, 34.0, 55.0) } else { garden };
        assert!(whole(covered(&built_over, other, theirs)), "{}'s garden lost its ground to r0-32-0's room", other.id);
    }

    /// NO TUFT STANDS ON A FRONT WALK (2027-01-01): the glowing grass beside the streets grew through the paved way in to every home. Before
    /// each standing home with a walk over its verge the strip has tufts on that walk until they are told of it, and none after; the
    /// others all stay.
    #[test]
    fn no_grass_of_the_streets_stands_on_a_front_walk() {
        use crate::engine::street_grass::{StreetGrass, Walks};
        let ship = ship_on_p1();
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        let (plan, _, floor) = humanity_ship::ring_plots::world_plan(&data()).expect("the world ship generates");
        let paths = crate::engine::path_stones::Paths::parse(humanity_core::embedded_data::MARKS_PATHS_RON).expect("the shipped paths read");
        let grass = paths.grass.as_ref().expect("grass stands beside the streets");
        let (none, laid) = (Arc::default(), Arc::new(walks_over(&ship, &view)));
        let mut crossed = 0;
        for ((x0, z0, x1, z1), y) in laid.iter().filter(|w| w.1.abs() < 0.05).take(12) {
            let stands = Vec3::new(0.5 * (x0 + x1), y + 1.7, 0.5 * (z0 + z1));
            let plate = floor.plate_at(f64::from(stands.z));
            let to_render = floor.pose(plate).back();
            let home = humanity_ship::home_frame::HomeFrame { on: Some((floor, plate)), ..humanity_ship::home_frame::HomeFrame::at(Vec3::ZERO) };
            let eye = floor.pose(plate).point(stands.as_dvec3());
            let tufts = |laid: &Arc<Vec<(Rect, f32)>>| {
                let walks = Walks { laid, home };
                StreetGrass::default().place((grass, &paths.shines, &[]), &[(&plan.rings[0].grid, &floor)], eye, (&to_render, &walks), (Vec3::ZERO, Vec3::ZERO), (1.0, 1.0), None)
            };
            let feet = |of: &[crate::renderer::mesh::GrassInstance]| -> Vec<Vec3> { of.iter().map(|g| home.to_home(Vec3::from_slice(&g.pos_fade[..3]))).collect() };
            let on_it = |p: &&Vec3| p.x > *x0 && p.x < *x1 && p.z > *z0 && p.z < *z1;
            let (all, left) = (feet(&tufts(&none)), feet(&tufts(&laid)));
            crossed += usize::from(all.iter().filter(on_it).count() > 20);
            assert_eq!(left.iter().filter(on_it).count(), 0, "on the walk at {stands}");
            let walks = Walks { laid: &laid, home };
            assert_eq!(left.len(), all.iter().filter(|p| !walks.over(**p)).count(), "and only those on a walk are gone, at {stands}");
        }
        assert!(crossed > 3, "the strips run under only {crossed} of the walks");
    }

    /// NOTHING LIES BARE BEFORE A HOME (2026-12-25): all along the side of each standing home that its front walk comes in at, the own
    /// one's too, half a metre out is either that walk or its verge, once, at the height of the home's floor; and grass and flowers grow
    /// there.
    #[test]
    fn the_ground_before_a_home_is_planted() {
        let ship = ship_on_p1();
        let view = humanity_ship::neighbours::neighbour_view(&ship);
        let (verges, ways) = (verges(&ship, &view), humanity_ship::paved_ways::paved_ways(&ship, &view, None));
        let laid = |at: Vec3| {
            let on = |lo: Vec3, hi: Vec3| at.x > lo.x && at.x < hi.x && at.z > lo.z && at.z < hi.z && (lo.y - at.y).abs() < 0.02;
            verges.iter().filter(|v| on(v.0, v.1)).count() + ways.iter().filter(|w| on(w.lo, w.hi)).count()
        };
        let own = ship.home_plot().expect("the home stands on r0-32-0");
        let mut homes = 0;
        for p in view.neighbours.iter().filter(|n| n.tube.as_ref().is_some_and(|g| g.axis == CorridorAxis::X && g.end - g.start < 1.2)).map(|n| &n.plot).chain([own]) {
            // Its street is on its low side, or on the other where it stands turned half round.
            let x = if p.half_turn() { p.origin.0 + p.size.0 + 0.5 } else { p.origin.0 - 0.5 };
            for step in 0..=54 {
                let at = Vec3::new(x, p.origin.1, p.origin.2 + 0.51 + step as f32 * 0.99);
                assert_eq!(laid(at), 1, "before {}, {} m along it", p.id, at.z - p.origin.2);
            }
            homes += 1;
        }
        assert!(homes > 3, "only {homes} homes with a walk over a verge");
        // AND SO IT IS ROUND EVERYTHING THAT STANDS BY A WAY, a park and a shared place too: half a metre out from any side or corner of it, where
        // a street or a cross path runs past within the metre, something is laid, once.
        let zones = |ways: bool| ship.zones.iter().filter(move |z| z.id != HOME_ZONE_ID && (z.purpose == STREET_PURPOSE) == ways && z.origin.1.abs() < 0.05);
        let of_zone = |z: &ShipZone| (z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth);
        let plots = view.neighbours.iter().map(|n| &n.plot).chain([own]).map(|p| (p.origin.0, p.origin.2, p.origin.0 + p.size.0, p.origin.2 + p.size.2));
        let stand: Vec<Rect> = plots.chain(zones(false).map(of_zone)).collect();
        let paths: Vec<Rect> = zones(true).map(of_zone).collect();
        // How far a spot is from it along the ship and round it, below 0 within its length.
        let off = |r: &Rect, x: f32, z: f32| ((r.0 - x).max(x - r.2), (r.1 - z).max(z - r.3));
        let within = |r: &Rect, x: f32, z: f32| {
            let (a, b) = off(r, x, z);
            a < 0.0 && b < 0.0
        };
        let runs_past = |r: &Rect, x: f32, z: f32| {
            let (a, b) = off(r, x, z);
            a.min(b) < 0.0 && (0.01..0.6).contains(&a.max(b))
        };
        let (mut along, mut corners, mut bare) = (0, 0, Vec::new());
        for b in &stand {
            let (long, deep) = ((b.2 - b.0) as usize, (b.3 - b.1) as usize);
            // Never on the line between two pieces.
            let sides = (0..long).flat_map(|n| [(b.0 + 0.47 + n as f32, b.1 - 0.5), (b.0 + 0.47 + n as f32, b.3 + 0.5)]);
            let sides = sides.chain((0..deep).flat_map(|n| [(b.0 - 0.5, b.1 + 0.47 + n as f32), (b.2 + 0.5, b.1 + 0.47 + n as f32)]));
            let round = [(b.0 - 0.5, b.1 - 0.5), (b.2 + 0.5, b.1 - 0.5), (b.0 - 0.5, b.3 + 0.5), (b.2 + 0.5, b.3 + 0.5)];
            for (n, (x, z)) in round.into_iter().chain(sides).enumerate() {
                let by_a_way = paths.iter().any(|w| runs_past(w, x, z));
                if !by_a_way || stand.iter().chain(&paths).any(|r| within(r, x, z)) {
                    continue;
                }
                *if n < 4 { &mut corners } else { &mut along } += 1;
                if laid(Vec3::new(x, 0.0, z)) != 1 {
                    bare.push(format!("({x}, {z}) is laid {} times", laid(Vec3::new(x, 0.0, z))));
                }
            }
        }
        assert!(bare.is_empty(), "{} of {} spots: {}", bare.len(), along + corners, bare[..bare.len().min(12)].join("; "));
        assert!(along > 400 && corners > 4, "only {along} spots along a way and {corners} at a corner");
        let lawns = humanity_ship::lawns::Lawns::load(&data()).expect("data/ship/lawns.ron");
        assert!(lawns.on(VERGE_LOOK).is_some_and(|l| !lawns.lawns[l].blades.is_empty() && !lawns.lawns[l].flowers.is_empty()), "nothing grows on {VERGE_LOOK}");
    }
}
