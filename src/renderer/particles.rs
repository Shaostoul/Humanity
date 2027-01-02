//! The particle system: which effects are playing, where, and how many particles each sends out.
//!
//! What an effect is (its row of `data/particles.ron`, read live) is `particle_defs.rs`. The particles
//! themselves live on the graphics card (`particle_pool.rs`): here is only what the card must be told
//! once a frame for each running effect, which is a few numbers however many particles it has.
//!
//! TWO KINDS OF EMITTER. The ambient ones (leaves, dust, rain) are one of a kind, found by their
//! effect's name (`emitter_by_type_mut`) and moved about by `engine/frame_particles.rs`. Everything
//! else is started with `start`, which answers with an `EmitterId` that stays its name for as long
//! as it lives (places in the list move whenever another ends).
//!
//! THREE FRAMES (`Space`). Motes in open space are in RENDER space, which the floating origin moves
//! under them (`shift`). An effect on the home (a stand on the street) is in HOME metres, turned and
//! moved to where the home is drawn as its particles are painted: while the ship rides its orbit,
//! shifting it as the motes are shifted would throw it off the street. An effect on a planet (rain,
//! leaves, a campfire) is in GROUND metres, which turn with the planet the same way: at Earth's
//! equator the ground goes 465 metres in a second, and rain that did not go with it would be gone
//! sideways before it fell (`engine/effects.rs` keeps that frame).

use std::collections::BTreeSet;

use glam::{Quat, Vec3};

use super::effect_pictures::Pictures;
use super::light::RoomLight;
use super::particle_pool::{eight, light_at, Blocks, Draw, Run, Source};
pub use super::particle_defs::{EffectDefs, EmitterDef};

/// Names one started emitter for as long as it lives. 0 is no name: the ambient emitters, found by
/// their effect's name.
pub type EmitterId = u64;

/// Which frame an emitter's place and its particles are in (this file's header).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// Render space: moved with the floating origin.
    #[default]
    Render,
    /// The home's own metres: drawn wherever the home is drawn.
    Home,
    /// Metres from a point of the ground near the player, turning with the planet.
    Ground,
}

/// One effect playing somewhere.
pub struct Emitter {
    id: EmitterId,
    pub emitter_type: String,
    pub position: Vec3,
    pub space: Space,
    pub active: bool,
    /// Sends its effect out in a steady stream; off, it gives only the bursts asked of it.
    pub streams: bool,
    /// This emitter's own row in place of its effect's: a stand's calmer or stronger copy.
    pub own: Option<EmitterDef>,
    /// The floor under it, a height in its own frame: particles bounce or end there, as its row says.
    pub floor: Option<f32>,
    /// How its row's own way is turned: an effect that points, pointed.
    pub turn: Quat,
    /// Which way is up where it is, in its own frame: its row's pull is down from there, and its floor
    /// lies across it.
    pub up: Vec3,
    /// Which way it goes instead of its row's way: the wind tilts the rain.
    pub dir_override: Option<Vec3>,
    /// Times how many its row sends out: a drizzle and a downpour are one row.
    pub rate_scale: f32,
    /// It runs for less than a second: what it sends out comes together, like a burst.
    pub brief: bool,
    /// Its slots in the pool, from its first particle on.
    run: Option<Run>,
    /// The slots it outgrew, and how long something in them may still be in the air.
    old: Vec<(Run, f32)>,
    /// How many slots it last asked for: a full pool gives fewer, and asking again gets no more.
    asked: u32,
    /// Where in its slots the next particle goes (particle_pool.wgsl, "who is born").
    next: u32,
    /// How many are to be born that the card has not been told of, and how many more a burst asked for.
    born: u32,
    burst: u32,
    /// Its run was handed out since the card was last told, so what the slots hold is another's.
    fresh: bool,
    /// The part of a particle its rate is owed.
    owed: f32,
    /// Seconds since the last one was born: past the longest life, nothing of it is in the air.
    quiet_s: f32,
    /// How far render space moved under it since the card was last told.
    shift: Vec3,
    /// Where it was then, and how far it went in about the time its particles live: they are strung out that far
    /// behind it.
    was: Vec3,
    went_m: f32,
    seed: u32,
}

impl Emitter {
    fn new(emitter_type: String, position: Vec3, seed: u32) -> Self {
        Self {
            id: 0,
            emitter_type,
            position,
            space: Space::Render,
            active: true,
            streams: true,
            own: None,
            floor: None,
            turn: Quat::IDENTITY,
            up: Vec3::Y,
            dir_override: None,
            rate_scale: 1.0,
            brief: false,
            run: None,
            old: Vec::new(),
            asked: 0,
            next: 0,
            born: 0,
            burst: 0,
            fresh: false,
            owed: 0.0,
            quiet_s: f32::INFINITY,
            shift: Vec3::ZERO,
            was: position,
            went_m: 0.0,
            seed,
        }
    }

    /// Its name (`ParticleSystem::start`); 0 for an ambient one.
    pub fn id(&self) -> EmitterId {
        self.id
    }

    /// How many slots it holds in the pool.
    pub fn slots(&self) -> u32 {
        self.run.map_or(0, Run::slots)
    }

    /// Every run of slots it has.
    fn runs(&self) -> impl Iterator<Item = Run> + '_ {
        self.run.into_iter().chain(self.old.iter().map(|o| o.0))
    }

    /// The most it can have alive at once: what it streams in the longest life, and two bursts, so a
    /// second one never cuts the first short.
    fn room(&self, def: &EmitterDef) -> u32 {
        let stream = if self.streams { def.spawn_rate * self.rate_scale.max(0.0) * def.life().1 } else { 0.0 };
        (stream.ceil() as u32 + 1).saturating_add(def.burst as u32 * 2)
    }

    /// Its row: its own, or its effect's live one.
    fn def<'a>(&'a self, defs: &'a EffectDefs) -> Option<&'a EmitterDef> {
        self.own.as_ref().or_else(|| defs.get(&self.emitter_type))
    }

    /// Let `dt` seconds pass: how many more are to be born, and room for them. False when the pool has
    /// none left.
    fn tick(&mut self, dt: f32, def: &EmitterDef, amount: f32, blocks: &mut Blocks) -> bool {
        self.quiet_s += dt;
        self.old.retain_mut(|(run, left_s)| {
            *left_s -= dt;
            let over = *left_s <= 0.0;
            if over {
                blocks.give_back(*run);
            }
            !over
        });
        if self.active && self.streams {
            // Never faster than its slots come free again: past that, particles would be taken out of
            // the air half way through their lives, and the whole effect would pulse (v0.1064's rain).
            let most = self.run.map_or(f32::INFINITY, |r| r.slots() as f32 / def.life().1);
            self.owed += (def.spawn_rate * self.rate_scale.max(0.0) * amount).min(most) * dt;
        }
        let due = self.owed.floor();
        self.owed -= due;
        let more = due as u32 + (std::mem::take(&mut self.burst) as f32 * amount).round() as u32;
        if more == 0 {
            return true;
        }
        let room = self.room(def);
        if self.run.is_none() || self.asked < room {
            // More than it has: a new run, with a quarter over so a slider being dragged does not ask
            // again at every step. What is in the air lives out its time in the old one: given back at
            // once, rain that got heavier over half a minute emptied the sky eleven times on the way.
            if let Some(r) = self.run.take() {
                if self.fresh || self.quiet_s > def.life().1 {
                    blocks.give_back(r);
                } else {
                    self.old.push((r, def.life().1));
                }
            }
            self.asked = room + room / 4;
            self.run = blocks.take_up_to(self.asked);
            (self.next, self.born, self.fresh) = (0, 0, true);
        }
        let Some(run) = self.run else { return false };
        self.born = (self.born + more).min(run.slots());
        self.quiet_s = 0.0;
        run.slots() >= room
    }

    /// The card has been told: the next ones are born after these, and nothing is new or moved.
    fn told(&mut self) {
        self.next = self.run.map_or(0, |r| (self.next + self.born) % r.slots());
        (self.born, self.fresh, self.shift) = (0, false, Vec3::ZERO);
    }

    /// How far from its place its particles get, for what may be left undrawn.
    fn reach(&self, def: &EmitterDef) -> f32 {
        let t = def.life().1;
        self.went_m + def.spawn_radius + def.speed_max * t + def.gravity.length() * t * t * 0.5 + def.size.iter().copied().fold(0.0, f32::max)
    }

    /// How far from an eye it is, for its place among what is drawn; None when nothing of it can be seen from there.
    fn away(&self, def: &EmitterDef, frames: &Frames, eye: Vec3, look: Vec3) -> Option<f32> {
        let (turn, step) = frames.of(self.space, self.position)?;
        let from = turn * self.position + step - eye;
        // Around the eye (rain, drifting leaves) is nearest of all: in front of everything.
        (from.dot(look) > -self.reach(def)).then(|| (from.length() - def.spawn_radius).max(0.0))
    }

    /// What the card is told about one of its runs of slots this frame.
    fn source(&self, run: Run, births: [u32; 4], def: &EmitterDef, pictures: &Pictures, (dt, clock): (f32, f32), scene: &Scene, at: Vec3) -> Source {
        let (turn, step) = scene.frames.of(self.space, self.position).unwrap_or_default();
        let way = self.dir_override.unwrap_or(self.turn * def.direction).normalize_or_zero();
        let pull = Quat::from_rotation_arc(Vec3::Y, self.up) * def.gravity;
        // No way at all is every way alike.
        let (way, spread) = if way == Vec3::ZERO { (Vec3::Y, std::f32::consts::PI) } else { (way, def.spread_angle_deg.to_radians()) };
        let (page, pages) = pictures.find(&def.picture);
        // The lamps along a ring's streets stand in no list (street_light.rs).
        let street = || scene.street.as_ref().map_or(Vec3::ZERO, |s| s.at(at));
        let light = if def.emissive >= 1.0 { [1.0; 3] } else { ((Vec3::from(light_at(at, scene.lamps, scene.sky)) + street()) * scene.exposure).to_array() };
        let mut colors = eight(&def.color);
        let mut sizes = eight(&def.size.iter().map(|s| [*s]).collect::<Vec<_>>()).map(|s| s[0]);
        if def.burst > 0 || self.brief {
            // What comes out together brightens together, so it may do so once.
            let much = colors.map(|c| c[0].max(c[1]).max(c[2]) * c[3]);
            for (c, (held, much)) in colors.iter_mut().zip(one_hill(much).into_iter().zip(much)) {
                c[3] *= if much > 0.0 { held / much } else { 1.0 };
            }
            sizes = one_hill(sizes);
        }
        let life = def.life();
        Source {
            origin_radius: self.position.extend(def.spawn_radius).to_array(),
            dir_spread: way.extend(spread).to_array(),
            gravity_dt: pull.extend(dt).to_array(),
            speed_life: [def.speed_min, def.speed_max, life.0, life.1],
            turn: turn.to_array(),
            step_streak: step.extend(def.streak_stretch).to_array(),
            shift: self.shift.extend(0.0).to_array(),
            floor: self.floor.map_or([0.0; 4], |h| self.up.extend(h).to_array()),
            air: [def.drag, def.swirl, def.swirl_m, def.bounce],
            lit: [light[0], light[1], light[2], def.emissive],
            look: [def.covers, def.soft_m, def.spin, clock],
            slots: [page, pages, run.first(), run.slots()],
            births,
            colors,
            sizes,
        }
    }
}

/// The same steps going up once and down once: none before the highest is over the one after it, and none after it
/// over the one before.
fn one_hill(mut v: [f32; 8]) -> [f32; 8] {
    let top = (0..8).fold(0, |top, i| if v[i] > v[top] { i } else { top });
    for i in (0..top).rev() {
        v[i] = v[i].min(v[i + 1]);
    }
    for i in top + 1..8 {
        v[i] = v[i].min(v[i - 1]);
    }
    v
}

/// Where the home and the ground under the player are drawn this frame, each as a turn and an offset. The home's
/// depends on where in it: the ring's floor turns from plate to plate (humanity_ship::home_frame).
#[derive(Clone)]
pub struct Frames {
    pub home: std::rc::Rc<dyn Fn(Vec3) -> (Quat, Vec3)>,
    pub ground: Option<(Quat, Vec3)>,
}

impl Default for Frames {
    fn default() -> Self {
        Frames::flat((Quat::IDENTITY, Vec3::ZERO))
    }
}

impl Frames {
    /// A home that is flat all over, and no ground.
    pub fn flat(home: (Quat, Vec3)) -> Self {
        Frames { home: std::rc::Rc::new(move |_| home), ground: None }
    }

    /// One frame, for what is at `at` in it; None for the ground with no ground under the player.
    pub fn of(&self, space: Space, at: Vec3) -> Option<(Quat, Vec3)> {
        match space {
            Space::Render => Some((Quat::IDENTITY, Vec3::ZERO)),
            Space::Home => Some((self.home)(at)),
            Space::Ground => self.ground,
        }
    }
}

/// What the scene is like where the effects are drawn this frame.
pub struct Scene<'a> {
    pub frames: Frames,
    /// The camera, render space: where it is and where it looks.
    pub eye: Vec3,
    pub look: Vec3,
    pub lamps: &'a [RoomLight],
    /// The lamps along a ring's streets, by night.
    pub(super) street: Option<super::street_light::StreetLight>,
    /// The Sun's light and a ring's, over pi (`Renderer::open_light`).
    pub sky: [f32; 3],
    /// What light is multiplied by this frame (renderer/exposure.rs).
    pub exposure: f32,
    /// The emitters whose graphics time is read this frame, together.
    pub measured: Vec<EmitterId>,
}

/// A part of all the particles, 1 = every one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Amount(pub f32);

impl Default for Amount {
    fn default() -> Self {
        Self(1.0)
    }
}

/// The main particle system managing all emitters.
#[derive(Default)]
pub struct ParticleSystem {
    /// What each effect is (`particle_defs.rs`).
    pub defs: EffectDefs,
    /// What their particles wear (`effect_pictures.rs`).
    pub pictures: Pictures,
    /// How many of the particles there are to be: the effects level's own number (`effect_levels.rs`).
    pub amount: Amount,
    pub emitters: Vec<Emitter>,
    started: EmitterId,
    blocks: Blocks,
    /// Seconds passed since the last `prepare`, and in all.
    passed: f32,
    clock: f32,
    sources: Vec<Source>,
    draws: Vec<Draw>,
    /// Where the home and the ground were when the card was last told: what is in the air stands there on it.
    told_in: Option<Frames>,
    /// Effects told once that the pool is full.
    crowded: BTreeSet<String>,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self::default()
    }

    fn push(&mut self, emitter_type: &str, position: Vec3) -> &mut Emitter {
        self.started += 1;
        let seed = (self.started as u32).wrapping_mul(2_654_435_761);
        self.emitters.push(Emitter::new(emitter_type.to_string(), position, seed));
        self.emitters.last_mut().expect("just pushed")
    }

    /// Start an ambient emitter, in render space until it is told otherwise (`emitter_by_type_mut`
    /// finds it again).
    pub fn spawn(&mut self, emitter_type: &str, position: Vec3) -> &mut Emitter {
        self.push(emitter_type, position)
    }

    /// Start an effect at a place, and say its name for `get_mut` and `end`. An effect that goes off
    /// all at once (a `burst` in its row) waits for `burst`.
    pub fn start(&mut self, emitter_type: &str, position: Vec3, space: Space) -> EmitterId {
        let streams = self.defs.get(emitter_type).is_none_or(|d| d.burst == 0);
        let id = self.started + 1;
        let e = self.push(emitter_type, position);
        (e.id, e.space, e.streams) = (id, space, streams);
        id
    }

    /// A started emitter; None once it has ended.
    pub fn get_mut(&mut self, id: EmitterId) -> Option<&mut Emitter> {
        self.emitters.iter_mut().find(|e| e.id == id && id != 0)
    }

    /// Let a started emitter send its burst out now. False when it has ended or its row has none.
    /// Who asks for it has asked the flash guard first (`flash_guard.rs`).
    pub fn burst(&mut self, id: EmitterId) -> bool {
        let defs = &self.defs;
        let Some(e) = self.emitters.iter_mut().find(|e| e.id == id && id != 0) else { return false };
        let n = e.own.as_ref().or_else(|| defs.get(&e.emitter_type)).map_or(0, |d| d.burst);
        e.burst += n as u32;
        n > 0
    }

    /// End a started emitter: nothing more comes out, and what is in the air lives out its time.
    pub fn end(&mut self, id: EmitterId) {
        if let Some(e) = self.get_mut(id) {
            e.active = false;
        }
    }

    /// End a started emitter and clear what it has in the air, now.
    pub fn remove(&mut self, id: EmitterId) {
        self.keep(|e, _| e.id != id || id == 0);
    }

    /// Keep the emitters that `stays` says yes to; the others' slots are free again.
    fn keep(&mut self, stays: impl Fn(&Emitter, &EffectDefs) -> bool) {
        let (blocks, defs) = (&mut self.blocks, &self.defs);
        self.emitters.retain(|e| {
            let stay = stays(e, defs);
            if !stay {
                e.runs().for_each(|run| blocks.give_back(run));
            }
            stay
        });
    }

    /// Let `dt` seconds pass: how many particles each effect sends out. An effect that has ended goes
    /// once its last particle has.
    pub fn tick(&mut self, dt: f32) {
        self.passed += dt;
        self.clock += dt;
        for e in &mut self.emitters {
            let own = e.own.take();
            if let Some(def) = own.as_ref().or_else(|| self.defs.get(&e.emitter_type)) {
                if !e.tick(dt, def, self.amount.0, &mut self.blocks) && self.crowded.insert(e.emitter_type.clone()) {
                    log::warn!("[Particles] the pool is full: some of {} is not shown", e.emitter_type);
                }
            }
            e.own = own;
        }
        self.keep(|e, defs| e.def(defs).is_some_and(|d| e.active || e.quiet_s <= d.life().1));
    }

    /// A frame that draws no world (a page covers it, or the window gave no picture to draw on): what is in the
    /// air waits as it is until it is seen again, and what would have come out by then does not come.
    pub fn hold(&mut self) {
        let dt = std::mem::take(&mut self.passed);
        for e in &mut self.emitters {
            e.born = 0;
            // Nor does the time run out in which something of it may still be in the air.
            e.quiet_s -= dt;
            e.old.iter_mut().for_each(|(_, left_s)| *left_s += dt);
        }
    }

    /// An effect's live row.
    pub fn def(&self, name: &str) -> Option<&EmitterDef> {
        self.defs.get(name)
    }

    /// The ambient emitter of an effect (leaves, dust, rain are one of a kind, managed by their
    /// effect's name). Never a started one: a stand showing rain on the street is not the weather's.
    pub fn emitter_by_type_mut(&mut self, t: &str) -> Option<&mut Emitter> {
        self.emitters.iter_mut().find(|e| e.id == 0 && e.emitter_type == t)
    }

    /// A frame moved under what is in it: render space with the floating origin, the ground's when it
    /// is measured from a new point. Everything there moves back by `delta`, so a leaf stays where it
    /// was in the world.
    pub fn shift(&mut self, space: Space, delta: Vec3) {
        for e in self.emitters.iter_mut().filter(|e| e.space == space) {
            e.position += delta;
            e.was += delta;
            e.shift += delta;
        }
    }

    /// Drop everything in a frame: an FTL jump moved render space too far to shift, or the player left
    /// that ground. What is on the home came along with it.
    pub fn clear(&mut self, space: Space) {
        self.keep(|e, _| e.space != space);
    }

    /// Work out what the card is told this frame (`sources`, `draws`): every effect with something in
    /// the air, farthest first. The measured one keeps its place in the order, so reading what it
    /// costs changes nothing on screen.
    pub fn prepare(&mut self, scene: &Scene) {
        let dt = std::mem::take(&mut self.passed);
        self.sources.clear();
        self.draws.clear();
        for e in &mut self.emitters {
            let life_s = e.def(&self.defs).map_or(1.0, |d| d.life().1.max(0.01));
            e.went_m = e.went_m * (1.0 - dt / life_s).max(0.0) + e.position.distance(e.was);
            e.was = e.position;
            if let (Some(def), Some(run)) = (e.def(&self.defs), e.run) {
                let at = scene.frames.of(e.space, e.position).map_or(e.position, |(turn, step)| turn * e.position + step);
                let away = e.away(def, &scene.frames, scene.eye, scene.look);
                let measured = e.id != 0 && scene.measured.contains(&e.id);
                let births = [e.next, e.born, u32::from(e.fresh), e.seed];
                let runs = std::iter::once((run, births, e.quiet_s <= def.life().1)).chain(e.old.iter().map(|o| (o.0, [0, 0, 0, e.seed], true)));
                for (run, births, flying) in runs {
                    // Stepped whether seen or not: it goes on behind your back.
                    self.sources.push(e.source(run, births, def, &self.pictures, (dt, self.clock), scene, at));
                    if let Some(away) = away.filter(|_| flying) {
                        self.draws.push(Draw { run, away, measured });
                    }
                }
            }
            e.told();
        }
        self.draws.sort_by(|a, b| b.away.total_cmp(&a.away));
        self.told_in = Some(scene.frames.clone());
    }

    /// Where the home and the ground were when the card was last told (`prepare`): a second view of the same particles,
    /// drawn before the next one, looks at them there.
    pub fn told_in(&self) -> Option<Frames> {
        self.told_in.clone()
    }

    /// What there is to draw of them from another eye (a portal's or a mirror's, engine/mirrors.rs), as the card has them
    /// now. `eye` and `look` are where `told_in` says.
    pub fn seen_from(&self, eye: Vec3, look: Vec3) -> Vec<Draw> {
        let Some(frames) = &self.told_in else { return Vec::new() };
        let mut out = Vec::new();
        for e in &self.emitters {
            let Some((def, away)) = e.def(&self.defs).and_then(|d| Some((d, e.away(d, frames, eye, look)?))) else { continue };
            // Slots handed out since then still hold somebody else's.
            let now = e.run.filter(|_| !e.fresh && e.quiet_s <= def.life().1);
            out.extend(now.into_iter().chain(e.old.iter().map(|o| o.0)).map(|run| Draw { run, away, measured: false }));
        }
        out
    }

    /// What `prepare` worked out, and how many of the pool's blocks are in use.
    pub fn told(&self) -> (&[Source], &[Draw], u32) {
        (&self.sources, &self.draws, self.blocks.used())
    }
}

#[cfg(test)]
#[path = "particles_tests.rs"]
mod tests;
