//! THE ANIMALS, DRAWN (2027-01-01; docs/design/ship-animals.md, rung 4): each kind with a row in data/livestock/bodies.ron has
//! its model, bent on the graphics card by the bones of that row (`humanity_animation::animals` works out the pose). They walk
//! as far as the simulation takes them, stop, peck or graze, and look round. A kind without a row, and every kind until its
//! model is read, stays the boxes of engine/frame_lists_world.rs.
//!
//! The ring's flocks stand where the days and the clock have them (crates/humanity-systems/src/ship_flock.rs), so that everybody
//! sees the same ewe at the same fence.
//!
//! COST (stated before it was built): a body near you is one more compute skinning of its corners, as a person's, and one draw;
//! `MOST_BENT` at most, the nearest. Farther ones stand still, all of a kind in two draws of one light mesh. Read once, on a thread. Nothing
//! sent or saved.

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, TryRecvError};

use glam::Mat4;
use humanity_animation::animals::{Bodies, Body, Doing, Voice, FILE};
use humanity_animation::pose;
use humanity_core::skin_data::{SkinJointData, SkinnedModelData, SkinnedPrimitiveData};
use humanity_core::vertex::{SkinnedVertex, Vertex};
use humanity_ship::plot_copies::fading_at;
use humanity_systems::ship_flock::{Fields, Now};
use humanity_systems::ship_herds::ShipHerds;

use crate::engine::frame_prelude::*;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::model_materials::{model_look, ModelLook};

/// Within this far an animal is bent and moves, and past `SEEN_M` it is not drawn.
const BENT_M: f32 = 45.0;
const SEEN_M: f32 = 220.0;
const MOST_BENT: usize = 40;
/// Behind you one this far off is left out: its shadow does not reach what you see.
const BEHIND_M: f32 = 12.0;
/// How far an animal is heard, and the least seconds from one voice to the next, whoever's it is.
const HEARD_M: f32 = 16.0;
const HUSH_S: f32 = 5.0;
/// Marks an animal's rows in the pose palette, so that no person's key is the same.
const PALETTE: u64 = 0xA41A_0000_0000_0000;
/// And one of a flock's, whose numbers are its own.
const FLOCK: u64 = 1 << 40;

/// The animals' models and what each animal is doing.
#[derive(Default)]
pub(crate) struct Animals {
    reading: Option<Receiver<Result<(Vec<Read>, Option<Flocks>), String>>>,
    asked: bool,
    kinds: HashMap<String, Kind>,
    moving: HashMap<hecs::Entity, Moving>,
    flocks: Option<Flocks>,
    /// Those of the flock that have stepped aside for somebody.
    aside: HashMap<u32, Aside>,
    /// This frame's far ones, by mesh and material: where each stands, its turn, how far off it is.
    far: BTreeMap<(usize, usize), Vec<(Vec3, Quat, f32)>>,
    calling: Calling,
    /// The showcase's switch (`set_off`), and how many the last frame bent and drew as far ones.
    off: bool,
    drew: (usize, usize),
}

/// Whose voice is heard: the seconds gone by, and how many of them no other calls yet.
#[derive(Default)]
struct Calling {
    now: f64,
    hush_s: f32,
}

impl Calling {
    /// The call heard after `dt` more seconds, and how far off: of the nearest whose turn it is among `near`, the nearest first.
    fn heard<'a>(&mut self, near: &[(f32, Stands)], dt: f32, voice: impl Fn(&str) -> Option<&'a Voice>) -> Option<(&'a str, f32)> {
        self.now += f64::from(dt);
        self.hush_s = (self.hush_s - dt).max(0.0);
        let calls = |s: &Stands| !s.dead && s.doing.low < 0.3 && s.doing.rests == 0.0;
        let mut heard = near.iter().take_while(|(far, _)| *far < HEARD_M).filter(|(_, s)| calls(s)).filter_map(|(far, s)| Some((voice(&s.creature)?.call(s.key, self.now, dt)?, *far)));
        let call = heard.next().filter(|_| self.hush_s == 0.0)?;
        self.hush_s = HUSH_S;
        Some(call)
    }
}

/// The ring's herds and the grass they have.
struct Flocks {
    herds: ShipHerds,
    fields: Fields,
}

/// A kind as it comes off the disk.
struct Read {
    body: Body,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    look: Option<ModelLook>,
    far: Option<(Vec<Vertex>, Vec<u32>, Option<ModelLook>)>,
}

/// A kind ready to draw.
struct Kind {
    body: Body,
    model: SkinnedModelData,
    material: usize,
    /// It standing and it with its head down, for those too far off to see it move, and their material.
    far: [usize; 2],
    far_material: usize,
    /// How long it is, metres.
    long: f32,
    /// Its body on the card, once asked for; gone when the people's are made anew.
    bent: Option<usize>,
}

/// What one animal was doing at the last frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Moving {
    at: Vec3,
    yaw: f32,
    doing: Doing,
    /// Seconds until it lifts or lowers its head, and which it does.
    until_s: f32,
    down: bool,
    /// Where it looks, -1 to 1, and its own dice.
    looks: f32,
    dice: u32,
    /// How long it has stood where it is, seconds.
    still_s: f32,
}

impl Moving {
    fn new(at: Vec3, yaw: f32, dice: u32) -> Self {
        Self { at, yaw, doing: Doing::default(), until_s: 0.0, down: false, looks: 0.0, dice: dice | 1, still_s: 0.0 }
    }

    fn chance(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 8) as f32 / (1 << 24) as f32
    }

    /// The next `dt` seconds of an animal of `body` that the simulation has put at `at`, turned to `yaw`; at `night` one that
    /// stands settles.
    fn step(&mut self, body: &Body, at: Vec3, yaw: f32, night: bool, dt: f32) {
        let went = (at - self.at) * Vec3::new(1.0, 0.0, 1.0);
        self.at = at;
        // One that is somewhere else at once did not walk there.
        let went = if went.length() > 1.0 { 0.0 } else { went.length() };
        let pace = went / dt.max(1e-3);
        let walks = if pace > body.stride_m * 0.1 { 1.0 } else { 0.0 };
        let toward = |now: f32, to: f32, in_s: f32| now + (to - now).clamp(-dt / in_s, dt / in_s);
        self.doing.walked_m += went;
        self.doing.walks = toward(self.doing.walks, walks, 0.25);
        // It turns on its feet, and does not spin.
        let round = std::f32::consts::TAU;
        let off = (yaw - self.yaw + round * 0.5).rem_euclid(round) - round * 0.5;
        self.yaw += off.clamp(-3.5 * dt, 3.5 * dt);
        self.still_s = if walks > 0.0 { 0.0 } else { self.still_s + dt };
        let rests = night && body.rests.is_some() && self.still_s > SETTLES_S;
        self.doing.rests = toward(self.doing.rests, if rests { 1.0 } else { 0.0 }, if rests { 2.0 } else { 0.7 });
        self.until_s -= dt;
        if self.until_s <= 0.0 {
            self.down = !self.down;
            let (from, to) = if self.down { body.low.down_s } else { body.low.up_s };
            self.until_s = from + (to - from) * self.chance();
            // Every other time it scratches first, with one foot or the other.
            if let Some(s) = body.scratch.as_ref().filter(|_| self.down && walks == 0.0 && !rests) {
                if self.chance() < 0.5 {
                    let (leg, more) = ((self.chance() * body.legs.len() as f32) as usize, (s.strokes.1 - s.strokes.0 + 1) as f32);
                    let of = (s.strokes.0 + (self.chance() * more) as u32) as f32;
                    self.doing.scrapes = Some((leg, 0.0, of));
                    self.until_s += of * s.stroke_s;
                }
            }
            self.looks = if self.chance() < 0.6 { self.chance() * 2.0 - 1.0 } else { 0.0 };
        }
        // To the end of its strokes, then it pecks there.
        let stroke = body.scratch.as_ref().map_or(1.0, |s| dt / s.stroke_s);
        self.doing.scrapes = self.doing.scrapes.map(|(leg, done, of)| (leg, done + stroke, of)).filter(|(_, done, of)| done < of);
        // Its head is up while it walks any distance.
        let down = if self.doing.scrapes.is_some() { body.scratch.as_ref().map_or(1.0, |s| s.low) } else { 1.0 };
        let low = if self.down && walks == 0.0 && !rests { down } else { 0.0 };
        let in_s = if body.low.down_s.0 < 3.0 { 0.28 } else { 1.3 };
        self.doing.low = toward(self.doing.low, low, in_s);
        self.doing.turned = toward(self.doing.turned, if low > 0.0 || rests { 0.0 } else { self.looks }, in_s);
    }
}

/// An animal that has stood this long at night settles, seconds, and the ring's hours that are its night.
const SETTLES_S: f32 = 8.0;
const NIGHT: (f32, f32) = (21.0, 5.5);

/// How near a person comes before an animal of the flock steps aside, metres from its nose or tail, and how fast it goes.
const SHY_M: f32 = 1.5;
const SHY_PACE: f32 = 1.3;

/// How far an animal of the flock has stepped aside from where the clock has it, for the people near it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Aside {
    by: Vec3,
    yaw: f32,
    /// How much it goes by this and not by the clock, 0 to 1, and how much it walks.
    is: f32,
    walks: f32,
    walked_m: f32,
}

impl Aside {
    /// The next `dt` seconds of `s`, `long` metres from nose to tail, in its `yard`, with people at `feet`. Gives it as it stands now.
    fn step(&mut self, s: &mut Stands, yaw: f32, long: f32, yard: ((f32, f32), (f32, f32)), feet: &[Vec3], dt: f32) {
        let within = long * 0.5 + SHY_M;
        let mut to = Vec3::ZERO;
        for f in feet {
            let off = (s.at + to - *f) * Vec3::new(1.0, 0.0, 1.0);
            let far = off.length();
            if far < within {
                // Straight away from them, or the way it looks when they stand in it.
                to += off.try_normalize().unwrap_or(Vec3::new(yaw.sin(), 0.0, yaw.cos())) * (within - far);
            }
        }
        let inside = (s.at + to).clamp(Vec3::new(yard.0 .0, s.at.y, yard.0 .1), Vec3::new(yard.1 .0, s.at.y, yard.1 .1));
        let goes = inside - s.at - self.by;
        // With somebody near it stands until it has a step to make, so that it does not shuffle while you walk by.
        let gone = to == Vec3::ZERO;
        let least = if gone || self.walks > 0.0 { 0.03 } else { 0.25 };
        let way = if goes.length() > least { goes.clamp_length_max(SHY_PACE * dt) } else { Vec3::ZERO };
        self.by += way;
        if gone && way == Vec3::ZERO {
            self.by -= self.by.clamp_length_max(0.05 * dt);
        }
        self.walked_m += way.length();
        let toward = |now: f32, to: f32, in_s: f32| now + (to - now).clamp(-dt / in_s, dt / in_s);
        self.walks = toward(self.walks, if way == Vec3::ZERO { 0.0 } else { 1.0 }, 0.25);
        let aside = way != Vec3::ZERO || self.by.length() > 0.1;
        if self.is == 0.0 {
            self.yaw = yaw;
        }
        self.is = toward(self.is, if aside { 1.0 } else { 0.0 }, 0.8);
        let round = std::f32::consts::TAU;
        let turn = |from: f32, to: f32| (to - from + round * 0.5).rem_euclid(round) - round * 0.5;
        if way != Vec3::ZERO {
            self.yaw += turn(self.yaw, way.x.atan2(way.z)).clamp(-5.0 * dt, 5.0 * dt);
        } else if s.doing.walks > 0.1 {
            self.yaw += turn(self.yaw, yaw).clamp(-5.0 * dt, 5.0 * dt);
        }
        if self.is > 0.0 {
            s.at += self.by;
            s.turn = Quat::from_rotation_y(yaw + turn(yaw, self.yaw) * self.is);
            s.doing.walked_m += self.walked_m;
            s.doing.walks = s.doing.walks.max(self.walks);
            s.doing.low *= 1.0 - self.walks;
        }
    }
}

impl Animals {
    /// Whether animals of `creature` have a body of their own, and are no boxes.
    pub fn has(&self, creature: &str) -> bool {
        self.kinds.contains_key(creature)
    }

    /// None of them from now on, or all again, to tell what they cost. Says what the last frame drew.
    pub fn set_off(&mut self, off: bool) -> String {
        self.off = off;
        format!("{} bent and {} far ones in the last frame", self.drew.0, self.drew.1)
    }

    /// The bodies on the card were cleared with the people's: they are asked for again.
    pub fn forget_bent(&mut self) {
        self.kinds.values_mut().for_each(|k| k.bent = None);
    }
}

/// Read data/livestock/bodies.ron and its models again (the file was saved).
pub(crate) fn reload(state: &mut EngineState) {
    (state.animals.asked, state.animals.reading) = (false, None);
}

/// Every kind of the file with its model, from `data_dir`.
fn read(data_dir: &std::path::Path, divisor: u32) -> Result<Vec<Read>, String> {
    let all = humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Bodies::parse)?;
    let assets = crate::assets::AssetManager::new(data_dir.to_path_buf());
    let model = |of: &str| {
        let (mesh, mut parts) = assets.parse_gltf_model(of, true)?;
        let part = if parts.is_empty() { return Err(format!("{of} has nothing in it")) } else { parts.swap_remove(0) };
        Ok((mesh.vertices, mesh.indices, model_look(part.pictures, divisor)))
    };
    let of = |body: Body| match (model(&body.model), body.far_model.as_ref().map(|far| model(far)).transpose()) {
        (Ok((vertices, indices, look)), Ok(far)) => Some(Read { body, vertices, indices, look, far }),
        (Err(why), _) | (_, Err(why)) => {
            log::warn!("Animals: {}: {why}; it stays boxes", body.creature);
            None
        }
    };
    Ok(all.bodies.into_iter().filter_map(of).collect())
}

/// A plain model bound to the bones of `body`, as the skinning takes it.
fn bound(body: &Body, vertices: &[Vertex], indices: &[u32]) -> SkinnedModelData {
    let joints = (0..body.joints()).map(|j| {
        let at = body.joint_at(j);
        let parent = body.joint_of(j);
        let from = parent.map_or(Vec3::ZERO, |p| body.joint_at(p));
        SkinJointData {
            name: format!("{j}"),
            parent,
            translation: (at - from).to_array(),
            rides: Vec::new(),
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            inverse_bind: Mat4::from_translation(-at).to_cols_array_2d(),
            outer: None,
        }
    });
    let corner = |v: &Vertex| {
        let (joints, weights) = body.bind(v.position.into());
        SkinnedVertex { position: v.position, normal: v.normal, uv: v.uv, joints, weights }
    };
    let skin = SkinnedPrimitiveData { material: body.creature.clone(), vertices: vertices.iter().map(corner).collect(), indices: indices.to_vec(), morphs: Vec::new() };
    SkinnedModelData { joints: joints.collect(), primitives: vec![skin], ..Default::default() }
}

/// The ring's herds and their grass, as the ship is made from `data_dir`.
fn flocks(data_dir: &std::path::Path) -> Result<Flocks, String> {
    let herds = ShipHerds::load(data_dir)?;
    let (plan, gen, _) = humanity_ship::ring_plots::world_plan(data_dir)?;
    let ring = plan.rings.first().ok_or("the ship has no ring")?;
    Ok(Flocks { herds, fields: Fields::of(ring, &gen.rules) })
}

/// `model` as it stands in a pose.
fn posed(model: &SkinnedModelData, pose: &[Mat4]) -> Vec<Vertex> {
    let bent = |v: &SkinnedVertex| {
        let (mut at, mut normal) = (Vec3::ZERO, Vec3::ZERO);
        for (j, w) in v.joints.iter().zip(v.weights).filter(|(_, w)| *w > 0) {
            let (m, w) = (pose[*j as usize], w as f32 / 65_535.0);
            at += m.transform_point3(v.position.into()) * w;
            normal += m.transform_vector3(v.normal.into()) * w;
        }
        Vertex { position: at.to_array(), normal: normal.normalize_or(Vec3::Y).to_array(), uv: v.uv }
    };
    model.primitives[0].vertices.iter().map(bent).collect()
}

/// Take in what the thread has read, or start it.
fn ready(state: &mut EngineState) {
    if !state.animals.asked {
        state.animals.asked = true;
        let (told, heard) = std::sync::mpsc::channel();
        let data_dir = state.data_dir.clone();
        std::thread::spawn(move || {
            let herds = flocks(&data_dir).map_err(|why| log::warn!("Animals: {why}; the pasture stays empty")).ok();
            let _ = told.send(read(&data_dir, 1).map(|kinds| (kinds, herds)));
        });
        state.animals.reading = Some(heard);
    }
    let Some(heard) = &state.animals.reading else { return };
    let read = match heard.try_recv() {
        Ok(read) => read,
        Err(TryRecvError::Empty) => return,
        Err(TryRecvError::Disconnected) => Err("the reading stopped".to_string()),
    };
    state.animals.reading = None;
    let (kinds, flocks) = match read {
        Ok(read) => read,
        // As with any data file: what stood stays.
        Err(why) => return log::warn!("Animals: data/{FILE}: {why}"),
    };
    state.animals.flocks = flocks;
    state.animals.kinds.retain(|c, _| kinds.iter().any(|k| k.body.creature == *c));
    for k in kinds {
        let renderer = &mut gpu!(state).renderer;
        let old = state.animals.kinds.remove(&k.body.creature);
        let mut painted = |look: &Option<ModelLook>, slot: Option<usize>| match look {
            Some(look) => renderer.set_model_material(slot, look),
            None => renderer.add_material_typed([0.6, 0.5, 0.4, 1.0], 0.0, 0.9, 0.0),
        };
        let material = painted(&k.look, old.as_ref().map(|o| o.material));
        // A far model that came with the row has a material of its own; one that did not shares the near one's.
        let own = old.as_ref().filter(|o| o.far_material != o.material).map(|o| o.far_material);
        let far_material = k.far.as_ref().map_or(material, |(_, _, look)| painted(look, own));
        let model = bound(&k.body, &k.vertices, &k.indices);
        let ends = k.vertices.iter().map(|v| v.position[2]);
        let long = ends.clone().fold(f32::MIN, f32::max) - ends.fold(f32::MAX, f32::min);
        let far_model = k.far.as_ref().map(|(vertices, indices, _)| bound(&k.body, vertices, indices));
        let from = far_model.as_ref().unwrap_or(&model);
        let far = [0, 1].map(|low: usize| {
            let stands = posed(from, &k.body.pose(Doing { low: low as f32, ..Default::default() }));
            let mesh = Mesh::from_vertices(&renderer.device, &stands, &from.primitives[0].indices);
            match &old {
                Some(o) => {
                    renderer.replace_mesh(o.far[low], mesh);
                    o.far[low]
                }
                None => renderer.add_mesh(mesh),
            }
        });
        // Bent by new bones: bound anew on the card.
        let bent = old.filter(|o| o.model == model).and_then(|o| o.bent);
        log::info!("Animals: {} has its model, {} corners, {} bones", k.body.creature, k.vertices.len(), k.body.joints());
        state.animals.kinds.insert(k.body.creature.clone(), Kind { body: k.body, model, material, far, far_material, long, bent });
    }
}

/// An animal to draw this frame: its kind, who it is, where its feet are, how it is turned, and what it does.
struct Stands {
    creature: String,
    key: u64,
    at: Vec3,
    turn: Quat,
    doing: Doing,
    dead: bool,
}

/// The animals of the world, each a frame further, and laid out to be drawn.
fn living(state: &mut EngineState, dt: f32) -> Vec<Stands> {
    use humanity_core::ecs::components::{Creature, Dead, Transform};
    let all: Vec<(hecs::Entity, String, Vec3, Quat, f32, [f32; 3], Option<f32>)> = state
        .game_world
        .world
        .query::<(hecs::Entity, &Creature, &Transform, Option<&Dead>, Option<&humanity_systems::ai::Raider>)>()
        .iter()
        .filter(|(_, c, .., raider)| raider.is_none() && state.animals.has(&c.def_id))
        .map(|(e, c, tf, dead, _)| (e, c.def_id.clone(), tf.position, tf.rotation, c.body_side, c.tint, dead.map(|d| d.since)))
        .collect();
    let hour = humanity_systems::time::ship_hour(&state.data_store);
    let night = hour >= NIGHT.0 || hour < NIGHT.1;
    let mut moving = std::mem::take(&mut state.animals.moving);
    moving.retain(|e, _| all.iter().any(|a| a.0 == *e));
    let out = all
        .into_iter()
        .map(|(e, creature, at, rotation, side, tint, dead)| {
            let ahead = rotation * Vec3::Z;
            let yaw = ahead.x.atan2(ahead.z);
            let m = moving.entry(e).or_insert_with(|| Moving::new(at, yaw, e.id().wrapping_mul(0x9E37_79B9)));
            if dead.is_none() {
                m.step(&state.animals.kinds[&creature].body, at, yaw, night, dt);
            }
            // It leans into a blow, and falls on its side when it dies (engine/hit_feel.rs).
            let now = crate::engine::hit_feel::body(state, e, side, tint, dead);
            let turn = now.lean * Quat::from_rotation_y(m.yaw) * now.roll;
            Stands { creature, key: u64::from(e.id()), at: at + Vec3::Y * now.up_m, turn, doing: m.doing, dead: dead.is_some() }
        })
        .collect();
    state.animals.moving = moving;
    out
}

/// The animals of the ring's flocks round `eye`, where the days and the clock have them, or a step aside for who walks among them.
fn grazing(state: &EngineState, eye: Vec3, aside: &mut HashMap<u32, Aside>, dt: f32) -> Vec<Stands> {
    let (Some(f), Some(ship)) = (&state.animals.flocks, state.gui_state.build.ship_structure.as_ref()) else { return Vec::new() };
    let (Some(floor), true) = (ship.floor.as_ref(), crate::engine::home_plot::aboard(state)) else { return Vec::new() };
    let time = state.data_store.get::<std::sync::Mutex<GameTime>>("game_time").and_then(|m| m.lock().ok().map(|t| (t.elapsed_seconds, t.seconds_per_day())));
    let Some((elapsed, a_day)) = time else { return Vec::new() };
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let now = Now { days: elapsed / a_day.max(1.0), seconds };
    let near = f.fields.near(&f.herds, floor, now, ((eye.x, eye.z), SEEN_M), |c| state.animals.kinds.get(c).map_or(1.4, |k| k.long));
    let mut feet: Vec<Vec3> = state.game_world.world.query::<(&humanity_core::ecs::components::Transform, &crate::net::sync::RemotePlayer)>().iter().map(|(t, _)| t.position).collect();
    feet.push(crate::engine::creature_ground::player_feet(state));
    let mut still: HashMap<u32, Aside> = HashMap::new();
    let out = near
        .into_iter()
        .filter(|g| state.animals.has(&g.creature))
        .map(|g| {
            let mut s = Stands {
                creature: g.creature,
                key: FLOCK | u64::from(g.key),
                at: Vec3::new(g.at.0, 0.0, g.at.1),
                turn: Quat::from_rotation_y(g.yaw),
                doing: Doing { walked_m: g.walked_m, walks: g.walks, low: g.low, turned: g.turned, ..Default::default() },
                dead: false,
            };
            let long = state.animals.kinds[&s.creature].long;
            let by = feet.iter().any(|f| (f.x - s.at.x).hypot(f.z - s.at.z) < long * 0.5 + SHY_M && (f.y - s.at.y).abs() < 2.0);
            if let Some(mut a) = aside.get(&g.key).copied().or(by.then(Aside::default)) {
                a.step(&mut s, g.yaw, long, g.yard, &feet, dt);
                // Back on its own spot it goes by the clock again.
                if by || a.is > 0.0 {
                    still.insert(g.key, a);
                }
            }
            s
        })
        .collect();
    *aside = still;
    out
}

/// Draw the animals round you. After the people, whose frame of skinning theirs joins.
pub(crate) fn draw(state: &mut EngineState, out: &mut Vec<RenderObject>, dt: f32) {
    ready(state);
    state.animals.far.values_mut().for_each(Vec::clear);
    state.animals.drew = (0, 0);
    if state.animals.kinds.is_empty() || state.animals.off {
        return;
    }
    let (eye, looks) = (state.eye_home(), state.camera.forward());
    let mut aside = std::mem::take(&mut state.animals.aside);
    let mut all: Vec<(f32, Stands)> = living(state, dt).into_iter().chain(grazing(state, eye, &mut aside, dt)).map(|s| (s.at.distance(eye), s)).filter(|(far, _)| *far < SEEN_M).collect();
    state.animals.aside = aside;
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    // How far its simpler shapes may lie from the whole one: as the people's, for the renderer keeps one answer for all it bends.
    let simpler_m = state.animation.library().map_or([0.0; 2], |l| l.characters.tiers.simpler_m);
    let kinds = &state.animals.kinds;
    let heard = state.animals.calling.heard(&all, dt, |creature| kinds.get(creature)?.body.voice.as_ref()).map(|(call, far)| (call.to_string(), far));
    if let Some((call, far)) = heard {
        crate::engine::sfx::play_from(state, &call, far);
    }
    let renderer = &mut gpu!(state).renderer;
    let mut slots: HashMap<usize, usize> = HashMap::new();
    for (n, (far, s)) in all.into_iter().enumerate() {
        // Not behind you, but for those whose shadow may still fall before you.
        if far > BEHIND_M && (s.at - eye).dot(looks) < 0.0 {
            continue;
        }
        let Some(kind) = state.animals.kinds.get_mut(&s.creature) else { continue };
        if n >= MOST_BENT || far > BENT_M {
            let of = (kind.far[usize::from(s.doing.low > 0.5)], kind.far_material);
            state.animals.far.entry(of).or_default().push((s.at, s.turn, far));
            continue;
        }
        let body = *kind.bent.get_or_insert_with(|| renderer.skin_register_body(&kind.model, (0, 0), simpler_m));
        let rows: Vec<[f32; 4]> = kind.body.pose(s.doing).iter().flat_map(pose::affine_rows).collect();
        let model = pose::affine_rows(&Mat4::from_rotation_translation(s.turn, s.at));
        let index = renderer.skin_push_palette(PALETTE | s.key, model, &[[0.0; 4]; pose::MORPH_SLOTS as usize * 3], &rows);
        let slot = slots.entry(body).or_insert(0);
        renderer.skin_near(body, *slot, index)
            .into_iter()
            .for_each(|mesh| out.push(RenderObject { position: s.at, rotation: s.turn, scale: Vec3::ONE, mesh, material: kind.material, fade: 0.0 }));
        *slot += 1;
    }
    state.animals.drew = (slots.values().sum(), state.animals.far.values().map(Vec::len).sum());
    if !slots.is_empty() {
        renderer.skin_submit();
    }
}

/// This frame's far animals into the copies `placed` and `draws` (`plot_copies::place`), put on the ring as `stands` has it.
pub(crate) fn place(animals: &Animals, stands: &dyn Fn(Vec3) -> (Quat, Vec3), in_view: &dyn Fn(Vec3, f32) -> bool, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
    for (&(mesh, material), all) in &animals.far {
        let first = placed.len() as u32;
        placed.extend(all.iter().filter_map(|&(at, turn, far)| {
            let (way, step) = stands(at);
            let at = way * at + step;
            let fade = fading_at(f64::from(far), f64::from(SEEN_M)).filter(|_| in_view(at, 1.5))?;
            Some(CopyInstance::new(at, way * turn, [1.0; 3], fade))
        }));
        if placed.len() as u32 > first {
            draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through: false });
        }
    }
}

#[cfg(test)]
#[path = "animals_tests.rs"]
mod tests;
