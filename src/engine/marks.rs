//! WHAT MARKS A SURFACE (2026-12-23, docs/design/surface-marks.md): the prints people leave, the scorch
//! under a fire, the wear a place has by its data, the glowing stones in the ship's sidewalks and the grass beside
//! them, gathered every frame round the player and handed to the renderer (renderer/surface_marks.rs) in the render
//! frame.
//!
//! For the picture only: prints are not saved and never sent (every player's game leaves its own under the
//! same feet). The numbers and the kinds are files under data/marks/, read again when saved.

use std::collections::{HashMap, VecDeque};

use glam::{DQuat, DVec3, Quat, Vec3};
use humanity_ship::floor::Pose;
use serde::Deserialize;

use crate::engine::animation::FigureKey;
use crate::engine::state::EngineState;
use crate::engine::street_art::StreetArt;
use crate::engine::board_papers::BoardPapers;
use crate::engine::leaf_lights;
use crate::engine::signs_of_use::{self, Used};
use crate::engine::living_lines::{self, Living, LivingLines, OnRing};
use crate::engine::living_strings::dye_bits;
use crate::engine::street_grass::StreetGrass;
use crate::engine::street_ways::WayNets;
use crate::engine::tread::{GrassUnderfoot, Tread, Underfoot};
use crate::engine::wall_art::WallArt;
use crate::engine::path_stones::{Art, Grass, GrassNow, Here, Paths};
use crate::renderer::light;
use crate::renderer::surface_marks::{level, Layer, Mark, MarkKind, Shape};
use humanity_core::embedded_data::load_data_or_embedded;
use humanity_systems::time::GameTime;
use humanity_terrain::plant_mesh::{PlantGlow, PlantVisualRegistry};

pub(crate) const FOLDER: &str = "marks/";
/// What people draw on the streets, and the letters they write with.
pub(crate) const ART: &str = "data/art/";
const KINDS: &str = "marks/kinds.ron";
const FEET: &str = "marks/feet.ron";
const PLACED: &str = "marks/placed.ron";
const USED: &str = "marks/used.ron";
const PATHS: &str = "marks/paths.ron";
/// How plants glow (its `glows`).
pub(crate) const PLANTS: &str = "plants_visual.ron";
/// What the ship's own ground is called among the grounds feet are remembered on (engine/tread.rs).
const ABOARD: &str = "the ship";
/// The kind a fire burns into the ground under it.
const SCORCH: &str = "scorch";
/// A foot this far over the ground stands on something built, metres.
pub(crate) const ON_THE_GROUND_M: f32 = 0.06;

/// data/marks/feet.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FeetRules {
    snow_from_m: f32,
    soft_from_wet: f32,
    puddle_from: f32,
    snow: String,
    soft: String,
    mud: String,
    wet: String,
    clean_after_steps: u8,
    keep: usize,
    grass: GrassUnderfoot,
}

/// A row of data/marks/placed.ron, in the home's frame.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlacedMark {
    kind: String,
    at: [f32; 3],
    #[serde(default = "straight_up")]
    up: [f32; 3],
    #[serde(default)]
    turn_deg: f32,
}

fn straight_up() -> [f32; 3] {
    [0.0, 1.0, 0.0]
}

/// The files, read together.
#[derive(Debug, Clone)]
struct Files {
    kinds: Vec<MarkKind>,
    feet: Option<FeetRules>,
    placed: Vec<PlacedMark>,
    used: Used,
    paths: Paths,
    /// How the grass beside the streets glows, when its plant does.
    glow: Option<PlantGlow>,
    /// Which leaves and petals glow, and how (engine/leaf_lights.rs).
    leaves: Vec<[f32; 4]>,
}

fn known(kinds: &[MarkKind], id: &str) -> Result<(), String> {
    kinds.iter().any(|k| k.id == id).then_some(()).ok_or_else(|| format!("no kind of mark is called {id}"))
}

impl Files {
    fn feet(text: &str, kinds: &[MarkKind]) -> Result<FeetRules, String> {
        let f: FeetRules = ron::from_str(text).map_err(|e| e.to_string())?;
        for id in [&f.snow, &f.soft, &f.mud, &f.wet] {
            known(kinds, id)?;
        }
        if f.keep > 5000 {
            return Err("keep is at most 5000".into());
        }
        f.grass.check()?;
        Ok(f)
    }

    fn placed(text: &str, kinds: &[MarkKind]) -> Result<Vec<PlacedMark>, String> {
        let l: Vec<PlacedMark> = ron::from_str(text).map_err(|e| e.to_string())?;
        for p in &l {
            known(kinds, &p.kind)?;
            if p.at.iter().chain(&p.up).chain([&p.turn_deg]).any(|v| !v.is_finite()) || Vec3::from(p.up).length() < 0.01 {
                return Err(format!("{} at {:?}: every number must be finite and up must point somewhere", p.kind, p.at));
            }
        }
        Ok(l)
    }

    /// The data folder's files, each the shipped one when it is missing or does not read (said in the log).
    fn read() -> Self {
        let dir = humanity_core::storage::data_dir();
        let text = |b: &[u8]| std::str::from_utf8(b).map(str::to_string).map_err(|e| e.to_string());
        let kinds = load_data_or_embedded(&dir, KINDS, |b| MarkKind::parse(&text(b)?)).expect("the built-in marks/kinds.ron reads (a test reads it)");
        // A person's own kinds may have dropped one the shipped rules name: then feet leave nothing.
        let feet = load_data_or_embedded(&dir, FEET, |b| Self::feet(&text(b)?, &kinds)).ok();
        let placed = load_data_or_embedded(&dir, PLACED, |b| Self::placed(&text(b)?, &kinds));
        let used = load_data_or_embedded(&dir, USED, |b| signs_of_use::parse(&text(b)?, |id| known(&kinds, id).is_ok())).unwrap_or_default();
        let paths = load_data_or_embedded(&dir, PATHS, |b| Paths::parse(&text(b)?)).unwrap_or_default();
        let plants = std::fs::read_to_string(dir.join(PLANTS)).unwrap_or_default();
        let glow = Self::glow(&plants, &paths).unwrap_or_else(|e| {
            log::warn!("[Marks] {PLANTS}: {e}: the grass beside the streets does not glow");
            None
        });
        let leaves = PlantVisualRegistry::from_ron(&plants).map_err(|e| e.to_string()).and_then(|p| leaf_lights::table(&p)).unwrap_or_else(|e| {
            log::warn!("[Marks] {PLANTS}: {e}: no leaves glow");
            Vec::new()
        });
        Self { feet, placed: placed.unwrap_or_default(), used, kinds, paths, glow, leaves }
    }

    /// The row of the plants' file that the grass of `paths` names.
    fn glow(plants: &str, paths: &Paths) -> Result<Option<PlantGlow>, String> {
        let Some(grass) = &paths.grass else { return Ok(None) };
        PlantVisualRegistry::from_ron(plants).map_err(|e| e.to_string())?.glow(&grass.glow)
    }
}

/// A foot that came down this frame (engine/animation.rs), where the body is drawn: the home's frame
/// aboard, the render frame on a planet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Step {
    pub who: FigureKey,
    pub left: bool,
    /// The middle of the sole on the ground, the ground's up, and the way the foot points.
    pub at: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// How far over the ground the body stands: more than a little is a floor someone built.
    pub over_ground_m: f32,
}

/// Where a mark lies, in a frame that does not move under it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Lies {
    Home(Vec3, Quat),
    Planet { body: String, at: DVec3, turn: DQuat },
}

#[derive(Debug, Clone, PartialEq)]
struct Print {
    lies: Lies,
    kind: String,
    left: bool,
    seed: u16,
    strength: f32,
    /// The game's clock when it was made, seconds.
    at_s: f64,
}

/// What the soles carry, and how many steps it lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sole {
    Mud(u8),
    Wet(u8),
}

/// The prints there are, and what everybody's soles carry.
#[derive(Default)]
pub(crate) struct Marks {
    files: Option<Files>,
    prints: VecDeque<Print>,
    soles: HashMap<FigureKey, Sole>,
    /// The steps the grass still shows.
    tread: Tread,
    /// The grass beside the ship's streets.
    street_grass: StreetGrass,
    /// The lines on their sidewalks that show the way.
    ways: WayNets,
    /// The drawings on their roads.
    art: StreetArt,
    /// What moves along those lines.
    pub(crate) living: LivingLines,
    /// The paintings on the walls.
    pub(crate) paintings: WallArt,
    /// The papers on the notice boards.
    pub(crate) board_papers: BoardPapers,
    seed: u16,
    /// Showcase pin `marks`: a level's id.
    pub(crate) pin: Option<String>,
}

impl Marks {
    /// A file under data/marks/ or data/art/, or the plants', was saved: read them again on the next frame.
    pub(crate) fn reread(&mut self) {
        self.files = None;
        self.street_grass = StreetGrass::default();
        self.living.reread();
        self.ways = WayNets::default();
        self.art = StreetArt::default();
        self.paintings.reread();
        self.board_papers.reread();
    }

    /// What the grass of `body` leans away from now, for the frame it is drawn in (engine/tread.rs).
    pub(crate) fn underfoot(&self, body: &str, now_s: f64, eye_up: (Vec3, Vec3), place: impl Fn(DVec3) -> Vec3, turn: impl Fn(DVec3) -> Vec3) -> Option<Underfoot> {
        self.tread.underfoot(&self.files.as_ref()?.feet.as_ref()?.grass, None, body, now_s, eye_up, place, turn)
    }
}

/// What lies on the ground outdoors: how wet, how full the hollows, how deep the snow (metres).
type Cover = [f32; 3];

/// What a step leaves, and how strongly: `cover` is what lies on the ground it lands on (none on a floor).
/// The soles pick up what they stand in and give it back on the next floor, fainter each step.
fn leaves(r: &FeetRules, cover: Option<Cover>, sole: &mut Option<Sole>) -> Option<(String, f32)> {
    if let Some([wet, hollows, snow]) = cover {
        if snow >= r.snow_from_m {
            *sole = Some(Sole::Wet(r.clean_after_steps));
            return Some((r.snow.clone(), 1.0));
        }
        if hollows >= r.puddle_from || wet >= r.soft_from_wet {
            *sole = Some(Sole::Mud(r.clean_after_steps));
            return Some((r.soft.clone(), ((wet - r.soft_from_wet) / 0.3 + 0.4).clamp(0.0, 1.0)));
        }
        // Dry ground rubs the soles clean.
        *sole = None;
        return None;
    }
    let (kind, n) = match *sole {
        Some(Sole::Mud(n)) => (&r.mud, n),
        Some(Sole::Wet(n)) => (&r.wet, n),
        None => return None,
    };
    if n == 0 {
        *sole = None;
        return None;
    }
    *sole = Some(if matches!(sole, Some(Sole::Mud(_))) { Sole::Mud(n - 1) } else { Sole::Wet(n - 1) });
    Some((kind.clone(), f32::from(n) / f32::from(r.clean_after_steps.max(1))))
}

/// How much is left of a mark `age_s` old: all of it for the first half of its life, then less and less.
fn left_of(lasts_s: f32, age_s: f64) -> f32 {
    if lasts_s <= 0.0 {
        return 1.0;
    }
    (2.0 - 2.0 * age_s.max(0.0) as f32 / lasts_s).clamp(0.0, 1.0)
}

/// A mark's own frame: +Y along `up`, +Z along `ahead` as nearly as the surface lets it.
fn lying(up: Vec3, ahead: Vec3) -> Quat {
    let y = up.normalize_or(Vec3::Y);
    let z = (ahead - y * ahead.dot(y)).normalize_or(y.any_orthonormal_vector());
    Quat::from_mat3(&glam::Mat3::from_cols(y.cross(z), y, z))
}

/// The frames a thing can lie still in while the render frame moves under it, this frame.
pub(crate) struct Frames {
    home: crate::engine::state::HomeFrame,
    pub(crate) eye: Vec3,
    anchor: DVec3,
    /// Render to the planet's own frame.
    into: DQuat,
    /// The planet stood on, if any.
    pub(crate) body: Option<String>,
}

impl Frames {
    pub(crate) fn now(state: &EngineState) -> Self {
        Self {
            home: state.home_frame(),
            eye: state.camera.position,
            anchor: state.frame_lock_anchor,
            into: crate::engine::planet_build::frame_body_rot(state).inverse(),
            body: state.frame_lock_body.clone().filter(|_| state.gui_state.world.surface_altitude_m.is_some()),
        }
    }
    /// Where something at `at` in the render frame lies: on the planet stood on, or else in the home.
    pub(crate) fn lay(&self, at: Vec3, turn: Quat) -> Lies {
        match &self.body {
            Some(b) => Lies::Planet { body: b.clone(), at: self.anchor + self.into * (at - self.eye).as_dvec3(), turn: self.into * turn.as_dquat() },
            None => Lies::Home(self.home.to_home(at), self.home.rot.inverse() * turn),
        }
    }
    /// Where it is in the render frame now; none on another planet.
    pub(crate) fn to_render(&self, l: &Lies) -> Option<(Vec3, Quat)> {
        match l {
            Lies::Home(at, turn) => Some((self.home.to_render(*at), self.home.rot * *turn)),
            Lies::Planet { body, at, turn } => (Some(body) == self.body.as_ref()).then(|| {
                let out = self.into.inverse();
                (self.eye + (out * (*at - self.anchor)).as_vec3(), (out * *turn).as_quat())
            }),
        }
    }
}

/// This frame's marks, handed to the renderer. Call before the scene is drawn, with the scene's frames set.
pub(crate) fn run(state: &mut EngineState) {
    let steps = std::mem::take(&mut state.animation.report.steps);
    let l = level(state.marks.pin.as_deref().unwrap_or(&state.gui_state.prefs.settings.surface_marks));
    let (reach, most) = (l.reach_m, l.most);
    if most == 0 {
        state.marks.prints.clear();
        state.marks.tread.clear();
        if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
            g.renderer.set_surface_marks(&[], &[], &[]);
        }
        state.marks.living.none(&mut state.effects.player);
        return;
    }
    let now_s = clock_s(state);
    let at_rest = Frames::now(state);
    let (eye, body) = (at_rest.eye, &at_rest.body);
    let [wet, hollows, snow, _] = state.camera.cover[0];
    let snow = snow + state.ground_now.lasting_m;
    // Down on a planet the ship is far away.
    // In the numbers of the ring you are in, which turns with you; from outside, of the first.
    let ring = state.ring_turns.eye.unwrap_or(0);
    let ship = if body.is_none() { crate::engine::zone_view::plan_to_render(state, Some(ring)) } else { None };
    let things = if ship.is_some() { signs_of_use::on_paving(state, reach) } else { Vec::new() };
    let m = &mut state.marks;
    let files = m.files.get_or_insert_with(Files::read);

    for s in steps {
        let Some(rules) = &files.feet else { break };
        let outdoors = (body.is_some() && s.over_ground_m < ON_THE_GROUND_M).then_some([wet, hollows, snow]);
        if let (Some(b), Some(_)) = (body, outdoors) {
            if let Lies::Planet { at, turn, .. } = at_rest.lay(s.at, lying(s.up, s.ahead)) {
                m.tread.step(&rules.grass, b, (s.who, s.left), at, turn * DVec3::Z, now_s);
                state.snow.step(b, at, turn * DVec3::Z);
            }
        }
        if let Some(ship) = &ship {
            // Aboard, by where it is in the ship's plan, which does not move as somebody walks round the ring.
            let (at, ahead) = (at_rest.home.to_render(s.at), at_rest.home.turn_at(s.at) * s.ahead);
            let plan = ship.back();
            m.tread.step(&rules.grass, ABOARD, (s.who, s.left), plan.point(at.as_dvec3()), plan.turn * ahead.as_dvec3(), now_s);
        }
        let mut sole = m.soles.get(&s.who).copied();
        let left_behind = leaves(rules, outdoors, &mut sole);
        match sole {
            Some(c) => m.soles.insert(s.who, c),
            None => m.soles.remove(&s.who),
        };
        let Some((kind, strength)) = left_behind else { continue };
        // Deep snow has a hole there instead (engine/snow.rs).
        if outdoors.is_some() && kind == rules.snow && state.snow.lies() {
            continue;
        }
        let turn = lying(s.up, s.ahead);
        let lies = match body {
            Some(_) => at_rest.lay(s.at, turn),
            None => Lies::Home(s.at, turn),
        };
        m.seed = m.seed.wrapping_mul(25_173).wrapping_add(13_849);
        m.prints.push_back(Print { lies, kind, left: s.left, seed: m.seed, strength, at_s: now_s });
    }
    let kinds = &files.kinds;
    let find = |id: &str| kinds.iter().position(|k| k.id == id);
    m.prints.retain(|p| find(&p.kind).is_some_and(|k| left_of(kinds[k].lasts_s, now_s - p.at_s) > 0.0));
    while m.prints.len() > files.feet.as_ref().map_or(0, |f| f.keep) {
        m.prints.pop_front();
    }

    // Everything near the eye, in the render frame: the place's own wear, the fires' scorches, the prints.
    let to_render = |l: &Lies| at_rest.to_render(l);
    let sized = |k: &MarkKind, seed: u16| {
        let by = 1.0 + k.vary * (f32::from(seed % 997) / 498.0 - 1.0);
        (k.size_m.0 * by * 0.5, k.size_m.1 * by * 0.5)
    };
    let mut out: Vec<Mark> = Vec::new();
    let mut add = |k: usize, (pos, turn): (Vec3, Quat), left: bool, seed: u16, strength: f32, big: f32| {
        if pos.distance_squared(eye) < reach * reach {
            let (w, l) = sized(&kinds[k], seed);
            out.push(Mark { pos, turn, half: (w * big, l * big), kind: k as u8, shape: kinds[k].shape, left, seed, strength, sends: 0.0 });
        }
    };
    for (i, p) in files.placed.iter().enumerate() {
        let up = Vec3::from(p.up);
        let turn = lying(up, Quat::from_axis_angle(up.normalize(), p.turn_deg.to_radians()) * up.normalize().any_orthonormal_vector());
        if let (Some(k), Some(at)) = (find(&p.kind), to_render(&Lies::Home(p.at.into(), turn))) {
            add(k, at, false, (i as u16).wrapping_mul(7919).wrapping_add(31), 1.0, 1.0);
        }
    }
    // What people left round the benches and the taps.
    for s in things.iter().flat_map(|t| signs_of_use::round(&files.used, t)) {
        if let (Some(k), Some(at)) = (find(s.kind), to_render(&Lies::Home(s.at, lying(Vec3::Y, s.ahead)))) {
            add(k, at, false, s.seed, s.strength, 1.0);
        }
    }
    if let (Some(k), Some(b)) = (find(SCORCH), body) {
        for (at, _) in humanity_systems::construction::fires::places(&state.game_world.world, b) {
            let up = at.normalize_or(DVec3::Y).as_vec3();
            let seed = (at.x.to_bits() >> 20) as u16;
            if let Some(at) = to_render(&Lies::Planet { body: b.clone(), at, turn: lying(up, up.any_orthonormal_vector()).as_dquat() }) {
                add(k, at, false, seed, 1.0, 1.0);
            }
        }
    }
    // What the fountains throw past their pools (renderer/moving_water/, handed over just before this).
    for (kind, at, up, big, seed, left) in state.gpu.iter().flat_map(|g| g.renderer.moving_water.wet()) {
        if let Some(k) = find(kind) {
            add(k, (at, lying(up, Quat::from_axis_angle(up, f32::from(seed)) * up.any_orthonormal_vector())), false, seed, left, big);
        }
    }
    for p in &m.prints {
        if let (Some(k), Some(at)) = (find(&p.kind), to_render(&p.lies)) {
            add(k, at, p.left, p.seed, p.strength * left_of(kinds[k].lasts_s, now_s - p.at_s), 1.0);
        }
    }
    if state.marks.files.is_none() {
        return;
    }
    let mut ways = std::mem::take(&mut state.marks.ways);
    let mut drawings = std::mem::take(&mut state.marks.art);
    let Some(files) = &mut state.marks.files else { return };
    leaf_lights::lit(&mut files.leaves, state.gui_state.prefs.settings.plant_glow);
    let Some(files) = &state.marks.files else { return };
    let here = if ship.is_some() { crate::engine::zone_view::sidewalks_here(state) } else { None };
    // The drawings on the streets lie under all that came after them.
    let art = files.paths.art.as_ref();
    if let (Some(ship), Some(here), Some(art)) = (&ship, &here, art) {
        out.splice(0..0, drawn(&*state, &drawings, (art, &files.kinds), ship, here, reach));
    }
    if let (Some(ship), Some(_)) = (&ship, &here) {
        out.extend(fallen(&state.marks.living, &files.kinds, ship, state.zone_view.lamps_lit));
    }
    // The nearest ones, still oldest first, so a fresh print lies over an old one.
    if out.len() > most {
        let mut far: Vec<f32> = out.iter().map(|m| m.pos.distance_squared(eye)).collect();
        let (_, limit, _) = far.select_nth_unstable_by(most - 1, f32::total_cmp);
        let limit = *limit;
        out.retain(|m| m.pos.distance_squared(eye) <= limit);
        out.truncate(most);
    }
    let s = &state.gui_state.prefs.settings;
    let grass = here.as_ref().map(|_| GrassNow::at(files.glow.as_ref(), files.paths.grass.as_ref().map_or([1.0; 3], Grass::mean), s.plant_glow, (s.grass_density, s.grass_detail)));
    let paths = here.map_or_else(Vec::new, |h| {
        let h = Here { layers: &l.art, ..h };
        ways.lay(&*state, &h, files.paths.ways.as_ref(), files.paths.towns);
        files.paths.rows(&h, grass.as_ref(), &ways.nets, &ways.names)
    });
    if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
        if art.is_some() {
            if let Some(rows) = drawings.pictures(g.renderer.surface_marks.has_art) {
                g.renderer.set_surface_art(rows);
            }
        }
        g.renderer.set_surface_marks(&out, &files.kinds, &paths);
        if !paths.is_empty() && !files.leaves.is_empty() {
            g.renderer.set_leaf_lights(&files.leaves);
        }
    }
    state.marks.ways = ways;
    state.marks.art = drawings;
    if let (Some(ship), Some(now)) = (&ship, grass) {
        beside_the_streets(state, ship, &now, now_s);
    }
    match ship.filter(|_| l.art.contains(&Layer::Living)) {
        Some(ship) => along_the_lines(state, &ship, now_s),
        None => state.marks.living.none(&mut state.effects.player),
    }
}

/// The clock prints fade by and grass stands up by: real seconds, since somebody watches them (tests/game_clock_lint.rs).
fn clock_s(state: &EngineState) -> f64 {
    state.start_time.elapsed().as_secs_f64()
}

/// The ship's day, counted on from its first, with its fraction.
pub(crate) fn days(state: &EngineState) -> f64 {
    state.data_store.get::<std::sync::Mutex<GameTime>>("game_time").and_then(|m| m.lock().ok()).map_or(0.0, |t| t.elapsed_seconds / t.seconds_per_day())
}

/// The drawings on the streets within `reach` of the eye, in the render frame. One drawn with a kind the file does not have is left out.
fn drawn(state: &EngineState, drawings: &StreetArt, (art, kinds): (&Art, &[MarkKind]), ship: &Pose, here: &Here, reach: f32) -> Vec<Mark> {
    let days = days(state);
    let with: Vec<(Option<usize>, f32)> = art.with.iter().map(|w| (kinds.iter().position(|k| k.id == w.kind && k.shape == Shape::Art), w.sends())).collect();
    let to_render = |d: DVec3| (ship.turn * d).as_vec3();
    let laid = drawings.near(art, &state.zone_view.streets(), ship.back().point(here.eye.as_dvec3()), f64::from(reach), days);
    laid.into_iter()
        .filter_map(|l| Some((with[l.with].0? as u8, with[l.with].1, l)))
        .map(|(kind, sends, l)| Mark {
            pos: ship.point(l.at).as_vec3(),
            turn: lying(to_render(l.up), to_render(l.ahead)),
            half: l.half,
            kind,
            shape: Shape::Art,
            left: l.mirrored,
            seed: l.picture,
            // They come up out of the distance instead of all at once.
            strength: l.left * (4.0 * (1.0 - ship.point(l.at).as_vec3().distance(here.eye) / reach)).clamp(0.0, 1.0),
            sends: if l.glows { sends } else { 0.0 },
        })
        .collect()
}

/// The light under the glass over the avenues (engine/living_strings.rs), where the last frame hung it: in the plan's metres, so it stands
/// still as the eye moves. `lit`: how far the streets' lamps are up; by day it is the day's own light, dyed, and after dark the lanterns'.
fn fallen(living: &LivingLines, kinds: &[MarkKind], ship: &Pose, lit: f32) -> Vec<Mark> {
    let to_render = |d: DVec3| (ship.turn * d).as_vec3();
    let mut out = Vec::new();
    for (kind, casts) in &living.casts {
        let Some(k) = kinds.iter().position(|k| k.id == *kind && k.shape == Shape::Light) else { continue };
        out.extend(casts.iter().map(|c| Mark {
            pos: ship.point(c.at).as_vec3(),
            turn: lying(to_render(c.up), to_render(c.ahead)),
            half: (c.half_m, c.half_m),
            kind: k as u8,
            shape: Shape::Light,
            left: c.petals,
            seed: dye_bits(c.dye),
            strength: c.by_day * (1.0 - lit),
            sends: light::units(c.after_dark * lit, [1.0; 3]),
        }));
    }
    out
}

/// What moves along the lines on the sidewalks (engine/living_lines.rs), placed for this frame.
fn along_the_lines(state: &mut EngineState, ship: &Pose, now_s: f64) {
    let mut living = std::mem::take(&mut state.marks.living);
    let still = state.gui_state.prefs.settings.reduce_motion;
    let (eye, plan, up, ahead) = seen_from(state, ship);
    let rings = state.zone_view.streets();
    // What lives on the lines goes by the trams' clock, real seconds and the same for everybody, not by the world's: at a day in
    // twenty minutes the little trains shot past at 24 m/s and left no steam (BUG-886, 2026-12-28).
    let lines_s = state.trams.now_s().rem_euclid(1.0e7);
    let m = &state.marks;
    match m.files.as_ref().and_then(|f| Some((f, f.paths.ways.as_ref()?))) {
        Some((files, ways)) => {
            let on: Vec<OnRing> = rings.iter().zip(&m.ways.nets).zip(&m.ways.left).map(|((on, net), left)| OnRing { on: *on, net, left }).collect();
            let feet = files.feet.as_ref().and_then(|f| m.tread.underfoot(&f.grass, None, ABOARD, now_s, (eye, up), |p| ship.point(p).as_vec3(), |d| (ship.turn * d).as_vec3()));
            let walked = |at: Vec3, up: Vec3| feet.as_ref().map_or(0.0, |f| f.lean(at, up).length());
            let seen = living_lines::Seen { eye: plan, looks: (eye, ahead), to_render: ship, home: state.home_frame(), now_s: (!still).then_some(lines_s), walked: &walked, lamps: state.zone_view.street_lamps() };
            living.step(Living::read, (ways, &m.ways.names), &on, &seen, &mut state.effects.player);
        }
        None => living.none(&mut state.effects.player),
    }
    state.marks.living = living;
}

/// The eye in render space and in the ship's plan, up from the street there and the way it looks, both in render space.
fn seen_from(state: &EngineState, ship: &Pose) -> (Vec3, DVec3, Vec3, Vec3) {
    let eye = state.camera.effective_position();
    let plan = ship.back().point(eye.as_dvec3());
    // Up is toward the axis.
    let up = (ship.turn * DVec3::new(0.0, -plan.y, -plan.z).normalize_or(DVec3::Y)).as_vec3();
    let v = state.camera.view_matrix();
    (eye, plan, up, -Vec3::new(v.x_axis.z, v.y_axis.z, v.z_axis.z))
}

/// The grass beside the ship's streets, handed to the renderer.
fn beside_the_streets(state: &mut EngineState, ship: &Pose, now: &GrassNow, now_s: f64) {
    let (eye, plan, up, ahead) = seen_from(state, ship);
    if state.gui_state.build.showroom_active {
        // The ship is not drawn round the figure of the Characters screen.
        if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
            g.renderer.set_grass_aboard(&[], [0.0; 3]);
        }
        return;
    }
    let (rings, open) = (state.zone_view.streets(), state.zone_view.open_strips());
    let (laid, home) = (crate::engine::plot_gardens::front_walks(), state.home_frame());
    let walks = crate::engine::street_grass::Walks { laid: &laid, home };
    let m = &mut state.marks;
    let Some(files) = &m.files else { return };
    let Some(grass) = files.paths.grass.as_ref().filter(|_| now.cover > 0.0) else { return };
    let glow = files.glow.as_ref().filter(|_| now.sends > 0.0);
    let feet = files.feet.as_ref().and_then(|f| m.tread.underfoot(&f.grass, glow, ABOARD, now_s, (eye, up), |p| ship.point(p).as_vec3(), |d| (ship.turn * d).as_vec3()));
    let times = files.glow.map_or(1.0, |g| g.step);
    let tufts = m.street_grass.place((grass, &files.paths.shines, open), &rings, plan, (ship, &walks), (eye, ahead), (now.cover, times), feet.as_ref());
    if let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) {
        g.renderer.set_grass_aboard(&tufts, [now.sends * times; 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::embedded_data::{MARKS_FEET_RON, MARKS_KINDS_RON, MARKS_PATHS_RON, MARKS_PLACED_RON};

    fn shipped() -> Files {
        let kinds = MarkKind::parse(MARKS_KINDS_RON).unwrap();
        Files { feet: Some(Files::feet(MARKS_FEET_RON, &kinds).unwrap()), placed: Files::placed(MARKS_PLACED_RON, &kinds).unwrap(), used: Used::default(), kinds, paths: Paths::parse(MARKS_PATHS_RON).unwrap(), glow: None, leaves: Vec::new() }
    }

    /// Someone walks through snow, over wet soil and in at the door: prints of each, then muddy ones on
    /// the floor that get fainter and stop.
    #[test]
    fn prints_follow_a_walk_from_the_snow_to_the_floor() {
        let r = shipped().feet.unwrap();
        let mut sole = None;
        assert_eq!(leaves(&r, Some([0.0, 0.0, 0.0]), &mut sole), None, "dry ground takes none");
        assert_eq!(leaves(&r, Some([0.5, 0.0, 0.05]), &mut sole), Some((r.snow.clone(), 1.0)));
        assert_eq!(leaves(&r, None, &mut sole).unwrap().0, r.wet, "snow melts off the soles indoors");
        assert_eq!(leaves(&r, Some([0.8, 0.0, 0.0]), &mut sole).unwrap().0, r.soft);
        let floor: Vec<f32> = std::iter::from_fn(|| leaves(&r, None, &mut sole).map(|(k, s)| { assert_eq!(k, r.mud); s })).collect();
        assert_eq!(floor.len(), usize::from(r.clean_after_steps));
        assert!(floor.windows(2).all(|w| w[1] < w[0]), "{floor:?}");
        assert_eq!(sole, None);
        leaves(&r, Some([0.8, 0.0, 0.0]), &mut sole);
        leaves(&r, Some([0.0, 0.0, 0.0]), &mut sole);
        assert_eq!(leaves(&r, None, &mut sole), None, "dry ground rubbed them clean");
    }

    #[test]
    fn a_mark_fades_over_the_second_half_of_its_life() {
        assert_eq!(left_of(0.0, 1.0e9), 1.0);
        assert_eq!(left_of(100.0, 49.0), 1.0);
        assert!((left_of(100.0, 75.0) - 0.5).abs() < 1.0e-4);
        assert_eq!(left_of(100.0, 101.0), 0.0);
    }

    /// A mark lies flat on a floor, a slope and a wall, and points the way it was told to.
    #[test]
    fn a_mark_lies_flat_on_what_it_is_on() {
        for (up, ahead) in [(Vec3::Y, Vec3::X), (Vec3::new(0.5, 0.8, -0.2).normalize(), Vec3::Z), (Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Y)] {
            let q = lying(up, ahead);
            assert!((q * Vec3::Y - up).length() < 1.0e-5, "{up}");
            let along = ahead - up * ahead.dot(up);
            if along.length() > 0.01 {
                assert!((q * Vec3::Z - along.normalize()).length() < 1.0e-5, "{up} {ahead}");
            }
            assert!((q * Vec3::X).cross(q * Vec3::Y).dot(q * Vec3::Z) > 0.999, "not mirrored");
        }
    }

    #[test]
    fn rules_that_name_no_kind_are_refused() {
        let f = shipped();
        assert!(f.kinds.iter().any(|k| k.id == SCORCH));
        assert!(!f.placed.is_empty());
        assert!(Files::feet(&MARKS_FEET_RON.replace("print_snow", "print_sand"), &f.kinds).unwrap_err().contains("print_sand"));
        assert!(Files::feet(&MARKS_FEET_RON.replace("over_deg: ", "over_deg: 9"), &f.kinds).unwrap_err().contains("over_deg"));
        assert!(Files::placed("[(kind: \"jam\", at: (0.0, 0.0, 0.0))]", &f.kinds).unwrap_err().contains("jam"));
        assert!(Files::placed("[(kind: \"mud\", at: (0.0, 0.0, 0.0), up: (0.0, 0.0, 0.0))]", &f.kinds).is_err());
    }
}
