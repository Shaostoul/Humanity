//! The garden's plant geometry, built off the main thread (2026-09-27).
//!
//! The home garden draws about 3.35 million vertices of plants. Built inside
//! the frame that noticed a change, the first build was about 190 ms and a
//! whole-garden change (a new visual recipe, every tower changing stage at
//! once) rebuilt dozens of machines in one frame: a hitch the player sees
//! as the game freezing. Now the frame only decides WHAT to rebuild
//! (`home_meshes::rebuild_plant_meshes`); a worker thread builds the CPU
//! geometry here, and the frame uploads what is finished a few milliseconds
//! at a time. A machine keeps drawing its old plants until its new ones are
//! uploaded, so nothing blinks out, and what is drawn in the end is exactly
//! what the frame used to build: this is the same code, moved.
//!
//! Pure CPU work with no engine state: everything a machine's plants are
//! built from travels in its [`GroupJob`], so the build is unit tested here.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use glam::{Quat, Vec3};

use crate::assets::GltfCpuMesh;
use crate::engine::fungus_mesh::{self, Growth};
use crate::engine::grow_tower::Helix;
use crate::engine::plant_layout::{bake_copy, plot_draw_cap, plot_plants, PlotRect};
use crate::renderer::model_materials::{picture_levels, Levels, Picture};
use crate::renderer::tree_mesh::{garden_tree_stage, grown_tree, stands_as_a_tree, Detail, GrownTree, PlanetTree};
use humanity_terrain::crop_mesh::{build_crop, CropLook, Detail as CropDetail, Growing, OPEN_GROUND};
use humanity_terrain::plant_mesh::{build_plant, generic_visual, PlantMeshBuilder, PlantVisualRegistry};

/// Where one machine's crops stand.
#[derive(Debug, Clone)]
pub(crate) enum GroupLayout {
    /// An aeroponic tower: one plant per net cup up the helix from `base`.
    Tower { helix: Helix, base: Vec3 },
    /// A bed, tray, rack or field: its plots (`plant_layout::plot_rects`)
    /// in the machine's frame, placed at `pos` turned `yaw_deg`.
    Plots { pos: Vec3, yaw_deg: f32, rects: Vec<PlotRect> },
    /// One tree with a full crown (`stands_as_a_tree`) or one plant built from its parts, its foot at the origin and unturned: for what
    /// draws it many times, or takes its picture. `close`: as it is right before your eyes.
    Alone { close: bool },
}

/// One crop as it is drawn, resolved on the main thread from its
/// `CropInstance` and the plant registry.
#[derive(Debug, Clone)]
pub(crate) struct CropDraw {
    pub def_id: String,
    pub slot: u32,
    /// Growth, 0 to 1, bucketed by stage the way the Garden panel shows it.
    pub t: f32,
    pub wilt: f32,
    pub dead: bool,
    /// Plants the crop's plot holds (`farming::units::plants_in_plot`).
    pub holds: u32,
    /// A tree with a full crown, and a plant built from its parts, is left out of its group's mesh: whoever asks for the group draws it by
    /// itself (`plot_gardens::tree_draws`).
    pub apart: bool,
}

/// Everything one machine's plants are built from.
#[derive(Debug, Clone)]
pub(crate) struct GroupJob {
    /// The crop group key: a tower config id or a grow machine instance id.
    pub key: String,
    /// Signature of all of it; the upload keeps only the newest.
    pub sig: u64,
    pub layout: GroupLayout,
    /// Sorted by slot, then species, as the frame always drew them.
    pub crops: Vec<CropDraw>,
    /// The share of a plot's clumps drawn (2026-11-14): 1 for every machine of your own; a
    /// plot's planned far garden draws a quarter, each clump widened to cover the same ground
    /// (`humanity_ship::gardens::FAR_SHARE`).
    pub cap_share: f32,
}

/// One machine's finished plant geometry, not yet on the GPU.
pub(crate) struct BuiltGroup {
    pub key: String,
    pub sig: u64,
    /// The procedural plants (the type-20 plant material). May be empty.
    pub procedural: PlantMeshBuilder,
    /// Procedural geometry that must not sway (2026-09-27): mushroom crops'
    /// blocks, beds and fruit (`engine::fungus_mesh`), drawn with the rigid
    /// plant material. May be empty.
    pub rigid: PlantMeshBuilder,
    /// One merged mesh per stage model it uses, by model name, sorted.
    pub models: Vec<(String, PlantMeshBuilder)>,
    /// The wood and the twigs of the planet's own trees among them (`PlantVisualDef::planet_tree`), merged, one a species.
    pub trees: Vec<PlanetTree>,
    /// Plants and clumps drawn, and the plants the crops really hold.
    pub drawn: usize,
    pub meant: u64,
    /// [`geometry_checksum`] of its meshes, when the job asked for one.
    pub checksum: Option<u64>,
}

impl BuiltGroup {
    /// Vertices in all of this machine's meshes.
    pub fn vertex_count(&self) -> usize {
        self.procedural.vertices.len()
            + self.rigid.vertices.len()
            + self.models.iter().map(|(_, m)| m.vertices.len()).sum::<usize>()
            + self.trees.iter().flat_map(|t| t.meshes()).map(|m| m.vertices.len()).sum::<usize>()
    }

    /// Tells every leaf how open it stands among its neighbours (renderer/leaf_depth.rs): the plants of this machine, garden or
    /// tree together. Done here on the worker, not in [`build_group`]: a far plot's picture has no use for it.
    pub fn tell_open(&mut self, inside: &crate::renderer::leaves::Inside) {
        crate::renderer::leaf_depth::tell(&mut self.procedural.vertices, &self.procedural.indices, inside);
    }

    /// Cuts what is wide and heavy of it into patches, each of which casts its own shadow (humanity_terrain::patches).
    pub fn cut_into_patches(&mut self) {
        let trees = self.trees.iter_mut().flat_map(|t| std::iter::once(&mut t.wood).chain(t.twigs.iter_mut().map(|(_, m)| m)));
        let all = [&mut self.procedural, &mut self.rigid].into_iter().chain(self.models.iter_mut().map(|(_, m)| m)).chain(trees);
        all.for_each(PlantMeshBuilder::cut_into_patches);
    }

    /// Its meshes for [`geometry_checksum`]: procedural, rigid, then models.
    /// An empty rigid mesh is left out, so a machine with no mushrooms has
    /// the checksum it had before the rigid mesh existed.
    pub fn meshes(&self) -> Vec<&PlantMeshBuilder> {
        std::iter::once(&self.procedural)
            .chain((!self.rigid.vertices.is_empty()).then_some(&self.rigid))
            .chain(self.models.iter().map(|(_, m)| m))
            .chain(self.trees.iter().flat_map(|t| t.meshes()))
            .collect()
    }
}

/// What the worker sends back, in order: a model before the first machine
/// that uses it, every machine, then `Done`.
pub(crate) enum WorkerMsg {
    /// A stage model loaded for the first time: its geometry and its picture
    /// with every smaller copy, for the main thread to make its material and
    /// remember.
    Model { name: String, cpu: Arc<GltfCpuMesh>, texture: Option<Levels> },
    /// A stage model that does not exist (most species have none).
    Missing(String),
    Group(BuiltGroup),
    /// The job finished (or was cancelled) after `worker_ms` of building.
    Done { generation: u64, worker_ms: f64 },
}

/// A job handed to [`spawn`]: the machines to build and what they share.
pub(crate) struct Job {
    pub generation: u64,
    pub groups: Vec<GroupJob>,
    pub visuals: Arc<PlantVisualRegistry>,
    /// Stage models already loaded (the main thread's cache).
    pub models: HashMap<String, Arc<GltfCpuMesh>>,
    /// Stage models known not to exist.
    pub missing: HashSet<String>,
    /// The asset manager's data directory, to load new stage models from.
    pub data_dir: std::path::PathBuf,
    /// Set when a newer job replaces this one: it stops between machines.
    pub cancel: Arc<AtomicBool>,
    /// Checksum every machine's geometry (`HUMANITY_PLANT_CHECKSUM=1`).
    pub checksum: bool,
}

/// Build `job` on a worker thread, sending each finished machine to `tx` as
/// soon as it is built. Falls back to building on the calling thread if a
/// thread cannot be started, so plants are late at worst, never missing.
///
/// Its own thread, not rayon's pool: the particle update borrows that pool
/// from inside the frame, and a garden build parked on it would stall the
/// frame it is meant to keep smooth.
pub(crate) fn spawn(job: Job, tx: mpsc::Sender<WorkerMsg>) {
    let cell = Arc::new(std::sync::Mutex::new(Some((job, tx))));
    let take = |c: &std::sync::Mutex<Option<(Job, mpsc::Sender<WorkerMsg>)>>| c.lock().ok().and_then(|mut g| g.take());
    let theirs = cell.clone();
    let spawned = std::thread::Builder::new().name("plant-pass".into()).spawn(move || {
        if let Some((job, tx)) = take(&theirs) {
            run_job(job, &tx);
        }
    });
    if let Err(e) = spawned {
        log::warn!("[Plants] could not start the plant worker ({e}); building on the frame instead");
        if let Some((job, tx)) = take(&cell) {
            run_job(job, &tx);
        }
    }
}

fn run_job(job: Job, tx: &mpsc::Sender<WorkerMsg>) {
    let t0 = std::time::Instant::now();
    let inside = crate::renderer::leaves::Leaves::read().inside;
    let assets = crate::assets::AssetManager::new(job.data_dir.clone());
    let mut known = job.models;
    let mut missing = job.missing;
    let mut lookup = |name: &str| -> Option<Arc<GltfCpuMesh>> {
        if let Some(m) = known.get(name) {
            return Some(m.clone());
        }
        if missing.contains(name) {
            return None;
        }
        match assets.parse_gltf_mesh_with_texture(&format!("assets/models/plants/{name}/{name}.gltf")) {
            Ok((cpu, texture)) => {
                let cpu = Arc::new(cpu);
                known.insert(name.to_string(), cpu.clone());
                let texture = texture.map(|(rgba, w, h)| picture_levels(Picture { rgba, w, h }));
                let _ = tx.send(WorkerMsg::Model { name: name.to_string(), cpu: cpu.clone(), texture });
                Some(cpu)
            }
            Err(_) => {
                // Not an error: most species have no converted model yet.
                missing.insert(name.to_string());
                let _ = tx.send(WorkerMsg::Missing(name.to_string()));
                None
            }
        }
    };
    for g in &job.groups {
        if job.cancel.load(Ordering::Relaxed) {
            break;
        }
        let mut built = build_group(g, &job.visuals, &mut lookup);
        built.tell_open(&inside);
        if job.checksum {
            built.checksum = Some(geometry_checksum(&built.meshes()));
        }
        built.cut_into_patches();
        if tx.send(WorkerMsg::Group(built)).is_err() {
            return; // the engine is gone
        }
    }
    let _ = tx.send(WorkerMsg::Done { generation: job.generation, worker_ms: t0.elapsed().as_secs_f64() * 1000.0 });
}

/// Tallest a plant in a tower's net cup is drawn, metres: a tree there
/// reads as a dwarf or espalier rather than an orchard tree (v0.862).
const TOWER_PLANT_MAX_M: f32 = 0.6;

/// The uniform scale a stage model takes in a tower's net cup (2026-09-29):
/// no taller than `TOWER_PLANT_MAX_M` and no wider than the species' own
/// spread, never enlarged. Uniform, so the model keeps its proportions.
fn tower_model_scale(height: f32, width: f32, spread: f32) -> f32 {
    let mut k = 1.0_f32;
    if height > TOWER_PLANT_MAX_M {
        k = k.min(TOWER_PLANT_MAX_M / height);
    }
    if spread > 0.0 && width > spread {
        k = k.min(spread / width);
    }
    k
}

/// How far a plant in a tower's net cup leans out from the column, radians
/// from upright (2026-10-03). The cups on a vertical aeroponic tower are set
/// into its wall at an angle, mouth up and out, so what grows in them stands
/// out from the column rather than straight up beside it. The angle is a
/// GAME CHOICE for how it reads at eye height, not a sourced figure.
///
/// 15 degrees, down from a first 30 (2026-10-03, measured on the rig). A
/// living plant only leaves its cup at the cup's angle and then bends
/// upward toward the light, but a stage model is rigid, so the whole plant
/// takes the tip. At 30 the beet sprouts read as falling out of the
/// column and the low seedlings' leaves turned down, away from the ceiling
/// lights, into dark shapes: near-black pixels in the two tower close-ups
/// went from 1,224 and 772 upright to 1,575 and 1,542. At 15 the lean
/// still shows and the seedlings read as two leaves again. The pixel count
/// barely moves (1,609 and 1,842: most of it is the beet sprouts' deep red
/// stems in shade, which tip either way), so the call was made by eye.
const NET_CUP_TILT_RAD: f32 = 15.0 * std::f32::consts::PI / 180.0;

/// The turn a stage model takes in the net cup at helix angle `ang`
/// (2026-09-29 faced it out; 2026-10-03 tipped it): its front (+z) turned to
/// face out from the column, then its up tipped `NET_CUP_TILT_RAD` toward
/// that same outward direction, about the base, which sits in the cup.
fn net_cup_turn(ang: f32) -> Quat {
    let out = Vec3::new(ang.cos(), 0.0, ang.sin());
    // Rotating +Y about (Y x out) moves it toward `out`.
    let tip = Quat::from_axis_angle(Vec3::Y.cross(out).normalize(), NET_CUP_TILT_RAD);
    tip * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - ang)
}

/// A model's (height, width, depth below its origin) as authored, metres:
/// its Y extent, the larger of its X and Z extents, and how far it reaches
/// under y = 0 (a root crop's root).
fn model_dims(m: &GltfCpuMesh) -> (f32, f32, f32) {
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for v in &m.vertices {
        for (k, a) in [0usize, 2].into_iter().enumerate() {
            lo[k] = lo[k].min(v.position[a]);
            hi[k] = hi[k].max(v.position[a]);
        }
    }
    let w = if lo[0].is_finite() { (hi[0] - lo[0]).max(hi[1] - lo[1]) } else { 0.0 };
    let below = m.vertices.iter().map(|v| -v.position[1]).fold(0.0_f32, f32::max);
    (m.authored_height(), w, below)
}

/// The stage model a living crop is drawn with, if its set has one (v0.992,
/// the Quaternius growth stages): the species' set (its own lowercased id,
/// or the `stage_models` entry in data/plants_visual.ron) at the growth
/// quartile, "wheat_4" when ripe. Dead crops keep the procedural wilt.
fn stage_model(
    c: &CropDraw,
    visuals: &PlantVisualRegistry,
    model: &mut dyn FnMut(&str) -> Option<Arc<GltfCpuMesh>>,
) -> Option<(String, Arc<GltfCpuMesh>)> {
    if c.dead {
        return None;
    }
    let name = stage_model_name(&c.def_id, c.t, visuals);
    model(&name).map(|m| (name, m))
}

/// The stage model a living crop `def_id` at growth `t` is drawn with, if that set has one: its
/// set's model at the growth's quartile ("apple_3" from 0.51 to 0.75). The far gardens' pictures
/// read it too (`plot_gardens::picture_look`), so two growths drawn with one model share a picture.
pub(crate) fn stage_model_name(def_id: &str, t: f32, visuals: &PlantVisualRegistry) -> String {
    let q = ((t * 4.0).ceil() as u32).clamp(1, 4);
    format!("{}_{q}", visuals.stage_model_for(def_id))
}

/// Build one machine's plants: the loop the frame used to run inline
/// (v0.862 towers, v0.992 stage models, 2026-09-26 plots), unchanged.
/// `model` looks a stage model up by name ("wheat_3"), None when the set
/// has no model at that name.
pub(crate) fn build_group(
    job: &GroupJob,
    visuals: &PlantVisualRegistry,
    model: &mut dyn FnMut(&str) -> Option<Arc<GltfCpuMesh>>,
) -> BuiltGroup {
    use std::hash::{Hash, Hasher};
    let mut b = PlantMeshBuilder::new();
    let mut rigid = PlantMeshBuilder::new();
    let mut hero: HashMap<String, PlantMeshBuilder> = HashMap::new();
    let (mut drawn, mut meant) = (0usize, 0u64);
    // A tower's stage-model vertices so far (it is budgeted like one plot),
    // and each model's authored size, measured once.
    let mut tower_model_verts = 0usize;
    let mut dims: HashMap<String, (f32, f32, f32)> = HashMap::new();
    // Each tree with a full crown as this group draws it, grown once.
    let mut trees: HashMap<(String, u32, u32), GrownTree> = HashMap::new();
    let detail = match job.layout {
        GroupLayout::Alone { close: true } => Detail::Close,
        _ if job.cap_share < 1.0 => Detail::Plain,
        _ => Detail::Full,
    };
    let mut planet: Vec<PlanetTree> = Vec::new();
    for c in &job.crops {
        // A mushroom crop (2026-09-27) is its substrate and the fruit on it,
        // drawn by `fungus_mesh` into the rigid mesh; never a plant recipe
        // or a stage model, so no model is asked for.
        if let Some(f) = visuals.fungus(&c.def_id) {
            let seed = {
                let mut sh = std::collections::hash_map::DefaultHasher::new();
                job.key.hash(&mut sh);
                c.slot.hash(&mut sh);
                sh.finish()
            };
            let g = Growth { t: c.t, wilt: c.wilt, dead: c.dead };
            let (at, yaw, size, holds) = match &job.layout {
                GroupLayout::Plots { pos, yaw_deg, rects } if !rects.is_empty() => {
                    let rect = rects[c.slot as usize % rects.len()];
                    let yaw = yaw_deg.to_radians();
                    let at = *pos + Quat::from_rotation_y(yaw) * Vec3::new(rect.center[0], rect.floor, rect.center[1]);
                    (at, yaw, rect.size, c.holds)
                }
                GroupLayout::Plots { .. } | GroupLayout::Alone { .. } => continue,
                // A net cup holds one unit, at the cup.
                GroupLayout::Tower { helix, base } => {
                    // In its cup, turned so its front (+z) faces out from the column.
                    (*base + helix.cup(c.slot), std::f32::consts::FRAC_PI_2 - helix.angle(c.slot), fungus_mesh::unit_footprint(f), 1)
                }
            };
            let d = fungus_mesh::build_plot(
                &mut rigid,
                f,
                at,
                yaw,
                size,
                holds,
                g,
                seed,
                visuals.plot_visual_cap,
                visuals.plot_vertex_budget,
            );
            drawn += d.units as usize;
            meant += u64::from(holds);
            continue;
        }
        // A bed's crop with a look of its own is built from its parts (2026-12-25, `crop_mesh`), never from a
        // general recipe or a stage model, so no model is asked for.
        if let Some(look) = visuals.crop(&c.def_id) {
            if c.apart {
                continue;
            }
            let (one, held) = stand_crop(&mut b, look, c, job, visuals);
            drawn += one;
            meant += held;
            continue;
        }
        // v0.903 (operator: "the potato garden is just a plain slab of
        // brown"): only 10 of ~134 crops had visual recipes, and every crop
        // WITHOUT one silently skipped mesh generation, leaving bare beds
        // and empty tower net cups. Unrecipe'd crops get a generic leafy
        // plant (deterministically varied per species) so every garden
        // visibly GROWS; hand-authored recipes in data/plants_visual.ron
        // still win when present.
        let generic;
        let vis = match visuals.get(&c.def_id) {
            Some(v) => v,
            None => {
                generic = generic_visual(&c.def_id);
                &generic
            }
        };
        let seed = slot_seed(&job.key, c.slot);
        // A tree with a full crown, wherever it stands in the ground; a dead one is its bare recipe.
        let grown = stands_as_a_tree(vis) && !c.dead && !matches!(job.layout, GroupLayout::Tower { .. });
        if grown && c.apart {
            continue;
        }
        let stage = garden_tree_stage(c.t);
        let tree: Option<&GrownTree> = if grown {
            match trees.entry((c.def_id.clone(), stage, c.wilt.to_bits())) {
                Entry::Occupied(had) => Some(&*had.into_mut()),
                Entry::Vacant(place) => grown_tree(&c.def_id, vis, stage, c.wilt, detail).map(|tree| &*place.insert(tree)),
            }
        } else {
            None
        };
        match &job.layout {
            GroupLayout::Alone { .. } => {
                let Some(tree) = tree else { continue };
                stand_tree(&mut b, &mut planet, tree, Vec3::ZERO, Quat::IDENTITY, 1.0, 1.0);
                drawn += 1;
                meant += 1;
            }
            GroupLayout::Tower { helix, base } => {
                // In its cup up the column, facing outward.
                let ang = helix.angle(c.slot);
                let out = [ang.cos(), 0.0, ang.sin()];
                let pos = (*base + helix.cup(c.slot)).to_array();
                // Tower plants render at reduced scale so a tree in a net cup
                // reads as a dwarf/espalier rather than a full orchard tree.
                let mut vis_scaled = vis.clone();
                if vis_scaled.height_m > TOWER_PLANT_MAX_M {
                    let k = TOWER_PLANT_MAX_M / vis_scaled.height_m;
                    vis_scaled.height_m *= k;
                    vis_scaled.spread_m *= k;
                    vis_scaled.stem_radius *= k;
                }
                // The real stage model in the net cup too (2026-09-29). The
                // v0.992 gate kept towers procedural because a full-size
                // pumpkin vine in a net cup would be silly; the model is now
                // scaled uniformly to the same dwarf height and to the
                // species' spread, turned to face out and tipped out the way
                // its cup holds it (`net_cup_turn`). It grows out of the cup
                // (2026-12-22, when the cups were drawn: it had stood a third
                // of its width further out, over nothing). A tower is budgeted like one plot
                // (`plot_vertex_budget`): past it, the procedural plant. So is
                // a model that reaches well under its origin: a root crop's
                // root would hang out of the cup.
                let budget = visuals.plot_vertex_budget as usize;
                let hit = stage_model(c, visuals, model).filter(|(name, m)| {
                    let (h, _, below) = *dims.entry(name.clone()).or_insert_with(|| model_dims(m));
                    below <= 0.1 * h && (budget == 0 || tower_model_verts + m.vertices.len() <= budget)
                });
                if let Some((name, cpu)) = hit {
                    let (h, w, _) = dims[&name];
                    let k = tower_model_scale(h, w, vis_scaled.spread_m);
                    let at = Vec3::from(pos);
                    let mesh = hero.entry(name).or_insert_with(PlantMeshBuilder::new);
                    bake_copy(&mut mesh.vertices, &mut mesh.indices, &cpu.vertices, &cpu.indices, at, net_cup_turn(ang), k, k);
                    tower_model_verts += cpu.vertices.len();
                } else {
                    build_plant(&mut b, &vis_scaled, pos, out, c.t, c.wilt, seed);
                }
                drawn += 1;
                meant += 1;
            }
            GroupLayout::Plots { pos, yaw_deg, rects } => {
                if rects.is_empty() {
                    continue;
                }
                // A slot past the medium's plots (more crops than plots)
                // shares a plot rather than standing outside the machine.
                let rect = rects[c.slot as usize % rects.len()];
                let turn = Quat::from_rotation_y(yaw_deg.to_radians());
                // Hero crop models (v0.992): the real 3D model at the stage
                // quartile instead of the procedural recipe (`stage_model`).
                let hit = if tree.is_some() { None } else { stage_model(c, visuals, model) };
                // One plant's vertices at this stage, for the plot's vertex
                // budget: the model's, or one procedural plant built to count.
                let per_plant = match (&hit, tree) {
                    (Some((_, cpu)), _) => cpu.vertices.len(),
                    (None, Some(tree)) => tree.vertex_count(),
                    (None, None) => {
                        let mut probe = PlantMeshBuilder::new();
                        build_plant(&mut probe, vis, [0.0; 3], [0.7, 0.0, 0.7], c.t, c.wilt, seed);
                        probe.vertices.len()
                    }
                };
                let layout = plot_plants(rect.size, c.holds, clumps(visuals, job, c.holds, per_plant), seed);
                // A clump is its plants' floor wide at one plant's height.
                let mut vis_clump = vis.clone();
                vis_clump.spread_m *= layout.widen;
                for (k, spot) in layout.spots.iter().enumerate() {
                    let local = Vec3::new(rect.center[0] + spot[0], rect.floor, rect.center[1] + spot[1]);
                    let at = *pos + turn * local;
                    let plant_seed = spot_seed(seed, k);
                    if let Some((name, cpu)) = &hit {
                        // Deterministic per-plant turn and a few percent of
                        // height either way, so a stand is not a lattice of
                        // clones; a rebuild never changes either.
                        let (yaw, tall) = model_turn(plant_seed);
                        let mesh = hero.entry(name.clone()).or_insert_with(PlantMeshBuilder::new);
                        bake_copy(&mut mesh.vertices, &mut mesh.indices, &cpu.vertices, &cpu.indices, at, Quat::from_rotation_y(yaw), layout.widen, tall);
                    } else if let Some(tree) = tree {
                        // Turned and heightened as a stage model is, so that its picture and the tree drawn by
                        // itself stand as it does (`plot_gardens::far_placement`).
                        let (yaw, tall) = model_turn(plant_seed);
                        stand_tree(&mut b, &mut planet, tree, at, Quat::from_rotation_y(yaw), layout.widen, tall);
                    } else {
                        build_plant(&mut b, &vis_clump, at.to_array(), [0.7, 0.0, 0.7], c.t, c.wilt, plant_seed);
                    }
                    drawn += 1;
                }
                meant += u64::from(c.holds);
            }
        }
    }
    let mut models: Vec<(String, PlantMeshBuilder)> =
        hero.into_iter().filter(|(_, m)| !m.vertices.is_empty()).collect();
    models.sort_by(|x, y| x.0.cmp(&y.0));
    BuiltGroup { key: job.key.clone(), sig: job.sig, procedural: b, rigid, models, trees: planet, drawn, meant, checksum: None }
}

/// The most plants or clumps a plot of `holds` plants of `per_plant` corners is drawn with (`plot_draw_cap`); a garden
/// farther off has fewer over the same plot (`GroupJob::cap_share`).
fn clumps(visuals: &PlantVisualRegistry, job: &GroupJob, holds: u32, per_plant: usize) -> u32 {
    let cap = plot_draw_cap(visuals.plot_visual_cap, visuals.plot_vertex_budget, per_plant);
    if job.cap_share >= 1.0 {
        return cap;
    }
    // 0 is no cap: the plants it holds.
    let full = if cap == 0 { holds } else { cap.min(holds) };
    ((full as f32 * job.cap_share.max(0.0)).round() as u32).max(1)
}

/// How wide a crop built from its parts may be in a tower's net cup, metres: wider, it is drawn smaller, as one too
/// tall is (`TOWER_PLANT_MAX_M`). A game choice: the cups stand 6 cm apart up the helix, so their leaves mingle.
const TOWER_CROP_WIDE_M: f32 = 0.45;
/// What a runner has to lie on in a net cup: it curls up close to its stem.
const CUP_SOIL: ([f32; 2], [f32; 2]) = ([-0.12; 2], [0.12; 2]);

/// Crop `c` built from its parts, each plant its own, into `b`: every one its plot holds, or as many as the budget
/// allows, broader; or the one in its net cup. How many were drawn, and how many it holds.
fn stand_crop(b: &mut PlantMeshBuilder, look: &CropLook, c: &CropDraw, job: &GroupJob, visuals: &PlantVisualRegistry) -> (usize, u64) {
    let seed = slot_seed(&job.key, c.slot);
    let detail = match job.layout {
        GroupLayout::Alone { close: true } => CropDetail::Close,
        _ if job.cap_share < 1.0 => CropDetail::Plain,
        _ => CropDetail::Whole,
    };
    let mut growing = Growing { t: c.t, wilt: c.wilt, detail, soil: OPEN_GROUND };
    let mut one = PlantMeshBuilder::new();
    build_crop(&mut one, look, growing, seed);
    match &job.layout {
        GroupLayout::Alone { .. } => {
            bake_copy(&mut b.vertices, &mut b.indices, &one.vertices, &one.indices, Vec3::ZERO, Quat::IDENTITY, 1.0, 1.0);
            (1, 1)
        }
        GroupLayout::Tower { helix, base } => {
            growing.soil = CUP_SOIL;
            // A tower is budgeted like one plot.
            let budget = visuals.plot_vertex_budget as usize;
            if budget > 0 && one.vertices.len() * job.crops.len() > budget {
                growing.detail = CropDetail::Plain;
            }
            one = PlantMeshBuilder::new();
            build_crop(&mut one, look, growing, seed);
            let (lo, hi) = one.vertices.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), v| (lo.min(v.position.into()), hi.max(v.position.into())));
            let k = tower_model_scale(hi.y, (hi.x - lo.x).max(hi.z - lo.z), TOWER_CROP_WIDE_M);
            bake_copy(&mut b.vertices, &mut b.indices, &one.vertices, &one.indices, *base + helix.cup(c.slot), net_cup_turn(helix.angle(c.slot)), k, k);
            (1, 1)
        }
        GroupLayout::Plots { rects, .. } if rects.is_empty() => (0, 0),
        GroupLayout::Plots { pos, yaw_deg, rects } => {
            let rect = rects[c.slot as usize % rects.len()];
            let turn = Quat::from_rotation_y(yaw_deg.to_radians());
            let layout = plot_plants(rect.size, c.holds, clumps(visuals, job, c.holds, one.vertices.len()), seed);
            for (k, spot) in layout.spots.iter().enumerate() {
                let local = Vec3::new(rect.center[0] + spot[0], rect.floor, rect.center[1] + spot[1]);
                // The plot's edges from where this one stands, as it is before it is drawn broader.
                let edge = |side: f32| -> [f32; 2] { std::array::from_fn(|i| (side * rect.size[i] * 0.5 - spot[i]) / layout.widen) };
                growing.soil = (edge(-1.0), edge(1.0));
                one = PlantMeshBuilder::new();
                build_crop(&mut one, look, growing, spot_seed(seed, k));
                bake_copy(&mut b.vertices, &mut b.indices, &one.vertices, &one.indices, *pos + turn * local, turn, layout.widen, 1.0);
            }
            (layout.spots.len(), u64::from(c.holds))
        }
    }
}

/// `tree` at `at`, turned and drawn out across and up: what of it is in packed colours into `packed`, the wood and the twigs of one of
/// the planet's with those of its species in `planet`.
fn stand_tree(packed: &mut PlantMeshBuilder, planet: &mut Vec<PlanetTree>, tree: &GrownTree, at: Vec3, turn: Quat, widen: f32, tall: f32) {
    let copy = |to: &mut PlantMeshBuilder, from: &PlantMeshBuilder| bake_copy(&mut to.vertices, &mut to.indices, &from.vertices, &from.indices, at, turn, widen, tall);
    copy(packed, &tree.packed);
    let Some(one) = &tree.planet else { return };
    let all = match planet.iter().position(|p| p.species.id == one.species.id) {
        Some(n) => &mut planet[n],
        None => {
            planet.push(PlanetTree { species: one.species, wood: PlantMeshBuilder::new(), twigs: Vec::new() });
            planet.last_mut().expect("just pushed")
        }
    };
    copy(&mut all.wood, &one.wood);
    for (layer, twigs) in &one.twigs {
        match all.twigs.iter_mut().find(|(l, _)| l == layer) {
            Some((_, to)) => copy(to, twigs),
            None => {
                let mut to = PlantMeshBuilder::new();
                copy(&mut to, twigs);
                all.twigs.push((*layer, to));
            }
        }
    }
}

/// The seed of slot `slot` of job `job_key`: every plant of that plot draws from it (its spots,
/// `plot_plants`; each spot's shape or turn, `spot_seed`). The far gardens' pictures read it too
/// (`plot_gardens::draw_impostors`), so a picture of a stage model stands where, turned as, its
/// far mesh stood.
pub(crate) fn slot_seed(job_key: &str, slot: u32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut sh = std::collections::hash_map::DefaultHasher::new();
    job_key.hash(&mut sh);
    slot.hash(&mut sh);
    sh.finish()
}

/// The seed of spot `k` of a slot (`plot_plants`' order).
pub(crate) fn spot_seed(slot_seed: u64, k: usize) -> u64 {
    slot_seed ^ (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// A stage model copy's turn about +Y (radians) and its height factor, from its spot's seed.
pub(crate) fn model_turn(spot_seed: u64) -> (f32, f32) {
    let yaw = (spot_seed % 3600) as f32 * (std::f32::consts::TAU / 3600.0);
    let tall = 0.93 + ((spot_seed >> 24) % 15) as f32 * 0.01;
    (yaw, tall)
}

/// An order-free checksum of a machine's geometry (the bits of every vertex
/// position, normal and uv, and every index), for proving a change to the
/// plant pass draws exactly what it drew before. Only computed when
/// `HUMANITY_PLANT_CHECKSUM=1` is set: it reads every byte.
pub(crate) fn geometry_checksum(meshes: &[&PlantMeshBuilder]) -> u64 {
    let mut total = 0u64;
    for m in meshes {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        let mut mix = |w: u32| {
            h ^= u64::from(w);
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        };
        for v in &m.vertices {
            for f in v.position.iter().chain(v.normal.iter()).chain(v.uv.iter()) {
                mix(f.to_bits());
            }
        }
        for &i in &m.indices {
            mix(i);
        }
        total = total.wrapping_add(h);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::plant_layout::plot_rects;
    use humanity_core::vertex::Vertex;

    fn visuals() -> PlantVisualRegistry {
        PlantVisualRegistry { plot_visual_cap: 128, plot_vertex_budget: 65_536, ..PlantVisualRegistry::default() }
    }

    fn crop(def_id: &str, slot: u32, t: f32, holds: u32) -> CropDraw {
        CropDraw { def_id: def_id.to_string(), slot, t, wilt: 0.0, dead: false, holds, apart: false }
    }

    /// A TREE WITH A FULL CROWN STANDS IN THE GROUND (2026-12-25): its group draws it, once grown however many of it
    /// stand, and asks for no stage model; the same tree by itself (`Alone`) has as many corners, its foot at the
    /// origin; a far garden's is the plain one; and a crop marked `apart` leaves its own trees out and nothing else.
    #[test]
    fn plant_pass_draws_trees_with_full_crowns() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/plants_visual.ron")).expect("plants_visual.ron");
        let vis = PlantVisualRegistry::from_ron(&text).expect("plants_visual.ron parses");
        let rect = |x: f32| PlotRect { center: [x, 0.0], size: [1.0, 1.0], floor: 0.5 };
        let job = |apart: bool, cap_share: f32| GroupJob {
            key: "trees".into(),
            sig: 1,
            layout: GroupLayout::Plots { pos: Vec3::ZERO, yaw_deg: 0.0, rects: vec![rect(0.0), rect(9.0), rect(18.0)] },
            crops: vec![CropDraw { apart, ..crop("apple", 0, 0.9, 1) }, CropDraw { apart, ..crop("apple", 1, 0.8, 1) }, CropDraw { apart, ..crop("wheat", 2, 0.9, 1) }],
            cap_share,
        };
        let build = |job: &GroupJob| {
            let mut asked = Vec::new();
            let got = build_group(job, &vis, &mut |name| {
                asked.push(name.to_string());
                None
            });
            assert_eq!(asked, if matches!(job.layout, GroupLayout::Alone { .. }) { vec![] } else { vec!["wheat_4".to_string()] }, "only the wheat has a stage model to ask for");
            got.procedural
        };
        let [alone, close] = [false, true].map(|close| build(&GroupJob { key: "one".into(), sig: 1, layout: GroupLayout::Alone { close }, crops: vec![crop("apple", 0, 0.9, 1)], cap_share: 1.0 }));
        assert!((2..5).contains(&(close.indices.len() / alone.indices.len())), "right before your eyes it has {} triangles, {} a few steps off", close.indices.len() / 3, alone.indices.len() / 3);
        let (whole, apart, far) = (build(&job(false, 1.0)), build(&job(true, 1.0)), build(&job(false, 0.25)));
        assert!(!apart.vertices.is_empty() && apart.vertices.iter().all(|v| v.position[0] > 15.0), "apart from its trees the wheat stands alone");
        assert_eq!(whole.vertices.len(), apart.vertices.len() + 2 * alone.vertices.len(), "two apple trees and the wheat");
        assert!(far.vertices.len() * 2 < whole.vertices.len(), "a far garden's trees are plain ones: {} of {}", far.vertices.len(), whole.vertices.len());
        let foot = |m: &PlantMeshBuilder| m.vertices.iter().filter(|v| v.position[0] < 15.0).map(|v| v.position[1]).fold(f32::MAX, f32::min);
        assert!((foot(&whole) - foot(&alone) - 0.5).abs() < 0.05, "the trees stand on the ground at 0.5 m: {} against {}", foot(&whole), foot(&alone));
    }

    /// THE LEAVES LOW IN THE MIDDLE OF A FULL BED ARE DARKER THAN ITS TOP ONES once they are told how open they stand; each keeps
    /// the way it looks and its place. (At its rim the light comes in from the side: the whole bed's lowest third has 0.62 of the
    /// light, its top 0.72.)
    #[test]
    fn plant_pass_tells_a_beds_leaves_how_open_they_stand() {
        let job = GroupJob {
            key: "bed".into(),
            sig: 1,
            layout: GroupLayout::Plots { pos: Vec3::ZERO, yaw_deg: 0.0, rects: vec![PlotRect { center: [0.0, 0.0], size: [1.2, 1.2], floor: 0.0 }] },
            crops: vec![crop("kale", 0, 0.9, 36)],
            cap_share: 1.0,
        };
        let mut built = build_group(&job, &visuals(), &mut |_| None);
        let before = built.procedural.vertices.clone();
        built.tell_open(&crate::renderer::leaves::Leaves::read().inside);
        let after = &built.procedural.vertices;
        let high = before.iter().map(|v| v.position[1]).fold(0.0, f32::max);
        let mut light = [(0.0f32, 0.0f32); 2];
        for (b, a) in before.iter().zip(after) {
            assert_eq!((b.position, b.uv), (a.position, a.uv));
            let (was, is) = (b.direction(), a.direction());
            assert!(was.dot(is) > 0.9999, "a leaf that looked {was} looks {is}");
            // Open to above, in front of the corner.
            let open = a.leaf_open()[0];
            let part = (b.position[1] / high * 3.0) as usize;
            let middle = Vec3::new(b.position[0], 0.0, b.position[2]).length() < 0.35;
            if middle && part != 1 {
                let l = &mut light[usize::from(part > 1)];
                *l = (l.0 + open, l.1 + 1.0);
            }
        }
        let [low, top] = light.map(|(sum, n)| sum / n);
        assert!(low < 0.85 * top, "the lowest third in the middle of a bed has {low} of the light, its top {top}");
    }

    fn tower(n: u32) -> GroupJob {
        GroupJob {
            key: "ntower_0".into(),
            sig: 7,
            layout: GroupLayout::Tower {
                helix: Helix { slots: 50, turns: 3.0, height_m: 1.8, radius_m: 0.15, cup_r: 0.038, reservoir_r: 0.2 },
                base: Vec3::new(1.0, 0.0, 2.0),
            },
            crops: (0..n).map(|s| crop("kale", s, 0.5, 1)).collect(),
            cap_share: 1.0,
        }
    }

    /// A 2 x 1 m bed of two plots at x 4, z 6, turned 90 degrees: potatoes
    /// half grown in plot 0, `model_crop` ripe in plot 1.
    fn bed(model_crop: &str) -> GroupJob {
        GroupJob {
            key: "potato_bed_0".into(),
            sig: 9,
            layout: GroupLayout::Plots {
                pos: Vec3::new(4.0, 0.0, 6.0),
                yaw_deg: 90.0,
                rects: plot_rects((2.0, 0.4, 1.0), 2, false),
            },
            crops: vec![crop("potato", 0, 0.5, 4), crop(model_crop, 1, 1.0, 6)],
            cap_share: 1.0,
        }
    }

    /// THE BEDS' CROPS ARE DRAWN ONE BY ONE FROM THEIR PARTS (2026-12-25): every crop of `crops` in data/plants_visual.ron is a plant
    /// of data/plants.csv with no other look, or a wild or garden flower that only the lawns have; a plant of the beds asks for no stage model; and full grown, a square metre of it is drawn with every plant
    /// that stands there (flax, hundreds of them, with as many as `plot_visual_cap` says; peas, carrots and radishes, which stand close,
    /// with as many as `plot_vertex_budget` allows, two in five of them or more), within that budget. Every one of them stands on the
    /// bed's top. A far garden's costs less than half. A tower holds one a cup, and full of ripe ones costs at most two plots.
    /// Seen red 2026-12-25 with the corners of a plant not counted: "potato: a tower of 50 is 169500 corners".
    #[test]
    fn the_beds_crops_are_drawn_one_by_one() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let vis = PlantVisualRegistry::from_ron(&std::fs::read_to_string(root.join("data/plants_visual.ron")).expect("plants_visual.ron")).expect("it parses");
        let plants = humanity_systems::farming::PlantRegistry::from_csv(&std::fs::read(root.join("data/plants.csv")).expect("plants.csv")).expect("it parses");
        let budget = vis.plot_vertex_budget as usize;
        let lawns = humanity_ship::lawns::Lawns::load(&root.join("data")).expect("data/ship/lawns.ron");
        for id in vis.crops.keys() {
            let Some(def) = plants.get(id) else {
                assert!(lawns.plants().contains(id.as_str()), "{id} is no plant of data/plants.csv, and none that grows in a lawn or a border (data/ship/lawns.ron)");
                continue;
            };
            assert!(vis.get(id).is_none() && vis.fungus(id).is_none() && !vis.stage_models.contains_key(id), "{id} has another look, which is never drawn");
            let holds = def.area_per_plant_m2.map_or(1, |m2| ((1.0 / m2) as u32).max(1));
            let job = |cap_share: f32| GroupJob {
                key: id.clone(),
                sig: 1,
                layout: GroupLayout::Plots { pos: Vec3::new(3.0, 0.0, 5.0), yaw_deg: 90.0, rects: vec![PlotRect { center: [0.5, 0.0], size: [1.0, 1.0], floor: 0.4 }] },
                crops: vec![crop(id, 0, 1.0, holds)],
                cap_share,
            };
            let build = |job: &GroupJob| build_group(job, &vis, &mut |name| panic!("{id} asks for the stage model {name}"));
            let (near, far) = (build(&job(1.0)), build(&job(0.25)));
            let most = holds.min(vis.plot_visual_cap) as usize;
            assert!(near.drawn <= most && near.drawn * 5 >= most * 2 && near.meant == u64::from(holds), "{id}: {} of {holds} drawn", near.drawn);
            let corners = near.procedural.vertices.len();
            // A fruit is a corner or two more or less than another.
            assert!(corners <= budget + budget / 50, "{id}: a plot of {holds} is {corners} corners");
            assert!(holds == 1 || far.procedural.vertices.len() * 2 < corners, "{id}: {} corners far off, {corners} near", far.procedural.vertices.len());
            // The plot, half a metre along a bed turned a quarter: x 2.5 to 3.5, z 4 to 5. Leaves hang over its edges, a banana's
            // and a palm's far over.
            let over = if ["banana", "palm"].contains(&id.as_str()) { 1.6 } else { 0.9 };
            for v in &near.procedural.vertices {
                let [x, y, z] = v.position;
                let on = (2.5..3.5).contains(&x) && (4.0..5.0).contains(&z);
                assert!(!on || y > 0.35, "{id} goes into the bed at {x} {y} {z}");
                assert!((2.5 - over..=3.5 + over).contains(&x) && (4.0 - over..=5.0 + over).contains(&z), "{id} is off its plot: {x} {z}");
            }
            let cups = GroupJob { crops: (0..50).map(|s| crop(id, s, 1.0, 1)).collect(), ..tower(0) };
            let got = build(&cups);
            assert_eq!((got.drawn, got.meant), (50, 50), "{id}");
            let corners = got.procedural.vertices.len();
            assert!(corners <= 2 * budget, "{id}: a tower of 50 is {corners} corners");
        }
    }

    /// A little stand-in stage model: one triangle, 1 m tall.
    fn tiny_model() -> Arc<GltfCpuMesh> {
        let v = |p: [f32; 3]| Vertex { position: p, normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] };
        Arc::new(GltfCpuMesh {
            vertices: vec![v([0.0, 0.0, 0.0]), v([0.1, 0.0, 0.0]), v([0.0, 1.0, 0.0])],
            indices: vec![0, 1, 2],
        })
    }

    fn checksum_of(g: &BuiltGroup) -> u64 {
        geometry_checksum(&g.meshes())
    }

    /// A tower draws one plant per crop (one per net cup), all procedural.
    #[test]
    fn plant_pass_tower_draws_a_plant_per_cup() {
        let got = build_group(&tower(12), &visuals(), &mut |_| None);
        assert_eq!((got.drawn, got.meant), (12, 12));
        assert!(got.models.is_empty());
        assert!(!got.procedural.vertices.is_empty());
        assert_eq!(got.procedural.indices.len() % 3, 0);
        assert!(got.procedural.indices.iter().all(|&i| (i as usize) < got.procedural.vertices.len()));
    }

    /// A TOWER'S NET CUPS HOLD THE REAL STAGE MODEL (2026-09-29), scaled
    /// uniformly to the dwarf height (a 1 m model comes out 0.6 m), standing
    /// in its cup and tipped out like it (2026-10-03, 2026-12-22); past
    /// the tower's vertex budget the rest are procedural, every cup still
    /// drawn. Red checks, run: skipping the scale (k = 1) fails the height
    /// assertion; passing the bare yaw (no tip) fails the lean assertion.
    #[test]
    fn plant_pass_tower_cups_hold_scaled_stage_models_within_budget() {
        let job = tower(12);
        let got = build_group(&job, &visuals(), &mut |name| (name == "kale_2").then(tiny_model));
        assert_eq!((got.drawn, got.meant), (12, 12));
        assert_eq!(got.models.len(), 1);
        let verts = &got.models[0].1.vertices;
        assert_eq!(verts.len(), 12 * 3, "one baked copy per cup");
        assert!(got.procedural.vertices.is_empty(), "no procedural plant while the budget holds");
        for (slot, copy) in verts.chunks(3).enumerate() {
            let (lo, hi) = copy.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.position[1]), b.max(v.position[1])));
            assert!(hi - lo <= TOWER_PLANT_MAX_M + 1e-4, "a copy is {} m tall", hi - lo);
            let GroupLayout::Tower { helix, base: foot } = &job.layout else { unreachable!() };
            let cup = *foot + helix.cup(slot as u32);
            assert!(Vec3::from(copy[0].position).distance(cup) < 1e-4, "the plant of cup {slot} stands in it: {:?}, not {cup}", copy[0].position);
            // Tipped out like a net cup (2026-10-03): the model's top (its
            // third vertex, 1 m up as authored, 0.6 m once scaled) leans
            // away from the column by the cup's tilt, about its base.
            let base = Vec3::from(copy[0].position);
            let out = Vec3::new(base.x - 1.0, 0.0, base.z - 2.0).normalize();
            let rise = Vec3::from(copy[2].position) - base;
            let (s, c) = NET_CUP_TILT_RAD.sin_cos();
            assert!((rise.dot(out) - TOWER_PLANT_MAX_M * s).abs() < 1e-4, "the plant leans out {} m", rise.dot(out));
            assert!((rise.y - TOWER_PLANT_MAX_M * c).abs() < 1e-4, "the plant rises {} m", rise.y);
        }
        // A budget of five copies: five models, seven procedural plants.
        let small = PlantVisualRegistry { plot_vertex_budget: 15, ..visuals() };
        let got = build_group(&job, &small, &mut |name| (name == "kale_2").then(tiny_model));
        assert_eq!(got.models[0].1.vertices.len(), 5 * 3);
        assert!(!got.procedural.vertices.is_empty());
        assert_eq!(got.drawn, 12);
        // Wider than the species' spread: narrowed to fit, never enlarged.
        assert!((tower_model_scale(0.3, 2.0, 0.5) - 0.25).abs() < 1e-6);
        assert_eq!(tower_model_scale(0.3, 0.2, 0.5), 1.0);
        // A root crop's model, reaching half its height under the origin,
        // stays procedural in a tower.
        let root = Arc::new(GltfCpuMesh { vertices: tiny_model().vertices.iter().map(|v| Vertex { position: [v.position[0], v.position[1] - 0.5, v.position[2]], ..*v }).collect(), indices: vec![0, 1, 2] });
        let got = build_group(&job, &visuals(), &mut |name| (name == "kale_2").then(|| root.clone()));
        assert!(got.models.is_empty() && got.drawn == 12);
    }

    /// A bed plot draws every plant it holds; a species with a stage model
    /// bakes that model once per plant into its own merged mesh, named for
    /// the model at the growth quartile ("wheat_4" when ripe), and a species
    /// without one draws from its recipe.
    #[test]
    fn plant_pass_plots_draw_what_they_hold_and_bake_stage_models() {
        let mut asked = Vec::new();
        let got = build_group(&bed("wheat"), &visuals(), &mut |name| {
            asked.push(name.to_string());
            (name == "wheat_4").then(tiny_model)
        });
        assert_eq!(asked, vec!["potato_2".to_string(), "wheat_4".to_string()]);
        assert_eq!((got.drawn, got.meant), (4 + 6, 4 + 6));
        assert_eq!(got.models.len(), 1);
        assert_eq!(got.models[0].0, "wheat_4");
        assert_eq!(got.models[0].1.vertices.len(), 6 * 3, "six baked copies of the three-vertex model");
        assert!(!got.procedural.vertices.is_empty(), "the potato plot is drawn from its recipe");
        // Every baked plant stands on the bed's top, inside its footprint
        // (2 x 1 m turned 90 degrees about x 4, z 6: x 3.5..4.5, z 5..7).
        for v in &got.models[0].1.vertices {
            let [x, y, z] = v.position;
            assert!((3.4..=4.6).contains(&x) && (4.9..=7.1).contains(&z), "outside the bed: {x} {z}");
            assert!(y >= 0.4 - 1e-4, "below the bed top: {y}");
        }
    }

    /// A mushroom rack's crops are drawn into the rigid mesh (2026-09-27):
    /// no procedural plant, no stage model asked for, one unit per block or
    /// square foot of bed its shelf holds, and all of it on the rack's shelves
    /// inside its tent (1.3 x 0.7 m round the rack at x 2, z 53).
    ///
    /// Seen red on 2026-09-27 by skipping the fungus branch (`.filter(|_|
    /// false)` on the lookup): the crops asked for the "oyster_mushroom_2",
    /// "oyster_mushroom_4", "shiitake_4" and "button_mushroom_4" stage models,
    /// the way they did before `fungus_mesh`.
    #[test]
    fn plant_pass_mushroom_crops_draw_rigid_substrate_and_ask_for_no_model() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let text = std::fs::read_to_string(root.join("data/plants_visual.ron")).expect("plants_visual.ron");
        let vis = PlantVisualRegistry::from_ron(&text).expect("plants_visual.ron parses");
        let rack = GroupJob {
            key: "mush_0".into(),
            sig: 5,
            layout: GroupLayout::Plots {
                pos: Vec3::new(2.0, 0.0, 53.0),
                yaw_deg: 0.0,
                rects: plot_rects((1.2, 1.8, 0.6), 5, true),
            },
            crops: vec![
                crop("oyster_mushroom", 0, 0.4, 2),
                crop("oyster_mushroom", 1, 1.0, 2),
                crop("shiitake", 2, 1.0, 2),
                crop("button_mushroom", 3, 1.0, 7),
            ],
            cap_share: 1.0,
        };
        let mut asked = Vec::new();
        let got = build_group(&rack, &vis, &mut |name| {
            asked.push(name.to_string());
            None
        });
        assert!(asked.is_empty(), "a mushroom crop asked for stage models: {asked:?}");
        assert!(got.procedural.vertices.is_empty(), "a mushroom crop drew a plant recipe");
        assert!(!got.rigid.vertices.is_empty(), "nothing drawn into the rigid mesh");
        assert_eq!((got.drawn, got.meant), (2 + 2 + 2 + 7, 2 + 2 + 2 + 7));
        assert_eq!(got.rigid.indices.len() % 3, 0);
        assert!(got.rigid.indices.iter().all(|&i| (i as usize) < got.rigid.vertices.len()));
        let shelves = plot_rects((1.2, 1.8, 0.6), 5, true);
        let (bottom, top) = (shelves[0].floor, shelves[4].floor);
        for v in &got.rigid.vertices {
            let [x, y, z] = v.position;
            assert!((1.35..=2.65).contains(&x) && (52.65..=53.35).contains(&z), "outside the tent: {x} {z}");
            assert!((bottom - 1e-4..=top).contains(&y), "off the shelves the crops stand on: {y}");
        }
    }

    /// The same job builds the same geometry, bit for bit, and a change that
    /// moves a plant changes the checksum.
    #[test]
    fn plant_pass_build_is_deterministic() {
        let lookup = |name: &str| (name == "wheat_4").then(tiny_model);
        let a = build_group(&bed("wheat"), &visuals(), &mut { lookup });
        let b = build_group(&bed("wheat"), &visuals(), &mut { lookup });
        assert_eq!(checksum_of(&a), checksum_of(&b));
        let mut moved = bed("wheat");
        moved.crops[0].slot = 1;
        let c = build_group(&moved, &visuals(), &mut { lookup });
        assert_ne!(checksum_of(&a), checksum_of(&c));
    }

    /// The worker sends every machine and then Done; a stage model that is
    /// not on disk is reported missing once and its plants fall back to the
    /// recipe; a job cancelled before it starts sends no machine.
    #[test]
    fn plant_pass_worker_sends_every_machine_then_done() {
        let empty = std::env::temp_dir().join(format!("plant_pass_test_{}", std::process::id()));
        let job = |generation: u64, cancelled: bool| Job {
            generation,
            groups: vec![tower(3), bed("wheat")],
            visuals: Arc::new(visuals()),
            models: HashMap::new(),
            missing: HashSet::new(),
            data_dir: empty.clone(),
            cancel: Arc::new(AtomicBool::new(cancelled)),
            checksum: true,
        };
        let (tx, rx) = mpsc::channel();
        spawn(job(1, false), tx.clone());
        let mut groups = Vec::new();
        let mut missing = Vec::new();
        loop {
            match rx.recv_timeout(std::time::Duration::from_secs(20)).expect("the worker answers") {
                WorkerMsg::Group(g) => groups.push(g),
                WorkerMsg::Missing(name) => missing.push(name),
                WorkerMsg::Model { name, .. } => panic!("no model exists here, got {name}"),
                WorkerMsg::Done { generation, .. } => {
                    assert_eq!(generation, 1);
                    break;
                }
            }
        }
        let keys: Vec<&str> = groups.iter().map(|g| g.key.as_str()).collect();
        assert_eq!(keys, vec!["ntower_0", "potato_bed_0"]);
        assert!(groups.iter().all(|g| g.checksum.is_some()));
        missing.sort();
        // The tower asks for its crop's stage model too (2026-09-29).
        assert_eq!(missing, vec!["kale_2".to_string(), "potato_2".to_string(), "wheat_4".to_string()], "each asked for once");
        assert!(groups[1].models.is_empty(), "no model on disk: every plant from its recipe");

        spawn(job(2, true), tx);
        match rx.recv_timeout(std::time::Duration::from_secs(20)).expect("the worker answers") {
            WorkerMsg::Done { generation, .. } => assert_eq!(generation, 2),
            _ => panic!("a cancelled job built a machine"),
        }
    }
}
