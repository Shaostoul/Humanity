//! THE FAR HOMES (ship generator rung 3b, 2026-12-22, docs/design/ship-generator.md section 9): every
//! plot of the world ship too far away to be drawn as itself shows its home and garden from straight
//! above, on the ring's floor. A steel ship's ring has 18,432 cells and stands about a dozen homes;
//! until this rung the rest of it was grass.
//!
//! WHAT RUNS WHERE. A worker thread reads the ship's files, works out which model home every cell is
//! (`humanity_ship::plot_floor`) and draws each model once from above (`humanity_ship::plot_bake`)
//! out of the same parts the near plots are drawn from: the design's shell as a neighbour's, its
//! garden plan's ground, beds and plants (`plot_gardens`, `plant_pass::build_group`). The frame that
//! finds it done uploads the pictures and binds each ring floor's table; until then the floor is
//! grass. The worker shares the pictures out among up to six threads (`side_by_side`): one alone took 29 to 39 s. Each frame after that costs nothing here: the shader reads three layers of one picture at
//! each pixel of the floor (`ship_homes`, 90-fragment-main.wgsl).
//!
//! BUDGET (stated before it was built): 4.2 MB of video memory a picture at 512 texels a side, twenty-eight
//! since 2026-12-24 (the homestead's fourteen models, the park, the commons, and a town centre's six places, two cells each),
//! about 118 MB; under 0.15 ms a frame of shading; nothing sent, saved or kept across runs.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use glam::Vec3;
use humanity_core::vertex::Vertex;
use humanity_ship::drums::Drums;
use humanity_ship::gardens::GardenPlan;
use humanity_ship::home_fence::FenceShape;
use humanity_ship::home_structure::{glass_roof_glazing, HomeStructure, ShellBake, ShellGroup, ShellPart, GLASS_ROOF_RGBA};
use humanity_ship::home_variety::{design_of, models, Finishing, PlotFinish, Recipe, RoofShape, FINISHES_FILE, GARDEN_CHOICE};
use humanity_ship::near_ground::NearGround;
use humanity_ship::plot_bake::{bake, srgb_to_linear, Ground, Lamp, Level, Paint, Sheet};
use humanity_ship::plot_floor::{Deal, Picture, PlotFloor};
use humanity_ship::streets::Streets;
use humanity_ship::ring_ground::{self, GroundWindow, Place, RingGround, Seen};
use humanity_ship::ring_plots::{self, SharedPlaces};
use humanity_ship::ship_gen::{self, GenData};
use humanity_ship::ship_looks::{Look, Pattern, ShipLooks};
use humanity_ship::ship_structure::{HomeDesign, ShipStructure, ShipZone};
use humanity_ship::window_flowers::FlowerRow;
use humanity_systems::grow_machines::GrowMedium;
use humanity_terrain::plant_mesh::PlantVisualRegistry;

use crate::assets::GltfCpuMesh;
use crate::engine::near_ground;
use crate::engine::plot_copies::{self, PlotCopies};
use crate::engine::plot_gardens::{self, Bed};
use crate::engine::state::EngineState;
use crate::engine::zone_view::ZoneViewState;
use crate::renderer::plot_pictures::{PictureLevel, PlotPictures};
use crate::renderer::ring_shade::GroundSquares;
use crate::renderer::world_build::build_thread;

/// How often, at most, the pictures are drawn again: after a file they come from changes, and all
/// the time with reuse switched off (a bake takes a worker a few seconds).
const AGAIN: Duration = Duration::from_secs(10);

/// The look of the bare ground inside a cell, which is the ring floor's own (looks.ron).
const GRASS: &str = "soil_on_steel_deck";
/// How much of a mottled look its second colour covers, seen from far away.
const SECOND_SHARE: f32 = 0.3;
/// How rough a wall or a roof, a glass pane and a leaf are from above.
const WALL_ROUGH: f32 = 0.7;
const GLASS_ROUGH: f32 = 0.08;
const LEAF_ROUGH: f32 = 0.85;
/// How many texels a side a place that stands as itself is drawn at, for what its ground sends up.
const PLACE_PX: u32 = 16;

/// What the worker makes them from, besides the files.
struct Inputs {
    data_dir: PathBuf,
    /// Each crop's own ground per plant, m2 (data/plants.csv).
    ground_each: HashMap<String, Option<f32>>,
    media: Vec<GrowMedium>,
}

/// What it makes: each ring's table, what its ground sends up place by place and over all, and every
/// garden's picture, smaller copies included.
struct Baked {
    floors: Vec<PlotFloor>,
    grounds: Vec<RingGround>,
    pictures: Vec<Vec<Level>>,
    names: Vec<Picture>,
    /// The homes that stand on those pictures (engine/plot_copies.rs).
    copies: plot_copies::Made,
    /// What the first ring's cells are laid in, for the ground round you (engine/near_ground.rs).
    near: Option<NearGround>,
    ms: f64,
}

/// The far homes' memory between frames (`ZoneViewState::far`).
#[derive(Default)]
pub(crate) struct FarPlots {
    working: Option<mpsc::Receiver<Result<Baked, String>>>,
    // reuse: site: the far homes' pictures and tables, tagged with the stamp of every file they come
    // from (`files_stamp`); with the switch off they are baked again on the worker as soon as the
    // last bake is `AGAIN` old, the rule's schedule form.
    ready: Option<(Vec<PlotFloor>, PlotPictures)>,
    /// What each ring's ground sends up, for the light in the shade on its deck (`ground`,
    /// `ground_squares`); of the same bake as `ready`, the `made`th.
    grounds: Vec<RingGround>,
    made: u64,
    // reuse: site: the squares of ground round the eye, tagged with the bake and the place they were
    // worked out for; with the switch off every one is worked out again each frame.
    squares: GroundWindow,
    /// The files' stamp the pictures (or the bake at work) were made from, and when it started.
    made_from: Option<(u64, Instant)>,
    checked: Option<Instant>,
    /// The floor materials that carry the present pictures.
    bound: BTreeSet<usize>,
    /// Whether they were given the table with no homes on it (engine/home_look.rs `by_itself`).
    bare: bool,
    /// The homes that stand on them near the eye (rung 3c), of the same bake.
    pub copies: PlotCopies,
    /// What the first ring's cells are laid in, of the same bake: the ground round you where no home stands.
    pub near: Option<Arc<NearGround>>,
    /// For the probe report: how many pictures, their memory, how long the bake took, and why it
    /// failed.
    pub report: FarReport,
}

#[derive(Default, Clone)]
pub(crate) struct FarReport {
    pub pictures: usize,
    pub bytes: u64,
    pub bake_ms: f64,
    pub error: Option<String>,
}

/// The probe report's line (`zone_view::probe_json`).
pub(crate) fn probe_json(r: &FarReport) -> serde_json::Value {
    serde_json::json!({ "pictures": r.pictures, "vram_bytes": r.bytes, "bake_ms": r.bake_ms, "error": r.error })
}

/// The look-material id of ring \`i\`'s floor, whose material carries that ring's table: the look's own
/// id, a '#', and the ring. \`look_of\` takes it off again.
pub(crate) fn ring_floor_id(material: &str, ring: usize) -> String {
    format!("{material}#{ring}")
}

/// The look a look-material id names.
pub(crate) fn look_of(id: &str) -> &str {
    id.split('#').next().unwrap_or(id)
}

fn ring_of(id: &str) -> Option<usize> {
    id.split_once('#')?.1.parse().ok()
}

/// A stamp of the files the pictures are made from: the ship's own (`ship`, the zone view's stamp)
/// and every garden, recipe and catalog beside them.
fn files_stamp(data_dir: &Path, ship: u64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    ship.hash(&mut h);
    let mut paths: Vec<PathBuf> = ["plants_visual.ron", "plants.csv", "garden/grow_media.ron", "world/showcase.ron", FINISHES_FILE].iter().map(|p| data_dir.join(p)).collect();
    for dir in ["homes/gardens", "homes/variety"] {
        let mut here: Vec<PathBuf> = std::fs::read_dir(data_dir.join(dir)).into_iter().flatten().flatten().map(|e| e.path()).collect();
        here.sort();
        paths.extend(here);
    }
    for p in paths {
        p.hash(&mut h);
        if let Ok(m) = std::fs::metadata(&p) {
            m.len().hash(&mut h);
            m.modified().ok().hash(&mut h);
        }
    }
    h.finish()
}

/// The frame's step, while the world ship is drawn in its materials look (`ship_stamp` its files'):
/// start a bake when there is none or its files changed, and take a finished one.
pub(crate) fn step(state: &mut EngineState, ship_stamp: u64) {
    let far = &state.zone_view.far;
    let due = far.checked.is_none_or(|t| t.elapsed() >= Duration::from_secs(1));
    if far.working.is_none() && due {
        let data_dir = humanity_core::storage::data_dir();
        let stamp = files_stamp(&data_dir, ship_stamp);
        let stale = match far.made_from {
            None => true,
            Some((from, at)) => at.elapsed() >= AGAIN && (from != stamp || !humanity_core::reuse::enabled()),
        };
        state.zone_view.far.checked = Some(Instant::now());
        if stale {
            let crops = state.data_store.get::<humanity_systems::farming::PlantRegistry>("plant_registry");
            let inputs = Inputs {
                data_dir,
                ground_each: crops.map(|r| r.plants.iter().map(|(id, d)| (id.clone(), d.area_per_plant_m2)).collect()).unwrap_or_default(),
                media: state.gui_state.homes.grow_media.clone(),
            };
            // The plants' data is read a little after the world starts; the pictures wait for it.
            if !inputs.ground_each.is_empty() {
                state.zone_view.far.made_from = Some((stamp, Instant::now()));
                state.zone_view.far.working = start(inputs);
            }
        }
    }
    let Some(done) = state.zone_view.far.working.as_ref().map(|rx| rx.try_recv()) else { return };
    let result = match done {
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Err("the worker stopped without an answer".to_string()),
        Ok(r) => r,
    };
    let far = &mut state.zone_view.far;
    far.working = None;
    match result {
        Err(why) => {
            log::warn!("the far homes are not drawn: {why}");
            far.report.error = Some(why);
        }
        Ok(b) => {
            let levels: Vec<Vec<PictureLevel>> = b.pictures.iter().map(|p| p.iter().map(|l| PictureLevel { px: l.px, layers: [&l.colour, &l.surface, &l.light] }).collect()).collect();
            let uploaded = gpu!(state).renderer.upload_plot_pictures(&levels);
            state.zone_view.far.copies.take(&mut gpu!(state).renderer, b.copies);
            let far = &mut state.zone_view.far;
            let names: Vec<String> = b.names.iter().map(|(kind, model)| format!("{kind}/{}", model.map_or("bare".to_string(), |m| m.to_string()))).collect();
            log::info!("the far homes: {} pictures from above in {:.0} ms beside the frame ({})", b.pictures.len(), b.ms, names.join(", "));
            far.report = FarReport { pictures: b.pictures.len(), bytes: uploaded.as_ref().map_or(0, |p| p.bytes), bake_ms: b.ms, error: None };
            far.grounds = b.grounds;
            far.near = b.near.map(Arc::new);
            far.made += 1;
            far.ready = uploaded.map(|p| (b.floors, p));
            far.bound.clear();
        }
    }
}

/// Give each ring floor's material its table and the pictures, once each bake (`look_materials`, the
/// zone view's, made as its patches are first built), and again when a home is looked at by itself, whose ring shows no other.
pub(crate) fn bind(state: &mut EngineState) {
    let bare = crate::engine::home_look::by_itself(&state.gui_state);
    let ZoneViewState { far, look_materials, .. } = &mut state.zone_view;
    let renderer = &mut gpu!(state).renderer;
    if std::mem::replace(&mut far.bare, bare) != bare {
        far.bound.clear();
    }
    let Some((floors, pictures)) = &far.ready else { return };
    for (id, &m) in look_materials.iter() {
        let Some(floor) = ring_of(id).and_then(|i| floors.get(i)) else { continue };
        if far.bound.insert(m) {
            let texels = if bare { std::borrow::Cow::Owned(floor.bare()) } else { std::borrow::Cow::Borrowed(&floor.texels) };
            renderer.set_plot_floor(m, floor.width, floor.height, &texels, pictures);
        }
    }
}

/// Start the bake on a thread of its own (not rayon's pool, which the frame's own work borrows).
fn start(inputs: Inputs) -> Option<mpsc::Receiver<Result<Baked, String>>> {
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("far-homes".into()).spawn(move || {
        let _ = tx.send(bake_all(&inputs));
    });
    match spawned {
        Ok(_) => Some(rx),
        Err(e) => {
            log::warn!("the far homes are not drawn: no thread to bake them on ({e})");
            None
        }
    }
}

/// `each` of `list`, in its order, by up to six threads that leave the frame a core of its own (`build_thread`). Six, as
/// for the models (machine_models.rs): a picture needs some 60 MB while it is drawn, the shapes of its plants not counted.
fn side_by_side<T: Sync, R: Send>(list: &[T], each: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(list.len())));
    let work = || {
        build_thread();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = list.get(i) else { break };
            let made = each(item);
            out.lock().unwrap_or_else(|e| e.into_inner()).push((i, made));
        }
    };
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6).min(list.len());
    std::thread::scope(|s| (0..threads).for_each(|_| drop(s.spawn(&work))));
    let mut out = out.into_inner().unwrap_or_else(|e| e.into_inner());
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, made)| made).collect()
}

/// Every ring's table and every picture they name.
fn bake_all(inputs: &Inputs) -> Result<Baked, String> {
    let start = Instant::now();
    let dir = &inputs.data_dir;
    let drums = Drums::load(dir)?;
    let data = GenData::load(dir)?;
    let looks = ShipLooks::load(dir)?;
    let streets = Streets::load(dir)?;
    let order = &data.orders.iter().find(|(id, _)| *id == drums.world_ship).ok_or_else(|| format!("no order {}", drums.world_ship))?.1;
    let plan = ship_gen::generate(&drums.world_ship, order, &data.rules, &data.bow);
    let ship = ring_plots::world_ship(dir)?;
    let designs = ring_plots::cell_designs(&data.rules);
    let shared = SharedPlaces::load(dir)?;
    let mut names: Vec<Picture> = Vec::new();
    let mut floors = Vec::new();
    for (i, ring) in plan.rings.iter().enumerate() {
        let deal = Deal {
            rules: &data.rules,
            ship: &plan.order_id,
            ring: i as u64,
            designs: &designs,
            places: &shared.pictures(),
            models: &|kind| Recipe::load(dir, kind).map(|r| r.models),
            far: drums.far_plots,
            streets: &streets,
            looks: &looks,
        };
        floors.push(PlotFloor::new(&ring.grid, ring.x0, &deal, &mut names));
    }
    let g = &data.rules.grid;
    let ground = Ground { along_m: g.cell_along_m as f32, around_m: g.cell_around_m as f32 };
    // Each picture is one of its kind's model homes, whole: the home that stands there itself near you.
    let finishing = finishing_of(dir, &plan.order_id, &names);
    let (pictures, copies): (Vec<Vec<Level>>, _) = std::thread::scope(|s| {
        let copies = s.spawn(|| {
            build_thread();
            plot_copies::make(&names, finishing.as_ref(), &floors, &plan, &data.rules, dir, &inputs.media)
        });
        let pictures = side_by_side(&names, |p| picture(p, &shared, finishing.as_ref(), ground, drums.far_plots.px, &looks, inputs));
        (pictures, copies.join().unwrap_or_else(|died| std::panic::resume_unwind(died)))
    });
    let bare = look_colour(&looks, GRASS);
    let seen: Vec<Option<Seen>> = pictures.iter().map(|p| Seen::of(p)).collect();
    let grounds = plan
        .rings
        .iter()
        .zip(&floors)
        .enumerate()
        .map(|(i, (ring, floor))| {
            // The places stand on the first ring alone.
            let places = if i == 0 { places(&ship, finishing.as_ref(), ring.x0, bare) } else { Vec::new() };
            RingGround {
                mean: over_all(floor, &pictures, bare.0),
                bare: bare.0,
                streets: streets.looks().iter().map(|l| look_colour(&looks, l).0).collect(),
                floor: floor.clone(),
                x0: ring.x0,
                round_m: std::f64::consts::TAU * ring.radius_m,
                pictures: seen.clone(),
                places,
            }
        })
        .collect();
    let near = plan.rings.first().zip(floors.first()).map(|(ring, floor)| NearGround::new(ring, &data.rules, floor, near_ground::covers(&names, finishing.as_ref(), &shared, dir)));
    Ok(Baked { floors, grounds, pictures, names, copies, near, ms: start.elapsed().as_secs_f64() * 1000.0 })
}

/// The places that stand as themselves (halls, the square) as the light in the shade sees them
/// from above: `x0` is the ring's fore end in the plan. The home
/// pods and the trams' halls and platforms lie under the deck, and a street is in the floor's own table (`PlotFloor::street`).
fn places(ship: &ShipStructure, finishing: Option<&Finishing>, x0: f64, bare: ([f32; 3], f32)) -> Vec<Place> {
    let Some(floor) = ship.floor else { return Vec::new() };
    let of = |z: &ShipZone| {
        let ground = Ground { along_m: z.body.width, around_m: z.body.depth };
        let (shell, worn) = (z.body.bake_shell(&[], true), Worn::of_body(finishing, &z.body));
        let over = worn.over(&z.body);
        let seen = Seen::of(&bake(&shell_sheets(&shell, &over, &worn), &[], ground, bare, PLACE_PX))?;
        let (deep, wide) = (f64::from(z.body.depth), f64::from(z.body.width));
        let at = [floor.round_at(f64::from(z.origin.2) + deep / 2.0) - deep / 2.0, f64::from(z.origin.0) + floor.origin_x - x0];
        Some(Place { at, size: [deep, wide], seen })
    };
    ship.zones.iter().filter(|z| !z.is_home_pod() && !ship.is_tram_stop(&z.id) && z.purpose != ring_plots::STREET_PURPOSE).filter_map(of).collect()
}

/// What a floor reflects over all, linear: each cell its picture's smallest copy (one texel, the square
/// root of the linear colour), or `bare` where it shows none.
fn over_all(floor: &PlotFloor, pictures: &[Vec<Level>], bare: [f32; 3]) -> [f32; 3] {
    let whole = |p: &Vec<Level>| p.last().map_or(bare, |l| [0, 1, 2].map(|c| (l.colour[c] as f32 / 255.0).powi(2)));
    let each: Vec<[f32; 3]> = pictures.iter().map(whole).collect();
    let cells = floor.texels.get(floor.width as usize..).unwrap_or_default();
    let mut sum = [0.0f32; 3];
    for t in cells {
        let c = (t[0] as usize).checked_sub(1).and_then(|n| each.get(n)).unwrap_or(&bare);
        (0..3).for_each(|k| sum[k] += c[k]);
    }
    sum.map(|v| v / cells.len().max(1) as f32)
}

/// What ring `i`'s floor reflects over all: its bake's, or its grass until there is one.
pub(crate) fn ground(far: &FarPlots, ring: usize, looks: &ShipLooks) -> [f32; 3] {
    far.grounds.get(ring).map_or_else(|| look_colour(looks, GRASS).0, |g| g.mean)
}

/// The squares of ring `ring`'s ground round the eye, `round` metres round its floor from the lowest
/// point and `along` from its fore end (`eye` in the render frame), for the light in the shade; None
/// until there is a bake.
pub(crate) fn ground_squares(far: &mut FarPlots, (ring, round, along): (usize, f64, f64), eye: Vec3) -> Option<GroundSquares> {
    let ground = far.grounds.get(ring)?;
    let made = far.made * 256 + ring as u64;
    let [r, a] = far.squares.follow(ground, made, !humanity_core::reuse::enabled(), round, along);
    Some(GroundSquares { head: [r, a, ring_ground::STEP_M as f32, ring_ground::MOST], eye, squares: far.squares.squares().to_vec() })
}

/// A look's own colour from far away, linear, and its roughness: a mottled one's two colours in
/// about the shares its patches cover (the shader's third of the second).
fn look_colour(looks: &ShipLooks, material: &str) -> ([f32; 3], f32) {
    from_afar(looks.of(material))
}

/// `look_colour` of a look in hand.
pub(crate) fn from_afar(look: &Look) -> ([f32; 3], f32) {
    let lin = |c: (u8, u8, u8)| [c.0, c.1, c.2].map(srgb_to_linear);
    let (a, b) = (lin(look.colour), lin(look.second.unwrap_or(look.colour)));
    let share = match look.pattern {
        Pattern::Mottle | Pattern::Homes | Pattern::Lawn => SECOND_SHARE,
        Pattern::Stripes => 0.5,
        _ => 0.0,
    };
    ([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * share), look.roughness)
}

/// What the pictures `names` of ship `ship_id` show: their houses, gardens, walls, roofs and paint, each its
/// model's (`home_variety::models`).
fn finishing_of(dir: &Path, ship_id: &str, names: &[Picture]) -> Option<Finishing> {
    let mut kinds = BTreeMap::new();
    let picks = names
        .iter()
        .filter_map(|p| {
            let of = kinds.entry(p.0.as_str()).or_insert_with(|| Recipe::load(dir, &p.0).map_or_else(Vec::new, |r| models(&r, ship_id)));
            Some((picture_id(p), of.get(p.1?)?.clone()))
        })
        .collect();
    Finishing::of_picks(dir, picks)
}

/// The name a picture's home goes by in `finishing_of`.
fn picture_id((kind, model): &Picture) -> String {
    format!("{kind}/{}", model.map_or_else(|| "its own".to_string(), |n| n.to_string()))
}

/// The garden plan a picture's home is dealt; None for a kind with its own by default.
pub(crate) fn garden<'a>(finishing: Option<&'a Finishing>, p: &Picture) -> Option<&'a str> {
    finishing?.pick(&picture_id(p), GARDEN_CHOICE)
}

/// The house of its kind a picture's home is, and its id: the one `finishing` deals the picture's name.
pub(crate) fn house(finishing: Option<&Finishing>, p: &Picture) -> Option<(&'static str, &'static HomeDesign)> {
    finishing.map_or_else(|| design_of(&p.0, None), |f| f.design(&picture_id(p), &p.0))
}

/// The walls, roof and paint a picture's home is dealt, as a plot's is, or its design names (a shared
/// hall's roof); none of them where the design takes no finish.
#[derive(Default)]
pub(crate) struct Worn<'a>(Option<(&'a Finishing, PlotFinish)>);

impl<'a> Worn<'a> {
    pub(crate) fn of(finishing: Option<&'a Finishing>, p: &Picture) -> Worn<'a> {
        let dealt = finishing.and_then(|f| Some((f, f.of(&picture_id(p))?)));
        dealt.map_or_else(|| house(finishing, p).map_or_else(Worn::default, |(_, d)| Worn::of_body(finishing, &d.body)), |d| Worn(Some(d)))
    }

    /// What a body names for itself.
    fn of_body(finishing: Option<&'a Finishing>, body: &HomeStructure) -> Worn<'a> {
        Worn(finishing.and_then(|f| Some((f, f.of_design(body)?))))
    }

    /// A part's colour from afar, linear, and its roughness; None for a part its design colours.
    pub(crate) fn colour(&self, part: ShellPart) -> Option<([f32; 3], f32)> {
        let (f, finish) = self.0.as_ref()?;
        Some(from_afar(&f.look(finish.surface(part)?)))
    }

    /// The shape of the roof over the house, by its name in the finishes' file.
    pub(crate) fn roof(&self) -> Option<&'a RoofShape> {
        let (f, finish) = self.0.as_ref()?;
        f.roof(finish)
    }

    /// The hedge or wall on the plot's edges, if it is no boards.
    pub(crate) fn fence(&self) -> Option<&'a FenceShape> {
        let (f, finish) = self.0.as_ref()?;
        f.fence(finish)
    }

    /// The flowers at its windows and doors, if it has any.
    pub(crate) fn flowers(&self) -> Option<&'a FlowerRow> {
        let (f, finish) = self.0.as_ref()?;
        f.flowers(finish)
    }

    /// What stands on and round `body`'s shell in this finish: its roof, and its hedge or wall.
    fn over(&self, body: &HomeStructure) -> Vec<ShellGroup> {
        let roof = self.roof().map(|shape| body.bake_roof(shape));
        let fence = self.fence().map(|shape| body.bake_fence(shape, &[], &[], false));
        roof.into_iter().chain(fence).flatten().collect()
    }
}

/// A shell as it is seen from above: its walls, its floors and what is `over` it (`Worn::over`) in the
/// finish it wears, and its glass over them.
pub(crate) fn shell_sheets<'a>(shell: &'a ShellBake, over: &'a [ShellGroup], worn: &Worn) -> Vec<Sheet<'a>> {
    // The boards on the plot's edges, but where a hedge or a wall stands instead.
    let boards = worn.fence().is_none();
    let mut sheets: Vec<Sheet> = Vec::new();
    for g in shell.opaque.iter().filter(|g| boards || g.part != ShellPart::Fence).chain(over) {
        let (rgb, rough) = worn.colour(g.part).unwrap_or((g.colour, WALL_ROUGH));
        // Frames, a greenhouse's bars and girders among them, hang over a lamp's light as the glass
        // does: they are drawn with it, and stand between no lamp and its floor.
        let paint = if g.part == ShellPart::Trim { Paint::Glass { rgb, cover: 1.0, rough } } else { Paint::Flat { rgb, rough } };
        sheets.push(Sheet { vertices: &g.vertices, indices: &g.indices, paint, at: Vec3::ZERO });
    }
    // So do a glass roof's bars.
    let bar = HomeStructure::material_color(glass_roof_glazing().map_or(5, |g| g.bar_material));
    let (v, i) = &shell.glass_roof_frame;
    sheets.push(Sheet { vertices: v, indices: i, paint: Paint::Glass { rgb: [bar[0], bar[1], bar[2]], cover: 1.0, rough: 0.55 }, at: Vec3::ZERO });
    for (v, i, [r, g, b, cover]) in &shell.glass_walls {
        sheets.push(Sheet { vertices: v, indices: i, paint: Paint::Glass { rgb: [*r, *g, *b], cover: *cover, rough: GLASS_ROUGH }, at: Vec3::ZERO });
    }
    let [r, g, b, cover] = GLASS_ROOF_RGBA;
    for (v, i) in [&shell.glass_slabs, &shell.glass_roof] {
        sheets.push(Sheet { vertices: v, indices: i, paint: Paint::Glass { rgb: [r, g, b], cover, rough: GLASS_ROUGH }, at: Vec3::ZERO });
    }
    sheets
}

/// One picture's home from straight above: its house's shell as a neighbour's is
/// drawn, its glass kept, in the walls, roof and paint it wears, then its garden's ground, beds and plants
/// and its other rooms' (`GardenPlan::for_plot`), lit by the house's own lamps, all in the house's own
/// metres. A town centre's place (`shared`) the same way, each picture the half of it on its cell.
fn picture(p: &Picture, shared: &SharedPlaces, finishing: Option<&Finishing>, ground: Ground, px: u32, looks: &ShipLooks, inputs: &Inputs) -> Vec<Level> {
    let dir = &inputs.data_dir;
    let floor = look_colour(looks, GRASS);
    let (body, worn, plans, cell) = if let Some(place) = shared.of_picture(&p.0) {
        let body = &place.zone.body;
        let half = p.1.unwrap_or_default() as f32 * ground.along_m;
        (body, Worn::of_body(finishing, body), GardenPlan::for_place(dir, &place.zone.id), Vec3::new(-half, 0.0, 0.0))
    } else {
        let Some((design_id, design)) = house(finishing, p) else { return bake(&[], &[], ground, floor, px) };
        (&design.body, Worn::of(finishing, p), GardenPlan::for_plot(dir, &p.0, design_id, garden(finishing, p)), Vec3::ZERO)
    };
    let worn = &worn;
    let flat = |rgb: [f32; 3], rough: f32| Paint::Flat { rgb, rough };
    let shell = body.bake_shell(&[], true);
    let over = worn.over(body);
    let mut sheets = shell_sheets(&shell, &over, worn);

    // The garden: its ground, a mesh a look; its beds; its plants, as many as the near garden's.
    let mut soil: BTreeMap<String, (Vec<Vertex>, Vec<u32>)> = BTreeMap::new();
    for (area, y) in plans.iter().flat_map(|(_, p)| p.ground_on(&body.zones)) {
        plot_gardens::lay_area(soil.entry(area.look.clone()).or_default(), &area, |(x, z)| Vec3::new(x, y, z));
    }
    for (look, (v, i)) in &soil {
        let (rgb, rough) = look_colour(looks, look);
        sheets.push(Sheet { vertices: v, indices: i, paint: flat(rgb, rough), at: Vec3::ZERO });
    }
    let showcase = humanity_systems::grow_machines::load_showcase(dir);
    let crop_of = |bed: &Bed| {
        let crop = plot_gardens::sown(bed, showcase.as_ref())?;
        let each = *inputs.ground_each.get(&crop)?;
        Some((crop, each))
    };
    let visuals = std::fs::read_to_string(dir.join("plants_visual.ron")).ok().and_then(|t| PlantVisualRegistry::from_ron(&t).ok()).unwrap_or_default();
    let assets = crate::assets::AssetManager::new(dir.clone());
    let mut known: HashMap<String, Option<(Arc<GltfCpuMesh>, Option<(Vec<u8>, u32, u32)>)>> = HashMap::new();
    let mut lookup = |name: &str| {
        known
            .entry(name.to_string())
            .or_insert_with(|| assets.parse_gltf_mesh_with_texture(&format!("assets/models/plants/{name}/{name}.gltf")).ok().map(|(m, t)| (Arc::new(m), t)))
            .as_ref()
            .map(|(m, _)| m.clone())
    };
    // Each plan where the design has its room: its timber (a trained row's posts with the beds, as near;
    // its wires, 3 mm, are under a pixel from here), the soil in the beds, and what grows.
    let grown: Vec<_> = plans
        .iter()
        .filter_map(|(id, plan)| {
            let at = plot_gardens::room_corner(&body.zones, &plan.zone)?;
            let beds: Vec<Bed> = plot_gardens::plan_beds(dir, id, &inputs.media);
            let mut timber = plot_gardens::bed_boxes(&beds);
            timber.extend(plot_gardens::row_boxes(dir, id).0);
            let job = plot_gardens::garden_job(id, &beds, &crop_of, &|m| plot_gardens::plots_in(&inputs.media, m), false);
            let built = job.map(|j| crate::engine::plant_pass::build_group(&j, &visuals, &mut lookup));
            Some((at, plot_gardens::box_mesh(&timber), plot_gardens::bed_soil(&beds), built))
        })
        .collect();
    let (soil_rgb, soil_rough) = look_colour(looks, plot_gardens::BED_SOIL);
    let (wood_rgb, wood_rough) = look_colour(looks, plot_gardens::BED_BOARDS);
    for (at, timber, soil, built) in &grown {
        let at = *at;
        sheets.push(Sheet { vertices: &timber.0, indices: &timber.1, paint: flat(wood_rgb, wood_rough), at });
        sheets.push(Sheet { vertices: &soil.0, indices: &soil.1, paint: flat(soil_rgb, soil_rough), at });
        let Some(b) = built else { continue };
        for m in [&b.procedural, &b.rigid] {
            sheets.push(Sheet { vertices: &m.vertices, indices: &m.indices, paint: Paint::Packed { rough: LEAF_ROUGH }, at });
        }
        for (name, m) in &b.models {
            let paint = match known.get(name).and_then(|k| k.as_ref()).and_then(|(_, t)| t.as_ref()) {
                Some((rgba, w, h)) => Paint::Picture { rgba, w: *w, h: *h, rough: LEAF_ROUGH },
                None => flat([0.08, 0.16, 0.05], LEAF_ROUGH),
            };
            sheets.push(Sheet { vertices: &m.vertices, indices: &m.indices, paint, at });
        }
    }
    sheets.iter_mut().for_each(|s| s.at += cell);
    bake(&sheets, &lamps(body, cell), ground, floor, px)
}

/// The lamps a body standing at `at` places, as the near homes' are lit.
pub(crate) fn lamps(body: &HomeStructure, at: Vec3) -> Vec<Lamp> {
    crate::engine::home_meshes::placed_room_lights(&body.lights, at).iter().map(lamp).collect()
}

/// A lamp the near homes are lit by, as the bake reads it (`RoomLight`'s own sentinels: under -1.5 a
/// line whose far end rides `dir`, -1 a point, above it a spotlight's cone).
fn lamp(l: &crate::renderer::light::RoomLight) -> Lamp {
    Lamp {
        from: l.pos,
        to: if l.cos_outer < -1.5 { l.dir } else { l.pos },
        colour: l.color,
        candela: l.intensity * crate::renderer::exposure::curve::LUX_PER_UNIT,
        reach_m: l.range,
        cone: (l.cos_outer > -1.0).then_some((l.dir, l.cos_inner, l.cos_outer)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data_dir() -> PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn inputs() -> Inputs {
        let dir = data_dir();
        let crops = humanity_systems::farming::PlantRegistry::from_csv(&std::fs::read(dir.join("plants.csv")).expect("data/plants.csv")).expect("data/plants.csv parses");
        Inputs {
            ground_each: crops.plants.iter().map(|(id, d)| (id.clone(), d.area_per_plant_m2)).collect(),
            media: humanity_systems::grow_machines::load_grow_media(&dir),
            data_dir: dir,
        }
    }

    /// Several threads make the pictures, and each stands where its name does: a picture out of its place would put
    /// one home's garden on another's plot.
    #[test]
    fn far_plots_side_by_side_keeps_the_order() {
        let list: Vec<u64> = (0..200).collect();
        // The first ones take longest, so they are done last.
        let twice = side_by_side(&list, |n| {
            std::thread::sleep(Duration::from_micros(200u64.saturating_sub(*n) * 5));
            n * 2
        });
        assert_eq!(twice, list.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert!(side_by_side(&[] as &[u64], |n| *n).is_empty(), "nothing to do is done at once");
    }

    /// THE WHOLE FAR FLOOR BAKES FROM THE SHIPPED FILES (2026-12-22): a table for each ring; every
    /// picture any of them names, no more than there is room for; every homestead's garden green in
    /// the middle and its home not, so neither is missing; its lamps lighting some of it and most of
    /// it dark (rung 3d); hardly any of a homestead or a neighbourhood's commons pale as a slab, its beds
    /// full of soil and its roof finished (the operator, 2026-12-22: "They just kind of look like cement slabs for houses."); and
    /// gardens that differ from one another.
    #[test]
    fn far_plots_bake_every_garden_the_rings_show() {
        let b = bake_all(&inputs()).expect("the shipped files bake");
        assert!(b.floors.len() >= 2, "a table a ring");
        assert_eq!(b.pictures.len(), b.names.len());
        // What the first ring's floor reflects over all: gardens and roofs, between bare soil and
        // concrete, green above red (the light in the shade on the deck takes its colour from it).
        assert_eq!(b.grounds.len(), b.floors.len());
        let [r, g, bl] = b.grounds[0].mean;
        eprintln!("the first ring's floor reflects {r:.3} {g:.3} {bl:.3}");
        assert!((0.05..0.4).contains(&g) && g > r && r > bl, "the floor reflects {:?}", b.grounds[0].mean);
        check_ground(&b.grounds[0]);
        assert!(b.names.len() >= 4 && b.names.len() <= humanity_ship::plot_floor::MOST_PICTURES, "{:?}", b.names);
        for f in &b.floors {
            let most = f.texels.iter().skip(f.width as usize).map(|t| t[0]).max();
            assert!(most.is_some_and(|m| m as usize <= b.names.len()), "a table names a picture there is not");
        }
        // The share of a picture's texels greener than they are red or blue.
        let green = |l: &Level| l.colour.chunks_exact(4).filter(|c| c[1] as u32 > c[0] as u32 + 4 && c[1] as u32 > c[2] as u32 + 4).count() as f64 / (l.px * l.px) as f64;
        let finishing = finishing_of(&data_dir(), "steel_ship", &b.names);
        let houses_of = |kind: Option<&str>| -> BTreeSet<&'static str> {
            b.names.iter().filter(|p| kind.is_none_or(|k| p.0 == k)).filter_map(|p| house(finishing.as_ref(), p)).map(|(id, _)| id).collect()
        };
        plot_copies::check_made(&b.copies, &b.names, houses_of(None).len(), b.floors.len());
        // The share of a homestead that reads as a pale slab: over 0.4 of the light given back, as
        // bare concrete and white paint are (a texel is the square root of the linear colour), taken
        // from the smaller copy whose texels are about half a metre by most of one, so a greenhouse's
        // white 4 cm bars are counted with the soil between them and a slab is still a slab.
        let pale = |p: &[Level]| {
            let l = p.iter().find(|l| l.px == 64).expect("a smaller copy of 64 texels a side");
            let y = |c: &[u8]| [(0, 0.2126), (1, 0.7152), (2, 0.0722)].map(|(k, w)| (c[k] as f64 / 255.0).powi(2) * w).iter().sum::<f64>();
            l.colour.chunks_exact(4).filter(|c| y(c) > 0.4).count() as f64 / (l.px * l.px) as f64
        };
        let mut homes = Vec::new();
        for (name, p) in b.names.iter().zip(&b.pictures) {
            let (kind, plan) = name;
            assert_eq!(p.last().map(|l| l.px), Some(1), "{kind}: every smaller copy");
            let g = green(&p[0]);
            eprintln!("{kind}/{plan:?}: {:.0}% green", g * 100.0);
            if kind == ring_plots::PLOT_KIND {
                // Lamplight in some of it, by its greenhouses and its walk, and most of it dark at night.
                // Lit is over 10 of 255, a tenth of a nit: grass under 1.5 lux, a dim footpath's.
                let over = |b: u8| p[0].light.chunks_exact(4).filter(|c| c[0].max(c[2]) > b).count() as f64 / (p[0].px * p[0].px) as f64;
                let lit = over(10);
                eprintln!("{kind}/{plan:?}: {:.1}% lit at night over 5, {:.1}% over 10, {:.1}% over 20", over(5) * 100.0, lit * 100.0, over(20) * 100.0);
                assert!((0.02..0.6).contains(&lit), "{plan:?}: {:.0}% lit at night", lit * 100.0);
                assert!((0.10..0.95).contains(&g), "{plan:?}: {:.0}% green: its garden or its home is missing", g * 100.0);
                homes.push((&p[0], house(finishing.as_ref(), name).map(|(id, _)| id), garden(finishing.as_ref(), name)));
            }
            if [ring_plots::PLOT_KIND, "commons"].contains(&kind.as_str()) {
                eprintln!("{kind}/{plan:?}: {:.1}% pale", pale(p) * 100.0);
                assert!(pale(p) < 0.03, "{kind}/{plan:?}: {:.1}% of its plot reads as pale slab", pale(p) * 100.0);
            }
        }
        // A town centre's places, each in two halves, and none of them bare ground: the greens are lawn with a stop's glass on it.
        let shared = SharedPlaces::load(&data_dir()).expect("shared_places.ron");
        let bare = from_afar(ShipLooks::load(&data_dir()).expect("looks.ron").of(GRASS)).0.map(|c| (c.sqrt() * 255.0) as u8);
        let mut halves = 0;
        for ((kind, _), p) in b.names.iter().zip(&b.pictures).filter(|(n, _)| shared.of_picture(&n.0).is_some()) {
            halves += 1;
            let other = p[0].colour.chunks_exact(4).filter(|c| (0..3).any(|k| c[k].abs_diff(bare[k]) > 6)).count() as f64 / (p[0].px * p[0].px) as f64;
            eprintln!("{kind}: {:.0}% of it is bare ground", (1.0 - other) * 100.0);
            assert!(other > 0.1, "{kind}: {:.0}% of it is bare ground", (1.0 - other) * 100.0);
        }
        assert_eq!(halves, 2 * shared.places.len());
        let models = Recipe::load(&data_dir(), ring_plots::PLOT_KIND).expect("the homestead's recipe").models;
        assert_eq!(homes.len(), models, "a picture of each model home");
        // And its houses are not one house copied: the pictures share out the kind's five.
        let houses = houses_of(Some(ring_plots::PLOT_KIND));
        assert!(houses.len() >= 4, "the far homesteads are {houses:?}");
        for (i, (a, house_a, garden_a)) in homes.iter().enumerate() {
            for (c, _, _) in homes[..i].iter().filter(|h| (h.1, h.2) != (*house_a, *garden_a)) {
                let apart = a.colour.iter().zip(&c.colour).filter(|(x, y)| x.abs_diff(**y) > 12).count() as f64 / a.colour.len() as f64;
                assert!(apart > 0.05, "two homes with another house or garden look the same: {:.1}% of them differs", apart * 100.0);
            }
        }
    }

    /// THE GROUND SENDS UP ITS OWN COLOUR (2026-12-22): on the shipped ship every street has its bands' own colours, none
    /// greener than it is red, and Main Street's sidewalks send up well over half as much again as the floor does on average; a garden
    /// beside one is not so; and a spot far round the ring has a colour too.
    fn check_ground(g: &RingGround) {
        assert!(g.places.len() >= 5, "{} places stand as themselves", g.places.len());
        let ratio = |c: [f32; 3]| [0, 1, 2].map(|k| c[k] / g.mean[k]);
        let ship = ring_plots::world_ship(&data_dir()).expect("the world ship reads");
        let floor = ship.floor.expect("the ship has its floor");
        let mut streets = 0;
        for z in ship.zones.iter().filter(|z| z.purpose == ring_plots::STREET_PURPOSE) {
            streets += 1;
            let (x, across) = (f64::from(z.origin.0 + z.body.width / 2.0) + floor.origin_x - g.x0, f64::from(z.origin.2 + z.body.depth / 2.0));
            let c = g.colour(floor.round_at(across), x);
            assert!((c[1] / c[0] - 1.0).abs() < 0.15, "the middle of {} sends up {c:?}, {:?} of the floor's average", z.id, ratio(c));
        }
        assert!(streets >= 12, "{streets} streets");
        // Half a metre in from Main Street's edge, away from the lowest point, where the way round starts again.
        let walk = g.colour(floor.round_at(-11.0), 400.0);
        // Over twice, until the lawns got the lighter green of real grass (2026-12-25): 1.94 since.
        assert!(ratio(walk)[1] > 1.6, "the sidewalk sends up {walk:?}, {:?} of the floor's average", ratio(walk));
        let all: Vec<[f32; 3]> = (0..400).map(|i| g.colour(7000.0 + f64::from(i) * 1.7, 400.0)).collect();
        assert!(all.iter().any(|c| c[1] > c[0] * 1.1), "gardens on the far side");
        eprintln!("{} places, {streets} streets, a sidewalk {:?} of the average", g.places.len(), ratio(walk));
    }

    /// THE SHADER READS THE SQUARES AS THEY ARE LAID OUT: as many a side.
    #[test]
    fn far_plots_ground_squares_match_the_shader() {
        let src = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
        assert!(src.contains(&format!("const RING_GROUND_SIDE: i32 = {};", ring_ground::SIDE)), "RING_GROUND_SIDE");
    }

    /// A ring floor's material id names its look and its ring, and any other id is its own look.
    #[test]
    fn far_plots_ring_floor_ids_read_back() {
        assert_eq!((look_of("homes_from_above#1"), ring_of("homes_from_above#1")), ("homes_from_above", Some(1)));
        assert_eq!((look_of("steel_panel"), ring_of("steel_panel")), ("steel_panel", None));
        assert_eq!(ring_floor_id("homes_from_above", 0), "homes_from_above#0");
    }
}
