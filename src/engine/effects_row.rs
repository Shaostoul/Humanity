//! The effects row: every effect in the game on a stand along the first street outside the home
//! (2026-12-22, docs/design/visual-effects.md section 3a). The operator: "Let's implement everything
//! and along that first street outside the player home let's do all the particle effects in a line so
//! we can see them all in action. We could also allow adjusting properties of the effects. Or we
//! could have several rows with various property settings."
//!
//! Permanent developer tooling, in Developer mode only (`Capability::DevTools`): a player's street
//! is a street.
//!
//! WHERE. `data/dev/effects_row.ron`, read live: stretches of the street, the rows and how each
//! changes an effect, and how an effect too big for a stand is shown on one. Metres are measured
//! from the player's own plot and the street its door opens on ([`Street`]), so the row stands at
//! whichever plot is theirs, and it is drawn and heard in the home's own frame.
//!
//! WHAT. One stand for each effect in each row, in the order of their shown names; an effect added
//! to `data/particles.ron` gets its stands the moment the file is saved. The panel a stand opens
//! (gui/effects_row.rs) changes the effect's LIVE row (`particle_defs::EffectDefs`), so the change is
//! on all three of its stands and everywhere else it plays, the same frame; Save writes it.
//!
//! COST. Each stand's processor time is read as it runs (`Emitter::cpu_ms`). Graphics time is read
//! one stand at a time, round the row ([`Measure`]): that stand's particles are drawn in a pass of
//! their own for [`MEASURE_FRAMES`] frames. The signs are one picture, painted when a word on it
//! changes. Away from the street nothing of the row runs, is drawn or is kept.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use serde::Deserialize;

use crate::engine::state::EngineState;
use crate::gui::effects_row::{ms_words, OpenStand, RowAsk};
use crate::gui::screen_surface::ScreenSurface;
use crate::renderer::mesh::Mesh;
use crate::renderer::particles::{EmitterDef, EmitterId, Space};
use crate::renderer::RenderObject;
use humanity_core::i18n;
use humanity_core::vertex::Vertex;

/// The file, under the data folder.
pub const FILE: &str = "dev/effects_row.ron";

/// How many frames in a row one stand's graphics time is read for before the next stand's turn: the
/// timers answer a few frames late and the shown value is smoothed over several more.
const MEASURE_FRAMES: u32 = 30;

/// The graphics pass the measured stand is drawn in (renderer/overlay_draw.rs).
const MEASURE_PASS: &str = "gpu.particles_one";

/// One sign's part of the signs' picture, in pixels, and how many stand side by side in it.
const SIGN_PX: (u32, u32) = (256, 272);
const SIGNS_ACROSS: u32 = 16;

fn one() -> f32 {
    1.0
}

/// A line of stands, and what it multiplies in every effect.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    /// Its words, a key in data/i18n/en.json.
    name: String,
    out_m: f32,
    #[serde(default = "one")]
    amount: f32,
    #[serde(default = "one")]
    size: f32,
    #[serde(default = "one")]
    speed: f32,
    #[serde(default = "one")]
    life: f32,
    #[serde(default = "one")]
    light: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stretch {
    from: f32,
    to: f32,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    width: f32,
    height: f32,
    depth: f32,
}

/// How one effect is shown on its stands.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Shown {
    up_m: f32,
    /// Which way it goes; no way at all (0, 0, 0) is the way the effect itself goes.
    point: (f32, f32, f32),
    amount: f32,
    size: f32,
    speed: f32,
    life: f32,
}

impl Default for Shown {
    fn default() -> Self {
        Self { up_m: 0.05, point: (0.0, 0.0, 0.0), amount: 1.0, size: 1.0, speed: 1.0, life: 1.0 }
    }
}

/// The whole file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    show_within_m: f32,
    stretches: Vec<Stretch>,
    spacing_m: f32,
    rows: Vec<Row>,
    burst_every_s: f32,
    stand: Block,
    reach_m: f32,
    widest_m: f32,
    #[serde(default)]
    effects: BTreeMap<String, Shown>,
}

impl Plan {
    fn parse(text: &str) -> Result<Self, String> {
        let p: Plan = humanity_core::data_parse::parse_ron(text.as_bytes())?;
        let good = |v: f32| v.is_finite() && v > 0.0;
        if p.rows.is_empty() || p.stretches.is_empty() {
            return Err("it needs at least one row and one stretch of street".into());
        }
        if !good(p.spacing_m) || !good(p.show_within_m) || !good(p.stand.width) || !good(p.stand.height) || !good(p.stand.depth) || !good(p.widest_m) {
            return Err("spacing_m, show_within_m, widest_m and the stand's sizes must be more than nothing".into());
        }
        if p.stretches.iter().map(|s| (s.to - s.from).abs()).sum::<f32>() < 0.5 {
            return Err("its stretches have no length".into());
        }
        if let Some(r) = p.rows.iter().find(|r| !i18n::has(&r.name)) {
            return Err(format!("the row name {:?} is not a key in data/i18n/en.json", r.name));
        }
        Ok(p)
    }

    /// Where the stands of `n` effects go, in metres along the street: every stretch filled from its
    /// start, at `spacing_m`, or closer together when they would not all fit.
    fn along(&self, n: usize) -> Vec<f32> {
        let mut spacing = self.spacing_m;
        loop {
            let mut out = Vec::with_capacity(n);
            for s in &self.stretches {
                let (len, way) = ((s.to - s.from).abs(), (s.to - s.from).signum());
                let fit = (len / spacing).floor() as usize + 1;
                out.extend((0..fit.min(n - out.len())).map(|i| s.from + way * spacing * i as f32));
            }
            if out.len() >= n {
                return out;
            }
            spacing *= 0.95;
        }
    }

    /// An effect as one row shows it on its stand.
    fn on_stand(&self, id: &str, live: &EmitterDef, row: &Row) -> EmitterDef {
        let shown = self.effects.get(id).cloned().unwrap_or_default();
        let amount = (shown.amount * row.amount).max(0.0);
        let count = |n: usize| if n == 0 { 0 } else { ((n as f32 * amount).ceil() as usize).max(1) };
        let (size, speed, life) = (shown.size * row.size, shown.speed * row.speed, shown.life * row.life);
        EmitterDef {
            max_particles: count(live.max_particles),
            burst: count(live.burst),
            spawn_rate: live.spawn_rate * amount,
            size_start: live.size_start * size,
            size_end: live.size_end * size,
            speed_min: live.speed_min * speed,
            speed_max: live.speed_max * speed,
            lifetime_min: live.lifetime_min * life,
            lifetime_max: live.lifetime_max * life,
            emissive: live.emissive * row.light,
            direction: if shown.point == (0.0, 0.0, 0.0) { live.direction } else { shown.point.into() },
            spawn_radius: live.spawn_radius.min(self.widest_m),
            ..live.clone()
        }
    }

    /// Whether an effect is shown smaller, slower or thinner on its stands than it is in the game.
    fn shown_smaller(&self, id: &str, live: &EmitterDef) -> bool {
        live.spawn_radius > self.widest_m || self.effects.get(id).is_some_and(|s| s.amount < 1.0 || s.size < 1.0 || s.speed < 1.0 || s.life < 1.0)
    }
}

/// The street the player's own door opens on, in the home's metres.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Street {
    /// The plot's corner on the street's side, on the floor.
    corner: Vec3,
    /// Which way along x the street lies from the plot: -1 or 1.
    out: f32,
}

impl Street {
    /// The street of the player's own plot; None with the home put away or on no plot, or where the
    /// door opens on no zone beside the plot.
    fn of(ship: &humanity_ship::ship_structure::ShipStructure) -> Option<Self> {
        let plot = ship.home_plot()?;
        let street = ship.zones.iter().find(|z| z.id == plot.door.zone)?;
        let (lo, hi) = plot.aabb();
        let middle = street.origin.0 + street.body.width * 0.5;
        let out = if middle <= lo.x { -1.0 } else if middle >= hi.x { 1.0 } else { return None };
        Some(Self { corner: Vec3::new(if out < 0.0 { lo.x } else { hi.x }, lo.y, lo.z), out })
    }

    fn at(&self, along: f32, out_m: f32) -> Vec3 {
        self.corner + Vec3::new(self.out * out_m, 0.0, along)
    }
}

/// One stand.
struct Stand {
    effect: String,
    row: usize,
    /// Its foot, in home metres.
    foot: Vec3,
    emitter: EmitterId,
    gpu_ms: Option<f32>,
}

/// Whose graphics time is being read.
#[derive(Clone, Copy, Default)]
struct Measure {
    stand: usize,
    frames: u32,
    /// It has just gone off: an effect that goes off now and then is timed then, and not in between,
    /// when there is nothing of it to draw.
    gone_off: bool,
    /// Whose turn it is after the last steady one.
    next: usize,
}

/// The row's things on the graphics card.
struct Drawn {
    signs: ScreenSurface,
    /// Every stand's block, and every stand's two faces with their signs, as one mesh each.
    blocks: usize,
    faces: usize,
    sign_material: usize,
    /// The words the picture was last painted with.
    words: Vec<[String; 4]>,
    /// The stands' feet the meshes were built for.
    feet: Vec<Vec3>,
}

/// The row, as the engine keeps it.
#[derive(Default)]
pub(crate) struct EffectsRow {
    plan: Option<Plan>,
    street: Option<Street>,
    stands: Vec<Stand>,
    /// The effects' version the stands' own copies were worked out from.
    from_version: u64,
    measure: Measure,
    burst_wait_s: f32,
    next_burst: usize,
    words_wait_s: f32,
    drawn: Option<Drawn>,
    block_material: Option<usize>,
    /// A rig's crowd: the same effect many times over, to see what fifty cost.
    crowd: Vec<EmitterId>,
}

impl EffectsRow {
    /// The emitter whose graphics time is read this frame.
    pub(crate) fn measured(&self) -> Option<EmitterId> {
        self.stands.get(self.measure.stand).map(|s| s.emitter)
    }
}

/// An effect's shown name: its own words, or its id with the underscores gone for one nobody has
/// named yet (a mod's).
pub(crate) fn effect_name(id: &str) -> String {
    let key = format!("effects_row.name.{id}");
    if i18n::has(&key) {
        return i18n::t_dyn(&key).to_string();
    }
    let words = id.replace('_', " ");
    let mut c = words.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The file was saved while the game runs (engine/hot_reload_gates.rs): the row is laid out again. A
/// file that does not read is refused, loudly in the log, and the row stays as it was.
pub(crate) fn reload(state: &mut EngineState) {
    match std::fs::read_to_string(state.data_dir.join(FILE)).map_err(|e| e.to_string()).and_then(|t| Plan::parse(&t)) {
        Ok(p) => {
            humanity_core::embedded_data::note_reads_again(FILE);
            clear(state);
            state.effects_row.plan = Some(p);
            log::info!("data/{FILE} was saved: the effects row is laid out again");
        }
        Err(e) => {
            log::error!("data/{FILE} was saved but cannot be read ({e}): the effects row stays as it was");
            humanity_core::embedded_data::note_refused(FILE, &e);
        }
    }
}

/// `data/particles.ron` was saved while the game runs.
pub(crate) fn reload_effects(state: &mut EngineState) {
    if state.particle_system.defs.reload(&state.data_dir).is_ok() {
        // An open panel shows the row as it is now.
        let defs = &state.particle_system.defs;
        if let Some(o) = &mut state.gui_state.world_dev.effects_row.open {
            if let Some(live) = defs.get(&o.effect) {
                o.def = live.clone();
            }
        }
    }
}

/// Take the stands down: their emitters, their signs, their meshes' use.
fn clear(state: &mut EngineState) {
    let row = &mut state.effects_row;
    for id in row.stands.drain(..).map(|s| s.emitter).chain(row.crowd.drain(..)) {
        state.particle_system.remove(id);
    }
    row.street = None;
    row.measure = Measure::default();
    if let Some(d) = &mut row.drawn {
        // The meshes and the picture stay to be used again: a renderer slot is never given back.
        d.feet.clear();
        d.words.clear();
    }
    let g = &mut state.gui_state.world_dev.effects_row;
    g.open = None;
    g.prompt.clear();
    g.here = false;
}

/// Once a frame while the world is drawn, before the particles' step (engine/frame_particles.rs).
pub(crate) fn frame(state: &mut EngineState, dt: f32) {
    let street = state
        .gui_state
        .build
        .ship_structure
        .as_ref()
        .filter(|_| {
            let g = &state.gui_state;
            state.gui_state.prefs.settings.effects_row
                && g.prefs.settings.play_mode.allows(crate::config::Capability::DevTools)
                && !g.build.showroom_active
                && !g.build.construction_active
        })
        .and_then(Street::of);
    let Some(street) = street else {
        if !state.effects_row.stands.is_empty() {
            clear(state);
        }
        asks(state);
        return;
    };
    if state.effects_row.plan.is_none() {
        match humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, Plan::parse) {
            Ok(p) => state.effects_row.plan = Some(p),
            Err(_) => return,
        }
    }
    let eye = state.home_frame().to_home(state.camera.position);
    let near = {
        let plan = state.effects_row.plan.as_ref().expect("read above");
        // To the nearest of the stretches, not to its middle: the row can be long.
        let nearest = plan.stretches.iter().map(|s| {
            let along = (eye.z - street.corner.z).clamp(s.from.min(s.to), s.from.max(s.to));
            eye.distance(street.at(along, plan.rows[0].out_m))
        });
        nearest.fold(f32::INFINITY, f32::min) <= plan.show_within_m
    };
    state.gui_state.world_dev.effects_row.here = true;
    if !near {
        if !state.effects_row.stands.is_empty() {
            clear(state);
            state.gui_state.world_dev.effects_row.here = true;
        }
        asks(state);
        return;
    }
    lay_out(state, street);
    asks(state);
    edits(state);
    bursts(state, dt);
    measure(state);
    prompt(state);
}

/// Stand the row up, or again when the street, the effects or their number changed, and work out
/// every stand's own copy of its effect when an effect changed.
fn lay_out(state: &mut EngineState, street: Street) {
    let defs = &state.particle_system.defs;
    let mut ids: Vec<(String, String)> = defs.ids().map(|id| (effect_name(id).to_lowercase(), id.to_string())).collect();
    ids.sort();
    let row = &mut state.effects_row;
    let plan = row.plan.as_ref().expect("read by the caller");
    let same = row.street == Some(street) && row.stands.len() == ids.len() * plan.rows.len() && ids.iter().zip(row.stands.chunks(plan.rows.len())).all(|((_, id), s)| s[0].effect == *id);
    if !same {
        for id in row.stands.drain(..).map(|s| s.emitter) {
            state.particle_system.remove(id);
        }
        for ((_, id), along) in ids.iter().zip(plan.along(ids.len())) {
            for (r, line) in plan.rows.iter().enumerate() {
                let foot = street.at(along, line.out_m);
                let up = plan.effects.get(id).map_or(Shown::default().up_m, |s| s.up_m);
                let emitter = state.particle_system.start(id, foot + Vec3::Y * (plan.stand.height + up), Space::Home);
                if let Some(e) = state.particle_system.get_mut(emitter) {
                    e.floor = Some(foot.y);
                }
                row.stands.push(Stand { effect: id.clone(), row: r, foot, emitter, gpu_ms: None });
            }
        }
        row.street = Some(street);
        row.from_version = 0;
        row.measure = Measure::default();
        log::info!("[Effects row] {} effects on {} stands along the street", ids.len(), row.stands.len());
    }
    let version = state.particle_system.defs.version();
    if row.from_version != version {
        row.from_version = version;
        for s in &row.stands {
            let Some(live) = state.particle_system.defs.get(&s.effect) else { continue };
            let own = plan.on_stand(&s.effect, live, &plan.rows[s.row]);
            if let Some(e) = state.particle_system.get_mut(s.emitter) {
                e.streams = own.burst == 0;
                e.own = Some(own);
            }
        }
    }
    let stopped = state.gui_state.world_dev.effects_row.stopped;
    for s in &row.stands {
        if let Some(e) = state.particle_system.get_mut(s.emitter) {
            // Stopped, it sends nothing more out and stays, so Start has it back in place.
            e.streams = !stopped && e.own.as_ref().is_some_and(|d| d.burst == 0);
        }
    }
}

/// What the panel and the Dev page asked for.
fn asks(state: &mut EngineState) {
    for ask in std::mem::take(&mut state.gui_state.world_dev.effects_row.asks) {
        let mut said = None;
        match ask {
            RowAsk::Save(id) => {
                let saved = state.particle_system.defs.save(&state.data_dir, &id);
                said = Some(match &saved {
                    Ok(()) => i18n::tf("effects_row.saved", &[("effect", &effect_name(&id))]),
                    Err(e) => i18n::tf("effects_row.not_saved", &[("why", e)]),
                });
                if let Err(e) = saved {
                    log::error!("[Effects row] {id} was not saved: {e}");
                }
            }
            RowAsk::PutBack(id) => {
                state.particle_system.defs.put_back(&id);
                if let (Some(o), Some(live)) = (&mut state.gui_state.world_dev.effects_row.open, state.particle_system.defs.get(&id)) {
                    o.def = live.clone();
                }
                said = Some(i18n::tf("effects_row.put_back_done", &[("effect", &effect_name(&id))]));
            }
            RowAsk::GoThere => go_there(state, 0),
        }
        if let (Some(said), Some(o)) = (said, &mut state.gui_state.world_dev.effects_row.open) {
            o.note = said;
        }
    }
}

/// Stand the player in front of the nth effect's stands, looking at them.
fn go_there(state: &mut EngineState, n: usize) {
    let Some(plan) = state.effects_row.plan.clone().or_else(|| humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, Plan::parse).ok()) else { return };
    let Some(street) = state.gui_state.build.ship_structure.as_ref().and_then(Street::of) else { return };
    let effects = state.particle_system.defs.ids().count();
    let along = plan.along(effects.max(1));
    let n = n.min(along.len() - 1);
    // Step back from the stand toward the start of its stretch (the gate), and face along the street.
    let way = plan.stretches.iter().find(|s| along[n] >= s.from.min(s.to) - 0.01 && along[n] <= s.from.max(s.to) + 0.01).map_or(1.0, |s| (s.to - s.from).signum());
    let middle = plan.rows[plan.rows.len() / 2].out_m;
    let eye = street.at(along[n] - way * 2.4, middle) + Vec3::Y * 1.7;
    let eye = state.home_frame().to_render(eye);
    crate::engine::home_plot::put_player_at(state, eye);
    state.camera.yaw = if way > 0.0 { std::f32::consts::PI } else { 0.0 };
    state.camera.pitch = -0.15;
}

/// The open panel's changes go to the effect's live row, and what the panel shows comes from it.
fn edits(state: &mut EngineState) {
    let Some(o) = &mut state.gui_state.world_dev.effects_row.open else { return };
    let defs = &mut state.particle_system.defs;
    defs.set(&o.effect, o.def.clone());
    o.changed = defs.edited(&o.effect);
    let row = &state.effects_row;
    let Some(s) = row.stands.iter().find(|s| s.effect == o.effect && s.row == o.row) else {
        state.gui_state.world_dev.effects_row.open = None;
        return;
    };
    o.gpu_ms = s.gpu_ms;
    if let Some(e) = state.particle_system.get_mut(s.emitter) {
        (o.cpu_ms, o.alive) = (e.cpu_ms, e.alive());
    }
}

/// The bursts take turns: one stand at a time, and only when the whole screen may flash
/// (renderer/flash_guard.rs).
fn bursts(state: &mut EngineState, dt: f32) {
    let row = &mut state.effects_row;
    row.burst_wait_s -= dt;
    if row.burst_wait_s > 0.0 || state.gui_state.world_dev.effects_row.stopped {
        return;
    }
    let defs = &state.particle_system.defs;
    let waiting: Vec<usize> = (0..row.stands.len()).filter(|i| goes_off(defs, &row.stands[*i])).collect();
    if waiting.is_empty() || !crate::renderer::flash_guard::may_flash() {
        return;
    }
    let i = waiting[row.next_burst % waiting.len()];
    state.particle_system.burst(row.stands[i].emitter);
    if open_stand(row, &state.gui_state).is_none_or(|o| o == i) {
        row.measure = Measure { stand: i, frames: 0, gone_off: true, ..row.measure };
    }
    row.next_burst = (row.next_burst + 1) % waiting.len();
    row.burst_wait_s = row.plan.as_ref().map_or(1.6, |p| p.burst_every_s.max(0.4));
}

/// Whether a stand's effect goes off all at once, now and then.
fn goes_off(defs: &crate::renderer::particles::EffectDefs, s: &Stand) -> bool {
    defs.get(&s.effect).is_some_and(|d| d.burst > 0)
}

/// The stand whose panel is open.
fn open_stand(row: &EffectsRow, gui: &crate::gui::GuiState) -> Option<usize> {
    let o = gui.world_dev.effects_row.open.as_ref()?;
    row.stands.iter().position(|s| s.effect == o.effect && s.row == o.row)
}

/// Read the graphics time of one stand after another; of the open one alone while a panel is open.
fn measure(state: &mut EngineState) {
    let row = &mut state.effects_row;
    row.measure.frames += 1;
    if row.stands.is_empty() || row.measure.frames < MEASURE_FRAMES {
        return;
    }
    let costs = humanity_core::frame_costs::snapshot();
    let (n, defs) = (row.stands.len(), &state.particle_system.defs);
    let i = row.measure.stand.min(n - 1);
    if row.measure.gone_off || !goes_off(defs, &row.stands[i]) {
        row.stands[i].gpu_ms = costs.gpu_measurable(MEASURE_PASS).then(|| costs.value(MEASURE_PASS) as f32);
    }
    let next = (1..=n).map(|k| (row.measure.next + k) % n).find(|j| !goes_off(defs, &row.stands[*j])).unwrap_or(0);
    row.measure = Measure { stand: open_stand(row, &state.gui_state).unwrap_or(next), frames: 0, gone_off: false, next };
    let g = &mut state.gui_state.world_dev.effects_row;
    g.total_gpu_ms = row.stands.iter().map(|s| s.gpu_ms).sum::<Option<f32>>();
    let particles = &state.particle_system;
    let ours = |id: EmitterId| particles.emitters.iter().find(|e| e.id() == id);
    g.total_cpu_ms = row.stands.iter().filter_map(|s| ours(s.emitter)).map(|e| e.cpu_ms).sum();
    g.effects = particles.defs.ids().count();
}

/// The stand in reach in front of the player.
fn target(state: &EngineState) -> Option<usize> {
    if crate::engine::death_pack::e_is_taken(state) || !state.gui_state.world.death_pack.prompt.is_empty() {
        return None;
    }
    let plan = state.effects_row.plan.as_ref()?;
    let home = state.home_frame();
    let (eye, look) = (home.to_home(state.camera.position), home.rot.inverse() * state.camera.forward());
    let middle = Vec3::Y * (plan.stand.height * 0.8);
    let reach = f64::from(plan.reach_m);
    let found = state.effects_row.stands.iter().enumerate().filter_map(|(i, s)| {
        let to = s.foot + middle;
        crate::engine::death_pack::faces(eye.as_dvec3(), look.as_dvec3(), to.as_dvec3(), reach, 0.8).map(|_| (i, (to - eye).normalize_or_zero().dot(look)))
    });
    found.max_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

/// The crosshair's line at a stand in reach, and a panel left behind closes.
fn prompt(state: &mut EngineState) {
    let words = target(state).map(|i| {
        let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(humanity_core::input::bindings::GameAction::Interact).0);
        i18n::tf("effects_row.prompt", &[("key", &key), ("effect", &effect_name(&state.effects_row.stands[i].effect))])
    });
    let eye = state.home_frame().to_home(state.camera.position);
    let left = state.gui_state.world_dev.effects_row.open.as_ref().is_some_and(|o| {
        let foot = state.effects_row.stands.iter().find(|s| s.effect == o.effect && s.row == o.row).map(|s| s.foot);
        foot.is_none_or(|f| f.distance(eye) > 12.0)
    });
    let g = &mut state.gui_state.world_dev.effects_row;
    if left {
        g.open = None;
    }
    g.prompt = if g.open.is_some() { String::new() } else { words.unwrap_or_default() };
}

/// The use key at a stand (the E chain, engine/frame_keys.rs): open its panel, or close the one that
/// is open. False with neither, so the chain carries on.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    if state.gui_state.world_dev.effects_row.open.take().is_some() {
        return true;
    }
    let Some(i) = target(state) else { return false };
    open(state, i)
}

/// Open the panel of a stand.
fn open(state: &mut EngineState, i: usize) -> bool {
    let Some(s) = state.effects_row.stands.get(i) else { return false };
    let (Some(live), Some(plan)) = (state.particle_system.defs.get(&s.effect), &state.effects_row.plan) else { return false };
    let name = i18n::tf("effects_row.panel_title", &[("effect", &effect_name(&s.effect)), ("row", &i18n::t_dyn(&plan.rows[s.row].name))]);
    state.gui_state.world_dev.effects_row.open = Some(OpenStand {
        effect: s.effect.clone(),
        row: s.row,
        name,
        def: live.clone(),
        file: state.particle_system.defs.in_file(&s.effect).unwrap_or(live).clone(),
        shown_smaller: plan.shown_smaller(&s.effect, live),
        changed: false,
        gpu_ms: s.gpu_ms,
        cpu_ms: 0.0,
        alive: 0,
        note: String::new(),
    });
    state.controller.stop_movement();
    // Its graphics time is read from now on.
    state.effects_row.measure = Measure { stand: i, ..Default::default() };
    true
}

/// The showcase verb (engine/ipc.rs), for the rigs and for pictures:
/// `{"effects_row":"stop"}`, `"start"`, `"hide"`, `"show"`, `"go:fire"`, `"open:fire:2"` (its third
/// row), `"close"`, `"crowd:fire:50"` (that effect fifty times over behind the row) and `"crowd:0"`.
pub(crate) fn dev_verb(state: &mut EngineState, verb: &str) -> String {
    let mut parts = verb.split(':').map(str::trim);
    let what = parts.next().unwrap_or_default();
    let (id, n) = (parts.next().unwrap_or_default().to_string(), parts.next().and_then(|n| n.parse::<usize>().ok()));
    let find = |state: &EngineState, row: usize| state.effects_row.stands.iter().position(|s| s.effect == id && s.row == row);
    match what {
        "stop" | "start" => state.gui_state.world_dev.effects_row.stopped = what == "stop",
        "show" | "hide" => state.gui_state.prefs.settings.effects_row = what == "show",
        "close" => state.gui_state.world_dev.effects_row.open = None,
        "go" => {
            let mut ids: Vec<(String, String)> = state.particle_system.defs.ids().map(|i| (effect_name(i).to_lowercase(), i.to_string())).collect();
            ids.sort();
            go_there(state, ids.iter().position(|(_, i)| *i == id).unwrap_or(0));
        }
        "open" => match find(state, n.unwrap_or(1)) {
            Some(i) => {
                open(state, i);
            }
            None => return format!("no stand for {id:?}"),
        },
        "crowd" => {
            for e in std::mem::take(&mut state.effects_row.crowd) {
                state.particle_system.remove(e);
            }
            let Some(street) = state.effects_row.street else { return "the row is not up".into() };
            for i in 0..n.unwrap_or(0).min(500) {
                // Ten to a line across the street, half a metre apart, off the end of the row.
                let at = street.at(35.0 + 0.9 * (i / 10) as f32, 1.4 + 0.45 * (i % 10) as f32) + Vec3::Y * 1.4;
                state.effects_row.crowd.push(state.particle_system.start(&id, at, Space::Home));
            }
        }
        _ => return format!("not a verb: {verb:?}"),
    }
    let g = &state.gui_state.world_dev.effects_row;
    format!("{verb}: {} stands, crowd {}, stopped {}, shown {}", state.effects_row.stands.len(), state.effects_row.crowd.len(), g.stopped, state.gui_state.prefs.settings.effects_row)
}

/// What each sign says: the effect, its row, and what it costs a frame.
fn sign_words(row: &EffectsRow, particles: &crate::renderer::particles::ParticleSystem) -> Vec<[String; 4]> {
    let Some(plan) = &row.plan else { return Vec::new() };
    let words = |s: &Stand| {
        let cpu = particles.emitters.iter().find(|e| e.id() == s.emitter).map_or(0.0, |e| e.cpu_ms);
        let gpu = s.gpu_ms.map_or(String::new(), |ms| i18n::tf("effects_row.sign_gpu", &[("ms", &ms_words(ms))]));
        [effect_name(&s.effect), i18n::t_dyn(&plan.rows[s.row].name).to_string(), gpu, i18n::tf("effects_row.sign_cpu", &[("ms", &ms_words(cpu))])]
    };
    row.stands.iter().map(words).collect()
}

/// Paint the signs' picture when a word on it changed, looked at once a second. With the wall screens
/// (engine/frame_load_screens.rs), outside the main interface's own drawing and before the scene.
pub(crate) fn paint_signs(state: &mut EngineState) {
    if state.effects_row.stands.is_empty() || state.gpu.is_none() {
        return;
    }
    state.effects_row.words_wait_s -= state.clock.dt;
    let n = state.effects_row.stands.len();
    let painted = state.effects_row.drawn.as_ref().map_or(0, |d| d.words.len());
    if painted == n && state.effects_row.words_wait_s > 0.0 {
        return;
    }
    state.effects_row.words_wait_s = 1.0;
    let words = sign_words(&state.effects_row, &state.particle_system);
    // reuse: site: the signs are painted every second, changed or not, with the switch off.
    if state.effects_row.drawn.as_ref().is_some_and(|d| d.words == words) && humanity_core::reuse::enabled() {
        return;
    }
    build(state);
    let gpu = gpu!(state);
    let Some(d) = state.effects_row.drawn.as_mut() else { return };
    let theme = &mut state.theme;
    let looks = sign_looks(theme);
    d.signs.run_and_render(&gpu.renderer.device, &gpu.renderer.queue, theme, &mut state.gui_state, |core, _, gui| {
        core.run_with(gui, |ctx, _| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            for (i, w) in words.iter().enumerate() {
                for (at, line, color) in sign_lines(&painter, w, &looks, sign_rect(i)) {
                    painter.galley(at, line, color);
                }
            }
        })
    });
    d.words = words;
}

/// The size and colour of a sign's four lines: the effect, its row, and the two costs.
fn sign_looks(theme: &crate::gui::theme::Theme) -> [(f32, egui::Color32); 4] {
    let (small, cost) = (theme.font_size_title, theme.text_secondary());
    [(small * 1.5, theme.text_primary()), (small, theme.accent()), (small * 0.85, cost), (small * 0.85, cost)]
}

/// One sign's words laid out from the top of `cell`, its part of the picture, down its middle: at
/// their own size, or all of them smaller by the same share until they fit. A line too many would be
/// painted over the sign below it in the picture.
fn sign_lines(painter: &egui::Painter, words: &[String; 4], looks: &[(f32, egui::Color32); 4], cell: egui::Rect) -> Vec<(egui::Pos2, std::sync::Arc<egui::Galley>, egui::Color32)> {
    const EDGE: egui::Vec2 = egui::vec2(12.0, 14.0);
    const BETWEEN: f32 = 6.0;
    let room = cell.shrink2(EDGE);
    let mut share = 1.0_f32;
    loop {
        let mut y = room.top();
        let lines: Vec<_> = words
            .iter()
            .zip(looks)
            .map(|(text, &(size, color))| {
                let mut job = egui::text::LayoutJob::simple(text.clone(), egui::FontId::proportional(size * share), color, room.width());
                job.halign = egui::Align::Center;
                let line = painter.layout_job(job);
                let at = egui::pos2(room.center().x, y);
                y += line.size().y + BETWEEN * share;
                (at, line, color)
            })
            .collect();
        // A tenth of the size is past reading: a name that long is cut off by the sign's edge.
        if y - BETWEEN * share <= room.bottom() || share < 0.1 {
            return lines;
        }
        share *= 0.94;
    }
}

/// The part of the signs' picture sign `i` is painted in.
fn sign_rect(i: usize) -> egui::Rect {
    let (x, y) = (i as u32 % SIGNS_ACROSS * SIGN_PX.0, i as u32 / SIGNS_ACROSS * SIGN_PX.1);
    egui::Rect::from_min_size(egui::pos2(x as f32, y as f32), egui::vec2(SIGN_PX.0 as f32, SIGN_PX.1 as f32))
}

/// The stands' two meshes, home metres: the blocks, and their faces along the street, each with its
/// sign's part of a picture of `size` pixels.
fn meshes(feet: &[Vec3], stand: &Block, size: (u32, u32)) -> [(Vec<Vertex>, Vec<u32>); 2] {
    let (mut blocks, mut faces) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    let (w, h, d) = (stand.width * 0.5, stand.height, stand.depth * 0.5);
    for (i, foot) in feet.iter().enumerate() {
        let quad = |out: &mut (Vec<Vertex>, Vec<u32>), corners: [Vec3; 4], uv: [[f32; 2]; 4]| {
            let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero().to_array();
            let first = out.0.len() as u32;
            out.0.extend(corners.iter().zip(uv).map(|(c, uv)| Vertex { position: (*foot + *c).to_array(), normal, uv }));
            out.1.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
        };
        let p = |x: f32, y: f32, z: f32| Vec3::new(x * w, y * h, z * d);
        let flat = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        // The top and the two ends, counter-clockwise as seen from outside.
        quad(&mut blocks, [p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0)], flat);
        quad(&mut blocks, [p(1.0, 0.0, 1.0), p(1.0, 0.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0)], flat);
        quad(&mut blocks, [p(-1.0, 0.0, -1.0), p(-1.0, 0.0, 1.0), p(-1.0, 1.0, 1.0), p(-1.0, 1.0, -1.0)], flat);
        // The faces up and down the street, each reading left to right from its own side.
        let r = sign_rect(i);
        let (u0, u1, v0, v1) = (r.left() / size.0 as f32, r.right() / size.0 as f32, r.top() / size.1 as f32, r.bottom() / size.1 as f32);
        let sign = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
        quad(&mut faces, [p(-1.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0)], sign);
        quad(&mut faces, [p(1.0, 0.0, -1.0), p(-1.0, 0.0, -1.0), p(-1.0, 1.0, -1.0), p(1.0, 1.0, -1.0)], sign);
    }
    [blocks, faces]
}

/// Make the stands' meshes and the signs' picture, or make them again for a row that changed.
fn build(state: &mut EngineState) {
    let feet: Vec<Vec3> = state.effects_row.stands.iter().map(|s| s.foot).collect();
    if state.effects_row.drawn.as_ref().is_some_and(|d| d.feet == feet) {
        return;
    }
    let Some(stand) = state.effects_row.plan.as_ref().map(|p| p.stand) else { return };
    let lines = (feet.len() as u32).div_ceil(SIGNS_ACROSS).max(1);
    let size = (SIGNS_ACROSS * SIGN_PX.0, lines * SIGN_PX.1);
    let theme = &state.theme;
    let r = &mut gpu!(state).renderer;
    let [b, f] = meshes(&feet, &stand, size);
    let (blocks, faces) = (Mesh::from_vertices(&r.device, &b.0, &b.1), Mesh::from_vertices(&r.device, &f.0, &f.1));
    match state.effects_row.drawn.as_mut() {
        Some(d) => {
            if d.signs.core.size() != size {
                d.signs = ScreenSurface::new(&r.device, "effects_row", "effects_row", size.0, size.1, theme);
                r.set_material_albedo_view(d.sign_material, d.signs.view());
            }
            r.replace_mesh(d.blocks, blocks);
            r.replace_mesh(d.faces, faces);
            d.feet = feet;
        }
        None => {
            let signs = ScreenSurface::new(&r.device, "effects_row", "effects_row", size.0, size.1, theme);
            // A display's own light, turned down: readable at night without lighting the street.
            let sign_material = r.add_material_with_albedo_view([1.0; 4], 0.0, 1.0, crate::renderer::materials::MATERIAL_TYPE_SCREEN, 0.55, signs.view());
            let (blocks, faces) = (r.add_mesh(blocks), r.add_mesh(faces));
            state.effects_row.drawn = Some(Drawn { signs, blocks, faces, sign_material, words: Vec::new(), feet });
        }
    }
    if state.effects_row.block_material.is_none() {
        // theme-exempt: the stands' dark painted metal, a thing in the world and not the interface.
        state.effects_row.block_material = Some(gpu!(state).renderer.add_material_typed([0.045, 0.05, 0.06, 1.0], 0.2, 0.6, 0.0));
    }
}

/// The stands, into this frame's draw list, in the home's metres.
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>) {
    let row = &state.effects_row;
    let (Some(d), Some(block)) = (&row.drawn, row.block_material) else { return };
    if d.feet.is_empty() || row.stands.is_empty() {
        return;
    }
    for (mesh, material) in [(d.blocks, block), (d.faces, d.sign_material)] {
        out.push(RenderObject { position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material, fade: 0.0 });
    }
}

#[cfg(test)]
#[path = "effects_row_tests.rs"]
mod tests;
