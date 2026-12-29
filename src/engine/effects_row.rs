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
//! to `data/particles.ron` or to `data/effects/` gets its stands the moment the file is saved. A row of
//! particles that an effect file sends out has none of its own: it is seen on that file's stand, and
//! that stand's panel opens it. The
//! panel a stand opens (gui/effects_row.rs) changes the LIVE effect (`particle_defs::EffectDefs`,
//! `effect_player::EffectPlayer`), so the change is on all three of its stands and everywhere else it
//! plays, the same frame; Save writes it. An effect that is over soon plays on one stand at a time, and the one the
//! player looks at first.
//!
//! MORE THAN FIT. No two effects stand closer than `least_m`. While all of them fit so, they are one line; past that
//! the row comes in parts, as few and as even as can be, and the first stand by the gate shows the next one
//! ([`More`]).
//!
//! COST. The particles live on the graphics card, so that is where an effect costs. It is read
//! one stand at a time, round the row ([`Measure`]): that stand's particles are drawn in a pass of
//! their own for [`MEASURE_FRAMES`] frames. The signs are one picture, painted when a word on it
//! changes. Away from the street nothing of the row runs, is drawn or is kept.

use std::collections::BTreeMap;
use std::ops::Range;

use glam::{Quat, Vec3};
use serde::Deserialize;

use crate::engine::state::EngineState;
use crate::gui::effects_row::{effect_name, ms_words, OpenStand, RowAsk, Shown as Now};
use crate::gui::screen_surface::ScreenSurface;
use crate::renderer::flash_guard;
use crate::renderer::effect_player::{EffectPlayer, Place, PlayId, Scale};
use crate::renderer::mesh::Mesh;
use crate::renderer::particles::{EffectDefs, EmitterDef, EmitterId, Space};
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

/// How many pixels wide a sign's part of the signs' picture is, and how many stand side by side in it.
const SIGN_WIDE_PX: u32 = 320;
const SIGNS_ACROSS: u32 = 12;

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

/// A stand: a low block whose two faces lean back from its foot, `depth` along the street, to its flat
/// top, `top` along it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Block {
    width: f32,
    height: f32,
    depth: f32,
    top: f32,
}

impl Block {
    /// The pixels of one sign's part of the picture: the shape of the face it is on.
    fn sign_px(&self) -> (u32, u32) {
        let up_the_face = self.height.hypot((self.depth - self.top) * 0.5);
        (SIGN_WIDE_PX, (SIGN_WIDE_PX as f32 * up_the_face / self.width).round().clamp(64.0, 512.0) as u32)
    }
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
    /// Something strikes it this often, seconds, to show what that looks like; 0 is never.
    hit_every_s: f32,
}

impl Default for Shown {
    fn default() -> Self {
        Self { up_m: 0.05, point: (0.0, 0.0, 0.0), amount: 1.0, size: 1.0, speed: 1.0, life: 1.0, hit_every_s: 0.0 }
    }
}

/// The whole file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    show_within_m: f32,
    stretches: Vec<Stretch>,
    spacing_m: f32,
    least_m: f32,
    rows: Vec<Row>,
    burst_every_s: f32,
    burst_within_m: f32,
    stand: Block,
    reach_m: f32,
    hear_within_m: f32,
    widest_m: f32,
    /// A pair of portals: how far along the street and out from the wall each of them stands. None at
    /// all, or two.
    #[serde(default)]
    doors: Vec<(f32, f32)>,
    /// Where the middle of the flood hall is (engine/flood_hall.rs), as for those.
    #[serde(default)]
    flood: Option<(f32, f32)>,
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
        if !good(p.least_m) || p.least_m > p.spacing_m {
            return Err(format!("least_m is more than nothing and at most spacing_m ({}), not {}", p.spacing_m, p.least_m));
        }
        if !(0.0..=p.stand.depth).contains(&p.stand.top) {
            return Err(format!("a stand's top is from nothing to its depth at the foot, not {}", p.stand.top));
        }
        if p.stretches.iter().map(|s| (s.to - s.from).abs()).sum::<f32>() < 0.5 {
            return Err("its stretches have no length".into());
        }
        if !matches!(p.doors.len(), 0 | 2) {
            return Err(format!("doors are a pair: two of them or none, not {}", p.doors.len()));
        }
        if let Some(r) = p.rows.iter().find(|r| !i18n::has(&r.name)) {
            return Err(format!("the row name {:?} is not a key in data/i18n/en.json", r.name));
        }
        Ok(p)
    }

    /// How many effects fit on the street `spacing` metres apart.
    fn room(&self, spacing: f32) -> usize {
        self.stretches.iter().map(|s| ((s.to - s.from).abs() / spacing).floor() as usize + 1).sum()
    }

    /// Which of `n` effects stand there together: all of them while they fit `least_m` apart, and else as few parts
    /// as hold them, as even as can be. Each part then keeps one place for the stand that shows the next one.
    fn parts(&self, n: usize) -> Vec<Range<usize>> {
        let room = self.room(self.least_m);
        let of = if n <= room { 1 } else { n.div_ceil((room - 1).max(1)) };
        (0..of).map(|p| p * n / of..(p + 1) * n / of).collect()
    }

    /// Where `n` stands go, in metres along the street: every stretch filled from its start, at `spacing_m`, or
    /// closer together when they would not all fit.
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
            spacing = if spacing > self.least_m { (spacing * 0.95).max(self.least_m) } else { spacing * 0.95 };
        }
    }

    /// How often an effect's stand is struck, seconds; 0 is never.
    fn hit_every_s(&self, id: &str) -> f32 {
        self.effects.get(id).map_or(0.0, |e| e.hit_every_s)
    }

    /// An effect as one row shows it on its stand.
    fn on_stand(&self, id: &str, live: &EmitterDef, row: &Row) -> EmitterDef {
        let shown = self.effects.get(id).cloned().unwrap_or_default();
        let amount = (shown.amount * row.amount).max(0.0);
        let count = |n: usize| if n == 0 { 0 } else { ((n as f32 * amount).ceil() as usize).max(1) };
        let (size, speed, life) = (shown.size * row.size, shown.speed * row.speed, shown.life * row.life);
        EmitterDef {
            burst: count(live.burst),
            spawn_rate: live.spawn_rate * amount,
            size: live.size.iter().map(|s| s * size).collect(),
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

    /// How much of an effect file one row shows on its stand.
    fn scale(&self, id: &str, row: usize) -> Scale {
        let (shown, row) = (self.effects.get(id).cloned().unwrap_or_default(), &self.rows[row]);
        Scale { amount: (shown.amount * row.amount).max(0.0), size: shown.size * row.size, speed: shown.speed * row.speed, light: row.light }
    }

    /// Play an effect file on its stand.
    fn play(&self, player: &mut EffectPlayer, effect: &str, row: usize, foot: Vec3) -> Option<PlayId> {
        let shown = self.effects.get(effect).cloned().unwrap_or_default();
        let place = Place::home(foot + Vec3::Y * (self.stand.height + shown.up_m)).facing(Vec3::from(shown.point));
        let id = player.play(effect, place)?;
        player.scale(id, self.scale(effect, row));
        player.stand_on(id, foot.y);
        Some(id)
    }

    /// Whether an effect is shown smaller, slower or thinner on its stands than it is in the game;
    /// `wide` is how far from its middle a row of particles starts.
    fn shown_smaller(&self, id: &str, wide: f32) -> bool {
        wide > self.widest_m || self.effects.get(id).is_some_and(|s| s.amount < 1.0 || s.size < 1.0 || s.speed < 1.0 || s.life < 1.0)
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
    plays: Plays,
    gpu_ms: Option<f32>,
}

/// The stand that shows the next part of a row too long for the street, in the middle line, first from the gate.
struct More {
    foot: Vec3,
    /// Which part stands there now, of how many, from nought.
    part: usize,
    of: usize,
    /// The first and the last effect of the next part.
    next: [String; 2],
}

/// What is going on a stand: a row of particles, or an effect file (None between two goes of one that is
/// soon over, and while the row is stopped).
#[derive(Clone, Copy, Debug)]
enum Plays {
    Particles(EmitterId),
    File(Option<PlayId>),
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
    /// The stands' feet and shape the meshes were built for.
    feet: Vec<Vec3>,
    stand: Block,
}

/// The row, as the engine keeps it.
#[derive(Default)]
pub(crate) struct EffectsRow {
    plan: Option<Plan>,
    street: Option<Street>,
    stands: Vec<Stand>,
    /// Which part of the row stands there, and the stand that shows the next one, when there is more than one.
    part: usize,
    more: Option<More>,
    /// The effects' version the stands' own copies were worked out from.
    from_version: u64,
    measure: Measure,
    burst_wait_s: f32,
    next_burst: usize,
    /// The stand somebody looked at last, and the one that goes off next because they came to it.
    seen: Option<usize>,
    first: Option<usize>,
    /// The next stand a blow is shown on, and when.
    next_strike: usize,
    strike_wait_s: f32,
    /// A blow was the last: a burst is next.
    struck: bool,
    words_wait_s: f32,
    drawn: Option<Drawn>,
    block_material: Option<usize>,
    /// A rig's crowd: the same effect many times over, to see what fifty cost.
    crowd: Vec<Plays>,
    /// The flood hall at its end.
    pub(crate) hall: crate::engine::flood_hall::FloodHall,
}

impl EffectsRow {
    /// Whether the sound of an effect being played is a stand's, and the player too far from it to have
    /// come for it: a row that bangs all day would be heard in the kitchen.
    pub(crate) fn hushes(&self, play: PlayId, away: f32) -> bool {
        let far = self.plan.as_ref().is_some_and(|p| away > p.hear_within_m);
        far && self.stands.iter().any(|s| matches!(s.plays, Plays::File(Some(id)) if id == play))
    }

    /// Every stand's foot, and last that of the one that shows the next part.
    fn feet(&self) -> Vec<Vec3> {
        self.stands.iter().map(|s| s.foot).chain(self.more.iter().map(|m| m.foot)).collect()
    }
}

/// Where the row's two portals stand, while the row is there.
pub(crate) fn doors(state: &EngineState) -> Option<[Vec3; 2]> {
    let row = &state.effects_row;
    let (plan, street) = (row.plan.as_ref()?, row.street.filter(|_| !row.stands.is_empty())?);
    let &[a, b] = plan.doors.as_slice() else { return None };
    Some([a, b].map(|(along, out)| street.at(along, out)))
}

/// Whose graphics time is read this frame: all of one stand's emitters, and the effect file it plays.
pub(crate) fn measured(state: &EngineState) -> (Vec<EmitterId>, Option<PlayId>) {
    let row = &state.effects_row;
    match row.stands.get(row.measure.stand).map(|s| s.plays) {
        Some(Plays::Particles(id)) => (vec![id], None),
        Some(Plays::File(Some(id))) => (state.effects.player.emitters(id), Some(id)),
        _ => (Vec::new(), None),
    }
}

/// Every effect that has stands, in the order of their shown names: each file, and each row of
/// particles that no file sends out.
fn on_stands(defs: &EffectDefs, player: &EffectPlayer) -> Vec<String> {
    let ids = defs.ids().filter(|id| senders(player, id).is_empty()).chain(player.names());
    let mut named: Vec<(String, String)> = ids.map(|id| (effect_name(id).to_lowercase(), id.to_string())).collect();
    named.sort();
    named.into_iter().map(|(_, id)| id).collect()
}

/// The effect files that send out a row of particles.
fn senders<'a>(player: &'a EffectPlayer, row: &str) -> Vec<&'a str> {
    player.names().filter(|n| player.get(n).is_some_and(|e| e.sends_out(row))).collect()
}

/// An effect as it is now and as its file has it, for the panel.
pub(crate) fn now(state: &EngineState, id: &str) -> Option<(Now, Now)> {
    let (defs, player) = (&state.particle_system.defs, &state.effects.player);
    if let Some(live) = defs.get(id) {
        return Some((Now::Particles(live.clone()), Now::Particles(defs.in_file(id).unwrap_or(live).clone())));
    }
    let live = player.get(id)?;
    Some((Now::File(live.clone()), Now::File(player.file(id).unwrap_or(live).clone())))
}

/// How many particles a stand has in the air at a time.
fn at_once(state: &EngineState, plan: &Plan, s: &Stand) -> usize {
    match s.plays {
        Plays::Particles(id) => state.particle_system.emitters.iter().find(|e| e.id() == id).and_then(|e| e.own.as_ref()).map_or(0, |d| d.at_once()),
        Plays::File(_) => state.effects.player.at_once(&s.effect, plan.scale(&s.effect, s.row), state.gui_state.prefs.settings.soft_light(), &state.particle_system),
    }
}

/// Take what is going on some stands away, with nothing left in the air.
fn take_away(state: &mut EngineState, plays: Vec<Plays>) {
    for p in plays {
        match p {
            Plays::Particles(id) => state.particle_system.remove(id),
            Plays::File(Some(id)) => state.effects.player.remove(id, &mut state.particle_system),
            Plays::File(None) => {}
        }
    }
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
        look_again(state);
    }
}

/// A file of an effect was read again: an open panel shows it as it is now.
pub(crate) fn look_again(state: &mut EngineState) {
    let Some(id) = state.gui_state.world_dev.effects_row.open.as_ref().map(|o| o.effect.clone()) else { return };
    if let (Some((live, file)), Some(o)) = (now(state, &id), &mut state.gui_state.world_dev.effects_row.open) {
        (o.now, o.file) = (live, file);
    }
}

/// Take the stands down: their emitters, their signs, their meshes' use.
fn clear(state: &mut EngineState) {
    let row = &mut state.effects_row;
    let going = row.stands.drain(..).map(|s| s.plays).chain(row.crowd.drain(..)).collect();
    take_away(state, going);
    let row = &mut state.effects_row;
    row.street = None;
    row.more = None;
    row.measure = Measure::default();
    if let Some(d) = &mut row.drawn {
        // The meshes and the picture stay to be used again: a renderer slot is never given back.
        d.feet.clear();
        d.words.clear();
    }
    let g = &mut state.gui_state.world_dev.effects_row;
    g.open.take_if(|o| o.mine.is_none());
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
        crate::engine::flood_hall::frame(state, dt, None);
        asks(state);
        return;
    };
    if state.effects_row.plan.is_none() {
        match humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, Plan::parse) {
            Ok(p) => state.effects_row.plan = Some(p),
            Err(_) => return,
        }
    }
    let eye = state.eye_home();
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
        crate::engine::flood_hall::frame(state, dt, None);
        asks(state);
        return;
    }
    let hall = state.effects_row.plan.as_ref().and_then(|p| p.flood).map(|(along, out)| street.at(along, out));
    crate::engine::flood_hall::frame(state, dt, hall);
    lay_out(state, street);
    asks(state);
    edits(state);
    come_to(state);
    let turns = turns(state, eye);
    strikes(state, dt, &turns);
    bursts(state, dt, &turns);
    measure(state);
    prompt(state);
}

/// Stand the row up, or again when the street, the effects or their number changed, and work out
/// every stand's own copy of its effect when an effect changed.
fn lay_out(state: &mut EngineState, street: Street) {
    let all = on_stands(&state.particle_system.defs, &state.effects.player);
    let row = &mut state.effects_row;
    let plan = row.plan.as_ref().expect("read by the caller");
    let parts = plan.parts(all.len());
    row.part %= parts.len();
    let ids = &all[parts[row.part].clone()];
    let stands_there = row.more.as_ref().map_or((0, 1), |m| (m.part, m.of));
    let same = row.street == Some(street) && stands_there == (row.part, parts.len()) && row.stands.len() == ids.len() * plan.rows.len() && ids.iter().zip(row.stands.chunks(plan.rows.len())).all(|(id, s)| s[0].effect == *id);
    if !same {
        let going = row.stands.drain(..).map(|s| s.plays).collect();
        take_away(state, going);
        let row = &mut state.effects_row;
        let plan = row.plan.as_ref().expect("read by the caller");
        let mut places = plan.along(ids.len() + usize::from(parts.len() > 1));
        row.more = (parts.len() > 1).then(|| {
            let next = &all[parts[(row.part + 1) % parts.len()].clone()];
            More { foot: street.at(places.remove(0), plan.rows[plan.rows.len() / 2].out_m), part: row.part, of: parts.len(), next: [next.first(), next.last()].map(|id| id.map_or(String::new(), |id| effect_name(id))) }
        });
        state.gui_state.world_dev.effects_row.part = row.more.as_ref().map_or(String::new(), |m| i18n::tf("effects_row.part_of", &[("n", &(m.part + 1)), ("of", &m.of), ("first", &ids.first().map_or(String::new(), |id| effect_name(id))), ("last", &ids.last().map_or(String::new(), |id| effect_name(id)))]));
        for (id, along) in ids.iter().zip(places) {
            for (r, line) in plan.rows.iter().enumerate() {
                let foot = street.at(along, line.out_m);
                let mut plays = Plays::File(None);
                if state.particle_system.defs.get(id).is_some() {
                    let up = plan.effects.get(id).map_or(Shown::default().up_m, |s| s.up_m);
                    let emitter = state.particle_system.start(id, foot + Vec3::Y * (plan.stand.height + up), Space::Home);
                    if let Some(e) = state.particle_system.get_mut(emitter) {
                        e.floor = Some(foot.y);
                    }
                    plays = Plays::Particles(emitter);
                }
                row.stands.push(Stand { effect: id.clone(), row: r, foot, plays, gpu_ms: None });
            }
        }
        row.street = Some(street);
        row.from_version = 0;
        row.measure = Measure::default();
        log::info!("[Effects row] {} effects on {} stands along the street, part {} of {}", ids.len(), row.stands.len(), row.part + 1, parts.len());
    }
    let row = &mut state.effects_row;
    let plan = row.plan.as_ref().expect("read by the caller");
    let version = state.particle_system.defs.version();
    if row.from_version != version {
        row.from_version = version;
        for s in &row.stands {
            let Some(live) = state.particle_system.defs.get(&s.effect) else { continue };
            let own = plan.on_stand(&s.effect, live, &plan.rows[s.row]);
            let Plays::Particles(id) = s.plays else { continue };
            if let Some(e) = state.particle_system.get_mut(id) {
                e.streams = own.burst == 0;
                e.own = Some(own);
            }
        }
    }
    let stopped = state.gui_state.world_dev.effects_row.stopped;
    let player = &mut state.effects.player;
    for s in &mut row.stands {
        match &mut s.plays {
            Plays::Particles(id) => {
                if let Some(e) = state.particle_system.get_mut(*id) {
                    // Stopped, it sends nothing more out and stays, so Start has it back in place.
                    e.streams = !stopped && e.own.as_ref().is_some_and(|d| d.burst == 0);
                }
            }
            Plays::File(id) => {
                *id = id.filter(|id| player.is_playing(*id));
                match *id {
                    Some(id) if stopped => player.end(id),
                    // One that goes on until it is stopped; the others wait for their turn (`bursts`).
                    None if !stopped && player.get(&s.effect).is_some_and(|e| e.lasts_s == 0.0) => *id = plan.play(player, &s.effect, s.row, s.foot),
                    _ => {}
                }
            }
        }
    }
}

/// What the panel and the Dev page asked for.
fn asks(state: &mut EngineState) {
    for ask in std::mem::take(&mut state.gui_state.world_dev.effects_row.asks) {
        let mut said = None;
        match ask {
            RowAsk::Save(id) => {
                let saved = if state.particle_system.defs.get(&id).is_some() { state.particle_system.defs.save(&state.data_dir, &id) } else { state.effects.player.save(&state.data_dir, &id) };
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
                state.effects.player.put_back(&id);
                look_again(state);
                said = Some(i18n::tf("effects_row.put_back_done", &[("effect", &effect_name(&id))]));
            }
            RowAsk::GoThere => go_there(state, 0),
            RowAsk::GoToHall => super::flood_hall::go_there(state),
            RowAsk::NextPart => {
                next_part(state);
                go_there(state, 0);
            }
            RowAsk::Look(id) => {
                if let Some(i) = open_stand(&state.effects_row, &state.gui_state) {
                    open(state, i, Some(&id));
                }
            }
            RowAsk::OnMe(id) => crate::engine::effects::try_on(state, &id),
            RowAsk::OnMyself => crate::engine::cloud_panel::open(state),
            RowAsk::Wear(id) => crate::engine::cloud_panel::wear(state, &id),
            RowAsk::Deal => {
                let number = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.subsec_nanos() / 100);
                crate::engine::cloud_panel::deal(state, number);
            }
        }
        if let (Some(said), Some(o)) = (said, &mut state.gui_state.world_dev.effects_row.open) {
            o.note = said;
        }
    }
}

/// Show the next part of a row too long for the street; after the last comes the first.
fn next_part(state: &mut EngineState) {
    let row = &mut state.effects_row;
    row.part = row.more.as_ref().map_or(0, |m| (m.part + 1) % m.of);
    row.next_burst = 0;
    row.first = None;
}

/// Show the part of the row an effect is in. Its place there, counted from the gate.
fn part_of(state: &mut EngineState, id: &str) -> Option<usize> {
    let all = on_stands(&state.particle_system.defs, &state.effects.player);
    let n = all.iter().position(|i| i == id)?;
    let parts = state.effects_row.plan.as_ref()?.parts(all.len());
    let part = parts.iter().position(|p| p.contains(&n))?;
    state.effects_row.part = part;
    Some(n - parts[part].start + usize::from(parts.len() > 1))
}

/// Stand the player in front of the nth stand of the part of the row that is shown, looking at it.
fn go_there(state: &mut EngineState, n: usize) {
    let Some(plan) = state.effects_row.plan.clone().or_else(|| humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, FILE, Plan::parse).ok()) else { return };
    let Some(street) = state.gui_state.build.ship_structure.as_ref().and_then(Street::of) else { return };
    let parts = plan.parts(on_stands(&state.particle_system.defs, &state.effects.player).len());
    let along = plan.along((parts[state.effects_row.part % parts.len()].len() + usize::from(parts.len() > 1)).max(1));
    let n = n.min(along.len() - 1);
    // Step back from the stand toward the start of its stretch (the gate), and face along the street.
    let way = plan.stretches.iter().find(|s| along[n] >= s.from.min(s.to) - 0.01 && along[n] <= s.from.max(s.to) + 0.01).map_or(1.0, |s| (s.to - s.from).signum());
    let middle = plan.rows[plan.rows.len() / 2].out_m;
    let eye = street.at(along[n] - way * 2.4, middle) + Vec3::Y * 1.7;
    crate::engine::home_plot::put_player_at(state, eye);
    state.effects_row.seen = None;
    state.camera.yaw = if way > 0.0 { std::f32::consts::PI } else { 0.0 };
    state.camera.pitch = -0.15;
}

/// The open panel's changes go to the effect's live row. True when one is open.
pub(crate) fn put_live(state: &mut EngineState) -> bool {
    let Some(o) = &mut state.gui_state.world_dev.effects_row.open else { return false };
    match &o.now {
        Now::Particles(d) => {
            state.particle_system.defs.set(&o.effect, d.clone());
            o.changed = state.particle_system.defs.edited(&o.effect);
        }
        Now::File(e) => {
            state.effects.player.set(&o.effect, e.clone());
            o.changed = state.effects.player.edited(&o.effect);
        }
    }
    true
}

/// The panel of a stand: its changes are put on, and what it shows of the stand comes from there.
fn edits(state: &mut EngineState) {
    // (Open on the player's own ghost it is engine/cloud_panel.rs's.)
    if state.gui_state.world_dev.effects_row.open.as_ref().is_none_or(|o| o.mine.is_some()) || !put_live(state) {
        return;
    }
    let Some(o) = &mut state.gui_state.world_dev.effects_row.open else { return };
    let row = &state.effects_row;
    let Some(s) = row.stands.iter().find(|s| s.effect == o.stand && s.row == o.row) else {
        state.gui_state.world_dev.effects_row.open = None;
        return;
    };
    o.gpu_ms = s.gpu_ms;
    let n = row.plan.as_ref().map_or(0, |plan| at_once(state, plan, s));
    if let Some(o) = &mut state.gui_state.world_dev.effects_row.open {
        o.at_once = n;
    }
}

/// Whose turn it is among the stands that show something now and then, each with its effect and how far it is from the
/// player: those of the effect they look at, in reach, when it is one of them; else those within `near_m`; else all.
fn whose_turn(showing: &[(usize, &str, f32)], looked_at: Option<&str>, near_m: f32) -> Vec<usize> {
    let of = |which: &dyn Fn(&(usize, &str, f32)) -> bool| -> Vec<usize> { showing.iter().filter(|s| which(s)).map(|s| s.0).collect() };
    let first = [of(&|s| looked_at == Some(s.1)), of(&|s| s.2 < near_m)];
    first.into_iter().find(|w| !w.is_empty()).unwrap_or_else(|| of(&|_| true))
}

/// Whose turn is next of those `waiting`: the stand somebody came to, once, then one after another.
fn next_turn(waiting: &[usize], first: &mut Option<usize>, next: usize) -> usize {
    match first.take_if(|f| waiting.contains(f)) {
        Some(stand) => stand,
        None => waiting[next % waiting.len()],
    }
}

/// Somebody comes to another stand, walking or sent there: it goes off next, as soon as nothing flashes any more.
fn come_to(state: &mut EngineState) {
    let at = target(state).filter(|i| *i < state.effects_row.stands.len());
    let row = &mut state.effects_row;
    if at.is_some() && at != row.seen {
        (row.seen, row.first) = (at, at);
        (row.burst_wait_s, row.strike_wait_s) = (0.0, 0.0);
    }
}

/// The stands whose turn it is now: of those that go off now and then, and those that are struck.
fn turns(state: &EngineState, eye: Vec3) -> Vec<usize> {
    let row = &state.effects_row;
    let Some(plan) = &row.plan else { return Vec::new() };
    let (defs, player) = (&state.particle_system.defs, &state.effects.player);
    let shows = |s: &Stand| goes_off(defs, player, s) || plan.hit_every_s(&s.effect) > 0.0;
    let showing: Vec<_> = row.stands.iter().enumerate().filter(|(_, s)| shows(s)).map(|(i, s)| (i, s.effect.as_str(), s.foot.distance(eye))).collect();
    let looked_at = target(state).and_then(|i| row.stands.get(i)).map(|s| s.effect.as_str());
    whose_turn(&showing, looked_at, plan.burst_within_m)
}

/// The bursts take turns: one stand at a time, and each only when nothing flashes on the screen any more, so that it is
/// seen whole (renderer/flash_guard.rs).
fn bursts(state: &mut EngineState, dt: f32, turns: &[usize]) {
    let still = state.gui_state.prefs.settings.soft_light();
    let row = &mut state.effects_row;
    row.burst_wait_s -= dt;
    if row.burst_wait_s > 0.0 || state.gui_state.world_dev.effects_row.stopped || !flash_guard::is_quiet() {
        return;
    }
    let Some(plan) = &row.plan else { return };
    let (defs, player) = (&state.particle_system.defs, &mut state.effects.player);
    row.struck = false;
    let waiting: Vec<usize> = turns.iter().copied().filter(|i| goes_off(defs, player, &row.stands[*i])).collect();
    if waiting.is_empty() {
        return;
    }
    let came_to = row.first;
    let i = next_turn(&waiting, &mut row.first, row.next_burst);
    let s = &mut row.stands[i];
    match &mut s.plays {
        Plays::Particles(id) => {
            if !flash_guard::may_flash(still) {
                row.first = came_to;
                return;
            }
            state.particle_system.burst(*id);
        }
        // The player asks the guard itself, for each part of it that would flash.
        Plays::File(id) => *id = plan.play(player, &s.effect, s.row, s.foot),
    }
    if open_stand(row, &state.gui_state).is_none_or(|o| o == i) {
        row.measure = Measure { stand: i, frames: 0, gone_off: true, ..row.measure };
    }
    row.next_burst = (row.next_burst + 1) % waiting.len();
    row.burst_wait_s = row.plan.as_ref().map_or(1.6, |p| p.burst_every_s.max(0.4));
}

/// What a shield does when it is struck, shown at its stands: one after another, from all sides, in turn with the bursts.
fn strikes(state: &mut EngineState, dt: f32, turns: &[usize]) {
    let still = state.gui_state.prefs.settings.soft_light();
    let row = &mut state.effects_row;
    let Some(plan) = &row.plan else { return };
    let theirs = || turns.iter().map(|i| (*i, &row.stands[*i]));
    let struck: Vec<(usize, PlayId, f32)> = theirs().filter_map(|(i, s)| if let Plays::File(Some(id)) = s.plays { Some((i, id, plan.hit_every_s(&s.effect))) } else { None }).filter(|s| s.2 > 0.0).collect();
    // Turn about with the bursts, when there are any.
    let bursts_next = row.struck && theirs().any(|(_, s)| goes_off(&state.particle_system.defs, &state.effects.player, s));
    row.strike_wait_s -= dt;
    if row.strike_wait_s > 0.0 || bursts_next || struck.is_empty() || !flash_guard::is_quiet() || state.gui_state.world_dev.effects_row.stopped {
        return;
    }
    let whose: Vec<usize> = struck.iter().map(|s| s.0).collect();
    let i = next_turn(&whose, &mut row.first, row.next_strike);
    let Some(&(_, id, every)) = struck.iter().find(|s| s.0 == i) else { return };
    let (sin, cos) = (row.next_strike as f32 * 2.4).sin_cos();
    state.effects.player.hit(id, Vec3::new(cos, 0.5, sin), still, &mut flash_guard::may);
    row.struck = true;
    row.next_strike += 1;
    row.strike_wait_s = (every / struck.len() as f32).max(0.4);
}

/// Whether a stand's effect is soon over, and so goes off now and then.
fn goes_off(defs: &EffectDefs, player: &EffectPlayer, s: &Stand) -> bool {
    defs.get(&s.effect).is_some_and(|d| d.burst > 0) || player.get(&s.effect).is_some_and(|e| e.lasts_s > 0.0)
}

/// The stand whose panel is open.
fn open_stand(row: &EffectsRow, gui: &crate::gui::GuiState) -> Option<usize> {
    let o = gui.world_dev.effects_row.open.as_ref()?;
    row.stands.iter().position(|s| s.effect == o.stand && s.row == o.row)
}

/// Read the graphics time of one stand after another; of the open one alone while a panel is open.
fn measure(state: &mut EngineState) {
    let row = &mut state.effects_row;
    row.measure.frames += 1;
    if row.stands.is_empty() || row.measure.frames < MEASURE_FRAMES {
        return;
    }
    let costs = humanity_core::frame_costs::snapshot();
    let (n, defs, player) = (row.stands.len(), &state.particle_system.defs, &state.effects.player);
    let i = row.measure.stand.min(n - 1);
    if row.measure.gone_off || !goes_off(defs, player, &row.stands[i]) {
        row.stands[i].gpu_ms = costs.gpu_measurable(MEASURE_PASS).then(|| costs.value(MEASURE_PASS) as f32);
    }
    let next = (1..=n).map(|k| (row.measure.next + k) % n).find(|j| !goes_off(defs, player, &row.stands[*j])).unwrap_or(0);
    row.measure = Measure { stand: open_stand(row, &state.gui_state).unwrap_or(next), frames: 0, gone_off: false, next };
    let g = &mut state.gui_state.world_dev.effects_row;
    g.total_gpu_ms = row.stands.iter().map(|s| s.gpu_ms).sum::<Option<f32>>();
    g.effects = row.stands.len() / row.plan.as_ref().map_or(1, |p| p.rows.len().max(1));
}

/// The stand in reach in front of the player; one past the last is the one that shows the next part.
fn target(state: &EngineState) -> Option<usize> {
    if crate::engine::death_pack::e_is_taken(state) || !state.gui_state.world.death_pack.prompt.is_empty() || !state.gui_state.world.giving.prompt.is_empty() {
        return None;
    }
    let plan = state.effects_row.plan.as_ref()?;
    let home = state.home_frame();
    let eye = state.eye_home();
    let look = home.turn_at(eye.z).inverse() * state.camera.forward();
    // Where people look: at the effect, just over its stand.
    let middle = Vec3::Y * (plan.stand.height + 0.3);
    let reach = f64::from(plan.reach_m);
    let found = state.effects_row.feet().into_iter().enumerate().filter_map(|(i, foot)| {
        let to = foot + middle;
        crate::engine::death_pack::faces(eye.as_dvec3(), look.as_dvec3(), to.as_dvec3(), reach, 0.8).map(|_| (i, (to - eye).normalize_or_zero().dot(look)))
    });
    found.max_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

/// The crosshair's line at a stand in reach, and a panel left behind closes.
fn prompt(state: &mut EngineState) {
    let words = target(state).map(|i| {
        let key = humanity_core::input::bindings::pretty_key_name(state.gui_state.prefs.keybinds.pair(humanity_core::input::bindings::GameAction::Interact).0);
        match (state.effects_row.stands.get(i), &state.effects_row.more) {
            (None, Some(m)) => i18n::tf("effects_row.prompt_more", &[("key", &key), ("first", &m.next[0]), ("last", &m.next[1])]),
            (s, _) => i18n::tf("effects_row.prompt", &[("key", &key), ("effect", &s.map_or(String::new(), |s| effect_name(&s.effect)))]),
        }
    });
    let hall = crate::engine::flood_hall::prompt(state);
    let eye = state.eye_home();
    let left = state.gui_state.world_dev.effects_row.open.as_ref().filter(|o| o.mine.is_none()).is_some_and(|o| {
        let foot = state.effects_row.stands.iter().find(|s| s.effect == o.stand && s.row == o.row).map(|s| s.foot);
        foot.is_none_or(|f| f.distance(eye) > 12.0)
    });
    let g = &mut state.gui_state.world_dev.effects_row;
    if left {
        g.open = None;
    }
    g.prompt = if g.open.is_some() { String::new() } else { words.or(hall).unwrap_or_default() };
}

/// The use key at a stand (the E chain, engine/frame_keys.rs): open its panel, or close the one that
/// is open. False with neither, so the chain carries on.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    if state.gui_state.world_dev.effects_row.close() {
        return true;
    }
    let Some(i) = target(state) else { return crate::engine::flood_hall::activate(state) };
    if i == state.effects_row.stands.len() {
        next_part(state);
        return true;
    }
    open(state, i, None)
}

/// Open the panel of a stand: on its effect, or on a row of particles (`part`) that it sends out.
fn open(state: &mut EngineState, i: usize, part: Option<&str>) -> bool {
    let Some(s) = state.effects_row.stands.get(i) else { return false };
    let id = part.unwrap_or(&s.effect);
    let (Some((live, file)), Some(plan)) = (now(state, id), &state.effects_row.plan) else { return false };
    let own = id == s.effect;
    let wide = match &live {
        Now::Particles(d) if own => d.spawn_radius,
        _ => 0.0,
    };
    let (shown, on) = (effect_name(id), effect_name(&s.effect));
    let name = if own { i18n::tf("effects_row.panel_title", &[("effect", &on), ("row", &i18n::t_dyn(&plan.rows[s.row].name))]) } else { i18n::tf("effects_row.part_title", &[("part", &shown), ("effect", &on)]) };
    let mut used_by: Vec<String> = senders(&state.effects.player, id).into_iter().map(effect_name).collect();
    used_by.sort();
    state.gui_state.world_dev.effects_row.open = Some(OpenStand {
        effect: id.to_string(),
        stand: s.effect.clone(),
        used_by,
        row: s.row,
        name,
        now: live,
        file,
        shown_smaller: plan.shown_smaller(&s.effect, wide),
        changed: false,
        gpu_ms: s.gpu_ms,
        at_once: 0,
        pictures: state.particle_system.pictures.names().map(str::to_string).collect(),
        note: String::new(),
        mine: None,
    });
    state.controller.stop_movement();
    // Its graphics time is read from now on.
    state.effects_row.measure = Measure { stand: i, ..Default::default() };
    true
}

/// The showcase verb (engine/ipc.rs), for the rigs and for pictures:
/// `{"effects_row":"stop"}`, `"start"`, `"hide"`, `"show"`, `"go:campfire"`, `"open:campfire:2"` (its
/// third row), `"open:campfire:1:fire"` (the flames it sends out), `"close"`, `"next"` (the next part of
/// a row too long for the street), `"flood:pipe"` and the like (engine/flood_hall.rs), `"crowd:fire:50"` (that effect fifty times over behind the row) and `"crowd:0"`.
pub(crate) fn dev_verb(state: &mut EngineState, verb: &str) -> String {
    let mut parts = verb.split(':').map(str::trim);
    let what = parts.next().unwrap_or_default();
    if what == "flood" {
        return crate::engine::flood_hall::dev_verb(state, parts.next().unwrap_or_default(), parts.next());
    }
    let (id, n) = (parts.next().unwrap_or_default().to_string(), parts.next().and_then(|n| n.parse::<usize>().ok()));
    let find = |state: &EngineState, row: usize| state.effects_row.stands.iter().position(|s| s.effect == id && s.row == row);
    match what {
        "stop" | "start" => state.gui_state.world_dev.effects_row.stopped = what == "stop",
        "show" | "hide" => state.gui_state.prefs.settings.effects_row = what == "show",
        "close" => state.gui_state.world_dev.effects_row.open = None,
        "go" => {
            let n = part_of(state, &id).unwrap_or(0);
            go_there(state, n);
        }
        "open" => match find(state, n.unwrap_or(1)) {
            Some(i) => {
                open(state, i, parts.next());
            }
            None if part_of(state, &id).is_some() => return format!("{id:?} is on part {} of the row, which comes up now: say it again", state.effects_row.part + 1),
            None => return format!("no stand for {id:?}"),
        },
        "next" => next_part(state),
        "crowd" => {
            let going = std::mem::take(&mut state.effects_row.crowd);
            take_away(state, going);
            let Some(street) = state.effects_row.street else { return "the row is not up".into() };
            for i in 0..n.unwrap_or(0).min(500) {
                // Ten to a line across the street, half a metre apart, off the end of the row.
                let at = street.at(35.0 + 0.9 * (i / 10) as f32, 1.4 + 0.45 * (i % 10) as f32) + Vec3::Y * 1.4;
                let one = if state.particle_system.defs.get(&id).is_some() { Plays::Particles(state.particle_system.start(&id, at, Space::Home)) } else { Plays::File(state.effects.player.play(&id, Place::home(at))) };
                state.effects_row.crowd.push(one);
            }
        }
        _ => return format!("not a verb: {verb:?}"),
    }
    let g = &state.gui_state.world_dev.effects_row;
    format!("{verb}: {} stands, crowd {}, stopped {}, shown {}", state.effects_row.stands.len(), state.effects_row.crowd.len(), g.stopped, state.gui_state.prefs.settings.effects_row)
}

/// What each sign says: the effect, its row, what it costs a frame, and how many particles that is.
fn sign_words(state: &EngineState) -> Vec<[String; 4]> {
    let row = &state.effects_row;
    let Some(plan) = &row.plan else { return Vec::new() };
    let words = |s: &Stand| {
        let n = at_once(state, plan, s);
        let gpu = s.gpu_ms.map_or(String::new(), |ms| i18n::tf("effects_row.sign_gpu", &[("ms", &ms_words(ms))]));
        // The graphics time is known a while later: at the end, where it moves nothing when it comes.
        // A shield or a hologram has no particles, and its sign does not count them.
        let count = if n == 0 { String::new() } else { i18n::tf("effects_row.sign_count", &[("n", &n)]) };
        [effect_name(&s.effect), i18n::t_dyn(&plan.rows[s.row].name).to_string(), count, gpu]
    };
    row.stands.iter().map(words).chain(row.more.iter().map(more_words)).collect()
}

/// What the sign says that shows the next part of the row.
fn more_words(m: &More) -> [String; 4] {
    let [first, last] = &m.next;
    [i18n::t("effects_row.more").to_string(), i18n::tf("effects_row.more_of", &[("n", &(m.part + 1)), ("of", &m.of)]), i18n::tf("effects_row.more_next", &[("first", first), ("last", last)]), String::new()]
}

/// Paint the signs' picture when a word on it changed, looked at once a second. With the wall screens
/// (engine/frame_load_screens.rs), outside the main interface's own drawing and before the scene.
pub(crate) fn paint_signs(state: &mut EngineState) {
    if state.effects_row.stands.is_empty() || state.gpu.is_none() {
        return;
    }
    state.effects_row.words_wait_s -= state.clock.dt;
    let n = state.effects_row.stands.len() + usize::from(state.effects_row.more.is_some());
    let painted = state.effects_row.drawn.as_ref().map_or(0, |d| d.words.len());
    if painted == n && state.effects_row.words_wait_s > 0.0 {
        return;
    }
    state.effects_row.words_wait_s = 1.0;
    let words = sign_words(state);
    // reuse: site: the signs are painted every second, changed or not, with the switch off.
    if state.effects_row.drawn.as_ref().is_some_and(|d| d.words == words) && humanity_core::reuse::enabled() {
        return;
    }
    build(state);
    let gpu = gpu!(state);
    let Some(d) = state.effects_row.drawn.as_mut() else { return };
    let theme = &mut state.theme;
    let (looks, px) = (sign_looks(theme), d.stand.sign_px());
    d.signs.run_and_render(&gpu.renderer.device, &gpu.renderer.queue, theme, &mut state.gui_state, |core, _, gui| {
        core.run_with(gui, |ctx, _| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            for (i, w) in words.iter().enumerate() {
                for (at, line, color) in sign_lines(&painter, w, &looks, sign_rect(i, px)) {
                    painter.galley(at, line, color);
                }
            }
        })
    });
    d.words = words;
}

/// The size and colour of a sign's four lines: the effect, its row, how many it has in the air, and its cost.
fn sign_looks(theme: &crate::gui::theme::Theme) -> [(f32, egui::Color32); 4] {
    let (small, cost) = (theme.font_size_title, theme.text_secondary());
    [(small * 1.5, theme.text_primary()), (small, theme.accent()), (small * 0.85, cost), (small * 0.85, cost)]
}

/// One sign's words laid out from the top of `cell`, its part of the picture, down its middle: at
/// their own size, or all of them smaller by the same share until they fit. A line too many would be
/// painted over the sign below it in the picture.
fn sign_lines(painter: &egui::Painter, words: &[String; 4], looks: &[(f32, egui::Color32); 4], cell: egui::Rect) -> Vec<(egui::Pos2, std::sync::Arc<egui::Galley>, egui::Color32)> {
    const EDGE: egui::Vec2 = egui::vec2(10.0, 8.0);
    const BETWEEN: f32 = 2.0;
    let room = cell.shrink2(EDGE);
    let mut share = 1.0_f32;
    loop {
        let mut y = room.top();
        let lines: Vec<_> = words
            .iter()
            .zip(looks)
            .filter(|(text, _)| !text.is_empty())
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

/// The part of the signs' picture sign `i` is painted in, each part being `px` pixels.
fn sign_rect(i: usize, px: (u32, u32)) -> egui::Rect {
    let (x, y) = (i as u32 % SIGNS_ACROSS * px.0, i as u32 / SIGNS_ACROSS * px.1);
    egui::Rect::from_min_size(egui::pos2(x as f32, y as f32), egui::vec2(px.0 as f32, px.1 as f32))
}

/// The whole picture's size for `n` signs.
fn signs_size(n: usize, px: (u32, u32)) -> (u32, u32) {
    (SIGNS_ACROSS * px.0, (n as u32).div_ceil(SIGNS_ACROSS).max(1) * px.1)
}

/// The stands' two meshes, home metres: the blocks, and their faces along the street, each with its
/// sign's part of a picture of `size` pixels.
fn meshes(feet: &[Vec3], stand: &Block, size: (u32, u32)) -> [(Vec<Vertex>, Vec<u32>); 2] {
    let (mut blocks, mut faces) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    let (w, h, d, px) = (stand.width * 0.5, stand.height, stand.depth * 0.5, stand.sign_px());
    let t = stand.top / stand.depth;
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
        quad(&mut blocks, [p(-1.0, 1.0, t), p(1.0, 1.0, t), p(1.0, 1.0, -t), p(-1.0, 1.0, -t)], flat);
        quad(&mut blocks, [p(1.0, 0.0, 1.0), p(1.0, 0.0, -1.0), p(1.0, 1.0, -t), p(1.0, 1.0, t)], flat);
        quad(&mut blocks, [p(-1.0, 0.0, -1.0), p(-1.0, 0.0, 1.0), p(-1.0, 1.0, t), p(-1.0, 1.0, -t)], flat);
        // The faces up and down the street, each reading left to right from its own side.
        let r = sign_rect(i, px);
        let (u0, u1, v0, v1) = (r.left() / size.0 as f32, r.right() / size.0 as f32, r.top() / size.1 as f32, r.bottom() / size.1 as f32);
        let sign = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
        quad(&mut faces, [p(-1.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, t), p(-1.0, 1.0, t)], sign);
        quad(&mut faces, [p(1.0, 0.0, -1.0), p(-1.0, 0.0, -1.0), p(-1.0, 1.0, -t), p(1.0, 1.0, -t)], sign);
    }
    [blocks, faces]
}

/// Make the stands' meshes and the signs' picture, or make them again for a row that changed.
fn build(state: &mut EngineState) {
    let feet = state.effects_row.feet();
    let Some(stand) = state.effects_row.plan.as_ref().map(|p| p.stand) else { return };
    if state.effects_row.drawn.as_ref().is_some_and(|d| d.feet == feet && d.stand == stand) {
        return;
    }
    let size = signs_size(feet.len(), stand.sign_px());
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
            (d.feet, d.stand) = (feet, stand);
        }
        None => {
            let signs = ScreenSurface::new(&r.device, "effects_row", "effects_row", size.0, size.1, theme);
            // A display's own light, turned down: readable at night without lighting the street.
            let sign_material = r.add_material_with_albedo_view([1.0; 4], 0.0, 1.0, crate::renderer::materials::MATERIAL_TYPE_SCREEN, 0.55, signs.view());
            let (blocks, faces) = (r.add_mesh(blocks), r.add_mesh(faces));
            state.effects_row.drawn = Some(Drawn { signs, blocks, faces, sign_material, words: Vec::new(), feet, stand });
        }
    }
    if let Some(d) = &state.effects_row.drawn {
        // The row is as long as its street, over several plates of the floor.
        state.plate_parts.filled(r, d.blocks, &b.0, &b.1);
        state.plate_parts.filled(r, d.faces, &f.0, &f.1);
    }
    if state.effects_row.block_material.is_none() {
        // theme-exempt: the stands' dark painted metal, a thing in the world and not the interface.
        state.effects_row.block_material = Some(gpu!(state).renderer.add_material_typed([0.045, 0.05, 0.06, 1.0], 0.2, 0.6, 0.0));
    }
}

/// The stands and the flood hall, into this frame's draw lists, in the home's metres.
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>, see_through: &mut Vec<RenderObject>) {
    crate::engine::flood_hall::push_render_objects(state, out, see_through);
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
