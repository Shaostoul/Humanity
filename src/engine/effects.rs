//! What starts each effect in the game (2026-12-22, docs/design/visual-effects.md, block 1).
//!
//! What an effect looks like is its file (`data/effects/`, played by `renderer/effect_player.rs`). What
//! starts it is one file too, `data/effects_when.ron`: the blueprint that burns, the machine that is
//! switched on, the ability that is used. Here is only the looking: once a frame, which of those things
//! are near the player and at it ([`lasting`]), and what just happened ([`once`], from the simulation's
//! own list, `humanity_systems::push_effect_event`). Nothing here changes the game, and nothing of it is
//! sent anywhere: each computer draws what it knows happened.
//!
//! THE GROUND'S FRAME ([`ground`]). Effects on a planet are placed in metres from a point of its ground
//! near the player, in axes that turn with it; where that is drawn comes from the same placement the
//! terrain is drawn with this frame ([`note_ground`], [`frames`]). So a campfire's smoke rises from the
//! campfire while the ground carries both round the planet at hundreds of metres a second.

use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;
use std::path::Path;

use glam::{DQuat, DVec3, Quat, Vec3};
use humanity_core::ecs::components::{MachineType, PowerConsumer, StationLoad, Transform, Vehicle, VehicleRoute};
use humanity_systems::construction::{fires::FireFuel, site::PlanetSite, BlueprintRegistry, Construction, Structure};
use serde::Deserialize;

use crate::engine::state::EngineState;
use crate::renderer::effect_player::{EffectPlayer, Place, PlayId, DIR};
use crate::renderer::flash_guard;
use crate::renderer::moving_water::{flight::Fall, Fountain, Source};
use crate::renderer::particles::{Frames, Space};
use crate::renderer::player_suns::{self, SunKinds};

/// What starts what, under the data folder.
pub const FILE: &str = "effects_when.ron";

/// The player walked or flew this far from the ground frame's own point: it is measured from where they
/// are now, before a number in it is too big to be exact (a quarter of a millimetre at 4 km).
const FAR_M: f64 = 4_000.0;

/// One line of the file: an effect, and where on the thing it plays.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Start {
    effect: String,
    #[serde(default)]
    from: (f32, f32, f32),
    #[serde(default)]
    along: (f32, f32, f32),
    /// Its beams end at you.
    #[serde(default)]
    to_you: bool,
}

type Starts = BTreeMap<String, Start>;

/// The whole file.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct When {
    seen_m: f32,
    burning: Starts,
    building: Starts,
    running: Starts,
    working: Starts,
    moving: Starts,
    open: Starts,
    you: Starts,
    once: Starts,
}

impl Effects {
    /// The effect the file has for you while you are like this.
    pub(crate) fn while_you_are(&self, what: &str) -> Option<String> {
        self.when.you.get(what).map(|s| s.effect.clone())
    }
}

impl When {
    fn parse(text: &str) -> Result<Self, String> {
        let w: When = humanity_core::data_parse::parse_ron(text.as_bytes())?;
        if !(1.0..=1000.0).contains(&w.seen_m) {
            return Err("seen_m must be 1 to 1000 metres".into());
        }
        let starts = [&w.burning, &w.building, &w.running, &w.working, &w.moving, &w.open, &w.you, &w.once].into_iter().flat_map(|s| s.iter());
        for (thing, s) in starts {
            let numbers = [s.from.0, s.from.1, s.from.2, s.along.0, s.along.1, s.along.2];
            if numbers.iter().any(|n| !n.is_finite() || n.abs() > 100.0) {
                return Err(format!("{thing:?} is placed more than 100 metres from itself"));
            }
        }
        Ok(w)
    }

    /// What an event starts: the first of its names that has a line.
    fn once<'a>(&'a self, what: &[String]) -> Option<&'a Start> {
        what.iter().find_map(|w| self.once.get(w))
    }
}

/// The ground under the player this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ground {
    /// Where the world is seen from, and which way is up at the player, in its metres.
    pub eye: Vec3,
    pub up: Vec3,
    /// Turns a direction of the scene into its axes.
    pub turn: Quat,
}

/// What has an effect for as long as it is at it: a thing of the world, a portal by its name, the
/// broken door the player is mending, or the player.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Who {
    Thing(hecs::Entity),
    Door(String),
    Mended,
    You,
}

/// A door broken in an attack, in the file's `building` (engine/attack_jobs.rs).
const BROKEN_DOOR: &str = "broken_door";

/// The player from a death until they wake, in the file's `you`: the picture dims, as at the edge of sleep
/// (docs/design/game-setting-and-intro.md 2.1, "never a gap").
const ASLEEP: &str = "asleep";

/// Whom something happened to, or where, when it was nobody.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    You,
    Thing(hecs::Entity),
    There(Stand),
}

/// How long an effect that goes on until it is ended is shown when nothing says for how long.
const GOES_ON_S: f32 = 8.0;

/// Something that happened, being seen.
#[derive(Clone, Debug)]
struct Seen {
    play: PlayId,
    on: On,
    start: Start,
    /// How much longer it goes on, for an effect that goes on until it is ended.
    left_s: Option<f32>,
}

/// What the engine keeps of its effects.
#[derive(Default)]
pub(crate) struct Effects {
    pub player: EffectPlayer,
    when: When,
    /// The files were read.
    read: bool,
    /// The effect each burning, running or moving thing has.
    lasting: HashMap<Who, (String, PlayId)>,
    /// What happened, still being seen, and on whom: it goes with them.
    on: Vec<Seen>,
    /// What is played for your ghost (engine/ghost_smoke.rs): its name, and it.
    pub(crate) of_ghost: Option<(String, PlayId)>,
    /// The ground's frame: the body, and the point of it that is its middle, in the body's own metres.
    ground: Option<(String, DVec3)>,
    /// Where the terrain of the body the player stands on was last placed: its centre and its turn.
    placed: Option<(String, DVec3, DQuat)>,
}

impl Effects {
    /// Does this one happen to another player or a creature, and not to the player?
    pub(crate) fn is_anothers(&self, play: PlayId) -> bool {
        self.on.iter().any(|s| s.play == play && matches!(s.on, On::Thing(_)))
    }
}

/// Read the files, at the start and whenever one was saved. What does not read stays as it was, loudly in
/// the log.
pub(crate) fn reload(state: &mut EngineState) {
    state.effects.read = true;
    let (defs, catalog) = (&state.particle_system.defs, &state.sound_catalog);
    state.effects.player.read(&state.data_dir, &|row| defs.get(row).is_some(), &|sound| catalog.get(sound).is_some());
    match read_when(&state.data_dir) {
        Ok(w) => {
            for (_, s) in [&w.burning, &w.building, &w.running, &w.working, &w.moving, &w.open, &w.you, &w.once].into_iter().flatten() {
                if state.effects.player.get(&s.effect).is_none() {
                    log::warn!("[Effects] data/{FILE} starts {:?}, and there is no data/{DIR}/{}.ron", s.effect, s.effect);
                }
            }
            state.effects.when = w;
        }
        Err(e) => log::error!("data/{FILE} is not used: {e}"),
    }
    match humanity_core::embedded_data::load_text_or_embedded(&state.data_dir, player_suns::FILE, SunKinds::parse) {
        Ok(kinds) => state.effects.player.suns.set_kinds(kinds),
        Err(e) => log::error!("data/{} is not used: {e}", player_suns::FILE),
    }
    // An open stand's panel shows the effect as it is now.
    crate::engine::effects_row::look_again(state);
}

fn read_when(data_dir: &Path) -> Result<When, String> {
    humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, When::parse)
}

/// From the celestial loop (`planet_build::note_body`), for the body the player stands on.
pub(crate) fn note_ground(state: &mut EngineState, body: &str, centre: DVec3, turn: DQuat) {
    state.effects.placed = Some((body.to_string(), centre, turn));
}

/// The ground under the player, before anything is placed on it this frame; None aboard and in space.
/// It is measured from a point near the player, from a new one once they are [`FAR_M`] from it, and what
/// is on the ground stays where it is when that happens.
pub(crate) fn ground(state: &mut EngineState) -> Option<Ground> {
    let fx = &mut state.effects;
    let body = state.frame_lock_body.as_deref().filter(|_| state.camera.surface_mode);
    let placed = body.and_then(|b| fx.placed.as_ref().filter(|p| p.0 == b));
    let Some((body, _, turn)) = placed else {
        if fx.ground.take().is_some() {
            state.particle_system.clear(Space::Ground);
            fx.player.leave(Space::Ground);
            fx.lasting.retain(|_, (_, id)| fx.player.is_playing(*id));
        }
        return None;
    };
    let eye = state.frame_lock_anchor;
    match &mut fx.ground {
        Some((on, middle)) if on == body => {
            if eye.distance(*middle) > FAR_M {
                let moved = (*middle - eye).as_vec3();
                state.particle_system.shift(Space::Ground, moved);
                fx.player.shift(Space::Ground, moved);
                *middle = eye;
            }
        }
        other => {
            // Another body's ground: nothing of the last one's is here.
            state.particle_system.clear(Space::Ground);
            fx.player.leave(Space::Ground);
            *other = Some((body.clone(), eye));
        }
    }
    let middle = fx.ground.as_ref().map_or(eye, |g| g.1);
    // What falls and blows is round whoever sees it: a ghost far from its body has the rain where it flies (engine/astral.rs).
    let turn = turn.inverse().as_quat();
    let off = state.camera.photo.map_or(Vec3::ZERO, |p| turn * p.offset);
    Some(Ground { eye: (eye - middle).as_vec3() + off, up: eye.normalize_or_zero().as_vec3(), turn })
}

/// Where the home and the ground are drawn this frame, once the celestial loop has placed the planets.
pub(crate) fn frames(state: &EngineState) -> Frames {
    let fx = &state.effects;
    let home = state.home_frame();
    let home = std::rc::Rc::new(move |at: Vec3| home.standing_where(at));
    let ground = fx.ground.as_ref().zip(fx.placed.as_ref()).filter(|(g, p)| g.0 == p.0).map(|((_, middle), (_, centre, turn))| (turn.as_quat(), (*centre + *turn * *middle).as_vec3()));
    Frames { home, ground }
}

/// Where a thing's foot is, how it is turned, and in which frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stand {
    foot: Vec3,
    turn: Quat,
    space: Space,
}

impl Stand {
    /// A thing of the world: on the home, or on the ground under the player. None on any other ground.
    fn of(tf: &Transform, site: Option<&PlanetSite>, ground: Option<&(String, DVec3)>) -> Option<Self> {
        let Some(site) = site else { return Some(Self { foot: tf.position, turn: tf.rotation, space: Space::Home }) };
        let (_, middle) = ground.filter(|g| g.0 == site.body)?;
        Some(Self { foot: (site.to_body(tf.position) - *middle).as_vec3(), turn: site.basis().as_quat() * tf.rotation, space: Space::Ground })
    }

    /// The player, on the home or on the ground under them.
    fn you(state: &EngineState, ground: Option<Ground>) -> Self {
        match ground {
            Some(g) => Self { foot: g.eye - g.up * state.controller.eye_height(), turn: Quat::from_rotation_arc(Vec3::Y, g.up), space: Space::Ground },
            None => Self { foot: crate::engine::creature_ground::player_feet(state), turn: Quat::IDENTITY, space: Space::Home },
        }
    }

    /// Another player: their figure is kept at their eyes, and an effect stands at their feet, upright.
    fn of_player(tf: &Transform) -> Self {
        let yaw = 2.0 * tf.rotation.y.atan2(tf.rotation.w);
        let foot = tf.position - Vec3::Y * humanity_core::ecs::components::EYE_HEIGHT_M as f32;
        Self { foot, turn: Quat::from_rotation_y(yaw), space: Space::Home }
    }

    fn place(&self, s: &Start) -> Place {
        Place { at: self.foot + self.turn * Vec3::from(s.from), along: self.turn * Vec3::from(s.along), up: self.turn * Vec3::Y, to: None, flies: None, space: self.space }
    }
}

/// Where the welder is on a piece that is `part` of the way up: twice round it, a hand's breadth outside.
fn welding_at(size: Vec3, part: f32) -> (Vec3, Vec3) {
    let (sin, cos) = (part * TAU * 2.0).sin_cos();
    let out = Vec3::new(cos, 0.0, sin);
    (Vec3::new(cos * (size.x * 0.5 + 0.05), size.y * part.clamp(0.0, 1.0), sin * (size.z * 0.5 + 0.05)), out)
}

/// This frame: what is burning, running or moving has its effect, what just happened starts one, and all
/// of them go on by `dt`. After the particles' frames moved and before their own step.
pub(crate) fn frame(state: &mut EngineState, dt: f32, ground: Option<Ground>) {
    if !state.effects.read {
        reload(state);
    }
    lasting(state, ground);
    once(state, ground, dt);
    let still = state.gui_state.prefs.settings.soft_light();
    let (seen_from, sees) = (frames(state), crate::engine::mirrors::eyes(state));
    let lamps = crate::renderer::effect_levels::level(&state.gui_state.prefs.settings.effects).lamps;
    state.effects.player.keep_lamps(still, &seen_from, &sees, lamps);
    // The flash guard counts a lamp as the eyes see it: by night far more.
    state.effects.player.seen_with(state.camera.exposure);
    let sounds = state.effects.player.step(dt, still, &mut state.particle_system, &mut flash_guard::may);
    let eyes = eyes(state, ground);
    for (play, sound, place) in sounds {
        let Some(away) = eyes(place.space).map(|eye| eye.distance(place.at)) else { continue };
        if !state.effects_row.hushes(play, away) {
            crate::engine::sfx::play_from(state, &sound, away);
        }
    }
}

/// The player's eye in one frame.
pub(crate) fn eye_in(state: &EngineState, space: Space) -> Option<Vec3> {
    let fx = &state.effects;
    let ground = fx.ground.as_ref().zip(fx.placed.as_ref()).filter(|(g, p)| g.0 == p.0).map(|((_, middle), _)| (state.frame_lock_anchor - *middle).as_vec3());
    match space {
        Space::Render => Some(state.camera.position),
        Space::Home => Some(state.eye_home()),
        Space::Ground => ground,
    }
}

/// The fountains the effects have standing now, for the renderer (renderer/moving_water/), and how things fall there: on a
/// turning ring along a curve, on a planet straight down. None round the Characters screen's figure.
pub(crate) fn hand_over_water(state: &mut EngineState) {
    let level = crate::renderer::effect_levels::level(&state.gui_state.prefs.settings.effects);
    let aboard = state.controller.interior_gravity();
    let planet = state.gui_state.world.surface_gravity_now.unwrap_or(aboard);
    let waters = state.effects.player.waters(state.gui_state.prefs.settings.reduce_motion, &frames(state));
    let now = waters.into_iter().map(|w| {
        let turning = if w.space == Space::Ground { None } else { crate::engine::zone_view::turning(state, w.into.w_axis.truncate(), aboard) };
        // Its own way of seeing the ring's turn: how it stands is taken out of it.
        let turn = turning.map_or(Vec3::ZERO, |t| Quat::from_mat4(&w.into).inverse() * t);
        Fountain { id: w.id, source: Source::Named(w.fountain), size: w.size, runs: w.runs, into: w.into, fall: Fall { turn, pull: if w.space == Space::Ground { planet } else { aboard } } }
    });
    let mut now: Vec<Fountain> = now.collect();
    let dt = state.clock.dt;
    crate::engine::home_water::frame(state, dt);
    now.extend(crate::engine::home_water::fountains(state, state.gui_state.prefs.settings.reduce_motion));
    let mut halls = crate::engine::flood_hall::halls(state);
    if state.gui_state.build.showroom_active {
        now.clear();
        halls.clear();
    }
    let water = &mut gpu!(state).renderer.moving_water;
    (water.now, water.halls, water.dt, water.share, water.cell_m) = (now, halls, dt, level.water, level.water_cell_m);
}

/// Every fire that burns: its foot and its up, in render space.
pub(crate) fn fires(state: &EngineState, frames: &Frames) -> Vec<(Vec3, Vec3)> {
    let under = state.effects.ground.as_ref();
    let mut out = Vec::new();
    for (fire, tf, site) in state.game_world.world.query::<(&FireFuel, &Transform, Option<&PlanetSite>)>().iter() {
        let Some(s) = Stand::of(tf, site, under).filter(|_| fire.burning()) else { continue };
        let Some((turn, step)) = frames.of(s.space, s.foot) else { continue };
        out.push((turn * s.foot + step, turn * s.turn * Vec3::Y));
    }
    out
}

/// The player's eye in each frame.
fn eyes(state: &EngineState, ground: Option<Ground>) -> impl Fn(Space) -> Option<Vec3> {
    let (scene, home) = (state.camera.seen_from(), state.seen_from_home());
    move |space| match space {
        Space::Render => Some(scene),
        Space::Home => Some(home),
        Space::Ground => ground.map(|g| g.eye),
    }
}

/// Everything that is at it now and near enough to see has its effect going, in its place; the rest end.
fn lasting(state: &mut EngineState, ground: Option<Ground>) {
    let eyes = eyes(state, ground);
    // What stands beyond the portal you look through is seen too, however far from you.
    let sees: Vec<Vec3> = crate::engine::mirrors::eyes(state).into_iter().map(|eye| state.home_frame().to_home(eye)).collect();
    let openings = if state.effects.when.open.contains_key(crate::engine::portals::KIND) { crate::engine::portals::openings(state) } else { Vec::new() };
    let mended = crate::engine::attack_jobs::sparks(state).map(|at| state.home_frame().to_home(at));
    let asleep = state.gui_state.world.player_death_cause.is_some().then(|| Stand::you(state, ground));
    let fx = &mut state.effects;
    let when = &fx.when;
    let mut wanted: Vec<(Who, &Start, Place)> = Vec::new();
    if let Some((start, stand)) = when.you.get(ASLEEP).zip(asleep) {
        wanted.push((Who::You, start, stand.place(start)));
    }
    if let Some((start, at)) = when.building.get(BROKEN_DOOR).zip(mended) {
        // The sparks fly back at whoever holds the torch.
        let back = eyes(Space::Home).map_or(Vec3::Z, |eye| Vec3::new(eye.x - at.x, 0.0, eye.z - at.z).normalize_or(Vec3::Z));
        let stand = Stand { foot: at, turn: Quat::IDENTITY, space: Space::Home };
        wanted.push((Who::Mended, start, Place { along: back, ..stand.place(start) }));
    }
    if let Some(start) = when.open.get(crate::engine::portals::KIND) {
        wanted.extend(openings.into_iter().map(|o| {
            let stand = Stand { foot: o.foot, turn: Quat::from_rotation_y(o.yaw), space: Space::Home };
            (Who::Door(o.id), start, Place { along: stand.turn * Vec3::Z, ..stand.place(start) })
        }));
    }
    let world = &state.game_world.world;
    let under = fx.ground.as_ref();
    let near = |p: &Place| match p.space {
        Space::Home => sees.iter().any(|eye| eye.distance(p.at) < when.seen_m),
        space => eyes(space).is_some_and(|eye| eye.distance(p.at) < when.seen_m),
    };
    if !when.burning.is_empty() {
        for (e, (fire, s, tf, site)) in world.query::<(hecs::Entity, (&FireFuel, &Structure, &Transform, Option<&PlanetSite>))>().iter() {
            let start = when.burning.get(&s.blueprint_id).filter(|_| fire.burning());
            wanted.extend(start.and_then(|start| Some((Who::Thing(e), start, Stand::of(tf, site, under)?.place(start)))));
        }
    }
    if !when.building.is_empty() {
        let blueprints = state.data_store.get::<BlueprintRegistry>("blueprint_registry");
        for (e, (c, tf, site)) in world.query::<(hecs::Entity, (&Construction, &Transform, Option<&PlanetSite>))>().iter() {
            let kind = blueprints.and_then(|r| r.get(&c.blueprint_id)).map(|b| b.category.as_str());
            let Some(start) = when.building.get(&c.blueprint_id).or_else(|| when.building.get(kind?)) else { continue };
            let Some(stand) = Stand::of(tf, site, under) else { continue };
            let (at, out) = welding_at(tf.scale, c.progress / c.build_time.max(0.01));
            let mut place = stand.place(start);
            place.at += stand.turn * at;
            place.along = stand.turn * out;
            wanted.push((Who::Thing(e), start, place));
        }
    }
    if !(when.running.is_empty() && when.working.is_empty()) {
        for (e, (machine, power, load, tf)) in world.query::<(hecs::Entity, (&MachineType, &PowerConsumer, Option<&StationLoad>, &Transform))>().iter() {
            // A station draws its working power only while something is made at it (systems::crafting).
            let busy = load.is_some_and(|l| l.active_watts > l.idle_watts && power.draw_watts == l.active_watts);
            let start = when.running.get(&machine.0).or_else(|| when.working.get(&machine.0).filter(|_| busy)).filter(|_| power.enabled);
            wanted.extend(start.and_then(|start| Some((Who::Thing(e), start, Stand::of(tf, None, under)?.place(start)))));
        }
    }
    if !when.moving.is_empty() {
        for (e, (v, route, tf)) in world.query::<(hecs::Entity, (&Vehicle, Option<&VehicleRoute>, &Transform))>().iter() {
            let start = when.moving.get(&v.item_id).filter(|_| route.is_some() || state.driving_vehicle == Some(e));
            // A vehicle drives along its own x: the file's "forward" is that.
            let ahead = Transform { rotation: tf.rotation * Quat::from_rotation_y(TAU * 0.25), ..tf.clone() };
            wanted.extend(start.and_then(|start| Some((Who::Thing(e), start, Stand::of(&ahead, None, under)?.place(start)))));
        }
    }
    wanted.retain(|w| near(&w.2));
    let (player, going) = (&mut fx.player, &mut fx.lasting);
    going.retain(|e, (name, id)| {
        let on = wanted.iter().any(|w| w.0 == *e && w.1.effect == *name) && player.is_playing(*id);
        if !on {
            player.end(*id);
        }
        on
    });
    for (e, start, place) in wanted {
        match going.get(&e) {
            Some((_, id)) => player.move_to(*id, place),
            None => {
                if let Some(id) = player.play(&start.effect, place) {
                    going.insert(e, (start.effect.clone(), id));
                }
            }
        }
    }
}

/// What the simulation says happened since the last frame, each played on whom it happened to, and going
/// with them until it is over.
fn once(state: &mut EngineState, ground: Option<Ground>, dt: f32) {
    let happened = humanity_systems::take_effect_events(&state.data_store);
    if happened.is_empty() && state.effects.on.is_empty() {
        return;
    }
    let you = Stand::you(state, ground);
    let fx = &mut state.effects;
    let world = &state.game_world.world;
    let under = fx.ground.as_ref();
    let stand = |on: On| match on {
        On::You => Some(you),
        On::Thing(e) => {
            let (tf, site) = (world.get::<&Transform>(e).ok()?, world.get::<&PlanetSite>(e).ok());
            if world.get::<&crate::net::sync::RemotePlayer>(e).is_ok() {
                return Some(Stand::of_player(&tf));
            }
            Stand::of(&tf, site.as_deref(), under)
        }
        On::There(s) => Some(s),
    };
    let player = &mut fx.player;
    // At you is at your chest; from you to you there is no line to draw, and its file says where it ends.
    let to_you = |on: On, s: &Stand, start: &Start| (start.to_you && on != On::You && s.space == you.space).then(|| you.foot + you.turn * Vec3::Y * 1.1);
    fx.on.retain_mut(|seen| {
        if let Some(s) = stand(seen.on) {
            player.move_to(seen.play, Place { to: to_you(seen.on, &s, &seen.start), ..s.place(&seen.start) });
        }
        if let Some(left) = &mut seen.left_s {
            *left -= dt;
            if *left <= 0.0 {
                player.end(seen.play);
            }
        }
        player.is_playing(seen.play)
    });
    for h in happened {
        let Some(start) = fx.when.once(&h.what) else { continue };
        let on = h.on.and_then(hecs::Entity::from_bits).map_or(On::You, On::Thing);
        let Some(s) = stand(on) else { continue };
        // The same thing again takes the last one's place: a shield put up twice is one shield.
        for was in fx.on.iter().filter(|w| w.on == on && w.left_s.is_some() && w.start.effect == start.effect) {
            player.end(was.play);
        }
        if let Some(play) = player.play(&start.effect, Place { to: to_you(on, &s, start), ..s.place(start) }) {
            let goes_on = player.get(&start.effect).is_some_and(|e| e.lasts_s == 0.0);
            fx.on.push(Seen { play, on, start: start.clone(), left_s: goes_on.then_some(h.for_s.max(1.0)) });
        }
    }
}

/// Something happened at a place of the home and not to anybody: what `data/effects_when.ron` has for it is
/// played there, standing on `foot`.
pub(crate) fn at_place(state: &mut EngineState, what: &str, foot: Vec3) {
    let fx = &mut state.effects;
    let Some(start) = fx.when.once.get(what).cloned() else { return };
    let s = Stand { foot, turn: Quat::IDENTITY, space: Space::Home };
    if let Some(play) = fx.player.play(&start.effect, s.place(&start)) {
        let goes_on = fx.player.get(&start.effect).is_some_and(|e| e.lasts_s == 0.0);
        fx.on.push(Seen { play, on: On::There(s), start, left_s: goes_on.then_some(GOES_ON_S) });
    }
}

/// Something happened to the player: what the file has for it goes with them.
pub(crate) fn on_you(state: &EngineState, what: &str) {
    humanity_systems::push_effect_event(&state.data_store, vec![what.to_string()], None, 0.0);
}

/// The same on somebody or something else.
pub(crate) fn on_them(state: &EngineState, what: &str, e: hecs::Entity) {
    humanity_systems::push_effect_event(&state.data_store, vec![what.to_string()], Some(e.to_bits().get()), 0.0);
}

/// An effect in its full size on the player, from its stand's panel: how it looks from inside. One that
/// goes on ends after a while.
pub(crate) fn try_on(state: &mut EngineState, effect: &str) {
    let foot = crate::engine::creature_ground::player_feet(state);
    let fx = &mut state.effects;
    if let Some(play) = fx.player.play(effect, Place::home(foot)) {
        let goes_on = fx.player.get(effect).is_some_and(|e| e.lasts_s == 0.0);
        fx.on.push(Seen { play, on: On::You, start: Start { effect: effect.to_string(), ..Default::default() }, left_s: goes_on.then_some(GOES_ON_S) });
    }
}

/// The showcase verb (engine/ipc.rs), for the rigs and for pictures: `{"effect":"blast"}` plays an effect
/// 3 m in front of the player, on the floor there; `{"effect":""}` ends every one.
pub(crate) fn dev_verb(state: &mut EngineState, name: &str) -> String {
    if name.is_empty() {
        state.effects.player.clear(&mut state.particle_system);
        if state.effects.player.most_smokes.take().is_some() {
            let all = state.effects.player.shaped();
            all.iter().for_each(|cloud| state.effects.player.put_back(cloud));
        }
        return "all ended".into();
    }
    let feet = crate::engine::creature_ground::player_feet(state);
    let look = state.home_frame().turn_at(feet.z).inverse() * state.camera.forward();
    let ahead = Vec3::new(look.x, 0.0, look.z).normalize_or(Vec3::Z);
    let at = feet + ahead * 3.0;
    if let Some((cloud, many)) = name.split_once('*') {
        return crate::engine::cloud_panel::crowd(state, cloud.trim(), many.trim().parse().unwrap_or(1).min(60), at, ahead);
    }
    let known: Vec<String> = state.effects.player.names().map(str::to_string).collect();
    match state.effects.player.play(name, Place::home(at)) {
        Some(id) => format!("{name} is playing ({id}) at {at:?}"),
        None => format!("no such effect; there are {known:?}"),
    }
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
